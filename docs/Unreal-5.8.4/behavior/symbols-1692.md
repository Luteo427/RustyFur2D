# Записи 1691001–1692000

[По модулям](README.md) · [Предыдущий том](symbols-1691.md) · [Следующий том](symbols-1693.md)

<a id="sym-1691001"></a>

## boost::math::nonfinite_num_get::peek_char

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/nonfinite_num_facets.hpp, строка 548 · function

```
char boost::math::nonfinite_num_get::peek_char(InputIterator & it,InputIterator end,const std::ctype<CharType> & ct) const
```

AST · строки 548–556

```
554 Если (it == end)
554   Возвращает 0
555 Возвращает ct.narrow(ct.tolower(*it), 0)
```

<a id="sym-1691002"></a>

## boost::math::nonfinite_num_get::match_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/nonfinite_num_facets.hpp, строка 558 · function

```
bool boost::math::nonfinite_num_get::match_string(InputIterator & it,InputIterator end,const std::ctype<CharType> & ct,const char * s) const
```

AST · строки 558–573

```
567 Цикл с условием — while(it != end && *s && *s == ct.narrow(ct.tolower(*it), 0))
569   Операция — ++s
570   Операция — ++it
572 Возвращает !*s
```

<a id="sym-1691003"></a>

## boost::math::detail::owens_t_znorm1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/owens_t.hpp, строка 53 · function

```
RealType boost::math::detail::owens_t_znorm1(const RealType x,const Policy & pol)
```

AST · строки 53–57

```
55 Объявляет — using namespace boost::math::constants;
56 Возвращает boost::math::erf(x*one_div_root_two<RealType>(), pol)*half<RealType>()
```

<a id="sym-1691004"></a>

## boost::math::detail::owens_t_znorm2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/owens_t.hpp, строка 61 · function

```
RealType boost::math::detail::owens_t_znorm2(const RealType x,const Policy & pol)
```

AST · строки 61–65

```
63 Объявляет — using namespace boost::math::constants;
64 Возвращает boost::math::erfc(x*one_div_root_two<RealType>(), pol)*half<RealType>()
```

<a id="sym-1691005"></a>

## boost::math::detail::owens_t_compute_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/owens_t.hpp, строка 71 · function

```
unsigned short boost::math::detail::owens_t_compute_code(const RealType h,const RealType a)
```

AST · строки 71–123

```
73 Объявляет — static const RealType hrange[] = { 0.02f, 0.06f, 0.09f, 0.125f, 0.26f, 0.4f, 0.6f, 1.6f, 1.7f, 2.33f, 2.4f, 3.36f, 3.4f, 4.8f };
76 Объявляет — static const RealType arange[] = { 0.025f, 0.09f, 0.15f, 0.36f, 0.5f, 0.9f, 0.99999f };
89 Объявляет — static const unsigned short select[] = { 0, 0 , 1 , 12 ,12 , 12 , 12 , 12 , 12 , 12 , 12 , 15 , 15 , 15 , 8, 0 , 1 , 1 , 2 , 2 , 4 , 4 , 13 , 13 , 14 , 14 , 15 , 15 , 15 , 8, 1 , 1 , 2 , 2 , 2 , 4 , 4 , 14 , 14 , 14 , 14 , 15 , 15 , 15 , 9, 1 , 1 , 2 , 4 , 4 , 4 , 4 , 6 , 6 , 15 , 15 , 15 , 15 , 15 , 9, 1 , 2 , 2 , 4 , 4 , 5 , 5 , 7 , 7 , 16 ,16 , 16 , 11 , 11 , 10, 1 , 2 , 4 , 4 , 4 , 5 , 5 , 7 , 7 , 16 , 16 , 16 , 11 , 11 , 11, 1 , 2 , 3 , 3 , 5 , 5 , 7 , 7 , 16 , 16 , 16 , 16 , 16 , 11 , 11, 1 , 2 , 3 , 3 , 5 , 5 , 17 , 17 , 17 , 17 , 16 , 16 , 16 , 11 , 11 };
101 Объявляет — unsigned short ihint = 14, iaint = 7;
102 Цикл — for(unsigned short i = 0; i != 14; i++)
104   Если ( h <= hrange[i] )
106     Записывает в ihint значение i
107     Выходит из ближайшего цикла или switch — break;
111 Цикл — for(unsigned short i = 0; i != 7; i++)
113   Если ( a <= arange[i] )
115     Записывает в iaint значение i
116     Выходит из ближайшего цикла или switch — break;
121 Возвращает select[iaint*15 + ihint]
```

<a id="sym-1691006"></a>

## boost::math::detail::owens_t_get_order_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/owens_t.hpp, строка 126 · function

```
unsigned short boost::math::detail::owens_t_get_order_imp(const unsigned short icode,RealType,const std::integral_constant<int,53> &)
```

AST · строки 126–133

```
128 Объявляет — static const unsigned short ord[] = {2, 3, 4, 5, 7, 10, 12, 18, 10, 20, 30, 0, 4, 7, 8, 20, 0, 0};
130 Вызывает BOOST_MATH_ASSERT(icode<18)
132 Возвращает ord[icode]
```

<a id="sym-1691007"></a>

## boost::math::detail::owens_t_get_order_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/owens_t.hpp, строка 136 · function

```
unsigned short boost::math::detail::owens_t_get_order_imp(const unsigned short icode,RealType,const std::integral_constant<int,64> &)
```

AST · строки 136–144

```
139 Объявляет — static const unsigned short ord[] = {3, 4, 5, 6, 8, 11, 13, 19, 10, 20, 30, 0, 7, 10, 11, 23, 0, 0};
141 Вызывает BOOST_MATH_ASSERT(icode<18)
143 Возвращает ord[icode]
```

<a id="sym-1691008"></a>

## boost::math::detail::owens_t_get_order

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/owens_t.hpp, строка 147 · function

```
unsigned short boost::math::detail::owens_t_get_order(const unsigned short icode,RealType r,const Policy &)
```

AST · строки 147–156

```
149 Операция — typedef typename policies::precision<RealType, Policy>::type precision_type;
150 Операция — typedef std::integral_constant<int, precision_type::value <= 0 ? 64 : precision_type::value <= 53 ? 53 : 64 > tag_type;
155 Возвращает owens_t_get_order_imp(icode, r, tag_type())
```

<a id="sym-1691009"></a>

## boost::math::detail::owens_t_T1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/owens_t.hpp, строка 160 · function

```
RealType boost::math::detail::owens_t_T1(const RealType h,const RealType a,const unsigned short m,const Policy & pol)
```

AST с фрагментами · строки 160–192

```
162 Объявляет — BOOST_MATH_STD_USING using namespace boost::math::constants;
165 Объявляет — const RealType hs = -h*h*half<RealType>();
166 Объявляет — const RealType dhs = exp( hs );
167 Объявляет — const RealType as = a*a;
169 Объявляет — unsigned short j=1;
170 Объявляет — RealType jj = 1;
171 Объявляет — RealType aj = a * one_div_two_pi<RealType>();
172 Объявляет — RealType dj = boost::math::expm1( hs, pol);
173 Объявляет — RealType gj = hs*dhs;
175 Объявляет — RealType val = atan( a ) * one_div_two_pi<RealType>();
177 Цикл с условием — while( true )
179   Обновляет val операцией += с dj*aj/jj
181   Если ( m <= j )
182     Выходит из ближайшего цикла или switch — break;
184   Операция — j++
185   Обновляет jj операцией += с static_cast<RealType>(2)
186   Обновляет aj операцией *= с as
187   Записывает в dj значение gj - dj
188   Обновляет gj операцией *= с hs / static_cast<RealType>(j)
191 Возвращает val
```

<a id="sym-1691010"></a>

## boost::math::detail::owens_t_T2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/owens_t.hpp, строка 196 · function

```
RealType boost::math::detail::owens_t_T2(const RealType h,const RealType a,const unsigned short m,const RealType ah,const Policy & pol,const std::false_type &)
```

AST с фрагментами · строки 196–225

```
198 Объявляет — BOOST_MATH_STD_USING using namespace boost::math::constants;
201 Объявляет — const unsigned short maxii = m+m+1;
202 Объявляет — const RealType hs = h*h;
203 Объявляет — const RealType as = -a*a;
204 Объявляет — const RealType y = static_cast<RealType>(1) / hs;
206 Объявляет — unsigned short ii = 1;
207 Объявляет — RealType val = 0;
208 Объявляет — RealType vi = a * exp( -ah*ah*half<RealType>() ) * one_div_root_two_pi<RealType>();
209 Объявляет — RealType z = owens_t_znorm1(ah, pol)/h;
211 Цикл с условием — while( true )
213   Обновляет val операцией += с z
214   Если ( maxii <= ii )
216     Обновляет val операцией *= с exp( -hs*half<RealType>() ) * one_div_root_two_pi<RealType>()
217     Выходит из ближайшего цикла или switch — break;
219   Записывает в z значение y * ( vi - static_cast<RealType>(ii) * z )
220   Обновляет vi операцией *= с as
221   Обновляет ii операцией += с 2
224 Возвращает val
```

<a id="sym-1691011"></a>

## boost::math::detail::owens_t_T3_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/owens_t.hpp, строка 229 · function

```
RealType boost::math::detail::owens_t_T3_imp(const RealType h,const RealType a,const RealType ah,const std::integral_constant<int,53> &,const Policy & pol)
```

AST с фрагментами · строки 229–277

```
231 Объявляет — BOOST_MATH_STD_USING using namespace boost::math::constants;
234 Объявляет — const unsigned short m = 20;
236 Объявляет — static const RealType c2[] = { static_cast<RealType>(0.99999999999999987510), static_cast<RealType>(-0.99999999999988796462), static_cast<RealType>(0.99999999998290743652), static_cast<RealType>(-0.99999999896282500134), static_cast<RealType>(0.99999996660459362918), static_cast<RealType>(-0.99999933986272476760), static_cast<RealType>(0.99999125611136965852), static_cast<RealType>(-0.99991777624463387686), static_cast<RealType>(0.99942835555870132569), static_cast<RealType>(-0.99697311720723000295), static_cast<RealType>(0.98751448037275303682), static_cast<RealType>(-0.95915857980572882813), static_cast<RealType>(0.89246305511006708555), static_cast<RealType>(-0.76893425990463999675), static_cast<RealType>(0.58893528468484693250), static_cast<RealType>(-0.38380345160440256652), static_cast<RealType>(0.20317601701045299653), static_cast<RealType>(-0.82813631607004984866E-01), static_cast<RealType>(0.24167984735759576523E-01), static_cast<RealType>(-0.44676566663971825242E-02), static_cast<RealType>(0.39141169402373836468E-03) };
251 Объявляет — const RealType as = a*a;
252 Объявляет — const RealType hs = h*h;
253 Объявляет — const RealType y = static_cast<RealType>(1)/hs;
255 Объявляет — RealType ii = 1;
256 Объявляет — unsigned short i = 0;
257 Объявляет — RealType vi = a * exp( -ah*ah*half<RealType>() ) * one_div_root_two_pi<RealType>();
258 Объявляет — RealType zi = owens_t_znorm1(ah, pol)/h;
259 Объявляет — RealType val = 0;
261 Цикл с условием — while( true )
263   Вызывает BOOST_MATH_ASSERT(i < 21)
264   Обновляет val операцией += с zi*c2[i]
265   Если ( m <= i )
267     Обновляет val операцией *= с exp( -hs*half<RealType>() ) * one_div_root_two_pi<RealType>()
268     Выходит из ближайшего цикла или switch — break;
270   Записывает в zi значение y * (ii*zi - vi)
271   Обновляет vi операцией *= с as
272   Обновляет ii операцией += с 2
273   Операция — i++
276 Возвращает val
```

<a id="sym-1691012"></a>

## boost::math::detail::owens_t_T3_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/owens_t.hpp, строка 281 · function

```
RealType boost::math::detail::owens_t_T3_imp(const RealType h,const RealType a,const RealType ah,const std::integral_constant<int,64> &,const Policy & pol)
```

AST с фрагментами · строки 281–349

```
283 Объявляет — BOOST_MATH_STD_USING using namespace boost::math::constants;
286 Объявляет — const unsigned short m = 30;
288 Объявляет — static const RealType c2[] = { BOOST_MATH_BIG_CONSTANT(RealType, 260, 0.99999999999999999999999729978162447266851932041876728736094298092917625009873), BOOST_MATH_BIG_CONSTANT(RealType, 260, -0.99999999999999999999467056379678391810626533251885323416799874878563998732905968), BOOST_MATH_BIG_CONSTANT(RealType, 260, 0.99999999999999999824849349313270659391127814689133077036298754586814091034842536), BOOST_MATH_BIG_CONSTANT(RealType, 260, -0.9999999999999997703859616213643405880166422891953033591551179153879839440241685), BOOST_MATH_BIG_CONSTANT(RealType, 260, 0.99999999999998394883415238173334565554173013941245103172035286759201504179038147), BOOST_MATH_BIG_CONSTANT(RealType, 260, -0.9999999999993063616095509371081203145247992197457263066869044528823599399470977), BOOST_MATH_BIG_CONSTANT(RealType, 260, 0.9999999999797336340409464429599229870590160411238245275855903767652432017766116267), BOOST_MATH_BIG_CONSTANT(RealType, 260, -0.999999999574958412069046680119051639753412378037565521359444170241346845522403274), BOOST_MATH_BIG_CONSTANT(RealType, 260, 0.9999999933226234193375324943920160947158239076786103108097456617750134812033362048), BOOST_MATH_BIG_CONSTANT(RealType, 260, -0.9999999188923242461073033481053037468263536806742737922476636768006622772762168467), BOOST_MATH_BIG_CONSTANT(RealType, 260, 0.9999992195143483674402853783549420883055129680082932629160081128947764415749728967), BOOST_MATH_BIG_CONSTANT(RealType, 260, -0.999993935137206712830997921913316971472227199741857386575097250553105958772041501), BOOST_MATH_BIG_CONSTANT(RealType, 260, 0.99996135597690552745362392866517133091672395614263398912807169603795088421057688716), BOOST_MATH_BIG_CONSTANT(RealType, 260, -0.99979556366513946026406788969630293820987757758641211293079784585126692672425362469), BOOST_MATH_BIG_CONSTANT(RealType, 260, 0.999092789629617100153486251423850590051366661947344315423226082520411961968929483), BOOST_MATH_BIG_CONSTANT(RealType, 260, -0.996593837411918202119308620432614600338157335862888580671450938858935084316004769854), BOOST_MATH_BIG_CONSTANT(RealType, 260, 0.98910017138386127038463510314625339359073956513420458166238478926511821146316469589567), BOOST_MATH_BIG_CONSTANT(RealType, 260, -0.970078558040693314521331982203762771512160168582494513347846407314584943870399016019), BOOST_MATH_BIG_CONSTANT(RealType, 260, 0.92911438683263187495758525500033707204091967947532160289872782771388170647150321633673), BOOST_MATH_BIG_CONSTANT(RealType, 260, -0.8542058695956156057286980736842905011429254735181323743367879525470479126968822863), BOOST_MATH_BIG_CONSTANT(RealType, 260, 0.73796526033030091233118357742803709382964420335559408722681794195743240930748630755), BOOST_MATH_BIG_CONSTANT(RealType, 260, -0.58523469882837394570128599003785154144164680587615878645171632791404210655891158), BOOST_MATH_BIG_CONSTANT(RealType, 260, 0.415997776145676306165661663581868460503874205343014196580122174949645271353372263), BOOST_MATH_BIG_CONSTANT(RealType, 260, -0.2588210875241943574388730510317252236407805082485246378222935376279663808416534365), BOOST_MATH_BIG_CONSTANT(RealType, 260, 0.1375535825163892648504646951500265585055789019410617565727090346559210218472356689), BOOST_MATH_BIG_CONSTANT(RealType, 260, -0.0607952766325955730493900985022020434830339794955745989150270485056436844239206648), BOOST_MATH_BIG_CONSTANT(RealType, 260, 0.0216337683299871528059836483840390514275488679530797294557060229266785853764115), BOOST_MATH_BIG_CONSTANT(RealType, 260, -0.00593405693455186729876995814181203900550014220428843483927218267309209471516256), BOOST_MATH_BIG_CONSTANT(RealType, 260, 0.0011743414818332946510474576182739210553333860106811865963485870668929503649964142), BOOST_MATH_BIG_CONSTANT(RealType, 260, -1.489155613350368934073453260689881330166342484405529981510694514036264969925132e-4), BOOST_MATH_BIG_CONSTANT(RealType, 260, 9.072354320794357587710929507988814669454281514268844884841547607134260303118208e-6) };
323 Объявляет — const RealType as = a*a;
324 Объявляет — const RealType hs = h*h;
325 Объявляет — const RealType y = 1 / hs;
327 Объявляет — RealType ii = 1;
328 Объявляет — unsigned short i = 0;
329 Объявляет — RealType vi = a * exp( -ah*ah*half<RealType>() ) * one_div_root_two_pi<RealType>();
330 Объявляет — RealType zi = owens_t_znorm1(ah, pol)/h;
331 Объявляет — RealType val = 0;
333 Цикл с условием — while( true )
335   Вызывает BOOST_MATH_ASSERT(i < 31)
336   Обновляет val операцией += с zi*c2[i]
337   Если ( m <= i )
339     Обновляет val операцией *= с exp( -hs*half<RealType>() ) * one_div_root_two_pi<RealType>()
340     Выходит из ближайшего цикла или switch — break;
342   Записывает в zi значение y * (ii*zi - vi)
343   Обновляет vi операцией *= с as
344   Обновляет ii операцией += с 2
345   Операция — i++
348 Возвращает val
```

<a id="sym-1691013"></a>

## boost::math::detail::owens_t_T3

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/owens_t.hpp, строка 352 · function

```
RealType boost::math::detail::owens_t_T3(const RealType h,const RealType a,const RealType ah,const Policy & pol)
```

AST · строки 352–361

```
354 Операция — typedef typename policies::precision<RealType, Policy>::type precision_type;
355 Операция — typedef std::integral_constant<int, precision_type::value <= 0 ? 64 : precision_type::value <= 53 ? 53 : 64 > tag_type;
360 Возвращает owens_t_T3_imp(h, a, ah, tag_type(), pol)
```

<a id="sym-1691014"></a>

## boost::math::detail::owens_t_T4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/owens_t.hpp, строка 365 · function

```
RealType boost::math::detail::owens_t_T4(const RealType h,const RealType a,const unsigned short m)
```

AST с фрагментами · строки 365–390

```
367 Объявляет — BOOST_MATH_STD_USING using namespace boost::math::constants;
370 Объявляет — const unsigned short maxii = m+m+1;
371 Объявляет — const RealType hs = h*h;
372 Объявляет — const RealType as = -a*a;
374 Объявляет — unsigned short ii = 1;
375 Объявляет — RealType ai = a * exp( -hs*(static_cast<RealType>(1)-as)*half<RealType>() ) * one_div_two_pi<RealType>();
376 Объявляет — RealType yi = 1;
377 Объявляет — RealType val = 0;
379 Цикл с условием — while( true )
381   Обновляет val операцией += с ai*yi
382   Если ( maxii <= ii )
383     Выходит из ближайшего цикла или switch — break;
384   Обновляет ii операцией += с 2
385   Записывает в yi значение (static_cast<RealType>(1)-hs*yi) / static_cast<RealType>(ii)
386   Обновляет ai операцией *= с as
389 Возвращает val
```

<a id="sym-1691015"></a>

## boost::math::detail::owens_t_T5_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/owens_t.hpp, строка 394 · function

```
RealType boost::math::detail::owens_t_T5_imp(const RealType h,const RealType a,const std::integral_constant<int,53> &)
```

AST с фрагментами · строки 394–436

```
396 Объявляет — BOOST_MATH_STD_USING /* NOTICE: - The pts[] array contains the squares (!) of the abscissas, i.e. the roots of the Legendre polynomial P_n(x), instead of the plain roots as required in Gauss-Legendre quadrature, because T5(h,a,m) contains only x^2 terms. - The wts[] array contains the weights for Gauss-Legendre quadrature scaled with a factor of 1/(2*pi) according to T5(h,a,m). */ const unsigned short m = 13;
407 Объявляет — static const RealType pts[] = { static_cast<RealType>(0.35082039676451715489E-02), static_cast<RealType>(0.31279042338030753740E-01), static_cast<RealType>(0.85266826283219451090E-01), static_cast<RealType>(0.16245071730812277011), static_cast<RealType>(0.25851196049125434828), static_cast<RealType>(0.36807553840697533536), static_cast<RealType>(0.48501092905604697475), static_cast<RealType>(0.60277514152618576821), static_cast<RealType>(0.71477884217753226516), static_cast<RealType>(0.81475510988760098605), static_cast<RealType>(0.89711029755948965867), static_cast<RealType>(0.95723808085944261843), static_cast<RealType>(0.99178832974629703586) };
415 Объявляет — static const RealType wts[] = { static_cast<RealType>(0.18831438115323502887E-01), static_cast<RealType>(0.18567086243977649478E-01), static_cast<RealType>(0.18042093461223385584E-01), static_cast<RealType>(0.17263829606398753364E-01), static_cast<RealType>(0.16243219975989856730E-01), static_cast<RealType>(0.14994592034116704829E-01), static_cast<RealType>(0.13535474469662088392E-01), static_cast<RealType>(0.11886351605820165233E-01), static_cast<RealType>(0.10070377242777431897E-01), static_cast<RealType>(0.81130545742299586629E-02), static_cast<RealType>(0.60419009528470238773E-02), static_cast<RealType>(0.38862217010742057883E-02), static_cast<RealType>(0.16793031084546090448E-02) };
424 Объявляет — const RealType as = a*a;
425 Объявляет — const RealType hs = -h*h*boost::math::constants::half<RealType>();
427 Объявляет — RealType val = 0;
428 Цикл — for(unsigned short i = 0; i < m; ++i)
430   Вызывает BOOST_MATH_ASSERT(i < 13)
431   Объявляет — const RealType r = static_cast<RealType>(1) + as*pts[i];
432   Обновляет val операцией += с wts[i] * exp( hs*r ) / r
435 Возвращает val*a
```

<a id="sym-1691016"></a>

## boost::math::detail::owens_t_T5_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/owens_t.hpp, строка 440 · function

```
RealType boost::math::detail::owens_t_T5_imp(const RealType h,const RealType a,const std::integral_constant<int,64> &)
```

AST с фрагментами · строки 440–508

```
442 Объявляет — BOOST_MATH_STD_USING /* NOTICE: - The pts[] array contains the squares (!) of the abscissas, i.e. the roots of the Legendre polynomial P_n(x), instead of the plain roots as required in Gauss-Legendre quadrature, because T5(h,a,m) contains only x^2 terms. - The wts[] array contains the weights for Gauss-Legendre quadrature scaled with a factor of 1/(2*pi) according to T5(h,a,m). */ const unsigned short m = 19;
453 Объявляет — static const RealType pts[] = { BOOST_MATH_BIG_CONSTANT(RealType, 64, 0.0016634282895983227941), BOOST_MATH_BIG_CONSTANT(RealType, 64, 0.014904509242697054183), BOOST_MATH_BIG_CONSTANT(RealType, 64, 0.04103478879005817919), BOOST_MATH_BIG_CONSTANT(RealType, 64, 0.079359853513391511008), BOOST_MATH_BIG_CONSTANT(RealType, 64, 0.1288612130237615133), BOOST_MATH_BIG_CONSTANT(RealType, 64, 0.18822336642448518856), BOOST_MATH_BIG_CONSTANT(RealType, 64, 0.25586876186122962384), BOOST_MATH_BIG_CONSTANT(RealType, 64, 0.32999972011807857222), BOOST_MATH_BIG_CONSTANT(RealType, 64, 0.40864620815774761438), BOOST_MATH_BIG_CONSTANT(RealType, 64, 0.48971819306044782365), BOOST_MATH_BIG_CONSTANT(RealType, 64, 0.57106118513245543894), BOOST_MATH_BIG_CONSTANT(RealType, 64, 0.6505134942981533829), BOOST_MATH_BIG_CONSTANT(RealType, 64, 0.72596367859928091618), BOOST_MATH_BIG_CONSTANT(RealType, 64, 0.79540665919549865924), BOOST_MATH_BIG_CONSTANT(RealType, 64, 0.85699701386308739244), BOOST_MATH_BIG_CONSTANT(RealType, 64, 0.90909804422384697594), BOOST_MATH_BIG_CONSTANT(RealType, 64, 0.95032536436570154409), BOOST_MATH_BIG_CONSTANT(RealType, 64, 0.97958418733152273717), BOOST_MATH_BIG_CONSTANT(RealType, 64, 0.99610366384229088321) };
474 Объявляет — static const RealType wts[] = { BOOST_MATH_BIG_CONSTANT(RealType, 64, 0.012975111395684900835), BOOST_MATH_BIG_CONSTANT(RealType, 64, 0.012888764187499150078), BOOST_MATH_BIG_CONSTANT(RealType, 64, 0.012716644398857307844), BOOST_MATH_BIG_CONSTANT(RealType, 64, 0.012459897461364705691), BOOST_MATH_BIG_CONSTANT(RealType, 64, 0.012120231988292330388), BOOST_MATH_BIG_CONSTANT(RealType, 64, 0.011699908404856841158), BOOST_MATH_BIG_CONSTANT(RealType, 64, 0.011201723906897224448), BOOST_MATH_BIG_CONSTANT(RealType, 64, 0.010628993848522759853), BOOST_MATH_BIG_CONSTANT(RealType, 64, 0.0099855296835573320047), BOOST_MATH_BIG_CONSTANT(RealType, 64, 0.0092756136096132857933), BOOST_MATH_BIG_CONSTANT(RealType, 64, 0.0085039700881139589055), BOOST_MATH_BIG_CONSTANT(RealType, 64, 0.0076757344408814561254), BOOST_MATH_BIG_CONSTANT(RealType, 64, 0.0067964187616556459109), BOOST_MATH_BIG_CONSTANT(RealType, 64, 0.005871875456524750363), BOOST_MATH_BIG_CONSTANT(RealType, 64, 0.0049082589542498110071), BOOST_MATH_BIG_CONSTANT(RealType, 64, 0.0039119870792519721409), BOOST_MATH_BIG_CONSTANT(RealType, 64, 0.0028897090921170700834), BOOST_MATH_BIG_CONSTANT(RealType, 64, 0.0018483371329504443947), BOOST_MATH_BIG_CONSTANT(RealType, 64, 0.00079623320100438873578) };
496 Объявляет — const RealType as = a*a;
497 Объявляет — const RealType hs = -h*h*boost::math::constants::half<RealType>();
499 Объявляет — RealType val = 0;
500 Цикл — for(unsigned short i = 0; i < m; ++i)
502   Вызывает BOOST_MATH_ASSERT(i < 19)
503   Объявляет — const RealType r = 1 + as*pts[i];
504   Обновляет val операцией += с wts[i] * exp( hs*r ) / r
507 Возвращает val*a
```

<a id="sym-1691017"></a>

## boost::math::detail::owens_t_T5

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/owens_t.hpp, строка 511 · function

```
RealType boost::math::detail::owens_t_T5(const RealType h,const RealType a,const Policy &)
```

AST · строки 511–520

```
513 Операция — typedef typename policies::precision<RealType, Policy>::type precision_type;
514 Операция — typedef std::integral_constant<int, precision_type::value <= 0 ? 64 : precision_type::value <= 53 ? 53 : 64 > tag_type;
519 Возвращает owens_t_T5_imp(h, a, tag_type())
```

<a id="sym-1691018"></a>

## boost::math::detail::owens_t_T6

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/owens_t.hpp, строка 525 · function

```
RealType boost::math::detail::owens_t_T6(const RealType h,const RealType a,const Policy & pol)
```

AST с фрагментами · строки 525–540

```
527 Объявляет — BOOST_MATH_STD_USING using namespace boost::math::constants;
530 Объявляет — const RealType normh = owens_t_znorm2(h, pol);
531 Объявляет — const RealType y = static_cast<RealType>(1) - a;
532 Объявляет — const RealType r = atan2(y, static_cast<RealType>(1 + a) );
534 Объявляет — RealType val = normh * ( static_cast<RealType>(1) - normh ) * half<RealType>();
536 Если ( r != 0 )
537   Обновляет val операцией -= с r * exp( -y*h*h*half<RealType>()/r ) * one_div_two_pi<RealType>()
539 Возвращает val
```

<a id="sym-1691019"></a>

## boost::math::detail::owens_t_T1_accelerated

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/owens_t.hpp, строка 543 · function

```
std::pair<T,T> boost::math::detail::owens_t_T1_accelerated(T h,T a,const Policy & pol)
```

AST с фрагментами · строки 543–621

```
553 Объявляет — BOOST_MATH_STD_USING static const char* function = "boost::math::owens_t<%1%>(%1%, %1%)";
555 Объявляет — T half_h_h = h * h / 2;
556 Объявляет — T a_pow = a;
557 Объявляет — T aa = a * a;
558 Объявляет — T exp_term = exp(-h * h / 2);
559 Объявляет — T one_minus_dj_sum = exp_term;
560 Объявляет — T sum = a_pow * exp_term;
561 Объявляет — T dj_pow = exp_term;
562 Объявляет — T term = sum;
563 Объявляет — T abs_err;
564 Объявляет — int j = 1;
577 Объявляет — int n;
578 Ветка препроцессора — #ifndef BOOST_MATH_NO_EXCEPTIONS
579   Защищённый блок — try
581     Операция — #endif
582     Записывает в n значение itrunc(T(tools::log_max_value<T>() / 6))
583     Ветка препроцессора — #ifndef BOOST_MATH_NO_EXCEPTIONS
585     Обработчик исключения — catch(...)
587       Записывает в n значение (std::numeric_limits<int>::max)()
590 Записывает в n значение (std::min)(n, 1500)
591 Объявляет — T d = pow(3 + sqrt(T(8)), T(n));
592 Записывает в d значение (d + 1 / d) / 2
593 Объявляет — T b = -1;
594 Объявляет — T c = -d;
595 Записывает в c значение b - c
596 Обновляет sum операцией *= с c
597 Записывает в b значение -n * n * b * 2
598 Записывает в abs_err значение ldexp(fabs(sum), -tools::digits<T>())
600 Цикл с условием — while(j < n)
602   Обновляет a_pow операцией *= с aa
603   Обновляет dj_pow операцией *= с half_h_h / j
604   Обновляет one_minus_dj_sum операцией += с dj_pow
605   Записывает в term значение one_minus_dj_sum * a_pow / (2 * j + 1)
606   Записывает в c значение b - c
607   Обновляет sum операцией += с c * term
608   Обновляет abs_err операцией += с ldexp((std::max)(T(fabs(sum)), T(fabs(c*term))), -tools::digits<T>())
609   Записывает в b значение (j + n) * (j - n) * b / ((j + T(0.5)) * (j + 1))
610   Операция — ++j
614   Если ((j > 10) && (fabs(sum * tools::epsilon<T>()) > fabs(c * term)))
615     Выходит из ближайшего цикла или switch — break;
617 Обновляет abs_err операцией += с fabs(c * term)
618 Если (sum < 0)
619   Вызывает policies::raise_evaluation_error(function, 0, T(0), pol)
620 Возвращает std::pair<T, T>((sum / d) / boost::math::constants::two_pi<T>(), abs_err / sum)
```

<a id="sym-1691020"></a>

## boost::math::detail::owens_t_T2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/owens_t.hpp, строка 624 · function

```
RealType boost::math::detail::owens_t_T2(const RealType h,const RealType a,const unsigned short m,const RealType ah,const Policy & pol,const std::true_type &)
```

AST с фрагментами · строки 624–660

```
626 Объявляет — BOOST_MATH_STD_USING using namespace boost::math::constants;
629 Объявляет — const unsigned short maxii = m+m+1;
630 Объявляет — const RealType hs = h*h;
631 Объявляет — const RealType as = -a*a;
632 Объявляет — const RealType y = static_cast<RealType>(1) / hs;
634 Объявляет — unsigned short ii = 1;
635 Объявляет — RealType val = 0;
636 Объявляет — RealType vi = a * exp( -ah*ah*half<RealType>() ) / root_two_pi<RealType>();
637 Объявляет — RealType z = owens_t_znorm1(ah, pol)/h;
638 Объявляет — RealType last_z = fabs(z);
639 Объявляет — RealType lim = policies::get_epsilon<RealType, Policy>();
641 Цикл с условием — while( true )
643   Обновляет val операцией += с z
648   Если ((fabs(lim * val) > fabs(z)) || ((ii > maxii) && (fabs(z) > last_z)) || (z == 0))
650     Обновляет val операцией *= с exp( -hs*half<RealType>() ) / root_two_pi<RealType>()
651     Выходит из ближайшего цикла или switch — break;
653   Записывает в last_z значение fabs(z)
654   Записывает в z значение y * ( vi - static_cast<RealType>(ii) * z )
655   Обновляет vi операцией *= с as
656   Обновляет ii операцией += с 2
659 Возвращает val
```

<a id="sym-1691021"></a>

## boost::math::detail::owens_t_T2_accelerated

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/owens_t.hpp, строка 663 · function

```
std::pair<RealType,RealType> boost::math::detail::owens_t_T2_accelerated(const RealType h,const RealType a,const RealType ah,const Policy & pol)
```

AST с фрагментами · строки 663–739

```
671 Объявляет — BOOST_MATH_STD_USING using namespace boost::math::constants;
674 Объявляет — const RealType hs = h*h;
675 Объявляет — const RealType as = -a*a;
676 Объявляет — const RealType y = static_cast<RealType>(1) / hs;
678 Объявляет — unsigned short ii = 1;
679 Объявляет — RealType val = 0;
680 Объявляет — RealType vi = a * exp( -ah*ah*half<RealType>() ) / root_two_pi<RealType>();
681 Объявляет — RealType z = boost::math::detail::owens_t_znorm1(ah, pol)/h;
682 Объявляет — RealType last_z = fabs(z);
695 Объявляет — int n;
696 Ветка препроцессора — #ifndef BOOST_MATH_NO_EXCEPTIONS
697   Защищённый блок — try
699     Операция — #endif
700     Записывает в n значение itrunc(RealType(tools::log_max_value<RealType>() / 6))
701     Ветка препроцессора — #ifndef BOOST_MATH_NO_EXCEPTIONS
703     Обработчик исключения — catch(...)
705       Записывает в n значение (std::numeric_limits<int>::max)()
708 Записывает в n значение (std::min)(n, 1500)
709 Объявляет — RealType d = pow(3 + sqrt(RealType(8)), RealType(n));
710 Записывает в d значение (d + 1 / d) / 2
711 Объявляет — RealType b = -1;
712 Объявляет — RealType c = -d;
713 Объявляет — int s = 1;
715 Цикл — for(int k = 0; k < n; ++k)
720   Если ( (fabs(z) > last_z) // Series has gone divergent, abort || (fabs(val) * tools::epsilon<RealType>() > fabs(c * s * z)) // Convergence! || (z * s < 0) // Series has stopped alternating - all bets are off - abort. )
726     Выходит из ближайшего цикла или switch — break;
728   Записывает в c значение b - c
729   Обновляет val операцией += с c * s * z
730   Записывает в b значение (k + n) * (k - n) * b / ((k + RealType(0.5)) * (k + 1))
731   Записывает в last_z значение fabs(z)
732   Записывает в s значение -s
733   Записывает в z значение y * ( vi - static_cast<RealType>(ii) * z )
734   Обновляет vi операцией *= с as
735   Обновляет ii операцией += с 2
737 Объявляет — RealType err = fabs(c * z) / val;
738 Возвращает std::pair<RealType, RealType>(val * exp( -hs*half<RealType>() ) / (d * root_two_pi<RealType>()), err)
```

<a id="sym-1691022"></a>

## boost::math::detail::T4_mp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/owens_t.hpp, строка 742 · function

```
RealType boost::math::detail::T4_mp(const RealType h,const RealType a,const Policy & pol)
```

AST с фрагментами · строки 742–770

```
744 Объявляет — BOOST_MATH_STD_USING const RealType hs = h*h;
747 Объявляет — const RealType as = -a*a;
749 Объявляет — unsigned short ii = 1;
750 Объявляет — RealType ai = constants::one_div_two_pi<RealType>() * a * exp( -0.5*hs*(1.0-as) );
751 Объявляет — RealType yi = 1.0;
752 Объявляет — RealType val = 0.0;
754 Объявляет — RealType lim = boost::math::policies::get_epsilon<RealType, Policy>();
756 Цикл с условием — while( true )
758   Объявляет — RealType term = ai*yi;
759   Обновляет val операцией += с term
760   Если ((yi != 0) && (fabs(val * lim) > fabs(term)))
761     Выходит из ближайшего цикла или switch — break;
762   Обновляет ii операцией += с 2
763   Записывает в yi значение (1.0-hs*yi) / static_cast<RealType>(ii)
764   Обновляет ai операцией *= с as
765   Если (ii > (std::min)(1500, (int)policies::get_max_series_iterations<Policy>()))
766     Вызывает policies::raise_evaluation_error("boost::math::owens_t<%1%>", 0, val, pol)
769 Возвращает val
```

<a id="sym-1691023"></a>

## boost::math::detail::owens_t_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/owens_t.hpp, строка 779 · function

```
RealType boost::math::detail::owens_t_dispatch(const RealType h,const RealType a,const RealType ah,const Policy & pol,std::integral_constant<int,64> const &)
```

AST с фрагментами · строки 779–835

```
782 Объявляет — BOOST_MATH_STD_USING // // Handle some special cases first, these are from // page 1077 of Owen's original paper: // if(h == 0)
789 Возвращает atan(a) * constants::one_div_two_pi<RealType>()
791 Если (a == 0)
793   Возвращает 0
795 Если (a == 1)
797   Возвращает owens_t_znorm2(RealType(-h), pol) * owens_t_znorm2(h, pol) / 2
799 Если (a >= tools::max_value<RealType>())
801   Возвращает owens_t_znorm2(RealType(fabs(h)), pol)
803 Объявляет — RealType val = 0;
804 Объявляет — const unsigned short icode = owens_t_compute_code(h, a);
805 Объявляет — const unsigned short m = owens_t_get_order(icode, val /* just a dummy for the type */, pol);
806 Объявляет — static const unsigned short meth[] = {1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 2, 3, 4, 4, 4, 4, 5, 6};
809 Выбор ветви — switch( meth[icode] )
811   Ветка 1
812     Записывает в val значение owens_t_T1(h,a,m,pol)
813     Выходит из ближайшего цикла или switch — break;
814   Ветка 2
815     Операция — typedef typename policies::precision<RealType, Policy>::type precision_type;
816     Операция — typedef std::integral_constant<bool, (precision_type::value == 0) || (precision_type::value > 64)> tag_type;
817     Записывает в val значение owens_t_T2(h, a, m, ah, pol, tag_type())
818     Выходит из ближайшего цикла или switch — break;
819   Ветка 3
820     Записывает в val значение owens_t_T3(h,a,ah, pol)
821     Выходит из ближайшего цикла или switch — break;
822   Ветка 4
823     Записывает в val значение owens_t_T4(h,a,m)
824     Выходит из ближайшего цикла или switch — break;
825   Ветка 5
826     Записывает в val значение owens_t_T5(h,a, pol)
827     Выходит из ближайшего цикла или switch — break;
828   Ветка 6
829     Записывает в val значение owens_t_T6(h,a, pol)
830     Выходит из ближайшего цикла или switch — break;
831   Ветка default
832     Записывает в val значение policies::raise_evaluation_error<RealType>("boost::math::owens_t", "selection routine in Owen's T function failed with h = %1%", h, pol)
834 Возвращает val
```

<a id="sym-1691024"></a>

## boost::math::detail::owens_t_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/owens_t.hpp, строка 838 · function

```
RealType boost::math::detail::owens_t_dispatch(const RealType h,const RealType a,const RealType ah,const Policy & pol,const std::integral_constant<int,65> &)
```

AST с фрагментами · строки 838–960

```
841 Объявляет — BOOST_MATH_STD_USING // // Handle some special cases first, these are from // page 1077 of Owen's original paper: // if(h == 0)
848 Возвращает atan(a) * constants::one_div_two_pi<RealType>()
850 Если (a == 0)
852   Возвращает 0
854 Если (a == 1)
856   Возвращает owens_t_znorm2(RealType(-h), pol) * owens_t_znorm2(h, pol) / 2
858 Если (a >= tools::max_value<RealType>())
860   Возвращает owens_t_znorm2(RealType(fabs(h)), pol)
863 Операция — typedef typename boost::math::policies::normalise<Policy, boost::math::policies::evaluation_error<> >::type forwarding_policy;
864 Объявляет — std::pair<RealType, RealType> p1(0, tools::max_value<RealType>()), p2(0, tools::max_value<RealType>());
865 Объявляет — RealType target_precision = policies::get_epsilon<RealType, Policy>() * 1000;
866 Объявляет — bool have_t1(false), have_t2(false);
867 Если (ah < 3)
869   Ветка препроцессора — #ifndef BOOST_MATH_NO_EXCEPTIONS
870     Защищённый блок — try
872       Операция — #endif
873       Записывает в have_t1 значение true
874       Записывает в p1 значение owens_t_T1_accelerated(h, a, forwarding_policy())
875       Если (p1.second < target_precision)
876         Возвращает p1.first
877       Ветка препроцессора — #ifndef BOOST_MATH_NO_EXCEPTIONS
879       Обработчик исключения — catch(const boost::math::evaluation_error&)
882 Если (ah > 1)
884   Ветка препроцессора — #ifndef BOOST_MATH_NO_EXCEPTIONS
885     Защищённый блок — try
887       Операция — #endif
888       Записывает в have_t2 значение true
889       Записывает в p2 значение owens_t_T2_accelerated(h, a, ah, forwarding_policy())
890       Если (p2.second < target_precision)
891         Возвращает p2.first
892       Ветка препроцессора — #ifndef BOOST_MATH_NO_EXCEPTIONS
894       Обработчик исключения — catch(const boost::math::evaluation_error&)
901 Если (!have_t1)
903   Ветка препроцессора — #ifndef BOOST_MATH_NO_EXCEPTIONS
904     Защищённый блок — try
906       Операция — #endif
907       Записывает в have_t1 значение true
908       Записывает в p1 значение owens_t_T1_accelerated(h, a, forwarding_policy())
909       Если (p1.second < target_precision)
910         Возвращает p1.first
911       Ветка препроцессора — #ifndef BOOST_MATH_NO_EXCEPTIONS
913       Обработчик исключения — catch(const boost::math::evaluation_error&)
920 Если (!have_t2)
922   Ветка препроцессора — #ifndef BOOST_MATH_NO_EXCEPTIONS
923     Защищённый блок — try
925       Операция — #endif
926       Записывает в have_t2 значение true
927       Записывает в p2 значение owens_t_T2_accelerated(h, a, ah, forwarding_policy())
928       Если (p2.second < target_precision)
929         Возвращает p2.first
930       Ветка препроцессора — #ifndef BOOST_MATH_NO_EXCEPTIONS
932       Обработчик исключения — catch(const boost::math::evaluation_error&)
939 Ветка препроцессора — #ifndef BOOST_MATH_NO_EXCEPTIONS
940   Защищённый блок — try
942     Операция — #endif
943     Возвращает T4_mp(h, a, pol)
944     Ветка препроцессора — #ifndef BOOST_MATH_NO_EXCEPTIONS
946     Обработчик исключения — catch(const boost::math::evaluation_error&)
952 Если ((std::min)(p1.second, p2.second) < RealType(1e-20))
954   Возвращает p1.second < p2.second ? p1.first : p2.first
959 Возвращает owens_t_dispatch(h, a, ah, pol, std::integral_constant<int, 64>())
```

<a id="sym-1691025"></a>

## boost::math::detail::owens_t_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/owens_t.hpp, строка 962 · function

```
RealType boost::math::detail::owens_t_dispatch(const RealType h,const RealType a,const RealType ah,const Policy & pol,const std::integral_constant<int,0> &)
```

AST · строки 962–968

```
965 Если (tools::digits<RealType>() <= 64)
966   Возвращает owens_t_dispatch(h, a, ah, pol, std::integral_constant<int, 64>())
967 Возвращает owens_t_dispatch(h, a, ah, pol, std::integral_constant<int, 65>())
```

<a id="sym-1691026"></a>

## boost::math::detail::owens_t_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/owens_t.hpp, строка 970 · function

```
RealType boost::math::detail::owens_t_dispatch(const RealType h,const RealType a,const RealType ah,const Policy & pol)
```

AST · строки 970–980

```
973 Операция — typedef typename policies::precision<RealType, Policy>::type precision_type;
974 Операция — typedef std::integral_constant<int, precision_type::value <= 0 ? 0 : precision_type::value <= 64 ? 64 : 65 > tag_type;
979 Возвращает owens_t_dispatch(h, a, ah, pol, tag_type())
```

<a id="sym-1691027"></a>

## boost::math::detail::owens_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/owens_t.hpp, строка 983 · function

```
RealType boost::math::detail::owens_t(RealType h,RealType a,const Policy & pol)
```

AST · строки 983–1027

```
985 Объявляет — BOOST_MATH_STD_USING // exploit that T(-h,a) == T(h,a) h = fabs(h);
993 Объявляет — const RealType fabs_a = fabs(a);
994 Объявляет — const RealType fabs_ah = fabs_a*h;
996 Объявляет — RealType val = static_cast<RealType>(0.0f);
998 Если (fabs_a <= 1)
1000   Записывает в val значение owens_t_dispatch(h, fabs_a, fabs_ah, pol)
1002 Иначе
1004   Если ( h <= RealType(0.67) )
1006     Объявляет — const RealType normh = owens_t_znorm1(h, pol);
1007     Объявляет — const RealType normah = owens_t_znorm1(fabs_ah, pol);
1008     Записывает в val значение static_cast<RealType>(1)/static_cast<RealType>(4) - normh*normah - owens_t_dispatch(fabs_ah, static_cast<RealType>(1 / fabs_a), h, pol)
1011   Иначе
1013     Объявляет — const RealType normh = detail::owens_t_znorm2(h, pol);
1014     Объявляет — const RealType normah = detail::owens_t_znorm2(fabs_ah, pol);
1015     Записывает в val значение constants::half<RealType>()*(normh+normah) - normh*normah - owens_t_dispatch(fabs_ah, static_cast<RealType>(1 / fabs_a), h, pol)
1021 Если (a < 0)
1023   Возвращает -val
1026 Возвращает val
```

<a id="sym-1691028"></a>

## boost::math::detail::owens_t_initializer::init::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/owens_t.hpp, строка 1034 · function

```
boost::math::detail::owens_t_initializer::init::init()
```

AST · строки 1034–1037

```
1036 Вызывает do_init(tag())
```

<a id="sym-1691029"></a>

## boost::math::detail::owens_t_initializer::init::do_init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/owens_t.hpp, строка 1039 · function

```
void boost::math::detail::owens_t_initializer::init::do_init(const std::integral_constant<int,N> &)
```

AST · строки 1039–1039

```
1039 Пустое тело функции.
```

<a id="sym-1691030"></a>

## boost::math::detail::owens_t_initializer::init::do_init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/owens_t.hpp, строка 1040 · function

```
void boost::math::detail::owens_t_initializer::init::do_init(const std::integral_constant<int,64> &)
```

AST · строки 1040–1044

```
1042 Вызывает boost::math::owens_t(static_cast<T>(7), static_cast<T>(0.96875), Policy())
1043 Вызывает boost::math::owens_t(static_cast<T>(2), static_cast<T>(0.5), Policy())
```

<a id="sym-1691031"></a>

## boost::math::detail::owens_t_initializer::init::force_instantiate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/owens_t.hpp, строка 1045 · function

```
void boost::math::detail::owens_t_initializer::init::force_instantiate() const
```

AST · строки 1045–1045

```
1045 Пустое тело функции.
```

<a id="sym-1691032"></a>

## boost::math::detail::owens_t_initializer::force_instantiate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/owens_t.hpp, строка 1048 · function

```
void boost::math::detail::owens_t_initializer::force_instantiate()
```

Передаёт управление initializer.force_instantiate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1048–1051

```
1050 Вызывает initializer.force_instantiate()
```

<a id="sym-1691033"></a>

## boost::math::owens_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/owens_t.hpp, строка 1060 · function

```
tools::promote_args<T1,T2>::type boost::math::owens_t(T1 h,T2 a,const Policy & pol)
```

AST · строки 1060–1073

```
1062 Операция — typedef typename tools::promote_args<T1, T2>::type result_type;
1063 Операция — typedef typename policies::evaluation<result_type, Policy>::type value_type;
1064 Операция — typedef typename policies::precision<value_type, Policy>::type precision_type;
1065 Операция — typedef std::integral_constant<int, precision_type::value <= 0 ? 0 : precision_type::value <= 64 ? 64 : 65 > tag_type;
1070 Вызывает detail::owens_t_initializer<result_type, Policy, tag_type>::force_instantiate()
1072 Возвращает policies::checked_narrowing_cast<result_type, Policy>(detail::owens_t(static_cast<value_type>(h), static_cast<value_type>(a), pol), "boost::math::owens_t<%1%>(%1%,%1%)")
```

<a id="sym-1691034"></a>

## boost::math::owens_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/owens_t.hpp, строка 1076 · function

```
tools::promote_args<T1,T2>::type boost::math::owens_t(T1 h,T2 a)
```

AST · строки 1076–1079

```
1078 Возвращает owens_t(h, a, policies::policy<>())
```

<a id="sym-1691035"></a>

## boost::math::polygamma

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/polygamma.hpp, строка 22 · function

```
tools::promote_args<T>::type boost::math::polygamma(const int n,T x,const Policy & pol)
```

AST с фрагментами · строки 22–72

```
27 Если (n == 0)
28   Возвращает boost::math::digamma(x, pol)
29 Если (n == 1)
30   Возвращает boost::math::trigamma(x, pol)
36 Объявляет — BOOST_FPU_EXCEPTION_GUARD // // The type of the result - the common type of T and U after // any integer types have been promoted to double: // typedef typename tools::promote_args<T>::type result_type;
46 Операция — typedef typename policies::evaluation<result_type, Policy>::type value_type;
57 Операция — typedef typename policies::normalise< Policy, policies::promote_float<false>, policies::promote_double<false>, policies::discrete_quantile<>, policies::assert_undefined<> >::type forwarding_policy;
69 Возвращает policies::checked_narrowing_cast<result_type, forwarding_policy>( detail::polygamma_imp(n, static_cast<value_type>(x), forwarding_policy()), "boost::math::polygamma<%1%>(int, %1%)")
```

<a id="sym-1691036"></a>

## boost::math::polygamma

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/polygamma.hpp, строка 75 · function

```
tools::promote_args<T>::type boost::math::polygamma(const int n,T x)
```

AST · строки 75–78

```
77 Возвращает boost::math::polygamma(n, x, policies::policy<>())
```

<a id="sym-1691037"></a>

## boost::math::detail::positive_power::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/pow.hpp, строка 40 · function

```
BOOST_MATH_GPU_ENABLED T boost::math::detail::positive_power::result(T base)
```

AST · строки 40–44

```
42 Объявляет — T power = positive_power<N/2>::result(base);
43 Возвращает power * power
```

<a id="sym-1691038"></a>

## boost::math::detail::positive_power::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/pow.hpp, строка 51 · function

```
BOOST_MATH_GPU_ENABLED T boost::math::detail::positive_power::result(T base)
```

AST · строки 51–55

```
53 Объявляет — T power = positive_power<N/2>::result(base);
54 Возвращает base * power * power
```

<a id="sym-1691039"></a>

## boost::math::detail::positive_power::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/pow.hpp, строка 62 · function

```
BOOST_MATH_GPU_ENABLED T boost::math::detail::positive_power::result(T base)
```

AST · строки 62–62

```
62 Возвращает base
```

<a id="sym-1691040"></a>

## boost::math::detail::power_if_positive::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/pow.hpp, строка 70 · function

```
BOOST_MATH_GPU_ENABLED T boost::math::detail::power_if_positive::result(T base,const Policy &)
```

AST · строки 70–71

```
71 Возвращает positive_power<N>::result(base)
```

<a id="sym-1691041"></a>

## boost::math::detail::power_if_positive::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/pow.hpp, строка 78 · function

```
BOOST_MATH_GPU_ENABLED T boost::math::detail::power_if_positive::result(T base,const Policy & policy)
```

AST · строки 78–90

```
80 Если (base == 0)
82   Возвращает policies::raise_overflow_error<T>( "boost::math::pow(%1%)", "Attempted to compute a negative power of 0", policy )
89 Возвращает T(1) / positive_power<-N>::result(base)
```

<a id="sym-1691042"></a>

## boost::math::detail::power_if_positive::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/pow.hpp, строка 97 · function

```
BOOST_MATH_GPU_ENABLED T boost::math::detail::power_if_positive::result(T base,const Policy & policy)
```

AST · строки 97–111

```
99 Если (base == 0)
101   Возвращает policies::raise_indeterminate_result_error<T>( "boost::math::pow(%1%)", "The result of pow<0>(%1%) is undetermined", base, T(1), policy )
110 Возвращает T(1)
```

<a id="sym-1691043"></a>

## boost::math::pow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/pow.hpp, строка 126 · function

```
BOOST_MATH_GPU_ENABLED typename tools::promote_args<T>::type boost::math::pow(T base,const Policy & policy)
```

Границы Ctags · строки 126–130

```
128 Операция — using result_type = typename tools::promote_args<T>::type;
129 Возвращает detail::select_power_if_positive<N>::type::result(static_cast<result_type>(base), policy)
```

<a id="sym-1691044"></a>

## boost::math::pow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/pow.hpp, строка 133 · function

```
BOOST_MATH_GPU_ENABLED typename tools::promote_args<T>::type boost::math::pow(T base)
```

Границы Ctags · строки 133–134

```
134 Возвращает pow<N>(base, policies::policy<>())
```

<a id="sym-1691045"></a>

## boost::math::detail::powm1_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/powm1.hpp, строка 27 · function

```
BOOST_MATH_GPU_ENABLED T boost::math::detail::powm1_imp(const T x,const T y,const Policy & pol)
```

AST с фрагментами · строки 27–50

```
29 Объявляет — BOOST_MATH_STD_USING constexpr auto function = "boost::math::powm1<%1%>(%1%, %1%)";
32 Если ((fabs(y * (x - 1)) < T(0.5)) || (fabs(y) < T(0.2)))
36   Объявляет — T l = y * log(x);
37   Если (l < T(0.5))
38     Возвращает boost::math::expm1(l, pol)
39   Если (l > boost::math::tools::log_max_value<T>())
40     Возвращает boost::math::policies::raise_overflow_error<T>(function, nullptr, pol)
44 Объявляет — T result = pow(x, y) - 1;
45 Если ((boost::math::isinf)(result))
46   Возвращает result < 0 ? -boost::math::policies::raise_overflow_error<T>(function, nullptr, pol) : boost::math::policies::raise_overflow_error<T>(function, nullptr, pol)
47 Если ((boost::math::isnan)(result))
48   Возвращает boost::math::policies::raise_domain_error<T>(function, "Result of pow is complex or undefined", x, pol)
49 Возвращает result
```

<a id="sym-1691046"></a>

## boost::math::detail::powm1_imp_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/powm1.hpp, строка 53 · function

```
BOOST_MATH_GPU_ENABLED T boost::math::detail::powm1_imp_dispatch(const T x,const T y,const Policy & pol)
```

AST с фрагментами · строки 53–69

```
55 Объявляет — BOOST_MATH_STD_USING if ((boost::math::signbit)(x)) // Need to error check -0 here as well
59 Объявляет — constexpr auto function = "boost::math::powm1<%1%>(%1%, %1%)";
62 Если (boost::math::trunc(y) != y)
63   Возвращает boost::math::policies::raise_domain_error<T>(function, "For non-integral exponent, expected base > 0 but got %1%", x, pol)
64 Если (boost::math::trunc(y / 2) == y / 2)
65   Возвращает powm1_imp(T(-x), T(y), pol)
68 Возвращает powm1_imp(T(x), T(y), pol)
```

<a id="sym-1691047"></a>

## boost::math::powm1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/powm1.hpp, строка 75 · function

```
BOOST_MATH_GPU_ENABLED typename tools::promote_args<T1,T2>::type boost::math::powm1(const T1 a,const T2 z)
```

AST · строки 75–79

```
77 Операция — typedef typename tools::promote_args<T1, T2>::type result_type;
78 Возвращает detail::powm1_imp_dispatch(static_cast<result_type>(a), static_cast<result_type>(z), policies::policy<>())
```

<a id="sym-1691048"></a>

## boost::math::powm1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/powm1.hpp, строка 83 · function

```
BOOST_MATH_GPU_ENABLED typename tools::promote_args<T1,T2>::type boost::math::powm1(const T1 a,const T2 z,const Policy & pol)
```

AST · строки 83–87

```
85 Операция — typedef typename tools::promote_args<T1, T2>::type result_type;
86 Возвращает detail::powm1_imp_dispatch(static_cast<result_type>(a), static_cast<result_type>(z), pol)
```

<a id="sym-1691049"></a>

## boost::math::prime

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/prime.hpp, строка 2410 · function

```
BOOST_MATH_CONSTEXPR_TABLE_FUNCTION std::uint32_t boost::math::prime(unsigned n,const Policy & pol)
```

Границы Ctags · строки 2410–2423

```
2413 Если (n <= prime_data::b1)
2414   Возвращает prime_data::a1[n]
2415 Если (n <= prime_data::b2)
2416   Возвращает prime_data::a2[n - prime_data::b1 - 1]
2417 Если (n >= prime_data::b3)
2419   Возвращает boost::math::policies::raise_domain_error<std::uint32_t>( "boost::math::prime<%1%>", "Argument n out of range: got %1%", n, pol)
2422 Возвращает static_cast<std::uint32_t>(prime_data::a3[n - prime_data::b2 - 1]) + 0xFFFFu
```

<a id="sym-1691050"></a>

## boost::math::prime

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/prime.hpp, строка 2425 · function

```
BOOST_MATH_CONSTEXPR_TABLE_FUNCTION std::uint32_t boost::math::prime(unsigned n)
```

Границы Ctags · строки 2425–2428

```
2427 Возвращает boost::math::prime(n, boost::math::policies::policy<>())
```

<a id="sym-1691051"></a>

## boost::math::relative_difference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/relative_difference.hpp, строка 17 · function

```
boost::math::tools::promote_args<T,U>::type boost::math::relative_difference(const T & arg_a,const U & arg_b)
```

AST с фрагментами · строки 17–70

```
19 Операция — typedef typename boost::math::tools::promote_args<T, U>::type result_type;
20 Объявляет — result_type a = arg_a;
21 Объявляет — result_type b = arg_b;
22 Операция — BOOST_MATH_STD_USING
23 Ветка препроцессора — #ifdef BOOST_MATH_NO_LONG_DOUBLE_MATH_FUNCTIONS
29   Объявляет — result_type min_val = (std::max)( tools::min_value<result_type>(), static_cast<result_type>((std::numeric_limits<double>::min)()));
32   Объявляет — result_type max_val = (std::min)( tools::max_value<result_type>(), static_cast<result_type>((std::numeric_limits<double>::max)()));
35   Ветка препроцессора — #else
36     Объявляет — result_type min_val = tools::min_value<result_type>();
37     Объявляет — result_type max_val = tools::max_value<result_type>();
40 Если ((boost::math::isnan)(a) || (boost::math::isnan)(b))
41   Возвращает max_val
43 Если (fabs(b) > max_val)
45   Если (fabs(a) > max_val)
46     Возвращает (a < 0) == (b < 0) ? 0 : max_val
47   Иначе
48     Возвращает max_val
50 Иначе
50   Если (fabs(a) > max_val)
51     Возвращает max_val
56 Если (((a < 0) != (b < 0)) && (a != 0) && (b != 0))
57   Возвращает max_val
58 Записывает в a значение fabs(a)
59 Записывает в b значение fabs(b)
64 Если (a < min_val)
65   Записывает в a значение min_val
66 Если (b < min_val)
67   Записывает в b значение min_val
69 Возвращает (std::max)(fabs((a - b) / a), fabs((a - b) / b))
```

<a id="sym-1691052"></a>

## boost::math::relative_difference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/relative_difference.hpp, строка 74 · function

```
boost::math::tools::promote_args<double,double>::type boost::math::relative_difference(const double & arg_a,const double & arg_b)
```

AST с фрагментами · строки 74–119

```
76 Объявляет — BOOST_MATH_STD_USING double a = arg_a;
78 Объявляет — double b = arg_b;
85 Объявляет — double min_val = (std::max)((double)tools::min_value<long double>(), tools::min_value<double>());
86 Объявляет — double max_val = (std::min)((double)tools::max_value<long double>(), tools::max_value<double>());
89 Если ((boost::math::isnan)(a) || (boost::math::isnan)(b))
90   Возвращает max_val
92 Если (fabs(b) > max_val)
94   Если (fabs(a) > max_val)
95     Возвращает 0
96   Иначе
97     Возвращает max_val
99 Иначе
99   Если (fabs(a) > max_val)
100     Возвращает max_val
105 Если (((a < 0) != (b < 0)) && (a != 0) && (b != 0))
106   Возвращает max_val
107 Записывает в a значение fabs(a)
108 Записывает в b значение fabs(b)
113 Если (a < min_val)
114   Записывает в a значение min_val
115 Если (b < min_val)
116   Записывает в b значение min_val
118 Возвращает (std::max)(fabs((a - b) / a), fabs((a - b) / b))
```

<a id="sym-1691053"></a>

## boost::math::epsilon_difference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/relative_difference.hpp, строка 123 · function

```
boost::math::tools::promote_args<T,U>::type boost::math::epsilon_difference(const T & arg_a,const U & arg_b)
```

AST · строки 123–130

```
125 Операция — typedef typename boost::math::tools::promote_args<T, U>::type result_type;
126 Объявляет — result_type r = relative_difference(arg_a, arg_b);
127 Если (tools::max_value<result_type>() * boost::math::tools::epsilon<result_type>() < r)
128   Возвращает tools::max_value<result_type>()
129 Возвращает r / boost::math::tools::epsilon<result_type>()
```

<a id="sym-1691054"></a>

## boost::math::detail::round

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/round.hpp, строка 36 · function

```
BOOST_MATH_GPU_ENABLED tools::promote_args_t<T> boost::math::detail::round(const T & v,const Policy & pol,const std::false_type &)
```

Границы Ctags с фрагментами · строки 36–69

```
38 Объявляет — BOOST_MATH_STD_USING using result_type = tools::promote_args_t<T>;
41 Если (!(boost::math::isfinite)(v))
43   Возвращает policies::raise_rounding_error("boost::math::round<%1%>(%1%)", nullptr, static_cast<result_type>(v), static_cast<result_type>(v), pol)
49 Если (T(-0.5) < v && v < T(0.5))
54   Возвращает static_cast<result_type>(0)
56 Иначе
56   Если (v > 0)
60     Объявляет — result_type c(ceil(v));
61     Возвращает T(0.5) < c - v ? c - 1 : c
63   Иначе
66     Объявляет — result_type f(floor(v));
67     Возвращает T(0.5) < v - f ? f + 1 : f
```

<a id="sym-1691055"></a>

## boost::math::detail::round

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/round.hpp, строка 71 · function

```
BOOST_MATH_GPU_ENABLED tools::promote_args_t<T> boost::math::detail::round(const T & v,const Policy &,const std::true_type &)
```

Границы Ctags · строки 71–74

```
73 Возвращает v
```

<a id="sym-1691056"></a>

## boost::math::round

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/round.hpp, строка 79 · function

```
BOOST_MATH_GPU_ENABLED tools::promote_args_t<T> boost::math::round(const T & v,const Policy & pol)
```

Границы Ctags · строки 79–82

```
81 Возвращает detail::round(v, pol, std::integral_constant<bool, detail::is_integer_for_rounding<T>::value>())
```

<a id="sym-1691057"></a>

## boost::math::round

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/round.hpp, строка 84 · function

```
BOOST_MATH_GPU_ENABLED tools::promote_args_t<T> boost::math::round(const T & v)
```

Границы Ctags · строки 84–87

```
86 Возвращает round(v, policies::policy<>())
```

<a id="sym-1691058"></a>

## boost::math::iround

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/round.hpp, строка 102 · function

```
int boost::math::iround(const T & v,const Policy & pol)
```

AST с фрагментами · строки 102–142

```
104 Объявляет — BOOST_MATH_STD_USING using result_type = tools::promote_args_t<T>;
107 Объявляет — result_type r = boost::math::round(v, pol);
109 Ветка препроцессора — #if defined(BOOST_MATH_HAS_CONSTEXPR_LDEXP) && !defined(BOOST_MATH_HAS_GPU_SUPPORT)
110   Фрагмент с неоднозначным синтаксисом — if constexpr (std::is_arithmetic_v<result_type>
111   Ветка препроцессора — #ifdef BOOST_MATH_FLOAT128_TYPE
112     Фрагмент с неоднозначным синтаксисом — && !std::is_same_v<BOOST_MATH_FLOAT128_TYPE, result_type> #endif ) {
116     Объявляет — constexpr result_type max_val = boost::math::ccmath::ldexp(static_cast<result_type>(1), std::numeric_limits<int>::digits);
118     Если (r >= max_val || r < -max_val)
120       Возвращает static_cast<int>(boost::math::policies::raise_rounding_error("boost::math::iround<%1%>(%1%)", nullptr, v, static_cast<int>(0), pol))
123     Иначе
125       Объявляет — static const result_type max_val = ldexp(static_cast<result_type>(1), std::numeric_limits<int>::digits);
127       Если (r >= max_val || r < -max_val)
129         Возвращает static_cast<int>(boost::math::policies::raise_rounding_error("boost::math::iround<%1%>(%1%)", nullptr, v, static_cast<int>(0), pol))
132     Ветка препроцессора — #else
133       Объявляет — BOOST_MATH_STATIC_LOCAL_VARIABLE const result_type max_val = ldexp(static_cast<result_type>(1), std::numeric_limits<int>::digits);
135       Если (r >= max_val || r < -max_val)
137         Возвращает static_cast<int>(boost::math::policies::raise_rounding_error("boost::math::iround<%1%>(%1%)", nullptr, v, static_cast<int>(0), pol))
141   Возвращает static_cast<int>(r)
```

<a id="sym-1691059"></a>

## boost::math::iround

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/round.hpp, строка 144 · function

```
BOOST_MATH_GPU_ENABLED int boost::math::iround(const T & v)
```

AST · строки 144–147

```
146 Возвращает iround(v, policies::policy<>())
```

<a id="sym-1691060"></a>

## boost::math::lround

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/round.hpp, строка 150 · function

```
BOOST_MATH_GPU_ENABLED long boost::math::lround(const T & v,const Policy & pol)
```

AST с фрагментами · строки 150–190

```
152 Объявляет — BOOST_MATH_STD_USING using result_type = tools::promote_args_t<T>;
155 Объявляет — result_type r = boost::math::round(v, pol);
157 Ветка препроцессора — #if defined(BOOST_MATH_HAS_CONSTEXPR_LDEXP) && !defined(BOOST_MATH_HAS_GPU_SUPPORT)
158   Фрагмент с неоднозначным синтаксисом — if constexpr (std::is_arithmetic_v<result_type>
159   Ветка препроцессора — #ifdef BOOST_MATH_FLOAT128_TYPE
160     Фрагмент с неоднозначным синтаксисом — && !std::is_same_v<BOOST_MATH_FLOAT128_TYPE, result_type> #endif ) {
164     Объявляет — constexpr result_type max_val = boost::math::ccmath::ldexp(static_cast<result_type>(1), std::numeric_limits<long>::digits);
166     Если (r >= max_val || r < -max_val)
168       Возвращает static_cast<long>(boost::math::policies::raise_rounding_error("boost::math::lround<%1%>(%1%)", nullptr, v, static_cast<long>(0), pol))
171     Иначе
173       Объявляет — static const result_type max_val = ldexp(static_cast<result_type>(1), std::numeric_limits<long>::digits);
175       Если (r >= max_val || r < -max_val)
177         Возвращает static_cast<long>(boost::math::policies::raise_rounding_error("boost::math::lround<%1%>(%1%)", nullptr, v, static_cast<long>(0), pol))
180     Ветка препроцессора — #else
181       Объявляет — BOOST_MATH_STATIC_LOCAL_VARIABLE const result_type max_val = ldexp(static_cast<result_type>(1), std::numeric_limits<long>::digits);
183       Если (r >= max_val || r < -max_val)
185         Возвращает static_cast<long>(boost::math::policies::raise_rounding_error("boost::math::lround<%1%>(%1%)", nullptr, v, static_cast<long>(0), pol))
189   Возвращает static_cast<long>(r)
```

<a id="sym-1691061"></a>

## boost::math::lround

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/round.hpp, строка 192 · function

```
BOOST_MATH_GPU_ENABLED long boost::math::lround(const T & v)
```

AST · строки 192–195

```
194 Возвращает lround(v, policies::policy<>())
```

<a id="sym-1691062"></a>

## boost::math::llround

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/round.hpp, строка 198 · function

```
BOOST_MATH_GPU_ENABLED long long boost::math::llround(const T & v,const Policy & pol)
```

AST с фрагментами · строки 198–238

```
200 Объявляет — BOOST_MATH_STD_USING using result_type = boost::math::tools::promote_args_t<T>;
203 Объявляет — result_type r = boost::math::round(v, pol);
205 Ветка препроцессора — #if defined(BOOST_MATH_HAS_CONSTEXPR_LDEXP) && !defined(BOOST_MATH_HAS_GPU_SUPPORT)
206   Фрагмент с неоднозначным синтаксисом — if constexpr (std::is_arithmetic_v<result_type>
207   Ветка препроцессора — #ifdef BOOST_MATH_FLOAT128_TYPE
208     Фрагмент с неоднозначным синтаксисом — && !std::is_same_v<BOOST_MATH_FLOAT128_TYPE, result_type> #endif ) {
212     Объявляет — constexpr result_type max_val = boost::math::ccmath::ldexp(static_cast<result_type>(1), std::numeric_limits<long long>::digits);
214     Если (r >= max_val || r < -max_val)
216       Возвращает static_cast<long long>(boost::math::policies::raise_rounding_error("boost::math::llround<%1%>(%1%)", nullptr, v, static_cast<long long>(0), pol))
219     Иначе
221       Объявляет — static const result_type max_val = ldexp(static_cast<result_type>(1), std::numeric_limits<long long>::digits);
223       Если (r >= max_val || r < -max_val)
225         Возвращает static_cast<long long>(boost::math::policies::raise_rounding_error("boost::math::llround<%1%>(%1%)", nullptr, v, static_cast<long long>(0), pol))
228     Ветка препроцессора — #else
229       Объявляет — BOOST_MATH_STATIC_LOCAL_VARIABLE const result_type max_val = ldexp(static_cast<result_type>(1), std::numeric_limits<long long>::digits);
231       Если (r >= max_val || r < -max_val)
233         Возвращает static_cast<long long>(boost::math::policies::raise_rounding_error("boost::math::llround<%1%>(%1%)", nullptr, v, static_cast<long long>(0), pol))
237   Возвращает static_cast<long long>(r)
```

<a id="sym-1691063"></a>

## boost::math::llround

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/round.hpp, строка 240 · function

```
BOOST_MATH_GPU_ENABLED long long boost::math::llround(const T & v)
```

AST · строки 240–243

```
242 Возвращает llround(v, policies::policy<>())
```

<a id="sym-1691064"></a>

## boost::math::round

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/round.hpp, строка 253 · function

```
BOOST_MATH_GPU_ENABLED T boost::math::round(T x)
```

AST · строки 253–256

```
255 Возвращает ::round(x)
```

<a id="sym-1691065"></a>

## boost::math::round

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/round.hpp, строка 259 · function

```
BOOST_MATH_GPU_ENABLED float boost::math::round(float x)
```

AST · строки 259–262

```
261 Возвращает ::roundf(x)
```

<a id="sym-1691066"></a>

## boost::math::round

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/round.hpp, строка 265 · function

```
BOOST_MATH_GPU_ENABLED T boost::math::round(T x,const Policy &)
```

AST · строки 265–268

```
267 Возвращает ::round(x)
```

<a id="sym-1691067"></a>

## boost::math::round

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/round.hpp, строка 271 · function

```
BOOST_MATH_GPU_ENABLED float boost::math::round(float x,const Policy &)
```

AST · строки 271–274

```
273 Возвращает ::roundf(x)
```

<a id="sym-1691068"></a>

## boost::math::iround

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/round.hpp, строка 277 · function

```
BOOST_MATH_GPU_ENABLED int boost::math::iround(T x)
```

AST · строки 277–280

```
279 Возвращает static_cast<int>(::lround(x))
```

<a id="sym-1691069"></a>

## boost::math::iround

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/round.hpp, строка 283 · function

```
BOOST_MATH_GPU_ENABLED int boost::math::iround(float x)
```

AST · строки 283–286

```
285 Возвращает static_cast<int>(::lroundf(x))
```

<a id="sym-1691070"></a>

## boost::math::iround

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/round.hpp, строка 289 · function

```
BOOST_MATH_GPU_ENABLED int boost::math::iround(T x,const Policy &)
```

AST · строки 289–292

```
291 Возвращает static_cast<int>(::lround(x))
```

<a id="sym-1691071"></a>

## boost::math::iround

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/round.hpp, строка 295 · function

```
BOOST_MATH_GPU_ENABLED int boost::math::iround(float x,const Policy &)
```

AST · строки 295–298

```
297 Возвращает static_cast<int>(::lroundf(x))
```

<a id="sym-1691072"></a>

## boost::math::lround

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/round.hpp, строка 301 · function

```
BOOST_MATH_GPU_ENABLED long boost::math::lround(T x)
```

AST · строки 301–304

```
303 Возвращает ::lround(x)
```

<a id="sym-1691073"></a>

## boost::math::lround

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/round.hpp, строка 307 · function

```
BOOST_MATH_GPU_ENABLED long boost::math::lround(float x)
```

AST · строки 307–310

```
309 Возвращает ::lroundf(x)
```

<a id="sym-1691074"></a>

## boost::math::lround

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/round.hpp, строка 313 · function

```
BOOST_MATH_GPU_ENABLED long boost::math::lround(T x,const Policy &)
```

AST · строки 313–316

```
315 Возвращает ::lround(x)
```

<a id="sym-1691075"></a>

## boost::math::lround

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/round.hpp, строка 319 · function

```
BOOST_MATH_GPU_ENABLED long boost::math::lround(float x,const Policy &)
```

AST · строки 319–322

```
321 Возвращает ::lroundf(x)
```

<a id="sym-1691076"></a>

## boost::math::llround

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/round.hpp, строка 325 · function

```
BOOST_MATH_GPU_ENABLED long long boost::math::llround(T x)
```

AST · строки 325–328

```
327 Возвращает ::llround(x)
```

<a id="sym-1691077"></a>

## boost::math::llround

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/round.hpp, строка 331 · function

```
BOOST_MATH_GPU_ENABLED long long boost::math::llround(float x)
```

AST · строки 331–334

```
333 Возвращает ::llroundf(x)
```

<a id="sym-1691078"></a>

## boost::math::llround

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/round.hpp, строка 337 · function

```
BOOST_MATH_GPU_ENABLED long long boost::math::llround(T x,const Policy &)
```

AST · строки 337–340

```
339 Возвращает ::llround(x)
```

<a id="sym-1691079"></a>

## boost::math::llround

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/round.hpp, строка 343 · function

```
BOOST_MATH_GPU_ENABLED long long boost::math::llround(float x,const Policy &)
```

AST · строки 343–346

```
345 Возвращает ::llroundf(x)
```

<a id="sym-1691080"></a>

## boost::math::rsqrt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/rsqrt.hpp, строка 23 · function

```
Real boost::math::rsqrt(Real const & x)
```

AST · строки 23–48

```
25 Объявляет — using std::sqrt;
26 Если (std::is_arithmetic_v<Real> && !std::is_integral_v<Real>)
28   Возвращает 1/sqrt(x)
30 Иначе
34   Если (x < std::numeric_limits<long double>::denorm_min() || x > (std::numeric_limits<long double>::max)())
35     Возвращает 1/sqrt(x)
37   Объявляет — Real x0 = 1/sqrt(static_cast<long double>(x));
39   Объявляет — Real s = sqrt(std::numeric_limits<Real>::epsilon())*x0/512;
40   Объявляет — Real x1 = x0 + x0*(1-x*x0*x0)/2;
41   Цикл с условием — while(abs(x1 - x0) > s)
42     Записывает в x0 значение x1
43     Записывает в x1 значение x0 + x0*(1-x*x0*x0)/2
46   Возвращает x1 + x1*(1-x*x1*x1)/2
46   Операция — ;
```

<a id="sym-1691081"></a>

## boost::math::detail::signbit_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/sign.hpp, строка 31 · function

```
BOOST_MATH_GPU_ENABLED int boost::math::detail::signbit_impl(T x,native_tag const &)
```

AST · строки 31–35

```
33 Объявляет — using std::signbit;
34 Возвращает (signbit)(x) ? 1 : 0
```

<a id="sym-1691082"></a>

## boost::math::detail::signbit_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/sign.hpp, строка 42 · function

```
BOOST_MATH_GPU_ENABLED int boost::math::detail::signbit_impl(T x,generic_tag<true> const &)
```

Результат определяет оператор < для левого операнда x и правого операнда 0.

AST · строки 42–45

```
44 Возвращает x < 0
```

<a id="sym-1691083"></a>

## boost::math::detail::signbit_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/sign.hpp, строка 48 · function

```
BOOST_MATH_GPU_ENABLED int boost::math::detail::signbit_impl(T x,generic_tag<false> const &)
```

Результат определяет оператор < для левого операнда x и правого операнда 0.

AST · строки 48–51

```
50 Возвращает x < 0
```

<a id="sym-1691084"></a>

## boost::math::detail::signbit_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/sign.hpp, строка 61 · function

```
int boost::math::detail::signbit_impl(long double x,generic_tag<true> const &)
```

AST · строки 61–64

```
63 Возвращает (boost::math::signbit)(static_cast<double>(x))
```

<a id="sym-1691085"></a>

## boost::math::detail::signbit_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/sign.hpp, строка 65 · function

```
int boost::math::detail::signbit_impl(long double x,generic_tag<false> const &)
```

AST · строки 65–68

```
67 Возвращает (boost::math::signbit)(static_cast<double>(x))
```

<a id="sym-1691086"></a>

## boost::math::detail::signbit_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/sign.hpp, строка 72 · function

```
BOOST_MATH_GPU_ENABLED int boost::math::detail::signbit_impl(T x,ieee_copy_all_bits_tag const &)
```

AST · строки 72–79

```
74 Операция — typedef typename fp_traits<T>::type traits;
76 Объявляет — typename traits::bits a;
77 Вызывает traits::get_bits(x,a)
78 Возвращает a & traits::sign ? 1 : 0
```

<a id="sym-1691087"></a>

## boost::math::detail::signbit_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/sign.hpp, строка 82 · function

```
BOOST_MATH_GPU_ENABLED int boost::math::detail::signbit_impl(T x,ieee_copy_leading_bits_tag const &)
```

AST · строки 82–90

```
84 Операция — typedef typename fp_traits<T>::type traits;
86 Объявляет — typename traits::bits a;
87 Вызывает traits::get_bits(x,a)
89 Возвращает a & traits::sign ? 1 : 0
```

<a id="sym-1691088"></a>

## boost::math::detail::T

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/sign.hpp, строка 98 · function

```
BOOST_MATH_GPU_ENABLED boost::math::detail::T(changesign_impl)
```

AST · строки 98–101

```
100 Возвращает -x
```

<a id="sym-1691089"></a>

## boost::math::detail::T

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/sign.hpp, строка 104 · function

```
BOOST_MATH_GPU_ENABLED boost::math::detail::T(changesign_impl)
```

AST · строки 104–107

```
106 Возвращает -x
```

<a id="sym-1691090"></a>

## boost::math::detail::changesign_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/sign.hpp, строка 131 · function

```
BOOST_MATH_GPU_ENABLED T boost::math::detail::changesign_impl(T x,ieee_copy_all_bits_tag const &)
```

AST · строки 131–140

```
133 Операция — typedef typename fp_traits<T>::sign_change_type traits;
135 Объявляет — typename traits::bits a;
136 Вызывает traits::get_bits(x,a)
137 Обновляет a операцией ^= с traits::sign
138 Вызывает traits::set_bits(x,a)
139 Возвращает x
```

<a id="sym-1691091"></a>

## boost::math::detail::T

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/sign.hpp, строка 143 · function

```
BOOST_MATH_GPU_ENABLED boost::math::detail::T(changesign_impl)
```

AST · строки 143–152

```
145 Операция — typedef typename fp_traits<T>::sign_change_type traits;
147 Объявляет — typename traits::bits a;
148 Вызывает traits::get_bits(x,a)
149 Обновляет a операцией ^= с traits::sign
150 Вызывает traits::set_bits(x,a)
151 Возвращает x
```

<a id="sym-1691092"></a>

## boost::math::BOOST_NO_MACRO_EXPAND

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/sign.hpp, строка 168 · function

```
BOOST_MATH_GPU_ENABLED int sign boost::math::BOOST_NO_MACRO_EXPAND(const T & z)
```

AST · строки 168–171

```
170 Возвращает (z == 0) ? 0 : (boost::math::signbit)(z) ? -1 : 1
```

<a id="sym-1691093"></a>

## boost::math::tools::promote_args_permissive::type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/sign.hpp, строка 174 · function

```
BOOST_MATH_GPU_ENABLED typename boost::math::tools::promote_args_permissive::type(changesign)
```

Границы Ctags · строки 174–182

```
176 Операция — typedef typename detail::fp_traits<T>::sign_change_type traits;
177 Операция — typedef typename traits::method method;
179 Операция — typedef typename tools::promote_args_permissive<T>::type result_type;
181 Возвращает detail::changesign_impl(static_cast<result_type>(x), method())
```

<a id="sym-1691094"></a>

## boost::math::BOOST_NO_MACRO_EXPAND

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/sign.hpp, строка 186 · function

```
BOOST_MATH_GPU_ENABLED typename tools::promote_args_permissive<T,U>::type copysign boost::math::BOOST_NO_MACRO_EXPAND(const T & x,const U & y)
```

AST с фрагментами · строки 186–192

```
188 Объявляет — BOOST_MATH_STD_USING typedef typename tools::promote_args_permissive<T, U>::type result_type;
190 Возвращает (boost::math::signbit)(static_cast<result_type>(x)) != (boost::math::signbit)(static_cast<result_type>(y)) ? (boost::math::changesign)(static_cast<result_type>(x)) : static_cast<result_type>(x)
```

<a id="sym-1691095"></a>

## boost::math::signbit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/sign.hpp, строка 205 · function

```
BOOST_MATH_GPU_ENABLED int boost::math::signbit(T x)
```

AST · строки 205–208

```
207 Возвращает ::signbit(x)
```

<a id="sym-1691096"></a>

## boost::math::changesign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/sign.hpp, строка 211 · function

```
BOOST_MATH_GPU_ENABLED T boost::math::changesign(T x)
```

AST · строки 211–214

```
213 Возвращает -x
```

<a id="sym-1691097"></a>

## boost::math::copysign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/sign.hpp, строка 217 · function

```
BOOST_MATH_GPU_ENABLED T boost::math::copysign(T x,T y)
```

AST · строки 217–220

```
219 Возвращает ::copysign(x, y)
```

<a id="sym-1691098"></a>

## boost::math::copysign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/sign.hpp, строка 223 · function

```
BOOST_MATH_GPU_ENABLED float boost::math::copysign(float x,float y)
```

AST · строки 223–226

```
225 Возвращает ::copysignf(x, y)
```

<a id="sym-1691099"></a>

## boost::math::sign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/sign.hpp, строка 229 · function

```
BOOST_MATH_GPU_ENABLED T boost::math::sign(T z)
```

AST · строки 229–232

```
231 Возвращает (z == 0) ? 0 : ::signbit(z) ? -1 : 1
```

<a id="sym-1691100"></a>

## boost::math::detail::sin_pi_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/sin_pi.hpp, строка 30 · function

```
BOOST_MATH_GPU_ENABLED T boost::math::detail::sin_pi_imp(T x,const Policy &)
```

AST с фрагментами · строки 30–58

```
32 Объявляет — BOOST_MATH_STD_USING // ADL of std names // sin of pi*x: if(x < T(0.5))
35 Возвращает sin(constants::pi<T>() * x)
36 Объявляет — bool invert;
37 Если (x < 1)
39   Записывает в invert значение true
40   Записывает в x значение -x
42 Иначе
43   Записывает в invert значение false
45 Объявляет — T rem = floor(x);
46 Если (abs(floor(rem/2)*2 - rem) > boost::math::numeric_limits<T>::epsilon())
48   Записывает в invert значение !invert
50 Записывает в rem значение x - rem
51 Если (rem > 0.5f)
52   Записывает в rem значение 1 - rem
53 Если (rem == 0.5f)
54   Возвращает static_cast<T>(invert ? -1 : 1)
56 Записывает в rem значение sin(constants::pi<T>() * rem)
57 Возвращает invert ? T(-rem) : rem
```

<a id="sym-1691101"></a>

## boost::math::detail::sin_pi_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/sin_pi.hpp, строка 61 · function

```
BOOST_MATH_GPU_ENABLED T boost::math::detail::sin_pi_dispatch(T x,const Policy & pol)
```

AST · строки 61–71

```
63 Если (x < T(0))
65   Возвращает -sin_pi_imp(T(-x), pol)
67 Иначе
69   Возвращает sin_pi_imp(T(x), pol)
```

<a id="sym-1691102"></a>

## boost::math::sin_pi

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/sin_pi.hpp, строка 76 · function

```
BOOST_MATH_GPU_ENABLED typename tools::promote_args<T>::type boost::math::sin_pi(T x,const Policy &)
```

Границы Ctags · строки 76–90

```
78 Операция — typedef typename tools::promote_args<T>::type result_type;
79 Операция — typedef typename policies::evaluation<result_type, Policy>::type value_type;
80 Операция — typedef typename policies::normalise< Policy, policies::promote_float<false>, policies::promote_double<false>, policies::discrete_quantile<>, policies::assert_undefined<>, // We want to ignore overflows since the result is in [-1,1] and the // check slows the code down considerably. policies::overflow_error<policies::ignore_error> >::type forwarding_policy;
89 Возвращает policies::checked_narrowing_cast<result_type, forwarding_policy>(boost::math::detail::sin_pi_dispatch<value_type>(x, forwarding_policy()), "sin_pi")
```

<a id="sym-1691103"></a>

## boost::math::sin_pi

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/sin_pi.hpp, строка 93 · function

```
tools::promote_args<T>::type boost::math::sin_pi(T x)
```

AST · строки 93–96

```
95 Возвращает boost::math::sin_pi(x, policies::policy<>())
```

<a id="sym-1691104"></a>

## boost::math::sin_pi

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/sin_pi.hpp, строка 107 · function

```
BOOST_MATH_GPU_ENABLED auto boost::math::sin_pi(T x)
```

AST · строки 107–110

```
109 Возвращает ::sinpi(x)
```

<a id="sym-1691105"></a>

## boost::math::sin_pi

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/sin_pi.hpp, строка 113 · function

```
BOOST_MATH_GPU_ENABLED auto boost::math::sin_pi(float x)
```

AST · строки 113–116

```
115 Возвращает ::sinpif(x)
```

<a id="sym-1691106"></a>

## boost::math::sin_pi

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/sin_pi.hpp, строка 119 · function

```
BOOST_MATH_GPU_ENABLED auto boost::math::sin_pi(T x,const Policy &)
```

AST · строки 119–122

```
121 Возвращает ::sinpi(x)
```

<a id="sym-1691107"></a>

## boost::math::sin_pi

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/sin_pi.hpp, строка 125 · function

```
BOOST_MATH_GPU_ENABLED auto boost::math::sin_pi(float x,const Policy &)
```

AST · строки 125–128

```
127 Возвращает ::sinpif(x)
```

<a id="sym-1691108"></a>

## boost::math::detail::sinc_pi_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/sinc.hpp, строка 39 · function

```
BOOST_MATH_GPU_ENABLED T boost::math::detail::sinc_pi_imp(const T x)
```

AST с фрагментами · строки 39–56

```
41 Объявляет — BOOST_MATH_STD_USING if ((boost::math::isinf)(x))
45 Возвращает 0
47 Объявляет — else if (abs(x) >= T(3.3) * tools::forth_root_epsilon<T>())
49 Возвращает (sin(x)/x)
51 Операция — else { // |x| < (eps*120)^(1/4) return 1 - x * x / 6; }
```

<a id="sym-1691109"></a>

## boost::math::sinc_pi

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/sinc.hpp, строка 61 · function

```
BOOST_MATH_GPU_ENABLED typename tools::promote_args<T>::type boost::math::sinc_pi(T x)
```

Границы Ctags · строки 61–65

```
63 Операция — typedef typename tools::promote_args<T>::type result_type;
64 Возвращает detail::sinc_pi_imp(static_cast<result_type>(x))
```

<a id="sym-1691110"></a>

## boost::math::sinc_pi

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/sinc.hpp, строка 68 · function

```
BOOST_MATH_GPU_ENABLED typename tools::promote_args<T>::type boost::math::sinc_pi(T x,const Policy &)
```

Границы Ctags · строки 68–72

```
70 Операция — typedef typename tools::promote_args<T>::type result_type;
71 Возвращает detail::sinc_pi_imp(static_cast<result_type>(x))
```

<a id="sym-1691111"></a>

## boost::math::sinc_pi

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/sinc.hpp, строка 75 · function

```
BOOST_MATH_GPU_ENABLED U<T> boost::math::sinc_pi(const U<T> x)
```

AST с фрагментами · строки 75–112

```
77 Объявляет — BOOST_MATH_STD_USING T const taylor_0_bound = tools::epsilon<T>();
80 Объявляет — T const taylor_2_bound = tools::root_epsilon<T>();
81 Объявляет — T const taylor_n_bound = tools::forth_root_epsilon<T>();
83 Если (abs(x) >= taylor_n_bound)
85   Возвращает (sin(x)/x)
87 Иначе
90   Ветка препроцессора — #ifdef __MWERKS__
91     Объявляет — U<T> result = static_cast<U<T> >(1);
92     Ветка препроцессора — #else
93       Объявляет — U<T> result = U<T>(1);
96   Если (abs(x) >= taylor_0_bound)
98     Объявляет — U<T> x2 = x*x;
101     Обновляет result операцией -= с x2/static_cast<T>(6)
103     Если (abs(x) >= taylor_2_bound)
106       Обновляет result операцией += с (x2*x2)/static_cast<T>(120)
110   Возвращает (result)
```

<a id="sym-1691112"></a>

## boost::math::sinc_pi

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/sinc.hpp, строка 115 · function

```
BOOST_MATH_GPU_ENABLED U<T> boost::math::sinc_pi(const U<T> x,const Policy &)
```

Возвращает результат sinc_pi с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–118

```
117 Возвращает sinc_pi(x)
```

<a id="sym-1691113"></a>

## boost::math::detail::sinhc_pi_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/sinhc.hpp, строка 38 · function

```
T boost::math::detail::sinhc_pi_imp(const T x,const Policy &)
```

AST · строки 38–77

```
40 Объявляет — using ::std::abs;
41 Объявляет — using ::std::sinh;
42 Объявляет — using ::std::sqrt;
44 Объявляет — static T const taylor_0_bound = tools::epsilon<T>();
45 Объявляет — static T const taylor_2_bound = sqrt(taylor_0_bound);
46 Объявляет — static T const taylor_n_bound = sqrt(taylor_2_bound);
48 Если ((boost::math::isinf)(x))
50   Возвращает policies::raise_overflow_error<T>("sinhc(%1%)", nullptr, Policy())
52 Если (abs(x) >= taylor_n_bound)
54   Возвращает (sinh(x)/x)
56 Иначе
59   Объявляет — T result = static_cast<T>(1);
61   Если (abs(x) >= taylor_0_bound)
63     Объявляет — T x2 = x*x;
66     Обновляет result операцией += с x2/static_cast<T>(6)
68     Если (abs(x) >= taylor_2_bound)
71       Обновляет result операцией += с (x2*x2)/static_cast<T>(120)
75   Возвращает (result)
```

<a id="sym-1691114"></a>

## boost::math::sinhc_pi

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/sinhc.hpp, строка 82 · function

```
tools::promote_args<T>::type boost::math::sinhc_pi(T x,const Policy & pol)
```

AST · строки 82–86

```
84 Операция — typedef typename tools::promote_args<T>::type result_type;
85 Возвращает policies::checked_narrowing_cast<T, Policy>(detail::sinhc_pi_imp(static_cast<result_type>(x), pol), "sinhc(%1%)")
```

<a id="sym-1691115"></a>

## boost::math::sinhc_pi

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/sinhc.hpp, строка 89 · function

```
tools::promote_args<T>::type boost::math::sinhc_pi(T x)
```

AST · строки 89–93

```
91 Операция — typedef typename tools::promote_args<T>::type result_type;
92 Возвращает sinhc_pi(static_cast<result_type>(x), policies::policy<>())
```

<a id="sym-1691116"></a>

## boost::math::sinhc_pi

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/sinhc.hpp, строка 96 · function

```
U<T> boost::math::sinhc_pi(const U<T> x)
```

AST · строки 96–137

```
98 Объявляет — using std::abs;
99 Объявляет — using std::sinh;
100 Объявляет — using std::sqrt;
102 Объявляет — using ::std::numeric_limits;
104 Объявляет — static T const taylor_0_bound = tools::epsilon<T>();
105 Объявляет — static T const taylor_2_bound = sqrt(taylor_0_bound);
106 Объявляет — static T const taylor_n_bound = sqrt(taylor_2_bound);
108 Если (abs(x) >= taylor_n_bound)
110   Возвращает (sinh(x)/x)
112 Иначе
115   Ветка препроцессора — #ifdef __MWERKS__
116     Объявляет — U<T> result = static_cast<U<T> >(1);
117     Ветка препроцессора — #else
118       Объявляет — U<T> result = U<T>(1);
121   Если (abs(x) >= taylor_0_bound)
123     Объявляет — U<T> x2 = x*x;
126     Обновляет result операцией += с x2/static_cast<T>(6)
128     Если (abs(x) >= taylor_2_bound)
131       Обновляет result операцией += с (x2*x2)/static_cast<T>(120)
135   Возвращает (result)
```

<a id="sym-1691117"></a>

## boost::math::detail::spherical_harmonic_prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/spherical_harmonic.hpp, строка 30 · function

```
T boost::math::detail::spherical_harmonic_prefix(unsigned n,unsigned m,T theta,const Policy & pol)
```

AST с фрагментами · строки 30–46

```
32 Объявляет — BOOST_MATH_STD_USING if(m > n)
35 Возвращает 0
37 Объявляет — T sin_theta = sin(theta);
38 Объявляет — T x = cos(theta);
40 Объявляет — T leg = detail::legendre_p_imp(n, m, x, static_cast<T>(pow(fabs(sin_theta), T(m))), pol);
42 Объявляет — T prefix = boost::math::tgamma_delta_ratio(static_cast<T>(n - m + 1), static_cast<T>(2 * m), pol);
43 Обновляет prefix операцией *= с (2 * n + 1) / (4 * constants::pi<T>())
44 Записывает в prefix значение sqrt(prefix)
45 Возвращает prefix * leg
```

<a id="sym-1691118"></a>

## boost::math::detail::spherical_harmonic_r

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/spherical_harmonic.hpp, строка 51 · function

```
T boost::math::detail::spherical_harmonic_r(unsigned n,int m,T theta,T phi,const Policy & pol)
```

AST с фрагментами · строки 51–75

```
53 Объявляет — BOOST_MATH_STD_USING // ADL of std functions bool sign = false;
56 Если (m < 0)
59   Записывает в sign значение m&1
60   Записывает в m значение abs(m)
62 Если (m&1)
65   Объявляет — T mod = boost::math::tools::fmod_workaround(theta, T(2 * constants::pi<T>()));
66   Если (mod < 0)
67     Обновляет mod операцией += с 2 * constants::pi<T>()
68   Если (mod > constants::pi<T>())
69     Записывает в sign значение !sign
72 Объявляет — T prefix = spherical_harmonic_prefix(n, m, theta, pol);
73 Обновляет prefix операцией *= с cos(m * phi)
74 Возвращает sign ? T(-prefix) : prefix
```

<a id="sym-1691119"></a>

## boost::math::detail::spherical_harmonic_i

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/spherical_harmonic.hpp, строка 78 · function

```
T boost::math::detail::spherical_harmonic_i(unsigned n,int m,T theta,T phi,const Policy & pol)
```

AST с фрагментами · строки 78–102

```
80 Объявляет — BOOST_MATH_STD_USING // ADL of std functions bool sign = false;
83 Если (m < 0)
86   Записывает в sign значение !(m&1)
87   Записывает в m значение abs(m)
89 Если (m&1)
92   Объявляет — T mod = boost::math::tools::fmod_workaround(theta, T(2 * constants::pi<T>()));
93   Если (mod < 0)
94     Обновляет mod операцией += с 2 * constants::pi<T>()
95   Если (mod > constants::pi<T>())
96     Записывает в sign значение !sign
99 Объявляет — T prefix = spherical_harmonic_prefix(n, m, theta, pol);
100 Обновляет prefix операцией *= с sin(m * phi)
101 Возвращает sign ? T(-prefix) : prefix
```

<a id="sym-1691120"></a>

## boost::math::detail::spherical_harmonic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/spherical_harmonic.hpp, строка 105 · function

```
std::complex<T> boost::math::detail::spherical_harmonic(unsigned n,int m,U theta,U phi,const Policy & pol)
```

AST с фрагментами · строки 105–147

```
107 Объявляет — BOOST_MATH_STD_USING // // Sort out the signs: // bool r_sign = false;
112 Объявляет — bool i_sign = false;
113 Если (m < 0)
116   Записывает в r_sign значение m&1
117   Записывает в i_sign значение !(m&1)
118   Записывает в m значение abs(m)
120 Если (m&1)
123   Объявляет — U mod = boost::math::tools::fmod_workaround(theta, U(2 * constants::pi<U>()));
124   Если (mod < 0)
125     Обновляет mod операцией += с 2 * constants::pi<U>()
126   Если (mod > constants::pi<U>())
128     Записывает в r_sign значение !r_sign
129     Записывает в i_sign значение !i_sign
135 Объявляет — U prefix = spherical_harmonic_prefix(n, m, theta, pol);
136 Объявляет — U r = prefix * cos(m * phi);
137 Объявляет — U i = prefix * sin(m * phi);
141 Если (r_sign)
142   Записывает в r значение -r
143 Если (i_sign)
144   Записывает в i значение -i
145 Объявляет — static const char* function = "boost::math::spherical_harmonic<%1%>(int, int, %1%, %1%)";
146 Возвращает std::complex<T>(policies::checked_narrowing_cast<T, Policy>(r, function), policies::checked_narrowing_cast<T, Policy>(i, function))
```

<a id="sym-1691121"></a>

## boost::math::spherical_harmonic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/spherical_harmonic.hpp, строка 153 · function

```
std::complex<typename tools::promote_args<T1,T2>::type> boost::math::spherical_harmonic(unsigned n,int m,T1 theta,T2 phi,const Policy & pol)
```

AST · строки 153–158

```
155 Операция — typedef typename tools::promote_args<T1, T2>::type result_type;
156 Операция — typedef typename policies::evaluation<result_type, Policy>::type value_type;
157 Возвращает detail::spherical_harmonic<result_type, value_type>(n, m, static_cast<value_type>(theta), static_cast<value_type>(phi), pol)
```

<a id="sym-1691122"></a>

## boost::math::spherical_harmonic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/spherical_harmonic.hpp, строка 162 · function

```
std::complex<typename tools::promote_args<T1,T2>::type> boost::math::spherical_harmonic(unsigned n,int m,T1 theta,T2 phi)
```

AST · строки 162–165

```
164 Возвращает boost::math::spherical_harmonic(n, m, theta, phi, policies::policy<>())
```

<a id="sym-1691123"></a>

## boost::math::spherical_harmonic_r

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/spherical_harmonic.hpp, строка 169 · function

```
tools::promote_args<T1,T2>::type boost::math::spherical_harmonic_r(unsigned n,int m,T1 theta,T2 phi,const Policy & pol)
```

AST · строки 169–174

```
171 Операция — typedef typename tools::promote_args<T1, T2>::type result_type;
172 Операция — typedef typename policies::evaluation<result_type, Policy>::type value_type;
173 Возвращает policies::checked_narrowing_cast<result_type, Policy>(detail::spherical_harmonic_r(n, m, static_cast<value_type>(theta), static_cast<value_type>(phi), pol), "boost::math::spherical_harmonic_r<%1%>(unsigned, int, %1%, %1%)")
```

<a id="sym-1691124"></a>

## boost::math::spherical_harmonic_r

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/spherical_harmonic.hpp, строка 178 · function

```
tools::promote_args<T1,T2>::type boost::math::spherical_harmonic_r(unsigned n,int m,T1 theta,T2 phi)
```

AST · строки 178–181

```
180 Возвращает boost::math::spherical_harmonic_r(n, m, theta, phi, policies::policy<>())
```

<a id="sym-1691125"></a>

## boost::math::spherical_harmonic_i

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/spherical_harmonic.hpp, строка 185 · function

```
tools::promote_args<T1,T2>::type boost::math::spherical_harmonic_i(unsigned n,int m,T1 theta,T2 phi,const Policy & pol)
```

AST · строки 185–190

```
187 Операция — typedef typename tools::promote_args<T1, T2>::type result_type;
188 Операция — typedef typename policies::evaluation<result_type, Policy>::type value_type;
189 Возвращает policies::checked_narrowing_cast<result_type, Policy>(detail::spherical_harmonic_i(n, m, static_cast<value_type>(theta), static_cast<value_type>(phi), pol), "boost::math::spherical_harmonic_i<%1%>(unsigned, int, %1%, %1%)")
```

<a id="sym-1691126"></a>

## boost::math::spherical_harmonic_i

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/spherical_harmonic.hpp, строка 194 · function

```
tools::promote_args<T1,T2>::type boost::math::spherical_harmonic_i(unsigned n,int m,T1 theta,T2 phi)
```

AST · строки 194–197

```
196 Возвращает boost::math::spherical_harmonic_i(n, m, theta, phi, policies::policy<>())
```

<a id="sym-1691127"></a>

## boost::math::sqrt1pm1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/sqrt1pm1.hpp, строка 25 · function

```
BOOST_MATH_GPU_ENABLED typename tools::promote_args<T>::type boost::math::sqrt1pm1(const T & val,const Policy & pol)
```

Границы Ctags с фрагментами · строки 25–33

```
27 Операция — typedef typename tools::promote_args<T>::type result_type;
28 Объявляет — BOOST_MATH_STD_USING if(fabs(result_type(val)) > result_type(0.75))
31 Возвращает sqrt(1 + result_type(val)) - 1
32 Возвращает boost::math::expm1(boost::math::log1p(val, pol) / 2, pol)
```

<a id="sym-1691128"></a>

## boost::math::sqrt1pm1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/sqrt1pm1.hpp, строка 36 · function

```
BOOST_MATH_GPU_ENABLED typename tools::promote_args<T>::type boost::math::sqrt1pm1(const T & val)
```

Границы Ctags · строки 36–39

```
38 Возвращает sqrt1pm1(val, policies::policy<>())
```

<a id="sym-1691129"></a>

## boost::math::detail::polygamma_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/trigamma.hpp, строка 48 · prototype

```
T boost::math::detail::polygamma_imp(const int n,T x,const Policy & pol)
```

[Разбор связанной реализации](symbols-1690.md#sym-1689917)

<a id="sym-1691130"></a>

## boost::math::detail::trigamma_prec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/trigamma.hpp, строка 51 · function

```
T boost::math::detail::trigamma_prec(T x,const Policy & pol,const boost::math::integral_constant<int,0> &)
```

Возвращает результат polygamma_imp с аргументами 1, x, pol. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает polygamma_imp(1, x, pol)
```

<a id="sym-1691131"></a>

## boost::math::detail::trigamma_prec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/trigamma.hpp, строка 58 · function

```
BOOST_MATH_GPU_ENABLED T boost::math::detail::trigamma_prec(T x,const Policy &,const boost::math::integral_constant<int,53> &)
```

AST с фрагментами · строки 58–128

```
61 Объявляет — BOOST_MATH_STATIC const T offset = BOOST_MATH_BIG_CONSTANT(T, 53, 2.1093254089355469);
62 Объявляет — BOOST_MATH_STATIC const T P_1_2[] = { BOOST_MATH_BIG_CONSTANT(T, 53, -1.1093280605946045), BOOST_MATH_BIG_CONSTANT(T, 53, -3.8310674472619321), BOOST_MATH_BIG_CONSTANT(T, 53, -3.3703848401898283), BOOST_MATH_BIG_CONSTANT(T, 53, 0.28080574467981213), BOOST_MATH_BIG_CONSTANT(T, 53, 1.6638069578676164), BOOST_MATH_BIG_CONSTANT(T, 53, 0.64468386819102836), };
70 Объявляет — BOOST_MATH_STATIC const T Q_1_2[] = { BOOST_MATH_BIG_CONSTANT(T, 53, 1.0), BOOST_MATH_BIG_CONSTANT(T, 53, 3.4535389668541151), BOOST_MATH_BIG_CONSTANT(T, 53, 4.5208926987851437), BOOST_MATH_BIG_CONSTANT(T, 53, 2.7012734178351534), BOOST_MATH_BIG_CONSTANT(T, 53, 0.64468798399785611), BOOST_MATH_BIG_CONSTANT(T, 53, -0.20314516859987728e-6), };
79 Объявляет — BOOST_MATH_STATIC const T P_2_4[] = { BOOST_MATH_BIG_CONSTANT(T, 53, -0.13803835004508849e-7), BOOST_MATH_BIG_CONSTANT(T, 53, 0.50000049158540261), BOOST_MATH_BIG_CONSTANT(T, 53, 1.6077979838469348), BOOST_MATH_BIG_CONSTANT(T, 53, 2.5645435828098254), BOOST_MATH_BIG_CONSTANT(T, 53, 2.0534873203680393), BOOST_MATH_BIG_CONSTANT(T, 53, 0.74566981111565923), };
87 Объявляет — BOOST_MATH_STATIC const T Q_2_4[] = { BOOST_MATH_BIG_CONSTANT(T, 53, 1.0), BOOST_MATH_BIG_CONSTANT(T, 53, 2.8822787662376169), BOOST_MATH_BIG_CONSTANT(T, 53, 4.1681660554090917), BOOST_MATH_BIG_CONSTANT(T, 53, 2.7853527819234466), BOOST_MATH_BIG_CONSTANT(T, 53, 0.74967671848044792), BOOST_MATH_BIG_CONSTANT(T, 53, -0.00057069112416246805), };
98 Объявляет — BOOST_MATH_STATIC const T P_4_inf[] = { static_cast<T>(0.68947581948701249e-17L), static_cast<T>(0.49999999999998975L), static_cast<T>(1.0177274392923795L), static_cast<T>(2.498208511343429L), static_cast<T>(2.1921221359427595L), static_cast<T>(1.5897035272532764L), static_cast<T>(0.40154388356961734L), };
107 Объявляет — BOOST_MATH_STATIC const T Q_4_inf[] = { static_cast<T>(1.0L), static_cast<T>(1.7021215452463932L), static_cast<T>(4.4290431747556469L), static_cast<T>(2.9745631894384922L), static_cast<T>(2.3013614809773616L), static_cast<T>(0.28360399799075752L), static_cast<T>(0.022892987908906897L), };
117 Если (x <= 2)
119   Возвращает (offset + boost::math::tools::evaluate_polynomial(P_1_2, x) / tools::evaluate_polynomial(Q_1_2, x)) / (x * x)
121 Иначе
121   Если (x <= 4)
123     Объявляет — T y = 1 / x;
124     Возвращает (1 + tools::evaluate_polynomial(P_2_4, y) / tools::evaluate_polynomial(Q_2_4, y)) / x
126 Объявляет — T y = 1 / x;
127 Возвращает (1 + tools::evaluate_polynomial(P_4_inf, y) / tools::evaluate_polynomial(Q_4_inf, y)) / x
```

<a id="sym-1691132"></a>

## boost::math::detail::trigamma_prec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/trigamma.hpp, строка 131 · function

```
BOOST_MATH_GPU_ENABLED T boost::math::detail::trigamma_prec(T x,const Policy &,const boost::math::integral_constant<int,64> &)
```

AST с фрагментами · строки 131–206

```
134 Объявляет — BOOST_MATH_STATIC const T offset_1_2 = BOOST_MATH_BIG_CONSTANT(T, 64, 2.109325408935546875);
135 Объявляет — BOOST_MATH_STATIC const T P_1_2[] = { BOOST_MATH_BIG_CONSTANT(T, 64, -1.10932535608960258341), BOOST_MATH_BIG_CONSTANT(T, 64, -4.18793841543017129052), BOOST_MATH_BIG_CONSTANT(T, 64, -4.63865531898487734531), BOOST_MATH_BIG_CONSTANT(T, 64, -0.919832884430500908047), BOOST_MATH_BIG_CONSTANT(T, 64, 1.68074038333180423012), BOOST_MATH_BIG_CONSTANT(T, 64, 1.21172611429185622377), BOOST_MATH_BIG_CONSTANT(T, 64, 0.259635673503366427284), };
144 Объявляет — BOOST_MATH_STATIC const T Q_1_2[] = { BOOST_MATH_BIG_CONSTANT(T, 64, 1.0), BOOST_MATH_BIG_CONSTANT(T, 64, 3.77521119359546982995), BOOST_MATH_BIG_CONSTANT(T, 64, 5.664338024578956321), BOOST_MATH_BIG_CONSTANT(T, 64, 4.25995134879278028361), BOOST_MATH_BIG_CONSTANT(T, 64, 1.62956638448940402182), BOOST_MATH_BIG_CONSTANT(T, 64, 0.259635512844691089868), BOOST_MATH_BIG_CONSTANT(T, 64, 0.629642219810618032207e-8), };
154 Объявляет — BOOST_MATH_STATIC const T P_2_8[] = { BOOST_MATH_BIG_CONSTANT(T, 64, -0.387540035162952880976e-11), BOOST_MATH_BIG_CONSTANT(T, 64, 0.500000000276430504), BOOST_MATH_BIG_CONSTANT(T, 64, 3.21926880986360957306), BOOST_MATH_BIG_CONSTANT(T, 64, 10.2550347708483445775), BOOST_MATH_BIG_CONSTANT(T, 64, 18.9002075150709144043), BOOST_MATH_BIG_CONSTANT(T, 64, 21.0357215832399705625), BOOST_MATH_BIG_CONSTANT(T, 64, 13.4346512182925923978), BOOST_MATH_BIG_CONSTANT(T, 64, 3.98656291026448279118), };
164 Объявляет — BOOST_MATH_STATIC const T Q_2_8[] = { BOOST_MATH_BIG_CONSTANT(T, 64, 1.0), BOOST_MATH_BIG_CONSTANT(T, 64, 6.10520430478613667724), BOOST_MATH_BIG_CONSTANT(T, 64, 18.475001060603645512), BOOST_MATH_BIG_CONSTANT(T, 64, 31.7087534567758405638), BOOST_MATH_BIG_CONSTANT(T, 64, 31.908814523890465398), BOOST_MATH_BIG_CONSTANT(T, 64, 17.4175479039227084798), BOOST_MATH_BIG_CONSTANT(T, 64, 3.98749106958394941276), BOOST_MATH_BIG_CONSTANT(T, 64, -0.000115917322224411128566), };
177 Объявляет — BOOST_MATH_STATIC const T P_8_inf[] = { BOOST_MATH_BIG_CONSTANT(T, 64, -0.263527875092466899848e-19), BOOST_MATH_BIG_CONSTANT(T, 64, 0.500000000000000058145), BOOST_MATH_BIG_CONSTANT(T, 64, 0.0730121433777364138677), BOOST_MATH_BIG_CONSTANT(T, 64, 1.94505878379957149534), BOOST_MATH_BIG_CONSTANT(T, 64, 0.0517092358874932620529), BOOST_MATH_BIG_CONSTANT(T, 64, 1.07995383547483921121), };
185 Объявляет — BOOST_MATH_STATIC const T Q_8_inf[] = { BOOST_MATH_BIG_CONSTANT(T, 64, 1.0), BOOST_MATH_BIG_CONSTANT(T, 64, -0.187309046577818095504), BOOST_MATH_BIG_CONSTANT(T, 64, 3.95255391645238842975), BOOST_MATH_BIG_CONSTANT(T, 64, -1.14743283327078949087), BOOST_MATH_BIG_CONSTANT(T, 64, 2.52989799376344914499), BOOST_MATH_BIG_CONSTANT(T, 64, -0.627414303172402506396), BOOST_MATH_BIG_CONSTANT(T, 64, 0.141554248216425512536), };
195 Если (x <= 2)
197   Возвращает (offset_1_2 + boost::math::tools::evaluate_polynomial(P_1_2, x) / tools::evaluate_polynomial(Q_1_2, x)) / (x * x)
199 Иначе
199   Если (x <= 8)
201     Объявляет — T y = 1 / x;
202     Возвращает (1 + tools::evaluate_polynomial(P_2_8, y) / tools::evaluate_polynomial(Q_2_8, y)) / x
204 Объявляет — T y = 1 / x;
205 Возвращает (1 + tools::evaluate_polynomial(P_8_inf, y) / tools::evaluate_polynomial(Q_8_inf, y)) / x
```

<a id="sym-1691133"></a>

## boost::math::detail::trigamma_prec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/trigamma.hpp, строка 209 · function

```
BOOST_MATH_GPU_ENABLED T boost::math::detail::trigamma_prec(T x,const Policy &,const boost::math::integral_constant<int,113> &)
```

AST · строки 209–375

```
213 Объявляет — static const T P_1_2[] = { BOOST_MATH_BIG_CONSTANT(T, 113, -0.999999999999999082554457936871832533), BOOST_MATH_BIG_CONSTANT(T, 113, -4.71237311120865266379041700054847734), BOOST_MATH_BIG_CONSTANT(T, 113, -7.94125711970499027763789342500817316), BOOST_MATH_BIG_CONSTANT(T, 113, -5.74657746697664735258222071695644535), BOOST_MATH_BIG_CONSTANT(T, 113, -0.404213349456398905981223965160595687), BOOST_MATH_BIG_CONSTANT(T, 113, 2.47877781178642876561595890095758896), BOOST_MATH_BIG_CONSTANT(T, 113, 2.07714151702455125992166949812126433), BOOST_MATH_BIG_CONSTANT(T, 113, 0.858877899162360138844032265418028567), BOOST_MATH_BIG_CONSTANT(T, 113, 0.20499222604410032375789018837922397), BOOST_MATH_BIG_CONSTANT(T, 113, 0.0272103140348194747360175268778415049), BOOST_MATH_BIG_CONSTANT(T, 113, 0.0015764849020876949848954081173520686), };
226 Объявляет — static const T Q_1_2[] = { BOOST_MATH_BIG_CONSTANT(T, 113, 1.0), BOOST_MATH_BIG_CONSTANT(T, 113, 4.71237311120863419878375031457715223), BOOST_MATH_BIG_CONSTANT(T, 113, 9.58619118655339853449127952145877467), BOOST_MATH_BIG_CONSTANT(T, 113, 11.0940067269829372437561421279054968), BOOST_MATH_BIG_CONSTANT(T, 113, 8.09075424749327792073276309969037885), BOOST_MATH_BIG_CONSTANT(T, 113, 3.87705890159891405185343806884451286), BOOST_MATH_BIG_CONSTANT(T, 113, 1.22758678701914477836330837816976782), BOOST_MATH_BIG_CONSTANT(T, 113, 0.249092040606385004109672077814668716), BOOST_MATH_BIG_CONSTANT(T, 113, 0.0295750413900655597027079600025569048), BOOST_MATH_BIG_CONSTANT(T, 113, 0.00157648490200498142247694709728858139), BOOST_MATH_BIG_CONSTANT(T, 113, 0.161264050344059471721062360645432809e-14), };
241 Объявляет — static const T P_2_4[] = { BOOST_MATH_BIG_CONSTANT(T, 113, -2.55843734739907925764326773972215085), BOOST_MATH_BIG_CONSTANT(T, 113, -12.2830208240542011967952466273455887), BOOST_MATH_BIG_CONSTANT(T, 113, -23.9195022162767993526575786066414403), BOOST_MATH_BIG_CONSTANT(T, 113, -24.9256431504823483094158828285470862), BOOST_MATH_BIG_CONSTANT(T, 113, -14.7979122765478779075108064826412285), BOOST_MATH_BIG_CONSTANT(T, 113, -4.46654453928610666393276765059122272), BOOST_MATH_BIG_CONSTANT(T, 113, -0.0191439033405649675717082465687845002), BOOST_MATH_BIG_CONSTANT(T, 113, 0.515412052554351265708917209749037352), BOOST_MATH_BIG_CONSTANT(T, 113, 0.195378348786064304378247325360320038), BOOST_MATH_BIG_CONSTANT(T, 113, 0.0334761282624174313035014426794245393), BOOST_MATH_BIG_CONSTANT(T, 113, 0.002373665205942206348500250056602687), };
254 Объявляет — static const T Q_2_4[] = { BOOST_MATH_BIG_CONSTANT(T, 113, 1.0), BOOST_MATH_BIG_CONSTANT(T, 113, 4.80098558454419907830670928248659245), BOOST_MATH_BIG_CONSTANT(T, 113, 9.99220727843170133895059300223445265), BOOST_MATH_BIG_CONSTANT(T, 113, 11.8896146167631330735386697123464976), BOOST_MATH_BIG_CONSTANT(T, 113, 8.96613256683809091593793565879092581), BOOST_MATH_BIG_CONSTANT(T, 113, 4.47254136149624110878909334574485751), BOOST_MATH_BIG_CONSTANT(T, 113, 1.48600982028196527372434773913633152), BOOST_MATH_BIG_CONSTANT(T, 113, 0.319570735766764237068541501137990078), BOOST_MATH_BIG_CONSTANT(T, 113, 0.0407358345787680953107374215319322066), BOOST_MATH_BIG_CONSTANT(T, 113, 0.00237366520593271641375755486420859837), BOOST_MATH_BIG_CONSTANT(T, 113, 0.239554887903526152679337256236302116e-15), BOOST_MATH_BIG_CONSTANT(T, 113, -0.294749244740618656265237072002026314e-17), };
269 Объявляет — static const T y_offset_2_4 = BOOST_MATH_BIG_CONSTANT(T, 113, 3.558437347412109375);
272 Объявляет — static const T P_4_8[] = { BOOST_MATH_BIG_CONSTANT(T, 113, 0.166626112697021464248967707021688845e-16), BOOST_MATH_BIG_CONSTANT(T, 113, 0.499999999999997739552090249208808197), BOOST_MATH_BIG_CONSTANT(T, 113, 6.40270945019053817915772473771553187), BOOST_MATH_BIG_CONSTANT(T, 113, 41.3833374155000608013677627389343329), BOOST_MATH_BIG_CONSTANT(T, 113, 166.803341854562809335667241074035245), BOOST_MATH_BIG_CONSTANT(T, 113, 453.39964786925369319960722793414521), BOOST_MATH_BIG_CONSTANT(T, 113, 851.153712317697055375935433362983944), BOOST_MATH_BIG_CONSTANT(T, 113, 1097.70657567285059133109286478004458), BOOST_MATH_BIG_CONSTANT(T, 113, 938.431232478455316020076349367632922), BOOST_MATH_BIG_CONSTANT(T, 113, 487.268001604651932322080970189930074), BOOST_MATH_BIG_CONSTANT(T, 113, 119.953445242335730062471193124820659), };
285 Объявляет — static const T Q_4_8[] = { BOOST_MATH_BIG_CONSTANT(T, 113, 1.0), BOOST_MATH_BIG_CONSTANT(T, 113, 12.4720855670474488978638945855932398), BOOST_MATH_BIG_CONSTANT(T, 113, 78.6093129753298570701376952709727391), BOOST_MATH_BIG_CONSTANT(T, 113, 307.470246050318322489781182863190127), BOOST_MATH_BIG_CONSTANT(T, 113, 805.140686101151538537565264188630079), BOOST_MATH_BIG_CONSTANT(T, 113, 1439.12019760292146454787601409644413), BOOST_MATH_BIG_CONSTANT(T, 113, 1735.6105285756048831268586001383127), BOOST_MATH_BIG_CONSTANT(T, 113, 1348.32500712856328019355198611280536), BOOST_MATH_BIG_CONSTANT(T, 113, 607.225985860570846699704222144650563), BOOST_MATH_BIG_CONSTANT(T, 113, 119.952317857277045332558673164517227), BOOST_MATH_BIG_CONSTANT(T, 113, 0.000140165918355036060868680809129436084), };
302 Объявляет — static const T P_8_16[] = { BOOST_MATH_BIG_CONSTANT(T, 113, -0.184828315274146610610872315609837439e-19), BOOST_MATH_BIG_CONSTANT(T, 113, 0.500000000000000004122475157735807738), BOOST_MATH_BIG_CONSTANT(T, 113, 3.02533865247313349284875558880415875), BOOST_MATH_BIG_CONSTANT(T, 113, 13.5995927517457371243039532492642734), BOOST_MATH_BIG_CONSTANT(T, 113, 35.3132224283087906757037999452941588), BOOST_MATH_BIG_CONSTANT(T, 113, 67.1639424550714159157603179911505619), BOOST_MATH_BIG_CONSTANT(T, 113, 83.5767733658513967581959839367419891), BOOST_MATH_BIG_CONSTANT(T, 113, 71.073491212235705900866411319363501), BOOST_MATH_BIG_CONSTANT(T, 113, 35.8621515614725564575893663483998663), BOOST_MATH_BIG_CONSTANT(T, 113, 8.72152231639983491987779743154333318), };
314 Объявляет — static const T Q_8_16[] = { BOOST_MATH_BIG_CONSTANT(T, 113, 1.0), BOOST_MATH_BIG_CONSTANT(T, 113, 5.71734397161293452310624822415866372), BOOST_MATH_BIG_CONSTANT(T, 113, 25.293404179620438179337103263274815), BOOST_MATH_BIG_CONSTANT(T, 113, 62.2619767967468199111077640625328469), BOOST_MATH_BIG_CONSTANT(T, 113, 113.955048909238993473389714972250235), BOOST_MATH_BIG_CONSTANT(T, 113, 130.807138328938966981862203944329408), BOOST_MATH_BIG_CONSTANT(T, 113, 102.423146902337654110717764213057753), BOOST_MATH_BIG_CONSTANT(T, 113, 44.0424772805245202514468199602123565), BOOST_MATH_BIG_CONSTANT(T, 113, 8.89898032477904072082994913461386099), BOOST_MATH_BIG_CONSTANT(T, 113, -0.0296627336872039988632793863671456398), };
329 Объявляет — static const T P_16_inf[] = { BOOST_MATH_BIG_CONSTANT(T, 113, 0.0), BOOST_MATH_BIG_CONSTANT(T, 113, 0.500000000000000000000000000000087317), BOOST_MATH_BIG_CONSTANT(T, 113, 0.345625669885456215194494735902663968), BOOST_MATH_BIG_CONSTANT(T, 113, 9.62895499360842232127552650044647769), BOOST_MATH_BIG_CONSTANT(T, 113, 3.5936085382439026269301003761320812), BOOST_MATH_BIG_CONSTANT(T, 113, 49.459599118438883265036646019410669), BOOST_MATH_BIG_CONSTANT(T, 113, 7.77519237321893917784735690560496607), BOOST_MATH_BIG_CONSTANT(T, 113, 74.4536074488178075948642351179304121), BOOST_MATH_BIG_CONSTANT(T, 113, 2.75209340397069050436806159297952699), BOOST_MATH_BIG_CONSTANT(T, 113, 23.9292359711471667884504840186561598), };
341 Объявляет — static const T Q_16_inf[] = { BOOST_MATH_BIG_CONSTANT(T, 113, 1.0), BOOST_MATH_BIG_CONSTANT(T, 113, 0.357918006437579097055656138920742037), BOOST_MATH_BIG_CONSTANT(T, 113, 19.1386039850709849435325005484512944), BOOST_MATH_BIG_CONSTANT(T, 113, 0.874349081464143606016221431763364517), BOOST_MATH_BIG_CONSTANT(T, 113, 98.6516097434855572678195488061432509), BOOST_MATH_BIG_CONSTANT(T, 113, -16.1051972833382893468655223662534306), BOOST_MATH_BIG_CONSTANT(T, 113, 154.316860216253720989145047141653727), BOOST_MATH_BIG_CONSTANT(T, 113, -40.2026880424378986053105969312264534), BOOST_MATH_BIG_CONSTANT(T, 113, 60.1679136674264778074736441126810223), BOOST_MATH_BIG_CONSTANT(T, 113, -13.3414844622256422644504472438320114), BOOST_MATH_BIG_CONSTANT(T, 113, 2.53795636200649908779512969030363442), };
355 Если (x <= 2)
357   Возвращает (2 + boost::math::tools::evaluate_polynomial(P_1_2, x) / tools::evaluate_polynomial(Q_1_2, x)) / (x * x)
359 Иначе
359   Если (x <= 4)
361     Возвращает (y_offset_2_4 + boost::math::tools::evaluate_polynomial(P_2_4, x) / tools::evaluate_polynomial(Q_2_4, x)) / (x * x)
363   Иначе
363     Если (x <= 8)
365       Объявляет — T y = 1 / x;
366       Возвращает (1 + tools::evaluate_polynomial(P_4_8, y) / tools::evaluate_polynomial(Q_4_8, y)) / x
368     Иначе
368       Если (x <= 16)
370         Объявляет — T y = 1 / x;
371         Возвращает (1 + tools::evaluate_polynomial(P_8_16, y) / tools::evaluate_polynomial(Q_8_16, y)) / x
373 Объявляет — T y = 1 / x;
374 Возвращает (1 + tools::evaluate_polynomial(P_16_inf, y) / tools::evaluate_polynomial(Q_16_inf, y)) / x
```

<a id="sym-1691134"></a>

## boost::math::detail::trigamma_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/trigamma.hpp, строка 378 · function

```
BOOST_MATH_GPU_ENABLED T boost::math::detail::trigamma_dispatch(T x,const Policy & pol,const Tag & tag)
```

AST с фрагментами · строки 378–415

```
384 Объявляет — BOOST_MATH_STD_USING // ADL of std functions. T result = 0;
390 Если (x <= 0)
393   Объявляет — T z = 1 - x;
395   Если (z < 1)
397     Записывает в result значение 1 / (z * z)
398     Обновляет z операцией += с 1
402   Если (floor(x) == x)
404     Возвращает policies::raise_pole_error<T>("boost::math::trigamma<%1%>(%1%)", nullptr, (1-x), pol)
406   Объявляет — T s = fabs(x) < fabs(z) ? boost::math::sin_pi(x, pol) : boost::math::sin_pi(z, pol);
407   Возвращает result - trigamma_prec(T(z), pol, tag) + boost::math::pow<2>(constants::pi<T>()) / (s * s)
409 Если (x < 1)
411   Записывает в result значение 1 / (x * x)
412   Обновляет x операцией += с 1
414 Возвращает result + trigamma_prec(x, pol, tag)
```

<a id="sym-1691135"></a>

## boost::math::detail::trigamma_initializer::init::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/trigamma.hpp, строка 425 · function

```
BOOST_MATH_GPU_ENABLED boost::math::detail::trigamma_initializer::init::init()
```

AST · строки 425–429

```
427 Операция — typedef typename policies::precision<T, Policy>::type precision_type;
428 Вызывает do_init(boost::math::integral_constant<bool, precision_type::value && (precision_type::value <= 113)>())
```

<a id="sym-1691136"></a>

## boost::math::detail::trigamma_initializer::init::do_init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/trigamma.hpp, строка 430 · function

```
BOOST_MATH_GPU_ENABLED void boost::math::detail::trigamma_initializer::init::do_init(const boost::math::true_type &)
```

AST · строки 430–433

```
432 Вызывает boost::math::trigamma(T(2.5), Policy())
```

<a id="sym-1691137"></a>

## boost::math::detail::trigamma_initializer::init::do_init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/trigamma.hpp, строка 434 · function

```
BOOST_MATH_GPU_ENABLED void boost::math::detail::trigamma_initializer::init::do_init(const boost::math::false_type &)
```

AST · строки 434–434

```
434 Пустое тело функции.
```

<a id="sym-1691138"></a>

## boost::math::detail::trigamma_initializer::init::force_instantiate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/trigamma.hpp, строка 435 · function

```
BOOST_MATH_GPU_ENABLED void boost::math::detail::trigamma_initializer::init::force_instantiate() const
```

AST · строки 435–435

```
435 Пустое тело функции.
```

<a id="sym-1691139"></a>

## boost::math::detail::trigamma_initializer::force_instantiate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/trigamma.hpp, строка 438 · function

```
BOOST_MATH_GPU_ENABLED void boost::math::detail::trigamma_initializer::force_instantiate()
```

AST · строки 438–443

```
440 Ветка препроцессора — #ifndef BOOST_MATH_HAS_GPU_SUPPORT
441   Вызывает initializer.force_instantiate()
```

<a id="sym-1691140"></a>

## boost::math::trigamma

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/trigamma.hpp, строка 453 · function

```
BOOST_MATH_GPU_ENABLED typename tools::promote_args<T>::type boost::math::trigamma(T x,const Policy &)
```

AST · строки 453–478

```
455 Операция — typedef typename tools::promote_args<T>::type result_type;
456 Операция — typedef typename policies::evaluation<result_type, Policy>::type value_type;
457 Операция — typedef typename policies::precision<T, Policy>::type precision_type;
458 Операция — typedef boost::math::integral_constant<int, precision_type::value <= 0 ? 0 : precision_type::value <= 53 ? 53 : precision_type::value <= 64 ? 64 : precision_type::value <= 113 ? 113 : 0 > tag_type;
464 Операция — typedef typename policies::normalise< Policy, policies::promote_float<false>, policies::promote_double<false>, policies::discrete_quantile<>, policies::assert_undefined<> >::type forwarding_policy;
472 Вызывает detail::trigamma_initializer<value_type, forwarding_policy>::force_instantiate()
474 Возвращает policies::checked_narrowing_cast<result_type, Policy>(detail::trigamma_dispatch( static_cast<value_type>(x), forwarding_policy(), tag_type()), "boost::math::trigamma<%1%>(%1%)")
```

<a id="sym-1691141"></a>

## boost::math::trigamma

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/trigamma.hpp, строка 482 · function

```
BOOST_MATH_GPU_ENABLED typename tools::promote_args<T>::type boost::math::trigamma(T x)
```

AST · строки 482–485

```
484 Возвращает trigamma(x, policies::policy<>())
```

<a id="sym-1691142"></a>

## boost::math::detail::trunc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/trunc.hpp, строка 35 · function

```
BOOST_MATH_GPU_ENABLED tools::promote_args_t<T> boost::math::detail::trunc(const T & v,const Policy & pol,const std::false_type &)
```

Границы Ctags с фрагментами · строки 35–44

```
37 Объявляет — BOOST_MATH_STD_USING using result_type = tools::promote_args_t<T>;
39 Если (!(boost::math::isfinite)(v))
41   Возвращает policies::raise_rounding_error("boost::math::trunc<%1%>(%1%)", nullptr, static_cast<result_type>(v), static_cast<result_type>(v), pol)
43 Возвращает (v >= 0) ? static_cast<result_type>(floor(v)) : static_cast<result_type>(ceil(v))
```

<a id="sym-1691143"></a>

## boost::math::detail::trunc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/trunc.hpp, строка 47 · function

```
BOOST_MATH_GPU_ENABLED tools::promote_args_t<T> boost::math::detail::trunc(const T & v,const Policy &,const std::true_type &)
```

Границы Ctags · строки 47–50

```
49 Возвращает v
```

<a id="sym-1691144"></a>

## boost::math::trunc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/trunc.hpp, строка 55 · function

```
BOOST_MATH_GPU_ENABLED tools::promote_args_t<T> boost::math::trunc(const T & v,const Policy & pol)
```

Границы Ctags · строки 55–58

```
57 Возвращает detail::trunc(v, pol, std::integral_constant<bool, detail::is_integer_for_rounding<T>::value>())
```

<a id="sym-1691145"></a>

## boost::math::trunc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/trunc.hpp, строка 61 · function

```
BOOST_MATH_GPU_ENABLED tools::promote_args_t<T> boost::math::trunc(const T & v)
```

Границы Ctags · строки 61–64

```
63 Возвращает trunc(v, policies::policy<>())
```

<a id="sym-1691146"></a>

## boost::math::itrunc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/trunc.hpp, строка 121 · function

```
BOOST_MATH_GPU_ENABLED int boost::math::itrunc(const T & v,const Policy & pol)
```

AST с фрагментами · строки 121–160

```
123 Объявляет — BOOST_MATH_STD_USING using result_type = tools::promote_args_t<T>;
125 Объявляет — result_type r = boost::math::trunc(v, pol);
127 Ветка препроцессора — #if defined(BOOST_MATH_HAS_CONSTEXPR_LDEXP) && !defined(BOOST_MATH_HAS_GPU_SUPPORT)
128   Фрагмент с неоднозначным синтаксисом — if constexpr (std::is_arithmetic_v<result_type>
129   Ветка препроцессора — #ifdef BOOST_MATH_FLOAT128_TYPE
130     Фрагмент с неоднозначным синтаксисом — && !std::is_same_v<BOOST_MATH_FLOAT128_TYPE, result_type> #endif ) {
134     Объявляет — constexpr result_type max_val = boost::math::ccmath::ldexp(static_cast<result_type>(1), std::numeric_limits<int>::digits);
136     Если (r >= max_val || r < -max_val)
138       Возвращает static_cast<int>(boost::math::policies::raise_rounding_error("boost::math::itrunc<%1%>(%1%)", nullptr, v, static_cast<int>(0), pol))
141     Иначе
143       Объявляет — static const result_type max_val = ldexp(static_cast<result_type>(1), std::numeric_limits<int>::digits);
145       Если (r >= max_val || r < -max_val)
147         Возвращает static_cast<int>(boost::math::policies::raise_rounding_error("boost::math::itrunc<%1%>(%1%)", nullptr, v, static_cast<int>(0), pol))
150     Ветка препроцессора — #else
151       Объявляет — BOOST_MATH_STATIC_LOCAL_VARIABLE const result_type max_val = ldexp(static_cast<result_type>(1), std::numeric_limits<int>::digits);
153       Если (r >= max_val || r < -max_val)
155         Возвращает static_cast<int>(boost::math::policies::raise_rounding_error("boost::math::itrunc<%1%>(%1%)", nullptr, v, static_cast<int>(0), pol))
159   Возвращает static_cast<int>(r)
```

<a id="sym-1691147"></a>

## boost::math::itrunc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/trunc.hpp, строка 163 · function

```
BOOST_MATH_GPU_ENABLED int boost::math::itrunc(const T & v)
```

AST · строки 163–166

```
165 Возвращает itrunc(v, policies::policy<>())
```

<a id="sym-1691148"></a>

## boost::math::ltrunc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/trunc.hpp, строка 169 · function

```
BOOST_MATH_GPU_ENABLED long boost::math::ltrunc(const T & v,const Policy & pol)
```

AST с фрагментами · строки 169–208

```
171 Объявляет — BOOST_MATH_STD_USING using result_type = tools::promote_args_t<T>;
173 Объявляет — result_type r = boost::math::trunc(v, pol);
175 Ветка препроцессора — #if defined(BOOST_MATH_HAS_CONSTEXPR_LDEXP) && !defined(BOOST_MATH_HAS_GPU_SUPPORT)
176   Фрагмент с неоднозначным синтаксисом — if constexpr (std::is_arithmetic_v<result_type>
177   Ветка препроцессора — #ifdef BOOST_MATH_FLOAT128_TYPE
178     Фрагмент с неоднозначным синтаксисом — && !std::is_same_v<BOOST_MATH_FLOAT128_TYPE, result_type> #endif ) {
182     Объявляет — constexpr result_type max_val = boost::math::ccmath::ldexp(static_cast<result_type>(1), std::numeric_limits<long>::digits);
184     Если (r >= max_val || r < -max_val)
186       Возвращает static_cast<long>(boost::math::policies::raise_rounding_error("boost::math::ltrunc<%1%>(%1%)", nullptr, v, static_cast<long>(0), pol))
189     Иначе
191       Объявляет — static const result_type max_val = ldexp(static_cast<result_type>(1), std::numeric_limits<long>::digits);
193       Если (r >= max_val || r < -max_val)
195         Возвращает static_cast<long>(boost::math::policies::raise_rounding_error("boost::math::ltrunc<%1%>(%1%)", nullptr, v, static_cast<long>(0), pol))
198     Ветка препроцессора — #else
199       Объявляет — BOOST_MATH_STATIC_LOCAL_VARIABLE const result_type max_val = ldexp(static_cast<result_type>(1), std::numeric_limits<long>::digits);
201       Если (r >= max_val || r < -max_val)
203         Возвращает static_cast<long>(boost::math::policies::raise_rounding_error("boost::math::ltrunc<%1%>(%1%)", nullptr, v, static_cast<long>(0), pol))
207   Возвращает static_cast<long>(r)
```

<a id="sym-1691149"></a>

## boost::math::ltrunc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/trunc.hpp, строка 211 · function

```
BOOST_MATH_GPU_ENABLED long boost::math::ltrunc(const T & v)
```

AST · строки 211–214

```
213 Возвращает ltrunc(v, policies::policy<>())
```

<a id="sym-1691150"></a>

## boost::math::lltrunc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/trunc.hpp, строка 217 · function

```
BOOST_MATH_GPU_ENABLED long long boost::math::lltrunc(const T & v,const Policy & pol)
```

AST с фрагментами · строки 217–256

```
219 Объявляет — BOOST_MATH_STD_USING using result_type = tools::promote_args_t<T>;
221 Объявляет — result_type r = boost::math::trunc(v, pol);
223 Ветка препроцессора — #if defined(BOOST_MATH_HAS_CONSTEXPR_LDEXP) && !defined(BOOST_MATH_HAS_GPU_SUPPORT)
224   Фрагмент с неоднозначным синтаксисом — if constexpr (std::is_arithmetic_v<result_type>
225   Ветка препроцессора — #ifdef BOOST_MATH_FLOAT128_TYPE
226     Фрагмент с неоднозначным синтаксисом — && !std::is_same_v<BOOST_MATH_FLOAT128_TYPE, result_type> #endif ) {
230     Объявляет — constexpr result_type max_val = boost::math::ccmath::ldexp(static_cast<result_type>(1), std::numeric_limits<long long>::digits);
232     Если (r >= max_val || r < -max_val)
234       Возвращает static_cast<long long>(boost::math::policies::raise_rounding_error("boost::math::lltrunc<%1%>(%1%)", nullptr, v, static_cast<long long>(0), pol))
237     Иначе
239       Объявляет — static const result_type max_val = ldexp(static_cast<result_type>(1), std::numeric_limits<long long>::digits);
241       Если (r >= max_val || r < -max_val)
243         Возвращает static_cast<long long>(boost::math::policies::raise_rounding_error("boost::math::lltrunc<%1%>(%1%)", nullptr, v, static_cast<long long>(0), pol))
246     Ветка препроцессора — #else
247       Объявляет — BOOST_MATH_STATIC_LOCAL_VARIABLE const result_type max_val = ldexp(static_cast<result_type>(1), std::numeric_limits<long long>::digits);
249       Если (r >= max_val || r < -max_val)
251         Возвращает static_cast<long long>(boost::math::policies::raise_rounding_error("boost::math::lltrunc<%1%>(%1%)", nullptr, v, static_cast<long long>(0), pol))
255   Возвращает static_cast<long long>(r)
```

<a id="sym-1691151"></a>

## boost::math::lltrunc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/trunc.hpp, строка 259 · function

```
BOOST_MATH_GPU_ENABLED long long boost::math::lltrunc(const T & v)
```

AST · строки 259–262

```
261 Возвращает lltrunc(v, policies::policy<>())
```

<a id="sym-1691152"></a>

## boost::math::detail::integer_trunc_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/trunc.hpp, строка 269 · function

```
BOOST_MATH_GPU_ENABLED TargetType boost::math::detail::integer_trunc_impl(T v)
```

AST · строки 269–281

```
271 Объявляет — double r = boost::math::trunc(v);
273 Объявляет — const double max_val = ldexp(1.0, boost::math::numeric_limits<TargetType>::digits);
275 Если (r >= max_val || r < -max_val)
277   Записывает в r значение 0
280 Возвращает static_cast<TargetType>(r)
```

<a id="sym-1691153"></a>

## boost::math::itrunc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/trunc.hpp, строка 286 · function

```
BOOST_MATH_GPU_ENABLED int boost::math::itrunc(T v)
```

AST · строки 286–289

```
288 Возвращает detail::integer_trunc_impl<int>(v)
```

<a id="sym-1691154"></a>

## boost::math::itrunc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/trunc.hpp, строка 292 · function

```
BOOST_MATH_GPU_ENABLED int boost::math::itrunc(T v,const Policy &)
```

AST · строки 292–295

```
294 Возвращает detail::integer_trunc_impl<int>(v)
```

<a id="sym-1691155"></a>

## boost::math::ltrunc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/trunc.hpp, строка 298 · function

```
BOOST_MATH_GPU_ENABLED long boost::math::ltrunc(T v)
```

AST · строки 298–301

```
300 Возвращает detail::integer_trunc_impl<long>(v)
```

<a id="sym-1691156"></a>

## boost::math::ltrunc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/trunc.hpp, строка 304 · function

```
BOOST_MATH_GPU_ENABLED long boost::math::ltrunc(T v,const Policy &)
```

AST · строки 304–307

```
306 Возвращает detail::integer_trunc_impl<long>(v)
```

<a id="sym-1691157"></a>

## boost::math::lltrunc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/trunc.hpp, строка 310 · function

```
BOOST_MATH_GPU_ENABLED long long boost::math::lltrunc(T v)
```

AST · строки 310–313

```
312 Возвращает detail::integer_trunc_impl<long long>(v)
```

<a id="sym-1691158"></a>

## boost::math::lltrunc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/trunc.hpp, строка 316 · function

```
BOOST_MATH_GPU_ENABLED long long boost::math::lltrunc(T v,const Policy &)
```

AST · строки 316–319

```
318 Возвращает detail::integer_trunc_impl<long long>(v)
```

<a id="sym-1691159"></a>

## boost::math::iconvert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/trunc.hpp, строка 325 · function

```
BOOST_MATH_GPU_ENABLED boost::math::enable_if_t<boost::math::is_constructible_v<int,T>,int> boost::math::iconvert(const T & v,const Policy &)
```

AST · строки 325–328

```
327 Возвращает static_cast<int>(v)
```

<a id="sym-1691160"></a>

## boost::math::iconvert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/trunc.hpp, строка 332 · function

```
BOOST_MATH_GPU_ENABLED boost::math::enable_if_t<!boost::math::is_constructible_v<int,T>,int> boost::math::iconvert(const T & v,const Policy & pol)
```

AST · строки 332–336

```
334 Объявляет — using boost::math::itrunc;
335 Возвращает itrunc(v, pol)
```

<a id="sym-1691161"></a>

## boost::math::lconvert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/trunc.hpp, строка 340 · function

```
BOOST_MATH_GPU_ENABLED boost::math::enable_if_t<boost::math::is_constructible_v<long,T>,long> boost::math::lconvert(const T & v,const Policy &)
```

AST · строки 340–343

```
342 Возвращает static_cast<long>(v)
```

<a id="sym-1691162"></a>

## boost::math::lconvert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/trunc.hpp, строка 347 · function

```
BOOST_MATH_GPU_ENABLED boost::math::enable_if_t<!boost::math::is_constructible_v<long,T>,long> boost::math::lconvert(const T & v,const Policy & pol)
```

AST · строки 347–351

```
349 Объявляет — using boost::math::ltrunc;
350 Возвращает ltrunc(v, pol)
```

<a id="sym-1691163"></a>

## boost::math::llconvert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/trunc.hpp, строка 355 · function

```
BOOST_MATH_GPU_ENABLED boost::math::enable_if_t<boost::math::is_constructible_v<long long,T>,long long> boost::math::llconvert(const T & v,const Policy &)
```

AST · строки 355–358

```
357 Возвращает static_cast<long long>(v)
```

<a id="sym-1691164"></a>

## boost::math::llconvert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/trunc.hpp, строка 362 · function

```
BOOST_MATH_GPU_ENABLED typename boost::math::enable_if_t<!boost::math::is_constructible_v<long long,T>,long long> boost::math::llconvert(const T & v,const Policy & pol)
```

AST · строки 362–366

```
364 Объявляет — using boost::math::lltrunc;
365 Возвращает lltrunc(v, pol)
```

<a id="sym-1691165"></a>

## boost::math::llconvertert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/trunc.hpp, строка 370 · function

```
BOOST_MATH_GPU_ENABLED boost::math::enable_if_t<boost::math::is_constructible_v<long long,T>,long long> boost::math::llconvertert(const T & v,const Policy &)
```

AST · строки 370–373

```
372 Возвращает static_cast<long long>(v)
```

<a id="sym-1691166"></a>

## boost::math::llconvertert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/trunc.hpp, строка 377 · function

```
BOOST_MATH_GPU_ENABLED typename boost::math::enable_if_t<!boost::math::is_constructible_v<long long,T>,long long> boost::math::llconvertert(const T & v,const Policy & pol)
```

AST · строки 377–381

```
379 Объявляет — using boost::math::lltrunc;
380 Возвращает lltrunc(v, pol)
```

<a id="sym-1691167"></a>

## boost::math::detail::ulp_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/ulp.hpp, строка 22 · function

```
T boost::math::detail::ulp_imp(const T & val,const std::true_type &,const Policy & pol)
```

AST с фрагментами · строки 22–51

```
24 Объявляет — BOOST_MATH_STD_USING int expon;
26 Объявляет — static const char* function = "ulp<%1%>(%1%)";
28 Объявляет — int fpclass = (boost::math::fpclassify)(val);
30 Если (fpclass == FP_NAN)
32   Возвращает policies::raise_domain_error<T>( function, "Argument must be finite, but got %1%", val, pol)
36 Иначе
36   Если ((fpclass == (int)FP_INFINITE) || (fabs(val) >= tools::max_value<T>()))
38     Возвращает (val < 0 ? -1 : 1) * policies::raise_overflow_error<T>(function, nullptr, pol)
40   Иначе
40     Если (fpclass == FP_ZERO)
41       Возвращает detail::get_smallest_value<T>()
46 Вызывает frexp(fabs(val), &expon)
47 Объявляет — T diff = ldexp(T(1), expon - tools::digits<T>());
48 Если (diff == 0)
49   Записывает в diff значение detail::get_smallest_value<T>()
50 Возвращает diff
```

<a id="sym-1691168"></a>

## boost::math::detail::ulp_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/ulp.hpp, строка 54 · function

```
T boost::math::detail::ulp_imp(const T & val,const std::false_type &,const Policy & pol)
```

AST с фрагментами · строки 54–85

```
56 Операция — static_assert(std::numeric_limits<T>::is_specialized, "Type T must be specialized.");
57 Операция — static_assert(std::numeric_limits<T>::radix != 2, "Type T must be specialized.");
58 Объявляет — BOOST_MATH_STD_USING int expon;
60 Объявляет — static const char* function = "ulp<%1%>(%1%)";
62 Объявляет — int fpclass = (boost::math::fpclassify)(val);
64 Если (fpclass == FP_NAN)
66   Возвращает policies::raise_domain_error<T>( function, "Argument must be finite, but got %1%", val, pol)
70 Иначе
70   Если ((fpclass == FP_INFINITE) || (fabs(val) >= tools::max_value<T>()))
72     Возвращает (val < 0 ? -1 : 1) * policies::raise_overflow_error<T>(function, nullptr, pol)
74   Иначе
74     Если (fpclass == FP_ZERO)
75       Возвращает detail::get_smallest_value<T>()
80 Записывает в expon значение 1 + ilogb(fabs(val))
81 Объявляет — T diff = scalbn(T(1), expon - std::numeric_limits<T>::digits);
82 Если (diff == 0)
83   Записывает в diff значение detail::get_smallest_value<T>()
84 Возвращает diff
```

<a id="sym-1691169"></a>

## boost::math::ulp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/ulp.hpp, строка 90 · function

```
tools::promote_args<T>::type boost::math::ulp(const T & val,const Policy & pol)
```

AST · строки 90–94

```
92 Операция — typedef typename tools::promote_args<T>::type result_type;
93 Возвращает detail::ulp_imp(static_cast<result_type>(val), std::integral_constant<bool, !std::numeric_limits<result_type>::is_specialized || (std::numeric_limits<result_type>::radix == 2)>(), pol)
```

<a id="sym-1691170"></a>

## boost::math::ulp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/ulp.hpp, строка 97 · function

```
tools::promote_args<T>::type boost::math::ulp(const T & val)
```

AST · строки 97–100

```
99 Возвращает ulp(val, policies::policy<>())
```

<a id="sym-1691171"></a>

## boost::math::detail::zeta_polynomial_series

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/zeta.hpp, строка 144 · function

```
T boost::math::detail::zeta_polynomial_series(T s,T sc,Policy const &)
```

AST с фрагментами · строки 144–174

```
153 Объявляет — BOOST_MATH_STD_USING int n = itrunc(T(log(boost::math::tools::epsilon<T>()) / -2));
155 Объявляет — T sum = 0;
156 Объявляет — T two_n = ldexp(T(1), n);
157 Объявляет — int ej_sign = 1;
158 Цикл — for(int j = 0; j < n; ++j)
160   Обновляет sum операцией += с ej_sign * -two_n / pow(T(j + 1), s)
161   Записывает в ej_sign значение -ej_sign
163 Объявляет — T ej_sum = 1;
164 Объявляет — T ej_term = 1;
165 Цикл — for(int j = n; j <= 2 * n - 1; ++j)
167   Обновляет sum операцией += с ej_sign * (ej_sum - two_n) / pow(T(j + 1), s)
168   Записывает в ej_sign значение -ej_sign
169   Обновляет ej_term операцией *= с 2 * n - j
170   Обновляет ej_term операцией /= с j - n + 1
171   Обновляет ej_sum операцией += с ej_term
173 Возвращает -sum / (two_n * (-powm1(T(2), sc)))
```

<a id="sym-1691172"></a>

## boost::math::detail::zeta_imp_prec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/zeta.hpp, строка 177 · function

```
T boost::math::detail::zeta_imp_prec(T s,T sc,const Policy & pol,const std::integral_constant<int,0> &)
```

AST с фрагментами · строки 177–199

```
179 Объявляет — BOOST_MATH_STD_USING T result;
181 Если (s >= policies::digits<T, Policy>())
182   Возвращает 1
183 Записывает в result значение zeta_polynomial_series(s, sc, pol)
184 Ветка препроцессора — #if 0
193   Если (s > -log(tools::epsilon<T>()) / 4.5)
194     Записывает в result значение detail::zeta_series2_imp(s, pol)
195   Иначе
196     Записывает в result значение detail::zeta_series_imp(s, sc, pol)
198 Возвращает result
```

<a id="sym-1691173"></a>

## boost::math::detail::zeta_imp_prec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/zeta.hpp, строка 202 · function

```
T boost::math::detail::zeta_imp_prec(T s,T sc,const Policy &,const std::integral_constant<int,53> &)
```

AST с фрагментами · строки 202–373

```
204 Объявляет — BOOST_MATH_STD_USING T result;
206 Если (s < 1)
212   Объявляет — static const T P[6] = { static_cast<T>(0.24339294433593750202L), static_cast<T>(-0.49092470516353571651L), static_cast<T>(0.0557616214776046784287L), static_cast<T>(-0.00320912498879085894856L), static_cast<T>(0.000451534528645796438704L), static_cast<T>(-0.933241270357061460782e-5L), };
220   Объявляет — static const T Q[6] = { static_cast<T>(1L), static_cast<T>(-0.279960334310344432495L), static_cast<T>(0.0419676223309986037706L), static_cast<T>(-0.00413421406552171059003L), static_cast<T>(0.00024978985622317935355L), static_cast<T>(-0.101855788418564031874e-4L), };
228   Записывает в result значение tools::evaluate_polynomial(P, sc) / tools::evaluate_polynomial(Q, sc)
229   Обновляет result операцией -= с 1.2433929443359375F
230   Обновляет result операцией += с (sc)
231   Обновляет result операцией /= с (sc)
233 Иначе
233   Если (s <= 2)
237     Объявляет — static const T P[6] = { static_cast<T>(0.577215664901532860516L), static_cast<T>(0.243210646940107164097L), static_cast<T>(0.0417364673988216497593L), static_cast<T>(0.00390252087072843288378L), static_cast<T>(0.000249606367151877175456L), static_cast<T>(0.110108440976732897969e-4L), };
245     Объявляет — static const T Q[6] = { static_cast<T>(1.0), static_cast<T>(0.295201277126631761737L), static_cast<T>(0.043460910607305495864L), static_cast<T>(0.00434930582085826330659L), static_cast<T>(0.000255784226140488490982L), static_cast<T>(0.10991819782396112081e-4L), };
253     Записывает в result значение tools::evaluate_polynomial(P, T(-sc)) / tools::evaluate_polynomial(Q, T(-sc))
254     Обновляет result операцией += с 1 / (-sc)
256   Иначе
256     Если (s <= 4)
260       Объявляет — static const float Y = 0.6986598968505859375;
261       Объявляет — static const T P[6] = { static_cast<T>(-0.0537258300023595030676L), static_cast<T>(0.0445163473292365591906L), static_cast<T>(0.0128677673534519952905L), static_cast<T>(0.00097541770457391752726L), static_cast<T>(0.769875101573654070925e-4L), static_cast<T>(0.328032510000383084155e-5L), };
269       Объявляет — static const T Q[7] = { 1.0f, static_cast<T>(0.33383194553034051422L), static_cast<T>(0.0487798431291407621462L), static_cast<T>(0.00479039708573558490716L), static_cast<T>(0.000270776703956336357707L), static_cast<T>(0.106951867532057341359e-4L), static_cast<T>(0.236276623974978646399e-7L), };
278       Записывает в result значение tools::evaluate_polynomial(P, T(s - 2)) / tools::evaluate_polynomial(Q, T(s - 2))
279       Обновляет result операцией += с Y + 1 / (-sc)
281     Иначе
281       Если (s <= 7)
287         Объявляет — static const T P[6] = { static_cast<T>(-2.49710190602259410021L), static_cast<T>(-2.60013301809475665334L), static_cast<T>(-0.939260435377109939261L), static_cast<T>(-0.138448617995741530935L), static_cast<T>(-0.00701721240549802377623L), static_cast<T>(-0.229257310594893932383e-4L), };
295         Объявляет — static const T Q[9] = { 1.0f, static_cast<T>(0.706039025937745133628L), static_cast<T>(0.15739599649558626358L), static_cast<T>(0.0106117950976845084417L), static_cast<T>(-0.36910273311764618902e-4L), static_cast<T>(0.493409563927590008943e-5L), static_cast<T>(-0.234055487025287216506e-6L), static_cast<T>(0.718833729365459760664e-8L), static_cast<T>(-0.1129200113474947419e-9L), };
306         Записывает в result значение tools::evaluate_polynomial(P, T(s - 4)) / tools::evaluate_polynomial(Q, T(s - 4))
307         Записывает в result значение 1 + exp(result)
309       Иначе
309         Если (s < 15)
314           Объявляет — static const T P[7] = { static_cast<T>(-4.78558028495135619286L), static_cast<T>(-1.89197364881972536382L), static_cast<T>(-0.211407134874412820099L), static_cast<T>(-0.000189204758260076688518L), static_cast<T>(0.00115140923889178742086L), static_cast<T>(0.639949204213164496988e-4L), static_cast<T>(0.139348932445324888343e-5L), };
323           Объявляет — static const T Q[9] = { 1.0f, static_cast<T>(0.244345337378188557777L), static_cast<T>(0.00873370754492288653669L), static_cast<T>(-0.00117592765334434471562L), static_cast<T>(-0.743743682899933180415e-4L), static_cast<T>(-0.21750464515767984778e-5L), static_cast<T>(0.471001264003076486547e-8L), static_cast<T>(-0.833378440625385520576e-10L), static_cast<T>(0.699841545204845636531e-12L), };
334           Записывает в result значение tools::evaluate_polynomial(P, T(s - 7)) / tools::evaluate_polynomial(Q, T(s - 7))
335           Записывает в result значение 1 + exp(result)
337         Иначе
337           Если (s < 36)
341             Объявляет — static const T P[8] = { static_cast<T>(-10.3948950573308896825L), static_cast<T>(-2.85827219671106697179L), static_cast<T>(-0.347728266539245787271L), static_cast<T>(-0.0251156064655346341766L), static_cast<T>(-0.00119459173416968685689L), static_cast<T>(-0.382529323507967522614e-4L), static_cast<T>(-0.785523633796723466968e-6L), static_cast<T>(-0.821465709095465524192e-8L), };
351             Объявляет — static const T Q[10] = { 1.0f, static_cast<T>(0.208196333572671890965L), static_cast<T>(0.0195687657317205033485L), static_cast<T>(0.00111079638102485921877L), static_cast<T>(0.408507746266039256231e-4L), static_cast<T>(0.955561123065693483991e-6L), static_cast<T>(0.118507153474022900583e-7L), static_cast<T>(0.222609483627352615142e-14L), };
361             Записывает в result значение tools::evaluate_polynomial(P, T(s - 15)) / tools::evaluate_polynomial(Q, T(s - 15))
362             Записывает в result значение 1 + exp(result)
364           Иначе
364             Если (s < 56)
366               Записывает в result значение 1 + pow(T(2), -s)
368             Иначе
370               Записывает в result значение 1
372 Возвращает result
```

<a id="sym-1691174"></a>

## boost::math::detail::zeta_imp_prec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/zeta.hpp, строка 376 · function

```
T boost::math::detail::zeta_imp_prec(T s,T sc,const Policy &,const std::integral_constant<int,64> &)
```

AST с фрагментами · строки 376–556

```
378 Объявляет — BOOST_MATH_STD_USING T result;
380 Если (s < 1)
386   Объявляет — static const T P[6] = { BOOST_MATH_BIG_CONSTANT(T, 64, 0.243392944335937499969), BOOST_MATH_BIG_CONSTANT(T, 64, -0.496837806864865688082), BOOST_MATH_BIG_CONSTANT(T, 64, 0.0680008039723709987107), BOOST_MATH_BIG_CONSTANT(T, 64, -0.00511620413006619942112), BOOST_MATH_BIG_CONSTANT(T, 64, 0.000455369899250053003335), BOOST_MATH_BIG_CONSTANT(T, 64, -0.279496685273033761927e-4), };
394   Объявляет — static const T Q[7] = { BOOST_MATH_BIG_CONSTANT(T, 64, 1.0), BOOST_MATH_BIG_CONSTANT(T, 64, -0.30425480068225790522), BOOST_MATH_BIG_CONSTANT(T, 64, 0.050052748580371598736), BOOST_MATH_BIG_CONSTANT(T, 64, -0.00519355671064700627862), BOOST_MATH_BIG_CONSTANT(T, 64, 0.000360623385771198350257), BOOST_MATH_BIG_CONSTANT(T, 64, -0.159600883054550987633e-4), BOOST_MATH_BIG_CONSTANT(T, 64, 0.339770279812410586032e-6), };
403   Записывает в result значение tools::evaluate_polynomial(P, sc) / tools::evaluate_polynomial(Q, sc)
404   Обновляет result операцией -= с 1.2433929443359375F
405   Обновляет result операцией += с (sc)
406   Обновляет result операцией /= с (sc)
408 Иначе
408   Если (s <= 2)
414     Объявляет — static const T P[6] = { BOOST_MATH_BIG_CONSTANT(T, 64, 0.577215664901532860605), BOOST_MATH_BIG_CONSTANT(T, 64, 0.222537368917162139445), BOOST_MATH_BIG_CONSTANT(T, 64, 0.0356286324033215682729), BOOST_MATH_BIG_CONSTANT(T, 64, 0.00304465292366350081446), BOOST_MATH_BIG_CONSTANT(T, 64, 0.000178102511649069421904), BOOST_MATH_BIG_CONSTANT(T, 64, 0.700867470265983665042e-5), };
422     Объявляет — static const T Q[7] = { BOOST_MATH_BIG_CONSTANT(T, 64, 1.0), BOOST_MATH_BIG_CONSTANT(T, 64, 0.259385759149531030085), BOOST_MATH_BIG_CONSTANT(T, 64, 0.0373974962106091316854), BOOST_MATH_BIG_CONSTANT(T, 64, 0.00332735159183332820617), BOOST_MATH_BIG_CONSTANT(T, 64, 0.000188690420706998606469), BOOST_MATH_BIG_CONSTANT(T, 64, 0.635994377921861930071e-5), BOOST_MATH_BIG_CONSTANT(T, 64, 0.226583954978371199405e-7), };
431     Записывает в result значение tools::evaluate_polynomial(P, T(-sc)) / tools::evaluate_polynomial(Q, T(-sc))
432     Обновляет result операцией += с 1 / (-sc)
434   Иначе
434     Если (s <= 4)
438       Объявляет — static const float Y = 0.6986598968505859375;
439       Объявляет — static const T P[7] = { BOOST_MATH_BIG_CONSTANT(T, 64, -0.053725830002359501027), BOOST_MATH_BIG_CONSTANT(T, 64, 0.0470551187571475844778), BOOST_MATH_BIG_CONSTANT(T, 64, 0.0101339410415759517471), BOOST_MATH_BIG_CONSTANT(T, 64, 0.00100240326666092854528), BOOST_MATH_BIG_CONSTANT(T, 64, 0.685027119098122814867e-4), BOOST_MATH_BIG_CONSTANT(T, 64, 0.390972820219765942117e-5), BOOST_MATH_BIG_CONSTANT(T, 64, 0.540319769113543934483e-7), };
448       Объявляет — static const T Q[8] = { BOOST_MATH_BIG_CONSTANT(T, 64, 1.0), BOOST_MATH_BIG_CONSTANT(T, 64, 0.286577739726542730421), BOOST_MATH_BIG_CONSTANT(T, 64, 0.0447355811517733225843), BOOST_MATH_BIG_CONSTANT(T, 64, 0.00430125107610252363302), BOOST_MATH_BIG_CONSTANT(T, 64, 0.000284956969089786662045), BOOST_MATH_BIG_CONSTANT(T, 64, 0.116188101609848411329e-4), BOOST_MATH_BIG_CONSTANT(T, 64, 0.278090318191657278204e-6), BOOST_MATH_BIG_CONSTANT(T, 64, -0.19683620233222028478e-8), };
458       Записывает в result значение tools::evaluate_polynomial(P, T(s - 2)) / tools::evaluate_polynomial(Q, T(s - 2))
459       Обновляет result операцией += с Y + 1 / (-sc)
461     Иначе
461       Если (s <= 7)
464         Объявляет — static const T P[8] = { BOOST_MATH_BIG_CONSTANT(T, 64, -2.49710190602259407065), BOOST_MATH_BIG_CONSTANT(T, 64, -3.36664913245960625334), BOOST_MATH_BIG_CONSTANT(T, 64, -1.77180020623777595452), BOOST_MATH_BIG_CONSTANT(T, 64, -0.464717885249654313933), BOOST_MATH_BIG_CONSTANT(T, 64, -0.0643694921293579472583), BOOST_MATH_BIG_CONSTANT(T, 64, -0.00464265386202805715487), BOOST_MATH_BIG_CONSTANT(T, 64, -0.000165556579779704340166), BOOST_MATH_BIG_CONSTANT(T, 64, -0.252884970740994069582e-5), };
474         Объявляет — static const T Q[9] = { BOOST_MATH_BIG_CONSTANT(T, 64, 1.0), BOOST_MATH_BIG_CONSTANT(T, 64, 1.01300131390690459085), BOOST_MATH_BIG_CONSTANT(T, 64, 0.387898115758643503827), BOOST_MATH_BIG_CONSTANT(T, 64, 0.0695071490045701135188), BOOST_MATH_BIG_CONSTANT(T, 64, 0.00586908595251442839291), BOOST_MATH_BIG_CONSTANT(T, 64, 0.000217752974064612188616), BOOST_MATH_BIG_CONSTANT(T, 64, 0.397626583349419011731e-5), BOOST_MATH_BIG_CONSTANT(T, 64, -0.927884739284359700764e-8), BOOST_MATH_BIG_CONSTANT(T, 64, 0.119810501805618894381e-9), };
485         Записывает в result значение tools::evaluate_polynomial(P, T(s - 4)) / tools::evaluate_polynomial(Q, T(s - 4))
486         Записывает в result значение 1 + exp(result)
488       Иначе
488         Если (s < 15)
492           Объявляет — static const T P[9] = { BOOST_MATH_BIG_CONSTANT(T, 64, -4.78558028495135548083), BOOST_MATH_BIG_CONSTANT(T, 64, -3.23873322238609358947), BOOST_MATH_BIG_CONSTANT(T, 64, -0.892338582881021799922), BOOST_MATH_BIG_CONSTANT(T, 64, -0.131326296217965913809), BOOST_MATH_BIG_CONSTANT(T, 64, -0.0115651591773783712996), BOOST_MATH_BIG_CONSTANT(T, 64, -0.000657728968362695775205), BOOST_MATH_BIG_CONSTANT(T, 64, -0.252051328129449973047e-4), BOOST_MATH_BIG_CONSTANT(T, 64, -0.626503445372641798925e-6), BOOST_MATH_BIG_CONSTANT(T, 64, -0.815696314790853893484e-8), };
503           Объявляет — static const T Q[9] = { BOOST_MATH_BIG_CONSTANT(T, 64, 1.0), BOOST_MATH_BIG_CONSTANT(T, 64, 0.525765665400123515036), BOOST_MATH_BIG_CONSTANT(T, 64, 0.10852641753657122787), BOOST_MATH_BIG_CONSTANT(T, 64, 0.0115669945375362045249), BOOST_MATH_BIG_CONSTANT(T, 64, 0.000732896513858274091966), BOOST_MATH_BIG_CONSTANT(T, 64, 0.30683952282420248448e-4), BOOST_MATH_BIG_CONSTANT(T, 64, 0.819649214609633126119e-6), BOOST_MATH_BIG_CONSTANT(T, 64, 0.117957556472335968146e-7), BOOST_MATH_BIG_CONSTANT(T, 64, -0.193432300973017671137e-12), };
514           Записывает в result значение tools::evaluate_polynomial(P, T(s - 7)) / tools::evaluate_polynomial(Q, T(s - 7))
515           Записывает в result значение 1 + exp(result)
517         Иначе
517           Если (s < 42)
521             Объявляет — static const T P[9] = { BOOST_MATH_BIG_CONSTANT(T, 64, -10.3948950573308861781), BOOST_MATH_BIG_CONSTANT(T, 64, -2.82646012777913950108), BOOST_MATH_BIG_CONSTANT(T, 64, -0.342144362739570333665), BOOST_MATH_BIG_CONSTANT(T, 64, -0.0249285145498722647472), BOOST_MATH_BIG_CONSTANT(T, 64, -0.00122493108848097114118), BOOST_MATH_BIG_CONSTANT(T, 64, -0.423055371192592850196e-4), BOOST_MATH_BIG_CONSTANT(T, 64, -0.1025215577185967488e-5), BOOST_MATH_BIG_CONSTANT(T, 64, -0.165096762663509467061e-7), BOOST_MATH_BIG_CONSTANT(T, 64, -0.145392555873022044329e-9), };
532             Объявляет — static const T Q[10] = { BOOST_MATH_BIG_CONSTANT(T, 64, 1.0), BOOST_MATH_BIG_CONSTANT(T, 64, 0.205135978585281988052), BOOST_MATH_BIG_CONSTANT(T, 64, 0.0192359357875879453602), BOOST_MATH_BIG_CONSTANT(T, 64, 0.00111496452029715514119), BOOST_MATH_BIG_CONSTANT(T, 64, 0.434928449016693986857e-4), BOOST_MATH_BIG_CONSTANT(T, 64, 0.116911068726610725891e-5), BOOST_MATH_BIG_CONSTANT(T, 64, 0.206704342290235237475e-7), BOOST_MATH_BIG_CONSTANT(T, 64, 0.209772836100827647474e-9), BOOST_MATH_BIG_CONSTANT(T, 64, -0.939798249922234703384e-16), BOOST_MATH_BIG_CONSTANT(T, 64, 0.264584017421245080294e-18), };
544             Записывает в result значение tools::evaluate_polynomial(P, T(s - 15)) / tools::evaluate_polynomial(Q, T(s - 15))
545             Записывает в result значение 1 + exp(result)
547           Иначе
547             Если (s < 63)
549               Записывает в result значение 1 + pow(T(2), -s)
551             Иначе
553               Записывает в result значение 1
555 Возвращает result
```

<a id="sym-1691175"></a>

## boost::math::detail::zeta_imp_prec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/zeta.hpp, строка 559 · function

```
T boost::math::detail::zeta_imp_prec(T s,T sc,const Policy &,const std::integral_constant<int,113> &)
```

AST с фрагментами · строки 559–877

```
561 Объявляет — BOOST_MATH_STD_USING T result;
563 Если (s < 1)
570   Объявляет — static const T P[10] = { BOOST_MATH_BIG_CONSTANT(T, 113, -1.0), BOOST_MATH_BIG_CONSTANT(T, 113, -0.0353008629988648122808504280990313668), BOOST_MATH_BIG_CONSTANT(T, 113, 0.0107795651204927743049369868548706909), BOOST_MATH_BIG_CONSTANT(T, 113, 0.000523961870530500751114866884685172975), BOOST_MATH_BIG_CONSTANT(T, 113, -0.661805838304910731947595897966487515e-4), BOOST_MATH_BIG_CONSTANT(T, 113, -0.658932670403818558510656304189164638e-5), BOOST_MATH_BIG_CONSTANT(T, 113, -0.103437265642266106533814021041010453e-6), BOOST_MATH_BIG_CONSTANT(T, 113, 0.116818787212666457105375746642927737e-7), BOOST_MATH_BIG_CONSTANT(T, 113, 0.660690993901506912123512551294239036e-9), BOOST_MATH_BIG_CONSTANT(T, 113, 0.113103113698388531428914333768142527e-10), };
582   Объявляет — static const T Q[11] = { BOOST_MATH_BIG_CONSTANT(T, 113, 1.0), BOOST_MATH_BIG_CONSTANT(T, 113, -0.387483472099602327112637481818565459), BOOST_MATH_BIG_CONSTANT(T, 113, 0.0802265315091063135271497708694776875), BOOST_MATH_BIG_CONSTANT(T, 113, -0.0110727276164171919280036408995078164), BOOST_MATH_BIG_CONSTANT(T, 113, 0.00112552716946286252000434849173787243), BOOST_MATH_BIG_CONSTANT(T, 113, -0.874554160748626916455655180296834352e-4), BOOST_MATH_BIG_CONSTANT(T, 113, 0.530097847491828379568636739662278322e-5), BOOST_MATH_BIG_CONSTANT(T, 113, -0.248461553590496154705565904497247452e-6), BOOST_MATH_BIG_CONSTANT(T, 113, 0.881834921354014787309644951507523899e-8), BOOST_MATH_BIG_CONSTANT(T, 113, -0.217062446168217797598596496310953025e-9), BOOST_MATH_BIG_CONSTANT(T, 113, 0.315823200002384492377987848307151168e-11), };
595   Записывает в result значение tools::evaluate_polynomial(P, sc) / tools::evaluate_polynomial(Q, sc)
596   Обновляет result операцией += с (sc)
597   Обновляет result операцией /= с (sc)
599 Иначе
599   Если (s <= 2)
604     Объявляет — static const T P[10] = { BOOST_MATH_BIG_CONSTANT(T, 113, 0.577215664901532860606512090082402431), BOOST_MATH_BIG_CONSTANT(T, 113, 0.255597968739771510415479842335906308), BOOST_MATH_BIG_CONSTANT(T, 113, 0.0494056503552807274142218876983542205), BOOST_MATH_BIG_CONSTANT(T, 113, 0.00551372778611700965268920983472292325), BOOST_MATH_BIG_CONSTANT(T, 113, 0.00043667616723970574871427830895192731), BOOST_MATH_BIG_CONSTANT(T, 113, 0.268562259154821957743669387915239528e-4), BOOST_MATH_BIG_CONSTANT(T, 113, 0.109249633923016310141743084480436612e-5), BOOST_MATH_BIG_CONSTANT(T, 113, 0.273895554345300227466534378753023924e-7), BOOST_MATH_BIG_CONSTANT(T, 113, 0.583103205551702720149237384027795038e-9), BOOST_MATH_BIG_CONSTANT(T, 113, -0.835774625259919268768735944711219256e-11), };
616     Объявляет — static const T Q[11] = { BOOST_MATH_BIG_CONSTANT(T, 113, 1.0), BOOST_MATH_BIG_CONSTANT(T, 113, 0.316661751179735502065583176348292881), BOOST_MATH_BIG_CONSTANT(T, 113, 0.0540401806533507064453851182728635272), BOOST_MATH_BIG_CONSTANT(T, 113, 0.00598621274107420237785899476374043797), BOOST_MATH_BIG_CONSTANT(T, 113, 0.000474907812321704156213038740142079615), BOOST_MATH_BIG_CONSTANT(T, 113, 0.272125421722314389581695715835862418e-4), BOOST_MATH_BIG_CONSTANT(T, 113, 0.112649552156479800925522445229212933e-5), BOOST_MATH_BIG_CONSTANT(T, 113, 0.301838975502992622733000078063330461e-7), BOOST_MATH_BIG_CONSTANT(T, 113, 0.422960728687211282539769943184270106e-9), BOOST_MATH_BIG_CONSTANT(T, 113, -0.377105263588822468076813329270698909e-11), BOOST_MATH_BIG_CONSTANT(T, 113, -0.581926559304525152432462127383600681e-13), };
629     Записывает в result значение tools::evaluate_polynomial(P, T(-sc)) / tools::evaluate_polynomial(Q, T(-sc))
630     Обновляет result операцией += с 1 / (-sc)
632   Иначе
632     Если (s <= 4)
638       Объявляет — static const float Y = 0.6986598968505859375;
639       Объявляет — static const T P[11] = { BOOST_MATH_BIG_CONSTANT(T, 113, -0.0537258300023595010275848333539748089), BOOST_MATH_BIG_CONSTANT(T, 113, 0.0429086930802630159457448174466342553), BOOST_MATH_BIG_CONSTANT(T, 113, 0.0136148228754303412510213395034056857), BOOST_MATH_BIG_CONSTANT(T, 113, 0.00190231601036042925183751238033763915), BOOST_MATH_BIG_CONSTANT(T, 113, 0.000186880390916311438818302549192456581), BOOST_MATH_BIG_CONSTANT(T, 113, 0.145347370745893262394287982691323657e-4), BOOST_MATH_BIG_CONSTANT(T, 113, 0.805843276446813106414036600485884885e-6), BOOST_MATH_BIG_CONSTANT(T, 113, 0.340818159286739137503297172091882574e-7), BOOST_MATH_BIG_CONSTANT(T, 113, 0.115762357488748996526167305116837246e-8), BOOST_MATH_BIG_CONSTANT(T, 113, 0.231904754577648077579913403645767214e-10), BOOST_MATH_BIG_CONSTANT(T, 113, 0.340169592866058506675897646629036044e-12), };
652       Объявляет — static const T Q[12] = { BOOST_MATH_BIG_CONSTANT(T, 113, 1.0), BOOST_MATH_BIG_CONSTANT(T, 113, 0.363755247765087100018556983050520554), BOOST_MATH_BIG_CONSTANT(T, 113, 0.0696581979014242539385695131258321598), BOOST_MATH_BIG_CONSTANT(T, 113, 0.00882208914484611029571547753782014817), BOOST_MATH_BIG_CONSTANT(T, 113, 0.000815405623261946661762236085660996718), BOOST_MATH_BIG_CONSTANT(T, 113, 0.571366167062457197282642344940445452e-4), BOOST_MATH_BIG_CONSTANT(T, 113, 0.309278269271853502353954062051797838e-5), BOOST_MATH_BIG_CONSTANT(T, 113, 0.12822982083479010834070516053794262e-6), BOOST_MATH_BIG_CONSTANT(T, 113, 0.397876357325018976733953479182110033e-8), BOOST_MATH_BIG_CONSTANT(T, 113, 0.8484432107648683277598472295289279e-10), BOOST_MATH_BIG_CONSTANT(T, 113, 0.105677416606909614301995218444080615e-11), BOOST_MATH_BIG_CONSTANT(T, 113, 0.547223964564003701979951154093005354e-15), };
666       Записывает в result значение tools::evaluate_polynomial(P, T(s - 2)) / tools::evaluate_polynomial(Q, T(s - 2))
667       Обновляет result операцией += с Y + 1 / (-sc)
669     Иначе
669       Если (s <= 6)
674         Объявляет — static const T Y = 3.28348541259765625F;
676         Объявляет — static const T P[13] = { BOOST_MATH_BIG_CONSTANT(T, 113, 0.786383506575062179339611614117697622), BOOST_MATH_BIG_CONSTANT(T, 113, 0.495766593395271370974685959652073976), BOOST_MATH_BIG_CONSTANT(T, 113, -0.409116737851754766422360889037532228), BOOST_MATH_BIG_CONSTANT(T, 113, -0.57340744006238263817895456842655987), BOOST_MATH_BIG_CONSTANT(T, 113, -0.280479899797421910694892949057963111), BOOST_MATH_BIG_CONSTANT(T, 113, -0.0753148409447590257157585696212649869), BOOST_MATH_BIG_CONSTANT(T, 113, -0.0122934003684672788499099362823748632), BOOST_MATH_BIG_CONSTANT(T, 113, -0.00126148398446193639247961370266962927), BOOST_MATH_BIG_CONSTANT(T, 113, -0.828465038179772939844657040917364896e-4), BOOST_MATH_BIG_CONSTANT(T, 113, -0.361008916706050977143208468690645684e-5), BOOST_MATH_BIG_CONSTANT(T, 113, -0.109879825497910544424797771195928112e-6), BOOST_MATH_BIG_CONSTANT(T, 113, -0.214539416789686920918063075528797059e-8), BOOST_MATH_BIG_CONSTANT(T, 113, -0.15090220092460596872172844424267351e-10), };
691         Объявляет — static const T Q[14] = { BOOST_MATH_BIG_CONSTANT(T, 113, 1.0), BOOST_MATH_BIG_CONSTANT(T, 113, 1.69490865837142338462982225731926485), BOOST_MATH_BIG_CONSTANT(T, 113, 1.22697696630994080733321401255942464), BOOST_MATH_BIG_CONSTANT(T, 113, 0.495409420862526540074366618006341533), BOOST_MATH_BIG_CONSTANT(T, 113, 0.122368084916843823462872905024259633), BOOST_MATH_BIG_CONSTANT(T, 113, 0.0191412993625268971656513890888208623), BOOST_MATH_BIG_CONSTANT(T, 113, 0.00191401538628980617753082598351559642), BOOST_MATH_BIG_CONSTANT(T, 113, 0.000123318142456272424148930280876444459), BOOST_MATH_BIG_CONSTANT(T, 113, 0.531945488232526067889835342277595709e-5), BOOST_MATH_BIG_CONSTANT(T, 113, 0.161843184071894368337068779669116236e-6), BOOST_MATH_BIG_CONSTANT(T, 113, 0.305796079600152506743828859577462778e-8), BOOST_MATH_BIG_CONSTANT(T, 113, 0.233582592298450202680170811044408894e-10), BOOST_MATH_BIG_CONSTANT(T, 113, -0.275363878344548055574209713637734269e-13), BOOST_MATH_BIG_CONSTANT(T, 113, 0.221564186807357535475441900517843892e-15), };
707         Записывает в result значение tools::evaluate_polynomial(P, T(s - 4)) / tools::evaluate_polynomial(Q, T(s - 4))
708         Обновляет result операцией -= с Y
709         Записывает в result значение 1 + exp(result)
711       Иначе
711         Если (s < 10)
716           Объявляет — static const T P[13] = { BOOST_MATH_BIG_CONSTANT(T, 113, -4.0545627381873738086704293881227365), BOOST_MATH_BIG_CONSTANT(T, 113, -4.70088348734699134347906176097717782), BOOST_MATH_BIG_CONSTANT(T, 113, -2.36921550900925512951976617607678789), BOOST_MATH_BIG_CONSTANT(T, 113, -0.684322583796369508367726293719322866), BOOST_MATH_BIG_CONSTANT(T, 113, -0.126026534540165129870721937592996324), BOOST_MATH_BIG_CONSTANT(T, 113, -0.015636903921778316147260572008619549), BOOST_MATH_BIG_CONSTANT(T, 113, -0.00135442294754728549644376325814460807), BOOST_MATH_BIG_CONSTANT(T, 113, -0.842793965853572134365031384646117061e-4), BOOST_MATH_BIG_CONSTANT(T, 113, -0.385602133791111663372015460784978351e-5), BOOST_MATH_BIG_CONSTANT(T, 113, -0.130458500394692067189883214401478539e-6), BOOST_MATH_BIG_CONSTANT(T, 113, -0.315861074947230418778143153383660035e-8), BOOST_MATH_BIG_CONSTANT(T, 113, -0.500334720512030826996373077844707164e-10), BOOST_MATH_BIG_CONSTANT(T, 113, -0.420204769185233365849253969097184005e-12), };
731           Объявляет — static const T Q[14] = { BOOST_MATH_BIG_CONSTANT(T, 113, 1.0), BOOST_MATH_BIG_CONSTANT(T, 113, 0.97663511666410096104783358493318814), BOOST_MATH_BIG_CONSTANT(T, 113, 0.40878780231201806504987368939673249), BOOST_MATH_BIG_CONSTANT(T, 113, 0.0963890666609396058945084107597727252), BOOST_MATH_BIG_CONSTANT(T, 113, 0.0142207619090854604824116070866614505), BOOST_MATH_BIG_CONSTANT(T, 113, 0.00139010220902667918476773423995750877), BOOST_MATH_BIG_CONSTANT(T, 113, 0.940669540194694997889636696089994734e-4), BOOST_MATH_BIG_CONSTANT(T, 113, 0.458220848507517004399292480807026602e-5), BOOST_MATH_BIG_CONSTANT(T, 113, 0.16345521617741789012782420625435495e-6), BOOST_MATH_BIG_CONSTANT(T, 113, 0.414007452533083304371566316901024114e-8), BOOST_MATH_BIG_CONSTANT(T, 113, 0.68701473543366328016953742622661377e-10), BOOST_MATH_BIG_CONSTANT(T, 113, 0.603461891080716585087883971886075863e-12), BOOST_MATH_BIG_CONSTANT(T, 113, 0.294670713571839023181857795866134957e-16), BOOST_MATH_BIG_CONSTANT(T, 113, -0.147003914536437243143096875069813451e-18), };
747           Записывает в result значение tools::evaluate_polynomial(P, T(s - 6)) / tools::evaluate_polynomial(Q, T(s - 6))
748           Записывает в result значение 1 + exp(result)
750         Иначе
750           Если (s < 17)
754             Объявляет — static const T P[13] = { BOOST_MATH_BIG_CONSTANT(T, 113, -6.91319491921722925920883787894829678), BOOST_MATH_BIG_CONSTANT(T, 113, -3.65491257639481960248690596951049048), BOOST_MATH_BIG_CONSTANT(T, 113, -0.813557553449954526442644544105257881), BOOST_MATH_BIG_CONSTANT(T, 113, -0.0994317301685870959473658713841138083), BOOST_MATH_BIG_CONSTANT(T, 113, -0.00726896610245676520248617014211734906), BOOST_MATH_BIG_CONSTANT(T, 113, -0.000317253318715075854811266230916762929), BOOST_MATH_BIG_CONSTANT(T, 113, -0.66851422826636750855184211580127133e-5), BOOST_MATH_BIG_CONSTANT(T, 113, 0.879464154730985406003332577806849971e-7), BOOST_MATH_BIG_CONSTANT(T, 113, 0.113838903158254250631678791998294628e-7), BOOST_MATH_BIG_CONSTANT(T, 113, 0.379184410304927316385211327537817583e-9), BOOST_MATH_BIG_CONSTANT(T, 113, 0.612992858643904887150527613446403867e-11), BOOST_MATH_BIG_CONSTANT(T, 113, 0.347873737198164757035457841688594788e-13), BOOST_MATH_BIG_CONSTANT(T, 113, -0.289187187441625868404494665572279364e-15), };
769             Объявляет — static const T Q[14] = { BOOST_MATH_BIG_CONSTANT(T, 113, 1.0), BOOST_MATH_BIG_CONSTANT(T, 113, 0.427310044448071818775721584949868806), BOOST_MATH_BIG_CONSTANT(T, 113, 0.074602514873055756201435421385243062), BOOST_MATH_BIG_CONSTANT(T, 113, 0.00688651562174480772901425121653945942), BOOST_MATH_BIG_CONSTANT(T, 113, 0.000360174847635115036351323894321880445), BOOST_MATH_BIG_CONSTANT(T, 113, 0.973556847713307543918865405758248777e-5), BOOST_MATH_BIG_CONSTANT(T, 113, -0.853455848314516117964634714780874197e-8), BOOST_MATH_BIG_CONSTANT(T, 113, -0.118203513654855112421673192194622826e-7), BOOST_MATH_BIG_CONSTANT(T, 113, -0.462521662511754117095006543363328159e-9), BOOST_MATH_BIG_CONSTANT(T, 113, -0.834212591919475633107355719369463143e-11), BOOST_MATH_BIG_CONSTANT(T, 113, -0.5354594751002702935740220218582929e-13), BOOST_MATH_BIG_CONSTANT(T, 113, 0.406451690742991192964889603000756203e-15), BOOST_MATH_BIG_CONSTANT(T, 113, 0.887948682401000153828241615760146728e-19), BOOST_MATH_BIG_CONSTANT(T, 113, -0.34980761098820347103967203948619072e-21), };
785             Записывает в result значение tools::evaluate_polynomial(P, T(s - 10)) / tools::evaluate_polynomial(Q, T(s - 10))
786             Записывает в result значение 1 + exp(result)
788           Иначе
788             Если (s < 30)
793               Объявляет — static const T P[13] = { BOOST_MATH_BIG_CONSTANT(T, 113, -11.7824798233959252791987402769438322), BOOST_MATH_BIG_CONSTANT(T, 113, -4.36131215284987731928174218354118102), BOOST_MATH_BIG_CONSTANT(T, 113, -0.732260980060982349410898496846972204), BOOST_MATH_BIG_CONSTANT(T, 113, -0.0744985185694913074484248803015717388), BOOST_MATH_BIG_CONSTANT(T, 113, -0.00517228281320594683022294996292250527), BOOST_MATH_BIG_CONSTANT(T, 113, -0.000260897206152101522569969046299309939), BOOST_MATH_BIG_CONSTANT(T, 113, -0.989553462123121764865178453128769948e-5), BOOST_MATH_BIG_CONSTANT(T, 113, -0.286916799741891410827712096608826167e-6), BOOST_MATH_BIG_CONSTANT(T, 113, -0.637262477796046963617949532211619729e-8), BOOST_MATH_BIG_CONSTANT(T, 113, -0.106796831465628373325491288787760494e-9), BOOST_MATH_BIG_CONSTANT(T, 113, -0.129343095511091870860498356205376823e-11), BOOST_MATH_BIG_CONSTANT(T, 113, -0.102397936697965977221267881716672084e-13), BOOST_MATH_BIG_CONSTANT(T, 113, -0.402663128248642002351627980255756363e-16), };
808               Объявляет — static const T Q[14] = { BOOST_MATH_BIG_CONSTANT(T, 113, 1.0), BOOST_MATH_BIG_CONSTANT(T, 113, 0.311288325355705609096155335186466508), BOOST_MATH_BIG_CONSTANT(T, 113, 0.0438318468940415543546769437752132748), BOOST_MATH_BIG_CONSTANT(T, 113, 0.00374396349183199548610264222242269536), BOOST_MATH_BIG_CONSTANT(T, 113, 0.000218707451200585197339671707189281302), BOOST_MATH_BIG_CONSTANT(T, 113, 0.927578767487930747532953583797351219e-5), BOOST_MATH_BIG_CONSTANT(T, 113, 0.294145760625753561951137473484889639e-6), BOOST_MATH_BIG_CONSTANT(T, 113, 0.704618586690874460082739479535985395e-8), BOOST_MATH_BIG_CONSTANT(T, 113, 0.126333332872897336219649130062221257e-9), BOOST_MATH_BIG_CONSTANT(T, 113, 0.16317315713773503718315435769352765e-11), BOOST_MATH_BIG_CONSTANT(T, 113, 0.137846712823719515148344938160275695e-13), BOOST_MATH_BIG_CONSTANT(T, 113, 0.580975420554224366450994232723910583e-16), BOOST_MATH_BIG_CONSTANT(T, 113, -0.291354445847552426900293580511392459e-22), BOOST_MATH_BIG_CONSTANT(T, 113, 0.73614324724785855925025452085443636e-25), };
824               Записывает в result значение tools::evaluate_polynomial(P, T(s - 17)) / tools::evaluate_polynomial(Q, T(s - 17))
825               Записывает в result значение 1 + exp(result)
827             Иначе
827               Если (s < 74)
831                 Объявляет — static const T P[14] = { BOOST_MATH_BIG_CONSTANT(T, 113, -20.7944102007844314586649688802236072), BOOST_MATH_BIG_CONSTANT(T, 113, -4.95759941987499442499908748130192187), BOOST_MATH_BIG_CONSTANT(T, 113, -0.563290752832461751889194629200298688), BOOST_MATH_BIG_CONSTANT(T, 113, -0.0406197001137935911912457120706122877), BOOST_MATH_BIG_CONSTANT(T, 113, -0.0020846534789473022216888863613422293), BOOST_MATH_BIG_CONSTANT(T, 113, -0.808095978462109173749395599401375667e-4), BOOST_MATH_BIG_CONSTANT(T, 113, -0.244706022206249301640890603610060959e-5), BOOST_MATH_BIG_CONSTANT(T, 113, -0.589477682919645930544382616501666572e-7), BOOST_MATH_BIG_CONSTANT(T, 113, -0.113699573675553496343617442433027672e-8), BOOST_MATH_BIG_CONSTANT(T, 113, -0.174767860183598149649901223128011828e-10), BOOST_MATH_BIG_CONSTANT(T, 113, -0.210051620306761367764549971980026474e-12), BOOST_MATH_BIG_CONSTANT(T, 113, -0.189187969537370950337212675466400599e-14), BOOST_MATH_BIG_CONSTANT(T, 113, -0.116313253429564048145641663778121898e-16), BOOST_MATH_BIG_CONSTANT(T, 113, -0.376708747782400769427057630528578187e-19), };
847                 Объявляет — static const T Q[16] = { BOOST_MATH_BIG_CONSTANT(T, 113, 1.0), BOOST_MATH_BIG_CONSTANT(T, 113, 0.205076752981410805177554569784219717), BOOST_MATH_BIG_CONSTANT(T, 113, 0.0202526722696670378999575738524540269), BOOST_MATH_BIG_CONSTANT(T, 113, 0.001278305290005994980069466658219057), BOOST_MATH_BIG_CONSTANT(T, 113, 0.576404779858501791742255670403304787e-4), BOOST_MATH_BIG_CONSTANT(T, 113, 0.196477049872253010859712483984252067e-5), BOOST_MATH_BIG_CONSTANT(T, 113, 0.521863830500876189501054079974475762e-7), BOOST_MATH_BIG_CONSTANT(T, 113, 0.109524209196868135198775445228552059e-8), BOOST_MATH_BIG_CONSTANT(T, 113, 0.181698713448644481083966260949267825e-10), BOOST_MATH_BIG_CONSTANT(T, 113, 0.234793316975091282090312036524695562e-12), BOOST_MATH_BIG_CONSTANT(T, 113, 0.227490441461460571047545264251399048e-14), BOOST_MATH_BIG_CONSTANT(T, 113, 0.151500292036937400913870642638520668e-16), BOOST_MATH_BIG_CONSTANT(T, 113, 0.543475775154780935815530649335936121e-19), BOOST_MATH_BIG_CONSTANT(T, 113, 0.241647013434111434636554455083309352e-28), BOOST_MATH_BIG_CONSTANT(T, 113, -0.557103423021951053707162364713587374e-31), BOOST_MATH_BIG_CONSTANT(T, 113, 0.618708773442584843384712258199645166e-34), };
865                 Записывает в result значение tools::evaluate_polynomial(P, T(s - 30)) / tools::evaluate_polynomial(Q, T(s - 30))
866                 Записывает в result значение 1 + exp(result)
868               Иначе
868                 Если (s < 117)
870                   Записывает в result значение 1 + pow(T(2), -s)
872                 Иначе
874                   Записывает в result значение 1
876 Возвращает result
```

<a id="sym-1691176"></a>

## boost::math::detail::zeta_imp_odd_integer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/zeta.hpp, строка 880 · function

```
T boost::math::detail::zeta_imp_odd_integer(int s,const T &,const Policy &,const std::true_type &)
```

AST · строки 880–886

```
882 Объявляет — static const T results[] = { BOOST_MATH_BIG_CONSTANT(T, 113, 1.2020569031595942853997381615114500), BOOST_MATH_BIG_CONSTANT(T, 113, 1.0369277551433699263313654864570342), BOOST_MATH_BIG_CONSTANT(T, 113, 1.0083492773819228268397975498497968), BOOST_MATH_BIG_CONSTANT(T, 113, 1.0020083928260822144178527692324121), BOOST_MATH_BIG_CONSTANT(T, 113, 1.0004941886041194645587022825264699), BOOST_MATH_BIG_CONSTANT(T, 113, 1.0001227133475784891467518365263574), BOOST_MATH_BIG_CONSTANT(T, 113, 1.0000305882363070204935517285106451), BOOST_MATH_BIG_CONSTANT(T, 113, 1.0000076371976378997622736002935630), BOOST_MATH_BIG_CONSTANT(T, 113, 1.0000019082127165539389256569577951), BOOST_MATH_BIG_CONSTANT(T, 113, 1.0000004769329867878064631167196044), BOOST_MATH_BIG_CONSTANT(T, 113, 1.0000001192199259653110730677887189), BOOST_MATH_BIG_CONSTANT(T, 113, 1.0000000298035035146522801860637051), BOOST_MATH_BIG_CONSTANT(T, 113, 1.0000000074507117898354294919810042), BOOST_MATH_BIG_CONSTANT(T, 113, 1.0000000018626597235130490064039099), BOOST_MATH_BIG_CONSTANT(T, 113, 1.0000000004656629065033784072989233), BOOST_MATH_BIG_CONSTANT(T, 113, 1.0000000001164155017270051977592974), BOOST_MATH_BIG_CONSTANT(T, 113, 1.0000000000291038504449709968692943), BOOST_MATH_BIG_CONSTANT(T, 113, 1.0000000000072759598350574810145209), BOOST_MATH_BIG_CONSTANT(T, 113, 1.0000000000018189896503070659475848), BOOST_MATH_BIG_CONSTANT(T, 113, 1.0000000000004547473783042154026799), BOOST_MATH_BIG_CONSTANT(T, 113, 1.0000000000001136868407680227849349), BOOST_MATH_BIG_CONSTANT(T, 113, 1.0000000000000284217097688930185546), BOOST_MATH_BIG_CONSTANT(T, 113, 1.0000000000000071054273952108527129), BOOST_MATH_BIG_CONSTANT(T, 113, 1.0000000000000017763568435791203275), BOOST_MATH_BIG_CONSTANT(T, 113, 1.0000000000000004440892103143813364), BOOST_MATH_BIG_CONSTANT(T, 113, 1.0000000000000001110223025141066134), BOOST_MATH_BIG_CONSTANT(T, 113, 1.0000000000000000277555756213612417), BOOST_MATH_BIG_CONSTANT(T, 113, 1.0000000000000000069388939045441537), BOOST_MATH_BIG_CONSTANT(T, 113, 1.0000000000000000017347234760475766), BOOST_MATH_BIG_CONSTANT(T, 113, 1.0000000000000000004336808690020650), BOOST_MATH_BIG_CONSTANT(T, 113, 1.0000000000000000001084202172494241), BOOST_MATH_BIG_CONSTANT(T, 113, 1.0000000000000000000271050543122347), BOOST_MATH_BIG_CONSTANT(T, 113, 1.0000000000000000000067762635780452), BOOST_MATH_BIG_CONSTANT(T, 113, 1.0000000000000000000016940658945098), BOOST_MATH_BIG_CONSTANT(T, 113, 1.0000000000000000000004235164736273), BOOST_MATH_BIG_CONSTANT(T, 113, 1.0000000000000000000001058791184068), BOOST_MATH_BIG_CONSTANT(T, 113, 1.0000000000000000000000264697796017), BOOST_MATH_BIG_CONSTANT(T, 113, 1.0000000000000000000000066174449004), BOOST_MATH_BIG_CONSTANT(T, 113, 1.0000000000000000000000016543612251), BOOST_MATH_BIG_CONSTANT(T, 113, 1.0000000000000000000000004135903063), BOOST_MATH_BIG_CONSTANT(T, 113, 1.0000000000000000000000001033975766), BOOST_MATH_BIG_CONSTANT(T, 113, 1.0000000000000000000000000258493941), BOOST_MATH_BIG_CONSTANT(T, 113, 1.0000000000000000000000000064623485), BOOST_MATH_BIG_CONSTANT(T, 113, 1.0000000000000000000000000016155871), BOOST_MATH_BIG_CONSTANT(T, 113, 1.0000000000000000000000000004038968), BOOST_MATH_BIG_CONSTANT(T, 113, 1.0000000000000000000000000001009742), BOOST_MATH_BIG_CONSTANT(T, 113, 1.0000000000000000000000000000252435), BOOST_MATH_BIG_CONSTANT(T, 113, 1.0000000000000000000000000000063109), BOOST_MATH_BIG_CONSTANT(T, 113, 1.0000000000000000000000000000015777), BOOST_MATH_BIG_CONSTANT(T, 113, 1.0000000000000000000000000000003944), BOOST_MATH_BIG_CONSTANT(T, 113, 1.0000000000000000000000000000000986), BOOST_MATH_BIG_CONSTANT(T, 113, 1.0000000000000000000000000000000247), BOOST_MATH_BIG_CONSTANT(T, 113, 1.0000000000000000000000000000000062), BOOST_MATH_BIG_CONSTANT(T, 113, 1.0000000000000000000000000000000015), BOOST_MATH_BIG_CONSTANT(T, 113, 1.0000000000000000000000000000000004), BOOST_MATH_BIG_CONSTANT(T, 113, 1.0000000000000000000000000000000001), };
885 Возвращает s > 113 ? 1 : results[(s - 3) / 2]
```

<a id="sym-1691177"></a>

## boost::math::detail::zeta_imp_odd_integer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/zeta.hpp, строка 889 · function

```
T boost::math::detail::zeta_imp_odd_integer(int s,const T & sc,const Policy & pol,const std::false_type &)
```

AST с фрагментами · строки 889–916

```
891 Ветка препроцессора — #ifdef BOOST_MATH_NO_THREAD_LOCAL_WITH_NON_TRIVIAL_TYPES
892   Операция — static_assert(std::is_trivially_destructible<T>::value, "Your platform does not support thread_local with non-trivial types, last checked with Mingw-x64-8.1, Jan 2021.  Please try a Mingw build with the POSIX threading model, see https://sourceforge.net/p/mingw-w64/bugs/527/");
894 Объявляет — static BOOST_MATH_THREAD_LOCAL bool is_init = false;
895 Объявляет — static BOOST_MATH_THREAD_LOCAL T results[50] = {};
896 Объявляет — static BOOST_MATH_THREAD_LOCAL int digits = tools::digits<T>();
897 Объявляет — int current_digits = tools::digits<T>();
898 Если (digits != current_digits)
901   Записывает в is_init значение false
903 Если (!is_init)
905   Записывает в is_init значение true
906   Записывает в digits значение current_digits
907   Цикл — for(unsigned k = 0; k < sizeof(results) / sizeof(results[0]); ++k)
909     Объявляет — T arg = k * 2 + 3;
910     Объявляет — T c_arg = 1 - arg;
911     Записывает в results[k] значение zeta_polynomial_series(arg, c_arg, pol)
914 Объявляет — unsigned index = (s - 3) / 2;
915 Возвращает index >= sizeof(results) / sizeof(results[0]) ? zeta_polynomial_series(T(s), sc, pol): results[index]
```

<a id="sym-1691178"></a>

## boost::math::detail::zeta_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/zeta.hpp, строка 919 · function

```
T boost::math::detail::zeta_imp(T s,T sc,const Policy & pol,const Tag & tag)
```

AST с фрагментами · строки 919–1011

```
921 Объявляет — BOOST_MATH_STD_USING static const char* function = "boost::math::zeta<%1%>";
923 Если (sc == 0)
924   Возвращает policies::raise_pole_error<T>( function, "Evaluation of zeta function at pole %1%", s, pol)
928 Объявляет — T result;
932 Если (s > policies::digits<T, Policy>())
933   Возвращает 1
937 Если (floor(s) == s)
939   Ветка препроцессора — #ifndef BOOST_MATH_NO_EXCEPTIONS
942     Защищённый блок — try
944       Операция — #endif
945       Объявляет — int v = itrunc(s);
946       Если (v == s)
948         Если (v < 0)
950           Если (((-v) & 1) == 0)
951             Возвращает 0
952           Объявляет — int n = (-v + 1) / 2;
953           Если (n <= (int)boost::math::max_bernoulli_b2n<T>::value)
954             Возвращает T((-v & 1) ? -1 : 1) * boost::math::unchecked_bernoulli_b2n<T>(n) / (1 - v)
956         Иначе
956           Если ((v & 1) == 0)
958             Если (((v / 2) <= (int)boost::math::max_bernoulli_b2n<T>::value) && (v <= (int)boost::math::max_factorial<T>::value))
959               Возвращает T(((v / 2 - 1) & 1) ? -1 : 1) * ldexp(T(1), v - 1) * static_cast<T>(pow(constants::pi<T, Policy>(), T(v))) * boost::math::unchecked_bernoulli_b2n<T>(v / 2) / boost::math::unchecked_factorial<T>(v)
961             Возвращает T(((v / 2 - 1) & 1) ? -1 : 1) * ldexp(T(1), v - 1) * static_cast<T>(pow(constants::pi<T, Policy>(), T(v))) * boost::math::bernoulli_b2n<T>(v / 2) / boost::math::factorial<T>(v, pol)
964           Иначе
965             Возвращает zeta_imp_odd_integer(v, sc, pol, std::integral_constant<bool, (Tag::value <= 113) && Tag::value>())
967       Ветка препроцессора — #ifndef BOOST_MATH_NO_EXCEPTIONS
969       Обработчик исключения — catch(const boost::math::rounding_error&)
970       Обработчик исключения — catch(const std::overflow_error&)
974 Если (fabs(s) < tools::root_epsilon<T>())
976   Записывает в result значение -0.5f - constants::log_root_two_pi<T, Policy>() * s
978 Иначе
978   Если (s < 0)
980     Вызывает std::swap(s, sc)
981     Если (floor(sc/2) == sc/2)
982       Записывает в result значение 0
983     Иначе
985       Если (s > max_factorial<T>::value)
987         Объявляет — T mult = boost::math::sin_pi(0.5f * sc, pol) * 2 * zeta_imp(s, sc, pol, tag);
988         Записывает в result значение boost::math::lgamma(s, pol)
989         Обновляет result операцией -= с s * log(2 * constants::pi<T>())
990         Если (result > tools::log_max_value<T>())
991           Возвращает sign(mult) * policies::raise_overflow_error<T>(function, nullptr, pol)
992         Записывает в result значение exp(result)
993         Если (tools::max_value<T>() / fabs(mult) < result)
994           Возвращает boost::math::sign(mult) * policies::raise_overflow_error<T>(function, nullptr, pol)
995         Обновляет result операцией *= с mult
997       Иначе
999         Записывает в result значение boost::math::sin_pi(0.5f * sc, pol) * 2 * pow(2 * constants::pi<T>(), -s) * boost::math::tgamma(s, pol) * zeta_imp(s, sc, pol, tag)
1006   Иначе
1008     Записывает в result значение zeta_imp_prec(s, sc, pol, tag)
1010 Возвращает result
```

<a id="sym-1691179"></a>

## boost::math::detail::zeta_initializer::init::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/zeta.hpp, строка 1018 · function

```
boost::math::detail::zeta_initializer::init::init()
```

AST · строки 1018–1021

```
1020 Вызывает do_init(tag())
```

<a id="sym-1691180"></a>

## boost::math::detail::zeta_initializer::init::do_init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/zeta.hpp, строка 1022 · function

```
void boost::math::detail::zeta_initializer::init::do_init(const std::integral_constant<int,0> &)
```

AST · строки 1022–1022

```
1022 Вызывает boost::math::zeta(static_cast<T>(5), Policy())
```

<a id="sym-1691181"></a>

## boost::math::detail::zeta_initializer::init::do_init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/zeta.hpp, строка 1023 · function

```
void boost::math::detail::zeta_initializer::init::do_init(const std::integral_constant<int,53> &)
```

AST · строки 1023–1023

```
1023 Вызывает boost::math::zeta(static_cast<T>(5), Policy())
```

<a id="sym-1691182"></a>

## boost::math::detail::zeta_initializer::init::do_init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/zeta.hpp, строка 1024 · function

```
void boost::math::detail::zeta_initializer::init::do_init(const std::integral_constant<int,64> &)
```

AST · строки 1024–1034

```
1026 Вызывает boost::math::zeta(static_cast<T>(0.5), Policy())
1027 Вызывает boost::math::zeta(static_cast<T>(1.5), Policy())
1028 Вызывает boost::math::zeta(static_cast<T>(3.5), Policy())
1029 Вызывает boost::math::zeta(static_cast<T>(6.5), Policy())
1030 Вызывает boost::math::zeta(static_cast<T>(14.5), Policy())
1031 Вызывает boost::math::zeta(static_cast<T>(40.5), Policy())
1033 Вызывает boost::math::zeta(static_cast<T>(5), Policy())
```

<a id="sym-1691183"></a>

## boost::math::detail::zeta_initializer::init::do_init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/zeta.hpp, строка 1035 · function

```
void boost::math::detail::zeta_initializer::init::do_init(const std::integral_constant<int,113> &)
```

AST · строки 1035–1047

```
1037 Вызывает boost::math::zeta(static_cast<T>(0.5), Policy())
1038 Вызывает boost::math::zeta(static_cast<T>(1.5), Policy())
1039 Вызывает boost::math::zeta(static_cast<T>(3.5), Policy())
1040 Вызывает boost::math::zeta(static_cast<T>(5.5), Policy())
1041 Вызывает boost::math::zeta(static_cast<T>(9.5), Policy())
1042 Вызывает boost::math::zeta(static_cast<T>(16.5), Policy())
1043 Вызывает boost::math::zeta(static_cast<T>(25.5), Policy())
1044 Вызывает boost::math::zeta(static_cast<T>(70.5), Policy())
1046 Вызывает boost::math::zeta(static_cast<T>(5), Policy())
```

<a id="sym-1691184"></a>

## boost::math::detail::zeta_initializer::init::force_instantiate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/zeta.hpp, строка 1048 · function

```
void boost::math::detail::zeta_initializer::init::force_instantiate() const
```

AST · строки 1048–1048

```
1048 Пустое тело функции.
```

<a id="sym-1691185"></a>

## boost::math::detail::zeta_initializer::force_instantiate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/zeta.hpp, строка 1051 · function

```
void boost::math::detail::zeta_initializer::force_instantiate()
```

Передаёт управление initializer.force_instantiate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1051–1054

```
1053 Вызывает initializer.force_instantiate()
```

<a id="sym-1691186"></a>

## boost::math::zeta

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/zeta.hpp, строка 1063 · function

```
tools::promote_args<T>::type boost::math::zeta(T s,const Policy &)
```

AST · строки 1063–1088

```
1065 Операция — typedef typename tools::promote_args<T>::type result_type;
1066 Операция — typedef typename policies::evaluation<result_type, Policy>::type value_type;
1067 Операция — typedef typename policies::precision<result_type, Policy>::type precision_type;
1068 Операция — typedef typename policies::normalise< Policy, policies::promote_float<false>, policies::promote_double<false>, policies::discrete_quantile<>, policies::assert_undefined<> >::type forwarding_policy;
1074 Операция — typedef std::integral_constant<int, precision_type::value <= 0 ? 0 : precision_type::value <= 53 ? 53 : precision_type::value <= 64 ? 64 : precision_type::value <= 113 ? 113 : 0 > tag_type;
1081 Вызывает detail::zeta_initializer<value_type, forwarding_policy, tag_type>::force_instantiate()
1083 Возвращает policies::checked_narrowing_cast<result_type, forwarding_policy>(detail::zeta_imp( static_cast<value_type>(s), static_cast<value_type>(1 - static_cast<value_type>(s)), forwarding_policy(), tag_type()), "boost::math::zeta<%1%>(%1%)")
```

<a id="sym-1691187"></a>

## boost::math::zeta

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/special_functions/zeta.hpp, строка 1091 · function

```
tools::promote_args<T>::type boost::math::zeta(T s)
```

AST · строки 1091–1094

```
1093 Возвращает zeta(s, policies::policy<>())
```

<a id="sym-1691188"></a>

## boost::math::statistics::anderson_darling_normality_statistic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/anderson_darling.hpp, строка 19 · function

```
auto boost::math::statistics::anderson_darling_normality_statistic(RandomAccessContainer const & v,typename RandomAccessContainer::value_type mu=std::numeric_limits<typename RandomAccessContainer::value_type>::quiet_NaN (),typename RandomAccessContainer::value_type sd=std::numeric_limits<typename RandomAccessContainer::value_type>::quiet_NaN ())
```

AST · строки 19–109

```
23 Операция — using Real = typename RandomAccessContainer::value_type;
24 Объявляет — using std::log;
25 Объявляет — using std::sqrt;
26 Объявляет — using boost::math::erfc;
28 Если (std::isnan(mu))
29   Записывает в mu значение boost::math::statistics::mean(v)
31 Если (std::isnan(sd))
32   Записывает в sd значение sqrt(boost::math::statistics::sample_variance(v))
35 Операция — typedef boost::math::policies::policy< boost::math::policies::promote_float<false>, boost::math::policies::promote_double<false> > no_promote_policy;
51 Объявляет — Real inv_var_scale = 1/(sd*sqrt(Real(2)));
52 Объявляет — Real s0 = (v[0] - mu)*inv_var_scale;
53 Объявляет — Real erfcs0 = erfc(s0, no_promote_policy());
55 Если (erfcs0 <= 0)
56   Возвращает std::numeric_limits<Real>::infinity()
60 Объявляет — Real left_tail = -1 + log(Real(2));
72 Объявляет — Real sf = (v[v.size()-1] - mu)*inv_var_scale;
78 Объявляет — Real erfcmsf = erfc<Real>(-sf, no_promote_policy());
80 Если (erfcmsf == 0)
81   Возвращает std::numeric_limits<Real>::infinity()
83 Объявляет — Real right_tail = log(2/erfcmsf);
91 Объявляет — Real integrals = 0;
92 Объявляет — int64_t N = v.size();
93 Цикл — for (int64_t i = 0; i < N - 1; ++i)
94   Если (v[i] > v[i+1])
95     Выбрасывает исключение — throw std::domain_error("Input data must be sorted in increasing order v[0] <= v[1] <= . . .  <= v[n-1]");
98   Объявляет — Real k = (i+1)/Real(N);
99   Объявляет — Real s1 = (v[i+1]-mu)*inv_var_scale;
100   Объявляет — Real erfcs1 = erfc<Real>(s1, no_promote_policy());
101   Объявляет — Real term = k*(k*log(erfcs0*(-2 + erfcs1)/(erfcs1*(-2 + erfcs0))) + 2*log(erfcs1/erfcs0));
103   Обновляет integrals операцией += с term
104   Записывает в s0 значение s1
105   Записывает в erfcs0 значение erfcs1
107 Обновляет integrals операцией -= с log(erfcs0)
108 Возвращает v.size()*(left_tail + right_tail + integrals)
```

<a id="sym-1691189"></a>

## boost::math::statistics::detail::means_and_covariance_seq_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/bivariate_statistics.hpp, строка 31 · function

```
ReturnType boost::math::statistics::detail::means_and_covariance_seq_impl(ForwardIterator u_begin,ForwardIterator u_end,ForwardIterator v_begin,ForwardIterator v_end)
```

AST · строки 31–58

```
33 Операция — using Real = typename std::tuple_element<0, ReturnType>::type;
35 Объявляет — Real cov = 0;
36 Объявляет — ForwardIterator u_it = u_begin;
37 Объявляет — ForwardIterator v_it = v_begin;
38 Объявляет — Real mu_u = *u_it++;
39 Объявляет — Real mu_v = *v_it++;
40 Объявляет — std::size_t i = 1;
42 Цикл с условием — while(u_it != u_end && v_it != v_end)
44   Объявляет — Real u_temp = (*u_it++ - mu_u)/(i+1);
45   Объявляет — Real v_temp = *v_it++ - mu_v;
46   Обновляет cov операцией += с i*u_temp*v_temp
47   Записывает в mu_u значение mu_u + u_temp
48   Записывает в mu_v значение mu_v + v_temp/(i+1)
49   Записывает в i значение i + 1
52 Если (u_it != u_end || v_it != v_end)
54   Выбрасывает исключение — throw std::domain_error("The size of each sample set must be the same to compute covariance");
57 Возвращает std::make_tuple(mu_u, mu_v, cov/i, Real(i))
```

<a id="sym-1691190"></a>

## boost::math::statistics::detail::means_and_covariance_parallel_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/bivariate_statistics.hpp, строка 65 · function

```
ReturnType boost::math::statistics::detail::means_and_covariance_parallel_impl(ForwardIterator u_begin,ForwardIterator u_end,ForwardIterator v_begin,ForwardIterator v_end)
```

AST · строки 65–152

```
67 Операция — using Real = typename std::tuple_element<0, ReturnType>::type;
69 Объявляет — const auto u_elements = std::distance(u_begin, u_end);
70 Объявляет — const auto v_elements = std::distance(v_begin, v_end);
72 Если (u_elements != v_elements)
74   Выбрасывает исключение — throw std::domain_error("The size of each sample set must be the same to compute covariance");
77 Объявляет — const unsigned max_concurrency = std::thread::hardware_concurrency() == 0 ? 2u : std::thread::hardware_concurrency();
78 Объявляет — unsigned num_threads = 2u;
82 Объявляет — const auto parallel_lower_bound = 10e4*max_concurrency/(5.16*(max_concurrency-1));
83 Объявляет — const auto parallel_upper_bound = 10e4*2/5.16;
86 Если (u_elements < parallel_lower_bound)
88   Возвращает means_and_covariance_seq_impl<ReturnType>(u_begin, u_end, v_begin, v_end)
90 Иначе
90   Если (u_elements >= parallel_upper_bound)
92     Записывает в num_threads значение max_concurrency
94   Иначе
96     Цикл — for(unsigned i = 3; i < max_concurrency; ++i)
98       Если (parallel_lower_bound < 10e4*i/(5.16*(i-1)))
100         Записывает в num_threads значение i
101         Выходит из ближайшего цикла или switch — break;
106 Объявляет — std::vector<std::future<ReturnType>> future_manager;
107 Объявляет — const auto elements_per_thread = std::ceil(static_cast<double>(u_elements)/num_threads);
109 Объявляет — ForwardIterator u_it = u_begin;
110 Объявляет — ForwardIterator v_it = v_begin;
112 Цикл — for(std::size_t i = 0; i < num_threads - 1; ++i)
114   Вызывает future_manager.emplace_back(std::async(std::launch::async | std::launch::deferred, [u_it, v_it, elements_per_thread]() -> ReturnType { return means_and_covariance_seq_impl<ReturnType>(u_it, std::next(u_it, elements_per_thread), v_it, std::next(v_it, elements_per_thread)); }))
118   Записывает в u_it значение std::next(u_it, elements_per_thread)
119   Записывает в v_it значение std::next(v_it, elements_per_thread)
122 Вызывает future_manager.emplace_back(std::async(std::launch::async | std::launch::deferred, [u_it, u_end, v_it, v_end]() -> ReturnType { return means_and_covariance_seq_impl<ReturnType>(u_it, u_end, v_it, v_end); }))
127 Объявляет — ReturnType temp = future_manager[0].get();
128 Объявляет — Real mu_u_a = std::get<0>(temp);
129 Объявляет — Real mu_v_a = std::get<1>(temp);
130 Объявляет — Real cov_a = std::get<2>(temp);
131 Объявляет — Real n_a = std::get<3>(temp);
133 Цикл — for(std::size_t i = 1; i < future_manager.size(); ++i)
135   Записывает в temp значение future_manager[i].get()
136   Объявляет — Real mu_u_b = std::get<0>(temp);
137   Объявляет — Real mu_v_b = std::get<1>(temp);
138   Объявляет — Real cov_b = std::get<2>(temp);
139   Объявляет — Real n_b = std::get<3>(temp);
141   Объявляет — const Real n_ab = n_a + n_b;
142   Объявляет — const Real delta_u = mu_u_b - mu_u_a;
143   Объявляет — const Real delta_v = mu_v_b - mu_v_a;
145   Записывает в cov_a значение cov_a + cov_b + (-delta_u)*(-delta_v)*((n_a*n_b)/n_ab)
146   Записывает в mu_u_a значение mu_u_a + delta_u*(n_b/n_ab)
147   Записывает в mu_v_a значение mu_v_a + delta_v*(n_b/n_ab)
148   Записывает в n_a значение n_ab
151 Возвращает std::make_tuple(mu_u_a, mu_v_a, cov_a, n_a)
```

<a id="sym-1691191"></a>

## boost::math::statistics::detail::means_and_covariance_parallel_impl::__anon511c66540102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/bivariate_statistics.hpp, строка 115 · function

```
ReturnType boost::math::statistics::detail::means_and_covariance_parallel_impl::__anon511c66540102()
```

Лямбда AST · строки 115–117

```
114 Захват лямбды — [u_it, v_it, elements_per_thread]
116 Возвращает means_and_covariance_seq_impl<ReturnType>(u_it, std::next(u_it, elements_per_thread), v_it, std::next(v_it, elements_per_thread))
```

<a id="sym-1691192"></a>

## boost::math::statistics::detail::means_and_covariance_parallel_impl::__anon511c66540202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/bivariate_statistics.hpp, строка 123 · function

```
ReturnType boost::math::statistics::detail::means_and_covariance_parallel_impl::__anon511c66540202()
```

Лямбда AST · строки 123–125

```
122 Захват лямбды — [u_it, u_end, v_it, v_end]
124 Возвращает means_and_covariance_seq_impl<ReturnType>(u_it, u_end, v_it, v_end)
```

<a id="sym-1691193"></a>

## boost::math::statistics::detail::correlation_coefficient_seq_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/bivariate_statistics.hpp, строка 157 · function

```
ReturnType boost::math::statistics::detail::correlation_coefficient_seq_impl(ForwardIterator u_begin,ForwardIterator u_end,ForwardIterator v_begin,ForwardIterator v_end)
```

AST · строки 157–202

```
159 Операция — using Real = typename std::tuple_element<0, ReturnType>::type;
160 Объявляет — using std::sqrt;
162 Объявляет — Real cov = 0;
163 Объявляет — ForwardIterator u_it = u_begin;
164 Объявляет — ForwardIterator v_it = v_begin;
165 Объявляет — Real mu_u = *u_it++;
166 Объявляет — Real mu_v = *v_it++;
167 Объявляет — Real Qu = 0;
168 Объявляет — Real Qv = 0;
169 Объявляет — std::size_t i = 1;
171 Цикл с условием — while(u_it != u_end && v_it != v_end)
173   Объявляет — Real u_tmp = *u_it++ - mu_u;
174   Объявляет — Real v_tmp = *v_it++ - mu_v;
175   Записывает в Qu значение Qu + (i*u_tmp*u_tmp)/(i+1)
176   Записывает в Qv значение Qv + (i*v_tmp*v_tmp)/(i+1)
177   Обновляет cov операцией += с i*u_tmp*v_tmp/(i+1)
178   Записывает в mu_u значение mu_u + u_tmp/(i+1)
179   Записывает в mu_v значение mu_v + v_tmp/(i+1)
180   Операция — ++i
187 Если (Qu == 0 || Qv == 0)
189   Возвращает std::make_tuple(mu_u, Qu, mu_v, Qv, cov, std::numeric_limits<Real>::quiet_NaN(), Real(i))
193 Объявляет — Real rho = cov/sqrt(Qu*Qv);
194 Если (rho > 1)
195   Записывает в rho значение 1
197 Если (rho < -1)
198   Записывает в rho значение -1
201 Возвращает std::make_tuple(mu_u, Qu, mu_v, Qv, cov, rho, Real(i))
```

<a id="sym-1691194"></a>

## boost::math::statistics::detail::correlation_coefficient_parallel_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/bivariate_statistics.hpp, строка 212 · function

```
ReturnType boost::math::statistics::detail::correlation_coefficient_parallel_impl(ForwardIterator u_begin,ForwardIterator u_end,ForwardIterator v_begin,ForwardIterator v_end)
```

AST · строки 212–322

```
214 Операция — using Real = typename std::tuple_element<0, ReturnType>::type;
216 Объявляет — const auto u_elements = std::distance(u_begin, u_end);
217 Объявляет — const auto v_elements = std::distance(v_begin, v_end);
219 Если (u_elements != v_elements)
221   Выбрасывает исключение — throw std::domain_error("The size of each sample set must be the same to compute covariance");
224 Объявляет — const unsigned max_concurrency = std::thread::hardware_concurrency() == 0 ? 2u : std::thread::hardware_concurrency();
225 Объявляет — unsigned num_threads = 2u;
229 Объявляет — const auto parallel_lower_bound = 10e4*max_concurrency/(3.25*(max_concurrency-1));
230 Объявляет — const auto parallel_upper_bound = 10e4*2/3.25;
233 Если (u_elements < parallel_lower_bound)
235   Возвращает correlation_coefficient_seq_impl<ReturnType>(u_begin, u_end, v_begin, v_end)
237 Иначе
237   Если (u_elements >= parallel_upper_bound)
239     Записывает в num_threads значение max_concurrency
241   Иначе
243     Цикл — for(unsigned i = 3; i < max_concurrency; ++i)
245       Если (parallel_lower_bound < 10e4*i/(3.25*(i-1)))
247         Записывает в num_threads значение i
248         Выходит из ближайшего цикла или switch — break;
253 Объявляет — std::vector<std::future<ReturnType>> future_manager;
254 Объявляет — const auto elements_per_thread = std::ceil(static_cast<double>(u_elements)/num_threads);
256 Объявляет — ForwardIterator u_it = u_begin;
257 Объявляет — ForwardIterator v_it = v_begin;
259 Цикл — for(std::size_t i = 0; i < num_threads - 1; ++i)
261   Вызывает future_manager.emplace_back(std::async(std::launch::async | std::launch::deferred, [u_it, v_it, elements_per_thread]() -> ReturnType { return correlation_coefficient_seq_impl<ReturnType>(u_it, std::next(u_it, elements_per_thread), v_it, std::next(v_it, elements_per_thread)); }))
265   Записывает в u_it значение std::next(u_it, elements_per_thread)
266   Записывает в v_it значение std::next(v_it, elements_per_thread)
269 Вызывает future_manager.emplace_back(std::async(std::launch::async | std::launch::deferred, [u_it, u_end, v_it, v_end]() -> ReturnType { return correlation_coefficient_seq_impl<ReturnType>(u_it, u_end, v_it, v_end); }))
274 Объявляет — ReturnType temp = future_manager[0].get();
275 Объявляет — Real mu_u_a = std::get<0>(temp);
276 Объявляет — Real Qu_a = std::get<1>(temp);
277 Объявляет — Real mu_v_a = std::get<2>(temp);
278 Объявляет — Real Qv_a = std::get<3>(temp);
279 Объявляет — Real cov_a = std::get<4>(temp);
280 Объявляет — Real n_a = std::get<6>(temp);
282 Цикл — for(std::size_t i = 1; i < future_manager.size(); ++i)
284   Записывает в temp значение future_manager[i].get()
285   Объявляет — Real mu_u_b = std::get<0>(temp);
286   Объявляет — Real Qu_b = std::get<1>(temp);
287   Объявляет — Real mu_v_b = std::get<2>(temp);
288   Объявляет — Real Qv_b = std::get<3>(temp);
289   Объявляет — Real cov_b = std::get<4>(temp);
290   Объявляет — Real n_b = std::get<6>(temp);
292   Объявляет — const Real n_ab = n_a + n_b;
293   Объявляет — const Real delta_u = mu_u_b - mu_u_a;
294   Объявляет — const Real delta_v = mu_v_b - mu_v_a;
296   Записывает в cov_a значение cov_a + cov_b + (-delta_u)*(-delta_v)*((n_a*n_b)/n_ab)
297   Записывает в mu_u_a значение mu_u_a + delta_u*(n_b/n_ab)
298   Записывает в mu_v_a значение mu_v_a + delta_v*(n_b/n_ab)
299   Записывает в Qu_a значение Qu_a + Qu_b + delta_u*delta_u*((n_a*n_b)/n_ab)
300   Записывает в Qv_b значение Qv_a + Qv_b + delta_v*delta_v*((n_a*n_b)/n_ab)
301   Записывает в n_a значение n_ab
307 Если (Qu_a == 0 || Qv_a == 0)
309   Возвращает std::make_tuple(mu_u_a, Qu_a, mu_v_a, Qv_a, cov_a, std::numeric_limits<Real>::quiet_NaN(), n_a)
313 Объявляет — Real rho = cov_a/sqrt(Qu_a*Qv_a);
314 Если (rho > 1)
315   Записывает в rho значение 1
317 Если (rho < -1)
318   Записывает в rho значение -1
321 Возвращает std::make_tuple(mu_u_a, Qu_a, mu_v_a, Qv_a, cov_a, rho, n_a)
```

<a id="sym-1691195"></a>

## boost::math::statistics::detail::correlation_coefficient_parallel_impl::__anon511c66540302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/bivariate_statistics.hpp, строка 262 · function

```
ReturnType boost::math::statistics::detail::correlation_coefficient_parallel_impl::__anon511c66540302()
```

Лямбда AST · строки 262–264

```
261 Захват лямбды — [u_it, v_it, elements_per_thread]
263 Возвращает correlation_coefficient_seq_impl<ReturnType>(u_it, std::next(u_it, elements_per_thread), v_it, std::next(v_it, elements_per_thread))
```

<a id="sym-1691196"></a>

## boost::math::statistics::detail::correlation_coefficient_parallel_impl::__anon511c66540402

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/bivariate_statistics.hpp, строка 270 · function

```
ReturnType boost::math::statistics::detail::correlation_coefficient_parallel_impl::__anon511c66540402()
```

Лямбда AST · строки 270–272

```
269 Захват лямбды — [u_it, u_end, v_it, v_end]
271 Возвращает correlation_coefficient_seq_impl<ReturnType>(u_it, u_end, v_it, v_end)
```

<a id="sym-1691197"></a>

## boost::math::statistics::means_and_covariance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/bivariate_statistics.hpp, строка 331 · function

```
auto boost::math::statistics::means_and_covariance(ExecutionPolicy && exec,Container const & u,Container const & v)
```

AST · строки 331–363

```
333 Если (std::is_same_v<std::remove_reference_t<decltype(exec)>, decltype(std::execution::seq)>)
335   Если (std::is_integral_v<Real>)
337     Операция — using ReturnType = std::tuple<double, double, double, double>;
338     Объявляет — ReturnType temp = detail::means_and_covariance_seq_impl<ReturnType>(std::begin(u), std::end(u), std::begin(v), std::end(v));
339     Возвращает std::make_tuple(std::get<0>(temp), std::get<1>(temp), std::get<2>(temp))
341   Иначе
343     Операция — using ReturnType = std::tuple<Real, Real, Real, Real>;
344     Объявляет — ReturnType temp = detail::means_and_covariance_seq_impl<ReturnType>(std::begin(u), std::end(u), std::begin(v), std::end(v));
345     Возвращает std::make_tuple(std::get<0>(temp), std::get<1>(temp), std::get<2>(temp))
348 Иначе
350   Если (std::is_integral_v<Real>)
352     Операция — using ReturnType = std::tuple<double, double, double, double>;
353     Объявляет — ReturnType temp = detail::means_and_covariance_parallel_impl<ReturnType>(std::begin(u), std::end(u), std::begin(v), std::end(v));
354     Возвращает std::make_tuple(std::get<0>(temp), std::get<1>(temp), std::get<2>(temp))
356   Иначе
358     Операция — using ReturnType = std::tuple<Real, Real, Real, Real>;
359     Объявляет — ReturnType temp = detail::means_and_covariance_parallel_impl<ReturnType>(std::begin(u), std::end(u), std::begin(v), std::end(v));
360     Возвращает std::make_tuple(std::get<0>(temp), std::get<1>(temp), std::get<2>(temp))
```

<a id="sym-1691198"></a>

## boost::math::statistics::means_and_covariance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/bivariate_statistics.hpp, строка 366 · function

```
auto boost::math::statistics::means_and_covariance(Container const & u,Container const & v)
```

Возвращает результат means_and_covariance с аргументами std::execution::seq, u, v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 366–369

```
368 Возвращает means_and_covariance(std::execution::seq, u, v)
```

<a id="sym-1691199"></a>

## boost::math::statistics::covariance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/bivariate_statistics.hpp, строка 372 · function

```
auto boost::math::statistics::covariance(ExecutionPolicy && exec,Container const & u,Container const & v)
```

AST · строки 372–375

```
374 Возвращает std::get<2>(means_and_covariance(exec, u, v))
```

<a id="sym-1691200"></a>

## boost::math::statistics::covariance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/bivariate_statistics.hpp, строка 378 · function

```
auto boost::math::statistics::covariance(Container const & u,Container const & v)
```

Возвращает результат covariance с аргументами std::execution::seq, u, v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 378–381

```
380 Возвращает covariance(std::execution::seq, u, v)
```

<a id="sym-1691201"></a>

## boost::math::statistics::correlation_coefficient

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/bivariate_statistics.hpp, строка 384 · function

```
auto boost::math::statistics::correlation_coefficient(ExecutionPolicy && exec,Container const & u,Container const & v)
```

AST · строки 384–412

```
386 Если (std::is_same_v<std::remove_reference_t<decltype(exec)>, decltype(std::execution::seq)>)
388   Если (std::is_integral_v<Real>)
390     Операция — using ReturnType = std::tuple<double, double, double, double, double, double, double>;
391     Возвращает std::get<5>(detail::correlation_coefficient_seq_impl<ReturnType>(std::begin(u), std::end(u), std::begin(v), std::end(v)))
393   Иначе
395     Операция — using ReturnType = std::tuple<Real, Real, Real, Real, Real, Real, Real>;
396     Возвращает std::get<5>(detail::correlation_coefficient_seq_impl<ReturnType>(std::begin(u), std::end(u), std::begin(v), std::end(v)))
399 Иначе
401   Если (std::is_integral_v<Real>)
403     Операция — using ReturnType = std::tuple<double, double, double, double, double, double, double>;
404     Возвращает std::get<5>(detail::correlation_coefficient_parallel_impl<ReturnType>(std::begin(u), std::end(u), std::begin(v), std::end(v)))
406   Иначе
408     Операция — using ReturnType = std::tuple<Real, Real, Real, Real, Real, Real, Real>;
409     Возвращает std::get<5>(detail::correlation_coefficient_parallel_impl<ReturnType>(std::begin(u), std::end(u), std::begin(v), std::end(v)))
```

<a id="sym-1691202"></a>

## boost::math::statistics::correlation_coefficient

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/bivariate_statistics.hpp, строка 415 · function

```
auto boost::math::statistics::correlation_coefficient(Container const & u,Container const & v)
```

Возвращает результат correlation_coefficient с аргументами std::execution::seq, u, v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 415–418

```
417 Возвращает correlation_coefficient(std::execution::seq, u, v)
```

<a id="sym-1691203"></a>

## boost::math::statistics::means_and_covariance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/bivariate_statistics.hpp, строка 423 · function

```
std::tuple<double,double,double> boost::math::statistics::means_and_covariance(Container const & u,Container const & v)
```

AST · строки 423–428

```
425 Операция — using ReturnType = std::tuple<double, double, double, double>;
426 Объявляет — ReturnType temp = detail::means_and_covariance_seq_impl<ReturnType>(std::begin(u), std::end(u), std::begin(v), std::end(v));
427 Возвращает std::make_tuple(std::get<0>(temp), std::get<1>(temp), std::get<2>(temp))
```

<a id="sym-1691204"></a>

## boost::math::statistics::means_and_covariance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/bivariate_statistics.hpp, строка 431 · function

```
std::tuple<Real,Real,Real> boost::math::statistics::means_and_covariance(Container const & u,Container const & v)
```

AST · строки 431–436

```
433 Операция — using ReturnType = std::tuple<Real, Real, Real, Real>;
434 Объявляет — ReturnType temp = detail::means_and_covariance_seq_impl<ReturnType>(std::begin(u), std::end(u), std::begin(v), std::end(v));
435 Возвращает std::make_tuple(std::get<0>(temp), std::get<1>(temp), std::get<2>(temp))
```

<a id="sym-1691205"></a>

## boost::math::statistics::covariance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/bivariate_statistics.hpp, строка 439 · function

```
double boost::math::statistics::covariance(Container const & u,Container const & v)
```

AST · строки 439–443

```
441 Операция — using ReturnType = std::tuple<double, double, double, double>;
442 Возвращает std::get<2>(detail::means_and_covariance_seq_impl<ReturnType>(std::begin(u), std::end(u), std::begin(v), std::end(v)))
```

<a id="sym-1691206"></a>

## boost::math::statistics::covariance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/bivariate_statistics.hpp, строка 446 · function

```
Real boost::math::statistics::covariance(Container const & u,Container const & v)
```

AST · строки 446–450

```
448 Операция — using ReturnType = std::tuple<Real, Real, Real, Real>;
449 Возвращает std::get<2>(detail::means_and_covariance_seq_impl<ReturnType>(std::begin(u), std::end(u), std::begin(v), std::end(v)))
```

<a id="sym-1691207"></a>

## boost::math::statistics::correlation_coefficient

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/bivariate_statistics.hpp, строка 453 · function

```
double boost::math::statistics::correlation_coefficient(Container const & u,Container const & v)
```

AST · строки 453–457

```
455 Операция — using ReturnType = std::tuple<double, double, double, double, double, double, double>;
456 Возвращает std::get<5>(detail::correlation_coefficient_seq_impl<ReturnType>(std::begin(u), std::end(u), std::begin(v), std::end(v)))
```

<a id="sym-1691208"></a>

## boost::math::statistics::correlation_coefficient

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/bivariate_statistics.hpp, строка 460 · function

```
Real boost::math::statistics::correlation_coefficient(Container const & u,Container const & v)
```

AST · строки 460–464

```
462 Операция — using ReturnType = std::tuple<Real, Real, Real, Real, Real, Real, Real>;
463 Возвращает std::get<5>(detail::correlation_coefficient_seq_impl<ReturnType>(std::begin(u), std::end(u), std::begin(v), std::end(v)))
```

<a id="sym-1691209"></a>

## boost::math::statistics::detail::chatterjee_transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/chatterjee_correlation.hpp, строка 32 · function

```
std::size_t boost::math::statistics::detail::chatterjee_transform(BDIter begin,BDIter end)
```

AST · строки 32–49

```
34 Объявляет — std::size_t sum = 0;
36 Цикл с условием — while(++begin != end)
38   Если (*begin > *std::prev(begin))
40     Обновляет sum операцией += с *begin - *std::prev(begin)
42   Иначе
44     Обновляет sum операцией += с *std::prev(begin) - *begin
48 Возвращает sum
```

<a id="sym-1691210"></a>

## boost::math::statistics::detail::chatterjee_correlation_seq_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/chatterjee_correlation.hpp, строка 52 · function

```
ReturnType boost::math::statistics::detail::chatterjee_correlation_seq_impl(ForwardIterator u_begin,ForwardIterator u_end,ForwardIterator v_begin,ForwardIterator v_end)
```

AST · строки 52–71

```
54 Объявляет — using std::abs;
56 Вызывает BOOST_MATH_ASSERT_MSG(std::is_sorted(u_begin, u_end), "The x values must be sorted in order to use this functionality")
58 Объявляет — const std::vector<std::size_t> rank_vector = rank(v_begin, v_end);
60 Объявляет — std::size_t sum = chatterjee_transform(rank_vector.begin(), rank_vector.end());
62 Объявляет — ReturnType result = static_cast<ReturnType>(1) - (static_cast<ReturnType>(3 * sum) / static_cast<ReturnType>(rank_vector.size() * rank_vector.size() - 1));
65 Если (abs(result - static_cast<ReturnType>(1)) < std::numeric_limits<ReturnType>::epsilon())
67   Возвращает std::numeric_limits<ReturnType>::quiet_NaN()
70 Возвращает result
```

<a id="sym-1691211"></a>

## boost::math::statistics::chatterjee_correlation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/chatterjee_correlation.hpp, строка 77 · function

```
ReturnType boost::math::statistics::chatterjee_correlation(const Container & u,const Container & v)
```

AST · строки 77–80

```
79 Возвращает detail::chatterjee_correlation_seq_impl<ReturnType>(std::begin(u), std::end(u), std::begin(v), std::end(v))
```

<a id="sym-1691212"></a>

## boost::math::statistics::detail::chatterjee_correlation_par_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/chatterjee_correlation.hpp, строка 91 · function

```
ReturnType boost::math::statistics::detail::chatterjee_correlation_par_impl(ExecutionPolicy && exec,ForwardIterator u_begin,ForwardIterator u_end,ForwardIterator v_begin,ForwardIterator v_end)
```

AST · строки 91–134

```
94 Объявляет — using std::abs;
95 Вызывает BOOST_MATH_ASSERT_MSG(std::is_sorted(std::forward<ExecutionPolicy>(exec), u_begin, u_end), "The x values must be sorted in order to use this functionality")
97 Объявляет — auto rank_vector = rank(std::forward<ExecutionPolicy>(exec), v_begin, v_end);
99 Объявляет — const auto num_threads = std::thread::hardware_concurrency() == 0 ? 2u : std::thread::hardware_concurrency();
100 Объявляет — std::vector<std::future<std::size_t>> future_manager {};
101 Объявляет — const auto elements_per_thread = std::ceil(static_cast<double>(rank_vector.size()) / num_threads);
103 Объявляет — auto it = rank_vector.begin();
104 Объявляет — auto end = rank_vector.end();
105 Цикл — for(std::size_t i {}; i < num_threads - 1; ++i)
107   Вызывает future_manager.emplace_back(std::async(std::launch::async | std::launch::deferred, [it, elements_per_thread]() -> std::size_t { return chatterjee_transform(it, std::next(it, elements_per_thread)); }))
111   Записывает в it значение std::next(it, elements_per_thread - 1)
114 Вызывает future_manager.emplace_back(std::async(std::launch::async | std::launch::deferred, [it, end]() -> std::size_t { return chatterjee_transform(it, end); }))
119 Объявляет — std::size_t sum {};
120 Цикл — for(std::size_t i {}; i < future_manager.size(); ++i)
122   Обновляет sum операцией += с future_manager[i].get()
125 Объявляет — ReturnType result = static_cast<ReturnType>(1) - (static_cast<ReturnType>(3 * sum) / static_cast<ReturnType>(rank_vector.size() * rank_vector.size() - 1));
128 Если (abs(result - static_cast<ReturnType>(1)) < std::numeric_limits<ReturnType>::epsilon())
130   Возвращает std::numeric_limits<ReturnType>::quiet_NaN()
133 Возвращает result
```

<a id="sym-1691213"></a>

## boost::math::statistics::detail::chatterjee_correlation_par_impl::__anoneaa445d30102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/chatterjee_correlation.hpp, строка 108 · function

```
std::size_t boost::math::statistics::detail::chatterjee_correlation_par_impl::__anoneaa445d30102()
```

Лямбда AST · строки 108–110

```
107 Захват лямбды — [it, elements_per_thread]
109 Возвращает chatterjee_transform(it, std::next(it, elements_per_thread))
```

<a id="sym-1691214"></a>

## boost::math::statistics::detail::chatterjee_correlation_par_impl::__anoneaa445d30202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/chatterjee_correlation.hpp, строка 115 · function

```
std::size_t boost::math::statistics::detail::chatterjee_correlation_par_impl::__anoneaa445d30202()
```

Лямбда AST · строки 115–117

```
114 Захват лямбды — [it, end]
116 Возвращает chatterjee_transform(it, end)
```

<a id="sym-1691215"></a>

## boost::math::statistics::chatterjee_correlation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/chatterjee_correlation.hpp, строка 140 · function

```
ReturnType boost::math::statistics::chatterjee_correlation(ExecutionPolicy && exec,const Container & u,const Container & v)
```

AST · строки 140–153

```
142 Если (std::is_same_v<std::remove_reference_t<decltype(exec)>, decltype(std::execution::seq)>)
144   Возвращает detail::chatterjee_correlation_seq_impl<ReturnType>(std::cbegin(u), std::cend(u), std::cbegin(v), std::cend(v))
147 Иначе
149   Возвращает detail::chatterjee_correlation_par_impl<ReturnType>(std::forward<ExecutionPolicy>(exec), std::cbegin(u), std::cend(u), std::cbegin(v), std::cend(v))
```

<a id="sym-1691216"></a>

## boost::math::statistics::detail::pair_equal::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/detail/rank.hpp, строка 26 · function

```
bool boost::math::statistics::detail::pair_equal::operator ()(const std::pair<T1,T2> & a,const std::pair<T1,T2> & b) const
```

Результат определяет оператор == для левого операнда a.first и правого операнда b.first.

AST · строки 26–29

```
28 Возвращает a.first == b.first
```

<a id="sym-1691217"></a>

## boost::math::statistics::detail::rank

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/detail/rank.hpp, строка 39 · function

```
std::vector<std::size_t> boost::math::statistics::detail::rank(ForwardIterator first,ForwardIterator last)
```

AST · строки 39–70

```
41 Объявляет — std::size_t elements = std::distance(first, last);
43 Объявляет — std::vector<std::pair<T, std::size_t>> rank_vector(elements);
44 Объявляет — std::size_t i = 0;
45 Цикл с условием — while (first != last)
47   Записывает в rank_vector[i] значение std::make_pair(*first, i)
48   Операция — ++i
49   Операция — ++first
52 Вызывает std::sort(rank_vector.begin(), rank_vector.end())
55 Вызывает rank_vector.erase(std::unique(rank_vector.begin(), rank_vector.end(), pair_equal()), rank_vector.end())
56 Записывает в elements значение rank_vector.size()
58 Объявляет — std::pair<T, std::size_t> rank;
59 Объявляет — std::vector<std::size_t> result(elements);
60 Цикл — for (i = 0; i < elements; ++i)
62   Если (rank_vector[i].first != rank.first)
64     Записывает в rank значение std::make_pair(rank_vector[i].first, i)
66   Записывает в result[rank_vector[i].second] значение rank.second
69 Возвращает result
```

<a id="sym-1691218"></a>

## boost::math::statistics::detail::rank

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/detail/rank.hpp, строка 73 · function

```
std::vector<std::size_t> boost::math::statistics::detail::rank(const Container & c)
```

AST · строки 73–76

```
75 Возвращает rank(std::begin(c), std::end(c))
```

<a id="sym-1691219"></a>

## boost::math::statistics::detail::rank

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/detail/rank.hpp, строка 85 · function

```
auto boost::math::statistics::detail::rank(ExecutionPolicy && exec,ForwardIterator first,ForwardIterator last)
```

AST · строки 85–116

```
87 Объявляет — std::size_t elements = std::distance(first, last);
89 Объявляет — std::vector<std::pair<T, std::size_t>> rank_vector(elements);
90 Объявляет — std::size_t i = 0;
91 Цикл с условием — while (first != last)
93   Записывает в rank_vector[i] значение std::make_pair(*first, i)
94   Операция — ++i
95   Операция — ++first
98 Вызывает std::sort(exec, rank_vector.begin(), rank_vector.end())
101 Вызывает rank_vector.erase(std::unique(exec, rank_vector.begin(), rank_vector.end(), pair_equal()), rank_vector.end())
102 Записывает в elements значение rank_vector.size()
104 Объявляет — std::pair<T, std::size_t> rank;
105 Объявляет — std::vector<std::size_t> result(elements);
106 Цикл — for (i = 0; i < elements; ++i)
108   Если (rank_vector[i].first != rank.first)
110     Записывает в rank значение std::make_pair(rank_vector[i].first, i)
112   Записывает в result[rank_vector[i].second] значение rank.second
115 Возвращает result
```

<a id="sym-1691220"></a>

## boost::math::statistics::detail::rank

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/detail/rank.hpp, строка 119 · function

```
auto boost::math::statistics::detail::rank(ExecutionPolicy && exec,const Container & c)
```

AST · строки 119–122

```
121 Возвращает rank(exec, std::cbegin(c), std::cend(c))
```

<a id="sym-1691221"></a>

## boost::math::statistics::detail::rank

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/detail/rank.hpp, строка 125 · function

```
auto boost::math::statistics::detail::rank(ForwardIterator first,ForwardIterator last)
```

Возвращает результат rank с аргументами std::execution::seq, first, last. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–128

```
127 Возвращает rank(std::execution::seq, first, last)
```

<a id="sym-1691222"></a>

## boost::math::statistics::detail::rank

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/detail/rank.hpp, строка 131 · function

```
auto boost::math::statistics::detail::rank(const Container & c)
```

AST · строки 131–134

```
133 Возвращает rank(std::execution::seq, std::cbegin(c), std::cend(c))
```

<a id="sym-1691223"></a>

## boost::math::statistics::detail::mean_sequential_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/detail/single_pass.hpp, строка 30 · function

```
ReturnType boost::math::statistics::detail::mean_sequential_impl(ForwardIterator first,ForwardIterator last)
```

AST · строки 30–59

```
32 Объявляет — const std::size_t elements {static_cast<std::size_t>(std::distance(first, last))};
33 Объявляет — std::valarray<ReturnType> mu {0, 0, 0, 0};
34 Объявляет — std::valarray<ReturnType> temp {0, 0, 0, 0};
35 Объявляет — ReturnType i {1};
36 Объявляет — const ForwardIterator end {std::next(first, elements - (elements % 4))};
37 Объявляет — ForwardIterator it {first};
39 Цикл с условием — while(it != end)
41   Объявляет — const ReturnType inv {ReturnType(1) / i};
42   Записывает в temp значение {static_cast<ReturnType>(*it++), static_cast<ReturnType>(*it++), static_cast<ReturnType>(*it++), static_cast<ReturnType>(*it++)}
43   Обновляет temp операцией -= с mu
44   Обновляет mu операцией += с (temp *= inv)
45   Обновляет i операцией += с 1
48 Объявляет — const ReturnType num1 {ReturnType(elements - (elements % 4))/ReturnType(4)};
49 Объявляет — const ReturnType num2 {num1 + ReturnType(elements % 4)};
51 Цикл с условием — while(it != last)
53   Обновляет mu[3] операцией += с (*it-mu[3])/i
54   Обновляет i операцией += с 1
55   Операция — ++it
58 Возвращает (num1 * std::valarray<ReturnType>(mu[std::slice(0,3,1)]).sum() + num2 * mu[3]) / ReturnType(elements)
```

<a id="sym-1691224"></a>

## boost::math::statistics::detail::variance_sequential_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/detail/single_pass.hpp, строка 64 · function

```
ReturnType boost::math::statistics::detail::variance_sequential_impl(ForwardIterator first,ForwardIterator last)
```

AST · строки 64–87

```
66 Операция — using Real = typename std::tuple_element<0, ReturnType>::type;
68 Объявляет — Real M = *first;
69 Объявляет — Real Q = 0;
70 Объявляет — Real k = 2;
71 Объявляет — Real M2 = 0;
72 Объявляет — std::size_t n = 1;
74 Цикл — for(auto it = std::next(first); it != last; ++it)
76   Объявляет — Real tmp = (*it - M) / k;
77   Объявляет — Real delta_1 = *it - M;
78   Обновляет Q операцией += с k*(k-1)*tmp*tmp
79   Обновляет M операцией += с tmp
80   Обновляет k операцией += с 1
81   Объявляет — Real delta_2 = *it - M;
82   Обновляет M2 операцией += с delta_1 * delta_2
83   Операция — ++n
86 Возвращает std::make_tuple(M, M2, Q/(k-1), Real(n))
```

<a id="sym-1691225"></a>

## boost::math::statistics::detail::first_four_moments_sequential_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/detail/single_pass.hpp, строка 91 · function

```
ReturnType boost::math::statistics::detail::first_four_moments_sequential_impl(ForwardIterator first,ForwardIterator last)
```

AST · строки 91–113

```
93 Операция — using Real = typename std::tuple_element<0, ReturnType>::type;
94 Операция — using Size = typename std::tuple_element<4, ReturnType>::type;
96 Объявляет — Real M1 = *first;
97 Объявляет — Real M2 = 0;
98 Объявляет — Real M3 = 0;
99 Объявляет — Real M4 = 0;
100 Объявляет — Size n = 2;
101 Цикл — for (auto it = std::next(first); it != last; ++it)
103   Объявляет — Real delta21 = *it - M1;
104   Объявляет — Real tmp = delta21/n;
105   Записывает в M4 значение M4 + tmp*(tmp*tmp*delta21*((n-1)*(n*n-3*n+3)) + 6*tmp*M2 - 4*M3)
106   Записывает в M3 значение M3 + tmp*((n-1)*(n-2)*delta21*tmp - 3*M2)
107   Записывает в M2 значение M2 + tmp*(n-1)*delta21
108   Записывает в M1 значение M1 + tmp
109   Обновляет n операцией += с 1
112 Возвращает std::make_tuple(M1, M2, M3, M4, n-1)
```

<a id="sym-1691226"></a>

## boost::math::statistics::detail::first_four_moments_parallel_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/detail/single_pass.hpp, строка 120 · function

```
ReturnType boost::math::statistics::detail::first_four_moments_parallel_impl(ForwardIterator first,ForwardIterator last)
```

AST · строки 120–201

```
122 Операция — using Real = typename std::tuple_element<0, ReturnType>::type;
124 Объявляет — const auto elements = std::distance(first, last);
125 Объявляет — const unsigned max_concurrency = std::thread::hardware_concurrency() == 0 ? 2u : std::thread::hardware_concurrency();
126 Объявляет — unsigned num_threads = 2u;
129 Объявляет — const auto parallel_lower_bound = 10e4*max_concurrency/(5.13*(max_concurrency-1));
130 Объявляет — const auto parallel_upper_bound = 10e4*2/5.13;
133 Если (elements < parallel_lower_bound)
135   Возвращает detail::first_four_moments_sequential_impl<ReturnType>(first, last)
137 Иначе
137   Если (elements >= parallel_upper_bound)
139     Записывает в num_threads значение max_concurrency
141   Иначе
143     Цикл — for(unsigned i = 3; i < max_concurrency; ++i)
145       Если (parallel_lower_bound < 10e4*i/(5.13*(i-1)))
147         Записывает в num_threads значение i
148         Выходит из ближайшего цикла или switch — break;
153 Объявляет — std::vector<std::future<ReturnType>> future_manager;
154 Объявляет — const auto elements_per_thread = std::ceil(static_cast<double>(elements) / num_threads);
156 Объявляет — auto it = first;
157 Цикл — for(std::size_t i {}; i < num_threads - 1; ++i)
159   Вызывает future_manager.emplace_back(std::async(std::launch::async | std::launch::deferred, [it, elements_per_thread]() -> ReturnType { return first_four_moments_sequential_impl<ReturnType>(it, std::next(it, elements_per_thread)); }))
163   Записывает в it значение std::next(it, elements_per_thread)
166 Вызывает future_manager.emplace_back(std::async(std::launch::async | std::launch::deferred, [it, last]() -> ReturnType { return first_four_moments_sequential_impl<ReturnType>(it, last); }))
171 Объявляет — auto temp = future_manager[0].get();
172 Объявляет — Real M1_a = std::get<0>(temp);
173 Объявляет — Real M2_a = std::get<1>(temp);
174 Объявляет — Real M3_a = std::get<2>(temp);
175 Объявляет — Real M4_a = std::get<3>(temp);
176 Объявляет — Real range_a = std::get<4>(temp);
178 Цикл — for(std::size_t i = 1; i < future_manager.size(); ++i)
180   Записывает в temp значение future_manager[i].get()
181   Объявляет — Real M1_b = std::get<0>(temp);
182   Объявляет — Real M2_b = std::get<1>(temp);
183   Объявляет — Real M3_b = std::get<2>(temp);
184   Объявляет — Real M4_b = std::get<3>(temp);
185   Объявляет — Real range_b = std::get<4>(temp);
187   Объявляет — const Real n_ab = range_a + range_b;
188   Объявляет — const Real delta = M1_b - M1_a;
190   Записывает в M1_a значение (range_a * M1_a + range_b * M1_b) / n_ab
191   Записывает в M2_a значение M2_a + M2_b + delta * delta * (range_a * range_b / n_ab)
192   Записывает в M3_a значение M3_a + M3_b + (delta * delta * delta) * range_a * range_b * (range_a - range_b) / (n_ab * n_ab) + Real(3) * delta * (range_a * M2_b - range_b * M2_a) / n_ab
194   Записывает в M4_a значение M4_a + M4_b + (delta * delta * delta * delta) * range_a * range_b * (range_a * range_a - range_a * range_b + range_b * range_b) / (n_ab * n_ab * n_ab) + Real(6) * delta * delta * (range_a * range_a * M2_b + range_b * range_b * M2_a) / (n_ab * n_ab) + Real(4) * delta * (range_a * M3_b - range_b * M3_a) / n_ab
197   Записывает в range_a значение n_ab
200 Возвращает std::make_tuple(M1_a, M2_a, M3_a, M4_a, elements)
```

<a id="sym-1691227"></a>

## boost::math::statistics::detail::first_four_moments_parallel_impl::__anon9a1c64ad0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/detail/single_pass.hpp, строка 160 · function

```
ReturnType boost::math::statistics::detail::first_four_moments_parallel_impl::__anon9a1c64ad0102()
```

Лямбда AST · строки 160–162

```
159 Захват лямбды — [it, elements_per_thread]
161 Возвращает first_four_moments_sequential_impl<ReturnType>(it, std::next(it, elements_per_thread))
```

<a id="sym-1691228"></a>

## boost::math::statistics::detail::first_four_moments_parallel_impl::__anon9a1c64ad0202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/detail/single_pass.hpp, строка 167 · function

```
ReturnType boost::math::statistics::detail::first_four_moments_parallel_impl::__anon9a1c64ad0202()
```

Лямбда AST · строки 167–169

```
166 Захват лямбды — [it, last]
168 Возвращает first_four_moments_sequential_impl<ReturnType>(it, last)
```

<a id="sym-1691229"></a>

## boost::math::statistics::detail::skewness_sequential_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/detail/single_pass.hpp, строка 208 · function

```
ReturnType boost::math::statistics::detail::skewness_sequential_impl(ForwardIterator first,ForwardIterator last)
```

AST · строки 208–239

```
210 Объявляет — using std::sqrt;
211 Вызывает BOOST_MATH_ASSERT_MSG(first != last, "At least one sample is required to compute skewness.")
213 Объявляет — ReturnType M1 = *first;
214 Объявляет — ReturnType M2 = 0;
215 Объявляет — ReturnType M3 = 0;
216 Объявляет — ReturnType n = 2;
218 Цикл — for (auto it = std::next(first); it != last; ++it)
220   Объявляет — ReturnType delta21 = *it - M1;
221   Объявляет — ReturnType tmp = delta21/n;
222   Обновляет M3 операцией += с tmp*((n-1)*(n-2)*delta21*tmp - 3*M2)
223   Обновляет M2 операцией += с tmp*(n-1)*delta21
224   Обновляет M1 операцией += с tmp
225   Обновляет n операцией += с 1
228 Объявляет — ReturnType var = M2/(n-1);
230 Если (var == 0)
234   Возвращает ReturnType(0)
237 Объявляет — ReturnType skew = M3/(M2*sqrt(var));
238 Возвращает skew
```

<a id="sym-1691230"></a>

## boost::math::statistics::detail::gini_coefficient_sequential_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/detail/single_pass.hpp, строка 242 · function

```
ReturnType boost::math::statistics::detail::gini_coefficient_sequential_impl(ForwardIterator first,ForwardIterator last)
```

AST · строки 242–264

```
244 Объявляет — ReturnType i = 1;
245 Объявляет — ReturnType num = 0;
246 Объявляет — ReturnType denom = 0;
248 Цикл — for(auto it = first; it != last; ++it)
250   Обновляет num операцией += с *it*i
251   Обновляет denom операцией += с *it
252   Операция — ++i
256 Если (denom == 0)
258   Возвращает ReturnType(0)
260 Иначе
262   Возвращает ((2*num)/denom - i)/(i-1)
```

<a id="sym-1691231"></a>

## boost::math::statistics::detail::gini_range_fraction

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/detail/single_pass.hpp, строка 267 · function

```
ReturnType boost::math::statistics::detail::gini_range_fraction(ForwardIterator first,ForwardIterator last,std::size_t starting_index)
```

AST · строки 267–283

```
269 Операция — using Real = typename std::tuple_element<0, ReturnType>::type;
271 Объявляет — std::size_t i = starting_index + 1;
272 Объявляет — Real num = 0;
273 Объявляет — Real denom = 0;
275 Цикл — for(auto it = first; it != last; ++it)
277   Обновляет num операцией += с *it*i
278   Обновляет denom операцией += с *it
279   Операция — ++i
282 Возвращает std::make_tuple(num, denom, i)
```

<a id="sym-1691232"></a>

## boost::math::statistics::detail::gini_coefficient_parallel_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/detail/single_pass.hpp, строка 288 · function

```
ReturnType boost::math::statistics::detail::gini_coefficient_parallel_impl(ExecutionPolicy &&,ForwardIterator first,ForwardIterator last)
```

AST · строки 288–358

```
290 Операция — using range_tuple = std::tuple<ReturnType, ReturnType, std::size_t>;
292 Объявляет — const auto elements = std::distance(first, last);
293 Объявляет — const unsigned max_concurrency = std::thread::hardware_concurrency() == 0 ? 2u : std::thread::hardware_concurrency();
294 Объявляет — unsigned num_threads = 2u;
297 Объявляет — const auto parallel_lower_bound = 10e4*max_concurrency/(10.12*(max_concurrency-1));
298 Объявляет — const auto parallel_upper_bound = 10e4*2/10.12;
301 Если (elements < parallel_lower_bound)
303   Возвращает gini_coefficient_sequential_impl<ReturnType>(first, last)
305 Иначе
305   Если (elements >= parallel_upper_bound)
307     Записывает в num_threads значение max_concurrency
309   Иначе
311     Цикл — for(unsigned i = 3; i < max_concurrency; ++i)
313       Если (parallel_lower_bound < 10e4*i/(10.12*(i-1)))
315         Записывает в num_threads значение i
316         Выходит из ближайшего цикла или switch — break;
321 Объявляет — std::vector<std::future<range_tuple>> future_manager;
322 Объявляет — const auto elements_per_thread = std::ceil(static_cast<double>(elements) / num_threads);
324 Объявляет — auto it = first;
325 Цикл — for(std::size_t i {}; i < num_threads - 1; ++i)
327   Вызывает future_manager.emplace_back(std::async(std::launch::async | std::launch::deferred, [it, elements_per_thread, i]() -> range_tuple { return gini_range_fraction<range_tuple>(it, std::next(it, elements_per_thread), i*elements_per_thread); }))
331   Записывает в it значение std::next(it, elements_per_thread)
334 Вызывает future_manager.emplace_back(std::async(std::launch::async | std::launch::deferred, [it, last, num_threads, elements_per_thread]() -> range_tuple { return gini_range_fraction<range_tuple>(it, last, (num_threads - 1)*elements_per_thread); }))
339 Объявляет — ReturnType num = 0;
340 Объявляет — ReturnType denom = 0;
342 Цикл — for(std::size_t i = 0; i < future_manager.size(); ++i)
344   Объявляет — auto temp = future_manager[i].get();
345   Обновляет num операцией += с std::get<0>(temp)
346   Обновляет denom операцией += с std::get<1>(temp)
350 Если (denom == 0)
352   Возвращает ReturnType(0)
354 Иначе
356   Возвращает ((2*num)/denom - elements)/(elements-1)
```

<a id="sym-1691233"></a>

## boost::math::statistics::detail::gini_coefficient_parallel_impl::__anon9a1c64ad0302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/detail/single_pass.hpp, строка 328 · function

```
range_tuple boost::math::statistics::detail::gini_coefficient_parallel_impl::__anon9a1c64ad0302()
```

Лямбда AST · строки 328–330

```
327 Захват лямбды — [it, elements_per_thread, i]
329 Возвращает gini_range_fraction<range_tuple>(it, std::next(it, elements_per_thread), i*elements_per_thread)
```

<a id="sym-1691234"></a>

## boost::math::statistics::detail::gini_coefficient_parallel_impl::__anon9a1c64ad0402

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/detail/single_pass.hpp, строка 335 · function

```
range_tuple boost::math::statistics::detail::gini_coefficient_parallel_impl::__anon9a1c64ad0402()
```

Лямбда AST · строки 335–337

```
334 Захват лямбды — [it, last, num_threads, elements_per_thread]
336 Возвращает gini_range_fraction<range_tuple>(it, last, (num_threads - 1)*elements_per_thread)
```

<a id="sym-1691235"></a>

## boost::math::statistics::detail::mode_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/detail/single_pass.hpp, строка 363 · function

```
OutputIterator boost::math::statistics::detail::mode_impl(ForwardIterator first,ForwardIterator last,OutputIterator output)
```

AST · строки 363–398

```
365 Операция — using Z = typename std::iterator_traits<ForwardIterator>::value_type;
366 Операция — using Size = typename std::iterator_traits<ForwardIterator>::difference_type;
368 Объявляет — std::vector<Z> modes {};
369 Вызывает modes.reserve(16)
370 Объявляет — Size max_counter {0};
372 Цикл с условием — while(first != last)
374   Объявляет — Size current_count {0};
375   Объявляет — ForwardIterator end_it {first};
376   Цикл с условием — while(end_it != last && *end_it == *first)
378     Операция — ++current_count
379     Операция — ++end_it
382   Если (current_count > max_counter)
384     Вызывает modes.resize(1)
385     Записывает в modes[0] значение *first
386     Записывает в max_counter значение current_count
389   Иначе
389     Если (current_count == max_counter)
391       Вызывает modes.emplace_back(*first)
394   Записывает в first значение end_it
397 Возвращает std::move(modes.begin(), modes.end(), output)
```

<a id="sym-1691236"></a>

## boost::math::statistics::detail::simple_ordinary_least_squares_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/linear_regression.hpp, строка 25 · function

```
ReturnType boost::math::statistics::detail::simple_ordinary_least_squares_impl(RandomAccessContainer const & x,RandomAccessContainer const & y)
```

AST · строки 25–54

```
28 Операция — using Real = typename std::tuple_element<0, ReturnType>::type;
29 Если (x.size() <= 1)
31   Выбрасывает исключение — throw std::domain_error("At least 2 samples are required to perform a linear regression.");
34 Если (x.size() != y.size())
36   Выбрасывает исключение — throw std::domain_error("The same number of samples must be in the independent and dependent variable.");
38 Объявляет — std::tuple<Real, Real, Real> temp = boost::math::statistics::means_and_covariance(x, y);
39 Объявляет — Real mu_x = std::get<0>(temp);
40 Объявляет — Real mu_y = std::get<1>(temp);
41 Объявляет — Real cov_xy = std::get<2>(temp);
43 Объявляет — Real var_x = boost::math::statistics::variance(x);
45 Если (var_x <= 0)
46   Выбрасывает исключение — throw std::domain_error("Independent variable has no variance; this breaks linear regression.");
50 Объявляет — Real c1 = cov_xy/var_x;
51 Объявляет — Real c0 = mu_y - c1*mu_x;
53 Возвращает std::make_pair(c0, c1)
```

<a id="sym-1691237"></a>

## boost::math::statistics::detail::simple_ordinary_least_squares_with_R_squared_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/linear_regression.hpp, строка 57 · function

```
ReturnType boost::math::statistics::detail::simple_ordinary_least_squares_with_R_squared_impl(RandomAccessContainer const & x,RandomAccessContainer const & y)
```

AST · строки 57–102

```
60 Операция — using Real = typename std::tuple_element<0, ReturnType>::type;
61 Если (x.size() <= 1)
63   Выбрасывает исключение — throw std::domain_error("At least 2 samples are required to perform a linear regression.");
66 Если (x.size() != y.size())
68   Выбрасывает исключение — throw std::domain_error("The same number of samples must be in the independent and dependent variable.");
70 Объявляет — std::tuple<Real, Real, Real> temp = boost::math::statistics::means_and_covariance(x, y);
71 Объявляет — Real mu_x = std::get<0>(temp);
72 Объявляет — Real mu_y = std::get<1>(temp);
73 Объявляет — Real cov_xy = std::get<2>(temp);
75 Объявляет — Real var_x = boost::math::statistics::variance(x);
77 Если (var_x <= 0)
78   Выбрасывает исключение — throw std::domain_error("Independent variable has no variance; this breaks linear regression.");
82 Объявляет — Real c1 = cov_xy/var_x;
83 Объявляет — Real c0 = mu_y - c1*mu_x;
85 Объявляет — Real squared_residuals = 0;
86 Объявляет — Real squared_mean_deviation = 0;
87 Цикл — for(decltype(y.size()) i = 0; i < y.size(); ++i)
88   Обновляет squared_mean_deviation операцией += с (y[i] - mu_y)*(y[i]-mu_y)
89   Объявляет — Real ei = (c0 + c1*x[i]) - y[i];
90   Обновляет squared_residuals операцией += с ei*ei
93 Объявляет — Real Rsquared;
94 Если (squared_mean_deviation == 0)
96   Записывает в Rsquared значение 1
97 Иначе
98   Записывает в Rsquared значение 1 - squared_residuals/squared_mean_deviation
101 Возвращает std::make_tuple(c0, c1, Rsquared)
```

<a id="sym-1691238"></a>

## boost::math::statistics::simple_ordinary_least_squares

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/linear_regression.hpp, строка 107 · function

```
std::pair<double,double> boost::math::statistics::simple_ordinary_least_squares(RandomAccessContainer const & x,RandomAccessContainer const & y)
```

AST · строки 107–110

```
109 Возвращает detail::simple_ordinary_least_squares_impl<std::pair<double, double>>(x, y)
```

<a id="sym-1691239"></a>

## boost::math::statistics::simple_ordinary_least_squares

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/linear_regression.hpp, строка 114 · function

```
std::pair<Real,Real> boost::math::statistics::simple_ordinary_least_squares(RandomAccessContainer const & x,RandomAccessContainer const & y)
```

AST · строки 114–117

```
116 Возвращает detail::simple_ordinary_least_squares_impl<std::pair<Real, Real>>(x, y)
```

<a id="sym-1691240"></a>

## boost::math::statistics::simple_ordinary_least_squares_with_R_squared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/linear_regression.hpp, строка 121 · function

```
std::tuple<double,double,double> boost::math::statistics::simple_ordinary_least_squares_with_R_squared(RandomAccessContainer const & x,RandomAccessContainer const & y)
```

AST · строки 121–124

```
123 Возвращает detail::simple_ordinary_least_squares_with_R_squared_impl<std::tuple<double, double, double>>(x, y)
```

<a id="sym-1691241"></a>

## boost::math::statistics::simple_ordinary_least_squares_with_R_squared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/linear_regression.hpp, строка 128 · function

```
std::tuple<Real,Real,Real> boost::math::statistics::simple_ordinary_least_squares_with_R_squared(RandomAccessContainer const & x,RandomAccessContainer const & y)
```

AST · строки 128–131

```
130 Возвращает detail::simple_ordinary_least_squares_with_R_squared_impl<std::tuple<Real, Real, Real>>(x, y)
```

<a id="sym-1691242"></a>

## boost::math::statistics::ljung_box

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/ljung_box.hpp, строка 18 · function

```
auto boost::math::statistics::ljung_box(RandomAccessIterator begin,RandomAccessIterator end,int64_t lags=-1,int64_t fit_dof=0)
```

AST · строки 18–61

```
19 Операция — using Real = typename std::iterator_traits<RandomAccessIterator>::value_type;
20 Объявляет — int64_t n = std::distance(begin, end);
21 Если (lags >= n)
22   Выбрасывает исключение — throw std::domain_error("Number of lags must be < number of elements in array.");
25 Если (lags == -1)
27   Записывает в lags значение static_cast<int64_t>(std::ceil(std::log(Real(n))))
30 Если (lags <= 0)
31   Выбрасывает исключение — throw std::domain_error("Must have at least one lag.");
34 Объявляет — auto mu = boost::math::statistics::mean(begin, end);
36 Объявляет — std::vector<Real> r(lags + 1, Real(0));
37 Цикл — for (size_t i = 0; i < r.size(); ++i)
38   Цикл — for (auto it = begin + i; it != end; ++it)
39     Объявляет — Real ak = *(it) - mu;
40     Объявляет — Real akml = *(it-i) - mu;
41     Обновляет r[i] операцией += с ak*akml
45 Объявляет — Real Q = 0;
47 Цикл — for (size_t k = 1; k < r.size(); ++k)
48   Обновляет Q операцией += с r[k]*r[k]/(r[0]*r[0]*(n-k))
50 Обновляет Q операцией *= с n*(n+2)
52 Операция — typedef boost::math::policies::policy< boost::math::policies::promote_float<false>, boost::math::policies::promote_double<false> > no_promote_policy;
57 Объявляет — auto chi = boost::math::chi_squared_distribution<Real, no_promote_policy>(Real(lags - fit_dof));
59 Объявляет — Real pvalue = 1 - boost::math::cdf(chi, Q);
60 Возвращает std::make_pair(Q, pvalue)
```

<a id="sym-1691243"></a>

## boost::math::statistics::ljung_box

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/ljung_box.hpp, строка 65 · function

```
auto boost::math::statistics::ljung_box(RandomAccessContainer const & v,int64_t lags=-1,int64_t fit_dof=0)
```

AST · строки 65–67

```
66 Возвращает ljung_box(v.begin(), v.end(), lags, fit_dof)
```

<a id="sym-1691244"></a>

## boost::math::statistics::runs_above_and_below_threshold

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/runs_test.hpp, строка 20 · function

```
auto boost::math::statistics::runs_above_and_below_threshold(RandomAccessContainer const & v,typename RandomAccessContainer::value_type threshold)
```

AST · строки 20–104

```
23 Операция — using Real = typename RandomAccessContainer::value_type;
24 Объявляет — using std::sqrt;
25 Объявляет — using std::abs;
26 Если (v.size() <= 1)
28   Выбрасывает исключение — throw std::domain_error("At least 2 samples are required to get number of runs.");
30 Операция — typedef boost::math::policies::policy< boost::math::policies::promote_float<false>, boost::math::policies::promote_double<false> > no_promote_policy;
35 Объявляет — decltype(v.size()) nabove = 0;
36 Объявляет — decltype(v.size()) nbelow = 0;
38 Объявляет — decltype(v.size()) imin = 0;
41 Цикл с условием — while (imin < v.size() && v[imin] == threshold)
42   Операция — ++imin
46 Если (imin == v.size())
47   Возвращает std::make_pair(std::numeric_limits<Real>::quiet_NaN(), Real(0))
50 Объявляет — bool run_up = (v[imin] > threshold);
51 Если (run_up)
52   Операция — ++nabove
53 Иначе
54   Операция — ++nbelow
56 Объявляет — decltype(v.size()) runs = 1;
57 Цикл — for (decltype(v.size()) i = imin + 1; i < v.size(); ++i)
58   Если (v[i] == threshold)
60     Переходит к следующей итерации — continue;
62   Объявляет — bool above = (v[i] > threshold);
63   Если (above)
64     Операция — ++nabove
65   Иначе
66     Операция — ++nbelow
68   Если (run_up == above)
69     Переходит к следующей итерации — continue;
71   Иначе
72     Записывает в run_up значение above
73     Операция — runs++
78 Объявляет — Real n = nabove + nbelow;
80 Объявляет — Real expected_runs = Real(1) + Real(2*nabove*nbelow)/Real(n);
81 Объявляет — Real variance = 2*nabove*nbelow*(2*nabove*nbelow-n)/Real(n*n*(n-1));
84 Если (variance == 0)
86   Если (runs == expected_runs)
88     Объявляет — Real statistic = 0;
89     Объявляет — Real pvalue = 1;
90     Возвращает std::make_pair(statistic, pvalue)
92   Иначе
94     Возвращает std::make_pair(std::numeric_limits<Real>::quiet_NaN(), Real(0))
98 Объявляет — Real sd = sqrt(variance);
99 Объявляет — Real statistic = (runs - expected_runs)/sd;
101 Объявляет — auto normal = boost::math::normal_distribution<Real, no_promote_policy>(0,1);
102 Объявляет — Real pvalue = 2*boost::math::cdf(normal, -abs(statistic));
103 Возвращает std::make_pair(statistic, pvalue)
```

<a id="sym-1691245"></a>

## boost::math::statistics::runs_above_and_below_median

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/runs_test.hpp, строка 107 · function

```
auto boost::math::statistics::runs_above_and_below_median(RandomAccessContainer const & v)
```

AST · строки 107–118

```
109 Операция — using Real = typename RandomAccessContainer::value_type;
110 Объявляет — using std::log;
111 Объявляет — using std::sqrt;
115 Объявляет — auto w = v;
116 Объявляет — Real median = boost::math::statistics::median(w);
117 Возвращает runs_above_and_below_threshold(v, median)
```

<a id="sym-1691246"></a>

## boost::math::statistics::absolute_gini_coefficient

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/signal_statistics.hpp, строка 27 · function

```
auto boost::math::statistics::absolute_gini_coefficient(ForwardIterator first,ForwardIterator last)
```

AST · строки 27–54

```
29 Объявляет — using std::abs;
30 Операция — using RealOrComplex = typename std::iterator_traits<ForwardIterator>::value_type;
31 Вызывает BOOST_MATH_ASSERT_MSG(first != last && std::next(first) != last, "Computation of the Gini coefficient requires at least two samples.")
33 Вызывает std::sort(first, last, [](RealOrComplex a, RealOrComplex b) { return abs(b) > abs(a); })
36 Объявляет — decltype(abs(*first)) i = 1;
37 Объявляет — decltype(abs(*first)) num = 0;
38 Объявляет — decltype(abs(*first)) denom = 0;
39 Цикл — for (auto it = first; it != last; ++it)
41   Объявляет — decltype(abs(*first)) tmp = abs(*it);
42   Обновляет num операцией += с tmp*i
43   Обновляет denom операцией += с tmp
44   Операция — ++i
48 Если (denom == 0)
50   Объявляет — decltype(abs(*first)) zero = 0;
51   Возвращает zero
53 Возвращает ((2*num)/denom - i)/(i-1)
```

<a id="sym-1691247"></a>

## boost::math::statistics::absolute_gini_coefficient::__anon03015fdb0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/signal_statistics.hpp, строка 33 · function

```
boost::math::statistics::absolute_gini_coefficient::__anon03015fdb0102(RealOrComplex a, RealOrComplex b)
```

Лямбда AST · строки 33–33

```
33 Захват лямбды — []
33 Возвращает abs(b) > abs(a)
```

<a id="sym-1691248"></a>

## boost::math::statistics::absolute_gini_coefficient

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/signal_statistics.hpp, строка 57 · function

```
auto boost::math::statistics::absolute_gini_coefficient(RandomAccessContainer & v)
```

AST · строки 57–60

```
59 Возвращает boost::math::statistics::absolute_gini_coefficient(v.begin(), v.end())
```

<a id="sym-1691249"></a>

## boost::math::statistics::sample_absolute_gini_coefficient

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/signal_statistics.hpp, строка 63 · function

```
auto boost::math::statistics::sample_absolute_gini_coefficient(ForwardIterator first,ForwardIterator last)
```

AST · строки 63–67

```
65 Объявляет — size_t n = std::distance(first, last);
66 Возвращает n*boost::math::statistics::absolute_gini_coefficient(first, last)/(n-1)
```

<a id="sym-1691250"></a>

## boost::math::statistics::sample_absolute_gini_coefficient

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/signal_statistics.hpp, строка 70 · function

```
auto boost::math::statistics::sample_absolute_gini_coefficient(RandomAccessContainer & v)
```

AST · строки 70–73

```
72 Возвращает boost::math::statistics::sample_absolute_gini_coefficient(v.begin(), v.end())
```

<a id="sym-1691251"></a>

## boost::math::statistics::hoyer_sparsity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/signal_statistics.hpp, строка 79 · function

```
auto boost::math::statistics::hoyer_sparsity(const ForwardIterator first,const ForwardIterator last)
```

AST · строки 79–125

```
81 Операция — using T = typename std::iterator_traits<ForwardIterator>::value_type;
82 Объявляет — using std::abs;
83 Объявляет — using std::sqrt;
84 Вызывает BOOST_MATH_ASSERT_MSG(first != last && std::next(first) != last, "Computation of the Hoyer sparsity requires at least two samples.")
86 Если (std::is_unsigned<T>::value)
88   Объявляет — T l1 = 0;
89   Объявляет — T l2 = 0;
90   Объявляет — size_t n = 0;
91   Цикл — for (auto it = first; it != last; ++it)
93     Обновляет l1 операцией += с *it
94     Обновляет l2 операцией += с (*it)*(*it)
95     Обновляет n операцией += с 1
98   Объявляет — double rootn = sqrt(n);
99   Возвращает (rootn - l1/sqrt(l2) )/ (rootn - 1)
101 Иначе
102   Объявляет — decltype(abs(*first)) l1 = 0;
103   Объявляет — decltype(abs(*first)) l2 = 0;
106   Объявляет — size_t n = 0;
107   Цикл — for (auto it = first; it != last; ++it)
109     Объявляет — decltype(abs(*first)) tmp = abs(*it);
110     Обновляет l1 операцией += с tmp
111     Обновляет l2 операцией += с tmp*tmp
112     Обновляет n операцией += с 1
114   Если (std::is_integral<T>::value)
116     Объявляет — double rootn = sqrt(n);
117     Возвращает (rootn - l1/sqrt(l2) )/ (rootn - 1)
119   Иначе
121     Объявляет — decltype(abs(*first)) rootn = sqrt(static_cast<decltype(abs(*first))>(n));
122     Возвращает (rootn - l1/sqrt(l2) )/ (rootn - 1)
```

<a id="sym-1691252"></a>

## boost::math::statistics::hoyer_sparsity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/signal_statistics.hpp, строка 128 · function

```
auto boost::math::statistics::hoyer_sparsity(Container const & v)
```

AST · строки 128–131

```
130 Возвращает boost::math::statistics::hoyer_sparsity(v.cbegin(), v.cend())
```

<a id="sym-1691253"></a>

## boost::math::statistics::oracle_snr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/signal_statistics.hpp, строка 135 · function

```
auto boost::math::statistics::oracle_snr(Container const & signal,Container const & noisy_signal)
```

AST · строки 135–201

```
137 Операция — using Real = typename Container::value_type;
138 Вызывает BOOST_MATH_ASSERT_MSG(signal.size() == noisy_signal.size(), "Signal and noisy_signal must be have the same number of elements.")
140 Если (std::is_integral<Real>::value)
142   Объявляет — double numerator = 0;
143   Объявляет — double denominator = 0;
144   Цикл — for (size_t i = 0; i < signal.size(); ++i)
146     Обновляет numerator операцией += с signal[i]*signal[i]
147     Обновляет denominator операцией += с (noisy_signal[i] - signal[i])*(noisy_signal[i] - signal[i])
149   Если (numerator == 0 && denominator == 0)
151     Возвращает std::numeric_limits<double>::quiet_NaN()
153   Если (denominator == 0)
155     Возвращает std::numeric_limits<double>::infinity()
157   Возвращает numerator/denominator
159 Иначе
159   Если (boost::math::tools::is_complex_type<Real>::value)
162     Объявляет — using std::norm;
163     Объявляет — typename Real::value_type numerator = 0;
164     Объявляет — typename Real::value_type denominator = 0;
165     Цикл — for (size_t i = 0; i < signal.size(); ++i)
167       Обновляет numerator операцией += с norm(signal[i])
168       Обновляет denominator операцией += с norm(noisy_signal[i] - signal[i])
170     Если (numerator == 0 && denominator == 0)
172       Возвращает std::numeric_limits<typename Real::value_type>::quiet_NaN()
174     Если (denominator == 0)
176       Возвращает std::numeric_limits<typename Real::value_type>::infinity()
179     Возвращает numerator/denominator
181   Иначе
183     Объявляет — Real numerator = 0;
184     Объявляет — Real denominator = 0;
185     Цикл — for (size_t i = 0; i < signal.size(); ++i)
187       Обновляет numerator операцией += с signal[i]*signal[i]
188       Обновляет denominator операцией += с (signal[i] - noisy_signal[i])*(signal[i] - noisy_signal[i])
190     Если (numerator == 0 && denominator == 0)
192       Возвращает std::numeric_limits<Real>::quiet_NaN()
194     Если (denominator == 0)
196       Возвращает std::numeric_limits<Real>::infinity()
199     Возвращает numerator/denominator
```

<a id="sym-1691254"></a>

## boost::math::statistics::mean_invariant_oracle_snr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/signal_statistics.hpp, строка 204 · function

```
auto boost::math::statistics::mean_invariant_oracle_snr(Container const & signal,Container const & noisy_signal)
```

AST · строки 204–229

```
206 Операция — using Real = typename Container::value_type;
207 Вызывает BOOST_MATH_ASSERT_MSG(signal.size() == noisy_signal.size(), "Signal and noisy signal must be have the same number of elements.")
209 Объявляет — Real mu = boost::math::statistics::mean(signal);
210 Объявляет — Real numerator = 0;
211 Объявляет — Real denominator = 0;
212 Цикл — for (size_t i = 0; i < signal.size(); ++i)
214   Объявляет — Real tmp = signal[i] - mu;
215   Обновляет numerator операцией += с tmp*tmp
216   Обновляет denominator операцией += с (signal[i] - noisy_signal[i])*(signal[i] - noisy_signal[i])
218 Если (numerator == 0 && denominator == 0)
220   Возвращает std::numeric_limits<Real>::quiet_NaN()
222 Если (denominator == 0)
224   Возвращает std::numeric_limits<Real>::infinity()
227 Возвращает numerator/denominator
```

<a id="sym-1691255"></a>

## boost::math::statistics::mean_invariant_oracle_snr_db

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/signal_statistics.hpp, строка 232 · function

```
auto boost::math::statistics::mean_invariant_oracle_snr_db(Container const & signal,Container const & noisy_signal)
```

AST · строки 232–236

```
234 Объявляет — using std::log10;
235 Возвращает 10*log10(boost::math::statistics::mean_invariant_oracle_snr(signal, noisy_signal))
```

<a id="sym-1691256"></a>

## boost::math::statistics::oracle_snr_db

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/signal_statistics.hpp, строка 241 · function

```
auto boost::math::statistics::oracle_snr_db(Container const & signal,Container const & noisy_signal)
```

AST · строки 241–245

```
243 Объявляет — using std::log10;
244 Возвращает 10*log10(boost::math::statistics::oracle_snr(signal, noisy_signal))
```

<a id="sym-1691257"></a>

## boost::math::statistics::m2m4_snr_estimator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/signal_statistics.hpp, строка 252 · function

```
auto boost::math::statistics::m2m4_snr_estimator(ForwardIterator first,ForwardIterator last,decltype(* first) estimated_signal_kurtosis=1,decltype(* first) estimated_noise_kurtosis=3)
```

AST · строки 252–326

```
254 Вызывает BOOST_MATH_ASSERT_MSG(estimated_signal_kurtosis > 0, "The estimated signal kurtosis must be positive")
255 Вызывает BOOST_MATH_ASSERT_MSG(estimated_noise_kurtosis > 0, "The estimated noise kurtosis must be positive.")
256 Операция — using Real = typename std::iterator_traits<ForwardIterator>::value_type;
257 Объявляет — using std::sqrt;
258 Если (std::is_floating_point<Real>::value || std::numeric_limits<Real>::max_exponent)
269   Объявляет — auto [M1, M2, M3, M4] = boost::math::statistics::first_four_moments(first, last);
270   Если (M4 == 0)
273     Возвращает std::numeric_limits<Real>::infinity()
276   Объявляет — auto kw = estimated_noise_kurtosis;
277   Объявляет — auto ka = estimated_signal_kurtosis;
279   Объявляет — Real a = (ka+kw-6);
280   Объявляет — Real bs = 2*M2*(3-kw);
281   Объявляет — Real cs = kw*M2*M2 - M4;
282   Объявляет — Real bn = 2*M2*(3-ka);
283   Объявляет — Real cn = ka*M2*M2 - M4;
284   Объявляет — auto [S0, S1] = boost::math::tools::quadratic_roots(a, bs, cs);
285   Если (S1 > 0)
287     Объявляет — auto N = M2 - S1;
288     Если (N > 0)
290       Возвращает S1/N
292     Если (S0 > 0)
294       Записывает в N значение M2 - S0
295       Если (N > 0)
297         Возвращает S0/N
301   Объявляет — auto [N0, N1] = boost::math::tools::quadratic_roots(a, bn, cn);
302   Если (N1 > 0)
304     Объявляет — auto S = M2 - N1;
305     Если (S > 0)
307       Возвращает S/N1
309     Если (N0 > 0)
311       Записывает в S значение M2 - N0
312       Если (S > 0)
314         Возвращает S/N0
319   Возвращает std::numeric_limits<Real>::quiet_NaN()
321 Иначе
323   Вызывает BOOST_MATH_ASSERT_MSG(false, "The M2M4 estimator has not been implemented for this type.")
324   Возвращает std::numeric_limits<Real>::quiet_NaN()
```

<a id="sym-1691258"></a>

## boost::math::statistics::m2m4_snr_estimator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/signal_statistics.hpp, строка 329 · function

```
auto boost::math::statistics::m2m4_snr_estimator(Container const & noisy_signal,typename Container::value_type estimated_signal_kurtosis=1,typename Container::value_type estimated_noise_kurtosis=3)
```

AST · строки 329–332

```
331 Возвращает m2m4_snr_estimator(noisy_signal.cbegin(), noisy_signal.cend(), estimated_signal_kurtosis, estimated_noise_kurtosis)
```

<a id="sym-1691259"></a>

## boost::math::statistics::m2m4_snr_estimator_db

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/signal_statistics.hpp, строка 335 · function

```
auto boost::math::statistics::m2m4_snr_estimator_db(ForwardIterator first,ForwardIterator last,decltype(* first) estimated_signal_kurtosis=1,decltype(* first) estimated_noise_kurtosis=3)
```

AST · строки 335–339

```
337 Объявляет — using std::log10;
338 Возвращает 10*log10(m2m4_snr_estimator(first, last, estimated_signal_kurtosis, estimated_noise_kurtosis))
```

<a id="sym-1691260"></a>

## boost::math::statistics::m2m4_snr_estimator_db

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/signal_statistics.hpp, строка 343 · function

```
auto boost::math::statistics::m2m4_snr_estimator_db(Container const & noisy_signal,typename Container::value_type estimated_signal_kurtosis=1,typename Container::value_type estimated_noise_kurtosis=3)
```

AST · строки 343–347

```
345 Объявляет — using std::log10;
346 Возвращает 10*log10(m2m4_snr_estimator(noisy_signal, estimated_signal_kurtosis, estimated_noise_kurtosis))
```

<a id="sym-1691261"></a>

## boost::math::statistics::detail::one_sample_t_test_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/t_test.hpp, строка 23 · function

```
ReturnType boost::math::statistics::detail::one_sample_t_test_impl(T sample_mean,T sample_variance,T num_samples,T assumed_mean)
```

AST · строки 23–42

```
25 Операция — using Real = typename std::tuple_element<0, ReturnType>::type;
26 Объявляет — using std::sqrt;
27 Операция — typedef boost::math::policies::policy< boost::math::policies::promote_float<false>, boost::math::policies::promote_double<false> > no_promote_policy;
32 Объявляет — Real test_statistic = (sample_mean - assumed_mean)/sqrt(sample_variance/num_samples);
33 Объявляет — auto student = boost::math::students_t_distribution<Real, no_promote_policy>(num_samples - 1);
34 Объявляет — Real pvalue;
35 Если (test_statistic > 0)
36   Записывает в pvalue значение 2*boost::math::cdf<Real>(student, -test_statistic)
36   Операция — ;
38 Иначе
39   Записывает в pvalue значение 2*boost::math::cdf<Real>(student, test_statistic)
41 Возвращает std::make_pair(test_statistic, pvalue)
```

<a id="sym-1691262"></a>

## boost::math::statistics::detail::one_sample_t_test_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/t_test.hpp, строка 45 · function

```
ReturnType boost::math::statistics::detail::one_sample_t_test_impl(ForwardIterator begin,ForwardIterator end,typename std::iterator_traits<ForwardIterator>::value_type assumed_mean)
```

AST · строки 45–52

```
47 Операция — using Real = typename std::tuple_element<0, ReturnType>::type;
48 Объявляет — std::pair<Real, Real> temp = mean_and_sample_variance(begin, end);
49 Объявляет — Real mu = std::get<0>(temp);
50 Объявляет — Real s_sq = std::get<1>(temp);
51 Возвращает one_sample_t_test_impl<ReturnType>(mu, s_sq, Real(std::distance(begin, end)), Real(assumed_mean))
```

<a id="sym-1691263"></a>

## boost::math::statistics::detail::welchs_t_test_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/t_test.hpp, строка 56 · function

```
ReturnType boost::math::statistics::detail::welchs_t_test_impl(T mean_1,T variance_1,T size_1,T mean_2,T variance_2,T size_2)
```

AST · строки 56–82

```
58 Операция — using Real = typename std::tuple_element<0, ReturnType>::type;
59 Операция — using no_promote_policy = boost::math::policies::policy<boost::math::policies::promote_float<false>, boost::math::policies::promote_double<false>>;
60 Объявляет — using std::sqrt;
62 Объявляет — Real dof_num = (variance_1/size_1 + variance_2/size_2) * (variance_1/size_1 + variance_2/size_2);
63 Объявляет — Real dof_denom = ((variance_1/size_1) * (variance_1/size_1))/(size_1 - 1) + ((variance_2/size_2) * (variance_2/size_2))/(size_2 - 1);
65 Объявляет — Real dof = dof_num / dof_denom;
67 Объявляет — Real s_estimator = sqrt((variance_1/size_1) + (variance_2/size_2));
69 Объявляет — Real test_statistic = (static_cast<Real>(mean_1) - static_cast<Real>(mean_2))/s_estimator;
70 Объявляет — auto student = boost::math::students_t_distribution<Real, no_promote_policy>(dof);
71 Объявляет — Real pvalue;
72 Если (test_statistic > 0)
74   Записывает в pvalue значение 2*boost::math::cdf<Real>(student, -test_statistic)
74   Операция — ;
76 Иначе
78   Записывает в pvalue значение 2*boost::math::cdf<Real>(student, test_statistic)
81 Возвращает std::make_pair(test_statistic, pvalue)
```

<a id="sym-1691264"></a>

## boost::math::statistics::detail::two_sample_t_test_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/t_test.hpp, строка 86 · function

```
ReturnType boost::math::statistics::detail::two_sample_t_test_impl(T mean_1,T variance_1,T size_1,T mean_2,T variance_2,T size_2)
```

AST · строки 86–108

```
88 Операция — using Real = typename std::tuple_element<0, ReturnType>::type;
89 Операция — using no_promote_policy = boost::math::policies::policy<boost::math::policies::promote_float<false>, boost::math::policies::promote_double<false>>;
90 Объявляет — using std::sqrt;
92 Объявляет — Real dof = size_1 + size_2 - 2;
93 Объявляет — Real pooled_std_dev = sqrt(((size_1-1)*variance_1 + (size_2-1)*variance_2) / dof);
94 Объявляет — Real test_statistic = (mean_1-mean_2) / (pooled_std_dev*sqrt(1.0/static_cast<Real>(size_1) + 1.0/static_cast<Real>(size_2)));
96 Объявляет — auto student = boost::math::students_t_distribution<Real, no_promote_policy>(dof);
97 Объявляет — Real pvalue;
98 Если (test_statistic > 0)
100   Записывает в pvalue значение 2*boost::math::cdf<Real>(student, -test_statistic)
100   Операция — ;
102 Иначе
104   Записывает в pvalue значение 2*boost::math::cdf<Real>(student, test_statistic)
107 Возвращает std::make_pair(test_statistic, pvalue)
```

<a id="sym-1691265"></a>

## boost::math::statistics::detail::two_sample_t_test_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/t_test.hpp, строка 111 · function

```
ReturnType boost::math::statistics::detail::two_sample_t_test_impl(ForwardIterator begin_1,ForwardIterator end_1,ForwardIterator begin_2,ForwardIterator end_2)
```

AST · строки 111–136

```
113 Операция — using Real = typename std::tuple_element<0, ReturnType>::type;
114 Объявляет — using std::sqrt;
115 Объявляет — auto n1 = std::distance(begin_1, end_1);
116 Объявляет — auto n2 = std::distance(begin_2, end_2);
118 Объявляет — ReturnType temp_1 = mean_and_sample_variance(begin_1, end_1);
119 Объявляет — Real mean_1 = std::get<0>(temp_1);
120 Объявляет — Real variance_1 = std::get<1>(temp_1);
121 Объявляет — Real std_dev_1 = sqrt(variance_1);
123 Объявляет — ReturnType temp_2 = mean_and_sample_variance(begin_2, end_2);
124 Объявляет — Real mean_2 = std::get<0>(temp_2);
125 Объявляет — Real variance_2 = std::get<1>(temp_2);
126 Объявляет — Real std_dev_2 = sqrt(variance_2);
128 Если (std_dev_1 > 2 * std_dev_2 || std_dev_2 > 2 * std_dev_1)
130   Возвращает welchs_t_test_impl<ReturnType>(mean_1, variance_1, Real(n1), mean_2, variance_2, Real(n2))
132 Иначе
134   Возвращает two_sample_t_test_impl<ReturnType>(mean_1, variance_1, Real(n1), mean_2, variance_2, Real(n2))
```

<a id="sym-1691266"></a>

## boost::math::statistics::detail::paired_samples_t_test_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/t_test.hpp, строка 140 · function

```
ReturnType boost::math::statistics::detail::paired_samples_t_test_impl(ForwardIterator begin_1,ForwardIterator end_1,ForwardIterator begin_2,ForwardIterator end_2)
```

AST · строки 140–179

```
142 Операция — using Real = typename std::tuple_element<0, ReturnType>::type;
143 Операция — using no_promote_policy = boost::math::policies::policy<boost::math::policies::promote_float<false>, boost::math::policies::promote_double<false>>;
144 Объявляет — using std::sqrt;
146 Объявляет — std::vector<Real> delta;
147 Объявляет — ForwardIterator it_1 = begin_1;
148 Объявляет — ForwardIterator it_2 = begin_2;
149 Объявляет — std::size_t n = 0;
150 Цикл с условием — while(it_1 != end_1 && it_2 != end_2)
152   Вызывает delta.emplace_back(static_cast<Real>(*it_1++) - static_cast<Real>(*it_2++))
153   Операция — ++n
156 Если (it_1 != end_1 || it_2 != end_2)
158   Выбрасывает исключение — throw std::domain_error("Both sets must have the same number of values.");
161 Объявляет — std::pair<Real, Real> temp = mean_and_sample_variance(delta.begin(), delta.end());
162 Объявляет — Real delta_mean = std::get<0>(temp);
163 Объявляет — Real delta_std_dev = sqrt(std::get<1>(temp));
165 Объявляет — Real test_statistic = delta_mean/(delta_std_dev/sqrt(n));
167 Объявляет — auto student = boost::math::students_t_distribution<Real, no_promote_policy>(n - 1);
168 Объявляет — Real pvalue;
169 Если (test_statistic > 0)
171   Записывает в pvalue значение 2*boost::math::cdf<Real>(student, -test_statistic)
171   Операция — ;
173 Иначе
175   Записывает в pvalue значение 2*boost::math::cdf<Real>(student, test_statistic)
178 Возвращает std::make_pair(test_statistic, pvalue)
```

<a id="sym-1691267"></a>

## boost::math::statistics::one_sample_t_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/t_test.hpp, строка 183 · function

```
std::pair<double,double> boost::math::statistics::one_sample_t_test(Real sample_mean,Real sample_variance,Real num_samples,Real assumed_mean)
```

AST · строки 183–186

```
185 Возвращает detail::one_sample_t_test_impl<std::pair<double, double>>(sample_mean, sample_variance, num_samples, assumed_mean)
```

<a id="sym-1691268"></a>

## boost::math::statistics::one_sample_t_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/t_test.hpp, строка 189 · function

```
std::pair<Real,Real> boost::math::statistics::one_sample_t_test(Real sample_mean,Real sample_variance,Real num_samples,Real assumed_mean)
```

AST · строки 189–192

```
191 Возвращает detail::one_sample_t_test_impl<std::pair<Real, Real>>(sample_mean, sample_variance, num_samples, assumed_mean)
```

<a id="sym-1691269"></a>

## boost::math::statistics::one_sample_t_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/t_test.hpp, строка 196 · function

```
std::pair<double,double> boost::math::statistics::one_sample_t_test(ForwardIterator begin,ForwardIterator end,Real assumed_mean)
```

AST · строки 196–199

```
198 Возвращает detail::one_sample_t_test_impl<std::pair<double, double>>(begin, end, assumed_mean)
```

<a id="sym-1691270"></a>

## boost::math::statistics::one_sample_t_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/t_test.hpp, строка 203 · function

```
std::pair<Real,Real> boost::math::statistics::one_sample_t_test(ForwardIterator begin,ForwardIterator end,Real assumed_mean)
```

AST · строки 203–206

```
205 Возвращает detail::one_sample_t_test_impl<std::pair<Real, Real>>(begin, end, assumed_mean)
```

<a id="sym-1691271"></a>

## boost::math::statistics::one_sample_t_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/t_test.hpp, строка 210 · function

```
std::pair<double,double> boost::math::statistics::one_sample_t_test(Container const & v,Real assumed_mean)
```

AST · строки 210–213

```
212 Возвращает detail::one_sample_t_test_impl<std::pair<double, double>>(std::begin(v), std::end(v), assumed_mean)
```

<a id="sym-1691272"></a>

## boost::math::statistics::one_sample_t_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/t_test.hpp, строка 217 · function

```
std::pair<Real,Real> boost::math::statistics::one_sample_t_test(Container const & v,Real assumed_mean)
```

AST · строки 217–220

```
219 Возвращает detail::one_sample_t_test_impl<std::pair<Real, Real>>(std::begin(v), std::end(v), assumed_mean)
```

<a id="sym-1691273"></a>

## boost::math::statistics::two_sample_t_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/t_test.hpp, строка 224 · function

```
std::pair<double,double> boost::math::statistics::two_sample_t_test(ForwardIterator begin_1,ForwardIterator end_1,ForwardIterator begin_2,ForwardIterator end_2)
```

AST · строки 224–227

```
226 Возвращает detail::two_sample_t_test_impl<std::pair<double, double>>(begin_1, end_1, begin_2, end_2)
```

<a id="sym-1691274"></a>

## boost::math::statistics::two_sample_t_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/t_test.hpp, строка 231 · function

```
std::pair<Real,Real> boost::math::statistics::two_sample_t_test(ForwardIterator begin_1,ForwardIterator end_1,ForwardIterator begin_2,ForwardIterator end_2)
```

AST · строки 231–234

```
233 Возвращает detail::two_sample_t_test_impl<std::pair<Real, Real>>(begin_1, end_1, begin_2, end_2)
```

<a id="sym-1691275"></a>

## boost::math::statistics::two_sample_t_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/t_test.hpp, строка 237 · function

```
std::pair<double,double> boost::math::statistics::two_sample_t_test(Container const & u,Container const & v)
```

AST · строки 237–240

```
239 Возвращает detail::two_sample_t_test_impl<std::pair<double, double>>(std::begin(u), std::end(u), std::begin(v), std::end(v))
```

<a id="sym-1691276"></a>

## boost::math::statistics::two_sample_t_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/t_test.hpp, строка 243 · function

```
std::pair<Real,Real> boost::math::statistics::two_sample_t_test(Container const & u,Container const & v)
```

AST · строки 243–246

```
245 Возвращает detail::two_sample_t_test_impl<std::pair<Real, Real>>(std::begin(u), std::end(u), std::begin(v), std::end(v))
```

<a id="sym-1691277"></a>

## boost::math::statistics::paired_samples_t_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/t_test.hpp, строка 250 · function

```
std::pair<double,double> boost::math::statistics::paired_samples_t_test(ForwardIterator begin_1,ForwardIterator end_1,ForwardIterator begin_2,ForwardIterator end_2)
```

AST · строки 250–253

```
252 Возвращает detail::paired_samples_t_test_impl<std::pair<double, double>>(begin_1, end_1, begin_2, end_2)
```

<a id="sym-1691278"></a>

## boost::math::statistics::paired_samples_t_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/t_test.hpp, строка 257 · function

```
std::pair<Real,Real> boost::math::statistics::paired_samples_t_test(ForwardIterator begin_1,ForwardIterator end_1,ForwardIterator begin_2,ForwardIterator end_2)
```

AST · строки 257–260

```
259 Возвращает detail::paired_samples_t_test_impl<std::pair<Real, Real>>(begin_1, end_1, begin_2, end_2)
```

<a id="sym-1691279"></a>

## boost::math::statistics::paired_samples_t_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/t_test.hpp, строка 263 · function

```
std::pair<double,double> boost::math::statistics::paired_samples_t_test(Container const & u,Container const & v)
```

AST · строки 263–266

```
265 Возвращает detail::paired_samples_t_test_impl<std::pair<double, double>>(std::begin(u), std::end(u), std::begin(v), std::end(v))
```

<a id="sym-1691280"></a>

## boost::math::statistics::paired_samples_t_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/t_test.hpp, строка 269 · function

```
std::pair<Real,Real> boost::math::statistics::paired_samples_t_test(Container const & u,Container const & v)
```

AST · строки 269–272

```
271 Возвращает detail::paired_samples_t_test_impl<std::pair<Real, Real>>(std::begin(u), std::end(u), std::begin(v), std::end(v))
```

<a id="sym-1691281"></a>

## boost::math::statistics::mean

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 29 · function

```
auto boost::math::statistics::mean(ExecutionPolicy && exec,ForwardIterator first,ForwardIterator last)
```

AST · строки 29–56

```
31 Операция — using Real = typename std::iterator_traits<ForwardIterator>::value_type;
32 Вызывает BOOST_MATH_ASSERT_MSG(first != last, "At least one sample is required to compute the mean.")
34 Если (std::is_integral_v<Real>)
36   Если (std::is_same_v<std::remove_reference_t<decltype(exec)>, decltype(std::execution::seq)>)
38     Возвращает detail::mean_sequential_impl<double>(first, last)
40   Иначе
42     Возвращает std::reduce(exec, first, last, 0.0) / std::distance(first, last)
45 Иначе
47   Если (std::is_same_v<std::remove_reference_t<decltype(exec)>, decltype(std::execution::seq)>)
49     Возвращает detail::mean_sequential_impl<Real>(first, last)
51   Иначе
53     Возвращает std::reduce(exec, first, last, Real(0.0)) / Real(std::distance(first, last))
```

<a id="sym-1691282"></a>

## boost::math::statistics::mean

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 59 · function

```
auto boost::math::statistics::mean(ExecutionPolicy && exec,Container const & v)
```

AST · строки 59–62

```
61 Возвращает mean(exec, std::cbegin(v), std::cend(v))
```

<a id="sym-1691283"></a>

## boost::math::statistics::mean

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 65 · function

```
auto boost::math::statistics::mean(ForwardIterator first,ForwardIterator last)
```

Возвращает результат mean с аргументами std::execution::seq, first, last. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–68

```
67 Возвращает mean(std::execution::seq, first, last)
```

<a id="sym-1691284"></a>

## boost::math::statistics::mean

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 71 · function

```
auto boost::math::statistics::mean(Container const & v)
```

AST · строки 71–74

```
73 Возвращает mean(std::execution::seq, std::cbegin(v), std::cend(v))
```

<a id="sym-1691285"></a>

## boost::math::statistics::variance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 77 · function

```
auto boost::math::statistics::variance(ExecutionPolicy && exec,ForwardIterator first,ForwardIterator last)
```

AST · строки 77–105

```
79 Операция — using Real = typename std::iterator_traits<ForwardIterator>::value_type;
81 Если (std::is_integral_v<Real>)
83   Если (std::is_same_v<std::remove_reference_t<decltype(exec)>, decltype(std::execution::seq)>)
85     Возвращает std::get<2>(detail::variance_sequential_impl<std::tuple<double, double, double, double>>(first, last))
87   Иначе
89     Объявляет — const auto results = detail::first_four_moments_parallel_impl<std::tuple<double, double, double, double, double>>(first, last);
90     Возвращает std::get<1>(results) / std::get<4>(results)
93 Иначе
95   Если (std::is_same_v<std::remove_reference_t<decltype(exec)>, decltype(std::execution::seq)>)
97     Возвращает std::get<2>(detail::variance_sequential_impl<std::tuple<Real, Real, Real, Real>>(first, last))
99   Иначе
101     Объявляет — const auto results = detail::first_four_moments_parallel_impl<std::tuple<Real, Real, Real, Real, Real>>(first, last);
102     Возвращает std::get<1>(results) / std::get<4>(results)
```

<a id="sym-1691286"></a>

## boost::math::statistics::variance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 108 · function

```
auto boost::math::statistics::variance(ExecutionPolicy && exec,Container const & v)
```

AST · строки 108–111

```
110 Возвращает variance(exec, std::cbegin(v), std::cend(v))
```

<a id="sym-1691287"></a>

## boost::math::statistics::variance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 114 · function

```
auto boost::math::statistics::variance(ForwardIterator first,ForwardIterator last)
```

Возвращает результат variance с аргументами std::execution::seq, first, last. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–117

```
116 Возвращает variance(std::execution::seq, first, last)
```

<a id="sym-1691288"></a>

## boost::math::statistics::variance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 120 · function

```
auto boost::math::statistics::variance(Container const & v)
```

AST · строки 120–123

```
122 Возвращает variance(std::execution::seq, std::cbegin(v), std::cend(v))
```

<a id="sym-1691289"></a>

## boost::math::statistics::sample_variance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 126 · function

```
auto boost::math::statistics::sample_variance(ExecutionPolicy && exec,ForwardIterator first,ForwardIterator last)
```

AST · строки 126–131

```
128 Объявляет — const auto n = std::distance(first, last);
129 Вызывает BOOST_MATH_ASSERT_MSG(n > 1, "At least two samples are required to compute the sample variance.")
130 Возвращает n*variance(exec, first, last)/(n-1)
```

<a id="sym-1691290"></a>

## boost::math::statistics::sample_variance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 134 · function

```
auto boost::math::statistics::sample_variance(ExecutionPolicy && exec,Container const & v)
```

AST · строки 134–137

```
136 Возвращает sample_variance(exec, std::cbegin(v), std::cend(v))
```

<a id="sym-1691291"></a>

## boost::math::statistics::sample_variance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 140 · function

```
auto boost::math::statistics::sample_variance(ForwardIterator first,ForwardIterator last)
```

Возвращает результат sample_variance с аргументами std::execution::seq, first, last. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–143

```
142 Возвращает sample_variance(std::execution::seq, first, last)
```

<a id="sym-1691292"></a>

## boost::math::statistics::sample_variance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 146 · function

```
auto boost::math::statistics::sample_variance(Container const & v)
```

AST · строки 146–149

```
148 Возвращает sample_variance(std::execution::seq, std::cbegin(v), std::cend(v))
```

<a id="sym-1691293"></a>

## boost::math::statistics::mean_and_sample_variance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 152 · function

```
auto boost::math::statistics::mean_and_sample_variance(ExecutionPolicy && exec,ForwardIterator first,ForwardIterator last)
```

AST · строки 152–182

```
154 Операция — using Real = typename std::iterator_traits<ForwardIterator>::value_type;
156 Если (std::is_integral_v<Real>)
158   Если (std::is_same_v<std::remove_reference_t<decltype(exec)>, decltype(std::execution::seq)>)
160     Объявляет — const auto results = detail::variance_sequential_impl<std::tuple<double, double, double, double>>(first, last);
161     Возвращает std::make_pair(std::get<0>(results), std::get<2>(results)*std::get<3>(results)/(std::get<3>(results)-1.0))
163   Иначе
165     Объявляет — const auto results = detail::first_four_moments_parallel_impl<std::tuple<double, double, double, double, double>>(first, last);
166     Возвращает std::make_pair(std::get<0>(results), std::get<1>(results) / (std::get<4>(results)-1.0))
169 Иначе
171   Если (std::is_same_v<std::remove_reference_t<decltype(exec)>, decltype(std::execution::seq)>)
173     Объявляет — const auto results = detail::variance_sequential_impl<std::tuple<Real, Real, Real, Real>>(first, last);
174     Возвращает std::make_pair(std::get<0>(results), std::get<2>(results)*std::get<3>(results)/(std::get<3>(results)-Real(1)))
176   Иначе
178     Объявляет — const auto results = detail::first_four_moments_parallel_impl<std::tuple<Real, Real, Real, Real, Real>>(first, last);
179     Возвращает std::make_pair(std::get<0>(results), std::get<1>(results) / (std::get<4>(results)-Real(1)))
```

<a id="sym-1691294"></a>

## boost::math::statistics::mean_and_sample_variance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 185 · function

```
auto boost::math::statistics::mean_and_sample_variance(ExecutionPolicy && exec,Container const & v)
```

AST · строки 185–188

```
187 Возвращает mean_and_sample_variance(exec, std::cbegin(v), std::cend(v))
```

<a id="sym-1691295"></a>

## boost::math::statistics::mean_and_sample_variance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 191 · function

```
auto boost::math::statistics::mean_and_sample_variance(ForwardIterator first,ForwardIterator last)
```

Возвращает результат mean_and_sample_variance с аргументами std::execution::seq, first, last. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 191–194

```
193 Возвращает mean_and_sample_variance(std::execution::seq, first, last)
```

<a id="sym-1691296"></a>

## boost::math::statistics::mean_and_sample_variance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 197 · function

```
auto boost::math::statistics::mean_and_sample_variance(Container const & v)
```

AST · строки 197–200

```
199 Возвращает mean_and_sample_variance(std::execution::seq, std::cbegin(v), std::cend(v))
```

<a id="sym-1691297"></a>

## boost::math::statistics::first_four_moments

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 203 · function

```
auto boost::math::statistics::first_four_moments(ExecutionPolicy && exec,ForwardIterator first,ForwardIterator last)
```

AST · строки 203–237

```
205 Операция — using Real = typename std::iterator_traits<ForwardIterator>::value_type;
207 Если (std::is_integral_v<Real>)
209   Если (std::is_same_v<std::remove_reference_t<decltype(exec)>, decltype(std::execution::seq)>)
211     Объявляет — const auto results = detail::first_four_moments_sequential_impl<std::tuple<double, double, double, double, double>>(first, last);
212     Возвращает std::make_tuple(std::get<0>(results), std::get<1>(results) / std::get<4>(results), std::get<2>(results) / std::get<4>(results), std::get<3>(results) / std::get<4>(results))
215   Иначе
217     Объявляет — const auto results = detail::first_four_moments_parallel_impl<std::tuple<double, double, double, double, double>>(first, last);
218     Возвращает std::make_tuple(std::get<0>(results), std::get<1>(results) / std::get<4>(results), std::get<2>(results) / std::get<4>(results), std::get<3>(results) / std::get<4>(results))
222 Иначе
224   Если (std::is_same_v<std::remove_reference_t<decltype(exec)>, decltype(std::execution::seq)>)
226     Объявляет — const auto results = detail::first_four_moments_sequential_impl<std::tuple<Real, Real, Real, Real, Real>>(first, last);
227     Возвращает std::make_tuple(std::get<0>(results), std::get<1>(results) / std::get<4>(results), std::get<2>(results) / std::get<4>(results), std::get<3>(results) / std::get<4>(results))
230   Иначе
232     Объявляет — const auto results = detail::first_four_moments_parallel_impl<std::tuple<Real, Real, Real, Real, Real>>(first, last);
233     Возвращает std::make_tuple(std::get<0>(results), std::get<1>(results) / std::get<4>(results), std::get<2>(results) / std::get<4>(results), std::get<3>(results) / std::get<4>(results))
```

<a id="sym-1691298"></a>

## boost::math::statistics::first_four_moments

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 240 · function

```
auto boost::math::statistics::first_four_moments(ExecutionPolicy && exec,Container const & v)
```

AST · строки 240–243

```
242 Возвращает first_four_moments(exec, std::cbegin(v), std::cend(v))
```

<a id="sym-1691299"></a>

## boost::math::statistics::first_four_moments

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 246 · function

```
auto boost::math::statistics::first_four_moments(ForwardIterator first,ForwardIterator last)
```

Возвращает результат first_four_moments с аргументами std::execution::seq, first, last. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 246–249

```
248 Возвращает first_four_moments(std::execution::seq, first, last)
```

<a id="sym-1691300"></a>

## boost::math::statistics::first_four_moments

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 252 · function

```
auto boost::math::statistics::first_four_moments(Container const & v)
```

AST · строки 252–255

```
254 Возвращает first_four_moments(std::execution::seq, std::cbegin(v), std::cend(v))
```

<a id="sym-1691301"></a>

## boost::math::statistics::skewness

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 259 · function

```
auto boost::math::statistics::skewness(ExecutionPolicy && exec,ForwardIterator first,ForwardIterator last)
```

AST · строки 259–299

```
261 Операция — using Real = typename std::iterator_traits<ForwardIterator>::value_type;
262 Объявляет — using std::sqrt;
264 Если (std::is_same_v<std::remove_reference_t<decltype(exec)>, decltype(std::execution::seq)>)
266   Если (std::is_integral_v<Real>)
268     Возвращает detail::skewness_sequential_impl<double>(first, last)
270   Иначе
272     Возвращает detail::skewness_sequential_impl<Real>(first, last)
275 Иначе
277   Объявляет — const auto [M1, M2, M3, M4] = first_four_moments(exec, first, last);
278   Объявляет — const auto n = std::distance(first, last);
279   Объявляет — const auto var = M2/(n-1);
281   Если (M2 == 0)
285     Если (std::is_integral_v<Real>)
287       Возвращает static_cast<double>(0)
289     Иначе
291       Возвращает Real(0)
294   Иначе
296     Возвращает M3/(M2*sqrt(var)) / Real(2)
```

<a id="sym-1691302"></a>

## boost::math::statistics::skewness

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 302 · function

```
auto boost::math::statistics::skewness(ExecutionPolicy && exec,Container & v)
```

AST · строки 302–305

```
304 Возвращает skewness(exec, std::cbegin(v), std::cend(v))
```

<a id="sym-1691303"></a>

## boost::math::statistics::skewness

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 308 · function

```
auto boost::math::statistics::skewness(ForwardIterator first,ForwardIterator last)
```

Возвращает результат skewness с аргументами std::execution::seq, first, last. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 308–311

```
310 Возвращает skewness(std::execution::seq, first, last)
```

<a id="sym-1691304"></a>

## boost::math::statistics::skewness

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 314 · function

```
auto boost::math::statistics::skewness(Container const & v)
```

AST · строки 314–317

```
316 Возвращает skewness(std::execution::seq, std::cbegin(v), std::cend(v))
```

<a id="sym-1691305"></a>

## boost::math::statistics::kurtosis

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 322 · function

```
auto boost::math::statistics::kurtosis(ExecutionPolicy && exec,ForwardIterator first,ForwardIterator last)
```

AST · строки 322–330

```
324 Объявляет — const auto [M1, M2, M3, M4] = first_four_moments(exec, first, last);
325 Если (M2 == 0)
327   Возвращает M2
329 Возвращает M4/(M2*M2)
```

<a id="sym-1691306"></a>

## boost::math::statistics::kurtosis

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 333 · function

```
auto boost::math::statistics::kurtosis(ExecutionPolicy && exec,Container const & v)
```

AST · строки 333–336

```
335 Возвращает kurtosis(exec, std::cbegin(v), std::cend(v))
```

<a id="sym-1691307"></a>

## boost::math::statistics::kurtosis

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 339 · function

```
auto boost::math::statistics::kurtosis(ForwardIterator first,ForwardIterator last)
```

Возвращает результат kurtosis с аргументами std::execution::seq, first, last. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 339–342

```
341 Возвращает kurtosis(std::execution::seq, first, last)
```

<a id="sym-1691308"></a>

## boost::math::statistics::kurtosis

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 345 · function

```
auto boost::math::statistics::kurtosis(Container const & v)
```

AST · строки 345–348

```
347 Возвращает kurtosis(std::execution::seq, std::cbegin(v), std::cend(v))
```

<a id="sym-1691309"></a>

## boost::math::statistics::excess_kurtosis

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 351 · function

```
auto boost::math::statistics::excess_kurtosis(ExecutionPolicy && exec,ForwardIterator first,ForwardIterator last)
```

AST · строки 351–354

```
353 Возвращает kurtosis(exec, first, last) - 3
```

<a id="sym-1691310"></a>

## boost::math::statistics::excess_kurtosis

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 357 · function

```
auto boost::math::statistics::excess_kurtosis(ExecutionPolicy && exec,Container const & v)
```

AST · строки 357–360

```
359 Возвращает excess_kurtosis(exec, std::cbegin(v), std::cend(v))
```

<a id="sym-1691311"></a>

## boost::math::statistics::excess_kurtosis

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 363 · function

```
auto boost::math::statistics::excess_kurtosis(ForwardIterator first,ForwardIterator last)
```

Возвращает результат excess_kurtosis с аргументами std::execution::seq, first, last. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 363–366

```
365 Возвращает excess_kurtosis(std::execution::seq, first, last)
```

<a id="sym-1691312"></a>

## boost::math::statistics::excess_kurtosis

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 369 · function

```
auto boost::math::statistics::excess_kurtosis(Container const & v)
```

AST · строки 369–372

```
371 Возвращает excess_kurtosis(std::execution::seq, std::cbegin(v), std::cend(v))
```

<a id="sym-1691313"></a>

## boost::math::statistics::median

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 376 · function

```
auto boost::math::statistics::median(ExecutionPolicy && exec,RandomAccessIterator first,RandomAccessIterator last)
```

AST · строки 376–393

```
378 Объявляет — const auto num_elems = std::distance(first, last);
379 Вызывает BOOST_MATH_ASSERT_MSG(num_elems > 0, "The median of a zero length vector is undefined.")
380 Если (num_elems & 1)
382   Объявляет — auto middle = first + (num_elems - 1)/2;
383   Вызывает std::nth_element(exec, first, middle, last)
384   Возвращает *middle
386 Иначе
388   Объявляет — auto middle = first + num_elems/2 - 1;
389   Вызывает std::nth_element(exec, first, middle, last)
390   Вызывает std::nth_element(exec, middle, middle+1, last)
391   Возвращает (*middle + *(middle+1))/2
```

<a id="sym-1691314"></a>

## boost::math::statistics::median

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 397 · function

```
auto boost::math::statistics::median(ExecutionPolicy && exec,RandomAccessContainer & v)
```

AST · строки 397–400

```
399 Возвращает median(exec, std::begin(v), std::end(v))
```

<a id="sym-1691315"></a>

## boost::math::statistics::median

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 403 · function

```
auto boost::math::statistics::median(RandomAccessIterator first,RandomAccessIterator last)
```

Возвращает результат median с аргументами std::execution::seq, first, last. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 403–406

```
405 Возвращает median(std::execution::seq, first, last)
```

<a id="sym-1691316"></a>

## boost::math::statistics::median

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 409 · function

```
auto boost::math::statistics::median(RandomAccessContainer & v)
```

AST · строки 409–412

```
411 Возвращает median(std::execution::seq, std::begin(v), std::end(v))
```

<a id="sym-1691317"></a>

## boost::math::statistics::gini_coefficient

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 454 · function

```
auto boost::math::statistics::gini_coefficient(ExecutionPolicy && exec,RandomAccessIterator first,RandomAccessIterator last)
```

AST · строки 454–471

```
456 Операция — using Real = typename std::iterator_traits<RandomAccessIterator>::value_type;
458 Если (!std::is_sorted(exec, first, last))
460   Вызывает std::sort(exec, first, last)
463 Если (std::is_integral_v<Real>)
465   Возвращает detail::gini_coefficient_sequential_impl<double>(first, last)
467 Иначе
469   Возвращает detail::gini_coefficient_sequential_impl<Real>(first, last)
```

<a id="sym-1691318"></a>

## boost::math::statistics::gini_coefficient

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 475 · function

```
auto boost::math::statistics::gini_coefficient(ExecutionPolicy && exec,RandomAccessContainer & v)
```

AST · строки 475–478

```
477 Возвращает gini_coefficient(exec, std::begin(v), std::end(v))
```

<a id="sym-1691319"></a>

## boost::math::statistics::gini_coefficient

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 481 · function

```
auto boost::math::statistics::gini_coefficient(RandomAccessIterator first,RandomAccessIterator last)
```

Возвращает результат gini_coefficient с аргументами std::execution::seq, first, last. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 481–484

```
483 Возвращает gini_coefficient(std::execution::seq, first, last)
```

<a id="sym-1691320"></a>

## boost::math::statistics::gini_coefficient

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 487 · function

```
auto boost::math::statistics::gini_coefficient(RandomAccessContainer & v)
```

AST · строки 487–490

```
489 Возвращает gini_coefficient(std::execution::seq, std::begin(v), std::end(v))
```

<a id="sym-1691321"></a>

## boost::math::statistics::sample_gini_coefficient

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 493 · function

```
auto boost::math::statistics::sample_gini_coefficient(ExecutionPolicy && exec,RandomAccessIterator first,RandomAccessIterator last)
```

AST · строки 493–497

```
495 Объявляет — const auto n = std::distance(first, last);
496 Возвращает n*gini_coefficient(exec, first, last)/(n-1)
```

<a id="sym-1691322"></a>

## boost::math::statistics::sample_gini_coefficient

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 500 · function

```
auto boost::math::statistics::sample_gini_coefficient(ExecutionPolicy && exec,RandomAccessContainer & v)
```

AST · строки 500–503

```
502 Возвращает sample_gini_coefficient(exec, std::begin(v), std::end(v))
```

<a id="sym-1691323"></a>

## boost::math::statistics::sample_gini_coefficient

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 506 · function

```
auto boost::math::statistics::sample_gini_coefficient(RandomAccessIterator first,RandomAccessIterator last)
```

Возвращает результат sample_gini_coefficient с аргументами std::execution::seq, first, last. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 506–509

```
508 Возвращает sample_gini_coefficient(std::execution::seq, first, last)
```

<a id="sym-1691324"></a>

## boost::math::statistics::sample_gini_coefficient

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 512 · function

```
auto boost::math::statistics::sample_gini_coefficient(RandomAccessContainer & v)
```

AST · строки 512–515

```
514 Возвращает sample_gini_coefficient(std::execution::seq, std::begin(v), std::end(v))
```

<a id="sym-1691325"></a>

## boost::math::statistics::median_absolute_deviation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 518 · function

```
auto boost::math::statistics::median_absolute_deviation(ExecutionPolicy && exec,RandomAccessIterator first,RandomAccessIterator last,typename std::iterator_traits<RandomAccessIterator>::value_type center=std::numeric_limits<typename std::iterator_traits<RandomAccessIterator>::value_type>::quiet_NaN ())
```

AST · строки 518–544

```
521 Объявляет — using std::abs;
522 Операция — using Real = typename std::iterator_traits<RandomAccessIterator>::value_type;
523 Объявляет — using std::isnan;
524 Если (isnan(center))
526   Записывает в center значение boost::math::statistics::median(exec, first, last)
528 Объявляет — const auto num_elems = std::distance(first, last);
529 Вызывает BOOST_MATH_ASSERT_MSG(num_elems > 0, "The median of a zero-length vector is undefined.")
530 Объявляет — auto comparator = [&center](Real a, Real b) { return abs(a-center) < abs(b-center);};
531 Если (num_elems & 1)
533   Объявляет — auto middle = first + (num_elems - 1)/2;
534   Вызывает std::nth_element(exec, first, middle, last, comparator)
535   Возвращает abs(*middle-center)
537 Иначе
539   Объявляет — auto middle = first + num_elems/2 - 1;
540   Вызывает std::nth_element(exec, first, middle, last, comparator)
541   Вызывает std::nth_element(exec, middle, middle+1, last, comparator)
542   Возвращает (abs(*middle-center) + abs(*(middle+1)-center))/abs(static_cast<Real>(2))
```

<a id="sym-1691326"></a>

## boost::math::statistics::median_absolute_deviation::__anon4483dff50102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 530 · function

```
boost::math::statistics::median_absolute_deviation::__anon4483dff50102(Real a, Real b)
```

Лямбда AST · строки 530–530

```
530 Захват лямбды — [&center]
530 Возвращает abs(a-center) < abs(b-center)
```

<a id="sym-1691327"></a>

## boost::math::statistics::median_absolute_deviation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 547 · function

```
auto boost::math::statistics::median_absolute_deviation(ExecutionPolicy && exec,RandomAccessContainer & v,typename RandomAccessContainer::value_type center=std::numeric_limits<typename RandomAccessContainer::value_type>::quiet_NaN ())
```

AST · строки 547–551

```
550 Возвращает median_absolute_deviation(exec, std::begin(v), std::end(v), center)
```

<a id="sym-1691328"></a>

## boost::math::statistics::median_absolute_deviation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 554 · function

```
auto boost::math::statistics::median_absolute_deviation(RandomAccessIterator first,RandomAccessIterator last,typename RandomAccessIterator::value_type center=std::numeric_limits<typename RandomAccessIterator::value_type>::quiet_NaN ())
```

Возвращает результат median_absolute_deviation с аргументами std::execution::seq, first, last, center. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 554–558

```
557 Возвращает median_absolute_deviation(std::execution::seq, first, last, center)
```

<a id="sym-1691329"></a>

## boost::math::statistics::median_absolute_deviation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 561 · function

```
auto boost::math::statistics::median_absolute_deviation(RandomAccessContainer & v,typename RandomAccessContainer::value_type center=std::numeric_limits<typename RandomAccessContainer::value_type>::quiet_NaN ())
```

AST · строки 561–565

```
564 Возвращает median_absolute_deviation(std::execution::seq, std::begin(v), std::end(v), center)
```

<a id="sym-1691330"></a>

## boost::math::statistics::interquartile_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 568 · function

```
auto boost::math::statistics::interquartile_range(ExecutionPolicy && exec,ForwardIterator first,ForwardIterator last)
```

AST · строки 568–606

```
570 Операция — using Real = typename std::iterator_traits<ForwardIterator>::value_type;
571 Операция — static_assert(!std::is_integral_v<Real>, "Integer values have not yet been implemented.");
572 Объявляет — auto m = std::distance(first,last);
573 Вызывает BOOST_MATH_ASSERT_MSG(m >= 3, "At least 3 samples are required to compute the interquartile range.")
574 Объявляет — auto k = m/4;
575 Объявляет — auto j = m - (4*k);
581 Если (j==2 || j==3)
583   Объявляет — auto q1 = first + k;
584   Объявляет — auto q3 = first + 3*k + j - 1;
585   Вызывает std::nth_element(exec, first, q1, last)
586   Объявляет — Real Q1 = *q1;
587   Вызывает std::nth_element(exec, q1, q3, last)
588   Объявляет — Real Q3 = *q3;
589   Возвращает Q3 - Q1
590 Иначе
592   Объявляет — auto q1 = first + k - 1;
593   Объявляет — auto q3 = first + 3*k - 1 + j;
594   Вызывает std::nth_element(exec, first, q1, last)
595   Объявляет — Real a = *q1;
596   Вызывает std::nth_element(exec, q1, q1 + 1, last)
597   Объявляет — Real b = *(q1 + 1);
598   Объявляет — Real Q1 = (a+b)/2;
599   Вызывает std::nth_element(exec, q1, q3, last)
600   Записывает в a значение *q3
601   Вызывает std::nth_element(exec, q3, q3 + 1, last)
602   Записывает в b значение *(q3 + 1)
603   Объявляет — Real Q3 = (a+b)/2;
604   Возвращает Q3 - Q1
```

<a id="sym-1691331"></a>

## boost::math::statistics::interquartile_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 609 · function

```
auto boost::math::statistics::interquartile_range(ExecutionPolicy && exec,RandomAccessContainer & v)
```

AST · строки 609–612

```
611 Возвращает interquartile_range(exec, std::begin(v), std::end(v))
```

<a id="sym-1691332"></a>

## boost::math::statistics::interquartile_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 615 · function

```
auto boost::math::statistics::interquartile_range(RandomAccessIterator first,RandomAccessIterator last)
```

Возвращает результат interquartile_range с аргументами std::execution::seq, first, last. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 615–618

```
617 Возвращает interquartile_range(std::execution::seq, first, last)
```

<a id="sym-1691333"></a>

## boost::math::statistics::interquartile_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 621 · function

```
auto boost::math::statistics::interquartile_range(RandomAccessContainer & v)
```

AST · строки 621–624

```
623 Возвращает interquartile_range(std::execution::seq, std::begin(v), std::end(v))
```

<a id="sym-1691334"></a>

## boost::math::statistics::mode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 627 · function

```
OutputIterator boost::math::statistics::mode(ExecutionPolicy && exec,ForwardIterator first,ForwardIterator last,OutputIterator output)
```

AST · строки 627–642

```
629 Если (!std::is_sorted(exec, first, last))
631   Если (std::is_same_v<typename std::iterator_traits<ForwardIterator>::iterator_category(), std::random_access_iterator_tag>)
633     Вызывает std::sort(exec, first, last)
635   Иначе
637     Вызывает BOOST_MATH_ASSERT("Data must be sorted for sequential mode calculation")
641 Возвращает detail::mode_impl(first, last, output)
```

<a id="sym-1691335"></a>

## boost::math::statistics::mode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 645 · function

```
OutputIterator boost::math::statistics::mode(ExecutionPolicy && exec,Container & v,OutputIterator output)
```

AST · строки 645–648

```
647 Возвращает mode(exec, std::begin(v), std::end(v), output)
```

<a id="sym-1691336"></a>

## boost::math::statistics::mode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 651 · function

```
OutputIterator boost::math::statistics::mode(ForwardIterator first,ForwardIterator last,OutputIterator output)
```

Возвращает результат mode с аргументами std::execution::seq, first, last, output. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 651–654

```
653 Возвращает mode(std::execution::seq, first, last, output)
```

<a id="sym-1691337"></a>

## boost::math::statistics::mode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 665 · function

```
OutputIterator boost::math::statistics::mode(Container & v,OutputIterator output)
```

AST · строки 665–668

```
667 Возвращает mode(std::execution::seq, std::begin(v), std::end(v), output)
```

<a id="sym-1691338"></a>

## boost::math::statistics::mode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 673 · function

```
auto boost::math::statistics::mode(ExecutionPolicy && exec,ForwardIterator first,ForwardIterator last)
```

AST · строки 673–678

```
675 Объявляет — std::list<Real> modes;
676 Вызывает mode(exec, first, last, std::inserter(modes, modes.begin()))
677 Возвращает modes
```

<a id="sym-1691339"></a>

## boost::math::statistics::mode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 681 · function

```
auto boost::math::statistics::mode(ExecutionPolicy && exec,Container & v)
```

AST · строки 681–684

```
683 Возвращает mode(exec, std::begin(v), std::end(v))
```

<a id="sym-1691340"></a>

## boost::math::statistics::mode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 687 · function

```
auto boost::math::statistics::mode(ForwardIterator first,ForwardIterator last)
```

Возвращает результат mode с аргументами std::execution::seq, first, last. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 687–690

```
689 Возвращает mode(std::execution::seq, first, last)
```

<a id="sym-1691341"></a>

## boost::math::statistics::mode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 693 · function

```
auto boost::math::statistics::mode(Container & v)
```

AST · строки 693–696

```
695 Возвращает mode(std::execution::seq, std::begin(v), std::end(v))
```

<a id="sym-1691342"></a>

## boost::math::statistics::mean

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 709 · function

```
double boost::math::statistics::mean(const ForwardIterator first,const ForwardIterator last)
```

AST · строки 709–713

```
711 Вызывает BOOST_MATH_ASSERT_MSG(first != last, "At least one sample is required to compute the mean.")
712 Возвращает detail::mean_sequential_impl<double>(first, last)
```

<a id="sym-1691343"></a>

## boost::math::statistics::mean

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 717 · function

```
double boost::math::statistics::mean(const Container & c)
```

AST · строки 717–720

```
719 Возвращает mean(std::begin(c), std::end(c))
```

<a id="sym-1691344"></a>

## boost::math::statistics::mean

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 724 · function

```
Real boost::math::statistics::mean(const ForwardIterator first,const ForwardIterator last)
```

AST · строки 724–728

```
726 Вызывает BOOST_MATH_ASSERT_MSG(first != last, "At least one sample is required to compute the mean.")
727 Возвращает detail::mean_sequential_impl<Real>(first, last)
```

<a id="sym-1691345"></a>

## boost::math::statistics::mean

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 732 · function

```
Real boost::math::statistics::mean(const Container & c)
```

AST · строки 732–735

```
734 Возвращает mean(std::begin(c), std::end(c))
```

<a id="sym-1691346"></a>

## boost::math::statistics::variance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 739 · function

```
double boost::math::statistics::variance(const ForwardIterator first,const ForwardIterator last)
```

AST · строки 739–742

```
741 Возвращает std::get<2>(detail::variance_sequential_impl<std::tuple<double, double, double, double>>(first, last))
```

<a id="sym-1691347"></a>

## boost::math::statistics::variance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 746 · function

```
double boost::math::statistics::variance(const Container & c)
```

AST · строки 746–749

```
748 Возвращает variance(std::begin(c), std::end(c))
```

<a id="sym-1691348"></a>

## boost::math::statistics::variance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 753 · function

```
Real boost::math::statistics::variance(const ForwardIterator first,const ForwardIterator last)
```

AST · строки 753–757

```
755 Возвращает std::get<2>(detail::variance_sequential_impl<std::tuple<Real, Real, Real, Real>>(first, last))
```

<a id="sym-1691349"></a>

## boost::math::statistics::variance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 761 · function

```
Real boost::math::statistics::variance(const Container & c)
```

AST · строки 761–764

```
763 Возвращает variance(std::begin(c), std::end(c))
```

<a id="sym-1691350"></a>

## boost::math::statistics::sample_variance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 768 · function

```
double boost::math::statistics::sample_variance(const ForwardIterator first,const ForwardIterator last)
```

AST · строки 768–773

```
770 Объявляет — const auto n = std::distance(first, last);
771 Вызывает BOOST_MATH_ASSERT_MSG(n > 1, "At least two samples are required to compute the sample variance.")
772 Возвращает n*variance(first, last)/(n-1)
```

<a id="sym-1691351"></a>

## boost::math::statistics::sample_variance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 777 · function

```
double boost::math::statistics::sample_variance(const Container & c)
```

AST · строки 777–780

```
779 Возвращает sample_variance(std::begin(c), std::end(c))
```

<a id="sym-1691352"></a>

## boost::math::statistics::sample_variance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 784 · function

```
Real boost::math::statistics::sample_variance(const ForwardIterator first,const ForwardIterator last)
```

AST · строки 784–789

```
786 Объявляет — const auto n = std::distance(first, last);
787 Вызывает BOOST_MATH_ASSERT_MSG(n > 1, "At least two samples are required to compute the sample variance.")
788 Возвращает n*variance(first, last)/(n-1)
```

<a id="sym-1691353"></a>

## boost::math::statistics::sample_variance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 793 · function

```
Real boost::math::statistics::sample_variance(const Container & c)
```

AST · строки 793–796

```
795 Возвращает sample_variance(std::begin(c), std::end(c))
```

<a id="sym-1691354"></a>

## boost::math::statistics::mean_and_sample_variance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 800 · function

```
std::pair<double,double> boost::math::statistics::mean_and_sample_variance(const ForwardIterator first,const ForwardIterator last)
```

AST · строки 800–804

```
802 Объявляет — const auto results = detail::variance_sequential_impl<std::tuple<double, double, double, double>>(first, last);
803 Возвращает std::make_pair(std::get<0>(results), std::get<3>(results)*std::get<2>(results)/(std::get<3>(results)-1.0))
```

<a id="sym-1691355"></a>

## boost::math::statistics::mean_and_sample_variance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 808 · function

```
std::pair<double,double> boost::math::statistics::mean_and_sample_variance(const Container & c)
```

AST · строки 808–811

```
810 Возвращает mean_and_sample_variance(std::begin(c), std::end(c))
```

<a id="sym-1691356"></a>

## boost::math::statistics::mean_and_sample_variance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 815 · function

```
std::pair<Real,Real> boost::math::statistics::mean_and_sample_variance(const ForwardIterator first,const ForwardIterator last)
```

AST · строки 815–819

```
817 Объявляет — const auto results = detail::variance_sequential_impl<std::tuple<Real, Real, Real, Real>>(first, last);
818 Возвращает std::make_pair(std::get<0>(results), std::get<3>(results)*std::get<2>(results)/(std::get<3>(results)-Real(1)))
```

<a id="sym-1691357"></a>

## boost::math::statistics::mean_and_sample_variance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 823 · function

```
std::pair<Real,Real> boost::math::statistics::mean_and_sample_variance(const Container & c)
```

AST · строки 823–826

```
825 Возвращает mean_and_sample_variance(std::begin(c), std::end(c))
```

<a id="sym-1691358"></a>

## boost::math::statistics::first_four_moments

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 830 · function

```
std::tuple<double,double,double,double> boost::math::statistics::first_four_moments(const ForwardIterator first,const ForwardIterator last)
```

AST · строки 830–835

```
832 Объявляет — const auto results = detail::first_four_moments_sequential_impl<std::tuple<double, double, double, double, double>>(first, last);
833 Возвращает std::make_tuple(std::get<0>(results), std::get<1>(results) / std::get<4>(results), std::get<2>(results) / std::get<4>(results), std::get<3>(results) / std::get<4>(results))
```

<a id="sym-1691359"></a>

## boost::math::statistics::first_four_moments

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 839 · function

```
std::tuple<double,double,double,double> boost::math::statistics::first_four_moments(const Container & c)
```

AST · строки 839–842

```
841 Возвращает first_four_moments(std::begin(c), std::end(c))
```

<a id="sym-1691360"></a>

## boost::math::statistics::first_four_moments

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 846 · function

```
std::tuple<Real,Real,Real,Real> boost::math::statistics::first_four_moments(const ForwardIterator first,const ForwardIterator last)
```

AST · строки 846–851

```
848 Объявляет — const auto results = detail::first_four_moments_sequential_impl<std::tuple<Real, Real, Real, Real, Real>>(first, last);
849 Возвращает std::make_tuple(std::get<0>(results), std::get<1>(results) / std::get<4>(results), std::get<2>(results) / std::get<4>(results), std::get<3>(results) / std::get<4>(results))
```

<a id="sym-1691361"></a>

## boost::math::statistics::first_four_moments

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 855 · function

```
std::tuple<Real,Real,Real,Real> boost::math::statistics::first_four_moments(const Container & c)
```

AST · строки 855–858

```
857 Возвращает first_four_moments(std::begin(c), std::end(c))
```

<a id="sym-1691362"></a>

## boost::math::statistics::skewness

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 862 · function

```
double boost::math::statistics::skewness(const ForwardIterator first,const ForwardIterator last)
```

AST · строки 862–865

```
864 Возвращает detail::skewness_sequential_impl<double>(first, last)
```

<a id="sym-1691363"></a>

## boost::math::statistics::skewness

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 869 · function

```
double boost::math::statistics::skewness(const Container & c)
```

AST · строки 869–872

```
871 Возвращает skewness(std::begin(c), std::end(c))
```

<a id="sym-1691364"></a>

## boost::math::statistics::skewness

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 876 · function

```
Real boost::math::statistics::skewness(const ForwardIterator first,const ForwardIterator last)
```

AST · строки 876–879

```
878 Возвращает detail::skewness_sequential_impl<Real>(first, last)
```

<a id="sym-1691365"></a>

## boost::math::statistics::skewness

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 883 · function

```
Real boost::math::statistics::skewness(const Container & c)
```

AST · строки 883–886

```
885 Возвращает skewness(std::begin(c), std::end(c))
```

<a id="sym-1691366"></a>

## boost::math::statistics::kurtosis

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 890 · function

```
double boost::math::statistics::kurtosis(const ForwardIterator first,const ForwardIterator last)
```

AST · строки 890–902

```
892 Объявляет — std::tuple<double, double, double, double> M = first_four_moments(first, last);
894 Если (std::get<1>(M) == 0)
896   Возвращает std::get<1>(M)
898 Иначе
900   Возвращает std::get<3>(M)/(std::get<1>(M)*std::get<1>(M))
```

<a id="sym-1691367"></a>

## boost::math::statistics::kurtosis

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 906 · function

```
double boost::math::statistics::kurtosis(const Container & c)
```

AST · строки 906–909

```
908 Возвращает kurtosis(std::begin(c), std::end(c))
```

<a id="sym-1691368"></a>

## boost::math::statistics::kurtosis

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 913 · function

```
Real boost::math::statistics::kurtosis(const ForwardIterator first,const ForwardIterator last)
```

AST · строки 913–925

```
915 Объявляет — std::tuple<Real, Real, Real, Real> M = first_four_moments(first, last);
917 Если (std::get<1>(M) == 0)
919   Возвращает std::get<1>(M)
921 Иначе
923   Возвращает std::get<3>(M)/(std::get<1>(M)*std::get<1>(M))
```

<a id="sym-1691369"></a>

## boost::math::statistics::kurtosis

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 929 · function

```
Real boost::math::statistics::kurtosis(const Container & c)
```

AST · строки 929–932

```
931 Возвращает kurtosis(std::begin(c), std::end(c))
```

<a id="sym-1691370"></a>

## boost::math::statistics::excess_kurtosis

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 936 · function

```
double boost::math::statistics::excess_kurtosis(const ForwardIterator first,const ForwardIterator last)
```

AST · строки 936–939

```
938 Возвращает kurtosis(first, last) - 3
```

<a id="sym-1691371"></a>

## boost::math::statistics::excess_kurtosis

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 943 · function

```
double boost::math::statistics::excess_kurtosis(const Container & c)
```

AST · строки 943–946

```
945 Возвращает excess_kurtosis(std::begin(c), std::end(c))
```

<a id="sym-1691372"></a>

## boost::math::statistics::excess_kurtosis

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 950 · function

```
Real boost::math::statistics::excess_kurtosis(const ForwardIterator first,const ForwardIterator last)
```

AST · строки 950–953

```
952 Возвращает kurtosis(first, last) - 3
```

<a id="sym-1691373"></a>

## boost::math::statistics::excess_kurtosis

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 957 · function

```
Real boost::math::statistics::excess_kurtosis(const Container & c)
```

AST · строки 957–960

```
959 Возвращает excess_kurtosis(std::begin(c), std::end(c))
```

<a id="sym-1691374"></a>

## boost::math::statistics::median

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 963 · function

```
Real boost::math::statistics::median(RandomAccessIterator first,RandomAccessIterator last)
```

AST · строки 963–980

```
965 Объявляет — const auto num_elems = std::distance(first, last);
966 Вызывает BOOST_MATH_ASSERT_MSG(num_elems > 0, "The median of a zero length vector is undefined.")
967 Если (num_elems & 1)
969   Объявляет — auto middle = first + (num_elems - 1)/2;
970   Вызывает std::nth_element(first, middle, last)
971   Возвращает *middle
973 Иначе
975   Объявляет — auto middle = first + num_elems/2 - 1;
976   Вызывает std::nth_element(first, middle, last)
977   Вызывает std::nth_element(middle, middle+1, last)
978   Возвращает (*middle + *(middle+1))/2
```

<a id="sym-1691375"></a>

## boost::math::statistics::median

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 983 · function

```
Real boost::math::statistics::median(RandomAccessContainer & c)
```

AST · строки 983–986

```
985 Возвращает median(std::begin(c), std::end(c))
```

<a id="sym-1691376"></a>

## boost::math::statistics::gini_coefficient

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 990 · function

```
double boost::math::statistics::gini_coefficient(RandomAccessIterator first,RandomAccessIterator last)
```

AST · строки 990–998

```
992 Если (!std::is_sorted(first, last))
994   Вызывает std::sort(first, last)
997 Возвращает detail::gini_coefficient_sequential_impl<double>(first, last)
```

<a id="sym-1691377"></a>

## boost::math::statistics::gini_coefficient

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 1002 · function

```
double boost::math::statistics::gini_coefficient(RandomAccessContainer & c)
```

AST · строки 1002–1005

```
1004 Возвращает gini_coefficient(std::begin(c), std::end(c))
```

<a id="sym-1691378"></a>

## boost::math::statistics::gini_coefficient

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 1009 · function

```
Real boost::math::statistics::gini_coefficient(RandomAccessIterator first,RandomAccessIterator last)
```

AST · строки 1009–1017

```
1011 Если (!std::is_sorted(first, last))
1013   Вызывает std::sort(first, last)
1016 Возвращает detail::gini_coefficient_sequential_impl<Real>(first, last)
```

<a id="sym-1691379"></a>

## boost::math::statistics::gini_coefficient

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 1021 · function

```
Real boost::math::statistics::gini_coefficient(RandomAccessContainer & c)
```

AST · строки 1021–1024

```
1023 Возвращает gini_coefficient(std::begin(c), std::end(c))
```

<a id="sym-1691380"></a>

## boost::math::statistics::sample_gini_coefficient

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 1028 · function

```
double boost::math::statistics::sample_gini_coefficient(RandomAccessIterator first,RandomAccessIterator last)
```

AST · строки 1028–1032

```
1030 Объявляет — const auto n = std::distance(first, last);
1031 Возвращает n*gini_coefficient(first, last)/(n-1)
```

<a id="sym-1691381"></a>

## boost::math::statistics::sample_gini_coefficient

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 1036 · function

```
double boost::math::statistics::sample_gini_coefficient(RandomAccessContainer & c)
```

AST · строки 1036–1039

```
1038 Возвращает sample_gini_coefficient(std::begin(c), std::end(c))
```

<a id="sym-1691382"></a>

## boost::math::statistics::sample_gini_coefficient

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 1043 · function

```
Real boost::math::statistics::sample_gini_coefficient(RandomAccessIterator first,RandomAccessIterator last)
```

AST · строки 1043–1047

```
1045 Объявляет — const auto n = std::distance(first, last);
1046 Возвращает n*gini_coefficient(first, last)/(n-1)
```

<a id="sym-1691383"></a>

## boost::math::statistics::sample_gini_coefficient

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 1051 · function

```
Real boost::math::statistics::sample_gini_coefficient(RandomAccessContainer & c)
```

AST · строки 1051–1054

```
1053 Возвращает sample_gini_coefficient(std::begin(c), std::end(c))
```

<a id="sym-1691384"></a>

## boost::math::statistics::median_absolute_deviation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 1057 · function

```
Real boost::math::statistics::median_absolute_deviation(RandomAccessIterator first,RandomAccessIterator last,typename std::iterator_traits<RandomAccessIterator>::value_type center=std::numeric_limits<typename std::iterator_traits<RandomAccessIterator>::value_type>::quiet_NaN ())
```

AST · строки 1057–1082

```
1060 Объявляет — using std::abs;
1061 Объявляет — using std::isnan;
1062 Если (isnan(center))
1064   Записывает в center значение boost::math::statistics::median(first, last)
1066 Объявляет — const auto num_elems = std::distance(first, last);
1067 Вызывает BOOST_MATH_ASSERT_MSG(num_elems > 0, "The median of a zero-length vector is undefined.")
1068 Объявляет — auto comparator = [&center](Real a, Real b) { return abs(a-center) < abs(b-center);};
1069 Если (num_elems & 1)
1071   Объявляет — auto middle = first + (num_elems - 1)/2;
1072   Вызывает std::nth_element(first, middle, last, comparator)
1073   Возвращает abs(*middle-center)
1075 Иначе
1077   Объявляет — auto middle = first + num_elems/2 - 1;
1078   Вызывает std::nth_element(first, middle, last, comparator)
1079   Вызывает std::nth_element(middle, middle+1, last, comparator)
1080   Возвращает (abs(*middle-center) + abs(*(middle+1)-center))/abs(static_cast<Real>(2))
```

<a id="sym-1691385"></a>

## boost::math::statistics::median_absolute_deviation::__anon4483dff50202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 1068 · function

```
boost::math::statistics::median_absolute_deviation::__anon4483dff50202(Real a, Real b)
```

Лямбда AST · строки 1068–1068

```
1068 Захват лямбды — [&center]
1068 Возвращает abs(a-center) < abs(b-center)
```

<a id="sym-1691386"></a>

## boost::math::statistics::median_absolute_deviation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 1085 · function

```
Real boost::math::statistics::median_absolute_deviation(RandomAccessContainer & c,typename RandomAccessContainer::value_type center=std::numeric_limits<typename RandomAccessContainer::value_type>::quiet_NaN ())
```

AST · строки 1085–1089

```
1088 Возвращает median_absolute_deviation(std::begin(c), std::end(c), center)
```

<a id="sym-1691387"></a>

## boost::math::statistics::interquartile_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 1092 · function

```
Real boost::math::statistics::interquartile_range(ForwardIterator first,ForwardIterator last)
```

AST · строки 1092–1131

```
1094 Операция — static_assert(!std::is_integral<Real>::value, "Integer values have not yet been implemented.");
1095 Объявляет — auto m = std::distance(first,last);
1096 Вызывает BOOST_MATH_ASSERT_MSG(m >= 3, "At least 3 samples are required to compute the interquartile range.")
1097 Объявляет — auto k = m/4;
1098 Объявляет — auto j = m - (4*k);
1104 Если (j==2 || j==3)
1106   Объявляет — auto q1 = first + k;
1107   Объявляет — auto q3 = first + 3*k + j - 1;
1108   Вызывает std::nth_element(first, q1, last)
1109   Объявляет — Real Q1 = *q1;
1110   Вызывает std::nth_element(q1, q3, last)
1111   Объявляет — Real Q3 = *q3;
1112   Возвращает Q3 - Q1
1114 Иначе
1117   Объявляет — auto q1 = first + k - 1;
1118   Объявляет — auto q3 = first + 3*k - 1 + j;
1119   Вызывает std::nth_element(first, q1, last)
1120   Объявляет — Real a = *q1;
1121   Вызывает std::nth_element(q1, q1 + 1, last)
1122   Объявляет — Real b = *(q1 + 1);
1123   Объявляет — Real Q1 = (a+b)/2;
1124   Вызывает std::nth_element(q1, q3, last)
1125   Записывает в a значение *q3
1126   Вызывает std::nth_element(q3, q3 + 1, last)
1127   Записывает в b значение *(q3 + 1)
1128   Объявляет — Real Q3 = (a+b)/2;
1129   Возвращает Q3 - Q1
```

<a id="sym-1691388"></a>

## boost::math::statistics::interquartile_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 1134 · function

```
Real boost::math::statistics::interquartile_range(Container & c)
```

AST · строки 1134–1137

```
1136 Возвращает interquartile_range(std::begin(c), std::end(c))
```

<a id="sym-1691389"></a>

## boost::math::statistics::mode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 1141 · function

```
OutputIterator boost::math::statistics::mode(ForwardIterator first,ForwardIterator last,OutputIterator output)
```

AST · строки 1141–1149

```
1143 Если (!std::is_sorted(first, last))
1145   Вызывает std::sort(first, last)
1148 Возвращает detail::mode_impl(first, last, output)
```

<a id="sym-1691390"></a>

## boost::math::statistics::mode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 1153 · function

```
OutputIterator boost::math::statistics::mode(ForwardIterator first,ForwardIterator last,OutputIterator output)
```

AST · строки 1153–1161

```
1155 Если (!std::is_sorted(first, last))
1157   Вызывает BOOST_MATH_ASSERT("Data must be sorted for mode calculation")
1160 Возвращает detail::mode_impl(first, last, output)
```

<a id="sym-1691391"></a>

## boost::math::statistics::mode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 1164 · function

```
OutputIterator boost::math::statistics::mode(Container & c,OutputIterator output)
```

AST · строки 1164–1167

```
1166 Возвращает mode(std::begin(c), std::end(c), output)
```

<a id="sym-1691392"></a>

## boost::math::statistics::mode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 1170 · function

```
std::list<Real> boost::math::statistics::mode(ForwardIterator first,ForwardIterator last)
```

AST · строки 1170–1175

```
1172 Объявляет — std::list<Real> modes;
1173 Вызывает mode(first, last, std::inserter(modes, modes.begin()))
1174 Возвращает modes
```

<a id="sym-1691393"></a>

## boost::math::statistics::mode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/univariate_statistics.hpp, строка 1178 · function

```
std::list<Real> boost::math::statistics::mode(Container & c)
```

AST · строки 1178–1181

```
1180 Возвращает mode(std::begin(c), std::end(c))
```

<a id="sym-1691394"></a>

## boost::math::statistics::detail::one_sample_z_test_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/z_test.hpp, строка 19 · function

```
ReturnType boost::math::statistics::detail::one_sample_z_test_impl(T sample_mean,T sample_variance,T sample_size,T assumed_mean)
```

AST · строки 19–38

```
21 Операция — using Real = typename std::tuple_element<0, ReturnType>::type;
22 Объявляет — using std::sqrt;
23 Операция — using no_promote_policy = boost::math::policies::policy<boost::math::policies::promote_float<false>, boost::math::policies::promote_double<false>>;
25 Объявляет — Real test_statistic = (sample_mean - assumed_mean) / (sample_variance / sqrt(sample_size));
26 Объявляет — auto z = boost::math::normal_distribution<Real, no_promote_policy>(sample_size - 1);
27 Объявляет — Real pvalue;
28 Если (test_statistic > 0)
30   Записывает в pvalue значение 2*boost::math::cdf<Real>(z, -test_statistic)
32 Иначе
34   Записывает в pvalue значение 2*boost::math::cdf<Real>(z, test_statistic)
37 Возвращает std::make_pair(test_statistic, pvalue)
```

<a id="sym-1691395"></a>

## boost::math::statistics::detail::one_sample_z_test_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/z_test.hpp, строка 41 · function

```
ReturnType boost::math::statistics::detail::one_sample_z_test_impl(ForwardIterator begin,ForwardIterator end,typename std::iterator_traits<ForwardIterator>::value_type assumed_mean)
```

AST · строки 41–48

```
43 Операция — using Real = typename std::tuple_element<0, ReturnType>::type;
44 Объявляет — std::pair<Real, Real> temp = mean_and_sample_variance(begin, end);
45 Объявляет — Real mu = std::get<0>(temp);
46 Объявляет — Real s_sq = std::get<1>(temp);
47 Возвращает one_sample_z_test_impl<ReturnType>(mu, s_sq, Real(std::distance(begin, end)), Real(assumed_mean))
```

<a id="sym-1691396"></a>

## boost::math::statistics::detail::two_sample_z_test_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/z_test.hpp, строка 51 · function

```
ReturnType boost::math::statistics::detail::two_sample_z_test_impl(T mean_1,T variance_1,T size_1,T mean_2,T variance_2,T size_2)
```

AST · строки 51–70

```
53 Операция — using Real = typename std::tuple_element<0, ReturnType>::type;
54 Объявляет — using std::sqrt;
55 Операция — using no_promote_policy = boost::math::policies::policy<boost::math::policies::promote_float<false>, boost::math::policies::promote_double<false>>;
57 Объявляет — Real test_statistic = (mean_1 - mean_2) / sqrt(variance_1/size_1 + variance_2/size_2);
58 Объявляет — auto z = boost::math::normal_distribution<Real, no_promote_policy>(size_1 + size_2 - 1);
59 Объявляет — Real pvalue;
60 Если (test_statistic > 0)
62   Записывает в pvalue значение 2*boost::math::cdf<Real>(z, -test_statistic)
64 Иначе
66   Записывает в pvalue значение 2*boost::math::cdf<Real>(z, test_statistic)
69 Возвращает std::make_pair(test_statistic, pvalue)
```

<a id="sym-1691397"></a>

## boost::math::statistics::detail::two_sample_z_test_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/z_test.hpp, строка 73 · function

```
ReturnType boost::math::statistics::detail::two_sample_z_test_impl(ForwardIterator begin_1,ForwardIterator end_1,ForwardIterator begin_2,ForwardIterator end_2)
```

AST · строки 73–89

```
75 Операция — using Real = typename std::tuple_element<0, ReturnType>::type;
76 Объявляет — using std::sqrt;
77 Объявляет — auto n1 = std::distance(begin_1, end_1);
78 Объявляет — auto n2 = std::distance(begin_2, end_2);
80 Объявляет — ReturnType temp_1 = mean_and_sample_variance(begin_1, end_1);
81 Объявляет — Real mean_1 = std::get<0>(temp_1);
82 Объявляет — Real variance_1 = std::get<1>(temp_1);
84 Объявляет — ReturnType temp_2 = mean_and_sample_variance(begin_2, end_2);
85 Объявляет — Real mean_2 = std::get<0>(temp_2);
86 Объявляет — Real variance_2 = std::get<1>(temp_2);
88 Возвращает two_sample_z_test_impl<ReturnType>(mean_1, variance_1, Real(n1), mean_2, variance_2, Real(n2))
```

<a id="sym-1691398"></a>

## boost::math::statistics::one_sample_z_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/z_test.hpp, строка 94 · function

```
std::pair<double,double> boost::math::statistics::one_sample_z_test(Real sample_mean,Real sample_variance,Real sample_size,Real assumed_mean)
```

AST · строки 94–97

```
96 Возвращает detail::one_sample_z_test_impl<std::pair<double, double>>(sample_mean, sample_variance, sample_size, assumed_mean)
```

<a id="sym-1691399"></a>

## boost::math::statistics::one_sample_z_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/z_test.hpp, строка 100 · function

```
std::pair<Real,Real> boost::math::statistics::one_sample_z_test(Real sample_mean,Real sample_variance,Real sample_size,Real assumed_mean)
```

AST · строки 100–103

```
102 Возвращает detail::one_sample_z_test_impl<std::pair<Real, Real>>(sample_mean, sample_variance, sample_size, assumed_mean)
```

<a id="sym-1691400"></a>

## boost::math::statistics::one_sample_z_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/z_test.hpp, строка 107 · function

```
std::pair<double,double> boost::math::statistics::one_sample_z_test(ForwardIterator begin,ForwardIterator end,Real assumed_mean)
```

AST · строки 107–110

```
109 Возвращает detail::one_sample_z_test_impl<std::pair<double, double>>(begin, end, assumed_mean)
```

<a id="sym-1691401"></a>

## boost::math::statistics::one_sample_z_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/z_test.hpp, строка 114 · function

```
std::pair<Real,Real> boost::math::statistics::one_sample_z_test(ForwardIterator begin,ForwardIterator end,Real assumed_mean)
```

AST · строки 114–117

```
116 Возвращает detail::one_sample_z_test_impl<std::pair<Real, Real>>(begin, end, assumed_mean)
```

<a id="sym-1691402"></a>

## boost::math::statistics::one_sample_z_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/z_test.hpp, строка 121 · function

```
std::pair<double,double> boost::math::statistics::one_sample_z_test(Container const & v,Real assumed_mean)
```

AST · строки 121–124

```
123 Возвращает detail::one_sample_z_test_impl<std::pair<double, double>>(std::begin(v), std::end(v), assumed_mean)
```

<a id="sym-1691403"></a>

## boost::math::statistics::one_sample_z_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/z_test.hpp, строка 128 · function

```
std::pair<Real,Real> boost::math::statistics::one_sample_z_test(Container const & v,Real assumed_mean)
```

AST · строки 128–131

```
130 Возвращает detail::one_sample_z_test_impl<std::pair<Real, Real>>(std::begin(v), std::end(v), assumed_mean)
```

<a id="sym-1691404"></a>

## boost::math::statistics::two_sample_z_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/z_test.hpp, строка 135 · function

```
std::pair<double,double> boost::math::statistics::two_sample_z_test(ForwardIterator begin_1,ForwardIterator end_1,ForwardIterator begin_2,ForwardIterator end_2)
```

AST · строки 135–138

```
137 Возвращает detail::two_sample_z_test_impl<std::pair<double, double>>(begin_1, end_1, begin_2, end_2)
```

<a id="sym-1691405"></a>

## boost::math::statistics::two_sample_z_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/z_test.hpp, строка 142 · function

```
std::pair<Real,Real> boost::math::statistics::two_sample_z_test(ForwardIterator begin_1,ForwardIterator end_1,ForwardIterator begin_2,ForwardIterator end_2)
```

AST · строки 142–145

```
144 Возвращает detail::two_sample_z_test_impl<std::pair<Real, Real>>(begin_1, end_1, begin_2, end_2)
```

<a id="sym-1691406"></a>

## boost::math::statistics::two_sample_z_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/z_test.hpp, строка 148 · function

```
std::pair<double,double> boost::math::statistics::two_sample_z_test(Container const & u,Container const & v)
```

AST · строки 148–151

```
150 Возвращает detail::two_sample_z_test_impl<std::pair<double, double>>(std::begin(u), std::end(u), std::begin(v), std::end(v))
```

<a id="sym-1691407"></a>

## boost::math::statistics::two_sample_z_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/statistics/z_test.hpp, строка 154 · function

```
std::pair<Real,Real> boost::math::statistics::two_sample_z_test(Container const & u,Container const & v)
```

AST · строки 154–157

```
156 Возвращает detail::two_sample_z_test_impl<std::pair<Real, Real>>(std::begin(u), std::end(u), std::begin(v), std::end(v))
```

<a id="sym-1691408"></a>

## boost::math::tools::agm

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/agm.hpp, строка 14 · function

```
Real boost::math::tools::agm(Real a,Real g)
```

AST · строки 14–43

```
16 Объявляет — using std::sqrt;
18 Если (a < g)
21   Возвращает agm(g, a)
24 Если (a <= 0 || g <= 0)
25   Если (a < 0 || g < 0)
26     Возвращает std::numeric_limits<Real>::quiet_NaN()
28   Возвращает Real(0)
33 Объявляет — const Real scale = sqrt(std::numeric_limits<Real>::epsilon())/512;
34 Цикл с условием — while (a-g > scale*g)
36   Объявляет — Real anp1 = (a + g)/2;
37   Записывает в g значение sqrt(a*g)
38   Записывает в a значение anp1
42 Возвращает (a + g)/2
```

<a id="sym-1691409"></a>

## boost::math::tools::make_big_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/big_constant.hpp, строка 52 · function

```
BOOST_MATH_GPU_ENABLED T boost::math::tools::make_big_value(largest_float v,const char *,std::true_type const &,std::false_type const &)
```

Границы Ctags · строки 52–55

```
54 Возвращает static_cast<T>(v)
```

<a id="sym-1691410"></a>

## boost::math::tools::make_big_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/big_constant.hpp, строка 57 · function

```
BOOST_MATH_GPU_ENABLED T boost::math::tools::make_big_value(largest_float v,const char *,std::true_type const &,std::true_type const &)
```

Границы Ctags · строки 57–60

```
59 Возвращает static_cast<T>(v)
```

<a id="sym-1691411"></a>

## boost::math::tools::make_big_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/big_constant.hpp, строка 63 · function

```
T boost::math::tools::make_big_value(largest_float,const char * s,std::false_type const &,std::false_type const &)
```

AST · строки 63–66

```
65 Возвращает boost::lexical_cast<T>(s)
```

<a id="sym-1691412"></a>

## boost::math::tools::make_big_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/big_constant.hpp, строка 69 · function

```
T boost::math::tools::make_big_value(largest_float,const char *,std::false_type const &,std::false_type const &)
```

AST · строки 69–72

```
71 Операция — static_assert(sizeof(T) == 0, "Type is unsupported in standalone mode. Please disable and try again.");
```

<a id="sym-1691413"></a>

## boost::math::tools::make_big_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/big_constant.hpp, строка 75 · function

```
T boost::math::tools::make_big_value(largest_float,const char * s,std::false_type const &,std::true_type const &)
```

Возвращает результат T с аргументами s. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 75–78

```
77 Возвращает T(s)
```

<a id="sym-1691414"></a>

## boost::math::tools::means_and_covariance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/bivariate_statistics.hpp, строка 20 · function

```
auto boost::math::tools::means_and_covariance(Container const & u,Container const & v)
```

AST · строки 20–42

```
22 Операция — using Real = typename Container::value_type;
23 Объявляет — using std::size;
24 Вызывает BOOST_MATH_ASSERT_MSG(size(u) == size(v), "The size of each vector must be the same to compute covariance.")
25 Вызывает BOOST_MATH_ASSERT_MSG(size(u) > 0, "Computing covariance requires at least one sample.")
28 Объявляет — Real cov = 0;
29 Объявляет — Real mu_u = u[0];
30 Объявляет — Real mu_v = v[0];
32 Цикл — for(size_t i = 1; i < size(u); ++i)
34   Объявляет — Real u_tmp = (u[i] - mu_u)/(i+1);
35   Объявляет — Real v_tmp = v[i] - mu_v;
36   Обновляет cov операцией += с i*u_tmp*v_tmp
37   Записывает в mu_u значение mu_u + u_tmp
38   Записывает в mu_v значение mu_v + v_tmp/(i+1)
41 Возвращает std::make_tuple(mu_u, mu_v, cov/size(u))
```

<a id="sym-1691415"></a>

## boost::math::tools::covariance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/bivariate_statistics.hpp, строка 45 · function

```
auto boost::math::tools::covariance(Container const & u,Container const & v)
```

AST · строки 45–49

```
47 Объявляет — auto [mu_u, mu_v, cov] = boost::math::tools::means_and_covariance(u, v);
48 Возвращает cov
```

<a id="sym-1691416"></a>

## boost::math::tools::correlation_coefficient

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/bivariate_statistics.hpp, строка 52 · function

```
auto boost::math::tools::correlation_coefficient(Container const & u,Container const & v)
```

AST · строки 52–93

```
54 Операция — using Real = typename Container::value_type;
55 Объявляет — using std::size;
56 Вызывает BOOST_MATH_ASSERT_MSG(size(u) == size(v), "The size of each vector must be the same to compute covariance.")
57 Вызывает BOOST_MATH_ASSERT_MSG(size(u) > 0, "Computing covariance requires at least two samples.")
59 Объявляет — Real cov = 0;
60 Объявляет — Real mu_u = u[0];
61 Объявляет — Real mu_v = v[0];
62 Объявляет — Real Qu = 0;
63 Объявляет — Real Qv = 0;
65 Цикл — for(size_t i = 1; i < size(u); ++i)
67   Объявляет — Real u_tmp = u[i] - mu_u;
68   Объявляет — Real v_tmp = v[i] - mu_v;
69   Записывает в Qu значение Qu + (i*u_tmp*u_tmp)/(i+1)
70   Записывает в Qv значение Qv + (i*v_tmp*v_tmp)/(i+1)
71   Обновляет cov операцией += с i*u_tmp*v_tmp/(i+1)
72   Записывает в mu_u значение mu_u + u_tmp/(i+1)
73   Записывает в mu_v значение mu_v + v_tmp/(i+1)
79 Если (Qu == 0 || Qv == 0)
81   Возвращает std::numeric_limits<Real>::quiet_NaN()
85 Объявляет — Real rho = cov/sqrt(Qu*Qv);
86 Если (rho > 1)
87   Записывает в rho значение 1
89 Если (rho < -1)
90   Записывает в rho значение -1
92 Возвращает rho
```

<a id="sym-1691417"></a>

## boost::math::tools::centered_continued_fraction::centered_continued_fraction

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/centered_continued_fraction.hpp, строка 37 · function

```
boost::math::tools::centered_continued_fraction::centered_continued_fraction(Real x)
```

AST с фрагментами · строки 37–105

```
37 Инициализирует — : x_{x}
38 Операция — static_assert(std::is_integral_v<Z> && std::is_signed_v<Z>, "Centered continued fractions require signed integer types.");
40 Объявляет — using std::round;
41 Объявляет — using std::abs;
42 Объявляет — using std::sqrt;
43 Объявляет — using std::isfinite;
44 Если (!isfinite(x))
46   Выбрасывает исключение — throw std::domain_error("Cannot convert non-finites into continued fractions.");
48 Вызывает b_.reserve(50)
49 Объявляет — Real bj = round(x);
50 Вызывает b_.push_back(static_cast<Z>(bj))
51 Если (bj == x)
53   Вызывает b_.shrink_to_fit()
54   Завершает вызов без значения
56 Записывает в x значение 1/(x-bj)
57 Объявляет — Real f = bj;
58 Если (bj == 0)
60   Записывает в f значение 16*(std::numeric_limits<Real>::min)()
62 Объявляет — Real C = f;
63 Объявляет — Real D = 0;
64 Объявляет — int i = 0;
65 Цикл с условием — while (abs(f - x_) >= (1 + i++)*std::numeric_limits<Real>::epsilon()*abs(x_))
67   Записывает в bj значение round(x)
68   Вызывает b_.push_back(static_cast<Z>(bj))
69   Записывает в x значение 1/(x-bj)
70   Обновляет D операцией += с bj
71   Если (D == 0)
72     Записывает в D значение 16*(std::numeric_limits<Real>::min)()
74   Записывает в C значение bj + 1/C
75   Если (C==0)
77     Записывает в C значение 16*(std::numeric_limits<Real>::min)()
79   Записывает в D значение 1/D
80   Обновляет f операцией *= с (C*D)
83 Если (b_.size() > 2 && b_.back() == 1)
85   Обновляет b_[b_.size() - 2] операцией += с 1
86   Вызывает b_.resize(b_.size() - 1)
88 Вызывает b_.shrink_to_fit()
90 Цикл — for (size_t i = 1; i < b_.size(); ++i)
92   Если (b_[i] == 0)
93     Объявляет — std::ostringstream oss;
94     Операция — oss << "Found a zero partial denominator: b[" << i << "] = " << b_[i] << "." #ifndef BOOST_MATH_STANDALONE << " This means the integer type '" << boost::core::demangle(typeid(Z).name()) #else << " This means the integer type '" << typeid(Z).name() #endif << "' has overflowed and you need to use a wider type," << " or there is a bug."
102     Выбрасывает исключение — throw std::overflow_error(oss.str());
```

<a id="sym-1691418"></a>

## boost::math::tools::centered_continued_fraction::khinchin_geometric_mean

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/centered_continued_fraction.hpp, строка 107 · function

```
Real boost::math::tools::centered_continued_fraction::khinchin_geometric_mean() const
```

AST · строки 107–130

```
108 Если (b_.size() == 1)
110   Возвращает std::numeric_limits<Real>::quiet_NaN()
112 Объявляет — using std::log;
113 Объявляет — using std::exp;
114 Объявляет — using std::abs;
115 Объявляет — const std::array<Real, 7> logs{std::numeric_limits<Real>::quiet_NaN(), Real(0), log(static_cast<Real>(2)), log(static_cast<Real>(3)), log(static_cast<Real>(4)), log(static_cast<Real>(5)), log(static_cast<Real>(6))};
116 Объявляет — Real log_prod = 0;
117 Цикл — for (size_t i = 1; i < b_.size(); ++i)
119   Если (abs(b_[i]) < static_cast<Z>(logs.size()))
121     Обновляет log_prod операцией += с logs[abs(b_[i])]
123   Иначе
125     Обновляет log_prod операцией += с log(static_cast<Real>(abs(b_[i])))
128 Обновляет log_prod операцией /= с (b_.size()-1)
129 Возвращает exp(log_prod)
```

<a id="sym-1691419"></a>

## boost::math::tools::centered_continued_fraction::partial_denominators

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/centered_continued_fraction.hpp, строка 132 · function

```
const std::vector<Z> & boost::math::tools::centered_continued_fraction::partial_denominators() const
```

Границы Ctags · строки 132–134

```
133 Возвращает b_
```

<a id="sym-1691420"></a>

## boost::math::tools::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/centered_continued_fraction.hpp, строка 146 · function

```
std::ostream & boost::math::tools::operator <<(std::ostream & out,centered_continued_fraction<Real,Z2> & scf)
```

Границы Ctags · строки 146–169

```
147 Объявляет — constexpr const int p = std::numeric_limits<Real>::max_digits10;
148 Если (p == 2147483647)
150   Операция — out << std::setprecision(scf.x_.backend().precision())
152 Иначе
154   Операция — out << std::setprecision(p)
157 Операция — out << "[" << scf.b_.front()
158 Если (scf.b_.size() > 1)
160   Операция — out << "; "
161   Цикл — for (size_t i = 1; i < scf.b_.size() -1; ++i)
163     Операция — out << scf.b_[i] << ", "
165   Операция — out << scf.b_.back()
167 Операция — out << "]"
168 Возвращает out
```

<a id="sym-1691421"></a>

## boost::math::tools::cohen_acceleration

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/cohen_acceleration.hpp, строка 17 · function

```
auto boost::math::tools::cohen_acceleration(G & generator,std::int64_t n=-1)
```

AST · строки 17–48

```
19 Операция — using Real = decltype(generator());
22 Объявляет — using std::log;
23 Объявляет — using std::pow;
24 Объявляет — using std::ceil;
25 Объявляет — using std::sqrt;
27 Объявляет — auto n_ = static_cast<Real>(n);
28 Если (n < 0)
32   Записывает в n_ значение static_cast<Real>(ceil(log(Real(4)/std::numeric_limits<Real>::epsilon())*Real(0.5672963285532555)))
33   Записывает в n значение static_cast<std::int64_t>(n_)
36 Объявляет — auto d = static_cast<Real>(pow(Real(3 + sqrt(Real(8))), n_));
37 Записывает в d значение (d + Real(1)/d)/2
38 Объявляет — Real b = -1;
39 Объявляет — Real c = -d;
40 Объявляет — Real s = 0;
41 Цикл — for (Real k = 0; k < n_; ++k)
42   Записывает в c значение b - c
43   Обновляет s операцией += с c*generator()
44   Записывает в b значение (k+n_)*(k-n_)*b/((k+Real(1)/Real(2))*(k+1))
47 Возвращает s/d
```

<a id="sym-1691422"></a>

## boost::math::tools::write_png

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/color_maps.hpp, строка 27 · function

```
unsigned boost::math::tools::write_png(const std::string & filename,const std::vector<std::uint8_t> & img,std::size_t width,std::size_t height)
```

AST · строки 27–36

```
30 Объявляет — unsigned error = lodepng::encode(filename, img, width, height, LodePNGColorType::LCT_RGBA, 8);
32 Если (error)
33   Операция — std::cerr << "Error encoding png: " << lodepng_error_text(error) << "\n"
35 Возвращает error
```

<a id="sym-1691423"></a>

## boost::math::tools::detail::color_map_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/color_maps.hpp, строка 1866 · function

```
std::array<Real,3> boost::math::tools::detail::color_map_(Real scalar,std::array<std::array<Real,3>,256> const & table)
```

AST · строки 1866–1895

```
1867 Операция — static_assert(std::is_floating_point_v<Real>, "Color tables are only implemented in floating point " "arithmetic. If you require bytes please submit an issue or " "pull request");
1872 Объявляет — using boost::math::isnan;
1874 Если ((isnan)(scalar))
1876   Записывает в scalar значение static_cast<Real>(0)
1878 Иначе
1880   Записывает в scalar значение std::clamp(scalar, static_cast<Real>(0), static_cast<Real>(1))
1883 Если (scalar == static_cast<Real>(1))
1884   Возвращает table.back()
1887 Объявляет — Real s = (table.size() - 1) * scalar;
1888 Объявляет — Real ii = std::floor(s);
1889 Объявляет — Real t = s - ii;
1890 Объявляет — auto i = static_cast<std::size_t>(ii);
1891 Объявляет — auto const &rgb0 = table[i];
1892 Объявляет — auto const &rgb1 = table[i + 1];
1893 Возвращает {(1 - t) * rgb0[0] + t * rgb1[0], (1 - t) * rgb0[1] + t * rgb1[1], (1 - t) * rgb0[2] + t * rgb1[2]}
```

<a id="sym-1691424"></a>

## boost::math::tools::viridis

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/color_maps.hpp, строка 1898 · function

```
std::array<Real,3> boost::math::tools::viridis(Real x)
```

AST · строки 1898–1900

```
1899 Возвращает detail::color_map_<Real>(x, detail::viridis_data_<Real>)
```

<a id="sym-1691425"></a>

## boost::math::tools::smooth_cool_warm

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/color_maps.hpp, строка 1902 · function

```
std::array<Real,3> boost::math::tools::smooth_cool_warm(Real x)
```

AST · строки 1902–1904

```
1903 Возвращает detail::color_map_<Real>(x, detail::smooth_cool_warm_data_<Real>)
```

<a id="sym-1691426"></a>

## boost::math::tools::plasma

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/color_maps.hpp, строка 1906 · function

```
std::array<Real,3> boost::math::tools::plasma(Real x)
```

AST · строки 1906–1908

```
1907 Возвращает detail::color_map_<Real>(x, detail::plasma_data_<Real>)
```

<a id="sym-1691427"></a>

## boost::math::tools::black_body

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/color_maps.hpp, строка 1910 · function

```
std::array<Real,3> boost::math::tools::black_body(Real x)
```

AST · строки 1910–1912

```
1911 Возвращает detail::color_map_<Real>(x, detail::black_body_data_<Real>)
```

<a id="sym-1691428"></a>

## boost::math::tools::inferno

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/color_maps.hpp, строка 1914 · function

```
std::array<Real,3> boost::math::tools::inferno(Real x)
```

AST · строки 1914–1916

```
1915 Возвращает detail::color_map_<Real>(x, detail::inferno_data_<Real>)
```

<a id="sym-1691429"></a>

## boost::math::tools::kindlmann

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/color_maps.hpp, строка 1918 · function

```
std::array<Real,3> boost::math::tools::kindlmann(Real x)
```

AST · строки 1918–1920

```
1919 Возвращает detail::color_map_<Real>(x, detail::kindlmann_data_<Real>)
```

<a id="sym-1691430"></a>

## boost::math::tools::extended_kindlmann

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/color_maps.hpp, строка 1923 · function

```
std::array<Real,3> boost::math::tools::extended_kindlmann(Real x)
```

AST · строки 1923–1925

```
1924 Возвращает detail::color_map_<Real>(x, detail::extended_kindlmann_data_<Real>)
```

<a id="sym-1691431"></a>

## boost::math::tools::to_8bit_rgba

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/color_maps.hpp, строка 1928 · function

```
std::array<std::uint8_t,4> boost::math::tools::to_8bit_rgba(const std::array<Real,3> & v)
```

AST · строки 1928–1939

```
1929 Объявляет — using std::sqrt;
1930 Объявляет — std::array<std::uint8_t, 4> pixel {};
1931 Цикл — for (auto i = 0; i < 3; ++i)
1933   Объявляет — Real u = sqrt(v[i]);
1934   Записывает в pixel[i] значение 255 * std::clamp(u, static_cast<Real>(0), static_cast<Real>(1))
1937 Записывает в pixel[3] значение 255
1938 Возвращает pixel
```

<a id="sym-1691432"></a>

## boost::math::tools::summation_condition_number::summation_condition_number

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/condition_numbers.hpp, строка 18 · function

```
boost::math::tools::summation_condition_number::summation_condition_number(Real const x=0)
```

AST · строки 18–24

```
20 Объявляет — using std::abs;
21 Записывает в m_l1 значение abs(x)
22 Записывает в m_sum значение x
23 Записывает в m_c значение 0
```

<a id="sym-1691433"></a>

## boost::math::tools::summation_condition_number::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/condition_numbers.hpp, строка 26 · function

```
void boost::math::tools::summation_condition_number::operator +=(Real const & x)
```

AST с фрагментами · строки 26–42

```
28 Объявляет — using std::abs;
30 Обновляет m_l1 операцией += с abs(x)
31 Вложенное определение — BOOST_MATH_IF_CONSTEXPR (kahan)
38 Операция — else { m_sum += x; }
```

<a id="sym-1691434"></a>

## boost::math::tools::summation_condition_number::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/condition_numbers.hpp, строка 44 · function

```
void boost::math::tools::summation_condition_number::operator -=(Real const & x)
```

AST с фрагментами · строки 44–47

```
46 Вызывает this->operator+=(-x)
```

<a id="sym-1691435"></a>

## boost::math::tools::summation_condition_number::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/condition_numbers.hpp, строка 54 · function

```
Real boost::math::tools::summation_condition_number::operator ()() const
```

AST · строки 54–62

```
56 Объявляет — using std::abs;
57 Если (m_sum == Real(0) && m_l1 != Real(0))
59   Возвращает std::numeric_limits<Real>::infinity()
61 Возвращает m_l1/abs(m_sum)
```

<a id="sym-1691436"></a>

## boost::math::tools::summation_condition_number::sum

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/condition_numbers.hpp, строка 64 · function

```
Real boost::math::tools::summation_condition_number::sum() const
```

AST · строки 64–70

```
69 Возвращает m_sum + m_c
```

<a id="sym-1691437"></a>

## boost::math::tools::summation_condition_number::l1_norm

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/condition_numbers.hpp, строка 72 · function

```
Real boost::math::tools::summation_condition_number::l1_norm() const
```

AST · строки 72–75

```
74 Возвращает m_l1
```

<a id="sym-1691438"></a>

## boost::math::tools::evaluation_condition_number

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/condition_numbers.hpp, строка 84 · function

```
Real boost::math::tools::evaluation_condition_number(F const & f,Real const & x)
```

AST с фрагментами · строки 84–141

```
86 Объявляет — using std::abs;
87 Объявляет — using std::isnan;
88 Объявляет — using std::sqrt;
89 Объявляет — using boost::math::differentiation::finite_difference_derivative;
91 Объявляет — Real fx = f(x);
92 Если (isnan(fx))
94   Возвращает std::numeric_limits<Real>::quiet_NaN()
96 Объявляет — bool caught_exception = false;
97 Объявляет — Real fp;
98 Ветка препроцессора — #ifndef BOOST_MATH_NO_EXCEPTIONS
99   Защищённый блок — try
101     Операция — #endif
102     Записывает в fp значение finite_difference_derivative(f, x)
103     Ветка препроцессора — #ifndef BOOST_MATH_NO_EXCEPTIONS
105     Обработчик исключения — catch(...)
107       Записывает в caught_exception значение true
110 Если (isnan(fp) || caught_exception)
113   Записывает в fp значение finite_difference_derivative<decltype(f), Real, 1>(f, x)
114   Если (isnan(fp))
117     Объявляет — const Real eps = (std::numeric_limits<Real>::epsilon)();
118     Объявляет — Real h = - 2 * sqrt(eps);
119     Записывает в h значение boost::math::differentiation::detail::make_xph_representable(x, h)
120     Объявляет — Real yh = f(x + h);
121     Объявляет — Real y0 = f(x);
122     Объявляет — Real diff = yh - y0;
123     Записывает в fp значение diff / h
124     Если (isnan(fp))
126       Возвращает std::numeric_limits<Real>::quiet_NaN()
131 Если (fx == 0)
133   Если (x==0 || fp==0)
135     Возвращает std::numeric_limits<Real>::quiet_NaN()
137   Возвращает std::numeric_limits<Real>::infinity()
140 Возвращает abs(x*fp/fx)
```

<a id="sym-1691439"></a>

## boost::math::tools::BOOST_MATH_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/config.hpp, строка 542 · function

```
T max boost::math::tools::BOOST_MATH_PREVENT_MACRO_SUBSTITUTION(T a,T b,T c)
```

Границы Ctags · строки 542–545

```
544 Возвращает (std::max)((std::max)(a, b), c)
```

<a id="sym-1691440"></a>

## boost::math::tools::BOOST_MATH_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/config.hpp, строка 548 · function

```
T max boost::math::tools::BOOST_MATH_PREVENT_MACRO_SUBSTITUTION(T a,T b,T c,T d)
```

Границы Ctags · строки 548–551

```
550 Возвращает (std::max)((std::max)(a, b), (std::max)(c, d))
```

<a id="sym-1691441"></a>

## boost::math::suppress_unused_variable_warning

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/config.hpp, строка 556 · function

```
void boost::math::suppress_unused_variable_warning(const T &)
```

Границы Ctags · строки 556–558

```
557 Пустое тело функции.
```

<a id="sym-1691442"></a>

## boost::math::detail::fpu_guard::fpu_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/config.hpp, строка 595 · function

```
boost::math::detail::fpu_guard::fpu_guard()
```

AST · строки 595–599

```
597 Вызывает fegetexceptflag(&m_flags, FE_ALL_EXCEPT)
598 Вызывает feclearexcept(FE_ALL_EXCEPT)
```

<a id="sym-1691443"></a>

## boost::math::detail::fpu_guard::~fpu_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/config.hpp, строка 600 · function

```
boost::math::detail::fpu_guard::~fpu_guard()
```

Передаёт управление fesetexceptflag с аргументами &m_flags, FE_ALL_EXCEPT. Сам вызов записан как отдельная инструкция.

AST · строки 600–603

```
602 Вызывает fesetexceptflag(&m_flags, FE_ALL_EXCEPT)
```

<a id="sym-1691444"></a>

## gpu_safe_swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/config.hpp, строка 739 · function

```
BOOST_MATH_GPU_ENABLED void gpu_safe_swap(T & a,T & b)
```

AST · строки 739–739

```
739 Объявляет — T t(a);
739 Записывает в a значение b
739 Записывает в b значение t
```

<a id="sym-1691445"></a>

## gpu_safe_min

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/config.hpp, строка 741 · function

```
BOOST_MATH_GPU_ENABLED T gpu_safe_min(const T & a,const T & b)
```

AST · строки 741–741

```
741 Возвращает a < b ? a : b
```

<a id="sym-1691446"></a>

## gpu_safe_max

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/config.hpp, строка 743 · function

```
BOOST_MATH_GPU_ENABLED T gpu_safe_max(const T & a,const T & b)
```

AST · строки 743–743

```
743 Возвращает a > b ? a : b
```

<a id="sym-1691447"></a>

## gpu_safe_swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/config.hpp, строка 824 · function

```
BOOST_MATH_GPU_ENABLED void gpu_safe_swap(T & a,T & b)
```

AST · строки 824–824

```
824 Объявляет — T t(a);
824 Записывает в a значение b
824 Записывает в b значение t
```

<a id="sym-1691448"></a>

## boost::math::tools::convert_from_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/convert_from_string.hpp, строка 40 · function

```
Real boost::math::tools::convert_from_string(const char * p,const std::false_type &)
```

AST · строки 40–68

```
42 Ветка препроцессора — #ifdef BOOST_MATH_NO_LEXICAL_CAST
45   Операция — static_assert(sizeof(Real) == 0, "boost.lexical_cast is not supported in standalone mode.");
46   Операция — (void)p
47   Возвращает Real(0)
49   Ветка препроцессора — #elif defined(BOOST_MATH_USE_CHARCONV_FOR_CONVERSION)
51     Если (std::is_arithmetic_v<Real>)
53       Объявляет — Real v {};
54       Вызывает std::from_chars(p, p + std::strlen(p), v)
56       Возвращает v
58     Иначе
60       Возвращает boost::lexical_cast<Real>(p)
63     Ветка препроцессора — #else
65       Возвращает boost::lexical_cast<Real>(p)
```

<a id="sym-1691449"></a>

## boost::math::tools::convert_from_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/convert_from_string.hpp, строка 70 · function

```
const char * boost::math::tools::convert_from_string(const char * p,const std::true_type &)
```

AST · строки 70–73

```
72 Возвращает p
```

<a id="sym-1691450"></a>

## boost::math::tools::convert_from_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/convert_from_string.hpp, строка 75 · function

```
convert_from_string_result<Real>::type boost::math::tools::convert_from_string(const char * p)
```

AST · строки 75–78

```
77 Возвращает convert_from_string<Real>(p, std::is_constructible<Real, const char*>())
```

<a id="sym-1691451"></a>

## boost::math::tools::cubic_roots

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/cubic_roots.hpp, строка 21 · function

```
std::array<Real,3> boost::math::tools::cubic_roots(Real a,Real b,Real c,Real d)
```

AST · строки 21–120

```
22 Объявляет — using std::abs;
23 Объявляет — using std::acos;
24 Объявляет — using std::cbrt;
25 Объявляет — using std::cos;
26 Объявляет — using std::fma;
27 Объявляет — using std::sqrt;
28 Объявляет — std::array<Real, 3> roots = {std::numeric_limits<Real>::quiet_NaN(), std::numeric_limits<Real>::quiet_NaN(), std::numeric_limits<Real>::quiet_NaN()};
31 Если (a == 0)
33   Если (b == 0)
35     Если (c == 0)
36       Если (d != 0)
38         Возвращает roots
40       Записывает в roots[0] значение 0
41       Записывает в roots[1] значение 0
42       Записывает в roots[2] значение 0
43       Возвращает roots
45     Записывает в roots[0] значение -d / c
46     Возвращает roots
48   Объявляет — auto [x0, x1] = quadratic_roots(b, c, d);
49   Записывает в roots[0] значение x0
50   Записывает в roots[1] значение x1
51   Возвращает roots
53 Если (d == 0)
54   Объявляет — auto [x0, x1] = quadratic_roots(a, b, c);
55   Записывает в roots[0] значение x0
56   Записывает в roots[1] значение x1
57   Записывает в roots[2] значение 0
58   Вызывает std::sort(roots.begin(), roots.end())
59   Возвращает roots
61 Объявляет — Real p = b / a;
62 Объявляет — Real q = c / a;
63 Объявляет — Real r = d / a;
64 Объявляет — Real Q = (p * p - 3 * q) / 9;
65 Объявляет — Real R = (2 * p * p * p - 9 * p * q + 27 * r) / 54;
66 Если (R * R < Q * Q * Q)
67   Объявляет — Real rtQ = sqrt(Q);
68   Объявляет — Real theta = acos(R / (Q * rtQ)) / 3;
69   Объявляет — Real st = sin(theta);
70   Объявляет — Real ct = cos(theta);
71   Записывает в roots[0] значение -2 * rtQ * ct - p / 3
72   Записывает в roots[1] значение -rtQ * (-ct + sqrt(Real(3)) * st) - p / 3
73   Записывает в roots[2] значение rtQ * (ct + sqrt(Real(3)) * st) - p / 3
74 Иначе
82   Объявляет — Real arg = R * R - Q * Q * Q;
83   Объявляет — Real A = (R >= 0 ? -1 : 1) * cbrt(abs(R) + sqrt(arg));
84   Объявляет — Real B = 0;
85   Если (A != 0)
86     Записывает в B значение Q / A
88   Записывает в roots[0] значение A + B - p / 3
92   Если (A == B || arg == 0)
93     Записывает в roots[1] значение -A - p / 3
94     Записывает в roots[2] значение -A - p / 3
98 Перебор — for (auto &r : roots)
103   Объявляет — Real f = fma(a, r, b);
104   Записывает в f значение fma(f, r, c)
105   Записывает в f значение fma(f, r, d)
106   Объявляет — Real df = fma(3 * a, r, 2 * b);
107   Записывает в df значение fma(df, r, c)
108   Если (df != 0)
109     Объявляет — Real d2f = fma(6 * a, r, 2 * b);
110     Объявляет — Real denom = 2 * df * df - f * d2f;
111     Если (denom != 0)
112       Обновляет r операцией -= с 2 * f * df / denom
113     Иначе
114       Обновляет r операцией -= с f / df
118 Вызывает std::sort(roots.begin(), roots.end())
119 Возвращает roots
```

<a id="sym-1691452"></a>

## boost::math::tools::cubic_root_residual

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/cubic_roots.hpp, строка 127 · function

```
std::array<Real,2> boost::math::tools::cubic_root_residual(Real a,Real b,Real c,Real d,Real root)
```

AST · строки 127–149

```
129 Объявляет — using std::abs;
130 Объявляет — using std::fma;
131 Объявляет — std::array<Real, 2> out;
132 Объявляет — Real residual = fma(a, root, b);
133 Записывает в residual значение fma(residual, root, c)
134 Записывает в residual значение fma(residual, root, d)
136 Записывает в out[0] значение residual
143 Записывает в root значение abs(root)
144 Объявляет — Real expected_residual = fma(4 * abs(a), root, 3 * abs(b));
145 Записывает в expected_residual значение fma(expected_residual, root, 2 * abs(c))
146 Записывает в expected_residual значение fma(expected_residual, root, abs(d))
147 Записывает в out[1] значение expected_residual * std::numeric_limits<Real>::epsilon()
148 Возвращает out
```

<a id="sym-1691453"></a>

## boost::math::tools::cubic_root_condition_number

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/cubic_roots.hpp, строка 154 · function

```
Real boost::math::tools::cubic_root_condition_number(Real a,Real b,Real c,Real d,Real root)
```

AST · строки 154–173

```
155 Объявляет — using std::abs;
156 Объявляет — using std::fma;
159 Если (root == static_cast<Real>(0))
160   Возвращает std::numeric_limits<Real>::infinity()
163 Объявляет — Real numerator = fma(abs(a), abs(root), abs(b));
164 Записывает в numerator значение fma(numerator, abs(root), abs(c))
165 Записывает в numerator значение fma(numerator, abs(root), abs(d))
166 Объявляет — Real denominator = fma(3 * a, root, 2 * b);
167 Записывает в denominator значение fma(denominator, root, c)
168 Если (denominator == static_cast<Real>(0))
169   Возвращает std::numeric_limits<Real>::infinity()
171 Обновляет denominator операцией *= с root
172 Возвращает numerator / abs(denominator)
```

<a id="sym-1691454"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_10.hpp, строка 15 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T *,const V &,const boost::math::integral_constant<int,0> *)
```

Границы Ctags · строки 15–18

```
17 Возвращает static_cast<V>(0)
```

<a id="sym-1691455"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_10.hpp, строка 21 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V &,const boost::math::integral_constant<int,1> *)
```

Границы Ctags · строки 21–24

```
23 Возвращает static_cast<V>(a[0])
```

<a id="sym-1691456"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_10.hpp, строка 27 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,2> *)
```

Границы Ctags · строки 27–30

```
29 Возвращает static_cast<V>(a[1] * x + a[0])
```

<a id="sym-1691457"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_10.hpp, строка 33 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,3> *)
```

Границы Ctags · строки 33–36

```
35 Возвращает static_cast<V>((a[2] * x + a[1]) * x + a[0])
```

<a id="sym-1691458"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_10.hpp, строка 39 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,4> *)
```

Границы Ctags · строки 39–42

```
41 Возвращает static_cast<V>(((a[3] * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691459"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_10.hpp, строка 45 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,5> *)
```

Границы Ctags · строки 45–48

```
47 Возвращает static_cast<V>((((a[4] * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691460"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_10.hpp, строка 51 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,6> *)
```

Границы Ctags · строки 51–54

```
53 Возвращает static_cast<V>(((((a[5] * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691461"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_10.hpp, строка 57 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,7> *)
```

Границы Ctags · строки 57–60

```
59 Возвращает static_cast<V>((((((a[6] * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691462"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_10.hpp, строка 63 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,8> *)
```

Границы Ctags · строки 63–66

```
65 Возвращает static_cast<V>(((((((a[7] * x + a[6]) * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691463"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_10.hpp, строка 69 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,9> *)
```

Границы Ctags · строки 69–72

```
71 Возвращает static_cast<V>((((((((a[8] * x + a[7]) * x + a[6]) * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691464"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_10.hpp, строка 75 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,10> *)
```

Границы Ctags · строки 75–78

```
77 Возвращает static_cast<V>(((((((((a[9] * x + a[8]) * x + a[7]) * x + a[6]) * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691465"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_11.hpp, строка 15 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T *,const V &,const boost::math::integral_constant<int,0> *)
```

Границы Ctags · строки 15–18

```
17 Возвращает static_cast<V>(0)
```

<a id="sym-1691466"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_11.hpp, строка 21 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V &,const boost::math::integral_constant<int,1> *)
```

Границы Ctags · строки 21–24

```
23 Возвращает static_cast<V>(a[0])
```

<a id="sym-1691467"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_11.hpp, строка 27 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,2> *)
```

Границы Ctags · строки 27–30

```
29 Возвращает static_cast<V>(a[1] * x + a[0])
```

<a id="sym-1691468"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_11.hpp, строка 33 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,3> *)
```

Границы Ctags · строки 33–36

```
35 Возвращает static_cast<V>((a[2] * x + a[1]) * x + a[0])
```

<a id="sym-1691469"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_11.hpp, строка 39 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,4> *)
```

Границы Ctags · строки 39–42

```
41 Возвращает static_cast<V>(((a[3] * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691470"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_11.hpp, строка 45 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,5> *)
```

Границы Ctags · строки 45–48

```
47 Возвращает static_cast<V>((((a[4] * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691471"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_11.hpp, строка 51 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,6> *)
```

Границы Ctags · строки 51–54

```
53 Возвращает static_cast<V>(((((a[5] * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691472"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_11.hpp, строка 57 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,7> *)
```

Границы Ctags · строки 57–60

```
59 Возвращает static_cast<V>((((((a[6] * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691473"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_11.hpp, строка 63 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,8> *)
```

Границы Ctags · строки 63–66

```
65 Возвращает static_cast<V>(((((((a[7] * x + a[6]) * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691474"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_11.hpp, строка 69 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,9> *)
```

Границы Ctags · строки 69–72

```
71 Возвращает static_cast<V>((((((((a[8] * x + a[7]) * x + a[6]) * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691475"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_11.hpp, строка 75 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,10> *)
```

Границы Ctags · строки 75–78

```
77 Возвращает static_cast<V>(((((((((a[9] * x + a[8]) * x + a[7]) * x + a[6]) * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691476"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_11.hpp, строка 81 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,11> *)
```

Границы Ctags · строки 81–84

```
83 Возвращает static_cast<V>((((((((((a[10] * x + a[9]) * x + a[8]) * x + a[7]) * x + a[6]) * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691477"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_12.hpp, строка 15 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T *,const V &,const boost::math::integral_constant<int,0> *)
```

Границы Ctags · строки 15–18

```
17 Возвращает static_cast<V>(0)
```

<a id="sym-1691478"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_12.hpp, строка 21 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V &,const boost::math::integral_constant<int,1> *)
```

Границы Ctags · строки 21–24

```
23 Возвращает static_cast<V>(a[0])
```

<a id="sym-1691479"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_12.hpp, строка 27 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,2> *)
```

Границы Ctags · строки 27–30

```
29 Возвращает static_cast<V>(a[1] * x + a[0])
```

<a id="sym-1691480"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_12.hpp, строка 33 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,3> *)
```

Границы Ctags · строки 33–36

```
35 Возвращает static_cast<V>((a[2] * x + a[1]) * x + a[0])
```

<a id="sym-1691481"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_12.hpp, строка 39 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,4> *)
```

Границы Ctags · строки 39–42

```
41 Возвращает static_cast<V>(((a[3] * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691482"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_12.hpp, строка 45 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,5> *)
```

Границы Ctags · строки 45–48

```
47 Возвращает static_cast<V>((((a[4] * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691483"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_12.hpp, строка 51 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,6> *)
```

Границы Ctags · строки 51–54

```
53 Возвращает static_cast<V>(((((a[5] * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691484"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_12.hpp, строка 57 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,7> *)
```

Границы Ctags · строки 57–60

```
59 Возвращает static_cast<V>((((((a[6] * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691485"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_12.hpp, строка 63 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,8> *)
```

Границы Ctags · строки 63–66

```
65 Возвращает static_cast<V>(((((((a[7] * x + a[6]) * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691486"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_12.hpp, строка 69 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,9> *)
```

Границы Ctags · строки 69–72

```
71 Возвращает static_cast<V>((((((((a[8] * x + a[7]) * x + a[6]) * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691487"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_12.hpp, строка 75 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,10> *)
```

Границы Ctags · строки 75–78

```
77 Возвращает static_cast<V>(((((((((a[9] * x + a[8]) * x + a[7]) * x + a[6]) * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691488"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_12.hpp, строка 81 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,11> *)
```

Границы Ctags · строки 81–84

```
83 Возвращает static_cast<V>((((((((((a[10] * x + a[9]) * x + a[8]) * x + a[7]) * x + a[6]) * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691489"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_12.hpp, строка 87 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,12> *)
```

Границы Ctags · строки 87–90

```
89 Возвращает static_cast<V>(((((((((((a[11] * x + a[10]) * x + a[9]) * x + a[8]) * x + a[7]) * x + a[6]) * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691490"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_13.hpp, строка 15 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T *,const V &,const boost::math::integral_constant<int,0> *)
```

Границы Ctags · строки 15–18

```
17 Возвращает static_cast<V>(0)
```

<a id="sym-1691491"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_13.hpp, строка 21 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V &,const boost::math::integral_constant<int,1> *)
```

Границы Ctags · строки 21–24

```
23 Возвращает static_cast<V>(a[0])
```

<a id="sym-1691492"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_13.hpp, строка 27 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,2> *)
```

Границы Ctags · строки 27–30

```
29 Возвращает static_cast<V>(a[1] * x + a[0])
```

<a id="sym-1691493"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_13.hpp, строка 33 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,3> *)
```

Границы Ctags · строки 33–36

```
35 Возвращает static_cast<V>((a[2] * x + a[1]) * x + a[0])
```

<a id="sym-1691494"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_13.hpp, строка 39 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,4> *)
```

Границы Ctags · строки 39–42

```
41 Возвращает static_cast<V>(((a[3] * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691495"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_13.hpp, строка 45 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,5> *)
```

Границы Ctags · строки 45–48

```
47 Возвращает static_cast<V>((((a[4] * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691496"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_13.hpp, строка 51 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,6> *)
```

Границы Ctags · строки 51–54

```
53 Возвращает static_cast<V>(((((a[5] * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691497"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_13.hpp, строка 57 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,7> *)
```

Границы Ctags · строки 57–60

```
59 Возвращает static_cast<V>((((((a[6] * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691498"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_13.hpp, строка 63 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,8> *)
```

Границы Ctags · строки 63–66

```
65 Возвращает static_cast<V>(((((((a[7] * x + a[6]) * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691499"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_13.hpp, строка 69 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,9> *)
```

Границы Ctags · строки 69–72

```
71 Возвращает static_cast<V>((((((((a[8] * x + a[7]) * x + a[6]) * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691500"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_13.hpp, строка 75 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,10> *)
```

Границы Ctags · строки 75–78

```
77 Возвращает static_cast<V>(((((((((a[9] * x + a[8]) * x + a[7]) * x + a[6]) * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691501"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_13.hpp, строка 81 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,11> *)
```

Границы Ctags · строки 81–84

```
83 Возвращает static_cast<V>((((((((((a[10] * x + a[9]) * x + a[8]) * x + a[7]) * x + a[6]) * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691502"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_13.hpp, строка 87 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,12> *)
```

Границы Ctags · строки 87–90

```
89 Возвращает static_cast<V>(((((((((((a[11] * x + a[10]) * x + a[9]) * x + a[8]) * x + a[7]) * x + a[6]) * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691503"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_13.hpp, строка 93 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,13> *)
```

Границы Ctags · строки 93–96

```
95 Возвращает static_cast<V>((((((((((((a[12] * x + a[11]) * x + a[10]) * x + a[9]) * x + a[8]) * x + a[7]) * x + a[6]) * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691504"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_14.hpp, строка 15 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T *,const V &,const boost::math::integral_constant<int,0> *)
```

Границы Ctags · строки 15–18

```
17 Возвращает static_cast<V>(0)
```

<a id="sym-1691505"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_14.hpp, строка 21 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V &,const boost::math::integral_constant<int,1> *)
```

Границы Ctags · строки 21–24

```
23 Возвращает static_cast<V>(a[0])
```

<a id="sym-1691506"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_14.hpp, строка 27 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,2> *)
```

Границы Ctags · строки 27–30

```
29 Возвращает static_cast<V>(a[1] * x + a[0])
```

<a id="sym-1691507"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_14.hpp, строка 33 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,3> *)
```

Границы Ctags · строки 33–36

```
35 Возвращает static_cast<V>((a[2] * x + a[1]) * x + a[0])
```

<a id="sym-1691508"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_14.hpp, строка 39 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,4> *)
```

Границы Ctags · строки 39–42

```
41 Возвращает static_cast<V>(((a[3] * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691509"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_14.hpp, строка 45 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,5> *)
```

Границы Ctags · строки 45–48

```
47 Возвращает static_cast<V>((((a[4] * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691510"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_14.hpp, строка 51 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,6> *)
```

Границы Ctags · строки 51–54

```
53 Возвращает static_cast<V>(((((a[5] * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691511"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_14.hpp, строка 57 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,7> *)
```

Границы Ctags · строки 57–60

```
59 Возвращает static_cast<V>((((((a[6] * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691512"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_14.hpp, строка 63 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,8> *)
```

Границы Ctags · строки 63–66

```
65 Возвращает static_cast<V>(((((((a[7] * x + a[6]) * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691513"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_14.hpp, строка 69 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,9> *)
```

Границы Ctags · строки 69–72

```
71 Возвращает static_cast<V>((((((((a[8] * x + a[7]) * x + a[6]) * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691514"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_14.hpp, строка 75 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,10> *)
```

Границы Ctags · строки 75–78

```
77 Возвращает static_cast<V>(((((((((a[9] * x + a[8]) * x + a[7]) * x + a[6]) * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691515"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_14.hpp, строка 81 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,11> *)
```

Границы Ctags · строки 81–84

```
83 Возвращает static_cast<V>((((((((((a[10] * x + a[9]) * x + a[8]) * x + a[7]) * x + a[6]) * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691516"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_14.hpp, строка 87 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,12> *)
```

Границы Ctags · строки 87–90

```
89 Возвращает static_cast<V>(((((((((((a[11] * x + a[10]) * x + a[9]) * x + a[8]) * x + a[7]) * x + a[6]) * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691517"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_14.hpp, строка 93 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,13> *)
```

Границы Ctags · строки 93–96

```
95 Возвращает static_cast<V>((((((((((((a[12] * x + a[11]) * x + a[10]) * x + a[9]) * x + a[8]) * x + a[7]) * x + a[6]) * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691518"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_14.hpp, строка 99 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,14> *)
```

Границы Ctags · строки 99–102

```
101 Возвращает static_cast<V>(((((((((((((a[13] * x + a[12]) * x + a[11]) * x + a[10]) * x + a[9]) * x + a[8]) * x + a[7]) * x + a[6]) * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691519"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_15.hpp, строка 15 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T *,const V &,const boost::math::integral_constant<int,0> *)
```

Границы Ctags · строки 15–18

```
17 Возвращает static_cast<V>(0)
```

<a id="sym-1691520"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_15.hpp, строка 21 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V &,const boost::math::integral_constant<int,1> *)
```

Границы Ctags · строки 21–24

```
23 Возвращает static_cast<V>(a[0])
```

<a id="sym-1691521"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_15.hpp, строка 27 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,2> *)
```

Границы Ctags · строки 27–30

```
29 Возвращает static_cast<V>(a[1] * x + a[0])
```

<a id="sym-1691522"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_15.hpp, строка 33 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,3> *)
```

Границы Ctags · строки 33–36

```
35 Возвращает static_cast<V>((a[2] * x + a[1]) * x + a[0])
```

<a id="sym-1691523"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_15.hpp, строка 39 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,4> *)
```

Границы Ctags · строки 39–42

```
41 Возвращает static_cast<V>(((a[3] * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691524"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_15.hpp, строка 45 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,5> *)
```

Границы Ctags · строки 45–48

```
47 Возвращает static_cast<V>((((a[4] * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691525"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_15.hpp, строка 51 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,6> *)
```

Границы Ctags · строки 51–54

```
53 Возвращает static_cast<V>(((((a[5] * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691526"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_15.hpp, строка 57 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,7> *)
```

Границы Ctags · строки 57–60

```
59 Возвращает static_cast<V>((((((a[6] * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691527"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_15.hpp, строка 63 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,8> *)
```

Границы Ctags · строки 63–66

```
65 Возвращает static_cast<V>(((((((a[7] * x + a[6]) * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691528"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_15.hpp, строка 69 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,9> *)
```

Границы Ctags · строки 69–72

```
71 Возвращает static_cast<V>((((((((a[8] * x + a[7]) * x + a[6]) * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691529"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_15.hpp, строка 75 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,10> *)
```

Границы Ctags · строки 75–78

```
77 Возвращает static_cast<V>(((((((((a[9] * x + a[8]) * x + a[7]) * x + a[6]) * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691530"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_15.hpp, строка 81 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,11> *)
```

Границы Ctags · строки 81–84

```
83 Возвращает static_cast<V>((((((((((a[10] * x + a[9]) * x + a[8]) * x + a[7]) * x + a[6]) * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691531"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_15.hpp, строка 87 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,12> *)
```

Границы Ctags · строки 87–90

```
89 Возвращает static_cast<V>(((((((((((a[11] * x + a[10]) * x + a[9]) * x + a[8]) * x + a[7]) * x + a[6]) * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691532"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_15.hpp, строка 93 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,13> *)
```

Границы Ctags · строки 93–96

```
95 Возвращает static_cast<V>((((((((((((a[12] * x + a[11]) * x + a[10]) * x + a[9]) * x + a[8]) * x + a[7]) * x + a[6]) * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691533"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_15.hpp, строка 99 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,14> *)
```

Границы Ctags · строки 99–102

```
101 Возвращает static_cast<V>(((((((((((((a[13] * x + a[12]) * x + a[11]) * x + a[10]) * x + a[9]) * x + a[8]) * x + a[7]) * x + a[6]) * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691534"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_15.hpp, строка 105 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,15> *)
```

Границы Ctags · строки 105–108

```
107 Возвращает static_cast<V>((((((((((((((a[14] * x + a[13]) * x + a[12]) * x + a[11]) * x + a[10]) * x + a[9]) * x + a[8]) * x + a[7]) * x + a[6]) * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691535"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_16.hpp, строка 15 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T *,const V &,const boost::math::integral_constant<int,0> *)
```

Границы Ctags · строки 15–18

```
17 Возвращает static_cast<V>(0)
```

<a id="sym-1691536"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_16.hpp, строка 21 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V &,const boost::math::integral_constant<int,1> *)
```

Границы Ctags · строки 21–24

```
23 Возвращает static_cast<V>(a[0])
```

<a id="sym-1691537"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_16.hpp, строка 27 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,2> *)
```

Границы Ctags · строки 27–30

```
29 Возвращает static_cast<V>(a[1] * x + a[0])
```

<a id="sym-1691538"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_16.hpp, строка 33 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,3> *)
```

Границы Ctags · строки 33–36

```
35 Возвращает static_cast<V>((a[2] * x + a[1]) * x + a[0])
```

<a id="sym-1691539"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_16.hpp, строка 39 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,4> *)
```

Границы Ctags · строки 39–42

```
41 Возвращает static_cast<V>(((a[3] * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691540"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_16.hpp, строка 45 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,5> *)
```

Границы Ctags · строки 45–48

```
47 Возвращает static_cast<V>((((a[4] * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691541"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_16.hpp, строка 51 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,6> *)
```

Границы Ctags · строки 51–54

```
53 Возвращает static_cast<V>(((((a[5] * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691542"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_16.hpp, строка 57 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,7> *)
```

Границы Ctags · строки 57–60

```
59 Возвращает static_cast<V>((((((a[6] * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691543"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_16.hpp, строка 63 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,8> *)
```

Границы Ctags · строки 63–66

```
65 Возвращает static_cast<V>(((((((a[7] * x + a[6]) * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691544"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_16.hpp, строка 69 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,9> *)
```

Границы Ctags · строки 69–72

```
71 Возвращает static_cast<V>((((((((a[8] * x + a[7]) * x + a[6]) * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691545"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_16.hpp, строка 75 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,10> *)
```

Границы Ctags · строки 75–78

```
77 Возвращает static_cast<V>(((((((((a[9] * x + a[8]) * x + a[7]) * x + a[6]) * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691546"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_16.hpp, строка 81 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,11> *)
```

Границы Ctags · строки 81–84

```
83 Возвращает static_cast<V>((((((((((a[10] * x + a[9]) * x + a[8]) * x + a[7]) * x + a[6]) * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691547"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_16.hpp, строка 87 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,12> *)
```

Границы Ctags · строки 87–90

```
89 Возвращает static_cast<V>(((((((((((a[11] * x + a[10]) * x + a[9]) * x + a[8]) * x + a[7]) * x + a[6]) * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691548"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_16.hpp, строка 93 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,13> *)
```

Границы Ctags · строки 93–96

```
95 Возвращает static_cast<V>((((((((((((a[12] * x + a[11]) * x + a[10]) * x + a[9]) * x + a[8]) * x + a[7]) * x + a[6]) * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691549"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_16.hpp, строка 99 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,14> *)
```

Границы Ctags · строки 99–102

```
101 Возвращает static_cast<V>(((((((((((((a[13] * x + a[12]) * x + a[11]) * x + a[10]) * x + a[9]) * x + a[8]) * x + a[7]) * x + a[6]) * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691550"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_16.hpp, строка 105 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,15> *)
```

Границы Ctags · строки 105–108

```
107 Возвращает static_cast<V>((((((((((((((a[14] * x + a[13]) * x + a[12]) * x + a[11]) * x + a[10]) * x + a[9]) * x + a[8]) * x + a[7]) * x + a[6]) * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691551"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_16.hpp, строка 111 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,16> *)
```

Границы Ctags · строки 111–114

```
113 Возвращает static_cast<V>(((((((((((((((a[15] * x + a[14]) * x + a[13]) * x + a[12]) * x + a[11]) * x + a[10]) * x + a[9]) * x + a[8]) * x + a[7]) * x + a[6]) * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691552"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_17.hpp, строка 15 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T *,const V &,const boost::math::integral_constant<int,0> *)
```

Границы Ctags · строки 15–18

```
17 Возвращает static_cast<V>(0)
```

<a id="sym-1691553"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_17.hpp, строка 21 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V &,const boost::math::integral_constant<int,1> *)
```

Границы Ctags · строки 21–24

```
23 Возвращает static_cast<V>(a[0])
```

<a id="sym-1691554"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_17.hpp, строка 27 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,2> *)
```

Границы Ctags · строки 27–30

```
29 Возвращает static_cast<V>(a[1] * x + a[0])
```

<a id="sym-1691555"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_17.hpp, строка 33 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,3> *)
```

Границы Ctags · строки 33–36

```
35 Возвращает static_cast<V>((a[2] * x + a[1]) * x + a[0])
```

<a id="sym-1691556"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_17.hpp, строка 39 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,4> *)
```

Границы Ctags · строки 39–42

```
41 Возвращает static_cast<V>(((a[3] * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691557"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_17.hpp, строка 45 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,5> *)
```

Границы Ctags · строки 45–48

```
47 Возвращает static_cast<V>((((a[4] * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691558"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_17.hpp, строка 51 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,6> *)
```

Границы Ctags · строки 51–54

```
53 Возвращает static_cast<V>(((((a[5] * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691559"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_17.hpp, строка 57 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,7> *)
```

Границы Ctags · строки 57–60

```
59 Возвращает static_cast<V>((((((a[6] * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691560"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_17.hpp, строка 63 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,8> *)
```

Границы Ctags · строки 63–66

```
65 Возвращает static_cast<V>(((((((a[7] * x + a[6]) * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691561"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_17.hpp, строка 69 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,9> *)
```

Границы Ctags · строки 69–72

```
71 Возвращает static_cast<V>((((((((a[8] * x + a[7]) * x + a[6]) * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691562"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_17.hpp, строка 75 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,10> *)
```

Границы Ctags · строки 75–78

```
77 Возвращает static_cast<V>(((((((((a[9] * x + a[8]) * x + a[7]) * x + a[6]) * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691563"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_17.hpp, строка 81 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,11> *)
```

Границы Ctags · строки 81–84

```
83 Возвращает static_cast<V>((((((((((a[10] * x + a[9]) * x + a[8]) * x + a[7]) * x + a[6]) * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691564"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_17.hpp, строка 87 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,12> *)
```

Границы Ctags · строки 87–90

```
89 Возвращает static_cast<V>(((((((((((a[11] * x + a[10]) * x + a[9]) * x + a[8]) * x + a[7]) * x + a[6]) * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691565"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_17.hpp, строка 93 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,13> *)
```

Границы Ctags · строки 93–96

```
95 Возвращает static_cast<V>((((((((((((a[12] * x + a[11]) * x + a[10]) * x + a[9]) * x + a[8]) * x + a[7]) * x + a[6]) * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691566"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_17.hpp, строка 99 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,14> *)
```

Границы Ctags · строки 99–102

```
101 Возвращает static_cast<V>(((((((((((((a[13] * x + a[12]) * x + a[11]) * x + a[10]) * x + a[9]) * x + a[8]) * x + a[7]) * x + a[6]) * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691567"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_17.hpp, строка 105 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,15> *)
```

Границы Ctags · строки 105–108

```
107 Возвращает static_cast<V>((((((((((((((a[14] * x + a[13]) * x + a[12]) * x + a[11]) * x + a[10]) * x + a[9]) * x + a[8]) * x + a[7]) * x + a[6]) * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691568"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_17.hpp, строка 111 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,16> *)
```

Границы Ctags · строки 111–114

```
113 Возвращает static_cast<V>(((((((((((((((a[15] * x + a[14]) * x + a[13]) * x + a[12]) * x + a[11]) * x + a[10]) * x + a[9]) * x + a[8]) * x + a[7]) * x + a[6]) * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691569"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_17.hpp, строка 117 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,17> *)
```

Границы Ctags · строки 117–120

```
119 Возвращает static_cast<V>((((((((((((((((a[16] * x + a[15]) * x + a[14]) * x + a[13]) * x + a[12]) * x + a[11]) * x + a[10]) * x + a[9]) * x + a[8]) * x + a[7]) * x + a[6]) * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691570"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_18.hpp, строка 15 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T *,const V &,const boost::math::integral_constant<int,0> *)
```

Границы Ctags · строки 15–18

```
17 Возвращает static_cast<V>(0)
```

<a id="sym-1691571"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_18.hpp, строка 21 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V &,const boost::math::integral_constant<int,1> *)
```

Границы Ctags · строки 21–24

```
23 Возвращает static_cast<V>(a[0])
```

<a id="sym-1691572"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_18.hpp, строка 27 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,2> *)
```

Границы Ctags · строки 27–30

```
29 Возвращает static_cast<V>(a[1] * x + a[0])
```

<a id="sym-1691573"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_18.hpp, строка 33 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,3> *)
```

Границы Ctags · строки 33–36

```
35 Возвращает static_cast<V>((a[2] * x + a[1]) * x + a[0])
```

<a id="sym-1691574"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_18.hpp, строка 39 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,4> *)
```

Границы Ctags · строки 39–42

```
41 Возвращает static_cast<V>(((a[3] * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691575"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_18.hpp, строка 45 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,5> *)
```

Границы Ctags · строки 45–48

```
47 Возвращает static_cast<V>((((a[4] * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691576"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_18.hpp, строка 51 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,6> *)
```

Границы Ctags · строки 51–54

```
53 Возвращает static_cast<V>(((((a[5] * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691577"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_18.hpp, строка 57 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,7> *)
```

Границы Ctags · строки 57–60

```
59 Возвращает static_cast<V>((((((a[6] * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691578"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_18.hpp, строка 63 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,8> *)
```

Границы Ctags · строки 63–66

```
65 Возвращает static_cast<V>(((((((a[7] * x + a[6]) * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691579"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_18.hpp, строка 69 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,9> *)
```

Границы Ctags · строки 69–72

```
71 Возвращает static_cast<V>((((((((a[8] * x + a[7]) * x + a[6]) * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691580"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_18.hpp, строка 75 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,10> *)
```

Границы Ctags · строки 75–78

```
77 Возвращает static_cast<V>(((((((((a[9] * x + a[8]) * x + a[7]) * x + a[6]) * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691581"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_18.hpp, строка 81 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,11> *)
```

Границы Ctags · строки 81–84

```
83 Возвращает static_cast<V>((((((((((a[10] * x + a[9]) * x + a[8]) * x + a[7]) * x + a[6]) * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691582"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_18.hpp, строка 87 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,12> *)
```

Границы Ctags · строки 87–90

```
89 Возвращает static_cast<V>(((((((((((a[11] * x + a[10]) * x + a[9]) * x + a[8]) * x + a[7]) * x + a[6]) * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691583"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_18.hpp, строка 93 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,13> *)
```

Границы Ctags · строки 93–96

```
95 Возвращает static_cast<V>((((((((((((a[12] * x + a[11]) * x + a[10]) * x + a[9]) * x + a[8]) * x + a[7]) * x + a[6]) * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691584"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_18.hpp, строка 99 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,14> *)
```

Границы Ctags · строки 99–102

```
101 Возвращает static_cast<V>(((((((((((((a[13] * x + a[12]) * x + a[11]) * x + a[10]) * x + a[9]) * x + a[8]) * x + a[7]) * x + a[6]) * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691585"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_18.hpp, строка 105 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,15> *)
```

Границы Ctags · строки 105–108

```
107 Возвращает static_cast<V>((((((((((((((a[14] * x + a[13]) * x + a[12]) * x + a[11]) * x + a[10]) * x + a[9]) * x + a[8]) * x + a[7]) * x + a[6]) * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691586"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_18.hpp, строка 111 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,16> *)
```

Границы Ctags · строки 111–114

```
113 Возвращает static_cast<V>(((((((((((((((a[15] * x + a[14]) * x + a[13]) * x + a[12]) * x + a[11]) * x + a[10]) * x + a[9]) * x + a[8]) * x + a[7]) * x + a[6]) * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691587"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_18.hpp, строка 117 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,17> *)
```

Границы Ctags · строки 117–120

```
119 Возвращает static_cast<V>((((((((((((((((a[16] * x + a[15]) * x + a[14]) * x + a[13]) * x + a[12]) * x + a[11]) * x + a[10]) * x + a[9]) * x + a[8]) * x + a[7]) * x + a[6]) * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691588"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_18.hpp, строка 123 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,18> *)
```

Границы Ctags · строки 123–126

```
125 Возвращает static_cast<V>(((((((((((((((((a[17] * x + a[16]) * x + a[15]) * x + a[14]) * x + a[13]) * x + a[12]) * x + a[11]) * x + a[10]) * x + a[9]) * x + a[8]) * x + a[7]) * x + a[6]) * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691589"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_19.hpp, строка 15 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T *,const V &,const boost::math::integral_constant<int,0> *)
```

Границы Ctags · строки 15–18

```
17 Возвращает static_cast<V>(0)
```

<a id="sym-1691590"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_19.hpp, строка 21 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V &,const boost::math::integral_constant<int,1> *)
```

Границы Ctags · строки 21–24

```
23 Возвращает static_cast<V>(a[0])
```

<a id="sym-1691591"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_19.hpp, строка 27 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,2> *)
```

Границы Ctags · строки 27–30

```
29 Возвращает static_cast<V>(a[1] * x + a[0])
```

<a id="sym-1691592"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_19.hpp, строка 33 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,3> *)
```

Границы Ctags · строки 33–36

```
35 Возвращает static_cast<V>((a[2] * x + a[1]) * x + a[0])
```

<a id="sym-1691593"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_19.hpp, строка 39 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,4> *)
```

Границы Ctags · строки 39–42

```
41 Возвращает static_cast<V>(((a[3] * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691594"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_19.hpp, строка 45 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,5> *)
```

Границы Ctags · строки 45–48

```
47 Возвращает static_cast<V>((((a[4] * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691595"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_19.hpp, строка 51 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,6> *)
```

Границы Ctags · строки 51–54

```
53 Возвращает static_cast<V>(((((a[5] * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691596"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_19.hpp, строка 57 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,7> *)
```

Границы Ctags · строки 57–60

```
59 Возвращает static_cast<V>((((((a[6] * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691597"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_19.hpp, строка 63 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,8> *)
```

Границы Ctags · строки 63–66

```
65 Возвращает static_cast<V>(((((((a[7] * x + a[6]) * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691598"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_19.hpp, строка 69 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,9> *)
```

Границы Ctags · строки 69–72

```
71 Возвращает static_cast<V>((((((((a[8] * x + a[7]) * x + a[6]) * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691599"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_19.hpp, строка 75 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,10> *)
```

Границы Ctags · строки 75–78

```
77 Возвращает static_cast<V>(((((((((a[9] * x + a[8]) * x + a[7]) * x + a[6]) * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691600"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_19.hpp, строка 81 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,11> *)
```

Границы Ctags · строки 81–84

```
83 Возвращает static_cast<V>((((((((((a[10] * x + a[9]) * x + a[8]) * x + a[7]) * x + a[6]) * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691601"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_19.hpp, строка 87 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,12> *)
```

Границы Ctags · строки 87–90

```
89 Возвращает static_cast<V>(((((((((((a[11] * x + a[10]) * x + a[9]) * x + a[8]) * x + a[7]) * x + a[6]) * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691602"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_19.hpp, строка 93 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,13> *)
```

Границы Ctags · строки 93–96

```
95 Возвращает static_cast<V>((((((((((((a[12] * x + a[11]) * x + a[10]) * x + a[9]) * x + a[8]) * x + a[7]) * x + a[6]) * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691603"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_19.hpp, строка 99 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,14> *)
```

Границы Ctags · строки 99–102

```
101 Возвращает static_cast<V>(((((((((((((a[13] * x + a[12]) * x + a[11]) * x + a[10]) * x + a[9]) * x + a[8]) * x + a[7]) * x + a[6]) * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691604"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_19.hpp, строка 105 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,15> *)
```

Границы Ctags · строки 105–108

```
107 Возвращает static_cast<V>((((((((((((((a[14] * x + a[13]) * x + a[12]) * x + a[11]) * x + a[10]) * x + a[9]) * x + a[8]) * x + a[7]) * x + a[6]) * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691605"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_19.hpp, строка 111 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,16> *)
```

Границы Ctags · строки 111–114

```
113 Возвращает static_cast<V>(((((((((((((((a[15] * x + a[14]) * x + a[13]) * x + a[12]) * x + a[11]) * x + a[10]) * x + a[9]) * x + a[8]) * x + a[7]) * x + a[6]) * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691606"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_19.hpp, строка 117 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,17> *)
```

Границы Ctags · строки 117–120

```
119 Возвращает static_cast<V>((((((((((((((((a[16] * x + a[15]) * x + a[14]) * x + a[13]) * x + a[12]) * x + a[11]) * x + a[10]) * x + a[9]) * x + a[8]) * x + a[7]) * x + a[6]) * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691607"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_19.hpp, строка 123 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,18> *)
```

Границы Ctags · строки 123–126

```
125 Возвращает static_cast<V>(((((((((((((((((a[17] * x + a[16]) * x + a[15]) * x + a[14]) * x + a[13]) * x + a[12]) * x + a[11]) * x + a[10]) * x + a[9]) * x + a[8]) * x + a[7]) * x + a[6]) * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691608"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_19.hpp, строка 129 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,19> *)
```

Границы Ctags · строки 129–132

```
131 Возвращает static_cast<V>((((((((((((((((((a[18] * x + a[17]) * x + a[16]) * x + a[15]) * x + a[14]) * x + a[13]) * x + a[12]) * x + a[11]) * x + a[10]) * x + a[9]) * x + a[8]) * x + a[7]) * x + a[6]) * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691609"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_2.hpp, строка 15 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T *,const V &,const boost::math::integral_constant<int,0> *)
```

Границы Ctags · строки 15–18

```
17 Возвращает static_cast<V>(0)
```

<a id="sym-1691610"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_2.hpp, строка 21 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V &,const boost::math::integral_constant<int,1> *)
```

Границы Ctags · строки 21–24

```
23 Возвращает static_cast<V>(a[0])
```

<a id="sym-1691611"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_2.hpp, строка 27 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,2> *)
```

Границы Ctags · строки 27–30

```
29 Возвращает static_cast<V>(a[1] * x + a[0])
```

<a id="sym-1691612"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_20.hpp, строка 15 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T *,const V &,const boost::math::integral_constant<int,0> *)
```

Границы Ctags · строки 15–18

```
17 Возвращает static_cast<V>(0)
```

<a id="sym-1691613"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_20.hpp, строка 21 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V &,const boost::math::integral_constant<int,1> *)
```

Границы Ctags · строки 21–24

```
23 Возвращает static_cast<V>(a[0])
```

<a id="sym-1691614"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_20.hpp, строка 27 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,2> *)
```

Границы Ctags · строки 27–30

```
29 Возвращает static_cast<V>(a[1] * x + a[0])
```

<a id="sym-1691615"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_20.hpp, строка 33 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,3> *)
```

Границы Ctags · строки 33–36

```
35 Возвращает static_cast<V>((a[2] * x + a[1]) * x + a[0])
```

<a id="sym-1691616"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_20.hpp, строка 39 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,4> *)
```

Границы Ctags · строки 39–42

```
41 Возвращает static_cast<V>(((a[3] * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691617"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_20.hpp, строка 45 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,5> *)
```

Границы Ctags · строки 45–48

```
47 Возвращает static_cast<V>((((a[4] * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691618"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_20.hpp, строка 51 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,6> *)
```

Границы Ctags · строки 51–54

```
53 Возвращает static_cast<V>(((((a[5] * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691619"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_20.hpp, строка 57 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,7> *)
```

Границы Ctags · строки 57–60

```
59 Возвращает static_cast<V>((((((a[6] * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691620"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_20.hpp, строка 63 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,8> *)
```

Границы Ctags · строки 63–66

```
65 Возвращает static_cast<V>(((((((a[7] * x + a[6]) * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691621"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_20.hpp, строка 69 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,9> *)
```

Границы Ctags · строки 69–72

```
71 Возвращает static_cast<V>((((((((a[8] * x + a[7]) * x + a[6]) * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691622"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_20.hpp, строка 75 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,10> *)
```

Границы Ctags · строки 75–78

```
77 Возвращает static_cast<V>(((((((((a[9] * x + a[8]) * x + a[7]) * x + a[6]) * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691623"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_20.hpp, строка 81 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,11> *)
```

Границы Ctags · строки 81–84

```
83 Возвращает static_cast<V>((((((((((a[10] * x + a[9]) * x + a[8]) * x + a[7]) * x + a[6]) * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691624"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_20.hpp, строка 87 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,12> *)
```

Границы Ctags · строки 87–90

```
89 Возвращает static_cast<V>(((((((((((a[11] * x + a[10]) * x + a[9]) * x + a[8]) * x + a[7]) * x + a[6]) * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691625"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_20.hpp, строка 93 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,13> *)
```

Границы Ctags · строки 93–96

```
95 Возвращает static_cast<V>((((((((((((a[12] * x + a[11]) * x + a[10]) * x + a[9]) * x + a[8]) * x + a[7]) * x + a[6]) * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691626"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_20.hpp, строка 99 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,14> *)
```

Границы Ctags · строки 99–102

```
101 Возвращает static_cast<V>(((((((((((((a[13] * x + a[12]) * x + a[11]) * x + a[10]) * x + a[9]) * x + a[8]) * x + a[7]) * x + a[6]) * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691627"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_20.hpp, строка 105 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,15> *)
```

Границы Ctags · строки 105–108

```
107 Возвращает static_cast<V>((((((((((((((a[14] * x + a[13]) * x + a[12]) * x + a[11]) * x + a[10]) * x + a[9]) * x + a[8]) * x + a[7]) * x + a[6]) * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691628"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_20.hpp, строка 111 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,16> *)
```

Границы Ctags · строки 111–114

```
113 Возвращает static_cast<V>(((((((((((((((a[15] * x + a[14]) * x + a[13]) * x + a[12]) * x + a[11]) * x + a[10]) * x + a[9]) * x + a[8]) * x + a[7]) * x + a[6]) * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691629"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_20.hpp, строка 117 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,17> *)
```

Границы Ctags · строки 117–120

```
119 Возвращает static_cast<V>((((((((((((((((a[16] * x + a[15]) * x + a[14]) * x + a[13]) * x + a[12]) * x + a[11]) * x + a[10]) * x + a[9]) * x + a[8]) * x + a[7]) * x + a[6]) * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691630"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_20.hpp, строка 123 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,18> *)
```

Границы Ctags · строки 123–126

```
125 Возвращает static_cast<V>(((((((((((((((((a[17] * x + a[16]) * x + a[15]) * x + a[14]) * x + a[13]) * x + a[12]) * x + a[11]) * x + a[10]) * x + a[9]) * x + a[8]) * x + a[7]) * x + a[6]) * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691631"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_20.hpp, строка 129 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,19> *)
```

Границы Ctags · строки 129–132

```
131 Возвращает static_cast<V>((((((((((((((((((a[18] * x + a[17]) * x + a[16]) * x + a[15]) * x + a[14]) * x + a[13]) * x + a[12]) * x + a[11]) * x + a[10]) * x + a[9]) * x + a[8]) * x + a[7]) * x + a[6]) * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691632"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_20.hpp, строка 135 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,20> *)
```

Границы Ctags · строки 135–138

```
137 Возвращает static_cast<V>(((((((((((((((((((a[19] * x + a[18]) * x + a[17]) * x + a[16]) * x + a[15]) * x + a[14]) * x + a[13]) * x + a[12]) * x + a[11]) * x + a[10]) * x + a[9]) * x + a[8]) * x + a[7]) * x + a[6]) * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691633"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_3.hpp, строка 15 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T *,const V &,const boost::math::integral_constant<int,0> *)
```

Границы Ctags · строки 15–18

```
17 Возвращает static_cast<V>(0)
```

<a id="sym-1691634"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_3.hpp, строка 21 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V &,const boost::math::integral_constant<int,1> *)
```

Границы Ctags · строки 21–24

```
23 Возвращает static_cast<V>(a[0])
```

<a id="sym-1691635"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_3.hpp, строка 27 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,2> *)
```

Границы Ctags · строки 27–30

```
29 Возвращает static_cast<V>(a[1] * x + a[0])
```

<a id="sym-1691636"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_3.hpp, строка 33 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,3> *)
```

Границы Ctags · строки 33–36

```
35 Возвращает static_cast<V>((a[2] * x + a[1]) * x + a[0])
```

<a id="sym-1691637"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_4.hpp, строка 15 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T *,const V &,const boost::math::integral_constant<int,0> *)
```

Границы Ctags · строки 15–18

```
17 Возвращает static_cast<V>(0)
```

<a id="sym-1691638"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_4.hpp, строка 21 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V &,const boost::math::integral_constant<int,1> *)
```

Границы Ctags · строки 21–24

```
23 Возвращает static_cast<V>(a[0])
```

<a id="sym-1691639"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_4.hpp, строка 27 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,2> *)
```

Границы Ctags · строки 27–30

```
29 Возвращает static_cast<V>(a[1] * x + a[0])
```

<a id="sym-1691640"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_4.hpp, строка 33 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,3> *)
```

Границы Ctags · строки 33–36

```
35 Возвращает static_cast<V>((a[2] * x + a[1]) * x + a[0])
```

<a id="sym-1691641"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_4.hpp, строка 39 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,4> *)
```

Границы Ctags · строки 39–42

```
41 Возвращает static_cast<V>(((a[3] * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691642"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_5.hpp, строка 15 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T *,const V &,const boost::math::integral_constant<int,0> *)
```

Границы Ctags · строки 15–18

```
17 Возвращает static_cast<V>(0)
```

<a id="sym-1691643"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_5.hpp, строка 21 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V &,const boost::math::integral_constant<int,1> *)
```

Границы Ctags · строки 21–24

```
23 Возвращает static_cast<V>(a[0])
```

<a id="sym-1691644"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_5.hpp, строка 27 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,2> *)
```

Границы Ctags · строки 27–30

```
29 Возвращает static_cast<V>(a[1] * x + a[0])
```

<a id="sym-1691645"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_5.hpp, строка 33 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,3> *)
```

Границы Ctags · строки 33–36

```
35 Возвращает static_cast<V>((a[2] * x + a[1]) * x + a[0])
```

<a id="sym-1691646"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_5.hpp, строка 39 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,4> *)
```

Границы Ctags · строки 39–42

```
41 Возвращает static_cast<V>(((a[3] * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691647"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_5.hpp, строка 45 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,5> *)
```

Границы Ctags · строки 45–48

```
47 Возвращает static_cast<V>((((a[4] * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691648"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_6.hpp, строка 15 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T *,const V &,const boost::math::integral_constant<int,0> *)
```

Границы Ctags · строки 15–18

```
17 Возвращает static_cast<V>(0)
```

<a id="sym-1691649"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_6.hpp, строка 21 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V &,const boost::math::integral_constant<int,1> *)
```

Границы Ctags · строки 21–24

```
23 Возвращает static_cast<V>(a[0])
```

<a id="sym-1691650"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_6.hpp, строка 27 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,2> *)
```

Границы Ctags · строки 27–30

```
29 Возвращает static_cast<V>(a[1] * x + a[0])
```

<a id="sym-1691651"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_6.hpp, строка 33 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,3> *)
```

Границы Ctags · строки 33–36

```
35 Возвращает static_cast<V>((a[2] * x + a[1]) * x + a[0])
```

<a id="sym-1691652"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_6.hpp, строка 39 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,4> *)
```

Границы Ctags · строки 39–42

```
41 Возвращает static_cast<V>(((a[3] * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691653"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_6.hpp, строка 45 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,5> *)
```

Границы Ctags · строки 45–48

```
47 Возвращает static_cast<V>((((a[4] * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691654"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_6.hpp, строка 51 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,6> *)
```

Границы Ctags · строки 51–54

```
53 Возвращает static_cast<V>(((((a[5] * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691655"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_7.hpp, строка 15 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T *,const V &,const boost::math::integral_constant<int,0> *)
```

Границы Ctags · строки 15–18

```
17 Возвращает static_cast<V>(0)
```

<a id="sym-1691656"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_7.hpp, строка 21 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V &,const boost::math::integral_constant<int,1> *)
```

Границы Ctags · строки 21–24

```
23 Возвращает static_cast<V>(a[0])
```

<a id="sym-1691657"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_7.hpp, строка 27 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,2> *)
```

Границы Ctags · строки 27–30

```
29 Возвращает static_cast<V>(a[1] * x + a[0])
```

<a id="sym-1691658"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_7.hpp, строка 33 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,3> *)
```

Границы Ctags · строки 33–36

```
35 Возвращает static_cast<V>((a[2] * x + a[1]) * x + a[0])
```

<a id="sym-1691659"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_7.hpp, строка 39 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,4> *)
```

Границы Ctags · строки 39–42

```
41 Возвращает static_cast<V>(((a[3] * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691660"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_7.hpp, строка 45 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,5> *)
```

Границы Ctags · строки 45–48

```
47 Возвращает static_cast<V>((((a[4] * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691661"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_7.hpp, строка 51 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,6> *)
```

Границы Ctags · строки 51–54

```
53 Возвращает static_cast<V>(((((a[5] * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691662"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_7.hpp, строка 57 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,7> *)
```

Границы Ctags · строки 57–60

```
59 Возвращает static_cast<V>((((((a[6] * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691663"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_8.hpp, строка 15 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T *,const V &,const boost::math::integral_constant<int,0> *)
```

Границы Ctags · строки 15–18

```
17 Возвращает static_cast<V>(0)
```

<a id="sym-1691664"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_8.hpp, строка 21 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V &,const boost::math::integral_constant<int,1> *)
```

Границы Ctags · строки 21–24

```
23 Возвращает static_cast<V>(a[0])
```

<a id="sym-1691665"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_8.hpp, строка 27 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,2> *)
```

Границы Ctags · строки 27–30

```
29 Возвращает static_cast<V>(a[1] * x + a[0])
```

<a id="sym-1691666"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_8.hpp, строка 33 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,3> *)
```

Границы Ctags · строки 33–36

```
35 Возвращает static_cast<V>((a[2] * x + a[1]) * x + a[0])
```

<a id="sym-1691667"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_8.hpp, строка 39 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,4> *)
```

Границы Ctags · строки 39–42

```
41 Возвращает static_cast<V>(((a[3] * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691668"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_8.hpp, строка 45 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,5> *)
```

Границы Ctags · строки 45–48

```
47 Возвращает static_cast<V>((((a[4] * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691669"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_8.hpp, строка 51 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,6> *)
```

Границы Ctags · строки 51–54

```
53 Возвращает static_cast<V>(((((a[5] * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691670"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_8.hpp, строка 57 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,7> *)
```

Границы Ctags · строки 57–60

```
59 Возвращает static_cast<V>((((((a[6] * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691671"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_8.hpp, строка 63 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,8> *)
```

Границы Ctags · строки 63–66

```
65 Возвращает static_cast<V>(((((((a[7] * x + a[6]) * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691672"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_9.hpp, строка 15 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T *,const V &,const boost::math::integral_constant<int,0> *)
```

Границы Ctags · строки 15–18

```
17 Возвращает static_cast<V>(0)
```

<a id="sym-1691673"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_9.hpp, строка 21 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V &,const boost::math::integral_constant<int,1> *)
```

Границы Ctags · строки 21–24

```
23 Возвращает static_cast<V>(a[0])
```

<a id="sym-1691674"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_9.hpp, строка 27 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,2> *)
```

Границы Ctags · строки 27–30

```
29 Возвращает static_cast<V>(a[1] * x + a[0])
```

<a id="sym-1691675"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_9.hpp, строка 33 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,3> *)
```

Границы Ctags · строки 33–36

```
35 Возвращает static_cast<V>((a[2] * x + a[1]) * x + a[0])
```

<a id="sym-1691676"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_9.hpp, строка 39 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,4> *)
```

Границы Ctags · строки 39–42

```
41 Возвращает static_cast<V>(((a[3] * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691677"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_9.hpp, строка 45 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,5> *)
```

Границы Ctags · строки 45–48

```
47 Возвращает static_cast<V>((((a[4] * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691678"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_9.hpp, строка 51 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,6> *)
```

Границы Ctags · строки 51–54

```
53 Возвращает static_cast<V>(((((a[5] * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691679"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_9.hpp, строка 57 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,7> *)
```

Границы Ctags · строки 57–60

```
59 Возвращает static_cast<V>((((((a[6] * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691680"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_9.hpp, строка 63 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,8> *)
```

Границы Ctags · строки 63–66

```
65 Возвращает static_cast<V>(((((((a[7] * x + a[6]) * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691681"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner1_9.hpp, строка 69 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,9> *)
```

Границы Ctags · строки 69–72

```
71 Возвращает static_cast<V>((((((((a[8] * x + a[7]) * x + a[6]) * x + a[5]) * x + a[4]) * x + a[3]) * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691682"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_10.hpp, строка 15 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T *,const V &,const boost::math::integral_constant<int,0> *)
```

Границы Ctags · строки 15–18

```
17 Возвращает static_cast<V>(0)
```

<a id="sym-1691683"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_10.hpp, строка 21 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V &,const boost::math::integral_constant<int,1> *)
```

Границы Ctags · строки 21–24

```
23 Возвращает static_cast<V>(a[0])
```

<a id="sym-1691684"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_10.hpp, строка 27 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,2> *)
```

Границы Ctags · строки 27–30

```
29 Возвращает static_cast<V>(a[1] * x + a[0])
```

<a id="sym-1691685"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_10.hpp, строка 33 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,3> *)
```

Границы Ctags · строки 33–36

```
35 Возвращает static_cast<V>((a[2] * x + a[1]) * x + a[0])
```

<a id="sym-1691686"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_10.hpp, строка 39 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,4> *)
```

Границы Ctags · строки 39–42

```
41 Возвращает static_cast<V>(((a[3] * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691687"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_10.hpp, строка 45 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,5> *)
```

Границы Ctags · строки 45–49

```
47 Объявляет — V x2 = x * x;
48 Возвращает static_cast<V>((a[4] * x2 + a[2]) * x2 + a[0] + (a[3] * x2 + a[1]) * x)
```

<a id="sym-1691688"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_10.hpp, строка 52 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,6> *)
```

Границы Ctags · строки 52–56

```
54 Объявляет — V x2 = x * x;
55 Возвращает static_cast<V>(((a[5] * x2 + a[3]) * x2 + a[1]) * x + (a[4] * x2 + a[2]) * x2 + a[0])
```

<a id="sym-1691689"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_10.hpp, строка 59 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,7> *)
```

Границы Ctags · строки 59–63

```
61 Объявляет — V x2 = x * x;
62 Возвращает static_cast<V>(((a[6] * x2 + a[4]) * x2 + a[2]) * x2 + a[0] + ((a[5] * x2 + a[3]) * x2 + a[1]) * x)
```

<a id="sym-1691690"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_10.hpp, строка 66 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,8> *)
```

Границы Ctags · строки 66–70

```
68 Объявляет — V x2 = x * x;
69 Возвращает static_cast<V>((((a[7] * x2 + a[5]) * x2 + a[3]) * x2 + a[1]) * x + ((a[6] * x2 + a[4]) * x2 + a[2]) * x2 + a[0])
```

<a id="sym-1691691"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_10.hpp, строка 73 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,9> *)
```

Границы Ctags · строки 73–77

```
75 Объявляет — V x2 = x * x;
76 Возвращает static_cast<V>((((a[8] * x2 + a[6]) * x2 + a[4]) * x2 + a[2]) * x2 + a[0] + (((a[7] * x2 + a[5]) * x2 + a[3]) * x2 + a[1]) * x)
```

<a id="sym-1691692"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_10.hpp, строка 80 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,10> *)
```

Границы Ctags · строки 80–84

```
82 Объявляет — V x2 = x * x;
83 Возвращает static_cast<V>(((((a[9] * x2 + a[7]) * x2 + a[5]) * x2 + a[3]) * x2 + a[1]) * x + (((a[8] * x2 + a[6]) * x2 + a[4]) * x2 + a[2]) * x2 + a[0])
```

<a id="sym-1691693"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_11.hpp, строка 15 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T *,const V &,const boost::math::integral_constant<int,0> *)
```

Границы Ctags · строки 15–18

```
17 Возвращает static_cast<V>(0)
```

<a id="sym-1691694"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_11.hpp, строка 21 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V &,const boost::math::integral_constant<int,1> *)
```

Границы Ctags · строки 21–24

```
23 Возвращает static_cast<V>(a[0])
```

<a id="sym-1691695"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_11.hpp, строка 27 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,2> *)
```

Границы Ctags · строки 27–30

```
29 Возвращает static_cast<V>(a[1] * x + a[0])
```

<a id="sym-1691696"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_11.hpp, строка 33 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,3> *)
```

Границы Ctags · строки 33–36

```
35 Возвращает static_cast<V>((a[2] * x + a[1]) * x + a[0])
```

<a id="sym-1691697"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_11.hpp, строка 39 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,4> *)
```

Границы Ctags · строки 39–42

```
41 Возвращает static_cast<V>(((a[3] * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691698"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_11.hpp, строка 45 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,5> *)
```

Границы Ctags · строки 45–49

```
47 Объявляет — V x2 = x * x;
48 Возвращает static_cast<V>((a[4] * x2 + a[2]) * x2 + a[0] + (a[3] * x2 + a[1]) * x)
```

<a id="sym-1691699"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_11.hpp, строка 52 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,6> *)
```

Границы Ctags · строки 52–56

```
54 Объявляет — V x2 = x * x;
55 Возвращает static_cast<V>(((a[5] * x2 + a[3]) * x2 + a[1]) * x + (a[4] * x2 + a[2]) * x2 + a[0])
```

<a id="sym-1691700"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_11.hpp, строка 59 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,7> *)
```

Границы Ctags · строки 59–63

```
61 Объявляет — V x2 = x * x;
62 Возвращает static_cast<V>(((a[6] * x2 + a[4]) * x2 + a[2]) * x2 + a[0] + ((a[5] * x2 + a[3]) * x2 + a[1]) * x)
```

<a id="sym-1691701"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_11.hpp, строка 66 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,8> *)
```

Границы Ctags · строки 66–70

```
68 Объявляет — V x2 = x * x;
69 Возвращает static_cast<V>((((a[7] * x2 + a[5]) * x2 + a[3]) * x2 + a[1]) * x + ((a[6] * x2 + a[4]) * x2 + a[2]) * x2 + a[0])
```

<a id="sym-1691702"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_11.hpp, строка 73 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,9> *)
```

Границы Ctags · строки 73–77

```
75 Объявляет — V x2 = x * x;
76 Возвращает static_cast<V>((((a[8] * x2 + a[6]) * x2 + a[4]) * x2 + a[2]) * x2 + a[0] + (((a[7] * x2 + a[5]) * x2 + a[3]) * x2 + a[1]) * x)
```

<a id="sym-1691703"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_11.hpp, строка 80 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,10> *)
```

Границы Ctags · строки 80–84

```
82 Объявляет — V x2 = x * x;
83 Возвращает static_cast<V>(((((a[9] * x2 + a[7]) * x2 + a[5]) * x2 + a[3]) * x2 + a[1]) * x + (((a[8] * x2 + a[6]) * x2 + a[4]) * x2 + a[2]) * x2 + a[0])
```

<a id="sym-1691704"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_11.hpp, строка 87 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,11> *)
```

Границы Ctags · строки 87–91

```
89 Объявляет — V x2 = x * x;
90 Возвращает static_cast<V>(((((a[10] * x2 + a[8]) * x2 + a[6]) * x2 + a[4]) * x2 + a[2]) * x2 + a[0] + ((((a[9] * x2 + a[7]) * x2 + a[5]) * x2 + a[3]) * x2 + a[1]) * x)
```

<a id="sym-1691705"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_12.hpp, строка 15 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T *,const V &,const boost::math::integral_constant<int,0> *)
```

Границы Ctags · строки 15–18

```
17 Возвращает static_cast<V>(0)
```

<a id="sym-1691706"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_12.hpp, строка 21 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V &,const boost::math::integral_constant<int,1> *)
```

Границы Ctags · строки 21–24

```
23 Возвращает static_cast<V>(a[0])
```

<a id="sym-1691707"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_12.hpp, строка 27 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,2> *)
```

Границы Ctags · строки 27–30

```
29 Возвращает static_cast<V>(a[1] * x + a[0])
```

<a id="sym-1691708"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_12.hpp, строка 33 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,3> *)
```

Границы Ctags · строки 33–36

```
35 Возвращает static_cast<V>((a[2] * x + a[1]) * x + a[0])
```

<a id="sym-1691709"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_12.hpp, строка 39 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,4> *)
```

Границы Ctags · строки 39–42

```
41 Возвращает static_cast<V>(((a[3] * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691710"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_12.hpp, строка 45 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,5> *)
```

Границы Ctags · строки 45–49

```
47 Объявляет — V x2 = x * x;
48 Возвращает static_cast<V>((a[4] * x2 + a[2]) * x2 + a[0] + (a[3] * x2 + a[1]) * x)
```

<a id="sym-1691711"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_12.hpp, строка 52 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,6> *)
```

Границы Ctags · строки 52–56

```
54 Объявляет — V x2 = x * x;
55 Возвращает static_cast<V>(((a[5] * x2 + a[3]) * x2 + a[1]) * x + (a[4] * x2 + a[2]) * x2 + a[0])
```

<a id="sym-1691712"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_12.hpp, строка 59 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,7> *)
```

Границы Ctags · строки 59–63

```
61 Объявляет — V x2 = x * x;
62 Возвращает static_cast<V>(((a[6] * x2 + a[4]) * x2 + a[2]) * x2 + a[0] + ((a[5] * x2 + a[3]) * x2 + a[1]) * x)
```

<a id="sym-1691713"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_12.hpp, строка 66 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,8> *)
```

Границы Ctags · строки 66–70

```
68 Объявляет — V x2 = x * x;
69 Возвращает static_cast<V>((((a[7] * x2 + a[5]) * x2 + a[3]) * x2 + a[1]) * x + ((a[6] * x2 + a[4]) * x2 + a[2]) * x2 + a[0])
```

<a id="sym-1691714"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_12.hpp, строка 73 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,9> *)
```

Границы Ctags · строки 73–77

```
75 Объявляет — V x2 = x * x;
76 Возвращает static_cast<V>((((a[8] * x2 + a[6]) * x2 + a[4]) * x2 + a[2]) * x2 + a[0] + (((a[7] * x2 + a[5]) * x2 + a[3]) * x2 + a[1]) * x)
```

<a id="sym-1691715"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_12.hpp, строка 80 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,10> *)
```

Границы Ctags · строки 80–84

```
82 Объявляет — V x2 = x * x;
83 Возвращает static_cast<V>(((((a[9] * x2 + a[7]) * x2 + a[5]) * x2 + a[3]) * x2 + a[1]) * x + (((a[8] * x2 + a[6]) * x2 + a[4]) * x2 + a[2]) * x2 + a[0])
```

<a id="sym-1691716"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_12.hpp, строка 87 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,11> *)
```

Границы Ctags · строки 87–91

```
89 Объявляет — V x2 = x * x;
90 Возвращает static_cast<V>(((((a[10] * x2 + a[8]) * x2 + a[6]) * x2 + a[4]) * x2 + a[2]) * x2 + a[0] + ((((a[9] * x2 + a[7]) * x2 + a[5]) * x2 + a[3]) * x2 + a[1]) * x)
```

<a id="sym-1691717"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_12.hpp, строка 94 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,12> *)
```

Границы Ctags · строки 94–98

```
96 Объявляет — V x2 = x * x;
97 Возвращает static_cast<V>((((((a[11] * x2 + a[9]) * x2 + a[7]) * x2 + a[5]) * x2 + a[3]) * x2 + a[1]) * x + ((((a[10] * x2 + a[8]) * x2 + a[6]) * x2 + a[4]) * x2 + a[2]) * x2 + a[0])
```

<a id="sym-1691718"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_13.hpp, строка 15 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T *,const V &,const boost::math::integral_constant<int,0> *)
```

Границы Ctags · строки 15–18

```
17 Возвращает static_cast<V>(0)
```

<a id="sym-1691719"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_13.hpp, строка 21 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V &,const boost::math::integral_constant<int,1> *)
```

Границы Ctags · строки 21–24

```
23 Возвращает static_cast<V>(a[0])
```

<a id="sym-1691720"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_13.hpp, строка 27 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,2> *)
```

Границы Ctags · строки 27–30

```
29 Возвращает static_cast<V>(a[1] * x + a[0])
```

<a id="sym-1691721"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_13.hpp, строка 33 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,3> *)
```

Границы Ctags · строки 33–36

```
35 Возвращает static_cast<V>((a[2] * x + a[1]) * x + a[0])
```

<a id="sym-1691722"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_13.hpp, строка 39 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,4> *)
```

Границы Ctags · строки 39–42

```
41 Возвращает static_cast<V>(((a[3] * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691723"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_13.hpp, строка 45 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,5> *)
```

Границы Ctags · строки 45–49

```
47 Объявляет — V x2 = x * x;
48 Возвращает static_cast<V>((a[4] * x2 + a[2]) * x2 + a[0] + (a[3] * x2 + a[1]) * x)
```

<a id="sym-1691724"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_13.hpp, строка 52 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,6> *)
```

Границы Ctags · строки 52–56

```
54 Объявляет — V x2 = x * x;
55 Возвращает static_cast<V>(((a[5] * x2 + a[3]) * x2 + a[1]) * x + (a[4] * x2 + a[2]) * x2 + a[0])
```

<a id="sym-1691725"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_13.hpp, строка 59 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,7> *)
```

Границы Ctags · строки 59–63

```
61 Объявляет — V x2 = x * x;
62 Возвращает static_cast<V>(((a[6] * x2 + a[4]) * x2 + a[2]) * x2 + a[0] + ((a[5] * x2 + a[3]) * x2 + a[1]) * x)
```

<a id="sym-1691726"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_13.hpp, строка 66 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,8> *)
```

Границы Ctags · строки 66–70

```
68 Объявляет — V x2 = x * x;
69 Возвращает static_cast<V>((((a[7] * x2 + a[5]) * x2 + a[3]) * x2 + a[1]) * x + ((a[6] * x2 + a[4]) * x2 + a[2]) * x2 + a[0])
```

<a id="sym-1691727"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_13.hpp, строка 73 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,9> *)
```

Границы Ctags · строки 73–77

```
75 Объявляет — V x2 = x * x;
76 Возвращает static_cast<V>((((a[8] * x2 + a[6]) * x2 + a[4]) * x2 + a[2]) * x2 + a[0] + (((a[7] * x2 + a[5]) * x2 + a[3]) * x2 + a[1]) * x)
```

<a id="sym-1691728"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_13.hpp, строка 80 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,10> *)
```

Границы Ctags · строки 80–84

```
82 Объявляет — V x2 = x * x;
83 Возвращает static_cast<V>(((((a[9] * x2 + a[7]) * x2 + a[5]) * x2 + a[3]) * x2 + a[1]) * x + (((a[8] * x2 + a[6]) * x2 + a[4]) * x2 + a[2]) * x2 + a[0])
```

<a id="sym-1691729"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_13.hpp, строка 87 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,11> *)
```

Границы Ctags · строки 87–91

```
89 Объявляет — V x2 = x * x;
90 Возвращает static_cast<V>(((((a[10] * x2 + a[8]) * x2 + a[6]) * x2 + a[4]) * x2 + a[2]) * x2 + a[0] + ((((a[9] * x2 + a[7]) * x2 + a[5]) * x2 + a[3]) * x2 + a[1]) * x)
```

<a id="sym-1691730"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_13.hpp, строка 94 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,12> *)
```

Границы Ctags · строки 94–98

```
96 Объявляет — V x2 = x * x;
97 Возвращает static_cast<V>((((((a[11] * x2 + a[9]) * x2 + a[7]) * x2 + a[5]) * x2 + a[3]) * x2 + a[1]) * x + ((((a[10] * x2 + a[8]) * x2 + a[6]) * x2 + a[4]) * x2 + a[2]) * x2 + a[0])
```

<a id="sym-1691731"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_13.hpp, строка 101 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,13> *)
```

Границы Ctags · строки 101–105

```
103 Объявляет — V x2 = x * x;
104 Возвращает static_cast<V>((((((a[12] * x2 + a[10]) * x2 + a[8]) * x2 + a[6]) * x2 + a[4]) * x2 + a[2]) * x2 + a[0] + (((((a[11] * x2 + a[9]) * x2 + a[7]) * x2 + a[5]) * x2 + a[3]) * x2 + a[1]) * x)
```

<a id="sym-1691732"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_14.hpp, строка 15 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T *,const V &,const boost::math::integral_constant<int,0> *)
```

Границы Ctags · строки 15–18

```
17 Возвращает static_cast<V>(0)
```

<a id="sym-1691733"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_14.hpp, строка 21 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V &,const boost::math::integral_constant<int,1> *)
```

Границы Ctags · строки 21–24

```
23 Возвращает static_cast<V>(a[0])
```

<a id="sym-1691734"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_14.hpp, строка 27 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,2> *)
```

Границы Ctags · строки 27–30

```
29 Возвращает static_cast<V>(a[1] * x + a[0])
```

<a id="sym-1691735"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_14.hpp, строка 33 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,3> *)
```

Границы Ctags · строки 33–36

```
35 Возвращает static_cast<V>((a[2] * x + a[1]) * x + a[0])
```

<a id="sym-1691736"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_14.hpp, строка 39 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,4> *)
```

Границы Ctags · строки 39–42

```
41 Возвращает static_cast<V>(((a[3] * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691737"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_14.hpp, строка 45 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,5> *)
```

Границы Ctags · строки 45–49

```
47 Объявляет — V x2 = x * x;
48 Возвращает static_cast<V>((a[4] * x2 + a[2]) * x2 + a[0] + (a[3] * x2 + a[1]) * x)
```

<a id="sym-1691738"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_14.hpp, строка 52 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,6> *)
```

Границы Ctags · строки 52–56

```
54 Объявляет — V x2 = x * x;
55 Возвращает static_cast<V>(((a[5] * x2 + a[3]) * x2 + a[1]) * x + (a[4] * x2 + a[2]) * x2 + a[0])
```

<a id="sym-1691739"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_14.hpp, строка 59 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,7> *)
```

Границы Ctags · строки 59–63

```
61 Объявляет — V x2 = x * x;
62 Возвращает static_cast<V>(((a[6] * x2 + a[4]) * x2 + a[2]) * x2 + a[0] + ((a[5] * x2 + a[3]) * x2 + a[1]) * x)
```

<a id="sym-1691740"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_14.hpp, строка 66 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,8> *)
```

Границы Ctags · строки 66–70

```
68 Объявляет — V x2 = x * x;
69 Возвращает static_cast<V>((((a[7] * x2 + a[5]) * x2 + a[3]) * x2 + a[1]) * x + ((a[6] * x2 + a[4]) * x2 + a[2]) * x2 + a[0])
```

<a id="sym-1691741"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_14.hpp, строка 73 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,9> *)
```

Границы Ctags · строки 73–77

```
75 Объявляет — V x2 = x * x;
76 Возвращает static_cast<V>((((a[8] * x2 + a[6]) * x2 + a[4]) * x2 + a[2]) * x2 + a[0] + (((a[7] * x2 + a[5]) * x2 + a[3]) * x2 + a[1]) * x)
```

<a id="sym-1691742"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_14.hpp, строка 80 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,10> *)
```

Границы Ctags · строки 80–84

```
82 Объявляет — V x2 = x * x;
83 Возвращает static_cast<V>(((((a[9] * x2 + a[7]) * x2 + a[5]) * x2 + a[3]) * x2 + a[1]) * x + (((a[8] * x2 + a[6]) * x2 + a[4]) * x2 + a[2]) * x2 + a[0])
```

<a id="sym-1691743"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_14.hpp, строка 87 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,11> *)
```

Границы Ctags · строки 87–91

```
89 Объявляет — V x2 = x * x;
90 Возвращает static_cast<V>(((((a[10] * x2 + a[8]) * x2 + a[6]) * x2 + a[4]) * x2 + a[2]) * x2 + a[0] + ((((a[9] * x2 + a[7]) * x2 + a[5]) * x2 + a[3]) * x2 + a[1]) * x)
```

<a id="sym-1691744"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_14.hpp, строка 94 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,12> *)
```

Границы Ctags · строки 94–98

```
96 Объявляет — V x2 = x * x;
97 Возвращает static_cast<V>((((((a[11] * x2 + a[9]) * x2 + a[7]) * x2 + a[5]) * x2 + a[3]) * x2 + a[1]) * x + ((((a[10] * x2 + a[8]) * x2 + a[6]) * x2 + a[4]) * x2 + a[2]) * x2 + a[0])
```

<a id="sym-1691745"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_14.hpp, строка 101 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,13> *)
```

Границы Ctags · строки 101–105

```
103 Объявляет — V x2 = x * x;
104 Возвращает static_cast<V>((((((a[12] * x2 + a[10]) * x2 + a[8]) * x2 + a[6]) * x2 + a[4]) * x2 + a[2]) * x2 + a[0] + (((((a[11] * x2 + a[9]) * x2 + a[7]) * x2 + a[5]) * x2 + a[3]) * x2 + a[1]) * x)
```

<a id="sym-1691746"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_14.hpp, строка 108 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,14> *)
```

Границы Ctags · строки 108–112

```
110 Объявляет — V x2 = x * x;
111 Возвращает static_cast<V>(((((((a[13] * x2 + a[11]) * x2 + a[9]) * x2 + a[7]) * x2 + a[5]) * x2 + a[3]) * x2 + a[1]) * x + (((((a[12] * x2 + a[10]) * x2 + a[8]) * x2 + a[6]) * x2 + a[4]) * x2 + a[2]) * x2 + a[0])
```

<a id="sym-1691747"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_15.hpp, строка 15 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T *,const V &,const boost::math::integral_constant<int,0> *)
```

Границы Ctags · строки 15–18

```
17 Возвращает static_cast<V>(0)
```

<a id="sym-1691748"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_15.hpp, строка 21 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V &,const boost::math::integral_constant<int,1> *)
```

Границы Ctags · строки 21–24

```
23 Возвращает static_cast<V>(a[0])
```

<a id="sym-1691749"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_15.hpp, строка 27 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,2> *)
```

Границы Ctags · строки 27–30

```
29 Возвращает static_cast<V>(a[1] * x + a[0])
```

<a id="sym-1691750"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_15.hpp, строка 33 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,3> *)
```

Границы Ctags · строки 33–36

```
35 Возвращает static_cast<V>((a[2] * x + a[1]) * x + a[0])
```

<a id="sym-1691751"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_15.hpp, строка 39 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,4> *)
```

Границы Ctags · строки 39–42

```
41 Возвращает static_cast<V>(((a[3] * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691752"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_15.hpp, строка 45 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,5> *)
```

Границы Ctags · строки 45–49

```
47 Объявляет — V x2 = x * x;
48 Возвращает static_cast<V>((a[4] * x2 + a[2]) * x2 + a[0] + (a[3] * x2 + a[1]) * x)
```

<a id="sym-1691753"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_15.hpp, строка 52 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,6> *)
```

Границы Ctags · строки 52–56

```
54 Объявляет — V x2 = x * x;
55 Возвращает static_cast<V>(((a[5] * x2 + a[3]) * x2 + a[1]) * x + (a[4] * x2 + a[2]) * x2 + a[0])
```

<a id="sym-1691754"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_15.hpp, строка 59 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,7> *)
```

Границы Ctags · строки 59–63

```
61 Объявляет — V x2 = x * x;
62 Возвращает static_cast<V>(((a[6] * x2 + a[4]) * x2 + a[2]) * x2 + a[0] + ((a[5] * x2 + a[3]) * x2 + a[1]) * x)
```

<a id="sym-1691755"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_15.hpp, строка 66 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,8> *)
```

Границы Ctags · строки 66–70

```
68 Объявляет — V x2 = x * x;
69 Возвращает static_cast<V>((((a[7] * x2 + a[5]) * x2 + a[3]) * x2 + a[1]) * x + ((a[6] * x2 + a[4]) * x2 + a[2]) * x2 + a[0])
```

<a id="sym-1691756"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_15.hpp, строка 73 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,9> *)
```

Границы Ctags · строки 73–77

```
75 Объявляет — V x2 = x * x;
76 Возвращает static_cast<V>((((a[8] * x2 + a[6]) * x2 + a[4]) * x2 + a[2]) * x2 + a[0] + (((a[7] * x2 + a[5]) * x2 + a[3]) * x2 + a[1]) * x)
```

<a id="sym-1691757"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_15.hpp, строка 80 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,10> *)
```

Границы Ctags · строки 80–84

```
82 Объявляет — V x2 = x * x;
83 Возвращает static_cast<V>(((((a[9] * x2 + a[7]) * x2 + a[5]) * x2 + a[3]) * x2 + a[1]) * x + (((a[8] * x2 + a[6]) * x2 + a[4]) * x2 + a[2]) * x2 + a[0])
```

<a id="sym-1691758"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_15.hpp, строка 87 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,11> *)
```

Границы Ctags · строки 87–91

```
89 Объявляет — V x2 = x * x;
90 Возвращает static_cast<V>(((((a[10] * x2 + a[8]) * x2 + a[6]) * x2 + a[4]) * x2 + a[2]) * x2 + a[0] + ((((a[9] * x2 + a[7]) * x2 + a[5]) * x2 + a[3]) * x2 + a[1]) * x)
```

<a id="sym-1691759"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_15.hpp, строка 94 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,12> *)
```

Границы Ctags · строки 94–98

```
96 Объявляет — V x2 = x * x;
97 Возвращает static_cast<V>((((((a[11] * x2 + a[9]) * x2 + a[7]) * x2 + a[5]) * x2 + a[3]) * x2 + a[1]) * x + ((((a[10] * x2 + a[8]) * x2 + a[6]) * x2 + a[4]) * x2 + a[2]) * x2 + a[0])
```

<a id="sym-1691760"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_15.hpp, строка 101 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,13> *)
```

Границы Ctags · строки 101–105

```
103 Объявляет — V x2 = x * x;
104 Возвращает static_cast<V>((((((a[12] * x2 + a[10]) * x2 + a[8]) * x2 + a[6]) * x2 + a[4]) * x2 + a[2]) * x2 + a[0] + (((((a[11] * x2 + a[9]) * x2 + a[7]) * x2 + a[5]) * x2 + a[3]) * x2 + a[1]) * x)
```

<a id="sym-1691761"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_15.hpp, строка 108 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,14> *)
```

Границы Ctags · строки 108–112

```
110 Объявляет — V x2 = x * x;
111 Возвращает static_cast<V>(((((((a[13] * x2 + a[11]) * x2 + a[9]) * x2 + a[7]) * x2 + a[5]) * x2 + a[3]) * x2 + a[1]) * x + (((((a[12] * x2 + a[10]) * x2 + a[8]) * x2 + a[6]) * x2 + a[4]) * x2 + a[2]) * x2 + a[0])
```

<a id="sym-1691762"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_15.hpp, строка 115 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,15> *)
```

Границы Ctags · строки 115–119

```
117 Объявляет — V x2 = x * x;
118 Возвращает static_cast<V>(((((((a[14] * x2 + a[12]) * x2 + a[10]) * x2 + a[8]) * x2 + a[6]) * x2 + a[4]) * x2 + a[2]) * x2 + a[0] + ((((((a[13] * x2 + a[11]) * x2 + a[9]) * x2 + a[7]) * x2 + a[5]) * x2 + a[3]) * x2 + a[1]) * x)
```

<a id="sym-1691763"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_16.hpp, строка 15 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T *,const V &,const boost::math::integral_constant<int,0> *)
```

Границы Ctags · строки 15–18

```
17 Возвращает static_cast<V>(0)
```

<a id="sym-1691764"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_16.hpp, строка 21 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V &,const boost::math::integral_constant<int,1> *)
```

Границы Ctags · строки 21–24

```
23 Возвращает static_cast<V>(a[0])
```

<a id="sym-1691765"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_16.hpp, строка 27 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,2> *)
```

Границы Ctags · строки 27–30

```
29 Возвращает static_cast<V>(a[1] * x + a[0])
```

<a id="sym-1691766"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_16.hpp, строка 33 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,3> *)
```

Границы Ctags · строки 33–36

```
35 Возвращает static_cast<V>((a[2] * x + a[1]) * x + a[0])
```

<a id="sym-1691767"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_16.hpp, строка 39 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,4> *)
```

Границы Ctags · строки 39–42

```
41 Возвращает static_cast<V>(((a[3] * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691768"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_16.hpp, строка 45 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,5> *)
```

Границы Ctags · строки 45–49

```
47 Объявляет — V x2 = x * x;
48 Возвращает static_cast<V>((a[4] * x2 + a[2]) * x2 + a[0] + (a[3] * x2 + a[1]) * x)
```

<a id="sym-1691769"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_16.hpp, строка 52 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,6> *)
```

Границы Ctags · строки 52–56

```
54 Объявляет — V x2 = x * x;
55 Возвращает static_cast<V>(((a[5] * x2 + a[3]) * x2 + a[1]) * x + (a[4] * x2 + a[2]) * x2 + a[0])
```

<a id="sym-1691770"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_16.hpp, строка 59 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,7> *)
```

Границы Ctags · строки 59–63

```
61 Объявляет — V x2 = x * x;
62 Возвращает static_cast<V>(((a[6] * x2 + a[4]) * x2 + a[2]) * x2 + a[0] + ((a[5] * x2 + a[3]) * x2 + a[1]) * x)
```

<a id="sym-1691771"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_16.hpp, строка 66 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,8> *)
```

Границы Ctags · строки 66–70

```
68 Объявляет — V x2 = x * x;
69 Возвращает static_cast<V>((((a[7] * x2 + a[5]) * x2 + a[3]) * x2 + a[1]) * x + ((a[6] * x2 + a[4]) * x2 + a[2]) * x2 + a[0])
```

<a id="sym-1691772"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_16.hpp, строка 73 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,9> *)
```

Границы Ctags · строки 73–77

```
75 Объявляет — V x2 = x * x;
76 Возвращает static_cast<V>((((a[8] * x2 + a[6]) * x2 + a[4]) * x2 + a[2]) * x2 + a[0] + (((a[7] * x2 + a[5]) * x2 + a[3]) * x2 + a[1]) * x)
```

<a id="sym-1691773"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_16.hpp, строка 80 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,10> *)
```

Границы Ctags · строки 80–84

```
82 Объявляет — V x2 = x * x;
83 Возвращает static_cast<V>(((((a[9] * x2 + a[7]) * x2 + a[5]) * x2 + a[3]) * x2 + a[1]) * x + (((a[8] * x2 + a[6]) * x2 + a[4]) * x2 + a[2]) * x2 + a[0])
```

<a id="sym-1691774"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_16.hpp, строка 87 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,11> *)
```

Границы Ctags · строки 87–91

```
89 Объявляет — V x2 = x * x;
90 Возвращает static_cast<V>(((((a[10] * x2 + a[8]) * x2 + a[6]) * x2 + a[4]) * x2 + a[2]) * x2 + a[0] + ((((a[9] * x2 + a[7]) * x2 + a[5]) * x2 + a[3]) * x2 + a[1]) * x)
```

<a id="sym-1691775"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_16.hpp, строка 94 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,12> *)
```

Границы Ctags · строки 94–98

```
96 Объявляет — V x2 = x * x;
97 Возвращает static_cast<V>((((((a[11] * x2 + a[9]) * x2 + a[7]) * x2 + a[5]) * x2 + a[3]) * x2 + a[1]) * x + ((((a[10] * x2 + a[8]) * x2 + a[6]) * x2 + a[4]) * x2 + a[2]) * x2 + a[0])
```

<a id="sym-1691776"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_16.hpp, строка 101 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,13> *)
```

Границы Ctags · строки 101–105

```
103 Объявляет — V x2 = x * x;
104 Возвращает static_cast<V>((((((a[12] * x2 + a[10]) * x2 + a[8]) * x2 + a[6]) * x2 + a[4]) * x2 + a[2]) * x2 + a[0] + (((((a[11] * x2 + a[9]) * x2 + a[7]) * x2 + a[5]) * x2 + a[3]) * x2 + a[1]) * x)
```

<a id="sym-1691777"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_16.hpp, строка 108 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,14> *)
```

Границы Ctags · строки 108–112

```
110 Объявляет — V x2 = x * x;
111 Возвращает static_cast<V>(((((((a[13] * x2 + a[11]) * x2 + a[9]) * x2 + a[7]) * x2 + a[5]) * x2 + a[3]) * x2 + a[1]) * x + (((((a[12] * x2 + a[10]) * x2 + a[8]) * x2 + a[6]) * x2 + a[4]) * x2 + a[2]) * x2 + a[0])
```

<a id="sym-1691778"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_16.hpp, строка 115 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,15> *)
```

Границы Ctags · строки 115–119

```
117 Объявляет — V x2 = x * x;
118 Возвращает static_cast<V>(((((((a[14] * x2 + a[12]) * x2 + a[10]) * x2 + a[8]) * x2 + a[6]) * x2 + a[4]) * x2 + a[2]) * x2 + a[0] + ((((((a[13] * x2 + a[11]) * x2 + a[9]) * x2 + a[7]) * x2 + a[5]) * x2 + a[3]) * x2 + a[1]) * x)
```

<a id="sym-1691779"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_16.hpp, строка 122 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,16> *)
```

Границы Ctags · строки 122–126

```
124 Объявляет — V x2 = x * x;
125 Возвращает static_cast<V>((((((((a[15] * x2 + a[13]) * x2 + a[11]) * x2 + a[9]) * x2 + a[7]) * x2 + a[5]) * x2 + a[3]) * x2 + a[1]) * x + ((((((a[14] * x2 + a[12]) * x2 + a[10]) * x2 + a[8]) * x2 + a[6]) * x2 + a[4]) * x2 + a[2]) * x2 + a[0])
```

<a id="sym-1691780"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_17.hpp, строка 15 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T *,const V &,const boost::math::integral_constant<int,0> *)
```

Границы Ctags · строки 15–18

```
17 Возвращает static_cast<V>(0)
```

<a id="sym-1691781"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_17.hpp, строка 21 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V &,const boost::math::integral_constant<int,1> *)
```

Границы Ctags · строки 21–24

```
23 Возвращает static_cast<V>(a[0])
```

<a id="sym-1691782"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_17.hpp, строка 27 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,2> *)
```

Границы Ctags · строки 27–30

```
29 Возвращает static_cast<V>(a[1] * x + a[0])
```

<a id="sym-1691783"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_17.hpp, строка 33 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,3> *)
```

Границы Ctags · строки 33–36

```
35 Возвращает static_cast<V>((a[2] * x + a[1]) * x + a[0])
```

<a id="sym-1691784"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_17.hpp, строка 39 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,4> *)
```

Границы Ctags · строки 39–42

```
41 Возвращает static_cast<V>(((a[3] * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691785"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_17.hpp, строка 45 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,5> *)
```

Границы Ctags · строки 45–49

```
47 Объявляет — V x2 = x * x;
48 Возвращает static_cast<V>((a[4] * x2 + a[2]) * x2 + a[0] + (a[3] * x2 + a[1]) * x)
```

<a id="sym-1691786"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_17.hpp, строка 52 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,6> *)
```

Границы Ctags · строки 52–56

```
54 Объявляет — V x2 = x * x;
55 Возвращает static_cast<V>(((a[5] * x2 + a[3]) * x2 + a[1]) * x + (a[4] * x2 + a[2]) * x2 + a[0])
```

<a id="sym-1691787"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_17.hpp, строка 59 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,7> *)
```

Границы Ctags · строки 59–63

```
61 Объявляет — V x2 = x * x;
62 Возвращает static_cast<V>(((a[6] * x2 + a[4]) * x2 + a[2]) * x2 + a[0] + ((a[5] * x2 + a[3]) * x2 + a[1]) * x)
```

<a id="sym-1691788"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_17.hpp, строка 66 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,8> *)
```

Границы Ctags · строки 66–70

```
68 Объявляет — V x2 = x * x;
69 Возвращает static_cast<V>((((a[7] * x2 + a[5]) * x2 + a[3]) * x2 + a[1]) * x + ((a[6] * x2 + a[4]) * x2 + a[2]) * x2 + a[0])
```

<a id="sym-1691789"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_17.hpp, строка 73 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,9> *)
```

Границы Ctags · строки 73–77

```
75 Объявляет — V x2 = x * x;
76 Возвращает static_cast<V>((((a[8] * x2 + a[6]) * x2 + a[4]) * x2 + a[2]) * x2 + a[0] + (((a[7] * x2 + a[5]) * x2 + a[3]) * x2 + a[1]) * x)
```

<a id="sym-1691790"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_17.hpp, строка 80 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,10> *)
```

Границы Ctags · строки 80–84

```
82 Объявляет — V x2 = x * x;
83 Возвращает static_cast<V>(((((a[9] * x2 + a[7]) * x2 + a[5]) * x2 + a[3]) * x2 + a[1]) * x + (((a[8] * x2 + a[6]) * x2 + a[4]) * x2 + a[2]) * x2 + a[0])
```

<a id="sym-1691791"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_17.hpp, строка 87 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,11> *)
```

Границы Ctags · строки 87–91

```
89 Объявляет — V x2 = x * x;
90 Возвращает static_cast<V>(((((a[10] * x2 + a[8]) * x2 + a[6]) * x2 + a[4]) * x2 + a[2]) * x2 + a[0] + ((((a[9] * x2 + a[7]) * x2 + a[5]) * x2 + a[3]) * x2 + a[1]) * x)
```

<a id="sym-1691792"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_17.hpp, строка 94 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,12> *)
```

Границы Ctags · строки 94–98

```
96 Объявляет — V x2 = x * x;
97 Возвращает static_cast<V>((((((a[11] * x2 + a[9]) * x2 + a[7]) * x2 + a[5]) * x2 + a[3]) * x2 + a[1]) * x + ((((a[10] * x2 + a[8]) * x2 + a[6]) * x2 + a[4]) * x2 + a[2]) * x2 + a[0])
```

<a id="sym-1691793"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_17.hpp, строка 101 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,13> *)
```

Границы Ctags · строки 101–105

```
103 Объявляет — V x2 = x * x;
104 Возвращает static_cast<V>((((((a[12] * x2 + a[10]) * x2 + a[8]) * x2 + a[6]) * x2 + a[4]) * x2 + a[2]) * x2 + a[0] + (((((a[11] * x2 + a[9]) * x2 + a[7]) * x2 + a[5]) * x2 + a[3]) * x2 + a[1]) * x)
```

<a id="sym-1691794"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_17.hpp, строка 108 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,14> *)
```

Границы Ctags · строки 108–112

```
110 Объявляет — V x2 = x * x;
111 Возвращает static_cast<V>(((((((a[13] * x2 + a[11]) * x2 + a[9]) * x2 + a[7]) * x2 + a[5]) * x2 + a[3]) * x2 + a[1]) * x + (((((a[12] * x2 + a[10]) * x2 + a[8]) * x2 + a[6]) * x2 + a[4]) * x2 + a[2]) * x2 + a[0])
```

<a id="sym-1691795"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_17.hpp, строка 115 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,15> *)
```

Границы Ctags · строки 115–119

```
117 Объявляет — V x2 = x * x;
118 Возвращает static_cast<V>(((((((a[14] * x2 + a[12]) * x2 + a[10]) * x2 + a[8]) * x2 + a[6]) * x2 + a[4]) * x2 + a[2]) * x2 + a[0] + ((((((a[13] * x2 + a[11]) * x2 + a[9]) * x2 + a[7]) * x2 + a[5]) * x2 + a[3]) * x2 + a[1]) * x)
```

<a id="sym-1691796"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_17.hpp, строка 122 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,16> *)
```

Границы Ctags · строки 122–126

```
124 Объявляет — V x2 = x * x;
125 Возвращает static_cast<V>((((((((a[15] * x2 + a[13]) * x2 + a[11]) * x2 + a[9]) * x2 + a[7]) * x2 + a[5]) * x2 + a[3]) * x2 + a[1]) * x + ((((((a[14] * x2 + a[12]) * x2 + a[10]) * x2 + a[8]) * x2 + a[6]) * x2 + a[4]) * x2 + a[2]) * x2 + a[0])
```

<a id="sym-1691797"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_17.hpp, строка 129 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,17> *)
```

Границы Ctags · строки 129–133

```
131 Объявляет — V x2 = x * x;
132 Возвращает static_cast<V>((((((((a[16] * x2 + a[14]) * x2 + a[12]) * x2 + a[10]) * x2 + a[8]) * x2 + a[6]) * x2 + a[4]) * x2 + a[2]) * x2 + a[0] + (((((((a[15] * x2 + a[13]) * x2 + a[11]) * x2 + a[9]) * x2 + a[7]) * x2 + a[5]) * x2 + a[3]) * x2 + a[1]) * x)
```

<a id="sym-1691798"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_18.hpp, строка 15 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T *,const V &,const boost::math::integral_constant<int,0> *)
```

Границы Ctags · строки 15–18

```
17 Возвращает static_cast<V>(0)
```

<a id="sym-1691799"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_18.hpp, строка 21 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V &,const boost::math::integral_constant<int,1> *)
```

Границы Ctags · строки 21–24

```
23 Возвращает static_cast<V>(a[0])
```

<a id="sym-1691800"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_18.hpp, строка 27 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,2> *)
```

Границы Ctags · строки 27–30

```
29 Возвращает static_cast<V>(a[1] * x + a[0])
```

<a id="sym-1691801"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_18.hpp, строка 33 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,3> *)
```

Границы Ctags · строки 33–36

```
35 Возвращает static_cast<V>((a[2] * x + a[1]) * x + a[0])
```

<a id="sym-1691802"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_18.hpp, строка 39 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,4> *)
```

Границы Ctags · строки 39–42

```
41 Возвращает static_cast<V>(((a[3] * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691803"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_18.hpp, строка 45 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,5> *)
```

Границы Ctags · строки 45–49

```
47 Объявляет — V x2 = x * x;
48 Возвращает static_cast<V>((a[4] * x2 + a[2]) * x2 + a[0] + (a[3] * x2 + a[1]) * x)
```

<a id="sym-1691804"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_18.hpp, строка 52 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,6> *)
```

Границы Ctags · строки 52–56

```
54 Объявляет — V x2 = x * x;
55 Возвращает static_cast<V>(((a[5] * x2 + a[3]) * x2 + a[1]) * x + (a[4] * x2 + a[2]) * x2 + a[0])
```

<a id="sym-1691805"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_18.hpp, строка 59 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,7> *)
```

Границы Ctags · строки 59–63

```
61 Объявляет — V x2 = x * x;
62 Возвращает static_cast<V>(((a[6] * x2 + a[4]) * x2 + a[2]) * x2 + a[0] + ((a[5] * x2 + a[3]) * x2 + a[1]) * x)
```

<a id="sym-1691806"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_18.hpp, строка 66 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,8> *)
```

Границы Ctags · строки 66–70

```
68 Объявляет — V x2 = x * x;
69 Возвращает static_cast<V>((((a[7] * x2 + a[5]) * x2 + a[3]) * x2 + a[1]) * x + ((a[6] * x2 + a[4]) * x2 + a[2]) * x2 + a[0])
```

<a id="sym-1691807"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_18.hpp, строка 73 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,9> *)
```

Границы Ctags · строки 73–77

```
75 Объявляет — V x2 = x * x;
76 Возвращает static_cast<V>((((a[8] * x2 + a[6]) * x2 + a[4]) * x2 + a[2]) * x2 + a[0] + (((a[7] * x2 + a[5]) * x2 + a[3]) * x2 + a[1]) * x)
```

<a id="sym-1691808"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_18.hpp, строка 80 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,10> *)
```

Границы Ctags · строки 80–84

```
82 Объявляет — V x2 = x * x;
83 Возвращает static_cast<V>(((((a[9] * x2 + a[7]) * x2 + a[5]) * x2 + a[3]) * x2 + a[1]) * x + (((a[8] * x2 + a[6]) * x2 + a[4]) * x2 + a[2]) * x2 + a[0])
```

<a id="sym-1691809"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_18.hpp, строка 87 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,11> *)
```

Границы Ctags · строки 87–91

```
89 Объявляет — V x2 = x * x;
90 Возвращает static_cast<V>(((((a[10] * x2 + a[8]) * x2 + a[6]) * x2 + a[4]) * x2 + a[2]) * x2 + a[0] + ((((a[9] * x2 + a[7]) * x2 + a[5]) * x2 + a[3]) * x2 + a[1]) * x)
```

<a id="sym-1691810"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_18.hpp, строка 94 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,12> *)
```

Границы Ctags · строки 94–98

```
96 Объявляет — V x2 = x * x;
97 Возвращает static_cast<V>((((((a[11] * x2 + a[9]) * x2 + a[7]) * x2 + a[5]) * x2 + a[3]) * x2 + a[1]) * x + ((((a[10] * x2 + a[8]) * x2 + a[6]) * x2 + a[4]) * x2 + a[2]) * x2 + a[0])
```

<a id="sym-1691811"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_18.hpp, строка 101 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,13> *)
```

Границы Ctags · строки 101–105

```
103 Объявляет — V x2 = x * x;
104 Возвращает static_cast<V>((((((a[12] * x2 + a[10]) * x2 + a[8]) * x2 + a[6]) * x2 + a[4]) * x2 + a[2]) * x2 + a[0] + (((((a[11] * x2 + a[9]) * x2 + a[7]) * x2 + a[5]) * x2 + a[3]) * x2 + a[1]) * x)
```

<a id="sym-1691812"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_18.hpp, строка 108 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,14> *)
```

Границы Ctags · строки 108–112

```
110 Объявляет — V x2 = x * x;
111 Возвращает static_cast<V>(((((((a[13] * x2 + a[11]) * x2 + a[9]) * x2 + a[7]) * x2 + a[5]) * x2 + a[3]) * x2 + a[1]) * x + (((((a[12] * x2 + a[10]) * x2 + a[8]) * x2 + a[6]) * x2 + a[4]) * x2 + a[2]) * x2 + a[0])
```

<a id="sym-1691813"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_18.hpp, строка 115 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,15> *)
```

Границы Ctags · строки 115–119

```
117 Объявляет — V x2 = x * x;
118 Возвращает static_cast<V>(((((((a[14] * x2 + a[12]) * x2 + a[10]) * x2 + a[8]) * x2 + a[6]) * x2 + a[4]) * x2 + a[2]) * x2 + a[0] + ((((((a[13] * x2 + a[11]) * x2 + a[9]) * x2 + a[7]) * x2 + a[5]) * x2 + a[3]) * x2 + a[1]) * x)
```

<a id="sym-1691814"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_18.hpp, строка 122 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,16> *)
```

Границы Ctags · строки 122–126

```
124 Объявляет — V x2 = x * x;
125 Возвращает static_cast<V>((((((((a[15] * x2 + a[13]) * x2 + a[11]) * x2 + a[9]) * x2 + a[7]) * x2 + a[5]) * x2 + a[3]) * x2 + a[1]) * x + ((((((a[14] * x2 + a[12]) * x2 + a[10]) * x2 + a[8]) * x2 + a[6]) * x2 + a[4]) * x2 + a[2]) * x2 + a[0])
```

<a id="sym-1691815"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_18.hpp, строка 129 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,17> *)
```

Границы Ctags · строки 129–133

```
131 Объявляет — V x2 = x * x;
132 Возвращает static_cast<V>((((((((a[16] * x2 + a[14]) * x2 + a[12]) * x2 + a[10]) * x2 + a[8]) * x2 + a[6]) * x2 + a[4]) * x2 + a[2]) * x2 + a[0] + (((((((a[15] * x2 + a[13]) * x2 + a[11]) * x2 + a[9]) * x2 + a[7]) * x2 + a[5]) * x2 + a[3]) * x2 + a[1]) * x)
```

<a id="sym-1691816"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_18.hpp, строка 136 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,18> *)
```

Границы Ctags · строки 136–140

```
138 Объявляет — V x2 = x * x;
139 Возвращает static_cast<V>(((((((((a[17] * x2 + a[15]) * x2 + a[13]) * x2 + a[11]) * x2 + a[9]) * x2 + a[7]) * x2 + a[5]) * x2 + a[3]) * x2 + a[1]) * x + (((((((a[16] * x2 + a[14]) * x2 + a[12]) * x2 + a[10]) * x2 + a[8]) * x2 + a[6]) * x2 + a[4]) * x2 + a[2]) * x2 + a[0])
```

<a id="sym-1691817"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_19.hpp, строка 15 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T *,const V &,const boost::math::integral_constant<int,0> *)
```

Границы Ctags · строки 15–18

```
17 Возвращает static_cast<V>(0)
```

<a id="sym-1691818"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_19.hpp, строка 21 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V &,const boost::math::integral_constant<int,1> *)
```

Границы Ctags · строки 21–24

```
23 Возвращает static_cast<V>(a[0])
```

<a id="sym-1691819"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_19.hpp, строка 27 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,2> *)
```

Границы Ctags · строки 27–30

```
29 Возвращает static_cast<V>(a[1] * x + a[0])
```

<a id="sym-1691820"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_19.hpp, строка 33 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,3> *)
```

Границы Ctags · строки 33–36

```
35 Возвращает static_cast<V>((a[2] * x + a[1]) * x + a[0])
```

<a id="sym-1691821"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_19.hpp, строка 39 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,4> *)
```

Границы Ctags · строки 39–42

```
41 Возвращает static_cast<V>(((a[3] * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691822"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_19.hpp, строка 45 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,5> *)
```

Границы Ctags · строки 45–49

```
47 Объявляет — V x2 = x * x;
48 Возвращает static_cast<V>((a[4] * x2 + a[2]) * x2 + a[0] + (a[3] * x2 + a[1]) * x)
```

<a id="sym-1691823"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_19.hpp, строка 52 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,6> *)
```

Границы Ctags · строки 52–56

```
54 Объявляет — V x2 = x * x;
55 Возвращает static_cast<V>(((a[5] * x2 + a[3]) * x2 + a[1]) * x + (a[4] * x2 + a[2]) * x2 + a[0])
```

<a id="sym-1691824"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_19.hpp, строка 59 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,7> *)
```

Границы Ctags · строки 59–63

```
61 Объявляет — V x2 = x * x;
62 Возвращает static_cast<V>(((a[6] * x2 + a[4]) * x2 + a[2]) * x2 + a[0] + ((a[5] * x2 + a[3]) * x2 + a[1]) * x)
```

<a id="sym-1691825"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_19.hpp, строка 66 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,8> *)
```

Границы Ctags · строки 66–70

```
68 Объявляет — V x2 = x * x;
69 Возвращает static_cast<V>((((a[7] * x2 + a[5]) * x2 + a[3]) * x2 + a[1]) * x + ((a[6] * x2 + a[4]) * x2 + a[2]) * x2 + a[0])
```

<a id="sym-1691826"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_19.hpp, строка 73 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,9> *)
```

Границы Ctags · строки 73–77

```
75 Объявляет — V x2 = x * x;
76 Возвращает static_cast<V>((((a[8] * x2 + a[6]) * x2 + a[4]) * x2 + a[2]) * x2 + a[0] + (((a[7] * x2 + a[5]) * x2 + a[3]) * x2 + a[1]) * x)
```

<a id="sym-1691827"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_19.hpp, строка 80 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,10> *)
```

Границы Ctags · строки 80–84

```
82 Объявляет — V x2 = x * x;
83 Возвращает static_cast<V>(((((a[9] * x2 + a[7]) * x2 + a[5]) * x2 + a[3]) * x2 + a[1]) * x + (((a[8] * x2 + a[6]) * x2 + a[4]) * x2 + a[2]) * x2 + a[0])
```

<a id="sym-1691828"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_19.hpp, строка 87 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,11> *)
```

Границы Ctags · строки 87–91

```
89 Объявляет — V x2 = x * x;
90 Возвращает static_cast<V>(((((a[10] * x2 + a[8]) * x2 + a[6]) * x2 + a[4]) * x2 + a[2]) * x2 + a[0] + ((((a[9] * x2 + a[7]) * x2 + a[5]) * x2 + a[3]) * x2 + a[1]) * x)
```

<a id="sym-1691829"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_19.hpp, строка 94 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,12> *)
```

Границы Ctags · строки 94–98

```
96 Объявляет — V x2 = x * x;
97 Возвращает static_cast<V>((((((a[11] * x2 + a[9]) * x2 + a[7]) * x2 + a[5]) * x2 + a[3]) * x2 + a[1]) * x + ((((a[10] * x2 + a[8]) * x2 + a[6]) * x2 + a[4]) * x2 + a[2]) * x2 + a[0])
```

<a id="sym-1691830"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_19.hpp, строка 101 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,13> *)
```

Границы Ctags · строки 101–105

```
103 Объявляет — V x2 = x * x;
104 Возвращает static_cast<V>((((((a[12] * x2 + a[10]) * x2 + a[8]) * x2 + a[6]) * x2 + a[4]) * x2 + a[2]) * x2 + a[0] + (((((a[11] * x2 + a[9]) * x2 + a[7]) * x2 + a[5]) * x2 + a[3]) * x2 + a[1]) * x)
```

<a id="sym-1691831"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_19.hpp, строка 108 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,14> *)
```

Границы Ctags · строки 108–112

```
110 Объявляет — V x2 = x * x;
111 Возвращает static_cast<V>(((((((a[13] * x2 + a[11]) * x2 + a[9]) * x2 + a[7]) * x2 + a[5]) * x2 + a[3]) * x2 + a[1]) * x + (((((a[12] * x2 + a[10]) * x2 + a[8]) * x2 + a[6]) * x2 + a[4]) * x2 + a[2]) * x2 + a[0])
```

<a id="sym-1691832"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_19.hpp, строка 115 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,15> *)
```

Границы Ctags · строки 115–119

```
117 Объявляет — V x2 = x * x;
118 Возвращает static_cast<V>(((((((a[14] * x2 + a[12]) * x2 + a[10]) * x2 + a[8]) * x2 + a[6]) * x2 + a[4]) * x2 + a[2]) * x2 + a[0] + ((((((a[13] * x2 + a[11]) * x2 + a[9]) * x2 + a[7]) * x2 + a[5]) * x2 + a[3]) * x2 + a[1]) * x)
```

<a id="sym-1691833"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_19.hpp, строка 122 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,16> *)
```

Границы Ctags · строки 122–126

```
124 Объявляет — V x2 = x * x;
125 Возвращает static_cast<V>((((((((a[15] * x2 + a[13]) * x2 + a[11]) * x2 + a[9]) * x2 + a[7]) * x2 + a[5]) * x2 + a[3]) * x2 + a[1]) * x + ((((((a[14] * x2 + a[12]) * x2 + a[10]) * x2 + a[8]) * x2 + a[6]) * x2 + a[4]) * x2 + a[2]) * x2 + a[0])
```

<a id="sym-1691834"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_19.hpp, строка 129 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,17> *)
```

Границы Ctags · строки 129–133

```
131 Объявляет — V x2 = x * x;
132 Возвращает static_cast<V>((((((((a[16] * x2 + a[14]) * x2 + a[12]) * x2 + a[10]) * x2 + a[8]) * x2 + a[6]) * x2 + a[4]) * x2 + a[2]) * x2 + a[0] + (((((((a[15] * x2 + a[13]) * x2 + a[11]) * x2 + a[9]) * x2 + a[7]) * x2 + a[5]) * x2 + a[3]) * x2 + a[1]) * x)
```

<a id="sym-1691835"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_19.hpp, строка 136 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,18> *)
```

Границы Ctags · строки 136–140

```
138 Объявляет — V x2 = x * x;
139 Возвращает static_cast<V>(((((((((a[17] * x2 + a[15]) * x2 + a[13]) * x2 + a[11]) * x2 + a[9]) * x2 + a[7]) * x2 + a[5]) * x2 + a[3]) * x2 + a[1]) * x + (((((((a[16] * x2 + a[14]) * x2 + a[12]) * x2 + a[10]) * x2 + a[8]) * x2 + a[6]) * x2 + a[4]) * x2 + a[2]) * x2 + a[0])
```

<a id="sym-1691836"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_19.hpp, строка 143 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,19> *)
```

Границы Ctags · строки 143–147

```
145 Объявляет — V x2 = x * x;
146 Возвращает static_cast<V>(((((((((a[18] * x2 + a[16]) * x2 + a[14]) * x2 + a[12]) * x2 + a[10]) * x2 + a[8]) * x2 + a[6]) * x2 + a[4]) * x2 + a[2]) * x2 + a[0] + ((((((((a[17] * x2 + a[15]) * x2 + a[13]) * x2 + a[11]) * x2 + a[9]) * x2 + a[7]) * x2 + a[5]) * x2 + a[3]) * x2 + a[1]) * x)
```

<a id="sym-1691837"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_2.hpp, строка 15 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T *,const V &,const boost::math::integral_constant<int,0> *)
```

Границы Ctags · строки 15–18

```
17 Возвращает static_cast<V>(0)
```

<a id="sym-1691838"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_2.hpp, строка 21 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V &,const boost::math::integral_constant<int,1> *)
```

Границы Ctags · строки 21–24

```
23 Возвращает static_cast<V>(a[0])
```

<a id="sym-1691839"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_2.hpp, строка 27 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,2> *)
```

Границы Ctags · строки 27–30

```
29 Возвращает static_cast<V>(a[1] * x + a[0])
```

<a id="sym-1691840"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_2.hpp, строка 33 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,3> *)
```

Границы Ctags · строки 33–36

```
35 Возвращает static_cast<V>((a[2] * x + a[1]) * x + a[0])
```

<a id="sym-1691841"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_2.hpp, строка 39 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,4> *)
```

Границы Ctags · строки 39–42

```
41 Возвращает static_cast<V>(((a[3] * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691842"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_20.hpp, строка 15 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T *,const V &,const boost::math::integral_constant<int,0> *)
```

Границы Ctags · строки 15–18

```
17 Возвращает static_cast<V>(0)
```

<a id="sym-1691843"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_20.hpp, строка 21 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V &,const boost::math::integral_constant<int,1> *)
```

Границы Ctags · строки 21–24

```
23 Возвращает static_cast<V>(a[0])
```

<a id="sym-1691844"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_20.hpp, строка 27 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,2> *)
```

Границы Ctags · строки 27–30

```
29 Возвращает static_cast<V>(a[1] * x + a[0])
```

<a id="sym-1691845"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_20.hpp, строка 33 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,3> *)
```

Границы Ctags · строки 33–36

```
35 Возвращает static_cast<V>((a[2] * x + a[1]) * x + a[0])
```

<a id="sym-1691846"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_20.hpp, строка 39 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,4> *)
```

Границы Ctags · строки 39–42

```
41 Возвращает static_cast<V>(((a[3] * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691847"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_20.hpp, строка 45 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,5> *)
```

Границы Ctags · строки 45–49

```
47 Объявляет — V x2 = x * x;
48 Возвращает static_cast<V>((a[4] * x2 + a[2]) * x2 + a[0] + (a[3] * x2 + a[1]) * x)
```

<a id="sym-1691848"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_20.hpp, строка 52 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,6> *)
```

Границы Ctags · строки 52–56

```
54 Объявляет — V x2 = x * x;
55 Возвращает static_cast<V>(((a[5] * x2 + a[3]) * x2 + a[1]) * x + (a[4] * x2 + a[2]) * x2 + a[0])
```

<a id="sym-1691849"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_20.hpp, строка 59 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,7> *)
```

Границы Ctags · строки 59–63

```
61 Объявляет — V x2 = x * x;
62 Возвращает static_cast<V>(((a[6] * x2 + a[4]) * x2 + a[2]) * x2 + a[0] + ((a[5] * x2 + a[3]) * x2 + a[1]) * x)
```

<a id="sym-1691850"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_20.hpp, строка 66 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,8> *)
```

Границы Ctags · строки 66–70

```
68 Объявляет — V x2 = x * x;
69 Возвращает static_cast<V>((((a[7] * x2 + a[5]) * x2 + a[3]) * x2 + a[1]) * x + ((a[6] * x2 + a[4]) * x2 + a[2]) * x2 + a[0])
```

<a id="sym-1691851"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_20.hpp, строка 73 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,9> *)
```

Границы Ctags · строки 73–77

```
75 Объявляет — V x2 = x * x;
76 Возвращает static_cast<V>((((a[8] * x2 + a[6]) * x2 + a[4]) * x2 + a[2]) * x2 + a[0] + (((a[7] * x2 + a[5]) * x2 + a[3]) * x2 + a[1]) * x)
```

<a id="sym-1691852"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_20.hpp, строка 80 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,10> *)
```

Границы Ctags · строки 80–84

```
82 Объявляет — V x2 = x * x;
83 Возвращает static_cast<V>(((((a[9] * x2 + a[7]) * x2 + a[5]) * x2 + a[3]) * x2 + a[1]) * x + (((a[8] * x2 + a[6]) * x2 + a[4]) * x2 + a[2]) * x2 + a[0])
```

<a id="sym-1691853"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_20.hpp, строка 87 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,11> *)
```

Границы Ctags · строки 87–91

```
89 Объявляет — V x2 = x * x;
90 Возвращает static_cast<V>(((((a[10] * x2 + a[8]) * x2 + a[6]) * x2 + a[4]) * x2 + a[2]) * x2 + a[0] + ((((a[9] * x2 + a[7]) * x2 + a[5]) * x2 + a[3]) * x2 + a[1]) * x)
```

<a id="sym-1691854"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_20.hpp, строка 94 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,12> *)
```

Границы Ctags · строки 94–98

```
96 Объявляет — V x2 = x * x;
97 Возвращает static_cast<V>((((((a[11] * x2 + a[9]) * x2 + a[7]) * x2 + a[5]) * x2 + a[3]) * x2 + a[1]) * x + ((((a[10] * x2 + a[8]) * x2 + a[6]) * x2 + a[4]) * x2 + a[2]) * x2 + a[0])
```

<a id="sym-1691855"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_20.hpp, строка 101 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,13> *)
```

Границы Ctags · строки 101–105

```
103 Объявляет — V x2 = x * x;
104 Возвращает static_cast<V>((((((a[12] * x2 + a[10]) * x2 + a[8]) * x2 + a[6]) * x2 + a[4]) * x2 + a[2]) * x2 + a[0] + (((((a[11] * x2 + a[9]) * x2 + a[7]) * x2 + a[5]) * x2 + a[3]) * x2 + a[1]) * x)
```

<a id="sym-1691856"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_20.hpp, строка 108 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,14> *)
```

Границы Ctags · строки 108–112

```
110 Объявляет — V x2 = x * x;
111 Возвращает static_cast<V>(((((((a[13] * x2 + a[11]) * x2 + a[9]) * x2 + a[7]) * x2 + a[5]) * x2 + a[3]) * x2 + a[1]) * x + (((((a[12] * x2 + a[10]) * x2 + a[8]) * x2 + a[6]) * x2 + a[4]) * x2 + a[2]) * x2 + a[0])
```

<a id="sym-1691857"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_20.hpp, строка 115 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,15> *)
```

Границы Ctags · строки 115–119

```
117 Объявляет — V x2 = x * x;
118 Возвращает static_cast<V>(((((((a[14] * x2 + a[12]) * x2 + a[10]) * x2 + a[8]) * x2 + a[6]) * x2 + a[4]) * x2 + a[2]) * x2 + a[0] + ((((((a[13] * x2 + a[11]) * x2 + a[9]) * x2 + a[7]) * x2 + a[5]) * x2 + a[3]) * x2 + a[1]) * x)
```

<a id="sym-1691858"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_20.hpp, строка 122 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,16> *)
```

Границы Ctags · строки 122–126

```
124 Объявляет — V x2 = x * x;
125 Возвращает static_cast<V>((((((((a[15] * x2 + a[13]) * x2 + a[11]) * x2 + a[9]) * x2 + a[7]) * x2 + a[5]) * x2 + a[3]) * x2 + a[1]) * x + ((((((a[14] * x2 + a[12]) * x2 + a[10]) * x2 + a[8]) * x2 + a[6]) * x2 + a[4]) * x2 + a[2]) * x2 + a[0])
```

<a id="sym-1691859"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_20.hpp, строка 129 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,17> *)
```

Границы Ctags · строки 129–133

```
131 Объявляет — V x2 = x * x;
132 Возвращает static_cast<V>((((((((a[16] * x2 + a[14]) * x2 + a[12]) * x2 + a[10]) * x2 + a[8]) * x2 + a[6]) * x2 + a[4]) * x2 + a[2]) * x2 + a[0] + (((((((a[15] * x2 + a[13]) * x2 + a[11]) * x2 + a[9]) * x2 + a[7]) * x2 + a[5]) * x2 + a[3]) * x2 + a[1]) * x)
```

<a id="sym-1691860"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_20.hpp, строка 136 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,18> *)
```

Границы Ctags · строки 136–140

```
138 Объявляет — V x2 = x * x;
139 Возвращает static_cast<V>(((((((((a[17] * x2 + a[15]) * x2 + a[13]) * x2 + a[11]) * x2 + a[9]) * x2 + a[7]) * x2 + a[5]) * x2 + a[3]) * x2 + a[1]) * x + (((((((a[16] * x2 + a[14]) * x2 + a[12]) * x2 + a[10]) * x2 + a[8]) * x2 + a[6]) * x2 + a[4]) * x2 + a[2]) * x2 + a[0])
```

<a id="sym-1691861"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_20.hpp, строка 143 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,19> *)
```

Границы Ctags · строки 143–147

```
145 Объявляет — V x2 = x * x;
146 Возвращает static_cast<V>(((((((((a[18] * x2 + a[16]) * x2 + a[14]) * x2 + a[12]) * x2 + a[10]) * x2 + a[8]) * x2 + a[6]) * x2 + a[4]) * x2 + a[2]) * x2 + a[0] + ((((((((a[17] * x2 + a[15]) * x2 + a[13]) * x2 + a[11]) * x2 + a[9]) * x2 + a[7]) * x2 + a[5]) * x2 + a[3]) * x2 + a[1]) * x)
```

<a id="sym-1691862"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_20.hpp, строка 150 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,20> *)
```

Границы Ctags · строки 150–154

```
152 Объявляет — V x2 = x * x;
153 Возвращает static_cast<V>((((((((((a[19] * x2 + a[17]) * x2 + a[15]) * x2 + a[13]) * x2 + a[11]) * x2 + a[9]) * x2 + a[7]) * x2 + a[5]) * x2 + a[3]) * x2 + a[1]) * x + ((((((((a[18] * x2 + a[16]) * x2 + a[14]) * x2 + a[12]) * x2 + a[10]) * x2 + a[8]) * x2 + a[6]) * x2 + a[4]) * x2 + a[2]) * x2 + a[0])
```

<a id="sym-1691863"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_3.hpp, строка 15 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T *,const V &,const boost::math::integral_constant<int,0> *)
```

Границы Ctags · строки 15–18

```
17 Возвращает static_cast<V>(0)
```

<a id="sym-1691864"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_3.hpp, строка 21 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V &,const boost::math::integral_constant<int,1> *)
```

Границы Ctags · строки 21–24

```
23 Возвращает static_cast<V>(a[0])
```

<a id="sym-1691865"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_3.hpp, строка 27 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,2> *)
```

Границы Ctags · строки 27–30

```
29 Возвращает static_cast<V>(a[1] * x + a[0])
```

<a id="sym-1691866"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_3.hpp, строка 33 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,3> *)
```

Границы Ctags · строки 33–36

```
35 Возвращает static_cast<V>((a[2] * x + a[1]) * x + a[0])
```

<a id="sym-1691867"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_3.hpp, строка 39 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,4> *)
```

Границы Ctags · строки 39–42

```
41 Возвращает static_cast<V>(((a[3] * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691868"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_4.hpp, строка 15 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T *,const V &,const boost::math::integral_constant<int,0> *)
```

Границы Ctags · строки 15–18

```
17 Возвращает static_cast<V>(0)
```

<a id="sym-1691869"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_4.hpp, строка 21 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V &,const boost::math::integral_constant<int,1> *)
```

Границы Ctags · строки 21–24

```
23 Возвращает static_cast<V>(a[0])
```

<a id="sym-1691870"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_4.hpp, строка 27 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,2> *)
```

Границы Ctags · строки 27–30

```
29 Возвращает static_cast<V>(a[1] * x + a[0])
```

<a id="sym-1691871"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_4.hpp, строка 33 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,3> *)
```

Границы Ctags · строки 33–36

```
35 Возвращает static_cast<V>((a[2] * x + a[1]) * x + a[0])
```

<a id="sym-1691872"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_4.hpp, строка 39 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,4> *)
```

Границы Ctags · строки 39–42

```
41 Возвращает static_cast<V>(((a[3] * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691873"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_5.hpp, строка 15 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T *,const V &,const boost::math::integral_constant<int,0> *)
```

Границы Ctags · строки 15–18

```
17 Возвращает static_cast<V>(0)
```

<a id="sym-1691874"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_5.hpp, строка 21 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V &,const boost::math::integral_constant<int,1> *)
```

Границы Ctags · строки 21–24

```
23 Возвращает static_cast<V>(a[0])
```

<a id="sym-1691875"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_5.hpp, строка 27 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,2> *)
```

Границы Ctags · строки 27–30

```
29 Возвращает static_cast<V>(a[1] * x + a[0])
```

<a id="sym-1691876"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_5.hpp, строка 33 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,3> *)
```

Границы Ctags · строки 33–36

```
35 Возвращает static_cast<V>((a[2] * x + a[1]) * x + a[0])
```

<a id="sym-1691877"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_5.hpp, строка 39 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,4> *)
```

Границы Ctags · строки 39–42

```
41 Возвращает static_cast<V>(((a[3] * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691878"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_5.hpp, строка 45 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,5> *)
```

Границы Ctags · строки 45–49

```
47 Объявляет — V x2 = x * x;
48 Возвращает static_cast<V>((a[4] * x2 + a[2]) * x2 + a[0] + (a[3] * x2 + a[1]) * x)
```

<a id="sym-1691879"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_6.hpp, строка 15 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T *,const V &,const boost::math::integral_constant<int,0> *)
```

Границы Ctags · строки 15–18

```
17 Возвращает static_cast<V>(0)
```

<a id="sym-1691880"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_6.hpp, строка 21 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V &,const boost::math::integral_constant<int,1> *)
```

Границы Ctags · строки 21–24

```
23 Возвращает static_cast<V>(a[0])
```

<a id="sym-1691881"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_6.hpp, строка 27 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,2> *)
```

Границы Ctags · строки 27–30

```
29 Возвращает static_cast<V>(a[1] * x + a[0])
```

<a id="sym-1691882"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_6.hpp, строка 33 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,3> *)
```

Границы Ctags · строки 33–36

```
35 Возвращает static_cast<V>((a[2] * x + a[1]) * x + a[0])
```

<a id="sym-1691883"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_6.hpp, строка 39 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,4> *)
```

Границы Ctags · строки 39–42

```
41 Возвращает static_cast<V>(((a[3] * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691884"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_6.hpp, строка 45 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,5> *)
```

Границы Ctags · строки 45–49

```
47 Объявляет — V x2 = x * x;
48 Возвращает static_cast<V>((a[4] * x2 + a[2]) * x2 + a[0] + (a[3] * x2 + a[1]) * x)
```

<a id="sym-1691885"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_6.hpp, строка 52 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,6> *)
```

Границы Ctags · строки 52–56

```
54 Объявляет — V x2 = x * x;
55 Возвращает static_cast<V>(((a[5] * x2 + a[3]) * x2 + a[1]) * x + (a[4] * x2 + a[2]) * x2 + a[0])
```

<a id="sym-1691886"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_7.hpp, строка 15 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T *,const V &,const boost::math::integral_constant<int,0> *)
```

Границы Ctags · строки 15–18

```
17 Возвращает static_cast<V>(0)
```

<a id="sym-1691887"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_7.hpp, строка 21 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V &,const boost::math::integral_constant<int,1> *)
```

Границы Ctags · строки 21–24

```
23 Возвращает static_cast<V>(a[0])
```

<a id="sym-1691888"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_7.hpp, строка 27 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,2> *)
```

Границы Ctags · строки 27–30

```
29 Возвращает static_cast<V>(a[1] * x + a[0])
```

<a id="sym-1691889"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_7.hpp, строка 33 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,3> *)
```

Границы Ctags · строки 33–36

```
35 Возвращает static_cast<V>((a[2] * x + a[1]) * x + a[0])
```

<a id="sym-1691890"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_7.hpp, строка 39 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,4> *)
```

Границы Ctags · строки 39–42

```
41 Возвращает static_cast<V>(((a[3] * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691891"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_7.hpp, строка 45 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,5> *)
```

Границы Ctags · строки 45–49

```
47 Объявляет — V x2 = x * x;
48 Возвращает static_cast<V>((a[4] * x2 + a[2]) * x2 + a[0] + (a[3] * x2 + a[1]) * x)
```

<a id="sym-1691892"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_7.hpp, строка 52 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,6> *)
```

Границы Ctags · строки 52–56

```
54 Объявляет — V x2 = x * x;
55 Возвращает static_cast<V>(((a[5] * x2 + a[3]) * x2 + a[1]) * x + (a[4] * x2 + a[2]) * x2 + a[0])
```

<a id="sym-1691893"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_7.hpp, строка 59 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,7> *)
```

Границы Ctags · строки 59–63

```
61 Объявляет — V x2 = x * x;
62 Возвращает static_cast<V>(((a[6] * x2 + a[4]) * x2 + a[2]) * x2 + a[0] + ((a[5] * x2 + a[3]) * x2 + a[1]) * x)
```

<a id="sym-1691894"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_8.hpp, строка 15 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T *,const V &,const boost::math::integral_constant<int,0> *)
```

Границы Ctags · строки 15–18

```
17 Возвращает static_cast<V>(0)
```

<a id="sym-1691895"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_8.hpp, строка 21 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V &,const boost::math::integral_constant<int,1> *)
```

Границы Ctags · строки 21–24

```
23 Возвращает static_cast<V>(a[0])
```

<a id="sym-1691896"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_8.hpp, строка 27 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,2> *)
```

Границы Ctags · строки 27–30

```
29 Возвращает static_cast<V>(a[1] * x + a[0])
```

<a id="sym-1691897"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_8.hpp, строка 33 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,3> *)
```

Границы Ctags · строки 33–36

```
35 Возвращает static_cast<V>((a[2] * x + a[1]) * x + a[0])
```

<a id="sym-1691898"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_8.hpp, строка 39 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,4> *)
```

Границы Ctags · строки 39–42

```
41 Возвращает static_cast<V>(((a[3] * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691899"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_8.hpp, строка 45 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,5> *)
```

Границы Ctags · строки 45–49

```
47 Объявляет — V x2 = x * x;
48 Возвращает static_cast<V>((a[4] * x2 + a[2]) * x2 + a[0] + (a[3] * x2 + a[1]) * x)
```

<a id="sym-1691900"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_8.hpp, строка 52 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,6> *)
```

Границы Ctags · строки 52–56

```
54 Объявляет — V x2 = x * x;
55 Возвращает static_cast<V>(((a[5] * x2 + a[3]) * x2 + a[1]) * x + (a[4] * x2 + a[2]) * x2 + a[0])
```

<a id="sym-1691901"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_8.hpp, строка 59 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,7> *)
```

Границы Ctags · строки 59–63

```
61 Объявляет — V x2 = x * x;
62 Возвращает static_cast<V>(((a[6] * x2 + a[4]) * x2 + a[2]) * x2 + a[0] + ((a[5] * x2 + a[3]) * x2 + a[1]) * x)
```

<a id="sym-1691902"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_8.hpp, строка 66 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,8> *)
```

Границы Ctags · строки 66–70

```
68 Объявляет — V x2 = x * x;
69 Возвращает static_cast<V>((((a[7] * x2 + a[5]) * x2 + a[3]) * x2 + a[1]) * x + ((a[6] * x2 + a[4]) * x2 + a[2]) * x2 + a[0])
```

<a id="sym-1691903"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_9.hpp, строка 15 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T *,const V &,const boost::math::integral_constant<int,0> *)
```

Границы Ctags · строки 15–18

```
17 Возвращает static_cast<V>(0)
```

<a id="sym-1691904"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_9.hpp, строка 21 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V &,const boost::math::integral_constant<int,1> *)
```

Границы Ctags · строки 21–24

```
23 Возвращает static_cast<V>(a[0])
```

<a id="sym-1691905"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_9.hpp, строка 27 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,2> *)
```

Границы Ctags · строки 27–30

```
29 Возвращает static_cast<V>(a[1] * x + a[0])
```

<a id="sym-1691906"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_9.hpp, строка 33 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,3> *)
```

Границы Ctags · строки 33–36

```
35 Возвращает static_cast<V>((a[2] * x + a[1]) * x + a[0])
```

<a id="sym-1691907"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_9.hpp, строка 39 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,4> *)
```

Границы Ctags · строки 39–42

```
41 Возвращает static_cast<V>(((a[3] * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691908"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_9.hpp, строка 45 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,5> *)
```

Границы Ctags · строки 45–49

```
47 Объявляет — V x2 = x * x;
48 Возвращает static_cast<V>((a[4] * x2 + a[2]) * x2 + a[0] + (a[3] * x2 + a[1]) * x)
```

<a id="sym-1691909"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_9.hpp, строка 52 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,6> *)
```

Границы Ctags · строки 52–56

```
54 Объявляет — V x2 = x * x;
55 Возвращает static_cast<V>(((a[5] * x2 + a[3]) * x2 + a[1]) * x + (a[4] * x2 + a[2]) * x2 + a[0])
```

<a id="sym-1691910"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_9.hpp, строка 59 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,7> *)
```

Границы Ctags · строки 59–63

```
61 Объявляет — V x2 = x * x;
62 Возвращает static_cast<V>(((a[6] * x2 + a[4]) * x2 + a[2]) * x2 + a[0] + ((a[5] * x2 + a[3]) * x2 + a[1]) * x)
```

<a id="sym-1691911"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_9.hpp, строка 66 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,8> *)
```

Границы Ctags · строки 66–70

```
68 Объявляет — V x2 = x * x;
69 Возвращает static_cast<V>((((a[7] * x2 + a[5]) * x2 + a[3]) * x2 + a[1]) * x + ((a[6] * x2 + a[4]) * x2 + a[2]) * x2 + a[0])
```

<a id="sym-1691912"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner2_9.hpp, строка 73 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,9> *)
```

Границы Ctags · строки 73–77

```
75 Объявляет — V x2 = x * x;
76 Возвращает static_cast<V>((((a[8] * x2 + a[6]) * x2 + a[4]) * x2 + a[2]) * x2 + a[0] + (((a[7] * x2 + a[5]) * x2 + a[3]) * x2 + a[1]) * x)
```

<a id="sym-1691913"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner3_10.hpp, строка 15 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T *,const V &,const boost::math::integral_constant<int,0> *)
```

Границы Ctags · строки 15–18

```
17 Возвращает static_cast<V>(0)
```

<a id="sym-1691914"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner3_10.hpp, строка 21 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V &,const boost::math::integral_constant<int,1> *)
```

Границы Ctags · строки 21–24

```
23 Возвращает static_cast<V>(a[0])
```

<a id="sym-1691915"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner3_10.hpp, строка 27 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,2> *)
```

Границы Ctags · строки 27–30

```
29 Возвращает static_cast<V>(a[1] * x + a[0])
```

<a id="sym-1691916"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner3_10.hpp, строка 33 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,3> *)
```

Границы Ctags · строки 33–36

```
35 Возвращает static_cast<V>((a[2] * x + a[1]) * x + a[0])
```

<a id="sym-1691917"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner3_10.hpp, строка 39 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,4> *)
```

Границы Ctags · строки 39–42

```
41 Возвращает static_cast<V>(((a[3] * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691918"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner3_10.hpp, строка 45 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,5> *)
```

Границы Ctags · строки 45–55

```
47 Объявляет — V x2 = x * x;
48 Объявляет — V t[2];
49 Записывает в t[0] значение static_cast<V>(a[4] * x2 + a[2])
50 Записывает в t[1] значение static_cast<V>(a[3] * x2 + a[1])
51 Обновляет t[0] операцией *= с x2
52 Обновляет t[0] операцией += с static_cast<V>(a[0])
53 Обновляет t[1] операцией *= с x
54 Возвращает t[0] + t[1]
```

<a id="sym-1691919"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner3_10.hpp, строка 58 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,6> *)
```

Границы Ctags · строки 58–70

```
60 Объявляет — V x2 = x * x;
61 Объявляет — V t[2];
62 Записывает в t[0] значение a[5] * x2 + a[3]
63 Записывает в t[1] значение a[4] * x2 + a[2]
64 Обновляет t[0] операцией *= с x2
65 Обновляет t[1] операцией *= с x2
66 Обновляет t[0] операцией += с static_cast<V>(a[1])
67 Обновляет t[1] операцией += с static_cast<V>(a[0])
68 Обновляет t[0] операцией *= с x
69 Возвращает t[0] + t[1]
```

<a id="sym-1691920"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner3_10.hpp, строка 73 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,7> *)
```

Границы Ctags · строки 73–87

```
75 Объявляет — V x2 = x * x;
76 Объявляет — V t[2];
77 Записывает в t[0] значение static_cast<V>(a[6] * x2 + a[4])
78 Записывает в t[1] значение static_cast<V>(a[5] * x2 + a[3])
79 Обновляет t[0] операцией *= с x2
80 Обновляет t[1] операцией *= с x2
81 Обновляет t[0] операцией += с static_cast<V>(a[2])
82 Обновляет t[1] операцией += с static_cast<V>(a[1])
83 Обновляет t[0] операцией *= с x2
84 Обновляет t[0] операцией += с static_cast<V>(a[0])
85 Обновляет t[1] операцией *= с x
86 Возвращает t[0] + t[1]
```

<a id="sym-1691921"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner3_10.hpp, строка 90 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,8> *)
```

Границы Ctags · строки 90–106

```
92 Объявляет — V x2 = x * x;
93 Объявляет — V t[2];
94 Записывает в t[0] значение a[7] * x2 + a[5]
95 Записывает в t[1] значение a[6] * x2 + a[4]
96 Обновляет t[0] операцией *= с x2
97 Обновляет t[1] операцией *= с x2
98 Обновляет t[0] операцией += с static_cast<V>(a[3])
99 Обновляет t[1] операцией += с static_cast<V>(a[2])
100 Обновляет t[0] операцией *= с x2
101 Обновляет t[1] операцией *= с x2
102 Обновляет t[0] операцией += с static_cast<V>(a[1])
103 Обновляет t[1] операцией += с static_cast<V>(a[0])
104 Обновляет t[0] операцией *= с x
105 Возвращает t[0] + t[1]
```

<a id="sym-1691922"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner3_10.hpp, строка 109 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,9> *)
```

Границы Ctags · строки 109–127

```
111 Объявляет — V x2 = x * x;
112 Объявляет — V t[2];
113 Записывает в t[0] значение static_cast<V>(a[8] * x2 + a[6])
114 Записывает в t[1] значение static_cast<V>(a[7] * x2 + a[5])
115 Обновляет t[0] операцией *= с x2
116 Обновляет t[1] операцией *= с x2
117 Обновляет t[0] операцией += с static_cast<V>(a[4])
118 Обновляет t[1] операцией += с static_cast<V>(a[3])
119 Обновляет t[0] операцией *= с x2
120 Обновляет t[1] операцией *= с x2
121 Обновляет t[0] операцией += с static_cast<V>(a[2])
122 Обновляет t[1] операцией += с static_cast<V>(a[1])
123 Обновляет t[0] операцией *= с x2
124 Обновляет t[0] операцией += с static_cast<V>(a[0])
125 Обновляет t[1] операцией *= с x
126 Возвращает t[0] + t[1]
```

<a id="sym-1691923"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner3_10.hpp, строка 130 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,10> *)
```

Границы Ctags · строки 130–150

```
132 Объявляет — V x2 = x * x;
133 Объявляет — V t[2];
134 Записывает в t[0] значение a[9] * x2 + a[7]
135 Записывает в t[1] значение a[8] * x2 + a[6]
136 Обновляет t[0] операцией *= с x2
137 Обновляет t[1] операцией *= с x2
138 Обновляет t[0] операцией += с static_cast<V>(a[5])
139 Обновляет t[1] операцией += с static_cast<V>(a[4])
140 Обновляет t[0] операцией *= с x2
141 Обновляет t[1] операцией *= с x2
142 Обновляет t[0] операцией += с static_cast<V>(a[3])
143 Обновляет t[1] операцией += с static_cast<V>(a[2])
144 Обновляет t[0] операцией *= с x2
145 Обновляет t[1] операцией *= с x2
146 Обновляет t[0] операцией += с static_cast<V>(a[1])
147 Обновляет t[1] операцией += с static_cast<V>(a[0])
148 Обновляет t[0] операцией *= с x
149 Возвращает t[0] + t[1]
```

<a id="sym-1691924"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner3_11.hpp, строка 15 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T *,const V &,const boost::math::integral_constant<int,0> *)
```

Границы Ctags · строки 15–18

```
17 Возвращает static_cast<V>(0)
```

<a id="sym-1691925"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner3_11.hpp, строка 21 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V &,const boost::math::integral_constant<int,1> *)
```

Границы Ctags · строки 21–24

```
23 Возвращает static_cast<V>(a[0])
```

<a id="sym-1691926"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner3_11.hpp, строка 27 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,2> *)
```

Границы Ctags · строки 27–30

```
29 Возвращает static_cast<V>(a[1] * x + a[0])
```

<a id="sym-1691927"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner3_11.hpp, строка 33 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,3> *)
```

Границы Ctags · строки 33–36

```
35 Возвращает static_cast<V>((a[2] * x + a[1]) * x + a[0])
```

<a id="sym-1691928"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner3_11.hpp, строка 39 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,4> *)
```

Границы Ctags · строки 39–42

```
41 Возвращает static_cast<V>(((a[3] * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691929"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner3_11.hpp, строка 45 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,5> *)
```

Границы Ctags · строки 45–55

```
47 Объявляет — V x2 = x * x;
48 Объявляет — V t[2];
49 Записывает в t[0] значение static_cast<V>(a[4] * x2 + a[2])
50 Записывает в t[1] значение static_cast<V>(a[3] * x2 + a[1])
51 Обновляет t[0] операцией *= с x2
52 Обновляет t[0] операцией += с static_cast<V>(a[0])
53 Обновляет t[1] операцией *= с x
54 Возвращает t[0] + t[1]
```

<a id="sym-1691930"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner3_11.hpp, строка 58 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,6> *)
```

Границы Ctags · строки 58–70

```
60 Объявляет — V x2 = x * x;
61 Объявляет — V t[2];
62 Записывает в t[0] значение a[5] * x2 + a[3]
63 Записывает в t[1] значение a[4] * x2 + a[2]
64 Обновляет t[0] операцией *= с x2
65 Обновляет t[1] операцией *= с x2
66 Обновляет t[0] операцией += с static_cast<V>(a[1])
67 Обновляет t[1] операцией += с static_cast<V>(a[0])
68 Обновляет t[0] операцией *= с x
69 Возвращает t[0] + t[1]
```

<a id="sym-1691931"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner3_11.hpp, строка 73 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,7> *)
```

Границы Ctags · строки 73–87

```
75 Объявляет — V x2 = x * x;
76 Объявляет — V t[2];
77 Записывает в t[0] значение static_cast<V>(a[6] * x2 + a[4])
78 Записывает в t[1] значение static_cast<V>(a[5] * x2 + a[3])
79 Обновляет t[0] операцией *= с x2
80 Обновляет t[1] операцией *= с x2
81 Обновляет t[0] операцией += с static_cast<V>(a[2])
82 Обновляет t[1] операцией += с static_cast<V>(a[1])
83 Обновляет t[0] операцией *= с x2
84 Обновляет t[0] операцией += с static_cast<V>(a[0])
85 Обновляет t[1] операцией *= с x
86 Возвращает t[0] + t[1]
```

<a id="sym-1691932"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner3_11.hpp, строка 90 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,8> *)
```

Границы Ctags · строки 90–106

```
92 Объявляет — V x2 = x * x;
93 Объявляет — V t[2];
94 Записывает в t[0] значение a[7] * x2 + a[5]
95 Записывает в t[1] значение a[6] * x2 + a[4]
96 Обновляет t[0] операцией *= с x2
97 Обновляет t[1] операцией *= с x2
98 Обновляет t[0] операцией += с static_cast<V>(a[3])
99 Обновляет t[1] операцией += с static_cast<V>(a[2])
100 Обновляет t[0] операцией *= с x2
101 Обновляет t[1] операцией *= с x2
102 Обновляет t[0] операцией += с static_cast<V>(a[1])
103 Обновляет t[1] операцией += с static_cast<V>(a[0])
104 Обновляет t[0] операцией *= с x
105 Возвращает t[0] + t[1]
```

<a id="sym-1691933"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner3_11.hpp, строка 109 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,9> *)
```

Границы Ctags · строки 109–127

```
111 Объявляет — V x2 = x * x;
112 Объявляет — V t[2];
113 Записывает в t[0] значение static_cast<V>(a[8] * x2 + a[6])
114 Записывает в t[1] значение static_cast<V>(a[7] * x2 + a[5])
115 Обновляет t[0] операцией *= с x2
116 Обновляет t[1] операцией *= с x2
117 Обновляет t[0] операцией += с static_cast<V>(a[4])
118 Обновляет t[1] операцией += с static_cast<V>(a[3])
119 Обновляет t[0] операцией *= с x2
120 Обновляет t[1] операцией *= с x2
121 Обновляет t[0] операцией += с static_cast<V>(a[2])
122 Обновляет t[1] операцией += с static_cast<V>(a[1])
123 Обновляет t[0] операцией *= с x2
124 Обновляет t[0] операцией += с static_cast<V>(a[0])
125 Обновляет t[1] операцией *= с x
126 Возвращает t[0] + t[1]
```

<a id="sym-1691934"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner3_11.hpp, строка 130 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,10> *)
```

Границы Ctags · строки 130–150

```
132 Объявляет — V x2 = x * x;
133 Объявляет — V t[2];
134 Записывает в t[0] значение a[9] * x2 + a[7]
135 Записывает в t[1] значение a[8] * x2 + a[6]
136 Обновляет t[0] операцией *= с x2
137 Обновляет t[1] операцией *= с x2
138 Обновляет t[0] операцией += с static_cast<V>(a[5])
139 Обновляет t[1] операцией += с static_cast<V>(a[4])
140 Обновляет t[0] операцией *= с x2
141 Обновляет t[1] операцией *= с x2
142 Обновляет t[0] операцией += с static_cast<V>(a[3])
143 Обновляет t[1] операцией += с static_cast<V>(a[2])
144 Обновляет t[0] операцией *= с x2
145 Обновляет t[1] операцией *= с x2
146 Обновляет t[0] операцией += с static_cast<V>(a[1])
147 Обновляет t[1] операцией += с static_cast<V>(a[0])
148 Обновляет t[0] операцией *= с x
149 Возвращает t[0] + t[1]
```

<a id="sym-1691935"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner3_11.hpp, строка 153 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,11> *)
```

Границы Ctags · строки 153–175

```
155 Объявляет — V x2 = x * x;
156 Объявляет — V t[2];
157 Записывает в t[0] значение static_cast<V>(a[10] * x2 + a[8])
158 Записывает в t[1] значение static_cast<V>(a[9] * x2 + a[7])
159 Обновляет t[0] операцией *= с x2
160 Обновляет t[1] операцией *= с x2
161 Обновляет t[0] операцией += с static_cast<V>(a[6])
162 Обновляет t[1] операцией += с static_cast<V>(a[5])
163 Обновляет t[0] операцией *= с x2
164 Обновляет t[1] операцией *= с x2
165 Обновляет t[0] операцией += с static_cast<V>(a[4])
166 Обновляет t[1] операцией += с static_cast<V>(a[3])
167 Обновляет t[0] операцией *= с x2
168 Обновляет t[1] операцией *= с x2
169 Обновляет t[0] операцией += с static_cast<V>(a[2])
170 Обновляет t[1] операцией += с static_cast<V>(a[1])
171 Обновляет t[0] операцией *= с x2
172 Обновляет t[0] операцией += с static_cast<V>(a[0])
173 Обновляет t[1] операцией *= с x
174 Возвращает t[0] + t[1]
```

<a id="sym-1691936"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner3_12.hpp, строка 15 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T *,const V &,const boost::math::integral_constant<int,0> *)
```

Границы Ctags · строки 15–18

```
17 Возвращает static_cast<V>(0)
```

<a id="sym-1691937"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner3_12.hpp, строка 21 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V &,const boost::math::integral_constant<int,1> *)
```

Границы Ctags · строки 21–24

```
23 Возвращает static_cast<V>(a[0])
```

<a id="sym-1691938"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner3_12.hpp, строка 27 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,2> *)
```

Границы Ctags · строки 27–30

```
29 Возвращает static_cast<V>(a[1] * x + a[0])
```

<a id="sym-1691939"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner3_12.hpp, строка 33 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,3> *)
```

Границы Ctags · строки 33–36

```
35 Возвращает static_cast<V>((a[2] * x + a[1]) * x + a[0])
```

<a id="sym-1691940"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner3_12.hpp, строка 39 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,4> *)
```

Границы Ctags · строки 39–42

```
41 Возвращает static_cast<V>(((a[3] * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691941"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner3_12.hpp, строка 45 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,5> *)
```

Границы Ctags · строки 45–55

```
47 Объявляет — V x2 = x * x;
48 Объявляет — V t[2];
49 Записывает в t[0] значение static_cast<V>(a[4] * x2 + a[2])
50 Записывает в t[1] значение static_cast<V>(a[3] * x2 + a[1])
51 Обновляет t[0] операцией *= с x2
52 Обновляет t[0] операцией += с static_cast<V>(a[0])
53 Обновляет t[1] операцией *= с x
54 Возвращает t[0] + t[1]
```

<a id="sym-1691942"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner3_12.hpp, строка 58 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,6> *)
```

Границы Ctags · строки 58–70

```
60 Объявляет — V x2 = x * x;
61 Объявляет — V t[2];
62 Записывает в t[0] значение a[5] * x2 + a[3]
63 Записывает в t[1] значение a[4] * x2 + a[2]
64 Обновляет t[0] операцией *= с x2
65 Обновляет t[1] операцией *= с x2
66 Обновляет t[0] операцией += с static_cast<V>(a[1])
67 Обновляет t[1] операцией += с static_cast<V>(a[0])
68 Обновляет t[0] операцией *= с x
69 Возвращает t[0] + t[1]
```

<a id="sym-1691943"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner3_12.hpp, строка 73 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,7> *)
```

Границы Ctags · строки 73–87

```
75 Объявляет — V x2 = x * x;
76 Объявляет — V t[2];
77 Записывает в t[0] значение static_cast<V>(a[6] * x2 + a[4])
78 Записывает в t[1] значение static_cast<V>(a[5] * x2 + a[3])
79 Обновляет t[0] операцией *= с x2
80 Обновляет t[1] операцией *= с x2
81 Обновляет t[0] операцией += с static_cast<V>(a[2])
82 Обновляет t[1] операцией += с static_cast<V>(a[1])
83 Обновляет t[0] операцией *= с x2
84 Обновляет t[0] операцией += с static_cast<V>(a[0])
85 Обновляет t[1] операцией *= с x
86 Возвращает t[0] + t[1]
```

<a id="sym-1691944"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner3_12.hpp, строка 90 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,8> *)
```

Границы Ctags · строки 90–106

```
92 Объявляет — V x2 = x * x;
93 Объявляет — V t[2];
94 Записывает в t[0] значение a[7] * x2 + a[5]
95 Записывает в t[1] значение a[6] * x2 + a[4]
96 Обновляет t[0] операцией *= с x2
97 Обновляет t[1] операцией *= с x2
98 Обновляет t[0] операцией += с static_cast<V>(a[3])
99 Обновляет t[1] операцией += с static_cast<V>(a[2])
100 Обновляет t[0] операцией *= с x2
101 Обновляет t[1] операцией *= с x2
102 Обновляет t[0] операцией += с static_cast<V>(a[1])
103 Обновляет t[1] операцией += с static_cast<V>(a[0])
104 Обновляет t[0] операцией *= с x
105 Возвращает t[0] + t[1]
```

<a id="sym-1691945"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner3_12.hpp, строка 109 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,9> *)
```

Границы Ctags · строки 109–127

```
111 Объявляет — V x2 = x * x;
112 Объявляет — V t[2];
113 Записывает в t[0] значение static_cast<V>(a[8] * x2 + a[6])
114 Записывает в t[1] значение static_cast<V>(a[7] * x2 + a[5])
115 Обновляет t[0] операцией *= с x2
116 Обновляет t[1] операцией *= с x2
117 Обновляет t[0] операцией += с static_cast<V>(a[4])
118 Обновляет t[1] операцией += с static_cast<V>(a[3])
119 Обновляет t[0] операцией *= с x2
120 Обновляет t[1] операцией *= с x2
121 Обновляет t[0] операцией += с static_cast<V>(a[2])
122 Обновляет t[1] операцией += с static_cast<V>(a[1])
123 Обновляет t[0] операцией *= с x2
124 Обновляет t[0] операцией += с static_cast<V>(a[0])
125 Обновляет t[1] операцией *= с x
126 Возвращает t[0] + t[1]
```

<a id="sym-1691946"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner3_12.hpp, строка 130 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,10> *)
```

Границы Ctags · строки 130–150

```
132 Объявляет — V x2 = x * x;
133 Объявляет — V t[2];
134 Записывает в t[0] значение a[9] * x2 + a[7]
135 Записывает в t[1] значение a[8] * x2 + a[6]
136 Обновляет t[0] операцией *= с x2
137 Обновляет t[1] операцией *= с x2
138 Обновляет t[0] операцией += с static_cast<V>(a[5])
139 Обновляет t[1] операцией += с static_cast<V>(a[4])
140 Обновляет t[0] операцией *= с x2
141 Обновляет t[1] операцией *= с x2
142 Обновляет t[0] операцией += с static_cast<V>(a[3])
143 Обновляет t[1] операцией += с static_cast<V>(a[2])
144 Обновляет t[0] операцией *= с x2
145 Обновляет t[1] операцией *= с x2
146 Обновляет t[0] операцией += с static_cast<V>(a[1])
147 Обновляет t[1] операцией += с static_cast<V>(a[0])
148 Обновляет t[0] операцией *= с x
149 Возвращает t[0] + t[1]
```

<a id="sym-1691947"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner3_12.hpp, строка 153 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,11> *)
```

Границы Ctags · строки 153–175

```
155 Объявляет — V x2 = x * x;
156 Объявляет — V t[2];
157 Записывает в t[0] значение static_cast<V>(a[10] * x2 + a[8])
158 Записывает в t[1] значение static_cast<V>(a[9] * x2 + a[7])
159 Обновляет t[0] операцией *= с x2
160 Обновляет t[1] операцией *= с x2
161 Обновляет t[0] операцией += с static_cast<V>(a[6])
162 Обновляет t[1] операцией += с static_cast<V>(a[5])
163 Обновляет t[0] операцией *= с x2
164 Обновляет t[1] операцией *= с x2
165 Обновляет t[0] операцией += с static_cast<V>(a[4])
166 Обновляет t[1] операцией += с static_cast<V>(a[3])
167 Обновляет t[0] операцией *= с x2
168 Обновляет t[1] операцией *= с x2
169 Обновляет t[0] операцией += с static_cast<V>(a[2])
170 Обновляет t[1] операцией += с static_cast<V>(a[1])
171 Обновляет t[0] операцией *= с x2
172 Обновляет t[0] операцией += с static_cast<V>(a[0])
173 Обновляет t[1] операцией *= с x
174 Возвращает t[0] + t[1]
```

<a id="sym-1691948"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner3_12.hpp, строка 178 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,12> *)
```

Границы Ctags · строки 178–202

```
180 Объявляет — V x2 = x * x;
181 Объявляет — V t[2];
182 Записывает в t[0] значение a[11] * x2 + a[9]
183 Записывает в t[1] значение a[10] * x2 + a[8]
184 Обновляет t[0] операцией *= с x2
185 Обновляет t[1] операцией *= с x2
186 Обновляет t[0] операцией += с static_cast<V>(a[7])
187 Обновляет t[1] операцией += с static_cast<V>(a[6])
188 Обновляет t[0] операцией *= с x2
189 Обновляет t[1] операцией *= с x2
190 Обновляет t[0] операцией += с static_cast<V>(a[5])
191 Обновляет t[1] операцией += с static_cast<V>(a[4])
192 Обновляет t[0] операцией *= с x2
193 Обновляет t[1] операцией *= с x2
194 Обновляет t[0] операцией += с static_cast<V>(a[3])
195 Обновляет t[1] операцией += с static_cast<V>(a[2])
196 Обновляет t[0] операцией *= с x2
197 Обновляет t[1] операцией *= с x2
198 Обновляет t[0] операцией += с static_cast<V>(a[1])
199 Обновляет t[1] операцией += с static_cast<V>(a[0])
200 Обновляет t[0] операцией *= с x
201 Возвращает t[0] + t[1]
```

<a id="sym-1691949"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner3_13.hpp, строка 15 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T *,const V &,const boost::math::integral_constant<int,0> *)
```

Границы Ctags · строки 15–18

```
17 Возвращает static_cast<V>(0)
```

<a id="sym-1691950"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner3_13.hpp, строка 21 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V &,const boost::math::integral_constant<int,1> *)
```

Границы Ctags · строки 21–24

```
23 Возвращает static_cast<V>(a[0])
```

<a id="sym-1691951"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner3_13.hpp, строка 27 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,2> *)
```

Границы Ctags · строки 27–30

```
29 Возвращает static_cast<V>(a[1] * x + a[0])
```

<a id="sym-1691952"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner3_13.hpp, строка 33 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,3> *)
```

Границы Ctags · строки 33–36

```
35 Возвращает static_cast<V>((a[2] * x + a[1]) * x + a[0])
```

<a id="sym-1691953"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner3_13.hpp, строка 39 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,4> *)
```

Границы Ctags · строки 39–42

```
41 Возвращает static_cast<V>(((a[3] * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691954"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner3_13.hpp, строка 45 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,5> *)
```

Границы Ctags · строки 45–55

```
47 Объявляет — V x2 = x * x;
48 Объявляет — V t[2];
49 Записывает в t[0] значение static_cast<V>(a[4] * x2 + a[2])
50 Записывает в t[1] значение static_cast<V>(a[3] * x2 + a[1])
51 Обновляет t[0] операцией *= с x2
52 Обновляет t[0] операцией += с static_cast<V>(a[0])
53 Обновляет t[1] операцией *= с x
54 Возвращает t[0] + t[1]
```

<a id="sym-1691955"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner3_13.hpp, строка 58 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,6> *)
```

Границы Ctags · строки 58–70

```
60 Объявляет — V x2 = x * x;
61 Объявляет — V t[2];
62 Записывает в t[0] значение a[5] * x2 + a[3]
63 Записывает в t[1] значение a[4] * x2 + a[2]
64 Обновляет t[0] операцией *= с x2
65 Обновляет t[1] операцией *= с x2
66 Обновляет t[0] операцией += с static_cast<V>(a[1])
67 Обновляет t[1] операцией += с static_cast<V>(a[0])
68 Обновляет t[0] операцией *= с x
69 Возвращает t[0] + t[1]
```

<a id="sym-1691956"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner3_13.hpp, строка 73 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,7> *)
```

Границы Ctags · строки 73–87

```
75 Объявляет — V x2 = x * x;
76 Объявляет — V t[2];
77 Записывает в t[0] значение static_cast<V>(a[6] * x2 + a[4])
78 Записывает в t[1] значение static_cast<V>(a[5] * x2 + a[3])
79 Обновляет t[0] операцией *= с x2
80 Обновляет t[1] операцией *= с x2
81 Обновляет t[0] операцией += с static_cast<V>(a[2])
82 Обновляет t[1] операцией += с static_cast<V>(a[1])
83 Обновляет t[0] операцией *= с x2
84 Обновляет t[0] операцией += с static_cast<V>(a[0])
85 Обновляет t[1] операцией *= с x
86 Возвращает t[0] + t[1]
```

<a id="sym-1691957"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner3_13.hpp, строка 90 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,8> *)
```

Границы Ctags · строки 90–106

```
92 Объявляет — V x2 = x * x;
93 Объявляет — V t[2];
94 Записывает в t[0] значение a[7] * x2 + a[5]
95 Записывает в t[1] значение a[6] * x2 + a[4]
96 Обновляет t[0] операцией *= с x2
97 Обновляет t[1] операцией *= с x2
98 Обновляет t[0] операцией += с static_cast<V>(a[3])
99 Обновляет t[1] операцией += с static_cast<V>(a[2])
100 Обновляет t[0] операцией *= с x2
101 Обновляет t[1] операцией *= с x2
102 Обновляет t[0] операцией += с static_cast<V>(a[1])
103 Обновляет t[1] операцией += с static_cast<V>(a[0])
104 Обновляет t[0] операцией *= с x
105 Возвращает t[0] + t[1]
```

<a id="sym-1691958"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner3_13.hpp, строка 109 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,9> *)
```

Границы Ctags · строки 109–127

```
111 Объявляет — V x2 = x * x;
112 Объявляет — V t[2];
113 Записывает в t[0] значение static_cast<V>(a[8] * x2 + a[6])
114 Записывает в t[1] значение static_cast<V>(a[7] * x2 + a[5])
115 Обновляет t[0] операцией *= с x2
116 Обновляет t[1] операцией *= с x2
117 Обновляет t[0] операцией += с static_cast<V>(a[4])
118 Обновляет t[1] операцией += с static_cast<V>(a[3])
119 Обновляет t[0] операцией *= с x2
120 Обновляет t[1] операцией *= с x2
121 Обновляет t[0] операцией += с static_cast<V>(a[2])
122 Обновляет t[1] операцией += с static_cast<V>(a[1])
123 Обновляет t[0] операцией *= с x2
124 Обновляет t[0] операцией += с static_cast<V>(a[0])
125 Обновляет t[1] операцией *= с x
126 Возвращает t[0] + t[1]
```

<a id="sym-1691959"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner3_13.hpp, строка 130 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,10> *)
```

Границы Ctags · строки 130–150

```
132 Объявляет — V x2 = x * x;
133 Объявляет — V t[2];
134 Записывает в t[0] значение a[9] * x2 + a[7]
135 Записывает в t[1] значение a[8] * x2 + a[6]
136 Обновляет t[0] операцией *= с x2
137 Обновляет t[1] операцией *= с x2
138 Обновляет t[0] операцией += с static_cast<V>(a[5])
139 Обновляет t[1] операцией += с static_cast<V>(a[4])
140 Обновляет t[0] операцией *= с x2
141 Обновляет t[1] операцией *= с x2
142 Обновляет t[0] операцией += с static_cast<V>(a[3])
143 Обновляет t[1] операцией += с static_cast<V>(a[2])
144 Обновляет t[0] операцией *= с x2
145 Обновляет t[1] операцией *= с x2
146 Обновляет t[0] операцией += с static_cast<V>(a[1])
147 Обновляет t[1] операцией += с static_cast<V>(a[0])
148 Обновляет t[0] операцией *= с x
149 Возвращает t[0] + t[1]
```

<a id="sym-1691960"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner3_13.hpp, строка 153 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,11> *)
```

Границы Ctags · строки 153–175

```
155 Объявляет — V x2 = x * x;
156 Объявляет — V t[2];
157 Записывает в t[0] значение static_cast<V>(a[10] * x2 + a[8])
158 Записывает в t[1] значение static_cast<V>(a[9] * x2 + a[7])
159 Обновляет t[0] операцией *= с x2
160 Обновляет t[1] операцией *= с x2
161 Обновляет t[0] операцией += с static_cast<V>(a[6])
162 Обновляет t[1] операцией += с static_cast<V>(a[5])
163 Обновляет t[0] операцией *= с x2
164 Обновляет t[1] операцией *= с x2
165 Обновляет t[0] операцией += с static_cast<V>(a[4])
166 Обновляет t[1] операцией += с static_cast<V>(a[3])
167 Обновляет t[0] операцией *= с x2
168 Обновляет t[1] операцией *= с x2
169 Обновляет t[0] операцией += с static_cast<V>(a[2])
170 Обновляет t[1] операцией += с static_cast<V>(a[1])
171 Обновляет t[0] операцией *= с x2
172 Обновляет t[0] операцией += с static_cast<V>(a[0])
173 Обновляет t[1] операцией *= с x
174 Возвращает t[0] + t[1]
```

<a id="sym-1691961"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner3_13.hpp, строка 178 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,12> *)
```

Границы Ctags · строки 178–202

```
180 Объявляет — V x2 = x * x;
181 Объявляет — V t[2];
182 Записывает в t[0] значение a[11] * x2 + a[9]
183 Записывает в t[1] значение a[10] * x2 + a[8]
184 Обновляет t[0] операцией *= с x2
185 Обновляет t[1] операцией *= с x2
186 Обновляет t[0] операцией += с static_cast<V>(a[7])
187 Обновляет t[1] операцией += с static_cast<V>(a[6])
188 Обновляет t[0] операцией *= с x2
189 Обновляет t[1] операцией *= с x2
190 Обновляет t[0] операцией += с static_cast<V>(a[5])
191 Обновляет t[1] операцией += с static_cast<V>(a[4])
192 Обновляет t[0] операцией *= с x2
193 Обновляет t[1] операцией *= с x2
194 Обновляет t[0] операцией += с static_cast<V>(a[3])
195 Обновляет t[1] операцией += с static_cast<V>(a[2])
196 Обновляет t[0] операцией *= с x2
197 Обновляет t[1] операцией *= с x2
198 Обновляет t[0] операцией += с static_cast<V>(a[1])
199 Обновляет t[1] операцией += с static_cast<V>(a[0])
200 Обновляет t[0] операцией *= с x
201 Возвращает t[0] + t[1]
```

<a id="sym-1691962"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner3_13.hpp, строка 205 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,13> *)
```

Границы Ctags · строки 205–231

```
207 Объявляет — V x2 = x * x;
208 Объявляет — V t[2];
209 Записывает в t[0] значение static_cast<V>(a[12] * x2 + a[10])
210 Записывает в t[1] значение static_cast<V>(a[11] * x2 + a[9])
211 Обновляет t[0] операцией *= с x2
212 Обновляет t[1] операцией *= с x2
213 Обновляет t[0] операцией += с static_cast<V>(a[8])
214 Обновляет t[1] операцией += с static_cast<V>(a[7])
215 Обновляет t[0] операцией *= с x2
216 Обновляет t[1] операцией *= с x2
217 Обновляет t[0] операцией += с static_cast<V>(a[6])
218 Обновляет t[1] операцией += с static_cast<V>(a[5])
219 Обновляет t[0] операцией *= с x2
220 Обновляет t[1] операцией *= с x2
221 Обновляет t[0] операцией += с static_cast<V>(a[4])
222 Обновляет t[1] операцией += с static_cast<V>(a[3])
223 Обновляет t[0] операцией *= с x2
224 Обновляет t[1] операцией *= с x2
225 Обновляет t[0] операцией += с static_cast<V>(a[2])
226 Обновляет t[1] операцией += с static_cast<V>(a[1])
227 Обновляет t[0] операцией *= с x2
228 Обновляет t[0] операцией += с static_cast<V>(a[0])
229 Обновляет t[1] операцией *= с x
230 Возвращает t[0] + t[1]
```

<a id="sym-1691963"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner3_14.hpp, строка 15 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T *,const V &,const boost::math::integral_constant<int,0> *)
```

Границы Ctags · строки 15–18

```
17 Возвращает static_cast<V>(0)
```

<a id="sym-1691964"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner3_14.hpp, строка 21 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V &,const boost::math::integral_constant<int,1> *)
```

Границы Ctags · строки 21–24

```
23 Возвращает static_cast<V>(a[0])
```

<a id="sym-1691965"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner3_14.hpp, строка 27 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,2> *)
```

Границы Ctags · строки 27–30

```
29 Возвращает static_cast<V>(a[1] * x + a[0])
```

<a id="sym-1691966"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner3_14.hpp, строка 33 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,3> *)
```

Границы Ctags · строки 33–36

```
35 Возвращает static_cast<V>((a[2] * x + a[1]) * x + a[0])
```

<a id="sym-1691967"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner3_14.hpp, строка 39 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,4> *)
```

Границы Ctags · строки 39–42

```
41 Возвращает static_cast<V>(((a[3] * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691968"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner3_14.hpp, строка 45 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,5> *)
```

Границы Ctags · строки 45–55

```
47 Объявляет — V x2 = x * x;
48 Объявляет — V t[2];
49 Записывает в t[0] значение static_cast<V>(a[4] * x2 + a[2])
50 Записывает в t[1] значение static_cast<V>(a[3] * x2 + a[1])
51 Обновляет t[0] операцией *= с x2
52 Обновляет t[0] операцией += с static_cast<V>(a[0])
53 Обновляет t[1] операцией *= с x
54 Возвращает t[0] + t[1]
```

<a id="sym-1691969"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner3_14.hpp, строка 58 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,6> *)
```

Границы Ctags · строки 58–70

```
60 Объявляет — V x2 = x * x;
61 Объявляет — V t[2];
62 Записывает в t[0] значение a[5] * x2 + a[3]
63 Записывает в t[1] значение a[4] * x2 + a[2]
64 Обновляет t[0] операцией *= с x2
65 Обновляет t[1] операцией *= с x2
66 Обновляет t[0] операцией += с static_cast<V>(a[1])
67 Обновляет t[1] операцией += с static_cast<V>(a[0])
68 Обновляет t[0] операцией *= с x
69 Возвращает t[0] + t[1]
```

<a id="sym-1691970"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner3_14.hpp, строка 73 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,7> *)
```

Границы Ctags · строки 73–87

```
75 Объявляет — V x2 = x * x;
76 Объявляет — V t[2];
77 Записывает в t[0] значение static_cast<V>(a[6] * x2 + a[4])
78 Записывает в t[1] значение static_cast<V>(a[5] * x2 + a[3])
79 Обновляет t[0] операцией *= с x2
80 Обновляет t[1] операцией *= с x2
81 Обновляет t[0] операцией += с static_cast<V>(a[2])
82 Обновляет t[1] операцией += с static_cast<V>(a[1])
83 Обновляет t[0] операцией *= с x2
84 Обновляет t[0] операцией += с static_cast<V>(a[0])
85 Обновляет t[1] операцией *= с x
86 Возвращает t[0] + t[1]
```

<a id="sym-1691971"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner3_14.hpp, строка 90 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,8> *)
```

Границы Ctags · строки 90–106

```
92 Объявляет — V x2 = x * x;
93 Объявляет — V t[2];
94 Записывает в t[0] значение a[7] * x2 + a[5]
95 Записывает в t[1] значение a[6] * x2 + a[4]
96 Обновляет t[0] операцией *= с x2
97 Обновляет t[1] операцией *= с x2
98 Обновляет t[0] операцией += с static_cast<V>(a[3])
99 Обновляет t[1] операцией += с static_cast<V>(a[2])
100 Обновляет t[0] операцией *= с x2
101 Обновляет t[1] операцией *= с x2
102 Обновляет t[0] операцией += с static_cast<V>(a[1])
103 Обновляет t[1] операцией += с static_cast<V>(a[0])
104 Обновляет t[0] операцией *= с x
105 Возвращает t[0] + t[1]
```

<a id="sym-1691972"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner3_14.hpp, строка 109 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,9> *)
```

Границы Ctags · строки 109–127

```
111 Объявляет — V x2 = x * x;
112 Объявляет — V t[2];
113 Записывает в t[0] значение static_cast<V>(a[8] * x2 + a[6])
114 Записывает в t[1] значение static_cast<V>(a[7] * x2 + a[5])
115 Обновляет t[0] операцией *= с x2
116 Обновляет t[1] операцией *= с x2
117 Обновляет t[0] операцией += с static_cast<V>(a[4])
118 Обновляет t[1] операцией += с static_cast<V>(a[3])
119 Обновляет t[0] операцией *= с x2
120 Обновляет t[1] операцией *= с x2
121 Обновляет t[0] операцией += с static_cast<V>(a[2])
122 Обновляет t[1] операцией += с static_cast<V>(a[1])
123 Обновляет t[0] операцией *= с x2
124 Обновляет t[0] операцией += с static_cast<V>(a[0])
125 Обновляет t[1] операцией *= с x
126 Возвращает t[0] + t[1]
```

<a id="sym-1691973"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner3_14.hpp, строка 130 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,10> *)
```

Границы Ctags · строки 130–150

```
132 Объявляет — V x2 = x * x;
133 Объявляет — V t[2];
134 Записывает в t[0] значение a[9] * x2 + a[7]
135 Записывает в t[1] значение a[8] * x2 + a[6]
136 Обновляет t[0] операцией *= с x2
137 Обновляет t[1] операцией *= с x2
138 Обновляет t[0] операцией += с static_cast<V>(a[5])
139 Обновляет t[1] операцией += с static_cast<V>(a[4])
140 Обновляет t[0] операцией *= с x2
141 Обновляет t[1] операцией *= с x2
142 Обновляет t[0] операцией += с static_cast<V>(a[3])
143 Обновляет t[1] операцией += с static_cast<V>(a[2])
144 Обновляет t[0] операцией *= с x2
145 Обновляет t[1] операцией *= с x2
146 Обновляет t[0] операцией += с static_cast<V>(a[1])
147 Обновляет t[1] операцией += с static_cast<V>(a[0])
148 Обновляет t[0] операцией *= с x
149 Возвращает t[0] + t[1]
```

<a id="sym-1691974"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner3_14.hpp, строка 153 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,11> *)
```

Границы Ctags · строки 153–175

```
155 Объявляет — V x2 = x * x;
156 Объявляет — V t[2];
157 Записывает в t[0] значение static_cast<V>(a[10] * x2 + a[8])
158 Записывает в t[1] значение static_cast<V>(a[9] * x2 + a[7])
159 Обновляет t[0] операцией *= с x2
160 Обновляет t[1] операцией *= с x2
161 Обновляет t[0] операцией += с static_cast<V>(a[6])
162 Обновляет t[1] операцией += с static_cast<V>(a[5])
163 Обновляет t[0] операцией *= с x2
164 Обновляет t[1] операцией *= с x2
165 Обновляет t[0] операцией += с static_cast<V>(a[4])
166 Обновляет t[1] операцией += с static_cast<V>(a[3])
167 Обновляет t[0] операцией *= с x2
168 Обновляет t[1] операцией *= с x2
169 Обновляет t[0] операцией += с static_cast<V>(a[2])
170 Обновляет t[1] операцией += с static_cast<V>(a[1])
171 Обновляет t[0] операцией *= с x2
172 Обновляет t[0] операцией += с static_cast<V>(a[0])
173 Обновляет t[1] операцией *= с x
174 Возвращает t[0] + t[1]
```

<a id="sym-1691975"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner3_14.hpp, строка 178 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,12> *)
```

Границы Ctags · строки 178–202

```
180 Объявляет — V x2 = x * x;
181 Объявляет — V t[2];
182 Записывает в t[0] значение a[11] * x2 + a[9]
183 Записывает в t[1] значение a[10] * x2 + a[8]
184 Обновляет t[0] операцией *= с x2
185 Обновляет t[1] операцией *= с x2
186 Обновляет t[0] операцией += с static_cast<V>(a[7])
187 Обновляет t[1] операцией += с static_cast<V>(a[6])
188 Обновляет t[0] операцией *= с x2
189 Обновляет t[1] операцией *= с x2
190 Обновляет t[0] операцией += с static_cast<V>(a[5])
191 Обновляет t[1] операцией += с static_cast<V>(a[4])
192 Обновляет t[0] операцией *= с x2
193 Обновляет t[1] операцией *= с x2
194 Обновляет t[0] операцией += с static_cast<V>(a[3])
195 Обновляет t[1] операцией += с static_cast<V>(a[2])
196 Обновляет t[0] операцией *= с x2
197 Обновляет t[1] операцией *= с x2
198 Обновляет t[0] операцией += с static_cast<V>(a[1])
199 Обновляет t[1] операцией += с static_cast<V>(a[0])
200 Обновляет t[0] операцией *= с x
201 Возвращает t[0] + t[1]
```

<a id="sym-1691976"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner3_14.hpp, строка 205 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,13> *)
```

Границы Ctags · строки 205–231

```
207 Объявляет — V x2 = x * x;
208 Объявляет — V t[2];
209 Записывает в t[0] значение static_cast<V>(a[12] * x2 + a[10])
210 Записывает в t[1] значение static_cast<V>(a[11] * x2 + a[9])
211 Обновляет t[0] операцией *= с x2
212 Обновляет t[1] операцией *= с x2
213 Обновляет t[0] операцией += с static_cast<V>(a[8])
214 Обновляет t[1] операцией += с static_cast<V>(a[7])
215 Обновляет t[0] операцией *= с x2
216 Обновляет t[1] операцией *= с x2
217 Обновляет t[0] операцией += с static_cast<V>(a[6])
218 Обновляет t[1] операцией += с static_cast<V>(a[5])
219 Обновляет t[0] операцией *= с x2
220 Обновляет t[1] операцией *= с x2
221 Обновляет t[0] операцией += с static_cast<V>(a[4])
222 Обновляет t[1] операцией += с static_cast<V>(a[3])
223 Обновляет t[0] операцией *= с x2
224 Обновляет t[1] операцией *= с x2
225 Обновляет t[0] операцией += с static_cast<V>(a[2])
226 Обновляет t[1] операцией += с static_cast<V>(a[1])
227 Обновляет t[0] операцией *= с x2
228 Обновляет t[0] операцией += с static_cast<V>(a[0])
229 Обновляет t[1] операцией *= с x
230 Возвращает t[0] + t[1]
```

<a id="sym-1691977"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner3_14.hpp, строка 234 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,14> *)
```

Границы Ctags · строки 234–262

```
236 Объявляет — V x2 = x * x;
237 Объявляет — V t[2];
238 Записывает в t[0] значение a[13] * x2 + a[11]
239 Записывает в t[1] значение a[12] * x2 + a[10]
240 Обновляет t[0] операцией *= с x2
241 Обновляет t[1] операцией *= с x2
242 Обновляет t[0] операцией += с static_cast<V>(a[9])
243 Обновляет t[1] операцией += с static_cast<V>(a[8])
244 Обновляет t[0] операцией *= с x2
245 Обновляет t[1] операцией *= с x2
246 Обновляет t[0] операцией += с static_cast<V>(a[7])
247 Обновляет t[1] операцией += с static_cast<V>(a[6])
248 Обновляет t[0] операцией *= с x2
249 Обновляет t[1] операцией *= с x2
250 Обновляет t[0] операцией += с static_cast<V>(a[5])
251 Обновляет t[1] операцией += с static_cast<V>(a[4])
252 Обновляет t[0] операцией *= с x2
253 Обновляет t[1] операцией *= с x2
254 Обновляет t[0] операцией += с static_cast<V>(a[3])
255 Обновляет t[1] операцией += с static_cast<V>(a[2])
256 Обновляет t[0] операцией *= с x2
257 Обновляет t[1] операцией *= с x2
258 Обновляет t[0] операцией += с static_cast<V>(a[1])
259 Обновляет t[1] операцией += с static_cast<V>(a[0])
260 Обновляет t[0] операцией *= с x
261 Возвращает t[0] + t[1]
```

<a id="sym-1691978"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner3_15.hpp, строка 15 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T *,const V &,const boost::math::integral_constant<int,0> *)
```

Границы Ctags · строки 15–18

```
17 Возвращает static_cast<V>(0)
```

<a id="sym-1691979"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner3_15.hpp, строка 21 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V &,const boost::math::integral_constant<int,1> *)
```

Границы Ctags · строки 21–24

```
23 Возвращает static_cast<V>(a[0])
```

<a id="sym-1691980"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner3_15.hpp, строка 27 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,2> *)
```

Границы Ctags · строки 27–30

```
29 Возвращает static_cast<V>(a[1] * x + a[0])
```

<a id="sym-1691981"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner3_15.hpp, строка 33 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,3> *)
```

Границы Ctags · строки 33–36

```
35 Возвращает static_cast<V>((a[2] * x + a[1]) * x + a[0])
```

<a id="sym-1691982"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner3_15.hpp, строка 39 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,4> *)
```

Границы Ctags · строки 39–42

```
41 Возвращает static_cast<V>(((a[3] * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691983"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner3_15.hpp, строка 45 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,5> *)
```

Границы Ctags · строки 45–55

```
47 Объявляет — V x2 = x * x;
48 Объявляет — V t[2];
49 Записывает в t[0] значение static_cast<V>(a[4] * x2 + a[2])
50 Записывает в t[1] значение static_cast<V>(a[3] * x2 + a[1])
51 Обновляет t[0] операцией *= с x2
52 Обновляет t[0] операцией += с static_cast<V>(a[0])
53 Обновляет t[1] операцией *= с x
54 Возвращает t[0] + t[1]
```

<a id="sym-1691984"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner3_15.hpp, строка 58 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,6> *)
```

Границы Ctags · строки 58–70

```
60 Объявляет — V x2 = x * x;
61 Объявляет — V t[2];
62 Записывает в t[0] значение a[5] * x2 + a[3]
63 Записывает в t[1] значение a[4] * x2 + a[2]
64 Обновляет t[0] операцией *= с x2
65 Обновляет t[1] операцией *= с x2
66 Обновляет t[0] операцией += с static_cast<V>(a[1])
67 Обновляет t[1] операцией += с static_cast<V>(a[0])
68 Обновляет t[0] операцией *= с x
69 Возвращает t[0] + t[1]
```

<a id="sym-1691985"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner3_15.hpp, строка 73 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,7> *)
```

Границы Ctags · строки 73–87

```
75 Объявляет — V x2 = x * x;
76 Объявляет — V t[2];
77 Записывает в t[0] значение static_cast<V>(a[6] * x2 + a[4])
78 Записывает в t[1] значение static_cast<V>(a[5] * x2 + a[3])
79 Обновляет t[0] операцией *= с x2
80 Обновляет t[1] операцией *= с x2
81 Обновляет t[0] операцией += с static_cast<V>(a[2])
82 Обновляет t[1] операцией += с static_cast<V>(a[1])
83 Обновляет t[0] операцией *= с x2
84 Обновляет t[0] операцией += с static_cast<V>(a[0])
85 Обновляет t[1] операцией *= с x
86 Возвращает t[0] + t[1]
```

<a id="sym-1691986"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner3_15.hpp, строка 90 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,8> *)
```

Границы Ctags · строки 90–106

```
92 Объявляет — V x2 = x * x;
93 Объявляет — V t[2];
94 Записывает в t[0] значение a[7] * x2 + a[5]
95 Записывает в t[1] значение a[6] * x2 + a[4]
96 Обновляет t[0] операцией *= с x2
97 Обновляет t[1] операцией *= с x2
98 Обновляет t[0] операцией += с static_cast<V>(a[3])
99 Обновляет t[1] операцией += с static_cast<V>(a[2])
100 Обновляет t[0] операцией *= с x2
101 Обновляет t[1] операцией *= с x2
102 Обновляет t[0] операцией += с static_cast<V>(a[1])
103 Обновляет t[1] операцией += с static_cast<V>(a[0])
104 Обновляет t[0] операцией *= с x
105 Возвращает t[0] + t[1]
```

<a id="sym-1691987"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner3_15.hpp, строка 109 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,9> *)
```

Границы Ctags · строки 109–127

```
111 Объявляет — V x2 = x * x;
112 Объявляет — V t[2];
113 Записывает в t[0] значение static_cast<V>(a[8] * x2 + a[6])
114 Записывает в t[1] значение static_cast<V>(a[7] * x2 + a[5])
115 Обновляет t[0] операцией *= с x2
116 Обновляет t[1] операцией *= с x2
117 Обновляет t[0] операцией += с static_cast<V>(a[4])
118 Обновляет t[1] операцией += с static_cast<V>(a[3])
119 Обновляет t[0] операцией *= с x2
120 Обновляет t[1] операцией *= с x2
121 Обновляет t[0] операцией += с static_cast<V>(a[2])
122 Обновляет t[1] операцией += с static_cast<V>(a[1])
123 Обновляет t[0] операцией *= с x2
124 Обновляет t[0] операцией += с static_cast<V>(a[0])
125 Обновляет t[1] операцией *= с x
126 Возвращает t[0] + t[1]
```

<a id="sym-1691988"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner3_15.hpp, строка 130 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,10> *)
```

Границы Ctags · строки 130–150

```
132 Объявляет — V x2 = x * x;
133 Объявляет — V t[2];
134 Записывает в t[0] значение a[9] * x2 + a[7]
135 Записывает в t[1] значение a[8] * x2 + a[6]
136 Обновляет t[0] операцией *= с x2
137 Обновляет t[1] операцией *= с x2
138 Обновляет t[0] операцией += с static_cast<V>(a[5])
139 Обновляет t[1] операцией += с static_cast<V>(a[4])
140 Обновляет t[0] операцией *= с x2
141 Обновляет t[1] операцией *= с x2
142 Обновляет t[0] операцией += с static_cast<V>(a[3])
143 Обновляет t[1] операцией += с static_cast<V>(a[2])
144 Обновляет t[0] операцией *= с x2
145 Обновляет t[1] операцией *= с x2
146 Обновляет t[0] операцией += с static_cast<V>(a[1])
147 Обновляет t[1] операцией += с static_cast<V>(a[0])
148 Обновляет t[0] операцией *= с x
149 Возвращает t[0] + t[1]
```

<a id="sym-1691989"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner3_15.hpp, строка 153 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,11> *)
```

Границы Ctags · строки 153–175

```
155 Объявляет — V x2 = x * x;
156 Объявляет — V t[2];
157 Записывает в t[0] значение static_cast<V>(a[10] * x2 + a[8])
158 Записывает в t[1] значение static_cast<V>(a[9] * x2 + a[7])
159 Обновляет t[0] операцией *= с x2
160 Обновляет t[1] операцией *= с x2
161 Обновляет t[0] операцией += с static_cast<V>(a[6])
162 Обновляет t[1] операцией += с static_cast<V>(a[5])
163 Обновляет t[0] операцией *= с x2
164 Обновляет t[1] операцией *= с x2
165 Обновляет t[0] операцией += с static_cast<V>(a[4])
166 Обновляет t[1] операцией += с static_cast<V>(a[3])
167 Обновляет t[0] операцией *= с x2
168 Обновляет t[1] операцией *= с x2
169 Обновляет t[0] операцией += с static_cast<V>(a[2])
170 Обновляет t[1] операцией += с static_cast<V>(a[1])
171 Обновляет t[0] операцией *= с x2
172 Обновляет t[0] операцией += с static_cast<V>(a[0])
173 Обновляет t[1] операцией *= с x
174 Возвращает t[0] + t[1]
```

<a id="sym-1691990"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner3_15.hpp, строка 178 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,12> *)
```

Границы Ctags · строки 178–202

```
180 Объявляет — V x2 = x * x;
181 Объявляет — V t[2];
182 Записывает в t[0] значение a[11] * x2 + a[9]
183 Записывает в t[1] значение a[10] * x2 + a[8]
184 Обновляет t[0] операцией *= с x2
185 Обновляет t[1] операцией *= с x2
186 Обновляет t[0] операцией += с static_cast<V>(a[7])
187 Обновляет t[1] операцией += с static_cast<V>(a[6])
188 Обновляет t[0] операцией *= с x2
189 Обновляет t[1] операцией *= с x2
190 Обновляет t[0] операцией += с static_cast<V>(a[5])
191 Обновляет t[1] операцией += с static_cast<V>(a[4])
192 Обновляет t[0] операцией *= с x2
193 Обновляет t[1] операцией *= с x2
194 Обновляет t[0] операцией += с static_cast<V>(a[3])
195 Обновляет t[1] операцией += с static_cast<V>(a[2])
196 Обновляет t[0] операцией *= с x2
197 Обновляет t[1] операцией *= с x2
198 Обновляет t[0] операцией += с static_cast<V>(a[1])
199 Обновляет t[1] операцией += с static_cast<V>(a[0])
200 Обновляет t[0] операцией *= с x
201 Возвращает t[0] + t[1]
```

<a id="sym-1691991"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner3_15.hpp, строка 205 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,13> *)
```

Границы Ctags · строки 205–231

```
207 Объявляет — V x2 = x * x;
208 Объявляет — V t[2];
209 Записывает в t[0] значение static_cast<V>(a[12] * x2 + a[10])
210 Записывает в t[1] значение static_cast<V>(a[11] * x2 + a[9])
211 Обновляет t[0] операцией *= с x2
212 Обновляет t[1] операцией *= с x2
213 Обновляет t[0] операцией += с static_cast<V>(a[8])
214 Обновляет t[1] операцией += с static_cast<V>(a[7])
215 Обновляет t[0] операцией *= с x2
216 Обновляет t[1] операцией *= с x2
217 Обновляет t[0] операцией += с static_cast<V>(a[6])
218 Обновляет t[1] операцией += с static_cast<V>(a[5])
219 Обновляет t[0] операцией *= с x2
220 Обновляет t[1] операцией *= с x2
221 Обновляет t[0] операцией += с static_cast<V>(a[4])
222 Обновляет t[1] операцией += с static_cast<V>(a[3])
223 Обновляет t[0] операцией *= с x2
224 Обновляет t[1] операцией *= с x2
225 Обновляет t[0] операцией += с static_cast<V>(a[2])
226 Обновляет t[1] операцией += с static_cast<V>(a[1])
227 Обновляет t[0] операцией *= с x2
228 Обновляет t[0] операцией += с static_cast<V>(a[0])
229 Обновляет t[1] операцией *= с x
230 Возвращает t[0] + t[1]
```

<a id="sym-1691992"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner3_15.hpp, строка 234 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,14> *)
```

Границы Ctags · строки 234–262

```
236 Объявляет — V x2 = x * x;
237 Объявляет — V t[2];
238 Записывает в t[0] значение a[13] * x2 + a[11]
239 Записывает в t[1] значение a[12] * x2 + a[10]
240 Обновляет t[0] операцией *= с x2
241 Обновляет t[1] операцией *= с x2
242 Обновляет t[0] операцией += с static_cast<V>(a[9])
243 Обновляет t[1] операцией += с static_cast<V>(a[8])
244 Обновляет t[0] операцией *= с x2
245 Обновляет t[1] операцией *= с x2
246 Обновляет t[0] операцией += с static_cast<V>(a[7])
247 Обновляет t[1] операцией += с static_cast<V>(a[6])
248 Обновляет t[0] операцией *= с x2
249 Обновляет t[1] операцией *= с x2
250 Обновляет t[0] операцией += с static_cast<V>(a[5])
251 Обновляет t[1] операцией += с static_cast<V>(a[4])
252 Обновляет t[0] операцией *= с x2
253 Обновляет t[1] операцией *= с x2
254 Обновляет t[0] операцией += с static_cast<V>(a[3])
255 Обновляет t[1] операцией += с static_cast<V>(a[2])
256 Обновляет t[0] операцией *= с x2
257 Обновляет t[1] операцией *= с x2
258 Обновляет t[0] операцией += с static_cast<V>(a[1])
259 Обновляет t[1] операцией += с static_cast<V>(a[0])
260 Обновляет t[0] операцией *= с x
261 Возвращает t[0] + t[1]
```

<a id="sym-1691993"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner3_15.hpp, строка 265 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,15> *)
```

Границы Ctags · строки 265–295

```
267 Объявляет — V x2 = x * x;
268 Объявляет — V t[2];
269 Записывает в t[0] значение static_cast<V>(a[14] * x2 + a[12])
270 Записывает в t[1] значение static_cast<V>(a[13] * x2 + a[11])
271 Обновляет t[0] операцией *= с x2
272 Обновляет t[1] операцией *= с x2
273 Обновляет t[0] операцией += с static_cast<V>(a[10])
274 Обновляет t[1] операцией += с static_cast<V>(a[9])
275 Обновляет t[0] операцией *= с x2
276 Обновляет t[1] операцией *= с x2
277 Обновляет t[0] операцией += с static_cast<V>(a[8])
278 Обновляет t[1] операцией += с static_cast<V>(a[7])
279 Обновляет t[0] операцией *= с x2
280 Обновляет t[1] операцией *= с x2
281 Обновляет t[0] операцией += с static_cast<V>(a[6])
282 Обновляет t[1] операцией += с static_cast<V>(a[5])
283 Обновляет t[0] операцией *= с x2
284 Обновляет t[1] операцией *= с x2
285 Обновляет t[0] операцией += с static_cast<V>(a[4])
286 Обновляет t[1] операцией += с static_cast<V>(a[3])
287 Обновляет t[0] операцией *= с x2
288 Обновляет t[1] операцией *= с x2
289 Обновляет t[0] операцией += с static_cast<V>(a[2])
290 Обновляет t[1] операцией += с static_cast<V>(a[1])
291 Обновляет t[0] операцией *= с x2
292 Обновляет t[0] операцией += с static_cast<V>(a[0])
293 Обновляет t[1] операцией *= с x
294 Возвращает t[0] + t[1]
```

<a id="sym-1691994"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner3_16.hpp, строка 15 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T *,const V &,const boost::math::integral_constant<int,0> *)
```

Границы Ctags · строки 15–18

```
17 Возвращает static_cast<V>(0)
```

<a id="sym-1691995"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner3_16.hpp, строка 21 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V &,const boost::math::integral_constant<int,1> *)
```

Границы Ctags · строки 21–24

```
23 Возвращает static_cast<V>(a[0])
```

<a id="sym-1691996"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner3_16.hpp, строка 27 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,2> *)
```

Границы Ctags · строки 27–30

```
29 Возвращает static_cast<V>(a[1] * x + a[0])
```

<a id="sym-1691997"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner3_16.hpp, строка 33 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,3> *)
```

Границы Ctags · строки 33–36

```
35 Возвращает static_cast<V>((a[2] * x + a[1]) * x + a[0])
```

<a id="sym-1691998"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner3_16.hpp, строка 39 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,4> *)
```

Границы Ctags · строки 39–42

```
41 Возвращает static_cast<V>(((a[3] * x + a[2]) * x + a[1]) * x + a[0])
```

<a id="sym-1691999"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner3_16.hpp, строка 45 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,5> *)
```

Границы Ctags · строки 45–55

```
47 Объявляет — V x2 = x * x;
48 Объявляет — V t[2];
49 Записывает в t[0] значение static_cast<V>(a[4] * x2 + a[2])
50 Записывает в t[1] значение static_cast<V>(a[3] * x2 + a[1])
51 Обновляет t[0] операцией *= с x2
52 Обновляет t[0] операцией += с static_cast<V>(a[0])
53 Обновляет t[1] операцией *= с x
54 Возвращает t[0] + t[1]
```

<a id="sym-1692000"></a>

## boost::math::tools::detail::evaluate_polynomial_c_imp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/math/tools/detail/polynomial_horner3_16.hpp, строка 58 · function

```
BOOST_MATH_GPU_ENABLED V boost::math::tools::detail::evaluate_polynomial_c_imp(const T * a,const V & x,const boost::math::integral_constant<int,6> *)
```

Границы Ctags · строки 58–70

```
60 Объявляет — V x2 = x * x;
61 Объявляет — V t[2];
62 Записывает в t[0] значение a[5] * x2 + a[3]
63 Записывает в t[1] значение a[4] * x2 + a[2]
64 Обновляет t[0] операцией *= с x2
65 Обновляет t[1] операцией *= с x2
66 Обновляет t[0] операцией += с static_cast<V>(a[1])
67 Обновляет t[1] операцией += с static_cast<V>(a[0])
68 Обновляет t[0] операцией *= с x
69 Возвращает t[0] + t[1]
```

