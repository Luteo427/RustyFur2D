# Записи 2031001–2032000

[По модулям](README.md) · [Предыдущий том](symbols-2031.md) · [Следующий том](symbols-2033.md)

<a id="sym-2031001"></a>

## absl::uniform_int_distribution::param_type::range

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/uniform_int_distribution.h, строка 95 · function

```
unsigned_type absl::uniform_int_distribution::param_type::range() const
```

AST · строки 95–95

```
95 Возвращает range_
```

<a id="sym-2031002"></a>

## absl::uniform_int_distribution::uniform_int_distribution

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/uniform_int_distribution.h, строка 105 · function

```
absl::uniform_int_distribution::uniform_int_distribution()
```

AST · строки 105–105

```
105 Инициализирует — : uniform_int_distribution(0)
105 Пустое тело функции.
```

<a id="sym-2031003"></a>

## absl::uniform_int_distribution::uniform_int_distribution

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/uniform_int_distribution.h, строка 107 · function

```
absl::uniform_int_distribution::uniform_int_distribution(result_type lo,result_type hi=(std::numeric_limits<result_type>::max)())
```

AST · строки 107–110

```
110 Инициализирует — : param_(lo, hi)
110 Пустое тело функции.
```

<a id="sym-2031004"></a>

## absl::uniform_int_distribution::uniform_int_distribution

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/uniform_int_distribution.h, строка 112 · function

```
absl::uniform_int_distribution::uniform_int_distribution(const param_type & param)
```

AST · строки 112–112

```
112 Инициализирует — : param_(param)
112 Пустое тело функции.
```

<a id="sym-2031005"></a>

## absl::uniform_int_distribution::reset

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/uniform_int_distribution.h, строка 118 · function

```
void absl::uniform_int_distribution::reset()
```

AST · строки 118–118

```
118 Пустое тело функции.
```

<a id="sym-2031006"></a>

## absl::uniform_int_distribution::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/uniform_int_distribution.h, строка 121 · function

```
result_type absl::uniform_int_distribution::operator ()(URBG & gen)
```

AST · строки 121–123

```
122 Возвращает (*this)(gen, param())
```

<a id="sym-2031007"></a>

## absl::uniform_int_distribution::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/uniform_int_distribution.h, строка 126 · function

```
result_type absl::uniform_int_distribution::operator ()(URBG & gen,const param_type & param)
```

AST · строки 126–129

```
128 Возвращает static_cast<result_type>(param.a() + Generate(gen, param.range()))
```

<a id="sym-2031008"></a>

## absl::uniform_int_distribution::a

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/uniform_int_distribution.h, строка 131 · function

```
result_type absl::uniform_int_distribution::a() const
```

Возвращает результат param_.a без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–131

```
131 Возвращает param_.a()
```

<a id="sym-2031009"></a>

## absl::uniform_int_distribution::b

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/uniform_int_distribution.h, строка 132 · function

```
result_type absl::uniform_int_distribution::b() const
```

Возвращает результат param_.b без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–132

```
132 Возвращает param_.b()
```

<a id="sym-2031010"></a>

## absl::uniform_int_distribution::param

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/uniform_int_distribution.h, строка 134 · function

```
param_type absl::uniform_int_distribution::param() const
```

AST · строки 134–134

```
134 Возвращает param_
```

<a id="sym-2031011"></a>

## absl::uniform_int_distribution::param

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/uniform_int_distribution.h, строка 135 · function

```
void absl::uniform_int_distribution::param(const param_type & params)
```

Выполняет присваивание param_ из params. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 135–135

```
135 Записывает в param_ значение params
```

<a id="sym-2031012"></a>

## absl::uniform_int_distribution::result_type

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/uniform_int_distribution.h, строка 137 · function

```
absl::uniform_int_distribution::result_type(min)
```

Возвращает результат a без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–137

```
137 Возвращает a()
```

<a id="sym-2031013"></a>

## absl::uniform_int_distribution::result_type

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/uniform_int_distribution.h, строка 138 · function

```
absl::uniform_int_distribution::result_type(max)
```

Возвращает результат b без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–138

```
138 Возвращает b()
```

<a id="sym-2031014"></a>

## absl::operator ==

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/uniform_int_distribution.h, строка 140 · function

```
bool absl::operator ==(const uniform_int_distribution & a,const uniform_int_distribution & b)
```

Результат определяет оператор == для левого операнда a.param_ и правого операнда b.param_.

AST · строки 140–143

```
142 Возвращает a.param_ == b.param_
```

<a id="sym-2031015"></a>

## absl::operator !=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/uniform_int_distribution.h, строка 144 · function

```
bool absl::operator !=(const uniform_int_distribution & a,const uniform_int_distribution & b)
```

AST · строки 144–147

```
146 Возвращает !(a == b)
```

<a id="sym-2031016"></a>

## absl::uniform_int_distribution::Generate

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/uniform_int_distribution.h, строка 152 · prototype

```
unsigned_type absl::uniform_int_distribution::Generate(URBG & g,unsigned_type R)
```

Комментарий исходника

```
Generates a value in the *closed* interval [0, R]
```

<a id="sym-2031017"></a>

## absl::operator <<

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/uniform_int_distribution.h, строка 161 · function

```
std::basic_ostream<CharT,Traits> & absl::operator <<(std::basic_ostream<CharT,Traits> & os,const uniform_int_distribution<IntType> & x)
```

Границы Ctags · строки 161–170

```
164 Операция — using stream_type = typename random_internal::stream_format_type<IntType>::type;
166 Объявляет — auto saver = random_internal::make_ostream_state_saver(os);
167 Операция — os << static_cast<stream_type>(x.a()) << os.fill() << static_cast<stream_type>(x.b())
169 Возвращает os
```

<a id="sym-2031018"></a>

## absl::operator >>

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/uniform_int_distribution.h, строка 173 · function

```
std::basic_istream<CharT,Traits> & absl::operator >>(std::basic_istream<CharT,Traits> & is,uniform_int_distribution<IntType> & x)
```

Границы Ctags · строки 173–191

```
176 Операция — using param_type = typename uniform_int_distribution<IntType>::param_type;
177 Операция — using result_type = typename uniform_int_distribution<IntType>::result_type;
178 Операция — using stream_type = typename random_internal::stream_format_type<IntType>::type;
181 Объявляет — stream_type a;
182 Объявляет — stream_type b;
184 Объявляет — auto saver = random_internal::make_istream_state_saver(is);
185 Операция — is >> a >> b
186 Если (!is.fail())
187   Вызывает x.param( param_type(static_cast<result_type>(a), static_cast<result_type>(b)))
190 Возвращает is
```

<a id="sym-2031019"></a>

## absl::uniform_int_distribution::Generate

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/uniform_int_distribution.h, строка 196 · function

```
random_internal::make_unsigned_bits<IntType>::type absl::uniform_int_distribution::Generate(URBG & g,typename random_internal::make_unsigned_bits<IntType>::type R)
```

AST · строки 196–270

```
199 Объявляет — random_internal::FastUniformBits<unsigned_type> fast_bits;
200 Объявляет — unsigned_type bits = fast_bits(g);
201 Объявляет — const unsigned_type Lim = R + 1;
202 Если ((R & Lim) == 0)
204   Возвращает bits & R
247 Операция — using helper = random_internal::wide_multiply<unsigned_type>;
248 Объявляет — auto product = helper::multiply(bits, Lim);
255 Если (ABSL_PREDICT_FALSE(helper::lo(product) < Lim))
261   Объявляет — const unsigned_type threshold = ((std::numeric_limits<unsigned_type>::max)() - Lim + 1) % Lim;
263   Цикл с условием — while (helper::lo(product) < threshold)
264     Записывает в bits значение fast_bits(g)
265     Записывает в product значение helper::multiply(bits, Lim)
269 Возвращает helper::hi(product)
```

<a id="sym-2031020"></a>

## absl::uniform_real_distribution::param_type::param_type

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/uniform_real_distribution.h, строка 72 · function

```
absl::uniform_real_distribution::param_type::param_type(result_type lo=0,result_type hi=1)
```

AST · строки 72–82

```
73 Инициализирует — : lo_(lo), hi_(hi), range_(hi - lo)
75 Вызывает assert(lo <= hi)
81 Вызывает assert(range_ <= (std::numeric_limits<result_type>::max)())
```

<a id="sym-2031021"></a>

## absl::uniform_real_distribution::param_type::a

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/uniform_real_distribution.h, строка 84 · function

```
result_type absl::uniform_real_distribution::param_type::a() const
```

AST · строки 84–84

```
84 Возвращает lo_
```

<a id="sym-2031022"></a>

## absl::uniform_real_distribution::param_type::b

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/uniform_real_distribution.h, строка 85 · function

```
result_type absl::uniform_real_distribution::param_type::b() const
```

AST · строки 85–85

```
85 Возвращает hi_
```

<a id="sym-2031023"></a>

## absl::uniform_real_distribution::operator ==

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/uniform_real_distribution.h, строка 87 · function

```
bool absl::uniform_real_distribution::operator ==(const param_type & a,const param_type & b)
```

AST · строки 87–89

```
88 Возвращает a.lo_ == b.lo_ && a.hi_ == b.hi_
```

<a id="sym-2031024"></a>

## absl::uniform_real_distribution::operator !=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/uniform_real_distribution.h, строка 91 · function

```
bool absl::uniform_real_distribution::operator !=(const param_type & a,const param_type & b)
```

AST · строки 91–93

```
92 Возвращает !(a == b)
```

<a id="sym-2031025"></a>

## absl::uniform_real_distribution::uniform_real_distribution

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/uniform_real_distribution.h, строка 104 · function

```
absl::uniform_real_distribution::uniform_real_distribution()
```

AST · строки 104–104

```
104 Инициализирует — : uniform_real_distribution(0)
104 Пустое тело функции.
```

<a id="sym-2031026"></a>

## absl::uniform_real_distribution::uniform_real_distribution

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/uniform_real_distribution.h, строка 106 · function

```
absl::uniform_real_distribution::uniform_real_distribution(result_type lo,result_type hi=1)
```

AST · строки 106–107

```
107 Инициализирует — : param_(lo, hi)
107 Пустое тело функции.
```

<a id="sym-2031027"></a>

## absl::uniform_real_distribution::uniform_real_distribution

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/uniform_real_distribution.h, строка 109 · function

```
absl::uniform_real_distribution::uniform_real_distribution(const param_type & param)
```

AST · строки 109–109

```
109 Инициализирует — : param_(param)
109 Пустое тело функции.
```

<a id="sym-2031028"></a>

## absl::uniform_real_distribution::reset

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/uniform_real_distribution.h, строка 115 · function

```
void absl::uniform_real_distribution::reset()
```

AST · строки 115–115

```
115 Пустое тело функции.
```

<a id="sym-2031029"></a>

## absl::uniform_real_distribution::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/uniform_real_distribution.h, строка 118 · function

```
result_type absl::uniform_real_distribution::operator ()(URBG & gen)
```

AST · строки 118–120

```
119 Возвращает operator()(gen, param_)
```

<a id="sym-2031030"></a>

## absl::uniform_real_distribution::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/uniform_real_distribution.h, строка 123 · prototype

```
result_type absl::uniform_real_distribution::operator ()(URBG & gen,const param_type & p)
```

[Разбор связанной реализации](symbols-2032.md#sym-2031039)

<a id="sym-2031031"></a>

## absl::uniform_real_distribution::a

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/uniform_real_distribution.h, строка 126 · function

```
result_type absl::uniform_real_distribution::a() const
```

Возвращает результат param_.a без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–126

```
126 Возвращает param_.a()
```

<a id="sym-2031032"></a>

## absl::uniform_real_distribution::b

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/uniform_real_distribution.h, строка 127 · function

```
result_type absl::uniform_real_distribution::b() const
```

Возвращает результат param_.b без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–127

```
127 Возвращает param_.b()
```

<a id="sym-2031033"></a>

## absl::uniform_real_distribution::param

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/uniform_real_distribution.h, строка 129 · function

```
param_type absl::uniform_real_distribution::param() const
```

AST · строки 129–129

```
129 Возвращает param_
```

<a id="sym-2031034"></a>

## absl::uniform_real_distribution::param

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/uniform_real_distribution.h, строка 130 · function

```
void absl::uniform_real_distribution::param(const param_type & params)
```

Выполняет присваивание param_ из params. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 130–130

```
130 Записывает в param_ значение params
```

<a id="sym-2031035"></a>

## absl::uniform_real_distribution::result_type

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/uniform_real_distribution.h, строка 132 · function

```
absl::uniform_real_distribution::result_type(min)
```

Возвращает результат a без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–132

```
132 Возвращает a()
```

<a id="sym-2031036"></a>

## absl::uniform_real_distribution::result_type

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/uniform_real_distribution.h, строка 133 · function

```
absl::uniform_real_distribution::result_type(max)
```

Возвращает результат b без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–133

```
133 Возвращает b()
```

<a id="sym-2031037"></a>

## absl::operator ==

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/uniform_real_distribution.h, строка 135 · function

```
bool absl::operator ==(const uniform_real_distribution & a,const uniform_real_distribution & b)
```

Результат определяет оператор == для левого операнда a.param_ и правого операнда b.param_.

AST · строки 135–138

```
137 Возвращает a.param_ == b.param_
```

<a id="sym-2031038"></a>

## absl::operator !=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/uniform_real_distribution.h, строка 139 · function

```
bool absl::operator !=(const uniform_real_distribution & a,const uniform_real_distribution & b)
```

Результат определяет оператор != для левого операнда a.param_ и правого операнда b.param_.

AST · строки 139–142

```
141 Возвращает a.param_ != b.param_
```

<a id="sym-2031039"></a>

## absl::uniform_real_distribution::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/uniform_real_distribution.h, строка 155 · function

```
uniform_real_distribution<RealType>::result_type absl::uniform_real_distribution::operator ()(URBG & gen,const param_type & p)
```

AST · строки 155–172

```
157 Объявляет — using random_internal::GeneratePositiveTag;
158 Объявляет — using random_internal::GenerateRealFromBits;
159 Операция — using real_type = absl::conditional_t<std::is_same<RealType, float>::value, float, double>;
162 Цикл с условием — while (true)
163   Объявляет — const result_type sample = GenerateRealFromBits<real_type, GeneratePositiveTag, true>( fast_u64_(gen));
166   Объявляет — const result_type res = p.a() + (sample * p.range_);
167   Если (res < p.b() || p.range_ <= 0 || !std::isfinite(p.range_))
168     Возвращает res
```

<a id="sym-2031040"></a>

## absl::operator <<

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/uniform_real_distribution.h, строка 175 · function

```
std::basic_ostream<CharT,Traits> & absl::operator <<(std::basic_ostream<CharT,Traits> & os,const uniform_real_distribution<RealType> & x)
```

Границы Ctags · строки 175–182

```
178 Объявляет — auto saver = random_internal::make_ostream_state_saver(os);
179 Вызывает os.precision(random_internal::stream_precision_helper<RealType>::kPrecision)
180 Операция — os << x.a() << os.fill() << x.b()
181 Возвращает os
```

<a id="sym-2031041"></a>

## absl::operator >>

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/uniform_real_distribution.h, строка 185 · function

```
std::basic_istream<CharT,Traits> & absl::operator >>(std::basic_istream<CharT,Traits> & is,uniform_real_distribution<RealType> & x)
```

Границы Ctags · строки 185–198

```
188 Операция — using param_type = typename uniform_real_distribution<RealType>::param_type;
189 Операция — using result_type = typename uniform_real_distribution<RealType>::result_type;
190 Объявляет — auto saver = random_internal::make_istream_state_saver(is);
191 Объявляет — auto a = random_internal::read_floating_point<result_type>(is);
192 Если (is.fail())
192   Возвращает is
193 Объявляет — auto b = random_internal::read_floating_point<result_type>(is);
194 Если (!is.fail())
195   Вызывает x.param(param_type(a, b))
197 Возвращает is
```

<a id="sym-2031042"></a>

## absl::zipf_distribution::param_type::param_type

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/zipf_distribution.h, строка 65 · prototype

```
absl::zipf_distribution::param_type::param_type(result_type k=(std::numeric_limits<IntType>::max)(),double q=2.0,double v=1.0)
```

Комментарий исходника

```
Preconditions: k > 0, v > 0, q > 1
The precondidtions are validated when NDEBUG is not defined via
a pair of assert() directives.
If NDEBUG is defined and either or both of these parameters take invalid
values, the behavior of the class is undefined.
```

<a id="sym-2031043"></a>

## absl::zipf_distribution::param_type::k

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/zipf_distribution.h, строка 68 · function

```
result_type absl::zipf_distribution::param_type::k() const
```

AST · строки 68–68

```
68 Возвращает k_
```

<a id="sym-2031044"></a>

## absl::zipf_distribution::param_type::q

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/zipf_distribution.h, строка 69 · function

```
double absl::zipf_distribution::param_type::q() const
```

AST · строки 69–69

```
69 Возвращает q_
```

<a id="sym-2031045"></a>

## absl::zipf_distribution::param_type::v

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/zipf_distribution.h, строка 70 · function

```
double absl::zipf_distribution::param_type::v() const
```

AST · строки 70–70

```
70 Возвращает v_
```

<a id="sym-2031046"></a>

## absl::zipf_distribution::operator ==

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/zipf_distribution.h, строка 72 · function

```
bool absl::zipf_distribution::operator ==(const param_type & a,const param_type & b)
```

AST · строки 72–74

```
73 Возвращает a.k_ == b.k_ && a.q_ == b.q_ && a.v_ == b.v_
```

<a id="sym-2031047"></a>

## absl::zipf_distribution::operator !=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/zipf_distribution.h, строка 75 · function

```
bool absl::zipf_distribution::operator !=(const param_type & a,const param_type & b)
```

AST · строки 75–77

```
76 Возвращает !(a == b)
```

<a id="sym-2031048"></a>

## absl::zipf_distribution::param_type::h

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/zipf_distribution.h, строка 81 · prototype

```
double absl::zipf_distribution::param_type::h(double x) const
```

[Разбор связанной реализации](symbols-2032.md#sym-2031068)

<a id="sym-2031049"></a>

## absl::zipf_distribution::param_type::hinv

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/zipf_distribution.h, строка 82 · prototype

```
double absl::zipf_distribution::param_type::hinv(double x) const
```

[Разбор связанной реализации](symbols-2032.md#sym-2031069)

<a id="sym-2031050"></a>

## absl::zipf_distribution::param_type::compute_s

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/zipf_distribution.h, строка 83 · prototype

```
double absl::zipf_distribution::param_type::compute_s() const
```

[Разбор связанной реализации](symbols-2032.md#sym-2031070)

<a id="sym-2031051"></a>

## absl::zipf_distribution::param_type::pow_negative_q

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/zipf_distribution.h, строка 84 · prototype

```
double absl::zipf_distribution::param_type::pow_negative_q(double x) const
```

[Разбор связанной реализации](symbols-2032.md#sym-2031071)

<a id="sym-2031052"></a>

## absl::zipf_distribution::zipf_distribution

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/zipf_distribution.h, строка 103 · function

```
absl::zipf_distribution::zipf_distribution()
```

AST · строки 103–104

```
104 Инициализирует — : zipf_distribution((std::numeric_limits<IntType>::max)())
104 Пустое тело функции.
```

<a id="sym-2031053"></a>

## absl::zipf_distribution::zipf_distribution

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/zipf_distribution.h, строка 106 · function

```
absl::zipf_distribution::zipf_distribution(result_type k,double q=2.0,double v=1.0)
```

AST · строки 106–107

```
107 Инициализирует — : param_(k, q, v)
107 Пустое тело функции.
```

<a id="sym-2031054"></a>

## absl::zipf_distribution::zipf_distribution

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/zipf_distribution.h, строка 109 · function

```
absl::zipf_distribution::zipf_distribution(const param_type & p)
```

AST · строки 109–109

```
109 Инициализирует — : param_(p)
109 Пустое тело функции.
```

<a id="sym-2031055"></a>

## absl::zipf_distribution::reset

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/zipf_distribution.h, строка 111 · function

```
void absl::zipf_distribution::reset()
```

AST · строки 111–111

```
111 Пустое тело функции.
```

<a id="sym-2031056"></a>

## absl::zipf_distribution::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/zipf_distribution.h, строка 114 · function

```
result_type absl::zipf_distribution::operator ()(URBG & g)
```

AST · строки 114–116

```
115 Возвращает (*this)(g, param_)
```

<a id="sym-2031057"></a>

## absl::zipf_distribution::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/zipf_distribution.h, строка 119 · prototype

```
result_type absl::zipf_distribution::operator ()(URBG & g,const param_type & p)
```

[Разбор связанной реализации](symbols-2032.md#sym-2031072)

<a id="sym-2031058"></a>

## absl::zipf_distribution::k

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/zipf_distribution.h, строка 122 · function

```
result_type absl::zipf_distribution::k() const
```

Возвращает результат param_.k без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–122

```
122 Возвращает param_.k()
```

<a id="sym-2031059"></a>

## absl::zipf_distribution::q

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/zipf_distribution.h, строка 123 · function

```
double absl::zipf_distribution::q() const
```

Возвращает результат param_.q без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–123

```
123 Возвращает param_.q()
```

<a id="sym-2031060"></a>

## absl::zipf_distribution::v

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/zipf_distribution.h, строка 124 · function

```
double absl::zipf_distribution::v() const
```

Возвращает результат param_.v без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–124

```
124 Возвращает param_.v()
```

<a id="sym-2031061"></a>

## absl::zipf_distribution::param

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/zipf_distribution.h, строка 126 · function

```
param_type absl::zipf_distribution::param() const
```

AST · строки 126–126

```
126 Возвращает param_
```

<a id="sym-2031062"></a>

## absl::zipf_distribution::param

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/zipf_distribution.h, строка 127 · function

```
void absl::zipf_distribution::param(const param_type & p)
```

Выполняет присваивание param_ из p. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 127–127

```
127 Записывает в param_ значение p
```

<a id="sym-2031063"></a>

## absl::zipf_distribution::result_type

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/zipf_distribution.h, строка 129 · function

```
absl::zipf_distribution::result_type(min)
```

AST · строки 129–129

```
129 Возвращает 0
```

<a id="sym-2031064"></a>

## absl::zipf_distribution::result_type

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/zipf_distribution.h, строка 130 · function

```
absl::zipf_distribution::result_type(max)
```

Возвращает результат k без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–130

```
130 Возвращает k()
```

<a id="sym-2031065"></a>

## absl::operator ==

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/zipf_distribution.h, строка 132 · function

```
bool absl::operator ==(const zipf_distribution & a,const zipf_distribution & b)
```

Результат определяет оператор == для левого операнда a.param_ и правого операнда b.param_.

AST · строки 132–135

```
134 Возвращает a.param_ == b.param_
```

<a id="sym-2031066"></a>

## absl::operator !=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/zipf_distribution.h, строка 136 · function

```
bool absl::operator !=(const zipf_distribution & a,const zipf_distribution & b)
```

Результат определяет оператор != для левого операнда a.param_ и правого операнда b.param_.

AST · строки 136–139

```
138 Возвращает a.param_ != b.param_
```

<a id="sym-2031067"></a>

## absl::zipf_distribution::param_type::param_type

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/zipf_distribution.h, строка 150 · function

```
absl::zipf_distribution::param_type::param_type(typename zipf_distribution<IntType>::result_type k,double q,double v)
```

Границы Ctags · строки 150–182

```
153 Вызывает assert(q > 1)
154 Вызывает assert(v > 0)
155 Вызывает assert(k > 0)
156 Записывает в one_minus_q_inv_ значение 1 / one_minus_q_
160 Объявляет — constexpr double kMax = 18446744073709549568.0;
161 Объявляет — double kd = static_cast<double>(k);
164 Если (kd > kMax)
167   Записывает в kd значение kMax
169 Записывает в hxm_ значение h(kd + 0.5)
172 Объявляет — const bool use_precomputed = (v == 1.0 && q == 2.0);
173 Объявляет — const double h0x5 = use_precomputed ? (-1.0 / 1.5) // exp(-log(1.5)) : h(0.5);
175 Объявляет — const double elogv_q = (v_ == 1.0) ? 1 : pow_negative_q(v_);
178 Записывает в hx0_minus_hxm_ значение (h0x5 - elogv_q) - hxm_
181 Записывает в s_ значение use_precomputed ? 0.46153846153846123 : compute_s()
```

<a id="sym-2031068"></a>

## absl::zipf_distribution::param_type::h

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/zipf_distribution.h, строка 185 · function

```
double absl::zipf_distribution::param_type::h(double x) const
```

Границы Ctags · строки 185–191

```
187 Обновляет x операцией += с v_
188 Возвращает (one_minus_q_ == -1.0) ? (-1.0 / x) // -exp(-log(x)) : (std::exp(std::log(x) * one_minus_q_) * one_minus_q_inv_)
```

<a id="sym-2031069"></a>

## absl::zipf_distribution::param_type::hinv

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/zipf_distribution.h, строка 194 · function

```
double absl::zipf_distribution::param_type::hinv(double x) const
```

Границы Ctags · строки 194–199

```
196 Возвращает -v_ + ((one_minus_q_ == -1.0) ? (-1.0 / x) // exp(-log(-x)) : std::exp(one_minus_q_inv_ * std::log(one_minus_q_ * x)))
```

<a id="sym-2031070"></a>

## absl::zipf_distribution::param_type::compute_s

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/zipf_distribution.h, строка 202 · function

```
double absl::zipf_distribution::param_type::compute_s() const
```

Границы Ctags · строки 202–205

```
204 Возвращает 1.0 - hinv(h(1.5) - pow_negative_q(v_ + 1.0))
```

<a id="sym-2031071"></a>

## absl::zipf_distribution::param_type::pow_negative_q

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/zipf_distribution.h, строка 208 · function

```
double absl::zipf_distribution::param_type::pow_negative_q(double x) const
```

Границы Ctags · строки 208–211

```
210 Возвращает q_ == 2.0 ? (1.0 / (x * x)) : std::exp(std::log(x) * -q_)
```

<a id="sym-2031072"></a>

## absl::zipf_distribution::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/zipf_distribution.h, строка 216 · function

```
zipf_distribution<IntType>::result_type absl::zipf_distribution::operator ()(URBG & g,const param_type & p)
```

AST · строки 216–234

```
218 Объявляет — absl::uniform_real_distribution<double> uniform_double;
219 Объявляет — double k;
220 Цикл — for (;;)
221   Объявляет — const double v = uniform_double(g);
222   Объявляет — const double u = p.hxm_ + v * p.hx0_minus_hxm_;
223   Объявляет — const double x = p.hinv(u);
224   Записывает в k значение rint(x)
225   Если (k > static_cast<double>(p.k()))
225     Переходит к следующей итерации — continue;
226   Если (k - x <= p.s_)
226     Выходит из ближайшего цикла или switch — break;
227   Объявляет — const double h = p.h(k + 0.5);
228   Объявляет — const double r = p.pow_negative_q(p.v_ + k);
229   Если (u >= h - r)
229     Выходит из ближайшего цикла или switch — break;
231 Объявляет — IntType ki = static_cast<IntType>(k);
232 Вызывает assert(ki <= p.k_)
233 Возвращает ki
```

<a id="sym-2031073"></a>

## absl::operator <<

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/zipf_distribution.h, строка 237 · function

```
std::basic_ostream<CharT,Traits> & absl::operator <<(std::basic_ostream<CharT,Traits> & os,const zipf_distribution<IntType> & x)
```

Границы Ctags · строки 237–247

```
240 Операция — using stream_type = typename random_internal::stream_format_type<IntType>::type;
242 Объявляет — auto saver = random_internal::make_ostream_state_saver(os);
243 Вызывает os.precision(random_internal::stream_precision_helper<double>::kPrecision)
244 Операция — os << static_cast<stream_type>(x.k()) << os.fill() << x.q() << os.fill() << x.v()
246 Возвращает os
```

<a id="sym-2031074"></a>

## absl::operator >>

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/random/zipf_distribution.h, строка 250 · function

```
std::basic_istream<CharT,Traits> & absl::operator >>(std::basic_istream<CharT,Traits> & is,zipf_distribution<IntType> & x)
```

Границы Ctags · строки 250–267

```
253 Операция — using result_type = typename zipf_distribution<IntType>::result_type;
254 Операция — using param_type = typename zipf_distribution<IntType>::param_type;
255 Операция — using stream_type = typename random_internal::stream_format_type<IntType>::type;
257 Объявляет — stream_type k;
258 Объявляет — double q;
259 Объявляет — double v;
261 Объявляет — auto saver = random_internal::make_istream_state_saver(is);
262 Операция — is >> k >> q >> v
263 Если (!is.fail())
264   Вызывает x.param(param_type(static_cast<result_type>(k), q, v))
266 Возвращает is
```

<a id="sym-2031075"></a>

## absl::status_internal::StatusRep::StatusRep

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/internal/status_internal.h, строка 60 · function

```
absl::status_internal::StatusRep::StatusRep(absl::StatusCode code_arg,absl::string_view message_arg,std::unique_ptr<status_internal::Payloads> payloads_arg)
```

AST · строки 60–65

```
62 Инициализирует — : ref(int32_t{1}), code(code_arg), message(message_arg), payloads(std::move(payloads_arg))
65 Пустое тело функции.
```

<a id="sym-2031076"></a>

## absl::status_internal::MapToLocalCode

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/internal/status_internal.h, строка 73 · prototype

```
absl::StatusCode absl::status_internal::MapToLocalCode(int value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2031077"></a>

## absl::status_internal::MakeCheckFailString

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/internal/status_internal.h, строка 79 · prototype

```
std::string * absl::status_internal::MakeCheckFailString(const absl::Status * status,const char * prefix)
```

Комментарий исходника

```
Returns a pointer to a newly-allocated string with the given `prefix`,
suitable for output as an error message in assertion/`CHECK()` failures.

This is an internal implementation detail for Abseil logging.
```

<a id="sym-2031078"></a>

## absl::internal_statusor::test

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/internal/statusor_internal.h, строка 39 · prototype

```
void absl::internal_statusor::test(char (*)[sizeof (std::declval<U> ().operator absl::StatusOr<T> ())])
```

Реализация для этой записи пока не установлена.

<a id="sym-2031079"></a>

## absl::internal_statusor::Helper::HandleInvalidStatusCtorArg

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/internal/statusor_internal.h, строка 138 · prototype

```
void absl::internal_statusor::Helper::HandleInvalidStatusCtorArg(Status *)
```

Комментарий исходника

```
Move type-agnostic error handling to the .cc.
```

<a id="sym-2031080"></a>

## absl::internal_statusor::Helper::Crash

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/internal/statusor_internal.h, строка 139 · prototype

```
ABSL_ATTRIBUTE_NORETURN void absl::internal_statusor::Helper::Crash(const absl::Status & status)
```

Реализация для этой записи пока не установлена.

<a id="sym-2031081"></a>

## absl::internal_statusor::PlacementNew

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/internal/statusor_internal.h, строка 146 · function

```
ABSL_ATTRIBUTE_NONNULL (1)void absl::internal_statusor::PlacementNew(void * p,Args &&...args)
```

AST · строки 146–148

```
147 Операция — new (p) T(std::forward<Args>(args)...)
```

<a id="sym-2031082"></a>

## absl::internal_statusor::StatusOrData::StatusOrData

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/internal/statusor_internal.h, строка 159 · prototype

```
absl::internal_statusor::StatusOrData::StatusOrData()
```

Явное объявление · строки 159–159

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2031083"></a>

## absl::internal_statusor::StatusOrData::StatusOrData

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/internal/statusor_internal.h, строка 161 · function

```
absl::internal_statusor::StatusOrData::StatusOrData(const StatusOrData & other)
```

AST · строки 161–168

```
162 Если (other.ok())
163   Вызывает MakeValue(other.data_)
164   Вызывает MakeStatus()
165 Иначе
166   Вызывает MakeStatus(other.status_)
```

<a id="sym-2031084"></a>

## absl::internal_statusor::StatusOrData::StatusOrData

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/internal/statusor_internal.h, строка 170 · function

```
absl::internal_statusor::StatusOrData::StatusOrData(StatusOrData && other)
```

AST · строки 170–177

```
171 Если (other.ok())
172   Вызывает MakeValue(std::move(other.data_))
173   Вызывает MakeStatus()
174 Иначе
175   Вызывает MakeStatus(std::move(other.status_))
```

<a id="sym-2031085"></a>

## absl::internal_statusor::StatusOrData::StatusOrData

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/internal/statusor_internal.h, строка 180 · function

```
absl::internal_statusor::StatusOrData::StatusOrData(const StatusOrData<U> & other)
```

AST · строки 180–187

```
181 Если (other.ok())
182   Вызывает MakeValue(other.data_)
183   Вызывает MakeStatus()
184 Иначе
185   Вызывает MakeStatus(other.status_)
```

<a id="sym-2031086"></a>

## absl::internal_statusor::StatusOrData::StatusOrData

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/internal/statusor_internal.h, строка 190 · function

```
absl::internal_statusor::StatusOrData::StatusOrData(StatusOrData<U> && other)
```

AST · строки 190–197

```
191 Если (other.ok())
192   Вызывает MakeValue(std::move(other.data_))
193   Вызывает MakeStatus()
194 Иначе
195   Вызывает MakeStatus(std::move(other.status_))
```

<a id="sym-2031087"></a>

## absl::internal_statusor::StatusOrData::StatusOrData

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/internal/statusor_internal.h, строка 200 · function

```
absl::internal_statusor::StatusOrData::StatusOrData(absl::in_place_t,Args &&...args)
```

AST · строки 200–203

```
201 Инициализирует — : data_(std::forward<Args>(args)...)
202 Вызывает MakeStatus()
```

<a id="sym-2031088"></a>

## absl::internal_statusor::StatusOrData::StatusOrData

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/internal/statusor_internal.h, строка 205 · function

```
absl::internal_statusor::StatusOrData::StatusOrData(const T & value)
```

AST · строки 205–207

```
205 Инициализирует — : data_(value)
206 Вызывает MakeStatus()
```

<a id="sym-2031089"></a>

## absl::internal_statusor::StatusOrData::StatusOrData

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/internal/statusor_internal.h, строка 208 · function

```
absl::internal_statusor::StatusOrData::StatusOrData(T && value)
```

AST · строки 208–210

```
208 Инициализирует — : data_(std::move(value))
209 Вызывает MakeStatus()
```

<a id="sym-2031090"></a>

## absl::internal_statusor::StatusOrData::StatusOrData

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/internal/statusor_internal.h, строка 215 · function

```
absl::internal_statusor::StatusOrData::StatusOrData(U && v)
```

AST · строки 215–217

```
215 Инициализирует — : status_(std::forward<U>(v))
216 Вызывает EnsureNotOk()
```

<a id="sym-2031091"></a>

## absl::internal_statusor::StatusOrData::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/internal/statusor_internal.h, строка 219 · function

```
StatusOrData & absl::internal_statusor::StatusOrData::operator =(const StatusOrData & other)
```

Границы Ctags · строки 219–226

```
220 Если (this == &other)
220   Возвращает *this
221 Если (other.ok())
222   Вызывает Assign(other.data_)
223 Иначе
224   Вызывает AssignStatus(other.status_)
225 Возвращает *this
```

<a id="sym-2031092"></a>

## absl::internal_statusor::StatusOrData::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/internal/statusor_internal.h, строка 228 · function

```
StatusOrData & absl::internal_statusor::StatusOrData::operator =(StatusOrData && other)
```

Границы Ctags · строки 228–235

```
229 Если (this == &other)
229   Возвращает *this
230 Если (other.ok())
231   Вызывает Assign(std::move(other.data_))
232 Иначе
233   Вызывает AssignStatus(std::move(other.status_))
234 Возвращает *this
```

<a id="sym-2031093"></a>

## absl::internal_statusor::StatusOrData::~StatusOrData

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/internal/statusor_internal.h, строка 237 · function

```
absl::internal_statusor::StatusOrData::~StatusOrData()
```

AST · строки 237–244

```
238 Если (ok())
239   Вызывает status_.~Status()
240   Вызывает data_.~T()
241 Иначе
242   Вызывает status_.~Status()
```

<a id="sym-2031094"></a>

## absl::internal_statusor::StatusOrData::Assign

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/internal/statusor_internal.h, строка 247 · function

```
void absl::internal_statusor::StatusOrData::Assign(U && value)
```

AST · строки 247–254

```
248 Если (ok())
249   Записывает в data_ значение std::forward<U>(value)
250 Иначе
251   Вызывает MakeValue(std::forward<U>(value))
252   Записывает в status_ значение OkStatus()
```

<a id="sym-2031095"></a>

## absl::internal_statusor::StatusOrData::AssignStatus

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/internal/statusor_internal.h, строка 257 · function

```
void absl::internal_statusor::StatusOrData::AssignStatus(U && v)
```

AST · строки 257–261

```
258 Вызывает Clear()
259 Записывает в status_ значение static_cast<absl::Status>(std::forward<U>(v))
260 Вызывает EnsureNotOk()
```

<a id="sym-2031096"></a>

## absl::internal_statusor::StatusOrData::ok

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/internal/statusor_internal.h, строка 263 · function

```
bool absl::internal_statusor::StatusOrData::ok() const
```

Возвращает результат status_.ok без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 263–263

```
263 Возвращает status_.ok()
```

<a id="sym-2031097"></a>

## absl::internal_statusor::StatusOrData::Clear

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/internal/statusor_internal.h, строка 284 · function

```
void absl::internal_statusor::StatusOrData::Clear()
```

AST · строки 284–286

```
285 Если (ok())
285   Вызывает data_.~T()
```

<a id="sym-2031098"></a>

## absl::internal_statusor::StatusOrData::EnsureOk

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/internal/statusor_internal.h, строка 288 · function

```
void absl::internal_statusor::StatusOrData::EnsureOk() const
```

AST · строки 288–290

```
289 Если (ABSL_PREDICT_FALSE(!ok()))
289   Вызывает Helper::Crash(status_)
```

<a id="sym-2031099"></a>

## absl::internal_statusor::StatusOrData::EnsureNotOk

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/internal/statusor_internal.h, строка 292 · function

```
void absl::internal_statusor::StatusOrData::EnsureNotOk()
```

AST · строки 292–294

```
293 Если (ABSL_PREDICT_FALSE(ok()))
293   Вызывает Helper::HandleInvalidStatusCtorArg(&status_)
```

<a id="sym-2031100"></a>

## absl::internal_statusor::StatusOrData::MakeValue

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/internal/statusor_internal.h, строка 299 · function

```
void absl::internal_statusor::StatusOrData::MakeValue(Arg &&...arg)
```

AST · строки 299–301

```
300 Вызывает internal_statusor::PlacementNew<T>(&dummy_, std::forward<Arg>(arg)...)
```

<a id="sym-2031101"></a>

## absl::internal_statusor::StatusOrData::MakeStatus

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/internal/statusor_internal.h, строка 306 · function

```
void absl::internal_statusor::StatusOrData::MakeStatus(Args &&...args)
```

AST · строки 306–309

```
307 Вызывает internal_statusor::PlacementNew<Status>(&status_, std::forward<Args>(args)...)
```

<a id="sym-2031102"></a>

## absl::internal_statusor::CopyCtorBase::CopyCtorBase

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/internal/statusor_internal.h, строка 318 · prototype

```
absl::internal_statusor::CopyCtorBase::CopyCtorBase()
```

Явное объявление · строки 318–318

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2031103"></a>

## absl::internal_statusor::CopyCtorBase::CopyCtorBase

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/internal/statusor_internal.h, строка 319 · prototype

```
absl::internal_statusor::CopyCtorBase::CopyCtorBase(const CopyCtorBase &)
```

Явное объявление · строки 319–319

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2031104"></a>

## absl::internal_statusor::CopyCtorBase::CopyCtorBase

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/internal/statusor_internal.h, строка 320 · prototype

```
absl::internal_statusor::CopyCtorBase::CopyCtorBase(CopyCtorBase &&)
```

Явное объявление · строки 320–320

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2031105"></a>

## absl::internal_statusor::CopyCtorBase::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/internal/statusor_internal.h, строка 321 · prototype

```
CopyCtorBase & absl::internal_statusor::CopyCtorBase::operator =(const CopyCtorBase &)
```

Явное объявление · строки 321–321

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2031106"></a>

## absl::internal_statusor::CopyCtorBase::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/internal/statusor_internal.h, строка 322 · prototype

```
CopyCtorBase & absl::internal_statusor::CopyCtorBase::operator =(CopyCtorBase &&)
```

Явное объявление · строки 322–322

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2031107"></a>

## absl::internal_statusor::CopyCtorBase::CopyCtorBase

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/internal/statusor_internal.h, строка 327 · prototype

```
absl::internal_statusor::CopyCtorBase::CopyCtorBase()
```

Явное объявление · строки 327–327

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2031108"></a>

## absl::internal_statusor::CopyCtorBase::CopyCtorBase

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/internal/statusor_internal.h, строка 328 · prototype

```
absl::internal_statusor::CopyCtorBase::CopyCtorBase(const CopyCtorBase &)
```

Явное объявление · строки 328–328

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2031109"></a>

## absl::internal_statusor::CopyCtorBase::CopyCtorBase

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/internal/statusor_internal.h, строка 329 · prototype

```
absl::internal_statusor::CopyCtorBase::CopyCtorBase(CopyCtorBase &&)
```

Явное объявление · строки 329–329

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2031110"></a>

## absl::internal_statusor::CopyCtorBase::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/internal/statusor_internal.h, строка 330 · prototype

```
CopyCtorBase & absl::internal_statusor::CopyCtorBase::operator =(const CopyCtorBase &)
```

Явное объявление · строки 330–330

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2031111"></a>

## absl::internal_statusor::CopyCtorBase::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/internal/statusor_internal.h, строка 331 · prototype

```
CopyCtorBase & absl::internal_statusor::CopyCtorBase::operator =(CopyCtorBase &&)
```

Явное объявление · строки 331–331

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2031112"></a>

## absl::internal_statusor::MoveCtorBase::MoveCtorBase

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/internal/statusor_internal.h, строка 336 · prototype

```
absl::internal_statusor::MoveCtorBase::MoveCtorBase()
```

Явное объявление · строки 336–336

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2031113"></a>

## absl::internal_statusor::MoveCtorBase::MoveCtorBase

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/internal/statusor_internal.h, строка 337 · prototype

```
absl::internal_statusor::MoveCtorBase::MoveCtorBase(const MoveCtorBase &)
```

Явное объявление · строки 337–337

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2031114"></a>

## absl::internal_statusor::MoveCtorBase::MoveCtorBase

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/internal/statusor_internal.h, строка 338 · prototype

```
absl::internal_statusor::MoveCtorBase::MoveCtorBase(MoveCtorBase &&)
```

Явное объявление · строки 338–338

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2031115"></a>

## absl::internal_statusor::MoveCtorBase::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/internal/statusor_internal.h, строка 339 · prototype

```
MoveCtorBase & absl::internal_statusor::MoveCtorBase::operator =(const MoveCtorBase &)
```

Явное объявление · строки 339–339

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2031116"></a>

## absl::internal_statusor::MoveCtorBase::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/internal/statusor_internal.h, строка 340 · prototype

```
MoveCtorBase & absl::internal_statusor::MoveCtorBase::operator =(MoveCtorBase &&)
```

Явное объявление · строки 340–340

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2031117"></a>

## absl::internal_statusor::MoveCtorBase::MoveCtorBase

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/internal/statusor_internal.h, строка 345 · prototype

```
absl::internal_statusor::MoveCtorBase::MoveCtorBase()
```

Явное объявление · строки 345–345

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2031118"></a>

## absl::internal_statusor::MoveCtorBase::MoveCtorBase

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/internal/statusor_internal.h, строка 346 · prototype

```
absl::internal_statusor::MoveCtorBase::MoveCtorBase(const MoveCtorBase &)
```

Явное объявление · строки 346–346

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2031119"></a>

## absl::internal_statusor::MoveCtorBase::MoveCtorBase

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/internal/statusor_internal.h, строка 347 · prototype

```
absl::internal_statusor::MoveCtorBase::MoveCtorBase(MoveCtorBase &&)
```

Явное объявление · строки 347–347

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2031120"></a>

## absl::internal_statusor::MoveCtorBase::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/internal/statusor_internal.h, строка 348 · prototype

```
MoveCtorBase & absl::internal_statusor::MoveCtorBase::operator =(const MoveCtorBase &)
```

Явное объявление · строки 348–348

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2031121"></a>

## absl::internal_statusor::MoveCtorBase::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/internal/statusor_internal.h, строка 349 · prototype

```
MoveCtorBase & absl::internal_statusor::MoveCtorBase::operator =(MoveCtorBase &&)
```

Явное объявление · строки 349–349

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2031122"></a>

## absl::internal_statusor::CopyAssignBase::CopyAssignBase

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/internal/statusor_internal.h, строка 355 · prototype

```
absl::internal_statusor::CopyAssignBase::CopyAssignBase()
```

Явное объявление · строки 355–355

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2031123"></a>

## absl::internal_statusor::CopyAssignBase::CopyAssignBase

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/internal/statusor_internal.h, строка 356 · prototype

```
absl::internal_statusor::CopyAssignBase::CopyAssignBase(const CopyAssignBase &)
```

Явное объявление · строки 356–356

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2031124"></a>

## absl::internal_statusor::CopyAssignBase::CopyAssignBase

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/internal/statusor_internal.h, строка 357 · prototype

```
absl::internal_statusor::CopyAssignBase::CopyAssignBase(CopyAssignBase &&)
```

Явное объявление · строки 357–357

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2031125"></a>

## absl::internal_statusor::CopyAssignBase::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/internal/statusor_internal.h, строка 358 · prototype

```
CopyAssignBase & absl::internal_statusor::CopyAssignBase::operator =(const CopyAssignBase &)
```

Явное объявление · строки 358–358

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2031126"></a>

## absl::internal_statusor::CopyAssignBase::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/internal/statusor_internal.h, строка 359 · prototype

```
CopyAssignBase & absl::internal_statusor::CopyAssignBase::operator =(CopyAssignBase &&)
```

Явное объявление · строки 359–359

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2031127"></a>

## absl::internal_statusor::CopyAssignBase::CopyAssignBase

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/internal/statusor_internal.h, строка 364 · prototype

```
absl::internal_statusor::CopyAssignBase::CopyAssignBase()
```

Явное объявление · строки 364–364

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2031128"></a>

## absl::internal_statusor::CopyAssignBase::CopyAssignBase

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/internal/statusor_internal.h, строка 365 · prototype

```
absl::internal_statusor::CopyAssignBase::CopyAssignBase(const CopyAssignBase &)
```

Явное объявление · строки 365–365

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2031129"></a>

## absl::internal_statusor::CopyAssignBase::CopyAssignBase

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/internal/statusor_internal.h, строка 366 · prototype

```
absl::internal_statusor::CopyAssignBase::CopyAssignBase(CopyAssignBase &&)
```

Явное объявление · строки 366–366

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2031130"></a>

## absl::internal_statusor::CopyAssignBase::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/internal/statusor_internal.h, строка 367 · prototype

```
CopyAssignBase & absl::internal_statusor::CopyAssignBase::operator =(const CopyAssignBase &)
```

Явное объявление · строки 367–367

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2031131"></a>

## absl::internal_statusor::CopyAssignBase::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/internal/statusor_internal.h, строка 368 · prototype

```
CopyAssignBase & absl::internal_statusor::CopyAssignBase::operator =(CopyAssignBase &&)
```

Явное объявление · строки 368–368

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2031132"></a>

## absl::internal_statusor::MoveAssignBase::MoveAssignBase

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/internal/statusor_internal.h, строка 374 · prototype

```
absl::internal_statusor::MoveAssignBase::MoveAssignBase()
```

Явное объявление · строки 374–374

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2031133"></a>

## absl::internal_statusor::MoveAssignBase::MoveAssignBase

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/internal/statusor_internal.h, строка 375 · prototype

```
absl::internal_statusor::MoveAssignBase::MoveAssignBase(const MoveAssignBase &)
```

Явное объявление · строки 375–375

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2031134"></a>

## absl::internal_statusor::MoveAssignBase::MoveAssignBase

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/internal/statusor_internal.h, строка 376 · prototype

```
absl::internal_statusor::MoveAssignBase::MoveAssignBase(MoveAssignBase &&)
```

Явное объявление · строки 376–376

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2031135"></a>

## absl::internal_statusor::MoveAssignBase::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/internal/statusor_internal.h, строка 377 · prototype

```
MoveAssignBase & absl::internal_statusor::MoveAssignBase::operator =(const MoveAssignBase &)
```

Явное объявление · строки 377–377

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2031136"></a>

## absl::internal_statusor::MoveAssignBase::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/internal/statusor_internal.h, строка 378 · prototype

```
MoveAssignBase & absl::internal_statusor::MoveAssignBase::operator =(MoveAssignBase &&)
```

Явное объявление · строки 378–378

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2031137"></a>

## absl::internal_statusor::MoveAssignBase::MoveAssignBase

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/internal/statusor_internal.h, строка 383 · prototype

```
absl::internal_statusor::MoveAssignBase::MoveAssignBase()
```

Явное объявление · строки 383–383

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2031138"></a>

## absl::internal_statusor::MoveAssignBase::MoveAssignBase

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/internal/statusor_internal.h, строка 384 · prototype

```
absl::internal_statusor::MoveAssignBase::MoveAssignBase(const MoveAssignBase &)
```

Явное объявление · строки 384–384

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2031139"></a>

## absl::internal_statusor::MoveAssignBase::MoveAssignBase

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/internal/statusor_internal.h, строка 385 · prototype

```
absl::internal_statusor::MoveAssignBase::MoveAssignBase(MoveAssignBase &&)
```

Явное объявление · строки 385–385

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2031140"></a>

## absl::internal_statusor::MoveAssignBase::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/internal/statusor_internal.h, строка 386 · prototype

```
MoveAssignBase & absl::internal_statusor::MoveAssignBase::operator =(const MoveAssignBase &)
```

Явное объявление · строки 386–386

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2031141"></a>

## absl::internal_statusor::MoveAssignBase::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/internal/statusor_internal.h, строка 387 · prototype

```
MoveAssignBase & absl::internal_statusor::MoveAssignBase::operator =(MoveAssignBase &&)
```

Явное объявление · строки 387–387

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2031142"></a>

## absl::internal_statusor::ThrowBadStatusOrAccess

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/internal/statusor_internal.h, строка 390 · prototype

```
ABSL_ATTRIBUTE_NORETURN void absl::internal_statusor::ThrowBadStatusOrAccess(absl::Status status)
```

Реализация для этой записи пока не установлена.

<a id="sym-2031143"></a>

## absl::StatusCodeToString

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 278 · prototype

```
std::string absl::StatusCodeToString(StatusCode code)
```

Комментарий исходника

```
StatusCodeToString()

Returns the name for the status code, or "" if it is an unknown value.
```

<a id="sym-2031144"></a>

## absl::operator <<

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 283 · prototype

```
std::ostream & absl::operator <<(std::ostream & os,StatusCode code)
```

Комментарий исходника

```
operator<<

Streams StatusCodeToString(code) to `os`.
```

<a id="sym-2031145"></a>

## absl::operator &

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 304 · function

```
StatusToStringMode absl::operator &(StatusToStringMode lhs,StatusToStringMode rhs)
```

AST · строки 304–308

```
306 Возвращает static_cast<StatusToStringMode>(static_cast<int>(lhs) & static_cast<int>(rhs))
```

<a id="sym-2031146"></a>

## absl::operator |

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 309 · function

```
StatusToStringMode absl::operator |(StatusToStringMode lhs,StatusToStringMode rhs)
```

AST · строки 309–313

```
311 Возвращает static_cast<StatusToStringMode>(static_cast<int>(lhs) | static_cast<int>(rhs))
```

<a id="sym-2031147"></a>

## absl::operator ^

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 314 · function

```
StatusToStringMode absl::operator ^(StatusToStringMode lhs,StatusToStringMode rhs)
```

AST · строки 314–318

```
316 Возвращает static_cast<StatusToStringMode>(static_cast<int>(lhs) ^ static_cast<int>(rhs))
```

<a id="sym-2031148"></a>

## absl::operator ~

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 319 · function

```
StatusToStringMode absl::operator ~(StatusToStringMode arg)
```

AST · строки 319–321

```
320 Возвращает static_cast<StatusToStringMode>(~static_cast<int>(arg))
```

<a id="sym-2031149"></a>

## absl::operator &=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 322 · function

```
StatusToStringMode & absl::operator &=(StatusToStringMode & lhs,StatusToStringMode rhs)
```

Границы Ctags · строки 322–326

```
324 Записывает в lhs значение lhs & rhs
325 Возвращает lhs
```

<a id="sym-2031150"></a>

## absl::operator |=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 327 · function

```
StatusToStringMode & absl::operator |=(StatusToStringMode & lhs,StatusToStringMode rhs)
```

Границы Ctags · строки 327–331

```
329 Записывает в lhs значение lhs | rhs
330 Возвращает lhs
```

<a id="sym-2031151"></a>

## absl::operator ^=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 332 · function

```
StatusToStringMode & absl::operator ^=(StatusToStringMode & lhs,StatusToStringMode rhs)
```

Границы Ctags · строки 332–336

```
334 Записывает в lhs значение lhs ^ rhs
335 Возвращает lhs
```

<a id="sym-2031152"></a>

## absl::Status::Status

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 431 · prototype

```
absl::Status::Status()
```

[Разбор связанной реализации](symbols-2032.md#sym-2031225)

Комментарий исходника

```
This default constructor creates an OK status with no message or payload.
Avoid this constructor and prefer explicit construction of an OK status
with `absl::OkStatus()`.
```

<a id="sym-2031153"></a>

## absl::Status::Status

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 439 · prototype

```
absl::Status::Status(absl::StatusCode code,absl::string_view msg)
```

Комментарий исходника

```
Creates a status in the canonical error space with the specified
`absl::StatusCode` and error message.  If `code == absl::StatusCode::kOk`,  // NOLINT
`msg` is ignored and an object identical to an OK status is constructed.

The `msg` string must be in UTF-8. The implementation may complain (e.g.,  // NOLINT
by printing a warning) if it is not.
```

<a id="sym-2031154"></a>

## absl::Status::Status

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 441 · prototype

```
absl::Status::Status(const Status &)
```

[Разбор связанной реализации](symbols-2032.md#sym-2031227)

<a id="sym-2031155"></a>

## absl::Status::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 442 · prototype

```
Status & absl::Status::operator =(const Status & x)
```

[Разбор связанной реализации](symbols-2032.md#sym-2031228)

<a id="sym-2031156"></a>

## absl::Status::Status

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 447 · prototype

```
absl::Status::Status(Status &&)
```

[Разбор связанной реализации](symbols-2032.md#sym-2031229)

Комментарий исходника

```
The moved-from state is valid but unspecified.
```

<a id="sym-2031157"></a>

## absl::Status::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 448 · prototype

```
Status & absl::Status::operator =(Status &&)
```

[Разбор связанной реализации](symbols-2032.md#sym-2031230)

<a id="sym-2031158"></a>

## absl::Status::~Status

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 450 · prototype

```
absl::Status::~Status()
```

[Разбор связанной реализации](symbols-2032.md#sym-2031233)

<a id="sym-2031159"></a>

## absl::Status::Update

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 467 · prototype

```
void absl::Status::Update(const Status & new_status)
```

[Разбор связанной реализации](symbols-2032.md#sym-2031231)

Комментарий исходника

```
Status::Update()

Updates the existing status with `new_status` provided that `this->ok()`.
If the existing status already contains a non-OK error, this update has no
effect and preserves the current data. Note that this behavior may change
in the future to augment a current non-ok status with additional
information about `new_status`.

`Update()` provides a convenient way of keeping track of the first error
encountered.

Example:
// Instead of "if (overall_status.ok()) overall_status = new_status"
overall_status.Update(new_status);
```

<a id="sym-2031160"></a>

## absl::Status::Update

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 468 · prototype

```
void absl::Status::Update(Status && new_status)
```

[Разбор связанной реализации](symbols-2032.md#sym-2031232)

<a id="sym-2031161"></a>

## absl::Status::ok

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 475 · prototype

```
ABSL_MUST_USE_RESULT bool absl::Status::ok() const
```

Комментарий исходника

```
Status::ok()

Returns `true` if `this->code()` == `absl::StatusCode::kOk`,
indicating the absence of an error.
Prefer checking for an OK status using this member function.
```

<a id="sym-2031162"></a>

## absl::Status::code

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 480 · prototype

```
absl::StatusCode absl::Status::code() const
```

Комментарий исходника

```
Status::code()

Returns the canonical error code of type `absl::StatusCode` of this status.
```

<a id="sym-2031163"></a>

## absl::Status::raw_code

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 492 · prototype

```
int absl::Status::raw_code() const
```

Комментарий исходника

```
Status::raw_code()

Returns a raw (canonical) error code corresponding to the enum value of
`google.rpc.Code` definitions within
https://github.com/googleapis/googleapis/blob/master/google/rpc/code.proto.
These values could be out of the range of canonical `absl::StatusCode`
enum values.

NOTE: This function should only be called when converting to an associated
wire format. Use `Status::code()` for error handling.
```

<a id="sym-2031164"></a>

## absl::Status::message

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 500 · prototype

```
absl::string_view absl::Status::message() const
```

[Разбор связанной реализации](symbols-2032.md#sym-2031235)

Комментарий исходника

```
Status::message()

Returns the error message associated with this error code, if available.
Note that this message rarely describes the error code.  It is not unusual
for the error message to be the empty string. As a result, prefer
`operator<<` or `Status::ToString()` for debug logging.
```

<a id="sym-2031165"></a>

## absl::Status::ToString

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 516 · prototype

```
std::string absl::Status::ToString(StatusToStringMode mode=StatusToStringMode::kDefault) const
```

[Разбор связанной реализации](symbols-2032.md#sym-2031238)

Комментарий исходника

```
Status::ToString()

Returns a string based on the `mode`. By default, it returns combination of
the error code name, the message and any associated payload messages. This
string is designed simply to be human readable and its exact format should
not be load bearing. Do not depend on the exact format of the result of
`ToString()` which is subject to change.

The printed code name and the message are generally substrings of the
result, and the payloads to be printed use the status payload printer
mechanism (which is internal).
```

<a id="sym-2031166"></a>

## absl::Status::IgnoreError

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 524 · prototype

```
void absl::Status::IgnoreError() const
```

[Разбор связанной реализации](symbols-2032.md#sym-2031239)

Комментарий исходника

```
Status::IgnoreError()

Ignores any errors. This method does nothing except potentially suppress
complaints from any tools that are checking that errors are not dropped on
the floor.
```

<a id="sym-2031167"></a>

## absl::Status::GetPayload

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 568 · prototype

```
absl::optional<absl::Cord> absl::Status::GetPayload(absl::string_view type_url) const
```

Комментарий исходника

```
Status::GetPayload()

Gets the payload of a status given its unique `type_url` key, if present.
```

<a id="sym-2031168"></a>

## absl::Status::SetPayload

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 576 · prototype

```
void absl::Status::SetPayload(absl::string_view type_url,absl::Cord payload)
```

Комментарий исходника

```
Status::SetPayload()

Sets the payload for a non-ok status using a `type_url` key, overwriting
any existing payload for that `type_url`.

NOTE: This function does nothing if the Status is ok.
```

<a id="sym-2031169"></a>

## absl::Status::ErasePayload

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 582 · prototype

```
bool absl::Status::ErasePayload(absl::string_view type_url)
```

Комментарий исходника

```
Status::ErasePayload()

Erases the payload corresponding to the `type_url` key.  Returns `true` if
the payload was present.
```

<a id="sym-2031170"></a>

## absl::Status::ForEachPayload

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 594 · prototype

```
void absl::Status::ForEachPayload(absl::FunctionRef<void (absl::string_view,const absl::Cord &)> visitor) const
```

Комментарий исходника

```
Status::ForEachPayload()

Iterates over the stored payloads and calls the
`visitor(type_key, payload)` callable for each one.

NOTE: The order of calls to `visitor()` is not specified and may change at
any time.

NOTE: Any mutation on the same 'absl::Status' object during visitation is
forbidden and could result in undefined behavior.
```

<a id="sym-2031171"></a>

## absl::Status::Status

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 603 · prototype

```
absl::Status::Status(absl::StatusCode code)
```

[Разбор связанной реализации](symbols-2032.md#sym-2031226)

Комментарий исходника

```
Creates a status in the canonical error space with the specified
code, and an empty error message.
```

<a id="sym-2031172"></a>

## absl::Status::UnrefNonInlined

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 605 · prototype

```
void absl::Status::UnrefNonInlined(uintptr_t rep)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 878](symbols-2032.md#sym-2031251)

<a id="sym-2031173"></a>

## absl::Status::Ref

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 606 · prototype

```
void absl::Status::Ref(uintptr_t rep)
```

[Разбор связанной реализации](symbols-2032.md#sym-2031250)

<a id="sym-2031174"></a>

## absl::Status::Unref

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 607 · prototype

```
void absl::Status::Unref(uintptr_t rep)
```

[Разбор связанной реализации](symbols-2032.md#sym-2031251)

<a id="sym-2031175"></a>

## absl::Status::PrepareToModify

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 611 · prototype

```
void absl::Status::PrepareToModify()
```

Комментарий исходника

```
REQUIRES: !ok()
Ensures rep_ is not shared with any other Status.
```

<a id="sym-2031176"></a>

## absl::Status::GetPayloads

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 613 · prototype

```
const status_internal::Payloads * absl::Status::GetPayloads() const
```

[Разбор связанной реализации](symbols-2032.md#sym-2031241)

<a id="sym-2031177"></a>

## absl::Status::GetPayloads

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 614 · prototype

```
status_internal::Payloads * absl::Status::GetPayloads()
```

[Разбор связанной реализации](symbols-2032.md#sym-2031242)

<a id="sym-2031178"></a>

## absl::Status::EqualsSlow

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 616 · prototype

```
bool absl::Status::EqualsSlow(const absl::Status & a,const absl::Status & b)
```

Реализация для этой записи пока не установлена.

<a id="sym-2031179"></a>

## absl::Status::EmptyString

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 622 · prototype

```
const std::string * absl::Status::EmptyString()
```

Реализация для этой записи пока не установлена.

<a id="sym-2031180"></a>

## absl::Status::MovedFromString

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 623 · prototype

```
const std::string * absl::Status::MovedFromString()
```

Реализация для этой записи пока не установлена.

<a id="sym-2031181"></a>

## absl::Status::IsInlined

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 627 · prototype

```
bool absl::Status::IsInlined(uintptr_t rep)
```

[Разбор связанной реализации](symbols-2032.md#sym-2031243)

Комментарий исходника

```
Returns whether rep contains an inlined representation.
See rep_ for details.
```

<a id="sym-2031182"></a>

## absl::Status::IsMovedFrom

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 631 · prototype

```
bool absl::Status::IsMovedFrom(uintptr_t rep)
```

[Разбор связанной реализации](symbols-2032.md#sym-2031244)

Комментарий исходника

```
Indicates whether this Status was the rhs of a move operation. See rep_
for details.
```

<a id="sym-2031183"></a>

## absl::Status::MovedFromRep

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 632 · prototype

```
uintptr_t absl::Status::MovedFromRep()
```

[Разбор связанной реализации](symbols-2032.md#sym-2031245)

<a id="sym-2031184"></a>

## absl::Status::CodeToInlinedRep

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 636 · prototype

```
uintptr_t absl::Status::CodeToInlinedRep(absl::StatusCode code)
```

[Разбор связанной реализации](symbols-2032.md#sym-2031246)

Комментарий исходника

```
Convert between error::Code and the inlined uintptr_t representation used
by rep_. See rep_ for details.
```

<a id="sym-2031185"></a>

## absl::Status::InlinedRepToCode

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 637 · prototype

```
absl::StatusCode absl::Status::InlinedRepToCode(uintptr_t rep)
```

[Разбор связанной реализации](symbols-2032.md#sym-2031247)

<a id="sym-2031186"></a>

## absl::Status::PointerToRep

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 641 · prototype

```
uintptr_t absl::Status::PointerToRep(status_internal::StatusRep * r)
```

[Разбор связанной реализации](symbols-2032.md#sym-2031249)

Комментарий исходника

```
Converts between StatusRep* and the external uintptr_t representation used
by rep_. See rep_ for details.
```

<a id="sym-2031187"></a>

## absl::Status::RepToPointer

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 642 · prototype

```
status_internal::StatusRep * absl::Status::RepToPointer(uintptr_t r)
```

[Разбор связанной реализации](symbols-2032.md#sym-2031248)

<a id="sym-2031188"></a>

## absl::Status::ToStringSlow

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 644 · prototype

```
std::string absl::Status::ToStringSlow(StatusToStringMode mode) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2031189"></a>

## absl::OkStatus

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 661 · prototype

```
Status absl::OkStatus()
```

[Разбор связанной реализации](symbols-2032.md#sym-2031252)

Комментарий исходника

```
OkStatus()

Returns an OK status, equivalent to a default constructed instance. Prefer
usage of `absl::OkStatus()` when constructing such an OK status.
```

<a id="sym-2031190"></a>

## absl::operator <<

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 666 · prototype

```
std::ostream & absl::operator <<(std::ostream & os,const Status & x)
```

Комментарий исходника

```
operator<<()

Prints a human-readable representation of `x` to `os`.
```

<a id="sym-2031191"></a>

## absl::IsAborted

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 687 · prototype

```
ABSL_MUST_USE_RESULT bool absl::IsAborted(const Status & status)
```

Комментарий исходника

```
IsAborted()
IsAlreadyExists()
IsCancelled()
IsDataLoss()
IsDeadlineExceeded()
IsFailedPrecondition()
IsInternal()
IsInvalidArgument()
IsNotFound()
IsOutOfRange()
IsPermissionDenied()
IsResourceExhausted()
IsUnauthenticated()
IsUnavailable()
IsUnimplemented()
IsUnknown()

These convenience functions return `true` if a given status matches the
`absl::StatusCode` error code of its associated function.
```

<a id="sym-2031192"></a>

## absl::IsAlreadyExists

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 688 · prototype

```
ABSL_MUST_USE_RESULT bool absl::IsAlreadyExists(const Status & status)
```

Реализация для этой записи пока не установлена.

<a id="sym-2031193"></a>

## absl::IsCancelled

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 689 · prototype

```
ABSL_MUST_USE_RESULT bool absl::IsCancelled(const Status & status)
```

Реализация для этой записи пока не установлена.

<a id="sym-2031194"></a>

## absl::IsDataLoss

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 690 · prototype

```
ABSL_MUST_USE_RESULT bool absl::IsDataLoss(const Status & status)
```

Реализация для этой записи пока не установлена.

<a id="sym-2031195"></a>

## absl::IsDeadlineExceeded

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 691 · prototype

```
ABSL_MUST_USE_RESULT bool absl::IsDeadlineExceeded(const Status & status)
```

Реализация для этой записи пока не установлена.

<a id="sym-2031196"></a>

## absl::IsFailedPrecondition

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 692 · prototype

```
ABSL_MUST_USE_RESULT bool absl::IsFailedPrecondition(const Status & status)
```

Реализация для этой записи пока не установлена.

<a id="sym-2031197"></a>

## absl::IsInternal

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 693 · prototype

```
ABSL_MUST_USE_RESULT bool absl::IsInternal(const Status & status)
```

Реализация для этой записи пока не установлена.

<a id="sym-2031198"></a>

## absl::IsInvalidArgument

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 694 · prototype

```
ABSL_MUST_USE_RESULT bool absl::IsInvalidArgument(const Status & status)
```

Реализация для этой записи пока не установлена.

<a id="sym-2031199"></a>

## absl::IsNotFound

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 695 · prototype

```
ABSL_MUST_USE_RESULT bool absl::IsNotFound(const Status & status)
```

Реализация для этой записи пока не установлена.

<a id="sym-2031200"></a>

## absl::IsOutOfRange

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 696 · prototype

```
ABSL_MUST_USE_RESULT bool absl::IsOutOfRange(const Status & status)
```

Реализация для этой записи пока не установлена.

<a id="sym-2031201"></a>

## absl::IsPermissionDenied

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 697 · prototype

```
ABSL_MUST_USE_RESULT bool absl::IsPermissionDenied(const Status & status)
```

Реализация для этой записи пока не установлена.

<a id="sym-2031202"></a>

## absl::IsResourceExhausted

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 698 · prototype

```
ABSL_MUST_USE_RESULT bool absl::IsResourceExhausted(const Status & status)
```

Реализация для этой записи пока не установлена.

<a id="sym-2031203"></a>

## absl::IsUnauthenticated

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 699 · prototype

```
ABSL_MUST_USE_RESULT bool absl::IsUnauthenticated(const Status & status)
```

Реализация для этой записи пока не установлена.

<a id="sym-2031204"></a>

## absl::IsUnavailable

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 700 · prototype

```
ABSL_MUST_USE_RESULT bool absl::IsUnavailable(const Status & status)
```

Реализация для этой записи пока не установлена.

<a id="sym-2031205"></a>

## absl::IsUnimplemented

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 701 · prototype

```
ABSL_MUST_USE_RESULT bool absl::IsUnimplemented(const Status & status)
```

Реализация для этой записи пока не установлена.

<a id="sym-2031206"></a>

## absl::IsUnknown

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 702 · prototype

```
ABSL_MUST_USE_RESULT bool absl::IsUnknown(const Status & status)
```

Реализация для этой записи пока не установлена.

<a id="sym-2031207"></a>

## absl::AbortedError

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 724 · prototype

```
Status absl::AbortedError(absl::string_view message)
```

Комментарий исходника

```
AbortedError()
AlreadyExistsError()
CancelledError()
DataLossError()
DeadlineExceededError()
FailedPreconditionError()
InternalError()
InvalidArgumentError()
NotFoundError()
OutOfRangeError()
PermissionDeniedError()
ResourceExhaustedError()
UnauthenticatedError()
UnavailableError()
UnimplementedError()
UnknownError()

These convenience functions create an `absl::Status` object with an error
code as indicated by the associated function name, using the error message
passed in `message`.
```

<a id="sym-2031208"></a>

## absl::AlreadyExistsError

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 725 · prototype

```
Status absl::AlreadyExistsError(absl::string_view message)
```

Реализация для этой записи пока не установлена.

<a id="sym-2031209"></a>

## absl::CancelledError

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 726 · prototype

```
Status absl::CancelledError(absl::string_view message)
```

Реализация для этой записи пока не установлена.

<a id="sym-2031210"></a>

## absl::DataLossError

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 727 · prototype

```
Status absl::DataLossError(absl::string_view message)
```

Реализация для этой записи пока не установлена.

<a id="sym-2031211"></a>

## absl::DeadlineExceededError

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 728 · prototype

```
Status absl::DeadlineExceededError(absl::string_view message)
```

Реализация для этой записи пока не установлена.

<a id="sym-2031212"></a>

## absl::FailedPreconditionError

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 729 · prototype

```
Status absl::FailedPreconditionError(absl::string_view message)
```

Реализация для этой записи пока не установлена.

<a id="sym-2031213"></a>

## absl::InternalError

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 730 · prototype

```
Status absl::InternalError(absl::string_view message)
```

Реализация для этой записи пока не установлена.

<a id="sym-2031214"></a>

## absl::InvalidArgumentError

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 731 · prototype

```
Status absl::InvalidArgumentError(absl::string_view message)
```

Реализация для этой записи пока не установлена.

<a id="sym-2031215"></a>

## absl::NotFoundError

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 732 · prototype

```
Status absl::NotFoundError(absl::string_view message)
```

Реализация для этой записи пока не установлена.

<a id="sym-2031216"></a>

## absl::OutOfRangeError

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 733 · prototype

```
Status absl::OutOfRangeError(absl::string_view message)
```

Реализация для этой записи пока не установлена.

<a id="sym-2031217"></a>

## absl::PermissionDeniedError

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 734 · prototype

```
Status absl::PermissionDeniedError(absl::string_view message)
```

Реализация для этой записи пока не установлена.

<a id="sym-2031218"></a>

## absl::ResourceExhaustedError

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 735 · prototype

```
Status absl::ResourceExhaustedError(absl::string_view message)
```

Реализация для этой записи пока не установлена.

<a id="sym-2031219"></a>

## absl::UnauthenticatedError

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 736 · prototype

```
Status absl::UnauthenticatedError(absl::string_view message)
```

Реализация для этой записи пока не установлена.

<a id="sym-2031220"></a>

## absl::UnavailableError

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 737 · prototype

```
Status absl::UnavailableError(absl::string_view message)
```

Реализация для этой записи пока не установлена.

<a id="sym-2031221"></a>

## absl::UnimplementedError

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 738 · prototype

```
Status absl::UnimplementedError(absl::string_view message)
```

Реализация для этой записи пока не установлена.

<a id="sym-2031222"></a>

## absl::UnknownError

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 739 · prototype

```
Status absl::UnknownError(absl::string_view message)
```

Реализация для этой записи пока не установлена.

<a id="sym-2031223"></a>

## absl::ErrnoToStatusCode

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 746 · prototype

```
absl::StatusCode absl::ErrnoToStatusCode(int error_number)
```

Комментарий исходника

```
ErrnoToStatusCode()

Returns the StatusCode for `error_number`, which should be an `errno` value.
See https://en.cppreference.com/w/cpp/error/errno_macros and similar
references.
```

<a id="sym-2031224"></a>

## absl::ErrnoToStatus

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 752 · prototype

```
Status absl::ErrnoToStatus(int error_number,absl::string_view message)
```

Комментарий исходника

```
ErrnoToStatus()

Convenience function that creates a `absl::Status` using an `error_number`,
which should be an `errno` value.
```

<a id="sym-2031225"></a>

## absl::Status::Status

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 758 · function

```
absl::Status::Status()
```

AST · строки 758–758

```
758 Инициализирует — : rep_(CodeToInlinedRep(absl::StatusCode::kOk))
758 Пустое тело функции.
```

<a id="sym-2031226"></a>

## absl::Status::Status

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 760 · function

```
absl::Status::Status(absl::StatusCode code)
```

AST · строки 760–760

```
760 Инициализирует — : rep_(CodeToInlinedRep(code))
760 Пустое тело функции.
```

<a id="sym-2031227"></a>

## absl::Status::Status

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 762 · function

```
absl::Status::Status(const Status & x)
```

AST · строки 762–762

```
762 Инициализирует — : rep_(x.rep_)
762 Вызывает Ref(rep_)
```

<a id="sym-2031228"></a>

## absl::Status::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 764 · function

```
Status & absl::Status::operator =(const Status & x)
```

Границы Ctags · строки 764–772

```
765 Объявляет — uintptr_t old_rep = rep_;
766 Если (x.rep_ != old_rep)
767   Вызывает Ref(x.rep_)
768   Записывает в rep_ значение x.rep_
769   Вызывает Unref(old_rep)
771 Возвращает *this
```

<a id="sym-2031229"></a>

## absl::Status::Status

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 774 · function

```
absl::Status::Status(Status && x)
```

AST · строки 774–776

```
774 Инициализирует — : rep_(x.rep_)
775 Записывает в x.rep_ значение MovedFromRep()
```

<a id="sym-2031230"></a>

## absl::Status::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 778 · function

```
Status & absl::Status::operator =(Status && x)
```

Границы Ctags · строки 778–786

```
779 Объявляет — uintptr_t old_rep = rep_;
780 Если (x.rep_ != old_rep)
781   Записывает в rep_ значение x.rep_
782   Записывает в x.rep_ значение MovedFromRep()
783   Вызывает Unref(old_rep)
785 Возвращает *this
```

<a id="sym-2031231"></a>

## absl::Status::Update

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 788 · function

```
void absl::Status::Update(const Status & new_status)
```

AST · строки 788–792

```
789 Если (ok())
790   Записывает в *this значение new_status
```

<a id="sym-2031232"></a>

## absl::Status::Update

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 794 · function

```
void absl::Status::Update(Status && new_status)
```

AST · строки 794–798

```
795 Если (ok())
796   Записывает в *this значение std::move(new_status)
```

<a id="sym-2031233"></a>

## absl::Status::~Status

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 800 · function

```
absl::Status::~Status()
```

Передаёт управление Unref с аргументами rep_. Сам вызов записан как отдельная инструкция.

AST · строки 800–800

```
800 Вызывает Unref(rep_)
```

<a id="sym-2031234"></a>

## absl::Status::ok

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 802 · function

```
bool absl::Status::ok() const
```

AST · строки 802–804

```
803 Возвращает rep_ == CodeToInlinedRep(absl::StatusCode::kOk)
```

<a id="sym-2031235"></a>

## absl::Status::message

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 806 · function

```
absl::string_view absl::Status::message() const
```

AST · строки 806–811

```
807 Возвращает !IsInlined(rep_) ? RepToPointer(rep_)->message : (IsMovedFrom(rep_) ? absl::string_view(kMovedFromString) : absl::string_view())
```

<a id="sym-2031236"></a>

## absl::operator ==

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 813 · function

```
bool absl::operator ==(const Status & lhs,const Status & rhs)
```

AST · строки 813–815

```
814 Возвращает lhs.rep_ == rhs.rep_ || Status::EqualsSlow(lhs, rhs)
```

<a id="sym-2031237"></a>

## absl::operator !=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 817 · function

```
bool absl::operator !=(const Status & lhs,const Status & rhs)
```

AST · строки 817–819

```
818 Возвращает !(lhs == rhs)
```

<a id="sym-2031238"></a>

## absl::Status::ToString

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 821 · function

```
std::string absl::Status::ToString(StatusToStringMode mode) const
```

AST · строки 821–823

```
822 Возвращает ok() ? "OK" : ToStringSlow(mode)
```

<a id="sym-2031239"></a>

## absl::Status::IgnoreError

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 825 · function

```
void absl::Status::IgnoreError() const
```

AST · строки 825–827

```
825 Пустое тело функции.
```

<a id="sym-2031240"></a>

## absl::swap

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 829 · function

```
void absl::swap(absl::Status & a,absl::Status & b)
```

AST · строки 829–832

```
830 Объявляет — using std::swap;
831 Вызывает swap(a.rep_, b.rep_)
```

<a id="sym-2031241"></a>

## absl::Status::GetPayloads

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 834 · function

```
const status_internal::Payloads * absl::Status::GetPayloads() const
```

AST · строки 834–836

```
835 Возвращает IsInlined(rep_) ? nullptr : RepToPointer(rep_)->payloads.get()
```

<a id="sym-2031242"></a>

## absl::Status::GetPayloads

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 838 · function

```
status_internal::Payloads * absl::Status::GetPayloads()
```

AST · строки 838–840

```
839 Возвращает IsInlined(rep_) ? nullptr : RepToPointer(rep_)->payloads.get()
```

<a id="sym-2031243"></a>

## absl::Status::IsInlined

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 842 · function

```
bool absl::Status::IsInlined(uintptr_t rep)
```

AST · строки 842–842

```
842 Возвращает (rep & 1) == 0
```

<a id="sym-2031244"></a>

## absl::Status::IsMovedFrom

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 844 · function

```
bool absl::Status::IsMovedFrom(uintptr_t rep)
```

AST · строки 844–846

```
845 Возвращает IsInlined(rep) && (rep & 2) != 0
```

<a id="sym-2031245"></a>

## absl::Status::MovedFromRep

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 848 · function

```
uintptr_t absl::Status::MovedFromRep()
```

AST · строки 848–850

```
849 Возвращает CodeToInlinedRep(absl::StatusCode::kInternal) | 2
```

<a id="sym-2031246"></a>

## absl::Status::CodeToInlinedRep

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 852 · function

```
uintptr_t absl::Status::CodeToInlinedRep(absl::StatusCode code)
```

AST · строки 852–854

```
853 Возвращает static_cast<uintptr_t>(code) << 2
```

<a id="sym-2031247"></a>

## absl::Status::InlinedRepToCode

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 856 · function

```
absl::StatusCode absl::Status::InlinedRepToCode(uintptr_t rep)
```

AST · строки 856–859

```
857 Вызывает assert(IsInlined(rep))
858 Возвращает static_cast<absl::StatusCode>(rep >> 2)
```

<a id="sym-2031248"></a>

## absl::Status::RepToPointer

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 861 · function

```
status_internal::StatusRep * absl::Status::RepToPointer(uintptr_t rep)
```

AST · строки 861–864

```
862 Вызывает assert(!IsInlined(rep))
863 Возвращает reinterpret_cast<status_internal::StatusRep*>(rep - 1)
```

<a id="sym-2031249"></a>

## absl::Status::PointerToRep

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 866 · function

```
uintptr_t absl::Status::PointerToRep(status_internal::StatusRep * rep)
```

AST · строки 866–868

```
867 Возвращает reinterpret_cast<uintptr_t>(rep) + 1
```

<a id="sym-2031250"></a>

## absl::Status::Ref

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 870 · function

```
void absl::Status::Ref(uintptr_t rep)
```

AST · строки 870–874

```
871 Если (!IsInlined(rep))
872   Вызывает RepToPointer(rep)->ref.fetch_add(1, std::memory_order_relaxed)
```

<a id="sym-2031251"></a>

## absl::Status::Unref

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 876 · function

```
void absl::Status::Unref(uintptr_t rep)
```

AST · строки 876–880

```
877 Если (!IsInlined(rep))
878   Вызывает UnrefNonInlined(rep)
```

<a id="sym-2031252"></a>

## absl::OkStatus

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 882 · function

```
Status absl::OkStatus()
```

Возвращает результат Status без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 882–882

```
882 Возвращает Status()
```

<a id="sym-2031253"></a>

## absl::CancelledError

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status.h, строка 887 · function

```
Status absl::CancelledError()
```

Возвращает результат Status с аргументами absl::StatusCode::kCancelled. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 887–887

```
887 Возвращает Status(absl::StatusCode::kCancelled)
```

<a id="sym-2031254"></a>

## absl::status_internal::SetStatusPayloadPrinter

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status_payload_printer.h, строка 42 · prototype

```
void absl::status_internal::SetStatusPayloadPrinter(StatusPayloadPrinter)
```

Комментарий исходника

```
Sets the global payload printer. Only one printer should be set per process.
If multiple printers are set, it's undefined which one will be used.
```

<a id="sym-2031255"></a>

## absl::status_internal::GetStatusPayloadPrinter

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/status_payload_printer.h, строка 45 · prototype

```
StatusPayloadPrinter absl::status_internal::GetStatusPayloadPrinter()
```

Комментарий исходника

```
Returns the global payload printer if previously set, otherwise `nullptr`.
```

<a id="sym-2031256"></a>

## absl::BadStatusOrAccess::BadStatusOrAccess

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/statusor.h, строка 75 · prototype

```
absl::BadStatusOrAccess::BadStatusOrAccess(absl::Status status)
```

Реализация для этой записи пока не установлена.

<a id="sym-2031257"></a>

## absl::BadStatusOrAccess::~BadStatusOrAccess

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/statusor.h, строка 76 · prototype

```
absl::BadStatusOrAccess::~BadStatusOrAccess()
```

Явное объявление · строки 76–76

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2031258"></a>

## absl::BadStatusOrAccess::BadStatusOrAccess

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/statusor.h, строка 78 · prototype

```
absl::BadStatusOrAccess::BadStatusOrAccess(const BadStatusOrAccess & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-2031259"></a>

## absl::BadStatusOrAccess::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/statusor.h, строка 79 · prototype

```
BadStatusOrAccess & absl::BadStatusOrAccess::operator =(const BadStatusOrAccess & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-2031260"></a>

## absl::BadStatusOrAccess::BadStatusOrAccess

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/statusor.h, строка 80 · prototype

```
absl::BadStatusOrAccess::BadStatusOrAccess(BadStatusOrAccess && other)
```

Вхождение вызова · строки 80–80

```
80 В теле другой функции вызывается BadStatusOrAccess(BadStatusOrAccess&& other). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2031261"></a>

## absl::BadStatusOrAccess::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/statusor.h, строка 81 · prototype

```
BadStatusOrAccess & absl::BadStatusOrAccess::operator =(BadStatusOrAccess && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-2031262"></a>

## absl::BadStatusOrAccess::what

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/statusor.h, строка 91 · prototype

```
const char * absl::BadStatusOrAccess::what() const
```

Комментарий исходника

```
BadStatusOrAccess::what()

Returns the associated explanatory string of the `absl::StatusOr<T>`
object's error code. This function contains information about the failing
status, but its exact formatting may change and should not be depended on.

The pointer of this string is guaranteed to be valid until any non-const
function is invoked on the exception object.
```

<a id="sym-2031263"></a>

## absl::BadStatusOrAccess::status

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/statusor.h, строка 97 · prototype

```
const absl::Status & absl::BadStatusOrAccess::status() const
```

Комментарий исходника

```
BadStatusOrAccess::status()

Returns the associated `absl::Status` of the `absl::StatusOr<T>` object's
error.
```

<a id="sym-2031264"></a>

## absl::BadStatusOrAccess::InitWhat

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/statusor.h, строка 100 · prototype

```
void absl::BadStatusOrAccess::InitWhat() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2031265"></a>

## absl::StatusOr::StatusOr

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/statusor.h, строка 212 · prototype

```
absl::StatusOr::StatusOr()
```

[Разбор связанной реализации](symbols-2032.md#sym-2031306)

Комментарий исходника

```
Constructs a new `absl::StatusOr` with an `absl::StatusCode::kUnknown`
status. This constructor is marked 'explicit' to prevent usages in return
values such as 'return {};', under the misconception that
`absl::StatusOr<std::vector<int>>` will be initialized with an empty
vector, instead of an `absl::StatusCode::kUnknown` error code.
```

<a id="sym-2031266"></a>

## absl::StatusOr::StatusOr

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/statusor.h, строка 215 · prototype

```
absl::StatusOr::StatusOr(const StatusOr &)
```

Явное объявление · строки 215–215

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2031267"></a>

## absl::StatusOr::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/statusor.h, строка 218 · prototype

```
StatusOr & absl::StatusOr::operator =(const StatusOr &)
```

Явное объявление · строки 218–218

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2031268"></a>

## absl::StatusOr::StatusOr

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/statusor.h, строка 221 · prototype

```
absl::StatusOr::StatusOr(StatusOr &&)
```

Явное объявление · строки 221–221

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2031269"></a>

## absl::StatusOr::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/statusor.h, строка 224 · prototype

```
StatusOr & absl::StatusOr::operator =(StatusOr &&)
```

Явное объявление · строки 224–224

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2031270"></a>

## absl::StatusOr::StatusOr

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/statusor.h, строка 245 · function

```
absl::StatusOr::StatusOr(const StatusOr<U> & other)
```

AST · строки 245–246

```
246 Инициализирует — : Base(static_cast<const typename StatusOr<U>::Base&>(other))
246 Пустое тело функции.
```

<a id="sym-2031271"></a>

## absl::StatusOr::StatusOr

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/statusor.h, строка 258 · function

```
absl::StatusOr::StatusOr(const StatusOr<U> & other)
```

AST · строки 258–259

```
259 Инициализирует — : Base(static_cast<const typename StatusOr<U>::Base&>(other))
259 Пустое тело функции.
```

<a id="sym-2031272"></a>

## absl::StatusOr::StatusOr

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/statusor.h, строка 271 · function

```
absl::StatusOr::StatusOr(StatusOr<U> && other)
```

AST · строки 271–272

```
272 Инициализирует — : Base(static_cast<typename StatusOr<U>::Base&&>(other))
272 Пустое тело функции.
```

<a id="sym-2031273"></a>

## absl::StatusOr::StatusOr

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/statusor.h, строка 283 · function

```
absl::StatusOr::StatusOr(StatusOr<U> && other)
```

AST · строки 283–284

```
284 Инициализирует — : Base(static_cast<typename StatusOr<U>::Base&&>(other))
284 Пустое тело функции.
```

<a id="sym-2031274"></a>

## absl::StatusOr::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/statusor.h, строка 317 · function

```
StatusOr & absl::StatusOr::operator =(const StatusOr<U> & other)
```

Границы Ctags · строки 317–320

```
318 Вызывает this->Assign(other)
319 Возвращает *this
```

<a id="sym-2031275"></a>

## absl::StatusOr::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/statusor.h, строка 332 · function

```
StatusOr & absl::StatusOr::operator =(StatusOr<U> && other)
```

Границы Ctags · строки 332–335

```
333 Вызывает this->Assign(std::move(other))
334 Возвращает *this
```

<a id="sym-2031276"></a>

## absl::StatusOr::StatusOr

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/statusor.h, строка 360 · function

```
absl::StatusOr::StatusOr(U && v)
```

AST · строки 360–360

```
360 Инициализирует — : Base(std::forward<U>(v))
360 Пустое тело функции.
```

<a id="sym-2031277"></a>

## absl::StatusOr::StatusOr

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/statusor.h, строка 374 · function

```
absl::StatusOr::StatusOr(U && v)
```

AST · строки 374–374

```
374 Инициализирует — : Base(std::forward<U>(v))
374 Пустое тело функции.
```

<a id="sym-2031278"></a>

## absl::StatusOr::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/statusor.h, строка 388 · function

```
StatusOr & absl::StatusOr::operator =(U && v)
```

Границы Ctags · строки 388–391

```
389 Вызывает this->AssignStatus(std::forward<U>(v))
390 Возвращает *this
```

<a id="sym-2031279"></a>

## absl::StatusOr::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/statusor.h, строка 420 · function

```
StatusOr & absl::StatusOr::operator =(U && v)
```

Границы Ctags · строки 420–423

```
421 Вызывает this->Assign(std::forward<U>(v))
422 Возвращает *this
```

<a id="sym-2031280"></a>

## absl::StatusOr::StatusOr

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/statusor.h, строка 428 · prototype

```
absl::StatusOr::StatusOr(absl::in_place_t,Args &&...args)
```

[Разбор связанной реализации](symbols-2032.md#sym-2031309)

Комментарий исходника

```
Constructs the inner value `T` in-place using the provided args, using the
`T(args...)` constructor.
```

<a id="sym-2031281"></a>

## absl::StatusOr::StatusOr

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/statusor.h, строка 430 · prototype

```
absl::StatusOr::StatusOr(absl::in_place_t,std::initializer_list<U> ilist,Args &&...args)
```

[Разбор связанной реализации](symbols-2032.md#sym-2031310)

<a id="sym-2031282"></a>

## absl::StatusOr::StatusOr

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/statusor.h, строка 455 · function

```
absl::StatusOr::StatusOr(U && u)
```

AST · строки 455–456

```
456 Инициализирует — : StatusOr(absl::in_place, std::forward<U>(u))
456 Пустое тело функции.
```

<a id="sym-2031283"></a>

## absl::StatusOr::StatusOr

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/statusor.h, строка 474 · function

```
absl::StatusOr::StatusOr(U && u)
```

AST · строки 474–475

```
475 Инициализирует — : StatusOr(absl::in_place, std::forward<U>(u))
475 Пустое тело функции.
```

<a id="sym-2031284"></a>

## absl::StatusOr::ok

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/statusor.h, строка 491 · function

```
ABSL_MUST_USE_RESULT bool absl::StatusOr::ok() const
```

Возвращает результат this->status_.ok без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 491–491

```
491 Возвращает this->status_.ok()
```

<a id="sym-2031285"></a>

## absl::StatusOr::status

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/statusor.h, строка 498 · prototype

```
const Status & absl::StatusOr::status() const
```

[Разбор связанной реализации](symbols-2032.md#sym-2031311)

Комментарий исходника

```
StatusOr<T>::status()

Returns a reference to the current `absl::Status` contained within the
`absl::StatusOr<T>`. If `absl::StatusOr<T>` contains a `T`, then this
function returns `absl::OkStatus()`.
```

<a id="sym-2031286"></a>

## absl::StatusOr::status

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/statusor.h, строка 499 · prototype

```
Status absl::StatusOr::status()
```

[Разбор связанной реализации](symbols-2032.md#sym-2031312)

<a id="sym-2031287"></a>

## absl::StatusOr::value

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/statusor.h, строка 527 · prototype

```
const T & absl::StatusOr::value() const
```

[Разбор связанной реализации](symbols-2032.md#sym-2031313)

Комментарий исходника

```
StatusOr<T>::value()

Returns a reference to the held value if `this->ok()`. Otherwise, throws
`absl::BadStatusOrAccess` if exceptions are enabled, or is guaranteed to
terminate the process if exceptions are disabled.

If you have already checked the status using `this->ok()`, you probably
want to use `operator*()` or `operator->()` to access the value instead of
`value`.

Note: for value types that are cheap to copy, prefer simple code:

T value = statusor.value();

Otherwise, if the value type is expensive to copy, but can be left
in the StatusOr, simply assign to a reference:

T& value = statusor.value();  // or `const T&`

Otherwise, if the value type supports an efficient move, it can be
used as follows:

T value = std::move(statusor).value();

The `std::move` on statusor instead of on the whole expression enables
warnings about possible uses of the statusor object after the move.
```

<a id="sym-2031288"></a>

## absl::StatusOr::value

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/statusor.h, строка 528 · prototype

```
T & absl::StatusOr::value()
```

[Разбор связанной реализации](symbols-2032.md#sym-2031314)

<a id="sym-2031289"></a>

## absl::StatusOr::value

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/statusor.h, строка 529 · prototype

```
const T && absl::StatusOr::value() const
```

[Разбор связанной реализации](symbols-2032.md#sym-2031315)

<a id="sym-2031290"></a>

## absl::StatusOr::value

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/statusor.h, строка 530 · prototype

```
T && absl::StatusOr::value()
```

[Разбор связанной реализации](symbols-2032.md#sym-2031316)

<a id="sym-2031291"></a>

## absl::StatusOr::operator *

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/statusor.h, строка 542 · prototype

```
const T & absl::StatusOr::operator *() const
```

[Разбор связанной реализации](symbols-2032.md#sym-2031317)

Комментарий исходника

```
StatusOr<T>:: operator*()

Returns a reference to the current value.

REQUIRES: `this->ok() == true`, otherwise the behavior is undefined.

Use `this->ok()` to verify that there is a current value within the
`absl::StatusOr<T>`. Alternatively, see the `value()` member function for a
similar API that guarantees crashing or throwing an exception if there is
no current value.
```

<a id="sym-2031292"></a>

## absl::StatusOr::operator *

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/statusor.h, строка 543 · prototype

```
T & absl::StatusOr::operator *()
```

[Разбор связанной реализации](symbols-2032.md#sym-2031318)

<a id="sym-2031293"></a>

## absl::StatusOr::operator *

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/statusor.h, строка 544 · prototype

```
const T && absl::StatusOr::operator *() const
```

[Разбор связанной реализации](symbols-2032.md#sym-2031319)

<a id="sym-2031294"></a>

## absl::StatusOr::operator *

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/statusor.h, строка 545 · prototype

```
T && absl::StatusOr::operator *()
```

[Разбор связанной реализации](symbols-2032.md#sym-2031320)

<a id="sym-2031295"></a>

## absl::StatusOr::operator ->

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/statusor.h, строка 554 · prototype

```
const T * absl::StatusOr::operator ->() const
```

[Разбор связанной реализации](symbols-2032.md#sym-2031321)

Комментарий исходника

```
StatusOr<T>::operator->()

Returns a pointer to the current value.

REQUIRES: `this->ok() == true`, otherwise the behavior is undefined.

Use `this->ok()` to verify that there is a current value.
```

<a id="sym-2031296"></a>

## absl::StatusOr::operator ->

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/statusor.h, строка 555 · prototype

```
T * absl::StatusOr::operator ->()
```

[Разбор связанной реализации](symbols-2032.md#sym-2031322)

<a id="sym-2031297"></a>

## absl::StatusOr::value_or

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/statusor.h, строка 571 · prototype

```
T absl::StatusOr::value_or(U && default_value) const
```

[Разбор связанной реализации](symbols-2032.md#sym-2031323)

Комментарий исходника

```
StatusOr<T>::value_or()

Returns the current value if `this->ok() == true`. Otherwise constructs a
value using the provided `default_value`.

Unlike `value`, this function returns by value, copying the current value
if necessary. If the value type supports an efficient move, it can be used
as follows:

T value = std::move(statusor).value_or(def);

Unlike with `value`, calling `std::move()` on the result of `value_or` will
still trigger a copy.
```

<a id="sym-2031298"></a>

## absl::StatusOr::value_or

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/statusor.h, строка 573 · prototype

```
T absl::StatusOr::value_or(U && default_value)
```

[Разбор связанной реализации](symbols-2032.md#sym-2031324)

<a id="sym-2031299"></a>

## absl::StatusOr::IgnoreError

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/statusor.h, строка 580 · prototype

```
void absl::StatusOr::IgnoreError() const
```

[Разбор связанной реализации](symbols-2032.md#sym-2031325)

Комментарий исходника

```
StatusOr<T>::IgnoreError()

Ignores any errors. This method does nothing except potentially suppress
complaints from any tools that are checking that errors are not dropped on
the floor.
```

<a id="sym-2031300"></a>

## absl::StatusOr::emplace

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/statusor.h, строка 587 · function

```
T & absl::StatusOr::emplace(Args &&...args)
```

Границы Ctags · строки 587–596

```
588 Если (ok())
589   Вызывает this->Clear()
590   Вызывает this->MakeValue(std::forward<Args>(args)...)
591 Иначе
592   Вызывает this->MakeValue(std::forward<Args>(args)...)
593   Записывает в this->status_ значение absl::OkStatus()
595 Возвращает this->data_
```

<a id="sym-2031301"></a>

## absl::StatusOr::emplace

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/statusor.h, строка 603 · function

```
T & absl::StatusOr::emplace(std::initializer_list<U> ilist,Args &&...args)
```

Границы Ctags · строки 603–612

```
604 Если (ok())
605   Вызывает this->Clear()
606   Вызывает this->MakeValue(ilist, std::forward<Args>(args)...)
607 Иначе
608   Вызывает this->MakeValue(ilist, std::forward<Args>(args)...)
609   Записывает в this->status_ значение absl::OkStatus()
611 Возвращает this->data_
```

<a id="sym-2031302"></a>

## absl::StatusOr::Assign

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/statusor.h, строка 617 · prototype

```
void absl::StatusOr::Assign(const absl::StatusOr<U> & other)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 318](symbols-2032.md#sym-2031274) · [строка 333](symbols-2032.md#sym-2031275) · [строка 421](symbols-2032.md#sym-2031279)

<a id="sym-2031303"></a>

## absl::StatusOr::Assign

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/statusor.h, строка 619 · prototype

```
void absl::StatusOr::Assign(absl::StatusOr<U> && other)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 318](symbols-2032.md#sym-2031274) · [строка 333](symbols-2032.md#sym-2031275) · [строка 421](symbols-2032.md#sym-2031279)

<a id="sym-2031304"></a>

## absl::operator ==

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/statusor.h, строка 626 · function

```
bool absl::operator ==(const StatusOr<T> & lhs,const StatusOr<T> & rhs)
```

AST · строки 626–629

```
627 Если (lhs.ok() && rhs.ok())
627   Возвращает *lhs == *rhs
628 Возвращает lhs.status() == rhs.status()
```

<a id="sym-2031305"></a>

## absl::operator !=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/statusor.h, строка 635 · function

```
bool absl::operator !=(const StatusOr<T> & lhs,const StatusOr<T> & rhs)
```

AST · строки 635–637

```
636 Возвращает !(lhs == rhs)
```

<a id="sym-2031306"></a>

## absl::StatusOr::StatusOr

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/statusor.h, строка 645 · function

```
absl::StatusOr::StatusOr()
```

AST · строки 645–645

```
645 Инициализирует — : Base(Status(absl::StatusCode::kUnknown, ""))
645 Пустое тело функции.
```

<a id="sym-2031307"></a>

## absl::StatusOr::Assign

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/statusor.h, строка 649 · function

```
void absl::StatusOr::Assign(const StatusOr<U> & other)
```

AST · строки 649–655

```
650 Если (other.ok())
651   Вызывает this->Assign(*other)
652 Иначе
653   Вызывает this->AssignStatus(other.status())
```

<a id="sym-2031308"></a>

## absl::StatusOr::Assign

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/statusor.h, строка 659 · function

```
void absl::StatusOr::Assign(StatusOr<U> && other)
```

AST · строки 659–665

```
660 Если (other.ok())
661   Вызывает this->Assign(*std::move(other))
662 Иначе
663   Вызывает this->AssignStatus(std::move(other).status())
```

<a id="sym-2031309"></a>

## absl::StatusOr::StatusOr

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/statusor.h, строка 668 · function

```
absl::StatusOr::StatusOr(absl::in_place_t,Args &&...args)
```

AST · строки 668–669

```
669 Инициализирует — : Base(absl::in_place, std::forward<Args>(args)...)
669 Пустое тело функции.
```

<a id="sym-2031310"></a>

## absl::StatusOr::StatusOr

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/statusor.h, строка 673 · function

```
absl::StatusOr::StatusOr(absl::in_place_t,std::initializer_list<U> ilist,Args &&...args)
```

AST · строки 673–675

```
675 Инициализирует — : Base(absl::in_place, ilist, std::forward<Args>(args)...)
675 Пустое тело функции.
```

<a id="sym-2031311"></a>

## absl::StatusOr::status

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/statusor.h, строка 678 · function

```
const Status & absl::StatusOr::status() const
```

Границы Ctags · строки 678–680

```
679 Возвращает this->status_
```

<a id="sym-2031312"></a>

## absl::StatusOr::status

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/statusor.h, строка 682 · function

```
Status absl::StatusOr::status()
```

AST · строки 682–684

```
683 Возвращает ok() ? OkStatus() : std::move(this->status_)
```

<a id="sym-2031313"></a>

## absl::StatusOr::value

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/statusor.h, строка 687 · function

```
const T & absl::StatusOr::value() const
```

Границы Ctags · строки 687–690

```
688 Если (!this->ok())
688   Вызывает internal_statusor::ThrowBadStatusOrAccess(this->status_)
689 Возвращает this->data_
```

<a id="sym-2031314"></a>

## absl::StatusOr::value

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/statusor.h, строка 693 · function

```
T & absl::StatusOr::value()
```

Границы Ctags · строки 693–696

```
694 Если (!this->ok())
694   Вызывает internal_statusor::ThrowBadStatusOrAccess(this->status_)
695 Возвращает this->data_
```

<a id="sym-2031315"></a>

## absl::StatusOr::value

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/statusor.h, строка 699 · function

```
const T && absl::StatusOr::value() const
```

Границы Ctags · строки 699–704

```
700 Если (!this->ok())
701   Вызывает internal_statusor::ThrowBadStatusOrAccess(std::move(this->status_))
703 Возвращает std::move(this->data_)
```

<a id="sym-2031316"></a>

## absl::StatusOr::value

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/statusor.h, строка 707 · function

```
T && absl::StatusOr::value()
```

Границы Ctags · строки 707–712

```
708 Если (!this->ok())
709   Вызывает internal_statusor::ThrowBadStatusOrAccess(std::move(this->status_))
711 Возвращает std::move(this->data_)
```

<a id="sym-2031317"></a>

## absl::StatusOr::operator *

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/statusor.h, строка 715 · function

```
const T & absl::StatusOr::operator *() const
```

Границы Ctags · строки 715–718

```
716 Вызывает this->EnsureOk()
717 Возвращает this->data_
```

<a id="sym-2031318"></a>

## absl::StatusOr::operator *

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/statusor.h, строка 721 · function

```
T & absl::StatusOr::operator *()
```

Границы Ctags · строки 721–724

```
722 Вызывает this->EnsureOk()
723 Возвращает this->data_
```

<a id="sym-2031319"></a>

## absl::StatusOr::operator *

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/statusor.h, строка 727 · function

```
const T && absl::StatusOr::operator *() const
```

Границы Ctags · строки 727–730

```
728 Вызывает this->EnsureOk()
729 Возвращает std::move(this->data_)
```

<a id="sym-2031320"></a>

## absl::StatusOr::operator *

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/statusor.h, строка 733 · function

```
T && absl::StatusOr::operator *()
```

Границы Ctags · строки 733–736

```
734 Вызывает this->EnsureOk()
735 Возвращает std::move(this->data_)
```

<a id="sym-2031321"></a>

## absl::StatusOr::operator ->

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/statusor.h, строка 739 · function

```
const T * absl::StatusOr::operator ->() const
```

AST · строки 739–742

```
740 Вызывает this->EnsureOk()
741 Возвращает &this->data_
```

<a id="sym-2031322"></a>

## absl::StatusOr::operator ->

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/statusor.h, строка 745 · function

```
T * absl::StatusOr::operator ->()
```

AST · строки 745–748

```
746 Вызывает this->EnsureOk()
747 Возвращает &this->data_
```

<a id="sym-2031323"></a>

## absl::StatusOr::value_or

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/statusor.h, строка 752 · function

```
T absl::StatusOr::value_or(U && default_value) const
```

AST · строки 752–757

```
753 Если (ok())
754   Возвращает this->data_
756 Возвращает std::forward<U>(default_value)
```

<a id="sym-2031324"></a>

## absl::StatusOr::value_or

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/statusor.h, строка 761 · function

```
T absl::StatusOr::value_or(U && default_value)
```

AST · строки 761–766

```
762 Если (ok())
763   Возвращает std::move(this->data_)
765 Возвращает std::forward<U>(default_value)
```

<a id="sym-2031325"></a>

## absl::StatusOr::IgnoreError

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/status/statusor.h, строка 769 · function

```
void absl::StatusOr::IgnoreError() const
```

AST · строки 769–771

```
769 Пустое тело функции.
```

<a id="sym-2031326"></a>

## absl::ascii_isalpha

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/ascii.h, строка 80 · function

```
bool absl::ascii_isalpha(unsigned char c)
```

AST · строки 80–82

```
81 Возвращает (ascii_internal::kPropertyBits[c] & 0x01) != 0
```

<a id="sym-2031327"></a>

## absl::ascii_isalnum

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/ascii.h, строка 87 · function

```
bool absl::ascii_isalnum(unsigned char c)
```

AST · строки 87–89

```
88 Возвращает (ascii_internal::kPropertyBits[c] & 0x04) != 0
```

<a id="sym-2031328"></a>

## absl::ascii_isspace

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/ascii.h, строка 95 · function

```
bool absl::ascii_isspace(unsigned char c)
```

AST · строки 95–97

```
96 Возвращает (ascii_internal::kPropertyBits[c] & 0x08) != 0
```

<a id="sym-2031329"></a>

## absl::ascii_ispunct

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/ascii.h, строка 102 · function

```
bool absl::ascii_ispunct(unsigned char c)
```

AST · строки 102–104

```
103 Возвращает (ascii_internal::kPropertyBits[c] & 0x10) != 0
```

<a id="sym-2031330"></a>

## absl::ascii_isblank

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/ascii.h, строка 109 · function

```
bool absl::ascii_isblank(unsigned char c)
```

AST · строки 109–111

```
110 Возвращает (ascii_internal::kPropertyBits[c] & 0x20) != 0
```

<a id="sym-2031331"></a>

## absl::ascii_iscntrl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/ascii.h, строка 116 · function

```
bool absl::ascii_iscntrl(unsigned char c)
```

AST · строки 116–118

```
117 Возвращает (ascii_internal::kPropertyBits[c] & 0x40) != 0
```

<a id="sym-2031332"></a>

## absl::ascii_isxdigit

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/ascii.h, строка 124 · function

```
bool absl::ascii_isxdigit(unsigned char c)
```

AST · строки 124–126

```
125 Возвращает (ascii_internal::kPropertyBits[c] & 0x80) != 0
```

<a id="sym-2031333"></a>

## absl::ascii_isdigit

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/ascii.h, строка 132 · function

```
bool absl::ascii_isdigit(unsigned char c)
```

AST · строки 132–132

```
132 Возвращает c >= '0' && c <= '9'
```

<a id="sym-2031334"></a>

## absl::ascii_isprint

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/ascii.h, строка 137 · function

```
bool absl::ascii_isprint(unsigned char c)
```

AST · строки 137–137

```
137 Возвращает c >= 32 && c < 127
```

<a id="sym-2031335"></a>

## absl::ascii_isgraph

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/ascii.h, строка 142 · function

```
bool absl::ascii_isgraph(unsigned char c)
```

AST · строки 142–142

```
142 Возвращает c > 32 && c < 127
```

<a id="sym-2031336"></a>

## absl::ascii_isupper

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/ascii.h, строка 147 · function

```
bool absl::ascii_isupper(unsigned char c)
```

AST · строки 147–147

```
147 Возвращает c >= 'A' && c <= 'Z'
```

<a id="sym-2031337"></a>

## absl::ascii_islower

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/ascii.h, строка 152 · function

```
bool absl::ascii_islower(unsigned char c)
```

AST · строки 152–152

```
152 Возвращает c >= 'a' && c <= 'z'
```

<a id="sym-2031338"></a>

## absl::ascii_isascii

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/ascii.h, строка 157 · function

```
bool absl::ascii_isascii(unsigned char c)
```

Результат определяет оператор < для левого операнда c и правого операнда 128.

AST · строки 157–157

```
157 Возвращает c < 128
```

<a id="sym-2031339"></a>

## absl::ascii_tolower

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/ascii.h, строка 163 · function

```
char absl::ascii_tolower(unsigned char c)
```

Возвращает результат индексирования ascii_internal::kToLower значением c. Проверка допустимости индекса внутри оператора [] зависит от типа ascii_internal::kToLower.

AST · строки 163–165

```
164 Возвращает ascii_internal::kToLower[c]
```

<a id="sym-2031340"></a>

## absl::AsciiStrToLower

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/ascii.h, строка 168 · prototype

```
void absl::AsciiStrToLower(std::string * s)
```

Комментарий исходника

```
Converts the characters in `s` to lowercase, changing the contents of `s`.
```

<a id="sym-2031341"></a>

## absl::AsciiStrToLower

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/ascii.h, строка 171 · function

```
ABSL_MUST_USE_RESULT std::string absl::AsciiStrToLower(absl::string_view s)
```

Границы Ctags · строки 171–175

```
172 Объявляет — std::string result(s);
173 Вызывает absl::AsciiStrToLower(&result)
174 Возвращает result
```

<a id="sym-2031342"></a>

## absl::ascii_toupper

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/ascii.h, строка 181 · function

```
char absl::ascii_toupper(unsigned char c)
```

Возвращает результат индексирования ascii_internal::kToUpper значением c. Проверка допустимости индекса внутри оператора [] зависит от типа ascii_internal::kToUpper.

AST · строки 181–183

```
182 Возвращает ascii_internal::kToUpper[c]
```

<a id="sym-2031343"></a>

## absl::AsciiStrToUpper

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/ascii.h, строка 186 · prototype

```
void absl::AsciiStrToUpper(std::string * s)
```

Комментарий исходника

```
Converts the characters in `s` to uppercase, changing the contents of `s`.
```

<a id="sym-2031344"></a>

## absl::AsciiStrToUpper

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/ascii.h, строка 189 · function

```
ABSL_MUST_USE_RESULT std::string absl::AsciiStrToUpper(absl::string_view s)
```

Границы Ctags · строки 189–193

```
190 Объявляет — std::string result(s);
191 Вызывает absl::AsciiStrToUpper(&result)
192 Возвращает result
```

<a id="sym-2031345"></a>

## absl::StripLeadingAsciiWhitespace

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/ascii.h, строка 197 · function

```
ABSL_MUST_USE_RESULT absl::string_view absl::StripLeadingAsciiWhitespace(absl::string_view str)
```

Границы Ctags · строки 197–201

```
199 Объявляет — auto it = std::find_if_not(str.begin(), str.end(), absl::ascii_isspace);
200 Возвращает str.substr(static_cast<size_t>(it - str.begin()))
```

<a id="sym-2031346"></a>

## absl::StripLeadingAsciiWhitespace

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/ascii.h, строка 204 · function

```
void absl::StripLeadingAsciiWhitespace(std::string * str)
```

AST · строки 204–207

```
205 Объявляет — auto it = std::find_if_not(str->begin(), str->end(), absl::ascii_isspace);
206 Вызывает str->erase(str->begin(), it)
```

<a id="sym-2031347"></a>

## absl::StripTrailingAsciiWhitespace

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/ascii.h, строка 211 · function

```
ABSL_MUST_USE_RESULT absl::string_view absl::StripTrailingAsciiWhitespace(absl::string_view str)
```

Границы Ctags · строки 211–215

```
213 Объявляет — auto it = std::find_if_not(str.rbegin(), str.rend(), absl::ascii_isspace);
214 Возвращает str.substr(0, static_cast<size_t>(str.rend() - it))
```

<a id="sym-2031348"></a>

## absl::StripTrailingAsciiWhitespace

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/ascii.h, строка 218 · function

```
void absl::StripTrailingAsciiWhitespace(std::string * str)
```

AST · строки 218–221

```
219 Объявляет — auto it = std::find_if_not(str->rbegin(), str->rend(), absl::ascii_isspace);
220 Вызывает str->erase(static_cast<size_t>(str->rend() - it))
```

<a id="sym-2031349"></a>

## absl::StripAsciiWhitespace

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/ascii.h, строка 225 · function

```
ABSL_MUST_USE_RESULT absl::string_view absl::StripAsciiWhitespace(absl::string_view str)
```

Границы Ctags · строки 225–228

```
227 Возвращает StripTrailingAsciiWhitespace(StripLeadingAsciiWhitespace(str))
```

<a id="sym-2031350"></a>

## absl::StripAsciiWhitespace

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/ascii.h, строка 231 · function

```
void absl::StripAsciiWhitespace(std::string * str)
```

AST · строки 231–234

```
232 Вызывает StripTrailingAsciiWhitespace(str)
233 Вызывает StripLeadingAsciiWhitespace(str)
```

<a id="sym-2031351"></a>

## absl::RemoveExtraAsciiWhitespace

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/ascii.h, строка 237 · prototype

```
void absl::RemoveExtraAsciiWhitespace(std::string *)
```

Комментарий исходника

```
Removes leading, trailing, and consecutive internal whitespace.
```

<a id="sym-2031352"></a>

## absl::from_chars

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/charconv.h, строка 79 · prototype

```
absl::from_chars_result absl::from_chars(const char * first,const char * last,double & value,chars_format fmt=chars_format::general)
```

Комментарий исходника

```
Workalike compatibilty version of std::from_chars from C++17.  Currently
this only supports the `double` and `float` types.

This interface incorporates the proposed resolutions for library issues
DR 3080 and DR 3081.  If these are adopted with different wording,
Abseil's behavior will change to match the standard.  (The behavior most
likely to change is for DR 3081, which says what `value` will be set to in
the case of overflow and underflow.  Code that wants to avoid possible
breaking changes in this area should not depend on `value` when the returned
from_chars_result indicates a range error.)

Searches the range [first, last) for the longest matching pattern beginning
at `first` that represents a floating point number.  If one is found, store
the result in `value`.

The matching pattern format is almost the same as that of strtod(), except
that (1) C locale is not respected, (2) an initial '+' character in the
input range will never be matched, and (3) leading whitespaces are not
ignored.

If `fmt` is set, it must be one of the enumerator values of the chars_format.
(This is despite the fact that chars_format is a bitmask type.)  If set to
`scientific`, a matching number must contain an exponent.  If set to `fixed`,
then an exponent will never match.  (For example, the string "1e5" will be
parsed as "1".)  If set to `hex`, then a hexadecimal float is parsed in the
format that strtod() accepts, except that a "0x" prefix is NOT matched.
(In particular, in `hex` mode, the input "0xff" results in the largest
matching pattern "0".)
```

<a id="sym-2031353"></a>

## absl::from_chars

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/charconv.h, строка 83 · prototype

```
absl::from_chars_result absl::from_chars(const char * first,const char * last,float & value,chars_format fmt=chars_format::general)
```

Реализация для этой записи пока не установлена.

<a id="sym-2031354"></a>

## absl::operator &

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/charconv.h, строка 89 · function

```
chars_format absl::operator &(chars_format lhs,chars_format rhs)
```

AST · строки 89–92

```
90 Возвращает static_cast<chars_format>(static_cast<int>(lhs) & static_cast<int>(rhs))
```

<a id="sym-2031355"></a>

## absl::operator |

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/charconv.h, строка 93 · function

```
chars_format absl::operator |(chars_format lhs,chars_format rhs)
```

AST · строки 93–96

```
94 Возвращает static_cast<chars_format>(static_cast<int>(lhs) | static_cast<int>(rhs))
```

<a id="sym-2031356"></a>

## absl::operator ^

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/charconv.h, строка 97 · function

```
chars_format absl::operator ^(chars_format lhs,chars_format rhs)
```

AST · строки 97–100

```
98 Возвращает static_cast<chars_format>(static_cast<int>(lhs) ^ static_cast<int>(rhs))
```

<a id="sym-2031357"></a>

## absl::operator ~

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/charconv.h, строка 101 · function

```
chars_format absl::operator ~(chars_format arg)
```

AST · строки 101–103

```
102 Возвращает static_cast<chars_format>(~static_cast<int>(arg))
```

<a id="sym-2031358"></a>

## absl::operator &=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/charconv.h, строка 104 · function

```
chars_format & absl::operator &=(chars_format & lhs,chars_format rhs)
```

Границы Ctags · строки 104–107

```
105 Записывает в lhs значение lhs & rhs
106 Возвращает lhs
```

<a id="sym-2031359"></a>

## absl::operator |=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/charconv.h, строка 108 · function

```
chars_format & absl::operator |=(chars_format & lhs,chars_format rhs)
```

Границы Ctags · строки 108–111

```
109 Записывает в lhs значение lhs | rhs
110 Возвращает lhs
```

<a id="sym-2031360"></a>

## absl::operator ^=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/charconv.h, строка 112 · function

```
chars_format & absl::operator ^=(chars_format & lhs,chars_format rhs)
```

Границы Ctags · строки 112–115

```
113 Записывает в lhs значение lhs ^ rhs
114 Возвращает lhs
```

<a id="sym-2031361"></a>

## absl::MakeCordFromExternal

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 104 · prototype

```
Cord absl::MakeCordFromExternal(absl::string_view,Releaser &&)
```

[Разбор связанной реализации](symbols-2032.md#sym-2031523)

<a id="sym-2031362"></a>

## absl::CopyCordToString

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 105 · prototype

```
void absl::CopyCordToString(const Cord & src,std::string * dst)
```

Реализация для этой записи пока не установлена.

<a id="sym-2031363"></a>

## absl::Cord::Cord

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 159 · prototype

```
absl::Cord::Cord()
```

[Разбор связанной реализации](symbols-2032.md#sym-2031545)

Комментарий исходника

```
Creates an empty Cord.
```

<a id="sym-2031364"></a>

## absl::Cord::Cord

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 163 · prototype

```
absl::Cord::Cord(const Cord & src)
```

[Разбор связанной реализации](symbols-2032.md#sym-2031550)

Комментарий исходника

```
Creates a Cord from an existing Cord. Cord is copyable and efficiently
movable. The moved-from state is valid but unspecified.
```

<a id="sym-2031365"></a>

## absl::Cord::Cord

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 164 · prototype

```
absl::Cord::Cord(Cord && src)
```

[Разбор связанной реализации](symbols-2032.md#sym-2031551)

<a id="sym-2031366"></a>

## absl::Cord::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 165 · prototype

```
Cord & absl::Cord::operator =(const Cord & x)
```

[Разбор связанной реализации](symbols-2032.md#sym-2031548)

<a id="sym-2031367"></a>

## absl::Cord::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 166 · prototype

```
Cord & absl::Cord::operator =(Cord && x)
```

[Разбор связанной реализации](symbols-2032.md#sym-2031553)

<a id="sym-2031368"></a>

## absl::Cord::Cord

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 171 · prototype

```
absl::Cord::Cord(absl::string_view src)
```

[Разбор связанной реализации](symbols-2032.md#sym-2031546)

Комментарий исходника

```
Creates a Cord from a `src` string. This constructor is marked explicit to
prevent implicit Cord constructions from arguments convertible to an
`absl::string_view`.
```

<a id="sym-2031369"></a>

## absl::Cord::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 172 · prototype

```
Cord & absl::Cord::operator =(absl::string_view src)
```

Реализация для этой записи пока не установлена.

<a id="sym-2031370"></a>

## absl::Cord::Cord

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 178 · prototype

```
absl::Cord::Cord(T && src)
```

Комментарий исходника

```
Creates a Cord from a `std::string&&` rvalue. These constructors are
templated to avoid ambiguities for types that are convertible to both
`absl::string_view` and `std::string`, such as `const char*`.
```

<a id="sym-2031371"></a>

## absl::Cord::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 180 · prototype

```
Cord & absl::Cord::operator =(T && src)
```

[Разбор связанной реализации](symbols-2032.md#sym-2031549)

<a id="sym-2031372"></a>

## absl::Cord::~Cord

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 185 · function

```
absl::Cord::~Cord()
```

AST · строки 185–187

```
186 Если (contents_.is_tree())
186   Вызывает DestroyCordSlow()
```

<a id="sym-2031373"></a>

## absl::Cord::Clear

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 235 · prototype

```
ABSL_ATTRIBUTE_REINITIALIZES void absl::Cord::Clear()
```

Комментарий исходника

```
Cord::Clear()

Releases the Cord data. Any nodes that share data with other Cords, if
applicable, will have their reference counts reduced by 1.
```

<a id="sym-2031374"></a>

## absl::Cord::Append

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 241 · prototype

```
void absl::Cord::Append(const Cord & src)
```

Комментарий исходника

```
Cord::Append()

Appends data to the Cord, which may come from another Cord or other string
data.
```

<a id="sym-2031375"></a>

## absl::Cord::Append

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 242 · prototype

```
void absl::Cord::Append(Cord && src)
```

Реализация для этой записи пока не установлена.

<a id="sym-2031376"></a>

## absl::Cord::Append

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 243 · prototype

```
void absl::Cord::Append(absl::string_view src)
```

[Разбор связанной реализации](symbols-2032.md#sym-2031559)

<a id="sym-2031377"></a>

## absl::Cord::Append

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 245 · prototype

```
void absl::Cord::Append(T && src)
```

Реализация для этой записи пока не установлена.

<a id="sym-2031378"></a>

## absl::Cord::Append

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 250 · prototype

```
void absl::Cord::Append(CordBuffer buffer)
```

[Разбор связанной реализации](symbols-2032.md#sym-2031561)

Комментарий исходника

```
Appends `buffer` to this cord, unless `buffer` has a zero length in which
case this method has no effect on this cord instance.
This method is guaranteed to consume `buffer`.
```

<a id="sym-2031379"></a>

## absl::Cord::GetAppendBuffer

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 284 · prototype

```
CordBuffer absl::Cord::GetAppendBuffer(size_t capacity,size_t min_capacity=16)
```

[Разбор связанной реализации](symbols-2032.md#sym-2031563)

Комментарий исходника

```
Returns a CordBuffer, re-using potential existing capacity in this cord.

Cord instances may have additional unused capacity in the last (or first)
nodes of the underlying tree to facilitate amortized growth. This method
allows applications to explicitly use this spare capacity if available,
or create a new CordBuffer instance otherwise.
If this cord has a final non-shared node with at least `min_capacity`
available, then this method will return that buffer including its data
contents. I.e.; the returned buffer will have a non-zero length, and
a capacity of at least `buffer.length + min_capacity`. Otherwise, this
method will return `CordBuffer::CreateWithDefaultLimit(capacity)`.

Below an example of using GetAppendBuffer. Notice that in this example we
use `GetAppendBuffer()` only on the first iteration. As we know nothing
about any initial extra capacity in `cord`, we may be able to use the extra
capacity. But as we add new buffers with fully utilized contents after that
we avoid calling `GetAppendBuffer()` on subsequent iterations: while this
works fine, it results in an unnecessary inspection of cord contents:

void AppendRandomDataToCord(absl::Cord &cord, size_t n) {
bool first = true;
while (n > 0) {
CordBuffer buffer = first ? cord.GetAppendBuffer(n)
: CordBuffer::CreateWithDefaultLimit(n);
absl::Span<char> data = buffer.available_up_to(n);
FillRandomValues(data.data(), data.size());
buffer.IncreaseLengthBy(data.size());
cord.Append(std::move(buffer));
n -= data.size();
first = false;
}
}
```

<a id="sym-2031380"></a>

## absl::Cord::GetCustomAppendBuffer

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 296 · prototype

```
CordBuffer absl::Cord::GetCustomAppendBuffer(size_t block_size,size_t capacity,size_t min_capacity=16)
```

[Разбор связанной реализации](symbols-2032.md#sym-2031564)

Комментарий исходника

```
Returns a CordBuffer, re-using potential existing capacity in this cord.

This function is identical to `GetAppendBuffer`, except that in the case
where a new `CordBuffer` is allocated, it is allocated using the provided
custom limit instead of the default limit. `GetAppendBuffer` will default
to `CordBuffer::CreateWithDefaultLimit(capacity)` whereas this method
will default to `CordBuffer::CreateWithCustomLimit(block_size, capacity)`.
This method is equivalent to `GetAppendBuffer` if `block_size` is zero.
See the documentation for `CreateWithCustomLimit` for more details on the
restrictions and legal values for `block_size`.
```

<a id="sym-2031381"></a>

## absl::Cord::Prepend

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 303 · prototype

```
void absl::Cord::Prepend(const Cord & src)
```

Комментарий исходника

```
Cord::Prepend()

Prepends data to the Cord, which may come from another Cord or other string
data.
```

<a id="sym-2031382"></a>

## absl::Cord::Prepend

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 304 · prototype

```
void absl::Cord::Prepend(absl::string_view src)
```

[Разбор связанной реализации](symbols-2032.md#sym-2031560)

<a id="sym-2031383"></a>

## absl::Cord::Prepend

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 306 · prototype

```
void absl::Cord::Prepend(T && src)
```

Реализация для этой записи пока не установлена.

<a id="sym-2031384"></a>

## absl::Cord::Prepend

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 311 · prototype

```
void absl::Cord::Prepend(CordBuffer buffer)
```

[Разбор связанной реализации](symbols-2032.md#sym-2031562)

Комментарий исходника

```
Prepends `buffer` to this cord, unless `buffer` has a zero length in which
case this method has no effect on this cord instance.
This method is guaranteed to consume `buffer`.
```

<a id="sym-2031385"></a>

## absl::Cord::RemovePrefix

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 316 · prototype

```
void absl::Cord::RemovePrefix(size_t n)
```

Комментарий исходника

```
Cord::RemovePrefix()

Removes the first `n` bytes of a Cord.
```

<a id="sym-2031386"></a>

## absl::Cord::RemoveSuffix

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 317 · prototype

```
void absl::Cord::RemoveSuffix(size_t n)
```

Реализация для этой записи пока не установлена.

<a id="sym-2031387"></a>

## absl::Cord::Subcord

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 324 · prototype

```
Cord absl::Cord::Subcord(size_t pos,size_t new_size) const
```

Комментарий исходника

```
Cord::Subcord()

Returns a new Cord representing the subrange [pos, pos + new_size) of
*this. If pos >= size(), the result is empty(). If
(pos + new_size) >= size(), the result is the subrange [pos, size()).
```

<a id="sym-2031388"></a>

## absl::Cord::swap

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 329 · prototype

```
void absl::Cord::swap(Cord & other)
```

[Разбор связанной реализации](symbols-2032.md#sym-2031552)

Комментарий исходника

```
Cord::swap()

Swaps the contents of the Cord with `other`.
```

<a id="sym-2031389"></a>

## absl::swap

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 334 · function

```
void absl::swap(Cord & x,Cord & y)
```

Передаёт управление x.swap с аргументами y. Сам вызов записан как отдельная инструкция.

AST · строки 334–334

```
334 Вызывает x.swap(y)
```

<a id="sym-2031390"></a>

## absl::Cord::size

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 339 · prototype

```
size_t absl::Cord::size() const
```

[Разбор связанной реализации](symbols-2032.md#sym-2031554)

Комментарий исходника

```
Cord::size()

Returns the size of the Cord.
```

<a id="sym-2031391"></a>

## absl::Cord::empty

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 344 · prototype

```
bool absl::Cord::empty() const
```

[Разбор связанной реализации](symbols-2032.md#sym-2031555)

Комментарий исходника

```
Cord::empty()

Determines whether the given Cord is empty, returning `true` is so.
```

<a id="sym-2031392"></a>

## absl::Cord::EstimatedMemoryUsage

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 350 · prototype

```
size_t absl::Cord::EstimatedMemoryUsage(CordMemoryAccounting accounting_method=CordMemoryAccounting::kTotal) const
```

[Разбор связанной реализации](symbols-2032.md#sym-2031556)

Комментарий исходника

```
Cord::EstimatedMemoryUsage()

Returns the *approximate* number of bytes held by this cord.
See CordMemoryAccounting for more information on the accounting method.
```

<a id="sym-2031393"></a>

## absl::Cord::Compare

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 362 · prototype

```
int absl::Cord::Compare(absl::string_view rhs) const
```

Комментарий исходника

```
Cord::Compare()

Compares 'this' Cord with rhs. This function and its relatives treat Cords
as sequences of unsigned bytes. The comparison is a straightforward
lexicographic comparison. `Cord::Compare()` returns values as follows:

-1  'this' Cord is smaller
0  two Cords are equal
1  'this' Cord is larger
```

<a id="sym-2031394"></a>

## absl::Cord::Compare

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 363 · prototype

```
int absl::Cord::Compare(const Cord & rhs) const
```

[Разбор связанной реализации](symbols-2032.md#sym-2031565)

<a id="sym-2031395"></a>

## absl::Cord::StartsWith

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 368 · prototype

```
bool absl::Cord::StartsWith(const Cord & rhs) const
```

[Разбор связанной реализации](symbols-2032.md#sym-2031566)

Комментарий исходника

```
Cord::StartsWith()

Determines whether the Cord starts with the passed string data `rhs`.
```

<a id="sym-2031396"></a>

## absl::Cord::StartsWith

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 369 · prototype

```
bool absl::Cord::StartsWith(absl::string_view rhs) const
```

[Разбор связанной реализации](symbols-2032.md#sym-2031567)

<a id="sym-2031397"></a>

## absl::Cord::EndsWith

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 374 · prototype

```
bool absl::Cord::EndsWith(absl::string_view rhs) const
```

Комментарий исходника

```
Cord::EndsWith()

Determines whether the Cord ends with the passed string data `rhs`.
```

<a id="sym-2031398"></a>

## absl::Cord::EndsWith

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 375 · prototype

```
bool absl::Cord::EndsWith(const Cord & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2031399"></a>

## absl::Cord::operator std::string

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 381 · prototype

```
absl::Cord::operator std::string() const
```

Комментарий исходника

```
Cord::operator std::string()

Converts a Cord into a `std::string()`. This operator is marked explicit to
prevent unintended Cord usage in functions that take a string.
```

<a id="sym-2031400"></a>

## absl::Cord::ChunkIterator::ChunkIterator

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 432 · prototype

```
absl::Cord::ChunkIterator::ChunkIterator()
```

Явное объявление · строки 432–432

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2031401"></a>

## absl::Cord::ChunkIterator::operator ++

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 434 · prototype

```
ChunkIterator & absl::Cord::ChunkIterator::operator ++()
```

[Разбор связанной реализации](symbols-2032.md#sym-2031573)

<a id="sym-2031402"></a>

## absl::Cord::ChunkIterator::operator ++

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 435 · prototype

```
ChunkIterator absl::Cord::ChunkIterator::operator ++(int)
```

[Разбор связанной реализации](symbols-2032.md#sym-2031574)

<a id="sym-2031403"></a>

## absl::Cord::ChunkIterator::operator ==

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 436 · prototype

```
bool absl::Cord::ChunkIterator::operator ==(const ChunkIterator & other) const
```

[Разбор связанной реализации](symbols-2032.md#sym-2031575)

<a id="sym-2031404"></a>

## absl::Cord::ChunkIterator::operator !=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 437 · prototype

```
bool absl::Cord::ChunkIterator::operator !=(const ChunkIterator & other) const
```

[Разбор связанной реализации](symbols-2032.md#sym-2031576)

<a id="sym-2031405"></a>

## absl::Cord::ChunkIterator::operator *

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 438 · prototype

```
reference absl::Cord::ChunkIterator::operator *() const
```

[Разбор связанной реализации](symbols-2032.md#sym-2031577)

<a id="sym-2031406"></a>

## absl::Cord::ChunkIterator::operator ->

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 439 · prototype

```
pointer absl::Cord::ChunkIterator::operator ->() const
```

[Разбор связанной реализации](symbols-2032.md#sym-2031578)

<a id="sym-2031407"></a>

## absl::Cord::ChunkIterator::ChunkIterator

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 450 · prototype

```
absl::Cord::ChunkIterator::ChunkIterator(cord_internal::CordRep * tree)
```

[Разбор связанной реализации](symbols-2032.md#sym-2031569)

Комментарий исходника

```
Constructs a `begin()` iterator from `tree`. `tree` must not be null.
```

<a id="sym-2031408"></a>

## absl::Cord::ChunkIterator::ChunkIterator

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 453 · prototype

```
absl::Cord::ChunkIterator::ChunkIterator(const Cord * cord)
```

[Разбор связанной реализации](symbols-2032.md#sym-2031570)

Комментарий исходника

```
Constructs a `begin()` iterator from `cord`.
```

<a id="sym-2031409"></a>

## absl::Cord::ChunkIterator::InitTree

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 456 · prototype

```
void absl::Cord::ChunkIterator::InitTree(cord_internal::CordRep * tree)
```

[Разбор связанной реализации](symbols-2032.md#sym-2031568)

Комментарий исходника

```
Initializes this instance from a tree. Invoked by constructors.
```

<a id="sym-2031410"></a>

## absl::Cord::ChunkIterator::RemoveChunkPrefix

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 460 · prototype

```
void absl::Cord::ChunkIterator::RemoveChunkPrefix(size_t n)
```

[Разбор связанной реализации](symbols-2032.md#sym-2031579)

Комментарий исходника

```
Removes `n` bytes from `current_chunk_`. Expects `n` to be smaller than
`current_chunk_.size()`.
```

<a id="sym-2031411"></a>

## absl::Cord::ChunkIterator::AdvanceAndReadBytes

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 461 · prototype

```
Cord absl::Cord::ChunkIterator::AdvanceAndReadBytes(size_t n)
```

Реализация для этой записи пока не установлена.

<a id="sym-2031412"></a>

## absl::Cord::ChunkIterator::AdvanceBytes

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 462 · prototype

```
void absl::Cord::ChunkIterator::AdvanceBytes(size_t n)
```

[Разбор связанной реализации](symbols-2032.md#sym-2031580)

<a id="sym-2031413"></a>

## absl::Cord::ChunkIterator::AdvanceBtree

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 465 · prototype

```
ChunkIterator & absl::Cord::ChunkIterator::AdvanceBtree()
```

[Разбор связанной реализации](symbols-2032.md#sym-2031571)

Комментарий исходника

```
Btree specific operator++
```

<a id="sym-2031414"></a>

## absl::Cord::ChunkIterator::AdvanceBytesBtree

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 466 · prototype

```
void absl::Cord::ChunkIterator::AdvanceBytesBtree(size_t n)
```

[Разбор связанной реализации](symbols-2032.md#sym-2031572)

<a id="sym-2031415"></a>

## absl::Cord::chunk_begin

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 496 · prototype

```
ChunkIterator absl::Cord::chunk_begin() const
```

[Разбор связанной реализации](symbols-2032.md#sym-2031581)

Комментарий исходника

```
Cord::chunk_begin()

Returns an iterator to the first chunk of the `Cord`.

Generally, prefer using `Cord::Chunks()` within a range-based for loop for
iterating over the chunks of a Cord. This method may be useful for getting
a `ChunkIterator` where range-based for-loops are not useful.

Example:

absl::Cord::ChunkIterator FindAsChunk(const absl::Cord& c,
absl::string_view s) {
return std::find(c.chunk_begin(), c.chunk_end(), s);
}
```

<a id="sym-2031416"></a>

## absl::Cord::chunk_end

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 505 · prototype

```
ChunkIterator absl::Cord::chunk_end() const
```

[Разбор связанной реализации](symbols-2032.md#sym-2031582)

Комментарий исходника

```
Cord::chunk_end()

Returns an iterator one increment past the last chunk of the `Cord`.

Generally, prefer using `Cord::Chunks()` within a range-based for loop for
iterating over the chunks of a Cord. This method may be useful for getting
a `ChunkIterator` where range-based for-loops may not be available.
```

<a id="sym-2031417"></a>

## absl::Cord::ChunkRange::ChunkRange

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 531 · function

```
absl::Cord::ChunkRange::ChunkRange(const Cord * cord)
```

AST · строки 531–531

```
531 Инициализирует — : cord_(cord)
531 Пустое тело функции.
```

<a id="sym-2031418"></a>

## absl::Cord::ChunkRange::begin

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 533 · prototype

```
ChunkIterator absl::Cord::ChunkRange::begin() const
```

[Разбор связанной реализации](symbols-2032.md#sym-2031583)

<a id="sym-2031419"></a>

## absl::Cord::ChunkRange::end

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 534 · prototype

```
ChunkIterator absl::Cord::ChunkRange::end() const
```

[Разбор связанной реализации](symbols-2032.md#sym-2031584)

<a id="sym-2031420"></a>

## absl::Cord::Chunks

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 559 · prototype

```
ChunkRange absl::Cord::Chunks() const
```

[Разбор связанной реализации](symbols-2032.md#sym-2031585)

Комментарий исходника

```
Cord::Chunks()

Returns a `Cord::ChunkRange` for iterating over the chunks of a `Cord` with
a range-based for-loop. For most iteration tasks on a Cord, use
`Cord::Chunks()` to retrieve this iterator.

Example:

void ProcessChunks(const Cord& cord) {
for (absl::string_view chunk : cord.Chunks()) { ... }
}

Note that the ordinary caveats of temporary lifetime extension apply:

void Process() {
for (absl::string_view chunk : CordFactory().Chunks()) {
// The temporary Cord returned by CordFactory has been destroyed!
}
}
```

<a id="sym-2031421"></a>

## absl::Cord::CharIterator::CharIterator

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 593 · prototype

```
absl::Cord::CharIterator::CharIterator()
```

Явное объявление · строки 593–593

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2031422"></a>

## absl::Cord::CharIterator::operator ++

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 595 · prototype

```
CharIterator & absl::Cord::CharIterator::operator ++()
```

[Разбор связанной реализации](symbols-2032.md#sym-2031586)

<a id="sym-2031423"></a>

## absl::Cord::CharIterator::operator ++

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 596 · prototype

```
CharIterator absl::Cord::CharIterator::operator ++(int)
```

[Разбор связанной реализации](symbols-2032.md#sym-2031587)

<a id="sym-2031424"></a>

## absl::Cord::CharIterator::operator ==

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 597 · prototype

```
bool absl::Cord::CharIterator::operator ==(const CharIterator & other) const
```

[Разбор связанной реализации](symbols-2032.md#sym-2031588)

<a id="sym-2031425"></a>

## absl::Cord::CharIterator::operator !=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 598 · prototype

```
bool absl::Cord::CharIterator::operator !=(const CharIterator & other) const
```

[Разбор связанной реализации](symbols-2032.md#sym-2031589)

<a id="sym-2031426"></a>

## absl::Cord::CharIterator::operator *

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 599 · prototype

```
reference absl::Cord::CharIterator::operator *() const
```

[Разбор связанной реализации](symbols-2032.md#sym-2031590)

<a id="sym-2031427"></a>

## absl::Cord::CharIterator::operator ->

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 600 · prototype

```
pointer absl::Cord::CharIterator::operator ->() const
```

[Разбор связанной реализации](symbols-2032.md#sym-2031591)

<a id="sym-2031428"></a>

## absl::Cord::CharIterator::CharIterator

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 605 · function

```
absl::Cord::CharIterator::CharIterator(const Cord * cord)
```

AST · строки 605–605

```
605 Инициализирует — : chunk_iterator_(cord)
605 Пустое тело функции.
```

<a id="sym-2031429"></a>

## absl::Cord::AdvanceAndRead

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 616 · prototype

```
Cord absl::Cord::AdvanceAndRead(CharIterator * it,size_t n_bytes)
```

[Разбор связанной реализации](symbols-2032.md#sym-2031592)

Комментарий исходника

```
Cord::AdvanceAndRead()

Advances the `Cord::CharIterator` by `n_bytes` and returns the bytes
advanced as a separate `Cord`. `n_bytes` must be less than or equal to the
number of bytes within the Cord; otherwise, behavior is undefined. It is
valid to pass `char_end()` and `0`.
```

<a id="sym-2031430"></a>

## absl::Cord::Advance

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 623 · prototype

```
void absl::Cord::Advance(CharIterator * it,size_t n_bytes)
```

[Разбор связанной реализации](symbols-2032.md#sym-2031593)

Комментарий исходника

```
Cord::Advance()

Advances the `Cord::CharIterator` by `n_bytes`. `n_bytes` must be less than
or equal to the number of bytes remaining within the Cord; otherwise,
behavior is undefined. It is valid to pass `char_end()` and `0`.
```

<a id="sym-2031431"></a>

## absl::Cord::ChunkRemaining

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 630 · prototype

```
absl::string_view absl::Cord::ChunkRemaining(const CharIterator & it)
```

[Разбор связанной реализации](symbols-2032.md#sym-2031594)

Комментарий исходника

```
Cord::ChunkRemaining()

Returns the longest contiguous view starting at the iterator's position.

`it` must be dereferenceable.
```

<a id="sym-2031432"></a>

## absl::Cord::char_begin

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 639 · prototype

```
CharIterator absl::Cord::char_begin() const
```

[Разбор связанной реализации](symbols-2032.md#sym-2031595)

Комментарий исходника

```
Cord::char_begin()

Returns an iterator to the first character of the `Cord`.

Generally, prefer using `Cord::Chars()` within a range-based for loop for
iterating over the chunks of a Cord. This method may be useful for getting
a `CharIterator` where range-based for-loops may not be available.
```

<a id="sym-2031433"></a>

## absl::Cord::char_end

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 648 · prototype

```
CharIterator absl::Cord::char_end() const
```

[Разбор связанной реализации](symbols-2032.md#sym-2031596)

Комментарий исходника

```
Cord::char_end()

Returns an iterator to one past the last character of the `Cord`.

Generally, prefer using `Cord::Chars()` within a range-based for loop for
iterating over the chunks of a Cord. This method may be useful for getting
a `CharIterator` where range-based for-loops are not useful.
```

<a id="sym-2031434"></a>

## absl::Cord::CharRange::CharRange

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 672 · function

```
absl::Cord::CharRange::CharRange(const Cord * cord)
```

AST · строки 672–672

```
672 Инициализирует — : cord_(cord)
672 Пустое тело функции.
```

<a id="sym-2031435"></a>

## absl::Cord::CharRange::begin

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 674 · prototype

```
CharIterator absl::Cord::CharRange::begin() const
```

[Разбор связанной реализации](symbols-2032.md#sym-2031597)

<a id="sym-2031436"></a>

## absl::Cord::CharRange::end

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 675 · prototype

```
CharIterator absl::Cord::CharRange::end() const
```

[Разбор связанной реализации](symbols-2032.md#sym-2031598)

<a id="sym-2031437"></a>

## absl::Cord::Chars

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 700 · prototype

```
CharRange absl::Cord::Chars() const
```

[Разбор связанной реализации](symbols-2032.md#sym-2031599)

Комментарий исходника

```
Cord::Chars()

Returns a `Cord::CharRange` for iterating over the characters of a `Cord`
with a range-based for-loop. For most character-based iteration tasks on a
Cord, use `Cord::Chars()` to retrieve this iterator.

Example:

void ProcessCord(const Cord& cord) {
for (char c : cord.Chars()) { ... }
}

Note that the ordinary caveats of temporary lifetime extension apply:

void Process() {
for (char c : CordFactory().Chars()) {
// The temporary Cord returned by CordFactory has been destroyed!
}
}
```

<a id="sym-2031438"></a>

## absl::Cord::operator []

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 712 · prototype

```
char absl::Cord::operator [](size_t i) const
```

Комментарий исходника

```
Cord::operator[]

Gets the "i"th character of the Cord and returns it, provided that
0 <= i < Cord.size().

NOTE: This routine is reasonably efficient. It is roughly
logarithmic based on the number of chunks that make up the cord. Still,
if you need to iterate over the contents of a cord, you should
use a CharIterator/ChunkIterator rather than call operator[] or Get()
repeatedly in a loop.
```

<a id="sym-2031439"></a>

## absl::Cord::TryFlat

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 718 · prototype

```
absl::optional<absl::string_view> absl::Cord::TryFlat() const
```

[Разбор связанной реализации](symbols-2032.md#sym-2031557)

Комментарий исходника

```
Cord::TryFlat()

If this cord's representation is a single flat array, returns a
string_view referencing that array.  Otherwise returns nullopt.
```

<a id="sym-2031440"></a>

## absl::Cord::Flatten

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 725 · prototype

```
absl::string_view absl::Cord::Flatten()
```

[Разбор связанной реализации](symbols-2032.md#sym-2031558)

Комментарий исходника

```
Cord::Flatten()

Flattens the cord into a single array and returns a view of the data.

If the cord was already flat, the contents are not modified.
```

<a id="sym-2031441"></a>

## absl::AbslFormatFlush

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 728 · function

```
void absl::AbslFormatFlush(absl::Cord * cord,absl::string_view part)
```

Передаёт управление cord->Append с аргументами part. Сам вызов записан как отдельная инструкция.

AST · строки 728–730

```
729 Вызывает cord->Append(part)
```

<a id="sym-2031442"></a>

## absl::Cord::SetExpectedChecksum

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 749 · prototype

```
void absl::Cord::SetExpectedChecksum(uint32_t crc)
```

Комментарий исходника

```
Cord::SetExpectedChecksum()

Stores a checksum value with this non-empty cord instance, for later
retrieval.

The expected checksum is a number stored out-of-band, alongside the data.
It is preserved across copies and assignments, but any mutations to a cord
will cause it to lose its expected checksum.

The expected checksum is not part of a Cord's value, and does not affect
operations such as equality or hashing.

This field is intended to store a CRC32C checksum for later validation, to
help support end-to-end checksum workflows.  However, the Cord API itself
does no CRC validation, and assigns no meaning to this number.

This call has no effect if this cord is empty.
```

<a id="sym-2031443"></a>

## absl::Cord::ExpectedChecksum

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 753 · prototype

```
absl::optional<uint32_t> absl::Cord::ExpectedChecksum() const
```

Комментарий исходника

```
Returns this cord's expected checksum, if it has one.  Otherwise, returns
nullopt.
```

<a id="sym-2031444"></a>

## absl::AbslHashValue

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 756 · function

```
H absl::AbslHashValue(H hash_state,const absl::Cord & c)
```

AST · строки 756–762

```
757 Объявляет — absl::optional<absl::string_view> maybe_flat = c.TryFlat();
758 Если (maybe_flat.has_value())
759   Возвращает H::combine(std::move(hash_state), *maybe_flat)
761 Возвращает c.HashFragmented(std::move(hash_state))
```

<a id="sym-2031445"></a>

## absl::Cord::Cord

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 771 · prototype

```
absl::Cord::Cord(strings_internal::StringConstant<T>)
```

[Разбор связанной реализации](symbols-2032.md#sym-2031547)

Комментарий исходника

```
NOLINTNEXTLINE(google-explicit-constructor)
```

<a id="sym-2031446"></a>

## absl::Cord::Cord

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 784 · prototype

```
absl::Cord::Cord(absl::string_view src,MethodIdentifier method)
```

Комментарий исходника

```
Creates a cord instance with `method` representing the originating
public API call causing the cord to be created.
```

<a id="sym-2031447"></a>

## absl::Cord::ForEachChunk

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 794 · prototype

```
void absl::Cord::ForEachChunk(absl::FunctionRef<void (absl::string_view)>) const
```

[Разбор связанной реализации](symbols-2032.md#sym-2031600)

Комментарий исходника

```
Calls the provided function once for each cord chunk, in order.  Unlike
Chunks(), this API will not allocate memory.
```

<a id="sym-2031448"></a>

## absl::Cord::FlattenSlowPath

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 798 · prototype

```
absl::string_view absl::Cord::FlattenSlowPath()
```

Комментарий исходника

```
Allocates new contiguous storage for the contents of the cord. This is
called by Flatten() when the cord was not already flat.
```

<a id="sym-2031449"></a>

## absl::Cord::InlineRep::InlineRep

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 810 · function

```
absl::Cord::InlineRep::InlineRep()
```

AST · строки 810–810

```
810 Инициализирует — : data_()
810 Пустое тело функции.
```

<a id="sym-2031450"></a>

## absl::Cord::InlineRep::InlineRep

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 811 · function

```
absl::Cord::InlineRep::InlineRep(InlineData::DefaultInitType init)
```

AST · строки 811–811

```
811 Инициализирует — : data_(init)
811 Пустое тело функции.
```

<a id="sym-2031451"></a>

## absl::Cord::InlineRep::InlineRep

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 812 · prototype

```
absl::Cord::InlineRep::InlineRep(const InlineRep & src)
```

Реализация для этой записи пока не установлена.

<a id="sym-2031452"></a>

## absl::Cord::InlineRep::InlineRep

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 813 · prototype

```
absl::Cord::InlineRep::InlineRep(InlineRep && src)
```

Реализация для этой записи пока не установлена.

<a id="sym-2031453"></a>

## absl::Cord::InlineRep::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 814 · prototype

```
InlineRep & absl::Cord::InlineRep::operator =(const InlineRep & src)
```

Реализация для этой записи пока не установлена.

<a id="sym-2031454"></a>

## absl::Cord::InlineRep::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 815 · prototype

```
InlineRep & absl::Cord::InlineRep::operator =(InlineRep && src)
```

Реализация для этой записи пока не установлена.

<a id="sym-2031455"></a>

## absl::Cord::InlineRep::InlineRep

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 817 · prototype

```
absl::Cord::InlineRep::InlineRep(cord_internal::InlineData data)
```

[Разбор связанной реализации](symbols-2032.md#sym-2031524)

<a id="sym-2031456"></a>

## absl::Cord::InlineRep::Swap

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 819 · prototype

```
void absl::Cord::InlineRep::Swap(InlineRep * rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-2031457"></a>

## absl::Cord::InlineRep::empty

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 820 · prototype

```
bool absl::Cord::InlineRep::empty() const
```

[Разбор связанной реализации](symbols-2032.md#sym-2031534)

<a id="sym-2031458"></a>

## absl::Cord::InlineRep::size

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 821 · prototype

```
size_t absl::Cord::InlineRep::size() const
```

[Разбор связанной реализации](symbols-2032.md#sym-2031535)

<a id="sym-2031459"></a>

## absl::Cord::InlineRep::data

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 822 · prototype

```
const char * absl::Cord::InlineRep::data() const
```

[Разбор связанной реализации](symbols-2032.md#sym-2031530)

<a id="sym-2031460"></a>

## absl::Cord::InlineRep::set_data

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 823 · prototype

```
void absl::Cord::InlineRep::set_data(const char * data,size_t n)
```

Реализация для этой записи пока не установлена.

<a id="sym-2031461"></a>

## absl::Cord::InlineRep::set_data

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 824 · prototype

```
char * absl::Cord::InlineRep::set_data(size_t n)
```

Реализация для этой записи пока не установлена.

<a id="sym-2031462"></a>

## absl::Cord::InlineRep::tree

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 826 · prototype

```
absl::cord_internal::CordRep * absl::Cord::InlineRep::tree() const
```

[Разбор связанной реализации](symbols-2032.md#sym-2031533)

Комментарий исходника

```
Returns nullptr if holding bytes
```

<a id="sym-2031463"></a>

## absl::Cord::InlineRep::as_tree

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 827 · prototype

```
absl::cord_internal::CordRep * absl::Cord::InlineRep::as_tree() const
```

[Разбор связанной реализации](symbols-2032.md#sym-2031532)

<a id="sym-2031464"></a>

## absl::Cord::InlineRep::as_chars

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 828 · prototype

```
const char * absl::Cord::InlineRep::as_chars() const
```

[Разбор связанной реализации](symbols-2032.md#sym-2031531)

<a id="sym-2031465"></a>

## absl::Cord::InlineRep::clear

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 830 · prototype

```
absl::cord_internal::CordRep * absl::Cord::InlineRep::clear()
```

[Разбор связанной реализации](symbols-2032.md#sym-2031542)

Комментарий исходника

```
Returns non-null iff was holding a pointer
```

<a id="sym-2031466"></a>

## absl::Cord::InlineRep::reduce_size

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 832 · prototype

```
void absl::Cord::InlineRep::reduce_size(size_t n)
```

Комментарий исходника

```
Converts to pointer if necessary.
```

<a id="sym-2031467"></a>

## absl::Cord::InlineRep::remove_prefix

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 833 · prototype

```
void absl::Cord::InlineRep::remove_prefix(size_t n)
```

Реализация для этой записи пока не установлена.

<a id="sym-2031468"></a>

## absl::Cord::InlineRep::AppendArray

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 834 · prototype

```
void absl::Cord::InlineRep::AppendArray(absl::string_view src,MethodIdentifier method)
```

Реализация для этой записи пока не установлена.

<a id="sym-2031469"></a>

## absl::Cord::InlineRep::FindFlatStartPiece

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 835 · prototype

```
absl::string_view absl::Cord::InlineRep::FindFlatStartPiece() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2031470"></a>

## absl::Cord::InlineRep::MakeFlatWithExtraCapacity

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 839 · prototype

```
CordRepFlat * absl::Cord::InlineRep::MakeFlatWithExtraCapacity(size_t extra)
```

[Разбор связанной реализации](symbols-2032.md#sym-2031536)

Комментарий исходника

```
Creates a CordRepFlat instance from the current inlined data with `extra'
bytes of desired additional capacity.
```

<a id="sym-2031471"></a>

## absl::Cord::InlineRep::SetTree

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 846 · prototype

```
void absl::Cord::InlineRep::SetTree(CordRep * rep,const CordzUpdateScope & scope)
```

[Разбор связанной реализации](symbols-2032.md#sym-2031539)

Комментарий исходника

```
Sets the tree value for this instance. `rep` must not be null.
Requires the current instance to hold a tree, and a lock to be held on
any CordzInfo referenced by this instance. The latter is enforced through
the CordzUpdateScope argument. If the current instance is sampled, then
the CordzInfo instance is updated to reference the new `rep` value.
```

<a id="sym-2031472"></a>

## absl::Cord::InlineRep::SetTreeOrEmpty

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 850 · prototype

```
void absl::Cord::InlineRep::SetTreeOrEmpty(CordRep * rep,const CordzUpdateScope & scope)
```

[Разбор связанной реализации](symbols-2032.md#sym-2031540)

Комментарий исходника

```
Identical to SetTree(), except that `rep` is allowed to be null, in
which case the current instance is reset to an empty value.
```

<a id="sym-2031473"></a>

## absl::Cord::InlineRep::EmplaceTree

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 856 · prototype

```
void absl::Cord::InlineRep::EmplaceTree(CordRep * rep,MethodIdentifier method)
```

[Разбор связанной реализации](symbols-2032.md#sym-2031537)

Комментарий исходника

```
Sets the tree value for this instance, and randomly samples this cord.
This function disregards existing contents in `data_`, and should be
called when a Cord is 'promoted' from an 'uninitialized' or 'inlined'
value to a non-inlined (tree / ring) value.
```

<a id="sym-2031474"></a>

## absl::Cord::InlineRep::EmplaceTree

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 860 · prototype

```
void absl::Cord::InlineRep::EmplaceTree(CordRep * rep,const InlineData & parent,MethodIdentifier method)
```

[Разбор связанной реализации](symbols-2032.md#sym-2031538)

Комментарий исходника

```
Identical to EmplaceTree, except that it copies the parent stack from
the provided `parent` data if the parent is sampled.
```

<a id="sym-2031475"></a>

## absl::Cord::InlineRep::CommitTree

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 866 · prototype

```
void absl::Cord::InlineRep::CommitTree(const CordRep * old_rep,CordRep * rep,const CordzUpdateScope & scope,MethodIdentifier method)
```

[Разбор связанной реализации](symbols-2032.md#sym-2031541)

Комментарий исходника

```
Commits the change of a newly created, or updated `rep` root value into
this cord. `old_rep` indicates the old (inlined or tree) value of the
cord, and determines if the commit invokes SetTree() or EmplaceTree().
```

<a id="sym-2031476"></a>

## absl::Cord::InlineRep::AppendTreeToInlined

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 869 · prototype

```
void absl::Cord::InlineRep::AppendTreeToInlined(CordRep * tree,MethodIdentifier method)
```

Реализация для этой записи пока не установлена.

<a id="sym-2031477"></a>

## absl::Cord::InlineRep::AppendTreeToTree

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 870 · prototype

```
void absl::Cord::InlineRep::AppendTreeToTree(CordRep * tree,MethodIdentifier method)
```

Реализация для этой записи пока не установлена.

<a id="sym-2031478"></a>

## absl::Cord::InlineRep::AppendTree

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 871 · prototype

```
void absl::Cord::InlineRep::AppendTree(CordRep * tree,MethodIdentifier method)
```

Реализация для этой записи пока не установлена.

<a id="sym-2031479"></a>

## absl::Cord::InlineRep::PrependTreeToInlined

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 872 · prototype

```
void absl::Cord::InlineRep::PrependTreeToInlined(CordRep * tree,MethodIdentifier method)
```

Реализация для этой записи пока не установлена.

<a id="sym-2031480"></a>

## absl::Cord::InlineRep::PrependTreeToTree

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 873 · prototype

```
void absl::Cord::InlineRep::PrependTreeToTree(CordRep * tree,MethodIdentifier method)
```

Реализация для этой записи пока не установлена.

<a id="sym-2031481"></a>

## absl::Cord::InlineRep::PrependTree

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 874 · prototype

```
void absl::Cord::InlineRep::PrependTree(CordRep * tree,MethodIdentifier method)
```

Реализация для этой записи пока не установлена.

<a id="sym-2031482"></a>

## absl::Cord::InlineRep::IsSame

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 876 · function

```
bool absl::Cord::InlineRep::IsSame(const InlineRep & other) const
```

AST · строки 876–878

```
877 Возвращает memcmp(&data_, &other.data_, sizeof(data_)) == 0
```

<a id="sym-2031483"></a>

## absl::Cord::InlineRep::CopyTo

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 879 · function

```
void absl::Cord::InlineRep::CopyTo(std::string * dst) const
```

AST · строки 879–888

```
883 Вызывает absl::strings_internal::STLStringResizeUninitialized(dst, kMaxInline)
884 Вызывает memcpy(&(*dst)[0], data_.as_chars(), kMaxInline)
887 Вызывает dst->erase(inline_size())
```

<a id="sym-2031484"></a>

## absl::Cord::InlineRep::CopyToArray

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 891 · prototype

```
void absl::Cord::InlineRep::CopyToArray(char * dst) const
```

[Разбор связанной реализации](symbols-2032.md#sym-2031543)

Комментарий исходника

```
Copies the inline contents into `dst`. Assumes the cord is not empty.
```

<a id="sym-2031485"></a>

## absl::Cord::InlineRep::is_tree

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 893 · function

```
bool absl::Cord::InlineRep::is_tree() const
```

Возвращает результат data_.is_tree без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 893–893

```
893 Возвращает data_.is_tree()
```

<a id="sym-2031486"></a>

## absl::Cord::InlineRep::is_profiled

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 896 · function

```
bool absl::Cord::InlineRep::is_profiled() const
```

AST · строки 896–896

```
896 Возвращает data_.is_tree() && data_.is_profiled()
```

<a id="sym-2031487"></a>

## absl::Cord::InlineRep::remaining_inline_capacity

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 899 · function

```
size_t absl::Cord::InlineRep::remaining_inline_capacity() const
```

AST · строки 899–901

```
900 Возвращает data_.is_tree() ? 0 : kMaxInline - data_.inline_size()
```

<a id="sym-2031488"></a>

## absl::Cord::InlineRep::cordz_info

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 904 · function

```
absl::cord_internal::CordzInfo * absl::Cord::InlineRep::cordz_info() const
```

Возвращает результат data_.cordz_info без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 904–906

```
905 Возвращает data_.cordz_info()
```

<a id="sym-2031489"></a>

## absl::Cord::InlineRep::set_cordz_info

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 909 · function

```
void absl::Cord::InlineRep::set_cordz_info(cord_internal::CordzInfo * cordz_info)
```

AST · строки 909–912

```
910 Вызывает assert(cordz_info != nullptr)
911 Вызывает data_.set_cordz_info(cordz_info)
```

<a id="sym-2031490"></a>

## absl::Cord::InlineRep::clear_cordz_info

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 915 · function

```
void absl::Cord::InlineRep::clear_cordz_info()
```

Передаёт управление data_.clear_cordz_info без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 915–915

```
915 Вызывает data_.clear_cordz_info()
```

<a id="sym-2031491"></a>

## absl::Cord::InlineRep::AssignSlow

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 920 · prototype

```
void absl::Cord::InlineRep::AssignSlow(const InlineRep & src)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1129](symbols-2032.md#sym-2031527)

<a id="sym-2031492"></a>

## absl::Cord::InlineRep::UnrefTree

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 922 · prototype

```
void absl::Cord::InlineRep::UnrefTree()
```

Комментарий исходника

```
Unrefs the tree and stops profiling.
```

<a id="sym-2031493"></a>

## absl::Cord::InlineRep::ResetToEmpty

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 924 · function

```
void absl::Cord::InlineRep::ResetToEmpty()
```

AST · строки 924–924

```
924 Записывает в data_ значение {}
```

<a id="sym-2031494"></a>

## absl::Cord::InlineRep::set_inline_size

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 926 · function

```
void absl::Cord::InlineRep::set_inline_size(size_t size)
```

Передаёт управление data_.set_inline_size с аргументами size. Сам вызов записан как отдельная инструкция.

AST · строки 926–926

```
926 Вызывает data_.set_inline_size(size)
```

<a id="sym-2031495"></a>

## absl::Cord::InlineRep::inline_size

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 927 · function

```
size_t absl::Cord::InlineRep::inline_size() const
```

Возвращает результат data_.inline_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 927–927

```
927 Возвращает data_.inline_size()
```

<a id="sym-2031496"></a>

## absl::Cord::InlineRep::MaybeRemoveEmptyCrcNode

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 934 · prototype

```
void absl::Cord::InlineRep::MaybeRemoveEmptyCrcNode()
```

[Разбор связанной реализации](symbols-2032.md#sym-2031544)

Комментарий исходника

```
Empty cords that carry a checksum have a CordRepCrc node with a null
child node. The code can avoid lots of special cases where it would
otherwise transition from tree to inline storage if we just remove the
CordRepCrc node before mutations. Must never be called inside a
CordzUpdateScope since it untracks the cordz info.
```

<a id="sym-2031497"></a>

## absl::Cord::GetFlatAux

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 941 · prototype

```
bool absl::Cord::GetFlatAux(absl::cord_internal::CordRep * rep,absl::string_view * fragment)
```

Комментарий исходника

```
Helper for GetFlat() and TryFlat().
```

<a id="sym-2031498"></a>

## absl::Cord::ForEachChunkAux

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 945 · prototype

```
void absl::Cord::ForEachChunkAux(absl::cord_internal::CordRep * rep,absl::FunctionRef<void (absl::string_view)> callback)
```

Комментарий исходника

```
Helper for ForEachChunk().
```

<a id="sym-2031499"></a>

## absl::Cord::DestroyCordSlow

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 950 · prototype

```
void absl::Cord::DestroyCordSlow()
```

Комментарий исходника

```
The destructor for non-empty Cords.
```

<a id="sym-2031500"></a>

## absl::Cord::CopyToArraySlowPath

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 953 · prototype

```
void absl::Cord::CopyToArraySlowPath(char * dst) const
```

Комментарий исходника

```
Out-of-line implementation of slower parts of logic.
```

<a id="sym-2031501"></a>

## absl::Cord::CompareSlowPath

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 954 · prototype

```
int absl::Cord::CompareSlowPath(absl::string_view rhs,size_t compared_size,size_t size_to_compare) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2031502"></a>

## absl::Cord::CompareSlowPath

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 956 · prototype

```
int absl::Cord::CompareSlowPath(const Cord & rhs,size_t compared_size,size_t size_to_compare) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2031503"></a>

## absl::Cord::EqualsImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 958 · prototype

```
bool absl::Cord::EqualsImpl(absl::string_view rhs,size_t size_to_compare) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1406](symbols-2032.md#sym-2031566) · [строка 1412](symbols-2032.md#sym-2031567)

<a id="sym-2031504"></a>

## absl::Cord::EqualsImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 959 · prototype

```
bool absl::Cord::EqualsImpl(const Cord & rhs,size_t size_to_compare) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1406](symbols-2032.md#sym-2031566) · [строка 1412](symbols-2032.md#sym-2031567)

<a id="sym-2031505"></a>

## absl::Cord::CompareImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 960 · prototype

```
int absl::Cord::CompareImpl(const Cord & rhs) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1398](symbols-2032.md#sym-2031565)

<a id="sym-2031506"></a>

## absl::Cord::GetFirstChunk

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 965 · prototype

```
absl::string_view absl::Cord::GetFirstChunk(const Cord & c)
```

Реализация для этой записи пока не установлена.

<a id="sym-2031507"></a>

## absl::Cord::GetFirstChunk

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 966 · prototype

```
absl::string_view absl::Cord::GetFirstChunk(absl::string_view sv)
```

Реализация для этой записи пока не установлена.

<a id="sym-2031508"></a>

## absl::Cord::TakeRep

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 970 · prototype

```
absl::cord_internal::CordRep * absl::Cord::TakeRep() const
```

Комментарий исходника

```
Returns a new reference to contents_.tree(), or steals an existing
reference if called on an rvalue.
```

<a id="sym-2031509"></a>

## absl::Cord::TakeRep

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 971 · prototype

```
absl::cord_internal::CordRep * absl::Cord::TakeRep()
```

Реализация для этой записи пока не установлена.

<a id="sym-2031510"></a>

## absl::Cord::AppendImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 975 · prototype

```
void absl::Cord::AppendImpl(C && src)
```

Комментарий исходника

```
Helper for Append().
```

<a id="sym-2031511"></a>

## absl::Cord::AppendPrecise

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 981 · prototype

```
void absl::Cord::AppendPrecise(absl::string_view src,MethodIdentifier method)
```

Комментарий исходника

```
Appends / Prepends `src` to this instance, using precise sizing.
This method does explicitly not attempt to use any spare capacity
in any pending last added private owned flat.
Requires `src` to be <= kMaxFlatLength.
```

<a id="sym-2031512"></a>

## absl::Cord::PrependPrecise

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 982 · prototype

```
void absl::Cord::PrependPrecise(absl::string_view src,MethodIdentifier method)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1371](symbols-2032.md#sym-2031562)

<a id="sym-2031513"></a>

## absl::Cord::GetAppendBufferSlowPath

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 984 · prototype

```
CordBuffer absl::Cord::GetAppendBufferSlowPath(size_t block_size,size_t capacity,size_t min_capacity)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1377](symbols-2032.md#sym-2031563) · [строка 1387](symbols-2032.md#sym-2031564)

<a id="sym-2031514"></a>

## absl::Cord::PrependArray

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 989 · prototype

```
void absl::Cord::PrependArray(absl::string_view src,MethodIdentifier method)
```

Комментарий исходника

```
Prepends the provided data to this instance. `method` contains the public
API method for this action which is tracked for Cordz sampling purposes.
```

<a id="sym-2031515"></a>

## absl::Cord::AssignLargeString

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 993 · prototype

```
Cord & absl::Cord::AssignLargeString(std::string && src)
```

Комментарий исходника

```
Assigns the value in 'src' to this instance, 'stealing' its contents.
Requires src.length() > kMaxBytesToCopy.
```

<a id="sym-2031516"></a>

## absl::Cord::HashFragmented

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 997 · function

```
H absl::Cord::HashFragmented(H hash_state) const
```

AST · строки 997–1004

```
998 Объявляет — typename H::AbslInternalPiecewiseCombiner combiner;
999 Вызывает ForEachChunk([&combiner, &hash_state](absl::string_view chunk) { hash_state = combiner.add_buffer(std::move(hash_state), chunk.data(), chunk.size()); })
1003 Возвращает H::combine(combiner.finalize(std::move(hash_state)), size())
```

<a id="sym-2031517"></a>

## absl::Cord::HashFragmented::__anoneb3f6ad50102

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 999 · function

```
absl::Cord::HashFragmented::__anoneb3f6ad50102(absl::string_view chunk)
```

Лямбда AST · строки 999–1002

```
999 Захват лямбды — [&combiner, &hash_state]
1000 Записывает в hash_state значение combiner.add_buffer(std::move(hash_state), chunk.data(), chunk.size())
```

<a id="sym-2031518"></a>

## absl::operator <<

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1014 · prototype

```
ABSL_NAMESPACE_BEGIN std::ostream & absl::operator <<(std::ostream & out,const Cord & cord)
```

Комментарий исходника

```
allow a Cord to be logged
```

<a id="sym-2031519"></a>

## absl::cord_internal::SmallMemmove

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1025 · function

```
void absl::cord_internal::SmallMemmove(char * dst,const char * src,size_t n)
```

AST · строки 1025–1059

```
1026 Если (n >= 8)
1027   Вызывает assert(n <= 15)
1028   Объявляет — uint64_t buf1;
1029   Объявляет — uint64_t buf2;
1030   Вызывает memcpy(&buf1, src, 8)
1031   Вызывает memcpy(&buf2, src + n - 8, 8)
1032   Если (nullify_tail)
1033     Вызывает memset(dst + 7, 0, 8)
1035   Вызывает memcpy(dst, &buf1, 8)
1036   Вызывает memcpy(dst + n - 8, &buf2, 8)
1037 Иначе
1037   Если (n >= 4)
1038     Объявляет — uint32_t buf1;
1039     Объявляет — uint32_t buf2;
1040     Вызывает memcpy(&buf1, src, 4)
1041     Вызывает memcpy(&buf2, src + n - 4, 4)
1042     Если (nullify_tail)
1043       Вызывает memset(dst + 4, 0, 4)
1044       Вызывает memset(dst + 7, 0, 8)
1046     Вызывает memcpy(dst, &buf1, 4)
1047     Вызывает memcpy(dst + n - 4, &buf2, 4)
1048   Иначе
1049     Если (n != 0)
1050       Записывает в dst[0] значение src[0]
1051       Записывает в dst[n / 2] значение src[n / 2]
1052       Записывает в dst[n - 1] значение src[n - 1]
1054     Если (nullify_tail)
1055       Вызывает memset(dst + 7, 0, 8)
1056       Вызывает memset(dst + n, 0, 8)
```

<a id="sym-2031520"></a>

## absl::cord_internal::InitializeCordRepExternal

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1063 · prototype

```
void absl::cord_internal::InitializeCordRepExternal(absl::string_view data,CordRepExternal * rep)
```

Комментарий исходника

```
Does non-template-specific `CordRepExternal` initialization.
Requires `data` to be non-empty.
```

<a id="sym-2031521"></a>

## absl::cord_internal::NewExternalRep

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1069 · function

```
CordRep * absl::cord_internal::NewExternalRep(absl::string_view data,Releaser && releaser)
```

AST · строки 1069–1076

```
1070 Вызывает assert(!data.empty())
1071 Операция — using ReleaserType = absl::decay_t<Releaser>;
1072 Объявляет — CordRepExternal* rep = new CordRepExternalImpl<ReleaserType>( std::forward<Releaser>(releaser), 0);
1074 Вызывает InitializeCordRepExternal(data, rep)
1075 Возвращает rep
```

<a id="sym-2031522"></a>

## absl::cord_internal::NewExternalRep

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1081 · function

```
CordRep * absl::cord_internal::NewExternalRep(absl::string_view data,void (& releaser)(absl::string_view))
```

Возвращает результат NewExternalRep с аргументами data, &releaser. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1081–1084

```
1083 Возвращает NewExternalRep(data, &releaser)
```

<a id="sym-2031523"></a>

## absl::MakeCordFromExternal

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1089 · function

```
Cord absl::MakeCordFromExternal(absl::string_view data,Releaser && releaser)
```

AST · строки 1089–1102

```
1090 Объявляет — Cord cord;
1091 Если (ABSL_PREDICT_TRUE(!data.empty()))
1092   Вызывает cord.contents_.EmplaceTree(::absl::cord_internal::NewExternalRep( data, std::forward<Releaser>(releaser)), Cord::MethodIdentifier::kMakeCordFromExternal)
1095 Иначе
1096   Операция — using ReleaserType = absl::decay_t<Releaser>;
1097   Вызывает cord_internal::InvokeReleaser( cord_internal::Rank0{}, ReleaserType(std::forward<Releaser>(releaser)), data)
1101 Возвращает cord
```

<a id="sym-2031524"></a>

## absl::Cord::InlineRep::InlineRep

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1104 · function

```
absl::Cord::InlineRep::InlineRep(cord_internal::InlineData data)
```

Границы Ctags · строки 1104–1105

```
1105 Пустое тело функции.
```

<a id="sym-2031525"></a>

## absl::Cord::InlineRep::InlineRep

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1107 · function

```
absl::Cord::InlineRep::InlineRep(const Cord::InlineRep & src)
```

Границы Ctags · строки 1107–1115

```
1109 Если (CordRep* tree = src.tree())
1110   Вызывает EmplaceTree(CordRep::Ref(tree), src.data_, CordzUpdateTracker::kConstructorCord)
1112 Иначе
1113   Записывает в data_ значение src.data_
```

<a id="sym-2031526"></a>

## absl::Cord::InlineRep::InlineRep

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1117 · function

```
absl::Cord::InlineRep::InlineRep(Cord::InlineRep && src)
```

Передаёт управление src.ResetToEmpty без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 1117–1119

```
1118 Вызывает src.ResetToEmpty()
```

<a id="sym-2031527"></a>

## absl::Cord::InlineRep::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1121 · function

```
Cord::InlineRep & absl::Cord::InlineRep::operator =(const Cord::InlineRep & src)
```

Границы Ctags · строки 1121–1131

```
1122 Если (this == &src)
1123   Возвращает *this
1125 Если (!is_tree() && !src.is_tree())
1126   Записывает в data_ значение src.data_
1127   Возвращает *this
1129 Вызывает AssignSlow(src)
1130 Возвращает *this
```

<a id="sym-2031528"></a>

## absl::Cord::InlineRep::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1133 · function

```
Cord::InlineRep & absl::Cord::InlineRep::operator =(Cord::InlineRep && src)
```

Границы Ctags · строки 1133–1141

```
1135 Если (is_tree())
1136   Вызывает UnrefTree()
1138 Записывает в data_ значение src.data_
1139 Вызывает src.ResetToEmpty()
1140 Возвращает *this
```

<a id="sym-2031529"></a>

## absl::Cord::InlineRep::Swap

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1143 · function

```
void absl::Cord::InlineRep::Swap(Cord::InlineRep * rhs)
```

Границы Ctags · строки 1143–1148

```
1144 Если (rhs == this)
1145   Завершает вызов без значения
1147 Вызывает std::swap(data_, rhs->data_)
```

<a id="sym-2031530"></a>

## absl::Cord::InlineRep::data

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1150 · function

```
const char * absl::Cord::InlineRep::data() const
```

Границы Ctags · строки 1150–1152

```
1151 Возвращает is_tree() ? nullptr : data_.as_chars()
```

<a id="sym-2031531"></a>

## absl::Cord::InlineRep::as_chars

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1154 · function

```
const char * absl::Cord::InlineRep::as_chars() const
```

Границы Ctags · строки 1154–1157

```
1155 Вызывает assert(!data_.is_tree())
1156 Возвращает data_.as_chars()
```

<a id="sym-2031532"></a>

## absl::Cord::InlineRep::as_tree

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1159 · function

```
absl::cord_internal::CordRep * absl::Cord::InlineRep::as_tree() const
```

Границы Ctags · строки 1159–1162

```
1160 Вызывает assert(data_.is_tree())
1161 Возвращает data_.as_tree()
```

<a id="sym-2031533"></a>

## absl::Cord::InlineRep::tree

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1164 · function

```
absl::cord_internal::CordRep * absl::Cord::InlineRep::tree() const
```

Границы Ctags · строки 1164–1170

```
1165 Если (is_tree())
1166   Возвращает as_tree()
1167 Иначе
1168   Возвращает nullptr
```

<a id="sym-2031534"></a>

## absl::Cord::InlineRep::empty

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1172 · function

```
bool absl::Cord::InlineRep::empty() const
```

Возвращает результат data_.is_empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1172–1172

```
1172 Возвращает data_.is_empty()
```

<a id="sym-2031535"></a>

## absl::Cord::InlineRep::size

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1174 · function

```
size_t absl::Cord::InlineRep::size() const
```

Границы Ctags · строки 1174–1176

```
1175 Возвращает is_tree() ? as_tree()->length : inline_size()
```

<a id="sym-2031536"></a>

## absl::Cord::InlineRep::MakeFlatWithExtraCapacity

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1178 · function

```
cord_internal::CordRepFlat * absl::Cord::InlineRep::MakeFlatWithExtraCapacity(size_t extra)
```

Границы Ctags · строки 1178–1186

```
1180 Операция — static_assert(cord_internal::kMinFlatLength >= sizeof(data_), "");
1181 Объявляет — size_t len = data_.inline_size();
1182 Объявляет — auto* result = CordRepFlat::New(len + extra);
1183 Записывает в result->length значение len
1184 Вызывает memcpy(result->Data(), data_.as_chars(), InlineRep::kMaxInline)
1185 Возвращает result
```

<a id="sym-2031537"></a>

## absl::Cord::InlineRep::EmplaceTree

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1188 · function

```
void absl::Cord::InlineRep::EmplaceTree(CordRep * rep,MethodIdentifier method)
```

Границы Ctags · строки 1188–1193

```
1190 Вызывает assert(rep)
1191 Вызывает data_.make_tree(rep)
1192 Вызывает CordzInfo::MaybeTrackCord(data_, method)
```

<a id="sym-2031538"></a>

## absl::Cord::InlineRep::EmplaceTree

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1195 · function

```
void absl::Cord::InlineRep::EmplaceTree(CordRep * rep,const InlineData & parent,MethodIdentifier method)
```

Границы Ctags · строки 1195–1199

```
1197 Вызывает data_.make_tree(rep)
1198 Вызывает CordzInfo::MaybeTrackCord(data_, parent, method)
```

<a id="sym-2031539"></a>

## absl::Cord::InlineRep::SetTree

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1201 · function

```
void absl::Cord::InlineRep::SetTree(CordRep * rep,const CordzUpdateScope & scope)
```

Границы Ctags · строки 1201–1207

```
1203 Вызывает assert(rep)
1204 Вызывает assert(data_.is_tree())
1205 Вызывает data_.set_tree(rep)
1206 Вызывает scope.SetCordRep(rep)
```

<a id="sym-2031540"></a>

## absl::Cord::InlineRep::SetTreeOrEmpty

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1209 · function

```
void absl::Cord::InlineRep::SetTreeOrEmpty(CordRep * rep,const CordzUpdateScope & scope)
```

Границы Ctags · строки 1209–1218

```
1211 Вызывает assert(data_.is_tree())
1212 Если (rep)
1213   Вызывает data_.set_tree(rep)
1214 Иначе
1215   Записывает в data_ значение {}
1217 Вызывает scope.SetCordRep(rep)
```

<a id="sym-2031541"></a>

## absl::Cord::InlineRep::CommitTree

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1220 · function

```
void absl::Cord::InlineRep::CommitTree(const CordRep * old_rep,CordRep * rep,const CordzUpdateScope & scope,MethodIdentifier method)
```

Границы Ctags · строки 1220–1228

```
1223 Если (old_rep)
1224   Вызывает SetTree(rep, scope)
1225 Иначе
1226   Вызывает EmplaceTree(rep, method)
```

<a id="sym-2031542"></a>

## absl::Cord::InlineRep::clear

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1230 · function

```
absl::cord_internal::CordRep * absl::Cord::InlineRep::clear()
```

Границы Ctags · строки 1230–1237

```
1231 Если (is_tree())
1232   Вызывает CordzInfo::MaybeUntrackCord(cordz_info())
1234 Объявляет — absl::cord_internal::CordRep* result = tree();
1235 Вызывает ResetToEmpty()
1236 Возвращает result
```

<a id="sym-2031543"></a>

## absl::Cord::InlineRep::CopyToArray

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1239 · function

```
void absl::Cord::InlineRep::CopyToArray(char * dst) const
```

Границы Ctags · строки 1239–1244

```
1240 Вызывает assert(!is_tree())
1241 Объявляет — size_t n = inline_size();
1242 Вызывает assert(n != 0)
1243 Вызывает cord_internal::SmallMemmove(dst, data_.as_chars(), n)
```

<a id="sym-2031544"></a>

## absl::Cord::InlineRep::MaybeRemoveEmptyCrcNode

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1246 · function

```
void absl::Cord::InlineRep::MaybeRemoveEmptyCrcNode()
```

Границы Ctags · строки 1246–1256

```
1247 Объявляет — CordRep* rep = tree();
1248 Если (rep == nullptr || ABSL_PREDICT_TRUE(rep->length > 0))
1249   Завершает вызов без значения
1251 Вызывает assert(rep->IsCrc())
1252 Вызывает assert(rep->crc()->child == nullptr)
1253 Вызывает CordzInfo::MaybeUntrackCord(cordz_info())
1254 Вызывает CordRep::Unref(rep)
1255 Вызывает ResetToEmpty()
```

<a id="sym-2031545"></a>

## absl::Cord::Cord

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1258 · function

```
absl::Cord::Cord()
```

AST · строки 1258–1258

```
1258 Пустое тело функции.
```

<a id="sym-2031546"></a>

## absl::Cord::Cord

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1260 · function

```
absl::Cord::Cord(absl::string_view src)
```

AST · строки 1260–1261

```
1261 Инициализирует — : Cord(src, CordzUpdateTracker::kConstructorString)
1261 Пустое тело функции.
```

<a id="sym-2031547"></a>

## absl::Cord::Cord

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1264 · function

```
absl::Cord::Cord(strings_internal::StringConstant<T>)
```

AST · строки 1264–1271

```
1265 Инициализирует — : contents_(strings_internal::StringConstant<T>::value.size() <= cord_internal::kMaxInline ? cord_internal::InlineData( strings_internal::StringConstant<T>::value) : cord_internal::InlineData( &cord_internal::ConstInitExternalStorage< strings_internal::StringConstant<T>>::value))
1271 Пустое тело функции.
```

<a id="sym-2031548"></a>

## absl::Cord::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1273 · function

```
Cord & absl::Cord::operator =(const Cord & x)
```

Границы Ctags · строки 1273–1276

```
1274 Записывает в contents_ значение x.contents_
1275 Возвращает *this
```

<a id="sym-2031549"></a>

## absl::Cord::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1279 · function

```
Cord & absl::Cord::operator =(T && src)
```

Границы Ctags · строки 1279–1285

```
1280 Если (src.size() <= cord_internal::kMaxBytesToCopy)
1281   Возвращает operator=(absl::string_view(src))
1282 Иначе
1283   Возвращает AssignLargeString(std::forward<T>(src))
```

<a id="sym-2031550"></a>

## absl::Cord::Cord

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1287 · function

```
absl::Cord::Cord(const Cord & src)
```

AST · строки 1287–1287

```
1287 Инициализирует — : contents_(src.contents_)
1287 Пустое тело функции.
```

<a id="sym-2031551"></a>

## absl::Cord::Cord

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1289 · function

```
absl::Cord::Cord(Cord && src)
```

AST · строки 1289–1289

```
1289 Инициализирует — : contents_(std::move(src.contents_))
1289 Пустое тело функции.
```

<a id="sym-2031552"></a>

## absl::Cord::swap

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1291 · function

```
void absl::Cord::swap(Cord & other)
```

Передаёт управление contents_.Swap с аргументами &other.contents_. Сам вызов записан как отдельная инструкция.

AST · строки 1291–1293

```
1292 Вызывает contents_.Swap(&other.contents_)
```

<a id="sym-2031553"></a>

## absl::Cord::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1295 · function

```
Cord & absl::Cord::operator =(Cord && x)
```

Границы Ctags · строки 1295–1298

```
1296 Записывает в contents_ значение std::move(x.contents_)
1297 Возвращает *this
```

<a id="sym-2031554"></a>

## absl::Cord::size

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1302 · function

```
size_t absl::Cord::size() const
```

Возвращает результат contents_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1302–1305

```
1304 Возвращает contents_.size()
```

<a id="sym-2031555"></a>

## absl::Cord::empty

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1307 · function

```
bool absl::Cord::empty() const
```

AST · строки 1307–1307

```
1307 Возвращает size() == 0
```

<a id="sym-2031556"></a>

## absl::Cord::EstimatedMemoryUsage

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1309 · function

```
size_t absl::Cord::EstimatedMemoryUsage(CordMemoryAccounting accounting_method) const
```

AST · строки 1309–1320

```
1311 Объявляет — size_t result = sizeof(Cord);
1312 Если (const absl::cord_internal::CordRep* rep = contents_.tree())
1313   Если (accounting_method == CordMemoryAccounting::kFairShare)
1314     Обновляет result операцией += с cord_internal::GetEstimatedFairShareMemoryUsage(rep)
1315   Иначе
1316     Обновляет result операцией += с cord_internal::GetEstimatedMemoryUsage(rep)
1319 Возвращает result
```

<a id="sym-2031557"></a>

## absl::Cord::TryFlat

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1322 · function

```
absl::optional<absl::string_view> absl::Cord::TryFlat() const
```

AST · строки 1322–1332

```
1323 Объявляет — absl::cord_internal::CordRep* rep = contents_.tree();
1324 Если (rep == nullptr)
1325   Возвращает absl::string_view(contents_.data(), contents_.size())
1327 Объявляет — absl::string_view fragment;
1328 Если (GetFlatAux(rep, &fragment))
1329   Возвращает fragment
1331 Возвращает absl::nullopt
```

<a id="sym-2031558"></a>

## absl::Cord::Flatten

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1334 · function

```
absl::string_view absl::Cord::Flatten()
```

AST · строки 1334–1345

```
1335 Объявляет — absl::cord_internal::CordRep* rep = contents_.tree();
1336 Если (rep == nullptr)
1337   Возвращает absl::string_view(contents_.data(), contents_.size())
1338 Иначе
1339   Объявляет — absl::string_view already_flat_contents;
1340   Если (GetFlatAux(rep, &already_flat_contents))
1341     Возвращает already_flat_contents
1344 Возвращает FlattenSlowPath()
```

<a id="sym-2031559"></a>

## absl::Cord::Append

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1347 · function

```
void absl::Cord::Append(absl::string_view src)
```

Передаёт управление contents_.AppendArray с аргументами src, CordzUpdateTracker::kAppendString. Сам вызов записан как отдельная инструкция.

AST · строки 1347–1349

```
1348 Вызывает contents_.AppendArray(src, CordzUpdateTracker::kAppendString)
```

<a id="sym-2031560"></a>

## absl::Cord::Prepend

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1351 · function

```
void absl::Cord::Prepend(absl::string_view src)
```

Передаёт управление PrependArray с аргументами src, CordzUpdateTracker::kPrependString. Сам вызов записан как отдельная инструкция.

AST · строки 1351–1353

```
1352 Вызывает PrependArray(src, CordzUpdateTracker::kPrependString)
```

<a id="sym-2031561"></a>

## absl::Cord::Append

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1355 · function

```
void absl::Cord::Append(CordBuffer buffer)
```

AST · строки 1355–1363

```
1356 Если (ABSL_PREDICT_FALSE(buffer.length() == 0))
1356   Завершает вызов без значения
1357 Объявляет — absl::string_view short_value;
1358 Если (CordRep* rep = buffer.ConsumeValue(short_value))
1359   Вызывает contents_.AppendTree(rep, CordzUpdateTracker::kAppendCordBuffer)
1360 Иначе
1361   Вызывает AppendPrecise(short_value, CordzUpdateTracker::kAppendCordBuffer)
```

<a id="sym-2031562"></a>

## absl::Cord::Prepend

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1365 · function

```
void absl::Cord::Prepend(CordBuffer buffer)
```

AST · строки 1365–1373

```
1366 Если (ABSL_PREDICT_FALSE(buffer.length() == 0))
1366   Завершает вызов без значения
1367 Объявляет — absl::string_view short_value;
1368 Если (CordRep* rep = buffer.ConsumeValue(short_value))
1369   Вызывает contents_.PrependTree(rep, CordzUpdateTracker::kPrependCordBuffer)
1370 Иначе
1371   Вызывает PrependPrecise(short_value, CordzUpdateTracker::kPrependCordBuffer)
```

<a id="sym-2031563"></a>

## absl::Cord::GetAppendBuffer

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1375 · function

```
CordBuffer absl::Cord::GetAppendBuffer(size_t capacity,size_t min_capacity)
```

AST · строки 1375–1378

```
1376 Если (empty())
1376   Возвращает CordBuffer::CreateWithDefaultLimit(capacity)
1377 Возвращает GetAppendBufferSlowPath(0, capacity, min_capacity)
```

<a id="sym-2031564"></a>

## absl::Cord::GetCustomAppendBuffer

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1380 · function

```
CordBuffer absl::Cord::GetCustomAppendBuffer(size_t block_size,size_t capacity,size_t min_capacity)
```

AST · строки 1380–1388

```
1383 Если (empty())
1384   Возвращает block_size ? CordBuffer::CreateWithCustomLimit(block_size, capacity) : CordBuffer::CreateWithDefaultLimit(capacity)
1387 Возвращает GetAppendBufferSlowPath(block_size, capacity, min_capacity)
```

<a id="sym-2031565"></a>

## absl::Cord::Compare

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1393 · function

```
int absl::Cord::Compare(const Cord & rhs) const
```

AST · строки 1393–1399

```
1394 Если (!contents_.is_tree() && !rhs.contents_.is_tree())
1395   Возвращает contents_.data_.Compare(rhs.contents_.data_)
1398 Возвращает CompareImpl(rhs)
```

<a id="sym-2031566"></a>

## absl::Cord::StartsWith

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1402 · function

```
bool absl::Cord::StartsWith(const Cord & rhs) const
```

AST · строки 1402–1407

```
1403 Если (contents_.IsSame(rhs.contents_))
1403   Возвращает true
1404 Объявляет — size_t rhs_size = rhs.size();
1405 Если (size() < rhs_size)
1405   Возвращает false
1406 Возвращает EqualsImpl(rhs, rhs_size)
```

<a id="sym-2031567"></a>

## absl::Cord::StartsWith

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1409 · function

```
bool absl::Cord::StartsWith(absl::string_view rhs) const
```

AST · строки 1409–1413

```
1410 Объявляет — size_t rhs_size = rhs.size();
1411 Если (size() < rhs_size)
1411   Возвращает false
1412 Возвращает EqualsImpl(rhs, rhs_size)
```

<a id="sym-2031568"></a>

## absl::Cord::ChunkIterator::InitTree

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1415 · function

```
void absl::Cord::ChunkIterator::InitTree(cord_internal::CordRep * tree)
```

Границы Ctags · строки 1415–1423

```
1416 Записывает в tree значение cord_internal::SkipCrcNode(tree)
1417 Если (tree->tag == cord_internal::BTREE)
1418   Записывает в current_chunk_ значение btree_reader_.Init(tree->btree())
1419 Иначе
1420   Записывает в current_leaf_ значение tree
1421   Записывает в current_chunk_ значение cord_internal::EdgeData(tree)
```

<a id="sym-2031569"></a>

## absl::Cord::ChunkIterator::ChunkIterator

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1425 · function

```
absl::Cord::ChunkIterator::ChunkIterator(cord_internal::CordRep * tree)
```

Границы Ctags · строки 1425–1428

```
1426 Записывает в bytes_remaining_ значение tree->length
1427 Вызывает InitTree(tree)
```

<a id="sym-2031570"></a>

## absl::Cord::ChunkIterator::ChunkIterator

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1430 · function

```
absl::Cord::ChunkIterator::ChunkIterator(const Cord * cord)
```

Границы Ctags · строки 1430–1442

```
1431 Если (CordRep* tree = cord->contents_.tree())
1432   Записывает в bytes_remaining_ значение tree->length
1433   Если (ABSL_PREDICT_TRUE(bytes_remaining_ != 0))
1434     Вызывает InitTree(tree)
1435   Иначе
1436     Записывает в current_chunk_ значение {}
1438 Иначе
1439   Записывает в bytes_remaining_ значение cord->contents_.inline_size()
1440   Записывает в current_chunk_ значение {cord->contents_.data(), bytes_remaining_}
```

<a id="sym-2031571"></a>

## absl::Cord::ChunkIterator::AdvanceBtree

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1444 · function

```
Cord::ChunkIterator & absl::Cord::ChunkIterator::AdvanceBtree()
```

Границы Ctags · строки 1444–1447

```
1445 Записывает в current_chunk_ значение btree_reader_.Next()
1446 Возвращает *this
```

<a id="sym-2031572"></a>

## absl::Cord::ChunkIterator::AdvanceBytesBtree

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1449 · function

```
void absl::Cord::ChunkIterator::AdvanceBytesBtree(size_t n)
```

Границы Ctags · строки 1449–1462

```
1450 Вызывает assert(n >= current_chunk_.size())
1451 Обновляет bytes_remaining_ операцией -= с n
1452 Если (bytes_remaining_)
1453   Если (n == current_chunk_.size())
1454     Записывает в current_chunk_ значение btree_reader_.Next()
1455   Иначе
1456     Объявляет — size_t offset = btree_reader_.length() - bytes_remaining_;
1457     Записывает в current_chunk_ значение btree_reader_.Seek(offset)
1459 Иначе
1460   Записывает в current_chunk_ значение {}
```

<a id="sym-2031573"></a>

## absl::Cord::ChunkIterator::operator ++

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1464 · function

```
Cord::ChunkIterator & absl::Cord::ChunkIterator::operator ++()
```

Границы Ctags · строки 1464–1478

```
1465 Вызывает ABSL_HARDENING_ASSERT(bytes_remaining_ > 0 && "Attempted to iterate past `end()`")
1467 Вызывает assert(bytes_remaining_ >= current_chunk_.size())
1468 Обновляет bytes_remaining_ операцией -= с current_chunk_.size()
1469 Если (bytes_remaining_ > 0)
1470   Если (btree_reader_)
1471     Возвращает AdvanceBtree()
1472   Иначе
1473     Вызывает assert(!current_chunk_.empty())
1475   Записывает в current_chunk_ значение {}
1477 Возвращает *this
```

<a id="sym-2031574"></a>

## absl::Cord::ChunkIterator::operator ++

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1480 · function

```
Cord::ChunkIterator absl::Cord::ChunkIterator::operator ++(int)
```

Границы Ctags с фрагментами · строки 1480–1484

```
1481 Объявляет — ChunkIterator tmp(*this);
1482 Фрагмент с неоднозначным синтаксисом — operator++()
1482 Операция — ;
1483 Возвращает tmp
```

<a id="sym-2031575"></a>

## absl::Cord::ChunkIterator::operator ==

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1486 · function

```
bool absl::Cord::ChunkIterator::operator ==(const ChunkIterator & other) const
```

Результат определяет оператор == для левого операнда bytes_remaining_ и правого операнда other.bytes_remaining_.

Границы Ctags · строки 1486–1488

```
1487 Возвращает bytes_remaining_ == other.bytes_remaining_
```

<a id="sym-2031576"></a>

## absl::Cord::ChunkIterator::operator !=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1490 · function

```
bool absl::Cord::ChunkIterator::operator !=(const ChunkIterator & other) const
```

Границы Ctags · строки 1490–1492

```
1491 Возвращает !(*this == other)
```

<a id="sym-2031577"></a>

## absl::Cord::ChunkIterator::operator *

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1494 · function

```
Cord::ChunkIterator::reference absl::Cord::ChunkIterator::operator *() const
```

Границы Ctags · строки 1494–1497

```
1495 Вызывает ABSL_HARDENING_ASSERT(bytes_remaining_ != 0)
1496 Возвращает current_chunk_
```

<a id="sym-2031578"></a>

## absl::Cord::ChunkIterator::operator ->

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1499 · function

```
Cord::ChunkIterator::pointer absl::Cord::ChunkIterator::operator ->() const
```

Границы Ctags · строки 1499–1502

```
1500 Вызывает ABSL_HARDENING_ASSERT(bytes_remaining_ != 0)
1501 Возвращает &current_chunk_
```

<a id="sym-2031579"></a>

## absl::Cord::ChunkIterator::RemoveChunkPrefix

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1504 · function

```
void absl::Cord::ChunkIterator::RemoveChunkPrefix(size_t n)
```

Границы Ctags · строки 1504–1508

```
1505 Вызывает assert(n < current_chunk_.size())
1506 Вызывает current_chunk_.remove_prefix(n)
1507 Обновляет bytes_remaining_ операцией -= с n
```

<a id="sym-2031580"></a>

## absl::Cord::ChunkIterator::AdvanceBytes

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1510 · function

```
void absl::Cord::ChunkIterator::AdvanceBytes(size_t n)
```

Границы Ctags · строки 1510–1521

```
1511 Вызывает assert(bytes_remaining_ >= n)
1512 Если (ABSL_PREDICT_TRUE(n < current_chunk_.size()))
1513   Вызывает RemoveChunkPrefix(n)
1514 Иначе
1514   Если (n != 0)
1515     Если (btree_reader_)
1516       Вызывает AdvanceBytesBtree(n)
1517     Иначе
1518       Записывает в bytes_remaining_ значение 0
```

<a id="sym-2031581"></a>

## absl::Cord::chunk_begin

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1523 · function

```
Cord::ChunkIterator absl::Cord::chunk_begin() const
```

Возвращает результат ChunkIterator с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1523–1525

```
1524 Возвращает ChunkIterator(this)
```

<a id="sym-2031582"></a>

## absl::Cord::chunk_end

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1527 · function

```
Cord::ChunkIterator absl::Cord::chunk_end() const
```

Возвращает результат ChunkIterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1527–1527

```
1527 Возвращает ChunkIterator()
```

<a id="sym-2031583"></a>

## absl::Cord::ChunkRange::begin

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1529 · function

```
Cord::ChunkIterator absl::Cord::ChunkRange::begin() const
```

Возвращает результат cord_->chunk_begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1529–1531

```
1530 Возвращает cord_->chunk_begin()
```

<a id="sym-2031584"></a>

## absl::Cord::ChunkRange::end

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1533 · function

```
Cord::ChunkIterator absl::Cord::ChunkRange::end() const
```

Возвращает результат cord_->chunk_end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1533–1535

```
1534 Возвращает cord_->chunk_end()
```

<a id="sym-2031585"></a>

## absl::Cord::Chunks

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1537 · function

```
Cord::ChunkRange absl::Cord::Chunks() const
```

Возвращает результат ChunkRange с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1537–1537

```
1537 Возвращает ChunkRange(this)
```

<a id="sym-2031586"></a>

## absl::Cord::CharIterator::operator ++

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1539 · function

```
Cord::CharIterator & absl::Cord::CharIterator::operator ++()
```

Границы Ctags · строки 1539–1546

```
1540 Если (ABSL_PREDICT_TRUE(chunk_iterator_->size() > 1))
1541   Вызывает chunk_iterator_.RemoveChunkPrefix(1)
1542 Иначе
1543   Операция — ++chunk_iterator_
1545 Возвращает *this
```

<a id="sym-2031587"></a>

## absl::Cord::CharIterator::operator ++

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1548 · function

```
Cord::CharIterator absl::Cord::CharIterator::operator ++(int)
```

Границы Ctags с фрагментами · строки 1548–1552

```
1549 Объявляет — CharIterator tmp(*this);
1550 Фрагмент с неоднозначным синтаксисом — operator++()
1550 Операция — ;
1551 Возвращает tmp
```

<a id="sym-2031588"></a>

## absl::Cord::CharIterator::operator ==

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1554 · function

```
bool absl::Cord::CharIterator::operator ==(const CharIterator & other) const
```

Результат определяет оператор == для левого операнда chunk_iterator_ и правого операнда other.chunk_iterator_.

Границы Ctags · строки 1554–1556

```
1555 Возвращает chunk_iterator_ == other.chunk_iterator_
```

<a id="sym-2031589"></a>

## absl::Cord::CharIterator::operator !=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1558 · function

```
bool absl::Cord::CharIterator::operator !=(const CharIterator & other) const
```

Границы Ctags · строки 1558–1560

```
1559 Возвращает !(*this == other)
```

<a id="sym-2031590"></a>

## absl::Cord::CharIterator::operator *

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1562 · function

```
Cord::CharIterator::reference absl::Cord::CharIterator::operator *() const
```

Границы Ctags · строки 1562–1564

```
1563 Возвращает *chunk_iterator_->data()
```

<a id="sym-2031591"></a>

## absl::Cord::CharIterator::operator ->

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1566 · function

```
Cord::CharIterator::pointer absl::Cord::CharIterator::operator ->() const
```

Возвращает результат chunk_iterator_->data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1566–1568

```
1567 Возвращает chunk_iterator_->data()
```

<a id="sym-2031592"></a>

## absl::Cord::AdvanceAndRead

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1570 · function

```
Cord absl::Cord::AdvanceAndRead(CharIterator * it,size_t n_bytes)
```

AST · строки 1570–1573

```
1571 Вызывает assert(it != nullptr)
1572 Возвращает it->chunk_iterator_.AdvanceAndReadBytes(n_bytes)
```

<a id="sym-2031593"></a>

## absl::Cord::Advance

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1575 · function

```
void absl::Cord::Advance(CharIterator * it,size_t n_bytes)
```

AST · строки 1575–1578

```
1576 Вызывает assert(it != nullptr)
1577 Вызывает it->chunk_iterator_.AdvanceBytes(n_bytes)
```

<a id="sym-2031594"></a>

## absl::Cord::ChunkRemaining

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1580 · function

```
absl::string_view absl::Cord::ChunkRemaining(const CharIterator & it)
```

AST · строки 1580–1582

```
1581 Возвращает *it.chunk_iterator_
```

<a id="sym-2031595"></a>

## absl::Cord::char_begin

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1584 · function

```
Cord::CharIterator absl::Cord::char_begin() const
```

Возвращает результат CharIterator с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1584–1586

```
1585 Возвращает CharIterator(this)
```

<a id="sym-2031596"></a>

## absl::Cord::char_end

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1588 · function

```
Cord::CharIterator absl::Cord::char_end() const
```

Возвращает результат CharIterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1588–1588

```
1588 Возвращает CharIterator()
```

<a id="sym-2031597"></a>

## absl::Cord::CharRange::begin

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1590 · function

```
Cord::CharIterator absl::Cord::CharRange::begin() const
```

Возвращает результат cord_->char_begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1590–1592

```
1591 Возвращает cord_->char_begin()
```

<a id="sym-2031598"></a>

## absl::Cord::CharRange::end

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1594 · function

```
Cord::CharIterator absl::Cord::CharRange::end() const
```

Возвращает результат cord_->char_end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1594–1596

```
1595 Возвращает cord_->char_end()
```

<a id="sym-2031599"></a>

## absl::Cord::Chars

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1598 · function

```
Cord::CharRange absl::Cord::Chars() const
```

Возвращает результат CharRange с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1598–1598

```
1598 Возвращает CharRange(this)
```

<a id="sym-2031600"></a>

## absl::Cord::ForEachChunk

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1600 · function

```
void absl::Cord::ForEachChunk(absl::FunctionRef<void (absl::string_view)> callback) const
```

AST · строки 1600–1608

```
1602 Объявляет — absl::cord_internal::CordRep* rep = contents_.tree();
1603 Если (rep == nullptr)
1604   Вызывает callback(absl::string_view(contents_.data(), contents_.size()))
1605 Иначе
1606   Вызывает ForEachChunkAux(rep, callback)
```

<a id="sym-2031601"></a>

## absl::operator ==

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1611 · function

```
bool absl::operator ==(const Cord & lhs,const Cord & rhs)
```

AST · строки 1611–1616

```
1612 Если (lhs.contents_.IsSame(rhs.contents_))
1612   Возвращает true
1613 Объявляет — size_t rhs_size = rhs.size();
1614 Если (lhs.size() != rhs_size)
1614   Возвращает false
1615 Возвращает lhs.EqualsImpl(rhs, rhs_size)
```

<a id="sym-2031602"></a>

## absl::operator !=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1618 · function

```
bool absl::operator !=(const Cord & x,const Cord & y)
```

AST · строки 1618–1618

```
1618 Возвращает !(x == y)
```

<a id="sym-2031603"></a>

## absl::operator <

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1619 · function

```
bool absl::operator <(const Cord & x,const Cord & y)
```

AST · строки 1619–1619

```
1619 Возвращает x.Compare(y) < 0
```

<a id="sym-2031604"></a>

## absl::operator >

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1620 · function

```
bool absl::operator >(const Cord & x,const Cord & y)
```

AST · строки 1620–1620

```
1620 Возвращает x.Compare(y) > 0
```

<a id="sym-2031605"></a>

## absl::operator <=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1621 · function

```
bool absl::operator <=(const Cord & x,const Cord & y)
```

AST · строки 1621–1623

```
1622 Возвращает x.Compare(y) <= 0
```

<a id="sym-2031606"></a>

## absl::operator >=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1624 · function

```
bool absl::operator >=(const Cord & x,const Cord & y)
```

AST · строки 1624–1626

```
1625 Возвращает x.Compare(y) >= 0
```

<a id="sym-2031607"></a>

## absl::operator ==

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1632 · function

```
bool absl::operator ==(const Cord & lhs,absl::string_view rhs)
```

AST · строки 1632–1637

```
1633 Объявляет — size_t lhs_size = lhs.size();
1634 Объявляет — size_t rhs_size = rhs.size();
1635 Если (lhs_size != rhs_size)
1635   Возвращает false
1636 Возвращает lhs.EqualsImpl(rhs, rhs_size)
```

<a id="sym-2031608"></a>

## absl::operator ==

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1639 · function

```
bool absl::operator ==(absl::string_view x,const Cord & y)
```

Результат определяет оператор == для левого операнда y и правого операнда x.

AST · строки 1639–1639

```
1639 Возвращает y == x
```

<a id="sym-2031609"></a>

## absl::operator !=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1640 · function

```
bool absl::operator !=(const Cord & x,absl::string_view y)
```

AST · строки 1640–1640

```
1640 Возвращает !(x == y)
```

<a id="sym-2031610"></a>

## absl::operator !=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1641 · function

```
bool absl::operator !=(absl::string_view x,const Cord & y)
```

AST · строки 1641–1641

```
1641 Возвращает !(x == y)
```

<a id="sym-2031611"></a>

## absl::operator <

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1642 · function

```
bool absl::operator <(const Cord & x,absl::string_view y)
```

AST · строки 1642–1644

```
1643 Возвращает x.Compare(y) < 0
```

<a id="sym-2031612"></a>

## absl::operator <

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1645 · function

```
bool absl::operator <(absl::string_view x,const Cord & y)
```

AST · строки 1645–1647

```
1646 Возвращает y.Compare(x) > 0
```

<a id="sym-2031613"></a>

## absl::operator >

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1648 · function

```
bool absl::operator >(const Cord & x,absl::string_view y)
```

Результат определяет оператор < для левого операнда y и правого операнда x.

AST · строки 1648–1648

```
1648 Возвращает y < x
```

<a id="sym-2031614"></a>

## absl::operator >

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1649 · function

```
bool absl::operator >(absl::string_view x,const Cord & y)
```

Результат определяет оператор < для левого операнда y и правого операнда x.

AST · строки 1649–1649

```
1649 Возвращает y < x
```

<a id="sym-2031615"></a>

## absl::operator <=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1650 · function

```
bool absl::operator <=(const Cord & x,absl::string_view y)
```

AST · строки 1650–1650

```
1650 Возвращает !(y < x)
```

<a id="sym-2031616"></a>

## absl::operator <=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1651 · function

```
bool absl::operator <=(absl::string_view x,const Cord & y)
```

AST · строки 1651–1651

```
1651 Возвращает !(y < x)
```

<a id="sym-2031617"></a>

## absl::operator >=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1652 · function

```
bool absl::operator >=(const Cord & x,absl::string_view y)
```

AST · строки 1652–1652

```
1652 Возвращает !(x < y)
```

<a id="sym-2031618"></a>

## absl::operator >=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1653 · function

```
bool absl::operator >=(absl::string_view x,const Cord & y)
```

AST · строки 1653–1653

```
1653 Возвращает !(x < y)
```

<a id="sym-2031619"></a>

## absl::strings_internal::CordTestAccess::FlatOverhead

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1659 · prototype

```
size_t absl::strings_internal::CordTestAccess::FlatOverhead()
```

Реализация для этой записи пока не установлена.

<a id="sym-2031620"></a>

## absl::strings_internal::CordTestAccess::MaxFlatLength

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1660 · prototype

```
size_t absl::strings_internal::CordTestAccess::MaxFlatLength()
```

Реализация для этой записи пока не установлена.

<a id="sym-2031621"></a>

## absl::strings_internal::CordTestAccess::SizeofCordRepExternal

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1661 · prototype

```
size_t absl::strings_internal::CordTestAccess::SizeofCordRepExternal()
```

Реализация для этой записи пока не установлена.

<a id="sym-2031622"></a>

## absl::strings_internal::CordTestAccess::SizeofCordRepSubstring

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1662 · prototype

```
size_t absl::strings_internal::CordTestAccess::SizeofCordRepSubstring()
```

Реализация для этой записи пока не установлена.

<a id="sym-2031623"></a>

## absl::strings_internal::CordTestAccess::FlatTagToLength

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1663 · prototype

```
size_t absl::strings_internal::CordTestAccess::FlatTagToLength(uint8_t tag)
```

Реализация для этой записи пока не установлена.

<a id="sym-2031624"></a>

## absl::strings_internal::CordTestAccess::LengthToTag

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord.h, строка 1664 · prototype

```
uint8_t absl::strings_internal::CordTestAccess::LengthToTag(size_t s)
```

Реализация для этой записи пока не установлена.

<a id="sym-2031625"></a>

## absl::cord_internal::GetEstimatedMemoryUsage

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord_analysis.h, строка 31 · prototype

```
size_t absl::cord_internal::GetEstimatedMemoryUsage(const CordRep * rep)
```

Комментарий исходника

```
Returns the *approximate* number of bytes held in full or in part by this
Cord (which may not remain the same between invocations). Cords that share
memory could each be "charged" independently for the same shared memory.
```

<a id="sym-2031626"></a>

## absl::cord_internal::GetEstimatedFairShareMemoryUsage

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord_analysis.h, строка 37 · prototype

```
size_t absl::cord_internal::GetEstimatedFairShareMemoryUsage(const CordRep * rep)
```

Комментарий исходника

```
Returns the *approximate* number of bytes held in full or in part by this
CordRep weighted by the sharing ratio of that data. For example, if some data
edge is shared by 4 different Cords, then each cord is attribute 1/4th of
the total memory usage as a 'fair share' of the total memory usage.
```

<a id="sym-2031627"></a>

## absl::CordBuffer::CordBuffer

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord_buffer.h, строка 123 · prototype

```
absl::CordBuffer::CordBuffer()
```

Явное объявление · строки 123–123

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2031628"></a>

## absl::CordBuffer::~CordBuffer

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord_buffer.h, строка 127 · prototype

```
absl::CordBuffer::~CordBuffer()
```

[Разбор связанной реализации](symbols-2032.md#sym-2031669)

Комментарий исходника

```
Destroys this CordBuffer instance and, if not empty, releases any memory
managed by this instance, invalidating previously returned references.
```

<a id="sym-2031629"></a>

## absl::CordBuffer::CordBuffer

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord_buffer.h, строка 130 · prototype

```
absl::CordBuffer::CordBuffer(CordBuffer && rhs)
```

[Разбор связанной реализации](symbols-2032.md#sym-2031670)

Комментарий исходника

```
CordBuffer is move-only
```

<a id="sym-2031630"></a>

## absl::CordBuffer::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord_buffer.h, строка 131 · prototype

```
CordBuffer & absl::CordBuffer::operator =(CordBuffer &&)
```

[Разбор связанной реализации](symbols-2032.md#sym-2031671)

<a id="sym-2031631"></a>

## absl::CordBuffer::CordBuffer

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord_buffer.h, строка 132 · prototype

```
absl::CordBuffer::CordBuffer(const CordBuffer &)
```

Явное объявление · строки 132–132

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2031632"></a>

## absl::CordBuffer::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord_buffer.h, строка 133 · prototype

```
CordBuffer & absl::CordBuffer::operator =(const CordBuffer &)
```

Явное объявление · строки 133–133

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2031633"></a>

## absl::CordBuffer::MaximumPayload

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord_buffer.h, строка 148 · prototype

```
size_t absl::CordBuffer::MaximumPayload()
```

[Разбор связанной реализации](symbols-2032.md#sym-2031664)

Комментарий исходника

```
CordBuffer::MaximumPayload()

Returns the guaranteed maximum payload for a CordBuffer returned by the
`CreateWithDefaultLimit()` method. While small, each internal buffer inside
a Cord incurs an overhead to manage the length, type and reference count
for the buffer managed inside the cord tree. Applications can use this
method to get approximate number of buffers required for a given byte
size, etc.

For example:
const size_t payload = absl::CordBuffer::MaximumPayload();
const size_t buffer_count = (total_size + payload - 1) / payload;
buffers.reserve(buffer_count);
```

<a id="sym-2031634"></a>

## absl::CordBuffer::MaximumPayload

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord_buffer.h, строка 153 · prototype

```
size_t absl::CordBuffer::MaximumPayload(size_t block_size)
```

[Разбор связанной реализации](symbols-2032.md#sym-2031665)

Комментарий исходника

```
Overload to the above `MaximumPayload()` except that it returns the
maximum payload for a CordBuffer returned by the `CreateWithCustomLimit()`
method given the provided `block_size`.
```

<a id="sym-2031635"></a>

## absl::CordBuffer::CreateWithDefaultLimit

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord_buffer.h, строка 161 · prototype

```
CordBuffer absl::CordBuffer::CreateWithDefaultLimit(size_t capacity)
```

[Разбор связанной реализации](symbols-2032.md#sym-2031666)

Комментарий исходника

```
CordBuffer::CreateWithDefaultLimit()

Creates a CordBuffer instance of the desired `capacity`, capped at the
default limit `kDefaultLimit`. The returned buffer has a guaranteed
capacity of at least `min(kDefaultLimit, capacity)`. See the class comments
for more information on buffer capacities and intended usage.
```

<a id="sym-2031636"></a>

## absl::CordBuffer::CreateWithCustomLimit

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord_buffer.h, строка 230 · prototype

```
CordBuffer absl::CordBuffer::CreateWithCustomLimit(size_t block_size,size_t capacity)
```

[Разбор связанной реализации](symbols-2032.md#sym-2031668)

Комментарий исходника

```
CordBuffer::CreateWithCustomLimit()

Creates a CordBuffer instance of the desired `capacity` rounded to an
appropriate power of 2 size less than, or equal to `block_size`.
Requires `block_size` to be a power of 2.

If `capacity` is less than or equal to `kDefaultLimit`, then this method
behaves identical to `CreateWithDefaultLimit`, which means that the caller
is guaranteed to get a buffer of at least the requested capacity.

If `capacity` is greater than or equal to `block_size`, then this method
returns a buffer with an `allocated size` of `block_size` bytes. Otherwise,
this methods returns a buffer with a suitable smaller power of 2 block size
to satisfy the request. The actual size depends on a number of factors, and
is typically (but not necessarily) the highest or second highest power of 2
value less than or equal to `capacity`.

The 'allocated size' includes a small amount of overhead required for
internal state, which is currently 13 bytes on 64-bit platforms. For
example: a buffer created with `block_size` and `capacity' set to 8KiB
will have an allocated size of 8KiB, and an effective internal `capacity`
of 8KiB - 13 = 8179 bytes.

To demonstrate this in practice, let's assume we want to read data from
somewhat larger files using approximately 64KiB buffers:

absl::Cord ReadFromFile(int fd, size_t n) {
absl::Cord cord;
while (n > 0) {
CordBuffer buffer = CordBuffer::CreateWithCustomLimit(64 << 10, n);
absl::Span<char> data = buffer.available_up_to(n);
ReadFileDataOrDie(fd, data.data(), data.size());
buffer.IncreaseLengthBy(data.size());
cord.Append(std::move(buffer));
n -= data.size();
}
return cord;
}

If we'd use this function to read a file of 659KiB, we may get the
following pattern of allocated cord buffer sizes:

CreateWithCustomLimit(64KiB, 674816) --> ~64KiB (65523)
CreateWithCustomLimit(64KiB, 674816) --> ~64KiB (65523)
...
CreateWithCustomLimit(64KiB,  19586) --> ~16KiB (16371)
CreateWithCustomLimit(64KiB,   3215) -->   3215 (at least 3215)

The reason the method returns a 16K buffer instead of a roughly 19K buffer
is to reduce memory overhead and fragmentation risks. Using carefully
chosen power of 2 values reduces the entropy of allocated memory sizes.

Additionally, let's assume we'd use the above function on files that are
generally smaller than 64K. If we'd use 'precise' sized buffers for such
files, than we'd get a very wide distribution of allocated memory sizes
rounded to 4K page sizes, and we'd end up with a lot of unused capacity.

In general, application should only use custom sizes if the data they are
consuming or storing is expected to be many times the chosen block size,
and be based on objective data and performance metrics. For example, a
compress function may work faster and consume less CPU when using larger
buffers. Such an application should pick a size offering a reasonable
trade-off between expected data size, compute savings with larger buffers,
and the cost or fragmentation effect of larger buffers.
Applications must pick a reasonable spot on that curve, and make sure their
data meets their expectations in size distributions such as "mostly large".
```

<a id="sym-2031637"></a>

## absl::CordBuffer::available

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord_buffer.h, строка 236 · prototype

```
absl::Span<char> absl::CordBuffer::available()
```

[Разбор связанной реализации](symbols-2032.md#sym-2031672)

Комментарий исходника

```
CordBuffer::available()

Returns the span delineating the available capacity in this buffer
which is defined as `{ data() + length(), capacity() - length() }`.
```

<a id="sym-2031638"></a>

## absl::CordBuffer::available_up_to

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord_buffer.h, строка 242 · prototype

```
absl::Span<char> absl::CordBuffer::available_up_to(size_t size)
```

[Разбор связанной реализации](symbols-2032.md#sym-2031673)

Комментарий исходника

```
CordBuffer::available_up_to()

Returns the span delineating the available capacity in this buffer limited
to `size` bytes. This is equivalent to `available().subspan(0, size)`.
```

<a id="sym-2031639"></a>

## absl::CordBuffer::data

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord_buffer.h, строка 250 · prototype

```
char * absl::CordBuffer::data()
```

[Разбор связанной реализации](symbols-2032.md#sym-2031674)

Комментарий исходника

```
CordBuffer::data()

Returns a non-null reference to the data managed by this instance.
Applications are allowed to write up to `capacity` bytes of instance data.
CordBuffer data is uninitialized by default. Reading data from an instance
that has not yet been initialized will lead to undefined behavior.
```

<a id="sym-2031640"></a>

## absl::CordBuffer::data

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord_buffer.h, строка 251 · prototype

```
const char * absl::CordBuffer::data() const
```

[Разбор связанной реализации](symbols-2032.md#sym-2031675)

<a id="sym-2031641"></a>

## absl::CordBuffer::length

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord_buffer.h, строка 258 · prototype

```
size_t absl::CordBuffer::length() const
```

[Разбор связанной реализации](symbols-2032.md#sym-2031677)

Комментарий исходника

```
CordBuffer::length()

Returns the length of this instance. The default length of a CordBuffer is
0, indicating an 'empty' CordBuffer. Applications must specify the length
of the data in a CordBuffer before adding it to a Cord.
```

<a id="sym-2031642"></a>

## absl::CordBuffer::capacity

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord_buffer.h, строка 264 · prototype

```
size_t absl::CordBuffer::capacity() const
```

[Разбор связанной реализации](symbols-2032.md#sym-2031676)

Комментарий исходника

```
CordBuffer::capacity()

Returns the capacity of this instance. All instances have a non-zero
capacity: default and `moved from` instances have a small internal buffer.
```

<a id="sym-2031643"></a>

## absl::CordBuffer::IncreaseLengthBy

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord_buffer.h, строка 278 · prototype

```
void absl::CordBuffer::IncreaseLengthBy(size_t n)
```

[Разбор связанной реализации](symbols-2032.md#sym-2031679)

Комментарий исходника

```
CordBuffer::IncreaseLengthBy()

Increases the length of this buffer by the specified 'n' bytes.
Applications must make sure all data in this buffer up to the new length
has been initialized before adding a CordBuffer to a Cord: failure to do so
will lead to undefined behavior.  Requires `length() + n <= capacity()`.
Typically, applications will use 'available_up_to()` to get a span of the
desired capacity, and use `span.size()` to increase the length as in:
absl::Span<char> span = buffer.available_up_to(desired);
buffer.IncreaseLengthBy(span.size());
memcpy(span.data(), src, span.size());
etc...
```

<a id="sym-2031644"></a>

## absl::CordBuffer::SetLength

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord_buffer.h, строка 289 · prototype

```
void absl::CordBuffer::SetLength(size_t length)
```

[Разбор связанной реализации](symbols-2032.md#sym-2031678)

Комментарий исходника

```
CordBuffer::SetLength()

Sets the data length of this instance. Applications must make sure all data
of the specified length has been initialized before adding a CordBuffer to
a Cord: failure to do so will lead to undefined behavior.
Setting the length to a small value or zero does not release any memory
held by this CordBuffer instance. Requires `length <= capacity()`.
Applications should preferably use the `IncreaseLengthBy()` method above
in combination with the 'available()` or `available_up_to()` methods.
```

<a id="sym-2031645"></a>

## absl::CordBuffer::Rep::Rep

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord_buffer.h, строка 318 · function

```
absl::CordBuffer::Rep::Rep()
```

AST · строки 318–318

```
318 Инициализирует — : short_rep{}
318 Пустое тело функции.
```

<a id="sym-2031646"></a>

## absl::CordBuffer::Rep::Rep

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord_buffer.h, строка 321 · function

```
absl::CordBuffer::Rep::Rep(cord_internal::CordRepFlat * rep)
```

AST · строки 321–323

```
321 Инициализирует — : long_rep{rep}
322 Вызывает assert(rep != nullptr)
```

<a id="sym-2031647"></a>

## absl::CordBuffer::Rep::is_short

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord_buffer.h, строка 326 · function

```
bool absl::CordBuffer::Rep::is_short() const
```

AST · строки 326–329

```
327 Объявляет — constexpr size_t offset = offsetof(Short, raw_size);
328 Возвращает (reinterpret_cast<const char*>(this)[offset] & 1) != 0
```

<a id="sym-2031648"></a>

## absl::CordBuffer::Rep::short_available

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord_buffer.h, строка 332 · function

```
absl::Span<char> absl::CordBuffer::Rep::short_available()
```

AST · строки 332–336

```
333 Объявляет — const size_t length = short_length();
334 Возвращает absl::Span<char>(short_rep.data + length, kInlineCapacity - length)
```

<a id="sym-2031649"></a>

## absl::CordBuffer::Rep::long_available

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord_buffer.h, строка 339 · function

```
absl::Span<char> absl::CordBuffer::Rep::long_available()
```

AST · строки 339–344

```
340 Вызывает assert(!is_short())
341 Объявляет — const size_t length = long_rep.rep->length;
342 Возвращает absl::Span<char>(long_rep.rep->Data() + length, long_rep.rep->Capacity() - length)
```

<a id="sym-2031650"></a>

## absl::CordBuffer::Rep::short_length

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord_buffer.h, строка 347 · function

```
size_t absl::CordBuffer::Rep::short_length() const
```

AST · строки 347–350

```
348 Вызывает assert(is_short())
349 Возвращает static_cast<size_t>(short_rep.raw_size >> 1)
```

<a id="sym-2031651"></a>

## absl::CordBuffer::Rep::set_short_length

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord_buffer.h, строка 354 · function

```
void absl::CordBuffer::Rep::set_short_length(size_t length)
```

AST · строки 354–356

```
355 Записывает в short_rep.raw_size значение static_cast<char>((length << 1) + 1)
```

<a id="sym-2031652"></a>

## absl::CordBuffer::Rep::add_short_length

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord_buffer.h, строка 359 · function

```
void absl::CordBuffer::Rep::add_short_length(size_t n)
```

AST · строки 359–362

```
360 Вызывает assert(is_short())
361 Обновляет short_rep.raw_size операцией += с static_cast<char>(n << 1)
```

<a id="sym-2031653"></a>

## absl::CordBuffer::Rep::data

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord_buffer.h, строка 365 · function

```
char * absl::CordBuffer::Rep::data()
```

AST · строки 365–368

```
366 Вызывает assert(is_short())
367 Возвращает short_rep.data
```

<a id="sym-2031654"></a>

## absl::CordBuffer::Rep::data

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord_buffer.h, строка 369 · function

```
const char * absl::CordBuffer::Rep::data() const
```

AST · строки 369–372

```
370 Вызывает assert(is_short())
371 Возвращает short_rep.data
```

<a id="sym-2031655"></a>

## absl::CordBuffer::Rep::rep

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord_buffer.h, строка 375 · function

```
cord_internal::CordRepFlat * absl::CordBuffer::Rep::rep() const
```

AST · строки 375–378

```
376 Вызывает assert(!is_short())
377 Возвращает long_rep.rep
```

<a id="sym-2031656"></a>

## absl::CordBuffer::Rep::Long::Long

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord_buffer.h, строка 386 · function

```
absl::CordBuffer::Rep::Long::Long(cord_internal::CordRepFlat * rep_arg)
```

AST · строки 386–386

```
386 Инициализирует — : rep(rep_arg)
386 Пустое тело функции.
```

<a id="sym-2031657"></a>

## absl::CordBuffer::Rep::Long::Long

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord_buffer.h, строка 396 · function

```
absl::CordBuffer::Rep::Long::Long(cord_internal::CordRepFlat * rep_arg)
```

AST · строки 396–396

```
396 Инициализирует — : rep(rep_arg)
396 Пустое тело функции.
```

<a id="sym-2031658"></a>

## absl::CordBuffer::IsPow2

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord_buffer.h, строка 413 · function

```
bool absl::CordBuffer::IsPow2(size_t size)
```

Возвращает результат absl::has_single_bit с аргументами size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 413–413

```
413 Возвращает absl::has_single_bit(size)
```

<a id="sym-2031659"></a>

## absl::CordBuffer::Log2Floor

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord_buffer.h, строка 414 · function

```
size_t absl::CordBuffer::Log2Floor(size_t size)
```

AST · строки 414–416

```
415 Возвращает static_cast<size_t>(absl::bit_width(size) - 1)
```

<a id="sym-2031660"></a>

## absl::CordBuffer::Log2Ceil

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord_buffer.h, строка 417 · function

```
size_t absl::CordBuffer::Log2Ceil(size_t size)
```

AST · строки 417–419

```
418 Возвращает static_cast<size_t>(absl::bit_width(size - 1))
```

<a id="sym-2031661"></a>

## absl::CordBuffer::CreateWithCustomLimitImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord_buffer.h, строка 425 · prototype

```
CordBuffer absl::CordBuffer::CreateWithCustomLimitImpl(size_t block_size,size_t capacity,AllocationHints...hints)
```

[Разбор связанной реализации](symbols-2032.md#sym-2031667)

Комментарий исходника

```
Implementation of `CreateWithCustomLimit()`.
This implementation allows for future memory allocation hints to
be passed down into the CordRepFlat allocation function.
```

<a id="sym-2031662"></a>

## absl::CordBuffer::ConsumeValue

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord_buffer.h, строка 436 · function

```
cord_internal::CordRep * absl::CordBuffer::ConsumeValue(absl::string_view & short_value)
```

AST · строки 436–445

```
437 Объявляет — cord_internal::CordRep* rep = nullptr;
438 Если (rep_.is_short())
439   Записывает в short_value значение absl::string_view(rep_.data(), rep_.short_length())
440 Иначе
441   Записывает в rep значение rep_.rep()
443 Вызывает rep_.set_short_length(0)
444 Возвращает rep
```

<a id="sym-2031663"></a>

## absl::CordBuffer::CordBuffer

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord_buffer.h, строка 448 · function

```
absl::CordBuffer::CordBuffer(cord_internal::CordRepFlat * rep)
```

AST · строки 448–450

```
448 Инициализирует — : rep_(rep)
449 Вызывает assert(rep != nullptr)
```

<a id="sym-2031664"></a>

## absl::CordBuffer::MaximumPayload

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord_buffer.h, строка 458 · function

```
size_t absl::CordBuffer::MaximumPayload()
```

AST · строки 458–460

```
459 Возвращает cord_internal::kMaxFlatLength
```

<a id="sym-2031665"></a>

## absl::CordBuffer::MaximumPayload

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord_buffer.h, строка 462 · function

```
size_t absl::CordBuffer::MaximumPayload(size_t block_size)
```

AST · строки 462–466

```
464 Возвращает (kCustomLimit < block_size ? kCustomLimit : block_size) - cord_internal::kFlatOverhead
```

<a id="sym-2031666"></a>

## absl::CordBuffer::CreateWithDefaultLimit

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord_buffer.h, строка 468 · function

```
CordBuffer absl::CordBuffer::CreateWithDefaultLimit(size_t capacity)
```

AST · строки 468–475

```
469 Если (capacity > Rep::kInlineCapacity)
470   Объявляет — auto* rep = cord_internal::CordRepFlat::New(capacity);
471   Записывает в rep->length значение 0
472   Возвращает CordBuffer(rep)
474 Возвращает CordBuffer()
```

<a id="sym-2031667"></a>

## absl::CordBuffer::CreateWithCustomLimitImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord_buffer.h, строка 478 · function

```
CordBuffer absl::CordBuffer::CreateWithCustomLimitImpl(size_t block_size,size_t capacity,AllocationHints...hints)
```

AST · строки 478–506

```
480 Вызывает assert(IsPow2(block_size))
481 Записывает в capacity значение (std::min)(capacity, kCustomLimit)
482 Записывает в block_size значение (std::min)(block_size, kCustomLimit)
483 Если (capacity + kOverhead >= block_size)
484   Записывает в capacity значение block_size
485 Иначе
485   Если (capacity <= kDefaultLimit)
486     Записывает в capacity значение capacity + kOverhead
487   Иначе
487     Если (!IsPow2(capacity))
490       Объявляет — const size_t rounded_up = size_t{1} << Log2Ceil(capacity);
491       Объявляет — const size_t slop = rounded_up - capacity;
492       Если (slop >= kOverhead && slop <= kMaxPageSlop + kOverhead)
493         Записывает в capacity значение rounded_up
494       Иначе
498         Объявляет — const size_t rounded_down = size_t{1} << Log2Floor(capacity);
499         Записывает в capacity значение rounded_down
502 Объявляет — const size_t length = capacity - kOverhead;
503 Объявляет — auto* rep = CordRepFlat::New(CordRepFlat::Large(), length, hints...);
504 Записывает в rep->length значение 0
505 Возвращает CordBuffer(rep)
```

<a id="sym-2031668"></a>

## absl::CordBuffer::CreateWithCustomLimit

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord_buffer.h, строка 508 · function

```
CordBuffer absl::CordBuffer::CreateWithCustomLimit(size_t block_size,size_t capacity)
```

Возвращает результат CreateWithCustomLimitImpl с аргументами block_size, capacity. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 508–511

```
510 Возвращает CreateWithCustomLimitImpl(block_size, capacity)
```

<a id="sym-2031669"></a>

## absl::CordBuffer::~CordBuffer

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord_buffer.h, строка 513 · function

```
absl::CordBuffer::~CordBuffer()
```

AST · строки 513–517

```
514 Если (!rep_.is_short())
515   Вызывает cord_internal::CordRepFlat::Delete(rep_.rep())
```

<a id="sym-2031670"></a>

## absl::CordBuffer::CordBuffer

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord_buffer.h, строка 519 · function

```
absl::CordBuffer::CordBuffer(CordBuffer && rhs)
```

AST · строки 519–521

```
519 Инициализирует — : rep_(rhs.rep_)
520 Вызывает rhs.rep_.set_short_length(0)
```

<a id="sym-2031671"></a>

## absl::CordBuffer::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord_buffer.h, строка 523 · function

```
CordBuffer & absl::CordBuffer::operator =(CordBuffer && rhs)
```

Границы Ctags · строки 523–528

```
524 Если (!rep_.is_short())
524   Вызывает cord_internal::CordRepFlat::Delete(rep_.rep())
525 Записывает в rep_ значение rhs.rep_
526 Вызывает rhs.rep_.set_short_length(0)
527 Возвращает *this
```

<a id="sym-2031672"></a>

## absl::CordBuffer::available

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord_buffer.h, строка 530 · function

```
absl::Span<char> absl::CordBuffer::available()
```

AST · строки 530–532

```
531 Возвращает rep_.is_short() ? rep_.short_available() : rep_.long_available()
```

<a id="sym-2031673"></a>

## absl::CordBuffer::available_up_to

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord_buffer.h, строка 534 · function

```
absl::Span<char> absl::CordBuffer::available_up_to(size_t size)
```

AST · строки 534–536

```
535 Возвращает available().subspan(0, size)
```

<a id="sym-2031674"></a>

## absl::CordBuffer::data

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord_buffer.h, строка 538 · function

```
char * absl::CordBuffer::data()
```

AST · строки 538–540

```
539 Возвращает rep_.is_short() ? rep_.data() : rep_.rep()->Data()
```

<a id="sym-2031675"></a>

## absl::CordBuffer::data

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord_buffer.h, строка 542 · function

```
const char * absl::CordBuffer::data() const
```

AST · строки 542–544

```
543 Возвращает rep_.is_short() ? rep_.data() : rep_.rep()->Data()
```

<a id="sym-2031676"></a>

## absl::CordBuffer::capacity

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord_buffer.h, строка 546 · function

```
size_t absl::CordBuffer::capacity() const
```

AST · строки 546–548

```
547 Возвращает rep_.is_short() ? Rep::kInlineCapacity : rep_.rep()->Capacity()
```

<a id="sym-2031677"></a>

## absl::CordBuffer::length

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord_buffer.h, строка 550 · function

```
size_t absl::CordBuffer::length() const
```

AST · строки 550–552

```
551 Возвращает rep_.is_short() ? rep_.short_length() : rep_.rep()->length
```

<a id="sym-2031678"></a>

## absl::CordBuffer::SetLength

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord_buffer.h, строка 554 · function

```
void absl::CordBuffer::SetLength(size_t length)
```

AST · строки 554–561

```
555 Вызывает ABSL_HARDENING_ASSERT(length <= capacity())
556 Если (rep_.is_short())
557   Вызывает rep_.set_short_length(length)
558 Иначе
559   Записывает в rep_.rep()->length значение length
```

<a id="sym-2031679"></a>

## absl::CordBuffer::IncreaseLengthBy

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord_buffer.h, строка 563 · function

```
void absl::CordBuffer::IncreaseLengthBy(size_t n)
```

AST · строки 563–570

```
564 Вызывает ABSL_HARDENING_ASSERT(n <= capacity() && length() + n <= capacity())
565 Если (rep_.is_short())
566   Вызывает rep_.add_short_length(n)
567 Иначе
568   Обновляет rep_.rep()->length операцией += с n
```

<a id="sym-2031680"></a>

## absl::ToString

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord_test_helpers.h, строка 59 · function

```
absl::string_view absl::ToString(TestCordSize size)
```

AST · строки 59–77

```
60 Выбор ветви — switch (size)
61   Ветка TestCordSize::kEmpty
62     Возвращает "Empty"
63   Ветка TestCordSize::kInlined
64     Возвращает "Inlined"
65   Ветка TestCordSize::kSmall
66     Возвращает "Small"
67   Ветка TestCordSize::kStringSso1
68     Возвращает "StringSso1"
69   Ветка TestCordSize::kStringSso2
70     Возвращает "StringSso2"
71   Ветка TestCordSize::kMedium
72     Возвращает "Medium"
73   Ветка TestCordSize::kLarge
74     Возвращает "Large"
76 Возвращает "???"
```

<a id="sym-2031681"></a>

## absl::Length

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord_test_helpers.h, строка 80 · function

```
size_t absl::Length(TestCordSize size)
```

AST · строки 80–80

```
80 Возвращает static_cast<size_t>(size)
```

<a id="sym-2031682"></a>

## absl::operator <<

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord_test_helpers.h, строка 83 · function

```
std::ostream & absl::operator <<(std::ostream & stream,TestCordSize size)
```

Границы Ctags · строки 83–85

```
84 Возвращает stream << ToString(size)
```

<a id="sym-2031683"></a>

## absl::MakeFragmentedCord

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord_test_helpers.h, строка 103 · function

```
Cord absl::MakeFragmentedCord(const Container & c)
```

AST · строки 103–113

```
104 Объявляет — Cord result;
105 Перебор — for (const auto& s : c)
106   Объявляет — auto* external = new std::string(s);
107   Объявляет — Cord tmp = absl::MakeCordFromExternal( *external, [external](absl::string_view) { delete external; });
109   Вызывает tmp.Prepend(result)
110   Записывает в result значение tmp
112 Возвращает result
```

<a id="sym-2031684"></a>

## absl::MakeFragmentedCord::__anon30186c460102

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord_test_helpers.h, строка 108 · function

```
absl::MakeFragmentedCord::__anon30186c460102(absl::string_view)
```

Лямбда AST · строки 108–108

```
108 Захват лямбды — [external]
108 Операция — delete external
```

<a id="sym-2031685"></a>

## absl::MakeFragmentedCord

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cord_test_helpers.h, строка 115 · function

```
Cord absl::MakeFragmentedCord(std::initializer_list<absl::string_view> list)
```

AST · строки 115–117

```
116 Возвращает MakeFragmentedCord<std::initializer_list<absl::string_view>>(list)
```

<a id="sym-2031686"></a>

## absl::GetCordzInfoForTesting

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cordz_test_helpers.h, строка 36 · function

```
ABSL_NAMESPACE_BEGIN const cord_internal::CordzInfo * absl::GetCordzInfoForTesting(const Cord & cord)
```

AST · строки 36–40

```
38 Если (!cord.contents_.is_tree())
38   Возвращает nullptr
39 Возвращает cord.contents_.cordz_info()
```

<a id="sym-2031687"></a>

## absl::CordzInfoIsListed

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cordz_test_helpers.h, строка 43 · function

```
bool absl::CordzInfoIsListed(const cord_internal::CordzInfo * cordz_info,cord_internal::CordzSampleToken token={})
```

AST · строки 43–49

```
45 Перебор — for (const cord_internal::CordzInfo& info : token)
46   Если (cordz_info == &info)
46     Возвращает true
48 Возвращает false
```

<a id="sym-2031688"></a>

## absl::CordzSamplingIntervalHelper::CordzSamplingIntervalHelper

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cordz_test_helpers.h, строка 105 · function

```
absl::CordzSamplingIntervalHelper::CordzSamplingIntervalHelper(int32_t interval)
```

AST · строки 105–109

```
106 Инициализирует — : orig_mean_interval_(absl::cord_internal::get_cordz_mean_interval())
107 Вызывает absl::cord_internal::set_cordz_mean_interval(interval)
108 Вызывает absl::cord_internal::cordz_set_next_sample_for_testing(interval)
```

<a id="sym-2031689"></a>

## absl::CordzSamplingIntervalHelper::~CordzSamplingIntervalHelper

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cordz_test_helpers.h, строка 111 · function

```
absl::CordzSamplingIntervalHelper::~CordzSamplingIntervalHelper()
```

AST · строки 111–114

```
112 Вызывает absl::cord_internal::set_cordz_mean_interval(orig_mean_interval_)
113 Вызывает absl::cord_internal::cordz_set_next_sample_for_testing(orig_mean_interval_)
```

<a id="sym-2031690"></a>

## absl::TestCordRep::TestCordRep

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cordz_test_helpers.h, строка 124 · function

```
absl::TestCordRep::TestCordRep()
```

AST · строки 124–128

```
125 Записывает в rep значение cord_internal::CordRepFlat::New(100)
126 Записывает в rep->length значение 100
127 Вызывает memset(rep->Data(), 1, 100)
```

<a id="sym-2031691"></a>

## absl::TestCordRep::~TestCordRep

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cordz_test_helpers.h, строка 129 · function

```
absl::TestCordRep::~TestCordRep()
```

Передаёт управление cord_internal::CordRep::Unref с аргументами rep. Сам вызов записан как отдельная инструкция.

AST · строки 129–129

```
129 Вызывает cord_internal::CordRep::Unref(rep)
```

<a id="sym-2031692"></a>

## absl::UnsampledCord

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/cordz_test_helpers.h, строка 141 · function

```
Cord absl::UnsampledCord(Args...args)
```

AST · строки 141–146

```
142 Объявляет — CordzSamplingIntervalHelper never(9999);
143 Объявляет — Cord cord(std::forward<Args>(args)...);
144 Вызывает ABSL_ASSERT(GetCordzInfoForTesting(cord) == nullptr)
145 Возвращает cord
```

<a id="sym-2031693"></a>

## absl::CUnescape

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/escaping.h, строка 72 · prototype

```
ABSL_NAMESPACE_BEGIN bool absl::CUnescape(absl::string_view source,std::string * dest,std::string * error)
```

Комментарий исходника

```
CUnescape()

Unescapes a `source` string and copies it into `dest`, rewriting C-style
escape sequences (https://en.cppreference.com/w/cpp/language/escape) into
their proper code point equivalents, returning `true` if successful.

The following unescape sequences can be handled:

* ASCII escape sequences ('\n','\r','\\', etc.) to their ASCII equivalents
* Octal escape sequences ('\nnn') to byte nnn. The unescaped value must
resolve to a single byte or an error will occur. E.g. values greater than
0xff will produce an error.
* Hexadecimal escape sequences ('\xnn') to byte nn. While an arbitrary
number of following digits are allowed, the unescaped value must resolve
to a single byte or an error will occur. E.g. '\x0045' is equivalent to
'\x45', but '\x1234' will produce an error.
* Unicode escape sequences ('\unnnn' for exactly four hex digits or
'\Unnnnnnnn' for exactly eight hex digits, which will be encoded in
UTF-8. (E.g., `\u2019` unescapes to the three bytes 0xE2, 0x80, and
0x99).

If any errors are encountered, this function returns `false`, leaving the
`dest` output parameter in an unspecified state, and stores the first
encountered error in `error`. To disable error reporting, set `error` to
`nullptr` or use the overload with no error reporting below.

Example:

std::string s = "foo\\rbar\\nbaz\\t";
std::string unescaped_s;
if (!absl::CUnescape(s, &unescaped_s) {
...
}
EXPECT_EQ(unescaped_s, "foo\rbar\nbaz\t");
```

<a id="sym-2031694"></a>

## absl::CUnescape

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/escaping.h, строка 75 · function

```
bool absl::CUnescape(absl::string_view source,std::string * dest)
```

Возвращает результат CUnescape с аргументами source, dest, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–77

```
76 Возвращает CUnescape(source, dest, nullptr)
```

<a id="sym-2031695"></a>

## absl::CEscape

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/escaping.h, строка 90 · prototype

```
std::string absl::CEscape(absl::string_view src)
```

Комментарий исходника

```
CEscape()

Escapes a 'src' string using C-style escapes sequences
(https://en.cppreference.com/w/cpp/language/escape), escaping other
non-printable/non-whitespace bytes as octal sequences (e.g. "\377").

Example:

std::string s = "foo\rbar\tbaz\010\011\012\013\014\x0d\n";
std::string escaped_s = absl::CEscape(s);
EXPECT_EQ(escaped_s, "foo\\rbar\\tbaz\\010\\t\\n\\013\\014\\r\\n");
```

<a id="sym-2031696"></a>

## absl::CHexEscape

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/escaping.h, строка 103 · prototype

```
std::string absl::CHexEscape(absl::string_view src)
```

Комментарий исходника

```
CHexEscape()

Escapes a 'src' string using C-style escape sequences, escaping
other non-printable/non-whitespace bytes as hexadecimal sequences (e.g.
"\xFF").

Example:

std::string s = "foo\rbar\tbaz\010\011\012\013\014\x0d\n";
std::string escaped_s = absl::CHexEscape(s);
EXPECT_EQ(escaped_s, "foo\\rbar\\tbaz\\x08\\t\\n\\x0b\\x0c\\r\\n");
```

<a id="sym-2031697"></a>

## absl::Utf8SafeCEscape

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/escaping.h, строка 111 · prototype

```
std::string absl::Utf8SafeCEscape(absl::string_view src)
```

Комментарий исходника

```
Utf8SafeCEscape()

Escapes a 'src' string using C-style escape sequences, escaping bytes as
octal sequences, and passing through UTF-8 characters without conversion.
I.e., when encountering any bytes with their high bit set, this function
will not escape those values, whether or not they are valid UTF-8.
```

<a id="sym-2031698"></a>

## absl::Utf8SafeCHexEscape

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/escaping.h, строка 118 · prototype

```
std::string absl::Utf8SafeCHexEscape(absl::string_view src)
```

Комментарий исходника

```
Utf8SafeCHexEscape()

Escapes a 'src' string using C-style escape sequences, escaping bytes as
hexadecimal sequences, and passing through UTF-8 characters without
conversion.
```

<a id="sym-2031699"></a>

## absl::Base64Unescape

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/escaping.h, строка 127 · prototype

```
bool absl::Base64Unescape(absl::string_view src,std::string * dest)
```

Комментарий исходника

```
Base64Unescape()

Converts a `src` string encoded in Base64 to its binary equivalent, writing
it to a `dest` buffer, returning `true` on success. If `src` contains invalid
characters, `dest` is cleared and returns `false`.
Padding is optional. If padding is included, it must be correct. In the
padding, '=' and '.' are treated identically.
```

<a id="sym-2031700"></a>

## absl::WebSafeBase64Unescape

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/escaping.h, строка 136 · prototype

```
bool absl::WebSafeBase64Unescape(absl::string_view src,std::string * dest)
```

Комментарий исходника

```
WebSafeBase64Unescape()

Converts a `src` string encoded in Base64 to its binary equivalent, writing
it to a `dest` buffer, but using '-' instead of '+', and '_' instead of '/'.
If `src` contains invalid characters, `dest` is cleared and returns `false`.
Padding is optional. If padding is included, it must be correct. In the
padding, '=' and '.' are treated identically.
```

<a id="sym-2031701"></a>

## absl::Base64Escape

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/escaping.h, строка 142 · prototype

```
void absl::Base64Escape(absl::string_view src,std::string * dest)
```

Комментарий исходника

```
Base64Escape()

Encodes a `src` string into a base64-encoded string, with padding characters.
This function conforms with RFC 4648 section 4 (base64).
```

<a id="sym-2031702"></a>

## absl::Base64Escape

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/escaping.h, строка 143 · prototype

```
std::string absl::Base64Escape(absl::string_view src)
```

Реализация для этой записи пока не установлена.

<a id="sym-2031703"></a>

## absl::WebSafeBase64Escape

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/escaping.h, строка 150 · prototype

```
void absl::WebSafeBase64Escape(absl::string_view src,std::string * dest)
```

Комментарий исходника

```
WebSafeBase64Escape()

Encodes a `src` string into a base64-like string, using '-' instead of '+'
and '_' instead of '/', and without padding. This function conforms with RFC
4648 section 5 (base64url).
```

<a id="sym-2031704"></a>

## absl::WebSafeBase64Escape

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/escaping.h, строка 151 · prototype

```
std::string absl::WebSafeBase64Escape(absl::string_view src)
```

Реализация для этой записи пока не установлена.

<a id="sym-2031705"></a>

## absl::HexStringToBytes

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/escaping.h, строка 157 · prototype

```
std::string absl::HexStringToBytes(absl::string_view from)
```

Комментарий исходника

```
HexStringToBytes()

Converts an ASCII hex string into bytes, returning binary data of length
`from.size()/2`.
```

<a id="sym-2031706"></a>

## absl::BytesToHexString

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/escaping.h, строка 163 · prototype

```
std::string absl::BytesToHexString(absl::string_view from)
```

Комментарий исходника

```
BytesToHexString()

Converts binary data into an ASCII text string, returning a string of size
`2*from.size()`.
```

<a id="sym-2031707"></a>

## absl::strings_internal::Charmap::Charmap

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/char_map.h, строка 36 · function

```
absl::strings_internal::Charmap::Charmap()
```

AST · строки 36–36

```
36 Инициализирует — : m_()
36 Пустое тело функции.
```

<a id="sym-2031708"></a>

## absl::strings_internal::Charmap::Charmap

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/char_map.h, строка 40 · function

```
absl::strings_internal::Charmap::Charmap(const char * str,int len)
```

AST · строки 40–42

```
40 Инициализирует — : m_()
41 Цикл с условием — while (len--)
41   Вызывает SetChar(*str++)
```

<a id="sym-2031709"></a>

## absl::strings_internal::Charmap::Charmap

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/char_map.h, строка 46 · function

```
absl::strings_internal::Charmap::Charmap(const char * str)
```

AST · строки 46–48

```
46 Инициализирует — : m_()
47 Цикл с условием — while (*str)
47   Вызывает SetChar(*str++)
```

<a id="sym-2031710"></a>

## absl::strings_internal::Charmap::contains

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/char_map.h, строка 50 · function

```
bool absl::strings_internal::Charmap::contains(unsigned char c) const
```

AST · строки 50–52

```
51 Возвращает (m_[c / 64] >> (c % 64)) & 0x1
```

<a id="sym-2031711"></a>

## absl::strings_internal::Charmap::IntersectsWith

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/char_map.h, строка 55 · function

```
bool absl::strings_internal::Charmap::IntersectsWith(const Charmap & c) const
```

AST · строки 55–60

```
56 Цикл — for (size_t i = 0; i < ABSL_ARRAYSIZE(m_); ++i)
57   Если ((m_[i] & c.m_[i]) != 0)
57     Возвращает true
59 Возвращает false
```

<a id="sym-2031712"></a>

## absl::strings_internal::Charmap::IsZero

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/char_map.h, строка 62 · function

```
bool absl::strings_internal::Charmap::IsZero() const
```

AST · строки 62–67

```
63 Перебор — for (uint64_t c : m_)
64   Если (c != 0)
64     Возвращает false
66 Возвращает true
```

<a id="sym-2031713"></a>

## absl::strings_internal::Charmap::Char

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/char_map.h, строка 70 · function

```
Charmap absl::strings_internal::Charmap::Char(char x)
```

AST · строки 70–73

```
71 Возвращает Charmap(CharMaskForWord(x, 0), CharMaskForWord(x, 1), CharMaskForWord(x, 2), CharMaskForWord(x, 3))
```

<a id="sym-2031714"></a>

## absl::strings_internal::Charmap::FromString

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/char_map.h, строка 78 · function

```
Charmap absl::strings_internal::Charmap::FromString(const char * s)
```

AST · строки 78–80

```
79 Возвращает *s == 0 ? Charmap() : (Char(*s) | FromString(s + 1))
```

<a id="sym-2031715"></a>

## absl::strings_internal::Charmap::Range

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/char_map.h, строка 83 · function

```
Charmap absl::strings_internal::Charmap::Range(char lo,char hi)
```

AST · строки 83–86

```
84 Возвращает Charmap(RangeForWord(lo, hi, 0), RangeForWord(lo, hi, 1), RangeForWord(lo, hi, 2), RangeForWord(lo, hi, 3))
```

<a id="sym-2031716"></a>

## absl::strings_internal::operator &

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/char_map.h, строка 88 · function

```
Charmap absl::strings_internal::operator &(const Charmap & a,const Charmap & b)
```

Возвращает результат Charmap с аргументами a.m_[0] & b.m_[0], a.m_[1] & b.m_[1], a.m_[2] & b.m_[2], a.m_[3] & b.m_[3]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–91

```
89 Возвращает Charmap(a.m_[0] & b.m_[0], a.m_[1] & b.m_[1], a.m_[2] & b.m_[2], a.m_[3] & b.m_[3])
```

<a id="sym-2031717"></a>

## absl::strings_internal::operator |

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/char_map.h, строка 93 · function

```
Charmap absl::strings_internal::operator |(const Charmap & a,const Charmap & b)
```

Возвращает результат Charmap с аргументами a.m_[0] | b.m_[0], a.m_[1] | b.m_[1], a.m_[2] | b.m_[2], a.m_[3] | b.m_[3]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–96

```
94 Возвращает Charmap(a.m_[0] | b.m_[0], a.m_[1] | b.m_[1], a.m_[2] | b.m_[2], a.m_[3] | b.m_[3])
```

<a id="sym-2031718"></a>

## absl::strings_internal::operator ~

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/char_map.h, строка 98 · function

```
Charmap absl::strings_internal::operator ~(const Charmap & a)
```

Возвращает результат Charmap с аргументами ~a.m_[0], ~a.m_[1], ~a.m_[2], ~a.m_[3]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–100

```
99 Возвращает Charmap(~a.m_[0], ~a.m_[1], ~a.m_[2], ~a.m_[3])
```

<a id="sym-2031719"></a>

## absl::strings_internal::Charmap::Charmap

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/char_map.h, строка 103 · function

```
absl::strings_internal::Charmap::Charmap(uint64_t b0,uint64_t b1,uint64_t b2,uint64_t b3)
```

AST · строки 103–104

```
104 Инициализирует — : m_{b0, b1, b2, b3}
104 Пустое тело функции.
```

<a id="sym-2031720"></a>

## absl::strings_internal::Charmap::RangeForWord

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/char_map.h, строка 106 · function

```
uint64_t absl::strings_internal::Charmap::RangeForWord(char lo,char hi,uint64_t word)
```

AST · строки 106–109

```
107 Возвращает OpenRangeFromZeroForWord(static_cast<unsigned char>(hi) + 1, word) & ~OpenRangeFromZeroForWord(static_cast<unsigned char>(lo), word)
```

<a id="sym-2031721"></a>

## absl::strings_internal::Charmap::OpenRangeFromZeroForWord

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/char_map.h, строка 112 · function

```
uint64_t absl::strings_internal::Charmap::OpenRangeFromZeroForWord(uint64_t upper,uint64_t word)
```

AST · строки 112–119

```
114 Возвращает (upper <= 64 * word) ? 0 : (upper >= 64 * (word + 1)) ? ~static_cast<uint64_t>(0) : (~static_cast<uint64_t>(0) >> (64 - upper % 64))
```

<a id="sym-2031722"></a>

## absl::strings_internal::Charmap::CharMaskForWord

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/char_map.h, строка 121 · function

```
uint64_t absl::strings_internal::Charmap::CharMaskForWord(char x,uint64_t word)
```

AST · строки 121–126

```
122 Объявляет — const auto unsigned_x = static_cast<unsigned char>(x);
123 Возвращает (unsigned_x / 64 == word) ? (static_cast<uint64_t>(1) << (unsigned_x % 64)) : 0
```

<a id="sym-2031723"></a>

## absl::strings_internal::Charmap::SetChar

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/char_map.h, строка 128 · function

```
void absl::strings_internal::Charmap::SetChar(char c)
```

AST · строки 128–131

```
129 Объявляет — const auto unsigned_c = static_cast<unsigned char>(c);
130 Обновляет m_[unsigned_c / 64] операцией |= с static_cast<uint64_t>(1) << (unsigned_c % 64)
```

<a id="sym-2031724"></a>

## absl::strings_internal::UpperCharmap

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/char_map.h, строка 137 · function

```
Charmap absl::strings_internal::UpperCharmap()
```

Возвращает результат Charmap::Range с аргументами 'A', 'Z'. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–137

```
137 Возвращает Charmap::Range('A', 'Z')
```

<a id="sym-2031725"></a>

## absl::strings_internal::LowerCharmap

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/char_map.h, строка 138 · function

```
Charmap absl::strings_internal::LowerCharmap()
```

Возвращает результат Charmap::Range с аргументами 'a', 'z'. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–138

```
138 Возвращает Charmap::Range('a', 'z')
```

<a id="sym-2031726"></a>

## absl::strings_internal::DigitCharmap

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/char_map.h, строка 139 · function

```
Charmap absl::strings_internal::DigitCharmap()
```

Возвращает результат Charmap::Range с аргументами '0', '9'. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–139

```
139 Возвращает Charmap::Range('0', '9')
```

<a id="sym-2031727"></a>

## absl::strings_internal::AlphaCharmap

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/char_map.h, строка 140 · function

```
Charmap absl::strings_internal::AlphaCharmap()
```

AST · строки 140–140

```
140 Возвращает LowerCharmap() | UpperCharmap()
```

<a id="sym-2031728"></a>

## absl::strings_internal::AlnumCharmap

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/char_map.h, строка 141 · function

```
Charmap absl::strings_internal::AlnumCharmap()
```

AST · строки 141–141

```
141 Возвращает DigitCharmap() | AlphaCharmap()
```

<a id="sym-2031729"></a>

## absl::strings_internal::XDigitCharmap

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/char_map.h, строка 142 · function

```
Charmap absl::strings_internal::XDigitCharmap()
```

AST · строки 142–144

```
143 Возвращает DigitCharmap() | Charmap::Range('A', 'F') | Charmap::Range('a', 'f')
```

<a id="sym-2031730"></a>

## absl::strings_internal::PrintCharmap

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/char_map.h, строка 145 · function

```
Charmap absl::strings_internal::PrintCharmap()
```

Возвращает результат Charmap::Range с аргументами 0x20, 0x7e. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–145

```
145 Возвращает Charmap::Range(0x20, 0x7e)
```

<a id="sym-2031731"></a>

## absl::strings_internal::SpaceCharmap

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/char_map.h, строка 146 · function

```
Charmap absl::strings_internal::SpaceCharmap()
```

Возвращает результат Charmap::FromString с аргументами "\t\n\v\f\r ". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 146–146

```
146 Возвращает Charmap::FromString("\t\n\v\f\r ")
```

<a id="sym-2031732"></a>

## absl::strings_internal::CntrlCharmap

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/char_map.h, строка 147 · function

```
Charmap absl::strings_internal::CntrlCharmap()
```

AST · строки 147–149

```
148 Возвращает Charmap::Range(0, 0x7f) & ~PrintCharmap()
```

<a id="sym-2031733"></a>

## absl::strings_internal::BlankCharmap

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/char_map.h, строка 150 · function

```
Charmap absl::strings_internal::BlankCharmap()
```

Возвращает результат Charmap::FromString с аргументами "\t ". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–150

```
150 Возвращает Charmap::FromString("\t ")
```

<a id="sym-2031734"></a>

## absl::strings_internal::GraphCharmap

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/char_map.h, строка 151 · function

```
Charmap absl::strings_internal::GraphCharmap()
```

AST · строки 151–151

```
151 Возвращает PrintCharmap() & ~SpaceCharmap()
```

<a id="sym-2031735"></a>

## absl::strings_internal::PunctCharmap

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/char_map.h, строка 152 · function

```
Charmap absl::strings_internal::PunctCharmap()
```

AST · строки 152–152

```
152 Возвращает GraphCharmap() & ~AlnumCharmap()
```

<a id="sym-2031736"></a>

## absl::strings_internal::BigUnsigned::BigUnsigned

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/charconv_bigint.h, строка 62 · function

```
absl::strings_internal::BigUnsigned::BigUnsigned()
```

AST · строки 62–62

```
62 Инициализирует — : size_(0), words_{}
62 Пустое тело функции.
```

<a id="sym-2031737"></a>

## absl::strings_internal::BigUnsigned::BigUnsigned

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/charconv_bigint.h, строка 63 · function

```
absl::strings_internal::BigUnsigned::BigUnsigned(uint64_t v)
```

AST · строки 63–66

```
64 Инициализирует — : size_((v >> 32) ? 2 : v ? 1 : 0), words_{static_cast<uint32_t>(v & 0xffffffffu), static_cast<uint32_t>(v >> 32)}
66 Пустое тело функции.
```

<a id="sym-2031738"></a>

## absl::strings_internal::BigUnsigned::BigUnsigned

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/charconv_bigint.h, строка 71 · function

```
absl::strings_internal::BigUnsigned::BigUnsigned(absl::string_view sv)
```

AST · строки 71–83

```
71 Инициализирует — : size_(0), words_{}
74 Если (std::find_if_not(sv.begin(), sv.end(), ascii_isdigit) != sv.end() || sv.empty())
76   Завершает вызов без значения
78 Объявляет — int exponent_adjust = ReadDigits(sv.data(), sv.data() + sv.size(), Digits10() + 1);
80 Если (exponent_adjust > 0)
81   Вызывает MultiplyByTenToTheNth(exponent_adjust)
```

<a id="sym-2031739"></a>

## absl::strings_internal::BigUnsigned::ReadFloatMantissa

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/charconv_bigint.h, строка 89 · prototype

```
int absl::strings_internal::BigUnsigned::ReadFloatMantissa(const ParsedFloat & fp,int significant_digits)
```

Комментарий исходника

```
Loads the mantissa value of a previously-parsed float.

Returns the associated decimal exponent.  The value of the parsed float is
exactly *this * 10**exponent.
```

<a id="sym-2031740"></a>

## absl::strings_internal::BigUnsigned::Digits10

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/charconv_bigint.h, строка 96 · function

```
int absl::strings_internal::BigUnsigned::Digits10()
```

AST · строки 96–99

```
98 Возвращает static_cast<uint64_t>(max_words) * 9975007 / 1035508
```

<a id="sym-2031741"></a>

## absl::strings_internal::BigUnsigned::ShiftLeft

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/charconv_bigint.h, строка 102 · function

```
void absl::strings_internal::BigUnsigned::ShiftLeft(int count)
```

AST · строки 102–126

```
103 Если (count > 0)
104   Объявляет — const int word_shift = count / 32;
105   Если (word_shift >= max_words)
106     Вызывает SetToZero()
107     Завершает вызов без значения
109   Записывает в size_ значение (std::min)(size_ + word_shift, max_words)
110   Обновляет count операцией %= с 32
111   Если (count == 0)
112     Вызывает std::copy_backward(words_, words_ + size_ - word_shift, words_ + size_)
113   Иначе
114     Цикл — for (int i = (std::min)(size_, max_words - 1); i > word_shift; --i)
115       Записывает в words_[i] значение (words_[i - word_shift] << count) | (words_[i - word_shift - 1] >> (32 - count))
118     Записывает в words_[word_shift] значение words_[0] << count
120     Если (size_ < max_words && words_[size_])
121       Операция — ++size_
124   Вызывает std::fill(words_, words_ + word_shift, 0u)
```

<a id="sym-2031742"></a>

## absl::strings_internal::BigUnsigned::MultiplyBy

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/charconv_bigint.h, строка 130 · function

```
void absl::strings_internal::BigUnsigned::MultiplyBy(uint32_t v)
```

AST · строки 130–150

```
131 Если (size_ == 0 || v == 1)
132   Завершает вызов без значения
134 Если (v == 0)
135   Вызывает SetToZero()
136   Завершает вызов без значения
138 Объявляет — const uint64_t factor = v;
139 Объявляет — uint64_t window = 0;
140 Цикл — for (int i = 0; i < size_; ++i)
141   Обновляет window операцией += с factor * words_[i]
142   Записывает в words_[i] значение window & 0xffffffff
143   Обновляет window операцией >>= с 32
146 Если (window && size_ < max_words)
147   Записывает в words_[size_] значение window & 0xffffffff
148   Операция — ++size_
```

<a id="sym-2031743"></a>

## absl::strings_internal::BigUnsigned::MultiplyBy

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/charconv_bigint.h, строка 152 · function

```
void absl::strings_internal::BigUnsigned::MultiplyBy(uint64_t v)
```

AST · строки 152–161

```
153 Объявляет — uint32_t words[2];
154 Записывает в words[0] значение static_cast<uint32_t>(v)
155 Записывает в words[1] значение static_cast<uint32_t>(v >> 32)
156 Если (words[1] == 0)
157   Вызывает MultiplyBy(words[0])
158 Иначе
159   Вызывает MultiplyBy(2, words)
```

<a id="sym-2031744"></a>

## absl::strings_internal::BigUnsigned::MultiplyByFiveToTheNth

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/charconv_bigint.h, строка 164 · function

```
void absl::strings_internal::BigUnsigned::MultiplyByFiveToTheNth(int n)
```

AST · строки 164–172

```
165 Цикл с условием — while (n >= kMaxSmallPowerOfFive)
166   Вызывает MultiplyBy(kFiveToNth[kMaxSmallPowerOfFive])
167   Обновляет n операцией -= с kMaxSmallPowerOfFive
169 Если (n > 0)
170   Вызывает MultiplyBy(kFiveToNth[n])
```

<a id="sym-2031745"></a>

## absl::strings_internal::BigUnsigned::MultiplyByTenToTheNth

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/charconv_bigint.h, строка 175 · function

```
void absl::strings_internal::BigUnsigned::MultiplyByTenToTheNth(int n)
```

AST · строки 175–186

```
176 Если (n > kMaxSmallPowerOfTen)
179   Вызывает MultiplyByFiveToTheNth(n)
180   Вызывает ShiftLeft(n)
181 Иначе
181   Если (n > 0)
184     Вызывает MultiplyBy(kTenToNth[n])
```

<a id="sym-2031746"></a>

## absl::strings_internal::BigUnsigned::FiveToTheNth

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/charconv_bigint.h, строка 191 · prototype

```
BigUnsigned absl::strings_internal::BigUnsigned::FiveToTheNth(int n)
```

Комментарий исходника

```
Returns the value of 5**n, for non-negative n.  This implementation uses
a lookup table, and is faster then seeding a BigUnsigned with 1 and calling
MultiplyByFiveToTheNth().
```

<a id="sym-2031747"></a>

## absl::strings_internal::BigUnsigned::MultiplyBy

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/charconv_bigint.h, строка 195 · function

```
void absl::strings_internal::BigUnsigned::MultiplyBy(const BigUnsigned<M> & other)
```

AST · строки 195–197

```
196 Вызывает MultiplyBy(other.size(), other.words())
```

<a id="sym-2031748"></a>

## absl::strings_internal::BigUnsigned::SetToZero

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/charconv_bigint.h, строка 199 · function

```
void absl::strings_internal::BigUnsigned::SetToZero()
```

AST · строки 199–202

```
200 Вызывает std::fill(words_, words_ + size_, 0u)
201 Записывает в size_ значение 0
```

<a id="sym-2031749"></a>

## absl::strings_internal::BigUnsigned::GetWord

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/charconv_bigint.h, строка 206 · function

```
uint32_t absl::strings_internal::BigUnsigned::GetWord(int index) const
```

AST · строки 206–211

```
207 Если (index < 0 || index >= size_)
208   Возвращает 0
210 Возвращает words_[index]
```

<a id="sym-2031750"></a>

## absl::strings_internal::BigUnsigned::ToString

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/charconv_bigint.h, строка 215 · prototype

```
std::string absl::strings_internal::BigUnsigned::ToString() const
```

Комментарий исходника

```
Returns this integer as a decimal string.  This is not used in the decimal-
to-binary conversion; it is intended to aid in testing.
```

<a id="sym-2031751"></a>

## absl::strings_internal::BigUnsigned::size

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/charconv_bigint.h, строка 217 · function

```
int absl::strings_internal::BigUnsigned::size() const
```

AST · строки 217–217

```
217 Возвращает size_
```

<a id="sym-2031752"></a>

## absl::strings_internal::BigUnsigned::words

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/charconv_bigint.h, строка 218 · function

```
const uint32_t * absl::strings_internal::BigUnsigned::words() const
```

AST · строки 218–218

```
218 Возвращает words_
```

<a id="sym-2031753"></a>

## absl::strings_internal::BigUnsigned::ReadDigits

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/charconv_bigint.h, строка 237 · prototype

```
int absl::strings_internal::BigUnsigned::ReadDigits(const char * begin,const char * end,int significant_digits)
```

Комментарий исходника

```
Reads the number between [begin, end), possibly containing a decimal point,
into this BigUnsigned.

Callers are required to ensure [begin, end) contains a valid number, with
one or more decimal digits and at most one decimal point.  This routine
will behave unpredictably if these preconditions are not met.

Only the first `significant_digits` digits are read.  Digits beyond this
limit are "sticky": If the final significant digit is 0 or 5, and if any
dropped digit is nonzero, then that final significant digit is adjusted up
to 1 or 6.  This adjustment allows for precise rounding.

Returns `exponent_adjustment`, a power-of-ten exponent adjustment to
account for the decimal point and for dropped significant digits.  After
this function returns,
actual_value_of_parsed_string ~= *this * 10**exponent_adjustment.
```

<a id="sym-2031754"></a>

## absl::strings_internal::BigUnsigned::MultiplyStep

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/charconv_bigint.h, строка 267 · prototype

```
void absl::strings_internal::BigUnsigned::MultiplyStep(int original_size,const uint32_t * other_words,int other_size,int step)
```

Комментарий исходника

```
Working from high-to-low ensures that we do not overwrite the portions of
the initial value of *this which are still needed for later steps.

Once called with step == 0, *this contains the result of the
multiplication.

`original_size` is the size_ of *this before the first call to
MultiplyStep().  `other_words` and `other_size` are the contents of our
operand.  `step` is the step to perform, as described above.
```

<a id="sym-2031755"></a>

## absl::strings_internal::BigUnsigned::MultiplyBy

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/charconv_bigint.h, строка 270 · function

```
void absl::strings_internal::BigUnsigned::MultiplyBy(int other_size,const uint32_t * other_words)
```

AST · строки 270–277

```
271 Объявляет — const int original_size = size_;
272 Объявляет — const int first_step = (std::min)(original_size + other_size - 2, max_words - 1);
274 Цикл — for (int step = first_step; step >= 0; --step)
275   Вызывает MultiplyStep(original_size, other_words, other_size, step)
```

<a id="sym-2031756"></a>

## absl::strings_internal::BigUnsigned::AddWithCarry

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/charconv_bigint.h, строка 280 · function

```
void absl::strings_internal::BigUnsigned::AddWithCarry(int index,uint32_t value)
```

AST · строки 280–294

```
281 Если (value)
282   Цикл с условием — while (index < max_words && value > 0)
283     Обновляет words_[index] операцией += с value
285     Если (value > words_[index])
286       Записывает в value значение 1
287       Операция — ++index
288     Иначе
289       Записывает в value значение 0
292   Записывает в size_ значение (std::min)(max_words, (std::max)(index + 1, size_))
```

<a id="sym-2031757"></a>

## absl::strings_internal::BigUnsigned::AddWithCarry

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/charconv_bigint.h, строка 296 · function

```
void absl::strings_internal::BigUnsigned::AddWithCarry(int index,uint64_t value)
```

AST · строки 296–318

```
297 Если (value && index < max_words)
298   Объявляет — uint32_t high = value >> 32;
299   Объявляет — uint32_t low = value & 0xffffffff;
300   Обновляет words_[index] операцией += с low
301   Если (words_[index] < low)
302     Операция — ++high
303     Если (high == 0)
306       Вызывает AddWithCarry(index + 2, static_cast<uint32_t>(1))
307       Завершает вызов без значения
310   Если (high > 0)
311     Вызывает AddWithCarry(index + 1, high)
312   Иначе
315     Записывает в size_ значение (std::min)(max_words, (std::max)(index + 1, size_))
```

<a id="sym-2031758"></a>

## absl::strings_internal::BigUnsigned::DivMod

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/charconv_bigint.h, строка 323 · function

```
uint32_t absl::strings_internal::BigUnsigned::DivMod()
```

AST · строки 323–336

```
324 Объявляет — uint64_t accumulator = 0;
325 Цикл — for (int i = size_ - 1; i >= 0; --i)
326   Обновляет accumulator операцией <<= с 32
327   Обновляет accumulator операцией += с words_[i]
329   Записывает в words_[i] значение static_cast<uint32_t>(accumulator / divisor)
330   Записывает в accumulator значение accumulator % divisor
332 Цикл с условием — while (size_ > 0 && words_[size_ - 1] == 0)
333   Операция — --size_
335 Возвращает static_cast<uint32_t>(accumulator)
```

<a id="sym-2031759"></a>

## absl::strings_internal::Compare

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/charconv_bigint.h, строка 353 · function

```
int absl::strings_internal::Compare(const BigUnsigned<N> & lhs,const BigUnsigned<M> & rhs)
```

AST · строки 353–365

```
354 Объявляет — int limit = (std::max)(lhs.size(), rhs.size());
355 Цикл — for (int i = limit - 1; i >= 0; --i)
356   Объявляет — const uint32_t lhs_word = lhs.GetWord(i);
357   Объявляет — const uint32_t rhs_word = rhs.GetWord(i);
358   Если (lhs_word < rhs_word)
359     Возвращает -1
360   Иначе
360     Если (lhs_word > rhs_word)
361       Возвращает 1
364 Возвращает 0
```

<a id="sym-2031760"></a>

## absl::strings_internal::operator ==

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/charconv_bigint.h, строка 368 · function

```
bool absl::strings_internal::operator ==(const BigUnsigned<N> & lhs,const BigUnsigned<M> & rhs)
```

AST · строки 368–376

```
369 Объявляет — int limit = (std::max)(lhs.size(), rhs.size());
370 Цикл — for (int i = 0; i < limit; ++i)
371   Если (lhs.GetWord(i) != rhs.GetWord(i))
372     Возвращает false
375 Возвращает true
```

<a id="sym-2031761"></a>

## absl::strings_internal::operator !=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/charconv_bigint.h, строка 379 · function

```
bool absl::strings_internal::operator !=(const BigUnsigned<N> & lhs,const BigUnsigned<M> & rhs)
```

AST · строки 379–381

```
380 Возвращает !(lhs == rhs)
```

<a id="sym-2031762"></a>

## absl::strings_internal::operator <

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/charconv_bigint.h, строка 384 · function

```
bool absl::strings_internal::operator <(const BigUnsigned<N> & lhs,const BigUnsigned<M> & rhs)
```

AST · строки 384–386

```
385 Возвращает Compare(lhs, rhs) == -1
```

<a id="sym-2031763"></a>

## absl::strings_internal::operator >

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/charconv_bigint.h, строка 389 · function

```
bool absl::strings_internal::operator >(const BigUnsigned<N> & lhs,const BigUnsigned<M> & rhs)
```

Результат определяет оператор < для левого операнда rhs и правого операнда lhs.

AST · строки 389–391

```
390 Возвращает rhs < lhs
```

<a id="sym-2031764"></a>

## absl::strings_internal::operator <=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/charconv_bigint.h, строка 393 · function

```
bool absl::strings_internal::operator <=(const BigUnsigned<N> & lhs,const BigUnsigned<M> & rhs)
```

AST · строки 393–395

```
394 Возвращает !(rhs < lhs)
```

<a id="sym-2031765"></a>

## absl::strings_internal::operator >=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/charconv_bigint.h, строка 397 · function

```
bool absl::strings_internal::operator >=(const BigUnsigned<N> & lhs,const BigUnsigned<M> & rhs)
```

AST · строки 397–399

```
398 Возвращает !(lhs < rhs)
```

<a id="sym-2031766"></a>

## absl::strings_internal::operator <<

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/charconv_bigint.h, строка 403 · function

```
std::ostream & absl::strings_internal::operator <<(std::ostream & os,const BigUnsigned<N> & num)
```

Границы Ctags · строки 403–405

```
404 Возвращает os << num.ToString()
```

<a id="sym-2031767"></a>

## absl::strings_internal::ParseFloat

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/charconv_parse.h, строка 88 · prototype

```
ParsedFloat absl::strings_internal::ParseFloat(const char * begin,const char * end,absl::chars_format format_flags)
```

Комментарий исходника

```
Read the floating point number in the provided range, and populate
ParsedFloat accordingly.

format_flags is a bitmask value specifying what patterns this API will match.
`scientific` and `fixed`  are honored per std::from_chars rules
([utility.from.chars], C++17): if exactly one of these bits is set, then an
exponent is required, or dislallowed, respectively.

Template parameter `base` must be either 10 or 16.  For base 16, a "0x" is
*not* consumed.  The `hex` bit from format_flags is ignored by ParseFloat.
```

<a id="sym-2031768"></a>

## absl::strings_internal::ParseFloat

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/charconv_parse.h, строка 91 · prototype

```
ParsedFloat absl::strings_internal::ParseFloat(const char * begin,const char * end,absl::chars_format format_flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-2031769"></a>

## absl::strings_internal::ParseFloat

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/charconv_parse.h, строка 93 · prototype

```
ParsedFloat absl::strings_internal::ParseFloat(const char * begin,const char * end,absl::chars_format format_flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-2031770"></a>

## absl::cord_internal::IsDataEdge

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_data_edge.h, строка 32 · function

```
bool absl::cord_internal::IsDataEdge(const CordRep * edge)
```

AST · строки 32–41

```
33 Вызывает assert(edge != nullptr)
38 Если (edge->tag == EXTERNAL || edge->tag >= FLAT)
38   Возвращает true
39 Если (edge->tag == SUBSTRING)
39   Записывает в edge значение edge->substring()->child
40 Возвращает edge->tag == EXTERNAL || edge->tag >= FLAT
```

<a id="sym-2031771"></a>

## absl::cord_internal::EdgeData

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_data_edge.h, строка 45 · function

```
absl::string_view absl::cord_internal::EdgeData(const CordRep * edge)
```

AST · строки 45–57

```
46 Вызывает assert(IsDataEdge(edge))
48 Объявляет — size_t offset = 0;
49 Объявляет — const size_t length = edge->length;
50 Если (edge->IsSubstring())
51   Записывает в offset значение edge->substring()->start
52   Записывает в edge значение edge->substring()->child
54 Возвращает edge->tag >= FLAT ? absl::string_view{edge->flat()->Data() + offset, length} : absl::string_view{edge->external()->base + offset, length}
```

<a id="sym-2031772"></a>

## absl::cord_internal::enable_cord_ring_buffer

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_internal.h, строка 67 · function

```
void absl::cord_internal::enable_cord_ring_buffer(bool enable)
```

Передаёт управление cord_ring_buffer_enabled.store с аргументами enable, std::memory_order_relaxed. Сам вызов записан как отдельная инструкция.

AST · строки 67–69

```
68 Вызывает cord_ring_buffer_enabled.store(enable, std::memory_order_relaxed)
```

<a id="sym-2031773"></a>

## absl::cord_internal::enable_shallow_subcords

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_internal.h, строка 71 · function

```
void absl::cord_internal::enable_shallow_subcords(bool enable)
```

Передаёт управление shallow_subcords_enabled.store с аргументами enable, std::memory_order_relaxed. Сам вызов записан как отдельная инструкция.

AST · строки 71–73

```
72 Вызывает shallow_subcords_enabled.store(enable, std::memory_order_relaxed)
```

<a id="sym-2031774"></a>

## absl::cord_internal::LogFatalNodeType

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_internal.h, строка 92 · prototype

```
ABSL_ATTRIBUTE_NORETURN void absl::cord_internal::LogFatalNodeType(CordRep * rep)
```

Комментарий исходника

```
Emits a fatal error "Unexpected node type: xyz" and aborts the program.
```

<a id="sym-2031775"></a>

## absl::cord_internal::RefcountAndFlags::RefcountAndFlags

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_internal.h, строка 98 · function

```
absl::cord_internal::RefcountAndFlags::RefcountAndFlags()
```

AST · строки 98–98

```
98 Инициализирует — : count_{kRefIncrement}
98 Пустое тело функции.
```

<a id="sym-2031776"></a>

## absl::cord_internal::RefcountAndFlags::RefcountAndFlags

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_internal.h, строка 100 · function

```
absl::cord_internal::RefcountAndFlags::RefcountAndFlags(Immortal)
```

AST · строки 100–100

```
100 Инициализирует — : count_(kImmortalFlag)
100 Пустое тело функции.
```

<a id="sym-2031777"></a>

## absl::cord_internal::RefcountAndFlags::Increment

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_internal.h, строка 103 · function

```
void absl::cord_internal::RefcountAndFlags::Increment()
```

Передаёт управление count_.fetch_add с аргументами kRefIncrement, std::memory_order_relaxed. Сам вызов записан как отдельная инструкция.

AST · строки 103–105

```
104 Вызывает count_.fetch_add(kRefIncrement, std::memory_order_relaxed)
```

<a id="sym-2031778"></a>

## absl::cord_internal::RefcountAndFlags::Decrement

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_internal.h, строка 114 · function

```
bool absl::cord_internal::RefcountAndFlags::Decrement()
```

AST · строки 114–120

```
115 Объявляет — int32_t refcount = count_.load(std::memory_order_acquire) & kRefcountMask;
116 Вызывает assert(refcount > 0 || refcount & kImmortalFlag)
117 Возвращает refcount != kRefIncrement && (count_.fetch_sub(kRefIncrement, std::memory_order_acq_rel) & kRefcountMask) != kRefIncrement
```

<a id="sym-2031779"></a>

## absl::cord_internal::RefcountAndFlags::DecrementExpectHighRefcount

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_internal.h, строка 123 · function

```
bool absl::cord_internal::RefcountAndFlags::DecrementExpectHighRefcount()
```

AST · строки 123–129

```
124 Объявляет — int32_t refcount = count_.fetch_sub(kRefIncrement, std::memory_order_acq_rel) & kRefcountMask;
127 Вызывает assert(refcount > 0 || refcount & kImmortalFlag)
128 Возвращает refcount != kRefIncrement
```

<a id="sym-2031780"></a>

## absl::cord_internal::RefcountAndFlags::Get

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_internal.h, строка 132 · function

```
size_t absl::cord_internal::RefcountAndFlags::Get() const
```

AST · строки 132–135

```
133 Возвращает static_cast<size_t>(count_.load(std::memory_order_acquire) >> kNumFlags)
```

<a id="sym-2031781"></a>

## absl::cord_internal::RefcountAndFlags::IsOne

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_internal.h, строка 145 · function

```
bool absl::cord_internal::RefcountAndFlags::IsOne()
```

AST · строки 145–148

```
146 Возвращает (count_.load(std::memory_order_acquire) & kRefcountMask) == kRefIncrement
```

<a id="sym-2031782"></a>

## absl::cord_internal::RefcountAndFlags::IsImmortal

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_internal.h, строка 150 · function

```
bool absl::cord_internal::RefcountAndFlags::IsImmortal() const
```

AST · строки 150–152

```
151 Возвращает (count_.load(std::memory_order_relaxed) & kImmortalFlag) != 0
```

<a id="sym-2031783"></a>

## absl::cord_internal::CordRep::CordRep

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_internal.h, строка 223 · prototype

```
absl::cord_internal::CordRep::CordRep()
```

Явное объявление · строки 223–223

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2031784"></a>

## absl::cord_internal::CordRep::CordRep

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_internal.h, строка 224 · function

```
absl::cord_internal::CordRep::CordRep(RefcountAndFlags::Immortal immortal,size_t l)
```

AST · строки 224–225

```
225 Инициализирует — : length(l), refcount(immortal), tag(EXTERNAL), storage{}
225 Пустое тело функции.
```

<a id="sym-2031785"></a>

## absl::cord_internal::CordRep::IsRing

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_internal.h, строка 246 · function

```
bool absl::cord_internal::CordRep::IsRing() const
```

Результат определяет оператор == для левого операнда tag и правого операнда RING.

AST · строки 246–246

```
246 Возвращает tag == RING
```

<a id="sym-2031786"></a>

## absl::cord_internal::CordRep::IsSubstring

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_internal.h, строка 247 · function

```
bool absl::cord_internal::CordRep::IsSubstring() const
```

Результат определяет оператор == для левого операнда tag и правого операнда SUBSTRING.

AST · строки 247–247

```
247 Возвращает tag == SUBSTRING
```

<a id="sym-2031787"></a>

## absl::cord_internal::CordRep::IsCrc

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_internal.h, строка 248 · function

```
bool absl::cord_internal::CordRep::IsCrc() const
```

Результат определяет оператор == для левого операнда tag и правого операнда CRC.

AST · строки 248–248

```
248 Возвращает tag == CRC
```

<a id="sym-2031788"></a>

## absl::cord_internal::CordRep::IsExternal

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_internal.h, строка 249 · function

```
bool absl::cord_internal::CordRep::IsExternal() const
```

Результат определяет оператор == для левого операнда tag и правого операнда EXTERNAL.

AST · строки 249–249

```
249 Возвращает tag == EXTERNAL
```

<a id="sym-2031789"></a>

## absl::cord_internal::CordRep::IsFlat

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_internal.h, строка 250 · function

```
bool absl::cord_internal::CordRep::IsFlat() const
```

Результат определяет оператор >= для левого операнда tag и правого операнда FLAT.

AST · строки 250–250

```
250 Возвращает tag >= FLAT
```

<a id="sym-2031790"></a>

## absl::cord_internal::CordRep::IsBtree

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_internal.h, строка 251 · function

```
bool absl::cord_internal::CordRep::IsBtree() const
```

Результат определяет оператор == для левого операнда tag и правого операнда BTREE.

AST · строки 251–251

```
251 Возвращает tag == BTREE
```

<a id="sym-2031791"></a>

## absl::cord_internal::CordRep::ring

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_internal.h, строка 253 · prototype

```
CordRepRing * absl::cord_internal::CordRep::ring()
```

[Разбор связанной реализации](symbols-2033.md#sym-2032121)

<a id="sym-2031792"></a>

## absl::cord_internal::CordRep::ring

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_internal.h, строка 254 · prototype

```
const CordRepRing * absl::cord_internal::CordRep::ring() const
```

[Разбор связанной реализации](symbols-2033.md#sym-2032122)

<a id="sym-2031793"></a>

## absl::cord_internal::CordRep::substring

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_internal.h, строка 255 · prototype

```
CordRepSubstring * absl::cord_internal::CordRep::substring()
```

[Разбор связанной реализации](symbols-2032.md#sym-2031844)

<a id="sym-2031794"></a>

## absl::cord_internal::CordRep::substring

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_internal.h, строка 256 · prototype

```
const CordRepSubstring * absl::cord_internal::CordRep::substring() const
```

[Разбор связанной реализации](symbols-2032.md#sym-2031845)

<a id="sym-2031795"></a>

## absl::cord_internal::CordRep::crc

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_internal.h, строка 257 · prototype

```
CordRepCrc * absl::cord_internal::CordRep::crc()
```

[Разбор связанной реализации](symbols-2033.md#sym-2032014)

<a id="sym-2031796"></a>

## absl::cord_internal::CordRep::crc

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_internal.h, строка 258 · prototype

```
const CordRepCrc * absl::cord_internal::CordRep::crc() const
```

[Разбор связанной реализации](symbols-2033.md#sym-2032015)

<a id="sym-2031797"></a>

## absl::cord_internal::CordRep::external

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_internal.h, строка 259 · prototype

```
CordRepExternal * absl::cord_internal::CordRep::external()
```

[Разбор связанной реализации](symbols-2032.md#sym-2031846)

<a id="sym-2031798"></a>

## absl::cord_internal::CordRep::external

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_internal.h, строка 260 · prototype

```
const CordRepExternal * absl::cord_internal::CordRep::external() const
```

[Разбор связанной реализации](symbols-2032.md#sym-2031847)

<a id="sym-2031799"></a>

## absl::cord_internal::CordRep::flat

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_internal.h, строка 261 · prototype

```
CordRepFlat * absl::cord_internal::CordRep::flat()
```

[Разбор связанной реализации](symbols-2033.md#sym-2032034)

<a id="sym-2031800"></a>

## absl::cord_internal::CordRep::flat

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_internal.h, строка 262 · prototype

```
const CordRepFlat * absl::cord_internal::CordRep::flat() const
```

[Разбор связанной реализации](symbols-2033.md#sym-2032035)

<a id="sym-2031801"></a>

## absl::cord_internal::CordRep::btree

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_internal.h, строка 263 · prototype

```
CordRepBtree * absl::cord_internal::CordRep::btree()
```

[Разбор связанной реализации](symbols-2032.md#sym-2031926)

<a id="sym-2031802"></a>

## absl::cord_internal::CordRep::btree

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_internal.h, строка 264 · prototype

```
const CordRepBtree * absl::cord_internal::CordRep::btree() const
```

[Разбор связанной реализации](symbols-2032.md#sym-2031927)

<a id="sym-2031803"></a>

## absl::cord_internal::CordRep::Destroy

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_internal.h, строка 270 · prototype

```
void absl::cord_internal::CordRep::Destroy(CordRep * rep)
```

Комментарий исходника

```
Destroys the provided `rep`.
```

<a id="sym-2031804"></a>

## absl::cord_internal::CordRep::Ref

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_internal.h, строка 274 · prototype

```
CordRep * absl::cord_internal::CordRep::Ref(CordRep * rep)
```

[Разбор связанной реализации](symbols-2032.md#sym-2031848)

Комментарий исходника

```
Increments the reference count of `rep`.
Requires `rep` to be a non-null pointer value.
```

<a id="sym-2031805"></a>

## absl::cord_internal::CordRep::Unref

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_internal.h, строка 278 · prototype

```
void absl::cord_internal::CordRep::Unref(CordRep * rep)
```

[Разбор связанной реализации](symbols-2032.md#sym-2031849)

Комментарий исходника

```
Decrements the reference count of `rep`. Destroys rep if count reaches
zero. Requires `rep` to be a non-null pointer value.
```

<a id="sym-2031806"></a>

## absl::cord_internal::CordRepSubstring::Create

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_internal.h, строка 289 · prototype

```
CordRepSubstring * absl::cord_internal::CordRepSubstring::Create(CordRep * child,size_t pos,size_t n)
```

[Разбор связанной реализации](symbols-2032.md#sym-2031816)

Комментарий исходника

```
Creates a substring on `child`, adopting a reference on `child`.
Requires `child` to be either a flat or external node, and `pos` and `n` to
form a non-empty partial sub range of `'child`, i.e.:
`n > 0 && n < length && n + pos <= length`
```

<a id="sym-2031807"></a>

## absl::cord_internal::CordRepSubstring::Substring

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_internal.h, строка 297 · prototype

```
CordRep * absl::cord_internal::CordRepSubstring::Substring(CordRep * rep,size_t pos,size_t n)
```

[Разбор связанной реализации](symbols-2032.md#sym-2031817)

Комментарий исходника

```
Creates a substring of `rep`. Does not adopt a reference on `rep`.
Requires `IsDataEdge(rep) && n > 0 && pos + n <= rep->length`.
If `n == rep->length` then this method returns `CordRep::Ref(rep)`
If `rep` is a substring of a flat or external node, then this method will
return a new substring of that flat or external node with `pos` adjusted
with the original `start` position.
```

<a id="sym-2031808"></a>

## absl::cord_internal::CordRepExternal::CordRepExternal

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_internal.h, строка 308 · prototype

```
absl::cord_internal::CordRepExternal::CordRepExternal()
```

Явное объявление · строки 308–308

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2031809"></a>

## absl::cord_internal::CordRepExternal::CordRepExternal

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_internal.h, строка 309 · function

```
absl::cord_internal::CordRepExternal::CordRepExternal(absl::string_view str)
```

AST · строки 309–312

```
310 Инициализирует — : CordRep(RefcountAndFlags::Immortal{}, str.size()), base(str.data()), releaser_invoker(nullptr)
312 Пустое тело функции.
```

<a id="sym-2031810"></a>

## absl::cord_internal::CordRepExternal::Delete

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_internal.h, строка 320 · prototype

```
void absl::cord_internal::CordRepExternal::Delete(CordRep * rep)
```

[Разбор связанной реализации](symbols-2032.md#sym-2031818)

Комментарий исходника

```
Deletes (releases) the external rep.
Requires rep != nullptr and rep->IsExternal()
```

<a id="sym-2031811"></a>

## absl::cord_internal::InvokeReleaser

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_internal.h, строка 328 · function

```
void absl::cord_internal::InvokeReleaser(Rank0,Releaser && releaser,absl::string_view data)
```

AST · строки 328–330

```
329 Вызывает ::absl::base_internal::invoke(std::forward<Releaser>(releaser), data)
```

<a id="sym-2031812"></a>

## absl::cord_internal::InvokeReleaser

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_internal.h, строка 334 · function

```
void absl::cord_internal::InvokeReleaser(Rank1,Releaser && releaser,absl::string_view)
```

AST · строки 334–336

```
335 Вызывает ::absl::base_internal::invoke(std::forward<Releaser>(releaser))
```

<a id="sym-2031813"></a>

## absl::cord_internal::CordRepExternalImpl::CordRepExternalImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_internal.h, строка 346 · function

```
absl::cord_internal::CordRepExternalImpl::CordRepExternalImpl(T && releaser,int)
```

AST · строки 346–349

```
347 Инициализирует — : CordRepExternalImpl::CompressedTuple(std::forward<T>(releaser))
348 Записывает в this->releaser_invoker значение &Release
```

<a id="sym-2031814"></a>

## absl::cord_internal::CordRepExternalImpl::~CordRepExternalImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_internal.h, строка 351 · function

```
absl::cord_internal::CordRepExternalImpl::~CordRepExternalImpl()
```

AST · строки 351–354

```
352 Вызывает InvokeReleaser(Rank0{}, std::move(this->template get<0>()), absl::string_view(base, length))
```

<a id="sym-2031815"></a>

## absl::cord_internal::CordRepExternalImpl::Release

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_internal.h, строка 356 · function

```
void absl::cord_internal::CordRepExternalImpl::Release(CordRepExternal * rep)
```

AST · строки 356–358

```
357 Операция — delete static_cast<CordRepExternalImpl*>(rep)
```

<a id="sym-2031816"></a>

## absl::cord_internal::CordRepSubstring::Create

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_internal.h, строка 361 · function

```
CordRepSubstring * absl::cord_internal::CordRepSubstring::Create(CordRep * child,size_t pos,size_t n)
```

AST · строки 361–381

```
363 Вызывает assert(child != nullptr)
364 Вызывает assert(n > 0)
365 Вызывает assert(n < child->length)
366 Вызывает assert(pos < child->length)
367 Вызывает assert(n <= child->length - pos)
371 Если (ABSL_PREDICT_FALSE(!(child->IsExternal() || child->IsFlat())))
372   Вызывает LogFatalNodeType(child)
375 Объявляет — CordRepSubstring* rep = new CordRepSubstring();
376 Записывает в rep->length значение n
377 Записывает в rep->tag значение SUBSTRING
378 Записывает в rep->start значение pos
379 Записывает в rep->child значение child
380 Возвращает rep
```

<a id="sym-2031817"></a>

## absl::cord_internal::CordRepSubstring::Substring

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_internal.h, строка 383 · function

```
CordRep * absl::cord_internal::CordRepSubstring::Substring(CordRep * rep,size_t pos,size_t n)
```

AST · строки 383–400

```
385 Вызывает assert(rep != nullptr)
386 Вызывает assert(n != 0)
387 Вызывает assert(pos < rep->length)
388 Вызывает assert(n <= rep->length - pos)
389 Если (n == rep->length)
389   Возвращает CordRep::Ref(rep)
390 Если (rep->IsSubstring())
391   Обновляет pos операцией += с rep->substring()->start
392   Записывает в rep значение rep->substring()->child
394 Объявляет — CordRepSubstring* substr = new CordRepSubstring();
395 Записывает в substr->length значение n
396 Записывает в substr->tag значение SUBSTRING
397 Записывает в substr->start значение pos
398 Записывает в substr->child значение CordRep::Ref(rep)
399 Возвращает substr
```

<a id="sym-2031818"></a>

## absl::cord_internal::CordRepExternal::Delete

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_internal.h, строка 402 · function

```
void absl::cord_internal::CordRepExternal::Delete(CordRep * rep)
```

AST · строки 402–407

```
403 Вызывает assert(rep != nullptr && rep->IsExternal())
404 Объявляет — auto* rep_external = static_cast<CordRepExternal*>(rep);
405 Вызывает assert(rep_external->releaser_invoker != nullptr)
406 Вызывает rep_external->releaser_invoker(rep_external)
```

<a id="sym-2031819"></a>

## absl::cord_internal::ConstInitExternalStorage::value

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_internal.h, строка 416 · prototype

```
ABSL_CONST_INIT CordRepExternal absl::cord_internal::ConstInitExternalStorage::value(Str::value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2031820"></a>

## absl::cord_internal::GetOrNull

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_internal.h, строка 422 · function

```
char absl::cord_internal::GetOrNull(absl::string_view data,size_t pos)
```

AST · строки 422–424

```
423 Возвращает pos < data.size() ? data[pos] : '\0'
```

<a id="sym-2031821"></a>

## absl::cord_internal::LittleEndianByte

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_internal.h, строка 440 · function

```
cordz_info_t absl::cord_internal::LittleEndianByte(unsigned char value)
```

AST · строки 440–446

```
441 Ветка препроцессора — #if defined(ABSL_IS_BIG_ENDIAN)
442   Возвращает static_cast<cordz_info_t>(value) << ((sizeof(cordz_info_t) - 1) * 8)
443   Ветка препроцессора — #else
444     Возвращает value
```

<a id="sym-2031822"></a>

## absl::cord_internal::InlineData::InlineData

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_internal.h, строка 464 · function

```
absl::cord_internal::InlineData::InlineData()
```

AST · строки 464–464

```
464 Инициализирует — : as_chars_{0}
464 Пустое тело функции.
```

<a id="sym-2031823"></a>

## absl::cord_internal::InlineData::InlineData

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_internal.h, строка 465 · function

```
absl::cord_internal::InlineData::InlineData(DefaultInitType)
```

AST · строки 465–465

```
465 Пустое тело функции.
```

<a id="sym-2031824"></a>

## absl::cord_internal::InlineData::InlineData

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_internal.h, строка 466 · function

```
absl::cord_internal::InlineData::InlineData(CordRep * rep)
```

AST · строки 466–466

```
466 Инициализирует — : as_tree_(rep)
466 Пустое тело функции.
```

<a id="sym-2031825"></a>

## absl::cord_internal::InlineData::InlineData

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_internal.h, строка 467 · function

```
absl::cord_internal::InlineData::InlineData(absl::string_view chars)
```

AST · строки 467–483

```
468 Инициализирует — : as_chars_{static_cast<char>((chars.size() << 1)), GetOrNull(chars, 0), GetOrNull(chars, 1), GetOrNull(chars, 2), GetOrNull(chars, 3), GetOrNull(chars, 4), GetOrNull(chars, 5), GetOrNull(chars, 6), GetOrNull(chars, 7), GetOrNull(chars, 8), GetOrNull(chars, 9), GetOrNull(chars, 10), GetOrNull(chars, 11), GetOrNull(chars, 12), GetOrNull(chars, 13), GetOrNull(chars, 14)}
483 Пустое тело функции.
```

<a id="sym-2031826"></a>

## absl::cord_internal::InlineData::is_empty

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_internal.h, строка 487 · function

```
bool absl::cord_internal::InlineData::is_empty() const
```

AST · строки 487–487

```
487 Возвращает tag() == 0
```

<a id="sym-2031827"></a>

## absl::cord_internal::InlineData::is_tree

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_internal.h, строка 490 · function

```
bool absl::cord_internal::InlineData::is_tree() const
```

AST · строки 490–490

```
490 Возвращает (tag() & 1) != 0
```

<a id="sym-2031828"></a>

## absl::cord_internal::InlineData::is_profiled

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_internal.h, строка 494 · function

```
bool absl::cord_internal::InlineData::is_profiled() const
```

AST · строки 494–497

```
495 Вызывает assert(is_tree())
496 Возвращает as_tree_.cordz_info != kNullCordzInfo
```

<a id="sym-2031829"></a>

## absl::cord_internal::InlineData::is_either_profiled

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_internal.h, строка 502 · function

```
bool absl::cord_internal::InlineData::is_either_profiled(const InlineData & data1,const InlineData & data2)
```

AST · строки 502–507

```
504 Вызывает assert(data1.is_tree() && data2.is_tree())
505 Возвращает (data1.as_tree_.cordz_info | data2.as_tree_.cordz_info) != kNullCordzInfo
```

<a id="sym-2031830"></a>

## absl::cord_internal::InlineData::cordz_info

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_internal.h, строка 512 · function

```
CordzInfo * absl::cord_internal::InlineData::cordz_info() const
```

AST · строки 512–518

```
513 Вызывает assert(is_tree())
514 Объявляет — intptr_t info = static_cast<intptr_t>(absl::little_endian::ToHost64( static_cast<uint64_t>(as_tree_.cordz_info)));
516 Вызывает assert(info & 1)
517 Возвращает reinterpret_cast<CordzInfo*>(info - 1)
```

<a id="sym-2031831"></a>

## absl::cord_internal::InlineData::set_cordz_info

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_internal.h, строка 523 · function

```
void absl::cord_internal::InlineData::set_cordz_info(CordzInfo * cordz_info)
```

AST · строки 523–528

```
524 Вызывает assert(is_tree())
525 Объявляет — uintptr_t info = reinterpret_cast<uintptr_t>(cordz_info) | 1;
526 Записывает в as_tree_.cordz_info значение static_cast<cordz_info_t>(absl::little_endian::FromHost64(info))
```

<a id="sym-2031832"></a>

## absl::cord_internal::InlineData::clear_cordz_info

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_internal.h, строка 531 · function

```
void absl::cord_internal::InlineData::clear_cordz_info()
```

AST · строки 531–534

```
532 Вызывает assert(is_tree())
533 Записывает в as_tree_.cordz_info значение kNullCordzInfo
```

<a id="sym-2031833"></a>

## absl::cord_internal::InlineData::as_chars

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_internal.h, строка 538 · function

```
const char * absl::cord_internal::InlineData::as_chars() const
```

AST · строки 538–541

```
539 Вызывает assert(!is_tree())
540 Возвращает &as_chars_[1]
```

<a id="sym-2031834"></a>

## absl::cord_internal::InlineData::as_chars

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_internal.h, строка 558 · function

```
char * absl::cord_internal::InlineData::as_chars()
```

AST · строки 558–558

```
558 Возвращает &as_chars_[1]
```

<a id="sym-2031835"></a>

## absl::cord_internal::InlineData::as_tree

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_internal.h, строка 562 · function

```
CordRep * absl::cord_internal::InlineData::as_tree() const
```

AST · строки 562–565

```
563 Вызывает assert(is_tree())
564 Возвращает as_tree_.rep
```

<a id="sym-2031836"></a>

## absl::cord_internal::InlineData::make_tree

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_internal.h, строка 569 · function

```
void absl::cord_internal::InlineData::make_tree(CordRep * rep)
```

AST · строки 569–572

```
570 Записывает в as_tree_.rep значение rep
571 Записывает в as_tree_.cordz_info значение kNullCordzInfo
```

<a id="sym-2031837"></a>

## absl::cord_internal::InlineData::set_tree

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_internal.h, строка 577 · function

```
void absl::cord_internal::InlineData::set_tree(CordRep * rep)
```

AST · строки 577–580

```
578 Вызывает assert(is_tree())
579 Записывает в as_tree_.rep значение rep
```

<a id="sym-2031838"></a>

## absl::cord_internal::InlineData::inline_size

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_internal.h, строка 584 · function

```
size_t absl::cord_internal::InlineData::inline_size() const
```

AST · строки 584–587

```
585 Вызывает assert(!is_tree())
586 Возвращает static_cast<size_t>(tag()) >> 1
```

<a id="sym-2031839"></a>

## absl::cord_internal::InlineData::set_inline_size

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_internal.h, строка 592 · function

```
void absl::cord_internal::InlineData::set_inline_size(size_t size)
```

AST · строки 592–595

```
593 Вызывает ABSL_ASSERT(size <= kMaxInline)
594 Записывает в tag() значение static_cast<int8_t>(size << 1)
```

<a id="sym-2031840"></a>

## absl::cord_internal::InlineData::Compare

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_internal.h, строка 603 · function

```
int absl::cord_internal::InlineData::Compare(const InlineData & rhs) const
```

AST · строки 603–618

```
604 Объявляет — uint64_t x, y;
605 Вызывает memcpy(&x, as_chars(), sizeof(x))
606 Вызывает memcpy(&y, rhs.as_chars(), sizeof(y))
607 Если (x == y)
608   Вызывает memcpy(&x, as_chars() + 7, sizeof(x))
609   Вызывает memcpy(&y, rhs.as_chars() + 7, sizeof(y))
610   Если (x == y)
611     Если (inline_size() == rhs.inline_size())
611       Возвращает 0
612     Возвращает inline_size() < rhs.inline_size() ? -1 : 1
615 Записывает в x значение absl::big_endian::FromHost64(x)
616 Записывает в y значение absl::big_endian::FromHost64(y)
617 Возвращает x < y ? -1 : 1
```

<a id="sym-2031841"></a>

## absl::cord_internal::InlineData::AsTree::AsTree

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_internal.h, строка 623 · function

```
absl::cord_internal::InlineData::AsTree::AsTree(absl::cord_internal::CordRep * tree)
```

AST · строки 623–623

```
623 Инициализирует — : rep(tree)
623 Пустое тело функции.
```

<a id="sym-2031842"></a>

## absl::cord_internal::InlineData::tag

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_internal.h, строка 628 · function

```
int8_t & absl::cord_internal::InlineData::tag()
```

Границы Ctags · строки 628–628

```
628 Возвращает reinterpret_cast<int8_t*>(this)[0]
```

<a id="sym-2031843"></a>

## absl::cord_internal::InlineData::tag

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_internal.h, строка 629 · function

```
int8_t absl::cord_internal::InlineData::tag() const
```

AST · строки 629–629

```
629 Возвращает reinterpret_cast<const int8_t*>(this)[0]
```

<a id="sym-2031844"></a>

## absl::cord_internal::CordRep::substring

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_internal.h, строка 643 · function

```
CordRepSubstring * absl::cord_internal::CordRep::substring()
```

AST · строки 643–646

```
644 Вызывает assert(IsSubstring())
645 Возвращает static_cast<CordRepSubstring*>(this)
```

<a id="sym-2031845"></a>

## absl::cord_internal::CordRep::substring

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_internal.h, строка 648 · function

```
const CordRepSubstring * absl::cord_internal::CordRep::substring() const
```

AST · строки 648–651

```
649 Вызывает assert(IsSubstring())
650 Возвращает static_cast<const CordRepSubstring*>(this)
```

<a id="sym-2031846"></a>

## absl::cord_internal::CordRep::external

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_internal.h, строка 653 · function

```
CordRepExternal * absl::cord_internal::CordRep::external()
```

AST · строки 653–656

```
654 Вызывает assert(IsExternal())
655 Возвращает static_cast<CordRepExternal*>(this)
```

<a id="sym-2031847"></a>

## absl::cord_internal::CordRep::external

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_internal.h, строка 658 · function

```
const CordRepExternal * absl::cord_internal::CordRep::external() const
```

AST · строки 658–661

```
659 Вызывает assert(IsExternal())
660 Возвращает static_cast<const CordRepExternal*>(this)
```

<a id="sym-2031848"></a>

## absl::cord_internal::CordRep::Ref

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_internal.h, строка 663 · function

```
CordRep * absl::cord_internal::CordRep::Ref(CordRep * rep)
```

AST · строки 663–669

```
666 Вызывает ABSL_ASSUME(rep != nullptr)
667 Вызывает rep->refcount.Increment()
668 Возвращает rep
```

<a id="sym-2031849"></a>

## absl::cord_internal::CordRep::Unref

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_internal.h, строка 671 · function

```
void absl::cord_internal::CordRep::Unref(CordRep * rep)
```

AST · строки 671–678

```
672 Вызывает assert(rep != nullptr)
675 Если (ABSL_PREDICT_FALSE(!rep->refcount.DecrementExpectHighRefcount()))
676   Вызывает Destroy(rep)
```

<a id="sym-2031850"></a>

## absl::cord_internal::CordRepBtree::Create

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 162 · prototype

```
CordRepBtree * absl::cord_internal::CordRepBtree::Create(CordRep * rep)
```

[Разбор связанной реализации](symbols-2032.md#sym-2031955)

Комментарий исходника

```
Creates a btree from the given input. Adopts a ref of `rep`.
If the input `rep` is itself a btree, i.e., `IsBtree()`, then this
function immediately returns `rep->btree()`. If the input is a valid data
edge (see IsDataEdge()), then a new leaf node is returned containing `rep`
as the sole data edge. Else, the input is assumed to be a (legacy) concat
tree, and the input is consumed and transformed into a btree().
```

<a id="sym-2031851"></a>

## absl::cord_internal::CordRepBtree::Destroy

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 166 · prototype

```
void absl::cord_internal::CordRepBtree::Destroy(CordRepBtree * tree)
```

Комментарий исходника

```
Destroys the provided tree. Should only be called by cord internal API's,
typically after a ref_count.Decrement() on the last reference count.
```

<a id="sym-2031852"></a>

## absl::cord_internal::CordRepBtree::Delete

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 169 · function

```
void absl::cord_internal::CordRepBtree::Delete(CordRepBtree * tree)
```

AST · строки 169–169

```
169 Операция — delete tree
```

<a id="sym-2031853"></a>

## absl::cord_internal::CordRepBtree::Unref

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 175 · prototype

```
void absl::cord_internal::CordRepBtree::Unref(absl::Span<CordRep * const> edges)
```

[Разбор связанной реализации](symbols-2032.md#sym-2031937)

Комментарий исходника

```
Unrefs all edges in `edges` which are assumed to be 'likely one'.
```

<a id="sym-2031854"></a>

## absl::cord_internal::CordRepBtree::Append

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 186 · prototype

```
CordRepBtree * absl::cord_internal::CordRepBtree::Append(CordRepBtree * tree,CordRep * rep)
```

[Разбор связанной реализации](symbols-2032.md#sym-2031959)

Комментарий исходника

```
Appends / Prepends an existing CordRep instance to this tree.
The below methods accept three types of input:
1) `rep` is a data node (See `IsDataNode` for valid data edges).
`rep` is appended or prepended to this tree 'as is'.
2) `rep` is a BTREE.
`rep` is merged into `tree` respecting the Append/Prepend order.
3) `rep` is some other (legacy) type.
`rep` is converted in place and added to `tree`
Requires `tree` and `rep` to be not null.
```

<a id="sym-2031855"></a>

## absl::cord_internal::CordRepBtree::Prepend

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 187 · prototype

```
CordRepBtree * absl::cord_internal::CordRepBtree::Prepend(CordRepBtree * tree,CordRep * rep)
```

[Разбор связанной реализации](symbols-2032.md#sym-2031960)

<a id="sym-2031856"></a>

## absl::cord_internal::CordRepBtree::Append

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 200 · prototype

```
CordRepBtree * absl::cord_internal::CordRepBtree::Append(CordRepBtree * tree,string_view data,size_t extra=0)
```

Комментарий исходника

```
Append/Prepend the data in `data` to this tree.
The `extra` parameter defines how much extra capacity should be allocated
for any additional FLAT being allocated. This is an optimization hint from
the caller. For example, a caller may need to add 2 string_views of data
"abc" and "defghi" which are not consecutive. The caller can in this case
invoke `AddData(tree, "abc", 6)`, and any newly added flat is allocated
where possible with at least 6 bytes of extra capacity beyond `length`.
This helps avoiding data getting fragmented over multiple flats.
There is no limit on the size of `data`. If `data` can not be stored inside
a single flat, then the function will iteratively add flats until all data
has been consumed and appended or prepended to the tree.
```

<a id="sym-2031857"></a>

## absl::cord_internal::CordRepBtree::Prepend

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 202 · prototype

```
CordRepBtree * absl::cord_internal::CordRepBtree::Prepend(CordRepBtree * tree,string_view data,size_t extra=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-2031858"></a>

## absl::cord_internal::CordRepBtree::SubTree

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 210 · prototype

```
CordRep * absl::cord_internal::CordRepBtree::SubTree(size_t offset,size_t n)
```

Комментарий исходника

```
Returns a new tree, containing `n` bytes of data from this instance
starting at offset `offset`. Where possible, the returned tree shares
(re-uses) data edges and nodes with this instance to minimize the
combined memory footprint of both trees.
Requires `offset + n <= length`. Returns `nullptr` if `n` is zero.
```

<a id="sym-2031859"></a>

## absl::cord_internal::CordRepBtree::RemoveSuffix

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 223 · prototype

```
CordRep * absl::cord_internal::CordRepBtree::RemoveSuffix(CordRepBtree * tree,size_t n)
```

Комментарий исходника

```
Removes `n` trailing bytes from `tree`, and returns the resulting tree
or data edge. Returns `tree` if n is zero, and nullptr if n == length.
This function is logically identical to:
result = tree->SubTree(0, tree->length - n);
Unref(tree);
return result;
However, the actual implementation will as much as possible perform 'in
place' modifications on the tree on all nodes and edges that are mutable.
For example, in a fully privately owned tree with the last edge being a
flat of length 12, RemoveSuffix(1) will simply set the length of that data
edge to 11, and reduce the length of all nodes on the edge path by 1.
```

<a id="sym-2031860"></a>

## absl::cord_internal::CordRepBtree::GetCharacter

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 226 · prototype

```
char absl::cord_internal::CordRepBtree::GetCharacter(size_t offset) const
```

Комментарий исходника

```
Returns the character at the given offset.
```

<a id="sym-2031861"></a>

## absl::cord_internal::CordRepBtree::IsFlat

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 231 · prototype

```
bool absl::cord_internal::CordRepBtree::IsFlat(absl::string_view * fragment) const
```

Комментарий исходника

```
Returns true if this node holds a single data edge, and if so, sets
`fragment` to reference the contained data. `fragment` is an optional
output parameter and allowed to be null.
```

<a id="sym-2031862"></a>

## absl::cord_internal::CordRepBtree::IsFlat

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 237 · prototype

```
bool absl::cord_internal::CordRepBtree::IsFlat(size_t offset,size_t n,absl::string_view * fragment) const
```

Комментарий исходника

```
Returns true if the data of `n` bytes starting at offset `offset`
is contained in a single data edge, and if so, sets fragment to reference
the contained data. `fragment` is an optional output parameter and allowed
to be null.
```

<a id="sym-2031863"></a>

## absl::cord_internal::CordRepBtree::GetAppendBuffer

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 251 · prototype

```
Span<char> absl::cord_internal::CordRepBtree::GetAppendBuffer(size_t size)
```

[Разбор связанной реализации](symbols-2032.md#sym-2031956)

Комментарий исходника

```
Returns a span (mutable range of bytes) of up to `size` bytes into the
last FLAT data edge inside this tree under the following conditions:
- none of the nodes down into the FLAT node are shared.
- the last data edge in this tree is a non-shared FLAT.
- the referenced FLAT has additional capacity available.
If all these conditions are met, a non-empty span is returned, and the
length of the flat node and involved tree nodes have been increased by
`span.length()`. The caller is responsible for immediately assigning values
to all uninitialized data reference by the returned span.
Requires `this->refcount.IsOne()`: this function forces the caller to do
this fast path check on the top level node, as this is the most commonly
shared node of a cord tree.
```

<a id="sym-2031864"></a>

## absl::cord_internal::CordRepBtree::ExtractAppendBuffer

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 280 · prototype

```
ExtractResult absl::cord_internal::CordRepBtree::ExtractAppendBuffer(CordRepBtree * tree,size_t extra_capacity=1)
```

Комментарий исходника

```
Extracts the right-most data edge from this tree iff:
- the tree and all internal edges to the right-most node are not shared.
- the right-most node is a FLAT node and not shared.
- the right-most node has at least the desired extra capacity.

Returns {tree, nullptr} if any of the above conditions are not met.
This method effectively removes data from the tree. The intent of this
method is to allow applications appending small string data to use
pre-existing capacity, and add the modified rep back to the tree.

Simplified such code would look similar to this:
void MyTreeBuilder::Append(string_view data) {
ExtractResult result = CordRepBtree::ExtractAppendBuffer(tree_, 1);
if (CordRep* rep = result.extracted) {
size_t available = rep->Capacity() - rep->length;
size_t n = std::min(data.size(), n);
memcpy(rep->Data(), data.data(), n);
rep->length += n;
data.remove_prefix(n);
if (!result.tree->IsBtree()) {
tree_ = CordRepBtree::Create(result.tree);
}
tree_ = CordRepBtree::Append(tree_, rep);
}
...
// Remaining edge in `result.tree`.
}
```

<a id="sym-2031865"></a>

## absl::cord_internal::CordRepBtree::height

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 286 · function

```
int absl::cord_internal::CordRepBtree::height() const
```

AST · строки 286–286

```
286 Возвращает static_cast<int>(storage[0])
```

<a id="sym-2031866"></a>

## absl::cord_internal::CordRepBtree::begin

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 289 · function

```
size_t absl::cord_internal::CordRepBtree::begin() const
```

AST · строки 289–289

```
289 Возвращает static_cast<size_t>(storage[1])
```

<a id="sym-2031867"></a>

## absl::cord_internal::CordRepBtree::back

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 290 · function

```
size_t absl::cord_internal::CordRepBtree::back() const
```

AST · строки 290–290

```
290 Возвращает static_cast<size_t>(storage[2]) - 1
```

<a id="sym-2031868"></a>

## absl::cord_internal::CordRepBtree::end

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 291 · function

```
size_t absl::cord_internal::CordRepBtree::end() const
```

AST · строки 291–291

```
291 Возвращает static_cast<size_t>(storage[2])
```

<a id="sym-2031869"></a>

## absl::cord_internal::CordRepBtree::index

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 292 · function

```
size_t absl::cord_internal::CordRepBtree::index(EdgeType edge) const
```

AST · строки 292–294

```
293 Возвращает edge == kFront ? begin() : back()
```

<a id="sym-2031870"></a>

## absl::cord_internal::CordRepBtree::size

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 302 · function

```
size_t absl::cord_internal::CordRepBtree::size() const
```

AST · строки 302–302

```
302 Возвращает end() - begin()
```

<a id="sym-2031871"></a>

## absl::cord_internal::CordRepBtree::capacity

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 303 · function

```
size_t absl::cord_internal::CordRepBtree::capacity() const
```

AST · строки 303–303

```
303 Возвращает kMaxCapacity
```

<a id="sym-2031872"></a>

## absl::cord_internal::CordRepBtree::Edge

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 306 · prototype

```
CordRep * absl::cord_internal::CordRepBtree::Edge(size_t index) const
```

[Разбор связанной реализации](symbols-2032.md#sym-2031929)

Комментарий исходника

```
Edge access
```

<a id="sym-2031873"></a>

## absl::cord_internal::CordRepBtree::Edge

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 307 · prototype

```
CordRep * absl::cord_internal::CordRepBtree::Edge(EdgeType edge_type) const
```

[Разбор связанной реализации](symbols-2032.md#sym-2031930)

<a id="sym-2031874"></a>

## absl::cord_internal::CordRepBtree::Edges

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 308 · prototype

```
absl::Span<CordRep * const> absl::cord_internal::CordRepBtree::Edges() const
```

[Разбор связанной реализации](symbols-2032.md#sym-2031931)

<a id="sym-2031875"></a>

## absl::cord_internal::CordRepBtree::Edges

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 309 · prototype

```
absl::Span<CordRep * const> absl::cord_internal::CordRepBtree::Edges(size_t begin,size_t end) const
```

[Разбор связанной реализации](symbols-2032.md#sym-2031932)

<a id="sym-2031876"></a>

## absl::cord_internal::CordRepBtree::Data

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 313 · prototype

```
absl::string_view absl::cord_internal::CordRepBtree::Data(size_t index) const
```

[Разбор связанной реализации](symbols-2032.md#sym-2031933)

Комментарий исходника

```
Returns reference to the data edge at `index`.
Requires this instance to be a leaf node, and `index` to be valid index.
```

<a id="sym-2031877"></a>

## absl::cord_internal::CordRepBtree::IsValid

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 323 · prototype

```
bool absl::cord_internal::CordRepBtree::IsValid(const CordRepBtree * tree,bool shallow=false)
```

Комментарий исходника

```
Diagnostics: returns true if `tree` is valid and internally consistent.
If `shallow` is false, then the provided top level node and all child nodes
below it are recursively checked. If `shallow` is true, only the provided
node in `tree` and the cumulative length, type and height of the direct
child nodes of `tree` are checked. The value of `shallow` is ignored if the
internal `cord_btree_exhaustive_validation` diagnostics variable is true,
in which case the performed validations works as if `shallow` were false.
This function is intended for debugging and testing purposes only.
```

<a id="sym-2031878"></a>

## absl::cord_internal::CordRepBtree::AssertValid

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 331 · prototype

```
CordRepBtree * absl::cord_internal::CordRepBtree::AssertValid(CordRepBtree * tree,bool shallow=true)
```

[Разбор связанной реализации](symbols-2032.md#sym-2031961)

Комментарий исходника

```
Diagnostics: asserts that the provided tree is valid.
`AssertValid()` performs a shallow validation by default. `shallow` can be
set to false in which case an exhaustive validation is performed. This
function is implemented in terms of calling `IsValid()` and asserting the
return value to be true. See `IsValid()` for more information.
This function is intended for debugging and testing purposes only.
```

<a id="sym-2031879"></a>

## absl::cord_internal::CordRepBtree::AssertValid

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 332 · prototype

```
const CordRepBtree * absl::cord_internal::CordRepBtree::AssertValid(const CordRepBtree * tree,bool shallow=true)
```

[Разбор связанной реализации](symbols-2032.md#sym-2031962)

<a id="sym-2031880"></a>

## absl::cord_internal::CordRepBtree::Dump

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 337 · prototype

```
void absl::cord_internal::CordRepBtree::Dump(const CordRep * rep,std::ostream & stream)
```

Комментарий исходника

```
Diagnostics: dump the contents of this tree to `stream`.
This function is intended for debugging and testing purposes only.
```

<a id="sym-2031881"></a>

## absl::cord_internal::CordRepBtree::Dump

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 338 · prototype

```
void absl::cord_internal::CordRepBtree::Dump(const CordRep * rep,absl::string_view label,std::ostream & stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-2031882"></a>

## absl::cord_internal::CordRepBtree::Dump

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 340 · prototype

```
void absl::cord_internal::CordRepBtree::Dump(const CordRep * rep,absl::string_view label,bool include_contents,std::ostream & stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-2031883"></a>

## absl::cord_internal::CordRepBtree::AddEdge

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 352 · prototype

```
OpResult absl::cord_internal::CordRepBtree::AddEdge(bool owned,CordRep * edge,size_t delta)
```

Комментарий исходника

```
Adds the edge `edge` to this node if possible. `owned` indicates if the
current node is potentially shared or not with other threads. Returns:
- {kSelf, <this>}
The edge was directly added to this node.
- {kCopied, <node>}
The edge was added to a copy of this node.
- {kPopped, New(edge, height())}
A new leg with the edge was created as this node has no extra capacity.
```

<a id="sym-2031884"></a>

## absl::cord_internal::CordRepBtree::SetEdge

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 361 · prototype

```
OpResult absl::cord_internal::CordRepBtree::SetEdge(bool owned,CordRep * edge,size_t delta)
```

Комментарий исходника

```
Replaces the front or back edge with the provided new edge. Returns:
- {kSelf, <this>}
The edge was directly set in this node. The old edge is unreffed.
- {kCopied, <node>}
A copy of this node was created with the new edge value.
In both cases, the function adopts a reference on `edge`.
```

<a id="sym-2031885"></a>

## absl::cord_internal::CordRepBtree::New

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 364 · prototype

```
CordRepBtree * absl::cord_internal::CordRepBtree::New(int height=0)
```

[Разбор связанной реализации](symbols-2032.md#sym-2031934)

Комментарий исходника

```
Creates a new empty node at the specified height.
```

<a id="sym-2031886"></a>

## absl::cord_internal::CordRepBtree::New

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 368 · prototype

```
CordRepBtree * absl::cord_internal::CordRepBtree::New(CordRep * rep)
```

[Разбор связанной реализации](symbols-2032.md#sym-2031935)

Комментарий исходника

```
Creates a new node containing `rep`, with the height being computed
automatically based on the type of `rep`.
```

<a id="sym-2031887"></a>

## absl::cord_internal::CordRepBtree::New

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 372 · prototype

```
CordRepBtree * absl::cord_internal::CordRepBtree::New(CordRepBtree * front,CordRepBtree * back)
```

[Разбор связанной реализации](symbols-2032.md#sym-2031936)

Комментарий исходника

```
Creates a new node containing both `front` and `back` at height
`front.height() + 1`. Requires `back.height() == front.height()`.
```

<a id="sym-2031888"></a>

## absl::cord_internal::CordRepBtree::Rebuild

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 377 · prototype

```
CordRepBtree * absl::cord_internal::CordRepBtree::Rebuild(CordRepBtree * tree)
```

Комментарий исходника

```
Creates a fully balanced tree from the provided tree by rebuilding a new
tree from all data edges in the input. This function is automatically
invoked internally when the tree exceeds the maximum height.
```

<a id="sym-2031889"></a>

## absl::cord_internal::CordRepBtree::CordRepBtree

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 380 · prototype

```
absl::cord_internal::CordRepBtree::CordRepBtree()
```

Явное объявление · строки 380–380

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2031890"></a>

## absl::cord_internal::CordRepBtree::~CordRepBtree

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 381 · prototype

```
absl::cord_internal::CordRepBtree::~CordRepBtree()
```

Явное объявление · строки 381–381

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2031891"></a>

## absl::cord_internal::CordRepBtree::InitInstance

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 384 · prototype

```
void absl::cord_internal::CordRepBtree::InitInstance(int height,size_t begin=0,size_t end=0)
```

[Разбор связанной реализации](symbols-2032.md#sym-2031928)

Комментарий исходника

```
Initializes the main properties `tag`, `begin`, `end`, `height`.
```

<a id="sym-2031892"></a>

## absl::cord_internal::CordRepBtree::set_begin

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 387 · function

```
void absl::cord_internal::CordRepBtree::set_begin(size_t begin)
```

AST · строки 387–387

```
387 Записывает в storage[1] значение static_cast<uint8_t>(begin)
```

<a id="sym-2031893"></a>

## absl::cord_internal::CordRepBtree::set_end

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 388 · function

```
void absl::cord_internal::CordRepBtree::set_end(size_t end)
```

AST · строки 388–388

```
388 Записывает в storage[2] значение static_cast<uint8_t>(end)
```

<a id="sym-2031894"></a>

## absl::cord_internal::CordRepBtree::sub_fetch_begin

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 393 · function

```
size_t absl::cord_internal::CordRepBtree::sub_fetch_begin(size_t n)
```

AST · строки 393–396

```
394 Обновляет storage[1] операцией -= с static_cast<uint8_t>(n)
395 Возвращает storage[1]
```

<a id="sym-2031895"></a>

## absl::cord_internal::CordRepBtree::fetch_add_end

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 400 · function

```
size_t absl::cord_internal::CordRepBtree::fetch_add_end(size_t n)
```

AST · строки 400–404

```
401 Объявляет — const uint8_t current = storage[2];
402 Записывает в storage[2] значение static_cast<uint8_t>(current + n)
403 Возвращает current
```

<a id="sym-2031896"></a>

## absl::cord_internal::CordRepBtree::IndexOf

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 409 · prototype

```
Position absl::cord_internal::CordRepBtree::IndexOf(size_t offset) const
```

[Разбор связанной реализации](symbols-2032.md#sym-2031950)

Комментарий исходника

```
Returns the index of the last edge starting on, or before `offset`, with
`n` containing the relative offset of `offset` inside that edge.
Requires `offset` < length.
```

<a id="sym-2031897"></a>

## absl::cord_internal::CordRepBtree::IndexBefore

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 421 · prototype

```
Position absl::cord_internal::CordRepBtree::IndexBefore(size_t offset) const
```

[Разбор связанной реализации](symbols-2032.md#sym-2031951)

Комментарий исходника

```
Returns the index of the last edge starting before `offset`, with `n`
containing the relative offset of `offset` inside that edge.
This function is useful to find the edges for some span of bytes ending at
`offset` (i.e., `n` bytes). For example:

Position pos = IndexBefore(n)
edges = Edges(begin(), pos.index)     // All full edges (may be empty)
last = Sub(Edge(pos.index), 0, pos.n) // Last partial edge (may be empty)

Requires 0 < `offset` <= length.
```

<a id="sym-2031898"></a>

## absl::cord_internal::CordRepBtree::IndexOfLength

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 427 · prototype

```
Position absl::cord_internal::CordRepBtree::IndexOfLength(size_t n) const
```

[Разбор связанной реализации](symbols-2032.md#sym-2031953)

Комментарий исходника

```
Returns the index of the edge ending at (or on) length `length`, and the
number of bytes inside that edge up to `length`. For example, if we have a
Node with 2 edges, one of 10 and one of 20 long, then IndexOfLength(27)
will return {1, 17}, and IndexOfLength(10) will return {0, 10}.
```

<a id="sym-2031899"></a>

## absl::cord_internal::CordRepBtree::IndexBefore

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 432 · prototype

```
Position absl::cord_internal::CordRepBtree::IndexBefore(Position front,size_t offset) const
```

[Разбор связанной реализации](symbols-2032.md#sym-2031952)

Комментарий исходника

```
Identical to the above function except starting from the position `front`.
This function is equivalent to `IndexBefore(front.n + offset)`, with
the difference that this function is optimized to start at `front.index`.
```

<a id="sym-2031900"></a>

## absl::cord_internal::CordRepBtree::IndexBeyond

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 439 · prototype

```
Position absl::cord_internal::CordRepBtree::IndexBeyond(size_t offset) const
```

[Разбор связанной реализации](symbols-2032.md#sym-2031954)

Комментарий исходника

```
Returns the index of the edge directly beyond the edge containing offset
`offset`, with `n` containing the distance of that edge from `offset`.
This function is useful for iteratively finding suffix nodes and remaining
partial bytes in left-most suffix nodes as for example in CopySuffix.
Requires `offset` < length.
```

<a id="sym-2031901"></a>

## absl::cord_internal::CordRepBtree::NewLeaf

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 447 · prototype

```
CordRepBtree * absl::cord_internal::CordRepBtree::NewLeaf(absl::string_view data,size_t extra)
```

Комментарий исходника

```
Creates a new leaf node containing as much data as possible from `data`.
The data is added either forwards or reversed depending on `edge_type`.
Callers must check the length of the returned node to determine if all data
was copied or not.
See the `Append/Prepend` function for the meaning and purpose of `extra`.
```

<a id="sym-2031902"></a>

## absl::cord_internal::CordRepBtree::CopyRaw

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 451 · prototype

```
CordRepBtree * absl::cord_internal::CordRepBtree::CopyRaw() const
```

[Разбор связанной реализации](symbols-2032.md#sym-2031938)

Комментарий исходника

```
Creates a raw copy of this Btree node, copying all properties, but
without adding any references to existing edges.
```

<a id="sym-2031903"></a>

## absl::cord_internal::CordRepBtree::Copy

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 454 · prototype

```
CordRepBtree * absl::cord_internal::CordRepBtree::Copy() const
```

[Разбор связанной реализации](symbols-2032.md#sym-2031939)

Комментарий исходника

```
Creates a full copy of this Btree node, adding a reference on all edges.
```

<a id="sym-2031904"></a>

## absl::cord_internal::CordRepBtree::CopyBeginTo

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 459 · prototype

```
CordRepBtree * absl::cord_internal::CordRepBtree::CopyBeginTo(size_t end,size_t new_length) const
```

[Разбор связанной реализации](symbols-2032.md#sym-2031941)

Комментарий исходника

```
Creates a partial copy of this Btree node, copying all edges up to `end`,
adding a reference on each copied edge, and sets the length of the newly
created copy to `new_length`.
```

<a id="sym-2031905"></a>

## absl::cord_internal::CordRepBtree::ConsumeBeginTo

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 467 · prototype

```
CordRepBtree * absl::cord_internal::CordRepBtree::ConsumeBeginTo(CordRepBtree * tree,size_t end,size_t new_length)
```

Комментарий исходника

```
Returns a tree containing the edges [tree->begin(), end) and length
of `new_length`. This method consumes a reference on the provided
tree, and logically performs the following operation:
result = tree->CopyBeginTo(end, new_length);
CordRep::Unref(tree);
return result;
```

<a id="sym-2031906"></a>

## absl::cord_internal::CordRepBtree::CopyToEndFrom

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 473 · prototype

```
CordRepBtree * absl::cord_internal::CordRepBtree::CopyToEndFrom(size_t begin,size_t new_length) const
```

[Разбор связанной реализации](symbols-2032.md#sym-2031940)

Комментарий исходника

```
Creates a partial copy of this Btree node, copying all edges starting at
`begin`, adding a reference on each copied edge, and sets the length of
the newly created copy to `new_length`.
```

<a id="sym-2031907"></a>

## absl::cord_internal::CordRepBtree::ExtractFront

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 481 · prototype

```
CordRep * absl::cord_internal::CordRepBtree::ExtractFront(CordRepBtree * tree)
```

Комментарий исходника

```
Extracts and returns the front edge from the provided tree.
This method consumes a reference on the provided tree, and logically
performs the following operation:
edge = CordRep::Ref(tree->Edge(kFront));
CordRep::Unref(tree);
return edge;
```

<a id="sym-2031908"></a>

## absl::cord_internal::CordRepBtree::MergeTrees

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 484 · prototype

```
CordRepBtree * absl::cord_internal::CordRepBtree::MergeTrees(CordRepBtree * left,CordRepBtree * right)
```

Комментарий исходника

```
Returns a tree containing the result of appending `right` to `left`.
```

<a id="sym-2031909"></a>

## absl::cord_internal::CordRepBtree::CreateSlow

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 488 · prototype

```
CordRepBtree * absl::cord_internal::CordRepBtree::CreateSlow(CordRep * rep)
```

Комментарий исходника

```
Fallback functions for `Create()`, `Append()` and `Prepend()` which
deal with legacy / non conforming input, i.e.: CONCAT trees.
```

<a id="sym-2031910"></a>

## absl::cord_internal::CordRepBtree::AppendSlow

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 489 · prototype

```
CordRepBtree * absl::cord_internal::CordRepBtree::AppendSlow(CordRepBtree *,CordRep * rep)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 897](symbols-2032.md#sym-2031959)

<a id="sym-2031911"></a>

## absl::cord_internal::CordRepBtree::PrependSlow

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 490 · prototype

```
CordRepBtree * absl::cord_internal::CordRepBtree::PrependSlow(CordRepBtree *,CordRep * rep)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 904](symbols-2032.md#sym-2031960)

<a id="sym-2031912"></a>

## absl::cord_internal::CordRepBtree::Rebuild

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 496 · prototype

```
void absl::cord_internal::CordRepBtree::Rebuild(CordRepBtree ** stack,CordRepBtree * tree,bool consume)
```

Комментарий исходника

```
Recursively rebuilds `tree` into `stack`. If 'consume` is set to true, the
function will consume a reference on `tree`. `stack` is a null terminated
array containing the new tree's state, with the current leaf node at
stack[0], and parent nodes above that, or null for 'top of tree'.
```

<a id="sym-2031913"></a>

## absl::cord_internal::CordRepBtree::AlignBegin

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 500 · prototype

```
void absl::cord_internal::CordRepBtree::AlignBegin()
```

[Разбор связанной реализации](symbols-2032.md#sym-2031942)

Комментарий исходника

```
Aligns existing edges to start at index 0, to allow for a new edge to be
added to the back of the current edges.
```

<a id="sym-2031914"></a>

## absl::cord_internal::CordRepBtree::AlignEnd

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 504 · prototype

```
void absl::cord_internal::CordRepBtree::AlignEnd()
```

[Разбор связанной реализации](symbols-2032.md#sym-2031943)

Комментарий исходника

```
Aligns existing edges to end at `capacity`, to allow for a new edge to be
added in front of the current edges.
```

<a id="sym-2031915"></a>

## absl::cord_internal::CordRepBtree::Add

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 510 · prototype

```
void absl::cord_internal::CordRepBtree::Add(CordRep * rep)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2032.md#sym-2031944) · [вариант 2](symbols-2032.md#sym-2031946)

Комментарий исходника

```
Adds the provided edge to this node.
Requires this node to have capacity for the edge. Realigns / moves
existing edges as needed to prepend or append the new edge.
```

<a id="sym-2031916"></a>

## absl::cord_internal::CordRepBtree::Add

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 516 · prototype

```
void absl::cord_internal::CordRepBtree::Add(absl::Span<CordRep * const>)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2032.md#sym-2031945) · [вариант 2](symbols-2032.md#sym-2031947)

Комментарий исходника

```
Adds the provided edges to this node.
Requires this node to have capacity for the edges. Realigns / moves
existing edges as needed to prepend or append the new edges.
```

<a id="sym-2031917"></a>

## absl::cord_internal::CordRepBtree::AddData

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 527 · prototype

```
absl::string_view absl::cord_internal::CordRepBtree::AddData(absl::string_view data,size_t extra)
```

Комментарий исходника

```
Adds data from `data` to this node until either all data has been consumed,
or there is no more capacity for additional flat nodes inside this node.
Requires the current node to be a leaf node, data to be non empty, and the
current node to have capacity for at least one more data edge.
Returns any remaining data from `data` that was not added, which is
depending on the edge type (front / back) either the remaining prefix of
suffix of the input.
See the `Append/Prepend` function for the meaning and purpose of `extra`.
```

<a id="sym-2031918"></a>

## absl::cord_internal::CordRepBtree::SetEdge

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 532 · prototype

```
void absl::cord_internal::CordRepBtree::SetEdge(CordRep * edge)
```

[Разбор связанной реализации](symbols-2032.md#sym-2031948)

Комментарий исходника

```
Replace the front or back edge with the provided value.
Adopts a reference on `edge` and unrefs the old edge.
```

<a id="sym-2031919"></a>

## absl::cord_internal::CordRepBtree::CopyPrefix

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 541 · prototype

```
CopyResult absl::cord_internal::CordRepBtree::CopyPrefix(size_t n,bool allow_folding=true)
```

Комментарий исходника

```
Returns a partial copy of the current tree containing the first `n` bytes
of data. `CopyResult` contains both the resulting edge and its height. The
resulting tree may be less high than the current tree, or even be a single
matching data edge if `allow_folding` is set to true.
For example, if `n == 1`, then the result will be the single data edge, and
height will be set to -1 (one below the owning leaf node). If n == 0, this
function returns null. Requires `n <= length`
```

<a id="sym-2031920"></a>

## absl::cord_internal::CordRepBtree::CopySuffix

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 550 · prototype

```
CopyResult absl::cord_internal::CordRepBtree::CopySuffix(size_t offset)
```

Комментарий исходника

```
Returns a partial copy of the current tree containing all data starting
after `offset`. `CopyResult` contains both the resulting edge and its
height. The resulting tree may be less high than the current tree, or even
be a single matching data edge. For example, if `n == length - 1`, then the
result will be a single data edge, and height will be set to -1 (one below
the owning leaf node).
Requires `offset < length`
```

<a id="sym-2031921"></a>

## absl::cord_internal::CordRepBtree::ToOpResult

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 554 · prototype

```
OpResult absl::cord_internal::CordRepBtree::ToOpResult(bool owned)
```

[Разбор связанной реализации](symbols-2032.md#sym-2031949)

Комментарий исходника

```
Returns a OpResult value of {this, kSelf} or {Copy(), kCopied}
depending on the value of `owned`.
```

<a id="sym-2031922"></a>

## absl::cord_internal::CordRepBtree::AddCordRep

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 558 · prototype

```
CordRepBtree * absl::cord_internal::CordRepBtree::AddCordRep(CordRepBtree * tree,CordRep * rep)
```

Комментарий исходника

```
Adds `rep` to the specified tree, returning the modified tree.
```

<a id="sym-2031923"></a>

## absl::cord_internal::CordRepBtree::AddData

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 563 · prototype

```
CordRepBtree * absl::cord_internal::CordRepBtree::AddData(CordRepBtree * tree,absl::string_view data,size_t extra=0)
```

Комментарий исходника

```
Adds `data` to the specified tree, returning the modified tree.
See the `Append/Prepend` function for the meaning and purpose of `extra`.
```

<a id="sym-2031924"></a>

## absl::cord_internal::CordRepBtree::Merge

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 570 · prototype

```
CordRepBtree * absl::cord_internal::CordRepBtree::Merge(CordRepBtree * dst,CordRepBtree * src)
```

Комментарий исходника

```
Merges `src` into `dst` with `src` being added either before (kFront) or
after (kBack) `dst`. Requires the height of `dst` to be greater than or
equal to the height of `src`.
```

<a id="sym-2031925"></a>

## absl::cord_internal::CordRepBtree::GetAppendBufferSlow

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 575 · prototype

```
Span<char> absl::cord_internal::CordRepBtree::GetAppendBufferSlow(size_t size)
```

Комментарий исходника

```
Fallback version of GetAppendBuffer for large trees: GetAppendBuffer()
implements an inlined version for trees of limited height (3 levels),
GetAppendBufferSlow implements the logic for large trees.
```

<a id="sym-2031926"></a>

## absl::cord_internal::CordRep::btree

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 590 · function

```
CordRepBtree * absl::cord_internal::CordRep::btree()
```

AST · строки 590–593

```
591 Вызывает assert(IsBtree())
592 Возвращает static_cast<CordRepBtree*>(this)
```

<a id="sym-2031927"></a>

## absl::cord_internal::CordRep::btree

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 595 · function

```
const CordRepBtree * absl::cord_internal::CordRep::btree() const
```

AST · строки 595–598

```
596 Вызывает assert(IsBtree())
597 Возвращает static_cast<const CordRepBtree*>(this)
```

<a id="sym-2031928"></a>

## absl::cord_internal::CordRepBtree::InitInstance

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 600 · function

```
void absl::cord_internal::CordRepBtree::InitInstance(int height,size_t begin,size_t end)
```

AST · строки 600–605

```
601 Записывает в tag значение BTREE
602 Записывает в storage[0] значение static_cast<uint8_t>(height)
603 Записывает в storage[1] значение static_cast<uint8_t>(begin)
604 Записывает в storage[2] значение static_cast<uint8_t>(end)
```

<a id="sym-2031929"></a>

## absl::cord_internal::CordRepBtree::Edge

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 607 · function

```
CordRep * absl::cord_internal::CordRepBtree::Edge(size_t index) const
```

AST · строки 607–611

```
608 Вызывает assert(index >= begin())
609 Вызывает assert(index < end())
610 Возвращает edges_[index]
```

<a id="sym-2031930"></a>

## absl::cord_internal::CordRepBtree::Edge

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 613 · function

```
CordRep * absl::cord_internal::CordRepBtree::Edge(EdgeType edge_type) const
```

AST · строки 613–615

```
614 Возвращает edges_[edge_type == kFront ? begin() : back()]
```

<a id="sym-2031931"></a>

## absl::cord_internal::CordRepBtree::Edges

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 617 · function

```
absl::Span<CordRep * const> absl::cord_internal::CordRepBtree::Edges() const
```

AST · строки 617–619

```
618 Возвращает {edges_ + begin(), size()}
```

<a id="sym-2031932"></a>

## absl::cord_internal::CordRepBtree::Edges

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 621 · function

```
absl::Span<CordRep * const> absl::cord_internal::CordRepBtree::Edges(size_t begin,size_t end) const
```

AST · строки 621–627

```
623 Вызывает assert(begin <= end)
624 Вызывает assert(begin >= this->begin())
625 Вызывает assert(end <= this->end())
626 Возвращает {edges_ + begin, static_cast<size_t>(end - begin)}
```

<a id="sym-2031933"></a>

## absl::cord_internal::CordRepBtree::Data

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 629 · function

```
absl::string_view absl::cord_internal::CordRepBtree::Data(size_t index) const
```

AST · строки 629–632

```
630 Вызывает assert(height() == 0)
631 Возвращает EdgeData(Edge(index))
```

<a id="sym-2031934"></a>

## absl::cord_internal::CordRepBtree::New

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 634 · function

```
CordRepBtree * absl::cord_internal::CordRepBtree::New(int height)
```

AST · строки 634–639

```
635 Объявляет — CordRepBtree* tree = new CordRepBtree;
636 Записывает в tree->length значение 0
637 Вызывает tree->InitInstance(height)
638 Возвращает tree
```

<a id="sym-2031935"></a>

## absl::cord_internal::CordRepBtree::New

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 641 · function

```
CordRepBtree * absl::cord_internal::CordRepBtree::New(CordRep * rep)
```

AST · строки 641–648

```
642 Объявляет — CordRepBtree* tree = new CordRepBtree;
643 Объявляет — int height = rep->IsBtree() ? rep->btree()->height() + 1 : 0;
644 Записывает в tree->length значение rep->length
645 Вызывает tree->InitInstance(height, /*begin=*/0, /*end=*/1)
646 Записывает в tree->edges_[0] значение rep
647 Возвращает tree
```

<a id="sym-2031936"></a>

## absl::cord_internal::CordRepBtree::New

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 650 · function

```
CordRepBtree * absl::cord_internal::CordRepBtree::New(CordRepBtree * front,CordRepBtree * back)
```

AST · строки 650–659

```
652 Вызывает assert(front->height() == back->height())
653 Объявляет — CordRepBtree* tree = new CordRepBtree;
654 Записывает в tree->length значение front->length + back->length
655 Вызывает tree->InitInstance(front->height() + 1, /*begin=*/0, /*end=*/2)
656 Записывает в tree->edges_[0] значение front
657 Записывает в tree->edges_[1] значение back
658 Возвращает tree
```

<a id="sym-2031937"></a>

## absl::cord_internal::CordRepBtree::Unref

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 661 · function

```
void absl::cord_internal::CordRepBtree::Unref(absl::Span<CordRep * const> edges)
```

AST · строки 661–667

```
662 Перебор — for (CordRep* edge : edges)
663   Если (ABSL_PREDICT_FALSE(!edge->refcount.Decrement()))
664     Вызывает CordRep::Destroy(edge)
```

<a id="sym-2031938"></a>

## absl::cord_internal::CordRepBtree::CopyRaw

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 669 · function

```
CordRepBtree * absl::cord_internal::CordRepBtree::CopyRaw() const
```

AST · строки 669–674

```
670 Объявляет — auto* tree = static_cast<CordRepBtree*>(::operator new(sizeof(CordRepBtree)));
671 Вызывает memcpy(static_cast<void*>(tree), this, sizeof(CordRepBtree))
672 Операция — new (&tree->refcount) RefcountAndFlags
673 Возвращает tree
```

<a id="sym-2031939"></a>

## absl::cord_internal::CordRepBtree::Copy

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 676 · function

```
CordRepBtree * absl::cord_internal::CordRepBtree::Copy() const
```

AST · строки 676–680

```
677 Объявляет — CordRepBtree* tree = CopyRaw();
678 Перебор — for (CordRep* rep : Edges())
678   Вызывает CordRep::Ref(rep)
679 Возвращает tree
```

<a id="sym-2031940"></a>

## absl::cord_internal::CordRepBtree::CopyToEndFrom

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 682 · function

```
CordRepBtree * absl::cord_internal::CordRepBtree::CopyToEndFrom(size_t begin,size_t new_length) const
```

AST · строки 682–691

```
684 Вызывает assert(begin >= this->begin())
685 Вызывает assert(begin <= this->end())
686 Объявляет — CordRepBtree* tree = CopyRaw();
687 Записывает в tree->length значение new_length
688 Вызывает tree->set_begin(begin)
689 Перебор — for (CordRep* edge : tree->Edges())
689   Вызывает CordRep::Ref(edge)
690 Возвращает tree
```

<a id="sym-2031941"></a>

## absl::cord_internal::CordRepBtree::CopyBeginTo

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 693 · function

```
CordRepBtree * absl::cord_internal::CordRepBtree::CopyBeginTo(size_t end,size_t new_length) const
```

AST · строки 693–702

```
695 Вызывает assert(end <= capacity())
696 Вызывает assert(end >= this->begin())
697 Объявляет — CordRepBtree* tree = CopyRaw();
698 Записывает в tree->length значение new_length
699 Вызывает tree->set_end(end)
700 Перебор — for (CordRep* edge : tree->Edges())
700   Вызывает CordRep::Ref(edge)
701 Возвращает tree
```

<a id="sym-2031942"></a>

## absl::cord_internal::CordRepBtree::AlignBegin

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 704 · function

```
void absl::cord_internal::CordRepBtree::AlignBegin()
```

AST · строки 704–728

```
710 Объявляет — const size_t delta = begin();
711 Если (ABSL_PREDICT_FALSE(delta != 0))
712   Объявляет — const size_t new_end = end() - delta;
713   Вызывает set_begin(0)
714   Вызывает set_end(new_end)
720   Вызывает ABSL_ASSUME(new_end <= kMaxCapacity)
721   Ветка препроцессора — #ifdef __clang__
722     Операция — #pragma unroll 1
724   Цикл — for (size_t i = 0; i < new_end; ++i)
725     Записывает в edges_[i] значение edges_[i + delta]
```

<a id="sym-2031943"></a>

## absl::cord_internal::CordRepBtree::AlignEnd

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 730 · function

```
void absl::cord_internal::CordRepBtree::AlignEnd()
```

AST · строки 730–746

```
732 Объявляет — const size_t delta = capacity() - end();
733 Если (delta != 0)
734   Объявляет — const size_t new_begin = begin() + delta;
735   Объявляет — const size_t new_end = end() + delta;
736   Вызывает set_begin(new_begin)
737   Вызывает set_end(new_end)
738   Вызывает ABSL_ASSUME(new_end <= kMaxCapacity)
739   Ветка препроцессора — #ifdef __clang__
740     Операция — #pragma unroll 1
742   Цикл — for (size_t i = new_end - 1; i >= new_begin; --i)
743     Записывает в edges_[i] значение edges_[i - delta]
```

<a id="sym-2031944"></a>

## absl::cord_internal::CordRepBtree::Add

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 749 · function

```
void absl::cord_internal::CordRepBtree::Add(CordRep * rep)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ABSL_STRINGS_INTERNAL_CORD_REP_BTREE_H_
```

Границы Ctags · строки 749–752

```
750 Вызывает AlignBegin()
751 Записывает в edges_[fetch_add_end(1)] значение rep
```

<a id="sym-2031945"></a>

## absl::cord_internal::CordRepBtree::Add

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 755 · function

```
void absl::cord_internal::CordRepBtree::Add(absl::Span<CordRep * const> edges)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ABSL_STRINGS_INTERNAL_CORD_REP_BTREE_H_
```

Границы Ctags · строки 755–761

```
757 Вызывает AlignBegin()
758 Объявляет — size_t new_end = end();
759 Перебор — for (CordRep* edge : edges)
759   Записывает в edges_[new_end++] значение edge
760 Вызывает set_end(new_end)
```

<a id="sym-2031946"></a>

## absl::cord_internal::CordRepBtree::Add

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 764 · function

```
void absl::cord_internal::CordRepBtree::Add(CordRep * rep)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ABSL_STRINGS_INTERNAL_CORD_REP_BTREE_H_
```

Границы Ctags · строки 764–767

```
765 Вызывает AlignEnd()
766 Записывает в edges_[sub_fetch_begin(1)] значение rep
```

<a id="sym-2031947"></a>

## absl::cord_internal::CordRepBtree::Add

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 770 · function

```
void absl::cord_internal::CordRepBtree::Add(absl::Span<CordRep * const> edges)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef ABSL_STRINGS_INTERNAL_CORD_REP_BTREE_H_
```

Границы Ctags · строки 770–776

```
772 Вызывает AlignEnd()
773 Объявляет — size_t new_begin = begin() - edges.size();
774 Вызывает set_begin(new_begin)
775 Перебор — for (CordRep* edge : edges)
775   Записывает в edges_[new_begin++] значение edge
```

<a id="sym-2031948"></a>

## absl::cord_internal::CordRepBtree::SetEdge

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 779 · function

```
void absl::cord_internal::CordRepBtree::SetEdge(CordRep * edge)
```

AST · строки 779–783

```
780 Объявляет — const int idx = edge_type == kFront ? begin() : back();
781 Вызывает CordRep::Unref(edges_[idx])
782 Записывает в edges_[idx] значение edge
```

<a id="sym-2031949"></a>

## absl::cord_internal::CordRepBtree::ToOpResult

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 785 · function

```
CordRepBtree::OpResult absl::cord_internal::CordRepBtree::ToOpResult(bool owned)
```

AST · строки 785–787

```
786 Возвращает owned ? OpResult{this, kSelf} : OpResult{Copy(), kCopied}
```

<a id="sym-2031950"></a>

## absl::cord_internal::CordRepBtree::IndexOf

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 789 · function

```
CordRepBtree::Position absl::cord_internal::CordRepBtree::IndexOf(size_t offset) const
```

AST · строки 789–794

```
790 Вызывает assert(offset < length)
791 Объявляет — size_t index = begin();
792 Цикл с условием — while (offset >= edges_[index]->length)
792   Обновляет offset операцией -= с edges_[index++]->length
793 Возвращает {index, offset}
```

<a id="sym-2031951"></a>

## absl::cord_internal::CordRepBtree::IndexBefore

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 796 · function

```
CordRepBtree::Position absl::cord_internal::CordRepBtree::IndexBefore(size_t offset) const
```

AST · строки 796–802

```
797 Вызывает assert(offset > 0)
798 Вызывает assert(offset <= length)
799 Объявляет — size_t index = begin();
800 Цикл с условием — while (offset > edges_[index]->length)
800   Обновляет offset операцией -= с edges_[index++]->length
801 Возвращает {index, offset}
```

<a id="sym-2031952"></a>

## absl::cord_internal::CordRepBtree::IndexBefore

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 804 · function

```
CordRepBtree::Position absl::cord_internal::CordRepBtree::IndexBefore(Position front,size_t offset) const
```

AST · строки 804–810

```
806 Объявляет — size_t index = front.index;
807 Записывает в offset значение offset + front.n
808 Цикл с условием — while (offset > edges_[index]->length)
808   Обновляет offset операцией -= с edges_[index++]->length
809 Возвращает {index, offset}
```

<a id="sym-2031953"></a>

## absl::cord_internal::CordRepBtree::IndexOfLength

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 812 · function

```
CordRepBtree::Position absl::cord_internal::CordRepBtree::IndexOfLength(size_t n) const
```

AST · строки 812–818

```
813 Вызывает assert(n <= length)
814 Объявляет — size_t index = back();
815 Объявляет — size_t strip = length - n;
816 Цикл с условием — while (strip >= edges_[index]->length)
816   Обновляет strip операцией -= с edges_[index--]->length
817 Возвращает {index, edges_[index]->length - strip}
```

<a id="sym-2031954"></a>

## absl::cord_internal::CordRepBtree::IndexBeyond

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 820 · function

```
CordRepBtree::Position absl::cord_internal::CordRepBtree::IndexBeyond(const size_t offset) const
```

AST · строки 820–830

```
826 Объявляет — size_t off = 0;
827 Объявляет — size_t index = begin();
828 Цикл с условием — while (offset > off)
828   Обновляет off операцией += с edges_[index++]->length
829 Возвращает {index, off - offset}
```

<a id="sym-2031955"></a>

## absl::cord_internal::CordRepBtree::Create

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 832 · function

```
CordRepBtree * absl::cord_internal::CordRepBtree::Create(CordRep * rep)
```

AST · строки 832–835

```
833 Если (IsDataEdge(rep))
833   Возвращает New(rep)
834 Возвращает CreateSlow(rep)
```

<a id="sym-2031956"></a>

## absl::cord_internal::CordRepBtree::GetAppendBuffer

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 837 · function

```
Span<char> absl::cord_internal::CordRepBtree::GetAppendBuffer(size_t size)
```

AST · строки 837–885

```
838 Вызывает assert(refcount.IsOne())
839 Объявляет — CordRepBtree* tree = this;
840 Объявляет — const int height = this->height();
841 Объявляет — CordRepBtree* n1 = tree;
842 Объявляет — CordRepBtree* n2 = tree;
843 Объявляет — CordRepBtree* n3 = tree;
844 Выбор ветви — switch (height)
845   Ветка 3
846     Записывает в tree значение tree->Edge(kBack)->btree()
847     Если (!tree->refcount.IsOne())
847       Возвращает {}
848     Записывает в n2 значение tree
849     Операция — ABSL_FALLTHROUGH_INTENDED
850   Ветка 2
851     Записывает в tree значение tree->Edge(kBack)->btree()
852     Если (!tree->refcount.IsOne())
852       Возвращает {}
853     Записывает в n1 значение tree
854     Операция — ABSL_FALLTHROUGH_INTENDED
855   Ветка 1
856     Записывает в tree значение tree->Edge(kBack)->btree()
857     Если (!tree->refcount.IsOne())
857       Возвращает {}
858     Операция — ABSL_FALLTHROUGH_INTENDED
859   Ветка 0
860     Объявляет — CordRep* edge = tree->Edge(kBack);
861     Если (!edge->refcount.IsOne())
861       Возвращает {}
862     Если (edge->tag < FLAT)
862       Возвращает {}
863     Объявляет — size_t avail = edge->flat()->Capacity() - edge->length;
864     Если (avail == 0)
864       Возвращает {}
865     Объявляет — size_t delta = (std::min)(size, avail);
866     Объявляет — Span<char> span = {edge->flat()->Data() + edge->length, delta};
867     Обновляет edge->length операцией += с delta
868     Выбор ветви — switch (height)
869       Ветка 3
870         Обновляет n3->length операцией += с delta
871         Операция — ABSL_FALLTHROUGH_INTENDED
872       Ветка 2
873         Обновляет n2->length операцией += с delta
874         Операция — ABSL_FALLTHROUGH_INTENDED
875       Ветка 1
876         Обновляет n1->length операцией += с delta
877         Операция — ABSL_FALLTHROUGH_INTENDED
878       Ветка 0
879         Обновляет tree->length операцией += с delta
880         Возвращает span
882     Выходит из ближайшего цикла или switch — break;
884 Возвращает GetAppendBufferSlow(size)
```

<a id="sym-2031957"></a>

## absl::cord_internal::CordRepBtree::AddCordRep

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 887 · prototype

```
CordRepBtree * absl::cord_internal::CordRepBtree::AddCordRep(CordRepBtree * tree,CordRep * rep)
```

Реализация для этой записи пока не установлена.

<a id="sym-2031958"></a>

## absl::cord_internal::CordRepBtree::AddCordRep

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 890 · prototype

```
CordRepBtree * absl::cord_internal::CordRepBtree::AddCordRep(CordRepBtree * tree,CordRep * rep)
```

Реализация для этой записи пока не установлена.

<a id="sym-2031959"></a>

## absl::cord_internal::CordRepBtree::Append

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 893 · function

```
CordRepBtree * absl::cord_internal::CordRepBtree::Append(CordRepBtree * tree,CordRep * rep)
```

AST · строки 893–898

```
894 Если (ABSL_PREDICT_TRUE(IsDataEdge(rep)))
895   Возвращает CordRepBtree::AddCordRep<kBack>(tree, rep)
897 Возвращает AppendSlow(tree, rep)
```

<a id="sym-2031960"></a>

## absl::cord_internal::CordRepBtree::Prepend

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 900 · function

```
CordRepBtree * absl::cord_internal::CordRepBtree::Prepend(CordRepBtree * tree,CordRep * rep)
```

AST · строки 900–905

```
901 Если (ABSL_PREDICT_TRUE(IsDataEdge(rep)))
902   Возвращает CordRepBtree::AddCordRep<kFront>(tree, rep)
904 Возвращает PrependSlow(tree, rep)
```

<a id="sym-2031961"></a>

## absl::cord_internal::CordRepBtree::AssertValid

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 909 · function

```
CordRepBtree * absl::cord_internal::CordRepBtree::AssertValid(CordRepBtree * tree,bool)
```

AST · строки 909–912

```
911 Возвращает tree
```

<a id="sym-2031962"></a>

## absl::cord_internal::CordRepBtree::AssertValid

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree.h, строка 914 · function

```
const CordRepBtree * absl::cord_internal::CordRepBtree::AssertValid(const CordRepBtree * tree,bool)
```

AST · строки 914–917

```
916 Возвращает tree
```

<a id="sym-2031963"></a>

## absl::cord_internal::CordRepBtreeNavigator::operator bool

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree_navigator.h, строка 67 · prototype

```
absl::cord_internal::CordRepBtreeNavigator::operator bool() const
```

[Разбор связанной реализации](symbols-2032.md#sym-2031978)

Комментарий исходника

```
Returns true if this instance is not empty.
```

<a id="sym-2031964"></a>

## absl::cord_internal::CordRepBtreeNavigator::btree

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree_navigator.h, строка 70 · prototype

```
CordRepBtree * absl::cord_internal::CordRepBtreeNavigator::btree() const
```

[Разбор связанной реализации](symbols-2032.md#sym-2031979)

Комментарий исходника

```
Returns the tree for this instance or nullptr if empty.
```

<a id="sym-2031965"></a>

## absl::cord_internal::CordRepBtreeNavigator::Current

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree_navigator.h, строка 74 · prototype

```
CordRep * absl::cord_internal::CordRepBtreeNavigator::Current() const
```

[Разбор связанной реализации](symbols-2032.md#sym-2031980)

Комментарий исходника

```
Returns the data edge of the current position.
Requires this instance to not be empty.
```

<a id="sym-2031966"></a>

## absl::cord_internal::CordRepBtreeNavigator::InitFirst

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree_navigator.h, строка 77 · prototype

```
CordRep * absl::cord_internal::CordRepBtreeNavigator::InitFirst(CordRepBtree * tree)
```

[Разбор связанной реализации](symbols-2032.md#sym-2031982)

Комментарий исходника

```
Resets this navigator to `tree`, returning the first data edge in the tree.
```

<a id="sym-2031967"></a>

## absl::cord_internal::CordRepBtreeNavigator::InitLast

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree_navigator.h, строка 80 · prototype

```
CordRep * absl::cord_internal::CordRepBtreeNavigator::InitLast(CordRepBtree * tree)
```

[Разбор связанной реализации](symbols-2032.md#sym-2031983)

Комментарий исходника

```
Resets this navigator to `tree`, returning the last data edge in the tree.
```

<a id="sym-2031968"></a>

## absl::cord_internal::CordRepBtreeNavigator::InitOffset

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree_navigator.h, строка 87 · prototype

```
Position absl::cord_internal::CordRepBtreeNavigator::InitOffset(CordRepBtree * tree,size_t offset)
```

[Разбор связанной реализации](symbols-2032.md#sym-2031986)

Комментарий исходника

```
Resets this navigator to `tree` returning the data edge at position
`offset` and the relative offset of `offset` into that data edge.
Returns `Position.edge = nullptr` if the provided offset is greater
than or equal to the length of the tree, in which case the state of
the navigator instance remains unchanged.
```

<a id="sym-2031969"></a>

## absl::cord_internal::CordRepBtreeNavigator::Next

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree_navigator.h, строка 92 · prototype

```
CordRep * absl::cord_internal::CordRepBtreeNavigator::Next()
```

[Разбор связанной реализации](symbols-2032.md#sym-2031987)

Комментарий исходника

```
Navigates to the next data edge.
Returns the next data edge or nullptr if there is no next data edge, in
which case the current position remains unchanged.
```

<a id="sym-2031970"></a>

## absl::cord_internal::CordRepBtreeNavigator::Previous

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree_navigator.h, строка 97 · prototype

```
CordRep * absl::cord_internal::CordRepBtreeNavigator::Previous()
```

[Разбор связанной реализации](symbols-2032.md#sym-2031988)

Комментарий исходника

```
Navigates to the previous data edge.
Returns the previous data edge or nullptr if there is no previous data
edge, in which case the current position remains unchanged.
```

<a id="sym-2031971"></a>

## absl::cord_internal::CordRepBtreeNavigator::Seek

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree_navigator.h, строка 103 · prototype

```
Position absl::cord_internal::CordRepBtreeNavigator::Seek(size_t offset)
```

[Разбор связанной реализации](symbols-2032.md#sym-2031985)

Комментарий исходника

```
Navigates to the data edge at position `offset`. Returns the navigated to
data edge in `Position.edge` and the relative offset of `offset` into that
data edge in `Position.offset`. Returns `Position.edge = nullptr` if the
provide offset is greater than or equal to the tree's length.
```

<a id="sym-2031972"></a>

## absl::cord_internal::CordRepBtreeNavigator::Read

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree_navigator.h, строка 113 · prototype

```
ReadResult absl::cord_internal::CordRepBtreeNavigator::Read(size_t edge_offset,size_t n)
```

Комментарий исходника

```
Reads `n` bytes of data starting at offset `edge_offset` of the current
data edge, and returns the result in `ReadResult.tree`. `ReadResult.n`
contains the 'bytes used` from the last / current data edge in the tree.
This allows users that mix regular navigation (using string views) and
'read into cord' navigation to keep track of the current state, and which
bytes have been consumed from a navigator.
This function returns `ReadResult.tree = nullptr` if the requested length
exceeds the length of the tree starting at the current data edge.
```

<a id="sym-2031973"></a>

## absl::cord_internal::CordRepBtreeNavigator::Skip

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree_navigator.h, строка 119 · prototype

```
Position absl::cord_internal::CordRepBtreeNavigator::Skip(size_t n)
```

Комментарий исходника

```
Skips `n` bytes forward from the current data edge, returning the navigated
to data edge in `Position.edge` and `Position.offset` containing the offset
inside that data edge. Note that the state of the navigator is left
unchanged if `n` is smaller than the length of the current data edge.
```

<a id="sym-2031974"></a>

## absl::cord_internal::CordRepBtreeNavigator::Reset

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree_navigator.h, строка 122 · prototype

```
void absl::cord_internal::CordRepBtreeNavigator::Reset()
```

[Разбор связанной реализации](symbols-2032.md#sym-2031981)

Комментарий исходника

```
Resets this instance to the default / empty state.
```

<a id="sym-2031975"></a>

## absl::cord_internal::CordRepBtreeNavigator::NextUp

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree_navigator.h, строка 128 · prototype

```
CordRep * absl::cord_internal::CordRepBtreeNavigator::NextUp()
```

[Разбор связанной реализации](symbols-2032.md#sym-2031989)

Комментарий исходника

```
Slow path for Next() if Next() reached the end of a leaf node. Backtracks
up the stack until it finds a node that has a 'next' position available,
and then does a 'front dive' towards the next leaf node.
```

<a id="sym-2031976"></a>

## absl::cord_internal::CordRepBtreeNavigator::PreviousUp

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree_navigator.h, строка 134 · prototype

```
CordRep * absl::cord_internal::CordRepBtreeNavigator::PreviousUp()
```

[Разбор связанной реализации](symbols-2032.md#sym-2031990)

Комментарий исходника

```
Slow path for Previous() if Previous() reached the beginning of a leaf
node. Backtracks up the stack until it finds a node that has a 'previous'
position available, and then does a 'back dive' towards the previous leaf
node.
```

<a id="sym-2031977"></a>

## absl::cord_internal::CordRepBtreeNavigator::Init

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree_navigator.h, строка 138 · prototype

```
CordRep * absl::cord_internal::CordRepBtreeNavigator::Init(CordRepBtree * tree)
```

[Разбор связанной реализации](symbols-2032.md#sym-2031984)

Комментарий исходника

```
Generic implementation of InitFirst() and InitLast().
```

<a id="sym-2031978"></a>

## absl::cord_internal::CordRepBtreeNavigator::operator bool

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree_navigator.h, строка 151 · function

```
absl::cord_internal::CordRepBtreeNavigator::operator bool() const
```

Результат определяет оператор >= для левого операнда height_ и правого операнда 0.

Границы Ctags · строки 151–151

```
151 Возвращает height_ >= 0
```

<a id="sym-2031979"></a>

## absl::cord_internal::CordRepBtreeNavigator::btree

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree_navigator.h, строка 153 · function

```
CordRepBtree * absl::cord_internal::CordRepBtreeNavigator::btree() const
```

AST · строки 153–155

```
154 Возвращает height_ >= 0 ? node_[height_] : nullptr
```

<a id="sym-2031980"></a>

## absl::cord_internal::CordRepBtreeNavigator::Current

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree_navigator.h, строка 157 · function

```
CordRep * absl::cord_internal::CordRepBtreeNavigator::Current() const
```

AST · строки 157–160

```
158 Вызывает assert(height_ >= 0)
159 Возвращает node_[0]->Edge(index_[0])
```

<a id="sym-2031981"></a>

## absl::cord_internal::CordRepBtreeNavigator::Reset

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree_navigator.h, строка 162 · function

```
void absl::cord_internal::CordRepBtreeNavigator::Reset()
```

Выполняет присваивание height_ из -1. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 162–162

```
162 Записывает в height_ значение -1
```

<a id="sym-2031982"></a>

## absl::cord_internal::CordRepBtreeNavigator::InitFirst

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree_navigator.h, строка 164 · function

```
CordRep * absl::cord_internal::CordRepBtreeNavigator::InitFirst(CordRepBtree * tree)
```

AST · строки 164–166

```
165 Возвращает Init<CordRepBtree::kFront>(tree)
```

<a id="sym-2031983"></a>

## absl::cord_internal::CordRepBtreeNavigator::InitLast

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree_navigator.h, строка 168 · function

```
CordRep * absl::cord_internal::CordRepBtreeNavigator::InitLast(CordRepBtree * tree)
```

AST · строки 168–170

```
169 Возвращает Init<CordRepBtree::kBack>(tree)
```

<a id="sym-2031984"></a>

## absl::cord_internal::CordRepBtreeNavigator::Init

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree_navigator.h, строка 173 · function

```
CordRep * absl::cord_internal::CordRepBtreeNavigator::Init(CordRepBtree * tree)
```

AST · строки 173–188

```
174 Вызывает assert(tree != nullptr)
175 Вызывает assert(tree->size() > 0)
176 Вызывает assert(tree->height() <= CordRepBtree::kMaxHeight)
177 Объявляет — int height = height_ = tree->height();
178 Объявляет — size_t index = tree->index(edge_type);
179 Записывает в node_[height] значение tree
180 Записывает в index_[height] значение static_cast<uint8_t>(index)
181 Цикл с условием — while (--height >= 0)
182   Записывает в tree значение tree->Edge(index)->btree()
183   Записывает в node_[height] значение tree
184   Записывает в index значение tree->index(edge_type)
185   Записывает в index_[height] значение static_cast<uint8_t>(index)
187 Возвращает node_[0]->Edge(index)
```

<a id="sym-2031985"></a>

## absl::cord_internal::CordRepBtreeNavigator::Seek

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree_navigator.h, строка 190 · function

```
CordRepBtreeNavigator::Position absl::cord_internal::CordRepBtreeNavigator::Seek(size_t offset)
```

AST · строки 190–205

```
192 Вызывает assert(btree() != nullptr)
193 Объявляет — int height = height_;
194 Объявляет — CordRepBtree* edge = node_[height];
195 Если (ABSL_PREDICT_FALSE(offset >= edge->length))
195   Возвращает {nullptr, 0}
196 Объявляет — CordRepBtree::Position index = edge->IndexOf(offset);
197 Записывает в index_[height] значение static_cast<uint8_t>(index.index)
198 Цикл с условием — while (--height >= 0)
199   Записывает в edge значение edge->Edge(index.index)->btree()
200   Записывает в node_[height] значение edge
201   Записывает в index значение edge->IndexOf(index.n)
202   Записывает в index_[height] значение static_cast<uint8_t>(index.index)
204 Возвращает {edge->Edge(index.index), index.n}
```

<a id="sym-2031986"></a>

## absl::cord_internal::CordRepBtreeNavigator::InitOffset

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree_navigator.h, строка 207 · function

```
CordRepBtreeNavigator::Position absl::cord_internal::CordRepBtreeNavigator::InitOffset(CordRepBtree * tree,size_t offset)
```

AST · строки 207–215

```
209 Вызывает assert(tree != nullptr)
210 Вызывает assert(tree->height() <= CordRepBtree::kMaxHeight)
211 Если (ABSL_PREDICT_FALSE(offset >= tree->length))
211   Возвращает {nullptr, 0}
212 Записывает в height_ значение tree->height()
213 Записывает в node_[height_] значение tree
214 Возвращает Seek(offset)
```

<a id="sym-2031987"></a>

## absl::cord_internal::CordRepBtreeNavigator::Next

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree_navigator.h, строка 217 · function

```
CordRep * absl::cord_internal::CordRepBtreeNavigator::Next()
```

AST · строки 217–220

```
218 Объявляет — CordRepBtree* edge = node_[0];
219 Возвращает index_[0] == edge->back() ? NextUp() : edge->Edge(++index_[0])
```

<a id="sym-2031988"></a>

## absl::cord_internal::CordRepBtreeNavigator::Previous

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree_navigator.h, строка 222 · function

```
CordRep * absl::cord_internal::CordRepBtreeNavigator::Previous()
```

AST · строки 222–225

```
223 Объявляет — CordRepBtree* edge = node_[0];
224 Возвращает index_[0] == edge->begin() ? PreviousUp() : edge->Edge(--index_[0])
```

<a id="sym-2031989"></a>

## absl::cord_internal::CordRepBtreeNavigator::NextUp

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree_navigator.h, строка 227 · function

```
CordRep * absl::cord_internal::CordRepBtreeNavigator::NextUp()
```

AST · строки 227–243

```
228 Вызывает assert(index_[0] == node_[0]->back())
229 Объявляет — CordRepBtree* edge;
230 Объявляет — size_t index;
231 Объявляет — int height = 0;
232 Тело цикла — do
233   Если (++height > height_)
233     Возвращает nullptr
234   Записывает в edge значение node_[height]
235   Записывает в index значение index_[height] + 1
232 Условие продолжения — (index == edge->end())
237 Записывает в index_[height] значение static_cast<uint8_t>(index)
238 Тело цикла — do
239   Записывает в node_[--height] значение edge = edge->Edge(index)->btree()
240   Записывает в index_[height] значение static_cast<uint8_t>(index = edge->begin())
238 Условие продолжения — (height > 0)
242 Возвращает edge->Edge(index)
```

<a id="sym-2031990"></a>

## absl::cord_internal::CordRepBtreeNavigator::PreviousUp

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree_navigator.h, строка 245 · function

```
CordRep * absl::cord_internal::CordRepBtreeNavigator::PreviousUp()
```

AST · строки 245–261

```
246 Вызывает assert(index_[0] == node_[0]->begin())
247 Объявляет — CordRepBtree* edge;
248 Объявляет — size_t index;
249 Объявляет — int height = 0;
250 Тело цикла — do
251   Если (++height > height_)
251     Возвращает nullptr
252   Записывает в edge значение node_[height]
253   Записывает в index значение index_[height]
250 Условие продолжения — (index == edge->begin())
255 Записывает в index_[height] значение static_cast<uint8_t>(--index)
256 Тело цикла — do
257   Записывает в node_[--height] значение edge = edge->Edge(index)->btree()
258   Записывает в index_[height] значение static_cast<uint8_t>(index = edge->back())
256 Условие продолжения — (height > 0)
260 Возвращает edge->Edge(index)
```

<a id="sym-2031991"></a>

## absl::cord_internal::CordRepBtreeReader::operator bool

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree_reader.h, строка 85 · function

```
absl::cord_internal::CordRepBtreeReader::operator bool() const
```

Границы Ctags · строки 85–85

```
85 Возвращает navigator_.btree() != nullptr
```

<a id="sym-2031992"></a>

## absl::cord_internal::CordRepBtreeReader::btree

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree_reader.h, строка 88 · function

```
CordRepBtree * absl::cord_internal::CordRepBtreeReader::btree() const
```

Возвращает результат navigator_.btree без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–88

```
88 Возвращает navigator_.btree()
```

<a id="sym-2031993"></a>

## absl::cord_internal::CordRepBtreeReader::node

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree_reader.h, строка 92 · function

```
CordRep * absl::cord_internal::CordRepBtreeReader::node() const
```

Возвращает результат navigator_.Current без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–92

```
92 Возвращает navigator_.Current()
```

<a id="sym-2031994"></a>

## absl::cord_internal::CordRepBtreeReader::length

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree_reader.h, строка 96 · prototype

```
size_t absl::cord_internal::CordRepBtreeReader::length() const
```

[Разбор связанной реализации](symbols-2033.md#sym-2032002)

Комментарий исходника

```
Returns the length of the referenced tree.
Requires that the current instance is not empty.
```

<a id="sym-2031995"></a>

## absl::cord_internal::CordRepBtreeReader::remaining

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree_reader.h, строка 105 · function

```
size_t absl::cord_internal::CordRepBtreeReader::remaining() const
```

AST · строки 105–105

```
105 Возвращает remaining_
```

<a id="sym-2031996"></a>

## absl::cord_internal::CordRepBtreeReader::Reset

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree_reader.h, строка 108 · function

```
void absl::cord_internal::CordRepBtreeReader::Reset()
```

Передаёт управление navigator_.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 108–108

```
108 Вызывает navigator_.Reset()
```

<a id="sym-2031997"></a>

## absl::cord_internal::CordRepBtreeReader::Init

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree_reader.h, строка 112 · prototype

```
absl::string_view absl::cord_internal::CordRepBtreeReader::Init(CordRepBtree * tree)
```

[Разбор связанной реализации](symbols-2033.md#sym-2032003)

Комментарий исходника

```
Initializes this instance with `tree`. `tree` must not be null.
Returns a reference to the first data edge of the provided tree.
```

<a id="sym-2031998"></a>

## absl::cord_internal::CordRepBtreeReader::Next

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree_reader.h, строка 118 · prototype

```
absl::string_view absl::cord_internal::CordRepBtreeReader::Next()
```

[Разбор связанной реализации](symbols-2033.md#sym-2032004)

Комментарий исходника

```
Navigates to and returns the next data edge of the referenced tree.
Returns an empty string_view if an attempt is made to read beyond the end
of the tree, i.e.: if `remaining()` is zero indicating an EOF condition.
Requires that the current instance is not empty.
```

<a id="sym-2031999"></a>

## absl::cord_internal::CordRepBtreeReader::Skip

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree_reader.h, строка 122 · prototype

```
absl::string_view absl::cord_internal::CordRepBtreeReader::Skip(size_t skip)
```

[Разбор связанной реализации](symbols-2033.md#sym-2032005)

Комментарий исходника

```
Skips the provided amount of bytes and returns a reference to the data
directly following the skipped bytes.
```

<a id="sym-2032000"></a>

## absl::cord_internal::CordRepBtreeReader::Read

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree_reader.h, строка 146 · prototype

```
absl::string_view absl::cord_internal::CordRepBtreeReader::Read(size_t n,size_t chunk_size,CordRep * & tree)
```

Комментарий исходника

```
Reads `n` bytes into `tree`.
If `chunk_size` is zero, starts reading at the next data edge. If
`chunk_size` is non zero, the read starts at the last `chunk_size` bytes of
the last returned data edge. Effectively, this means that the read starts
at offset `consumed() - chunk_size`.
Requires that `chunk_size` is less than or equal to the length of the
last returned data edge. The purpose of `chunk_size` is to simplify code
partially consuming a returned chunk and wanting to include the remaining
bytes in the Read call. For example, the below code will read 1000 bytes of
data into a cord tree if the first chunk starts with "big:":

CordRepBtreeReader reader;
absl::string_view sv = reader.Init(tree);
if (absl::StartsWith(sv, "big:")) {
CordRepBtree tree;
sv = reader.Read(1000, sv.size() - 4 /* "big:" */, &tree);
}

This method will return an empty string view if all remaining data was
read. If `n` exceeded the amount of remaining data this function will
return an empty string view and `tree` will be set to nullptr.
In both cases, `consumed` will be set to `length`.
```

