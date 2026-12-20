# Записи 1702001–1703000

[По модулям](README.md) · [Предыдущий том](symbols-1702.md) · [Следующий том](symbols-1704.md)

<a id="sym-1702001"></a>

## Eigen::NumTraitsImp::digits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/eigen.hpp, строка 71 · function

```
int Eigen::NumTraitsImp::digits()
```

AST · строки 71–77

```
75 Операция — static_assert(std::numeric_limits<Real>::is_specialized, "Eigen's NumTraits instantiated on a type with no numeric_limits support.  Are you using a variable precision type?");
76 Возвращает std::numeric_limits<Real>::digits
```

<a id="sym-1702002"></a>

## Eigen::NumTraitsImp::min_exponent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/eigen.hpp, строка 78 · function

```
int Eigen::NumTraitsImp::min_exponent()
```

AST · строки 78–82

```
80 Операция — static_assert(std::numeric_limits<Real>::is_specialized, "Eigen's NumTraits instantiated on a type with no numeric_limits support.  Are you using a variable precision type?");
81 Возвращает std::numeric_limits<Real>::min_exponent
```

<a id="sym-1702003"></a>

## Eigen::NumTraitsImp::max_exponent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/eigen.hpp, строка 83 · function

```
int Eigen::NumTraitsImp::max_exponent()
```

AST · строки 83–87

```
85 Операция — static_assert(std::numeric_limits<Real>::is_specialized, "Eigen's NumTraits instantiated on a type with no numeric_limits support.  Are you using a variable precision type?");
86 Возвращает std::numeric_limits<Real>::max_exponent
```

<a id="sym-1702004"></a>

## Eigen::NumTraitsImp::infinity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/eigen.hpp, строка 88 · function

```
Real Eigen::NumTraitsImp::infinity()
```

AST · строки 88–92

```
90 Операция — static_assert(std::numeric_limits<Real>::is_specialized, "Eigen's NumTraits instantiated on a type with no numeric_limits support.  Are you using a variable precision type?");
91 Возвращает std::numeric_limits<Real>::infinity()
```

<a id="sym-1702005"></a>

## Eigen::NumTraitsImp::quiet_NaN

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/eigen.hpp, строка 93 · function

```
Real Eigen::NumTraitsImp::quiet_NaN()
```

AST · строки 93–97

```
95 Операция — static_assert(std::numeric_limits<Real>::is_specialized, "Eigen's NumTraits instantiated on a type with no numeric_limits support.  Are you using a variable precision type?");
96 Возвращает std::numeric_limits<Real>::quiet_NaN()
```

<a id="sym-1702006"></a>

## Eigen::NumTraitsImp::epsilon

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/eigen.hpp, строка 122 · function

```
B2 Eigen::NumTraitsImp::epsilon()
```

AST · строки 122–125

```
124 Возвращает NumTraitsImp<B2, B2>::epsilon()
```

<a id="sym-1702007"></a>

## Eigen::NumTraitsImp::dummy_precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/eigen.hpp, строка 126 · function

```
B2 Eigen::NumTraitsImp::dummy_precision()
```

AST · строки 126–129

```
128 Возвращает 1000 * epsilon()
```

<a id="sym-1702008"></a>

## Eigen::NumTraitsImp::highest

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/eigen.hpp, строка 130 · function

```
B2 Eigen::NumTraitsImp::highest()
```

AST · строки 130–133

```
132 Возвращает NumTraitsImp<B2, B2>::highest()
```

<a id="sym-1702009"></a>

## Eigen::NumTraitsImp::lowest

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/eigen.hpp, строка 134 · function

```
B2 Eigen::NumTraitsImp::lowest()
```

AST · строки 134–137

```
136 Возвращает NumTraitsImp<B2, B2>::lowest()
```

<a id="sym-1702010"></a>

## Eigen::NumTraitsImp::digits10

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/eigen.hpp, строка 138 · function

```
int Eigen::NumTraitsImp::digits10()
```

AST · строки 138–141

```
140 Возвращает NumTraitsImp<B2, B2>::digits10()
```

<a id="sym-1702011"></a>

## Eigen::NumTraitsImp::digits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/eigen.hpp, строка 142 · function

```
int Eigen::NumTraitsImp::digits()
```

AST · строки 142–145

```
144 Возвращает NumTraitsImp<B2, B2>::digits()
```

<a id="sym-1702012"></a>

## Eigen::NumTraitsImp::min_exponent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/eigen.hpp, строка 146 · function

```
int Eigen::NumTraitsImp::min_exponent()
```

AST · строки 146–149

```
148 Возвращает NumTraitsImp<B2, B2>::min_exponent()
```

<a id="sym-1702013"></a>

## Eigen::NumTraitsImp::max_exponent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/eigen.hpp, строка 150 · function

```
int Eigen::NumTraitsImp::max_exponent()
```

AST · строки 150–153

```
152 Возвращает NumTraitsImp<B2, B2>::max_exponent()
```

<a id="sym-1702014"></a>

## Eigen::NumTraitsImp::infinity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/eigen.hpp, строка 154 · function

```
B2 Eigen::NumTraitsImp::infinity()
```

AST · строки 154–157

```
156 Возвращает NumTraitsImp<B2, B2>::infinity()
```

<a id="sym-1702015"></a>

## Eigen::NumTraitsImp::quiet_NaN

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/eigen.hpp, строка 158 · function

```
B2 Eigen::NumTraitsImp::quiet_NaN()
```

AST · строки 158–161

```
160 Возвращает NumTraitsImp<B2, B2>::quiet_NaN()
```

<a id="sym-1702016"></a>

## __ldexpq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 66 · prototype

```
_Quad __ldexpq(_Quad,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1702017"></a>

## __frexpq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 67 · prototype

```
_Quad __frexpq(_Quad,int *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1702018"></a>

## __fabsq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 68 · prototype

```
_Quad __fabsq(_Quad)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 119](symbols-1703.md#sym-1702039)

<a id="sym-1702019"></a>

## __floorq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 69 · prototype

```
_Quad __floorq(_Quad)
```

Реализация для этой записи пока не установлена.

<a id="sym-1702020"></a>

## __ceilq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 70 · prototype

```
_Quad __ceilq(_Quad)
```

Реализация для этой записи пока не установлена.

<a id="sym-1702021"></a>

## __sqrtq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 71 · prototype

```
_Quad __sqrtq(_Quad)
```

Реализация для этой записи пока не установлена.

<a id="sym-1702022"></a>

## __truncq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 72 · prototype

```
_Quad __truncq(_Quad)
```

Реализация для этой записи пока не установлена.

<a id="sym-1702023"></a>

## __expq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 73 · prototype

```
_Quad __expq(_Quad)
```

Реализация для этой записи пока не установлена.

<a id="sym-1702024"></a>

## __powq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 74 · prototype

```
_Quad __powq(_Quad,_Quad)
```

Реализация для этой записи пока не установлена.

<a id="sym-1702025"></a>

## __logq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 75 · prototype

```
_Quad __logq(_Quad)
```

Реализация для этой записи пока не установлена.

<a id="sym-1702026"></a>

## __log10q

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 76 · prototype

```
_Quad __log10q(_Quad)
```

Реализация для этой записи пока не установлена.

<a id="sym-1702027"></a>

## __sinq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 77 · prototype

```
_Quad __sinq(_Quad)
```

Реализация для этой записи пока не установлена.

<a id="sym-1702028"></a>

## __cosq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 78 · prototype

```
_Quad __cosq(_Quad)
```

Реализация для этой записи пока не установлена.

<a id="sym-1702029"></a>

## __tanq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 79 · prototype

```
_Quad __tanq(_Quad)
```

Реализация для этой записи пока не установлена.

<a id="sym-1702030"></a>

## __asinq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 80 · prototype

```
_Quad __asinq(_Quad)
```

Реализация для этой записи пока не установлена.

<a id="sym-1702031"></a>

## __acosq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 81 · prototype

```
_Quad __acosq(_Quad)
```

Реализация для этой записи пока не установлена.

<a id="sym-1702032"></a>

## __atanq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 82 · prototype

```
_Quad __atanq(_Quad)
```

Реализация для этой записи пока не установлена.

<a id="sym-1702033"></a>

## __sinhq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 83 · prototype

```
_Quad __sinhq(_Quad)
```

Реализация для этой записи пока не установлена.

<a id="sym-1702034"></a>

## __coshq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 84 · prototype

```
_Quad __coshq(_Quad)
```

Реализация для этой записи пока не установлена.

<a id="sym-1702035"></a>

## __tanhq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 85 · prototype

```
_Quad __tanhq(_Quad)
```

Реализация для этой записи пока не установлена.

<a id="sym-1702036"></a>

## __fmodq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 86 · prototype

```
_Quad __fmodq(_Quad,_Quad)
```

Реализация для этой записи пока не установлена.

<a id="sym-1702037"></a>

## __atan2q

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 87 · prototype

```
_Quad __atan2q(_Quad,_Quad)
```

Реализация для этой записи пока не установлена.

<a id="sym-1702038"></a>

## isnanq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 113 · function

```
_Quad isnanq(_Quad v)
```

Результат определяет оператор != для левого операнда v и правого операнда v.

AST · строки 113–116

```
115 Возвращает v != v
```

<a id="sym-1702039"></a>

## isinfq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 117 · function

```
_Quad isinfq(_Quad v)
```

AST · строки 117–120

```
119 Возвращает __fabsq(v) > 1.18973149535723176508575932662800702e4932Q
```

<a id="sym-1702040"></a>

## boost::multiprecision::backends::float128_backend::float128_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 178 · function

```
boost::multiprecision::backends::float128_backend::float128_backend()
```

AST · строки 178–178

```
178 Инициализирует — : m_value(0)
178 Пустое тело функции.
```

<a id="sym-1702041"></a>

## boost::multiprecision::backends::float128_backend::float128_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 179 · prototype

```
boost::multiprecision::backends::float128_backend::float128_backend(const float128_backend & o)
```

Явное объявление · строки 179–179

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1702042"></a>

## boost::multiprecision::backends::float128_backend::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 180 · prototype

```
BOOST_MP_CXX14_CONSTEXPR float128_backend & boost::multiprecision::backends::float128_backend::operator =(const float128_backend & o)
```

Явное объявление · строки 180–180

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1702043"></a>

## boost::multiprecision::backends::float128_backend::float128_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 183 · function

```
boost::multiprecision::backends::float128_backend::float128_backend(const T & i,const typename std::enable_if<std::is_convertible<T,float128_type>::value>::type * =nullptr)
```

AST · строки 183–184

```
184 Инициализирует — : m_value(i)
184 Пустое тело функции.
```

<a id="sym-1702044"></a>

## boost::multiprecision::backends::float128_backend::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 186 · function

```
boost::multiprecision::backends::float128_backend::operator =(const T & i)
```

Границы Ctags · строки 186–190

```
188 Записывает в m_value значение i
189 Возвращает *this
```

<a id="sym-1702045"></a>

## boost::multiprecision::backends::float128_backend::float128_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 191 · function

```
BOOST_MP_CXX14_CONSTEXPR boost::multiprecision::backends::float128_backend::float128_backend(long double const & f)
```

Границы Ctags · строки 191–197

```
193 Если (f > LDBL_MAX)
194   Записывает в m_value значение static_cast<float128_type>(HUGE_VAL)
195 Иначе
195   Если (-f > LDBL_MAX)
196     Записывает в m_value значение -static_cast<float128_type>(HUGE_VAL)
```

<a id="sym-1702046"></a>

## boost::multiprecision::backends::float128_backend::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 198 · function

```
BOOST_MP_CXX14_CONSTEXPR float128_backend & boost::multiprecision::backends::float128_backend::operator =(long double const & f)
```

Границы Ctags · строки 198–207

```
200 Если (f > LDBL_MAX)
201   Записывает в m_value значение static_cast<float128_type>(HUGE_VAL)
202 Иначе
202   Если (-f > LDBL_MAX)
203     Записывает в m_value значение -static_cast<float128_type>(HUGE_VAL)
204   Иначе
205     Записывает в m_value значение f
206 Возвращает *this
```

<a id="sym-1702047"></a>

## boost::multiprecision::backends::float128_backend::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 208 · function

```
float128_backend & boost::multiprecision::backends::float128_backend::operator =(const char * s)
```

Границы Ctags · строки 208–221

```
210 Ветка препроцессора — #ifndef BOOST_MP_USE_QUAD
211   Объявляет — char* p_end;
212   Записывает в m_value значение strtoflt128(s, &p_end)
213   Если (p_end - s != (std::ptrdiff_t)std::strlen(s))
215     Вызывает BOOST_MP_THROW_EXCEPTION(std::runtime_error("Unable to interpret input string as a floating point value"))
217   Ветка препроцессора — #else
218     Вызывает boost::multiprecision::detail::convert_from_string(*this, s)
220 Возвращает *this
```

<a id="sym-1702048"></a>

## boost::multiprecision::backends::float128_backend::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 222 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::float128_backend::swap(float128_backend & o)
```

AST · строки 222–228

```
225 Объявляет — float128_type t(o.value());
226 Записывает в o.value() значение m_value
227 Записывает в m_value значение t
```

<a id="sym-1702049"></a>

## boost::multiprecision::backends::float128_backend::str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 229 · function

```
std::string boost::multiprecision::backends::float128_backend::str(std::streamsize digits,std::ios_base::fmtflags f) const
```

AST · строки 229–276

```
231 Ветка препроцессора — #ifndef BOOST_MP_USE_QUAD
232   Объявляет — char buf[128];
233   Объявляет — std::string format = "%";
234   Если (f & std::ios_base::showpos)
235     Обновляет format операцией += с "+"
236   Если (f & std::ios_base::showpoint)
237     Обновляет format операцией += с "#"
238   Обновляет format операцией += с ".*"
239   Если ((digits == 0) && !(f & std::ios_base::fixed))
240     Записывает в digits значение 36
241   Обновляет format операцией += с "Q"
243   Если (f & std::ios_base::scientific)
244     Обновляет format операцией += с "e"
245   Иначе
245     Если (f & std::ios_base::fixed)
246       Обновляет format операцией += с "f"
247     Иначе
248       Обновляет format операцией += с "g"
250   Объявляет — int v;
251   Если ((f & std::ios_base::scientific) && (f & std::ios_base::fixed))
253     Записывает в v значение quadmath_snprintf(buf, sizeof buf, "%Qa", m_value)
255   Иначе
257     Записывает в v значение quadmath_snprintf(buf, sizeof buf, format.c_str(), digits, m_value)
260   Если ((v < 0) || (v >= 127))
262     Объявляет — int v_max = v;
263     Объявляет — std::unique_ptr<char[]> buf2;
264     Вызывает buf2.reset(new char[v + 3])
265     Записывает в v значение quadmath_snprintf(&buf2[0], v_max + 3, format.c_str(), digits, m_value)
266     Если (v >= v_max + 3)
268       Вызывает BOOST_MP_THROW_EXCEPTION(std::runtime_error("Formatting of float128_type failed."))
270     Возвращает &buf2[0]
272   Возвращает buf
273   Ветка препроцессора — #else
274     Возвращает boost::multiprecision::detail::convert_to_string(*this, digits ? digits : 36, f)
```

<a id="sym-1702050"></a>

## boost::multiprecision::backends::float128_backend::negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 277 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::float128_backend::negate()
```

AST · строки 277–280

```
279 Записывает в m_value значение -m_value
```

<a id="sym-1702051"></a>

## boost::multiprecision::backends::float128_backend::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 281 · function

```
BOOST_MP_CXX14_CONSTEXPR int boost::multiprecision::backends::float128_backend::compare(const float128_backend & o) const
```

AST · строки 281–284

```
283 Возвращает m_value == o.m_value ? 0 : m_value < o.m_value ? -1 : 1
```

<a id="sym-1702052"></a>

## boost::multiprecision::backends::float128_backend::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 286 · function

```
BOOST_MP_CXX14_CONSTEXPR int boost::multiprecision::backends::float128_backend::compare(const T & i) const
```

AST · строки 286–289

```
288 Возвращает m_value == i ? 0 : m_value < i ? -1 : 1
```

<a id="sym-1702053"></a>

## boost::multiprecision::backends::float128_backend::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 290 · function

```
BOOST_MP_CXX14_CONSTEXPR float128_type & boost::multiprecision::backends::float128_backend::value()
```

Границы Ctags · строки 290–293

```
292 Возвращает m_value
```

<a id="sym-1702054"></a>

## boost::multiprecision::backends::float128_backend::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 294 · function

```
BOOST_MP_CXX14_CONSTEXPR const float128_type & boost::multiprecision::backends::float128_backend::value() const
```

Границы Ctags · строки 294–297

```
296 Возвращает m_value
```

<a id="sym-1702055"></a>

## boost::multiprecision::backends::eval_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 300 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::eval_add(float128_backend & result,const float128_backend & a)
```

AST · строки 300–303

```
302 Обновляет result.value() операцией += с a.value()
```

<a id="sym-1702056"></a>

## boost::multiprecision::backends::eval_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 305 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::eval_add(float128_backend & result,const A & a)
```

AST · строки 305–308

```
307 Обновляет result.value() операцией += с a
```

<a id="sym-1702057"></a>

## boost::multiprecision::backends::eval_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 309 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::eval_subtract(float128_backend & result,const float128_backend & a)
```

AST · строки 309–312

```
311 Обновляет result.value() операцией -= с a.value()
```

<a id="sym-1702058"></a>

## boost::multiprecision::backends::eval_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 314 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::eval_subtract(float128_backend & result,const A & a)
```

AST · строки 314–317

```
316 Обновляет result.value() операцией -= с a
```

<a id="sym-1702059"></a>

## boost::multiprecision::backends::eval_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 318 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::eval_multiply(float128_backend & result,const float128_backend & a)
```

AST · строки 318–321

```
320 Обновляет result.value() операцией *= с a.value()
```

<a id="sym-1702060"></a>

## boost::multiprecision::backends::eval_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 323 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::eval_multiply(float128_backend & result,const A & a)
```

AST · строки 323–326

```
325 Обновляет result.value() операцией *= с a
```

<a id="sym-1702061"></a>

## boost::multiprecision::backends::eval_divide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 327 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::eval_divide(float128_backend & result,const float128_backend & a)
```

AST · строки 327–330

```
329 Обновляет result.value() операцией /= с a.value()
```

<a id="sym-1702062"></a>

## boost::multiprecision::backends::eval_divide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 332 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::eval_divide(float128_backend & result,const A & a)
```

AST · строки 332–335

```
334 Обновляет result.value() операцией /= с a
```

<a id="sym-1702063"></a>

## boost::multiprecision::backends::eval_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 337 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::eval_add(float128_backend & result,const float128_backend & a,const float128_backend & b)
```

AST · строки 337–340

```
339 Записывает в result.value() значение a.value() + b.value()
```

<a id="sym-1702064"></a>

## boost::multiprecision::backends::eval_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 342 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::eval_add(float128_backend & result,const float128_backend & a,const A & b)
```

AST · строки 342–345

```
344 Записывает в result.value() значение a.value() + b
```

<a id="sym-1702065"></a>

## boost::multiprecision::backends::eval_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 346 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::eval_subtract(float128_backend & result,const float128_backend & a,const float128_backend & b)
```

AST · строки 346–349

```
348 Записывает в result.value() значение a.value() - b.value()
```

<a id="sym-1702066"></a>

## boost::multiprecision::backends::eval_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 351 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::eval_subtract(float128_backend & result,const float128_backend & a,const A & b)
```

AST · строки 351–354

```
353 Записывает в result.value() значение a.value() - b
```

<a id="sym-1702067"></a>

## boost::multiprecision::backends::eval_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 356 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::eval_subtract(float128_backend & result,const A & a,const float128_backend & b)
```

AST · строки 356–359

```
358 Записывает в result.value() значение a - b.value()
```

<a id="sym-1702068"></a>

## boost::multiprecision::backends::eval_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 360 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::eval_multiply(float128_backend & result,const float128_backend & a,const float128_backend & b)
```

AST · строки 360–363

```
362 Записывает в result.value() значение a.value() * b.value()
```

<a id="sym-1702069"></a>

## boost::multiprecision::backends::eval_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 365 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::eval_multiply(float128_backend & result,const float128_backend & a,const A & b)
```

AST · строки 365–368

```
367 Записывает в result.value() значение a.value() * b
```

<a id="sym-1702070"></a>

## boost::multiprecision::backends::eval_divide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 369 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::eval_divide(float128_backend & result,const float128_backend & a,const float128_backend & b)
```

AST · строки 369–372

```
371 Записывает в result.value() значение a.value() / b.value()
```

<a id="sym-1702071"></a>

## boost::multiprecision::backends::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 375 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::eval_convert_to(R * result,const float128_backend & val)
```

AST · строки 375–378

```
377 Записывает в *result значение static_cast<R>(val.value())
```

<a id="sym-1702072"></a>

## boost::multiprecision::backends::eval_frexp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 380 · function

```
void boost::multiprecision::backends::eval_frexp(float128_backend & result,const float128_backend & arg,int * exp)
```

AST · строки 380–383

```
382 Записывает в result.value() значение frexpq(arg.value(), exp)
```

<a id="sym-1702073"></a>

## boost::multiprecision::backends::eval_ldexp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 385 · function

```
void boost::multiprecision::backends::eval_ldexp(float128_backend & result,const float128_backend & arg,int exp)
```

AST · строки 385–388

```
387 Записывает в result.value() значение ldexpq(arg.value(), exp)
```

<a id="sym-1702074"></a>

## boost::multiprecision::backends::eval_floor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 390 · function

```
void boost::multiprecision::backends::eval_floor(float128_backend & result,const float128_backend & arg)
```

AST · строки 390–393

```
392 Записывает в result.value() значение floorq(arg.value())
```

<a id="sym-1702075"></a>

## boost::multiprecision::backends::eval_ceil

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 394 · function

```
void boost::multiprecision::backends::eval_ceil(float128_backend & result,const float128_backend & arg)
```

AST · строки 394–397

```
396 Записывает в result.value() значение ceilq(arg.value())
```

<a id="sym-1702076"></a>

## boost::multiprecision::backends::eval_sqrt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 398 · function

```
void boost::multiprecision::backends::eval_sqrt(float128_backend & result,const float128_backend & arg)
```

AST · строки 398–401

```
400 Записывает в result.value() значение sqrtq(arg.value())
```

<a id="sym-1702077"></a>

## boost::multiprecision::backends::eval_rsqrt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 403 · function

```
void boost::multiprecision::backends::eval_rsqrt(float128_backend & result,const float128_backend & arg)
```

AST с фрагментами · строки 403–430

```
405 Ветка препроцессора — #if (LDBL_MANT_DIG > 100)
408   Записывает в result.value() значение 1 / sqrtq(arg.value())
409   Ветка препроцессора — #else
410     Если (arg.value() < std::numeric_limits<long double>::denorm_min() || arg.value() > (std::numeric_limits<long double>::max)())
411       Записывает в result.value() значение 1/sqrtq(arg.value())
412       Завершает вызов без значения
415     Объявляет — using std::sqrt;
416     Объявляет — float128_backend xk = 1/sqrt(static_cast<long double>(arg.value()));
419     Вызывает BOOST_IF_CONSTEXPR (sizeof(long double) == sizeof(double))
421     Записывает в xk.value() значение xk.value() + xk.value()*(1-arg.value()*xk.value()*xk.value())/2
422     Записывает в result.value() значение xk.value() + xk.value()*(1-arg.value()*xk.value()*xk.value())/2
424     Операция — else { // 80 bit long double only needs a single iteration to produce ~2ULPs. result.value() = xk.value() + xk.value() * (1 - arg.value() * xk.value() * xk.value()) / 2; }
```

<a id="sym-1702078"></a>

## boost::multiprecision::backends::eval_fpclassify

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 436 · function

```
BOOST_MP_CXX14_CONSTEXPR int boost::multiprecision::backends::eval_fpclassify(const float128_backend & arg)
```

AST с фрагментами · строки 436–472

```
438 Объявляет — float128_type v = arg.value();
439 Ветка препроцессора — #ifndef BOOST_MP_NO_CONSTEXPR_DETECTION
440   Если (BOOST_MP_IS_CONST_EVALUATED(v))
442     Если (v != v)
443       Возвращает FP_NAN
444     Если (v == 0)
445       Возвращает FP_ZERO
446     Объявляет — float128_type t(v);
447     Если (t < 0)
448       Записывает в t значение -t
449     Если (t > BOOST_MP_QUAD_MAX)
450       Возвращает FP_INFINITE
451     Если (t < BOOST_MP_QUAD_MIN)
452       Возвращает FP_SUBNORMAL
453     Возвращает FP_NORMAL
455   Фрагмент с неоднозначным синтаксисом — else
458 Если (isnanq(v))
459   Возвращает FP_NAN
460 Иначе
460   Если (isinfq(v))
461     Возвращает FP_INFINITE
462   Иначе
462     Если (v == 0)
463       Возвращает FP_ZERO
465 Объявляет — float128_backend t(arg);
466 Если (t.value() < 0)
467   Вызывает t.negate()
468 Если (t.value() < BOOST_MP_QUAD_MIN)
469   Возвращает FP_SUBNORMAL
470 Возвращает FP_NORMAL
```

<a id="sym-1702079"></a>

## boost::multiprecision::backends::eval_increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 475 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::eval_increment(float128_backend & arg)
```

AST · строки 475–478

```
477 Записывает в arg.value() значение 1 + arg.value()
```

<a id="sym-1702080"></a>

## boost::multiprecision::backends::eval_decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 479 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::eval_decrement(float128_backend & arg)
```

AST · строки 479–482

```
481 Записывает в arg.value() значение arg.value() - 1
```

<a id="sym-1702081"></a>

## boost::multiprecision::backends::eval_increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 484 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::eval_increment(float128_backend & arg)
```

AST · строки 484–487

```
486 Операция — ++arg.value()
```

<a id="sym-1702082"></a>

## boost::multiprecision::backends::eval_decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 488 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::eval_decrement(float128_backend & arg)
```

AST · строки 488–491

```
490 Операция — --arg.value()
```

<a id="sym-1702083"></a>

## boost::multiprecision::backends::eval_abs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 501 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::eval_abs(float128_backend & result,const float128_backend & arg)
```

AST с фрагментами · строки 501–517

```
506 Ветка препроцессора — #ifndef BOOST_MP_NO_CONSTEXPR_DETECTION
507   Объявляет — float128_type v(arg.value());
508   Если (BOOST_MP_IS_CONST_EVALUATED(v))
510     Записывает в result.value() значение v < 0 ? -v : v
512   Фрагмент с неоднозначным синтаксисом — else
515 Записывает в result.value() значение fabsq(arg.value())
```

<a id="sym-1702084"></a>

## boost::multiprecision::backends::eval_fabs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 519 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::eval_fabs(float128_backend & result,const float128_backend & arg)
```

AST с фрагментами · строки 519–535

```
524 Ветка препроцессора — #ifndef BOOST_MP_NO_CONSTEXPR_DETECTION
525   Объявляет — float128_type v(arg.value());
526   Если (BOOST_MP_IS_CONST_EVALUATED(v))
528     Записывает в result.value() значение v < 0 ? -v : v
530   Фрагмент с неоднозначным синтаксисом — else
533 Записывает в result.value() значение fabsq(arg.value())
```

<a id="sym-1702085"></a>

## boost::multiprecision::backends::eval_trunc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 543 · function

```
void boost::multiprecision::backends::eval_trunc(float128_backend & result,const float128_backend & arg)
```

AST · строки 543–546

```
545 Записывает в result.value() значение truncq(arg.value())
```

<a id="sym-1702086"></a>

## boost::multiprecision::backends::eval_exp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 566 · function

```
void boost::multiprecision::backends::eval_exp(float128_backend & result,const float128_backend & arg)
```

AST · строки 566–569

```
568 Записывает в result.value() значение expq(arg.value())
```

<a id="sym-1702087"></a>

## boost::multiprecision::backends::eval_log

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 570 · function

```
void boost::multiprecision::backends::eval_log(float128_backend & result,const float128_backend & arg)
```

AST · строки 570–573

```
572 Записывает в result.value() значение logq(arg.value())
```

<a id="sym-1702088"></a>

## boost::multiprecision::backends::eval_log10

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 574 · function

```
void boost::multiprecision::backends::eval_log10(float128_backend & result,const float128_backend & arg)
```

AST · строки 574–577

```
576 Записывает в result.value() значение log10q(arg.value())
```

<a id="sym-1702089"></a>

## boost::multiprecision::backends::eval_sin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 578 · function

```
void boost::multiprecision::backends::eval_sin(float128_backend & result,const float128_backend & arg)
```

AST · строки 578–581

```
580 Записывает в result.value() значение sinq(arg.value())
```

<a id="sym-1702090"></a>

## boost::multiprecision::backends::eval_cos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 582 · function

```
void boost::multiprecision::backends::eval_cos(float128_backend & result,const float128_backend & arg)
```

AST · строки 582–585

```
584 Записывает в result.value() значение cosq(arg.value())
```

<a id="sym-1702091"></a>

## boost::multiprecision::backends::eval_tan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 586 · function

```
void boost::multiprecision::backends::eval_tan(float128_backend & result,const float128_backend & arg)
```

AST · строки 586–589

```
588 Записывает в result.value() значение tanq(arg.value())
```

<a id="sym-1702092"></a>

## boost::multiprecision::backends::eval_asin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 590 · function

```
void boost::multiprecision::backends::eval_asin(float128_backend & result,const float128_backend & arg)
```

AST · строки 590–593

```
592 Записывает в result.value() значение asinq(arg.value())
```

<a id="sym-1702093"></a>

## boost::multiprecision::backends::eval_acos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 594 · function

```
void boost::multiprecision::backends::eval_acos(float128_backend & result,const float128_backend & arg)
```

AST · строки 594–597

```
596 Записывает в result.value() значение acosq(arg.value())
```

<a id="sym-1702094"></a>

## boost::multiprecision::backends::eval_atan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 598 · function

```
void boost::multiprecision::backends::eval_atan(float128_backend & result,const float128_backend & arg)
```

AST · строки 598–601

```
600 Записывает в result.value() значение atanq(arg.value())
```

<a id="sym-1702095"></a>

## boost::multiprecision::backends::eval_sinh

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 602 · function

```
void boost::multiprecision::backends::eval_sinh(float128_backend & result,const float128_backend & arg)
```

AST · строки 602–605

```
604 Записывает в result.value() значение sinhq(arg.value())
```

<a id="sym-1702096"></a>

## boost::multiprecision::backends::eval_cosh

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 606 · function

```
void boost::multiprecision::backends::eval_cosh(float128_backend & result,const float128_backend & arg)
```

AST · строки 606–609

```
608 Записывает в result.value() значение coshq(arg.value())
```

<a id="sym-1702097"></a>

## boost::multiprecision::backends::eval_tanh

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 610 · function

```
void boost::multiprecision::backends::eval_tanh(float128_backend & result,const float128_backend & arg)
```

AST · строки 610–613

```
612 Записывает в result.value() значение tanhq(arg.value())
```

<a id="sym-1702098"></a>

## boost::multiprecision::backends::eval_fmod

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 614 · function

```
void boost::multiprecision::backends::eval_fmod(float128_backend & result,const float128_backend & a,const float128_backend & b)
```

AST · строки 614–617

```
616 Записывает в result.value() значение fmodq(a.value(), b.value())
```

<a id="sym-1702099"></a>

## boost::multiprecision::backends::eval_pow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 618 · function

```
void boost::multiprecision::backends::eval_pow(float128_backend & result,const float128_backend & a,const float128_backend & b)
```

AST · строки 618–621

```
620 Записывает в result.value() значение powq(a.value(), b.value())
```

<a id="sym-1702100"></a>

## boost::multiprecision::backends::eval_atan2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 622 · function

```
void boost::multiprecision::backends::eval_atan2(float128_backend & result,const float128_backend & a,const float128_backend & b)
```

AST · строки 622–625

```
624 Записывает в result.value() значение atan2q(a.value(), b.value())
```

<a id="sym-1702101"></a>

## boost::multiprecision::backends::eval_multiply_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 627 · function

```
void boost::multiprecision::backends::eval_multiply_add(float128_backend & result,const float128_backend & a,const float128_backend & b,const float128_backend & c)
```

AST · строки 627–630

```
629 Записывает в result.value() значение fmaq(a.value(), b.value(), c.value())
```

<a id="sym-1702102"></a>

## boost::multiprecision::backends::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 631 · function

```
int eval_signbit boost::multiprecision::backends::BOOST_PREVENT_MACRO_SUBSTITUTION(const float128_backend & arg)
```

AST · строки 631–634

```
633 Возвращает ::signbitq(arg.value())
```

<a id="sym-1702103"></a>

## boost::multiprecision::backends::hash_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 637 · function

```
std::size_t boost::multiprecision::backends::hash_value(const float128_backend & val)
```

AST · строки 637–640

```
639 Возвращает boost::multiprecision::detail::hash_value(static_cast<double>(val.value()))
```

<a id="sym-1702104"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 645 · function

```
boost::multiprecision::number<float128_backend,ExpressionTemplates> asinh boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<float128_backend,ExpressionTemplates> & arg)
```

AST · строки 645–648

```
647 Возвращает asinhq(arg.backend().value())
```

<a id="sym-1702105"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 650 · function

```
boost::multiprecision::number<float128_backend,ExpressionTemplates> acosh boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<float128_backend,ExpressionTemplates> & arg)
```

AST · строки 650–653

```
652 Возвращает acoshq(arg.backend().value())
```

<a id="sym-1702106"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 655 · function

```
boost::multiprecision::number<float128_backend,ExpressionTemplates> atanh boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<float128_backend,ExpressionTemplates> & arg)
```

AST · строки 655–658

```
657 Возвращает atanhq(arg.backend().value())
```

<a id="sym-1702107"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 660 · function

```
boost::multiprecision::number<float128_backend,ExpressionTemplates> cbrt boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<float128_backend,ExpressionTemplates> & arg)
```

AST · строки 660–663

```
662 Возвращает cbrtq(arg.backend().value())
```

<a id="sym-1702108"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 665 · function

```
boost::multiprecision::number<float128_backend,ExpressionTemplates> erf boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<float128_backend,ExpressionTemplates> & arg)
```

AST · строки 665–668

```
667 Возвращает erfq(arg.backend().value())
```

<a id="sym-1702109"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 670 · function

```
boost::multiprecision::number<float128_backend,ExpressionTemplates> erfc boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<float128_backend,ExpressionTemplates> & arg)
```

AST · строки 670–673

```
672 Возвращает erfcq(arg.backend().value())
```

<a id="sym-1702110"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 675 · function

```
boost::multiprecision::number<float128_backend,ExpressionTemplates> expm1 boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<float128_backend,ExpressionTemplates> & arg)
```

AST · строки 675–678

```
677 Возвращает expm1q(arg.backend().value())
```

<a id="sym-1702111"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 680 · function

```
boost::multiprecision::number<float128_backend,ExpressionTemplates> lgamma boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<float128_backend,ExpressionTemplates> & arg)
```

AST · строки 680–683

```
682 Возвращает lgammaq(arg.backend().value())
```

<a id="sym-1702112"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 685 · function

```
boost::multiprecision::number<float128_backend,ExpressionTemplates> tgamma boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<float128_backend,ExpressionTemplates> & arg)
```

AST · строки 685–699

```
687 Если (eval_signbit(arg.backend()) != 0)
689   Объявляет — const bool result_is_neg = ((static_cast<unsigned long long>(floorq(-arg.backend().value())) % 2U) == 0U);
691   Объявляет — const boost::multiprecision::number<float128_backend, ExpressionTemplates> result_of_tgammaq = fabsq(tgammaq(arg.backend().value()));
693   Возвращает ((result_is_neg == false) ? result_of_tgammaq : -result_of_tgammaq)
695 Иначе
697   Возвращает tgammaq(arg.backend().value())
```

<a id="sym-1702113"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 701 · function

```
boost::multiprecision::number<float128_backend,ExpressionTemplates> log1p boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<float128_backend,ExpressionTemplates> & arg)
```

AST · строки 701–704

```
703 Возвращает log1pq(arg.backend().value())
```

<a id="sym-1702114"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 706 · function

```
boost::multiprecision::number<float128_backend,ExpressionTemplates> rsqrt boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<float128_backend,ExpressionTemplates> & arg)
```

AST · строки 706–711

```
708 Объявляет — boost::multiprecision::number<float128_backend, ExpressionTemplates> res;
709 Вызывает eval_rsqrt(res.backend(), arg.backend())
710 Возвращает res
```

<a id="sym-1702115"></a>

## boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 715 · function

```
boost::multiprecision::number<boost::multiprecision::backends::float128_backend,ExpressionTemplates> copysign boost::multiprecision::BOOST_PREVENT_MACRO_SUBSTITUTION(const boost::multiprecision::number<boost::multiprecision::backends::float128_backend,ExpressionTemplates> & a,const boost::multiprecision::number<boost::multiprecision::backends::float128_backend,ExpressionTemplates> & b)
```

AST · строки 715–718

```
717 Возвращает ::copysignq(a.backend().value(), b.backend().value())
```

<a id="sym-1702116"></a>

## boost::multiprecision::backends::eval_remainder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 722 · function

```
void boost::multiprecision::backends::eval_remainder(float128_backend & result,const float128_backend & a,const float128_backend & b)
```

AST · строки 722–725

```
724 Записывает в result.value() значение remainderq(a.value(), b.value())
```

<a id="sym-1702117"></a>

## boost::multiprecision::backends::eval_remainder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 726 · function

```
void boost::multiprecision::backends::eval_remainder(float128_backend & result,const float128_backend & a,const float128_backend & b,int * pi)
```

AST · строки 726–729

```
728 Записывает в result.value() значение remquoq(a.value(), b.value(), pi)
```

<a id="sym-1702118"></a>

## boost::serialization::float128_detail::do_serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 758 · function

```
void boost::serialization::float128_detail::do_serialize(Archive & ar,boost::multiprecision::backends::float128_backend & val,const std::integral_constant<bool,false> &,const std::integral_constant<bool,false> &)
```

AST · строки 758–764

```
762 Объявляет — std::string s(val.str(0, std::ios_base::scientific));
763 Операция — ar& boost::make_nvp("value", s)
```

<a id="sym-1702119"></a>

## boost::serialization::float128_detail::do_serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 766 · function

```
void boost::serialization::float128_detail::do_serialize(Archive & ar,boost::multiprecision::backends::float128_backend & val,const std::integral_constant<bool,true> &,const std::integral_constant<bool,false> &)
```

AST · строки 766–773

```
770 Объявляет — std::string s;
771 Операция — ar& boost::make_nvp("value", s)
772 Записывает в val значение s.c_str()
```

<a id="sym-1702120"></a>

## boost::serialization::float128_detail::do_serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 776 · function

```
void boost::serialization::float128_detail::do_serialize(Archive & ar,boost::multiprecision::backends::float128_backend & val,const std::integral_constant<bool,false> &,const std::integral_constant<bool,true> &)
```

AST · строки 776–781

```
780 Вызывает ar.save_binary(&val, sizeof(val))
```

<a id="sym-1702121"></a>

## boost::serialization::float128_detail::do_serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 783 · function

```
void boost::serialization::float128_detail::do_serialize(Archive & ar,boost::multiprecision::backends::float128_backend & val,const std::integral_constant<bool,true> &,const std::integral_constant<bool,true> &)
```

AST · строки 783–788

```
787 Вызывает ar.load_binary(&val, sizeof(val))
```

<a id="sym-1702122"></a>

## boost::serialization::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 793 · function

```
void boost::serialization::serialize(Archive & ar,boost::multiprecision::backends::float128_backend & val,unsigned int)
```

AST · строки 793–800

```
795 Операция — using load_tag = typename Archive::is_loading ;
796 Операция — using loading = std::integral_constant<bool, load_tag::value> ;
797 Операция — using binary_tag = typename std::integral_constant<bool, std::is_same<Archive, boost::archive::binary_oarchive>::value || std::is_same<Archive, boost::archive::binary_iarchive>::value>;
799 Вызывает float128_detail::do_serialize(ar, val, loading(), binary_tag())
```

<a id="sym-1702123"></a>

## std::numeric_limits::number_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 816 · function

```
BOOST_MP_CXX14_CONSTEXPR std::numeric_limits::number_type(min)
```

AST · строки 816–816

```
816 Возвращает BOOST_MP_QUAD_MIN
```

<a id="sym-1702124"></a>

## std::numeric_limits::number_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 817 · function

```
BOOST_MP_CXX14_CONSTEXPR std::numeric_limits::number_type(max)
```

AST · строки 817–817

```
817 Возвращает BOOST_MP_QUAD_MAX
```

<a id="sym-1702125"></a>

## std::numeric_limits::lowest

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 818 · function

```
BOOST_MP_CXX14_CONSTEXPR number_type std::numeric_limits::lowest()
```

AST · строки 818–818

```
818 Возвращает -(max)()
```

<a id="sym-1702126"></a>

## std::numeric_limits::epsilon

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 826 · function

```
BOOST_MP_CXX14_CONSTEXPR number_type std::numeric_limits::epsilon()
```

AST · строки 826–826

```
826 Возвращает 1.92592994438723585305597794258492732e-34
```

<a id="sym-1702127"></a>

## std::numeric_limits::round_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 827 · function

```
BOOST_MP_CXX14_CONSTEXPR number_type std::numeric_limits::round_error()
```

AST · строки 827–827

```
827 Возвращает 0.5
```

<a id="sym-1702128"></a>

## std::numeric_limits::infinity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 844 · function

```
BOOST_MP_CXX14_CONSTEXPR number_type std::numeric_limits::infinity()
```

AST · строки 844–844

```
844 Возвращает HUGE_VAL
```

<a id="sym-1702129"></a>

## std::numeric_limits::quiet_NaN

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 845 · function

```
BOOST_MP_CXX14_CONSTEXPR number_type std::numeric_limits::quiet_NaN()
```

Возвращает результат number_type с аргументами NAN. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 845–845

```
845 Возвращает number_type(NAN)
```

<a id="sym-1702130"></a>

## std::numeric_limits::signaling_NaN

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 846 · function

```
BOOST_MP_CXX14_CONSTEXPR number_type std::numeric_limits::signaling_NaN()
```

AST · строки 846–846

```
846 Возвращает 0
```

<a id="sym-1702131"></a>

## std::numeric_limits::denorm_min

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/float128.hpp, строка 847 · function

```
BOOST_MP_CXX14_CONSTEXPR number_type std::numeric_limits::denorm_min()
```

AST · строки 847–847

```
847 Возвращает BOOST_MP_QUAD_DENORM_MIN
```

<a id="sym-1702132"></a>

## boost::multiprecision::log_postfix_event

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/fwd.hpp, строка 66 · prototype

```
void boost::multiprecision::log_postfix_event(const Backend &,const char *)
```

[Разбор связанной реализации](symbols-1703.md#sym-1702595)

<a id="sym-1702133"></a>

## boost::multiprecision::log_postfix_event

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/fwd.hpp, строка 68 · prototype

```
void boost::multiprecision::log_postfix_event(const Backend &,const T &,const char *)
```

[Разбор связанной реализации](symbols-1703.md#sym-1702596)

<a id="sym-1702134"></a>

## boost::multiprecision::log_prefix_event

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/fwd.hpp, строка 70 · prototype

```
void boost::multiprecision::log_prefix_event(const Backend &,const char *)
```

[Разбор связанной реализации](symbols-1703.md#sym-1702597)

<a id="sym-1702135"></a>

## boost::multiprecision::log_prefix_event

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/fwd.hpp, строка 72 · prototype

```
void boost::multiprecision::log_prefix_event(const Backend &,const T &,const char *)
```

[Разбор связанной реализации](symbols-1703.md#sym-1702598)

<a id="sym-1702136"></a>

## boost::multiprecision::log_prefix_event

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/fwd.hpp, строка 74 · prototype

```
void boost::multiprecision::log_prefix_event(const Backend &,const T &,const U &,const char *)
```

[Разбор связанной реализации](symbols-1703.md#sym-1702599)

<a id="sym-1702137"></a>

## boost::multiprecision::log_prefix_event

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/fwd.hpp, строка 76 · prototype

```
void boost::multiprecision::log_prefix_event(const Backend &,const T &,const U &,const V &,const char *)
```

[Разбор связанной реализации](symbols-1703.md#sym-1702600)

<a id="sym-1702138"></a>

## boost::multiprecision::backends::detail::gmp_float_imp::gmp_float_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 113 · function

```
boost::multiprecision::backends::detail::gmp_float_imp::gmp_float_imp()
```

AST · строки 113–117

```
115 Записывает в m_data[0]._mp_d значение nullptr
116 Записывает в m_data[0]._mp_prec значение 1
```

<a id="sym-1702139"></a>

## boost::multiprecision::backends::detail::gmp_float_imp::gmp_float_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 119 · function

```
boost::multiprecision::backends::detail::gmp_float_imp::gmp_float_imp(const gmp_float_imp & o)
```

AST · строки 119–130

```
127 Вызывает mpf_init2(m_data, preserve_source_precision() ? mpf_get_prec(o.data()) : boost::multiprecision::detail::digits10_2_2(get_default_precision()))
128 Если (o.m_data[0]._mp_d)
129   Вызывает mpf_set(m_data, o.m_data)
```

<a id="sym-1702140"></a>

## boost::multiprecision::backends::detail::gmp_float_imp::gmp_float_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 132 · function

```
boost::multiprecision::backends::detail::gmp_float_imp::gmp_float_imp(gmp_float_imp && o)
```

AST · строки 132–144

```
134 Если ((this->get_default_options() == variable_precision_options::preserve_target_precision) && (mpf_get_prec(o.data()) != boost::multiprecision::detail::digits10_2_2(get_default_precision())))
136   Вызывает mpf_init2(m_data, boost::multiprecision::detail::digits10_2_2(get_default_precision()))
137   Записывает в *this значение static_cast<const gmp_float_imp&>(o)
139 Иначе
141   Записывает в m_data[0] значение o.m_data[0]
142   Записывает в o.m_data[0]._mp_d значение nullptr
```

<a id="sym-1702141"></a>

## boost::multiprecision::backends::detail::gmp_float_imp::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 146 · function

```
gmp_float_imp & boost::multiprecision::backends::detail::gmp_float_imp::operator =(const gmp_float_imp & o)
```

Границы Ctags · строки 146–166

```
148 Если (m_data[0]._mp_d == nullptr)
150   Вызывает mpf_init2(m_data, preserve_source_precision() ? mpf_get_prec(o.data()) : boost::multiprecision::detail::digits10_2_2(get_default_precision()))
151   Вызывает mpf_set(m_data, o.m_data)
153 Иначе
153   Если (preserve_source_precision() && (mpf_get_prec(data()) != mpf_get_prec(o.data())))
155     Объявляет — mpf_t t;
156     Вызывает mpf_init2(t, mpf_get_prec(o.data()))
157     Вызывает mpf_set(t, o.data())
158     Вызывает mpf_swap(data(), t)
159     Вызывает mpf_clear(t)
161   Иначе
163     Вызывает mpf_set(m_data, o.m_data)
165 Возвращает *this
```

<a id="sym-1702142"></a>

## boost::multiprecision::backends::detail::gmp_float_imp::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 168 · function

```
gmp_float_imp & boost::multiprecision::backends::detail::gmp_float_imp::operator =(gmp_float_imp && o)
```

Границы Ctags · строки 168–177

```
170 Если ((this->get_default_options() == variable_precision_options::preserve_target_precision) && (mpf_get_prec(o.data()) != mpf_get_prec(data())))
171   Записывает в *this значение static_cast<const gmp_float_imp&>(o)
172 Иначе
174   Вызывает mpf_swap(m_data, o.m_data)
176 Возвращает *this
```

<a id="sym-1702143"></a>

## boost::multiprecision::backends::detail::gmp_float_imp::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 181 · function

```
gmp_float_imp & boost::multiprecision::backends::detail::gmp_float_imp::operator =(unsigned long long i)
```

Границы Ctags · строки 181–185

```
183 Записывает в *this значение static_cast<unsigned long>(i)
184 Возвращает *this
```

<a id="sym-1702144"></a>

## boost::multiprecision::backends::detail::gmp_float_imp::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 187 · function

```
gmp_float_imp & boost::multiprecision::backends::detail::gmp_float_imp::operator =(unsigned long long i)
```

Границы Ctags · строки 187–209

```
189 Если (m_data[0]._mp_d == nullptr)
191   Вызывает mpf_init2(m_data, multiprecision::detail::digits10_2_2(digits10 ? digits10 : (unsigned)get_default_precision()))
193 Объявляет — unsigned long long mask = ((((1uLL << (std::numeric_limits<unsigned long>::digits - 1)) - 1) << 1) | 1uLL);
194 Объявляет — unsigned shift = 0;
195 Объявляет — mpf_t t;
196 Вызывает mpf_init2(t, multiprecision::detail::digits10_2_2(digits10 ? digits10 : (unsigned)get_default_precision()))
197 Вызывает mpf_set_ui(m_data, 0)
198 Цикл с условием — while (i)
200   Вызывает mpf_set_ui(t, static_cast<unsigned long>(i & mask))
201   Если (shift)
202     Вызывает mpf_mul_2exp(t, t, shift)
203   Вызывает mpf_add(m_data, m_data, t)
204   Обновляет shift операцией += с std::numeric_limits<unsigned long>::digits
205   Обновляет i операцией >>= с std::numeric_limits<unsigned long>::digits
207 Вызывает mpf_clear(t)
208 Возвращает *this
```

<a id="sym-1702145"></a>

## boost::multiprecision::backends::detail::gmp_float_imp::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 211 · function

```
gmp_float_imp & boost::multiprecision::backends::detail::gmp_float_imp::operator =(long long i)
```

Границы Ctags · строки 211–222

```
213 Если (m_data[0]._mp_d == nullptr)
215   Вызывает mpf_init2(m_data, multiprecision::detail::digits10_2_2(digits10 ? digits10 : (unsigned)get_default_precision()))
217 Объявляет — bool neg = i < 0;
218 Записывает в *this значение static_cast<unsigned long long>(boost::multiprecision::detail::unsigned_abs(i))
219 Если (neg)
220   Вызывает mpf_neg(m_data, m_data)
221 Возвращает *this
```

<a id="sym-1702146"></a>

## boost::multiprecision::backends::detail::gmp_float_imp::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 224 · function

```
gmp_float_imp & boost::multiprecision::backends::detail::gmp_float_imp::operator =(unsigned long i)
```

Границы Ctags · строки 224–232

```
226 Если (m_data[0]._mp_d == nullptr)
228   Вызывает mpf_init2(m_data, multiprecision::detail::digits10_2_2(digits10 ? digits10 : (unsigned)get_default_precision()))
230 Вызывает mpf_set_ui(m_data, i)
231 Возвращает *this
```

<a id="sym-1702147"></a>

## boost::multiprecision::backends::detail::gmp_float_imp::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 233 · function

```
gmp_float_imp & boost::multiprecision::backends::detail::gmp_float_imp::operator =(long i)
```

Границы Ctags · строки 233–241

```
235 Если (m_data[0]._mp_d == nullptr)
237   Вызывает mpf_init2(m_data, multiprecision::detail::digits10_2_2(digits10 ? digits10 : (unsigned)get_default_precision()))
239 Вызывает mpf_set_si(m_data, i)
240 Возвращает *this
```

<a id="sym-1702148"></a>

## boost::multiprecision::backends::detail::gmp_float_imp::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 243 · function

```
gmp_float_imp & boost::multiprecision::backends::detail::gmp_float_imp::operator =(uint128_type i)
```

Границы Ctags · строки 243–265

```
245 Если (m_data[0]._mp_d == nullptr)
247   Вызывает mpf_init2(m_data, multiprecision::detail::digits10_2_2(digits10 ? digits10 : (unsigned)get_default_precision()))
249 Объявляет — unsigned long mask = ((((1uLL << (std::numeric_limits<unsigned long>::digits - 1)) - 1) << 1) | 1uLL);
250 Объявляет — unsigned shift = 0;
251 Объявляет — mpf_t t;
252 Вызывает mpf_init2(t, multiprecision::detail::digits10_2_2(digits10 ? digits10 : (unsigned)get_default_precision()))
253 Вызывает mpf_set_ui(m_data, 0)
254 Цикл с условием — while (i)
256   Вызывает mpf_set_ui(t, static_cast<unsigned long>(i & mask))
257   Если (shift)
258     Вызывает mpf_mul_2exp(t, t, shift)
259   Вызывает mpf_add(m_data, m_data, t)
260   Обновляет shift операцией += с std::numeric_limits<unsigned long>::digits
261   Обновляет i операцией >>= с std::numeric_limits<unsigned long>::digits
263 Вызывает mpf_clear(t)
264 Возвращает *this
```

<a id="sym-1702149"></a>

## boost::multiprecision::backends::detail::gmp_float_imp::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 266 · function

```
gmp_float_imp & boost::multiprecision::backends::detail::gmp_float_imp::operator =(int128_type i)
```

Границы Ctags · строки 266–277

```
268 Если (m_data[0]._mp_d == nullptr)
270   Вызывает mpf_init2(m_data, multiprecision::detail::digits10_2_2(digits10 ? digits10 : (unsigned)get_default_precision()))
272 Объявляет — bool neg = i < 0;
273 Записывает в *this значение static_cast<uint128_type>(boost::multiprecision::detail::unsigned_abs(i))
274 Если (neg)
275   Вызывает mpf_neg(m_data, m_data)
276 Возвращает *this
```

<a id="sym-1702150"></a>

## boost::multiprecision::backends::detail::gmp_float_imp::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 279 · function

```
gmp_float_imp & boost::multiprecision::backends::detail::gmp_float_imp::operator =(double d)
```

Границы Ctags · строки 279–287

```
281 Если (m_data[0]._mp_d == nullptr)
283   Вызывает mpf_init2(m_data, multiprecision::detail::digits10_2_2(digits10 ? digits10 : (unsigned)get_default_precision()))
285 Вызывает mpf_set_d(m_data, d)
286 Возвращает *this
```

<a id="sym-1702151"></a>

## boost::multiprecision::backends::detail::gmp_float_imp::assign_float

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 289 · function

```
gmp_float_imp & boost::multiprecision::backends::detail::gmp_float_imp::assign_float(F a)
```

Границы Ctags с фрагментами · строки 289–339

```
291 Объявляет — BOOST_MP_FLOAT128_USING using std::floor;
291 Объявляет — using std::frexp;
291 Объявляет — using std::ldexp;
293 Если (m_data[0]._mp_d == nullptr)
295   Вызывает mpf_init2(m_data, multiprecision::detail::digits10_2_2(digits10 ? digits10 : (unsigned)get_default_precision()))
298 Если (a == 0)
300   Вызывает mpf_set_si(m_data, 0)
301   Возвращает *this
304 Если (a == 1)
306   Вызывает mpf_set_si(m_data, 1)
307   Возвращает *this
310 Вызывает BOOST_MP_ASSERT(!BOOST_MP_ISINF(a))
311 Вызывает BOOST_MP_ASSERT(!BOOST_MP_ISNAN(a))
313 Объявляет — int e;
314 Объявляет — F f, term;
315 Вызывает mpf_set_ui(m_data, 0u)
317 Записывает в f значение frexp(a, &e)
319 Объявляет — constexpr int shift = std::numeric_limits<int>::digits - 1;
321 Цикл с условием — while (f)
324   Записывает в f значение ldexp(f, shift)
325   Записывает в term значение floor(f)
326   Обновляет e операцией -= с shift
327   Вызывает mpf_mul_2exp(m_data, m_data, shift)
328   Если (term > 0)
329     Вызывает mpf_add_ui(m_data, m_data, static_cast<unsigned>(term))
330   Иначе
331     Вызывает mpf_sub_ui(m_data, m_data, static_cast<unsigned>(-term))
332   Обновляет f операцией -= с term
334 Если (e > 0)
335   Вызывает mpf_mul_2exp(m_data, m_data, e)
336 Иначе
336   Если (e < 0)
337     Вызывает mpf_div_2exp(m_data, m_data, -e)
338 Возвращает *this
```

<a id="sym-1702152"></a>

## boost::multiprecision::backends::detail::gmp_float_imp::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 340 · function

```
gmp_float_imp & boost::multiprecision::backends::detail::gmp_float_imp::operator =(long double a)
```

Возвращает результат assign_float с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 340–343

```
342 Возвращает assign_float(a)
```

<a id="sym-1702153"></a>

## boost::multiprecision::backends::detail::gmp_float_imp::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 345 · function

```
gmp_float_imp & boost::multiprecision::backends::detail::gmp_float_imp::operator =(float128_type a)
```

Возвращает результат assign_float с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 345–348

```
347 Возвращает assign_float(a)
```

<a id="sym-1702154"></a>

## boost::multiprecision::backends::detail::gmp_float_imp::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 350 · function

```
gmp_float_imp & boost::multiprecision::backends::detail::gmp_float_imp::operator =(const char * s)
```

Границы Ctags · строки 350–388

```
352 Если (m_data[0]._mp_d == nullptr)
354   Вызывает mpf_init2(m_data, multiprecision::detail::digits10_2_2(digits10 ? digits10 : (unsigned)get_default_precision()))
356 Если (s && (*s == '+'))
357   Операция — ++s
361 Объявляет — static const char* digits = "0123456789";
362 Объявляет — const char* p = s;
363 Если (*s == '-')
364   Операция — ++s
365 Обновляет s операцией += с boost::multiprecision::detail::find_first_not_of(s, s + std::strlen(s), digits)
366 Объявляет — std::lconv const* l = std::localeconv();
367 Объявляет — std::size_t len = strlen(l->decimal_point);
368 Если (std::find(l->decimal_point, l->decimal_point + len, *s) != l->decimal_point + len)
370   Операция — ++s
371   Обновляет s операцией += с boost::multiprecision::detail::find_first_not_of(s, s + std::strlen(s), digits)
373 Если ((*s == 'e') || (*s == 'E'))
375   Операция — ++s
376   Если ((*s == '+') || (*s == '-'))
377     Операция — ++s
378   Обновляет s операцией += с boost::multiprecision::detail::find_first_not_of(s, s + std::strlen(s), digits)
380 Если (*s)
381   Вызывает BOOST_MP_THROW_EXCEPTION(std::runtime_error(std::string("The string \"") + s + std::string("\"could not be interpreted as a valid floating point number.")))
383 Записывает в s значение p
385 Если (0 != mpf_set_str(m_data, s, 10))
386   Вызывает BOOST_MP_THROW_EXCEPTION(std::runtime_error(std::string("The string \"") + s + std::string("\"could not be interpreted as a valid floating point number.")))
387 Возвращает *this
```

<a id="sym-1702155"></a>

## boost::multiprecision::backends::detail::gmp_float_imp::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 389 · function

```
void boost::multiprecision::backends::detail::gmp_float_imp::swap(gmp_float_imp & o)
```

Передаёт управление mpf_swap с аргументами m_data, o.m_data. Сам вызов записан как отдельная инструкция.

AST · строки 389–392

```
391 Вызывает mpf_swap(m_data, o.m_data)
```

<a id="sym-1702156"></a>

## boost::multiprecision::backends::detail::gmp_float_imp::str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 393 · function

```
std::string boost::multiprecision::backends::detail::gmp_float_imp::str(std::streamsize digits,std::ios_base::fmtflags f) const
```

AST · строки 393–502

```
395 Вызывает BOOST_MP_ASSERT(m_data[0]._mp_d)
397 Объявляет — bool scientific = (f & std::ios_base::scientific) == std::ios_base::scientific;
398 Объявляет — bool fixed = (f & std::ios_base::fixed) == std::ios_base::fixed;
399 Объявляет — std::streamsize org_digits(digits);
401 Если (scientific && digits)
402   Операция — ++digits
404 Объявляет — std::string result;
405 Объявляет — mp_exp_t e;
406 Объявляет — void* (*alloc_func_ptr)(size_t);
407 Объявляет — void* (*realloc_func_ptr)(void*, size_t, size_t);
408 Объявляет — void (*free_func_ptr)(void*, size_t);
409 Вызывает mp_get_memory_functions(&alloc_func_ptr, &realloc_func_ptr, &free_func_ptr)
411 Если (mpf_sgn(m_data) == 0)
413   Записывает в e значение 0
414   Записывает в result значение "0"
415   Если (fixed && digits)
416     Операция — ++digits
418 Иначе
420   Объявляет — char* ps = mpf_get_str(nullptr, &e, 10, static_cast<std::size_t>(digits), m_data);
421   Операция — --e
422   Если (fixed)
425     Вызывает (*free_func_ptr)((void*)ps, std::strlen(ps) + 1)
426     Обновляет digits операцией += с e + 1
427     Если (digits == 0)
431       Записывает в ps значение mpf_get_str(nullptr, &e, 10, 0, m_data)
432       Операция — --e
433       Объявляет — unsigned offset = *ps == '-' ? 1 : 0;
434       Если (ps[offset] > '5')
436         Операция — ++e
437         Записывает в ps[offset] значение '1'
438         Записывает в ps[offset + 1] значение 0
440       Иначе
440         Если (ps[offset] == '5')
442           Объявляет — unsigned i = offset + 1;
443           Объявляет — bool round_up = false;
444           Цикл с условием — while (ps[i] != 0)
446             Если (ps[i] != '0')
448               Записывает в round_up значение true
449               Выходит из ближайшего цикла или switch — break;
451             Операция — ++i
453           Если (round_up)
455             Операция — ++e
456             Записывает в ps[offset] значение '1'
457             Записывает в ps[offset + 1] значение 0
459           Иначе
461             Записывает в ps[offset] значение '0'
462             Записывает в ps[offset + 1] значение 0
465         Иначе
467           Записывает в ps[offset] значение '0'
468           Записывает в ps[offset + 1] значение 0
471     Иначе
471       Если (digits > 0)
473         Объявляет — mp_exp_t old_e = e;
474         Записывает в ps значение mpf_get_str(nullptr, &e, 10, static_cast<std::size_t>(digits), m_data)
475         Операция — --e
476         Если (old_e > e)
482           Обновляет digits операцией -= с old_e - e
483           Вызывает (*free_func_ptr)((void*)ps, std::strlen(ps) + 1)
484           Записывает в ps значение mpf_get_str(nullptr, &e, 10, static_cast<std::size_t>(digits), m_data)
485           Операция — --e
488       Иначе
490         Записывает в ps значение mpf_get_str(nullptr, &e, 10, 1, m_data)
491         Операция — --e
492         Объявляет — unsigned offset = *ps == '-' ? 1 : 0;
493         Записывает в ps[offset] значение '0'
494         Записывает в ps[offset + 1] значение 0
497   Записывает в result значение ps
498   Вызывает (*free_func_ptr)((void*)ps, std::strlen(ps) + 1)
500 Вызывает boost::multiprecision::detail::format_float_string(result, e, org_digits, f, mpf_sgn(m_data) == 0)
501 Возвращает result
```

<a id="sym-1702157"></a>

## boost::multiprecision::backends::detail::gmp_float_imp::~gmp_float_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 503 · function

```
boost::multiprecision::backends::detail::gmp_float_imp::~gmp_float_imp()
```

AST · строки 503–509

```
505 Если (m_data[0]._mp_d)
507   Вызывает mpf_clear(m_data)
```

<a id="sym-1702158"></a>

## boost::multiprecision::backends::detail::gmp_float_imp::negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 510 · function

```
void boost::multiprecision::backends::detail::gmp_float_imp::negate()
```

AST · строки 510–514

```
512 Вызывает BOOST_MP_ASSERT(m_data[0]._mp_d)
513 Вызывает mpf_neg(m_data, m_data)
```

<a id="sym-1702159"></a>

## boost::multiprecision::backends::detail::gmp_float_imp::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 515 · function

```
int boost::multiprecision::backends::detail::gmp_float_imp::compare(const gmp_float<digits10> & o) const
```

AST · строки 515–519

```
517 Вызывает BOOST_MP_ASSERT(m_data[0]._mp_d && o.m_data[0]._mp_d)
518 Возвращает mpf_cmp(m_data, o.m_data)
```

<a id="sym-1702160"></a>

## boost::multiprecision::backends::detail::gmp_float_imp::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 520 · function

```
int boost::multiprecision::backends::detail::gmp_float_imp::compare(long i) const
```

AST · строки 520–524

```
522 Вызывает BOOST_MP_ASSERT(m_data[0]._mp_d)
523 Возвращает mpf_cmp_si(m_data, i)
```

<a id="sym-1702161"></a>

## boost::multiprecision::backends::detail::gmp_float_imp::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 525 · function

```
int boost::multiprecision::backends::detail::gmp_float_imp::compare(unsigned long i) const
```

AST · строки 525–529

```
527 Вызывает BOOST_MP_ASSERT(m_data[0]._mp_d)
528 Возвращает mpf_cmp_ui(m_data, i)
```

<a id="sym-1702162"></a>

## boost::multiprecision::backends::detail::gmp_float_imp::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 531 · function

```
std::enable_if<boost::multiprecision::detail::is_arithmetic<V>::value,int>::type boost::multiprecision::backends::detail::gmp_float_imp::compare(V v) const
```

AST · строки 531–536

```
533 Объявляет — gmp_float<digits10> d;
534 Записывает в d значение v
535 Возвращает compare(d)
```

<a id="sym-1702163"></a>

## boost::multiprecision::backends::detail::gmp_float_imp::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 537 · function

```
mpf_t & boost::multiprecision::backends::detail::gmp_float_imp::data()
```

Границы Ctags · строки 537–541

```
539 Вызывает BOOST_MP_ASSERT(m_data[0]._mp_d)
540 Возвращает m_data
```

<a id="sym-1702164"></a>

## boost::multiprecision::backends::detail::gmp_float_imp::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 542 · function

```
const mpf_t & boost::multiprecision::backends::detail::gmp_float_imp::data() const
```

Границы Ctags · строки 542–546

```
544 Вызывает BOOST_MP_ASSERT(m_data[0]._mp_d)
545 Возвращает m_data
```

<a id="sym-1702165"></a>

## boost::multiprecision::backends::detail::gmp_float_imp::get_default_precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 550 · function

```
unsigned & boost::multiprecision::backends::detail::gmp_float_imp::get_default_precision()
```

Границы Ctags · строки 550–554

```
552 Объявляет — static BOOST_MP_THREAD_LOCAL unsigned val(get_global_default_precision());
553 Возвращает val
```

<a id="sym-1702166"></a>

## boost::multiprecision::backends::detail::gmp_float_imp::get_global_default_precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 555 · function

```
boost::multiprecision::detail::precision_type & boost::multiprecision::backends::detail::gmp_float_imp::get_global_default_precision()
```

Границы Ctags · строки 555–559

```
557 Объявляет — static boost::multiprecision::detail::precision_type val(50);
558 Возвращает val
```

<a id="sym-1702167"></a>

## boost::multiprecision::backends::detail::gmp_float_imp::get_global_default_options

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 561 · function

```
std::atomic<variable_precision_options> & boost::multiprecision::backends::detail::gmp_float_imp::get_global_default_options()
```

Границы Ctags · строки 561–572

```
566 Ветка препроцессора — #ifndef BOOST_MT_NO_ATOMIC_INT
567   Объявляет — static std::atomic<variable_precision_options> val{variable_precision_options::preserve_related_precision};
568   Ветка препроцессора — #else
569     Объявляет — static variable_precision_options val{variable_precision_options::preserve_related_precision};
571 Возвращает val
```

<a id="sym-1702168"></a>

## boost::multiprecision::backends::detail::gmp_float_imp::get_default_options

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 573 · function

```
variable_precision_options & boost::multiprecision::backends::detail::gmp_float_imp::get_default_options()
```

Границы Ctags с фрагментами · строки 573–577

```
575 Объявляет — static BOOST_MP_THREAD_LOCAL variable_precision_options val(get_global_default_options());
576 Возвращает val
```

<a id="sym-1702169"></a>

## boost::multiprecision::backends::detail::gmp_float_imp::preserve_source_precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 578 · function

```
bool boost::multiprecision::backends::detail::gmp_float_imp::preserve_source_precision()
```

AST · строки 578–581

```
580 Возвращает get_default_options() >= variable_precision_options::preserve_source_precision
```

<a id="sym-1702170"></a>

## boost::multiprecision::backends::detail::gmp_char_ptr::gmp_char_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 593 · prototype

```
boost::multiprecision::backends::detail::gmp_char_ptr::gmp_char_ptr()
```

Явное объявление · строки 593–593

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1702171"></a>

## boost::multiprecision::backends::detail::gmp_char_ptr::gmp_char_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 594 · function

```
boost::multiprecision::backends::detail::gmp_char_ptr::gmp_char_ptr(char * val_)
```

AST · строки 594–597

```
594 Инициализирует — : ptr_val {val_}
596 Вызывает mp_get_memory_functions(&alloc_func_ptr, &realloc_func_ptr, &free_func_ptr)
```

<a id="sym-1702172"></a>

## boost::multiprecision::backends::detail::gmp_char_ptr::~gmp_char_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 598 · function

```
boost::multiprecision::backends::detail::gmp_char_ptr::~gmp_char_ptr()
```

AST · строки 598–602

```
600 Вызывает (*free_func_ptr)((void*)ptr_val, sizeof(*ptr_val))
601 Записывает в ptr_val значение nullptr
```

<a id="sym-1702173"></a>

## boost::multiprecision::backends::detail::gmp_char_ptr::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 603 · function

```
char * boost::multiprecision::backends::detail::gmp_char_ptr::get()
```

AST · строки 603–603

```
603 Возвращает ptr_val
```

<a id="sym-1702174"></a>

## boost::multiprecision::backends::gmp_float::gmp_float

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 611 · function

```
boost::multiprecision::backends::gmp_float::gmp_float()
```

AST · строки 611–614

```
613 Вызывает mpf_init2(this->m_data, multiprecision::detail::digits10_2_2(digits10))
```

<a id="sym-1702175"></a>

## boost::multiprecision::backends::gmp_float::gmp_float

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 615 · function

```
boost::multiprecision::backends::gmp_float::gmp_float(const gmp_float & o)
```

AST · строки 615–615

```
615 Инициализирует — : detail::gmp_float_imp<digits10>(o)
615 Пустое тело функции.
```

<a id="sym-1702176"></a>

## boost::multiprecision::backends::gmp_float::gmp_float

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 617 · prototype

```
boost::multiprecision::backends::gmp_float::gmp_float(const gmp_float<D> & o,typename std::enable_if<D<=digits10>::type * =nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1702177"></a>

## boost::multiprecision::backends::gmp_float::gmp_float

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 619 · prototype

```
boost::multiprecision::backends::gmp_float::gmp_float(const gmp_float<D> & o,typename std::enable_if<!(D<=digits10)>::type * =nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1702178"></a>

## boost::multiprecision::backends::gmp_float::gmp_float

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 620 · prototype

```
boost::multiprecision::backends::gmp_float::gmp_float(const gmp_int & o)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1703.md#sym-1702496) · [вариант 2](symbols-1703.md#sym-1702501)

<a id="sym-1702179"></a>

## boost::multiprecision::backends::gmp_float::gmp_float

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 621 · prototype

```
boost::multiprecision::backends::gmp_float::gmp_float(const gmp_rational & o)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1703.md#sym-1702497) · [вариант 2](symbols-1703.md#sym-1702502)

<a id="sym-1702180"></a>

## boost::multiprecision::backends::gmp_float::gmp_float

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 622 · function

```
boost::multiprecision::backends::gmp_float::gmp_float(const mpf_t val)
```

AST · строки 622–626

```
624 Вызывает mpf_init2(this->m_data, multiprecision::detail::digits10_2_2(digits10))
625 Вызывает mpf_set(this->m_data, val)
```

<a id="sym-1702181"></a>

## boost::multiprecision::backends::gmp_float::gmp_float

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 627 · function

```
boost::multiprecision::backends::gmp_float::gmp_float(const mpz_t val)
```

AST · строки 627–631

```
629 Вызывает mpf_init2(this->m_data, multiprecision::detail::digits10_2_2(digits10))
630 Вызывает mpf_set_z(this->m_data, val)
```

<a id="sym-1702182"></a>

## boost::multiprecision::backends::gmp_float::gmp_float

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 632 · function

```
boost::multiprecision::backends::gmp_float::gmp_float(const mpq_t val)
```

AST · строки 632–636

```
634 Вызывает mpf_init2(this->m_data, multiprecision::detail::digits10_2_2(digits10))
635 Вызывает mpf_set_q(this->m_data, val)
```

<a id="sym-1702183"></a>

## boost::multiprecision::backends::gmp_float::gmp_float

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 638 · function

```
boost::multiprecision::backends::gmp_float::gmp_float(gmp_float && o)
```

AST · строки 638–639

```
638 Инициализирует — : detail::gmp_float_imp<digits10>(static_cast<detail::gmp_float_imp<digits10>&&>(o))
639 Пустое тело функции.
```

<a id="sym-1702184"></a>

## boost::multiprecision::backends::gmp_float::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 640 · function

```
gmp_float & boost::multiprecision::backends::gmp_float::operator =(const gmp_float & o)
```

Границы Ctags · строки 640–644

```
642 Записывает в *static_cast<detail::gmp_float_imp<digits10>*>(this) значение static_cast<detail::gmp_float_imp<digits10> const&>(o)
643 Возвращает *this
```

<a id="sym-1702185"></a>

## boost::multiprecision::backends::gmp_float::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 645 · function

```
gmp_float & boost::multiprecision::backends::gmp_float::operator =(gmp_float && o)
```

Границы Ctags · строки 645–649

```
647 Записывает в *static_cast<detail::gmp_float_imp<digits10>*>(this) значение static_cast<detail::gmp_float_imp<digits10>&&>(o)
648 Возвращает *this
```

<a id="sym-1702186"></a>

## boost::multiprecision::backends::gmp_float::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 651 · prototype

```
gmp_float & boost::multiprecision::backends::gmp_float::operator =(const gmp_float<D> & o)
```

[Разбор связанной реализации](symbols-1703.md#sym-1702207)

<a id="sym-1702187"></a>

## boost::multiprecision::backends::gmp_float::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 652 · prototype

```
gmp_float & boost::multiprecision::backends::gmp_float::operator =(const gmp_int & o)
```

Реализация для этой записи пока не установлена.

<a id="sym-1702188"></a>

## boost::multiprecision::backends::gmp_float::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 653 · prototype

```
gmp_float & boost::multiprecision::backends::gmp_float::operator =(const gmp_rational & o)
```

Реализация для этой записи пока не установлена.

<a id="sym-1702189"></a>

## boost::multiprecision::backends::gmp_float::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 654 · function

```
gmp_float & boost::multiprecision::backends::gmp_float::operator =(const mpf_t val)
```

Границы Ctags · строки 654–660

```
656 Если (this->m_data[0]._mp_d == nullptr)
657   Вызывает mpf_init2(this->m_data, multiprecision::detail::digits10_2_2(digits10))
658 Вызывает mpf_set(this->m_data, val)
659 Возвращает *this
```

<a id="sym-1702190"></a>

## boost::multiprecision::backends::gmp_float::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 661 · function

```
gmp_float & boost::multiprecision::backends::gmp_float::operator =(const mpz_t val)
```

Границы Ctags · строки 661–667

```
663 Если (this->m_data[0]._mp_d == nullptr)
664   Вызывает mpf_init2(this->m_data, multiprecision::detail::digits10_2_2(digits10))
665 Вызывает mpf_set_z(this->m_data, val)
666 Возвращает *this
```

<a id="sym-1702191"></a>

## boost::multiprecision::backends::gmp_float::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 668 · function

```
gmp_float & boost::multiprecision::backends::gmp_float::operator =(const mpq_t val)
```

Границы Ctags · строки 668–674

```
670 Если (this->m_data[0]._mp_d == nullptr)
671   Вызывает mpf_init2(this->m_data, multiprecision::detail::digits10_2_2(digits10))
672 Вызывает mpf_set_q(this->m_data, val)
673 Возвращает *this
```

<a id="sym-1702192"></a>

## boost::multiprecision::backends::gmp_float::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 676 · function

```
std::enable_if<std::is_assignable<detail::gmp_float_imp<digits10>,V>::value,gmp_float &>::type boost::multiprecision::backends::gmp_float::operator =(const V & v)
```

AST · строки 676–680

```
678 Записывает в *static_cast<detail::gmp_float_imp<digits10>*>(this) значение v
679 Возвращает *this
```

<a id="sym-1702193"></a>

## boost::multiprecision::backends::gmp_float::gmp_float

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 700 · function

```
boost::multiprecision::backends::gmp_float::gmp_float()
```

AST · строки 700–703

```
700 Инициализирует — : requested_precision(get_default_precision())
702 Вызывает mpf_init2(this->m_data, multiprecision::detail::digits10_2_2(requested_precision))
```

<a id="sym-1702194"></a>

## boost::multiprecision::backends::gmp_float::gmp_float

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 704 · function

```
boost::multiprecision::backends::gmp_float::gmp_float(const mpf_t val)
```

AST · строки 704–708

```
704 Инициализирует — : requested_precision(get_default_precision())
706 Вызывает mpf_init2(this->m_data, multiprecision::detail::digits10_2_2(requested_precision))
707 Вызывает mpf_set(this->m_data, val)
```

<a id="sym-1702195"></a>

## boost::multiprecision::backends::gmp_float::gmp_float

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 709 · function

```
boost::multiprecision::backends::gmp_float::gmp_float(const mpz_t val)
```

AST · строки 709–713

```
709 Инициализирует — : requested_precision(get_default_precision())
711 Вызывает mpf_init2(this->m_data, multiprecision::detail::digits10_2_2(requested_precision))
712 Вызывает mpf_set_z(this->m_data, val)
```

<a id="sym-1702196"></a>

## boost::multiprecision::backends::gmp_float::gmp_float

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 714 · function

```
boost::multiprecision::backends::gmp_float::gmp_float(const mpq_t val)
```

AST · строки 714–718

```
714 Инициализирует — : requested_precision(get_default_precision())
716 Вызывает mpf_init2(this->m_data, multiprecision::detail::digits10_2_2(requested_precision))
717 Вызывает mpf_set_q(this->m_data, val)
```

<a id="sym-1702197"></a>

## boost::multiprecision::backends::gmp_float::gmp_float

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 719 · function

```
boost::multiprecision::backends::gmp_float::gmp_float(const gmp_float & o)
```

AST · строки 719–719

```
719 Инициализирует — : detail::gmp_float_imp<0>(o), requested_precision(preserve_source_precision() ? o.requested_precision : get_default_precision())
719 Пустое тело функции.
```

<a id="sym-1702198"></a>

## boost::multiprecision::backends::gmp_float::gmp_float

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 721 · function

```
boost::multiprecision::backends::gmp_float::gmp_float(const gmp_float<D> & o)
```

AST · строки 721–726

```
723 Вызывает mpf_init2(this->m_data, preserve_related_precision() ? mpf_get_prec(o.data()) : multiprecision::detail::digits10_2_2(get_default_precision()))
724 Вызывает mpf_set(this->m_data, o.data())
725 Записывает в requested_precision значение preserve_related_precision() ? D : get_default_precision()
```

<a id="sym-1702199"></a>

## boost::multiprecision::backends::gmp_float::gmp_float

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 728 · function

```
boost::multiprecision::backends::gmp_float::gmp_float(gmp_float && o)
```

AST · строки 728–729

```
728 Инициализирует — : detail::gmp_float_imp<0>(static_cast<detail::gmp_float_imp<0>&&>(o)), requested_precision((this->get_default_options() != variable_precision_options::preserve_target_precision) ? o.requested_precision : get_default_precision())
729 Пустое тело функции.
```

<a id="sym-1702200"></a>

## boost::multiprecision::backends::gmp_float::gmp_float

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 730 · prototype

```
boost::multiprecision::backends::gmp_float::gmp_float(const gmp_int & o)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1703.md#sym-1702496) · [вариант 2](symbols-1703.md#sym-1702501)

<a id="sym-1702201"></a>

## boost::multiprecision::backends::gmp_float::gmp_float

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 731 · prototype

```
boost::multiprecision::backends::gmp_float::gmp_float(const gmp_rational & o)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1703.md#sym-1702497) · [вариант 2](symbols-1703.md#sym-1702502)

<a id="sym-1702202"></a>

## boost::multiprecision::backends::gmp_float::gmp_float

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 732 · function

```
boost::multiprecision::backends::gmp_float::gmp_float(const gmp_float & o,unsigned digits10)
```

AST · строки 732–736

```
732 Инициализирует — : requested_precision(digits10)
734 Вызывает mpf_init2(this->m_data, multiprecision::detail::digits10_2_2(digits10))
735 Вызывает mpf_set(this->m_data, o.data())
```

<a id="sym-1702203"></a>

## boost::multiprecision::backends::gmp_float::gmp_float

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 738 · function

```
boost::multiprecision::backends::gmp_float::gmp_float(const V & o,unsigned digits10)
```

AST · строки 738–742

```
738 Инициализирует — : requested_precision(digits10)
740 Вызывает mpf_init2(this->m_data, multiprecision::detail::digits10_2_2(digits10))
741 Записывает в *this значение o
```

<a id="sym-1702204"></a>

## boost::multiprecision::backends::gmp_float::gmp_float

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 749 · function

```
boost::multiprecision::backends::gmp_float::gmp_float(const std::basic_string_view<char,Traits> & o,unsigned digits10)
```

AST · строки 749–754

```
749 Инициализирует — : requested_precision(digits10)
751 Объявляет — using default_ops::assign_from_string_view;
752 Вызывает mpf_init2(this->m_data, multiprecision::detail::digits10_2_2(digits10))
753 Вызывает assign_from_string_view(*this, o)
```

<a id="sym-1702205"></a>

## boost::multiprecision::backends::gmp_float::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 756 · function

```
gmp_float & boost::multiprecision::backends::gmp_float::operator =(const gmp_float & o)
```

Границы Ctags · строки 756–762

```
758 Записывает в *static_cast<detail::gmp_float_imp<0>*>(this) значение static_cast<detail::gmp_float_imp<0> const&>(o)
759 Если (preserve_source_precision())
760   Записывает в requested_precision значение o.requested_precision
761 Возвращает *this
```

<a id="sym-1702206"></a>

## boost::multiprecision::backends::gmp_float::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 764 · function

```
gmp_float & boost::multiprecision::backends::gmp_float::operator =(gmp_float && o)
```

Границы Ctags · строки 764–770

```
766 Записывает в *static_cast<detail::gmp_float_imp<0>*>(this) значение static_cast<detail::gmp_float_imp<0>&&>(o)
767 Если ((this->get_default_options() != variable_precision_options::preserve_target_precision))
768   Записывает в requested_precision значение o.requested_precision
769 Возвращает *this
```

<a id="sym-1702207"></a>

## boost::multiprecision::backends::gmp_float::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 772 · function

```
gmp_float & boost::multiprecision::backends::gmp_float::operator =(const gmp_float<D> & o)
```

Границы Ctags · строки 772–786

```
774 Если (this->m_data[0]._mp_d == nullptr)
776   Вызывает mpf_init2(this->m_data, preserve_related_precision() ? mpf_get_prec(o.data()) : multiprecision::detail::digits10_2_2(get_default_precision()))
778 Иначе
778   Если (preserve_related_precision())
780     Вызывает mpf_set_prec(this->m_data, mpf_get_prec(o.data()))
782 Вызывает mpf_set(this->m_data, o.data())
783 Если (preserve_related_precision())
784   Записывает в requested_precision значение D
785 Возвращает *this
```

<a id="sym-1702208"></a>

## boost::multiprecision::backends::gmp_float::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 787 · prototype

```
gmp_float & boost::multiprecision::backends::gmp_float::operator =(const gmp_int & o)
```

Реализация для этой записи пока не установлена.

<a id="sym-1702209"></a>

## boost::multiprecision::backends::gmp_float::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 788 · prototype

```
gmp_float & boost::multiprecision::backends::gmp_float::operator =(const gmp_rational & o)
```

Реализация для этой записи пока не установлена.

<a id="sym-1702210"></a>

## boost::multiprecision::backends::gmp_float::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 789 · function

```
gmp_float & boost::multiprecision::backends::gmp_float::operator =(const mpf_t val)
```

Границы Ctags · строки 789–798

```
791 Если (this->m_data[0]._mp_d == nullptr)
793   Записывает в requested_precision значение get_default_precision()
794   Вызывает mpf_init2(this->m_data, multiprecision::detail::digits10_2_2(requested_precision))
796 Вызывает mpf_set(this->m_data, val)
797 Возвращает *this
```

<a id="sym-1702211"></a>

## boost::multiprecision::backends::gmp_float::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 799 · function

```
gmp_float & boost::multiprecision::backends::gmp_float::operator =(const mpz_t val)
```

Границы Ctags · строки 799–808

```
801 Если (this->m_data[0]._mp_d == nullptr)
803   Записывает в requested_precision значение get_default_precision()
804   Вызывает mpf_init2(this->m_data, multiprecision::detail::digits10_2_2(requested_precision))
806 Вызывает mpf_set_z(this->m_data, val)
807 Возвращает *this
```

<a id="sym-1702212"></a>

## boost::multiprecision::backends::gmp_float::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 809 · function

```
gmp_float & boost::multiprecision::backends::gmp_float::operator =(const mpq_t val)
```

Границы Ctags · строки 809–818

```
811 Если (this->m_data[0]._mp_d == nullptr)
813   Записывает в requested_precision значение get_default_precision()
814   Вызывает mpf_init2(this->m_data, multiprecision::detail::digits10_2_2(requested_precision))
816 Вызывает mpf_set_q(this->m_data, val)
817 Возвращает *this
```

<a id="sym-1702213"></a>

## boost::multiprecision::backends::gmp_float::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 820 · function

```
std::enable_if<std::is_assignable<detail::gmp_float_imp<0>,V>::value,gmp_float &>::type boost::multiprecision::backends::gmp_float::operator =(const V & v)
```

AST · строки 820–830

```
822 Объявляет — constexpr unsigned d10 = std::is_floating_point<V>::value ? std::numeric_limits<V>::digits10 : std::numeric_limits<V>::digits10 ? 1 + std::numeric_limits<V>::digits10 : 1 + boost::multiprecision::detail::digits2_2_10(std::numeric_limits<V>::digits);
826 Если ((thread_default_variable_precision_options() >= variable_precision_options::preserve_all_precision) && (precision() < d10))
827   Вызывает this->precision(d10)
828 Записывает в *static_cast<detail::gmp_float_imp<0>*>(this) значение v
829 Возвращает *this
```

<a id="sym-1702214"></a>

## boost::multiprecision::backends::gmp_float::default_precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 831 · function

```
unsigned boost::multiprecision::backends::gmp_float::default_precision()
```

Возвращает результат get_global_default_precision без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 831–834

```
833 Возвращает get_global_default_precision()
```

<a id="sym-1702215"></a>

## boost::multiprecision::backends::gmp_float::default_precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 835 · function

```
void boost::multiprecision::backends::gmp_float::default_precision(unsigned v)
```

AST · строки 835–838

```
837 Записывает в get_global_default_precision() значение v
```

<a id="sym-1702216"></a>

## boost::multiprecision::backends::gmp_float::thread_default_precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 839 · function

```
unsigned boost::multiprecision::backends::gmp_float::thread_default_precision()
```

Возвращает результат get_default_precision без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 839–842

```
841 Возвращает get_default_precision()
```

<a id="sym-1702217"></a>

## boost::multiprecision::backends::gmp_float::thread_default_precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 843 · function

```
void boost::multiprecision::backends::gmp_float::thread_default_precision(unsigned v)
```

AST · строки 843–846

```
845 Записывает в get_default_precision() значение v
```

<a id="sym-1702218"></a>

## boost::multiprecision::backends::gmp_float::precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 847 · function

```
unsigned boost::multiprecision::backends::gmp_float::precision() const
```

AST · строки 847–850

```
849 Возвращает requested_precision
```

<a id="sym-1702219"></a>

## boost::multiprecision::backends::gmp_float::precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 851 · function

```
void boost::multiprecision::backends::gmp_float::precision(unsigned digits10)
```

AST · строки 851–855

```
853 Записывает в requested_precision значение digits10
854 Вызывает mpf_set_prec(this->m_data, multiprecision::detail::digits10_2_2(requested_precision))
```

<a id="sym-1702220"></a>

## boost::multiprecision::backends::gmp_float::default_variable_precision_options

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 859 · function

```
variable_precision_options boost::multiprecision::backends::gmp_float::default_variable_precision_options()
```

Возвращает результат get_global_default_options без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 859–862

```
861 Возвращает get_global_default_options()
```

<a id="sym-1702221"></a>

## boost::multiprecision::backends::gmp_float::thread_default_variable_precision_options

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 863 · function

```
variable_precision_options boost::multiprecision::backends::gmp_float::thread_default_variable_precision_options()
```

Возвращает результат get_default_options без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 863–866

```
865 Возвращает get_default_options()
```

<a id="sym-1702222"></a>

## boost::multiprecision::backends::gmp_float::default_variable_precision_options

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 867 · function

```
void boost::multiprecision::backends::gmp_float::default_variable_precision_options(variable_precision_options opts)
```

AST · строки 867–870

```
869 Записывает в get_global_default_options() значение opts
```

<a id="sym-1702223"></a>

## boost::multiprecision::backends::gmp_float::thread_default_variable_precision_options

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 871 · function

```
void boost::multiprecision::backends::gmp_float::thread_default_variable_precision_options(variable_precision_options opts)
```

AST · строки 871–874

```
873 Записывает в get_default_options() значение opts
```

<a id="sym-1702224"></a>

## boost::multiprecision::backends::gmp_float::preserve_source_precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 875 · function

```
bool boost::multiprecision::backends::gmp_float::preserve_source_precision()
```

AST · строки 875–878

```
877 Возвращает get_default_options() >= variable_precision_options::preserve_source_precision
```

<a id="sym-1702225"></a>

## boost::multiprecision::backends::gmp_float::preserve_related_precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 879 · function

```
bool boost::multiprecision::backends::gmp_float::preserve_related_precision()
```

AST · строки 879–882

```
881 Возвращает get_default_options() >= variable_precision_options::preserve_related_precision
```

<a id="sym-1702226"></a>

## boost::multiprecision::backends::gmp_float::preserve_all_precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 883 · function

```
bool boost::multiprecision::backends::gmp_float::preserve_all_precision()
```

AST · строки 883–886

```
885 Возвращает get_default_options() >= variable_precision_options::preserve_all_precision
```

<a id="sym-1702227"></a>

## boost::multiprecision::backends::gmp_float::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 890 · function

```
void boost::multiprecision::backends::gmp_float::swap(gmp_float & o)
```

AST · строки 890–894

```
892 Вызывает std::swap(requested_precision, o.requested_precision)
893 Вызывает gmp_float_imp<0>::swap(o)
```

<a id="sym-1702228"></a>

## boost::multiprecision::backends::eval_eq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 898 · function

```
std::enable_if<boost::multiprecision::detail::is_arithmetic<T>::value,bool>::type boost::multiprecision::backends::eval_eq(const gmp_float<digits10> & a,const T & b)
```

AST · строки 898–901

```
900 Возвращает a.compare(b) == 0
```

<a id="sym-1702229"></a>

## boost::multiprecision::backends::eval_lt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 903 · function

```
std::enable_if<boost::multiprecision::detail::is_arithmetic<T>::value,bool>::type boost::multiprecision::backends::eval_lt(const gmp_float<digits10> & a,const T & b)
```

AST · строки 903–906

```
905 Возвращает a.compare(b) < 0
```

<a id="sym-1702230"></a>

## boost::multiprecision::backends::eval_gt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 908 · function

```
std::enable_if<boost::multiprecision::detail::is_arithmetic<T>::value,bool>::type boost::multiprecision::backends::eval_gt(const gmp_float<digits10> & a,const T & b)
```

AST · строки 908–911

```
910 Возвращает a.compare(b) > 0
```

<a id="sym-1702231"></a>

## boost::multiprecision::backends::eval_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 914 · function

```
void boost::multiprecision::backends::eval_add(gmp_float<D1> & result,const gmp_float<D2> & o)
```

AST · строки 914–917

```
916 Вызывает mpf_add(result.data(), result.data(), o.data())
```

<a id="sym-1702232"></a>

## boost::multiprecision::backends::eval_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 919 · function

```
void boost::multiprecision::backends::eval_subtract(gmp_float<D1> & result,const gmp_float<D2> & o)
```

AST · строки 919–922

```
921 Вызывает mpf_sub(result.data(), result.data(), o.data())
```

<a id="sym-1702233"></a>

## boost::multiprecision::backends::eval_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 924 · function

```
void boost::multiprecision::backends::eval_multiply(gmp_float<D1> & result,const gmp_float<D2> & o)
```

AST · строки 924–927

```
926 Вызывает mpf_mul(result.data(), result.data(), o.data())
```

<a id="sym-1702234"></a>

## boost::multiprecision::backends::eval_is_zero

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 929 · function

```
bool boost::multiprecision::backends::eval_is_zero(const gmp_float<digits10> & val)
```

AST · строки 929–932

```
931 Возвращает mpf_sgn(val.data()) == 0
```

<a id="sym-1702235"></a>

## boost::multiprecision::backends::eval_divide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 934 · function

```
void boost::multiprecision::backends::eval_divide(gmp_float<D1> & result,const gmp_float<D2> & o)
```

AST · строки 934–939

```
936 Если (eval_is_zero(o))
937   Вызывает BOOST_MP_THROW_EXCEPTION(std::overflow_error("Division by zero."))
938 Вызывает mpf_div(result.data(), result.data(), o.data())
```

<a id="sym-1702236"></a>

## boost::multiprecision::backends::eval_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 941 · function

```
void boost::multiprecision::backends::eval_add(gmp_float<digits10> & result,unsigned long i)
```

AST · строки 941–944

```
943 Вызывает mpf_add_ui(result.data(), result.data(), i)
```

<a id="sym-1702237"></a>

## boost::multiprecision::backends::eval_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 946 · function

```
void boost::multiprecision::backends::eval_subtract(gmp_float<digits10> & result,unsigned long i)
```

AST · строки 946–949

```
948 Вызывает mpf_sub_ui(result.data(), result.data(), i)
```

<a id="sym-1702238"></a>

## boost::multiprecision::backends::eval_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 951 · function

```
void boost::multiprecision::backends::eval_multiply(gmp_float<digits10> & result,unsigned long i)
```

AST · строки 951–954

```
953 Вызывает mpf_mul_ui(result.data(), result.data(), i)
```

<a id="sym-1702239"></a>

## boost::multiprecision::backends::eval_divide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 956 · function

```
void boost::multiprecision::backends::eval_divide(gmp_float<digits10> & result,unsigned long i)
```

AST · строки 956–961

```
958 Если (i == 0)
959   Вызывает BOOST_MP_THROW_EXCEPTION(std::overflow_error("Division by zero."))
960 Вызывает mpf_div_ui(result.data(), result.data(), i)
```

<a id="sym-1702240"></a>

## boost::multiprecision::backends::eval_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 963 · function

```
void boost::multiprecision::backends::eval_add(gmp_float<digits10> & result,long i)
```

AST · строки 963–971

```
965 Операция — using local_uint_type = typename boost::multiprecision::detail::make_unsigned<long>::type;
967 Если (i > 0)
968   Вызывает mpf_add_ui(result.data(), result.data(), static_cast<local_uint_type>(i))
969 Иначе
969   Если (i < 0)
970     Вызывает mpf_sub_ui(result.data(), result.data(), static_cast<local_uint_type>(-i))
```

<a id="sym-1702241"></a>

## boost::multiprecision::backends::eval_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 973 · function

```
void boost::multiprecision::backends::eval_subtract(gmp_float<digits10> & result,long i)
```

AST · строки 973–981

```
975 Операция — using local_uint_type = typename boost::multiprecision::detail::make_unsigned<long>::type;
977 Если (i > 0)
978   Вызывает mpf_sub_ui(result.data(), result.data(), static_cast<local_uint_type>(i))
979 Иначе
979   Если (i < 0)
980     Вызывает mpf_add_ui(result.data(), result.data(), static_cast<local_uint_type>(-i))
```

<a id="sym-1702242"></a>

## boost::multiprecision::backends::eval_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 983 · function

```
void boost::multiprecision::backends::eval_multiply(gmp_float<digits10> & result,long i)
```

AST · строки 983–991

```
985 Операция — using local_uint_type = typename boost::multiprecision::detail::make_unsigned<long>::type;
987 Вызывает mpf_mul_ui(result.data(), result.data(), static_cast<local_uint_type>(boost::multiprecision::detail::unsigned_abs(i)))
989 Если (i < 0)
990   Вызывает mpf_neg(result.data(), result.data())
```

<a id="sym-1702243"></a>

## boost::multiprecision::backends::eval_divide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 993 · function

```
void boost::multiprecision::backends::eval_divide(gmp_float<digits10> & result,long i)
```

AST · строки 993–1004

```
995 Если (i == 0)
996   Вызывает BOOST_MP_THROW_EXCEPTION(std::overflow_error("Division by zero."))
998 Операция — using local_uint_type = typename boost::multiprecision::detail::make_unsigned<long>::type;
1000 Вызывает mpf_div_ui(result.data(), result.data(), static_cast<local_uint_type>(boost::multiprecision::detail::unsigned_abs(i)))
1002 Если (i < 0)
1003   Вызывает mpf_neg(result.data(), result.data())
```

<a id="sym-1702244"></a>

## boost::multiprecision::backends::eval_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1009 · function

```
void boost::multiprecision::backends::eval_add(gmp_float<D1> & a,const gmp_float<D2> & x,const gmp_float<D3> & y)
```

AST · строки 1009–1012

```
1011 Вызывает mpf_add(a.data(), x.data(), y.data())
```

<a id="sym-1702245"></a>

## boost::multiprecision::backends::eval_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1014 · function

```
void boost::multiprecision::backends::eval_add(gmp_float<D1> & a,const gmp_float<D2> & x,unsigned long y)
```

AST · строки 1014–1017

```
1016 Вызывает mpf_add_ui(a.data(), x.data(), y)
```

<a id="sym-1702246"></a>

## boost::multiprecision::backends::eval_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1019 · function

```
void boost::multiprecision::backends::eval_add(gmp_float<D1> & a,const gmp_float<D2> & x,long y)
```

AST · строки 1019–1025

```
1021 Если (y < 0)
1022   Вызывает mpf_sub_ui(a.data(), x.data(), boost::multiprecision::detail::unsigned_abs(y))
1023 Иначе
1024   Вызывает mpf_add_ui(a.data(), x.data(), y)
```

<a id="sym-1702247"></a>

## boost::multiprecision::backends::eval_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1027 · function

```
void boost::multiprecision::backends::eval_add(gmp_float<D1> & a,unsigned long x,const gmp_float<D2> & y)
```

AST · строки 1027–1030

```
1029 Вызывает mpf_add_ui(a.data(), y.data(), x)
```

<a id="sym-1702248"></a>

## boost::multiprecision::backends::eval_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1032 · function

```
void boost::multiprecision::backends::eval_add(gmp_float<D1> & a,long x,const gmp_float<D2> & y)
```

AST · строки 1032–1043

```
1034 Операция — using local_uint_type = typename boost::multiprecision::detail::make_unsigned<long>::type;
1036 Если (x < 0)
1038   Вызывает mpf_ui_sub(a.data(), static_cast<local_uint_type>(-x), y.data())
1039   Вызывает mpf_neg(a.data(), a.data())
1041 Иначе
1042   Вызывает mpf_add_ui(a.data(), y.data(), static_cast<local_uint_type>(x))
```

<a id="sym-1702249"></a>

## boost::multiprecision::backends::eval_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1045 · function

```
void boost::multiprecision::backends::eval_subtract(gmp_float<D1> & a,const gmp_float<D2> & x,const gmp_float<D3> & y)
```

AST · строки 1045–1048

```
1047 Вызывает mpf_sub(a.data(), x.data(), y.data())
```

<a id="sym-1702250"></a>

## boost::multiprecision::backends::eval_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1050 · function

```
void boost::multiprecision::backends::eval_subtract(gmp_float<D1> & a,const gmp_float<D2> & x,unsigned long y)
```

AST · строки 1050–1053

```
1052 Вызывает mpf_sub_ui(a.data(), x.data(), y)
```

<a id="sym-1702251"></a>

## boost::multiprecision::backends::eval_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1055 · function

```
void boost::multiprecision::backends::eval_subtract(gmp_float<D1> & a,const gmp_float<D2> & x,long y)
```

AST · строки 1055–1063

```
1057 Операция — using local_uint_type = typename boost::multiprecision::detail::make_unsigned<long>::type;
1059 Если (y < 0)
1060   Вызывает mpf_add_ui(a.data(), x.data(), static_cast<local_uint_type>(-y))
1061 Иначе
1062   Вызывает mpf_sub_ui(a.data(), x.data(), static_cast<local_uint_type>(y))
```

<a id="sym-1702252"></a>

## boost::multiprecision::backends::eval_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1065 · function

```
void boost::multiprecision::backends::eval_subtract(gmp_float<D1> & a,unsigned long x,const gmp_float<D2> & y)
```

AST · строки 1065–1068

```
1067 Вызывает mpf_ui_sub(a.data(), x, y.data())
```

<a id="sym-1702253"></a>

## boost::multiprecision::backends::eval_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1070 · function

```
void boost::multiprecision::backends::eval_subtract(gmp_float<D1> & a,long x,const gmp_float<D2> & y)
```

AST · строки 1070–1081

```
1072 Операция — using local_uint_type = typename boost::multiprecision::detail::make_unsigned<long>::type;
1074 Если (x < 0)
1076   Вызывает mpf_add_ui(a.data(), y.data(), static_cast<local_uint_type>(-x))
1077   Вызывает mpf_neg(a.data(), a.data())
1079 Иначе
1080   Вызывает mpf_ui_sub(a.data(), static_cast<local_uint_type>(x), y.data())
```

<a id="sym-1702254"></a>

## boost::multiprecision::backends::eval_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1084 · function

```
void boost::multiprecision::backends::eval_multiply(gmp_float<D1> & a,const gmp_float<D2> & x,const gmp_float<D3> & y)
```

AST · строки 1084–1087

```
1086 Вызывает mpf_mul(a.data(), x.data(), y.data())
```

<a id="sym-1702255"></a>

## boost::multiprecision::backends::eval_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1089 · function

```
void boost::multiprecision::backends::eval_multiply(gmp_float<D1> & a,const gmp_float<D2> & x,unsigned long y)
```

AST · строки 1089–1092

```
1091 Вызывает mpf_mul_ui(a.data(), x.data(), y)
```

<a id="sym-1702256"></a>

## boost::multiprecision::backends::eval_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1094 · function

```
void boost::multiprecision::backends::eval_multiply(gmp_float<D1> & a,const gmp_float<D2> & x,long y)
```

AST · строки 1094–1105

```
1096 Операция — using local_uint_type = typename boost::multiprecision::detail::make_unsigned<long>::type;
1098 Если (y < 0)
1100   Вызывает mpf_mul_ui(a.data(), x.data(), static_cast<local_uint_type>(-y))
1101   Вызывает a.negate()
1103 Иначе
1104   Вызывает mpf_mul_ui(a.data(), x.data(), static_cast<local_uint_type>(y))
```

<a id="sym-1702257"></a>

## boost::multiprecision::backends::eval_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1107 · function

```
void boost::multiprecision::backends::eval_multiply(gmp_float<D1> & a,unsigned long x,const gmp_float<D2> & y)
```

AST · строки 1107–1110

```
1109 Вызывает mpf_mul_ui(a.data(), y.data(), x)
```

<a id="sym-1702258"></a>

## boost::multiprecision::backends::eval_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1112 · function

```
void boost::multiprecision::backends::eval_multiply(gmp_float<D1> & a,long x,const gmp_float<D2> & y)
```

AST · строки 1112–1123

```
1114 Операция — using local_uint_type = typename boost::multiprecision::detail::make_unsigned<long>::type;
1116 Если (x < 0)
1118   Вызывает mpf_mul_ui(a.data(), y.data(), static_cast<local_uint_type>(-x))
1119   Вызывает mpf_neg(a.data(), a.data())
1121 Иначе
1122   Вызывает mpf_mul_ui(a.data(), y.data(), static_cast<local_uint_type>(x))
```

<a id="sym-1702259"></a>

## boost::multiprecision::backends::eval_divide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1126 · function

```
void boost::multiprecision::backends::eval_divide(gmp_float<D1> & a,const gmp_float<D2> & x,const gmp_float<D3> & y)
```

AST · строки 1126–1131

```
1128 Если (eval_is_zero(y))
1129   Вызывает BOOST_MP_THROW_EXCEPTION(std::overflow_error("Division by zero."))
1130 Вызывает mpf_div(a.data(), x.data(), y.data())
```

<a id="sym-1702260"></a>

## boost::multiprecision::backends::eval_divide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1133 · function

```
void boost::multiprecision::backends::eval_divide(gmp_float<D1> & a,const gmp_float<D2> & x,unsigned long y)
```

AST · строки 1133–1138

```
1135 Если (y == 0)
1136   Вызывает BOOST_MP_THROW_EXCEPTION(std::overflow_error("Division by zero."))
1137 Вызывает mpf_div_ui(a.data(), x.data(), y)
```

<a id="sym-1702261"></a>

## boost::multiprecision::backends::eval_divide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1140 · function

```
void boost::multiprecision::backends::eval_divide(gmp_float<D1> & a,const gmp_float<D2> & x,long y)
```

AST · строки 1140–1154

```
1142 Если (y == 0)
1143   Вызывает BOOST_MP_THROW_EXCEPTION(std::overflow_error("Division by zero."))
1145 Операция — using local_uint_type = typename boost::multiprecision::detail::make_unsigned<long>::type;
1147 Если (y < 0)
1149   Вызывает mpf_div_ui(a.data(), x.data(), static_cast<local_uint_type>(-y))
1150   Вызывает a.negate()
1152 Иначе
1153   Вызывает mpf_div_ui(a.data(), x.data(), static_cast<local_uint_type>(y))
```

<a id="sym-1702262"></a>

## boost::multiprecision::backends::eval_divide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1156 · function

```
void boost::multiprecision::backends::eval_divide(gmp_float<D1> & a,unsigned long x,const gmp_float<D2> & y)
```

AST · строки 1156–1161

```
1158 Если (eval_is_zero(y))
1159   Вызывает BOOST_MP_THROW_EXCEPTION(std::overflow_error("Division by zero."))
1160 Вызывает mpf_ui_div(a.data(), x, y.data())
```

<a id="sym-1702263"></a>

## boost::multiprecision::backends::eval_divide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1163 · function

```
void boost::multiprecision::backends::eval_divide(gmp_float<D1> & a,long x,const gmp_float<D2> & y)
```

AST · строки 1163–1178

```
1165 Если (eval_is_zero(y))
1166   Вызывает BOOST_MP_THROW_EXCEPTION(std::overflow_error("Division by zero."))
1167 Если (x < 0)
1169   Вызывает mpf_ui_div(a.data(), boost::multiprecision::detail::unsigned_abs(x), y.data())
1170   Вызывает mpf_neg(a.data(), a.data())
1172 Иначе
1174   Операция — using local_uint_type = typename boost::multiprecision::detail::make_unsigned<long>::type;
1176   Вызывает mpf_ui_div(a.data(), static_cast<local_uint_type>(x), y.data())
```

<a id="sym-1702264"></a>

## boost::multiprecision::backends::eval_get_sign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1181 · function

```
int boost::multiprecision::backends::eval_get_sign(const gmp_float<digits10> & val)
```

AST · строки 1181–1184

```
1183 Возвращает mpf_sgn(val.data())
```

<a id="sym-1702265"></a>

## boost::multiprecision::backends::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1187 · function

```
void boost::multiprecision::backends::eval_convert_to(unsigned long * result,const gmp_float<digits10> & val)
```

AST · строки 1187–1193

```
1189 Если (0 == mpf_fits_ulong_p(val.data()))
1190   Записывает в *result значение (std::numeric_limits<unsigned long>::max)()
1191 Иначе
1192   Записывает в *result значение static_cast<unsigned long>(mpf_get_ui(val.data()))
```

<a id="sym-1702266"></a>

## boost::multiprecision::backends::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1195 · function

```
void boost::multiprecision::backends::eval_convert_to(long * result,const gmp_float<digits10> & val)
```

AST · строки 1195–1204

```
1197 Если (0 == mpf_fits_slong_p(val.data()))
1199   Записывает в *result значение (std::numeric_limits<long>::max)()
1200   Обновляет *result операцией *= с mpf_sgn(val.data())
1202 Иначе
1203   Записывает в *result значение static_cast<long>(mpf_get_si(val.data()))
```

<a id="sym-1702267"></a>

## boost::multiprecision::backends::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1207 · function

```
void boost::multiprecision::backends::eval_convert_to(long double * result,const gmp_float<digits10> & val)
```

AST · строки 1207–1231

```
1209 Объявляет — mp_exp_t exp = 0;
1211 Объявляет — detail::gmp_char_ptr val_char_ptr {mpf_get_str(nullptr, &exp, 10, LDBL_DIG, val.data())};
1213 Объявляет — auto temp_string = std::string(val_char_ptr.get());
1214 Если (exp > 0 && static_cast<std::size_t>(exp) < temp_string.size())
1216   Если (temp_string.front() == '-')
1218     Операция — ++exp
1221   Вызывает temp_string.insert(static_cast<std::size_t>(exp), static_cast<std::size_t>(1u), '.')
1224 Записывает в *result значение std::strtold(temp_string.c_str(), nullptr)
1226 Если ((temp_string.size() == 2ul && *result < 0.0l) || (static_cast<std::size_t>(exp) > temp_string.size()))
1229   Обновляет *result операцией *= с std::pow(10l, exp-1)
```

<a id="sym-1702268"></a>

## boost::multiprecision::backends::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1234 · function

```
void boost::multiprecision::backends::eval_convert_to(double * result,const gmp_float<digits10> & val)
```

AST · строки 1234–1237

```
1236 Записывает в *result значение mpf_get_d(val.data())
```

<a id="sym-1702269"></a>

## boost::multiprecision::backends::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1240 · function

```
void boost::multiprecision::backends::eval_convert_to(long long * result,const gmp_float<digits10> & val)
```

AST · строки 1240–1273

```
1242 Объявляет — gmp_float<digits10> t(val);
1243 Если (eval_get_sign(t) < 0)
1244   Вызывает t.negate()
1246 Объявляет — long digits = std::numeric_limits<long long>::digits - std::numeric_limits<long>::digits;
1248 Если (digits > 0)
1249   Вызывает mpf_div_2exp(t.data(), t.data(), digits)
1251 Если (!mpf_fits_slong_p(t.data()))
1253   Если (eval_get_sign(val) < 0)
1254     Записывает в *result значение (std::numeric_limits<long long>::min)()
1255   Иначе
1256     Записывает в *result значение (std::numeric_limits<long long>::max)()
1257   Завершает вызов без значения
1258 Операция — ;
1260 Записывает в *result значение mpf_get_si(t.data())
1261 Цикл с условием — while (digits > 0)
1263   Обновляет *result операцией <<= с digits
1264   Обновляет digits операцией -= с std::numeric_limits<unsigned long>::digits
1265   Вызывает mpf_mul_2exp(t.data(), t.data(), digits >= 0 ? std::numeric_limits<unsigned long>::digits : std::numeric_limits<unsigned long>::digits + digits)
1266   Объявляет — unsigned long l = static_cast<unsigned long>(mpf_get_ui(t.data()));
1267   Если (digits < 0)
1268     Обновляет l операцией >>= с -digits
1269   Обновляет *result операцией |= с l
1271 Если (eval_get_sign(val) < 0)
1272   Записывает в *result значение -*result
```

<a id="sym-1702270"></a>

## boost::multiprecision::backends::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1275 · function

```
void boost::multiprecision::backends::eval_convert_to(unsigned long long * result,const gmp_float<digits10> & val)
```

AST · строки 1275–1301

```
1277 Объявляет — gmp_float<digits10> t(val);
1279 Объявляет — long digits = std::numeric_limits<long long>::digits - std::numeric_limits<long>::digits;
1281 Если (digits > 0)
1282   Вызывает mpf_div_2exp(t.data(), t.data(), digits)
1284 Если (!mpf_fits_ulong_p(t.data()))
1286   Записывает в *result значение (std::numeric_limits<long long>::max)()
1287   Завершает вызов без значения
1290 Записывает в *result значение mpf_get_ui(t.data())
1291 Цикл с условием — while (digits > 0)
1293   Обновляет *result операцией <<= с digits
1294   Обновляет digits операцией -= с std::numeric_limits<unsigned long>::digits
1295   Вызывает mpf_mul_2exp(t.data(), t.data(), digits >= 0 ? std::numeric_limits<unsigned long>::digits : std::numeric_limits<unsigned long>::digits + digits)
1296   Объявляет — unsigned long l = static_cast<unsigned long>(mpf_get_ui(t.data()));
1297   Если (digits < 0)
1298     Обновляет l операцией >>= с -digits
1299   Обновляет *result операцией |= с l
```

<a id="sym-1702271"></a>

## boost::multiprecision::backends::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1307 · function

```
void boost::multiprecision::backends::eval_convert_to(float128_type * result,const gmp_float<digits10> & val)
```

AST · строки 1307–1310

```
1309 Записывает в *result значение float128_procs::strtoflt128(val.str(0, std::ios_base::scientific).c_str(), nullptr)
```

<a id="sym-1702272"></a>

## boost::multiprecision::backends::eval_sqrt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1318 · function

```
void boost::multiprecision::backends::eval_sqrt(gmp_float<Digits10> & result,const gmp_float<Digits10> & val)
```

AST · строки 1318–1321

```
1320 Вызывает mpf_sqrt(result.data(), val.data())
```

<a id="sym-1702273"></a>

## boost::multiprecision::backends::eval_abs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1324 · function

```
void boost::multiprecision::backends::eval_abs(gmp_float<Digits10> & result,const gmp_float<Digits10> & val)
```

AST · строки 1324–1327

```
1326 Вызывает mpf_abs(result.data(), val.data())
```

<a id="sym-1702274"></a>

## boost::multiprecision::backends::eval_fabs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1330 · function

```
void boost::multiprecision::backends::eval_fabs(gmp_float<Digits10> & result,const gmp_float<Digits10> & val)
```

AST · строки 1330–1333

```
1332 Вызывает mpf_abs(result.data(), val.data())
```

<a id="sym-1702275"></a>

## boost::multiprecision::backends::eval_ceil

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1335 · function

```
void boost::multiprecision::backends::eval_ceil(gmp_float<Digits10> & result,const gmp_float<Digits10> & val)
```

AST · строки 1335–1338

```
1337 Вызывает mpf_ceil(result.data(), val.data())
```

<a id="sym-1702276"></a>

## boost::multiprecision::backends::eval_floor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1340 · function

```
void boost::multiprecision::backends::eval_floor(gmp_float<Digits10> & result,const gmp_float<Digits10> & val)
```

AST · строки 1340–1343

```
1342 Вызывает mpf_floor(result.data(), val.data())
```

<a id="sym-1702277"></a>

## boost::multiprecision::backends::eval_trunc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1345 · function

```
void boost::multiprecision::backends::eval_trunc(gmp_float<Digits10> & result,const gmp_float<Digits10> & val)
```

AST · строки 1345–1348

```
1347 Вызывает mpf_trunc(result.data(), val.data())
```

<a id="sym-1702278"></a>

## boost::multiprecision::backends::eval_ldexp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1350 · function

```
void boost::multiprecision::backends::eval_ldexp(gmp_float<Digits10> & result,const gmp_float<Digits10> & val,long e)
```

AST · строки 1350–1358

```
1352 Если (e > 0)
1353   Вызывает mpf_mul_2exp(result.data(), val.data(), static_cast<mp_bitcnt_t>(e))
1354 Иначе
1354   Если (e < 0)
1355     Вызывает mpf_div_2exp(result.data(), val.data(), static_cast<mp_bitcnt_t>(-e))
1356   Иначе
1357     Записывает в result значение val
```

<a id="sym-1702279"></a>

## boost::multiprecision::backends::eval_frexp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1360 · function

```
void boost::multiprecision::backends::eval_frexp(gmp_float<Digits10> & result,const gmp_float<Digits10> & val,int * e)
```

AST · строки 1360–1371

```
1362 Ветка препроцессора — #if (BOOST_MP_MPIR_VERSION >= 20600) && (BOOST_MP_MPIR_VERSION < 30000)
1363   Объявляет — mpir_si v;
1364   Вызывает mpf_get_d_2exp(&v, val.data())
1365   Ветка препроцессора — #else
1366     Объявляет — long v;
1367     Вызывает mpf_get_d_2exp(&v, val.data())
1369 Записывает в *e значение static_cast<int>(v)
1370 Вызывает eval_ldexp(result, val, -v)
```

<a id="sym-1702280"></a>

## boost::multiprecision::backends::eval_frexp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1373 · function

```
void boost::multiprecision::backends::eval_frexp(gmp_float<Digits10> & result,const gmp_float<Digits10> & val,long * e)
```

AST · строки 1373–1384

```
1375 Ветка препроцессора — #if (BOOST_MP_MPIR_VERSION >= 20600) && (BOOST_MP_MPIR_VERSION < 30000)
1376   Объявляет — mpir_si v;
1377   Вызывает mpf_get_d_2exp(&v, val.data())
1378   Записывает в *e значение v
1379   Вызывает eval_ldexp(result, val, -v)
1380   Ветка препроцессора — #else
1381     Вызывает mpf_get_d_2exp(e, val.data())
1382     Вызывает eval_ldexp(result, val, -*e)
```

<a id="sym-1702281"></a>

## boost::multiprecision::backends::hash_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1387 · function

```
std::size_t boost::multiprecision::backends::hash_value(const gmp_float<Digits10> & val)
```

AST · строки 1387–1394

```
1389 Объявляет — std::size_t result = 0;
1390 Цикл — for (int i = 0; i < std::abs(val.data()[0]._mp_size); ++i)
1391   Вызывает boost::multiprecision::detail::hash_combine(result, val.data()[0]._mp_d[i])
1392 Вызывает boost::multiprecision::detail::hash_combine(result, val.data()[0]._mp_exp, val.data()[0]._mp_size)
1393 Возвращает result
```

<a id="sym-1702282"></a>

## boost::multiprecision::backends::gmp_int::gmp_int

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1407 · function

```
boost::multiprecision::backends::gmp_int::gmp_int()
```

Передаёт управление mpz_init с аргументами this->m_data. Сам вызов записан как отдельная инструкция.

AST · строки 1407–1410

```
1409 Вызывает mpz_init(this->m_data)
```

<a id="sym-1702283"></a>

## boost::multiprecision::backends::gmp_int::gmp_int

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1411 · function

```
boost::multiprecision::backends::gmp_int::gmp_int(const gmp_int & o)
```

AST · строки 1411–1417

```
1413 Если (o.m_data[0]._mp_d)
1414   Вызывает mpz_init_set(m_data, o.m_data)
1415 Иначе
1416   Вызывает mpz_init(this->m_data)
```

<a id="sym-1702284"></a>

## boost::multiprecision::backends::gmp_int::gmp_int

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1419 · function

```
boost::multiprecision::backends::gmp_int::gmp_int(gmp_int && o)
```

AST · строки 1419–1423

```
1421 Записывает в m_data[0] значение o.m_data[0]
1422 Записывает в o.m_data[0]._mp_d значение nullptr
```

<a id="sym-1702285"></a>

## boost::multiprecision::backends::gmp_int::gmp_int

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1424 · function

```
boost::multiprecision::backends::gmp_int::gmp_int(const mpf_t val)
```

AST · строки 1424–1428

```
1426 Вызывает mpz_init(this->m_data)
1427 Вызывает mpz_set_f(this->m_data, val)
```

<a id="sym-1702286"></a>

## boost::multiprecision::backends::gmp_int::gmp_int

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1429 · function

```
boost::multiprecision::backends::gmp_int::gmp_int(const mpz_t val)
```

Передаёт управление mpz_init_set с аргументами this->m_data, val. Сам вызов записан как отдельная инструкция.

AST · строки 1429–1432

```
1431 Вызывает mpz_init_set(this->m_data, val)
```

<a id="sym-1702287"></a>

## boost::multiprecision::backends::gmp_int::gmp_int

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1433 · function

```
boost::multiprecision::backends::gmp_int::gmp_int(long i)
```

Передаёт управление mpz_init_set_si с аргументами this->m_data, i. Сам вызов записан как отдельная инструкция.

AST · строки 1433–1436

```
1435 Вызывает mpz_init_set_si(this->m_data, i)
```

<a id="sym-1702288"></a>

## boost::multiprecision::backends::gmp_int::gmp_int

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1437 · function

```
boost::multiprecision::backends::gmp_int::gmp_int(unsigned long i)
```

Передаёт управление mpz_init_set_ui с аргументами this->m_data, i. Сам вызов записан как отдельная инструкция.

AST · строки 1437–1440

```
1439 Вызывает mpz_init_set_ui(this->m_data, i)
```

<a id="sym-1702289"></a>

## boost::multiprecision::backends::gmp_int::gmp_int

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1441 · function

```
boost::multiprecision::backends::gmp_int::gmp_int(const mpq_t val)
```

AST · строки 1441–1445

```
1443 Вызывает mpz_init(this->m_data)
1444 Вызывает mpz_set_q(this->m_data, val)
```

<a id="sym-1702290"></a>

## boost::multiprecision::backends::gmp_int::gmp_int

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1447 · function

```
boost::multiprecision::backends::gmp_int::gmp_int(const gmp_float<Digits10> & o)
```

AST · строки 1447–1451

```
1449 Вызывает mpz_init(this->m_data)
1450 Вызывает mpz_set_f(this->m_data, o.data())
```

<a id="sym-1702291"></a>

## boost::multiprecision::backends::gmp_int::gmp_int

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1452 · prototype

```
boost::multiprecision::backends::gmp_int::gmp_int(const gmp_rational & o)
```

[Разбор связанной реализации](symbols-1703.md#sym-1702505)

<a id="sym-1702292"></a>

## boost::multiprecision::backends::gmp_int::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1453 · function

```
gmp_int & boost::multiprecision::backends::gmp_int::operator =(const gmp_int & o)
```

Границы Ctags · строки 1453–1459

```
1455 Если (m_data[0]._mp_d == nullptr)
1456   Вызывает mpz_init(this->m_data)
1457 Вызывает mpz_set(m_data, o.m_data)
1458 Возвращает *this
```

<a id="sym-1702293"></a>

## boost::multiprecision::backends::gmp_int::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1461 · function

```
gmp_int & boost::multiprecision::backends::gmp_int::operator =(gmp_int && o)
```

Границы Ctags · строки 1461–1465

```
1463 Вызывает mpz_swap(m_data, o.m_data)
1464 Возвращает *this
```

<a id="sym-1702294"></a>

## boost::multiprecision::backends::gmp_int::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1468 · function

```
gmp_int & boost::multiprecision::backends::gmp_int::operator =(unsigned long long i)
```

Границы Ctags · строки 1468–1472

```
1470 Записывает в *this значение static_cast<unsigned long>(i)
1471 Возвращает *this
```

<a id="sym-1702295"></a>

## boost::multiprecision::backends::gmp_int::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1474 · function

```
gmp_int & boost::multiprecision::backends::gmp_int::operator =(unsigned long long i)
```

Границы Ctags · строки 1474–1494

```
1476 Если (m_data[0]._mp_d == nullptr)
1477   Вызывает mpz_init(this->m_data)
1478 Объявляет — unsigned long long mask = ((((1uLL << (std::numeric_limits<unsigned long>::digits - 1)) - 1) << 1) | 1uLL);
1479 Объявляет — unsigned shift = 0;
1480 Объявляет — mpz_t t;
1481 Вызывает mpz_set_ui(m_data, 0)
1482 Вызывает mpz_init_set_ui(t, 0)
1483 Цикл с условием — while (i)
1485   Вызывает mpz_set_ui(t, static_cast<unsigned long>(i & mask))
1486   Если (shift)
1487     Вызывает mpz_mul_2exp(t, t, shift)
1488   Вызывает mpz_add(m_data, m_data, t)
1489   Обновляет shift операцией += с std::numeric_limits<unsigned long>::digits
1490   Обновляет i операцией >>= с std::numeric_limits<unsigned long>::digits
1492 Вызывает mpz_clear(t)
1493 Возвращает *this
```

<a id="sym-1702296"></a>

## boost::multiprecision::backends::gmp_int::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1496 · function

```
gmp_int & boost::multiprecision::backends::gmp_int::operator =(long long i)
```

Границы Ctags · строки 1496–1505

```
1498 Если (m_data[0]._mp_d == nullptr)
1499   Вызывает mpz_init(this->m_data)
1500 Объявляет — bool neg = i < 0;
1501 Записывает в *this значение boost::multiprecision::detail::unsigned_abs(i)
1502 Если (neg)
1503   Вызывает mpz_neg(m_data, m_data)
1504 Возвращает *this
```

<a id="sym-1702297"></a>

## boost::multiprecision::backends::gmp_int::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1508 · function

```
gmp_int & boost::multiprecision::backends::gmp_int::operator =(uint128_type i)
```

Границы Ctags · строки 1508–1528

```
1510 Если (m_data[0]._mp_d == nullptr)
1511   Вызывает mpz_init(this->m_data)
1512 Объявляет — uint128_type mask = ((((1uLL << (std::numeric_limits<unsigned long>::digits - 1)) - 1) << 1) | 1uLL);
1513 Объявляет — unsigned shift = 0;
1514 Объявляет — mpz_t t;
1515 Вызывает mpz_set_ui(m_data, 0)
1516 Вызывает mpz_init_set_ui(t, 0)
1517 Цикл с условием — while (i)
1519   Вызывает mpz_set_ui(t, static_cast<unsigned long>(i & mask))
1520   Если (shift)
1521     Вызывает mpz_mul_2exp(t, t, shift)
1522   Вызывает mpz_add(m_data, m_data, t)
1523   Обновляет shift операцией += с std::numeric_limits<unsigned long>::digits
1524   Обновляет i операцией >>= с std::numeric_limits<unsigned long>::digits
1526 Вызывает mpz_clear(t)
1527 Возвращает *this
```

<a id="sym-1702298"></a>

## boost::multiprecision::backends::gmp_int::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1529 · function

```
gmp_int & boost::multiprecision::backends::gmp_int::operator =(int128_type i)
```

Границы Ctags · строки 1529–1538

```
1531 Если (m_data[0]._mp_d == nullptr)
1532   Вызывает mpz_init(this->m_data)
1533 Объявляет — bool neg = i < 0;
1534 Записывает в *this значение boost::multiprecision::detail::unsigned_abs(i)
1535 Если (neg)
1536   Вызывает mpz_neg(m_data, m_data)
1537 Возвращает *this
```

<a id="sym-1702299"></a>

## boost::multiprecision::backends::gmp_int::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1540 · function

```
gmp_int & boost::multiprecision::backends::gmp_int::operator =(unsigned long i)
```

Границы Ctags · строки 1540–1546

```
1542 Если (m_data[0]._mp_d == nullptr)
1543   Вызывает mpz_init(this->m_data)
1544 Вызывает mpz_set_ui(m_data, i)
1545 Возвращает *this
```

<a id="sym-1702300"></a>

## boost::multiprecision::backends::gmp_int::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1547 · function

```
gmp_int & boost::multiprecision::backends::gmp_int::operator =(long i)
```

Границы Ctags · строки 1547–1553

```
1549 Если (m_data[0]._mp_d == nullptr)
1550   Вызывает mpz_init(this->m_data)
1551 Вызывает mpz_set_si(m_data, i)
1552 Возвращает *this
```

<a id="sym-1702301"></a>

## boost::multiprecision::backends::gmp_int::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1554 · function

```
gmp_int & boost::multiprecision::backends::gmp_int::operator =(double d)
```

Границы Ctags · строки 1554–1560

```
1556 Если (m_data[0]._mp_d == nullptr)
1557   Вызывает mpz_init(this->m_data)
1558 Вызывает mpz_set_d(m_data, d)
1559 Возвращает *this
```

<a id="sym-1702302"></a>

## boost::multiprecision::backends::gmp_int::assign_float

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1562 · function

```
gmp_int & boost::multiprecision::backends::gmp_int::assign_float(F a)
```

Границы Ctags с фрагментами · строки 1562–1610

```
1564 Объявляет — BOOST_MP_FLOAT128_USING using std::floor;
1564 Объявляет — using std::frexp;
1564 Объявляет — using std::ldexp;
1566 Если (m_data[0]._mp_d == nullptr)
1567   Вызывает mpz_init(this->m_data)
1569 Если (a == 0)
1571   Вызывает mpz_set_si(m_data, 0)
1572   Возвращает *this
1575 Если (a == 1)
1577   Вызывает mpz_set_si(m_data, 1)
1578   Возвращает *this
1581 Вызывает BOOST_MP_ASSERT(!BOOST_MP_ISINF(a))
1582 Вызывает BOOST_MP_ASSERT(!BOOST_MP_ISNAN(a))
1584 Объявляет — int e;
1585 Объявляет — F f, term;
1586 Вызывает mpz_set_ui(m_data, 0u)
1588 Записывает в f значение frexp(a, &e)
1590 Объявляет — constexpr int shift = std::numeric_limits<int>::digits - 1;
1592 Цикл с условием — while (f != static_cast<F>(0.0f))
1595   Записывает в f значение ldexp(f, shift)
1596   Записывает в term значение floor(f)
1597   Обновляет e операцией -= с shift
1598   Вызывает mpz_mul_2exp(m_data, m_data, shift)
1599   Если (term > 0)
1600     Вызывает mpz_add_ui(m_data, m_data, static_cast<unsigned>(term))
1601   Иначе
1602     Вызывает mpz_sub_ui(m_data, m_data, static_cast<unsigned>(-term))
1603   Обновляет f операцией -= с term
1605 Если (e > 0)
1606   Вызывает mpz_mul_2exp(m_data, m_data, static_cast<mp_bitcnt_t>(e))
1607 Иначе
1607   Если (e < 0)
1608     Вызывает mpz_div_2exp(m_data, m_data, static_cast<mp_bitcnt_t>(-e))
1609 Возвращает *this
```

<a id="sym-1702303"></a>

## boost::multiprecision::backends::gmp_int::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1611 · function

```
gmp_int & boost::multiprecision::backends::gmp_int::operator =(long double a)
```

Возвращает результат assign_float с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1611–1614

```
1613 Возвращает assign_float(a)
```

<a id="sym-1702304"></a>

## boost::multiprecision::backends::gmp_int::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1615 · function

```
gmp_int & boost::multiprecision::backends::gmp_int::operator =(const char * s)
```

Границы Ctags · строки 1615–1643

```
1617 Если (m_data[0]._mp_d == nullptr)
1618   Вызывает mpz_init(this->m_data)
1619 Объявляет — std::size_t n = s ? std::strlen(s) : 0;
1620 Объявляет — int radix = 10;
1621 Если (n && (*s == '0'))
1623   Если ((n > 1) && ((s[1] == 'x') || (s[1] == 'X')))
1625     Записывает в radix значение 16
1626     Обновляет s операцией += с 2
1627     Обновляет n операцией -= с 2
1629   Иначе
1631     Записывает в radix значение 8
1632     Обновляет n операцией -= с 1
1635 Если (n)
1637   Если (0 != mpz_set_str(m_data, s, radix))
1638     Вызывает BOOST_MP_THROW_EXCEPTION(std::runtime_error(std::string("The string \"") + s + std::string("\"could not be interpreted as a valid integer.")))
1640 Иначе
1641   Вызывает mpz_set_ui(m_data, 0)
1642 Возвращает *this
```

<a id="sym-1702305"></a>

## boost::multiprecision::backends::gmp_int::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1645 · function

```
gmp_int & boost::multiprecision::backends::gmp_int::operator =(float128_type a)
```

Возвращает результат assign_float с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1645–1648

```
1647 Возвращает assign_float(a)
```

<a id="sym-1702306"></a>

## boost::multiprecision::backends::gmp_int::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1650 · function

```
gmp_int & boost::multiprecision::backends::gmp_int::operator =(const mpf_t val)
```

Границы Ctags · строки 1650–1656

```
1652 Если (m_data[0]._mp_d == nullptr)
1653   Вызывает mpz_init(this->m_data)
1654 Вызывает mpz_set_f(this->m_data, val)
1655 Возвращает *this
```

<a id="sym-1702307"></a>

## boost::multiprecision::backends::gmp_int::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1657 · function

```
gmp_int & boost::multiprecision::backends::gmp_int::operator =(const mpz_t val)
```

Границы Ctags · строки 1657–1663

```
1659 Если (m_data[0]._mp_d == nullptr)
1660   Вызывает mpz_init(this->m_data)
1661 Вызывает mpz_set(this->m_data, val)
1662 Возвращает *this
```

<a id="sym-1702308"></a>

## boost::multiprecision::backends::gmp_int::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1664 · function

```
gmp_int & boost::multiprecision::backends::gmp_int::operator =(const mpq_t val)
```

Границы Ctags · строки 1664–1670

```
1666 Если (m_data[0]._mp_d == nullptr)
1667   Вызывает mpz_init(this->m_data)
1668 Вызывает mpz_set_q(this->m_data, val)
1669 Возвращает *this
```

<a id="sym-1702309"></a>

## boost::multiprecision::backends::gmp_int::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1672 · function

```
gmp_int & boost::multiprecision::backends::gmp_int::operator =(const gmp_float<Digits10> & o)
```

Границы Ctags · строки 1672–1678

```
1674 Если (m_data[0]._mp_d == nullptr)
1675   Вызывает mpz_init(this->m_data)
1676 Вызывает mpz_set_f(this->m_data, o.data())
1677 Возвращает *this
```

<a id="sym-1702310"></a>

## boost::multiprecision::backends::gmp_int::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1679 · prototype

```
gmp_int & boost::multiprecision::backends::gmp_int::operator =(const gmp_rational & o)
```

[Разбор связанной реализации](symbols-1703.md#sym-1702506)

<a id="sym-1702311"></a>

## boost::multiprecision::backends::gmp_int::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1680 · function

```
void boost::multiprecision::backends::gmp_int::swap(gmp_int & o)
```

Передаёт управление mpz_swap с аргументами m_data, o.m_data. Сам вызов записан как отдельная инструкция.

AST · строки 1680–1683

```
1682 Вызывает mpz_swap(m_data, o.m_data)
```

<a id="sym-1702312"></a>

## boost::multiprecision::backends::gmp_int::str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1684 · function

```
std::string boost::multiprecision::backends::gmp_int::str(std::streamsize,std::ios_base::fmtflags f) const
```

AST · строки 1684–1718

```
1686 Вызывает BOOST_MP_ASSERT(m_data[0]._mp_d)
1688 Объявляет — int base = 10;
1689 Если ((f & std::ios_base::oct) == std::ios_base::oct)
1690   Записывает в base значение 8
1691 Иначе
1691   Если ((f & std::ios_base::hex) == std::ios_base::hex)
1692     Записывает в base значение 16
1696 Если ((base != 10) && (mpz_sgn(m_data) < 0))
1697   Вызывает BOOST_MP_THROW_EXCEPTION(std::runtime_error("Formatted output in bases 8 or 16 is only available for positive numbers"))
1698 Объявляет — void* (*alloc_func_ptr)(size_t);
1699 Объявляет — void* (*realloc_func_ptr)(void*, size_t, size_t);
1700 Объявляет — void (*free_func_ptr)(void*, size_t);
1701 Объявляет — const char* ps = mpz_get_str(nullptr, base, m_data);
1702 Объявляет — std::string s = ps;
1703 Вызывает mp_get_memory_functions(&alloc_func_ptr, &realloc_func_ptr, &free_func_ptr)
1704 Вызывает (*free_func_ptr)((void*)ps, std::strlen(ps) + 1)
1705 Если (f & std::ios_base::uppercase)
1706   Цикл — for (size_t i = 0; i < s.length(); ++i)
1707     Записывает в s[i] значение static_cast<char>(std::toupper(s[i]))
1708 Если ((base != 10) && (f & std::ios_base::showbase))
1710   Объявляет — int pos = s[0] == '-' ? 1 : 0;
1711   Объявляет — const char* pp = base == 8 ? "0" : (f & std::ios_base::uppercase) ? "0X" : "0x";
1712   Вызывает s.insert(static_cast<std::string::size_type>(pos), pp)
1714 Если ((f & std::ios_base::showpos) && (s[0] != '-'))
1715   Вызывает s.insert(static_cast<std::string::size_type>(0), 1, '+')
1717 Возвращает s
```

<a id="sym-1702313"></a>

## boost::multiprecision::backends::gmp_int::~gmp_int

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1719 · function

```
boost::multiprecision::backends::gmp_int::~gmp_int()
```

AST · строки 1719–1723

```
1721 Если (m_data[0]._mp_d)
1722   Вызывает mpz_clear(m_data)
```

<a id="sym-1702314"></a>

## boost::multiprecision::backends::gmp_int::negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1724 · function

```
void boost::multiprecision::backends::gmp_int::negate()
```

AST · строки 1724–1728

```
1726 Вызывает BOOST_MP_ASSERT(m_data[0]._mp_d)
1727 Вызывает mpz_neg(m_data, m_data)
```

<a id="sym-1702315"></a>

## boost::multiprecision::backends::gmp_int::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1729 · function

```
int boost::multiprecision::backends::gmp_int::compare(const gmp_int & o) const
```

AST · строки 1729–1733

```
1731 Вызывает BOOST_MP_ASSERT(m_data[0]._mp_d && o.m_data[0]._mp_d)
1732 Возвращает mpz_cmp(m_data, o.m_data)
```

<a id="sym-1702316"></a>

## boost::multiprecision::backends::gmp_int::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1734 · function

```
int boost::multiprecision::backends::gmp_int::compare(long i) const
```

AST · строки 1734–1738

```
1736 Вызывает BOOST_MP_ASSERT(m_data[0]._mp_d)
1737 Возвращает mpz_cmp_si(m_data, i)
```

<a id="sym-1702317"></a>

## boost::multiprecision::backends::gmp_int::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1739 · function

```
int boost::multiprecision::backends::gmp_int::compare(unsigned long i) const
```

AST · строки 1739–1743

```
1741 Вызывает BOOST_MP_ASSERT(m_data[0]._mp_d)
1742 Возвращает mpz_cmp_ui(m_data, i)
```

<a id="sym-1702318"></a>

## boost::multiprecision::backends::gmp_int::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1745 · function

```
int boost::multiprecision::backends::gmp_int::compare(V v) const
```

AST · строки 1745–1750

```
1747 Объявляет — gmp_int d;
1748 Записывает в d значение v
1749 Возвращает compare(d)
```

<a id="sym-1702319"></a>

## boost::multiprecision::backends::gmp_int::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1751 · function

```
mpz_t & boost::multiprecision::backends::gmp_int::data()
```

Границы Ctags · строки 1751–1755

```
1753 Вызывает BOOST_MP_ASSERT(m_data[0]._mp_d)
1754 Возвращает m_data
```

<a id="sym-1702320"></a>

## boost::multiprecision::backends::gmp_int::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1756 · function

```
const mpz_t & boost::multiprecision::backends::gmp_int::data() const
```

Границы Ctags · строки 1756–1760

```
1758 Вызывает BOOST_MP_ASSERT(m_data[0]._mp_d)
1759 Возвращает m_data
```

<a id="sym-1702321"></a>

## boost::multiprecision::backends::eval_eq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1767 · function

```
std::enable_if<boost::multiprecision::detail::is_arithmetic<T>::value,bool>::type boost::multiprecision::backends::eval_eq(const gmp_int & a,const T & b)
```

AST · строки 1767–1770

```
1769 Возвращает a.compare(b) == 0
```

<a id="sym-1702322"></a>

## boost::multiprecision::backends::eval_lt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1772 · function

```
std::enable_if<boost::multiprecision::detail::is_arithmetic<T>::value,bool>::type boost::multiprecision::backends::eval_lt(const gmp_int & a,const T & b)
```

AST · строки 1772–1775

```
1774 Возвращает a.compare(b) < 0
```

<a id="sym-1702323"></a>

## boost::multiprecision::backends::eval_gt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1777 · function

```
std::enable_if<boost::multiprecision::detail::is_arithmetic<T>::value,bool>::type boost::multiprecision::backends::eval_gt(const gmp_int & a,const T & b)
```

AST · строки 1777–1780

```
1779 Возвращает a.compare(b) > 0
```

<a id="sym-1702324"></a>

## boost::multiprecision::backends::eval_is_zero

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1782 · function

```
bool boost::multiprecision::backends::eval_is_zero(const gmp_int & val)
```

AST · строки 1782–1785

```
1784 Возвращает mpz_sgn(val.data()) == 0
```

<a id="sym-1702325"></a>

## boost::multiprecision::backends::eval_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1786 · function

```
void boost::multiprecision::backends::eval_add(gmp_int & t,const gmp_int & o)
```

AST · строки 1786–1789

```
1788 Вызывает mpz_add(t.data(), t.data(), o.data())
```

<a id="sym-1702326"></a>

## boost::multiprecision::backends::eval_multiply_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1790 · function

```
void boost::multiprecision::backends::eval_multiply_add(gmp_int & t,const gmp_int & a,const gmp_int & b)
```

AST · строки 1790–1793

```
1792 Вызывает mpz_addmul(t.data(), a.data(), b.data())
```

<a id="sym-1702327"></a>

## boost::multiprecision::backends::eval_multiply_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1794 · function

```
void boost::multiprecision::backends::eval_multiply_subtract(gmp_int & t,const gmp_int & a,const gmp_int & b)
```

AST · строки 1794–1797

```
1796 Вызывает mpz_submul(t.data(), a.data(), b.data())
```

<a id="sym-1702328"></a>

## boost::multiprecision::backends::eval_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1798 · function

```
void boost::multiprecision::backends::eval_subtract(gmp_int & t,const gmp_int & o)
```

AST · строки 1798–1801

```
1800 Вызывает mpz_sub(t.data(), t.data(), o.data())
```

<a id="sym-1702329"></a>

## boost::multiprecision::backends::eval_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1802 · function

```
void boost::multiprecision::backends::eval_multiply(gmp_int & t,const gmp_int & o)
```

AST · строки 1802–1805

```
1804 Вызывает mpz_mul(t.data(), t.data(), o.data())
```

<a id="sym-1702330"></a>

## boost::multiprecision::backends::eval_divide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1806 · function

```
void boost::multiprecision::backends::eval_divide(gmp_int & t,const gmp_int & o)
```

AST · строки 1806–1811

```
1808 Если (eval_is_zero(o))
1809   Вызывает BOOST_MP_THROW_EXCEPTION(std::overflow_error("Division by zero."))
1810 Вызывает mpz_tdiv_q(t.data(), t.data(), o.data())
```

<a id="sym-1702331"></a>

## boost::multiprecision::backends::eval_modulus

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1812 · function

```
void boost::multiprecision::backends::eval_modulus(gmp_int & t,const gmp_int & o)
```

AST · строки 1812–1815

```
1814 Вызывает mpz_tdiv_r(t.data(), t.data(), o.data())
```

<a id="sym-1702332"></a>

## boost::multiprecision::backends::eval_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1816 · function

```
void boost::multiprecision::backends::eval_add(gmp_int & t,unsigned long i)
```

AST · строки 1816–1819

```
1818 Вызывает mpz_add_ui(t.data(), t.data(), i)
```

<a id="sym-1702333"></a>

## boost::multiprecision::backends::eval_multiply_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1820 · function

```
void boost::multiprecision::backends::eval_multiply_add(gmp_int & t,const gmp_int & a,unsigned long i)
```

AST · строки 1820–1823

```
1822 Вызывает mpz_addmul_ui(t.data(), a.data(), i)
```

<a id="sym-1702334"></a>

## boost::multiprecision::backends::eval_multiply_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1824 · function

```
void boost::multiprecision::backends::eval_multiply_subtract(gmp_int & t,const gmp_int & a,unsigned long i)
```

AST · строки 1824–1827

```
1826 Вызывает mpz_submul_ui(t.data(), a.data(), i)
```

<a id="sym-1702335"></a>

## boost::multiprecision::backends::eval_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1828 · function

```
void boost::multiprecision::backends::eval_subtract(gmp_int & t,unsigned long i)
```

AST · строки 1828–1831

```
1830 Вызывает mpz_sub_ui(t.data(), t.data(), i)
```

<a id="sym-1702336"></a>

## boost::multiprecision::backends::eval_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1832 · function

```
void boost::multiprecision::backends::eval_multiply(gmp_int & t,unsigned long i)
```

AST · строки 1832–1835

```
1834 Вызывает mpz_mul_ui(t.data(), t.data(), i)
```

<a id="sym-1702337"></a>

## boost::multiprecision::backends::eval_modulus

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1836 · function

```
void boost::multiprecision::backends::eval_modulus(gmp_int & t,unsigned long i)
```

AST · строки 1836–1839

```
1838 Вызывает mpz_tdiv_r_ui(t.data(), t.data(), i)
```

<a id="sym-1702338"></a>

## boost::multiprecision::backends::eval_divide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1840 · function

```
void boost::multiprecision::backends::eval_divide(gmp_int & t,unsigned long i)
```

AST · строки 1840–1845

```
1842 Если (i == 0)
1843   Вызывает BOOST_MP_THROW_EXCEPTION(std::overflow_error("Division by zero."))
1844 Вызывает mpz_tdiv_q_ui(t.data(), t.data(), i)
```

<a id="sym-1702339"></a>

## boost::multiprecision::backends::eval_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1846 · function

```
void boost::multiprecision::backends::eval_add(gmp_int & t,long i)
```

AST · строки 1846–1854

```
1848 Операция — using local_uint_type = typename boost::multiprecision::detail::make_unsigned<long>::type;
1850 Если (i > 0)
1851   Вызывает mpz_add_ui(t.data(), t.data(), static_cast<local_uint_type>(i))
1852 Иначе
1852   Если (i < 0)
1853     Вызывает mpz_sub_ui(t.data(), t.data(), static_cast<local_uint_type>(-i))
```

<a id="sym-1702340"></a>

## boost::multiprecision::backends::eval_multiply_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1855 · function

```
void boost::multiprecision::backends::eval_multiply_add(gmp_int & t,const gmp_int & a,long i)
```

AST · строки 1855–1863

```
1857 Операция — using local_uint_type = typename boost::multiprecision::detail::make_unsigned<long>::type;
1859 Если (i > 0)
1860   Вызывает mpz_addmul_ui(t.data(), a.data(), static_cast<local_uint_type>(i))
1861 Иначе
1862   Вызывает mpz_submul_ui(t.data(), a.data(), static_cast<local_uint_type>(-i))
```

<a id="sym-1702341"></a>

## boost::multiprecision::backends::eval_multiply_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1864 · function

```
void boost::multiprecision::backends::eval_multiply_subtract(gmp_int & t,const gmp_int & a,long i)
```

AST · строки 1864–1872

```
1866 Операция — using local_uint_type = typename boost::multiprecision::detail::make_unsigned<long>::type;
1868 Если (i > 0)
1869   Вызывает mpz_submul_ui(t.data(), a.data(), static_cast<local_uint_type>(i))
1870 Иначе
1871   Вызывает mpz_addmul_ui(t.data(), a.data(), static_cast<local_uint_type>(-i))
```

<a id="sym-1702342"></a>

## boost::multiprecision::backends::eval_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1873 · function

```
void boost::multiprecision::backends::eval_subtract(gmp_int & t,long i)
```

AST · строки 1873–1881

```
1875 Операция — using local_uint_type = typename boost::multiprecision::detail::make_unsigned<long>::type;
1877 Если (i > 0)
1878   Вызывает mpz_sub_ui(t.data(), t.data(), static_cast<local_uint_type>(i))
1879 Иначе
1879   Если (i < 0)
1880     Вызывает mpz_add_ui(t.data(), t.data(), static_cast<local_uint_type>(-i))
```

<a id="sym-1702343"></a>

## boost::multiprecision::backends::eval_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1882 · function

```
void boost::multiprecision::backends::eval_multiply(gmp_int & t,long i)
```

AST · строки 1882–1890

```
1884 Операция — using local_uint_type = typename boost::multiprecision::detail::make_unsigned<long>::type;
1886 Вызывает mpz_mul_ui(t.data(), t.data(), static_cast<local_uint_type>(boost::multiprecision::detail::unsigned_abs(i)))
1888 Если (i < 0)
1889   Вызывает mpz_neg(t.data(), t.data())
```

<a id="sym-1702344"></a>

## boost::multiprecision::backends::eval_modulus

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1891 · function

```
void boost::multiprecision::backends::eval_modulus(gmp_int & t,long i)
```

AST · строки 1891–1896

```
1893 Операция — using local_uint_type = typename boost::multiprecision::detail::make_unsigned<long>::type;
1895 Вызывает mpz_tdiv_r_ui(t.data(), t.data(), static_cast<local_uint_type>(boost::multiprecision::detail::unsigned_abs(i)))
```

<a id="sym-1702345"></a>

## boost::multiprecision::backends::eval_divide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1897 · function

```
void boost::multiprecision::backends::eval_divide(gmp_int & t,long i)
```

AST · строки 1897–1908

```
1899 Если (i == 0)
1900   Вызывает BOOST_MP_THROW_EXCEPTION(std::overflow_error("Division by zero."))
1902 Операция — using local_uint_type = typename boost::multiprecision::detail::make_unsigned<long>::type;
1904 Вызывает mpz_tdiv_q_ui(t.data(), t.data(), static_cast<local_uint_type>(boost::multiprecision::detail::unsigned_abs(i)))
1906 Если (i < 0)
1907   Вызывает mpz_neg(t.data(), t.data())
```

<a id="sym-1702346"></a>

## boost::multiprecision::backends::eval_left_shift

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1910 · function

```
void boost::multiprecision::backends::eval_left_shift(gmp_int & t,UI i)
```

AST · строки 1910–1913

```
1912 Вызывает mpz_mul_2exp(t.data(), t.data(), static_cast<unsigned long>(i))
```

<a id="sym-1702347"></a>

## boost::multiprecision::backends::eval_right_shift

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1915 · function

```
void boost::multiprecision::backends::eval_right_shift(gmp_int & t,UI i)
```

AST · строки 1915–1918

```
1917 Вызывает mpz_fdiv_q_2exp(t.data(), t.data(), static_cast<unsigned long>(i))
```

<a id="sym-1702348"></a>

## boost::multiprecision::backends::eval_left_shift

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1920 · function

```
void boost::multiprecision::backends::eval_left_shift(gmp_int & t,const gmp_int & v,UI i)
```

AST · строки 1920–1923

```
1922 Вызывает mpz_mul_2exp(t.data(), v.data(), static_cast<unsigned long>(i))
```

<a id="sym-1702349"></a>

## boost::multiprecision::backends::eval_right_shift

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1925 · function

```
void boost::multiprecision::backends::eval_right_shift(gmp_int & t,const gmp_int & v,UI i)
```

AST · строки 1925–1928

```
1927 Вызывает mpz_fdiv_q_2exp(t.data(), v.data(), static_cast<unsigned long>(i))
```

<a id="sym-1702350"></a>

## boost::multiprecision::backends::eval_bitwise_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1930 · function

```
void boost::multiprecision::backends::eval_bitwise_and(gmp_int & result,const gmp_int & v)
```

AST · строки 1930–1933

```
1932 Вызывает mpz_and(result.data(), result.data(), v.data())
```

<a id="sym-1702351"></a>

## boost::multiprecision::backends::eval_bitwise_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1935 · function

```
void boost::multiprecision::backends::eval_bitwise_or(gmp_int & result,const gmp_int & v)
```

AST · строки 1935–1938

```
1937 Вызывает mpz_ior(result.data(), result.data(), v.data())
```

<a id="sym-1702352"></a>

## boost::multiprecision::backends::eval_bitwise_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1940 · function

```
void boost::multiprecision::backends::eval_bitwise_xor(gmp_int & result,const gmp_int & v)
```

AST · строки 1940–1943

```
1942 Вызывает mpz_xor(result.data(), result.data(), v.data())
```

<a id="sym-1702353"></a>

## boost::multiprecision::backends::eval_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1945 · function

```
void boost::multiprecision::backends::eval_add(gmp_int & t,const gmp_int & p,const gmp_int & o)
```

AST · строки 1945–1948

```
1947 Вызывает mpz_add(t.data(), p.data(), o.data())
```

<a id="sym-1702354"></a>

## boost::multiprecision::backends::eval_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1949 · function

```
void boost::multiprecision::backends::eval_subtract(gmp_int & t,const gmp_int & p,const gmp_int & o)
```

AST · строки 1949–1952

```
1951 Вызывает mpz_sub(t.data(), p.data(), o.data())
```

<a id="sym-1702355"></a>

## boost::multiprecision::backends::eval_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1953 · function

```
void boost::multiprecision::backends::eval_multiply(gmp_int & t,const gmp_int & p,const gmp_int & o)
```

AST · строки 1953–1956

```
1955 Вызывает mpz_mul(t.data(), p.data(), o.data())
```

<a id="sym-1702356"></a>

## boost::multiprecision::backends::eval_divide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1957 · function

```
void boost::multiprecision::backends::eval_divide(gmp_int & t,const gmp_int & p,const gmp_int & o)
```

AST · строки 1957–1962

```
1959 Если (eval_is_zero(o))
1960   Вызывает BOOST_MP_THROW_EXCEPTION(std::overflow_error("Division by zero."))
1961 Вызывает mpz_tdiv_q(t.data(), p.data(), o.data())
```

<a id="sym-1702357"></a>

## boost::multiprecision::backends::eval_modulus

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1963 · function

```
void boost::multiprecision::backends::eval_modulus(gmp_int & t,const gmp_int & p,const gmp_int & o)
```

AST · строки 1963–1966

```
1965 Вызывает mpz_tdiv_r(t.data(), p.data(), o.data())
```

<a id="sym-1702358"></a>

## boost::multiprecision::backends::eval_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1967 · function

```
void boost::multiprecision::backends::eval_add(gmp_int & t,const gmp_int & p,unsigned long i)
```

AST · строки 1967–1970

```
1969 Вызывает mpz_add_ui(t.data(), p.data(), i)
```

<a id="sym-1702359"></a>

## boost::multiprecision::backends::eval_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1971 · function

```
void boost::multiprecision::backends::eval_subtract(gmp_int & t,const gmp_int & p,unsigned long i)
```

AST · строки 1971–1974

```
1973 Вызывает mpz_sub_ui(t.data(), p.data(), i)
```

<a id="sym-1702360"></a>

## boost::multiprecision::backends::eval_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1975 · function

```
void boost::multiprecision::backends::eval_multiply(gmp_int & t,const gmp_int & p,unsigned long i)
```

AST · строки 1975–1978

```
1977 Вызывает mpz_mul_ui(t.data(), p.data(), i)
```

<a id="sym-1702361"></a>

## boost::multiprecision::backends::eval_modulus

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1979 · function

```
void boost::multiprecision::backends::eval_modulus(gmp_int & t,const gmp_int & p,unsigned long i)
```

AST · строки 1979–1982

```
1981 Вызывает mpz_tdiv_r_ui(t.data(), p.data(), i)
```

<a id="sym-1702362"></a>

## boost::multiprecision::backends::eval_divide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1983 · function

```
void boost::multiprecision::backends::eval_divide(gmp_int & t,const gmp_int & p,unsigned long i)
```

AST · строки 1983–1988

```
1985 Если (i == 0)
1986   Вызывает BOOST_MP_THROW_EXCEPTION(std::overflow_error("Division by zero."))
1987 Вызывает mpz_tdiv_q_ui(t.data(), p.data(), i)
```

<a id="sym-1702363"></a>

## boost::multiprecision::backends::eval_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1989 · function

```
void boost::multiprecision::backends::eval_add(gmp_int & t,const gmp_int & p,long i)
```

AST · строки 1989–1997

```
1991 Операция — using local_uint_type = typename boost::multiprecision::detail::make_unsigned<long>::type;
1993 Если (i > 0)
1994   Вызывает mpz_add_ui(t.data(), p.data(), static_cast<local_uint_type>(i))
1995 Иначе
1996   Вызывает mpz_sub_ui(t.data(), p.data(), static_cast<local_uint_type>(-i))
```

<a id="sym-1702364"></a>

## boost::multiprecision::backends::eval_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 1998 · function

```
void boost::multiprecision::backends::eval_subtract(gmp_int & t,const gmp_int & p,long i)
```

AST · строки 1998–2006

```
2000 Операция — using local_uint_type = typename boost::multiprecision::detail::make_unsigned<long>::type;
2002 Если (i > 0)
2003   Вызывает mpz_sub_ui(t.data(), p.data(), static_cast<local_uint_type>(i))
2004 Иначе
2005   Вызывает mpz_add_ui(t.data(), p.data(), static_cast<local_uint_type>(-i))
```

<a id="sym-1702365"></a>

## boost::multiprecision::backends::eval_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2007 · function

```
void boost::multiprecision::backends::eval_multiply(gmp_int & t,const gmp_int & p,long i)
```

AST · строки 2007–2012

```
2009 Вызывает mpz_mul_ui(t.data(), p.data(), boost::multiprecision::detail::unsigned_abs(i))
2010 Если (i < 0)
2011   Вызывает mpz_neg(t.data(), t.data())
```

<a id="sym-1702366"></a>

## boost::multiprecision::backends::eval_modulus

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2013 · function

```
void boost::multiprecision::backends::eval_modulus(gmp_int & t,const gmp_int & p,long i)
```

AST · строки 2013–2016

```
2015 Вызывает mpz_tdiv_r_ui(t.data(), p.data(), boost::multiprecision::detail::unsigned_abs(i))
```

<a id="sym-1702367"></a>

## boost::multiprecision::backends::eval_divide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2017 · function

```
void boost::multiprecision::backends::eval_divide(gmp_int & t,const gmp_int & p,long i)
```

AST · строки 2017–2024

```
2019 Если (i == 0)
2020   Вызывает BOOST_MP_THROW_EXCEPTION(std::overflow_error("Division by zero."))
2021 Вызывает mpz_tdiv_q_ui(t.data(), p.data(), boost::multiprecision::detail::unsigned_abs(i))
2022 Если (i < 0)
2023   Вызывает mpz_neg(t.data(), t.data())
```

<a id="sym-1702368"></a>

## boost::multiprecision::backends::eval_bitwise_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2026 · function

```
void boost::multiprecision::backends::eval_bitwise_and(gmp_int & result,const gmp_int & u,const gmp_int & v)
```

AST · строки 2026–2029

```
2028 Вызывает mpz_and(result.data(), u.data(), v.data())
```

<a id="sym-1702369"></a>

## boost::multiprecision::backends::eval_bitwise_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2031 · function

```
void boost::multiprecision::backends::eval_bitwise_or(gmp_int & result,const gmp_int & u,const gmp_int & v)
```

AST · строки 2031–2034

```
2033 Вызывает mpz_ior(result.data(), u.data(), v.data())
```

<a id="sym-1702370"></a>

## boost::multiprecision::backends::eval_bitwise_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2036 · function

```
void boost::multiprecision::backends::eval_bitwise_xor(gmp_int & result,const gmp_int & u,const gmp_int & v)
```

AST · строки 2036–2039

```
2038 Вызывает mpz_xor(result.data(), u.data(), v.data())
```

<a id="sym-1702371"></a>

## boost::multiprecision::backends::eval_complement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2041 · function

```
void boost::multiprecision::backends::eval_complement(gmp_int & result,const gmp_int & u)
```

AST · строки 2041–2044

```
2043 Вызывает mpz_com(result.data(), u.data())
```

<a id="sym-1702372"></a>

## boost::multiprecision::backends::eval_get_sign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2046 · function

```
int boost::multiprecision::backends::eval_get_sign(const gmp_int & val)
```

AST · строки 2046–2049

```
2048 Возвращает mpz_sgn(val.data())
```

<a id="sym-1702373"></a>

## boost::multiprecision::backends::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2050 · function

```
void boost::multiprecision::backends::eval_convert_to(unsigned long * result,const gmp_int & val)
```

AST · строки 2050–2058

```
2052 Если (mpz_sgn(val.data()) < 0)
2054   Вызывает BOOST_MP_THROW_EXCEPTION(std::range_error("Conversion from negative integer to an unsigned type results in undefined behaviour"))
2056 Иначе
2057   Записывает в *result значение static_cast<unsigned long>(mpz_get_ui(val.data()))
```

<a id="sym-1702374"></a>

## boost::multiprecision::backends::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2059 · function

```
void boost::multiprecision::backends::eval_convert_to(long * result,const gmp_int & val)
```

AST · строки 2059–2067

```
2061 Если (0 == mpz_fits_slong_p(val.data()))
2063   Записывает в *result значение mpz_sgn(val.data()) < 0 ? (std::numeric_limits<long>::min)() : (std::numeric_limits<long>::max)()
2065 Иначе
2066   Записывает в *result значение static_cast<long>(mpz_get_si(val.data()))
```

<a id="sym-1702375"></a>

## boost::multiprecision::backends::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2068 · function

```
void boost::multiprecision::backends::eval_convert_to(long double * result,const gmp_int & val)
```

AST · строки 2068–2072

```
2070 Объявляет — detail::gmp_char_ptr val_char_ptr {mpz_get_str(nullptr, 10, val.data())};
2071 Записывает в *result значение std::strtold(val_char_ptr.get(), nullptr)
```

<a id="sym-1702376"></a>

## boost::multiprecision::backends::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2073 · function

```
void boost::multiprecision::backends::eval_convert_to(double * result,const gmp_int & val)
```

AST · строки 2073–2076

```
2075 Записывает в *result значение mpz_get_d(val.data())
```

<a id="sym-1702377"></a>

## boost::multiprecision::backends::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2078 · function

```
void boost::multiprecision::backends::eval_convert_to(unsigned long long * result,const gmp_int & val)
```

AST · строки 2078–2097

```
2080 Если (mpz_sgn(val.data()) < 0)
2082   Вызывает BOOST_MP_THROW_EXCEPTION(std::range_error("Conversion from negative integer to an unsigned type results in undefined behaviour"))
2084 Записывает в *result значение 0
2085 Объявляет — gmp_int t(val);
2086 Объявляет — unsigned parts = sizeof(unsigned long long) / sizeof(unsigned long);
2088 Цикл — for (unsigned i = 0; i < parts; ++i)
2090   Объявляет — unsigned long long part = mpz_get_ui(t.data());
2091   Если (i)
2092     Обновляет *result операцией |= с part << (i * sizeof(unsigned long) * CHAR_BIT)
2093   Иначе
2094     Записывает в *result значение part
2095   Вызывает mpz_tdiv_q_2exp(t.data(), t.data(), sizeof(unsigned long) * CHAR_BIT)
```

<a id="sym-1702378"></a>

## boost::multiprecision::backends::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2098 · function

```
void boost::multiprecision::backends::eval_convert_to(long long * result,const gmp_int & val)
```

AST · строки 2098–2131

```
2100 Объявляет — int s = mpz_sgn(val.data());
2101 Записывает в *result значение 0
2102 Объявляет — gmp_int t(val);
2103 Объявляет — unsigned parts = sizeof(unsigned long long) / sizeof(unsigned long);
2104 Объявляет — unsigned long long unsigned_result = 0;
2106 Цикл — for (unsigned i = 0; i < parts; ++i)
2108   Объявляет — unsigned long long part = mpz_get_ui(t.data());
2109   Если (i)
2110     Обновляет unsigned_result операцией |= с part << (i * sizeof(unsigned long) * CHAR_BIT)
2111   Иначе
2112     Записывает в unsigned_result значение part
2113   Вызывает mpz_tdiv_q_2exp(t.data(), t.data(), sizeof(unsigned long) * CHAR_BIT)
2118 Объявляет — bool overflow = false;
2119 Если (mpz_sgn(t.data()))
2121   Записывает в overflow значение true
2123 Если ((s > 0) && (unsigned_result > static_cast<unsigned long long>((std::numeric_limits<long long>::max)())))
2124   Записывает в overflow значение true
2125 Если ((s < 0) && (unsigned_result > 1u - static_cast<unsigned long long>((std::numeric_limits<long long>::min)() + 1)))
2126   Записывает в overflow значение true
2127 Если (overflow)
2128   Записывает в *result значение s < 0 ? (std::numeric_limits<long long>::min)() : (std::numeric_limits<long long>::max)()
2129 Иначе
2130   Записывает в *result значение s < 0 ? -static_cast<long long>(unsigned_result - 1u) - 1 : static_cast<long long>(unsigned_result)
```

<a id="sym-1702379"></a>

## boost::multiprecision::backends::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2134 · function

```
void boost::multiprecision::backends::eval_convert_to(uint128_type * result,const gmp_int & val)
```

AST · строки 2134–2153

```
2136 Если (mpz_sgn(val.data()) < 0)
2138   Вызывает BOOST_MP_THROW_EXCEPTION(std::range_error("Conversion from negative integer to an unsigned type results in undefined behaviour"))
2140 Записывает в *result значение 0
2141 Объявляет — gmp_int t(val);
2142 Объявляет — unsigned parts = sizeof(uint128_type) / sizeof(unsigned long);
2144 Цикл — for (unsigned i = 0; i < parts; ++i)
2146   Объявляет — uint128_type part = mpz_get_ui(t.data());
2147   Если (i)
2148     Обновляет *result операцией |= с part << (i * sizeof(unsigned long) * CHAR_BIT)
2149   Иначе
2150     Записывает в *result значение part
2151   Вызывает mpz_tdiv_q_2exp(t.data(), t.data(), sizeof(unsigned long) * CHAR_BIT)
```

<a id="sym-1702380"></a>

## boost::multiprecision::backends::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2154 · function

```
void boost::multiprecision::backends::eval_convert_to(int128_type * result,const gmp_int & val)
```

AST · строки 2154–2189

```
2156 Объявляет — int s = mpz_sgn(val.data());
2157 Записывает в *result значение 0
2158 Объявляет — gmp_int t(val);
2159 Объявляет — unsigned parts = sizeof(uint128_type) / sizeof(unsigned long);
2160 Объявляет — uint128_type unsigned_result = 0;
2162 Цикл — for (unsigned i = 0; i < parts; ++i)
2164   Объявляет — uint128_type part = mpz_get_ui(t.data());
2165   Если (i)
2166     Обновляет unsigned_result операцией |= с part << (i * sizeof(unsigned long) * CHAR_BIT)
2167   Иначе
2168     Записывает в unsigned_result значение part
2169   Вызывает mpz_tdiv_q_2exp(t.data(), t.data(), sizeof(unsigned long) * CHAR_BIT)
2174 Объявляет — constexpr int128_type int128_max = static_cast<int128_type>((static_cast<uint128_type>(1u) << 127) - 1);
2175 Объявляет — constexpr int128_type int128_min = static_cast<int128_type>(static_cast<int128_type>(-int128_max) -1);
2176 Объявляет — bool overflow = false;
2177 Если (mpz_sgn(t.data()))
2179   Записывает в overflow значение true
2181 Если ((s > 0) && (unsigned_result > static_cast<uint128_type>(int128_max)))
2182   Записывает в overflow значение true
2183 Если ((s < 0) && (unsigned_result > 1u - static_cast<uint128_type>(int128_min + 1)))
2184   Записывает в overflow значение true
2185 Если (overflow)
2186   Записывает в *result значение s < 0 ? int128_min : int128_max
2187 Иначе
2188   Записывает в *result значение s < 0 ? -static_cast<int128_type>(unsigned_result - 1u) - 1 : static_cast<int128_type>(unsigned_result)
```

<a id="sym-1702381"></a>

## boost::multiprecision::backends::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2192 · function

```
void boost::multiprecision::backends::eval_convert_to(int128_type * result,const gmp_float<digits10> & val)
```

AST · строки 2192–2197

```
2194 Объявляет — gmp_int i;
2195 Вызывает mpz_set_f(i.data(), val.data())
2196 Вызывает eval_convert_to(result, i)
```

<a id="sym-1702382"></a>

## boost::multiprecision::backends::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2199 · function

```
void boost::multiprecision::backends::eval_convert_to(uint128_type * result,const gmp_float<digits10> & val)
```

AST · строки 2199–2204

```
2201 Объявляет — gmp_int i;
2202 Вызывает mpz_set_f(i.data(), val.data())
2203 Вызывает eval_convert_to(result, i)
```

<a id="sym-1702383"></a>

## boost::multiprecision::backends::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2209 · function

```
void boost::multiprecision::backends::eval_convert_to(float128_type * result,const gmp_int & val)
```

AST · строки 2209–2212

```
2211 Записывает в *result значение float128_procs::strtoflt128(val.str(0, std::ios_base::fixed).c_str(), nullptr)
```

<a id="sym-1702384"></a>

## boost::multiprecision::backends::eval_abs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2215 · function

```
void boost::multiprecision::backends::eval_abs(gmp_int & result,const gmp_int & val)
```

AST · строки 2215–2218

```
2217 Вызывает mpz_abs(result.data(), val.data())
```

<a id="sym-1702385"></a>

## boost::multiprecision::backends::eval_gcd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2220 · function

```
void boost::multiprecision::backends::eval_gcd(gmp_int & result,const gmp_int & a,const gmp_int & b)
```

AST · строки 2220–2223

```
2222 Вызывает mpz_gcd(result.data(), a.data(), b.data())
```

<a id="sym-1702386"></a>

## boost::multiprecision::backends::eval_lcm

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2224 · function

```
void boost::multiprecision::backends::eval_lcm(gmp_int & result,const gmp_int & a,const gmp_int & b)
```

AST · строки 2224–2227

```
2226 Вызывает mpz_lcm(result.data(), a.data(), b.data())
```

<a id="sym-1702387"></a>

## boost::multiprecision::backends::eval_gcd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2229 · function

```
std::enable_if<(boost::multiprecision::detail::is_unsigned<I>::value && (sizeof (I)<=sizeof (unsigned long)))>::type boost::multiprecision::backends::eval_gcd(gmp_int & result,const gmp_int & a,const I b)
```

AST · строки 2229–2232

```
2231 Вызывает mpz_gcd_ui(result.data(), a.data(), b)
```

<a id="sym-1702388"></a>

## boost::multiprecision::backends::eval_lcm

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2234 · function

```
std::enable_if<(boost::multiprecision::detail::is_unsigned<I>::value && (sizeof (I)<=sizeof (unsigned long)))>::type boost::multiprecision::backends::eval_lcm(gmp_int & result,const gmp_int & a,const I b)
```

AST · строки 2234–2237

```
2236 Вызывает mpz_lcm_ui(result.data(), a.data(), b)
```

<a id="sym-1702389"></a>

## boost::multiprecision::backends::eval_gcd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2239 · function

```
std::enable_if<(boost::multiprecision::detail::is_signed<I>::value && boost::multiprecision::detail::is_integral<I>::value && (sizeof (I)<=sizeof (long)))>::type boost::multiprecision::backends::eval_gcd(gmp_int & result,const gmp_int & a,const I b)
```

AST · строки 2239–2242

```
2241 Вызывает mpz_gcd_ui(result.data(), a.data(), boost::multiprecision::detail::unsigned_abs(b))
```

<a id="sym-1702390"></a>

## boost::multiprecision::backends::eval_lcm

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2244 · function

```
boost::multiprecision::backends::eval_lcm(gmp_int & result,const gmp_int & a,const I b)
```

AST · строки 2244–2247

```
2246 Вызывает mpz_lcm_ui(result.data(), a.data(), boost::multiprecision::detail::unsigned_abs(b))
```

<a id="sym-1702391"></a>

## boost::multiprecision::backends::eval_integer_sqrt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2249 · function

```
void boost::multiprecision::backends::eval_integer_sqrt(gmp_int & s,gmp_int & r,const gmp_int & x)
```

AST · строки 2249–2252

```
2251 Вызывает mpz_sqrtrem(s.data(), r.data(), x.data())
```

<a id="sym-1702392"></a>

## boost::multiprecision::backends::eval_lsb

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2254 · function

```
std::size_t boost::multiprecision::backends::eval_lsb(const gmp_int & val)
```

AST · строки 2254–2266

```
2256 Объявляет — int c = eval_get_sign(val);
2257 Если (c == 0)
2259   Вызывает BOOST_MP_THROW_EXCEPTION(std::domain_error("No bits were set in the operand."))
2261 Если (c < 0)
2263   Вызывает BOOST_MP_THROW_EXCEPTION(std::domain_error("Testing individual bits in negative values is not supported - results are undefined."))
2265 Возвращает static_cast<unsigned>(mpz_scan1(val.data(), 0))
```

<a id="sym-1702393"></a>

## boost::multiprecision::backends::eval_msb

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2268 · function

```
std::size_t boost::multiprecision::backends::eval_msb(const gmp_int & val)
```

AST · строки 2268–2280

```
2270 Объявляет — int c = eval_get_sign(val);
2271 Если (c == 0)
2273   Вызывает BOOST_MP_THROW_EXCEPTION(std::domain_error("No bits were set in the operand."))
2275 Если (c < 0)
2277   Вызывает BOOST_MP_THROW_EXCEPTION(std::domain_error("Testing individual bits in negative values is not supported - results are undefined."))
2279 Возвращает static_cast<unsigned>(mpz_sizeinbase(val.data(), 2) - 1)
```

<a id="sym-1702394"></a>

## boost::multiprecision::backends::eval_bit_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2282 · function

```
bool boost::multiprecision::backends::eval_bit_test(const gmp_int & val,std::size_t index)
```

AST · строки 2282–2285

```
2284 Возвращает mpz_tstbit(val.data(), index) ? true : false
```

<a id="sym-1702395"></a>

## boost::multiprecision::backends::eval_bit_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2287 · function

```
void boost::multiprecision::backends::eval_bit_set(gmp_int & val,std::size_t index)
```

AST · строки 2287–2290

```
2289 Вызывает mpz_setbit(val.data(), index)
```

<a id="sym-1702396"></a>

## boost::multiprecision::backends::eval_bit_unset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2292 · function

```
void boost::multiprecision::backends::eval_bit_unset(gmp_int & val,std::size_t index)
```

AST · строки 2292–2295

```
2294 Вызывает mpz_clrbit(val.data(), index)
```

<a id="sym-1702397"></a>

## boost::multiprecision::backends::eval_bit_flip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2297 · function

```
void boost::multiprecision::backends::eval_bit_flip(gmp_int & val,std::size_t index)
```

AST · строки 2297–2300

```
2299 Вызывает mpz_combit(val.data(), index)
```

<a id="sym-1702398"></a>

## boost::multiprecision::backends::eval_qr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2302 · function

```
void boost::multiprecision::backends::eval_qr(const gmp_int & x,const gmp_int & y,gmp_int & q,gmp_int & r)
```

AST · строки 2302–2306

```
2305 Вызывает mpz_tdiv_qr(q.data(), r.data(), x.data(), y.data())
```

<a id="sym-1702399"></a>

## boost::multiprecision::backends::eval_integer_modulus

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2309 · function

```
std::enable_if<boost::multiprecision::detail::is_unsigned<Integer>::value,Integer>::type boost::multiprecision::backends::eval_integer_modulus(const gmp_int & x,Integer val)
```

AST с фрагментами · строки 2309–2323

```
2311 Ветка препроцессора — #if defined(__MPIR_VERSION) && (__MPIR_VERSION >= 3)
2312   Если ((sizeof(Integer) <= sizeof(mpir_ui)) || (val <= (std::numeric_limits<mpir_ui>::max)()))
2314     Если ((sizeof(Integer) <= sizeof(long)) || (val <= (std::numeric_limits<unsigned long>::max)()))
2317       Возвращает static_cast<Integer>(mpz_tdiv_ui(x.data(), val))
2319     Иначе
2321       Возвращает default_ops::eval_integer_modulus(x, val)
```

<a id="sym-1702400"></a>

## boost::multiprecision::backends::eval_integer_modulus

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2325 · function

```
boost::multiprecision::backends::eval_integer_modulus(const gmp_int & x,Integer val)
```

AST · строки 2325–2328

```
2327 Возвращает eval_integer_modulus(x, boost::multiprecision::detail::unsigned_abs(val))
```

<a id="sym-1702401"></a>

## boost::multiprecision::backends::eval_powm

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2329 · function

```
void boost::multiprecision::backends::eval_powm(gmp_int & result,const gmp_int & base,const gmp_int & p,const gmp_int & m)
```

AST · строки 2329–2336

```
2331 Если (eval_get_sign(p) < 0)
2333   Вызывает BOOST_MP_THROW_EXCEPTION(std::runtime_error("powm requires a positive exponent."))
2335 Вызывает mpz_powm(result.data(), base.data(), p.data(), m.data())
```

<a id="sym-1702402"></a>

## boost::multiprecision::backends::eval_powm

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2341 · function

```
std::enable_if<boost::multiprecision::detail::is_unsigned<Integer>::value && (sizeof (Integer)<=sizeof (unsigned long))>::type boost::multiprecision::backends::eval_powm(gmp_int & result,const gmp_int & base,Integer p,const gmp_int & m)
```

AST · строки 2341–2344

```
2343 Вызывает mpz_powm_ui(result.data(), base.data(), p, m.data())
```

<a id="sym-1702403"></a>

## boost::multiprecision::backends::eval_powm

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2347 · function

```
boost::multiprecision::backends::eval_powm(gmp_int & result,const gmp_int & base,Integer p,const gmp_int & m)
```

AST · строки 2347–2354

```
2349 Если (p < 0)
2351   Вызывает BOOST_MP_THROW_EXCEPTION(std::runtime_error("powm requires a positive exponent."))
2353 Вызывает mpz_powm_ui(result.data(), base.data(), p, m.data())
```

<a id="sym-1702404"></a>

## boost::multiprecision::backends::hash_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2356 · function

```
std::size_t boost::multiprecision::backends::hash_value(const gmp_int & val)
```

AST · строки 2356–2364

```
2359 Объявляет — std::size_t result = 0;
2360 Цикл — for (int i = 0; i < std::abs(val.data()[0]._mp_size); ++i)
2361   Вызывает boost::multiprecision::detail::hash_combine(result, val.data()[0]._mp_d[i])
2362 Вызывает boost::multiprecision::detail::hash_combine(result, val.data()[0]._mp_size)
2363 Возвращает result
```

<a id="sym-1702405"></a>

## boost::multiprecision::backends::eval_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2367 · prototype

```
void boost::multiprecision::backends::eval_add(gmp_rational & t,const gmp_rational & o)
```

[Разбор связанной реализации](symbols-1703.md#sym-1702454)

<a id="sym-1702406"></a>

## boost::multiprecision::backends::gmp_rational::gmp_rational

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2380 · function

```
boost::multiprecision::backends::gmp_rational::gmp_rational()
```

Передаёт управление mpq_init с аргументами this->m_data. Сам вызов записан как отдельная инструкция.

AST · строки 2380–2383

```
2382 Вызывает mpq_init(this->m_data)
```

<a id="sym-1702407"></a>

## boost::multiprecision::backends::gmp_rational::gmp_rational

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2384 · function

```
boost::multiprecision::backends::gmp_rational::gmp_rational(const gmp_rational & o)
```

AST · строки 2384–2389

```
2386 Вызывает mpq_init(m_data)
2387 Если (o.m_data[0]._mp_num._mp_d)
2388   Вызывает mpq_set(m_data, o.m_data)
```

<a id="sym-1702408"></a>

## boost::multiprecision::backends::gmp_rational::gmp_rational

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2390 · function

```
boost::multiprecision::backends::gmp_rational::gmp_rational(const gmp_int & o)
```

AST · строки 2390–2394

```
2392 Вызывает mpz_init_set(&m_data[0]._mp_num, o.data())
2393 Вызывает mpz_init_set_ui(&m_data[0]._mp_den, 1u)
```

<a id="sym-1702409"></a>

## boost::multiprecision::backends::gmp_rational::gmp_rational

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2395 · function

```
boost::multiprecision::backends::gmp_rational::gmp_rational(long i)
```

AST · строки 2395–2399

```
2397 Вызывает mpz_init_set_si(&m_data[0]._mp_num, i)
2398 Вызывает mpz_init_set_ui(&m_data[0]._mp_den, 1u)
```

<a id="sym-1702410"></a>

## boost::multiprecision::backends::gmp_rational::gmp_rational

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2400 · function

```
boost::multiprecision::backends::gmp_rational::gmp_rational(unsigned long ui)
```

AST · строки 2400–2404

```
2402 Вызывает mpz_init_set_ui(&m_data[0]._mp_num, ui)
2403 Вызывает mpz_init_set_ui(&m_data[0]._mp_den, 1u)
```

<a id="sym-1702411"></a>

## boost::multiprecision::backends::gmp_rational::gmp_rational

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2407 · function

```
boost::multiprecision::backends::gmp_rational::gmp_rational(const T & a,const U & b,typename std::enable_if<std::is_constructible<gmp_int,T>::value && std::is_constructible<gmp_int,U>::value>::type * =nullptr)
```

AST · строки 2407–2419

```
2409 Объявляет — gmp_int i(a), j(b);
2411 Если (eval_is_zero(j))
2412   Вызывает BOOST_MP_THROW_EXCEPTION(std::overflow_error("Division by zero."))
2414 Записывает в m_data[0]._mp_num значение i.data()[0]
2415 Записывает в m_data[0]._mp_den значение j.data()[0]
2416 Вызывает mpq_canonicalize(m_data)
2417 Записывает в i.data()[0]._mp_d значение nullptr
2418 Записывает в j.data()[0]._mp_d значение nullptr
```

<a id="sym-1702412"></a>

## boost::multiprecision::backends::gmp_rational::gmp_rational

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2421 · function

```
boost::multiprecision::backends::gmp_rational::gmp_rational(const gmp_int & a,const U & b,typename std::enable_if<std::is_constructible<gmp_int,U>::value>::type * =nullptr)
```

AST · строки 2421–2433

```
2423 Объявляет — gmp_int j(b);
2425 Если (eval_is_zero(j))
2426   Вызывает BOOST_MP_THROW_EXCEPTION(std::overflow_error("Division by zero."))
2428 Вызывает mpz_init_set(&m_data[0]._mp_num, a.data())
2429 Записывает в m_data[0]._mp_den значение j.data()[0]
2430 Если (boost::multiprecision::detail::unsigned_abs(b) > 1)
2431   Вызывает mpq_canonicalize(m_data)
2432 Записывает в j.data()[0]._mp_d значение nullptr
```

<a id="sym-1702413"></a>

## boost::multiprecision::backends::gmp_rational::gmp_rational

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2435 · function

```
boost::multiprecision::backends::gmp_rational::gmp_rational(gmp_int && a,const U & b,typename std::enable_if<std::is_constructible<gmp_int,U>::value>::type * =nullptr)
```

AST · строки 2435–2448

```
2437 Объявляет — gmp_int j(b);
2439 Если (eval_is_zero(j))
2440   Вызывает BOOST_MP_THROW_EXCEPTION(std::overflow_error("Division by zero."))
2442 Записывает в m_data[0]._mp_num значение a.data()[0]
2443 Записывает в m_data[0]._mp_den значение j.data()[0]
2444 Если (boost::multiprecision::detail::unsigned_abs(b) > 1)
2445   Вызывает mpq_canonicalize(m_data)
2446 Записывает в a.data()[0]._mp_d значение nullptr
2447 Записывает в j.data()[0]._mp_d значение nullptr
```

<a id="sym-1702414"></a>

## boost::multiprecision::backends::gmp_rational::gmp_rational

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2450 · function

```
boost::multiprecision::backends::gmp_rational::gmp_rational(const T & a,const gmp_int & b,typename std::enable_if<std::is_constructible<gmp_int,T>::value>::type * =nullptr)
```

AST · строки 2450–2461

```
2452 Если (eval_is_zero(b))
2453   Вызывает BOOST_MP_THROW_EXCEPTION(std::overflow_error("Division by zero."))
2455 Объявляет — gmp_int i(a);
2456 Записывает в m_data[0]._mp_num значение i.data()[0]
2457 Вызывает mpz_init_set(&m_data[0]._mp_den, b.data())
2458 Если (boost::multiprecision::detail::unsigned_abs(a) > 1)
2459   Вызывает mpq_canonicalize(m_data)
2460 Записывает в i.data()[0]._mp_d значение nullptr
```

<a id="sym-1702415"></a>

## boost::multiprecision::backends::gmp_rational::gmp_rational

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2463 · function

```
boost::multiprecision::backends::gmp_rational::gmp_rational(const T & a,gmp_int && b,typename std::enable_if<std::is_constructible<gmp_int,T>::value>::type * =nullptr)
```

AST · строки 2463–2475

```
2465 Если (eval_is_zero(static_cast<gmp_int&&>(b)))
2466   Вызывает BOOST_MP_THROW_EXCEPTION(std::overflow_error("Division by zero."))
2468 Объявляет — gmp_int i(a);
2469 Записывает в m_data[0]._mp_num значение i.data()[0]
2470 Записывает в m_data[0]._mp_den значение b.data()[0]
2471 Если (boost::multiprecision::detail::unsigned_abs(a) > 1)
2472   Вызывает mpq_canonicalize(m_data)
2473 Записывает в i.data()[0]._mp_d значение nullptr
2474 Записывает в b.data()[0]._mp_d значение nullptr
```

<a id="sym-1702416"></a>

## boost::multiprecision::backends::gmp_rational::gmp_rational

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2476 · function

```
boost::multiprecision::backends::gmp_rational::gmp_rational(const gmp_int & a,const gmp_int & b)
```

AST · строки 2476–2484

```
2478 Если (eval_is_zero(b))
2479   Вызывает BOOST_MP_THROW_EXCEPTION(std::overflow_error("Division by zero."))
2481 Вызывает mpz_init_set(&m_data[0]._mp_num, a.data())
2482 Вызывает mpz_init_set(&m_data[0]._mp_den, b.data())
2483 Вызывает mpq_canonicalize(m_data)
```

<a id="sym-1702417"></a>

## boost::multiprecision::backends::gmp_rational::gmp_rational

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2485 · function

```
boost::multiprecision::backends::gmp_rational::gmp_rational(const gmp_int & a,gmp_int && b)
```

AST · строки 2485–2494

```
2487 Если (eval_is_zero(static_cast<gmp_int&&>(b)))
2488   Вызывает BOOST_MP_THROW_EXCEPTION(std::overflow_error("Division by zero."))
2490 Вызывает mpz_init_set(&m_data[0]._mp_num, a.data())
2491 Записывает в m_data[0]._mp_den значение b.data()[0]
2492 Вызывает mpq_canonicalize(m_data)
2493 Записывает в b.data()[0]._mp_d значение nullptr
```

<a id="sym-1702418"></a>

## boost::multiprecision::backends::gmp_rational::gmp_rational

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2495 · function

```
boost::multiprecision::backends::gmp_rational::gmp_rational(gmp_int && a,const gmp_int & b)
```

AST · строки 2495–2504

```
2497 Если (eval_is_zero(b))
2498   Вызывает BOOST_MP_THROW_EXCEPTION(std::overflow_error("Division by zero."))
2500 Записывает в m_data[0]._mp_num значение a.data()[0]
2501 Вызывает mpz_init_set(&m_data[0]._mp_den, b.data())
2502 Вызывает mpq_canonicalize(m_data)
2503 Записывает в a.data()[0]._mp_d значение nullptr
```

<a id="sym-1702419"></a>

## boost::multiprecision::backends::gmp_rational::gmp_rational

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2505 · function

```
boost::multiprecision::backends::gmp_rational::gmp_rational(gmp_int && a,gmp_int && b)
```

AST · строки 2505–2515

```
2507 Если (eval_is_zero(static_cast<gmp_int&&>(b)))
2508   Вызывает BOOST_MP_THROW_EXCEPTION(std::overflow_error("Division by zero."))
2510 Записывает в m_data[0]._mp_num значение a.data()[0]
2511 Записывает в m_data[0]._mp_den значение b.data()[0]
2512 Вызывает mpq_canonicalize(m_data)
2513 Записывает в a.data()[0]._mp_d значение nullptr
2514 Записывает в b.data()[0]._mp_d значение nullptr
```

<a id="sym-1702420"></a>

## boost::multiprecision::backends::gmp_rational::gmp_rational

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2517 · function

```
boost::multiprecision::backends::gmp_rational::gmp_rational(gmp_rational && o)
```

AST · строки 2517–2522

```
2519 Записывает в m_data[0] значение o.m_data[0]
2520 Записывает в o.m_data[0]._mp_num._mp_d значение nullptr
2521 Записывает в o.m_data[0]._mp_den._mp_d значение nullptr
```

<a id="sym-1702421"></a>

## boost::multiprecision::backends::gmp_rational::gmp_rational

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2523 · function

```
boost::multiprecision::backends::gmp_rational::gmp_rational(const mpq_t o)
```

AST · строки 2523–2527

```
2525 Вызывает mpq_init(m_data)
2526 Вызывает mpq_set(m_data, o)
```

<a id="sym-1702422"></a>

## boost::multiprecision::backends::gmp_rational::gmp_rational

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2528 · function

```
boost::multiprecision::backends::gmp_rational::gmp_rational(const mpz_t o)
```

AST · строки 2528–2532

```
2530 Вызывает mpq_init(m_data)
2531 Вызывает mpq_set_z(m_data, o)
```

<a id="sym-1702423"></a>

## boost::multiprecision::backends::gmp_rational::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2533 · function

```
gmp_rational & boost::multiprecision::backends::gmp_rational::operator =(const gmp_rational & o)
```

Границы Ctags · строки 2533–2539

```
2535 Если (m_data[0]._mp_den._mp_d == nullptr)
2536   Вызывает mpq_init(m_data)
2537 Вызывает mpq_set(m_data, o.m_data)
2538 Возвращает *this
```

<a id="sym-1702424"></a>

## boost::multiprecision::backends::gmp_rational::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2541 · function

```
gmp_rational & boost::multiprecision::backends::gmp_rational::operator =(gmp_rational && o)
```

Границы Ctags · строки 2541–2545

```
2543 Вызывает mpq_swap(m_data, o.m_data)
2544 Возвращает *this
```

<a id="sym-1702425"></a>

## boost::multiprecision::backends::gmp_rational::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2548 · function

```
gmp_rational & boost::multiprecision::backends::gmp_rational::operator =(unsigned long long i)
```

Границы Ctags · строки 2548–2552

```
2550 Записывает в *this значение static_cast<unsigned long>(i)
2551 Возвращает *this
```

<a id="sym-1702426"></a>

## boost::multiprecision::backends::gmp_rational::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2554 · function

```
gmp_rational & boost::multiprecision::backends::gmp_rational::operator =(unsigned long long i)
```

Границы Ctags · строки 2554–2562

```
2556 Если (m_data[0]._mp_den._mp_d == nullptr)
2557   Вызывает mpq_init(m_data)
2558 Объявляет — gmp_int zi;
2559 Записывает в zi значение i
2560 Вызывает mpq_set_z(m_data, zi.data())
2561 Возвращает *this
```

<a id="sym-1702427"></a>

## boost::multiprecision::backends::gmp_rational::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2563 · function

```
gmp_rational & boost::multiprecision::backends::gmp_rational::operator =(long long i)
```

Границы Ctags · строки 2563–2572

```
2565 Если (m_data[0]._mp_den._mp_d == nullptr)
2566   Вызывает mpq_init(m_data)
2567 Объявляет — bool neg = i < 0;
2568 Записывает в *this значение boost::multiprecision::detail::unsigned_abs(i)
2569 Если (neg)
2570   Вызывает mpq_neg(m_data, m_data)
2571 Возвращает *this
```

<a id="sym-1702428"></a>

## boost::multiprecision::backends::gmp_rational::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2575 · function

```
gmp_rational & boost::multiprecision::backends::gmp_rational::operator =(unsigned long i)
```

Границы Ctags · строки 2575–2581

```
2577 Если (m_data[0]._mp_den._mp_d == nullptr)
2578   Вызывает mpq_init(m_data)
2579 Вызывает mpq_set_ui(m_data, i, 1)
2580 Возвращает *this
```

<a id="sym-1702429"></a>

## boost::multiprecision::backends::gmp_rational::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2582 · function

```
gmp_rational & boost::multiprecision::backends::gmp_rational::operator =(long i)
```

Границы Ctags · строки 2582–2588

```
2584 Если (m_data[0]._mp_den._mp_d == nullptr)
2585   Вызывает mpq_init(m_data)
2586 Вызывает mpq_set_si(m_data, i, 1)
2587 Возвращает *this
```

<a id="sym-1702430"></a>

## boost::multiprecision::backends::gmp_rational::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2589 · function

```
gmp_rational & boost::multiprecision::backends::gmp_rational::operator =(double d)
```

Границы Ctags · строки 2589–2595

```
2591 Если (m_data[0]._mp_den._mp_d == nullptr)
2592   Вызывает mpq_init(m_data)
2593 Вызывает mpq_set_d(m_data, d)
2594 Возвращает *this
```

<a id="sym-1702431"></a>

## boost::multiprecision::backends::gmp_rational::assign_float

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2597 · function

```
gmp_rational & boost::multiprecision::backends::gmp_rational::assign_float(F a)
```

Границы Ctags с фрагментами · строки 2597–2647

```
2599 Объявляет — using default_ops::eval_add;
2600 Объявляет — using default_ops::eval_subtract;
2601 Объявляет — BOOST_MP_FLOAT128_USING using std::floor;
2601 Объявляет — using std::frexp;
2601 Объявляет — using std::ldexp;
2603 Если (m_data[0]._mp_den._mp_d == nullptr)
2604   Вызывает mpq_init(m_data)
2606 Если (a == 0)
2608   Вызывает mpq_set_si(m_data, 0, 1)
2609   Возвращает *this
2612 Если (a == 1)
2614   Вызывает mpq_set_si(m_data, 1, 1)
2615   Возвращает *this
2618 Вызывает BOOST_MP_ASSERT(!BOOST_MP_ISINF(a))
2619 Вызывает BOOST_MP_ASSERT(!BOOST_MP_ISNAN(a))
2621 Объявляет — int e;
2622 Объявляет — F f, term;
2623 Вызывает mpq_set_ui(m_data, 0, 1)
2624 Вызывает mpq_set_ui(m_data, 0u, 1)
2625 Объявляет — gmp_rational t;
2627 Записывает в f значение frexp(a, &e)
2629 Объявляет — constexpr int shift = std::numeric_limits<int>::digits - 1;
2631 Цикл с условием — while (f != static_cast<F>(0.0f))
2634   Записывает в f значение ldexp(f, shift)
2635   Записывает в term значение floor(f)
2636   Обновляет e операцией -= с shift
2637   Вызывает mpq_mul_2exp(m_data, m_data, shift)
2638   Записывает в t значение static_cast<long>(term)
2639   Вызывает eval_add(*this, t)
2640   Обновляет f операцией -= с term
2642 Если (e > 0)
2643   Вызывает mpq_mul_2exp(m_data, m_data, static_cast<mp_bitcnt_t>(e))
2644 Иначе
2644   Если (e < 0)
2645     Вызывает mpq_div_2exp(m_data, m_data, static_cast<mp_bitcnt_t>(-e))
2646 Возвращает *this
```

<a id="sym-1702432"></a>

## boost::multiprecision::backends::gmp_rational::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2648 · function

```
gmp_rational & boost::multiprecision::backends::gmp_rational::operator =(long double a)
```

Возвращает результат assign_float с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2648–2651

```
2650 Возвращает assign_float(a)
```

<a id="sym-1702433"></a>

## boost::multiprecision::backends::gmp_rational::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2653 · function

```
gmp_rational & boost::multiprecision::backends::gmp_rational::operator =(float128_type a)
```

Возвращает результат assign_float с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2653–2656

```
2655 Возвращает assign_float(a)
```

<a id="sym-1702434"></a>

## boost::multiprecision::backends::gmp_rational::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2659 · function

```
gmp_rational & boost::multiprecision::backends::gmp_rational::operator =(uint128_type i)
```

Границы Ctags · строки 2659–2664

```
2661 Объявляет — gmp_int gi;
2662 Записывает в gi значение i
2663 Возвращает *this = gi
```

<a id="sym-1702435"></a>

## boost::multiprecision::backends::gmp_rational::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2665 · function

```
gmp_rational & boost::multiprecision::backends::gmp_rational::operator =(int128_type i)
```

Границы Ctags · строки 2665–2670

```
2667 Объявляет — gmp_int gi;
2668 Записывает в gi значение i
2669 Возвращает *this = gi
```

<a id="sym-1702436"></a>

## boost::multiprecision::backends::gmp_rational::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2672 · function

```
gmp_rational & boost::multiprecision::backends::gmp_rational::operator =(const char * s)
```

Границы Ctags · строки 2672–2679

```
2674 Если (m_data[0]._mp_den._mp_d == nullptr)
2675   Вызывает mpq_init(m_data)
2676 Если (0 != mpq_set_str(m_data, s, 10))
2677   Вызывает BOOST_MP_THROW_EXCEPTION(std::runtime_error(std::string("The string \"") + s + std::string("\"could not be interpreted as a valid rational number.")))
2678 Возвращает *this
```

<a id="sym-1702437"></a>

## boost::multiprecision::backends::gmp_rational::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2680 · function

```
gmp_rational & boost::multiprecision::backends::gmp_rational::operator =(const gmp_int & o)
```

Границы Ctags · строки 2680–2686

```
2682 Если (m_data[0]._mp_den._mp_d == nullptr)
2683   Вызывает mpq_init(m_data)
2684 Вызывает mpq_set_z(m_data, o.data())
2685 Возвращает *this
```

<a id="sym-1702438"></a>

## boost::multiprecision::backends::gmp_rational::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2687 · function

```
gmp_rational & boost::multiprecision::backends::gmp_rational::operator =(const mpq_t o)
```

Границы Ctags · строки 2687–2693

```
2689 Если (m_data[0]._mp_den._mp_d == nullptr)
2690   Вызывает mpq_init(m_data)
2691 Вызывает mpq_set(m_data, o)
2692 Возвращает *this
```

<a id="sym-1702439"></a>

## boost::multiprecision::backends::gmp_rational::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2694 · function

```
gmp_rational & boost::multiprecision::backends::gmp_rational::operator =(const mpz_t o)
```

Границы Ctags · строки 2694–2700

```
2696 Если (m_data[0]._mp_den._mp_d == nullptr)
2697   Вызывает mpq_init(m_data)
2698 Вызывает mpq_set_z(m_data, o)
2699 Возвращает *this
```

<a id="sym-1702440"></a>

## boost::multiprecision::backends::gmp_rational::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2701 · function

```
void boost::multiprecision::backends::gmp_rational::swap(gmp_rational & o)
```

Передаёт управление mpq_swap с аргументами m_data, o.m_data. Сам вызов записан как отдельная инструкция.

AST · строки 2701–2704

```
2703 Вызывает mpq_swap(m_data, o.m_data)
```

<a id="sym-1702441"></a>

## boost::multiprecision::backends::gmp_rational::str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2705 · function

```
std::string boost::multiprecision::backends::gmp_rational::str(std::streamsize,std::ios_base::fmtflags) const
```

AST · строки 2705–2717

```
2707 Вызывает BOOST_MP_ASSERT(m_data[0]._mp_num._mp_d)
2709 Объявляет — void* (*alloc_func_ptr)(size_t);
2710 Объявляет — void* (*realloc_func_ptr)(void*, size_t, size_t);
2711 Объявляет — void (*free_func_ptr)(void*, size_t);
2712 Объявляет — const char* ps = mpq_get_str(nullptr, 10, m_data);
2713 Объявляет — std::string s = ps;
2714 Вызывает mp_get_memory_functions(&alloc_func_ptr, &realloc_func_ptr, &free_func_ptr)
2715 Вызывает (*free_func_ptr)((void*)ps, std::strlen(ps) + 1)
2716 Возвращает s
```

<a id="sym-1702442"></a>

## boost::multiprecision::backends::gmp_rational::~gmp_rational

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2718 · function

```
boost::multiprecision::backends::gmp_rational::~gmp_rational()
```

AST · строки 2718–2722

```
2720 Если (m_data[0]._mp_num._mp_d || m_data[0]._mp_den._mp_d)
2721   Вызывает mpq_clear(m_data)
```

<a id="sym-1702443"></a>

## boost::multiprecision::backends::gmp_rational::negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2723 · function

```
void boost::multiprecision::backends::gmp_rational::negate()
```

AST · строки 2723–2727

```
2725 Вызывает BOOST_MP_ASSERT(m_data[0]._mp_num._mp_d)
2726 Вызывает mpq_neg(m_data, m_data)
```

<a id="sym-1702444"></a>

## boost::multiprecision::backends::gmp_rational::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2728 · function

```
int boost::multiprecision::backends::gmp_rational::compare(const gmp_rational & o) const
```

AST · строки 2728–2732

```
2730 Вызывает BOOST_MP_ASSERT(m_data[0]._mp_num._mp_d && o.m_data[0]._mp_num._mp_d)
2731 Возвращает mpq_cmp(m_data, o.m_data)
```

<a id="sym-1702445"></a>

## boost::multiprecision::backends::gmp_rational::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2734 · function

```
int boost::multiprecision::backends::gmp_rational::compare(V v) const
```

AST · строки 2734–2739

```
2736 Объявляет — gmp_rational d;
2737 Записывает в d значение v
2738 Возвращает compare(d)
```

<a id="sym-1702446"></a>

## boost::multiprecision::backends::gmp_rational::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2740 · function

```
int boost::multiprecision::backends::gmp_rational::compare(unsigned long v) const
```

AST · строки 2740–2744

```
2742 Вызывает BOOST_MP_ASSERT(m_data[0]._mp_num._mp_d)
2743 Возвращает mpq_cmp_ui(m_data, v, 1)
```

<a id="sym-1702447"></a>

## boost::multiprecision::backends::gmp_rational::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2745 · function

```
int boost::multiprecision::backends::gmp_rational::compare(long v) const
```

AST · строки 2745–2749

```
2747 Вызывает BOOST_MP_ASSERT(m_data[0]._mp_num._mp_d)
2748 Возвращает mpq_cmp_si(m_data, v, 1)
```

<a id="sym-1702448"></a>

## boost::multiprecision::backends::gmp_rational::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2750 · function

```
mpq_t & boost::multiprecision::backends::gmp_rational::data()
```

Границы Ctags · строки 2750–2754

```
2752 Вызывает BOOST_MP_ASSERT(m_data[0]._mp_num._mp_d)
2753 Возвращает m_data
```

<a id="sym-1702449"></a>

## boost::multiprecision::backends::gmp_rational::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2755 · function

```
const mpq_t & boost::multiprecision::backends::gmp_rational::data() const
```

Границы Ctags · строки 2755–2759

```
2757 Вызывает BOOST_MP_ASSERT(m_data[0]._mp_num._mp_d)
2758 Возвращает m_data
```

<a id="sym-1702450"></a>

## boost::multiprecision::backends::eval_is_zero

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2765 · function

```
bool boost::multiprecision::backends::eval_is_zero(const gmp_rational & val)
```

AST · строки 2765–2768

```
2767 Возвращает mpq_sgn(val.data()) == 0
```

<a id="sym-1702451"></a>

## boost::multiprecision::backends::eval_eq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2770 · function

```
bool boost::multiprecision::backends::eval_eq(gmp_rational & a,const T & b)
```

AST · строки 2770–2773

```
2772 Возвращает a.compare(b) == 0
```

<a id="sym-1702452"></a>

## boost::multiprecision::backends::eval_lt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2775 · function

```
bool boost::multiprecision::backends::eval_lt(gmp_rational & a,const T & b)
```

AST · строки 2775–2778

```
2777 Возвращает a.compare(b) < 0
```

<a id="sym-1702453"></a>

## boost::multiprecision::backends::eval_gt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2780 · function

```
bool boost::multiprecision::backends::eval_gt(gmp_rational & a,const T & b)
```

AST · строки 2780–2783

```
2782 Возвращает a.compare(b) > 0
```

<a id="sym-1702454"></a>

## boost::multiprecision::backends::eval_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2785 · function

```
void boost::multiprecision::backends::eval_add(gmp_rational & t,const gmp_rational & o)
```

AST · строки 2785–2788

```
2787 Вызывает mpq_add(t.data(), t.data(), o.data())
```

<a id="sym-1702455"></a>

## boost::multiprecision::backends::eval_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2789 · function

```
void boost::multiprecision::backends::eval_subtract(gmp_rational & t,const gmp_rational & o)
```

AST · строки 2789–2792

```
2791 Вызывает mpq_sub(t.data(), t.data(), o.data())
```

<a id="sym-1702456"></a>

## boost::multiprecision::backends::eval_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2793 · function

```
void boost::multiprecision::backends::eval_multiply(gmp_rational & t,const gmp_rational & o)
```

AST · строки 2793–2796

```
2795 Вызывает mpq_mul(t.data(), t.data(), o.data())
```

<a id="sym-1702457"></a>

## boost::multiprecision::backends::eval_divide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2797 · function

```
void boost::multiprecision::backends::eval_divide(gmp_rational & t,const gmp_rational & o)
```

AST · строки 2797–2802

```
2799 Если (eval_is_zero(o))
2800   Вызывает BOOST_MP_THROW_EXCEPTION(std::overflow_error("Division by zero."))
2801 Вызывает mpq_div(t.data(), t.data(), o.data())
```

<a id="sym-1702458"></a>

## boost::multiprecision::backends::eval_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2803 · function

```
void boost::multiprecision::backends::eval_add(gmp_rational & t,const gmp_rational & p,const gmp_rational & o)
```

AST · строки 2803–2806

```
2805 Вызывает mpq_add(t.data(), p.data(), o.data())
```

<a id="sym-1702459"></a>

## boost::multiprecision::backends::eval_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2807 · function

```
void boost::multiprecision::backends::eval_subtract(gmp_rational & t,const gmp_rational & p,const gmp_rational & o)
```

AST · строки 2807–2810

```
2809 Вызывает mpq_sub(t.data(), p.data(), o.data())
```

<a id="sym-1702460"></a>

## boost::multiprecision::backends::eval_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2811 · function

```
void boost::multiprecision::backends::eval_multiply(gmp_rational & t,const gmp_rational & p,const gmp_rational & o)
```

AST · строки 2811–2814

```
2813 Вызывает mpq_mul(t.data(), p.data(), o.data())
```

<a id="sym-1702461"></a>

## boost::multiprecision::backends::eval_divide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2815 · function

```
void boost::multiprecision::backends::eval_divide(gmp_rational & t,const gmp_rational & p,const gmp_rational & o)
```

AST · строки 2815–2820

```
2817 Если (eval_is_zero(o))
2818   Вызывает BOOST_MP_THROW_EXCEPTION(std::overflow_error("Division by zero."))
2819 Вызывает mpq_div(t.data(), p.data(), o.data())
```

<a id="sym-1702462"></a>

## boost::multiprecision::backends::eval_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2824 · function

```
void boost::multiprecision::backends::eval_add(gmp_rational & result,gmp_rational const & a,gmp_int const & b)
```

AST · строки 2824–2834

```
2827 Если (&a != &result)
2829   Вызывает mpz_set(mpq_numref(result.data()), mpq_numref(a.data()))
2830   Вызывает mpz_set(mpq_denref(result.data()), mpq_denref(a.data()))
2832 Вызывает mpz_addmul(mpq_numref(result.data()), mpq_denref(a.data()), b.data())
```

<a id="sym-1702463"></a>

## boost::multiprecision::backends::eval_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2835 · function

```
void boost::multiprecision::backends::eval_add(gmp_rational & result,gmp_rational const & a,unsigned long b)
```

AST · строки 2835–2845

```
2838 Если (&a != &result)
2840   Вызывает mpz_set(mpq_numref(result.data()), mpq_numref(a.data()))
2841   Вызывает mpz_set(mpq_denref(result.data()), mpq_denref(a.data()))
2843 Вызывает mpz_addmul_ui(mpq_numref(result.data()), mpq_denref(a.data()), b)
```

<a id="sym-1702464"></a>

## boost::multiprecision::backends::eval_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2846 · function

```
void boost::multiprecision::backends::eval_add(gmp_rational & result,gmp_rational const & a,long b)
```

AST · строки 2846–2862

```
2849 Если (&a != &result)
2851   Вызывает mpz_set(mpq_numref(result.data()), mpq_numref(a.data()))
2852   Вызывает mpz_set(mpq_denref(result.data()), mpq_denref(a.data()))
2855 Операция — using local_uint_type = typename boost::multiprecision::detail::make_unsigned<long>::type;
2857 Если (b > 0)
2858   Вызывает mpz_addmul_ui(mpq_numref(result.data()), mpq_denref(a.data()), static_cast<local_uint_type>(b))
2859 Иначе
2860   Вызывает mpz_submul_ui(mpq_numref(result.data()), mpq_denref(a.data()), static_cast<local_uint_type>(-b))
```

<a id="sym-1702465"></a>

## boost::multiprecision::backends::eval_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2864 · function

```
std::enable_if<boost::multiprecision::detail::is_integral<T>::value>::type boost::multiprecision::backends::eval_add(gmp_rational & result,gmp_rational const & a,const T & b)
```

AST · строки 2864–2869

```
2866 Объявляет — gmp_int t;
2867 Записывает в t значение b
2868 Вызывает eval_add(result, a, t)
```

<a id="sym-1702466"></a>

## boost::multiprecision::backends::eval_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2871 · function

```
std::enable_if<boost::multiprecision::detail::is_integral<T>::value>::type boost::multiprecision::backends::eval_add(gmp_rational & result,const T & b,gmp_rational const & a)
```

Передаёт управление eval_add с аргументами result, a, b. Сам вызов записан как отдельная инструкция.

AST · строки 2871–2874

```
2873 Вызывает eval_add(result, a, b)
```

<a id="sym-1702467"></a>

## boost::multiprecision::backends::eval_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2876 · function

```
std::enable_if<boost::multiprecision::detail::is_integral<T>::value>::type boost::multiprecision::backends::eval_add(gmp_rational & result,const T & b)
```

Передаёт управление eval_add с аргументами result, result, b. Сам вызов записан как отдельная инструкция.

AST · строки 2876–2879

```
2878 Вызывает eval_add(result, result, b)
```

<a id="sym-1702468"></a>

## boost::multiprecision::backends::eval_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2880 · function

```
void boost::multiprecision::backends::eval_subtract(gmp_rational & result,gmp_rational const & a,gmp_int const & b)
```

AST · строки 2880–2890

```
2883 Если (&a != &result)
2885   Вызывает mpz_set(mpq_numref(result.data()), mpq_numref(a.data()))
2886   Вызывает mpz_set(mpq_denref(result.data()), mpq_denref(a.data()))
2888 Вызывает mpz_submul(mpq_numref(result.data()), mpq_denref(a.data()), b.data())
```

<a id="sym-1702469"></a>

## boost::multiprecision::backends::eval_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2891 · function

```
void boost::multiprecision::backends::eval_subtract(gmp_rational & result,gmp_rational const & a,unsigned long b)
```

AST · строки 2891–2901

```
2894 Если (&a != &result)
2896   Вызывает mpz_set(mpq_numref(result.data()), mpq_numref(a.data()))
2897   Вызывает mpz_set(mpq_denref(result.data()), mpq_denref(a.data()))
2899 Вызывает mpz_submul_ui(mpq_numref(result.data()), mpq_denref(a.data()), b)
```

<a id="sym-1702470"></a>

## boost::multiprecision::backends::eval_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2902 · function

```
void boost::multiprecision::backends::eval_subtract(gmp_rational & result,gmp_rational const & a,long b)
```

AST · строки 2902–2918

```
2905 Если (&a != &result)
2907   Вызывает mpz_set(mpq_numref(result.data()), mpq_numref(a.data()))
2908   Вызывает mpz_set(mpq_denref(result.data()), mpq_denref(a.data()))
2911 Операция — using local_uint_type = typename boost::multiprecision::detail::make_unsigned<long>::type;
2913 Если (b > 0)
2914   Вызывает mpz_submul_ui(mpq_numref(result.data()), mpq_denref(a.data()), static_cast<local_uint_type>(b))
2915 Иначе
2916   Вызывает mpz_addmul_ui(mpq_numref(result.data()), mpq_denref(a.data()), static_cast<local_uint_type>(-b))
```

<a id="sym-1702471"></a>

## boost::multiprecision::backends::eval_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2920 · function

```
std::enable_if<boost::multiprecision::detail::is_integral<T>::value>::type boost::multiprecision::backends::eval_subtract(gmp_rational & result,gmp_rational const & a,const T & b)
```

AST · строки 2920–2925

```
2922 Объявляет — gmp_int t;
2923 Записывает в t значение b
2924 Вызывает eval_subtract(result, a, t)
```

<a id="sym-1702472"></a>

## boost::multiprecision::backends::eval_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2927 · function

```
std::enable_if<boost::multiprecision::detail::is_integral<T>::value>::type boost::multiprecision::backends::eval_subtract(gmp_rational & result,const T & b,gmp_rational const & a)
```

AST · строки 2927–2931

```
2929 Вызывает eval_subtract(result, a, b)
2930 Вызывает result.negate()
```

<a id="sym-1702473"></a>

## boost::multiprecision::backends::eval_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2933 · function

```
std::enable_if<boost::multiprecision::detail::is_integral<T>::value>::type boost::multiprecision::backends::eval_subtract(gmp_rational & result,const T & b)
```

Передаёт управление eval_subtract с аргументами result, result, b. Сам вызов записан как отдельная инструкция.

AST · строки 2933–2936

```
2935 Вызывает eval_subtract(result, result, b)
```

<a id="sym-1702474"></a>

## boost::multiprecision::backends::eval_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2938 · function

```
void boost::multiprecision::backends::eval_multiply(gmp_rational & result,gmp_rational const & a,gmp_int const & b)
```

AST · строки 2938–2957

```
2940 Объявляет — gmp_int g, t;
2941 Вызывает mpz_gcd(g.data(), mpq_denref(a.data()), b.data())
2942 Если (!mpz_fits_uint_p(g.data()) || (mpz_get_ui(g.data()) != 1))
2946   Вызывает eval_divide(t, b, g)
2947   Вызывает mpz_mul(mpq_numref(result.data()), t.data(), mpq_numref(a.data()))
2948   Вызывает mpz_divexact(mpq_denref(result.data()), mpq_denref(a.data()), g.data())
2950 Иначе
2953   Вызывает mpz_mul(mpq_numref(result.data()), mpq_numref(a.data()), b.data())
2954   Если (&result != &a)
2955     Вызывает mpz_set(mpq_denref(result.data()), mpq_denref(a.data()))
```

<a id="sym-1702475"></a>

## boost::multiprecision::backends::eval_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2958 · function

```
void boost::multiprecision::backends::eval_multiply(gmp_rational & result,gmp_rational const & a,unsigned long b)
```

AST · строки 2958–2984

```
2960 Если (b == 0)
2962   Вызывает mpq_set_ui(result.data(), b, 1)
2963   Завершает вызов без значения
2965 Если (mpz_sgn(mpq_numref(a.data())) == 0)
2967   Записывает в result значение a
2968   Завершает вызов без значения
2970 Объявляет — unsigned long g = static_cast<unsigned long>(mpz_gcd_ui(nullptr, mpq_denref(a.data()), b));
2971 Если (g != 1)
2973   Вызывает BOOST_MP_ASSERT(g)
2974   Обновляет b операцией /= с g
2975   Вызывает mpz_mul_ui(mpq_numref(result.data()), mpq_numref(a.data()), b)
2976   Вызывает mpz_divexact_ui(mpq_denref(result.data()), mpq_denref(a.data()), g)
2978 Иначе
2980   Вызывает mpz_mul_ui(mpq_numref(result.data()), mpq_numref(a.data()), b)
2981   Если (&result != &a)
2982     Вызывает mpz_set(mpq_denref(result.data()), mpq_denref(a.data()))
```

<a id="sym-1702476"></a>

## boost::multiprecision::backends::eval_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2985 · function

```
void boost::multiprecision::backends::eval_multiply(gmp_rational & result,gmp_rational const & a,long b)
```

AST · строки 2985–2990

```
2987 Вызывает eval_multiply(result, a, boost::multiprecision::detail::unsigned_abs(b))
2988 Если (b < 0)
2989   Вызывает result.negate()
```

<a id="sym-1702477"></a>

## boost::multiprecision::backends::eval_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2992 · function

```
std::enable_if<boost::multiprecision::detail::is_integral<T>::value>::type boost::multiprecision::backends::eval_multiply(gmp_rational & result,gmp_rational const & a,const T & b)
```

AST · строки 2992–2997

```
2994 Объявляет — gmp_int t;
2995 Записывает в t значение b
2996 Вызывает eval_multiply(result, a, t)
```

<a id="sym-1702478"></a>

## boost::multiprecision::backends::eval_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 2999 · function

```
std::enable_if<boost::multiprecision::detail::is_integral<T>::value>::type boost::multiprecision::backends::eval_multiply(gmp_rational & result,const T & b,gmp_rational const & a)
```

Передаёт управление eval_multiply с аргументами result, a, b. Сам вызов записан как отдельная инструкция.

AST · строки 2999–3002

```
3001 Вызывает eval_multiply(result, a, b)
```

<a id="sym-1702479"></a>

## boost::multiprecision::backends::eval_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 3004 · function

```
std::enable_if<boost::multiprecision::detail::is_integral<T>::value>::type boost::multiprecision::backends::eval_multiply(gmp_rational & result,const T & b)
```

Передаёт управление eval_multiply с аргументами result, result, b. Сам вызов записан как отдельная инструкция.

AST · строки 3004–3007

```
3006 Вызывает eval_multiply(result, result, b)
```

<a id="sym-1702480"></a>

## boost::multiprecision::backends::eval_get_sign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 3009 · function

```
int boost::multiprecision::backends::eval_get_sign(const gmp_rational & val)
```

AST · строки 3009–3012

```
3011 Возвращает mpq_sgn(val.data())
```

<a id="sym-1702481"></a>

## boost::multiprecision::backends::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 3014 · function

```
std::enable_if<number_category<R>::value==number_kind_floating_point>::type boost::multiprecision::backends::eval_convert_to(R * result,const gmp_rational & backend)
```

AST · строки 3014–3026

```
3025 Вызывает ::boost::multiprecision::detail::generic_convert_rational_to_float(*result, backend)
```

<a id="sym-1702482"></a>

## boost::multiprecision::backends::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 3028 · function

```
void boost::multiprecision::backends::eval_convert_to(float128_type * result,const gmp_rational & val)
```

AST · строки 3028–3041

```
3030 Объявляет — using default_ops::eval_convert_to;
3032 Объявляет — gmp_int n, d;
3033 Объявляет — float128_type fn, fd;
3034 Вызывает mpz_set(n.data(), mpq_numref(val.data()))
3035 Вызывает mpz_set(d.data(), mpq_denref(val.data()))
3037 Вызывает eval_convert_to(&fn, n)
3038 Вызывает eval_convert_to(&fd, d)
3040 Записывает в *result значение fn / fd
```

<a id="sym-1702483"></a>

## boost::multiprecision::backends::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 3045 · function

```
std::enable_if<number_category<R>::value==number_kind_integer>::type boost::multiprecision::backends::eval_convert_to(R * result,const gmp_rational & backend)
```

AST · строки 3045–3053

```
3047 Объявляет — gmp_int n(mpq_numref(backend.data()));
3048 Объявляет — gmp_int d(mpq_denref(backend.data()));
3049 Объявляет — using default_ops::eval_divide;
3050 Вызывает eval_divide(n, d)
3051 Объявляет — using default_ops::eval_convert_to;
3052 Вызывает eval_convert_to(result, n)
```

<a id="sym-1702484"></a>

## boost::multiprecision::backends::eval_abs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 3055 · function

```
void boost::multiprecision::backends::eval_abs(gmp_rational & result,const gmp_rational & val)
```

AST · строки 3055–3058

```
3057 Вызывает mpq_abs(result.data(), val.data())
```

<a id="sym-1702485"></a>

## boost::multiprecision::backends::assign_components

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 3060 · function

```
void boost::multiprecision::backends::assign_components(gmp_rational & result,unsigned long v1,unsigned long v2)
```

AST · строки 3060–3067

```
3062 Если (v2 == 0u)
3063   Вызывает BOOST_MP_THROW_EXCEPTION(std::overflow_error("Division by zero."))
3065 Вызывает mpq_set_ui(result.data(), v1, v2)
3066 Вызывает mpq_canonicalize(result.data())
```

<a id="sym-1702486"></a>

## boost::multiprecision::backends::assign_components

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 3068 · function

```
void boost::multiprecision::backends::assign_components(gmp_rational & result,long v1,long v2)
```

AST · строки 3068–3081

```
3070 Если (v2 == 0)
3071   Вызывает BOOST_MP_THROW_EXCEPTION(std::overflow_error("Division by zero."))
3073 Операция — using local_uint_type = typename boost::multiprecision::detail::make_unsigned<long>::type;
3075 Если (v2 < 0)
3076   Вызывает mpq_set_si(result.data(), -v1, static_cast<local_uint_type>(-v2))
3077 Иначе
3078   Вызывает mpq_set_si(result.data(), v1, static_cast<local_uint_type>(v2))
3080 Вызывает mpq_canonicalize(result.data())
```

<a id="sym-1702487"></a>

## boost::multiprecision::backends::assign_components

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 3082 · function

```
void boost::multiprecision::backends::assign_components(gmp_rational & result,gmp_int const & v1,gmp_int const & v2)
```

AST · строки 3082–3090

```
3084 Если (eval_is_zero(v2))
3085   Вызывает BOOST_MP_THROW_EXCEPTION(std::overflow_error("Division by zero."))
3087 Вызывает mpz_set(mpq_numref(result.data()), v1.data())
3088 Вызывает mpz_set(mpq_denref(result.data()), v2.data())
3089 Вызывает mpq_canonicalize(result.data())
```

<a id="sym-1702488"></a>

## boost::multiprecision::backends::assign_components

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 3092 · function

```
void boost::multiprecision::backends::assign_components(gmp_rational & result,const T & a,const U & b)
```

AST · строки 3092–3105

```
3094 Объявляет — gmp_int x, y;
3096 Записывает в x значение a
3097 Записывает в y значение b
3099 Если (eval_is_zero(y))
3100   Вызывает BOOST_MP_THROW_EXCEPTION(std::overflow_error("Division by zero."))
3102 Вызывает std::swap(result.data()[0]._mp_num, x.data()[0])
3103 Вызывает std::swap(result.data()[0]._mp_den, y.data()[0])
3104 Вызывает mpq_canonicalize(result.data())
```

<a id="sym-1702489"></a>

## boost::multiprecision::backends::assign_components

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 3107 · function

```
void boost::multiprecision::backends::assign_components(gmp_rational & result,const gmp_int & a,const U & b)
```

AST · строки 3107–3119

```
3109 Объявляет — gmp_int y;
3111 Записывает в y значение b
3113 Если (eval_is_zero(y))
3114   Вызывает BOOST_MP_THROW_EXCEPTION(std::overflow_error("Division by zero."))
3116 Вызывает mpz_set(&result.data()[0]._mp_num, a.data())
3117 Вызывает std::swap(result.data()[0]._mp_den, y.data()[0])
3118 Вызывает mpq_canonicalize(result.data())
```

<a id="sym-1702490"></a>

## boost::multiprecision::backends::assign_components

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 3121 · function

```
void boost::multiprecision::backends::assign_components(gmp_rational & result,const T & a,const gmp_int & b)
```

AST · строки 3121–3131

```
3123 Если (eval_is_zero(b))
3124   Вызывает BOOST_MP_THROW_EXCEPTION(std::overflow_error("Division by zero."))
3126 Объявляет — gmp_int x;
3127 Записывает в x значение a
3128 Вызывает std::swap(result.data()[0]._mp_num, x.data()[0])
3129 Вызывает mpz_set(&result.data()[0]._mp_den, b.data())
3130 Вызывает mpq_canonicalize(result.data())
```

<a id="sym-1702491"></a>

## boost::multiprecision::backends::hash_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 3134 · function

```
std::size_t boost::multiprecision::backends::hash_value(const gmp_rational & val)
```

AST · строки 3134–3143

```
3136 Объявляет — std::size_t result = 0;
3137 Цикл — for (int i = 0; i < std::abs(val.data()[0]._mp_num._mp_size); ++i)
3138   Вызывает boost::multiprecision::detail::hash_combine(result, val.data()[0]._mp_num._mp_d[i])
3139 Цикл — for (int i = 0; i < std::abs(val.data()[0]._mp_den._mp_size); ++i)
3140   Вызывает boost::multiprecision::detail::hash_combine(result, val.data()[0]._mp_den._mp_d[i])
3141 Вызывает boost::multiprecision::detail::hash_combine(result, val.data()[0]._mp_num._mp_size)
3142 Возвращает result
```

<a id="sym-1702492"></a>

## boost::multiprecision::backends::used_gmp_int_bits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 3148 · function

```
std::size_t boost::multiprecision::backends::used_gmp_int_bits(const gmp_int & val)
```

AST · строки 3148–3151

```
3150 Возвращает eval_msb(val) - eval_lsb(val) + 1
```

<a id="sym-1702493"></a>

## boost::multiprecision::backends::used_gmp_rational_bits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 3152 · function

```
std::size_t boost::multiprecision::backends::used_gmp_rational_bits(const gmp_rational & val)
```

AST · строки 3152–3157

```
3154 Объявляет — unsigned d2_d = static_cast<unsigned>(mpz_sizeinbase(mpq_denref(val.data()), 2) - mpz_scan1(mpq_denref(val.data()), 0));
3155 Объявляет — unsigned d2_n = static_cast<unsigned>(mpz_sizeinbase(mpq_numref(val.data()), 2) - mpz_scan1(mpq_numref(val.data()), 0));
3156 Возвращает (std::max)(d2_d, d2_n)
```

<a id="sym-1702494"></a>

## boost::multiprecision::backends::gmp_float::gmp_float

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 3164 · function

```
boost::multiprecision::backends::gmp_float::gmp_float(const gmp_float<D> & o,typename std::enable_if<D<=Digits10>::type *)
```

AST · строки 3164–3168

```
3166 Вызывает mpf_init2(this->m_data, multiprecision::detail::digits10_2_2(Digits10 ? Digits10 : (unsigned)this->get_default_precision()))
3167 Вызывает mpf_set(this->m_data, o.data())
```

<a id="sym-1702495"></a>

## boost::multiprecision::backends::gmp_float::gmp_float

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 3171 · function

```
boost::multiprecision::backends::gmp_float::gmp_float(const gmp_float<D> & o,typename std::enable_if<!(D<=Digits10)>::type *)
```

AST · строки 3171–3175

```
3173 Вызывает mpf_init2(this->m_data, multiprecision::detail::digits10_2_2(Digits10 ? Digits10 : (unsigned)this->get_default_precision()))
3174 Вызывает mpf_set(this->m_data, o.data())
```

<a id="sym-1702496"></a>

## boost::multiprecision::backends::gmp_float::gmp_float

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 3177 · function

```
boost::multiprecision::backends::gmp_float::gmp_float(const gmp_int & o)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_MP_GMP_HPP
```

AST · строки 3177–3181

```
3179 Вызывает mpf_init2(this->m_data, multiprecision::detail::digits10_2_2(Digits10 ? Digits10 : (unsigned)this->get_default_precision()))
3180 Вызывает mpf_set_z(this->data(), o.data())
```

<a id="sym-1702497"></a>

## boost::multiprecision::backends::gmp_float::gmp_float

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 3183 · function

```
boost::multiprecision::backends::gmp_float::gmp_float(const gmp_rational & o)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_MP_GMP_HPP
```

AST · строки 3183–3187

```
3185 Вызывает mpf_init2(this->m_data, multiprecision::detail::digits10_2_2(Digits10 ? Digits10 : (unsigned)this->get_default_precision()))
3186 Вызывает mpf_set_q(this->data(), o.data())
```

<a id="sym-1702498"></a>

## boost::multiprecision::backends::gmp_float::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 3190 · function

```
gmp_float<Digits10> & boost::multiprecision::backends::gmp_float::operator =(const gmp_float<D> & o)
```

Границы Ctags · строки 3190–3196

```
3192 Если (this->m_data[0]._mp_d == nullptr)
3193   Вызывает mpf_init2(this->m_data, multiprecision::detail::digits10_2_2(Digits10 ? Digits10 : (unsigned)this->get_default_precision()))
3194 Вызывает mpf_set(this->m_data, o.data())
3195 Возвращает *this
```

<a id="sym-1702499"></a>

## boost::multiprecision::backends::gmp_float::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 3198 · function

```
gmp_float<Digits10> & boost::multiprecision::backends::gmp_float::operator =(const gmp_int & o)
```

Границы Ctags · строки 3198–3204

```
3200 Если (this->m_data[0]._mp_d == nullptr)
3201   Вызывает mpf_init2(this->m_data, multiprecision::detail::digits10_2_2(Digits10 ? Digits10 : (unsigned)this->get_default_precision()))
3202 Вызывает mpf_set_z(this->data(), o.data())
3203 Возвращает *this
```

<a id="sym-1702500"></a>

## boost::multiprecision::backends::gmp_float::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 3206 · function

```
gmp_float<Digits10> & boost::multiprecision::backends::gmp_float::operator =(const gmp_rational & o)
```

Границы Ctags · строки 3206–3212

```
3208 Если (this->m_data[0]._mp_d == nullptr)
3209   Вызывает mpf_init2(this->m_data, multiprecision::detail::digits10_2_2(Digits10 ? Digits10 : (unsigned)this->get_default_precision()))
3210 Вызывает mpf_set_q(this->data(), o.data())
3211 Возвращает *this
```

<a id="sym-1702501"></a>

## boost::multiprecision::backends::gmp_float::gmp_float

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 3213 · function

```
boost::multiprecision::backends::gmp_float::gmp_float(const gmp_int & o)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_MP_GMP_HPP
```

AST · строки 3213–3224

```
3213 Инициализирует — : requested_precision(get_default_precision())
3215 Если (thread_default_variable_precision_options() >= variable_precision_options::preserve_all_precision)
3217   Объявляет — std::size_t d2 = used_gmp_int_bits(o);
3218   Объявляет — std::size_t d10 = 1 + multiprecision::detail::digits2_2_10(d2);
3219   Если (d10 > requested_precision)
3220     Записывает в requested_precision значение static_cast<unsigned>(d10)
3222 Вызывает mpf_init2(this->m_data, multiprecision::detail::digits10_2_2(requested_precision))
3223 Вызывает mpf_set_z(this->data(), o.data())
```

<a id="sym-1702502"></a>

## boost::multiprecision::backends::gmp_float::gmp_float

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 3225 · function

```
boost::multiprecision::backends::gmp_float::gmp_float(const gmp_rational & o)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_MP_GMP_HPP
```

AST · строки 3225–3235

```
3225 Инициализирует — : requested_precision(get_default_precision())
3227 Если (thread_default_variable_precision_options() >= variable_precision_options::preserve_all_precision)
3229   Объявляет — std::size_t d10 = 1 + multiprecision::detail::digits2_2_10(used_gmp_rational_bits(o));
3230   Если (d10 > requested_precision)
3231     Записывает в requested_precision значение static_cast<unsigned>(d10)
3233 Вызывает mpf_init2(this->m_data, multiprecision::detail::digits10_2_2(requested_precision))
3234 Вызывает mpf_set_q(this->data(), o.data())
```

<a id="sym-1702503"></a>

## boost::multiprecision::backends::gmp_float::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 3236 · function

```
gmp_float<0> & boost::multiprecision::backends::gmp_float::operator =(const gmp_int & o)
```

Границы Ctags · строки 3236–3259

```
3238 Если (this->m_data[0]._mp_d == nullptr)
3240   Записывает в requested_precision значение this->get_default_precision()
3241   Если (thread_default_variable_precision_options() >= variable_precision_options::preserve_all_precision)
3243     Объявляет — std::size_t d2 = used_gmp_int_bits(o);
3244     Объявляет — std::size_t d10 = 1 + multiprecision::detail::digits2_2_10(d2);
3245     Если (d10 > requested_precision)
3246       Записывает в requested_precision значение static_cast<unsigned>(d10)
3248   Вызывает mpf_init2(this->m_data, multiprecision::detail::digits10_2_2(requested_precision))
3250 Иначе
3250   Если (thread_default_variable_precision_options() >= variable_precision_options::preserve_all_precision)
3252     Объявляет — std::size_t d2 = used_gmp_int_bits(o);
3253     Объявляет — std::size_t d10 = 1 + multiprecision::detail::digits2_2_10(d2);
3254     Если (d10 > requested_precision)
3255       Вызывает this->precision(static_cast<unsigned>(d10))
3257 Вызывает mpf_set_z(this->data(), o.data())
3258 Возвращает *this
```

<a id="sym-1702504"></a>

## boost::multiprecision::backends::gmp_float::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 3260 · function

```
gmp_float<0> & boost::multiprecision::backends::gmp_float::operator =(const gmp_rational & o)
```

Границы Ctags · строки 3260–3281

```
3262 Если (this->m_data[0]._mp_d == nullptr)
3264   Записывает в requested_precision значение this->get_default_precision()
3265   Если (thread_default_variable_precision_options() >= variable_precision_options::preserve_all_precision)
3267     Объявляет — std::size_t d10 = 1 + multiprecision::detail::digits2_2_10(used_gmp_rational_bits(o));
3268     Если (d10 > requested_precision)
3269       Записывает в requested_precision значение static_cast<unsigned>(d10)
3271   Вызывает mpf_init2(this->m_data, multiprecision::detail::digits10_2_2(requested_precision))
3273 Иначе
3273   Если (thread_default_variable_precision_options() >= variable_precision_options::preserve_all_precision)
3275     Объявляет — std::size_t d10 = 1 + multiprecision::detail::digits2_2_10(used_gmp_rational_bits(o));
3276     Если (d10 > requested_precision)
3277       Вызывает this->precision(static_cast<unsigned>(d10))
3279 Вызывает mpf_set_q(this->data(), o.data())
3280 Возвращает *this
```

<a id="sym-1702505"></a>

## boost::multiprecision::backends::gmp_int::gmp_int

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 3282 · function

```
boost::multiprecision::backends::gmp_int::gmp_int(const gmp_rational & o)
```

AST · строки 3282–3286

```
3284 Вызывает mpz_init(this->m_data)
3285 Вызывает mpz_set_q(this->m_data, o.data())
```

<a id="sym-1702506"></a>

## boost::multiprecision::backends::gmp_int::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 3287 · function

```
gmp_int & boost::multiprecision::backends::gmp_int::operator =(const gmp_rational & o)
```

Границы Ctags · строки 3287–3293

```
3289 Если (this->m_data[0]._mp_d == nullptr)
3290   Вызывает mpz_init(this->m_data)
3291 Вызывает mpz_set_q(this->m_data, o.data())
3292 Возвращает *this
```

<a id="sym-1702507"></a>

## boost::multiprecision::numerator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 3304 · function

```
number<gmp_int,ET> boost::multiprecision::numerator(const number<gmp_rational,ET> & val)
```

AST · строки 3304–3309

```
3306 Объявляет — number<gmp_int, ET> result;
3307 Вызывает mpz_set(result.backend().data(), (mpq_numref(val.backend().data())))
3308 Возвращает result
```

<a id="sym-1702508"></a>

## boost::multiprecision::denominator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 3311 · function

```
number<gmp_int,ET> boost::multiprecision::denominator(const number<gmp_rational,ET> & val)
```

AST · строки 3311–3316

```
3313 Объявляет — number<gmp_int, ET> result;
3314 Вызывает mpz_set(result.backend().data(), (mpq_denref(val.backend().data())))
3315 Возвращает result
```

<a id="sym-1702509"></a>

## boost::multiprecision::detail::digits2::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 3323 · function

```
long boost::multiprecision::detail::digits2::value()
```

AST · строки 3323–3326

```
3325 Возвращает static_cast<long>(multiprecision::detail::digits10_2_2(gmp_float<0>::thread_default_precision()))
```

<a id="sym-1702510"></a>

## boost::multiprecision::detail::digits2::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 3332 · function

```
long boost::multiprecision::detail::digits2::value()
```

AST · строки 3332–3335

```
3334 Возвращает static_cast<long>(multiprecision::detail::digits10_2_2(gmp_float<0>::thread_default_precision()))
```

<a id="sym-1702511"></a>

## boost::multiprecision::detail::digits2::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 3341 · function

```
long boost::multiprecision::detail::digits2::value()
```

AST · строки 3341–3344

```
3343 Возвращает static_cast<long>(multiprecision::detail::digits10_2_2(gmp_float<0>::thread_default_precision()))
```

<a id="sym-1702512"></a>

## boost::multiprecision::detail::digits2::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 3350 · function

```
long boost::multiprecision::detail::digits2::value()
```

AST · строки 3350–3353

```
3352 Возвращает static_cast<long>(multiprecision::detail::digits10_2_2(gmp_float<0>::thread_default_precision()))
```

<a id="sym-1702513"></a>

## boost::math::tools::digits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 3397 · prototype

```
int boost::math::tools::digits()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1703.md#sym-1702517) · [вариант 2](symbols-1703.md#sym-1702518) · [вариант 3](symbols-1703.md#sym-1702523) · [вариант 4](symbols-1703.md#sym-1702524) · [вариант 5](symbols-1704.md#sym-1703136) · [вариант 6](symbols-1704.md#sym-1703137) · [вариант 7](symbols-1704.md#sym-1703142) · [вариант 8](symbols-1704.md#sym-1703143) · [вариант 9](symbols-1704.md#sym-1703148) · [вариант 10](symbols-1704.md#sym-1703149) · [вариант 11](symbols-1704.md#sym-1703431) · [вариант 12](symbols-1704.md#sym-1703432) · [вариант 13](symbols-1704.md#sym-1703437) · [вариант 14](symbols-1704.md#sym-1703438) · [вариант 15](symbols-1704.md#sym-1703443) · [вариант 16](symbols-1704.md#sym-1703444)

<a id="sym-1702514"></a>

## boost::math::tools::max_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 3400 · prototype

```
T boost::math::tools::max_value()
```

Реализация для этой записи пока не установлена.

<a id="sym-1702515"></a>

## boost::math::tools::min_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 3403 · prototype

```
T boost::math::tools::min_value()
```

Реализация для этой записи пока не установлена.

<a id="sym-1702516"></a>

## boost::math::tools::set_output_precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 3407 · function

```
void boost::math::tools::set_output_precision(const boost::multiprecision::mpf_float & val,std::ostream & os)
```

AST · строки 3407–3412

```
3409 Объявляет — const int sz_prec = static_cast<int>(val.precision());
3411 Операция — os << std::setprecision(sz_prec)
```

<a id="sym-1702517"></a>

## boost::math::tools::digits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 3415 · function

```
int boost::math::tools::digits()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_MP_GMP_HPP
```

Границы Ctags · строки 3415–3421

```
3420 Возвращает static_cast<int>(multiprecision::detail::digits10_2_2(boost::multiprecision::mpf_float::thread_default_precision()))
```

<a id="sym-1702518"></a>

## boost::math::tools::digits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 3423 · function

```
int boost::math::tools::digits()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_MP_GMP_HPP
```

Границы Ctags · строки 3423–3429

```
3428 Возвращает static_cast<int>(multiprecision::detail::digits10_2_2(boost::multiprecision::mpf_float::thread_default_precision()))
```

<a id="sym-1702519"></a>

## boost::math::tools::max_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 3433 · function

```
boost::multiprecision::mpf_float boost::math::tools::max_value()
```

AST · строки 3433–3438

```
3435 Объявляет — boost::multiprecision::mpf_float result(0.5);
3436 Вызывает mpf_mul_2exp(result.backend().data(), result.backend().data(), (std::numeric_limits<mp_exp_t>::max)() / 64 + 1)
3437 Возвращает result
```

<a id="sym-1702520"></a>

## boost::math::tools::min_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 3442 · function

```
boost::multiprecision::mpf_float boost::math::tools::min_value()
```

AST · строки 3442–3447

```
3444 Объявляет — boost::multiprecision::mpf_float result(0.5);
3445 Вызывает mpf_div_2exp(result.backend().data(), result.backend().data(), (std::numeric_limits<mp_exp_t>::max)() / 64 + 1)
3446 Возвращает result
```

<a id="sym-1702521"></a>

## boost::math::tools::max_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 3451 · function

```
boost::multiprecision::number<boost::multiprecision::gmp_float<0>,boost::multiprecision::et_off> boost::math::tools::max_value()
```

AST · строки 3451–3456

```
3453 Объявляет — boost::multiprecision::number<boost::multiprecision::gmp_float<0>, boost::multiprecision::et_off> result(0.5);
3454 Вызывает mpf_mul_2exp(result.backend().data(), result.backend().data(), (std::numeric_limits<mp_exp_t>::max)() / 64 + 1)
3455 Возвращает result
```

<a id="sym-1702522"></a>

## boost::math::tools::min_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 3460 · function

```
boost::multiprecision::number<boost::multiprecision::gmp_float<0>,boost::multiprecision::et_off> boost::math::tools::min_value()
```

AST · строки 3460–3465

```
3462 Объявляет — boost::multiprecision::number<boost::multiprecision::gmp_float<0>, boost::multiprecision::et_off> result(0.5);
3463 Вызывает mpf_div_2exp(result.backend().data(), result.backend().data(), (std::numeric_limits<mp_exp_t>::max)() / 64 + 1)
3464 Возвращает result
```

<a id="sym-1702523"></a>

## boost::math::tools::digits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 3468 · function

```
int boost::math::tools::digits()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_MP_GMP_HPP
```

Границы Ctags · строки 3468–3474

```
3473 Возвращает static_cast<int>(multiprecision::detail::digits10_2_2(boost::multiprecision::number<boost::multiprecision::debug_adaptor<boost::multiprecision::mpf_float::backend_type> >::thread_default_precision()))
```

<a id="sym-1702524"></a>

## boost::math::tools::digits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 3476 · function

```
int boost::math::tools::digits()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_MP_GMP_HPP
```

Границы Ctags · строки 3476–3482

```
3481 Возвращает static_cast<int>(multiprecision::detail::digits10_2_2(boost::multiprecision::number<boost::multiprecision::debug_adaptor<boost::multiprecision::mpf_float::backend_type> >::thread_default_precision()))
```

<a id="sym-1702525"></a>

## boost::math::tools::max_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 3486 · function

```
boost::multiprecision::number<boost::multiprecision::debug_adaptor<boost::multiprecision::mpf_float::backend_type>> boost::math::tools::max_value()
```

AST · строки 3486–3489

```
3488 Возвращает max_value<boost::multiprecision::mpf_float>().backend()
```

<a id="sym-1702526"></a>

## boost::math::tools::min_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 3493 · function

```
boost::multiprecision::number<boost::multiprecision::debug_adaptor<boost::multiprecision::mpf_float::backend_type>> boost::math::tools::min_value()
```

AST · строки 3493–3496

```
3495 Возвращает min_value<boost::multiprecision::mpf_float>().backend()
```

<a id="sym-1702527"></a>

## boost::math::tools::max_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 3500 · function

```
boost::multiprecision::number<boost::multiprecision::debug_adaptor<boost::multiprecision::gmp_float<0>>,boost::multiprecision::et_off> boost::math::tools::max_value()
```

AST · строки 3500–3503

```
3502 Возвращает max_value<boost::multiprecision::mpf_float>().backend()
```

<a id="sym-1702528"></a>

## boost::math::tools::min_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 3507 · function

```
boost::multiprecision::number<boost::multiprecision::debug_adaptor<boost::multiprecision::gmp_float<0>>,boost::multiprecision::et_off> boost::math::tools::min_value()
```

AST · строки 3507–3510

```
3509 Возвращает min_value<boost::multiprecision::mpf_float>().backend()
```

<a id="sym-1702529"></a>

## std::numeric_limits::calc_min

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 3531 · function

```
number_type std::numeric_limits::calc_min()
```

AST · строки 3531–3536

```
3533 Объявляет — number_type result(1);
3534 Вызывает mpf_div_2exp(result.backend().data(), result.backend().data(), (std::numeric_limits<mp_exp_t>::max)() / 64 + 1)
3535 Возвращает result
```

<a id="sym-1702530"></a>

## std::numeric_limits::calc_max

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 3537 · function

```
number_type std::numeric_limits::calc_max()
```

AST · строки 3537–3542

```
3539 Объявляет — number_type result(1);
3540 Вызывает mpf_mul_2exp(result.backend().data(), result.backend().data(), (std::numeric_limits<mp_exp_t>::max)() / 64 + 1)
3541 Возвращает result
```

<a id="sym-1702531"></a>

## std::numeric_limits::calc_epsilon

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 3543 · function

```
number_type std::numeric_limits::calc_epsilon()
```

AST · строки 3543–3548

```
3545 Объявляет — number_type result(1);
3546 Вызывает mpf_div_2exp(result.backend().data(), result.backend().data(), std::numeric_limits<number_type>::digits - 1)
3547 Возвращает result
```

<a id="sym-1702532"></a>

## std::numeric_limits::number_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 3553 · function

```
std::numeric_limits::number_type(min)
```

AST · строки 3553–3558

```
3556 Объявляет — static const number_type value{calc_min()};
3557 Возвращает value
```

<a id="sym-1702533"></a>

## std::numeric_limits::number_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 3559 · function

```
std::numeric_limits::number_type(max)
```

AST · строки 3559–3563

```
3561 Объявляет — static number_type value{calc_max()};
3562 Возвращает value
```

<a id="sym-1702534"></a>

## std::numeric_limits::lowest

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 3564 · function

```
number_type std::numeric_limits::lowest()
```

AST · строки 3564–3567

```
3566 Возвращает -(max)()
```

<a id="sym-1702535"></a>

## std::numeric_limits::epsilon

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 3576 · function

```
number_type std::numeric_limits::epsilon()
```

AST · строки 3576–3580

```
3578 Объявляет — static const number_type value{calc_epsilon()};
3579 Возвращает value
```

<a id="sym-1702536"></a>

## std::numeric_limits::round_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 3582 · function

```
number_type std::numeric_limits::round_error()
```

AST · строки 3582–3585

```
3584 Возвращает 1
```

<a id="sym-1702537"></a>

## std::numeric_limits::infinity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 3602 · function

```
number_type std::numeric_limits::infinity()
```

Возвращает результат number_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3602–3602

```
3602 Возвращает number_type()
```

<a id="sym-1702538"></a>

## std::numeric_limits::quiet_NaN

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 3603 · function

```
number_type std::numeric_limits::quiet_NaN()
```

Возвращает результат number_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3603–3603

```
3603 Возвращает number_type()
```

<a id="sym-1702539"></a>

## std::numeric_limits::signaling_NaN

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 3604 · function

```
number_type std::numeric_limits::signaling_NaN()
```

Возвращает результат number_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3604–3604

```
3604 Возвращает number_type()
```

<a id="sym-1702540"></a>

## std::numeric_limits::denorm_min

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 3605 · function

```
number_type std::numeric_limits::denorm_min()
```

AST · строки 3605–3605

```
3605 Возвращает (min)()
```

<a id="sym-1702541"></a>

## std::numeric_limits::number_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 3673 · function

```
std::numeric_limits::number_type(min)
```

Возвращает результат number_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3673–3673

```
3673 Возвращает number_type()
```

<a id="sym-1702542"></a>

## std::numeric_limits::number_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 3674 · function

```
std::numeric_limits::number_type(max)
```

Возвращает результат number_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3674–3674

```
3674 Возвращает number_type()
```

<a id="sym-1702543"></a>

## std::numeric_limits::lowest

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 3675 · function

```
number_type std::numeric_limits::lowest()
```

Возвращает результат number_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3675–3675

```
3675 Возвращает number_type()
```

<a id="sym-1702544"></a>

## std::numeric_limits::epsilon

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 3683 · function

```
number_type std::numeric_limits::epsilon()
```

Возвращает результат number_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3683–3683

```
3683 Возвращает number_type()
```

<a id="sym-1702545"></a>

## std::numeric_limits::round_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 3684 · function

```
number_type std::numeric_limits::round_error()
```

Возвращает результат number_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3684–3684

```
3684 Возвращает number_type()
```

<a id="sym-1702546"></a>

## std::numeric_limits::infinity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 3701 · function

```
number_type std::numeric_limits::infinity()
```

Возвращает результат number_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3701–3701

```
3701 Возвращает number_type()
```

<a id="sym-1702547"></a>

## std::numeric_limits::quiet_NaN

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 3702 · function

```
number_type std::numeric_limits::quiet_NaN()
```

Возвращает результат number_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3702–3702

```
3702 Возвращает number_type()
```

<a id="sym-1702548"></a>

## std::numeric_limits::signaling_NaN

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 3703 · function

```
number_type std::numeric_limits::signaling_NaN()
```

Возвращает результат number_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3703–3703

```
3703 Возвращает number_type()
```

<a id="sym-1702549"></a>

## std::numeric_limits::denorm_min

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 3704 · function

```
number_type std::numeric_limits::denorm_min()
```

Возвращает результат number_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3704–3704

```
3704 Возвращает number_type()
```

<a id="sym-1702550"></a>

## std::numeric_limits::number_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 3776 · function

```
std::numeric_limits::number_type(min)
```

Возвращает результат number_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3776–3779

```
3778 Возвращает number_type()
```

<a id="sym-1702551"></a>

## std::numeric_limits::number_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 3780 · function

```
std::numeric_limits::number_type(max)
```

Возвращает результат number_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3780–3783

```
3782 Возвращает number_type()
```

<a id="sym-1702552"></a>

## std::numeric_limits::lowest

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 3784 · function

```
number_type std::numeric_limits::lowest()
```

AST · строки 3784–3784

```
3784 Возвращает (min)()
```

<a id="sym-1702553"></a>

## std::numeric_limits::epsilon

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 3792 · function

```
number_type std::numeric_limits::epsilon()
```

Возвращает результат number_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3792–3792

```
3792 Возвращает number_type()
```

<a id="sym-1702554"></a>

## std::numeric_limits::round_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 3793 · function

```
number_type std::numeric_limits::round_error()
```

Возвращает результат number_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3793–3793

```
3793 Возвращает number_type()
```

<a id="sym-1702555"></a>

## std::numeric_limits::infinity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 3810 · function

```
number_type std::numeric_limits::infinity()
```

Возвращает результат number_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3810–3810

```
3810 Возвращает number_type()
```

<a id="sym-1702556"></a>

## std::numeric_limits::quiet_NaN

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 3811 · function

```
number_type std::numeric_limits::quiet_NaN()
```

Возвращает результат number_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3811–3811

```
3811 Возвращает number_type()
```

<a id="sym-1702557"></a>

## std::numeric_limits::signaling_NaN

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 3812 · function

```
number_type std::numeric_limits::signaling_NaN()
```

Возвращает результат number_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3812–3812

```
3812 Возвращает number_type()
```

<a id="sym-1702558"></a>

## std::numeric_limits::denorm_min

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 3813 · function

```
number_type std::numeric_limits::denorm_min()
```

Возвращает результат number_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3813–3813

```
3813 Возвращает number_type()
```

<a id="sym-1702559"></a>

## std::numeric_limits::number_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 3885 · function

```
std::numeric_limits::number_type(min)
```

Возвращает результат number_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3885–3888

```
3887 Возвращает number_type()
```

<a id="sym-1702560"></a>

## std::numeric_limits::number_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 3889 · function

```
std::numeric_limits::number_type(max)
```

Возвращает результат number_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3889–3892

```
3891 Возвращает number_type()
```

<a id="sym-1702561"></a>

## std::numeric_limits::lowest

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 3893 · function

```
number_type std::numeric_limits::lowest()
```

AST · строки 3893–3893

```
3893 Возвращает (min)()
```

<a id="sym-1702562"></a>

## std::numeric_limits::epsilon

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 3902 · function

```
number_type std::numeric_limits::epsilon()
```

Возвращает результат number_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3902–3902

```
3902 Возвращает number_type()
```

<a id="sym-1702563"></a>

## std::numeric_limits::round_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 3903 · function

```
number_type std::numeric_limits::round_error()
```

Возвращает результат number_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3903–3903

```
3903 Возвращает number_type()
```

<a id="sym-1702564"></a>

## std::numeric_limits::infinity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 3920 · function

```
number_type std::numeric_limits::infinity()
```

Возвращает результат number_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3920–3920

```
3920 Возвращает number_type()
```

<a id="sym-1702565"></a>

## std::numeric_limits::quiet_NaN

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 3921 · function

```
number_type std::numeric_limits::quiet_NaN()
```

Возвращает результат number_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3921–3921

```
3921 Возвращает number_type()
```

<a id="sym-1702566"></a>

## std::numeric_limits::signaling_NaN

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 3922 · function

```
number_type std::numeric_limits::signaling_NaN()
```

Возвращает результат number_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3922–3922

```
3922 Возвращает number_type()
```

<a id="sym-1702567"></a>

## std::numeric_limits::denorm_min

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 3923 · function

```
number_type std::numeric_limits::denorm_min()
```

AST · строки 3923–3923

```
3923 Возвращает (min)()
```

<a id="sym-1702568"></a>

## Eigen::NumTraitsImp::highest

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 4015 · function

```
Real Eigen::NumTraitsImp::highest()
```

AST · строки 4015–4018

```
4017 Возвращает boost::math::tools::max_value<Real>()
```

<a id="sym-1702569"></a>

## Eigen::NumTraitsImp::lowest

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 4019 · function

```
Real Eigen::NumTraitsImp::lowest()
```

AST · строки 4019–4022

```
4021 Возвращает boost::math::tools::min_value<Real>()
```

<a id="sym-1702570"></a>

## Eigen::NumTraitsImp::digits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 4023 · function

```
int Eigen::NumTraitsImp::digits()
```

AST · строки 4023–4026

```
4025 Возвращает boost::math::tools::digits<Real>()
```

<a id="sym-1702571"></a>

## Eigen::NumTraitsImp::digits10

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 4027 · function

```
int Eigen::NumTraitsImp::digits10()
```

Возвращает результат Real::thread_default_precision без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4027–4030

```
4029 Возвращает Real::thread_default_precision()
```

<a id="sym-1702572"></a>

## Eigen::NumTraitsImp::epsilon

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 4031 · function

```
Real Eigen::NumTraitsImp::epsilon()
```

AST · строки 4031–4034

```
4033 Возвращает ldexp(Real(1), 1 - digits())
```

<a id="sym-1702573"></a>

## Eigen::NumTraitsImp::dummy_precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 4035 · function

```
Real Eigen::NumTraitsImp::dummy_precision()
```

AST · строки 4035–4038

```
4037 Возвращает 1000 * epsilon()
```

<a id="sym-1702574"></a>

## Eigen::NumTraitsImp::min_exponent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 4039 · function

```
long Eigen::NumTraitsImp::min_exponent()
```

AST · строки 4039–4042

```
4041 Возвращает LONG_MIN
```

<a id="sym-1702575"></a>

## Eigen::NumTraitsImp::max_exponent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 4043 · function

```
long Eigen::NumTraitsImp::max_exponent()
```

AST · строки 4043–4046

```
4045 Возвращает LONG_MAX
```

<a id="sym-1702576"></a>

## Eigen::NumTraitsImp::infinity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 4047 · function

```
Real Eigen::NumTraitsImp::infinity()
```

Возвращает результат Real без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4047–4050

```
4049 Возвращает Real()
```

<a id="sym-1702577"></a>

## Eigen::NumTraitsImp::quiet_NaN

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/gmp.hpp, строка 4051 · function

```
Real Eigen::NumTraitsImp::quiet_NaN()
```

Возвращает результат Real без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4051–4054

```
4053 Возвращает Real()
```

<a id="sym-1702578"></a>

## boost::multiprecision::multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/integer.hpp, строка 21 · function

```
boost::multiprecision::multiply(Integer & result,const I2 & a,const I2 & b)
```

AST · строки 21–24

```
23 Возвращает result = static_cast<Integer>(a) * static_cast<Integer>(b)
```

<a id="sym-1702579"></a>

## boost::multiprecision::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/integer.hpp, строка 27 · function

```
boost::multiprecision::add(Integer & result,const I2 & a,const I2 & b)
```

AST · строки 27–30

```
29 Возвращает result = static_cast<Integer>(a) + static_cast<Integer>(b)
```

<a id="sym-1702580"></a>

## boost::multiprecision::subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/integer.hpp, строка 33 · function

```
boost::multiprecision::subtract(Integer & result,const I2 & a,const I2 & b)
```

AST · строки 33–36

```
35 Возвращает result = static_cast<Integer>(a) - static_cast<Integer>(b)
```

<a id="sym-1702581"></a>

## boost::multiprecision::divide_qr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/integer.hpp, строка 39 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<boost::multiprecision::detail::is_integral<Integer>::value>::type boost::multiprecision::divide_qr(const Integer & x,const Integer & y,Integer & q,Integer & r)
```

Границы Ctags · строки 39–43

```
41 Записывает в q значение x / y
42 Записывает в r значение x % y
```

<a id="sym-1702582"></a>

## boost::multiprecision::integer_modulus

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/integer.hpp, строка 46 · function

```
boost::multiprecision::integer_modulus(const I1 & x,I2 val)
```

Границы Ctags · строки 46–49

```
48 Возвращает static_cast<I2>(x % val)
```

<a id="sym-1702583"></a>

## boost::multiprecision::powm

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/integer.hpp, строка 83 · function

```
boost::multiprecision::powm(const I1 & a,I2 b,I3 c)
```

AST · строки 83–102

```
85 Операция — using double_type = typename detail::double_integer<I1>::type;
87 Объявляет — I1 x(1), y(a);
88 Объявляет — double_type result(0);
90 Цикл с условием — while (b > 0)
92   Если (b & 1)
94     Вызывает multiply(result, x, y)
95     Записывает в x значение integer_modulus(result, c)
97   Вызывает multiply(result, y, y)
98   Записывает в y значение integer_modulus(result, c)
99   Обновляет b операцией >>= с 1
101 Возвращает x % c
```

<a id="sym-1702584"></a>

## boost::multiprecision::powm

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/integer.hpp, строка 106 · function

```
boost::multiprecision::powm(const I1 & a,I2 b,I3 c)
```

AST · строки 106–113

```
108 Если (b < 0)
110   Вызывает BOOST_MP_THROW_EXCEPTION(std::runtime_error("powm requires a positive exponent."))
112 Возвращает powm(a, static_cast<typename boost::multiprecision::detail::make_unsigned<I2>::type>(b), c)
```

<a id="sym-1702585"></a>

## boost::multiprecision::lsb

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/integer.hpp, строка 116 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<boost::multiprecision::detail::is_integral<Integer>::value,std::size_t>::type boost::multiprecision::lsb(const Integer & val)
```

Границы Ctags · строки 116–130

```
118 Если (val <= 0)
120   Если (val == 0)
122     Вызывает BOOST_MP_THROW_EXCEPTION(std::domain_error("No bits were set in the operand."))
124   Иначе
126     Вызывает BOOST_MP_THROW_EXCEPTION(std::domain_error("Testing individual bits in negative values is not supported - results are undefined."))
129 Возвращает detail::find_lsb(val)
```

<a id="sym-1702586"></a>

## boost::multiprecision::msb

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/integer.hpp, строка 133 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<boost::multiprecision::detail::is_integral<Integer>::value,std::size_t>::type boost::multiprecision::msb(Integer val)
```

Границы Ctags · строки 133–147

```
135 Если (val <= 0)
137   Если (val == 0)
139     Вызывает BOOST_MP_THROW_EXCEPTION(std::domain_error("No bits were set in the operand."))
141   Иначе
143     Вызывает BOOST_MP_THROW_EXCEPTION(std::domain_error("Testing individual bits in negative values is not supported - results are undefined."))
146 Возвращает detail::find_msb(val)
```

<a id="sym-1702587"></a>

## boost::multiprecision::bit_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/integer.hpp, строка 150 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<boost::multiprecision::detail::is_integral<Integer>::value,bool>::type boost::multiprecision::bit_test(const Integer & val,std::size_t index)
```

Границы Ctags · строки 150–158

```
152 Объявляет — Integer mask = 1;
153 Если (index >= sizeof(Integer) * CHAR_BIT)
154   Возвращает 0
155 Если (index)
156   Обновляет mask операцией <<= с index
157 Возвращает val & mask ? true : false
```

<a id="sym-1702588"></a>

## boost::multiprecision::bit_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/integer.hpp, строка 161 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<boost::multiprecision::detail::is_integral<Integer>::value,Integer &>::type boost::multiprecision::bit_set(Integer & val,std::size_t index)
```

Границы Ctags · строки 161–170

```
163 Объявляет — Integer mask = 1;
164 Если (index >= sizeof(Integer) * CHAR_BIT)
165   Возвращает val
166 Если (index)
167   Обновляет mask операцией <<= с index
168 Обновляет val операцией |= с mask
169 Возвращает val
```

<a id="sym-1702589"></a>

## boost::multiprecision::bit_unset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/integer.hpp, строка 173 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<boost::multiprecision::detail::is_integral<Integer>::value,Integer &>::type boost::multiprecision::bit_unset(Integer & val,std::size_t index)
```

Границы Ctags · строки 173–182

```
175 Объявляет — Integer mask = 1;
176 Если (index >= sizeof(Integer) * CHAR_BIT)
177   Возвращает val
178 Если (index)
179   Обновляет mask операцией <<= с index
180 Обновляет val операцией &= с ~mask
181 Возвращает val
```

<a id="sym-1702590"></a>

## boost::multiprecision::bit_flip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/integer.hpp, строка 185 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<boost::multiprecision::detail::is_integral<Integer>::value,Integer &>::type boost::multiprecision::bit_flip(Integer & val,std::size_t index)
```

Границы Ctags · строки 185–194

```
187 Объявляет — Integer mask = 1;
188 Если (index >= sizeof(Integer) * CHAR_BIT)
189   Возвращает val
190 Если (index)
191   Обновляет mask операцией <<= с index
192 Обновляет val операцией ^= с mask
193 Возвращает val
```

<a id="sym-1702591"></a>

## boost::multiprecision::detail::karatsuba_sqrt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/integer.hpp, строка 199 · function

```
BOOST_MP_CXX14_CONSTEXPR Integer boost::multiprecision::detail::karatsuba_sqrt(const Integer & x,Integer & r,size_t bits)
```

AST · строки 199–279

```
206 Ветка препроцессора — #ifndef __clang__
207   Операция — typedef typename std::conditional<(std::numeric_limits<long double>::digits == 64), long double, double>::type real_cast_type;
208   Ветка препроцессора — #else
210     Операция — typedef double real_cast_type;
217 Объявляет — constexpr std::size_t cutoff = (std::numeric_limits<real_cast_type>::digits * 4) / 3;
221 Ветка препроцессора — #ifdef BOOST_HAS_INT128
222   Операция — using cutoff_t = typename std::conditional<(cutoff > 64), uint128_type, std::uint64_t>::type;
223   Ветка препроцессора — #else
224     Операция — using cutoff_t = std::uint64_t;
229 Если (bits <= cutoff)
231   Объявляет — constexpr cutoff_t half_bits = (cutoff_t(1u) << ((sizeof(cutoff_t) * CHAR_BIT) / 2)) - 1;
232   Объявляет — cutoff_t val = static_cast<cutoff_t>(x);
233   Объявляет — real_cast_type real_val = static_cast<real_cast_type>(val);
234   Объявляет — cutoff_t s64 = static_cast<cutoff_t>(std::sqrt(real_val));
237   Цикл с условием — while ((s64 > half_bits) || (s64 * s64 > val))
238     Операция — s64--
240   Цикл с условием — while ((s64 < half_bits) && ((s64 + 1) * (s64 + 1) <= val))
241     Операция — s64++
242   Записывает в r значение static_cast<Integer>(val - s64 * s64)
243   Возвращает static_cast<Integer>(s64)
246 Объявляет — std::size_t b = bits / 4;
247 Объявляет — Integer q = x;
248 Обновляет q операцией >>= с b * 2
249 Объявляет — Integer s = karatsuba_sqrt(q, r, bits - b * 2);
250 Объявляет — Integer t = 0u;
251 Вызывает bit_set(t, static_cast<unsigned>(b * 2))
252 Обновляет r операцией <<= с b
253 Операция — t--
254 Обновляет t операцией &= с x
255 Обновляет t операцией >>= с b
256 Обновляет t операцией += с r
257 Обновляет s операцией <<= с 1
258 Вызывает divide_qr(t, s, q, r)
259 Обновляет r операцией <<= с b
260 Записывает в t значение 0u
261 Вызывает bit_set(t, static_cast<unsigned>(b))
262 Операция — t--
263 Обновляет t операцией &= с x
264 Обновляет r операцией += с t
265 Обновляет s операцией <<= с (b - 1)
266 Обновляет s операцией += с q
267 Обновляет q операцией *= с q
269 Если (r < q)
271   Записывает в t значение s
272   Обновляет t операцией <<= с 1
273   Операция — t--
274   Обновляет r операцией += с t
275   Операция — s--
277 Обновляет r операцией -= с q
278 Возвращает s
```

<a id="sym-1702592"></a>

## boost::multiprecision::detail::bitwise_sqrt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/integer.hpp, строка 282 · function

```
BOOST_MP_CXX14_CONSTEXPR Integer boost::multiprecision::detail::bitwise_sqrt(const Integer & x,Integer & r)
```

AST · строки 282–332

```
291 Объявляет — Integer s = 0;
292 Выбор ветви — switch (x)
294   Ветка 0
295     Записывает в r значение 0
296     Возвращает s
297   Ветка 1
298     Записывает в r значение 0
299     Возвращает 1
300   Ветка 2
301     Записывает в r значение 1
302     Возвращает 1
303   Ветка 3
304     Записывает в r значение 2
305     Возвращает 1
306   Ветка default
307     Выходит из ближайшего цикла или switch — break;
310 Объявляет — std::ptrdiff_t g = msb(x);
312 Объявляет — Integer t = 0;
313 Записывает в r значение x
314 Обновляет g операцией /= с 2
315 Вызывает bit_set(s, g)
316 Вызывает bit_set(t, 2 * g)
317 Записывает в r значение x - t
318 Операция — --g
319 Тело цикла — do
321   Записывает в t значение s
322   Обновляет t операцией <<= с g + 1
323   Вызывает bit_set(t, 2 * g)
324   Если (t <= r)
326     Вызывает bit_set(s, g)
327     Обновляет r операцией -= с t
329   Операция — --g
319 Условие продолжения — (g >= 0)
331 Возвращает s
```

<a id="sym-1702593"></a>

## boost::multiprecision::sqrt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/integer.hpp, строка 337 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<boost::multiprecision::detail::is_integral<Integer>::value,Integer>::type boost::multiprecision::sqrt(const Integer & x,Integer & r)
```

Границы Ctags · строки 337–352

```
339 Ветка препроцессора — #ifndef BOOST_MP_NO_CONSTEXPR_DETECTION
341   Если (BOOST_MP_IS_CONST_EVALUATED(x))
343     Возвращает detail::bitwise_sqrt(x, r)
346 Если (x == 0u)
347   Записывает в r значение 0u
348   Возвращает 0u
351 Возвращает detail::karatsuba_sqrt(x, r, msb(x) + 1)
```

<a id="sym-1702594"></a>

## boost::multiprecision::sqrt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/integer.hpp, строка 355 · function

```
BOOST_MP_CXX14_CONSTEXPR typename std::enable_if<boost::multiprecision::detail::is_integral<Integer>::value,Integer>::type boost::multiprecision::sqrt(const Integer & x)
```

Границы Ctags · строки 355–359

```
357 Объявляет — Integer r(0);
358 Возвращает sqrt(x, r)
```

<a id="sym-1702595"></a>

## boost::multiprecision::log_postfix_event

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/logged_adaptor.hpp, строка 17 · function

```
void boost::multiprecision::log_postfix_event(const Backend &,const char *)
```

AST · строки 17–19

```
18 Пустое тело функции.
```

<a id="sym-1702596"></a>

## boost::multiprecision::log_postfix_event

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/logged_adaptor.hpp, строка 21 · function

```
void boost::multiprecision::log_postfix_event(const Backend &,const T &,const char *)
```

AST · строки 21–23

```
22 Пустое тело функции.
```

<a id="sym-1702597"></a>

## boost::multiprecision::log_prefix_event

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/logged_adaptor.hpp, строка 25 · function

```
void boost::multiprecision::log_prefix_event(const Backend &,const char *)
```

AST · строки 25–27

```
26 Пустое тело функции.
```

<a id="sym-1702598"></a>

## boost::multiprecision::log_prefix_event

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/logged_adaptor.hpp, строка 29 · function

```
void boost::multiprecision::log_prefix_event(const Backend &,const T &,const char *)
```

AST · строки 29–31

```
30 Пустое тело функции.
```

<a id="sym-1702599"></a>

## boost::multiprecision::log_prefix_event

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/logged_adaptor.hpp, строка 33 · function

```
void boost::multiprecision::log_prefix_event(const Backend &,const T &,const U &,const char *)
```

AST · строки 33–35

```
34 Пустое тело функции.
```

<a id="sym-1702600"></a>

## boost::multiprecision::log_prefix_event

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/logged_adaptor.hpp, строка 37 · function

```
void boost::multiprecision::log_prefix_event(const Backend &,const T &,const U &,const V &,const char *)
```

AST · строки 37–39

```
38 Пустое тело функции.
```

<a id="sym-1702601"></a>

## boost::multiprecision::backends::logged_adaptor::logged_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/logged_adaptor.hpp, строка 55 · function

```
boost::multiprecision::backends::logged_adaptor::logged_adaptor()
```

Передаёт управление log_postfix_event с аргументами m_value, "Default construct". Сам вызов записан как отдельная инструкция.

AST · строки 55–58

```
57 Вызывает log_postfix_event(m_value, "Default construct")
```

<a id="sym-1702602"></a>

## boost::multiprecision::backends::logged_adaptor::logged_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/logged_adaptor.hpp, строка 59 · function

```
boost::multiprecision::backends::logged_adaptor::logged_adaptor(const logged_adaptor & o)
```

AST · строки 59–64

```
61 Вызывает log_prefix_event(m_value, o.value(), "Copy construct")
62 Записывает в m_value значение o.m_value
63 Вызывает log_postfix_event(m_value, "Copy construct")
```

<a id="sym-1702603"></a>

## boost::multiprecision::backends::logged_adaptor::logged_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/logged_adaptor.hpp, строка 66 · function

```
boost::multiprecision::backends::logged_adaptor::logged_adaptor(logged_adaptor && o)
```

AST · строки 66–71

```
68 Вызывает log_prefix_event(m_value, o.value(), "Move construct")
69 Записывает в m_value значение static_cast<Backend&&>(o.m_value)
70 Вызывает log_postfix_event(m_value, "Move construct")
```

<a id="sym-1702604"></a>

## boost::multiprecision::backends::logged_adaptor::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/logged_adaptor.hpp, строка 72 · function

```
logged_adaptor & boost::multiprecision::backends::logged_adaptor::operator =(logged_adaptor && o)
```

Границы Ctags · строки 72–78

```
74 Вызывает log_prefix_event(m_value, o.value(), "Move Assignment")
75 Записывает в m_value значение static_cast<Backend&&>(o.m_value)
76 Вызывает log_postfix_event(m_value, "Move construct")
77 Возвращает *this
```

<a id="sym-1702605"></a>

## boost::multiprecision::backends::logged_adaptor::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/logged_adaptor.hpp, строка 79 · function

```
logged_adaptor & boost::multiprecision::backends::logged_adaptor::operator =(const logged_adaptor & o)
```

Границы Ctags · строки 79–85

```
81 Вызывает log_prefix_event(m_value, o.value(), "Assignment")
82 Записывает в m_value значение o.m_value
83 Вызывает log_postfix_event(m_value, "Copy construct")
84 Возвращает *this
```

<a id="sym-1702606"></a>

## boost::multiprecision::backends::logged_adaptor::logged_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/logged_adaptor.hpp, строка 87 · function

```
boost::multiprecision::backends::logged_adaptor::logged_adaptor(const T & i,const typename std::enable_if<std::is_convertible<T,Backend>::value>::type * =nullptr)
```

AST · строки 87–91

```
88 Инициализирует — : m_value(i)
90 Вызывает log_postfix_event(m_value, "construct from arithmetic type")
```

<a id="sym-1702607"></a>

## boost::multiprecision::backends::logged_adaptor::logged_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/logged_adaptor.hpp, строка 93 · function

```
boost::multiprecision::backends::logged_adaptor::logged_adaptor(const logged_adaptor<T> & i,const typename std::enable_if<std::is_convertible<T,Backend>::value>::type * =nullptr)
```

AST · строки 93–97

```
94 Инициализирует — : m_value(i.value())
96 Вызывает log_postfix_event(m_value, "construct from arithmetic type")
```

<a id="sym-1702608"></a>

## boost::multiprecision::backends::logged_adaptor::logged_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/logged_adaptor.hpp, строка 99 · function

```
boost::multiprecision::backends::logged_adaptor::logged_adaptor(const T & i,const U & j,typename std::enable_if<std::is_constructible<Backend,const T &,const U &>::value>::type * =nullptr)
```

AST · строки 99–103

```
100 Инициализирует — : m_value(i, j)
102 Вызывает log_postfix_event(m_value, "construct from a pair of arithmetic types")
```

<a id="sym-1702609"></a>

## boost::multiprecision::backends::logged_adaptor::logged_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/logged_adaptor.hpp, строка 105 · function

```
boost::multiprecision::backends::logged_adaptor::logged_adaptor(const Backend & i,unsigned digits10,typename std::enable_if<std::is_constructible<D,Backend const &,unsigned>::value>::type const * =nullptr)
```

AST · строки 105–109

```
106 Инициализирует — : m_value(i, digits10)
108 Вызывает log_postfix_event(m_value, "construct from arithmetic type and precision")
```

<a id="sym-1702610"></a>

## boost::multiprecision::backends::logged_adaptor::logged_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/logged_adaptor.hpp, строка 111 · function

```
boost::multiprecision::backends::logged_adaptor::logged_adaptor(const logged_adaptor<Backend> & i,unsigned digits10,typename std::enable_if<std::is_constructible<D,Backend const &,unsigned>::value>::type const * =nullptr)
```

AST · строки 111–115

```
112 Инициализирует — : m_value(i.value(), digits10)
114 Вызывает log_postfix_event(m_value, "construct from arithmetic type and precision")
```

<a id="sym-1702611"></a>

## boost::multiprecision::backends::logged_adaptor::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/logged_adaptor.hpp, строка 117 · function

```
boost::multiprecision::backends::logged_adaptor::operator =(const T & i)
```

AST · строки 117–123

```
119 Вызывает log_prefix_event(m_value, i, "Assignment from arithmetic type")
120 Записывает в m_value значение i
121 Вызывает log_postfix_event(m_value, "Assignment from arithmetic type")
122 Возвращает *this
```

<a id="sym-1702612"></a>

## boost::multiprecision::backends::logged_adaptor::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/logged_adaptor.hpp, строка 124 · function

```
logged_adaptor & boost::multiprecision::backends::logged_adaptor::operator =(const char * s)
```

Границы Ctags · строки 124–130

```
126 Вызывает log_prefix_event(m_value, s, "Assignment from string type")
127 Записывает в m_value значение s
128 Вызывает log_postfix_event(m_value, "Assignment from string type")
129 Возвращает *this
```

<a id="sym-1702613"></a>

## boost::multiprecision::backends::logged_adaptor::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/logged_adaptor.hpp, строка 131 · function

```
void boost::multiprecision::backends::logged_adaptor::swap(logged_adaptor & o)
```

AST · строки 131–136

```
133 Вызывает log_prefix_event(m_value, o.value(), "swap")
134 Вызывает std::swap(m_value, o.value())
135 Вызывает log_postfix_event(m_value, "swap")
```

<a id="sym-1702614"></a>

## boost::multiprecision::backends::logged_adaptor::str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/logged_adaptor.hpp, строка 137 · function

```
std::string boost::multiprecision::backends::logged_adaptor::str(std::streamsize digits,std::ios_base::fmtflags f) const
```

AST · строки 137–143

```
139 Вызывает log_prefix_event(m_value, "Conversion to string")
140 Объявляет — std::string s = m_value.str(digits, f);
141 Вызывает log_postfix_event(m_value, s, "Conversion to string")
142 Возвращает s
```

<a id="sym-1702615"></a>

## boost::multiprecision::backends::logged_adaptor::negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/logged_adaptor.hpp, строка 144 · function

```
void boost::multiprecision::backends::logged_adaptor::negate()
```

AST · строки 144–149

```
146 Вызывает log_prefix_event(m_value, "negate")
147 Вызывает m_value.negate()
148 Вызывает log_postfix_event(m_value, "negate")
```

<a id="sym-1702616"></a>

## boost::multiprecision::backends::logged_adaptor::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/logged_adaptor.hpp, строка 150 · function

```
int boost::multiprecision::backends::logged_adaptor::compare(const logged_adaptor & o) const
```

AST · строки 150–156

```
152 Вызывает log_prefix_event(m_value, o.value(), "compare")
153 Объявляет — int r = m_value.compare(o.value());
154 Вызывает log_postfix_event(m_value, r, "compare")
155 Возвращает r
```

<a id="sym-1702617"></a>

## boost::multiprecision::backends::logged_adaptor::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/logged_adaptor.hpp, строка 158 · function

```
int boost::multiprecision::backends::logged_adaptor::compare(const T & i) const
```

AST · строки 158–164

```
160 Вызывает log_prefix_event(m_value, i, "compare")
161 Объявляет — int r = m_value.compare(i);
162 Вызывает log_postfix_event(m_value, r, "compare")
163 Возвращает r
```

<a id="sym-1702618"></a>

## boost::multiprecision::backends::logged_adaptor::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/logged_adaptor.hpp, строка 165 · function

```
Backend & boost::multiprecision::backends::logged_adaptor::value()
```

Границы Ctags · строки 165–168

```
167 Возвращает m_value
```

<a id="sym-1702619"></a>

## boost::multiprecision::backends::logged_adaptor::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/logged_adaptor.hpp, строка 169 · function

```
const Backend & boost::multiprecision::backends::logged_adaptor::value() const
```

Границы Ctags · строки 169–172

```
171 Возвращает m_value
```

<a id="sym-1702620"></a>

## boost::multiprecision::backends::logged_adaptor::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/logged_adaptor.hpp, строка 176 · function

```
void boost::multiprecision::backends::logged_adaptor::serialize(Archive & ar,const unsigned int)
```

AST · строки 176–181

```
178 Вызывает log_prefix_event(m_value, "serialize")
179 Операция — ar& boost::make_nvp("value", m_value)
180 Вызывает log_postfix_event(m_value, "serialize")
```

<a id="sym-1702621"></a>

## boost::multiprecision::backends::logged_adaptor::default_precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/logged_adaptor.hpp, строка 184 · function

```
unsigned boost::multiprecision::backends::logged_adaptor::default_precision()
```

Возвращает результат Backend::default_precision без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 184–187

```
186 Возвращает Backend::default_precision()
```

<a id="sym-1702622"></a>

## boost::multiprecision::backends::logged_adaptor::default_precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/logged_adaptor.hpp, строка 188 · function

```
void boost::multiprecision::backends::logged_adaptor::default_precision(unsigned v)
```

Передаёт управление Backend::default_precision с аргументами v. Сам вызов записан как отдельная инструкция.

AST · строки 188–191

```
190 Вызывает Backend::default_precision(v)
```

<a id="sym-1702623"></a>

## boost::multiprecision::backends::logged_adaptor::thread_default_precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/logged_adaptor.hpp, строка 192 · function

```
unsigned boost::multiprecision::backends::logged_adaptor::thread_default_precision()
```

Возвращает результат Backend::thread_default_precision без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 192–195

```
194 Возвращает Backend::thread_default_precision()
```

<a id="sym-1702624"></a>

## boost::multiprecision::backends::logged_adaptor::thread_default_precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/logged_adaptor.hpp, строка 196 · function

```
void boost::multiprecision::backends::logged_adaptor::thread_default_precision(unsigned v)
```

Передаёт управление Backend::thread_default_precision с аргументами v. Сам вызов записан как отдельная инструкция.

AST · строки 196–199

```
198 Вызывает Backend::thread_default_precision(v)
```

<a id="sym-1702625"></a>

## boost::multiprecision::backends::logged_adaptor::precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/logged_adaptor.hpp, строка 200 · function

```
unsigned boost::multiprecision::backends::logged_adaptor::precision() const
```

AST · строки 200–203

```
202 Возвращает value().precision()
```

<a id="sym-1702626"></a>

## boost::multiprecision::backends::logged_adaptor::precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/logged_adaptor.hpp, строка 204 · function

```
void boost::multiprecision::backends::logged_adaptor::precision(unsigned digits10)
```

AST · строки 204–207

```
206 Вызывает value().precision(digits10)
```

<a id="sym-1702627"></a>

## boost::multiprecision::backends::logged_adaptor::default_variable_precision_options

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/logged_adaptor.hpp, строка 211 · function

```
variable_precision_options boost::multiprecision::backends::logged_adaptor::default_variable_precision_options()
```

Возвращает результат Backend::default_variable_precision_options без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 211–214

```
213 Возвращает Backend::default_variable_precision_options()
```

<a id="sym-1702628"></a>

## boost::multiprecision::backends::logged_adaptor::thread_default_variable_precision_options

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/logged_adaptor.hpp, строка 215 · function

```
variable_precision_options boost::multiprecision::backends::logged_adaptor::thread_default_variable_precision_options()
```

Возвращает результат Backend::thread_default_variable_precision_options без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 215–218

```
217 Возвращает Backend::thread_default_variable_precision_options()
```

<a id="sym-1702629"></a>

## boost::multiprecision::backends::logged_adaptor::default_variable_precision_options

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/logged_adaptor.hpp, строка 219 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::logged_adaptor::default_variable_precision_options(variable_precision_options opts)
```

Передаёт управление Backend::default_variable_precision_options с аргументами opts. Сам вызов записан как отдельная инструкция.

AST · строки 219–222

```
221 Вызывает Backend::default_variable_precision_options(opts)
```

<a id="sym-1702630"></a>

## boost::multiprecision::backends::logged_adaptor::thread_default_variable_precision_options

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/logged_adaptor.hpp, строка 223 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::logged_adaptor::thread_default_variable_precision_options(variable_precision_options opts)
```

Передаёт управление Backend::thread_default_variable_precision_options с аргументами opts. Сам вызов записан как отдельная инструкция.

AST · строки 223–226

```
225 Вызывает Backend::thread_default_variable_precision_options(opts)
```

<a id="sym-1702631"></a>

## boost::multiprecision::backends::unwrap_logged_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/logged_adaptor.hpp, строка 230 · function

```
const T & boost::multiprecision::backends::unwrap_logged_type(const T & a)
```

Границы Ctags · строки 230–230

```
230 Возвращает a
```

<a id="sym-1702632"></a>

## boost::multiprecision::backends::unwrap_logged_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/logged_adaptor.hpp, строка 232 · function

```
const Backend & boost::multiprecision::backends::unwrap_logged_type(const logged_adaptor<Backend> & a)
```

Возвращает результат a.value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 232–232

```
232 Возвращает a.value()
```

<a id="sym-1702633"></a>

## boost::multiprecision::backends::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/logged_adaptor.hpp, строка 365 · function

```
boost::multiprecision::backends::eval_convert_to(R * result,const logged_adaptor<Backend> & val)
```

AST · строки 365–371

```
367 Объявляет — using default_ops::eval_convert_to;
368 Вызывает log_prefix_event(val.value(), "convert_to")
369 Вызывает eval_convert_to(result, val.value())
370 Вызывает log_postfix_event(val.value(), *result, "convert_to")
```

<a id="sym-1702634"></a>

## boost::multiprecision::backends::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/logged_adaptor.hpp, строка 374 · function

```
void boost::multiprecision::backends::eval_convert_to(logged_adaptor<R> * result,const logged_adaptor<Backend> & val)
```

AST · строки 374–380

```
376 Объявляет — using default_ops::eval_convert_to;
377 Вызывает log_prefix_event(val.value(), "convert_to")
378 Вызывает eval_convert_to(&result->value(), val.value())
379 Вызывает log_postfix_event(val.value(), &result->value(), "convert_to")
```

<a id="sym-1702635"></a>

## boost::multiprecision::backends::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/logged_adaptor.hpp, строка 382 · function

```
void boost::multiprecision::backends::eval_convert_to(logged_adaptor<R> * result,const Backend & val)
```

AST · строки 382–388

```
384 Объявляет — using default_ops::eval_convert_to;
385 Вызывает log_prefix_event(val, "convert_to")
386 Вызывает eval_convert_to(&result->value(), val)
387 Вызывает log_postfix_event(val, &result->value(), "convert_to")
```

<a id="sym-1702636"></a>

## boost::multiprecision::backends::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/logged_adaptor.hpp, строка 391 · function

```
void boost::multiprecision::backends::eval_convert_to(std::complex<float> * result,const logged_adaptor<Backend> & val)
```

AST · строки 391–397

```
393 Объявляет — using default_ops::eval_convert_to;
394 Вызывает log_prefix_event(val.value(), "convert_to")
395 Вызывает eval_convert_to(result, val.value())
396 Вызывает log_postfix_event(val.value(), *result, "convert_to")
```

<a id="sym-1702637"></a>

## boost::multiprecision::backends::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/logged_adaptor.hpp, строка 399 · function

```
void boost::multiprecision::backends::eval_convert_to(std::complex<double> * result,const logged_adaptor<Backend> & val)
```

AST · строки 399–405

```
401 Объявляет — using default_ops::eval_convert_to;
402 Вызывает log_prefix_event(val.value(), "convert_to")
403 Вызывает eval_convert_to(result, val.value())
404 Вызывает log_postfix_event(val.value(), *result, "convert_to")
```

<a id="sym-1702638"></a>

## boost::multiprecision::backends::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/logged_adaptor.hpp, строка 407 · function

```
void boost::multiprecision::backends::eval_convert_to(std::complex<long double> * result,const logged_adaptor<Backend> & val)
```

AST · строки 407–413

```
409 Объявляет — using default_ops::eval_convert_to;
410 Вызывает log_prefix_event(val.value(), "convert_to")
411 Вызывает eval_convert_to(result, val.value())
412 Вызывает log_postfix_event(val.value(), *result, "convert_to")
```

<a id="sym-1702639"></a>

## boost::multiprecision::backends::eval_frexp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/logged_adaptor.hpp, строка 417 · function

```
void boost::multiprecision::backends::eval_frexp(logged_adaptor<Backend> & result,const logged_adaptor<Backend> & arg,Exp * exp)
```

AST · строки 417–422

```
419 Вызывает log_prefix_event(arg.value(), "frexp")
420 Вызывает eval_frexp(result.value(), arg.value(), exp)
421 Вызывает log_postfix_event(result.value(), *exp, "frexp")
```

<a id="sym-1702640"></a>

## boost::multiprecision::backends::eval_ldexp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/logged_adaptor.hpp, строка 425 · function

```
void boost::multiprecision::backends::eval_ldexp(logged_adaptor<Backend> & result,const logged_adaptor<Backend> & arg,Exp exp)
```

AST · строки 425–430

```
427 Вызывает log_prefix_event(arg.value(), "ldexp")
428 Вызывает eval_ldexp(result.value(), arg.value(), exp)
429 Вызывает log_postfix_event(result.value(), exp, "ldexp")
```

<a id="sym-1702641"></a>

## boost::multiprecision::backends::eval_scalbn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/logged_adaptor.hpp, строка 433 · function

```
void boost::multiprecision::backends::eval_scalbn(logged_adaptor<Backend> & result,const logged_adaptor<Backend> & arg,Exp exp)
```

AST · строки 433–439

```
435 Объявляет — using default_ops::eval_scalbn;
436 Вызывает log_prefix_event(arg.value(), "scalbn")
437 Вызывает eval_scalbn(result.value(), arg.value(), exp)
438 Вызывает log_postfix_event(result.value(), exp, "scalbn")
```

<a id="sym-1702642"></a>

## boost::multiprecision::backends::eval_ilogb

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/logged_adaptor.hpp, строка 442 · function

```
Backend::exponent_type boost::multiprecision::backends::eval_ilogb(const logged_adaptor<Backend> & arg)
```

AST · строки 442–449

```
444 Объявляет — using default_ops::eval_ilogb;
445 Вызывает log_prefix_event(arg.value(), "ilogb")
446 Объявляет — typename Backend::exponent_type r = eval_ilogb(arg.value());
447 Вызывает log_postfix_event(arg.value(), "ilogb")
448 Возвращает r
```

<a id="sym-1702643"></a>

## boost::multiprecision::backends::eval_fpclassify

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/logged_adaptor.hpp, строка 456 · function

```
boost::multiprecision::backends::eval_fpclassify(const logged_adaptor<Backend> & arg)
```

AST · строки 456–463

```
458 Объявляет — using default_ops::eval_fpclassify;
459 Вызывает log_prefix_event(arg.value(), "fpclassify")
460 Объявляет — int r = eval_fpclassify(arg.value());
461 Вызывает log_postfix_event(arg.value(), r, "fpclassify")
462 Возвращает r
```

<a id="sym-1702644"></a>

## boost::multiprecision::backends::eval_left_shift

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/logged_adaptor.hpp, строка 501 · function

```
boost::multiprecision::backends::eval_left_shift(logged_adaptor<Backend> & arg,std::size_t a)
```

AST · строки 501–507

```
503 Объявляет — using default_ops::eval_left_shift;
504 Вызывает log_prefix_event(arg.value(), a, "<<=")
505 Вызывает eval_left_shift(arg.value(), a)
506 Вызывает log_postfix_event(arg.value(), "<<=")
```

<a id="sym-1702645"></a>

## boost::multiprecision::backends::eval_left_shift

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/logged_adaptor.hpp, строка 509 · function

```
void boost::multiprecision::backends::eval_left_shift(logged_adaptor<Backend> & arg,const logged_adaptor<Backend> & a,std::size_t b)
```

AST · строки 509–515

```
511 Объявляет — using default_ops::eval_left_shift;
512 Вызывает log_prefix_event(arg.value(), a, b, "<<")
513 Вызывает eval_left_shift(arg.value(), a.value(), b)
514 Вызывает log_postfix_event(arg.value(), "<<")
```

<a id="sym-1702646"></a>

## boost::multiprecision::backends::eval_right_shift

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/logged_adaptor.hpp, строка 517 · function

```
void boost::multiprecision::backends::eval_right_shift(logged_adaptor<Backend> & arg,std::size_t a)
```

AST · строки 517–523

```
519 Объявляет — using default_ops::eval_right_shift;
520 Вызывает log_prefix_event(arg.value(), a, ">>=")
521 Вызывает eval_right_shift(arg.value(), a)
522 Вызывает log_postfix_event(arg.value(), ">>=")
```

<a id="sym-1702647"></a>

## boost::multiprecision::backends::eval_right_shift

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/logged_adaptor.hpp, строка 525 · function

```
void boost::multiprecision::backends::eval_right_shift(logged_adaptor<Backend> & arg,const logged_adaptor<Backend> & a,std::size_t b)
```

AST · строки 525–531

```
527 Объявляет — using default_ops::eval_right_shift;
528 Вызывает log_prefix_event(arg.value(), a, b, ">>")
529 Вызывает eval_right_shift(arg.value(), a.value(), b)
530 Вызывает log_postfix_event(arg.value(), ">>")
```

<a id="sym-1702648"></a>

## boost::multiprecision::backends::eval_integer_modulus

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/logged_adaptor.hpp, строка 534 · function

```
T boost::multiprecision::backends::eval_integer_modulus(const logged_adaptor<Backend> & arg,const T & a)
```

AST · строки 534–541

```
536 Объявляет — using default_ops::eval_integer_modulus;
537 Вызывает log_prefix_event(arg.value(), a, "integer-modulus")
538 Объявляет — T r = eval_integer_modulus(arg.value(), a);
539 Вызывает log_postfix_event(arg.value(), r, "integer-modulus")
540 Возвращает r
```

<a id="sym-1702649"></a>

## boost::multiprecision::backends::eval_lsb

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/logged_adaptor.hpp, строка 544 · function

```
std::size_t boost::multiprecision::backends::eval_lsb(const logged_adaptor<Backend> & arg)
```

AST · строки 544–551

```
546 Объявляет — using default_ops::eval_lsb;
547 Вызывает log_prefix_event(arg.value(), "least-significant-bit")
548 Объявляет — std::size_t r = eval_lsb(arg.value());
549 Вызывает log_postfix_event(arg.value(), r, "least-significant-bit")
550 Возвращает r
```

<a id="sym-1702650"></a>

## boost::multiprecision::backends::eval_msb

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/logged_adaptor.hpp, строка 554 · function

```
std::size_t boost::multiprecision::backends::eval_msb(const logged_adaptor<Backend> & arg)
```

AST · строки 554–561

```
556 Объявляет — using default_ops::eval_msb;
557 Вызывает log_prefix_event(arg.value(), "most-significant-bit")
558 Объявляет — std::size_t r = eval_msb(arg.value());
559 Вызывает log_postfix_event(arg.value(), r, "most-significant-bit")
560 Возвращает r
```

<a id="sym-1702651"></a>

## boost::multiprecision::backends::eval_bit_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/logged_adaptor.hpp, строка 564 · function

```
bool boost::multiprecision::backends::eval_bit_test(const logged_adaptor<Backend> & arg,std::size_t a)
```

AST · строки 564–571

```
566 Объявляет — using default_ops::eval_bit_test;
567 Вызывает log_prefix_event(arg.value(), a, "bit-test")
568 Объявляет — bool r = eval_bit_test(arg.value(), a);
569 Вызывает log_postfix_event(arg.value(), r, "bit-test")
570 Возвращает r
```

<a id="sym-1702652"></a>

## boost::multiprecision::backends::eval_bit_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/logged_adaptor.hpp, строка 574 · function

```
void boost::multiprecision::backends::eval_bit_set(const logged_adaptor<Backend> & arg,std::size_t a)
```

AST · строки 574–580

```
576 Объявляет — using default_ops::eval_bit_set;
577 Вызывает log_prefix_event(arg.value(), a, "bit-set")
578 Вызывает eval_bit_set(arg.value(), a)
579 Вызывает log_postfix_event(arg.value(), arg, "bit-set")
```

<a id="sym-1702653"></a>

## boost::multiprecision::backends::eval_bit_unset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/logged_adaptor.hpp, строка 582 · function

```
void boost::multiprecision::backends::eval_bit_unset(const logged_adaptor<Backend> & arg,std::size_t a)
```

AST · строки 582–588

```
584 Объявляет — using default_ops::eval_bit_unset;
585 Вызывает log_prefix_event(arg.value(), a, "bit-unset")
586 Вызывает eval_bit_unset(arg.value(), a)
587 Вызывает log_postfix_event(arg.value(), arg, "bit-unset")
```

<a id="sym-1702654"></a>

## boost::multiprecision::backends::eval_bit_flip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/logged_adaptor.hpp, строка 590 · function

```
void boost::multiprecision::backends::eval_bit_flip(const logged_adaptor<Backend> & arg,std::size_t a)
```

AST · строки 590–596

```
592 Объявляет — using default_ops::eval_bit_flip;
593 Вызывает log_prefix_event(arg.value(), a, "bit-flip")
594 Вызывает eval_bit_flip(arg.value(), a)
595 Вызывает log_postfix_event(arg.value(), arg, "bit-flip")
```

<a id="sym-1702655"></a>

## boost::multiprecision::backends::eval_signbit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/logged_adaptor.hpp, строка 641 · function

```
boost::multiprecision::backends::eval_signbit(const logged_adaptor<Backend> & val)
```

AST · строки 641–645

```
643 Объявляет — using default_ops::eval_signbit;
644 Возвращает eval_signbit(val.value())
```

<a id="sym-1702656"></a>

## boost::multiprecision::backends::hash_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/logged_adaptor.hpp, строка 648 · function

```
std::size_t boost::multiprecision::backends::hash_value(const logged_adaptor<Backend> & val)
```

AST · строки 648–651

```
650 Возвращает hash_value(val.value())
```

<a id="sym-1702657"></a>

## boost::multiprecision::backends::numerator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/logged_adaptor.hpp, строка 655 · function

```
std::enable_if<number_category<Backend>::value==number_kind_rational,typename number<logged_adaptor<Backend>,ExpressionTemplates>::value_type>::type boost::multiprecision::backends::numerator(const number<logged_adaptor<Backend>,ExpressionTemplates> & arg)
```

AST · строки 655–659

```
657 Объявляет — number<Backend, ExpressionTemplates> t(arg.backend().value());
658 Возвращает numerator(t).backend()
```

<a id="sym-1702658"></a>

## boost::multiprecision::backends::denominator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/logged_adaptor.hpp, строка 662 · function

```
std::enable_if<number_category<Backend>::value==number_kind_rational,typename number<logged_adaptor<Backend>,ExpressionTemplates>::value_type>::type boost::multiprecision::backends::denominator(const number<logged_adaptor<Backend>,ExpressionTemplates> & arg)
```

AST · строки 662–666

```
664 Объявляет — number<Backend, ExpressionTemplates> t(arg.backend().value());
665 Возвращает denominator(t).backend()
```

<a id="sym-1702659"></a>

## boost::multiprecision::backends::eval_set_real

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/logged_adaptor.hpp, строка 669 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::eval_set_real(To & to,const logged_adaptor<From> & from)
```

AST · строки 669–675

```
671 Объявляет — using default_ops::eval_set_real;
672 Вызывает log_prefix_event(to, from.value(), "Set real part")
673 Вызывает eval_set_real(to, from.value())
674 Вызывает log_postfix_event(to, from.value(), "Set real part")
```

<a id="sym-1702660"></a>

## boost::multiprecision::backends::eval_set_real

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/logged_adaptor.hpp, строка 677 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::eval_set_real(logged_adaptor<To> & to,const logged_adaptor<From> & from)
```

AST · строки 677–683

```
679 Объявляет — using default_ops::eval_set_real;
680 Вызывает log_prefix_event(to.value(), from.value(), "Set real part")
681 Вызывает eval_set_real(to.value(), from.value())
682 Вызывает log_postfix_event(to.value(), from.value(), "Set real part")
```

<a id="sym-1702661"></a>

## boost::multiprecision::backends::eval_set_real

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/logged_adaptor.hpp, строка 685 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::eval_set_real(logged_adaptor<To> & to,const From & from)
```

AST · строки 685–691

```
687 Объявляет — using default_ops::eval_set_real;
688 Вызывает log_prefix_event(to.value(), from, "Set real part")
689 Вызывает eval_set_real(to.value(), from)
690 Вызывает log_postfix_event(to.value(), from, "Set real part")
```

<a id="sym-1702662"></a>

## boost::multiprecision::backends::eval_set_imag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/logged_adaptor.hpp, строка 694 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::eval_set_imag(To & to,const logged_adaptor<From> & from)
```

AST · строки 694–700

```
696 Объявляет — using default_ops::eval_set_imag;
697 Вызывает log_prefix_event(to, from.value(), "Set imag part")
698 Вызывает eval_set_imag(to, from.value())
699 Вызывает log_postfix_event(to, from.value(), "Set imag part")
```

<a id="sym-1702663"></a>

## boost::multiprecision::backends::eval_set_imag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/logged_adaptor.hpp, строка 702 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::eval_set_imag(logged_adaptor<To> & to,const logged_adaptor<From> & from)
```

AST · строки 702–708

```
704 Объявляет — using default_ops::eval_set_imag;
705 Вызывает log_prefix_event(to.value(), from.value(), "Set imag part")
706 Вызывает eval_set_imag(to.value(), from.value())
707 Вызывает log_postfix_event(to.value(), from.value(), "Set imag part")
```

<a id="sym-1702664"></a>

## boost::multiprecision::backends::eval_set_imag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/logged_adaptor.hpp, строка 710 · function

```
BOOST_MP_CXX14_CONSTEXPR void boost::multiprecision::backends::eval_set_imag(logged_adaptor<To> & to,const From & from)
```

AST · строки 710–716

```
712 Объявляет — using default_ops::eval_set_imag;
713 Вызывает log_prefix_event(to.value(), from, "Set imag part")
714 Вызывает eval_set_imag(to.value(), from)
715 Вызывает log_postfix_event(to.value(), from, "Set imag part")
```

<a id="sym-1702665"></a>

## boost::multiprecision::backends::assign_components

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/logged_adaptor.hpp, строка 743 · function

```
boost::multiprecision::backends::assign_components(logged_adaptor<T> & result,const V & v1,const U & v2)
```

AST · строки 743–747

```
745 Объявляет — using default_ops::assign_components;
746 Вызывает assign_components(result.value(), unwrap_logged_type(v1), unwrap_logged_type(v2))
```

<a id="sym-1702666"></a>

## std::numeric_limits::number_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/logged_adaptor.hpp, строка 800 · function

```
std::numeric_limits::number_type(min)
```

AST · строки 800–800

```
800 Возвращает (base_type::min)()
```

<a id="sym-1702667"></a>

## std::numeric_limits::number_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/logged_adaptor.hpp, строка 801 · function

```
std::numeric_limits::number_type(max)
```

AST · строки 801–801

```
801 Возвращает (base_type::max)()
```

<a id="sym-1702668"></a>

## std::numeric_limits::lowest

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/logged_adaptor.hpp, строка 802 · function

```
number_type std::numeric_limits::lowest()
```

AST · строки 802–802

```
802 Возвращает -(max)()
```

<a id="sym-1702669"></a>

## std::numeric_limits::epsilon

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/logged_adaptor.hpp, строка 803 · function

```
number_type std::numeric_limits::epsilon()
```

Возвращает результат base_type::epsilon без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 803–803

```
803 Возвращает base_type::epsilon()
```

<a id="sym-1702670"></a>

## std::numeric_limits::round_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/logged_adaptor.hpp, строка 804 · function

```
number_type std::numeric_limits::round_error()
```

AST · строки 804–804

```
804 Возвращает epsilon() / 2
```

<a id="sym-1702671"></a>

## std::numeric_limits::infinity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/logged_adaptor.hpp, строка 805 · function

```
number_type std::numeric_limits::infinity()
```

Возвращает результат base_type::infinity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 805–805

```
805 Возвращает base_type::infinity()
```

<a id="sym-1702672"></a>

## std::numeric_limits::quiet_NaN

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/logged_adaptor.hpp, строка 806 · function

```
number_type std::numeric_limits::quiet_NaN()
```

Возвращает результат base_type::quiet_NaN без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 806–806

```
806 Возвращает base_type::quiet_NaN()
```

<a id="sym-1702673"></a>

## std::numeric_limits::signaling_NaN

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/logged_adaptor.hpp, строка 807 · function

```
number_type std::numeric_limits::signaling_NaN()
```

Возвращает результат base_type::signaling_NaN без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 807–807

```
807 Возвращает base_type::signaling_NaN()
```

<a id="sym-1702674"></a>

## std::numeric_limits::denorm_min

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/logged_adaptor.hpp, строка 808 · function

```
number_type std::numeric_limits::denorm_min()
```

Возвращает результат base_type::denorm_min без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 808–808

```
808 Возвращает base_type::denorm_min()
```

<a id="sym-1702675"></a>

## boost::multiprecision::detail::check_small_factors

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/miller_rabin.hpp, строка 22 · function

```
bool boost::multiprecision::detail::check_small_factors(const I & n)
```

AST · строки 22–104

```
24 Объявляет — constexpr std::uint32_t small_factors1[] = { 3u, 5u, 7u, 11u, 13u, 17u, 19u, 23u};
26 Объявляет — constexpr std::uint32_t pp1 = 223092870u;
28 Объявляет — std::uint32_t m1 = integer_modulus(n, pp1);
30 Цикл — for (std::size_t i = 0; i < sizeof(small_factors1) / sizeof(small_factors1[0]); ++i)
32   Вызывает BOOST_MP_ASSERT(pp1 % small_factors1[i] == 0)
33   Если (m1 % small_factors1[i] == 0)
34     Возвращает false
37 Объявляет — constexpr std::uint32_t small_factors2[] = { 29u, 31u, 37u, 41u, 43u, 47u};
39 Объявляет — constexpr std::uint32_t pp2 = 2756205443u;
41 Записывает в m1 значение integer_modulus(n, pp2)
43 Цикл — for (std::size_t i = 0; i < sizeof(small_factors2) / sizeof(small_factors2[0]); ++i)
45   Вызывает BOOST_MP_ASSERT(pp2 % small_factors2[i] == 0)
46   Если (m1 % small_factors2[i] == 0)
47     Возвращает false
50 Объявляет — constexpr std::uint32_t small_factors3[] = { 53u, 59u, 61u, 67u, 71u};
52 Объявляет — constexpr std::uint32_t pp3 = 907383479u;
54 Записывает в m1 значение integer_modulus(n, pp3)
56 Цикл — for (std::size_t i = 0; i < sizeof(small_factors3) / sizeof(small_factors3[0]); ++i)
58   Вызывает BOOST_MP_ASSERT(pp3 % small_factors3[i] == 0)
59   Если (m1 % small_factors3[i] == 0)
60     Возвращает false
63 Объявляет — constexpr std::uint32_t small_factors4[] = { 73u, 79u, 83u, 89u, 97u};
65 Объявляет — constexpr std::uint32_t pp4 = 4132280413u;
67 Записывает в m1 значение integer_modulus(n, pp4)
69 Цикл — for (std::size_t i = 0; i < sizeof(small_factors4) / sizeof(small_factors4[0]); ++i)
71   Вызывает BOOST_MP_ASSERT(pp4 % small_factors4[i] == 0)
72   Если (m1 % small_factors4[i] == 0)
73     Возвращает false
76 Объявляет — constexpr std::uint32_t small_factors5[6][4] = { {101u, 103u, 107u, 109u}, {113u, 127u, 131u, 137u}, {139u, 149u, 151u, 157u}, {163u, 167u, 173u, 179u}, {181u, 191u, 193u, 197u}, {199u, 211u, 223u, 227u}};
83 Объявляет — constexpr std::uint32_t pp5[6] = { 121330189u, 113u * 127u * 131u * 137u, 139u * 149u * 151u * 157u, 163u * 167u * 173u * 179u, 181u * 191u * 193u * 197u, 199u * 211u * 223u * 227u};
92 Цикл — for (std::size_t k = 0; k < sizeof(pp5) / sizeof(*pp5); ++k)
94   Записывает в m1 значение integer_modulus(n, pp5[k])
96   Цикл — for (std::size_t i = 0; i < 4; ++i)
98     Вызывает BOOST_MP_ASSERT(pp5[k] % small_factors5[k][i] == 0)
99     Если (m1 % small_factors5[k][i] == 0)
100       Возвращает false
103 Возвращает true
```

<a id="sym-1702676"></a>

## boost::multiprecision::detail::is_small_prime

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/miller_rabin.hpp, строка 106 · function

```
bool boost::multiprecision::detail::is_small_prime(std::size_t n)
```

AST · строки 106–122

```
108 Объявляет — constexpr unsigned char p[] = { 3u, 5u, 7u, 11u, 13u, 17u, 19u, 23u, 29u, 31u, 37u, 41u, 43u, 47u, 53u, 59u, 61u, 67u, 71u, 73u, 79u, 83u, 89u, 97u, 101u, 103u, 107u, 109u, 113u, 127u, 131u, 137u, 139u, 149u, 151u, 157u, 163u, 167u, 173u, 179u, 181u, 191u, 193u, 197u, 199u, 211u, 223u, 227u};
116 Цикл — for (std::size_t i = 0; i < sizeof(p) / sizeof(*p); ++i)
118   Если (n == p[i])
119     Возвращает true
121 Возвращает false
```

<a id="sym-1702677"></a>

## boost::multiprecision::detail::cast_to_unsigned

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/miller_rabin.hpp, строка 126 · function

```
std::enable_if<std::is_convertible<I,unsigned>::value,unsigned>::type boost::multiprecision::detail::cast_to_unsigned(const I & val)
```

AST · строки 126–129

```
128 Возвращает static_cast<unsigned>(val)
```

<a id="sym-1702678"></a>

## boost::multiprecision::detail::cast_to_unsigned

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/miller_rabin.hpp, строка 132 · function

```
std::enable_if<!std::is_convertible<I,unsigned>::value,unsigned>::type boost::multiprecision::detail::cast_to_unsigned(const I & val)
```

AST · строки 132–135

```
134 Возвращает val.template convert_to<unsigned>()
```

<a id="sym-1702679"></a>

## boost::multiprecision::miller_rabin_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/miller_rabin.hpp, строка 141 · function

```
std::enable_if<number_category<I>::value==number_kind_integer,bool>::type boost::multiprecision::miller_rabin_test(const I & n,std::size_t trials,Engine & gen)
```

AST · строки 141–195

```
143 Операция — using number_type = I;
145 Если (n == 2)
146   Возвращает true
147 Если (bit_test(n, 0) == 0)
148   Возвращает false
149 Если (n <= 227)
150   Возвращает detail::is_small_prime(detail::cast_to_unsigned(n))
152 Если (!detail::check_small_factors(n))
153   Возвращает false
155 Объявляет — number_type nm1 = n - 1;
159 Объявляет — number_type q(228), x, y;
160 Записывает в x значение powm(q, nm1, n)
161 Если (x != 1u)
162   Возвращает false
164 Записывает в q значение n - 1
165 Объявляет — std::size_t k = lsb(q);
166 Обновляет q операцией >>= с k
169 Объявляет — boost::multiprecision::uniform_int_distribution<number_type> dist(2, n - 2);
174 Цикл — for (std::size_t i = 0; i < trials; ++i)
176   Записывает в x значение dist(gen)
177   Записывает в y значение powm(x, q, n)
178   Объявляет — std::size_t j = 0;
179   Цикл с условием — while (true)
181     Если (y == nm1)
182       Выходит из ближайшего цикла или switch — break;
183     Если (y == 1)
185       Если (j == 0)
186         Выходит из ближайшего цикла или switch — break;
187       Возвращает false
189     Если (++j == k)
190       Возвращает false
191     Записывает в y значение powm(y, 2, n)
194 Возвращает true
```

<a id="sym-1702680"></a>

## boost::multiprecision::miller_rabin_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/miller_rabin.hpp, строка 199 · function

```
std::enable_if<number_category<I>::value==number_kind_integer,bool>::type boost::multiprecision::miller_rabin_test(const I & x,std::size_t trials)
```

AST · строки 199–203

```
201 Объявляет — static std::mt19937 gen;
202 Возвращает miller_rabin_test(x, trials, gen)
```

<a id="sym-1702681"></a>

## boost::multiprecision::miller_rabin_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/miller_rabin.hpp, строка 206 · function

```
bool boost::multiprecision::miller_rabin_test(const detail::expression<tag,Arg1,Arg2,Arg3,Arg4> & n,std::size_t trials,Engine & gen)
```

AST · строки 206–210

```
208 Операция — using number_type = typename detail::expression<tag, Arg1, Arg2, Arg3, Arg4>::result_type;
209 Возвращает miller_rabin_test(number_type(n), trials, gen)
```

<a id="sym-1702682"></a>

## boost::multiprecision::miller_rabin_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/miller_rabin.hpp, строка 213 · function

```
bool boost::multiprecision::miller_rabin_test(const detail::expression<tag,Arg1,Arg2,Arg3,Arg4> & n,std::size_t trials)
```

AST · строки 213–217

```
215 Операция — using number_type = typename detail::expression<tag, Arg1, Arg2, Arg3, Arg4>::result_type;
216 Возвращает miller_rabin_test(number_type(n), trials)
```

<a id="sym-1702683"></a>

## boost::multiprecision::backends::detail::mpc_copy_precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 40 · function

```
void boost::multiprecision::backends::detail::mpc_copy_precision(mpc_t dest,const mpc_t src)
```

AST · строки 40–46

```
42 Объявляет — mpfr_prec_t p_dest = mpc_get_prec(dest);
43 Объявляет — mpfr_prec_t p_src = mpc_get_prec(src);
44 Если (p_dest != p_src)
45   Вызывает mpc_set_prec(dest, p_src)
```

<a id="sym-1702684"></a>

## boost::multiprecision::backends::detail::mpc_copy_precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 47 · function

```
void boost::multiprecision::backends::detail::mpc_copy_precision(mpc_t dest,const mpc_t src1,const mpc_t src2)
```

AST · строки 47–56

```
49 Объявляет — mpfr_prec_t p_dest = mpc_get_prec(dest);
50 Объявляет — mpfr_prec_t p_src1 = mpc_get_prec(src1);
51 Объявляет — mpfr_prec_t p_src2 = mpc_get_prec(src2);
52 Если (p_src2 > p_src1)
53   Записывает в p_src1 значение p_src2
54 Если (p_dest != p_src1)
55   Вызывает mpc_set_prec(dest, p_src1)
```

<a id="sym-1702685"></a>

## boost::multiprecision::backends::detail::mpc_complex_imp::mpc_complex_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 71 · function

```
boost::multiprecision::backends::detail::mpc_complex_imp::mpc_complex_imp()
```

AST · строки 71–75

```
73 Вызывает mpc_init2(m_data, multiprecision::detail::digits10_2_2(digits10 ? digits10 : (unsigned)get_default_precision()))
74 Вызывает mpc_set_ui(m_data, 0u, GMP_RNDN)
```

<a id="sym-1702686"></a>

## boost::multiprecision::backends::detail::mpc_complex_imp::mpc_complex_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 76 · function

```
boost::multiprecision::backends::detail::mpc_complex_imp::mpc_complex_imp(unsigned digits2)
```

AST · строки 76–80

```
78 Вызывает mpc_init2(m_data, digits2)
79 Вызывает mpc_set_ui(m_data, 0u, GMP_RNDN)
```

<a id="sym-1702687"></a>

## boost::multiprecision::backends::detail::mpc_complex_imp::mpc_complex_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 82 · function

```
boost::multiprecision::backends::detail::mpc_complex_imp::mpc_complex_imp(const mpc_complex_imp & o)
```

AST · строки 82–87

```
84 Вызывает mpc_init2(m_data, preserve_source_precision() ? mpc_get_prec(o.data()) : boost::multiprecision::detail::digits10_2_2(get_default_precision()))
85 Если (o.m_data[0].re[0]._mpfr_d)
86   Вызывает mpc_set(m_data, o.m_data, GMP_RNDN)
```

<a id="sym-1702688"></a>

## boost::multiprecision::backends::detail::mpc_complex_imp::mpc_complex_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 89 · function

```
boost::multiprecision::backends::detail::mpc_complex_imp::mpc_complex_imp(mpc_complex_imp && o)
```

AST · строки 89–104

```
91 Объявляет — mpfr_prec_t binary_default_precision = boost::multiprecision::detail::digits10_2_2(get_default_precision());
92 Если ((this->get_default_options() != variable_precision_options::preserve_target_precision) || (mpc_get_prec(o.data()) == binary_default_precision))
94   Записывает в m_data[0] значение o.m_data[0]
95   Записывает в o.m_data[0].re[0]._mpfr_d значение nullptr
97 Иначе
100   Вызывает mpc_init2(m_data, binary_default_precision)
101   Если (o.m_data[0].re[0]._mpfr_d)
102     Вызывает mpc_set(m_data, o.m_data, GMP_RNDN)
```

<a id="sym-1702689"></a>

## boost::multiprecision::backends::detail::mpc_complex_imp::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 105 · function

```
mpc_complex_imp & boost::multiprecision::backends::detail::mpc_complex_imp::operator =(const mpc_complex_imp & o)
```

Границы Ctags · строки 105–118

```
107 Если ((o.m_data[0].re[0]._mpfr_d) && (this != &o))
109   Если (m_data[0].re[0]._mpfr_d == nullptr)
110     Вызывает mpc_init2(m_data, preserve_source_precision() ? mpc_get_prec(o.m_data) : boost::multiprecision::detail::digits10_2_2(get_default_precision()))
111   Иначе
111     Если (preserve_source_precision() && (mpc_get_prec(o.data()) != mpc_get_prec(data())))
113       Вызывает mpc_set_prec(m_data, mpc_get_prec(o.m_data))
115   Вызывает mpc_set(m_data, o.m_data, GMP_RNDN)
117 Возвращает *this
```

<a id="sym-1702690"></a>

## boost::multiprecision::backends::detail::mpc_complex_imp::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 120 · function

```
mpc_complex_imp & boost::multiprecision::backends::detail::mpc_complex_imp::operator =(mpc_complex_imp && o)
```

Границы Ctags · строки 120–127

```
122 Если ((this->get_default_options() != variable_precision_options::preserve_target_precision) || (mpc_get_prec(o.data()) == mpc_get_prec(data())))
123   Вызывает mpc_swap(m_data, o.m_data)
124 Иначе
125   Записывает в *this значение static_cast<const mpc_complex_imp&>(o)
126 Возвращает *this
```

<a id="sym-1702691"></a>

## boost::multiprecision::backends::detail::mpc_complex_imp::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 130 · function

```
mpc_complex_imp & boost::multiprecision::backends::detail::mpc_complex_imp::operator =(unsigned long long i)
```

Границы Ctags · строки 130–136

```
132 Если (m_data[0].re[0]._mpfr_d == nullptr)
133   Вызывает mpc_init2(m_data, multiprecision::detail::digits10_2_2(digits10 ? digits10 : (unsigned)get_default_precision()))
134 Вызывает mpc_set_uj(data(), i, GMP_RNDN)
135 Возвращает *this
```

<a id="sym-1702692"></a>

## boost::multiprecision::backends::detail::mpc_complex_imp::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 137 · function

```
mpc_complex_imp & boost::multiprecision::backends::detail::mpc_complex_imp::operator =(long long i)
```

Границы Ctags · строки 137–143

```
139 Если (m_data[0].re[0]._mpfr_d == nullptr)
140   Вызывает mpc_init2(m_data, multiprecision::detail::digits10_2_2(digits10 ? digits10 : (unsigned)get_default_precision()))
141 Вызывает mpc_set_sj(data(), i, GMP_RNDN)
142 Возвращает *this
```

<a id="sym-1702693"></a>

## boost::multiprecision::backends::detail::mpc_complex_imp::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 145 · function

```
mpc_complex_imp & boost::multiprecision::backends::detail::mpc_complex_imp::operator =(unsigned long long i)
```

Границы Ctags · строки 145–151

```
147 Объявляет — mpfr_float_backend<digits10> f(0uL, mpc_get_prec(m_data));
148 Записывает в f значение i
149 Вызывает mpc_set_fr(this->data(), f.data(), GMP_RNDN)
150 Возвращает *this
```

<a id="sym-1702694"></a>

## boost::multiprecision::backends::detail::mpc_complex_imp::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 152 · function

```
mpc_complex_imp & boost::multiprecision::backends::detail::mpc_complex_imp::operator =(long long i)
```

Границы Ctags · строки 152–158

```
154 Объявляет — mpfr_float_backend<digits10> f(0uL, mpc_get_prec(m_data));
155 Записывает в f значение i
156 Вызывает mpc_set_fr(this->data(), f.data(), GMP_RNDN)
157 Возвращает *this
```

<a id="sym-1702695"></a>

## boost::multiprecision::backends::detail::mpc_complex_imp::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 161 · function

```
mpc_complex_imp & boost::multiprecision::backends::detail::mpc_complex_imp::operator =(unsigned long i)
```

Границы Ctags · строки 161–167

```
163 Если (m_data[0].re[0]._mpfr_d == nullptr)
164   Вызывает mpc_init2(m_data, multiprecision::detail::digits10_2_2(digits10 ? digits10 : (unsigned)get_default_precision()))
165 Вызывает mpc_set_ui(m_data, i, GMP_RNDN)
166 Возвращает *this
```

<a id="sym-1702696"></a>

## boost::multiprecision::backends::detail::mpc_complex_imp::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 168 · function

```
mpc_complex_imp & boost::multiprecision::backends::detail::mpc_complex_imp::operator =(long i)
```

Границы Ctags · строки 168–174

```
170 Если (m_data[0].re[0]._mpfr_d == nullptr)
171   Вызывает mpc_init2(m_data, multiprecision::detail::digits10_2_2(digits10 ? digits10 : (unsigned)get_default_precision()))
172 Вызывает mpc_set_si(m_data, i, GMP_RNDN)
173 Возвращает *this
```

<a id="sym-1702697"></a>

## boost::multiprecision::backends::detail::mpc_complex_imp::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 175 · function

```
mpc_complex_imp & boost::multiprecision::backends::detail::mpc_complex_imp::operator =(double d)
```

Границы Ctags · строки 175–181

```
177 Если (m_data[0].re[0]._mpfr_d == nullptr)
178   Вызывает mpc_init2(m_data, multiprecision::detail::digits10_2_2(digits10 ? digits10 : (unsigned)get_default_precision()))
179 Вызывает mpc_set_d(m_data, d, GMP_RNDN)
180 Возвращает *this
```

<a id="sym-1702698"></a>

## boost::multiprecision::backends::detail::mpc_complex_imp::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 182 · function

```
mpc_complex_imp & boost::multiprecision::backends::detail::mpc_complex_imp::operator =(long double d)
```

Границы Ctags · строки 182–188

```
184 Если (m_data[0].re[0]._mpfr_d == nullptr)
185   Вызывает mpc_init2(m_data, multiprecision::detail::digits10_2_2(digits10 ? digits10 : (unsigned)get_default_precision()))
186 Вызывает mpc_set_ld(m_data, d, GMP_RNDN)
187 Возвращает *this
```

<a id="sym-1702699"></a>

## boost::multiprecision::backends::detail::mpc_complex_imp::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 189 · function

```
mpc_complex_imp & boost::multiprecision::backends::detail::mpc_complex_imp::operator =(mpz_t i)
```

Границы Ctags · строки 189–195

```
191 Если (m_data[0].re[0]._mpfr_d == nullptr)
192   Вызывает mpc_init2(m_data, multiprecision::detail::digits10_2_2(digits10 ? digits10 : (unsigned)get_default_precision()))
193 Вызывает mpc_set_z(m_data, i, GMP_RNDN)
194 Возвращает *this
```

<a id="sym-1702700"></a>

## boost::multiprecision::backends::detail::mpc_complex_imp::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 196 · function

```
mpc_complex_imp & boost::multiprecision::backends::detail::mpc_complex_imp::operator =(gmp_int i)
```

Границы Ctags · строки 196–202

```
198 Если (m_data[0].re[0]._mpfr_d == nullptr)
199   Вызывает mpc_init2(m_data, multiprecision::detail::digits10_2_2(digits10 ? digits10 : (unsigned)get_default_precision()))
200 Вызывает mpc_set_z(m_data, i.data(), GMP_RNDN)
201 Возвращает *this
```

<a id="sym-1702701"></a>

## boost::multiprecision::backends::detail::mpc_complex_imp::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 204 · function

```
mpc_complex_imp & boost::multiprecision::backends::detail::mpc_complex_imp::operator =(int128_type val)
```

Границы Ctags · строки 204–209

```
206 Объявляет — gmp_int i;
207 Записывает в i значение val
208 Возвращает *this = i.data()
```

<a id="sym-1702702"></a>

## boost::multiprecision::backends::detail::mpc_complex_imp::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 210 · function

```
mpc_complex_imp & boost::multiprecision::backends::detail::mpc_complex_imp::operator =(uint128_type val)
```

Границы Ctags · строки 210–215

```
212 Объявляет — gmp_int i;
213 Записывает в i значение val
214 Возвращает *this = i.data()
```

<a id="sym-1702703"></a>

## boost::multiprecision::backends::detail::mpc_complex_imp::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 218 · function

```
mpc_complex_imp & boost::multiprecision::backends::detail::mpc_complex_imp::operator =(float128_type val)
```

Границы Ctags · строки 218–224

```
220 Объявляет — mpfr_float_backend<digits10> f;
221 Записывает в f значение val
222 Вызывает mpc_set_fr(this->m_data, f.data(), GMP_RNDN)
223 Возвращает *this
```

<a id="sym-1702704"></a>

## boost::multiprecision::backends::detail::mpc_complex_imp::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 227 · function

```
mpc_complex_imp & boost::multiprecision::backends::detail::mpc_complex_imp::operator =(const char * s)
```

Границы Ctags · строки 227–281

```
229 Объявляет — using default_ops::eval_fpclassify;
231 Если (m_data[0].re[0]._mpfr_d == nullptr)
232   Вызывает mpc_init2(m_data, multiprecision::detail::digits10_2_2(digits10 ? digits10 : (unsigned)get_default_precision()))
234 Объявляет — mpfr_float_backend<digits10> a(0uL, mpc_get_prec(m_data)), b(0uL, mpc_get_prec(m_data));
236 Если (s && (*s == '('))
238   Объявляет — std::string part;
239   Объявляет — const char* p = ++s;
240   Цикл с условием — while (*p && (*p != ',') && (*p != ')'))
241     Операция — ++p
242   Вызывает part.assign(s, p)
243   Если (part.size())
244     Записывает в a значение part.c_str()
245   Иначе
246     Записывает в a значение 0uL
247   Записывает в s значение p
248   Если (*p && (*p != ')'))
250     Операция — ++p
251     Цикл с условием — while (*p && (*p != ')'))
252       Операция — ++p
253     Вызывает part.assign(s + 1, p)
255   Иначе
256     Вызывает part.erase()
257   Если (part.size())
258     Записывает в b значение part.c_str()
259   Иначе
260     Записывает в b значение 0uL
262 Иначе
264   Записывает в a значение s
265   Записывает в b значение 0uL
268 Если (eval_fpclassify(a) == static_cast<int>(FP_NAN))
270   Вызывает mpc_set_fr(this->data(), a.data(), GMP_RNDN)
272 Иначе
272   Если (eval_fpclassify(b) == static_cast<int>(FP_NAN))
274     Вызывает mpc_set_fr(this->data(), b.data(), GMP_RNDN)
276   Иначе
278     Вызывает mpc_set_fr_fr(m_data, a.data(), b.data(), GMP_RNDN)
280 Возвращает *this
```

<a id="sym-1702705"></a>

## boost::multiprecision::backends::detail::mpc_complex_imp::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 282 · function

```
void boost::multiprecision::backends::detail::mpc_complex_imp::swap(mpc_complex_imp & o)
```

Передаёт управление mpc_swap с аргументами m_data, o.m_data. Сам вызов записан как отдельная инструкция.

AST · строки 282–285

```
284 Вызывает mpc_swap(m_data, o.m_data)
```

<a id="sym-1702706"></a>

## boost::multiprecision::backends::detail::mpc_complex_imp::str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 286 · function

```
std::string boost::multiprecision::backends::detail::mpc_complex_imp::str(std::streamsize digits,std::ios_base::fmtflags f) const
```

AST · строки 286–299

```
288 Вызывает BOOST_MP_ASSERT(m_data[0].re[0]._mpfr_d)
290 Объявляет — mpfr_float_backend<digits10> a(0uL, mpc_get_prec(m_data)), b(0uL, mpc_get_prec(m_data));
292 Вызывает mpc_real(a.data(), m_data, GMP_RNDN)
293 Вызывает mpc_imag(b.data(), m_data, GMP_RNDN)
295 Если (eval_is_zero(b))
296   Возвращает a.str(digits, f)
298 Возвращает "(" + a.str(digits, f) + "," + b.str(digits, f) + ")"
```

<a id="sym-1702707"></a>

## boost::multiprecision::backends::detail::mpc_complex_imp::~mpc_complex_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 300 · function

```
boost::multiprecision::backends::detail::mpc_complex_imp::~mpc_complex_imp()
```

AST · строки 300–304

```
302 Если (m_data[0].re[0]._mpfr_d)
303   Вызывает mpc_clear(m_data)
```

<a id="sym-1702708"></a>

## boost::multiprecision::backends::detail::mpc_complex_imp::negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 305 · function

```
void boost::multiprecision::backends::detail::mpc_complex_imp::negate()
```

AST · строки 305–309

```
307 Вызывает BOOST_MP_ASSERT(m_data[0].re[0]._mpfr_d)
308 Вызывает mpc_neg(m_data, m_data, GMP_RNDN)
```

<a id="sym-1702709"></a>

## boost::multiprecision::backends::detail::mpc_complex_imp::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 310 · function

```
int boost::multiprecision::backends::detail::mpc_complex_imp::compare(const mpc_complex_imp & o) const
```

AST · строки 310–314

```
312 Вызывает BOOST_MP_ASSERT(m_data[0].re[0]._mpfr_d && o.m_data[0].re[0]._mpfr_d)
313 Возвращает mpc_cmp(m_data, o.m_data)
```

<a id="sym-1702710"></a>

## boost::multiprecision::backends::detail::mpc_complex_imp::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 315 · function

```
int boost::multiprecision::backends::detail::mpc_complex_imp::compare(const mpc_complex_backend<digits10> & o) const
```

AST · строки 315–319

```
317 Вызывает BOOST_MP_ASSERT(m_data[0].re[0]._mpfr_d && o.m_data[0].re[0]._mpfr_d)
318 Возвращает mpc_cmp(m_data, o.data())
```

<a id="sym-1702711"></a>

## boost::multiprecision::backends::detail::mpc_complex_imp::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 320 · function

```
int boost::multiprecision::backends::detail::mpc_complex_imp::compare(long int i) const
```

AST · строки 320–324

```
322 Вызывает BOOST_MP_ASSERT(m_data[0].re[0]._mpfr_d)
323 Возвращает mpc_cmp_si(m_data, i)
```

<a id="sym-1702712"></a>

## boost::multiprecision::backends::detail::mpc_complex_imp::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 325 · function

```
int boost::multiprecision::backends::detail::mpc_complex_imp::compare(unsigned long int i) const
```

AST · строки 325–336

```
327 Вызывает BOOST_MP_ASSERT(m_data[0].re[0]._mpfr_d)
328 Объявляет — constexpr const unsigned long int max_val = (std::numeric_limits<long>::max)();
329 Если (i > max_val)
331   Объявляет — mpc_complex_imp d(mpc_get_prec(m_data));
332   Записывает в d значение i
333   Возвращает compare(d)
335 Возвращает mpc_cmp_si(m_data, static_cast<long>(i))
```

<a id="sym-1702713"></a>

## boost::multiprecision::backends::detail::mpc_complex_imp::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 338 · function

```
int boost::multiprecision::backends::detail::mpc_complex_imp::compare(const V & v) const
```

AST · строки 338–343

```
340 Объявляет — mpc_complex_imp d(mpc_get_prec(m_data));
341 Записывает в d значение v
342 Возвращает compare(d)
```

<a id="sym-1702714"></a>

## boost::multiprecision::backends::detail::mpc_complex_imp::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 344 · function

```
mpc_t & boost::multiprecision::backends::detail::mpc_complex_imp::data()
```

Границы Ctags · строки 344–348

```
346 Вызывает BOOST_MP_ASSERT(m_data[0].re[0]._mpfr_d)
347 Возвращает m_data
```

<a id="sym-1702715"></a>

## boost::multiprecision::backends::detail::mpc_complex_imp::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 349 · function

```
const mpc_t & boost::multiprecision::backends::detail::mpc_complex_imp::data() const
```

Границы Ctags · строки 349–353

```
351 Вызывает BOOST_MP_ASSERT(m_data[0].re[0]._mpfr_d)
352 Возвращает m_data
```

<a id="sym-1702716"></a>

## boost::multiprecision::backends::detail::mpc_complex_imp::get_global_default_precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 357 · function

```
boost::multiprecision::detail::precision_type & boost::multiprecision::backends::detail::mpc_complex_imp::get_global_default_precision()
```

Границы Ctags · строки 357–361

```
359 Объявляет — static boost::multiprecision::detail::precision_type val(BOOST_MULTIPRECISION_MPFI_DEFAULT_PRECISION);
360 Возвращает val
```

<a id="sym-1702717"></a>

## boost::multiprecision::backends::detail::mpc_complex_imp::get_default_precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 362 · function

```
unsigned & boost::multiprecision::backends::detail::mpc_complex_imp::get_default_precision()
```

Границы Ctags · строки 362–366

```
364 Объявляет — static BOOST_MP_THREAD_LOCAL unsigned val(get_global_default_precision());
365 Возвращает val
```

<a id="sym-1702718"></a>

## boost::multiprecision::backends::detail::mpc_complex_imp::get_global_default_options

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 368 · function

```
std::atomic<variable_precision_options> & boost::multiprecision::backends::detail::mpc_complex_imp::get_global_default_options()
```

Границы Ctags · строки 368–379

```
373 Ветка препроцессора — #ifndef BOOST_MT_NO_ATOMIC_INT
374   Объявляет — static std::atomic<variable_precision_options> val{variable_precision_options::preserve_related_precision};
375   Ветка препроцессора — #else
376     Объявляет — static variable_precision_options val{variable_precision_options::preserve_related_precision};
378 Возвращает val
```

<a id="sym-1702719"></a>

## boost::multiprecision::backends::detail::mpc_complex_imp::get_default_options

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 380 · function

```
variable_precision_options & boost::multiprecision::backends::detail::mpc_complex_imp::get_default_options()
```

Границы Ctags с фрагментами · строки 380–384

```
382 Объявляет — static BOOST_MP_THREAD_LOCAL variable_precision_options val(get_global_default_options());
383 Возвращает val
```

<a id="sym-1702720"></a>

## boost::multiprecision::backends::detail::mpc_complex_imp::preserve_source_precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 385 · function

```
bool boost::multiprecision::backends::detail::mpc_complex_imp::preserve_source_precision()
```

AST · строки 385–388

```
387 Возвращает get_default_options() >= variable_precision_options::preserve_source_precision
```

<a id="sym-1702721"></a>

## boost::multiprecision::backends::detail::mpc_complex_imp::preserve_component_precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 389 · function

```
bool boost::multiprecision::backends::detail::mpc_complex_imp::preserve_component_precision()
```

AST · строки 389–392

```
391 Возвращает get_default_options() >= variable_precision_options::preserve_component_precision
```

<a id="sym-1702722"></a>

## boost::multiprecision::backends::detail::mpc_complex_imp::preserve_related_precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 393 · function

```
bool boost::multiprecision::backends::detail::mpc_complex_imp::preserve_related_precision()
```

AST · строки 393–396

```
395 Возвращает get_default_options() >= variable_precision_options::preserve_related_precision
```

<a id="sym-1702723"></a>

## boost::multiprecision::backends::detail::mpc_complex_imp::preserve_all_precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 397 · function

```
bool boost::multiprecision::backends::detail::mpc_complex_imp::preserve_all_precision()
```

AST · строки 397–400

```
399 Возвращает get_default_options() >= variable_precision_options::preserve_all_precision
```

<a id="sym-1702724"></a>

## boost::multiprecision::backends::mpc_complex_backend::mpc_complex_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 408 · function

```
boost::multiprecision::backends::mpc_complex_backend::mpc_complex_backend()
```

AST · строки 408–408

```
408 Инициализирует — : detail::mpc_complex_imp<digits10>()
408 Пустое тело функции.
```

<a id="sym-1702725"></a>

## boost::multiprecision::backends::mpc_complex_backend::mpc_complex_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 409 · function

```
boost::multiprecision::backends::mpc_complex_backend::mpc_complex_backend(const mpc_complex_backend & o)
```

AST · строки 409–409

```
409 Инициализирует — : detail::mpc_complex_imp<digits10>(o)
409 Пустое тело функции.
```

<a id="sym-1702726"></a>

## boost::multiprecision::backends::mpc_complex_backend::mpc_complex_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 411 · function

```
boost::multiprecision::backends::mpc_complex_backend::mpc_complex_backend(mpc_complex_backend && o)
```

AST · строки 411–412

```
411 Инициализирует — : detail::mpc_complex_imp<digits10>(static_cast<detail::mpc_complex_imp<digits10>&&>(o))
412 Пустое тело функции.
```

<a id="sym-1702727"></a>

## boost::multiprecision::backends::mpc_complex_backend::mpc_complex_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 414 · function

```
boost::multiprecision::backends::mpc_complex_backend::mpc_complex_backend(const mpc_complex_backend<D> & val,typename std::enable_if<D<=digits10>::type * =nullptr)
```

AST · строки 414–418

```
415 Инициализирует — : detail::mpc_complex_imp<digits10>()
417 Вызывает mpc_set(this->m_data, val.data(), GMP_RNDN)
```

<a id="sym-1702728"></a>

## boost::multiprecision::backends::mpc_complex_backend::mpc_complex_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 420 · function

```
boost::multiprecision::backends::mpc_complex_backend::mpc_complex_backend(const mpc_complex_backend<D> & val,typename std::enable_if<!(D<=digits10)>::type * =nullptr)
```

AST · строки 420–424

```
421 Инициализирует — : detail::mpc_complex_imp<digits10>()
423 Вызывает mpc_set(this->m_data, val.data(), GMP_RNDN)
```

<a id="sym-1702729"></a>

## boost::multiprecision::backends::mpc_complex_backend::mpc_complex_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 425 · function

```
boost::multiprecision::backends::mpc_complex_backend::mpc_complex_backend(const mpc_t val)
```

AST · строки 425–429

```
426 Инициализирует — : detail::mpc_complex_imp<digits10>()
428 Вызывает mpc_set(this->m_data, val, GMP_RNDN)
```

<a id="sym-1702730"></a>

## boost::multiprecision::backends::mpc_complex_backend::mpc_complex_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 430 · function

```
boost::multiprecision::backends::mpc_complex_backend::mpc_complex_backend(const std::complex<float> & val)
```

AST · строки 430–434

```
431 Инициализирует — : detail::mpc_complex_imp<digits10>()
433 Вызывает mpc_set_d_d(this->m_data, val.real(), val.imag(), GMP_RNDN)
```

<a id="sym-1702731"></a>

## boost::multiprecision::backends::mpc_complex_backend::mpc_complex_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 435 · function

```
boost::multiprecision::backends::mpc_complex_backend::mpc_complex_backend(const std::complex<double> & val)
```

AST · строки 435–439

```
436 Инициализирует — : detail::mpc_complex_imp<digits10>()
438 Вызывает mpc_set_d_d(this->m_data, val.real(), val.imag(), GMP_RNDN)
```

<a id="sym-1702732"></a>

## boost::multiprecision::backends::mpc_complex_backend::mpc_complex_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 440 · function

```
boost::multiprecision::backends::mpc_complex_backend::mpc_complex_backend(const std::complex<long double> & val)
```

AST · строки 440–444

```
441 Инициализирует — : detail::mpc_complex_imp<digits10>()
443 Вызывает mpc_set_ld_ld(this->m_data, val.real(), val.imag(), GMP_RNDN)
```

<a id="sym-1702733"></a>

## boost::multiprecision::backends::mpc_complex_backend::mpc_complex_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 445 · function

```
boost::multiprecision::backends::mpc_complex_backend::mpc_complex_backend(mpz_srcptr val)
```

AST · строки 445–448

```
445 Инициализирует — : detail::mpc_complex_imp<digits10>()
447 Вызывает mpc_set_z(this->m_data, val, GMP_RNDN)
```

<a id="sym-1702734"></a>

## boost::multiprecision::backends::mpc_complex_backend::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 449 · function

```
mpc_complex_backend & boost::multiprecision::backends::mpc_complex_backend::operator =(mpz_srcptr val)
```

Границы Ctags · строки 449–453

```
451 Вызывает mpc_set_z(this->m_data, val, GMP_RNDN)
452 Возвращает *this
```

<a id="sym-1702735"></a>

## boost::multiprecision::backends::mpc_complex_backend::mpc_complex_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 454 · function

```
boost::multiprecision::backends::mpc_complex_backend::mpc_complex_backend(gmp_int const & val)
```

AST · строки 454–457

```
454 Инициализирует — : detail::mpc_complex_imp<digits10>()
456 Вызывает mpc_set_z(this->m_data, val.data(), GMP_RNDN)
```

<a id="sym-1702736"></a>

## boost::multiprecision::backends::mpc_complex_backend::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 458 · function

```
mpc_complex_backend & boost::multiprecision::backends::mpc_complex_backend::operator =(gmp_int const & val)
```

Границы Ctags · строки 458–462

```
460 Вызывает mpc_set_z(this->m_data, val.data(), GMP_RNDN)
461 Возвращает *this
```

<a id="sym-1702737"></a>

## boost::multiprecision::backends::mpc_complex_backend::mpc_complex_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 463 · function

```
boost::multiprecision::backends::mpc_complex_backend::mpc_complex_backend(mpf_srcptr val)
```

AST · строки 463–466

```
463 Инициализирует — : detail::mpc_complex_imp<digits10>()
465 Вызывает mpc_set_f(this->m_data, val, GMP_RNDN)
```

<a id="sym-1702738"></a>

## boost::multiprecision::backends::mpc_complex_backend::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 467 · function

```
mpc_complex_backend & boost::multiprecision::backends::mpc_complex_backend::operator =(mpf_srcptr val)
```

Границы Ctags · строки 467–471

```
469 Вызывает mpc_set_f(this->m_data, val, GMP_RNDN)
470 Возвращает *this
```

<a id="sym-1702739"></a>

## boost::multiprecision::backends::mpc_complex_backend::mpc_complex_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 473 · function

```
boost::multiprecision::backends::mpc_complex_backend::mpc_complex_backend(gmp_float<D10> const & val)
```

AST · строки 473–476

```
473 Инициализирует — : detail::mpc_complex_imp<digits10>()
475 Вызывает mpc_set_f(this->m_data, val.data(), GMP_RNDN)
```

<a id="sym-1702740"></a>

## boost::multiprecision::backends::mpc_complex_backend::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 478 · function

```
mpc_complex_backend & boost::multiprecision::backends::mpc_complex_backend::operator =(gmp_float<D10> const & val)
```

Границы Ctags · строки 478–482

```
480 Вызывает mpc_set_f(this->m_data, val.data(), GMP_RNDN)
481 Возвращает *this
```

<a id="sym-1702741"></a>

## boost::multiprecision::backends::mpc_complex_backend::mpc_complex_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 483 · function

```
boost::multiprecision::backends::mpc_complex_backend::mpc_complex_backend(mpq_srcptr val)
```

AST · строки 483–486

```
483 Инициализирует — : detail::mpc_complex_imp<digits10>()
485 Вызывает mpc_set_q(this->m_data, val, GMP_RNDN)
```

<a id="sym-1702742"></a>

## boost::multiprecision::backends::mpc_complex_backend::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 487 · function

```
mpc_complex_backend & boost::multiprecision::backends::mpc_complex_backend::operator =(mpq_srcptr val)
```

Границы Ctags · строки 487–491

```
489 Вызывает mpc_set_q(this->m_data, val, GMP_RNDN)
490 Возвращает *this
```

<a id="sym-1702743"></a>

## boost::multiprecision::backends::mpc_complex_backend::mpc_complex_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 492 · function

```
boost::multiprecision::backends::mpc_complex_backend::mpc_complex_backend(gmp_rational const & val)
```

AST · строки 492–495

```
492 Инициализирует — : detail::mpc_complex_imp<digits10>()
494 Вызывает mpc_set_q(this->m_data, val.data(), GMP_RNDN)
```

<a id="sym-1702744"></a>

## boost::multiprecision::backends::mpc_complex_backend::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 496 · function

```
mpc_complex_backend & boost::multiprecision::backends::mpc_complex_backend::operator =(gmp_rational const & val)
```

Границы Ctags · строки 496–500

```
498 Вызывает mpc_set_q(this->m_data, val.data(), GMP_RNDN)
499 Возвращает *this
```

<a id="sym-1702745"></a>

## boost::multiprecision::backends::mpc_complex_backend::mpc_complex_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 501 · function

```
boost::multiprecision::backends::mpc_complex_backend::mpc_complex_backend(mpfr_srcptr val)
```

AST · строки 501–504

```
501 Инициализирует — : detail::mpc_complex_imp<digits10>()
503 Вызывает mpc_set_fr(this->m_data, val, GMP_RNDN)
```

<a id="sym-1702746"></a>

## boost::multiprecision::backends::mpc_complex_backend::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 505 · function

```
mpc_complex_backend & boost::multiprecision::backends::mpc_complex_backend::operator =(mpfr_srcptr val)
```

Границы Ctags · строки 505–509

```
507 Вызывает mpc_set_fr(this->m_data, val, GMP_RNDN)
508 Возвращает *this
```

<a id="sym-1702747"></a>

## boost::multiprecision::backends::mpc_complex_backend::mpc_complex_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 511 · function

```
boost::multiprecision::backends::mpc_complex_backend::mpc_complex_backend(mpfr_float_backend<D10,AllocationType> const & val,typename std::enable_if<D10<=digits10>::type * =nullptr)
```

AST · строки 511–514

```
511 Инициализирует — : detail::mpc_complex_imp<digits10>()
513 Вызывает mpc_set_fr(this->m_data, val.data(), GMP_RNDN)
```

<a id="sym-1702748"></a>

## boost::multiprecision::backends::mpc_complex_backend::mpc_complex_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 516 · function

```
boost::multiprecision::backends::mpc_complex_backend::mpc_complex_backend(mpfr_float_backend<D10,AllocationType> const & val,typename std::enable_if<!(D10<=digits10)>::type * =nullptr)
```

AST · строки 516–519

```
516 Инициализирует — : detail::mpc_complex_imp<digits10>()
518 Вызывает mpc_set_fr(this->m_data, val.data(), GMP_RNDN)
```

<a id="sym-1702749"></a>

## boost::multiprecision::backends::mpc_complex_backend::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 521 · function

```
mpc_complex_backend & boost::multiprecision::backends::mpc_complex_backend::operator =(mpfr_float_backend<D10,AllocationType> const & val)
```

Границы Ctags · строки 521–525

```
523 Вызывает mpc_set_fr(this->m_data, val.data(), GMP_RNDN)
524 Возвращает *this
```

<a id="sym-1702750"></a>

## boost::multiprecision::backends::mpc_complex_backend::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 526 · function

```
mpc_complex_backend & boost::multiprecision::backends::mpc_complex_backend::operator =(const mpc_complex_backend & o)
```

Границы Ctags · строки 526–530

```
528 Записывает в *static_cast<detail::mpc_complex_imp<digits10>*>(this) значение static_cast<detail::mpc_complex_imp<digits10> const&>(o)
529 Возвращает *this
```

<a id="sym-1702751"></a>

## boost::multiprecision::backends::mpc_complex_backend::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 532 · function

```
mpc_complex_backend & boost::multiprecision::backends::mpc_complex_backend::operator =(mpc_complex_backend && o)
```

Границы Ctags · строки 532–536

```
534 Записывает в *static_cast<detail::mpc_complex_imp<digits10>*>(this) значение static_cast<detail::mpc_complex_imp<digits10>&&>(o)
535 Возвращает *this
```

<a id="sym-1702752"></a>

## boost::multiprecision::backends::mpc_complex_backend::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 538 · function

```
std::enable_if<std::is_assignable<detail::mpc_complex_imp<digits10>,V>::value,mpc_complex_backend &>::type boost::multiprecision::backends::mpc_complex_backend::operator =(const V & v)
```

AST · строки 538–542

```
540 Записывает в *static_cast<detail::mpc_complex_imp<digits10>*>(this) значение v
541 Возвращает *this
```

<a id="sym-1702753"></a>

## boost::multiprecision::backends::mpc_complex_backend::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 543 · function

```
mpc_complex_backend & boost::multiprecision::backends::mpc_complex_backend::operator =(const mpc_t val)
```

Границы Ctags · строки 543–547

```
545 Вызывает mpc_set(this->m_data, val, GMP_RNDN)
546 Возвращает *this
```

<a id="sym-1702754"></a>

## boost::multiprecision::backends::mpc_complex_backend::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 548 · function

```
mpc_complex_backend & boost::multiprecision::backends::mpc_complex_backend::operator =(const std::complex<float> & val)
```

Границы Ctags · строки 548–552

```
550 Вызывает mpc_set_d_d(this->m_data, val.real(), val.imag(), GMP_RNDN)
551 Возвращает *this
```

<a id="sym-1702755"></a>

## boost::multiprecision::backends::mpc_complex_backend::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 553 · function

```
mpc_complex_backend & boost::multiprecision::backends::mpc_complex_backend::operator =(const std::complex<double> & val)
```

Границы Ctags · строки 553–557

```
555 Вызывает mpc_set_d_d(this->m_data, val.real(), val.imag(), GMP_RNDN)
556 Возвращает *this
```

<a id="sym-1702756"></a>

## boost::multiprecision::backends::mpc_complex_backend::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 558 · function

```
mpc_complex_backend & boost::multiprecision::backends::mpc_complex_backend::operator =(const std::complex<long double> & val)
```

Границы Ctags · строки 558–562

```
560 Вызывает mpc_set_ld_ld(this->m_data, val.real(), val.imag(), GMP_RNDN)
561 Возвращает *this
```

<a id="sym-1702757"></a>

## boost::multiprecision::backends::mpc_complex_backend::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 565 · function

```
mpc_complex_backend & boost::multiprecision::backends::mpc_complex_backend::operator =(const mpc_complex_backend<D> & val)
```

Границы Ctags · строки 565–569

```
567 Вызывает mpc_set(this->m_data, val.data(), GMP_RNDN)
568 Возвращает *this
```

<a id="sym-1702758"></a>

## boost::multiprecision::backends::mpc_complex_backend::mpc_complex_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 575 · function

```
boost::multiprecision::backends::mpc_complex_backend::mpc_complex_backend()
```

AST · строки 575–575

```
575 Инициализирует — : detail::mpc_complex_imp<0>()
575 Пустое тело функции.
```

<a id="sym-1702759"></a>

## boost::multiprecision::backends::mpc_complex_backend::mpc_complex_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 576 · function

```
boost::multiprecision::backends::mpc_complex_backend::mpc_complex_backend(const mpc_t val)
```

AST · строки 576–580

```
577 Инициализирует — : detail::mpc_complex_imp<0>(mpc_get_prec(val))
579 Вызывает mpc_set(this->m_data, val, GMP_RNDN)
```

<a id="sym-1702760"></a>

## boost::multiprecision::backends::mpc_complex_backend::mpc_complex_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 581 · function

```
boost::multiprecision::backends::mpc_complex_backend::mpc_complex_backend(const mpc_complex_backend & o)
```

AST · строки 581–581

```
581 Инициализирует — : detail::mpc_complex_imp<0>(o)
581 Пустое тело функции.
```

<a id="sym-1702761"></a>

## boost::multiprecision::backends::mpc_complex_backend::mpc_complex_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 583 · function

```
boost::multiprecision::backends::mpc_complex_backend::mpc_complex_backend(mpc_complex_backend && o)
```

AST · строки 583–584

```
583 Инициализирует — : detail::mpc_complex_imp<0>(static_cast<detail::mpc_complex_imp<0>&&>(o))
584 Пустое тело функции.
```

<a id="sym-1702762"></a>

## boost::multiprecision::backends::mpc_complex_backend::mpc_complex_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 585 · function

```
boost::multiprecision::backends::mpc_complex_backend::mpc_complex_backend(const mpc_complex_backend & o,unsigned digits10)
```

AST · строки 585–589

```
586 Инициализирует — : detail::mpc_complex_imp<0>(multiprecision::detail::digits10_2_2(digits10))
588 Вызывает mpc_set(this->m_data, o.data(), GMP_RNDN)
```

<a id="sym-1702763"></a>

## boost::multiprecision::backends::mpc_complex_backend::mpc_complex_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 591 · function

```
boost::multiprecision::backends::mpc_complex_backend::mpc_complex_backend(const mpc_complex_backend<D> & val)
```

AST · строки 591–595

```
592 Инициализирует — : detail::mpc_complex_imp<0>(preserve_related_precision() ? mpc_get_prec(val.data()) : multiprecision::detail::digits10_2_2(get_default_precision()))
594 Вызывает mpc_set(this->m_data, val.data(), GMP_RNDN)
```

<a id="sym-1702764"></a>

## boost::multiprecision::backends::mpc_complex_backend::mpc_complex_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 597 · function

```
boost::multiprecision::backends::mpc_complex_backend::mpc_complex_backend(const mpfr_float_backend<D> & val)
```

AST · строки 597–601

```
598 Инициализирует — : detail::mpc_complex_imp<0>((D == 0 ? this->preserve_component_precision() : this->preserve_related_precision()) ? mpfr_get_prec(val.data()) : multiprecision::detail::digits10_2_2(this->get_default_precision()))
600 Вызывает mpc_set_fr(this->m_data, val.data(), GMP_RNDN)
```

<a id="sym-1702765"></a>

## boost::multiprecision::backends::mpc_complex_backend::mpc_complex_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 602 · function

```
boost::multiprecision::backends::mpc_complex_backend::mpc_complex_backend(mpz_srcptr val)
```

AST · строки 602–605

```
602 Инициализирует — : detail::mpc_complex_imp<0>()
604 Вызывает mpc_set_z(this->m_data, val, GMP_RNDN)
```

<a id="sym-1702766"></a>

## boost::multiprecision::backends::mpc_complex_backend::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 606 · function

```
mpc_complex_backend & boost::multiprecision::backends::mpc_complex_backend::operator =(mpz_srcptr val)
```

Границы Ctags · строки 606–610

```
608 Вызывает mpc_set_z(this->m_data, val, GMP_RNDN)
609 Возвращает *this
```

<a id="sym-1702767"></a>

## boost::multiprecision::backends::mpc_complex_backend::mpc_complex_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 611 · function

```
boost::multiprecision::backends::mpc_complex_backend::mpc_complex_backend(gmp_int const & val)
```

AST · строки 611–614

```
611 Инициализирует — : detail::mpc_complex_imp<0>(preserve_all_precision() ? used_gmp_int_bits(val) : boost::multiprecision::detail::digits10_2_2(thread_default_precision()))
613 Вызывает mpc_set_z(this->m_data, val.data(), GMP_RNDN)
```

<a id="sym-1702768"></a>

## boost::multiprecision::backends::mpc_complex_backend::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 615 · function

```
mpc_complex_backend & boost::multiprecision::backends::mpc_complex_backend::operator =(gmp_int const & val)
```

Границы Ctags · строки 615–639

```
617 Если (this->m_data[0].im->_mpfr_d == nullptr)
619   Объявляет — unsigned requested_precision = this->thread_default_precision();
620   Если (thread_default_variable_precision_options() >= variable_precision_options::preserve_all_precision)
622     Объявляет — unsigned d2 = used_gmp_int_bits(val);
623     Объявляет — unsigned d10 = 1 + multiprecision::detail::digits2_2_10(d2);
624     Если (d10 > requested_precision)
625       Записывает в requested_precision значение d10
627   Вызывает mpc_init2(this->m_data, multiprecision::detail::digits10_2_2(requested_precision))
629 Иначе
629   Если (thread_default_variable_precision_options() >= variable_precision_options::preserve_all_precision)
631     Объявляет — unsigned requested_precision = this->thread_default_precision();
632     Объявляет — unsigned d2 = used_gmp_int_bits(val);
633     Объявляет — unsigned d10 = 1 + multiprecision::detail::digits2_2_10(d2);
634     Если (d10 > requested_precision)
635       Вызывает this->precision(d10)
637 Вызывает mpc_set_z(this->m_data, val.data(), GMP_RNDN)
638 Возвращает *this
```

<a id="sym-1702769"></a>

## boost::multiprecision::backends::mpc_complex_backend::mpc_complex_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 640 · function

```
boost::multiprecision::backends::mpc_complex_backend::mpc_complex_backend(mpf_srcptr val)
```

AST · строки 640–643

```
640 Инициализирует — : detail::mpc_complex_imp<0>((unsigned)mpf_get_prec(val))
642 Вызывает mpc_set_f(this->m_data, val, GMP_RNDN)
```

<a id="sym-1702770"></a>

## boost::multiprecision::backends::mpc_complex_backend::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 644 · function

```
mpc_complex_backend & boost::multiprecision::backends::mpc_complex_backend::operator =(mpf_srcptr val)
```

Границы Ctags · строки 644–654

```
646 Если ((mp_bitcnt_t)mpc_get_prec(data()) != mpf_get_prec(val))
648   Объявляет — mpc_complex_backend t(val);
649   Вызывает t.swap(*this)
651 Иначе
652   Вызывает mpc_set_f(this->m_data, val, GMP_RNDN)
653 Возвращает *this
```

<a id="sym-1702771"></a>

## boost::multiprecision::backends::mpc_complex_backend::mpc_complex_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 656 · function

```
boost::multiprecision::backends::mpc_complex_backend::mpc_complex_backend(gmp_float<digits10> const & val)
```

AST · строки 656–659

```
656 Инициализирует — : detail::mpc_complex_imp<0>(preserve_all_precision() ? (unsigned)mpf_get_prec(val.data()) : multiprecision::detail::digits10_2_2(get_default_precision()))
658 Вызывает mpc_set_f(this->m_data, val.data(), GMP_RNDN)
```

<a id="sym-1702772"></a>

## boost::multiprecision::backends::mpc_complex_backend::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 661 · function

```
mpc_complex_backend & boost::multiprecision::backends::mpc_complex_backend::operator =(gmp_float<digits10> const & val)
```

Границы Ctags · строки 661–671

```
663 Если (preserve_all_precision() && (mpc_get_prec(data()) != (mpfr_prec_t)mpf_get_prec(val.data())))
665   Объявляет — mpc_complex_backend t(val);
666   Вызывает t.swap(*this)
668 Иначе
669   Вызывает mpc_set_f(this->m_data, val.data(), GMP_RNDN)
670 Возвращает *this
```

<a id="sym-1702773"></a>

## boost::multiprecision::backends::mpc_complex_backend::mpc_complex_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 672 · function

```
boost::multiprecision::backends::mpc_complex_backend::mpc_complex_backend(mpq_srcptr val)
```

AST · строки 672–675

```
672 Инициализирует — : detail::mpc_complex_imp<0>()
674 Вызывает mpc_set_q(this->m_data, val, GMP_RNDN)
```

<a id="sym-1702774"></a>

## boost::multiprecision::backends::mpc_complex_backend::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 676 · function

```
mpc_complex_backend & boost::multiprecision::backends::mpc_complex_backend::operator =(mpq_srcptr val)
```

Границы Ctags · строки 676–680

```
678 Вызывает mpc_set_q(this->m_data, val, GMP_RNDN)
679 Возвращает *this
```

<a id="sym-1702775"></a>

## boost::multiprecision::backends::mpc_complex_backend::mpc_complex_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 681 · function

```
boost::multiprecision::backends::mpc_complex_backend::mpc_complex_backend(gmp_rational const & val)
```

AST · строки 681–684

```
681 Инициализирует — : detail::mpc_complex_imp<0>(preserve_all_precision() ? used_gmp_rational_bits(val) : boost::multiprecision::detail::digits10_2_2(thread_default_precision()))
683 Вызывает mpc_set_q(this->m_data, val.data(), GMP_RNDN)
```

<a id="sym-1702776"></a>

## boost::multiprecision::backends::mpc_complex_backend::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 685 · function

```
mpc_complex_backend & boost::multiprecision::backends::mpc_complex_backend::operator =(gmp_rational const & val)
```

Границы Ctags · строки 685–707

```
687 Если (this->m_data[0].im->_mpfr_d == nullptr)
689   Объявляет — unsigned requested_precision = this->get_default_precision();
690   Если (thread_default_variable_precision_options() >= variable_precision_options::preserve_all_precision)
692     Объявляет — unsigned d10 = 1 + multiprecision::detail::digits2_2_10(used_gmp_rational_bits(val));
693     Если (d10 > requested_precision)
694       Записывает в requested_precision значение d10
696   Вызывает mpc_init2(this->m_data, multiprecision::detail::digits10_2_2(requested_precision))
698 Иначе
698   Если (thread_default_variable_precision_options() >= variable_precision_options::preserve_all_precision)
700     Объявляет — unsigned requested_precision = this->get_default_precision();
701     Объявляет — unsigned d10 = 1 + multiprecision::detail::digits2_2_10(used_gmp_rational_bits(val));
702     Если (d10 > requested_precision)
703       Вызывает this->precision(d10)
705 Вызывает mpc_set_q(this->m_data, val.data(), GMP_RNDN)
706 Возвращает *this
```

<a id="sym-1702777"></a>

## boost::multiprecision::backends::mpc_complex_backend::mpc_complex_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 708 · function

```
boost::multiprecision::backends::mpc_complex_backend::mpc_complex_backend(mpfr_srcptr val)
```

AST · строки 708–711

```
708 Инициализирует — : detail::mpc_complex_imp<0>(mpfr_get_prec(val))
710 Вызывает mpc_set_fr(this->m_data, val, GMP_RNDN)
```

<a id="sym-1702778"></a>

## boost::multiprecision::backends::mpc_complex_backend::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 712 · function

```
mpc_complex_backend & boost::multiprecision::backends::mpc_complex_backend::operator =(mpfr_srcptr val)
```

Границы Ctags · строки 712–722

```
714 Если (mpc_get_prec(data()) != mpfr_get_prec(val))
716   Объявляет — mpc_complex_backend t(val);
717   Вызывает t.swap(*this)
719 Иначе
720   Вызывает mpc_set_fr(this->m_data, val, GMP_RNDN)
721 Возвращает *this
```

<a id="sym-1702779"></a>

## boost::multiprecision::backends::mpc_complex_backend::mpc_complex_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 723 · function

```
boost::multiprecision::backends::mpc_complex_backend::mpc_complex_backend(const std::complex<float> & val)
```

AST · строки 723–727

```
724 Инициализирует — : detail::mpc_complex_imp<0>()
726 Вызывает mpc_set_d_d(this->m_data, val.real(), val.imag(), GMP_RNDN)
```

<a id="sym-1702780"></a>

## boost::multiprecision::backends::mpc_complex_backend::mpc_complex_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 728 · function

```
boost::multiprecision::backends::mpc_complex_backend::mpc_complex_backend(const std::complex<double> & val)
```

AST · строки 728–732

```
729 Инициализирует — : detail::mpc_complex_imp<0>()
731 Вызывает mpc_set_d_d(this->m_data, val.real(), val.imag(), GMP_RNDN)
```

<a id="sym-1702781"></a>

## boost::multiprecision::backends::mpc_complex_backend::mpc_complex_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 733 · function

```
boost::multiprecision::backends::mpc_complex_backend::mpc_complex_backend(const std::complex<long double> & val)
```

AST · строки 733–737

```
734 Инициализирует — : detail::mpc_complex_imp<0>()
736 Вызывает mpc_set_ld_ld(this->m_data, val.real(), val.imag(), GMP_RNDN)
```

<a id="sym-1702782"></a>

## boost::multiprecision::backends::mpc_complex_backend::mpc_complex_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 740 · function

```
boost::multiprecision::backends::mpc_complex_backend::mpc_complex_backend(const T & a,const U & b,unsigned digits10)
```

AST · строки 740–749

```
741 Инициализирует — : detail::mpc_complex_imp<0>(multiprecision::detail::digits10_2_2(digits10))
745 Объявляет — boost::multiprecision::detail::scoped_precision_options<mpfr_float> scoped(*this);
746 Операция — (void)scoped
747 Объявляет — mpfr_float ca(a), cb(b);
748 Вызывает mpc_set_fr_fr(this->data(), ca.backend().data(), cb.backend().data(), GMP_RNDN)
```

<a id="sym-1702783"></a>

## boost::multiprecision::backends::mpc_complex_backend::mpc_complex_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 751 · function

```
boost::multiprecision::backends::mpc_complex_backend::mpc_complex_backend(const mpfr_float_backend<N> & a,const mpfr_float_backend<N> & b,unsigned digits10)
```

AST · строки 751–755

```
752 Инициализирует — : detail::mpc_complex_imp<0>(multiprecision::detail::digits10_2_2(digits10))
754 Вызывает mpc_set_fr_fr(this->data(), a.data(), b.data(), GMP_RNDN)
```

<a id="sym-1702784"></a>

## boost::multiprecision::backends::mpc_complex_backend::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 757 · prototype

```
mpc_complex_backend & boost::multiprecision::backends::mpc_complex_backend::operator =(const mpc_complex_backend & o)
```

[Разбор связанной реализации](symbols-1703.md#sym-1702750)

<a id="sym-1702785"></a>

## boost::multiprecision::backends::mpc_complex_backend::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 759 · prototype

```
mpc_complex_backend & boost::multiprecision::backends::mpc_complex_backend::operator =(mpc_complex_backend && o)
```

[Разбор связанной реализации](symbols-1703.md#sym-1702751)

Комментарий исходника

```
rvalue assign
```

<a id="sym-1702786"></a>

## boost::multiprecision::backends::mpc_complex_backend::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 762 · function

```
mpc_complex_backend & boost::multiprecision::backends::mpc_complex_backend::operator =(const V & v)
```

Границы Ctags с фрагментами · строки 762–785

```
764 Объявляет — constexpr unsigned d10 = std::is_floating_point<V>::value ? std::numeric_limits<V>::digits10 : std::numeric_limits<V>::digits10 ? 1 + std::numeric_limits<V>::digits10 : 1 + boost::multiprecision::detail::digits2_2_10(std::numeric_limits<V>::digits);
769 Если (thread_default_variable_precision_options() >= variable_precision_options::preserve_all_precision)
771   Вложенное определение — BOOST_IF_CONSTEXPR(std::is_floating_point<V>::value)
776   Операция — else { if (precision() < d10) this->precision(d10)
```

<a id="sym-1702787"></a>

## boost::multiprecision::backends::mpc_complex_backend::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 786 · function

```
mpc_complex_backend & boost::multiprecision::backends::mpc_complex_backend::operator =(const mpc_t val)
```

Границы Ctags · строки 786–791

```
788 Вызывает mpc_set_prec(this->m_data, mpc_get_prec(val))
789 Вызывает mpc_set(this->m_data, val, GMP_RNDN)
790 Возвращает *this
```

<a id="sym-1702788"></a>

## boost::multiprecision::backends::mpc_complex_backend::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 793 · function

```
mpc_complex_backend & boost::multiprecision::backends::mpc_complex_backend::operator =(const mpc_complex_backend<D> & val)
```

Границы Ctags · строки 793–798

```
795 Вызывает mpc_set_prec(this->m_data, mpc_get_prec(val.data()))
796 Вызывает mpc_set(this->m_data, val.data(), GMP_RNDN)
797 Возвращает *this
```

<a id="sym-1702789"></a>

## boost::multiprecision::backends::mpc_complex_backend::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 800 · function

```
mpc_complex_backend & boost::multiprecision::backends::mpc_complex_backend::operator =(const mpfr_float_backend<D> & val)
```

Границы Ctags · строки 800–806

```
802 Если (D == 0 ? this->preserve_component_precision() : this->preserve_related_precision())
803   Вызывает mpc_set_prec(this->m_data, mpfr_get_prec(val.data()))
804 Вызывает mpc_set_fr(this->m_data, val.data(), GMP_RNDN)
805 Возвращает *this
```

<a id="sym-1702790"></a>

## boost::multiprecision::backends::mpc_complex_backend::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 807 · function

```
mpc_complex_backend & boost::multiprecision::backends::mpc_complex_backend::operator =(const std::complex<float> & val)
```

Границы Ctags · строки 807–811

```
809 Вызывает mpc_set_d_d(this->m_data, val.real(), val.imag(), GMP_RNDN)
810 Возвращает *this
```

<a id="sym-1702791"></a>

## boost::multiprecision::backends::mpc_complex_backend::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 812 · function

```
mpc_complex_backend & boost::multiprecision::backends::mpc_complex_backend::operator =(const std::complex<double> & val)
```

Границы Ctags · строки 812–816

```
814 Вызывает mpc_set_d_d(this->m_data, val.real(), val.imag(), GMP_RNDN)
815 Возвращает *this
```

<a id="sym-1702792"></a>

## boost::multiprecision::backends::mpc_complex_backend::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 817 · function

```
mpc_complex_backend & boost::multiprecision::backends::mpc_complex_backend::operator =(const std::complex<long double> & val)
```

Границы Ctags · строки 817–821

```
819 Вызывает mpc_set_ld_ld(this->m_data, val.real(), val.imag(), GMP_RNDN)
820 Возвращает *this
```

<a id="sym-1702793"></a>

## boost::multiprecision::backends::mpc_complex_backend::default_precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 822 · function

```
unsigned boost::multiprecision::backends::mpc_complex_backend::default_precision()
```

Возвращает результат get_global_default_precision без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 822–825

```
824 Возвращает get_global_default_precision()
```

<a id="sym-1702794"></a>

## boost::multiprecision::backends::mpc_complex_backend::default_precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 826 · function

```
void boost::multiprecision::backends::mpc_complex_backend::default_precision(unsigned v)
```

AST · строки 826–829

```
828 Записывает в get_global_default_precision() значение v
```

<a id="sym-1702795"></a>

## boost::multiprecision::backends::mpc_complex_backend::thread_default_precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 830 · function

```
unsigned boost::multiprecision::backends::mpc_complex_backend::thread_default_precision()
```

Возвращает результат get_default_precision без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 830–833

```
832 Возвращает get_default_precision()
```

<a id="sym-1702796"></a>

## boost::multiprecision::backends::mpc_complex_backend::thread_default_precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 834 · function

```
void boost::multiprecision::backends::mpc_complex_backend::thread_default_precision(unsigned v)
```

AST · строки 834–837

```
836 Записывает в get_default_precision() значение v
```

<a id="sym-1702797"></a>

## boost::multiprecision::backends::mpc_complex_backend::precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 838 · function

```
unsigned boost::multiprecision::backends::mpc_complex_backend::precision() const
```

AST · строки 838–841

```
840 Возвращает multiprecision::detail::digits2_2_10(mpc_get_prec(this->m_data))
```

<a id="sym-1702798"></a>

## boost::multiprecision::backends::mpc_complex_backend::precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 842 · function

```
void boost::multiprecision::backends::mpc_complex_backend::precision(unsigned digits10)
```

AST · строки 842–846

```
844 Вызывает mpfr_prec_round(mpc_realref(this->m_data), multiprecision::detail::digits10_2_2((digits10)), GMP_RNDN)
845 Вызывает mpfr_prec_round(mpc_imagref(this->m_data), multiprecision::detail::digits10_2_2((digits10)), GMP_RNDN)
```

<a id="sym-1702799"></a>

## boost::multiprecision::backends::mpc_complex_backend::default_variable_precision_options

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 850 · function

```
variable_precision_options boost::multiprecision::backends::mpc_complex_backend::default_variable_precision_options()
```

Возвращает результат get_global_default_options без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 850–853

```
852 Возвращает get_global_default_options()
```

<a id="sym-1702800"></a>

## boost::multiprecision::backends::mpc_complex_backend::thread_default_variable_precision_options

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 854 · function

```
variable_precision_options boost::multiprecision::backends::mpc_complex_backend::thread_default_variable_precision_options()
```

Возвращает результат get_default_options без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 854–857

```
856 Возвращает get_default_options()
```

<a id="sym-1702801"></a>

## boost::multiprecision::backends::mpc_complex_backend::default_variable_precision_options

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 858 · function

```
void boost::multiprecision::backends::mpc_complex_backend::default_variable_precision_options(variable_precision_options opts)
```

AST · строки 858–861

```
860 Записывает в get_global_default_options() значение opts
```

<a id="sym-1702802"></a>

## boost::multiprecision::backends::mpc_complex_backend::thread_default_variable_precision_options

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 862 · function

```
void boost::multiprecision::backends::mpc_complex_backend::thread_default_variable_precision_options(variable_precision_options opts)
```

AST · строки 862–865

```
864 Записывает в get_default_options() значение opts
```

<a id="sym-1702803"></a>

## boost::multiprecision::backends::eval_eq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 869 · function

```
std::enable_if<boost::multiprecision::detail::is_arithmetic<T>::value,bool>::type boost::multiprecision::backends::eval_eq(const mpc_complex_backend<digits10> & a,const T & b)
```

AST · строки 869–872

```
871 Возвращает a.compare(b) == 0
```

<a id="sym-1702804"></a>

## boost::multiprecision::backends::eval_lt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 874 · function

```
std::enable_if<boost::multiprecision::detail::is_arithmetic<T>::value,bool>::type boost::multiprecision::backends::eval_lt(const mpc_complex_backend<digits10> & a,const T & b)
```

AST · строки 874–877

```
876 Возвращает a.compare(b) < 0
```

<a id="sym-1702805"></a>

## boost::multiprecision::backends::eval_gt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 879 · function

```
std::enable_if<boost::multiprecision::detail::is_arithmetic<T>::value,bool>::type boost::multiprecision::backends::eval_gt(const mpc_complex_backend<digits10> & a,const T & b)
```

AST · строки 879–882

```
881 Возвращает a.compare(b) > 0
```

<a id="sym-1702806"></a>

## boost::multiprecision::backends::eval_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 885 · function

```
void boost::multiprecision::backends::eval_add(mpc_complex_backend<D1> & result,const mpc_complex_backend<D2> & o)
```

AST · строки 885–888

```
887 Вызывает mpc_add(result.data(), result.data(), o.data(), GMP_RNDN)
```

<a id="sym-1702807"></a>

## boost::multiprecision::backends::eval_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 890 · function

```
void boost::multiprecision::backends::eval_add(mpc_complex_backend<D1> & result,const mpfr_float_backend<D2> & o)
```

AST · строки 890–893

```
892 Вызывает mpc_add_fr(result.data(), result.data(), o.data(), GMP_RNDN)
```

<a id="sym-1702808"></a>

## boost::multiprecision::backends::eval_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 895 · function

```
void boost::multiprecision::backends::eval_subtract(mpc_complex_backend<D1> & result,const mpc_complex_backend<D2> & o)
```

AST · строки 895–898

```
897 Вызывает mpc_sub(result.data(), result.data(), o.data(), GMP_RNDN)
```

<a id="sym-1702809"></a>

## boost::multiprecision::backends::eval_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 900 · function

```
void boost::multiprecision::backends::eval_subtract(mpc_complex_backend<D1> & result,const mpfr_float_backend<D2> & o)
```

AST · строки 900–903

```
902 Вызывает mpc_sub_fr(result.data(), result.data(), o.data(), GMP_RNDN)
```

<a id="sym-1702810"></a>

## boost::multiprecision::backends::eval_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 905 · function

```
void boost::multiprecision::backends::eval_multiply(mpc_complex_backend<D1> & result,const mpc_complex_backend<D2> & o)
```

AST · строки 905–911

```
907 Если ((void*)&result == (void*)&o)
908   Вызывает mpc_sqr(result.data(), o.data(), GMP_RNDN)
909 Иначе
910   Вызывает mpc_mul(result.data(), result.data(), o.data(), GMP_RNDN)
```

<a id="sym-1702811"></a>

## boost::multiprecision::backends::eval_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 913 · function

```
void boost::multiprecision::backends::eval_multiply(mpc_complex_backend<D1> & result,const mpfr_float_backend<D2> & o)
```

AST · строки 913–916

```
915 Вызывает mpc_mul_fr(result.data(), result.data(), o.data(), GMP_RNDN)
```

<a id="sym-1702812"></a>

## boost::multiprecision::backends::eval_divide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 918 · function

```
void boost::multiprecision::backends::eval_divide(mpc_complex_backend<D1> & result,const mpc_complex_backend<D2> & o)
```

AST · строки 918–921

```
920 Вызывает mpc_div(result.data(), result.data(), o.data(), GMP_RNDN)
```

<a id="sym-1702813"></a>

## boost::multiprecision::backends::eval_divide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 923 · function

```
void boost::multiprecision::backends::eval_divide(mpc_complex_backend<D1> & result,const mpfr_float_backend<D2> & o)
```

AST · строки 923–926

```
925 Вызывает mpc_div_fr(result.data(), result.data(), o.data(), GMP_RNDN)
```

<a id="sym-1702814"></a>

## boost::multiprecision::backends::eval_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 928 · function

```
void boost::multiprecision::backends::eval_add(mpc_complex_backend<digits10> & result,unsigned long i)
```

AST · строки 928–931

```
930 Вызывает mpc_add_ui(result.data(), result.data(), i, GMP_RNDN)
```

<a id="sym-1702815"></a>

## boost::multiprecision::backends::eval_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 933 · function

```
void boost::multiprecision::backends::eval_subtract(mpc_complex_backend<digits10> & result,unsigned long i)
```

AST · строки 933–936

```
935 Вызывает mpc_sub_ui(result.data(), result.data(), i, GMP_RNDN)
```

<a id="sym-1702816"></a>

## boost::multiprecision::backends::eval_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 938 · function

```
void boost::multiprecision::backends::eval_multiply(mpc_complex_backend<digits10> & result,unsigned long i)
```

AST · строки 938–941

```
940 Вызывает mpc_mul_ui(result.data(), result.data(), i, GMP_RNDN)
```

<a id="sym-1702817"></a>

## boost::multiprecision::backends::eval_divide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 943 · function

```
void boost::multiprecision::backends::eval_divide(mpc_complex_backend<digits10> & result,unsigned long i)
```

AST · строки 943–946

```
945 Вызывает mpc_div_ui(result.data(), result.data(), i, GMP_RNDN)
```

<a id="sym-1702818"></a>

## boost::multiprecision::backends::eval_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 948 · function

```
void boost::multiprecision::backends::eval_add(mpc_complex_backend<digits10> & result,long i)
```

AST · строки 948–954

```
950 Если (i > 0)
951   Вызывает mpc_add_ui(result.data(), result.data(), i, GMP_RNDN)
952 Иначе
953   Вызывает mpc_sub_ui(result.data(), result.data(), boost::multiprecision::detail::unsigned_abs(i), GMP_RNDN)
```

<a id="sym-1702819"></a>

## boost::multiprecision::backends::eval_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 956 · function

```
void boost::multiprecision::backends::eval_subtract(mpc_complex_backend<digits10> & result,long i)
```

AST · строки 956–962

```
958 Если (i > 0)
959   Вызывает mpc_sub_ui(result.data(), result.data(), i, GMP_RNDN)
960 Иначе
961   Вызывает mpc_add_ui(result.data(), result.data(), boost::multiprecision::detail::unsigned_abs(i), GMP_RNDN)
```

<a id="sym-1702820"></a>

## boost::multiprecision::backends::eval_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 964 · function

```
void boost::multiprecision::backends::eval_multiply(mpc_complex_backend<digits10> & result,long i)
```

AST · строки 964–969

```
966 Вызывает mpc_mul_ui(result.data(), result.data(), boost::multiprecision::detail::unsigned_abs(i), GMP_RNDN)
967 Если (i < 0)
968   Вызывает mpc_neg(result.data(), result.data(), GMP_RNDN)
```

<a id="sym-1702821"></a>

## boost::multiprecision::backends::eval_divide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 971 · function

```
void boost::multiprecision::backends::eval_divide(mpc_complex_backend<digits10> & result,long i)
```

AST · строки 971–976

```
973 Вызывает mpc_div_ui(result.data(), result.data(), boost::multiprecision::detail::unsigned_abs(i), GMP_RNDN)
974 Если (i < 0)
975   Вызывает mpc_neg(result.data(), result.data(), GMP_RNDN)
```

<a id="sym-1702822"></a>

## boost::multiprecision::backends::eval_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 981 · function

```
void boost::multiprecision::backends::eval_add(mpc_complex_backend<D1> & a,const mpc_complex_backend<D2> & x,const mpc_complex_backend<D3> & y)
```

AST · строки 981–984

```
983 Вызывает mpc_add(a.data(), x.data(), y.data(), GMP_RNDN)
```

<a id="sym-1702823"></a>

## boost::multiprecision::backends::eval_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 986 · function

```
void boost::multiprecision::backends::eval_add(mpc_complex_backend<D1> & a,const mpc_complex_backend<D2> & x,const mpfr_float_backend<D3> & y)
```

AST · строки 986–989

```
988 Вызывает mpc_add_fr(a.data(), x.data(), y.data(), GMP_RNDN)
```

<a id="sym-1702824"></a>

## boost::multiprecision::backends::eval_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 991 · function

```
void boost::multiprecision::backends::eval_add(mpc_complex_backend<D1> & a,const mpfr_float_backend<D2> & x,const mpc_complex_backend<D3> & y)
```

AST · строки 991–994

```
993 Вызывает mpc_add_fr(a.data(), y.data(), x.data(), GMP_RNDN)
```

<a id="sym-1702825"></a>

## boost::multiprecision::backends::eval_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 996 · function

```
void boost::multiprecision::backends::eval_add(mpc_complex_backend<D1> & a,const mpc_complex_backend<D2> & x,unsigned long y)
```

AST · строки 996–999

```
998 Вызывает mpc_add_ui(a.data(), x.data(), y, GMP_RNDN)
```

<a id="sym-1702826"></a>

## boost::multiprecision::backends::eval_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 1001 · function

```
void boost::multiprecision::backends::eval_add(mpc_complex_backend<D1> & a,const mpc_complex_backend<D2> & x,long y)
```

AST · строки 1001–1007

```
1003 Если (y < 0)
1004   Вызывает mpc_sub_ui(a.data(), x.data(), boost::multiprecision::detail::unsigned_abs(y), GMP_RNDN)
1005 Иначе
1006   Вызывает mpc_add_ui(a.data(), x.data(), y, GMP_RNDN)
```

<a id="sym-1702827"></a>

## boost::multiprecision::backends::eval_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 1009 · function

```
void boost::multiprecision::backends::eval_add(mpc_complex_backend<D1> & a,unsigned long x,const mpc_complex_backend<D2> & y)
```

AST · строки 1009–1012

```
1011 Вызывает mpc_add_ui(a.data(), y.data(), x, GMP_RNDN)
```

<a id="sym-1702828"></a>

## boost::multiprecision::backends::eval_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 1014 · function

```
void boost::multiprecision::backends::eval_add(mpc_complex_backend<D1> & a,long x,const mpc_complex_backend<D2> & y)
```

AST · строки 1014–1023

```
1016 Если (x < 0)
1018   Вызывает mpc_ui_sub(a.data(), boost::multiprecision::detail::unsigned_abs(x), y.data(), GMP_RNDN)
1019   Вызывает mpc_neg(a.data(), a.data(), GMP_RNDN)
1021 Иначе
1022   Вызывает mpc_add_ui(a.data(), y.data(), x, GMP_RNDN)
```

<a id="sym-1702829"></a>

## boost::multiprecision::backends::eval_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 1025 · function

```
void boost::multiprecision::backends::eval_subtract(mpc_complex_backend<D1> & a,const mpc_complex_backend<D2> & x,const mpc_complex_backend<D3> & y)
```

AST · строки 1025–1028

```
1027 Вызывает mpc_sub(a.data(), x.data(), y.data(), GMP_RNDN)
```

<a id="sym-1702830"></a>

## boost::multiprecision::backends::eval_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 1030 · function

```
void boost::multiprecision::backends::eval_subtract(mpc_complex_backend<D1> & a,const mpc_complex_backend<D2> & x,const mpfr_float_backend<D3> & y)
```

AST · строки 1030–1033

```
1032 Вызывает mpc_sub_fr(a.data(), x.data(), y.data(), GMP_RNDN)
```

<a id="sym-1702831"></a>

## boost::multiprecision::backends::eval_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 1035 · function

```
void boost::multiprecision::backends::eval_subtract(mpc_complex_backend<D1> & a,const mpfr_float_backend<D2> & x,const mpc_complex_backend<D3> & y)
```

AST · строки 1035–1038

```
1037 Вызывает mpc_fr_sub(a.data(), x.data(), y.data(), GMP_RNDN)
```

<a id="sym-1702832"></a>

## boost::multiprecision::backends::eval_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 1040 · function

```
void boost::multiprecision::backends::eval_subtract(mpc_complex_backend<D1> & a,const mpc_complex_backend<D2> & x,unsigned long y)
```

AST · строки 1040–1043

```
1042 Вызывает mpc_sub_ui(a.data(), x.data(), y, GMP_RNDN)
```

<a id="sym-1702833"></a>

## boost::multiprecision::backends::eval_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 1045 · function

```
void boost::multiprecision::backends::eval_subtract(mpc_complex_backend<D1> & a,const mpc_complex_backend<D2> & x,long y)
```

AST · строки 1045–1051

```
1047 Если (y < 0)
1048   Вызывает mpc_add_ui(a.data(), x.data(), boost::multiprecision::detail::unsigned_abs(y), GMP_RNDN)
1049 Иначе
1050   Вызывает mpc_sub_ui(a.data(), x.data(), y, GMP_RNDN)
```

<a id="sym-1702834"></a>

## boost::multiprecision::backends::eval_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 1053 · function

```
void boost::multiprecision::backends::eval_subtract(mpc_complex_backend<D1> & a,unsigned long x,const mpc_complex_backend<D2> & y)
```

AST · строки 1053–1056

```
1055 Вызывает mpc_ui_sub(a.data(), x, y.data(), GMP_RNDN)
```

<a id="sym-1702835"></a>

## boost::multiprecision::backends::eval_subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 1058 · function

```
void boost::multiprecision::backends::eval_subtract(mpc_complex_backend<D1> & a,long x,const mpc_complex_backend<D2> & y)
```

AST · строки 1058–1067

```
1060 Если (x < 0)
1062   Вызывает mpc_add_ui(a.data(), y.data(), boost::multiprecision::detail::unsigned_abs(x), GMP_RNDN)
1063   Вызывает mpc_neg(a.data(), a.data(), GMP_RNDN)
1065 Иначе
1066   Вызывает mpc_ui_sub(a.data(), x, y.data(), GMP_RNDN)
```

<a id="sym-1702836"></a>

## boost::multiprecision::backends::eval_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 1070 · function

```
void boost::multiprecision::backends::eval_multiply(mpc_complex_backend<D1> & a,const mpc_complex_backend<D2> & x,const mpc_complex_backend<D3> & y)
```

AST · строки 1070–1076

```
1072 Если ((void*)&x == (void*)&y)
1073   Вызывает mpc_sqr(a.data(), x.data(), GMP_RNDN)
1074 Иначе
1075   Вызывает mpc_mul(a.data(), x.data(), y.data(), GMP_RNDN)
```

<a id="sym-1702837"></a>

## boost::multiprecision::backends::eval_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 1078 · function

```
void boost::multiprecision::backends::eval_multiply(mpc_complex_backend<D1> & a,const mpc_complex_backend<D2> & x,const mpfr_float_backend<D3> & y)
```

AST · строки 1078–1081

```
1080 Вызывает mpc_mul_fr(a.data(), x.data(), y.data(), GMP_RNDN)
```

<a id="sym-1702838"></a>

## boost::multiprecision::backends::eval_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 1083 · function

```
void boost::multiprecision::backends::eval_multiply(mpc_complex_backend<D1> & a,const mpfr_float_backend<D2> & x,const mpc_complex_backend<D3> & y)
```

AST · строки 1083–1086

```
1085 Вызывает mpc_mul_fr(a.data(), y.data(), x.data(), GMP_RNDN)
```

<a id="sym-1702839"></a>

## boost::multiprecision::backends::eval_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 1088 · function

```
void boost::multiprecision::backends::eval_multiply(mpc_complex_backend<D1> & a,const mpc_complex_backend<D2> & x,unsigned long y)
```

AST · строки 1088–1091

```
1090 Вызывает mpc_mul_ui(a.data(), x.data(), y, GMP_RNDN)
```

<a id="sym-1702840"></a>

## boost::multiprecision::backends::eval_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 1093 · function

```
void boost::multiprecision::backends::eval_multiply(mpc_complex_backend<D1> & a,const mpc_complex_backend<D2> & x,long y)
```

AST · строки 1093–1102

```
1095 Если (y < 0)
1097   Вызывает mpc_mul_ui(a.data(), x.data(), boost::multiprecision::detail::unsigned_abs(y), GMP_RNDN)
1098   Вызывает a.negate()
1100 Иначе
1101   Вызывает mpc_mul_ui(a.data(), x.data(), y, GMP_RNDN)
```

<a id="sym-1702841"></a>

## boost::multiprecision::backends::eval_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 1104 · function

```
void boost::multiprecision::backends::eval_multiply(mpc_complex_backend<D1> & a,unsigned long x,const mpc_complex_backend<D2> & y)
```

AST · строки 1104–1107

```
1106 Вызывает mpc_mul_ui(a.data(), y.data(), x, GMP_RNDN)
```

<a id="sym-1702842"></a>

## boost::multiprecision::backends::eval_multiply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 1109 · function

```
void boost::multiprecision::backends::eval_multiply(mpc_complex_backend<D1> & a,long x,const mpc_complex_backend<D2> & y)
```

AST · строки 1109–1118

```
1111 Если (x < 0)
1113   Вызывает mpc_mul_ui(a.data(), y.data(), boost::multiprecision::detail::unsigned_abs(x), GMP_RNDN)
1114   Вызывает mpc_neg(a.data(), a.data(), GMP_RNDN)
1116 Иначе
1117   Вызывает mpc_mul_ui(a.data(), y.data(), x, GMP_RNDN)
```

<a id="sym-1702843"></a>

## boost::multiprecision::backends::eval_divide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 1121 · function

```
void boost::multiprecision::backends::eval_divide(mpc_complex_backend<D1> & a,const mpc_complex_backend<D2> & x,const mpc_complex_backend<D3> & y)
```

AST · строки 1121–1124

```
1123 Вызывает mpc_div(a.data(), x.data(), y.data(), GMP_RNDN)
```

<a id="sym-1702844"></a>

## boost::multiprecision::backends::eval_divide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 1126 · function

```
void boost::multiprecision::backends::eval_divide(mpc_complex_backend<D1> & a,const mpc_complex_backend<D2> & x,const mpfr_float_backend<D3> & y)
```

AST · строки 1126–1129

```
1128 Вызывает mpc_div_fr(a.data(), x.data(), y.data(), GMP_RNDN)
```

<a id="sym-1702845"></a>

## boost::multiprecision::backends::eval_divide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 1131 · function

```
void boost::multiprecision::backends::eval_divide(mpc_complex_backend<D1> & a,const mpfr_float_backend<D2> & x,const mpc_complex_backend<D3> & y)
```

AST · строки 1131–1134

```
1133 Вызывает mpc_fr_div(a.data(), x.data(), y.data(), GMP_RNDN)
```

<a id="sym-1702846"></a>

## boost::multiprecision::backends::eval_divide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 1136 · function

```
void boost::multiprecision::backends::eval_divide(mpc_complex_backend<D1> & a,const mpc_complex_backend<D2> & x,unsigned long y)
```

AST · строки 1136–1139

```
1138 Вызывает mpc_div_ui(a.data(), x.data(), y, GMP_RNDN)
```

<a id="sym-1702847"></a>

## boost::multiprecision::backends::eval_divide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 1141 · function

```
void boost::multiprecision::backends::eval_divide(mpc_complex_backend<D1> & a,const mpc_complex_backend<D2> & x,long y)
```

AST · строки 1141–1150

```
1143 Если (y < 0)
1145   Вызывает mpc_div_ui(a.data(), x.data(), boost::multiprecision::detail::unsigned_abs(y), GMP_RNDN)
1146   Вызывает a.negate()
1148 Иначе
1149   Вызывает mpc_div_ui(a.data(), x.data(), y, GMP_RNDN)
```

<a id="sym-1702848"></a>

## boost::multiprecision::backends::eval_divide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 1152 · function

```
void boost::multiprecision::backends::eval_divide(mpc_complex_backend<D1> & a,unsigned long x,const mpc_complex_backend<D2> & y)
```

AST · строки 1152–1155

```
1154 Вызывает mpc_ui_div(a.data(), x, y.data(), GMP_RNDN)
```

<a id="sym-1702849"></a>

## boost::multiprecision::backends::eval_divide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 1157 · function

```
void boost::multiprecision::backends::eval_divide(mpc_complex_backend<D1> & a,long x,const mpc_complex_backend<D2> & y)
```

AST · строки 1157–1166

```
1159 Если (x < 0)
1161   Вызывает mpc_ui_div(a.data(), boost::multiprecision::detail::unsigned_abs(x), y.data(), GMP_RNDN)
1162   Вызывает mpc_neg(a.data(), a.data(), GMP_RNDN)
1164 Иначе
1165   Вызывает mpc_ui_div(a.data(), x, y.data(), GMP_RNDN)
```

<a id="sym-1702850"></a>

## boost::multiprecision::backends::eval_is_zero

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 1169 · function

```
bool boost::multiprecision::backends::eval_is_zero(const mpc_complex_backend<digits10> & val)
```

AST · строки 1169–1172

```
1171 Возвращает (0 != mpfr_zero_p(mpc_realref(val.data()))) && (0 != mpfr_zero_p(mpc_imagref(val.data())))
```

<a id="sym-1702851"></a>

## boost::multiprecision::backends::eval_get_sign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 1174 · function

```
int boost::multiprecision::backends::eval_get_sign(const mpc_complex_backend<digits10> &)
```

AST · строки 1174–1178

```
1176 Операция — static_assert(digits10 == UINT_MAX, "Complex numbers have no sign bit.");
1177 Возвращает 0
```

<a id="sym-1702852"></a>

## boost::multiprecision::backends::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 1181 · function

```
void boost::multiprecision::backends::eval_convert_to(unsigned long * result,const mpc_complex_backend<digits10> & val)
```

AST · строки 1181–1190

```
1183 Если (0 == mpfr_zero_p(mpc_imagref(val.data())))
1185   Вызывает BOOST_MP_THROW_EXCEPTION(std::runtime_error("Could not convert imaginary number to scalar."))
1187 Объявляет — mpfr_float_backend<digits10> t;
1188 Вызывает mpc_real(t.data(), val.data(), GMP_RNDN)
1189 Вызывает eval_convert_to(result, t)
```

<a id="sym-1702853"></a>

## boost::multiprecision::backends::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 1192 · function

```
void boost::multiprecision::backends::eval_convert_to(long * result,const mpc_complex_backend<digits10> & val)
```

AST · строки 1192–1201

```
1194 Если (0 == mpfr_zero_p(mpc_imagref(val.data())))
1196   Вызывает BOOST_MP_THROW_EXCEPTION(std::runtime_error("Could not convert imaginary number to scalar."))
1198 Объявляет — mpfr_float_backend<digits10> t;
1199 Вызывает mpc_real(t.data(), val.data(), GMP_RNDN)
1200 Вызывает eval_convert_to(result, t)
```

<a id="sym-1702854"></a>

## boost::multiprecision::backends::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 1204 · function

```
void boost::multiprecision::backends::eval_convert_to(unsigned long long * result,const mpc_complex_backend<digits10> & val)
```

AST · строки 1204–1213

```
1206 Если (0 == mpfr_zero_p(mpc_imagref(val.data())))
1208   Вызывает BOOST_MP_THROW_EXCEPTION(std::runtime_error("Could not convert imaginary number to scalar."))
1210 Объявляет — mpfr_float_backend<digits10> t;
1211 Вызывает mpc_real(t.data(), val.data(), GMP_RNDN)
1212 Вызывает eval_convert_to(result, t)
```

<a id="sym-1702855"></a>

## boost::multiprecision::backends::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 1215 · function

```
void boost::multiprecision::backends::eval_convert_to(long long * result,const mpc_complex_backend<digits10> & val)
```

AST · строки 1215–1224

```
1217 Если (0 == mpfr_zero_p(mpc_imagref(val.data())))
1219   Вызывает BOOST_MP_THROW_EXCEPTION(std::runtime_error("Could not convert imaginary number to scalar."))
1221 Объявляет — mpfr_float_backend<digits10> t;
1222 Вызывает mpc_real(t.data(), val.data(), GMP_RNDN)
1223 Вызывает eval_convert_to(result, t)
```

<a id="sym-1702856"></a>

## boost::multiprecision::backends::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 1227 · function

```
void boost::multiprecision::backends::eval_convert_to(double * result,const mpc_complex_backend<digits10> & val)
```

AST · строки 1227–1236

```
1229 Если (0 == mpfr_zero_p(mpc_imagref(val.data())))
1231   Вызывает BOOST_MP_THROW_EXCEPTION(std::runtime_error("Could not convert imaginary number to scalar."))
1233 Объявляет — mpfr_float_backend<digits10> t;
1234 Вызывает mpc_real(t.data(), val.data(), GMP_RNDN)
1235 Вызывает eval_convert_to(result, t)
```

<a id="sym-1702857"></a>

## boost::multiprecision::backends::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 1238 · function

```
void boost::multiprecision::backends::eval_convert_to(long double * result,const mpc_complex_backend<digits10> & val)
```

AST · строки 1238–1247

```
1240 Если (0 == mpfr_zero_p(mpc_imagref(val.data())))
1242   Вызывает BOOST_MP_THROW_EXCEPTION(std::runtime_error("Could not convert imaginary number to scalar."))
1244 Объявляет — mpfr_float_backend<digits10> t;
1245 Вызывает mpc_real(t.data(), val.data(), GMP_RNDN)
1246 Вызывает eval_convert_to(result, t)
```

<a id="sym-1702858"></a>

## boost::multiprecision::backends::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 1250 · function

```
void boost::multiprecision::backends::eval_convert_to(uint128_type * result,const mpc_complex_backend<digits10> & val)
```

AST · строки 1250–1260

```
1252 Объявляет — using default_ops::eval_convert_to;
1253 Если (0 == mpfr_zero_p(mpc_imagref(val.data())))
1255   Вызывает BOOST_MP_THROW_EXCEPTION(std::runtime_error("Could not convert imaginary number to scalar."))
1257 Объявляет — mpfr_float_backend<digits10> t;
1258 Вызывает mpc_real(t.data(), val.data(), GMP_RNDN)
1259 Вызывает eval_convert_to(result, t)
```

<a id="sym-1702859"></a>

## boost::multiprecision::backends::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 1262 · function

```
void boost::multiprecision::backends::eval_convert_to(int128_type * result,const mpc_complex_backend<digits10> & val)
```

AST · строки 1262–1272

```
1264 Объявляет — using default_ops::eval_convert_to;
1265 Если (0 == mpfr_zero_p(mpc_imagref(val.data())))
1267   Вызывает BOOST_MP_THROW_EXCEPTION(std::runtime_error("Could not convert imaginary number to scalar."))
1269 Объявляет — mpfr_float_backend<digits10> t;
1270 Вызывает mpc_real(t.data(), val.data(), GMP_RNDN)
1271 Вызывает eval_convert_to(result, t)
```

<a id="sym-1702860"></a>

## boost::multiprecision::backends::eval_convert_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 1276 · function

```
void boost::multiprecision::backends::eval_convert_to(float128_type * result,const mpc_complex_backend<digits10> & val)
```

AST · строки 1276–1286

```
1278 Объявляет — using default_ops::eval_convert_to;
1279 Если (0 == mpfr_zero_p(mpc_imagref(val.data())))
1281   Вызывает BOOST_MP_THROW_EXCEPTION(std::runtime_error("Could not convert imaginary number to scalar."))
1283 Объявляет — mpfr_float_backend<digits10> t;
1284 Вызывает mpc_real(t.data(), val.data(), GMP_RNDN)
1285 Вызывает eval_convert_to(result, t)
```

<a id="sym-1702861"></a>

## boost::multiprecision::backends::assign_components_set_precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 1290 · function

```
void boost::multiprecision::backends::assign_components_set_precision(mpc_complex_backend<0> & result,const mpfr_float_backend<0,AllocationType> & a,const mpfr_float_backend<0,AllocationType> & b)
```

AST · строки 1290–1297

```
1292 Если (result.thread_default_variable_precision_options() >= variable_precision_options::preserve_component_precision)
1294   Объявляет — unsigned long prec = (std::max)(mpfr_get_prec(a.data()), mpfr_get_prec(b.data()));
1295   Вызывает mpc_set_prec(result.data(), prec)
```

<a id="sym-1702862"></a>

## boost::multiprecision::backends::assign_components_set_precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 1299 · function

```
void boost::multiprecision::backends::assign_components_set_precision(mpc_complex_backend<0> & result,const mpfr_float_backend<D2,AllocationType> & a,const mpfr_float_backend<D2,AllocationType> & b)
```

AST · строки 1299–1306

```
1301 Если (result.thread_default_variable_precision_options() >= variable_precision_options::preserve_related_precision)
1303   Объявляет — unsigned long prec = (std::max)(mpfr_get_prec(a.data()), mpfr_get_prec(b.data()));
1304   Вызывает mpc_set_prec(result.data(), prec)
```

<a id="sym-1702863"></a>

## boost::multiprecision::backends::assign_components_set_precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 1308 · function

```
void boost::multiprecision::backends::assign_components_set_precision(mpc_complex_backend<D1> &,const mpfr_float_backend<D2,AllocationType> &,const mpfr_float_backend<D2,AllocationType> &)
```

AST · строки 1308–1310

```
1309 Пустое тело функции.
```

<a id="sym-1702864"></a>

## boost::multiprecision::backends::assign_components

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 1313 · function

```
void boost::multiprecision::backends::assign_components(mpc_complex_backend<D1> & result,const mpfr_float_backend<D2,AllocationType> & a,const mpfr_float_backend<D2,AllocationType> & b)
```

AST · строки 1313–1333

```
1319 Вызывает assign_components_set_precision(result, a, b)
1320 Объявляет — using default_ops::eval_fpclassify;
1321 Если (eval_fpclassify(a) == static_cast<int>(FP_NAN))
1323   Вызывает mpc_set_fr(result.data(), a.data(), GMP_RNDN)
1325 Иначе
1325   Если (eval_fpclassify(b) == static_cast<int>(FP_NAN))
1327     Вызывает mpc_set_fr(result.data(), b.data(), GMP_RNDN)
1329   Иначе
1331     Вызывает mpc_set_fr_fr(result.data(), a.data(), b.data(), GMP_RNDN)
```

<a id="sym-1702865"></a>

## boost::multiprecision::backends::assign_components

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 1336 · function

```
void boost::multiprecision::backends::assign_components(mpc_complex_backend<D1> & result,unsigned long a,unsigned long b)
```

AST · строки 1336–1339

```
1338 Вызывает mpc_set_ui_ui(result.data(), a, b, GMP_RNDN)
```

<a id="sym-1702866"></a>

## boost::multiprecision::backends::assign_components

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 1342 · function

```
void boost::multiprecision::backends::assign_components(mpc_complex_backend<D1> & result,long a,long b)
```

AST · строки 1342–1345

```
1344 Вызывает mpc_set_si_si(result.data(), a, b, GMP_RNDN)
```

<a id="sym-1702867"></a>

## boost::multiprecision::backends::assign_components

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 1349 · function

```
void boost::multiprecision::backends::assign_components(mpc_complex_backend<D1> & result,unsigned long long a,unsigned long long b)
```

AST · строки 1349–1352

```
1351 Вызывает mpc_set_uj_uj(result.data(), a, b, GMP_RNDN)
```

<a id="sym-1702868"></a>

## boost::multiprecision::backends::assign_components

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 1355 · function

```
void boost::multiprecision::backends::assign_components(mpc_complex_backend<D1> & result,long long a,long long b)
```

AST · строки 1355–1358

```
1357 Вызывает mpc_set_sj_sj(result.data(), a, b, GMP_RNDN)
```

<a id="sym-1702869"></a>

## boost::multiprecision::backends::assign_components

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 1362 · function

```
void boost::multiprecision::backends::assign_components(mpc_complex_backend<D1> & result,double a,double b)
```

AST · строки 1362–1376

```
1364 Если (BOOST_MP_ISNAN(a))
1366   Вызывает mpc_set_d(result.data(), a, GMP_RNDN)
1368 Иначе
1368   Если (BOOST_MP_ISNAN(b))
1370     Вызывает mpc_set_d(result.data(), b, GMP_RNDN)
1372   Иначе
1374     Вызывает mpc_set_d_d(result.data(), a, b, GMP_RNDN)
```

<a id="sym-1702870"></a>

## boost::multiprecision::backends::assign_components

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 1379 · function

```
void boost::multiprecision::backends::assign_components(mpc_complex_backend<D1> & result,long double a,long double b)
```

AST · строки 1379–1393

```
1381 Если (BOOST_MP_ISNAN(a))
1383   Вызывает mpc_set_d(result.data(), a, GMP_RNDN)
1385 Иначе
1385   Если (BOOST_MP_ISNAN(b))
1387     Вызывает mpc_set_d(result.data(), b, GMP_RNDN)
1389   Иначе
1391     Вызывает mpc_set_ld_ld(result.data(), a, b, GMP_RNDN)
```

<a id="sym-1702871"></a>

## boost::multiprecision::backends::eval_sqrt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 1399 · function

```
void boost::multiprecision::backends::eval_sqrt(mpc_complex_backend<Digits10> & result,const mpc_complex_backend<Digits10> & val)
```

AST · строки 1399–1402

```
1401 Вызывает mpc_sqrt(result.data(), val.data(), GMP_RNDN)
```

<a id="sym-1702872"></a>

## boost::multiprecision::backends::eval_pow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 1405 · function

```
void boost::multiprecision::backends::eval_pow(mpc_complex_backend<Digits10> & result,const mpc_complex_backend<Digits10> & b,const mpc_complex_backend<Digits10> & e)
```

AST · строки 1405–1408

```
1407 Вызывает mpc_pow(result.data(), b.data(), e.data(), GMP_RNDN)
```

<a id="sym-1702873"></a>

## boost::multiprecision::backends::eval_exp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 1411 · function

```
void boost::multiprecision::backends::eval_exp(mpc_complex_backend<Digits10> & result,const mpc_complex_backend<Digits10> & arg)
```

AST · строки 1411–1414

```
1413 Вызывает mpc_exp(result.data(), arg.data(), GMP_RNDN)
```

<a id="sym-1702874"></a>

## boost::multiprecision::backends::eval_log

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 1417 · function

```
void boost::multiprecision::backends::eval_log(mpc_complex_backend<Digits10> & result,const mpc_complex_backend<Digits10> & arg)
```

AST · строки 1417–1420

```
1419 Вызывает mpc_log(result.data(), arg.data(), GMP_RNDN)
```

<a id="sym-1702875"></a>

## boost::multiprecision::backends::eval_log10

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 1423 · function

```
void boost::multiprecision::backends::eval_log10(mpc_complex_backend<Digits10> & result,const mpc_complex_backend<Digits10> & arg)
```

AST · строки 1423–1426

```
1425 Вызывает mpc_log10(result.data(), arg.data(), GMP_RNDN)
```

<a id="sym-1702876"></a>

## boost::multiprecision::backends::eval_sin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 1429 · function

```
void boost::multiprecision::backends::eval_sin(mpc_complex_backend<Digits10> & result,const mpc_complex_backend<Digits10> & arg)
```

AST · строки 1429–1432

```
1431 Вызывает mpc_sin(result.data(), arg.data(), GMP_RNDN)
```

<a id="sym-1702877"></a>

## boost::multiprecision::backends::eval_cos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 1435 · function

```
void boost::multiprecision::backends::eval_cos(mpc_complex_backend<Digits10> & result,const mpc_complex_backend<Digits10> & arg)
```

AST · строки 1435–1438

```
1437 Вызывает mpc_cos(result.data(), arg.data(), GMP_RNDN)
```

<a id="sym-1702878"></a>

## boost::multiprecision::backends::eval_tan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 1441 · function

```
void boost::multiprecision::backends::eval_tan(mpc_complex_backend<Digits10> & result,const mpc_complex_backend<Digits10> & arg)
```

AST · строки 1441–1444

```
1443 Вызывает mpc_tan(result.data(), arg.data(), GMP_RNDN)
```

<a id="sym-1702879"></a>

## boost::multiprecision::backends::eval_asin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 1447 · function

```
void boost::multiprecision::backends::eval_asin(mpc_complex_backend<Digits10> & result,const mpc_complex_backend<Digits10> & arg)
```

AST · строки 1447–1450

```
1449 Вызывает mpc_asin(result.data(), arg.data(), GMP_RNDN)
```

<a id="sym-1702880"></a>

## boost::multiprecision::backends::eval_acos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 1453 · function

```
void boost::multiprecision::backends::eval_acos(mpc_complex_backend<Digits10> & result,const mpc_complex_backend<Digits10> & arg)
```

AST · строки 1453–1456

```
1455 Вызывает mpc_acos(result.data(), arg.data(), GMP_RNDN)
```

<a id="sym-1702881"></a>

## boost::multiprecision::backends::eval_atan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 1459 · function

```
void boost::multiprecision::backends::eval_atan(mpc_complex_backend<Digits10> & result,const mpc_complex_backend<Digits10> & arg)
```

AST · строки 1459–1462

```
1461 Вызывает mpc_atan(result.data(), arg.data(), GMP_RNDN)
```

<a id="sym-1702882"></a>

## boost::multiprecision::backends::eval_sinh

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 1465 · function

```
void boost::multiprecision::backends::eval_sinh(mpc_complex_backend<Digits10> & result,const mpc_complex_backend<Digits10> & arg)
```

AST · строки 1465–1468

```
1467 Вызывает mpc_sinh(result.data(), arg.data(), GMP_RNDN)
```

<a id="sym-1702883"></a>

## boost::multiprecision::backends::eval_cosh

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 1471 · function

```
void boost::multiprecision::backends::eval_cosh(mpc_complex_backend<Digits10> & result,const mpc_complex_backend<Digits10> & arg)
```

AST · строки 1471–1474

```
1473 Вызывает mpc_cosh(result.data(), arg.data(), GMP_RNDN)
```

<a id="sym-1702884"></a>

## boost::multiprecision::backends::eval_tanh

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 1477 · function

```
void boost::multiprecision::backends::eval_tanh(mpc_complex_backend<Digits10> & result,const mpc_complex_backend<Digits10> & arg)
```

AST · строки 1477–1480

```
1479 Вызывает mpc_tanh(result.data(), arg.data(), GMP_RNDN)
```

<a id="sym-1702885"></a>

## boost::multiprecision::backends::eval_asinh

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 1483 · function

```
void boost::multiprecision::backends::eval_asinh(mpc_complex_backend<Digits10> & result,const mpc_complex_backend<Digits10> & arg)
```

AST · строки 1483–1486

```
1485 Вызывает mpc_asinh(result.data(), arg.data(), GMP_RNDN)
```

<a id="sym-1702886"></a>

## boost::multiprecision::backends::eval_acosh

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 1489 · function

```
void boost::multiprecision::backends::eval_acosh(mpc_complex_backend<Digits10> & result,const mpc_complex_backend<Digits10> & arg)
```

AST · строки 1489–1492

```
1491 Вызывает mpc_acosh(result.data(), arg.data(), GMP_RNDN)
```

<a id="sym-1702887"></a>

## boost::multiprecision::backends::eval_atanh

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 1495 · function

```
void boost::multiprecision::backends::eval_atanh(mpc_complex_backend<Digits10> & result,const mpc_complex_backend<Digits10> & arg)
```

AST · строки 1495–1498

```
1497 Вызывает mpc_atanh(result.data(), arg.data(), GMP_RNDN)
```

<a id="sym-1702888"></a>

## boost::multiprecision::backends::eval_conj

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 1501 · function

```
void boost::multiprecision::backends::eval_conj(mpc_complex_backend<Digits10> & result,const mpc_complex_backend<Digits10> & arg)
```

AST · строки 1501–1504

```
1503 Вызывает mpc_conj(result.data(), arg.data(), GMP_RNDN)
```

<a id="sym-1702889"></a>

## boost::multiprecision::backends::eval_proj

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 1507 · function

```
void boost::multiprecision::backends::eval_proj(mpc_complex_backend<Digits10> & result,const mpc_complex_backend<Digits10> & arg)
```

AST · строки 1507–1510

```
1509 Вызывает mpc_proj(result.data(), arg.data(), GMP_RNDN)
```

<a id="sym-1702890"></a>

## boost::multiprecision::backends::eval_real

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 1513 · function

```
void boost::multiprecision::backends::eval_real(mpfr_float_backend<Digits10> & result,const mpc_complex_backend<Digits10> & arg)
```

AST · строки 1513–1517

```
1515 Вызывает mpfr_set_prec(result.data(), mpfr_get_prec(mpc_realref(arg.data())))
1516 Вызывает mpfr_set(result.data(), mpc_realref(arg.data()), GMP_RNDN)
```

<a id="sym-1702891"></a>

## boost::multiprecision::backends::eval_imag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 1519 · function

```
void boost::multiprecision::backends::eval_imag(mpfr_float_backend<Digits10> & result,const mpc_complex_backend<Digits10> & arg)
```

AST · строки 1519–1523

```
1521 Вызывает mpfr_set_prec(result.data(), mpfr_get_prec(mpc_imagref(arg.data())))
1522 Вызывает mpfr_set(result.data(), mpc_imagref(arg.data()), GMP_RNDN)
```

<a id="sym-1702892"></a>

## boost::multiprecision::backends::eval_set_imag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 1526 · function

```
void boost::multiprecision::backends::eval_set_imag(mpc_complex_backend<Digits10> & result,const mpfr_float_backend<Digits10> & arg)
```

AST · строки 1526–1529

```
1528 Вызывает mpfr_set(mpc_imagref(result.data()), arg.data(), GMP_RNDN)
```

<a id="sym-1702893"></a>

## boost::multiprecision::backends::eval_set_real

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 1532 · function

```
void boost::multiprecision::backends::eval_set_real(mpc_complex_backend<Digits10> & result,const mpfr_float_backend<Digits10> & arg)
```

AST · строки 1532–1535

```
1534 Вызывает mpfr_set(mpc_realref(result.data()), arg.data(), GMP_RNDN)
```

<a id="sym-1702894"></a>

## boost::multiprecision::backends::eval_set_real

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 1537 · function

```
void boost::multiprecision::backends::eval_set_real(mpc_complex_backend<Digits10> & result,const gmp_int & arg)
```

AST · строки 1537–1540

```
1539 Вызывает mpfr_set_z(mpc_realref(result.data()), arg.data(), GMP_RNDN)
```

<a id="sym-1702895"></a>

## boost::multiprecision::backends::eval_set_real

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 1542 · function

```
void boost::multiprecision::backends::eval_set_real(mpc_complex_backend<Digits10> & result,const gmp_rational & arg)
```

AST · строки 1542–1545

```
1544 Вызывает mpfr_set_q(mpc_realref(result.data()), arg.data(), GMP_RNDN)
```

<a id="sym-1702896"></a>

## boost::multiprecision::backends::eval_set_real

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 1547 · function

```
void boost::multiprecision::backends::eval_set_real(mpc_complex_backend<Digits10> & result,const unsigned & arg)
```

AST · строки 1547–1550

```
1549 Вызывает mpfr_set_ui(mpc_realref(result.data()), arg, GMP_RNDN)
```

<a id="sym-1702897"></a>

## boost::multiprecision::backends::eval_set_real

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 1552 · function

```
void boost::multiprecision::backends::eval_set_real(mpc_complex_backend<Digits10> & result,const unsigned long & arg)
```

AST · строки 1552–1555

```
1554 Вызывает mpfr_set_ui(mpc_realref(result.data()), arg, GMP_RNDN)
```

<a id="sym-1702898"></a>

## boost::multiprecision::backends::eval_set_real

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 1557 · function

```
void boost::multiprecision::backends::eval_set_real(mpc_complex_backend<Digits10> & result,const int & arg)
```

AST · строки 1557–1560

```
1559 Вызывает mpfr_set_si(mpc_realref(result.data()), arg, GMP_RNDN)
```

<a id="sym-1702899"></a>

## boost::multiprecision::backends::eval_set_real

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 1562 · function

```
void boost::multiprecision::backends::eval_set_real(mpc_complex_backend<Digits10> & result,const long & arg)
```

AST · строки 1562–1565

```
1564 Вызывает mpfr_set_si(mpc_realref(result.data()), arg, GMP_RNDN)
```

<a id="sym-1702900"></a>

## boost::multiprecision::backends::eval_set_real

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 1567 · function

```
void boost::multiprecision::backends::eval_set_real(mpc_complex_backend<Digits10> & result,const float & arg)
```

AST · строки 1567–1570

```
1569 Вызывает mpfr_set_flt(mpc_realref(result.data()), arg, GMP_RNDN)
```

<a id="sym-1702901"></a>

## boost::multiprecision::backends::eval_set_real

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 1572 · function

```
void boost::multiprecision::backends::eval_set_real(mpc_complex_backend<Digits10> & result,const double & arg)
```

AST · строки 1572–1575

```
1574 Вызывает mpfr_set_d(mpc_realref(result.data()), arg, GMP_RNDN)
```

<a id="sym-1702902"></a>

## boost::multiprecision::backends::eval_set_real

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 1577 · function

```
void boost::multiprecision::backends::eval_set_real(mpc_complex_backend<Digits10> & result,const long double & arg)
```

AST · строки 1577–1580

```
1579 Вызывает mpfr_set_ld(mpc_realref(result.data()), arg, GMP_RNDN)
```

<a id="sym-1702903"></a>

## boost::multiprecision::backends::eval_set_real

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 1583 · function

```
void boost::multiprecision::backends::eval_set_real(mpc_complex_backend<Digits10> & result,const unsigned long long & arg)
```

AST · строки 1583–1586

```
1585 Вызывает mpfr_set_uj(mpc_realref(result.data()), arg, GMP_RNDN)
```

<a id="sym-1702904"></a>

## boost::multiprecision::backends::eval_set_real

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 1588 · function

```
void boost::multiprecision::backends::eval_set_real(mpc_complex_backend<Digits10> & result,const long long & arg)
```

AST · строки 1588–1591

```
1590 Вызывает mpfr_set_sj(mpc_realref(result.data()), arg, GMP_RNDN)
```

<a id="sym-1702905"></a>

## boost::multiprecision::backends::eval_set_imag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 1595 · function

```
void boost::multiprecision::backends::eval_set_imag(mpc_complex_backend<Digits10> & result,const gmp_int & arg)
```

AST · строки 1595–1598

```
1597 Вызывает mpfr_set_z(mpc_imagref(result.data()), arg.data(), GMP_RNDN)
```

<a id="sym-1702906"></a>

## boost::multiprecision::backends::eval_set_imag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 1600 · function

```
void boost::multiprecision::backends::eval_set_imag(mpc_complex_backend<Digits10> & result,const gmp_rational & arg)
```

AST · строки 1600–1603

```
1602 Вызывает mpfr_set_q(mpc_imagref(result.data()), arg.data(), GMP_RNDN)
```

<a id="sym-1702907"></a>

## boost::multiprecision::backends::eval_set_imag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 1605 · function

```
void boost::multiprecision::backends::eval_set_imag(mpc_complex_backend<Digits10> & result,const unsigned & arg)
```

AST · строки 1605–1608

```
1607 Вызывает mpfr_set_ui(mpc_imagref(result.data()), arg, GMP_RNDN)
```

<a id="sym-1702908"></a>

## boost::multiprecision::backends::eval_set_imag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 1610 · function

```
void boost::multiprecision::backends::eval_set_imag(mpc_complex_backend<Digits10> & result,const unsigned long & arg)
```

AST · строки 1610–1613

```
1612 Вызывает mpfr_set_ui(mpc_imagref(result.data()), arg, GMP_RNDN)
```

<a id="sym-1702909"></a>

## boost::multiprecision::backends::eval_set_imag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 1615 · function

```
void boost::multiprecision::backends::eval_set_imag(mpc_complex_backend<Digits10> & result,const int & arg)
```

AST · строки 1615–1618

```
1617 Вызывает mpfr_set_si(mpc_imagref(result.data()), arg, GMP_RNDN)
```

<a id="sym-1702910"></a>

## boost::multiprecision::backends::eval_set_imag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 1620 · function

```
void boost::multiprecision::backends::eval_set_imag(mpc_complex_backend<Digits10> & result,const long & arg)
```

AST · строки 1620–1623

```
1622 Вызывает mpfr_set_si(mpc_imagref(result.data()), arg, GMP_RNDN)
```

<a id="sym-1702911"></a>

## boost::multiprecision::backends::eval_set_imag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 1625 · function

```
void boost::multiprecision::backends::eval_set_imag(mpc_complex_backend<Digits10> & result,const float & arg)
```

AST · строки 1625–1628

```
1627 Вызывает mpfr_set_flt(mpc_imagref(result.data()), arg, GMP_RNDN)
```

<a id="sym-1702912"></a>

## boost::multiprecision::backends::eval_set_imag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 1630 · function

```
void boost::multiprecision::backends::eval_set_imag(mpc_complex_backend<Digits10> & result,const double & arg)
```

AST · строки 1630–1633

```
1632 Вызывает mpfr_set_d(mpc_imagref(result.data()), arg, GMP_RNDN)
```

<a id="sym-1702913"></a>

## boost::multiprecision::backends::eval_set_imag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 1635 · function

```
void boost::multiprecision::backends::eval_set_imag(mpc_complex_backend<Digits10> & result,const long double & arg)
```

AST · строки 1635–1638

```
1637 Вызывает mpfr_set_ld(mpc_imagref(result.data()), arg, GMP_RNDN)
```

<a id="sym-1702914"></a>

## boost::multiprecision::backends::eval_set_imag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 1641 · function

```
void boost::multiprecision::backends::eval_set_imag(mpc_complex_backend<Digits10> & result,const unsigned long long & arg)
```

AST · строки 1641–1644

```
1643 Вызывает mpfr_set_uj(mpc_imagref(result.data()), arg, GMP_RNDN)
```

<a id="sym-1702915"></a>

## boost::multiprecision::backends::eval_set_imag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 1646 · function

```
void boost::multiprecision::backends::eval_set_imag(mpc_complex_backend<Digits10> & result,const long long & arg)
```

AST · строки 1646–1649

```
1648 Вызывает mpfr_set_sj(mpc_imagref(result.data()), arg, GMP_RNDN)
```

<a id="sym-1702916"></a>

## boost::multiprecision::backends::hash_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpc.hpp, строка 1653 · function

```
std::size_t boost::multiprecision::backends::hash_value(const mpc_complex_backend<Digits10> & val)
```

AST · строки 1653–1670

```
1655 Объявляет — std::size_t result = 0;
1656 Объявляет — std::size_t len = val.data()[0].re[0]._mpfr_prec / mp_bits_per_limb;
1657 Если (val.data()[0].re[0]._mpfr_prec % mp_bits_per_limb)
1658   Операция — ++len
1659 Цикл — for (std::size_t i = 0; i < len; ++i)
1660   Вызывает boost::multiprecision::detail::hash_combine(result, val.data()[0].re[0]._mpfr_d[i])
1661 Вызывает boost::multiprecision::detail::hash_combine(result, val.data()[0].re[0]._mpfr_exp, val.data()[0].re[0]._mpfr_sign)
1663 Записывает в len значение val.data()[0].im[0]._mpfr_prec / mp_bits_per_limb
1664 Если (val.data()[0].im[0]._mpfr_prec % mp_bits_per_limb)
1665   Операция — ++len
1666 Цикл — for (std::size_t i = 0; i < len; ++i)
1667   Вызывает boost::multiprecision::detail::hash_combine(result, val.data()[0].im[0]._mpfr_d[i])
1668 Вызывает boost::multiprecision::detail::hash_combine(result, val.data()[0].im[0]._mpfr_exp, val.data()[0].im[0]._mpfr_sign)
1669 Возвращает result
```

<a id="sym-1702917"></a>

## boost::multiprecision::interval_error::interval_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 45 · function

```
boost::multiprecision::interval_error::interval_error(const std::string & s)
```

AST · строки 45–45

```
45 Инициализирует — : std::runtime_error(s)
45 Пустое тело функции.
```

<a id="sym-1702918"></a>

## boost::multiprecision::backends::detail::mpfi_sgn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 59 · function

```
int boost::multiprecision::backends::detail::mpfi_sgn(mpfi_srcptr p)
```

AST · строки 59–68

```
61 Если (mpfi_is_zero(p))
62   Возвращает 0
63 Если (mpfi_is_strictly_pos(p))
64   Возвращает 1
65 Если (mpfi_is_strictly_neg(p))
66   Возвращает -1
67 Вызывает BOOST_MP_THROW_EXCEPTION(interval_error("Sign of interval is ambiguous."))
```

<a id="sym-1702919"></a>

## boost::multiprecision::backends::detail::mpfi_float_imp::mpfi_float_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 86 · function

```
boost::multiprecision::backends::detail::mpfi_float_imp::mpfi_float_imp()
```

AST · строки 86–90

```
88 Вызывает mpfi_init2(m_data, multiprecision::detail::digits10_2_2(digits10 ? digits10 : (unsigned)get_default_precision()))
89 Вызывает mpfi_set_ui(m_data, 0u)
```

<a id="sym-1702920"></a>

## boost::multiprecision::backends::detail::mpfi_float_imp::mpfi_float_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 91 · function

```
boost::multiprecision::backends::detail::mpfi_float_imp::mpfi_float_imp(unsigned prec)
```

AST · строки 91–95

```
93 Вызывает mpfi_init2(m_data, prec)
94 Вызывает mpfi_set_ui(m_data, 0u)
```

<a id="sym-1702921"></a>

## boost::multiprecision::backends::detail::mpfi_float_imp::mpfi_float_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 97 · function

```
boost::multiprecision::backends::detail::mpfi_float_imp::mpfi_float_imp(const mpfi_float_imp & o)
```

AST · строки 97–102

```
99 Вызывает mpfi_init2(m_data, preserve_source_precision() ? mpfi_get_prec(o.data()) : boost::multiprecision::detail::digits10_2_2(get_default_precision()))
100 Если (o.m_data[0].left._mpfr_d)
101   Вызывает mpfi_set(m_data, o.m_data)
```

<a id="sym-1702922"></a>

## boost::multiprecision::backends::detail::mpfi_float_imp::mpfi_float_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 104 · function

```
boost::multiprecision::backends::detail::mpfi_float_imp::mpfi_float_imp(const mpfr_float_imp<D,AllocationType> & o)
```

AST · строки 104–109

```
106 Вызывает mpfi_init2(m_data, (D == 0 ? preserve_component_precision() : preserve_related_precision()) ? mpfr_get_prec(o.data()) : boost::multiprecision::detail::digits10_2_2(get_default_precision()))
107 Если (o.data()[0]._mpfr_d)
108   Вызывает mpfi_set_fr(m_data, o.data())
```

<a id="sym-1702923"></a>

## boost::multiprecision::backends::detail::mpfi_float_imp::mpfi_float_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 111 · function

```
boost::multiprecision::backends::detail::mpfi_float_imp::mpfi_float_imp(mpfi_float_imp && o)
```

AST · строки 111–125

```
113 Объявляет — mpfr_prec_t binary_default_precision = boost::multiprecision::detail::digits10_2_2(get_default_precision());
114 Если ((this->get_default_options() != variable_precision_options::preserve_target_precision) || (mpfi_get_prec(o.data()) == binary_default_precision))
116   Записывает в m_data[0] значение o.m_data[0]
117   Записывает в o.m_data[0].left._mpfr_d значение nullptr
119 Иначе
122   Вызывает mpfi_init2(m_data, binary_default_precision)
123   Вызывает mpfi_set(m_data, o.m_data)
```

<a id="sym-1702924"></a>

## boost::multiprecision::backends::detail::mpfi_float_imp::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 126 · function

```
mpfi_float_imp & boost::multiprecision::backends::detail::mpfi_float_imp::operator =(const mpfi_float_imp & o)
```

Границы Ctags · строки 126–139

```
128 Если (this != &o)
130   Если (m_data[0].left._mpfr_d == nullptr)
131     Вызывает mpfi_init2(m_data, preserve_source_precision() ? mpfi_get_prec(o.m_data) : boost::multiprecision::detail::digits10_2_2(get_default_precision()))
132   Иначе
132     Если (preserve_source_precision() && (mpfi_get_prec(o.data()) != mpfi_get_prec(data())))
134       Вызывает mpfi_set_prec(m_data, mpfi_get_prec(o.m_data))
136   Вызывает mpfi_set(m_data, o.m_data)
138 Возвращает *this
```

<a id="sym-1702925"></a>

## boost::multiprecision::backends::detail::mpfi_float_imp::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 141 · function

```
mpfi_float_imp & boost::multiprecision::backends::detail::mpfi_float_imp::operator =(mpfi_float_imp && o)
```

Границы Ctags · строки 141–148

```
143 Если ((this->get_default_options() != variable_precision_options::preserve_target_precision) || (mpfi_get_prec(o.data()) == mpfi_get_prec(data())))
144   Вызывает mpfi_swap(m_data, o.m_data)
145 Иначе
146   Записывает в *this значение static_cast<const mpfi_float_imp&>(o)
147 Возвращает *this
```

<a id="sym-1702926"></a>

## boost::multiprecision::backends::detail::mpfi_float_imp::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 151 · function

```
mpfi_float_imp & boost::multiprecision::backends::detail::mpfi_float_imp::operator =(unsigned long long i)
```

Границы Ctags · строки 151–158

```
153 Если (m_data[0].left._mpfr_d == nullptr)
154   Вызывает mpfi_init2(m_data, multiprecision::detail::digits10_2_2(digits10 ? digits10 : (unsigned)get_default_precision()))
155 Вызывает mpfr_set_uj(left_data(), i, GMP_RNDD)
156 Вызывает mpfr_set_uj(right_data(), i, GMP_RNDU)
157 Возвращает *this
```

<a id="sym-1702927"></a>

## boost::multiprecision::backends::detail::mpfi_float_imp::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 159 · function

```
mpfi_float_imp & boost::multiprecision::backends::detail::mpfi_float_imp::operator =(long long i)
```

Границы Ctags · строки 159–166

```
161 Если (m_data[0].left._mpfr_d == nullptr)
162   Вызывает mpfi_init2(m_data, multiprecision::detail::digits10_2_2(digits10 ? digits10 : (unsigned)get_default_precision()))
163 Вызывает mpfr_set_sj(left_data(), i, GMP_RNDD)
164 Вызывает mpfr_set_sj(right_data(), i, GMP_RNDU)
165 Возвращает *this
```

<a id="sym-1702928"></a>

## boost::multiprecision::backends::detail::mpfi_float_imp::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 168 · function

```
mpfi_float_imp & boost::multiprecision::backends::detail::mpfi_float_imp::operator =(unsigned long long i)
```

Границы Ctags · строки 168–188

```
170 Если (m_data[0].left._mpfr_d == nullptr)
171   Вызывает mpfi_init2(m_data, multiprecision::detail::digits10_2_2(digits10 ? digits10 : (unsigned)get_default_precision()))
172 Объявляет — unsigned long long mask = ((((1uLL << (std::numeric_limits<unsigned long>::digits - 1)) - 1) << 1) | 1u);
173 Объявляет — unsigned shift = 0;
174 Объявляет — mpfi_t t;
175 Вызывает mpfi_init2(t, (std::max)(static_cast<mpfr_prec_t>(std::numeric_limits<unsigned long long>::digits), static_cast<mpfr_prec_t>(multiprecision::detail::digits10_2_2(digits10))))
176 Вызывает mpfi_set_ui(m_data, 0)
177 Цикл с условием — while (i)
179   Вызывает mpfi_set_ui(t, static_cast<unsigned long>(i & mask))
180   Если (shift)
181     Вызывает mpfi_mul_2exp(t, t, shift)
182   Вызывает mpfi_add(m_data, m_data, t)
183   Обновляет shift операцией += с std::numeric_limits<unsigned long>::digits
184   Обновляет i операцией >>= с std::numeric_limits<unsigned long>::digits
186 Вызывает mpfi_clear(t)
187 Возвращает *this
```

<a id="sym-1702929"></a>

## boost::multiprecision::backends::detail::mpfi_float_imp::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 189 · function

```
mpfi_float_imp & boost::multiprecision::backends::detail::mpfi_float_imp::operator =(long long i)
```

Границы Ctags · строки 189–198

```
191 Если (m_data[0].left._mpfr_d == nullptr)
192   Вызывает mpfi_init2(m_data, multiprecision::detail::digits10_2_2(digits10 ? digits10 : (unsigned)get_default_precision()))
193 Объявляет — bool neg = i < 0;
194 Записывает в *this значение boost::multiprecision::detail::unsigned_abs(i)
195 Если (neg)
196   Вызывает mpfi_neg(m_data, m_data)
197 Возвращает *this
```

<a id="sym-1702930"></a>

## boost::multiprecision::backends::detail::mpfi_float_imp::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 202 · function

```
mpfi_float_imp & boost::multiprecision::backends::detail::mpfi_float_imp::operator =(uint128_type i)
```

Границы Ctags · строки 202–222

```
204 Если (m_data[0].left._mpfr_d == nullptr)
205   Вызывает mpfi_init2(m_data, multiprecision::detail::digits10_2_2(digits10 ? digits10 : (unsigned)get_default_precision()))
206 Объявляет — constexpr uint128_type mask = ((((static_cast<uint128_type>(1u) << (std::numeric_limits<unsigned long>::digits - 1)) - 1) << 1) | 1u);
207 Объявляет — unsigned shift = 0;
208 Объявляет — mpfi_t t;
209 Вызывает mpfi_init2(t, (std::max)(static_cast<mpfr_prec_t>(128), static_cast<mpfr_prec_t>(multiprecision::detail::digits10_2_2(digits10))))
210 Вызывает mpfi_set_ui(m_data, 0)
211 Цикл с условием — while (i)
213   Вызывает mpfi_set_ui(t, static_cast<unsigned long>(i & mask))
214   Если (shift)
215     Вызывает mpfi_mul_2exp(t, t, shift)
216   Вызывает mpfi_add(m_data, m_data, t)
217   Обновляет shift операцией += с std::numeric_limits<unsigned long>::digits
218   Обновляет i операцией >>= с std::numeric_limits<unsigned long>::digits
220 Вызывает mpfi_clear(t)
221 Возвращает *this
```

<a id="sym-1702931"></a>

## boost::multiprecision::backends::detail::mpfi_float_imp::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 223 · function

```
mpfi_float_imp & boost::multiprecision::backends::detail::mpfi_float_imp::operator =(int128_type i)
```

Границы Ctags · строки 223–232

```
225 Если (m_data[0].left._mpfr_d == nullptr)
226   Вызывает mpfi_init2(m_data, multiprecision::detail::digits10_2_2(digits10 ? digits10 : (unsigned)get_default_precision()))
227 Объявляет — bool neg = i < 0;
228 Записывает в *this значение boost::multiprecision::detail::unsigned_abs(i)
229 Если (neg)
230   Вызывает mpfi_neg(m_data, m_data)
231 Возвращает *this
```

<a id="sym-1702932"></a>

## boost::multiprecision::backends::detail::mpfi_float_imp::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 234 · function

```
mpfi_float_imp & boost::multiprecision::backends::detail::mpfi_float_imp::operator =(unsigned long i)
```

Границы Ctags · строки 234–240

```
236 Если (m_data[0].left._mpfr_d == nullptr)
237   Вызывает mpfi_init2(m_data, multiprecision::detail::digits10_2_2(digits10 ? digits10 : (unsigned)get_default_precision()))
238 Вызывает mpfi_set_ui(m_data, i)
239 Возвращает *this
```

<a id="sym-1702933"></a>

## boost::multiprecision::backends::detail::mpfi_float_imp::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 241 · function

```
mpfi_float_imp & boost::multiprecision::backends::detail::mpfi_float_imp::operator =(long i)
```

Границы Ctags · строки 241–247

```
243 Если (m_data[0].left._mpfr_d == nullptr)
244   Вызывает mpfi_init2(m_data, multiprecision::detail::digits10_2_2(digits10 ? digits10 : (unsigned)get_default_precision()))
245 Вызывает mpfi_set_si(m_data, i)
246 Возвращает *this
```

<a id="sym-1702934"></a>

## boost::multiprecision::backends::detail::mpfi_float_imp::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 248 · function

```
mpfi_float_imp & boost::multiprecision::backends::detail::mpfi_float_imp::operator =(double d)
```

Границы Ctags · строки 248–254

```
250 Если (m_data[0].left._mpfr_d == nullptr)
251   Вызывает mpfi_init2(m_data, multiprecision::detail::digits10_2_2(digits10 ? digits10 : (unsigned)get_default_precision()))
252 Вызывает mpfi_set_d(m_data, d)
253 Возвращает *this
```

<a id="sym-1702935"></a>

## boost::multiprecision::backends::detail::mpfi_float_imp::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 255 · function

```
mpfi_float_imp & boost::multiprecision::backends::detail::mpfi_float_imp::operator =(long double a)
```

Границы Ctags · строки 255–262

```
257 Если (m_data[0].left._mpfr_d == nullptr)
258   Вызывает mpfi_init2(m_data, multiprecision::detail::digits10_2_2(digits10 ? digits10 : (unsigned)get_default_precision()))
259 Вызывает mpfr_set_ld(left_data(), a, GMP_RNDD)
260 Вызывает mpfr_set_ld(right_data(), a, GMP_RNDU)
261 Возвращает *this
```

<a id="sym-1702936"></a>

## boost::multiprecision::backends::detail::mpfi_float_imp::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 264 · function

```
mpfi_float_imp & boost::multiprecision::backends::detail::mpfi_float_imp::operator =(float128_type a)
```

Границы Ctags с фрагментами · строки 264–311

```
266 Объявляет — BOOST_MP_FLOAT128_USING if (m_data[0].left._mpfr_d == nullptr)
268 Вызывает mpfi_init2(m_data, multiprecision::detail::digits10_2_2(digits10 ? digits10 : (unsigned)get_default_precision()))
270 Если (a == 0)
272   Вызывает mpfi_set_si(m_data, 0)
273   Возвращает *this
276 Если (a == 1)
278   Вызывает mpfi_set_si(m_data, 1)
279   Возвращает *this
282 Вызывает BOOST_MP_ASSERT(!BOOST_MP_ISINF(a))
283 Вызывает BOOST_MP_ASSERT(!BOOST_MP_ISNAN(a))
285 Объявляет — int e;
286 Объявляет — float128_type f, term;
287 Вызывает mpfi_set_ui(m_data, 0u)
289 Записывает в f значение frexp(a, &e)
291 Объявляет — constexpr const int shift = std::numeric_limits<int>::digits - 1;
293 Цикл с условием — while (f)
296   Записывает в f значение ldexp(f, shift)
297   Записывает в term значение floor(f)
298   Обновляет e операцией -= с shift
299   Вызывает mpfi_mul_2exp(m_data, m_data, shift)
300   Если (term > 0)
301     Вызывает mpfi_add_ui(m_data, m_data, static_cast<unsigned>(term))
302   Иначе
303     Вызывает mpfi_sub_ui(m_data, m_data, static_cast<unsigned>(-term))
304   Обновляет f операцией -= с term
306 Если (e > 0)
307   Вызывает mpfi_mul_2exp(m_data, m_data, e)
308 Иначе
308   Если (e < 0)
309     Вызывает mpfi_div_2exp(m_data, m_data, -e)
310 Возвращает *this
```

<a id="sym-1702937"></a>

## boost::multiprecision::backends::detail::mpfi_float_imp::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 313 · function

```
mpfi_float_imp & boost::multiprecision::backends::detail::mpfi_float_imp::operator =(const char * s)
```

Границы Ctags · строки 313–363

```
315 Объявляет — using default_ops::eval_fpclassify;
317 Если (m_data[0].left._mpfr_d == nullptr)
318   Вызывает mpfi_init2(m_data, multiprecision::detail::digits10_2_2(digits10 ? digits10 : (unsigned)get_default_precision()))
320 Если (s && (*s == '{'))
322   Объявляет — mpfr_float_backend<digits10> a, b;
323   Объявляет — std::string part;
324   Объявляет — const char* p = ++s;
325   Цикл с условием — while (*p && (*p != ',') && (*p != '}'))
326     Операция — ++p
327   Вызывает part.assign(s, p)
328   Записывает в a значение part.c_str()
329   Записывает в s значение p
330   Если (*p && (*p != '}'))
332     Операция — ++p
333     Цикл с условием — while (*p && (*p != ',') && (*p != '}'))
334       Операция — ++p
335     Вызывает part.assign(s + 1, p)
337   Иначе
338     Вызывает part.erase()
339   Записывает в b значение part.c_str()
341   Если (eval_fpclassify(a) == static_cast<int>(FP_NAN))
343     Вызывает mpfi_set_fr(this->data(), a.data())
345   Иначе
345     Если (eval_fpclassify(b) == static_cast<int>(FP_NAN))
347       Вызывает mpfi_set_fr(this->data(), b.data())
349     Иначе
351       Если (a.compare(b) > 0)
353         Вызывает BOOST_MP_THROW_EXCEPTION(std::runtime_error("Attempt to create interval with invalid range (start is greater than end)."))
355       Вызывает mpfi_interv_fr(m_data, a.data(), b.data())
358 Иначе
358   Если (mpfi_set_str(m_data, s, 10) != 0)
360     Вызывает BOOST_MP_THROW_EXCEPTION(std::runtime_error(std::string("Unable to parse string \"") + s + std::string("\"as a valid floating point number.")))
362 Возвращает *this
```

<a id="sym-1702938"></a>

## boost::multiprecision::backends::detail::mpfi_float_imp::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 364 · function

```
void boost::multiprecision::backends::detail::mpfi_float_imp::swap(mpfi_float_imp & o)
```

Передаёт управление mpfi_swap с аргументами m_data, o.m_data. Сам вызов записан как отдельная инструкция.

AST · строки 364–367

```
366 Вызывает mpfi_swap(m_data, o.m_data)
```

<a id="sym-1702939"></a>

## boost::multiprecision::backends::detail::mpfi_float_imp::str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 368 · function

```
std::string boost::multiprecision::backends::detail::mpfi_float_imp::str(std::streamsize digits,std::ios_base::fmtflags f) const
```

AST · строки 368–381

```
370 Вызывает BOOST_MP_ASSERT(m_data[0].left._mpfr_d)
372 Объявляет — mpfr_float_backend<digits10> a, b;
374 Вызывает mpfi_get_left(a.data(), m_data)
375 Вызывает mpfi_get_right(b.data(), m_data)
377 Если (a.compare(b) == 0)
378   Возвращает a.str(digits, f)
380 Возвращает "{" + a.str(digits, f) + "," + b.str(digits, f) + "}"
```

<a id="sym-1702940"></a>

## boost::multiprecision::backends::detail::mpfi_float_imp::~mpfi_float_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 382 · function

```
boost::multiprecision::backends::detail::mpfi_float_imp::~mpfi_float_imp()
```

AST · строки 382–386

```
384 Если (m_data[0].left._mpfr_d)
385   Вызывает mpfi_clear(m_data)
```

<a id="sym-1702941"></a>

## boost::multiprecision::backends::detail::mpfi_float_imp::negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 387 · function

```
void boost::multiprecision::backends::detail::mpfi_float_imp::negate()
```

AST · строки 387–391

```
389 Вызывает BOOST_MP_ASSERT(m_data[0].left._mpfr_d)
390 Вызывает mpfi_neg(m_data, m_data)
```

<a id="sym-1702942"></a>

## boost::multiprecision::backends::detail::mpfi_float_imp::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 392 · function

```
int boost::multiprecision::backends::detail::mpfi_float_imp::compare(const mpfi_float_imp & o) const
```

AST · строки 392–403

```
394 Вызывает BOOST_MP_ASSERT(m_data[0].left._mpfr_d && o.m_data[0].left._mpfr_d)
395 Если (mpfr_cmp(right_data(), o.left_data()) < 0)
396   Возвращает -1
397 Если (mpfr_cmp(left_data(), o.right_data()) > 0)
398   Возвращает 1
399 Если ((mpfr_cmp(left_data(), o.left_data()) == 0) && (mpfr_cmp(right_data(), o.right_data()) == 0))
400   Возвращает 0
401 Вызывает BOOST_MP_THROW_EXCEPTION(interval_error("Ambiguous comparison between two values."))
402 Возвращает 0
```

<a id="sym-1702943"></a>

## boost::multiprecision::backends::detail::mpfi_float_imp::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 405 · function

```
int boost::multiprecision::backends::detail::mpfi_float_imp::compare(V v) const
```

AST · строки 405–410

```
407 Объявляет — mpfi_float_imp d;
408 Записывает в d значение v
409 Возвращает compare(d)
```

<a id="sym-1702944"></a>

## boost::multiprecision::backends::detail::mpfi_float_imp::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 411 · function

```
mpfi_t & boost::multiprecision::backends::detail::mpfi_float_imp::data()
```

Границы Ctags · строки 411–415

```
413 Вызывает BOOST_MP_ASSERT(m_data[0].left._mpfr_d)
414 Возвращает m_data
```

<a id="sym-1702945"></a>

## boost::multiprecision::backends::detail::mpfi_float_imp::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 416 · function

```
const mpfi_t & boost::multiprecision::backends::detail::mpfi_float_imp::data() const
```

Границы Ctags · строки 416–420

```
418 Вызывает BOOST_MP_ASSERT(m_data[0].left._mpfr_d)
419 Возвращает m_data
```

<a id="sym-1702946"></a>

## boost::multiprecision::backends::detail::mpfi_float_imp::left_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 421 · function

```
mpfr_ptr boost::multiprecision::backends::detail::mpfi_float_imp::left_data()
```

AST · строки 421–425

```
423 Вызывает BOOST_MP_ASSERT(m_data[0].left._mpfr_d)
424 Возвращает &(m_data[0].left)
```

<a id="sym-1702947"></a>

## boost::multiprecision::backends::detail::mpfi_float_imp::left_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 426 · function

```
mpfr_srcptr boost::multiprecision::backends::detail::mpfi_float_imp::left_data() const
```

AST · строки 426–430

```
428 Вызывает BOOST_MP_ASSERT(m_data[0].left._mpfr_d)
429 Возвращает &(m_data[0].left)
```

<a id="sym-1702948"></a>

## boost::multiprecision::backends::detail::mpfi_float_imp::right_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 431 · function

```
mpfr_ptr boost::multiprecision::backends::detail::mpfi_float_imp::right_data()
```

AST · строки 431–435

```
433 Вызывает BOOST_MP_ASSERT(m_data[0].left._mpfr_d)
434 Возвращает &(m_data[0].right)
```

<a id="sym-1702949"></a>

## boost::multiprecision::backends::detail::mpfi_float_imp::right_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 436 · function

```
mpfr_srcptr boost::multiprecision::backends::detail::mpfi_float_imp::right_data() const
```

AST · строки 436–440

```
438 Вызывает BOOST_MP_ASSERT(m_data[0].left._mpfr_d)
439 Возвращает &(m_data[0].right)
```

<a id="sym-1702950"></a>

## boost::multiprecision::backends::detail::mpfi_float_imp::get_global_default_precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 444 · function

```
boost::multiprecision::detail::precision_type & boost::multiprecision::backends::detail::mpfi_float_imp::get_global_default_precision()
```

Границы Ctags · строки 444–448

```
446 Объявляет — static boost::multiprecision::detail::precision_type val(BOOST_MULTIPRECISION_MPFI_DEFAULT_PRECISION);
447 Возвращает val
```

<a id="sym-1702951"></a>

## boost::multiprecision::backends::detail::mpfi_float_imp::get_default_precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 449 · function

```
unsigned & boost::multiprecision::backends::detail::mpfi_float_imp::get_default_precision()
```

Границы Ctags · строки 449–453

```
451 Объявляет — static BOOST_MP_THREAD_LOCAL unsigned val(get_global_default_precision());
452 Возвращает val
```

<a id="sym-1702952"></a>

## boost::multiprecision::backends::detail::mpfi_float_imp::get_global_default_options

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 455 · function

```
std::atomic<variable_precision_options> & boost::multiprecision::backends::detail::mpfi_float_imp::get_global_default_options()
```

Границы Ctags · строки 455–466

```
460 Ветка препроцессора — #ifndef BOOST_MT_NO_ATOMIC_INT
461   Объявляет — static std::atomic<variable_precision_options> val{variable_precision_options::preserve_related_precision};
462   Ветка препроцессора — #else
463     Объявляет — static variable_precision_optionss val{variable_precision_options::preserve_related_precision};
465 Возвращает val
```

<a id="sym-1702953"></a>

## boost::multiprecision::backends::detail::mpfi_float_imp::get_default_options

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 467 · function

```
variable_precision_options & boost::multiprecision::backends::detail::mpfi_float_imp::get_default_options()
```

Границы Ctags с фрагментами · строки 467–471

```
469 Объявляет — static BOOST_MP_THREAD_LOCAL variable_precision_options val(get_global_default_options());
470 Возвращает val
```

<a id="sym-1702954"></a>

## boost::multiprecision::backends::detail::mpfi_float_imp::preserve_source_precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 472 · function

```
bool boost::multiprecision::backends::detail::mpfi_float_imp::preserve_source_precision()
```

AST · строки 472–475

```
474 Возвращает get_default_options() >= variable_precision_options::preserve_source_precision
```

<a id="sym-1702955"></a>

## boost::multiprecision::backends::detail::mpfi_float_imp::preserve_component_precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 476 · function

```
bool boost::multiprecision::backends::detail::mpfi_float_imp::preserve_component_precision()
```

AST · строки 476–479

```
478 Возвращает get_default_options() >= variable_precision_options::preserve_component_precision
```

<a id="sym-1702956"></a>

## boost::multiprecision::backends::detail::mpfi_float_imp::preserve_related_precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 480 · function

```
bool boost::multiprecision::backends::detail::mpfi_float_imp::preserve_related_precision()
```

AST · строки 480–483

```
482 Возвращает get_default_options() >= variable_precision_options::preserve_related_precision
```

<a id="sym-1702957"></a>

## boost::multiprecision::backends::detail::mpfi_float_imp::preserve_all_precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 484 · function

```
bool boost::multiprecision::backends::detail::mpfi_float_imp::preserve_all_precision()
```

AST · строки 484–487

```
486 Возвращает get_default_options() >= variable_precision_options::preserve_all_precision
```

<a id="sym-1702958"></a>

## boost::multiprecision::backends::mpfi_float_backend::mpfi_float_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 495 · function

```
boost::multiprecision::backends::mpfi_float_backend::mpfi_float_backend()
```

AST · строки 495–495

```
495 Инициализирует — : detail::mpfi_float_imp<digits10>()
495 Пустое тело функции.
```

<a id="sym-1702959"></a>

## boost::multiprecision::backends::mpfi_float_backend::mpfi_float_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 496 · function

```
boost::multiprecision::backends::mpfi_float_backend::mpfi_float_backend(const mpfi_float_backend & o)
```

AST · строки 496–496

```
496 Инициализирует — : detail::mpfi_float_imp<digits10>(o)
496 Пустое тело функции.
```

<a id="sym-1702960"></a>

## boost::multiprecision::backends::mpfi_float_backend::mpfi_float_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 498 · function

```
boost::multiprecision::backends::mpfi_float_backend::mpfi_float_backend(mpfi_float_backend && o)
```

AST · строки 498–499

```
498 Инициализирует — : detail::mpfi_float_imp<digits10>(static_cast<detail::mpfi_float_imp<digits10>&&>(o))
499 Пустое тело функции.
```

<a id="sym-1702961"></a>

## boost::multiprecision::backends::mpfi_float_backend::mpfi_float_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 501 · function

```
boost::multiprecision::backends::mpfi_float_backend::mpfi_float_backend(const mpfi_float_backend<D> & val,typename std::enable_if<D<=digits10>::type * =nullptr)
```

AST · строки 501–505

```
502 Инициализирует — : detail::mpfi_float_imp<digits10>()
504 Вызывает mpfi_set(this->m_data, val.data())
```

<a id="sym-1702962"></a>

## boost::multiprecision::backends::mpfi_float_backend::mpfi_float_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 507 · function

```
boost::multiprecision::backends::mpfi_float_backend::mpfi_float_backend(const mpfr_float_backend<D,AllocationType> & val,typename std::enable_if<D<=digits10>::type * =nullptr)
```

AST · строки 507–508

```
508 Инициализирует — : detail::mpfi_float_imp<digits10>(val)
508 Пустое тело функции.
```

<a id="sym-1702963"></a>

## boost::multiprecision::backends::mpfi_float_backend::mpfi_float_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 511 · function

```
boost::multiprecision::backends::mpfi_float_backend::mpfi_float_backend(const mpfi_float_backend<D> & val,typename std::enable_if<!(D<=digits10)>::type * =nullptr)
```

AST · строки 511–515

```
512 Инициализирует — : detail::mpfi_float_imp<digits10>()
514 Вызывает mpfi_set(this->m_data, val.data())
```

<a id="sym-1702964"></a>

## boost::multiprecision::backends::mpfi_float_backend::mpfi_float_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 516 · function

```
boost::multiprecision::backends::mpfi_float_backend::mpfi_float_backend(const mpfi_t val)
```

AST · строки 516–520

```
517 Инициализирует — : detail::mpfi_float_imp<digits10>()
519 Вызывает mpfi_set(this->m_data, val)
```

<a id="sym-1702965"></a>

## boost::multiprecision::backends::mpfi_float_backend::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 521 · function

```
mpfi_float_backend & boost::multiprecision::backends::mpfi_float_backend::operator =(const mpfi_float_backend & o)
```

Границы Ctags · строки 521–525

```
523 Записывает в *static_cast<detail::mpfi_float_imp<digits10>*>(this) значение static_cast<detail::mpfi_float_imp<digits10> const&>(o)
524 Возвращает *this
```

<a id="sym-1702966"></a>

## boost::multiprecision::backends::mpfi_float_backend::mpfi_float_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 527 · function

```
boost::multiprecision::backends::mpfi_float_backend::mpfi_float_backend(const mpfr_float_backend<D> & val,typename std::enable_if<D<=digits10>::type * =nullptr)
```

AST · строки 527–531

```
528 Инициализирует — : detail::mpfi_float_imp<digits10>()
530 Вызывает mpfi_set_fr(this->m_data, val.data())
```

<a id="sym-1702967"></a>

## boost::multiprecision::backends::mpfi_float_backend::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 533 · function

```
mpfi_float_backend & boost::multiprecision::backends::mpfi_float_backend::operator =(const mpfr_float_backend<D> & val)
```

Границы Ctags · строки 533–537

```
535 Вызывает mpfi_set_fr(this->m_data, val.data())
536 Возвращает *this
```

<a id="sym-1702968"></a>

## boost::multiprecision::backends::mpfi_float_backend::mpfi_float_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 539 · function

```
boost::multiprecision::backends::mpfi_float_backend::mpfi_float_backend(const mpfr_float_backend<D> & val,typename std::enable_if<!(D<=digits10)>::type * =nullptr)
```

AST · строки 539–543

```
540 Инициализирует — : detail::mpfi_float_imp<digits10>()
542 Вызывает mpfi_set_fr(this->m_data, val.data())
```

<a id="sym-1702969"></a>

## boost::multiprecision::backends::mpfi_float_backend::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 545 · function

```
mpfi_float_backend & boost::multiprecision::backends::mpfi_float_backend::operator =(mpfi_float_backend && o)
```

Границы Ctags · строки 545–549

```
547 Записывает в *static_cast<detail::mpfi_float_imp<digits10>*>(this) значение static_cast<detail::mpfi_float_imp<digits10>&&>(o)
548 Возвращает *this
```

<a id="sym-1702970"></a>

## boost::multiprecision::backends::mpfi_float_backend::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 551 · function

```
std::enable_if<std::is_assignable<detail::mpfi_float_imp<digits10>,V>::value,mpfi_float_backend &>::type boost::multiprecision::backends::mpfi_float_backend::operator =(const V & v)
```

AST · строки 551–555

```
553 Записывает в *static_cast<detail::mpfi_float_imp<digits10>*>(this) значение v
554 Возвращает *this
```

<a id="sym-1702971"></a>

## boost::multiprecision::backends::mpfi_float_backend::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 556 · function

```
mpfi_float_backend & boost::multiprecision::backends::mpfi_float_backend::operator =(const mpfi_t val)
```

Границы Ctags · строки 556–560

```
558 Вызывает mpfi_set(this->m_data, val)
559 Возвращает *this
```

<a id="sym-1702972"></a>

## boost::multiprecision::backends::mpfi_float_backend::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 563 · function

```
mpfi_float_backend & boost::multiprecision::backends::mpfi_float_backend::operator =(const mpfi_float_backend<D> & val)
```

Границы Ctags · строки 563–567

```
565 Вызывает mpfi_set(this->m_data, val.data())
566 Возвращает *this
```

<a id="sym-1702973"></a>

## boost::multiprecision::backends::assign_components

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 571 · prototype

```
void boost::multiprecision::backends::assign_components(mpfi_float_backend<D1> & result,const mpfr_float_backend<D2,AllocationType> & a,const mpfr_float_backend<D2,AllocationType> & b)
```

[Разбор связанной реализации](symbols-1704.md#sym-1703047)

<a id="sym-1702974"></a>

## boost::multiprecision::backends::assign_components

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 575 · prototype

```
boost::multiprecision::backends::assign_components(mpfi_float_backend<Digits10> & result,const V & a,const V & b)
```

[Разбор связанной реализации](symbols-1704.md#sym-1703048)

<a id="sym-1702975"></a>

## boost::multiprecision::backends::mpfi_float_backend::mpfi_float_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 580 · function

```
boost::multiprecision::backends::mpfi_float_backend::mpfi_float_backend()
```

AST · строки 580–580

```
580 Инициализирует — : detail::mpfi_float_imp<0>()
580 Пустое тело функции.
```

<a id="sym-1702976"></a>

## boost::multiprecision::backends::mpfi_float_backend::mpfi_float_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 581 · function

```
boost::multiprecision::backends::mpfi_float_backend::mpfi_float_backend(const mpfi_t val)
```

AST · строки 581–585

```
582 Инициализирует — : detail::mpfi_float_imp<0>(mpfi_get_prec(val))
584 Вызывает mpfi_set(this->m_data, val)
```

<a id="sym-1702977"></a>

## boost::multiprecision::backends::mpfi_float_backend::mpfi_float_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 586 · function

```
boost::multiprecision::backends::mpfi_float_backend::mpfi_float_backend(const mpfi_float_backend & o)
```

AST · строки 586–586

```
586 Инициализирует — : detail::mpfi_float_imp<0>(o)
586 Пустое тело функции.
```

<a id="sym-1702978"></a>

## boost::multiprecision::backends::mpfi_float_backend::mpfi_float_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 589 · function

```
boost::multiprecision::backends::mpfi_float_backend::mpfi_float_backend(const mpfr_float_backend<D,AllocationType> & val)
```

AST · строки 589–590

```
590 Инициализирует — : detail::mpfi_float_imp<0>(val)
590 Пустое тело функции.
```

<a id="sym-1702979"></a>

## boost::multiprecision::backends::mpfi_float_backend::mpfi_float_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 593 · function

```
boost::multiprecision::backends::mpfi_float_backend::mpfi_float_backend(mpfi_float_backend && o)
```

AST · строки 593–594

```
593 Инициализирует — : detail::mpfi_float_imp<0>(static_cast<detail::mpfi_float_imp<0>&&>(o))
594 Пустое тело функции.
```

<a id="sym-1702980"></a>

## boost::multiprecision::backends::mpfi_float_backend::mpfi_float_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 595 · function

```
boost::multiprecision::backends::mpfi_float_backend::mpfi_float_backend(const mpfi_float_backend & o,unsigned digits10)
```

AST · строки 595–599

```
596 Инициализирует — : detail::mpfi_float_imp<0>(multiprecision::detail::digits10_2_2(digits10))
598 Вызывает mpfi_set(this->m_data, o.data())
```

<a id="sym-1702981"></a>

## boost::multiprecision::backends::mpfi_float_backend::mpfi_float_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 601 · function

```
boost::multiprecision::backends::mpfi_float_backend::mpfi_float_backend(const V & a,const V & b,unsigned digits10)
```

AST · строки 601–606

```
602 Инициализирует — : detail::mpfi_float_imp<0>(multiprecision::detail::digits10_2_2(digits10))
604 Объявляет — boost::multiprecision::detail::scoped_target_precision<mpfi_float_backend<0> > opts;
605 Вызывает assign_components(*this, a, b)
```

<a id="sym-1702982"></a>

## boost::multiprecision::backends::mpfi_float_backend::mpfi_float_backend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 609 · function

```
boost::multiprecision::backends::mpfi_float_backend::mpfi_float_backend(const mpfi_float_backend<D> & val)
```

AST · строки 609–613

```
610 Инициализирует — : detail::mpfi_float_imp<0>(mpfi_get_prec(val.data()))
612 Вызывает mpfi_set(this->m_data, val.data())
```

<a id="sym-1702983"></a>

## boost::multiprecision::backends::mpfi_float_backend::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 614 · prototype

```
mpfi_float_backend & boost::multiprecision::backends::mpfi_float_backend::operator =(const mpfi_float_backend & o)
```

[Разбор связанной реализации](symbols-1703.md#sym-1702965)

<a id="sym-1702984"></a>

## boost::multiprecision::backends::mpfi_float_backend::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 616 · prototype

```
mpfi_float_backend & boost::multiprecision::backends::mpfi_float_backend::operator =(mpfi_float_backend && o)
```

[Разбор связанной реализации](symbols-1703.md#sym-1702969)

Комментарий исходника

```
rvalue assign
```

<a id="sym-1702985"></a>

## boost::multiprecision::backends::mpfi_float_backend::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 619 · function

```
mpfi_float_backend & boost::multiprecision::backends::mpfi_float_backend::operator =(const V & v)
```

Границы Ctags с фрагментами · строки 619–642

```
621 Объявляет — constexpr unsigned d10 = std::is_floating_point<V>::value ? std::numeric_limits<V>::digits10 : std::numeric_limits<V>::digits10 ? 1 + std::numeric_limits<V>::digits10 : 1 + boost::multiprecision::detail::digits2_2_10(std::numeric_limits<V>::digits);
626 Если (thread_default_variable_precision_options() >= variable_precision_options::preserve_all_precision)
628   Вложенное определение — BOOST_IF_CONSTEXPR(std::is_floating_point<V>::value)
633   Операция — else { if (precision() < d10) this->precision(d10)
```

<a id="sym-1702986"></a>

## boost::multiprecision::backends::mpfi_float_backend::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 643 · function

```
mpfi_float_backend & boost::multiprecision::backends::mpfi_float_backend::operator =(const mpfi_t val)
```

Границы Ctags · строки 643–648

```
645 Вызывает mpfi_set_prec(this->m_data, mpfi_get_prec(val))
646 Вызывает mpfi_set(this->m_data, val)
647 Возвращает *this
```

<a id="sym-1702987"></a>

## boost::multiprecision::backends::mpfi_float_backend::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 650 · function

```
mpfi_float_backend & boost::multiprecision::backends::mpfi_float_backend::operator =(const mpfi_float_backend<D> & val)
```

Границы Ctags · строки 650–655

```
652 Вызывает mpfi_set_prec(this->m_data, mpfi_get_prec(val.data()))
653 Вызывает mpfi_set(this->m_data, val.data())
654 Возвращает *this
```

<a id="sym-1702988"></a>

## boost::multiprecision::backends::mpfi_float_backend::thread_default_precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 656 · function

```
unsigned boost::multiprecision::backends::mpfi_float_backend::thread_default_precision()
```

Возвращает результат get_default_precision без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 656–659

```
658 Возвращает get_default_precision()
```

<a id="sym-1702989"></a>

## boost::multiprecision::backends::mpfi_float_backend::thread_default_precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 660 · function

```
void boost::multiprecision::backends::mpfi_float_backend::thread_default_precision(unsigned v)
```

AST · строки 660–663

```
662 Записывает в get_default_precision() значение v
```

<a id="sym-1702990"></a>

## boost::multiprecision::backends::mpfi_float_backend::default_precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 664 · function

```
unsigned boost::multiprecision::backends::mpfi_float_backend::default_precision()
```

Возвращает результат get_global_default_precision без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 664–667

```
666 Возвращает get_global_default_precision()
```

<a id="sym-1702991"></a>

## boost::multiprecision::backends::mpfi_float_backend::default_precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 668 · function

```
void boost::multiprecision::backends::mpfi_float_backend::default_precision(unsigned v)
```

AST · строки 668–671

```
670 Записывает в get_global_default_precision() значение v
```

<a id="sym-1702992"></a>

## boost::multiprecision::backends::mpfi_float_backend::precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 672 · function

```
unsigned boost::multiprecision::backends::mpfi_float_backend::precision() const
```

AST · строки 672–675

```
674 Возвращает multiprecision::detail::digits2_2_10(mpfi_get_prec(this->m_data))
```

<a id="sym-1702993"></a>

## boost::multiprecision::backends::mpfi_float_backend::precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 676 · function

```
void boost::multiprecision::backends::mpfi_float_backend::precision(unsigned digits10)
```

AST · строки 676–680

```
678 Объявляет — mpfi_float_backend t(*this, digits10);
679 Вызывает this->swap(t)
```

<a id="sym-1702994"></a>

## boost::multiprecision::backends::mpfi_float_backend::default_variable_precision_options

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 684 · function

```
variable_precision_options boost::multiprecision::backends::mpfi_float_backend::default_variable_precision_options()
```

Возвращает результат get_global_default_options без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 684–687

```
686 Возвращает get_global_default_options()
```

<a id="sym-1702995"></a>

## boost::multiprecision::backends::mpfi_float_backend::thread_default_variable_precision_options

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 688 · function

```
variable_precision_options boost::multiprecision::backends::mpfi_float_backend::thread_default_variable_precision_options()
```

Возвращает результат get_default_options без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 688–691

```
690 Возвращает get_default_options()
```

<a id="sym-1702996"></a>

## boost::multiprecision::backends::mpfi_float_backend::default_variable_precision_options

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 692 · function

```
void boost::multiprecision::backends::mpfi_float_backend::default_variable_precision_options(variable_precision_options opts)
```

AST · строки 692–695

```
694 Записывает в get_global_default_options() значение opts
```

<a id="sym-1702997"></a>

## boost::multiprecision::backends::mpfi_float_backend::thread_default_variable_precision_options

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 696 · function

```
void boost::multiprecision::backends::mpfi_float_backend::thread_default_variable_precision_options(variable_precision_options opts)
```

AST · строки 696–699

```
698 Записывает в get_default_options() значение opts
```

<a id="sym-1702998"></a>

## boost::multiprecision::backends::eval_eq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 703 · function

```
std::enable_if<boost::multiprecision::detail::is_arithmetic<T>::value,bool>::type boost::multiprecision::backends::eval_eq(const mpfi_float_backend<digits10> & a,const T & b)
```

AST · строки 703–706

```
705 Возвращает a.compare(b) == 0
```

<a id="sym-1702999"></a>

## boost::multiprecision::backends::eval_lt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 708 · function

```
std::enable_if<boost::multiprecision::detail::is_arithmetic<T>::value,bool>::type boost::multiprecision::backends::eval_lt(const mpfi_float_backend<digits10> & a,const T & b)
```

AST · строки 708–711

```
710 Возвращает a.compare(b) < 0
```

<a id="sym-1703000"></a>

## boost::multiprecision::backends::eval_gt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/multiprecision/mpfi.hpp, строка 713 · function

```
std::enable_if<boost::multiprecision::detail::is_arithmetic<T>::value,bool>::type boost::multiprecision::backends::eval_gt(const mpfi_float_backend<digits10> & a,const T & b)
```

AST · строки 713–716

```
715 Возвращает a.compare(b) > 0
```

