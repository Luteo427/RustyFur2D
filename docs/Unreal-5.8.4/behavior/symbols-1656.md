# Записи 1655001–1656000

[По модулям](README.md) · [Предыдущий том](symbols-1655.md) · [Следующий том](symbols-1657.md)

<a id="sym-1655001"></a>

## boost::geometry::srs::detail::nadgrids::nadgrids

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/par_data.hpp, строка 49 · function

```
boost::geometry::srs::detail::nadgrids::nadgrids(std::string const & g0,std::string const & g1)
```

AST · строки 49–54

```
50 Инициализирует — : base_t(2)
52 Объявляет — base_t& d = *this;
53 Записывает в d[0] значение g0
53 Записывает в d[1] значение g1
```

<a id="sym-1655002"></a>

## boost::geometry::srs::detail::nadgrids::nadgrids

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/par_data.hpp, строка 55 · function

```
boost::geometry::srs::detail::nadgrids::nadgrids(std::string const & g0,std::string const & g1,std::string const & g2)
```

AST · строки 55–60

```
56 Инициализирует — : base_t(3)
58 Объявляет — base_t& d = *this;
59 Записывает в d[0] значение g0
59 Записывает в d[1] значение g1
59 Записывает в d[2] значение g2
```

<a id="sym-1655003"></a>

## boost::geometry::srs::detail::nadgrids::nadgrids

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/par_data.hpp, строка 61 · function

```
boost::geometry::srs::detail::nadgrids::nadgrids(std::string const & g0,std::string const & g1,std::string const & g2,std::string const & g3)
```

AST · строки 61–66

```
62 Инициализирует — : base_t(4)
64 Объявляет — base_t& d = *this;
65 Записывает в d[0] значение g0
65 Записывает в d[1] значение g1
65 Записывает в d[2] значение g2
65 Записывает в d[3] значение g3
```

<a id="sym-1655004"></a>

## boost::geometry::srs::detail::nadgrids::nadgrids

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/par_data.hpp, строка 67 · function

```
boost::geometry::srs::detail::nadgrids::nadgrids(std::string const & g0,std::string const & g1,std::string const & g2,std::string const & g3,std::string const & g4)
```

AST · строки 67–72

```
68 Инициализирует — : base_t(5)
70 Объявляет — base_t& d = *this;
71 Записывает в d[0] значение g0
71 Записывает в d[1] значение g1
71 Записывает в d[2] значение g2
71 Записывает в d[3] значение g3
71 Записывает в d[4] значение g4
```

<a id="sym-1655005"></a>

## boost::geometry::srs::detail::towgs84::towgs84

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/par_data.hpp, строка 87 · function

```
boost::geometry::srs::detail::towgs84::towgs84()
```

AST · строки 87–91

```
88 Инициализирует — : m_size(0)
90 Вызывает std::fill(m_data, m_data + 7, T(0))
```

<a id="sym-1655006"></a>

## boost::geometry::srs::detail::towgs84::towgs84

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/par_data.hpp, строка 94 · function

```
boost::geometry::srs::detail::towgs84::towgs84(It first,It last)
```

Передаёт управление assign с аргументами first, last. Сам вызов записан как отдельная инструкция.

AST · строки 94–97

```
96 Вызывает assign(first, last)
```

<a id="sym-1655007"></a>

## boost::geometry::srs::detail::towgs84::towgs84

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/par_data.hpp, строка 99 · function

```
boost::geometry::srs::detail::towgs84::towgs84(std::initializer_list<T> l)
```

AST · строки 99–102

```
101 Вызывает assign(l.begin(), l.end())
```

<a id="sym-1655008"></a>

## boost::geometry::srs::detail::towgs84::towgs84

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/par_data.hpp, строка 104 · function

```
boost::geometry::srs::detail::towgs84::towgs84(T const & v0,T const & v1,T const & v2)
```

AST · строки 104–110

```
105 Инициализирует — : m_size(3)
107 Записывает в m_data[0] значение v0
108 Записывает в m_data[1] значение v1
109 Записывает в m_data[2] значение v2
```

<a id="sym-1655009"></a>

## boost::geometry::srs::detail::towgs84::towgs84

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/par_data.hpp, строка 112 · function

```
boost::geometry::srs::detail::towgs84::towgs84(T const & v0,T const & v1,T const & v2,T const & v3,T const & v4,T const & v5,T const & v6)
```

AST · строки 112–122

```
113 Инициализирует — : m_size(7)
115 Записывает в m_data[0] значение v0
116 Записывает в m_data[1] значение v1
117 Записывает в m_data[2] значение v2
118 Записывает в m_data[3] значение v3
119 Записывает в m_data[4] значение v4
120 Записывает в m_data[5] значение v5
121 Записывает в m_data[6] значение v6
```

<a id="sym-1655010"></a>

## boost::geometry::srs::detail::towgs84::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/par_data.hpp, строка 124 · function

```
void boost::geometry::srs::detail::towgs84::push_back(T const & v)
```

AST · строки 124–129

```
126 Вызывает BOOST_GEOMETRY_ASSERT(m_size < static_capacity)
127 Записывает в m_data[m_size] значение v
128 Операция — ++m_size
```

<a id="sym-1655011"></a>

## boost::geometry::srs::detail::towgs84::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/par_data.hpp, строка 132 · function

```
void boost::geometry::srs::detail::towgs84::assign(It first,It last)
```

AST · строки 132–136

```
134 Цикл — for (m_size = 0 ; first != last && m_size < 7 ; ++first, ++m_size)
135   Записывает в m_data[m_size] значение *first
```

<a id="sym-1655012"></a>

## boost::geometry::srs::detail::towgs84::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/par_data.hpp, строка 138 · function

```
void boost::geometry::srs::detail::towgs84::assign(std::initializer_list<T> l)
```

AST · строки 138–141

```
140 Вызывает assign(l.begin(), l.end())
```

<a id="sym-1655013"></a>

## boost::geometry::srs::detail::towgs84::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/par_data.hpp, строка 143 · function

```
const_reference boost::geometry::srs::detail::towgs84::operator [](size_type i) const
```

AST · строки 143–147

```
145 Вызывает BOOST_GEOMETRY_ASSERT(i < m_size)
146 Возвращает m_data[i]
```

<a id="sym-1655014"></a>

## boost::geometry::srs::detail::towgs84::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/par_data.hpp, строка 149 · function

```
reference boost::geometry::srs::detail::towgs84::operator [](size_type i)
```

AST · строки 149–153

```
151 Вызывает BOOST_GEOMETRY_ASSERT(i < m_size)
152 Возвращает m_data[i]
```

<a id="sym-1655015"></a>

## boost::geometry::srs::detail::towgs84::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/par_data.hpp, строка 155 · function

```
size_type boost::geometry::srs::detail::towgs84::size() const
```

AST · строки 155–158

```
157 Возвращает m_size
```

<a id="sym-1655016"></a>

## boost::geometry::srs::detail::towgs84::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/par_data.hpp, строка 160 · function

```
bool boost::geometry::srs::detail::towgs84::empty() const
```

Результат определяет оператор == для левого операнда m_size и правого операнда 0.

AST · строки 160–163

```
162 Возвращает m_size == 0
```

<a id="sym-1655017"></a>

## boost::geometry::srs::detail::towgs84::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/par_data.hpp, строка 165 · function

```
void boost::geometry::srs::detail::towgs84::clear()
```

Выполняет присваивание m_size из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 165–168

```
167 Записывает в m_size значение 0
```

<a id="sym-1655018"></a>

## boost::geometry::srs::detail::towgs84::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/par_data.hpp, строка 170 · function

```
iterator boost::geometry::srs::detail::towgs84::begin()
```

AST · строки 170–170

```
170 Возвращает m_data
```

<a id="sym-1655019"></a>

## boost::geometry::srs::detail::towgs84::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/par_data.hpp, строка 171 · function

```
iterator boost::geometry::srs::detail::towgs84::end()
```

AST · строки 171–171

```
171 Возвращает m_data + m_size
```

<a id="sym-1655020"></a>

## boost::geometry::srs::detail::towgs84::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/par_data.hpp, строка 172 · function

```
const_iterator boost::geometry::srs::detail::towgs84::begin() const
```

AST · строки 172–172

```
172 Возвращает m_data
```

<a id="sym-1655021"></a>

## boost::geometry::srs::detail::towgs84::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/par_data.hpp, строка 173 · function

```
const_iterator boost::geometry::srs::detail::towgs84::end() const
```

AST · строки 173–173

```
173 Возвращает m_data + m_size
```

<a id="sym-1655022"></a>

## boost::geometry::srs::detail::axis::axis

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/par_data.hpp, строка 191 · function

```
boost::geometry::srs::detail::axis::axis()
```

AST · строки 191–194

```
192 Инициализирует — : m_size(3) , m_data{0, 0, 0}
194 Пустое тело функции.
```

<a id="sym-1655023"></a>

## boost::geometry::srs::detail::axis::axis

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/par_data.hpp, строка 197 · function

```
boost::geometry::srs::detail::axis::axis(It first,It last)
```

Передаёт управление assign с аргументами first, last. Сам вызов записан как отдельная инструкция.

AST · строки 197–200

```
199 Вызывает assign(first, last)
```

<a id="sym-1655024"></a>

## boost::geometry::srs::detail::axis::axis

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/par_data.hpp, строка 202 · function

```
boost::geometry::srs::detail::axis::axis(std::initializer_list<int> l)
```

AST · строки 202–205

```
204 Вызывает assign(l.begin(), l.end())
```

<a id="sym-1655025"></a>

## boost::geometry::srs::detail::axis::axis

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/par_data.hpp, строка 207 · function

```
boost::geometry::srs::detail::axis::axis(int const & v0,int const & v1,int const & v2)
```

AST · строки 207–213

```
208 Инициализирует — : m_size(3)
210 Записывает в m_data[0] значение v0
211 Записывает в m_data[1] значение v1
212 Записывает в m_data[2] значение v2
```

<a id="sym-1655026"></a>

## boost::geometry::srs::detail::axis::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/par_data.hpp, строка 215 · function

```
void boost::geometry::srs::detail::axis::push_back(int const & v)
```

AST · строки 215–220

```
217 Вызывает BOOST_GEOMETRY_ASSERT(m_size < static_capacity)
218 Записывает в m_data[m_size] значение v
219 Операция — ++m_size
```

<a id="sym-1655027"></a>

## boost::geometry::srs::detail::axis::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/par_data.hpp, строка 223 · function

```
void boost::geometry::srs::detail::axis::assign(It first,It last)
```

AST · строки 223–227

```
225 Цикл — for (m_size = 0 ; first != last && m_size < 3 ; ++first, ++m_size)
226   Записывает в m_data[m_size] значение *first
```

<a id="sym-1655028"></a>

## boost::geometry::srs::detail::axis::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/par_data.hpp, строка 229 · function

```
void boost::geometry::srs::detail::axis::assign(std::initializer_list<int> l)
```

AST · строки 229–232

```
231 Вызывает assign(l.begin(), l.end())
```

<a id="sym-1655029"></a>

## boost::geometry::srs::detail::axis::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/par_data.hpp, строка 234 · function

```
const_reference boost::geometry::srs::detail::axis::operator [](size_type i) const
```

AST · строки 234–238

```
236 Вызывает BOOST_GEOMETRY_ASSERT(i < m_size)
237 Возвращает m_data[i]
```

<a id="sym-1655030"></a>

## boost::geometry::srs::detail::axis::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/par_data.hpp, строка 240 · function

```
reference boost::geometry::srs::detail::axis::operator [](size_type i)
```

AST · строки 240–244

```
242 Вызывает BOOST_GEOMETRY_ASSERT(i < m_size)
243 Возвращает m_data[i]
```

<a id="sym-1655031"></a>

## boost::geometry::srs::detail::axis::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/par_data.hpp, строка 246 · function

```
size_type boost::geometry::srs::detail::axis::size() const
```

AST · строки 246–249

```
248 Возвращает m_size
```

<a id="sym-1655032"></a>

## boost::geometry::srs::detail::axis::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/par_data.hpp, строка 251 · function

```
bool boost::geometry::srs::detail::axis::empty() const
```

Результат определяет оператор == для левого операнда m_size и правого операнда 0.

AST · строки 251–254

```
253 Возвращает m_size == 0
```

<a id="sym-1655033"></a>

## boost::geometry::srs::detail::axis::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/par_data.hpp, строка 256 · function

```
void boost::geometry::srs::detail::axis::clear()
```

Выполняет присваивание m_size из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 256–259

```
258 Записывает в m_size значение 0
```

<a id="sym-1655034"></a>

## boost::geometry::srs::detail::axis::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/par_data.hpp, строка 261 · function

```
iterator boost::geometry::srs::detail::axis::begin()
```

AST · строки 261–261

```
261 Возвращает m_data
```

<a id="sym-1655035"></a>

## boost::geometry::srs::detail::axis::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/par_data.hpp, строка 262 · function

```
iterator boost::geometry::srs::detail::axis::end()
```

AST · строки 262–262

```
262 Возвращает m_data + m_size
```

<a id="sym-1655036"></a>

## boost::geometry::srs::detail::axis::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/par_data.hpp, строка 263 · function

```
const_iterator boost::geometry::srs::detail::axis::begin() const
```

AST · строки 263–263

```
263 Возвращает m_data
```

<a id="sym-1655037"></a>

## boost::geometry::srs::detail::axis::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/par_data.hpp, строка 264 · function

```
const_iterator boost::geometry::srs::detail::axis::end() const
```

AST · строки 264–264

```
264 Возвращает m_data + m_size
```

<a id="sym-1655038"></a>

## boost::geometry::projections::detail::aea::phi1_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/aea.hpp, строка 96 · function

```
T boost::geometry::projections::detail::aea::phi1_(T const & qs,T const & Te,T const & Tone_es)
```

AST · строки 96–116

```
98 Объявляет — int i;
99 Объявляет — T Phi, sinpi, cospi, con, com, dphi;
101 Записывает в Phi значение asin (.5 * qs)
102 Если (Te < epsilon)
103   Возвращает ( Phi )
104 Записывает в i значение n_iter
105 Тело цикла — do
106   Записывает в sinpi значение sin (Phi)
107   Записывает в cospi значение cos (Phi)
108   Записывает в con значение Te * sinpi
109   Записывает в com значение 1. - con * con
110   Записывает в dphi значение .5 * com * com / cospi * (qs / Tone_es - sinpi / com + .5 / Te * log ((1. - con) / (1. + con)))
113   Обновляет Phi операцией += с dphi
105 Условие продолжения — (fabs(dphi) > tolerance && --i)
115 Возвращает ( i ? Phi : HUGE_VAL )
```

<a id="sym-1655039"></a>

## boost::geometry::projections::detail::aea::base_aea_ellipsoid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/aea.hpp, строка 125 · function

```
void boost::geometry::projections::detail::aea::base_aea_ellipsoid::fwd(Parameters const & par,T lp_lon,T const & lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 125–135

```
127 Объявляет — T rho = this->m_proj_parm.c - (this->m_proj_parm.ellips ? this->m_proj_parm.n * pj_qsfn(sin(lp_lat), par.e, par.one_es) : this->m_proj_parm.n2 * sin(lp_lat));
130 Если (rho < 0.)
131   Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_tolerance_condition) )
132 Записывает в rho значение this->m_proj_parm.dd * sqrt(rho)
133 Записывает в xy_x значение rho * sin( lp_lon *= this->m_proj_parm.n )
134 Записывает в xy_y значение this->m_proj_parm.rho0 - rho * cos(lp_lon)
```

<a id="sym-1655040"></a>

## boost::geometry::projections::detail::aea::base_aea_ellipsoid::inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/aea.hpp, строка 139 · function

```
void boost::geometry::projections::detail::aea::base_aea_ellipsoid::inv(Parameters const & par,T xy_x,T xy_y,T & lp_lon,T & lp_lat) const
```

AST · строки 139–167

```
141 Объявляет — static const T half_pi = detail::half_pi<T>();
143 Объявляет — T rho = 0.0;
144 Если ( (rho = boost::math::hypot(xy_x, xy_y = this->m_proj_parm.rho0 - xy_y)) != 0.0 )
145   Если (this->m_proj_parm.n < 0.)
146     Записывает в rho значение -rho
147     Записывает в xy_x значение -xy_x
148     Записывает в xy_y значение -xy_y
150   Записывает в lp_lat значение rho / this->m_proj_parm.dd
151   Если (this->m_proj_parm.ellips)
152     Записывает в lp_lat значение (this->m_proj_parm.c - lp_lat * lp_lat) / this->m_proj_parm.n
153     Если (fabs(this->m_proj_parm.ec - fabs(lp_lat)) > tolerance7)
154       Если ((lp_lat = phi1_(lp_lat, par.e, par.one_es)) == HUGE_VAL)
155         Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_tolerance_condition) )
156     Иначе
157       Записывает в lp_lat значение lp_lat < 0. ? -half_pi : half_pi
158   Иначе
158     Если (fabs(lp_lat = (this->m_proj_parm.c - lp_lat * lp_lat) / this->m_proj_parm.n2) <= 1.)
159       Записывает в lp_lat значение asin(lp_lat)
160     Иначе
161       Записывает в lp_lat значение lp_lat < 0. ? -half_pi : half_pi
162   Записывает в lp_lon значение atan2(xy_x, xy_y) / this->m_proj_parm.n
163 Иначе
164   Записывает в lp_lon значение 0.
165   Записывает в lp_lat значение this->m_proj_parm.n > 0. ? half_pi : - half_pi
```

<a id="sym-1655041"></a>

## boost::geometry::projections::detail::aea::base_aea_ellipsoid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/aea.hpp, строка 169 · function

```
std::string boost::geometry::projections::detail::aea::base_aea_ellipsoid::get_name()
```

AST · строки 169–172

```
171 Возвращает "aea_ellipsoid"
```

<a id="sym-1655042"></a>

## boost::geometry::projections::detail::aea::setup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/aea.hpp, строка 177 · function

```
void boost::geometry::projections::detail::aea::setup(Parameters const & par,par_aea<T> & proj_parm)
```

AST · строки 177–218

```
179 Объявляет — T cosphi, sinphi;
180 Объявляет — int secant;
182 Если (fabs(proj_parm.phi1 + proj_parm.phi2) < epsilon10)
183   Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_conic_lat_equal) )
184 Записывает в proj_parm.n значение sinphi = sin(proj_parm.phi1)
185 Записывает в cosphi значение cos(proj_parm.phi1)
186 Записывает в secant значение fabs(proj_parm.phi1 - proj_parm.phi2) >= epsilon10
187 Если ( (proj_parm.ellips = (par.es > 0.)))
188   Объявляет — T ml1, m1;
190   Записывает в proj_parm.en значение pj_enfn<T>(par.es)
191   Записывает в m1 значение pj_msfn(sinphi, cosphi, par.es)
192   Записывает в ml1 значение pj_qsfn(sinphi, par.e, par.one_es)
193   Если (secant)
194     Объявляет — T ml2, m2;
196     Записывает в sinphi значение sin(proj_parm.phi2)
197     Записывает в cosphi значение cos(proj_parm.phi2)
198     Записывает в m2 значение pj_msfn(sinphi, cosphi, par.es)
199     Записывает в ml2 значение pj_qsfn(sinphi, par.e, par.one_es)
200     Если (ml2 == ml1)
201       Вызывает BOOST_THROW_EXCEPTION( projection_exception(0) )
203     Записывает в proj_parm.n значение (m1 * m1 - m2 * m2) / (ml2 - ml1)
205   Записывает в proj_parm.ec значение 1. - .5 * par.one_es * log((1. - par.e) / (1. + par.e)) / par.e
207   Записывает в proj_parm.c значение m1 * m1 + proj_parm.n * ml1
208   Записывает в proj_parm.dd значение 1. / proj_parm.n
209   Записывает в proj_parm.rho0 значение proj_parm.dd * sqrt(proj_parm.c - proj_parm.n * pj_qsfn(sin(par.phi0), par.e, par.one_es))
211 Иначе
212   Если (secant)
212     Записывает в proj_parm.n значение .5 * (proj_parm.n + sin(proj_parm.phi2))
213   Записывает в proj_parm.n2 значение proj_parm.n + proj_parm.n
214   Записывает в proj_parm.c значение cosphi * cosphi + proj_parm.n2 * sinphi
215   Записывает в proj_parm.dd значение 1. / proj_parm.n
216   Записывает в proj_parm.rho0 значение proj_parm.dd * sqrt(proj_parm.c - proj_parm.n2 * sin(par.phi0))
```

<a id="sym-1655043"></a>

## boost::geometry::projections::detail::aea::setup_aea

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/aea.hpp, строка 223 · function

```
void boost::geometry::projections::detail::aea::setup_aea(Params const & params,Parameters const & par,par_aea<T> & proj_parm)
```

AST · строки 223–242

```
225 Записывает в proj_parm.phi1 значение 0.0
226 Записывает в proj_parm.phi2 значение 0.0
227 Объявляет — bool is_phi1_set = pj_param_r<srs::spar::lat_1>(params, "lat_1", srs::dpar::lat_1, proj_parm.phi1);
228 Объявляет — bool is_phi2_set = pj_param_r<srs::spar::lat_2>(params, "lat_2", srs::dpar::lat_2, proj_parm.phi2);
231 Если (! is_phi1_set || ! is_phi2_set)
232   Объявляет — bool const use_defaults = ! pj_get_param_b<srs::spar::no_defs>(params, "no_defs", srs::dpar::no_defs);
233   Если (use_defaults)
234     Если (!is_phi1_set)
235       Записывает в proj_parm.phi1 значение 29.5
236     Если (!is_phi2_set)
237       Записывает в proj_parm.phi2 значение 45.5
241 Вызывает setup(par, proj_parm)
```

<a id="sym-1655044"></a>

## boost::geometry::projections::detail::aea::setup_leac

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/aea.hpp, строка 246 · function

```
void boost::geometry::projections::detail::aea::setup_leac(Params const & params,Parameters const & par,par_aea<T> & proj_parm)
```

AST · строки 246–253

```
248 Объявляет — static const T half_pi = detail::half_pi<T>();
250 Записывает в proj_parm.phi2 значение pj_get_param_r<T, srs::spar::lat_1>(params, "lat_1", srs::dpar::lat_1)
251 Записывает в proj_parm.phi1 значение pj_get_param_b<srs::spar::south>(params, "south", srs::dpar::south) ? -half_pi : half_pi
252 Вызывает setup(par, proj_parm)
```

<a id="sym-1655045"></a>

## boost::geometry::projections::aea_ellipsoid::aea_ellipsoid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/aea.hpp, строка 278 · function

```
boost::geometry::projections::aea_ellipsoid::aea_ellipsoid(Params const & params,Parameters const & par)
```

Передаёт управление detail::aea::setup_aea с аргументами params, par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 278–281

```
280 Вызывает detail::aea::setup_aea(params, par, this->m_proj_parm)
```

<a id="sym-1655046"></a>

## boost::geometry::projections::leac_ellipsoid::leac_ellipsoid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/aea.hpp, строка 304 · function

```
boost::geometry::projections::leac_ellipsoid::leac_ellipsoid(Params const & params,Parameters const & par)
```

Передаёт управление detail::aea::setup_leac с аргументами params, par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 304–307

```
306 Вызывает detail::aea::setup_leac(params, par, this->m_proj_parm)
```

<a id="sym-1655047"></a>

## boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/aea.hpp, строка 315 · function

```
boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI(srs::spar::proj_aea,aea_ellipsoid)
```

Текст тела в диапазоне Ctags · строки 315–326

```
324 Строка реализации — BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(aea, aea_entry)
325 Строка реализации — BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(leac, leac_entry)
```

<a id="sym-1655048"></a>

## boost::geometry::projections::detail::aeqd::e_forward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/aeqd.hpp, строка 102 · function

```
void boost::geometry::projections::detail::aeqd::e_forward(T const & lp_lon,T const & lp_lat,T & xy_x,T & xy_y,Par const & par,ProjParm const & proj_parm)
```

AST · строки 102–140

```
104 Объявляет — T coslam, cosphi, sinphi, rho;
108 Записывает в coslam значение cos(lp_lon)
109 Записывает в cosphi значение cos(lp_lat)
110 Записывает в sinphi значение sin(lp_lat)
111 Выбор ветви — switch (proj_parm.mode)
112   Ветка n_pole
113     Записывает в coslam значение - coslam
114     Операция — BOOST_FALLTHROUGH
115   Ветка s_pole
116     Записывает в xy_x значение (rho = fabs(proj_parm.Mp - pj_mlfn(lp_lat, sinphi, cosphi, proj_parm.en))) * sin(lp_lon)
118     Записывает в xy_y значение rho * coslam
119     Выходит из ближайшего цикла или switch — break;
120   Ветка equit
121   Ветка obliq
122     Если (fabs(lp_lon) < epsilon10 && fabs(lp_lat - par.phi0) < epsilon10)
123       Записывает в xy_x значение xy_y = 0.
124       Выходит из ближайшего цикла или switch — break;
130     Объявляет — formula::result_inverse<T> const inv = formula::vincenty_inverse < T, true, true >::apply(par.lam0, par.phi0, lp_lon + par.lam0, lp_lat, srs::spheroid<T>(par.a, proj_parm.b));
136     Записывает в xy_x значение inv.distance * sin(inv.azimuth) / par.a
137     Записывает в xy_y значение inv.distance * cos(inv.azimuth) / par.a
138     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1655049"></a>

## boost::geometry::projections::detail::aeqd::e_inverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/aeqd.hpp, строка 143 · function

```
void boost::geometry::projections::detail::aeqd::e_inverse(T const & xy_x,T const & xy_y,T & lp_lon,T & lp_lat,Par const & par,ProjParm const & proj_parm)
```

AST · строки 143–172

```
145 Объявляет — T c;
147 Если ((c = boost::math::hypot(xy_x, xy_y)) < epsilon10)
148   Записывает в lp_lat значение par.phi0
149   Записывает в lp_lon значение 0.
150   Завершает вызов без значения
152 Если (proj_parm.mode == obliq || proj_parm.mode == equit)
153   Объявляет — T const x2 = xy_x * par.a;
154   Объявляет — T const y2 = xy_y * par.a;
157   Объявляет — T const azi1 = atan2(x2, y2);
158   Объявляет — T const s12 = sqrt(x2 * x2 + y2 * y2);
159   Объявляет — formula::result_direct<T> const dir = formula::vincenty_direct < T, true >::apply(par.lam0, par.phi0, s12, azi1, srs::spheroid<T>(par.a, proj_parm.b));
164   Записывает в lp_lat значение dir.lat2
165   Записывает в lp_lon значение dir.lon2
166   Обновляет lp_lon операцией -= с par.lam0
167 Иначе
168   Записывает в lp_lat значение pj_inv_mlfn(proj_parm.mode == n_pole ? proj_parm.Mp - c : proj_parm.Mp + c, par.es, proj_parm.en)
170   Записывает в lp_lon значение atan2(xy_x, proj_parm.mode == n_pole ? -xy_y : xy_y)
```

<a id="sym-1655050"></a>

## boost::geometry::projections::detail::aeqd::e_guam_fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/aeqd.hpp, строка 175 · function

```
void boost::geometry::projections::detail::aeqd::e_guam_fwd(T const & lp_lon,T const & lp_lat,T & xy_x,T & xy_y,Par const & par,ProjParm const & proj_parm)
```

AST · строки 175–185

```
177 Объявляет — T cosphi, sinphi, t;
179 Записывает в cosphi значение cos(lp_lat)
180 Записывает в sinphi значение sin(lp_lat)
181 Записывает в t значение 1. / sqrt(1. - par.es * sinphi * sinphi)
182 Записывает в xy_x значение lp_lon * cosphi * t
183 Записывает в xy_y значение pj_mlfn(lp_lat, sinphi, cosphi, proj_parm.en) - proj_parm.M1 + .5 * lp_lon * lp_lon * cosphi * sinphi * t
```

<a id="sym-1655051"></a>

## boost::geometry::projections::detail::aeqd::e_guam_inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/aeqd.hpp, строка 188 · function

```
void boost::geometry::projections::detail::aeqd::e_guam_inv(T const & xy_x,T const & xy_y,T & lp_lon,T & lp_lat,Par const & par,ProjParm const & proj_parm)
```

AST · строки 188–201

```
190 Объявляет — T x2, t = 0.0;
191 Объявляет — int i;
193 Записывает в x2 значение 0.5 * xy_x * xy_x
194 Записывает в lp_lat значение par.phi0
195 Цикл — for (i = 0; i < 3; ++i)
196   Записывает в t значение par.e * sin(lp_lat)
197   Записывает в lp_lat значение pj_inv_mlfn(proj_parm.M1 + xy_y - x2 * tan(lp_lat) * (t = sqrt(1. - t * t)), par.es, proj_parm.en)
200 Записывает в lp_lon значение xy_x * t / cos(lp_lat)
```

<a id="sym-1655052"></a>

## boost::geometry::projections::detail::aeqd::s_forward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/aeqd.hpp, строка 204 · function

```
void boost::geometry::projections::detail::aeqd::s_forward(T const & lp_lon,T lp_lat,T & xy_x,T & xy_y,Par const &,ProjParm const & proj_parm)
```

AST · строки 204–244

```
206 Объявляет — static const T half_pi = detail::half_pi<T>();
208 Объявляет — T coslam, cosphi, sinphi;
210 Записывает в sinphi значение sin(lp_lat)
211 Записывает в cosphi значение cos(lp_lat)
212 Записывает в coslam значение cos(lp_lon)
213 Выбор ветви — switch (proj_parm.mode)
214   Ветка equit
215     Записывает в xy_y значение cosphi * coslam
216     Переходит к метке — goto oblcon;
217   Ветка obliq
218     Записывает в xy_y значение proj_parm.sinph0 * sinphi + proj_parm.cosph0 * cosphi * coslam
219     Операция — oblcon: if (fabs(fabs(xy_y) - 1.) < tolerance) if (xy_y < 0.) BOOST_THROW_EXCEPTION( projection_exception(error_tolerance_condition) ); else xy_x = xy_y = 0.; else { xy_y = acos(xy_y); xy_y /= sin(xy_y); xy_x = xy_y * cosphi * sin(lp_lon); xy_y *= (proj_parm.mode == equit) ? sinphi : proj_parm.cosph0 * sinphi - proj_parm.sinph0 * cosphi * coslam; }
232     Выходит из ближайшего цикла или switch — break;
233   Ветка n_pole
234     Записывает в lp_lat значение -lp_lat
235     Записывает в coslam значение -coslam
236     Операция — BOOST_FALLTHROUGH
237   Ветка s_pole
238     Если (fabs(lp_lat - half_pi) < epsilon10)
239       Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_tolerance_condition) )
240     Записывает в xy_x значение (xy_y = (half_pi + lp_lat)) * sin(lp_lon)
241     Обновляет xy_y операцией *= с coslam
242     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1655053"></a>

## boost::geometry::projections::detail::aeqd::s_inverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/aeqd.hpp, строка 247 · function

```
void boost::geometry::projections::detail::aeqd::s_inverse(T xy_x,T xy_y,T & lp_lon,T & lp_lat,Par const & par,ProjParm const & proj_parm)
```

AST · строки 247–284

```
249 Объявляет — static const T pi = detail::pi<T>();
250 Объявляет — static const T half_pi = detail::half_pi<T>();
252 Объявляет — T cosc, c_rh, sinc;
254 Если ((c_rh = boost::math::hypot(xy_x, xy_y)) > pi)
255   Если (c_rh - epsilon10 > pi)
256     Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_tolerance_condition) )
257   Записывает в c_rh значение pi
258 Иначе
258   Если (c_rh < epsilon10)
259     Записывает в lp_lat значение par.phi0
260     Записывает в lp_lon значение 0.
261     Завершает вызов без значения
263 Если (proj_parm.mode == obliq || proj_parm.mode == equit)
264   Записывает в sinc значение sin(c_rh)
265   Записывает в cosc значение cos(c_rh)
266   Если (proj_parm.mode == equit)
267     Записывает в lp_lat значение aasin(xy_y * sinc / c_rh)
268     Обновляет xy_x операцией *= с sinc
269     Записывает в xy_y значение cosc * c_rh
270   Иначе
271     Записывает в lp_lat значение aasin(cosc * proj_parm.sinph0 + xy_y * sinc * proj_parm.cosph0 / c_rh)
273     Записывает в xy_y значение (cosc - proj_parm.sinph0 * sin(lp_lat)) * c_rh
274     Обновляет xy_x операцией *= с sinc * proj_parm.cosph0
276   Записывает в lp_lon значение xy_y == 0. ? 0. : atan2(xy_x, xy_y)
277 Иначе
277   Если (proj_parm.mode == n_pole)
278     Записывает в lp_lat значение half_pi - c_rh
279     Записывает в lp_lon значение atan2(xy_x, -xy_y)
280   Иначе
281     Записывает в lp_lat значение c_rh - half_pi
282     Записывает в lp_lon значение atan2(xy_x, xy_y)
```

<a id="sym-1655054"></a>

## boost::geometry::projections::detail::aeqd::setup_aeqd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/aeqd.hpp, строка 288 · function

```
void boost::geometry::projections::detail::aeqd::setup_aeqd(Params const & params,Parameters & par,par_aeqd<T> & proj_parm,bool is_sphere,bool is_guam)
```

AST · строки 288–331

```
290 Объявляет — static const T half_pi = detail::half_pi<T>();
292 Записывает в par.phi0 значение pj_get_param_r<T, srs::spar::lat_0>(params, "lat_0", srs::dpar::lat_0)
293 Если (fabs(fabs(par.phi0) - half_pi) < epsilon10)
294   Записывает в proj_parm.mode значение par.phi0 < 0. ? s_pole : n_pole
295   Записывает в proj_parm.sinph0 значение par.phi0 < 0. ? -1. : 1.
296   Записывает в proj_parm.cosph0 значение 0.
297 Иначе
297   Если (fabs(par.phi0) < epsilon10)
298     Записывает в proj_parm.mode значение equit
299     Записывает в proj_parm.sinph0 значение 0.
300     Записывает в proj_parm.cosph0 значение 1.
301   Иначе
302     Записывает в proj_parm.mode значение obliq
303     Записывает в proj_parm.sinph0 значение sin(par.phi0)
304     Записывает в proj_parm.cosph0 значение cos(par.phi0)
306 Если (is_sphere)
308 Иначе
309   Записывает в proj_parm.en значение pj_enfn<T>(par.es)
310   Если (is_guam)
311     Записывает в proj_parm.M1 значение pj_mlfn(par.phi0, proj_parm.sinph0, proj_parm.cosph0, proj_parm.en)
312   Иначе
313     Выбор ветви — switch (proj_parm.mode)
314       Ветка n_pole
315         Записывает в proj_parm.Mp значение pj_mlfn<T>(half_pi, 1., 0., proj_parm.en)
316         Выходит из ближайшего цикла или switch — break;
317       Ветка s_pole
318         Записывает в proj_parm.Mp значение pj_mlfn<T>(-half_pi, -1., 0., proj_parm.en)
319         Выходит из ближайшего цикла или switch — break;
320       Ветка equit
321       Ветка obliq
325         Выходит из ближайшего цикла или switch — break;
328     Записывает в proj_parm.b значение math::sqrt(math::sqr(par.a) * (1. - par.es))
```

<a id="sym-1655055"></a>

## boost::geometry::projections::detail::aeqd::base_aeqd_e::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/aeqd.hpp, строка 340 · function

```
void boost::geometry::projections::detail::aeqd::base_aeqd_e::fwd(Parameters const & par,T const & lp_lon,T const & lp_lat,T & xy_x,T & xy_y) const
```

Передаёт управление e_forward с аргументами lp_lon, lp_lat, xy_x, xy_y, par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 340–343

```
342 Вызывает e_forward(lp_lon, lp_lat, xy_x, xy_y, par, this->m_proj_parm)
```

<a id="sym-1655056"></a>

## boost::geometry::projections::detail::aeqd::base_aeqd_e::inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/aeqd.hpp, строка 347 · function

```
void boost::geometry::projections::detail::aeqd::base_aeqd_e::inv(Parameters const & par,T const & xy_x,T const & xy_y,T & lp_lon,T & lp_lat) const
```

Передаёт управление e_inverse с аргументами xy_x, xy_y, lp_lon, lp_lat, par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 347–350

```
349 Вызывает e_inverse(xy_x, xy_y, lp_lon, lp_lat, par, this->m_proj_parm)
```

<a id="sym-1655057"></a>

## boost::geometry::projections::detail::aeqd::base_aeqd_e::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/aeqd.hpp, строка 352 · function

```
std::string boost::geometry::projections::detail::aeqd::base_aeqd_e::get_name()
```

AST · строки 352–355

```
354 Возвращает "aeqd_e"
```

<a id="sym-1655058"></a>

## boost::geometry::projections::detail::aeqd::base_aeqd_e_guam::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/aeqd.hpp, строка 366 · function

```
void boost::geometry::projections::detail::aeqd::base_aeqd_e_guam::fwd(Parameters const & par,T const & lp_lon,T const & lp_lat,T & xy_x,T & xy_y) const
```

Передаёт управление e_guam_fwd с аргументами lp_lon, lp_lat, xy_x, xy_y, par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 366–369

```
368 Вызывает e_guam_fwd(lp_lon, lp_lat, xy_x, xy_y, par, this->m_proj_parm)
```

<a id="sym-1655059"></a>

## boost::geometry::projections::detail::aeqd::base_aeqd_e_guam::inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/aeqd.hpp, строка 373 · function

```
void boost::geometry::projections::detail::aeqd::base_aeqd_e_guam::inv(Parameters const & par,T const & xy_x,T const & xy_y,T & lp_lon,T & lp_lat) const
```

Передаёт управление e_guam_inv с аргументами xy_x, xy_y, lp_lon, lp_lat, par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 373–376

```
375 Вызывает e_guam_inv(xy_x, xy_y, lp_lon, lp_lat, par, this->m_proj_parm)
```

<a id="sym-1655060"></a>

## boost::geometry::projections::detail::aeqd::base_aeqd_e_guam::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/aeqd.hpp, строка 378 · function

```
std::string boost::geometry::projections::detail::aeqd::base_aeqd_e_guam::get_name()
```

AST · строки 378–381

```
380 Возвращает "aeqd_e_guam"
```

<a id="sym-1655061"></a>

## boost::geometry::projections::detail::aeqd::base_aeqd_s::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/aeqd.hpp, строка 392 · function

```
void boost::geometry::projections::detail::aeqd::base_aeqd_s::fwd(Parameters const & par,T const & lp_lon,T const & lp_lat,T & xy_x,T & xy_y) const
```

Передаёт управление s_forward с аргументами lp_lon, lp_lat, xy_x, xy_y, par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 392–395

```
394 Вызывает s_forward(lp_lon, lp_lat, xy_x, xy_y, par, this->m_proj_parm)
```

<a id="sym-1655062"></a>

## boost::geometry::projections::detail::aeqd::base_aeqd_s::inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/aeqd.hpp, строка 399 · function

```
void boost::geometry::projections::detail::aeqd::base_aeqd_s::inv(Parameters const & par,T const & xy_x,T const & xy_y,T & lp_lon,T & lp_lat) const
```

Передаёт управление s_inverse с аргументами xy_x, xy_y, lp_lon, lp_lat, par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 399–402

```
401 Вызывает s_inverse(xy_x, xy_y, lp_lon, lp_lat, par, this->m_proj_parm)
```

<a id="sym-1655063"></a>

## boost::geometry::projections::detail::aeqd::base_aeqd_s::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/aeqd.hpp, строка 404 · function

```
std::string boost::geometry::projections::detail::aeqd::base_aeqd_s::get_name()
```

AST · строки 404–407

```
406 Возвращает "aeqd_s"
```

<a id="sym-1655064"></a>

## boost::geometry::projections::aeqd_e::aeqd_e

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/aeqd.hpp, строка 434 · function

```
boost::geometry::projections::aeqd_e::aeqd_e(Params const & params,Parameters & par)
```

Передаёт управление detail::aeqd::setup_aeqd с аргументами params, par, this->m_proj_parm, false, false. Сам вызов записан как отдельная инструкция.

AST · строки 434–437

```
436 Вызывает detail::aeqd::setup_aeqd(params, par, this->m_proj_parm, false, false)
```

<a id="sym-1655065"></a>

## boost::geometry::projections::aeqd_e_guam::aeqd_e_guam

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/aeqd.hpp, строка 460 · function

```
boost::geometry::projections::aeqd_e_guam::aeqd_e_guam(Params const & params,Parameters & par)
```

Передаёт управление detail::aeqd::setup_aeqd с аргументами params, par, this->m_proj_parm, false, true. Сам вызов записан как отдельная инструкция.

AST · строки 460–463

```
462 Вызывает detail::aeqd::setup_aeqd(params, par, this->m_proj_parm, false, true)
```

<a id="sym-1655066"></a>

## boost::geometry::projections::aeqd_s::aeqd_s

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/aeqd.hpp, строка 486 · function

```
boost::geometry::projections::aeqd_s::aeqd_s(Params const & params,Parameters & par)
```

Передаёт управление detail::aeqd::setup_aeqd с аргументами params, par, this->m_proj_parm, true, false. Сам вызов записан как отдельная инструкция.

AST · строки 486–489

```
488 Вызывает detail::aeqd::setup_aeqd(params, par, this->m_proj_parm, true, false)
```

<a id="sym-1655067"></a>

## boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_ENTRY_BEGIN

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/aeqd.hpp, строка 525 · function

```
boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_ENTRY_BEGIN(aeqd_entry)
```

AST · строки 525–535

```
527 Объявляет — bool const guam = pj_get_param_b<srs::spar::guam>(params, "guam", srs::dpar::guam);
529 Если (parameters.es && ! guam)
530   Возвращает new dynamic_wrapper_fi<aeqd_e<T, Parameters>, T, Parameters>(params, parameters)
531 Иначе
531   Если (parameters.es && guam)
532     Возвращает new dynamic_wrapper_fi<aeqd_e_guam<T, Parameters>, T, Parameters>(params, parameters)
533   Иначе
534     Возвращает new dynamic_wrapper_fi<aeqd_s<T, Parameters>, T, Parameters>(params, parameters)
```

<a id="sym-1655068"></a>

## boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_BEGIN

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/aeqd.hpp, строка 538 · function

```
BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_ENTRY_END boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_BEGIN(aeqd_init)
```

Текст тела в диапазоне Ctags · строки 538–541

```
540 Строка реализации — BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(aeqd, aeqd_entry)
```

<a id="sym-1655069"></a>

## boost::geometry::projections::detail::airy::base_airy_spheroid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/airy.hpp, строка 91 · function

```
void boost::geometry::projections::detail::airy::base_airy_spheroid::fwd(Parameters const &,T const & lp_lon,T lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 91–137

```
93 Объявляет — static const T half_pi = detail::half_pi<T>();
95 Объявляет — T sinlam, coslam, cosphi, sinphi, t, s, Krho, cosz;
97 Записывает в sinlam значение sin(lp_lon)
98 Записывает в coslam значение cos(lp_lon)
99 Выбор ветви — switch (this->m_proj_parm.mode)
100   Ветка equit
101   Ветка obliq
102     Записывает в sinphi значение sin(lp_lat)
103     Записывает в cosphi значение cos(lp_lat)
104     Записывает в cosz значение cosphi * coslam
105     Если (this->m_proj_parm.mode == obliq)
106       Записывает в cosz значение this->m_proj_parm.sinph0 * sinphi + this->m_proj_parm.cosph0 * cosz
107     Если (!this->m_proj_parm.no_cut && cosz < -epsilon)
108       Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_tolerance_condition) )
110     Если (fabs(s = 1. - cosz) > epsilon)
111       Записывает в t значение 0.5 * (1. + cosz)
112       Записывает в Krho значение -log(t)/s - this->m_proj_parm.Cb / t
113     Иначе
114       Записывает в Krho значение 0.5 - this->m_proj_parm.Cb
115     Записывает в xy_x значение Krho * cosphi * sinlam
116     Если (this->m_proj_parm.mode == obliq)
117       Записывает в xy_y значение Krho * (this->m_proj_parm.cosph0 * sinphi - this->m_proj_parm.sinph0 * cosphi * coslam)
119     Иначе
120       Записывает в xy_y значение Krho * sinphi
121     Выходит из ближайшего цикла или switch — break;
122   Ветка s_pole
123   Ветка n_pole
124     Записывает в lp_lat значение fabs(this->m_proj_parm.p_halfpi - lp_lat)
125     Если (!this->m_proj_parm.no_cut && (lp_lat - epsilon) > half_pi)
126       Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_tolerance_condition) )
127     Если ((lp_lat *= 0.5) > epsilon)
128       Записывает в t значение tan(lp_lat)
129       Записывает в Krho значение -2.*(log(cos(lp_lat)) / t + t * this->m_proj_parm.Cb)
130       Записывает в xy_x значение Krho * sinlam
131       Записывает в xy_y значение Krho * coslam
132       Если (this->m_proj_parm.mode == n_pole)
133         Записывает в xy_y значение -xy_y
134     Иначе
135       Записывает в xy_x значение xy_y = 0.
```

<a id="sym-1655070"></a>

## boost::geometry::projections::detail::airy::base_airy_spheroid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/airy.hpp, строка 139 · function

```
std::string boost::geometry::projections::detail::airy::base_airy_spheroid::get_name()
```

AST · строки 139–142

```
141 Возвращает "airy_spheroid"
```

<a id="sym-1655071"></a>

## boost::geometry::projections::detail::airy::setup_airy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/airy.hpp, строка 148 · function

```
void boost::geometry::projections::detail::airy::setup_airy(Params const & params,Parameters & par,par_airy<T> & proj_parm)
```

AST · строки 148–181

```
150 Объявляет — static const T half_pi = detail::half_pi<T>();
152 Объявляет — T beta;
154 Записывает в proj_parm.no_cut значение pj_get_param_b<srs::spar::no_cut>(params, "no_cut", srs::dpar::no_cut)
155 Записывает в beta значение 0.5 * (half_pi - pj_get_param_r<T, srs::spar::lat_b>(params, "lat_b", srs::dpar::lat_b))
156 Если (fabs(beta) < epsilon)
157   Записывает в proj_parm.Cb значение -0.5
158 Иначе
159   Записывает в proj_parm.Cb значение 1./tan(beta)
160   Обновляет proj_parm.Cb операцией *= с proj_parm.Cb * log(cos(beta))
163 Если (fabs(fabs(par.phi0) - half_pi) < epsilon)
164   Если (par.phi0 < 0.)
165     Записывает в proj_parm.p_halfpi значение -half_pi
166     Записывает в proj_parm.mode значение s_pole
167   Иначе
168     Записывает в proj_parm.p_halfpi значение half_pi
169     Записывает в proj_parm.mode значение n_pole
171 Иначе
172   Если (fabs(par.phi0) < epsilon)
173     Записывает в proj_parm.mode значение equit
174   Иначе
175     Записывает в proj_parm.mode значение obliq
176     Записывает в proj_parm.sinph0 значение sin(par.phi0)
177     Записывает в proj_parm.cosph0 значение cos(par.phi0)
180 Записывает в par.es значение 0.
```

<a id="sym-1655072"></a>

## boost::geometry::projections::airy_spheroid::airy_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/airy.hpp, строка 206 · function

```
boost::geometry::projections::airy_spheroid::airy_spheroid(Params const & params,Parameters & par)
```

Передаёт управление detail::airy::setup_airy с аргументами params, par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 206–209

```
208 Вызывает detail::airy::setup_airy(params, par, this->m_proj_parm)
```

<a id="sym-1655073"></a>

## boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_F

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/airy.hpp, строка 217 · function

```
boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_F(srs::spar::proj_airy,airy_spheroid)
```

Текст тела в диапазоне Ctags · строки 217–225

```
224 Строка реализации — BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(airy, airy_entry)
```

<a id="sym-1655074"></a>

## boost::geometry::projections::detail::aitoff::base_aitoff_spheroid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/aitoff.hpp, строка 87 · function

```
void boost::geometry::projections::detail::aitoff::base_aitoff_spheroid::fwd(Parameters const &,T const & lp_lon,T const & lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 87–100

```
89 Объявляет — T c, d;
91 Если ((d = acos(cos(lp_lat) * cos(c = 0.5 * lp_lon))))
92   Записывает в xy_x значение 2. * d * cos(lp_lat) * sin(c) * (xy_y = 1. / sin(d))
93   Обновляет xy_y операцией *= с d * sin(lp_lat)
94 Иначе
95   Записывает в xy_x значение xy_y = 0.
96 Если (this->m_proj_parm.mode == mode_winkel_tripel)
97   Записывает в xy_x значение (xy_x + lp_lon * this->m_proj_parm.cosphi1) * 0.5
98   Записывает в xy_y значение (xy_y + lp_lat) * 0.5
```

<a id="sym-1655075"></a>

## boost::geometry::projections::detail::aitoff::base_aitoff_spheroid::inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/aitoff.hpp, строка 124 · function

```
void boost::geometry::projections::detail::aitoff::base_aitoff_spheroid::inv(Parameters const &,T const & xy_x,T const & xy_y,T & lp_lon,T & lp_lat) const
```

AST · строки 124–190

```
126 Объявляет — static const T pi = detail::pi<T>();
127 Объявляет — static const T two_pi = detail::two_pi<T>();
128 Объявляет — static const T epsilon = 1e-12;
130 Объявляет — int iter, max_iter = 10, round = 0, max_round = 20;
131 Объявляет — T D, C, f1, f2, f1p, f1l, f2p, f2l, dp, dl, sl, sp, cp, cl, x, y;
133 Если ((fabs(xy_x) < epsilon) && (fabs(xy_y) < epsilon ))
134   Записывает в lp_lat значение 0.
134   Записывает в lp_lon значение 0.
135   Завершает вызов без значения
139 Записывает в lp_lat значение xy_y
139 Записывает в lp_lon значение xy_x
140 Тело цикла — do
141   Записывает в iter значение 0
142   Тело цикла — do
143     Записывает в sl значение sin(lp_lon * 0.5)
143     Записывает в cl значение cos(lp_lon * 0.5)
144     Записывает в sp значение sin(lp_lat)
144     Записывает в cp значение cos(lp_lat)
145     Записывает в D значение cp * cl
146     Записывает в C значение 1. - D * D
147     Записывает в D значение acos(D) / math::pow(C, T(1.5))
148     Записывает в f1 значение 2. * D * C * cp * sl
149     Записывает в f2 значение D * C * sp
150     Записывает в f1p значение 2.* (sl * cl * sp * cp / C - D * sp * sl)
151     Записывает в f1l значение cp * cp * sl * sl / C + D * cp * cl * sp * sp
152     Записывает в f2p значение sp * sp * cl / C + D * sl * sl * cp
153     Записывает в f2l значение 0.5 * (sp * cp * sl / C - D * sp * cp * cp * sl * cl)
154     Если (this->m_proj_parm.mode == mode_winkel_tripel)
155       Записывает в f1 значение 0.5 * (f1 + lp_lon * this->m_proj_parm.cosphi1)
156       Записывает в f2 значение 0.5 * (f2 + lp_lat)
157       Обновляет f1p операцией *= с 0.5
158       Записывает в f1l значение 0.5 * (f1l + this->m_proj_parm.cosphi1)
159       Записывает в f2p значение 0.5 * (f2p + 1.)
160       Обновляет f2l операцией *= с 0.5
162     Обновляет f1 операцией -= с xy_x
162     Обновляет f2 операцией -= с xy_y
163     Записывает в dl значение (f2 * f1p - f1 * f2p) / (dp = f1p * f2l - f2p * f1l)
164     Записывает в dp значение (f1 * f2l - f2 * f1l) / dp
165     Записывает в dl значение fmod(dl, pi)
166     Обновляет lp_lat операцией -= с dp
166     Обновляет lp_lon операцией -= с dl
142   Условие продолжения — ((fabs(dp) > epsilon || fabs(dl) > epsilon) && (iter++ < max_iter))
168   Если (lp_lat > two_pi)
168     Обновляет lp_lat операцией -= с 2.*(lp_lat-two_pi)
169   Если (lp_lat < -two_pi)
169     Обновляет lp_lat операцией -= с 2.*(lp_lat+two_pi)
170   Если ((fabs(fabs(lp_lat) - two_pi) < epsilon) && (!this->m_proj_parm.mode))
170     Записывает в lp_lon значение 0.
173   Если ((D = acos(cos(lp_lat) * cos(C = 0.5 * lp_lon))) != 0.0)
174     Записывает в x значение 2. * D * cos(lp_lat) * sin(C) * (y = 1. / sin(D))
175     Обновляет y операцией *= с D * sin(lp_lat)
176   Иначе
177     Записывает в x значение y = 0.
178   Если (this->m_proj_parm.mode == mode_winkel_tripel)
179     Записывает в x значение (x + lp_lon * this->m_proj_parm.cosphi1) * 0.5
180     Записывает в y значение (y + lp_lat) * 0.5
140 Условие продолжения — (((fabs(xy_x-x) > epsilon) || (fabs(xy_y-y) > epsilon)) && (round++ < max_round))
185 Если (iter == max_iter && round == max_round)
187   Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_non_convergent) )
```

<a id="sym-1655076"></a>

## boost::geometry::projections::detail::aitoff::base_aitoff_spheroid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/aitoff.hpp, строка 192 · function

```
std::string boost::geometry::projections::detail::aitoff::base_aitoff_spheroid::get_name()
```

AST · строки 192–195

```
194 Возвращает "aitoff_spheroid"
```

<a id="sym-1655077"></a>

## boost::geometry::projections::detail::aitoff::setup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/aitoff.hpp, строка 200 · function

```
void boost::geometry::projections::detail::aitoff::setup(Parameters & par)
```

AST · строки 200–203

```
202 Записывает в par.es значение 0.
```

<a id="sym-1655078"></a>

## boost::geometry::projections::detail::aitoff::setup_aitoff

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/aitoff.hpp, строка 208 · function

```
void boost::geometry::projections::detail::aitoff::setup_aitoff(Parameters & par,par_aitoff<T> & proj_parm)
```

AST · строки 208–212

```
210 Записывает в proj_parm.mode значение mode_aitoff
211 Вызывает setup(par)
```

<a id="sym-1655079"></a>

## boost::geometry::projections::detail::aitoff::setup_wintri

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/aitoff.hpp, строка 216 · function

```
void boost::geometry::projections::detail::aitoff::setup_wintri(Params & params,Parameters & par,par_aitoff<T> & proj_parm)
```

AST · строки 216–229

```
218 Объявляет — static const T two_div_pi = detail::two_div_pi<T>();
220 Объявляет — T phi1;
222 Записывает в proj_parm.mode значение mode_winkel_tripel
223 Если (pj_param_r<srs::spar::lat_1>(params, "lat_1", srs::dpar::lat_1, phi1))
224   Если ((proj_parm.cosphi1 = cos(phi1)) == 0.)
225     Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_lat_larger_than_90) )
226 Иначе
227   Записывает в proj_parm.cosphi1 значение two_div_pi
228 Вызывает setup(par)
```

<a id="sym-1655080"></a>

## boost::geometry::projections::aitoff_spheroid::aitoff_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/aitoff.hpp, строка 250 · function

```
boost::geometry::projections::aitoff_spheroid::aitoff_spheroid(Params const &,Parameters & par)
```

Передаёт управление detail::aitoff::setup_aitoff с аргументами par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 250–253

```
252 Вызывает detail::aitoff::setup_aitoff(par, this->m_proj_parm)
```

<a id="sym-1655081"></a>

## boost::geometry::projections::wintri_spheroid::wintri_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/aitoff.hpp, строка 274 · function

```
boost::geometry::projections::wintri_spheroid::wintri_spheroid(Params const & params,Parameters & par)
```

Передаёт управление detail::aitoff::setup_wintri с аргументами params, par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 274–277

```
276 Вызывает detail::aitoff::setup_wintri(params, par, this->m_proj_parm)
```

<a id="sym-1655082"></a>

## boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/aitoff.hpp, строка 285 · function

```
boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI(srs::spar::proj_aitoff,aitoff_spheroid)
```

Текст тела в диапазоне Ctags · строки 285–296

```
294 Строка реализации — BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(aitoff, aitoff_entry)
295 Строка реализации — BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(wintri, wintri_entry)
```

<a id="sym-1655083"></a>

## boost::geometry::projections::detail::august::base_august_spheroid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/august.hpp, строка 64 · function

```
void boost::geometry::projections::detail::august::base_august_spheroid::fwd(Parameters const &,T lp_lon,T const & lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 64–77

```
66 Объявляет — static const T M = 1.333333333333333333333333333333333333;
68 Объявляет — T t, c1, c, x1, x12, y1, y12;
70 Записывает в t значение tan(.5 * lp_lat)
71 Записывает в c1 значение sqrt(1. - t * t)
72 Записывает в c значение 1. + c1 * cos(lp_lon *= .5)
73 Записывает в x1 значение sin(lp_lon) * c1 / c
74 Записывает в y1 значение t / c
75 Записывает в xy_x значение M * x1 * (3. + (x12 = x1 * x1) - 3. * (y12 = y1 * y1))
76 Записывает в xy_y значение M * y1 * (3. + 3. * x12 - y12)
```

<a id="sym-1655084"></a>

## boost::geometry::projections::detail::august::base_august_spheroid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/august.hpp, строка 79 · function

```
std::string boost::geometry::projections::detail::august::base_august_spheroid::get_name()
```

AST · строки 79–82

```
81 Возвращает "august_spheroid"
```

<a id="sym-1655085"></a>

## boost::geometry::projections::detail::august::setup_august

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/august.hpp, строка 88 · function

```
void boost::geometry::projections::detail::august::setup_august(Parameters & par)
```

AST · строки 88–91

```
90 Записывает в par.es значение 0.
```

<a id="sym-1655086"></a>

## boost::geometry::projections::august_spheroid::august_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/august.hpp, строка 113 · function

```
boost::geometry::projections::august_spheroid::august_spheroid(Params const &,Parameters & par)
```

Передаёт управление detail::august::setup_august с аргументами par. Сам вызов записан как отдельная инструкция.

AST · строки 113–116

```
115 Вызывает detail::august::setup_august(par)
```

<a id="sym-1655087"></a>

## boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_F

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/august.hpp, строка 124 · function

```
boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_F(srs::spar::proj_august,august_spheroid)
```

Текст тела в диапазоне Ctags · строки 124–132

```
131 Строка реализации — BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(august, august_entry)
```

<a id="sym-1655088"></a>

## boost::geometry::projections::detail::bacon::base_bacon_spheroid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/bacon.hpp, строка 75 · function

```
void boost::geometry::projections::detail::bacon::base_bacon_spheroid::fwd(Parameters const &,T const & lp_lon,T const & lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 75–93

```
77 Объявляет — static const T half_pi = detail::half_pi<T>();
78 Объявляет — static const T half_pi_sqr = detail::half_pi_sqr<T>();
80 Объявляет — T ax, f;
82 Записывает в xy_y значение this->m_proj_parm.bacn ? half_pi * sin(lp_lat) : lp_lat
83 Если ((ax = fabs(lp_lon)) >= epsilon)
84   Если (this->m_proj_parm.ortl && ax >= half_pi)
85     Записывает в xy_x значение sqrt(half_pi_sqr - lp_lat * lp_lat + epsilon) + ax - half_pi
86   Иначе
87     Записывает в f значение 0.5 * (half_pi_sqr / ax + ax)
88     Записывает в xy_x значение ax - f + sqrt(f * f - xy_y * xy_y)
90   Если (lp_lon < 0.)
90     Записывает в xy_x значение - xy_x
91 Иначе
92   Записывает в xy_x значение 0.
```

<a id="sym-1655089"></a>

## boost::geometry::projections::detail::bacon::base_bacon_spheroid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/bacon.hpp, строка 95 · function

```
std::string boost::geometry::projections::detail::bacon::base_bacon_spheroid::get_name()
```

AST · строки 95–98

```
97 Возвращает "bacon_spheroid"
```

<a id="sym-1655090"></a>

## boost::geometry::projections::detail::bacon::setup_apian

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/bacon.hpp, строка 104 · function

```
void boost::geometry::projections::detail::bacon::setup_apian(Parameters & par,par_bacon & proj_parm)
```

AST · строки 104–108

```
106 Записывает в proj_parm.bacn значение proj_parm.ortl = false
107 Записывает в par.es значение 0.
```

<a id="sym-1655091"></a>

## boost::geometry::projections::detail::bacon::setup_ortel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/bacon.hpp, строка 112 · function

```
void boost::geometry::projections::detail::bacon::setup_ortel(Parameters & par,par_bacon & proj_parm)
```

AST · строки 112–117

```
114 Записывает в proj_parm.bacn значение false
115 Записывает в proj_parm.ortl значение true
116 Записывает в par.es значение 0.
```

<a id="sym-1655092"></a>

## boost::geometry::projections::detail::bacon::setup_bacon

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/bacon.hpp, строка 121 · function

```
void boost::geometry::projections::detail::bacon::setup_bacon(Parameters & par,par_bacon & proj_parm)
```

AST · строки 121–126

```
123 Записывает в proj_parm.bacn значение true
124 Записывает в proj_parm.ortl значение false
125 Записывает в par.es значение 0.
```

<a id="sym-1655093"></a>

## boost::geometry::projections::apian_spheroid::apian_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/bacon.hpp, строка 148 · function

```
boost::geometry::projections::apian_spheroid::apian_spheroid(Params const &,Parameters & par)
```

Передаёт управление detail::bacon::setup_apian с аргументами par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 148–151

```
150 Вызывает detail::bacon::setup_apian(par, this->m_proj_parm)
```

<a id="sym-1655094"></a>

## boost::geometry::projections::ortel_spheroid::ortel_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/bacon.hpp, строка 171 · function

```
boost::geometry::projections::ortel_spheroid::ortel_spheroid(Params const &,Parameters & par)
```

Передаёт управление detail::bacon::setup_ortel с аргументами par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 171–174

```
173 Вызывает detail::bacon::setup_ortel(par, this->m_proj_parm)
```

<a id="sym-1655095"></a>

## boost::geometry::projections::bacon_spheroid::bacon_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/bacon.hpp, строка 194 · function

```
boost::geometry::projections::bacon_spheroid::bacon_spheroid(Params const &,Parameters & par)
```

Передаёт управление detail::bacon::setup_bacon с аргументами par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 194–197

```
196 Вызывает detail::bacon::setup_bacon(par, this->m_proj_parm)
```

<a id="sym-1655096"></a>

## boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_F

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/bacon.hpp, строка 205 · function

```
boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_F(srs::spar::proj_apian,apian_spheroid)
```

Границы Ctags с фрагментами · строки 205–219

```
216 Вызывает BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(apian, apian_entry)
217 Вызывает BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(ortel, ortel_entry)
218 Вызывает BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(bacon, bacon_entry)
```

<a id="sym-1655097"></a>

## boost::geometry::projections::detail::bipc::base_bipc_spheroid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/bipc.hpp, строка 94 · function

```
void boost::geometry::projections::detail::bipc::base_bipc_spheroid::fwd(Parameters const &,T const & lp_lon,T const & lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 94–164

```
96 Объявляет — static const T half_pi = detail::half_pi<T>();
97 Объявляет — static const T pi = detail::pi<T>();
99 Объявляет — T cphi, sphi, tphi, t, al, Az, z, Av, cdlam, sdlam, r;
100 Объявляет — int tag;
102 Записывает в cphi значение cos(lp_lat)
103 Записывает в sphi значение sin(lp_lat)
104 Записывает в cdlam значение cos(sdlam = lamB - lp_lon)
105 Записывает в sdlam значение sin(sdlam)
106 Если (fabs(fabs(lp_lat) - half_pi) < epsilon10)
107   Записывает в Az значение lp_lat < 0. ? pi : 0.
108   Записывает в tphi значение HUGE_VAL
109 Иначе
110   Записывает в tphi значение sphi / cphi
111   Записывает в Az значение atan2(sdlam , C45 * (tphi - cdlam))
113 Если ( (tag = (Az > Azba)) )
114   Записывает в cdlam значение cos(sdlam = lp_lon + R110)
115   Записывает в sdlam значение sin(sdlam)
116   Записывает в z значение S20 * sphi + C20 * cphi * cdlam
117   Если (fabs(z) > 1.)
118     Если (fabs(z) > one_plus_eps)
119       Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_tolerance_condition) )
120     Иначе
121       Записывает в z значение z < 0. ? -1. : 1.
122   Иначе
123     Записывает в z значение acos(z)
124   Если (tphi != HUGE_VAL)
125     Записывает в Az значение atan2(sdlam, (C20 * tphi - S20 * cdlam))
126   Записывает в Av значение Azab
127   Записывает в xy_y значение rhoc
128 Иначе
129   Записывает в z значение S45 * (sphi + cphi * cdlam)
130   Если (fabs(z) > 1.)
131     Если (fabs(z) > one_plus_eps)
132       Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_tolerance_condition) )
133     Иначе
134       Записывает в z значение z < 0. ? -1. : 1.
135   Иначе
136     Записывает в z значение acos(z)
137   Записывает в Av значение Azba
138   Записывает в xy_y значение -rhoc
140 Если (z < 0.)
141   Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_tolerance_condition) )
143 Записывает в r значение F * (t = math::pow(tan(T(0.5) * z), n))
144 Если ((al = .5 * (R104 - z)) < 0.)
145   Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_tolerance_condition) )
147 Записывает в al значение (t + math::pow(al, n)) / const_T
148 Если (fabs(al) > 1.)
149   Если (fabs(al) > one_plus_eps)
150     Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_tolerance_condition) )
151   Иначе
152     Записывает в al значение al < 0. ? -1. : 1.
153 Иначе
154   Записывает в al значение acos(al)
155 Если (fabs(t = n * (Av - Az)) < al)
156   Обновляет r операцией /= с cos(al + (tag ? t : -t))
157 Записывает в xy_x значение r * sin(t)
158 Обновляет xy_y операцией += с (tag ? -r : r) * cos(t)
159 Если (this->m_proj_parm.noskew)
160   Записывает в t значение xy_x
161   Записывает в xy_x значение -xy_x * cAzc - xy_y * sAzc
162   Записывает в xy_y значение -xy_y * cAzc + t * sAzc
```

<a id="sym-1655098"></a>

## boost::geometry::projections::detail::bipc::base_bipc_spheroid::inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/bipc.hpp, строка 168 · function

```
void boost::geometry::projections::detail::bipc::base_bipc_spheroid::inv(Parameters const &,T xy_x,T xy_y,T & lp_lon,T & lp_lat) const
```

AST · строки 168–210

```
170 Объявляет — T t, r, rp, rl, al, z, fAz, Az, s, c, Av;
171 Объявляет — int neg, i;
173 Если (this->m_proj_parm.noskew)
174   Записывает в t значение xy_x
175   Записывает в xy_x значение -xy_x * cAzc + xy_y * sAzc
176   Записывает в xy_y значение -xy_y * cAzc - t * sAzc
178 Если ( (neg = (xy_x < 0.)) )
179   Записывает в xy_y значение rhoc - xy_y
180   Записывает в s значение S20
181   Записывает в c значение C20
182   Записывает в Av значение Azab
183 Иначе
184   Обновляет xy_y операцией += с rhoc
185   Записывает в s значение S45
186   Записывает в c значение C45
187   Записывает в Av значение Azba
189 Записывает в rl значение rp = r = boost::math::hypot(xy_x, xy_y)
190 Записывает в fAz значение fabs(Az = atan2(xy_x, xy_y))
191 Цикл — for (i = n_iter; i ; --i)
192   Записывает в z значение 2. * atan(math::pow(r / F,T(1) / n))
193   Записывает в al значение acos((math::pow(tan(T(0.5) * z), n) + math::pow(tan(T(0.5) * (R104 - z)), n)) / const_T)
195   Если (fAz < al)
196     Записывает в r значение rp * cos(al + (neg ? Az : -Az))
197   Если (fabs(rl - r) < epsilon)
198     Выходит из ближайшего цикла или switch — break;
199   Записывает в rl значение r
201 Если (! i)
202   Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_tolerance_condition) )
203 Записывает в Az значение Av - Az / n
204 Записывает в lp_lat значение asin(s * cos(z) + c * sin(z) * cos(Az))
205 Записывает в lp_lon значение atan2(sin(Az), c / tan(z) - s * cos(Az))
206 Если (neg)
207   Обновляет lp_lon операцией -= с R110
208 Иначе
209   Записывает в lp_lon значение lamB - lp_lon
```

<a id="sym-1655099"></a>

## boost::geometry::projections::detail::bipc::base_bipc_spheroid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/bipc.hpp, строка 212 · function

```
std::string boost::geometry::projections::detail::bipc::base_bipc_spheroid::get_name()
```

AST · строки 212–215

```
214 Возвращает "bipc_spheroid"
```

<a id="sym-1655100"></a>

## boost::geometry::projections::detail::bipc::setup_bipc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/bipc.hpp, строка 221 · function

```
void boost::geometry::projections::detail::bipc::setup_bipc(Params const & params,Parameters & par,par_bipc & proj_parm)
```

AST · строки 221–225

```
223 Записывает в proj_parm.noskew значение pj_get_param_b<srs::spar::ns>(params, "ns", srs::dpar::ns)
224 Записывает в par.es значение 0.
```

<a id="sym-1655101"></a>

## boost::geometry::projections::bipc_spheroid::bipc_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/bipc.hpp, строка 248 · function

```
boost::geometry::projections::bipc_spheroid::bipc_spheroid(Params const & params,Parameters & par)
```

Передаёт управление detail::bipc::setup_bipc с аргументами params, par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 248–251

```
250 Вызывает detail::bipc::setup_bipc(params, par, this->m_proj_parm)
```

<a id="sym-1655102"></a>

## boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/bipc.hpp, строка 259 · function

```
boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI(srs::spar::proj_bipc,bipc_spheroid)
```

Текст тела в диапазоне Ctags · строки 259–267

```
266 Строка реализации — BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(bipc, bipc_entry)
```

<a id="sym-1655103"></a>

## boost::geometry::projections::detail::boggs::base_boggs_spheroid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/boggs.hpp, строка 70 · function

```
void boost::geometry::projections::detail::boggs::base_boggs_spheroid::fwd(Parameters const &,T const & lp_lon,T const & lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 70–93

```
72 Объявляет — static const T half_pi = detail::half_pi<T>();
73 Объявляет — static const T pi = detail::pi<T>();
74 Объявляет — static const T root_two = boost::math::constants::root_two<T>();
76 Объявляет — T theta, th1, c;
77 Объявляет — int i;
79 Записывает в theta значение lp_lat
80 Если (fabs(fabs(lp_lat) - half_pi) < epsilon)
81   Записывает в xy_x значение 0.
82 Иначе
83   Записывает в c значение sin(theta) * pi
84   Цикл — for (i = n_iter; i; --i)
85     Обновляет theta операцией -= с th1 = (theta + sin(theta) - c) / (1. + cos(theta))
87     Если (fabs(th1) < epsilon)
87       Выходит из ближайшего цикла или switch — break;
89   Обновляет theta операцией *= с 0.5
90   Записывает в xy_x значение FXC * lp_lon / (1. / cos(lp_lat) + FXC2 / cos(theta))
92 Записывает в xy_y значение FYC * (lp_lat + root_two * sin(theta))
```

<a id="sym-1655104"></a>

## boost::geometry::projections::detail::boggs::base_boggs_spheroid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/boggs.hpp, строка 95 · function

```
std::string boost::geometry::projections::detail::boggs::base_boggs_spheroid::get_name()
```

AST · строки 95–98

```
97 Возвращает "boggs_spheroid"
```

<a id="sym-1655105"></a>

## boost::geometry::projections::detail::boggs::setup_boggs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/boggs.hpp, строка 104 · function

```
void boost::geometry::projections::detail::boggs::setup_boggs(Parameters & par)
```

AST · строки 104–107

```
106 Записывает в par.es значение 0.
```

<a id="sym-1655106"></a>

## boost::geometry::projections::boggs_spheroid::boggs_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/boggs.hpp, строка 129 · function

```
boost::geometry::projections::boggs_spheroid::boggs_spheroid(Params const &,Parameters & par)
```

Передаёт управление detail::boggs::setup_boggs с аргументами par. Сам вызов записан как отдельная инструкция.

AST · строки 129–132

```
131 Вызывает detail::boggs::setup_boggs(par)
```

<a id="sym-1655107"></a>

## boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_F

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/boggs.hpp, строка 140 · function

```
boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_F(srs::spar::proj_boggs,boggs_spheroid)
```

Передаёт управление BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY с аргументами boggs, boggs_entry. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 140–148

```
147 Вызывает BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(boggs, boggs_entry)
```

<a id="sym-1655108"></a>

## boost::geometry::projections::detail::bonne::base_bonne_ellipsoid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/bonne.hpp, строка 82 · function

```
void boost::geometry::projections::detail::bonne::base_bonne_ellipsoid::fwd(Parameters const & par,T const & lp_lon,T const & lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 82–90

```
84 Объявляет — T rh, E, c;
86 Записывает в rh значение this->m_proj_parm.am1 + this->m_proj_parm.m1 - pj_mlfn(lp_lat, E = sin(lp_lat), c = cos(lp_lat), this->m_proj_parm.en)
87 Записывает в E значение c * lp_lon / (rh * sqrt(1. - par.es * E * E))
88 Записывает в xy_x значение rh * sin(E)
89 Записывает в xy_y значение this->m_proj_parm.am1 - rh * cos(E)
```

<a id="sym-1655109"></a>

## boost::geometry::projections::detail::bonne::base_bonne_ellipsoid::inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/bonne.hpp, строка 94 · function

```
void boost::geometry::projections::detail::bonne::base_bonne_ellipsoid::inv(Parameters const & par,T const & xy_x,T xy_y,T & lp_lon,T & lp_lat) const
```

AST · строки 94–110

```
96 Объявляет — static const T half_pi = detail::half_pi<T>();
98 Объявляет — T s, rh;
100 Записывает в rh значение boost::math::hypot(xy_x, xy_y = this->m_proj_parm.am1 - xy_y)
101 Записывает в lp_lat значение pj_inv_mlfn(this->m_proj_parm.am1 + this->m_proj_parm.m1 - rh, par.es, this->m_proj_parm.en)
102 Если ((s = fabs(lp_lat)) < half_pi)
103   Записывает в s значение sin(lp_lat)
104   Записывает в lp_lon значение rh * atan2(xy_x, xy_y) * sqrt(1. - par.es * s * s) / cos(lp_lat)
106 Иначе
106   Если (fabs(s - half_pi) <= epsilon10)
107     Записывает в lp_lon значение 0.
108   Иначе
109     Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_tolerance_condition) )
```

<a id="sym-1655110"></a>

## boost::geometry::projections::detail::bonne::base_bonne_ellipsoid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/bonne.hpp, строка 112 · function

```
std::string boost::geometry::projections::detail::bonne::base_bonne_ellipsoid::get_name()
```

AST · строки 112–115

```
114 Возвращает "bonne_ellipsoid"
```

<a id="sym-1655111"></a>

## boost::geometry::projections::detail::bonne::base_bonne_spheroid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/bonne.hpp, строка 126 · function

```
void boost::geometry::projections::detail::bonne::base_bonne_spheroid::fwd(Parameters const &,T const & lp_lon,T const & lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 126–136

```
128 Объявляет — T E, rh;
130 Записывает в rh значение this->m_proj_parm.cphi1 + this->m_proj_parm.phi1 - lp_lat
131 Если (fabs(rh) > epsilon10)
132   Записывает в xy_x значение rh * sin(E = lp_lon * cos(lp_lat) / rh)
133   Записывает в xy_y значение this->m_proj_parm.cphi1 - rh * cos(E)
134 Иначе
135   Записывает в xy_x значение xy_y = 0.
```

<a id="sym-1655112"></a>

## boost::geometry::projections::detail::bonne::base_bonne_spheroid::inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/bonne.hpp, строка 140 · function

```
void boost::geometry::projections::detail::bonne::base_bonne_spheroid::inv(Parameters const &,T const & xy_x,T xy_y,T & lp_lon,T & lp_lat) const
```

AST · строки 140–155

```
142 Объявляет — static const T half_pi = detail::half_pi<T>();
144 Объявляет — T rh;
146 Записывает в rh значение boost::math::hypot(xy_x, xy_y = this->m_proj_parm.cphi1 - xy_y)
147 Записывает в lp_lat значение this->m_proj_parm.cphi1 + this->m_proj_parm.phi1 - rh
148 Если (fabs(lp_lat) > half_pi)
149   Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_tolerance_condition) )
151 Если (fabs(fabs(lp_lat) - half_pi) <= epsilon10)
152   Записывает в lp_lon значение 0.
153 Иначе
154   Записывает в lp_lon значение rh * atan2(xy_x, xy_y) / cos(lp_lat)
```

<a id="sym-1655113"></a>

## boost::geometry::projections::detail::bonne::base_bonne_spheroid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/bonne.hpp, строка 157 · function

```
std::string boost::geometry::projections::detail::bonne::base_bonne_spheroid::get_name()
```

AST · строки 157–160

```
159 Возвращает "bonne_spheroid"
```

<a id="sym-1655114"></a>

## boost::geometry::projections::detail::bonne::setup_bonne

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/bonne.hpp, строка 166 · function

```
void boost::geometry::projections::detail::bonne::setup_bonne(Params const & params,Parameters const & par,par_bonne<T> & proj_parm)
```

AST · строки 166–187

```
168 Объявляет — static const T half_pi = detail::half_pi<T>();
170 Объявляет — T c;
172 Записывает в proj_parm.phi1 значение pj_get_param_r<T, srs::spar::lat_1>(params, "lat_1", srs::dpar::lat_1)
173 Если (fabs(proj_parm.phi1) < epsilon10)
174   Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_lat1_is_zero) )
176 Если (par.es != 0.0)
177   Записывает в proj_parm.en значение pj_enfn<T>(par.es)
178   Записывает в proj_parm.m1 значение pj_mlfn(proj_parm.phi1, proj_parm.am1 = sin(proj_parm.phi1), c = cos(proj_parm.phi1), proj_parm.en)
180   Записывает в proj_parm.am1 значение c / (sqrt(1. - par.es * proj_parm.am1 * proj_parm.am1) * proj_parm.am1)
181 Иначе
182   Если (fabs(proj_parm.phi1) + epsilon10 >= half_pi)
183     Записывает в proj_parm.cphi1 значение 0.
184   Иначе
185     Записывает в proj_parm.cphi1 значение 1. / tan(proj_parm.phi1)
```

<a id="sym-1655115"></a>

## boost::geometry::projections::bonne_ellipsoid::bonne_ellipsoid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/bonne.hpp, строка 211 · function

```
boost::geometry::projections::bonne_ellipsoid::bonne_ellipsoid(Params const & params,Parameters const & par)
```

Передаёт управление detail::bonne::setup_bonne с аргументами params, par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 211–214

```
213 Вызывает detail::bonne::setup_bonne(params, par, this->m_proj_parm)
```

<a id="sym-1655116"></a>

## boost::geometry::projections::bonne_spheroid::bonne_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/bonne.hpp, строка 236 · function

```
boost::geometry::projections::bonne_spheroid::bonne_spheroid(Params const & params,Parameters const & par)
```

Передаёт управление detail::bonne::setup_bonne с аргументами params, par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 236–239

```
238 Вызывает detail::bonne::setup_bonne(params, par, this->m_proj_parm)
```

<a id="sym-1655117"></a>

## boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/bonne.hpp, строка 247 · function

```
boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI2(srs::spar::proj_bonne,bonne_spheroid,bonne_ellipsoid)
```

Передаёт управление BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY с аргументами bonne, bonne_entry. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 247–255

```
254 Вызывает BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(bonne, bonne_entry)
```

<a id="sym-1655118"></a>

## boost::geometry::projections::detail::cass::C1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/cass.hpp, строка 69 · function

```
T boost::geometry::projections::detail::cass::C1()
```

AST · строки 69–69

```
69 Возвращает .16666666666666666666666666666666666666
```

<a id="sym-1655119"></a>

## boost::geometry::projections::detail::cass::C2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/cass.hpp, строка 71 · function

```
T boost::geometry::projections::detail::cass::C2()
```

AST · строки 71–71

```
71 Возвращает .00833333333333333333333333333333333333
```

<a id="sym-1655120"></a>

## boost::geometry::projections::detail::cass::C3

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/cass.hpp, строка 73 · function

```
T boost::geometry::projections::detail::cass::C3()
```

AST · строки 73–73

```
73 Возвращает .04166666666666666666666666666666666666
```

<a id="sym-1655121"></a>

## boost::geometry::projections::detail::cass::C4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/cass.hpp, строка 75 · function

```
T boost::geometry::projections::detail::cass::C4()
```

AST · строки 75–75

```
75 Возвращает .33333333333333333333333333333333333333
```

<a id="sym-1655122"></a>

## boost::geometry::projections::detail::cass::C5

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/cass.hpp, строка 77 · function

```
T boost::geometry::projections::detail::cass::C5()
```

AST · строки 77–77

```
77 Возвращает .06666666666666666666666666666666666666
```

<a id="sym-1655123"></a>

## boost::geometry::projections::detail::cass::base_cass_ellipsoid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/cass.hpp, строка 94 · function

```
void boost::geometry::projections::detail::cass::base_cass_ellipsoid::fwd(Parameters const & par,T const & lp_lon,T const & lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 94–120

```
97 Объявляет — static T const C1 = cass::C1<T>();
98 Объявляет — static T const C2 = cass::C2<T>();
99 Объявляет — static T const C3 = cass::C3<T>();
101 Объявляет — T sinlplat = sin(lp_lat);
102 Объявляет — T c = cos(lp_lat);
103 Записывает в xy_y значение pj_mlfn(lp_lat, sinlplat, c, this->m_proj_parm.en)
104 Объявляет — T n_square = 1./(1. - par.es * sinlplat * sinlplat);
105 Объявляет — T n = sqrt(n_square);
106 Объявляет — T tn = tan(lp_lat);
107 Объявляет — T t = tn * tn;
108 Объявляет — T a1 = lp_lon * c;
109 Обновляет c операцией *= с par.es * c / (1 - par.es)
110 Объявляет — T a2 = a1 * a1;
111 Записывает в xy_x значение n * a1 * (1. - a2 * t * (C1 - (8. - t + 8. * c) * a2 * C2))
113 Обновляет xy_y операцией -= с this->m_proj_parm.m0 - n * tn * a2 * (.5 + (5. - t + 6. * c) * a2 * C3)
115 Если ( this->m_proj_parm.hyperbolic )
117   Объявляет — T const rho = n_square * (1. - par.es) * n;
118   Обновляет xy_y операцией -= с xy_y * xy_y * xy_y / (6 * rho * n)
```

<a id="sym-1655124"></a>

## boost::geometry::projections::detail::cass::base_cass_ellipsoid::inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/cass.hpp, строка 124 · function

```
void boost::geometry::projections::detail::cass::base_cass_ellipsoid::inv(Parameters const & par,T const & xy_x,T const & xy_y,T & lp_lon,T & lp_lat) const
```

AST · строки 124–152

```
127 Объявляет — static const T C3 = cass::C3<T>();
128 Объявляет — static const T C4 = cass::C4<T>();
129 Объявляет — static const T C5 = cass::C5<T>();
131 Объявляет — T ph1;
133 Записывает в ph1 значение pj_inv_mlfn(this->m_proj_parm.m0 + xy_y, par.es, this->m_proj_parm.en)
134 Объявляет — T tn = tan(ph1);
134 Объявляет — T t = tn * tn;
135 Объявляет — T n = sin(ph1);
136 Объявляет — T r = 1. / (1. - par.es * n * n);
137 Записывает в n значение sqrt(r)
138 Обновляет r операцией *= с (1. - par.es) * n
139 Объявляет — T dd = xy_x / n;
140 Объявляет — T d2 = dd * dd;
141 Записывает в lp_lat значение ph1 - (n * tn / r) * d2 * (.5 - (1. + 3. * t) * d2 * C3)
143 Записывает в lp_lon значение dd * (1. + t * d2 * (-C4 + (1. + 3. * t) * d2 * C5)) / cos(ph1)
145 Если ( this->m_proj_parm.hyperbolic )
150   Вызывает pj_generic_inverse_2d(xy_x, xy_y, par, this, lp_lat, lp_lon)
```

<a id="sym-1655125"></a>

## boost::geometry::projections::detail::cass::base_cass_ellipsoid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/cass.hpp, строка 154 · function

```
std::string boost::geometry::projections::detail::cass::base_cass_ellipsoid::get_name()
```

AST · строки 154–157

```
156 Возвращает "cass_ellipsoid"
```

<a id="sym-1655126"></a>

## boost::geometry::projections::detail::cass::base_cass_spheroid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/cass.hpp, строка 168 · function

```
void boost::geometry::projections::detail::cass::base_cass_spheroid::fwd(Parameters const & par,T const & lp_lon,T const & lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 168–173

```
171 Записывает в xy_x значение asin(cos(lp_lat) * sin(lp_lon))
172 Записывает в xy_y значение atan2(tan(lp_lat) , cos(lp_lon)) - par.phi0
```

<a id="sym-1655127"></a>

## boost::geometry::projections::detail::cass::base_cass_spheroid::inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/cass.hpp, строка 177 · function

```
void boost::geometry::projections::detail::cass::base_cass_spheroid::inv(Parameters const & par,T const & xy_x,T const & xy_y,T & lp_lon,T & lp_lat) const
```

AST · строки 177–183

```
180 Объявляет — T dd = xy_y + par.phi0;
181 Записывает в lp_lat значение asin(sin(dd) * cos(xy_x))
182 Записывает в lp_lon значение atan2(tan(xy_x), cos(dd))
```

<a id="sym-1655128"></a>

## boost::geometry::projections::detail::cass::base_cass_spheroid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/cass.hpp, строка 185 · function

```
std::string boost::geometry::projections::detail::cass::base_cass_spheroid::get_name()
```

AST · строки 185–188

```
187 Возвращает "cass_spheroid"
```

<a id="sym-1655129"></a>

## boost::geometry::projections::detail::cass::setup_cass

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/cass.hpp, строка 194 · function

```
void boost::geometry::projections::detail::cass::setup_cass(Params const & params,Parameters & par,par_cass<T> & proj_parm)
```

AST · строки 194–205

```
196 Если (par.es)
197   Записывает в proj_parm.en значение pj_enfn<T>(par.es)
198   Записывает в proj_parm.m0 значение pj_mlfn(par.phi0, sin(par.phi0), cos(par.phi0), proj_parm.en)
199 Иначе
201 Записывает в proj_parm.hyperbolic значение false
202 Если (pj_param_exists<srs::spar::hyperbolic>(params, "hyperbolic", srs::dpar::hyperbolic))
203   Записывает в proj_parm.hyperbolic значение true
```

<a id="sym-1655130"></a>

## boost::geometry::projections::cass_ellipsoid::cass_ellipsoid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/cass.hpp, строка 227 · function

```
boost::geometry::projections::cass_ellipsoid::cass_ellipsoid(Params const & params,Parameters const & par)
```

Передаёт управление detail::cass::setup_cass с аргументами params, par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 227–230

```
229 Вызывает detail::cass::setup_cass(params, par, this->m_proj_parm)
```

<a id="sym-1655131"></a>

## boost::geometry::projections::cass_spheroid::cass_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/cass.hpp, строка 250 · function

```
boost::geometry::projections::cass_spheroid::cass_spheroid(Params const & params,Parameters const & par)
```

Передаёт управление detail::cass::setup_cass с аргументами params, par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 250–253

```
252 Вызывает detail::cass::setup_cass(params, par, this->m_proj_parm)
```

<a id="sym-1655132"></a>

## boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/cass.hpp, строка 261 · function

```
boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI2(srs::spar::proj_cass,cass_spheroid,cass_ellipsoid)
```

Передаёт управление BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY с аргументами cass, cass_entry. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 261–270

```
269 Вызывает BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(cass, cass_entry)
```

<a id="sym-1655133"></a>

## boost::geometry::projections::detail::cc::base_cc_spheroid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/cc.hpp, строка 66 · function

```
void boost::geometry::projections::detail::cc::base_cc_spheroid::fwd(Parameters const &,T const & lp_lon,T const & lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 66–75

```
68 Объявляет — static const T half_pi = detail::half_pi<T>();
70 Если (fabs(fabs(lp_lat) - half_pi) <= epsilon10)
71   Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_tolerance_condition) )
73 Записывает в xy_x значение lp_lon
74 Записывает в xy_y значение tan(lp_lat)
```

<a id="sym-1655134"></a>

## boost::geometry::projections::detail::cc::base_cc_spheroid::inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/cc.hpp, строка 79 · function

```
void boost::geometry::projections::detail::cc::base_cc_spheroid::inv(Parameters const &,T const & xy_x,T const & xy_y,T & lp_lon,T & lp_lat) const
```

AST · строки 79–83

```
81 Записывает в lp_lat значение atan(xy_y)
82 Записывает в lp_lon значение xy_x
```

<a id="sym-1655135"></a>

## boost::geometry::projections::detail::cc::base_cc_spheroid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/cc.hpp, строка 85 · function

```
std::string boost::geometry::projections::detail::cc::base_cc_spheroid::get_name()
```

AST · строки 85–88

```
87 Возвращает "cc_spheroid"
```

<a id="sym-1655136"></a>

## boost::geometry::projections::detail::cc::setup_cc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/cc.hpp, строка 94 · function

```
void boost::geometry::projections::detail::cc::setup_cc(Parameters & par)
```

AST · строки 94–97

```
96 Записывает в par.es значение 0.
```

<a id="sym-1655137"></a>

## boost::geometry::projections::cc_spheroid::cc_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/cc.hpp, строка 118 · function

```
boost::geometry::projections::cc_spheroid::cc_spheroid(Params const &,Parameters & par)
```

Передаёт управление detail::cc::setup_cc с аргументами par. Сам вызов записан как отдельная инструкция.

AST · строки 118–121

```
120 Вызывает detail::cc::setup_cc(par)
```

<a id="sym-1655138"></a>

## boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/cc.hpp, строка 129 · function

```
boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI(srs::spar::proj_cc,cc_spheroid)
```

Передаёт управление BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY с аргументами cc, cc_entry. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 129–137

```
136 Вызывает BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(cc, cc_entry)
```

<a id="sym-1655139"></a>

## boost::geometry::projections::detail::cea::base_cea_ellipsoid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/cea.hpp, строка 78 · function

```
void boost::geometry::projections::detail::cea::base_cea_ellipsoid::fwd(Parameters const & par,T const & lp_lon,T const & lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 78–82

```
80 Записывает в xy_x значение par.k0 * lp_lon
81 Записывает в xy_y значение .5 * pj_qsfn(sin(lp_lat), par.e, par.one_es) / par.k0
```

<a id="sym-1655140"></a>

## boost::geometry::projections::detail::cea::base_cea_ellipsoid::inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/cea.hpp, строка 86 · function

```
void boost::geometry::projections::detail::cea::base_cea_ellipsoid::inv(Parameters const & par,T const & xy_x,T const & xy_y,T & lp_lon,T & lp_lat) const
```

AST · строки 86–90

```
88 Записывает в lp_lat значение pj_authlat(asin( 2. * xy_y * par.k0 / this->m_proj_parm.qp), this->m_proj_parm.apa)
89 Записывает в lp_lon значение xy_x / par.k0
```

<a id="sym-1655141"></a>

## boost::geometry::projections::detail::cea::base_cea_ellipsoid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/cea.hpp, строка 92 · function

```
std::string boost::geometry::projections::detail::cea::base_cea_ellipsoid::get_name()
```

AST · строки 92–95

```
94 Возвращает "cea_ellipsoid"
```

<a id="sym-1655142"></a>

## boost::geometry::projections::detail::cea::base_cea_spheroid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/cea.hpp, строка 106 · function

```
void boost::geometry::projections::detail::cea::base_cea_spheroid::fwd(Parameters const & par,T const & lp_lon,T const & lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 106–110

```
108 Записывает в xy_x значение par.k0 * lp_lon
109 Записывает в xy_y значение sin(lp_lat) / par.k0
```

<a id="sym-1655143"></a>

## boost::geometry::projections::detail::cea::base_cea_spheroid::inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/cea.hpp, строка 114 · function

```
void boost::geometry::projections::detail::cea::base_cea_spheroid::inv(Parameters const & par,T const & xy_x,T xy_y,T & lp_lon,T & lp_lat) const
```

AST · строки 114–128

```
116 Объявляет — static const T half_pi = detail::half_pi<T>();
118 Объявляет — T t;
120 Если ((t = fabs(xy_y *= par.k0)) - epsilon <= 1.)
121   Если (t >= 1.)
122     Записывает в lp_lat значение xy_y < 0. ? -half_pi : half_pi
123   Иначе
124     Записывает в lp_lat значение asin(xy_y)
125   Записывает в lp_lon значение xy_x / par.k0
126 Иначе
127   Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_tolerance_condition) )
```

<a id="sym-1655144"></a>

## boost::geometry::projections::detail::cea::base_cea_spheroid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/cea.hpp, строка 130 · function

```
std::string boost::geometry::projections::detail::cea::base_cea_spheroid::get_name()
```

AST · строки 130–133

```
132 Возвращает "cea_spheroid"
```

<a id="sym-1655145"></a>

## boost::geometry::projections::detail::cea::setup_cea

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/cea.hpp, строка 139 · function

```
void boost::geometry::projections::detail::cea::setup_cea(Params const & params,Parameters & par,par_cea<T> & proj_parm)
```

AST · строки 139–157

```
141 Объявляет — T t = 0;
143 Если (pj_param_r<srs::spar::lat_ts>(params, "lat_ts", srs::dpar::lat_ts, t))
144   Записывает в par.k0 значение cos(t)
145   Если (par.k0 < 0.)
146     Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_lat_ts_larger_than_90) )
149 Если (par.es != 0.0)
150   Записывает в t значение sin(t)
151   Обновляет par.k0 операцией /= с sqrt(1. - par.es * t * t)
152   Записывает в par.e значение sqrt(par.es)
153   Записывает в proj_parm.apa значение pj_authset<T>(par.es)
155   Записывает в proj_parm.qp значение pj_qsfn(T(1), par.e, par.one_es)
```

<a id="sym-1655146"></a>

## boost::geometry::projections::cea_ellipsoid::cea_ellipsoid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/cea.hpp, строка 181 · function

```
boost::geometry::projections::cea_ellipsoid::cea_ellipsoid(Params const & params,Parameters & par)
```

Передаёт управление detail::cea::setup_cea с аргументами params, par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 181–184

```
183 Вызывает detail::cea::setup_cea(params, par, this->m_proj_parm)
```

<a id="sym-1655147"></a>

## boost::geometry::projections::cea_spheroid::cea_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/cea.hpp, строка 206 · function

```
boost::geometry::projections::cea_spheroid::cea_spheroid(Params const & params,Parameters & par)
```

Передаёт управление detail::cea::setup_cea с аргументами params, par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 206–209

```
208 Вызывает detail::cea::setup_cea(params, par, this->m_proj_parm)
```

<a id="sym-1655148"></a>

## boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/cea.hpp, строка 217 · function

```
boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI2(srs::spar::proj_cea,cea_spheroid,cea_ellipsoid)
```

Передаёт управление BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY с аргументами cea, cea_entry. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 217–225

```
224 Вызывает BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(cea, cea_entry)
```

<a id="sym-1655149"></a>

## boost::geometry::projections::detail::chamb::vect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/chamb.hpp, строка 88 · function

```
vect_ra<T> boost::geometry::projections::detail::chamb::vect(T const & dphi,T const & c1,T const & s1,T const & c2,T const & s2,T const & dlam)
```

AST · строки 88–106

```
90 Объявляет — vect_ra<T> v;
91 Объявляет — T cdl, dp, dl;
93 Записывает в cdl значение cos(dlam)
94 Если (fabs(dphi) > 1. || fabs(dlam) > 1.)
95   Записывает в v.r значение aacos(s1 * s2 + c1 * c2 * cdl)
96 Иначе
97   Записывает в dp значение sin(.5 * dphi)
98   Записывает в dl значение sin(.5 * dlam)
99   Записывает в v.r значение 2. * aasin(sqrt(dp * dp + c1 * c2 * dl * dl))
101 Если (fabs(v.r) > tolerance)
102   Записывает в v.Az значение atan2(c2 * sin(dlam), c1 * s2 - s1 * c2 * cdl)
103 Иначе
104   Записывает в v.r значение v.Az = 0.
105 Возвращает v
```

<a id="sym-1655150"></a>

## boost::geometry::projections::detail::chamb::lc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/chamb.hpp, строка 110 · function

```
T boost::geometry::projections::detail::chamb::lc(T const & b,T const & c,T const & a)
```

AST · строки 110–113

```
112 Возвращает aacos(.5 * (b * b + c * c - a * a) / (b * c))
```

<a id="sym-1655151"></a>

## boost::geometry::projections::detail::chamb::base_chamb_spheroid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/chamb.hpp, строка 122 · function

```
void boost::geometry::projections::detail::chamb::base_chamb_spheroid::fwd(Parameters const &,T const & lp_lon,T const & lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 122–164

```
124 Объявляет — static const T third = detail::third<T>();
126 Объявляет — T sinphi, cosphi, a;
127 Объявляет — vect_ra<T> v[3];
128 Объявляет — int i, j;
130 Записывает в sinphi значение sin(lp_lat)
131 Записывает в cosphi значение cos(lp_lat)
132 Цикл — for (i = 0; i < 3; ++i)
133   Записывает в v[i] значение vect(lp_lat - this->m_proj_parm.c[i].phi, this->m_proj_parm.c[i].cosphi, this->m_proj_parm.c[i].sinphi, cosphi, sinphi, lp_lon - this->m_proj_parm.c[i].lam)
135   Если (v[i].r == 0.0)
136     Выходит из ближайшего цикла или switch — break;
137   Записывает в v[i].Az значение adjlon(v[i].Az - this->m_proj_parm.c[i].v.Az)
139 Если (i < 3)
140   Записывает в xy_x значение this->m_proj_parm.c[i].p.x
140   Записывает в xy_y значение this->m_proj_parm.c[i].p.y
141 Иначе
142   Записывает в xy_x значение this->m_proj_parm.p.x
142   Записывает в xy_y значение this->m_proj_parm.p.y
143   Цикл — for (i = 0; i < 3; ++i)
144     Записывает в j значение i == 2 ? 0 : i + 1
145     Записывает в a значение lc(this->m_proj_parm.c[i].v.r, v[i].r, v[j].r)
146     Если (v[i].Az < 0.)
147       Записывает в a значение -a
148     Если (! i)
149       Обновляет xy_x операцией += с v[i].r * cos(a)
150       Обновляет xy_y операцией -= с v[i].r * sin(a)
151     Иначе
151       Если (i == 1)
152         Записывает в a значение this->m_proj_parm.beta_1 - a
153         Обновляет xy_x операцией -= с v[i].r * cos(a)
154         Обновляет xy_y операцией -= с v[i].r * sin(a)
155       Иначе
156         Записывает в a значение this->m_proj_parm.beta_2 - a
157         Обновляет xy_x операцией += с v[i].r * cos(a)
158         Обновляет xy_y операцией += с v[i].r * sin(a)
161   Обновляет xy_x операцией *= с third
162   Обновляет xy_y операцией *= с third
```

<a id="sym-1655152"></a>

## boost::geometry::projections::detail::chamb::base_chamb_spheroid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/chamb.hpp, строка 166 · function

```
std::string boost::geometry::projections::detail::chamb::base_chamb_spheroid::get_name()
```

AST · строки 166–169

```
168 Возвращает "chamb_spheroid"
```

<a id="sym-1655153"></a>

## boost::geometry::projections::detail::chamb::chamb_init_lat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/chamb.hpp, строка 174 · function

```
T boost::geometry::projections::detail::chamb::chamb_init_lat(srs::detail::proj4_parameters const & params,int i)
```

AST · строки 174–178

```
176 Объявляет — static const std::string lat[3] = {"lat_1", "lat_2", "lat_3"};
177 Возвращает _pj_get_param_r<T>(params, lat[i])
```

<a id="sym-1655154"></a>

## boost::geometry::projections::detail::chamb::chamb_init_lat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/chamb.hpp, строка 180 · function

```
T boost::geometry::projections::detail::chamb::chamb_init_lat(srs::dpar::parameters<T> const & params,int i)
```

AST · строки 180–184

```
182 Объявляет — static const srs::dpar::name_r lat[3] = {srs::dpar::lat_1, srs::dpar::lat_2, srs::dpar::lat_3};
183 Возвращает _pj_get_param_r<T>(params, lat[i])
```

<a id="sym-1655155"></a>

## boost::geometry::projections::detail::chamb::chamb_init_lon

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/chamb.hpp, строка 187 · function

```
T boost::geometry::projections::detail::chamb::chamb_init_lon(srs::detail::proj4_parameters const & params,int i)
```

AST · строки 187–191

```
189 Объявляет — static const std::string lon[3] = {"lon_1", "lon_2", "lon_3"};
190 Возвращает _pj_get_param_r<T>(params, lon[i])
```

<a id="sym-1655156"></a>

## boost::geometry::projections::detail::chamb::chamb_init_lon

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/chamb.hpp, строка 193 · function

```
T boost::geometry::projections::detail::chamb::chamb_init_lon(srs::dpar::parameters<T> const & params,int i)
```

AST · строки 193–197

```
195 Объявляет — static const srs::dpar::name_r lon[3] = {srs::dpar::lon_1, srs::dpar::lon_2, srs::dpar::lon_3};
196 Возвращает _pj_get_param_r<T>(params, lon[i])
```

<a id="sym-1655157"></a>

## boost::geometry::projections::detail::chamb::setup_chamb

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/chamb.hpp, строка 201 · function

```
void boost::geometry::projections::detail::chamb::setup_chamb(Params const & params,Parameters & par,par_chamb<T> & proj_parm)
```

AST · строки 201–231

```
203 Объявляет — static const T pi = detail::pi<T>();
205 Объявляет — int i, j;
207 Цикл — for (i = 0; i < 3; ++i)
208   Записывает в proj_parm.c[i].phi значение chamb_init_lat<T>(params, i)
209   Записывает в proj_parm.c[i].lam значение chamb_init_lon<T>(params, i)
210   Записывает в proj_parm.c[i].lam значение adjlon(proj_parm.c[i].lam - par.lam0)
211   Записывает в proj_parm.c[i].cosphi значение cos(proj_parm.c[i].phi)
212   Записывает в proj_parm.c[i].sinphi значение sin(proj_parm.c[i].phi)
214 Цикл — for (i = 0; i < 3; ++i)
215   Записывает в j значение i == 2 ? 0 : i + 1
216   Записывает в proj_parm.c[i].v значение vect(proj_parm.c[j].phi - proj_parm.c[i].phi, proj_parm.c[i].cosphi, proj_parm.c[i].sinphi, proj_parm.c[j].cosphi, proj_parm.c[j].sinphi, proj_parm.c[j].lam - proj_parm.c[i].lam)
218   Если (proj_parm.c[i].v.r == 0.0)
219     Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_control_point_no_dist) )
222 Записывает в proj_parm.beta_0 значение lc(proj_parm.c[0].v.r, proj_parm.c[2].v.r, proj_parm.c[1].v.r)
223 Записывает в proj_parm.beta_1 значение lc(proj_parm.c[0].v.r, proj_parm.c[1].v.r, proj_parm.c[2].v.r)
224 Записывает в proj_parm.beta_2 значение pi - proj_parm.beta_0
225 Записывает в proj_parm.p.y значение 2. * (proj_parm.c[0].p.y = proj_parm.c[1].p.y = proj_parm.c[2].v.r * sin(proj_parm.beta_0))
226 Записывает в proj_parm.c[2].p.y значение 0.
227 Записывает в proj_parm.c[0].p.x значение - (proj_parm.c[1].p.x = 0.5 * proj_parm.c[0].v.r)
228 Записывает в proj_parm.p.x значение proj_parm.c[2].p.x = proj_parm.c[0].p.x + proj_parm.c[2].v.r * cos(proj_parm.beta_0)
230 Записывает в par.es значение 0.
```

<a id="sym-1655158"></a>

## boost::geometry::projections::chamb_spheroid::chamb_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/chamb.hpp, строка 260 · function

```
boost::geometry::projections::chamb_spheroid::chamb_spheroid(Params const & params,Parameters & par)
```

Передаёт управление detail::chamb::setup_chamb с аргументами params, par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 260–263

```
262 Вызывает detail::chamb::setup_chamb(params, par, this->m_proj_parm)
```

<a id="sym-1655159"></a>

## boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_F

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/chamb.hpp, строка 271 · function

```
boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_F(srs::spar::proj_chamb,chamb_spheroid)
```

Передаёт управление BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY с аргументами chamb, chamb_entry. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 271–279

```
278 Вызывает BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(chamb, chamb_entry)
```

<a id="sym-1655160"></a>

## boost::geometry::projections::detail::col_urban::base_col_urban_spheroid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/col_urban.hpp, строка 75 · function

```
void boost::geometry::projections::detail::col_urban::base_col_urban_spheroid::fwd(Parameters const & par,T const & lp_lon,T const & lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 75–86

```
77 Объявляет — const T cosphi = cos(lp_lat);
78 Объявляет — const T sinphi = sin(lp_lat);
79 Объявляет — const T nu = 1. / sqrt(1 - par.es * sinphi * sinphi);
80 Объявляет — const T lam_nu_cosphi = lp_lon * nu * cosphi;
81 Записывает в xy_x значение this->m_proj_parm.A * lam_nu_cosphi
82 Объявляет — const T sinphi_m = sin(0.5 * (lp_lat + par.phi0));
83 Объявляет — const T rho_m = (1 - par.es) / pow(1 - par.es * sinphi_m * sinphi_m, 1.5);
84 Объявляет — const T G = 1 + this->m_proj_parm.h0 / rho_m;
85 Записывает в xy_y значение G * this->m_proj_parm.rho0 * ((lp_lat - par.phi0) + this->m_proj_parm.B * lam_nu_cosphi * lam_nu_cosphi)
```

<a id="sym-1655161"></a>

## boost::geometry::projections::detail::col_urban::base_col_urban_spheroid::inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/col_urban.hpp, строка 90 · function

```
void boost::geometry::projections::detail::col_urban::base_col_urban_spheroid::inv(Parameters const & par,T const & xy_x,T const & xy_y,T & lp_lon,T & lp_lat) const
```

AST · строки 90–97

```
92 Записывает в lp_lat значение par.phi0 + xy_y / this->m_proj_parm.D - this->m_proj_parm.B * (xy_x / this->m_proj_parm.C) * (xy_x / this->m_proj_parm.C)
93 Объявляет — const double sinphi = sin(lp_lat);
94 Объявляет — const double nu = 1. / sqrt(1 - par.es * sinphi * sinphi);
95 Записывает в lp_lon значение xy_x / (this->m_proj_parm.C * nu * cos(lp_lat))
```

<a id="sym-1655162"></a>

## boost::geometry::projections::detail::col_urban::base_col_urban_spheroid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/col_urban.hpp, строка 99 · function

```
std::string boost::geometry::projections::detail::col_urban::base_col_urban_spheroid::get_name()
```

AST · строки 99–102

```
101 Возвращает "col_urban_spheroid"
```

<a id="sym-1655163"></a>

## boost::geometry::projections::detail::col_urban::setup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/col_urban.hpp, строка 108 · function

```
void boost::geometry::projections::detail::col_urban::setup(Params const & params,Parameters const & par,par_col_urban<T> & proj_parm)
```

AST · строки 108–122

```
110 Объявляет — T h0_unscaled;
111 Если ( !pj_param_f<srs::spar::h_0>(params, "h_0", srs::dpar::h_0, h0_unscaled) )
112   Записывает в h0_unscaled значение T(0)
114 Записывает в proj_parm.h0 значение h0_unscaled / par.a
115 Объявляет — const T sinphi0 = sin(par.phi0);
116 Объявляет — const T nu0 = 1. / sqrt(1 - par.es * sinphi0 * sinphi0);
117 Записывает в proj_parm.A значение 1 + proj_parm.h0 / nu0
118 Записывает в proj_parm.rho0 значение (1 - par.es) / pow(1 - par.es * sinphi0 * sinphi0, 1.5)
119 Записывает в proj_parm.B значение tan(par.phi0) / (2 * proj_parm.rho0 * nu0)
120 Записывает в proj_parm.C значение 1 + proj_parm.h0
121 Записывает в proj_parm.D значение proj_parm.rho0 * (1 + proj_parm.h0 / (1 - par.es))
```

<a id="sym-1655164"></a>

## boost::geometry::projections::col_urban_spheroid::col_urban_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/col_urban.hpp, строка 138 · function

```
boost::geometry::projections::col_urban_spheroid::col_urban_spheroid(Params const & params,Parameters & par)
```

Передаёт управление detail::col_urban::setup с аргументами params, par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 138–141

```
140 Вызывает detail::col_urban::setup(params, par, this->m_proj_parm)
```

<a id="sym-1655165"></a>

## boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/col_urban.hpp, строка 149 · function

```
boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI(srs::spar::proj_col_urban,col_urban_spheroid)
```

Передаёт управление BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY с аргументами col_urban, col_urban_entry. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 149–157

```
156 Вызывает BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(col_urban, col_urban_entry)
```

<a id="sym-1655166"></a>

## boost::geometry::projections::detail::collg::base_collg_spheroid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/collg.hpp, строка 68 · function

```
void boost::geometry::projections::detail::collg::base_collg_spheroid::fwd(Parameters const &,T const & lp_lon,T const & lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 68–76

```
70 Если ((xy_y = 1. - sin(lp_lat)) <= 0.)
71   Записывает в xy_y значение 0.
72 Иначе
73   Записывает в xy_y значение sqrt(xy_y)
74 Записывает в xy_x значение FXC * lp_lon * xy_y
75 Записывает в xy_y значение FYC * (1. - xy_y)
```

<a id="sym-1655167"></a>

## boost::geometry::projections::detail::collg::base_collg_spheroid::inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/collg.hpp, строка 80 · function

```
void boost::geometry::projections::detail::collg::base_collg_spheroid::inv(Parameters const &,T const & xy_x,T const & xy_y,T & lp_lon,T & lp_lat) const
```

AST · строки 80–97

```
82 Объявляет — static T const half_pi = detail::half_pi<T>();
84 Записывает в lp_lat значение xy_y / FYC - 1.
85 Если (fabs(lp_lat = 1. - lp_lat * lp_lat) < 1.)
86   Записывает в lp_lat значение asin(lp_lat)
87 Иначе
87   Если (fabs(lp_lat) > one_plus_eps)
88     Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_tolerance_condition) )
89   Иначе
90     Записывает в lp_lat значение lp_lat < 0. ? -half_pi : half_pi
93 Если ((lp_lon = 1. - sin(lp_lat)) <= 0.)
94   Записывает в lp_lon значение 0.
95 Иначе
96   Записывает в lp_lon значение xy_x / (FXC * sqrt(lp_lon))
```

<a id="sym-1655168"></a>

## boost::geometry::projections::detail::collg::base_collg_spheroid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/collg.hpp, строка 99 · function

```
std::string boost::geometry::projections::detail::collg::base_collg_spheroid::get_name()
```

AST · строки 99–102

```
101 Возвращает "collg_spheroid"
```

<a id="sym-1655169"></a>

## boost::geometry::projections::detail::collg::setup_collg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/collg.hpp, строка 108 · function

```
void boost::geometry::projections::detail::collg::setup_collg(Parameters & par)
```

AST · строки 108–111

```
110 Записывает в par.es значение 0.
```

<a id="sym-1655170"></a>

## boost::geometry::projections::collg_spheroid::collg_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/collg.hpp, строка 132 · function

```
boost::geometry::projections::collg_spheroid::collg_spheroid(Params const &,Parameters & par)
```

Передаёт управление detail::collg::setup_collg с аргументами par. Сам вызов записан как отдельная инструкция.

AST · строки 132–135

```
134 Вызывает detail::collg::setup_collg(par)
```

<a id="sym-1655171"></a>

## boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/collg.hpp, строка 143 · function

```
boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI(srs::spar::proj_collg,collg_spheroid)
```

Передаёт управление BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY с аргументами collg, collg_entry. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 143–151

```
150 Вызывает BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(collg, collg_entry)
```

<a id="sym-1655172"></a>

## boost::geometry::projections::detail::crast::base_crast_spheroid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/crast.hpp, строка 68 · function

```
void boost::geometry::projections::detail::crast::base_crast_spheroid::fwd(Parameters const &,T const & lp_lon,T lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 68–75

```
70 Объявляет — static const T third = detail::third<T>();
72 Обновляет lp_lat операцией *= с third
73 Записывает в xy_x значение XM * lp_lon * (2. * cos(lp_lat + lp_lat) - 1.)
74 Записывает в xy_y значение YM * sin(lp_lat)
```

<a id="sym-1655173"></a>

## boost::geometry::projections::detail::crast::base_crast_spheroid::inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/crast.hpp, строка 79 · function

```
void boost::geometry::projections::detail::crast::base_crast_spheroid::inv(Parameters const &,T const & xy_x,T const & xy_y,T & lp_lon,T & lp_lat) const
```

AST · строки 79–85

```
81 Объявляет — static const T third = detail::third<T>();
83 Записывает в lp_lat значение 3. * asin(xy_y * RYM)
84 Записывает в lp_lon значение xy_x * RXM / (2. * cos((lp_lat + lp_lat) * third) - 1)
```

<a id="sym-1655174"></a>

## boost::geometry::projections::detail::crast::base_crast_spheroid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/crast.hpp, строка 87 · function

```
std::string boost::geometry::projections::detail::crast::base_crast_spheroid::get_name()
```

AST · строки 87–90

```
89 Возвращает "crast_spheroid"
```

<a id="sym-1655175"></a>

## boost::geometry::projections::detail::crast::setup_crast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/crast.hpp, строка 96 · function

```
void boost::geometry::projections::detail::crast::setup_crast(Parameters & par)
```

AST · строки 96–99

```
98 Записывает в par.es значение 0.
```

<a id="sym-1655176"></a>

## boost::geometry::projections::crast_spheroid::crast_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/crast.hpp, строка 120 · function

```
boost::geometry::projections::crast_spheroid::crast_spheroid(Params const &,Parameters & par)
```

Передаёт управление detail::crast::setup_crast с аргументами par. Сам вызов записан как отдельная инструкция.

AST · строки 120–123

```
122 Вызывает detail::crast::setup_crast(par)
```

<a id="sym-1655177"></a>

## boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/crast.hpp, строка 131 · function

```
boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI(srs::spar::proj_crast,crast_spheroid)
```

Передаёт управление BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY с аргументами crast, crast_entry. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 131–139

```
138 Вызывает BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(crast, crast_entry)
```

<a id="sym-1655178"></a>

## boost::geometry::projections::detail::denoy::C1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/denoy.hpp, строка 64 · function

```
T boost::geometry::projections::detail::denoy::C1()
```

AST · строки 64–64

```
64 Возвращает -0.0833333333333333333333333333333
```

<a id="sym-1655179"></a>

## boost::geometry::projections::detail::denoy::C3

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/denoy.hpp, строка 66 · function

```
T boost::geometry::projections::detail::denoy::C3()
```

AST · строки 66–66

```
66 Возвращает 0.0016666666666666666666666666666
```

<a id="sym-1655180"></a>

## boost::geometry::projections::detail::denoy::base_denoy_spheroid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/denoy.hpp, строка 73 · function

```
void boost::geometry::projections::detail::denoy::base_denoy_spheroid::fwd(Parameters const &,T lp_lon,T const & lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 73–83

```
75 Объявляет — static const T C1 = denoy::C1<T>();
76 Объявляет — static const T C3 = denoy::C3<T>();
78 Записывает в xy_y значение lp_lat
79 Записывает в xy_x значение lp_lon
80 Записывает в lp_lon значение fabs(lp_lon)
81 Обновляет xy_x операцией *= с cos((C0 + lp_lon * (C1 + lp_lon * lp_lon * C3)) * (lp_lat * (D1 + D5 * lp_lat * lp_lat * lp_lat * lp_lat)))
```

<a id="sym-1655181"></a>

## boost::geometry::projections::detail::denoy::base_denoy_spheroid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/denoy.hpp, строка 85 · function

```
std::string boost::geometry::projections::detail::denoy::base_denoy_spheroid::get_name()
```

AST · строки 85–88

```
87 Возвращает "denoy_spheroid"
```

<a id="sym-1655182"></a>

## boost::geometry::projections::detail::denoy::setup_denoy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/denoy.hpp, строка 94 · function

```
void boost::geometry::projections::detail::denoy::setup_denoy(Parameters & par)
```

Выполняет присваивание par.es из 0.0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 94–97

```
96 Записывает в par.es значение 0.0
```

<a id="sym-1655183"></a>

## boost::geometry::projections::denoy_spheroid::denoy_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/denoy.hpp, строка 119 · function

```
boost::geometry::projections::denoy_spheroid::denoy_spheroid(Params const &,Parameters & par)
```

Передаёт управление detail::denoy::setup_denoy с аргументами par. Сам вызов записан как отдельная инструкция.

AST · строки 119–122

```
121 Вызывает detail::denoy::setup_denoy(par)
```

<a id="sym-1655184"></a>

## boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_F

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/denoy.hpp, строка 130 · function

```
boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_F(srs::spar::proj_denoy,denoy_spheroid)
```

Передаёт управление BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY с аргументами denoy, denoy_entry. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 130–138

```
137 Вызывает BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(denoy, denoy_entry)
```

<a id="sym-1655185"></a>

## boost::geometry::projections::detail::eck1::base_eck1_spheroid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/eck1.hpp, строка 65 · function

```
void boost::geometry::projections::detail::eck1::base_eck1_spheroid::fwd(Parameters const &,T const & lp_lon,T const & lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 65–69

```
67 Записывает в xy_x значение FC * lp_lon * (1. - RP * fabs(lp_lat))
68 Записывает в xy_y значение FC * lp_lat
```

<a id="sym-1655186"></a>

## boost::geometry::projections::detail::eck1::base_eck1_spheroid::inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/eck1.hpp, строка 73 · function

```
void boost::geometry::projections::detail::eck1::base_eck1_spheroid::inv(Parameters const &,T const & xy_x,T const & xy_y,T & lp_lon,T & lp_lat) const
```

AST · строки 73–77

```
75 Записывает в lp_lat значение xy_y / FC
76 Записывает в lp_lon значение xy_x / (FC * (1. - RP * fabs(lp_lat)))
```

<a id="sym-1655187"></a>

## boost::geometry::projections::detail::eck1::base_eck1_spheroid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/eck1.hpp, строка 79 · function

```
std::string boost::geometry::projections::detail::eck1::base_eck1_spheroid::get_name()
```

AST · строки 79–82

```
81 Возвращает "eck1_spheroid"
```

<a id="sym-1655188"></a>

## boost::geometry::projections::detail::eck1::setup_eck1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/eck1.hpp, строка 88 · function

```
void boost::geometry::projections::detail::eck1::setup_eck1(Parameters & par)
```

AST · строки 88–91

```
90 Записывает в par.es значение 0.
```

<a id="sym-1655189"></a>

## boost::geometry::projections::eck1_spheroid::eck1_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/eck1.hpp, строка 112 · function

```
boost::geometry::projections::eck1_spheroid::eck1_spheroid(Params const &,Parameters & par)
```

Передаёт управление detail::eck1::setup_eck1 с аргументами par. Сам вызов записан как отдельная инструкция.

AST · строки 112–115

```
114 Вызывает detail::eck1::setup_eck1(par)
```

<a id="sym-1655190"></a>

## boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/eck1.hpp, строка 123 · function

```
boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI(srs::spar::proj_eck1,eck1_spheroid)
```

Передаёт управление BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY с аргументами eck1, eck1_entry. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 123–131

```
130 Вызывает BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(eck1, eck1_entry)
```

<a id="sym-1655191"></a>

## boost::geometry::projections::detail::eck2::base_eck2_spheroid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/eck2.hpp, строка 69 · function

```
void boost::geometry::projections::detail::eck2::base_eck2_spheroid::fwd(Parameters const &,T const & lp_lon,T const & lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 69–74

```
71 Записывает в xy_x значение FXC * lp_lon * (xy_y = sqrt(4. - 3. * sin(fabs(lp_lat))))
72 Записывает в xy_y значение FYC * (2. - xy_y)
73 Если ( lp_lat < 0.)
73   Записывает в xy_y значение -xy_y
```

<a id="sym-1655192"></a>

## boost::geometry::projections::detail::eck2::base_eck2_spheroid::inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/eck2.hpp, строка 78 · function

```
void boost::geometry::projections::detail::eck2::base_eck2_spheroid::inv(Parameters const &,T const & xy_x,T const & xy_y,T & lp_lon,T & lp_lat) const
```

AST · строки 78–94

```
80 Объявляет — static const T half_pi = detail::half_pi<T>();
81 Объявляет — static const T C13 = detail::third<T>();
83 Записывает в lp_lon значение xy_x / (FXC * ( lp_lat = 2. - fabs(xy_y) / FYC) )
84 Записывает в lp_lat значение (4. - lp_lat * lp_lat) * C13
85 Если (fabs(lp_lat) >= 1.)
86   Если (fabs(lp_lat) > one_plus_eps)
87     Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_tolerance_condition) )
88   Иначе
89     Записывает в lp_lat значение lp_lat < 0. ? -half_pi : half_pi
90 Иначе
91   Записывает в lp_lat значение asin(lp_lat)
92 Если (xy_y < 0)
93   Записывает в lp_lat значение -lp_lat
```

<a id="sym-1655193"></a>

## boost::geometry::projections::detail::eck2::base_eck2_spheroid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/eck2.hpp, строка 96 · function

```
std::string boost::geometry::projections::detail::eck2::base_eck2_spheroid::get_name()
```

AST · строки 96–99

```
98 Возвращает "eck2_spheroid"
```

<a id="sym-1655194"></a>

## boost::geometry::projections::detail::eck2::setup_eck2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/eck2.hpp, строка 105 · function

```
void boost::geometry::projections::detail::eck2::setup_eck2(Parameters & par)
```

AST · строки 105–108

```
107 Записывает в par.es значение 0.
```

<a id="sym-1655195"></a>

## boost::geometry::projections::eck2_spheroid::eck2_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/eck2.hpp, строка 129 · function

```
boost::geometry::projections::eck2_spheroid::eck2_spheroid(Params const &,Parameters & par)
```

Передаёт управление detail::eck2::setup_eck2 с аргументами par. Сам вызов записан как отдельная инструкция.

AST · строки 129–132

```
131 Вызывает detail::eck2::setup_eck2(par)
```

<a id="sym-1655196"></a>

## boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/eck2.hpp, строка 140 · function

```
boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI(srs::spar::proj_eck2,eck2_spheroid)
```

Передаёт управление BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY с аргументами eck2, eck2_entry. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 140–148

```
147 Вызывает BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(eck2, eck2_entry)
```

<a id="sym-1655197"></a>

## boost::geometry::projections::detail::eck3::base_eck3_spheroid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/eck3.hpp, строка 73 · function

```
void boost::geometry::projections::detail::eck3::base_eck3_spheroid::fwd(Parameters const &,T const & lp_lon,T const & lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 73–77

```
75 Записывает в xy_y значение this->m_proj_parm.C_y * lp_lat
76 Записывает в xy_x значение this->m_proj_parm.C_x * lp_lon * (this->m_proj_parm.A + asqrt(1. - this->m_proj_parm.B * lp_lat * lp_lat))
```

<a id="sym-1655198"></a>

## boost::geometry::projections::detail::eck3::base_eck3_spheroid::inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/eck3.hpp, строка 81 · function

```
void boost::geometry::projections::detail::eck3::base_eck3_spheroid::inv(Parameters const &,T const & xy_x,T const & xy_y,T & lp_lon,T & lp_lat) const
```

AST · строки 81–91

```
83 Объявляет — T denominator;
84 Записывает в lp_lat значение xy_y / this->m_proj_parm.C_y
85 Записывает в denominator значение (this->m_proj_parm.C_x * (this->m_proj_parm.A + asqrt(1. - this->m_proj_parm.B * lp_lat * lp_lat)))
86 Если ( denominator == 0.0)
87   Записывает в lp_lon значение HUGE_VAL
88   Записывает в lp_lat значение HUGE_VAL
89 Иначе
90   Записывает в lp_lon значение xy_x / denominator
```

<a id="sym-1655199"></a>

## boost::geometry::projections::detail::eck3::base_eck3_spheroid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/eck3.hpp, строка 93 · function

```
std::string boost::geometry::projections::detail::eck3::base_eck3_spheroid::get_name()
```

AST · строки 93–96

```
95 Возвращает "eck3_spheroid"
```

<a id="sym-1655200"></a>

## boost::geometry::projections::detail::eck3::setup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/eck3.hpp, строка 101 · function

```
void boost::geometry::projections::detail::eck3::setup(Parameters & par)
```

AST · строки 101–104

```
103 Записывает в par.es значение 0.
```

<a id="sym-1655201"></a>

## boost::geometry::projections::detail::eck3::setup_eck3

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/eck3.hpp, строка 109 · function

```
void boost::geometry::projections::detail::eck3::setup_eck3(Parameters & par,par_eck3<T> & proj_parm)
```

AST · строки 109–117

```
111 Записывает в proj_parm.C_x значение 0.42223820031577120149
112 Записывает в proj_parm.C_y значение 0.84447640063154240298
113 Записывает в proj_parm.A значение 1.0
114 Записывает в proj_parm.B значение 0.4052847345693510857755
116 Вызывает setup(par)
```

<a id="sym-1655202"></a>

## boost::geometry::projections::detail::eck3::setup_putp1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/eck3.hpp, строка 121 · function

```
void boost::geometry::projections::detail::eck3::setup_putp1(Parameters & par,par_eck3<T> & proj_parm)
```

AST · строки 121–129

```
123 Записывает в proj_parm.C_x значение 1.89490
124 Записывает в proj_parm.C_y значение 0.94745
125 Записывает в proj_parm.A значение -0.5
126 Записывает в proj_parm.B значение 0.30396355092701331433
128 Вызывает setup(par)
```

<a id="sym-1655203"></a>

## boost::geometry::projections::detail::eck3::setup_wag6

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/eck3.hpp, строка 133 · function

```
void boost::geometry::projections::detail::eck3::setup_wag6(Parameters & par,par_eck3<T> & proj_parm)
```

AST · строки 133–140

```
135 Записывает в proj_parm.C_x значение proj_parm.C_y = 0.94745
136 Записывает в proj_parm.A значение 0.0
137 Записывает в proj_parm.B значение 0.30396355092701331433
139 Вызывает setup(par)
```

<a id="sym-1655204"></a>

## boost::geometry::projections::detail::eck3::setup_kav7

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/eck3.hpp, строка 144 · function

```
void boost::geometry::projections::detail::eck3::setup_kav7(Parameters & par,par_eck3<T> & proj_parm)
```

AST · строки 144–155

```
149 Записывает в proj_parm.C_x значение 0.8660254037844
150 Записывает в proj_parm.C_y значение 1.0
151 Записывает в proj_parm.A значение 0.0
152 Записывает в proj_parm.B значение 0.30396355092701331433
154 Вызывает setup(par)
```

<a id="sym-1655205"></a>

## boost::geometry::projections::eck3_spheroid::eck3_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/eck3.hpp, строка 176 · function

```
boost::geometry::projections::eck3_spheroid::eck3_spheroid(Params const &,Parameters & par)
```

Передаёт управление detail::eck3::setup_eck3 с аргументами par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 176–179

```
178 Вызывает detail::eck3::setup_eck3(par, this->m_proj_parm)
```

<a id="sym-1655206"></a>

## boost::geometry::projections::putp1_spheroid::putp1_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/eck3.hpp, строка 198 · function

```
boost::geometry::projections::putp1_spheroid::putp1_spheroid(Params const &,Parameters & par)
```

Передаёт управление detail::eck3::setup_putp1 с аргументами par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 198–201

```
200 Вызывает detail::eck3::setup_putp1(par, this->m_proj_parm)
```

<a id="sym-1655207"></a>

## boost::geometry::projections::wag6_spheroid::wag6_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/eck3.hpp, строка 220 · function

```
boost::geometry::projections::wag6_spheroid::wag6_spheroid(Params const &,Parameters & par)
```

Передаёт управление detail::eck3::setup_wag6 с аргументами par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 220–223

```
222 Вызывает detail::eck3::setup_wag6(par, this->m_proj_parm)
```

<a id="sym-1655208"></a>

## boost::geometry::projections::kav7_spheroid::kav7_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/eck3.hpp, строка 242 · function

```
boost::geometry::projections::kav7_spheroid::kav7_spheroid(Params const &,Parameters & par)
```

Передаёт управление detail::eck3::setup_kav7 с аргументами par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 242–245

```
244 Вызывает detail::eck3::setup_kav7(par, this->m_proj_parm)
```

<a id="sym-1655209"></a>

## boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/eck3.hpp, строка 253 · function

```
boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI(srs::spar::proj_eck3,eck3_spheroid)
```

Границы Ctags · строки 253–270

```
266 Вызывает BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(eck3, eck3_entry)
267 Вызывает BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(putp1, putp1_entry)
268 Вызывает BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(wag6, wag6_entry)
269 Вызывает BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(kav7, kav7_entry)
```

<a id="sym-1655210"></a>

## boost::geometry::projections::detail::eck4::base_eck4_spheroid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/eck4.hpp, строка 71 · function

```
void boost::geometry::projections::detail::eck4::base_eck4_spheroid::fwd(Parameters const &,T const & lp_lon,T lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 71–94

```
73 Объявляет — T p, V, s, c;
74 Объявляет — int i;
76 Записывает в p значение C_p * sin(lp_lat)
77 Записывает в V значение lp_lat * lp_lat
78 Обновляет lp_lat операцией *= с 0.895168 + V * ( 0.0218849 + V * 0.00826809 )
79 Цикл — for (i = n_iter; i ; --i)
80   Записывает в c значение cos(lp_lat)
81   Записывает в s значение sin(lp_lat)
82   Обновляет lp_lat операцией -= с V = (lp_lat + s * (c + 2.) - p) / (1. + c * (c + 2.) - s * s)
84   Если (fabs(V) < epsilon)
85     Выходит из ближайшего цикла или switch — break;
87 Если (!i)
88   Записывает в xy_x значение C_x * lp_lon
89   Записывает в xy_y значение lp_lat < 0. ? -C_y : C_y
90 Иначе
91   Записывает в xy_x значение C_x * lp_lon * (1. + cos(lp_lat))
92   Записывает в xy_y значение C_y * sin(lp_lat)
```

<a id="sym-1655211"></a>

## boost::geometry::projections::detail::eck4::base_eck4_spheroid::inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/eck4.hpp, строка 98 · function

```
void boost::geometry::projections::detail::eck4::base_eck4_spheroid::inv(Parameters const &,T const & xy_x,T const & xy_y,T & lp_lon,T & lp_lat) const
```

AST · строки 98–105

```
100 Объявляет — T c;
102 Записывает в lp_lat значение aasin(xy_y * RC_y)
103 Записывает в lp_lon значение xy_x / (C_x * (1. + (c = cos(lp_lat))))
104 Записывает в lp_lat значение aasin((lp_lat + sin(lp_lat) * (c + 2.)) * RC_p)
```

<a id="sym-1655212"></a>

## boost::geometry::projections::detail::eck4::base_eck4_spheroid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/eck4.hpp, строка 107 · function

```
std::string boost::geometry::projections::detail::eck4::base_eck4_spheroid::get_name()
```

AST · строки 107–110

```
109 Возвращает "eck4_spheroid"
```

<a id="sym-1655213"></a>

## boost::geometry::projections::detail::eck4::setup_eck4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/eck4.hpp, строка 116 · function

```
void boost::geometry::projections::detail::eck4::setup_eck4(Parameters & par)
```

AST · строки 116–119

```
118 Записывает в par.es значение 0.
```

<a id="sym-1655214"></a>

## boost::geometry::projections::eck4_spheroid::eck4_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/eck4.hpp, строка 140 · function

```
boost::geometry::projections::eck4_spheroid::eck4_spheroid(Params const &,Parameters & par)
```

Передаёт управление detail::eck4::setup_eck4 с аргументами par. Сам вызов записан как отдельная инструкция.

AST · строки 140–143

```
142 Вызывает detail::eck4::setup_eck4(par)
```

<a id="sym-1655215"></a>

## boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/eck4.hpp, строка 151 · function

```
boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI(srs::spar::proj_eck4,eck4_spheroid)
```

Передаёт управление BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY с аргументами eck4, eck4_entry. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 151–159

```
158 Вызывает BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(eck4, eck4_entry)
```

<a id="sym-1655216"></a>

## boost::geometry::projections::detail::eck5::base_eck5_spheroid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/eck5.hpp, строка 67 · function

```
void boost::geometry::projections::detail::eck5::base_eck5_spheroid::fwd(Parameters const &,T const & lp_lon,T const & lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 67–71

```
69 Записывает в xy_x значение XF * (1. + cos(lp_lat)) * lp_lon
70 Записывает в xy_y значение YF * lp_lat
```

<a id="sym-1655217"></a>

## boost::geometry::projections::detail::eck5::base_eck5_spheroid::inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/eck5.hpp, строка 75 · function

```
void boost::geometry::projections::detail::eck5::base_eck5_spheroid::inv(Parameters const &,T const & xy_x,T const & xy_y,T & lp_lon,T & lp_lat) const
```

AST · строки 75–78

```
77 Записывает в lp_lon значение RXF * xy_x / (1. + cos( lp_lat = RYF * xy_y))
```

<a id="sym-1655218"></a>

## boost::geometry::projections::detail::eck5::base_eck5_spheroid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/eck5.hpp, строка 80 · function

```
std::string boost::geometry::projections::detail::eck5::base_eck5_spheroid::get_name()
```

AST · строки 80–83

```
82 Возвращает "eck5_spheroid"
```

<a id="sym-1655219"></a>

## boost::geometry::projections::detail::eck5::setup_eck5

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/eck5.hpp, строка 89 · function

```
void boost::geometry::projections::detail::eck5::setup_eck5(Parameters & par)
```

Выполняет присваивание par.es из 0.0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 89–92

```
91 Записывает в par.es значение 0.0
```

<a id="sym-1655220"></a>

## boost::geometry::projections::eck5_spheroid::eck5_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/eck5.hpp, строка 113 · function

```
boost::geometry::projections::eck5_spheroid::eck5_spheroid(Params const &,Parameters & par)
```

Передаёт управление detail::eck5::setup_eck5 с аргументами par. Сам вызов записан как отдельная инструкция.

AST · строки 113–116

```
115 Вызывает detail::eck5::setup_eck5(par)
```

<a id="sym-1655221"></a>

## boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/eck5.hpp, строка 124 · function

```
boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI(srs::spar::proj_eck5,eck5_spheroid)
```

Передаёт управление BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY с аргументами eck5, eck5_entry. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 124–132

```
131 Вызывает BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(eck5, eck5_entry)
```

<a id="sym-1655222"></a>

## boost::geometry::projections::detail::eqc::base_eqc_spheroid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/eqc.hpp, строка 70 · function

```
void boost::geometry::projections::detail::eqc::base_eqc_spheroid::fwd(Parameters const & par,T const & lp_lon,T const & lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 70–74

```
72 Записывает в xy_x значение this->m_proj_parm.rc * lp_lon
73 Записывает в xy_y значение lp_lat - par.phi0
```

<a id="sym-1655223"></a>

## boost::geometry::projections::detail::eqc::base_eqc_spheroid::inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/eqc.hpp, строка 78 · function

```
void boost::geometry::projections::detail::eqc::base_eqc_spheroid::inv(Parameters const & par,T const & xy_x,T const & xy_y,T & lp_lon,T & lp_lat) const
```

AST · строки 78–82

```
80 Записывает в lp_lon значение xy_x / this->m_proj_parm.rc
81 Записывает в lp_lat значение xy_y + par.phi0
```

<a id="sym-1655224"></a>

## boost::geometry::projections::detail::eqc::base_eqc_spheroid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/eqc.hpp, строка 84 · function

```
std::string boost::geometry::projections::detail::eqc::base_eqc_spheroid::get_name()
```

AST · строки 84–87

```
86 Возвращает "eqc_spheroid"
```

<a id="sym-1655225"></a>

## boost::geometry::projections::detail::eqc::setup_eqc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/eqc.hpp, строка 93 · function

```
void boost::geometry::projections::detail::eqc::setup_eqc(Params const & params,Parameters & par,par_eqc<T> & proj_parm)
```

AST · строки 93–99

```
95 Записывает в proj_parm.rc значение cos(pj_get_param_r<T, srs::spar::lat_ts>(params, "lat_ts", srs::dpar::lat_ts))
96 Если (proj_parm.rc <= 0.)
97   Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_lat_ts_larger_than_90) )
98 Записывает в par.es значение 0.
```

<a id="sym-1655226"></a>

## boost::geometry::projections::eqc_spheroid::eqc_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/eqc.hpp, строка 123 · function

```
boost::geometry::projections::eqc_spheroid::eqc_spheroid(Params const & params,Parameters & par)
```

Передаёт управление detail::eqc::setup_eqc с аргументами params, par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 123–126

```
125 Вызывает detail::eqc::setup_eqc(params, par, this->m_proj_parm)
```

<a id="sym-1655227"></a>

## boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/eqc.hpp, строка 134 · function

```
boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI(srs::spar::proj_eqc,eqc_spheroid)
```

Передаёт управление BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY с аргументами eqc, eqc_entry. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 134–142

```
141 Вызывает BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(eqc, eqc_entry)
```

<a id="sym-1655228"></a>

## boost::geometry::projections::detail::eqdc::base_eqdc_ellipsoid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/eqdc.hpp, строка 85 · function

```
void boost::geometry::projections::detail::eqdc::base_eqdc_ellipsoid::fwd(Parameters const &,T lp_lon,T const & lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 85–93

```
87 Объявляет — T rho = 0.0;
89 Записывает в rho значение this->m_proj_parm.c - (this->m_proj_parm.ellips ? pj_mlfn(lp_lat, sin(lp_lat), cos(lp_lat), this->m_proj_parm.en) : lp_lat)
91 Записывает в xy_x значение rho * sin( lp_lon *= this->m_proj_parm.n )
92 Записывает в xy_y значение this->m_proj_parm.rho0 - rho * cos(lp_lon)
```

<a id="sym-1655229"></a>

## boost::geometry::projections::detail::eqdc::base_eqdc_ellipsoid::inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/eqdc.hpp, строка 97 · function

```
void boost::geometry::projections::detail::eqdc::base_eqdc_ellipsoid::inv(Parameters const & par,T xy_x,T xy_y,T & lp_lon,T & lp_lat) const
```

AST · строки 97–117

```
99 Объявляет — static T const half_pi = detail::half_pi<T>();
101 Объявляет — T rho = 0.0;
103 Если ((rho = boost::math::hypot(xy_x, xy_y = this->m_proj_parm.rho0 - xy_y)) != 0.0 )
104   Если (this->m_proj_parm.n < 0.)
105     Записывает в rho значение -rho
106     Записывает в xy_x значение -xy_x
107     Записывает в xy_y значение -xy_y
109   Записывает в lp_lat значение this->m_proj_parm.c - rho
110   Если (this->m_proj_parm.ellips)
111     Записывает в lp_lat значение pj_inv_mlfn(lp_lat, par.es, this->m_proj_parm.en)
112   Записывает в lp_lon значение atan2(xy_x, xy_y) / this->m_proj_parm.n
113 Иначе
114   Записывает в lp_lon значение 0.
115   Записывает в lp_lat значение this->m_proj_parm.n > 0. ? half_pi : -half_pi
```

<a id="sym-1655230"></a>

## boost::geometry::projections::detail::eqdc::base_eqdc_ellipsoid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/eqdc.hpp, строка 119 · function

```
std::string boost::geometry::projections::detail::eqdc::base_eqdc_ellipsoid::get_name()
```

AST · строки 119–122

```
121 Возвращает "eqdc_ellipsoid"
```

<a id="sym-1655231"></a>

## boost::geometry::projections::detail::eqdc::setup_eqdc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/eqdc.hpp, строка 128 · function

```
void boost::geometry::projections::detail::eqdc::setup_eqdc(Params const & params,Parameters & par,par_eqdc<T> & proj_parm)
```

AST · строки 128–164

```
130 Объявляет — T cosphi, sinphi;
131 Объявляет — int secant;
133 Записывает в proj_parm.phi1 значение pj_get_param_r<T, srs::spar::lat_1>(params, "lat_1", srs::dpar::lat_1)
134 Записывает в proj_parm.phi2 значение pj_get_param_r<T, srs::spar::lat_2>(params, "lat_2", srs::dpar::lat_2)
136 Если (fabs(proj_parm.phi1 + proj_parm.phi2) < epsilon10)
137   Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_conic_lat_equal) )
139 Записывает в proj_parm.en значение pj_enfn<T>(par.es)
141 Записывает в proj_parm.n значение sinphi = sin(proj_parm.phi1)
142 Записывает в cosphi значение cos(proj_parm.phi1)
143 Записывает в secant значение fabs(proj_parm.phi1 - proj_parm.phi2) >= epsilon10
144 Если ( (proj_parm.ellips = (par.es > 0.)) )
145   Объявляет — double ml1, m1;
147   Записывает в m1 значение pj_msfn(sinphi, cosphi, par.es)
148   Записывает в ml1 значение pj_mlfn(proj_parm.phi1, sinphi, cosphi, proj_parm.en)
149   Если (secant)
150     Записывает в sinphi значение sin(proj_parm.phi2)
151     Записывает в cosphi значение cos(proj_parm.phi2)
152     Записывает в proj_parm.n значение (m1 - pj_msfn(sinphi, cosphi, par.es)) / (pj_mlfn(proj_parm.phi2, sinphi, cosphi, proj_parm.en) - ml1)
155   Записывает в proj_parm.c значение ml1 + m1 / proj_parm.n
156   Записывает в proj_parm.rho0 значение proj_parm.c - pj_mlfn(par.phi0, sin(par.phi0), cos(par.phi0), proj_parm.en)
158 Иначе
159   Если (secant)
160     Записывает в proj_parm.n значение (cosphi - cos(proj_parm.phi2)) / (proj_parm.phi2 - proj_parm.phi1)
161   Записывает в proj_parm.c значение proj_parm.phi1 + cos(proj_parm.phi1) / proj_parm.n
162   Записывает в proj_parm.rho0 значение proj_parm.c - par.phi0
```

<a id="sym-1655232"></a>

## boost::geometry::projections::eqdc_ellipsoid::eqdc_ellipsoid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/eqdc.hpp, строка 189 · function

```
boost::geometry::projections::eqdc_ellipsoid::eqdc_ellipsoid(Params const & params,Parameters const & par)
```

Передаёт управление detail::eqdc::setup_eqdc с аргументами params, par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 189–192

```
191 Вызывает detail::eqdc::setup_eqdc(params, par, this->m_proj_parm)
```

<a id="sym-1655233"></a>

## boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/eqdc.hpp, строка 200 · function

```
boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI(srs::spar::proj_eqdc,eqdc_ellipsoid)
```

Передаёт управление BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY с аргументами eqdc, eqdc_entry. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 200–208

```
207 Вызывает BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(eqdc, eqdc_entry)
```

<a id="sym-1655234"></a>

## boost::geometry::projections::detail::etmerc::log1py

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/etmerc.hpp, строка 89 · function

```
T boost::geometry::projections::detail::etmerc::log1py(T const & x)
```

AST · строки 89–98

```
90 Объявляет — volatile T y = 1 + x, z = y - 1;
97 Возвращает z == 0 ? x : x * log(y) / z
```

<a id="sym-1655235"></a>

## boost::geometry::projections::detail::etmerc::asinhy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/etmerc.hpp, строка 101 · function

```
T boost::geometry::projections::detail::etmerc::asinhy(T const & x)
```

AST · строки 101–105

```
102 Объявляет — T y = fabs(x);
103 Записывает в y значение log1py(y * (1 + y/(boost::math::hypot(1.0, y) + 1)))
104 Возвращает x < 0 ? -y : y
```

<a id="sym-1655236"></a>

## boost::geometry::projections::detail::etmerc::gatg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/etmerc.hpp, строка 108 · function

```
T boost::geometry::projections::detail::etmerc::gatg(const T * p1,int len_p1,T const & B)
```

AST · строки 108–116

```
109 Объявляет — const T *p;
110 Объявляет — T h = 0, h1, h2 = 0, cos_2B;
112 Записывает в cos_2B значение 2*cos(2*B)
113 Цикл — for (p = p1 + len_p1, h1 = *--p; p - p1; h2 = h1, h1 = h)
114   Записывает в h значение -h2 + cos_2B*h1 + *--p
115 Возвращает (B + h*sin(2*B))
```

<a id="sym-1655237"></a>

## boost::geometry::projections::detail::etmerc::clenS

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/etmerc.hpp, строка 120 · function

```
T boost::geometry::projections::detail::etmerc::clenS(const T * a,int size,T const & arg_r,T const & arg_i,T * R,T * I)
```

AST · строки 120–146

```
121 Объявляет — T r, i, hr, hr1, hr2, hi, hi1, hi2;
122 Объявляет — T sin_arg_r, cos_arg_r, sinh_arg_i, cosh_arg_i;
125 Объявляет — const T* p = a + size;
126 Записывает в sin_arg_r значение sin(arg_r)
127 Записывает в cos_arg_r значение cos(arg_r)
128 Записывает в sinh_arg_i значение sinh(arg_i)
129 Записывает в cosh_arg_i значение cosh(arg_i)
130 Записывает в r значение 2*cos_arg_r*cosh_arg_i
131 Записывает в i значение -2*sin_arg_r*sinh_arg_i
133 Цикл — for (hi1 = hr1 = hi = 0, hr = *--p; a - p;)
134   Записывает в hr2 значение hr1
135   Записывает в hi2 значение hi1
136   Записывает в hr1 значение hr
137   Записывает в hi1 значение hi
138   Записывает в hr значение -hr2 + r*hr1 - i*hi1 + *--p
139   Записывает в hi значение -hi2 + i*hr1 + r*hi1
141 Записывает в r значение sin_arg_r*cosh_arg_i
142 Записывает в i значение cos_arg_r*sinh_arg_i
143 Записывает в *R значение r*hr - i*hi
144 Записывает в *I значение r*hi + i*hr
145 Возвращает (*R)
```

<a id="sym-1655238"></a>

## boost::geometry::projections::detail::etmerc::clens

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/etmerc.hpp, строка 150 · function

```
T boost::geometry::projections::detail::etmerc::clens(const T * a,int size,T const & arg_r)
```

AST · строки 150–164

```
151 Объявляет — T r, hr, hr1, hr2, cos_arg_r;
153 Объявляет — const T* p = a + size;
154 Записывает в cos_arg_r значение cos(arg_r)
155 Записывает в r значение 2*cos_arg_r
158 Цикл — for (hr1 = 0, hr = *--p; a - p;)
159   Записывает в hr2 значение hr1
160   Записывает в hr1 значение hr
161   Записывает в hr значение -hr2 + r*hr1 + *--p
163 Возвращает (sin(arg_r)*hr)
```

<a id="sym-1655239"></a>

## boost::geometry::projections::detail::etmerc::base_etmerc_ellipsoid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/etmerc.hpp, строка 173 · function

```
void boost::geometry::projections::detail::etmerc::base_etmerc_ellipsoid::fwd(Parameters const &,T const & lp_lon,T const & lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 173–198

```
175 Объявляет — T sin_Cn, cos_Cn, cos_Ce, sin_Ce, dCn, dCe;
176 Объявляет — T Cn = lp_lat, Ce = lp_lon;
179 Записывает в Cn значение gatg(this->m_proj_parm.cbg, PROJ_ETMERC_ORDER, Cn)
181 Записывает в sin_Cn значение sin(Cn)
182 Записывает в cos_Cn значение cos(Cn)
183 Записывает в sin_Ce значение sin(Ce)
184 Записывает в cos_Ce значение cos(Ce)
186 Записывает в Cn значение atan2(sin_Cn, cos_Ce*cos_Cn)
187 Записывает в Ce значение atan2(sin_Ce*cos_Cn, boost::math::hypot(sin_Cn, cos_Cn*cos_Ce))
190 Записывает в Ce значение asinhy(tan(Ce))
191 Обновляет Cn операцией += с clenS(this->m_proj_parm.gtu, PROJ_ETMERC_ORDER, 2*Cn, 2*Ce, &dCn, &dCe)
192 Обновляет Ce операцией += с dCe
193 Если (fabs(Ce) <= 2.623395162778)
194   Записывает в xy_y значение this->m_proj_parm.Qn * Cn + this->m_proj_parm.Zb
195   Записывает в xy_x значение this->m_proj_parm.Qn * Ce
196 Иначе
197   Записывает в xy_x значение xy_y = HUGE_VAL
```

<a id="sym-1655240"></a>

## boost::geometry::projections::detail::etmerc::base_etmerc_ellipsoid::inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/etmerc.hpp, строка 202 · function

```
void boost::geometry::projections::detail::etmerc::base_etmerc_ellipsoid::inv(Parameters const &,T const & xy_x,T const & xy_y,T & lp_lon,T & lp_lat) const
```

AST · строки 202–229

```
204 Объявляет — T sin_Cn, cos_Cn, cos_Ce, sin_Ce, dCn, dCe;
205 Объявляет — T Cn = xy_y, Ce = xy_x;
208 Записывает в Cn значение (Cn - this->m_proj_parm.Zb)/this->m_proj_parm.Qn
209 Записывает в Ce значение Ce/this->m_proj_parm.Qn
211 Если (fabs(Ce) <= 2.623395162778)
213   Обновляет Cn операцией += с clenS(this->m_proj_parm.utg, PROJ_ETMERC_ORDER, 2*Cn, 2*Ce, &dCn, &dCe)
214   Обновляет Ce операцией += с dCe
215   Записывает в Ce значение atan(sinh(Ce))
217   Записывает в sin_Cn значение sin(Cn)
218   Записывает в cos_Cn значение cos(Cn)
219   Записывает в sin_Ce значение sin(Ce)
220   Записывает в cos_Ce значение cos(Ce)
221   Записывает в Ce значение atan2(sin_Ce, cos_Ce*cos_Cn)
222   Записывает в Cn значение atan2(sin_Cn*cos_Ce, boost::math::hypot(sin_Ce, cos_Ce*cos_Cn))
224   Записывает в lp_lat значение gatg(this->m_proj_parm.cgb, PROJ_ETMERC_ORDER, Cn)
225   Записывает в lp_lon значение Ce
227 Иначе
228   Записывает в lp_lat значение lp_lon = HUGE_VAL
```

<a id="sym-1655241"></a>

## boost::geometry::projections::detail::etmerc::base_etmerc_ellipsoid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/etmerc.hpp, строка 231 · function

```
std::string boost::geometry::projections::detail::etmerc::base_etmerc_ellipsoid::get_name()
```

AST · строки 231–234

```
233 Возвращает "etmerc_ellipsoid"
```

<a id="sym-1655242"></a>

## boost::geometry::projections::detail::etmerc::setup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/etmerc.hpp, строка 239 · function

```
void boost::geometry::projections::detail::etmerc::setup(Parameters & par,par_etmerc<T> & proj_parm)
```

AST · строки 239–320

```
241 Объявляет — T f, n, np, Z;
243 Если (par.es <= 0)
244   Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_ellipsoid_use_required) )
247 Записывает в f значение par.es / (1 + sqrt(1 - par.es))
250 Записывает в np значение n = f/(2 - f)
257 Записывает в proj_parm.cgb[0] значение n*( 2 + n*(-2/3.0 + n*(-2 + n*(116/45.0 + n*(26/45.0 + n*(-2854/675.0 ))))))
259 Записывает в proj_parm.cbg[0] значение n*(-2 + n*( 2/3.0 + n*( 4/3.0 + n*(-82/45.0 + n*(32/45.0 + n*( 4642/4725.0))))))
261 Обновляет np операцией *= с n
262 Записывает в proj_parm.cgb[1] значение np*(7/3.0 + n*( -8/5.0 + n*(-227/45.0 + n*(2704/315.0 + n*( 2323/945.0)))))
264 Записывает в proj_parm.cbg[1] значение np*(5/3.0 + n*(-16/15.0 + n*( -13/9.0 + n*( 904/315.0 + n*(-1522/945.0)))))
266 Обновляет np операцией *= с n
268 Записывает в proj_parm.cgb[2] значение np*( 56/15.0 + n*(-136/35.0 + n*(-1262/105.0 + n*( 73814/2835.0))))
270 Записывает в proj_parm.cbg[2] значение np*(-26/15.0 + n*( 34/21.0 + n*( 8/5.0 + n*(-12686/2835.0))))
272 Обновляет np операцией *= с n
274 Записывает в proj_parm.cgb[3] значение np*(4279/630.0 + n*(-332/35.0 + n*(-399572/14175.0)))
275 Записывает в proj_parm.cbg[3] значение np*(1237/630.0 + n*( -12/5.0 + n*( -24832/14175.0)))
276 Обновляет np операцией *= с n
277 Записывает в proj_parm.cgb[4] значение np*(4174/315.0 + n*(-144838/6237.0 ))
278 Записывает в proj_parm.cbg[4] значение np*(-734/315.0 + n*( 109598/31185.0))
279 Обновляет np операцией *= с n
280 Записывает в proj_parm.cgb[5] значение np*(601676/22275.0 )
281 Записывает в proj_parm.cbg[5] значение np*(444337/155925.0)
285 Записывает в np значение n*n
287 Записывает в proj_parm.Qn значение par.k0/(1 + n) * (1 + np*(1/4.0 + np*(1/64.0 + np/256.0)))
291 Записывает в proj_parm.utg[0] значение n*(-0.5 + n*( 2/3.0 + n*(-37/96.0 + n*( 1/360.0 + n*( 81/512.0 + n*(-96199/604800.0))))))
293 Записывает в proj_parm.gtu[0] значение n*( 0.5 + n*(-2/3.0 + n*( 5/16.0 + n*(41/180.0 + n*(-127/288.0 + n*( 7891/37800.0 ))))))
295 Записывает в proj_parm.utg[1] значение np*(-1/48.0 + n*(-1/15.0 + n*(437/1440.0 + n*(-46/105.0 + n*( 1118711/3870720.0)))))
297 Записывает в proj_parm.gtu[1] значение np*(13/48.0 + n*(-3/5.0 + n*(557/1440.0 + n*(281/630.0 + n*(-1983433/1935360.0)))))
299 Обновляет np операцией *= с n
300 Записывает в proj_parm.utg[2] значение np*(-17/480.0 + n*( 37/840.0 + n*( 209/4480.0 + n*( -5569/90720.0 ))))
302 Записывает в proj_parm.gtu[2] значение np*( 61/240.0 + n*(-103/140.0 + n*(15061/26880.0 + n*(167603/181440.0))))
304 Обновляет np операцией *= с n
305 Записывает в proj_parm.utg[3] значение np*(-4397/161280.0 + n*( 11/504.0 + n*( 830251/7257600.0)))
306 Записывает в proj_parm.gtu[3] значение np*(49561/161280.0 + n*(-179/168.0 + n*(6601661/7257600.0)))
307 Обновляет np операцией *= с n
308 Записывает в proj_parm.utg[4] значение np*(-4583/161280.0 + n*( 108847/3991680.0))
309 Записывает в proj_parm.gtu[4] значение np*(34729/80640.0 + n*(-3418889/1995840.0))
310 Обновляет np операцией *= с n
311 Записывает в proj_parm.utg[5] значение np*(-20648693/638668800.0)
312 Записывает в proj_parm.gtu[5] значение np*(212378941/319334400.0)
315 Записывает в Z значение gatg(proj_parm.cbg, PROJ_ETMERC_ORDER, par.phi0)
319 Записывает в proj_parm.Zb значение - proj_parm.Qn*(Z + clens(proj_parm.gtu, PROJ_ETMERC_ORDER, 2*Z))
```

<a id="sym-1655243"></a>

## boost::geometry::projections::detail::etmerc::setup_etmerc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/etmerc.hpp, строка 324 · function

```
void boost::geometry::projections::detail::etmerc::setup_etmerc(Parameters & par,par_etmerc<T> & proj_parm)
```

Передаёт управление setup с аргументами par, proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 324–327

```
326 Вызывает setup(par, proj_parm)
```

<a id="sym-1655244"></a>

## boost::geometry::projections::detail::etmerc::setup_utm

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/etmerc.hpp, строка 331 · function

```
void boost::geometry::projections::detail::etmerc::setup_utm(Params const & params,Parameters & par,par_etmerc<T> & proj_parm)
```

AST · строки 331–364

```
333 Объявляет — static const T pi = detail::pi<T>();
335 Объявляет — int zone;
337 Если (par.es == 0.0)
338   Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_ellipsoid_use_required) )
341 Записывает в par.y0 значение pj_get_param_b<srs::spar::south>(params, "south", srs::dpar::south) ? 10000000. : 0.
342 Записывает в par.x0 значение 500000.
343 Если (pj_param_i<srs::spar::zone>(params, "zone", srs::dpar::zone, zone))
345   Если (zone > 0 && zone <= 60)
346     Операция — --zone
347   Иначе
348     Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_invalid_utm_zone) )
351 Иначе
353   Записывает в zone значение int_floor((adjlon(par.lam0) + pi) * 30. / pi)
354   Если (zone < 0)
355     Записывает в zone значение 0
356   Иначе
356     Если (zone >= 60)
357       Записывает в zone значение 59
359 Записывает в par.lam0 значение (zone + .5) * pi / 30. - pi
360 Записывает в par.k0 значение 0.9996
361 Записывает в par.phi0 значение 0.
363 Вызывает setup(par, proj_parm)
```

<a id="sym-1655245"></a>

## boost::geometry::projections::etmerc_ellipsoid::etmerc_ellipsoid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/etmerc.hpp, строка 388 · function

```
boost::geometry::projections::etmerc_ellipsoid::etmerc_ellipsoid(Params const &,Parameters & par)
```

Передаёт управление detail::etmerc::setup_etmerc с аргументами par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 388–391

```
390 Вызывает detail::etmerc::setup_etmerc(par, this->m_proj_parm)
```

<a id="sym-1655246"></a>

## boost::geometry::projections::utm_ellipsoid::utm_ellipsoid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/etmerc.hpp, строка 413 · function

```
boost::geometry::projections::utm_ellipsoid::utm_ellipsoid(Params const & params,Parameters & par)
```

Передаёт управление detail::etmerc::setup_utm с аргументами params, par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 413–416

```
415 Вызывает detail::etmerc::setup_utm(params, par, this->m_proj_parm)
```

<a id="sym-1655247"></a>

## boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/etmerc.hpp, строка 424 · function

```
boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI(srs::spar::proj_etmerc,etmerc_ellipsoid)
```

Границы Ctags · строки 424–435

```
433 Вызывает BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(etmerc, etmerc_entry)
434 Вызывает BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(utm, utm_entry)
```

<a id="sym-1655248"></a>

## boost::geometry::projections::detail::fahey::base_fahey_spheroid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/fahey.hpp, строка 65 · function

```
void boost::geometry::projections::detail::fahey::base_fahey_spheroid::fwd(Parameters const &,T const & lp_lon,T const & lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 65–70

```
67 Записывает в xy_x значение tan(0.5 * lp_lat)
68 Записывает в xy_y значение 1.819152 * xy_x
69 Записывает в xy_x значение 0.819152 * lp_lon * asqrt(1 - xy_x * xy_x)
```

<a id="sym-1655249"></a>

## boost::geometry::projections::detail::fahey::base_fahey_spheroid::inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/fahey.hpp, строка 74 · function

```
void boost::geometry::projections::detail::fahey::base_fahey_spheroid::inv(Parameters const &,T const & xy_x,T xy_y,T & lp_lon,T & lp_lat) const
```

AST · строки 74–80

```
76 Обновляет xy_y операцией /= с 1.819152
77 Записывает в lp_lat значение 2. * atan(xy_y)
78 Записывает в xy_y значение 1. - xy_y * xy_y
79 Записывает в lp_lon значение fabs(xy_y) < tolerance ? 0. : xy_x / (0.819152 * sqrt(xy_y))
```

<a id="sym-1655250"></a>

## boost::geometry::projections::detail::fahey::base_fahey_spheroid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/fahey.hpp, строка 82 · function

```
std::string boost::geometry::projections::detail::fahey::base_fahey_spheroid::get_name()
```

AST · строки 82–85

```
84 Возвращает "fahey_spheroid"
```

<a id="sym-1655251"></a>

## boost::geometry::projections::detail::fahey::setup_fahey

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/fahey.hpp, строка 91 · function

```
void boost::geometry::projections::detail::fahey::setup_fahey(Parameters & par)
```

AST · строки 91–94

```
93 Записывает в par.es значение 0.
```

<a id="sym-1655252"></a>

## boost::geometry::projections::fahey_spheroid::fahey_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/fahey.hpp, строка 115 · function

```
boost::geometry::projections::fahey_spheroid::fahey_spheroid(Params const &,Parameters & par)
```

Передаёт управление detail::fahey::setup_fahey с аргументами par. Сам вызов записан как отдельная инструкция.

AST · строки 115–118

```
117 Вызывает detail::fahey::setup_fahey(par)
```

<a id="sym-1655253"></a>

## boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/fahey.hpp, строка 126 · function

```
boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI(srs::spar::proj_fahey,fahey_spheroid)
```

Передаёт управление BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY с аргументами fahey, fahey_entry. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 126–134

```
133 Вызывает BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(fahey, fahey_entry)
```

<a id="sym-1655254"></a>

## boost::geometry::projections::detail::fouc_s::base_fouc_s_spheroid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/fouc_s.hpp, строка 77 · function

```
void boost::geometry::projections::detail::fouc_s::base_fouc_s_spheroid::fwd(Parameters const &,T const & lp_lon,T const & lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 77–84

```
79 Объявляет — T t;
81 Записывает в t значение cos(lp_lat)
82 Записывает в xy_x значение lp_lon * t / (this->m_proj_parm.n + this->m_proj_parm.n1 * t)
83 Записывает в xy_y значение this->m_proj_parm.n * lp_lat + this->m_proj_parm.n1 * sin(lp_lat)
```

<a id="sym-1655255"></a>

## boost::geometry::projections::detail::fouc_s::base_fouc_s_spheroid::inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/fouc_s.hpp, строка 88 · function

```
void boost::geometry::projections::detail::fouc_s::base_fouc_s_spheroid::inv(Parameters const &,T const & xy_x,T const & xy_y,T & lp_lon,T & lp_lat) const
```

AST · строки 88–109

```
90 Объявляет — static T const half_pi = detail::half_pi<T>();
92 Объявляет — T V;
93 Объявляет — int i;
95 Если (this->m_proj_parm.n != 0.0)
96   Записывает в lp_lat значение xy_y
97   Цикл — for (i = max_iter; i ; --i)
98     Обновляет lp_lat операцией -= с V = (this->m_proj_parm.n * lp_lat + this->m_proj_parm.n1 * sin(lp_lat) - xy_y ) / (this->m_proj_parm.n + this->m_proj_parm.n1 * cos(lp_lat))
100     Если (fabs(V) < loop_tol)
101       Выходит из ближайшего цикла или switch — break;
103   Если (!i)
104     Записывает в lp_lat значение xy_y < 0. ? -half_pi : half_pi
105 Иначе
106   Записывает в lp_lat значение aasin(xy_y)
107 Записывает в V значение cos(lp_lat)
108 Записывает в lp_lon значение xy_x * (this->m_proj_parm.n + this->m_proj_parm.n1 * V) / V
```

<a id="sym-1655256"></a>

## boost::geometry::projections::detail::fouc_s::base_fouc_s_spheroid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/fouc_s.hpp, строка 111 · function

```
std::string boost::geometry::projections::detail::fouc_s::base_fouc_s_spheroid::get_name()
```

AST · строки 111–114

```
113 Возвращает "fouc_s_spheroid"
```

<a id="sym-1655257"></a>

## boost::geometry::projections::detail::fouc_s::setup_fouc_s

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/fouc_s.hpp, строка 120 · function

```
void boost::geometry::projections::detail::fouc_s::setup_fouc_s(Params const & params,Parameters & par,par_fouc_s<T> & proj_parm)
```

AST · строки 120–128

```
122 Записывает в proj_parm.n значение pj_get_param_f<T, srs::spar::n>(params, "n", srs::dpar::n)
123 Если ((proj_parm.n < 0.) || (proj_parm.n > 1.))
124   Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_n_out_of_range) )
126 Записывает в proj_parm.n1 значение 1. - proj_parm.n
127 Записывает в par.es значение 0
```

<a id="sym-1655258"></a>

## boost::geometry::projections::fouc_s_spheroid::fouc_s_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/fouc_s.hpp, строка 151 · function

```
boost::geometry::projections::fouc_s_spheroid::fouc_s_spheroid(Params const & params,Parameters & par)
```

Передаёт управление detail::fouc_s::setup_fouc_s с аргументами params, par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 151–154

```
153 Вызывает detail::fouc_s::setup_fouc_s(params, par, this->m_proj_parm)
```

<a id="sym-1655259"></a>

## boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/fouc_s.hpp, строка 162 · function

```
boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI(srs::spar::proj_fouc_s,fouc_s_spheroid)
```

Передаёт управление BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY с аргументами fouc_s, fouc_s_entry. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 162–170

```
169 Вызывает BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(fouc_s, fouc_s_entry)
```

<a id="sym-1655260"></a>

## boost::geometry::projections::detail::gall::base_gall_spheroid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/gall.hpp, строка 67 · function

```
void boost::geometry::projections::detail::gall::base_gall_spheroid::fwd(Parameters const &,T const & lp_lon,T const & lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 67–71

```
69 Записывает в xy_x значение XF * lp_lon
70 Записывает в xy_y значение YF * tan(.5 * lp_lat)
```

<a id="sym-1655261"></a>

## boost::geometry::projections::detail::gall::base_gall_spheroid::inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/gall.hpp, строка 75 · function

```
void boost::geometry::projections::detail::gall::base_gall_spheroid::inv(Parameters const &,T const & xy_x,T const & xy_y,T & lp_lon,T & lp_lat) const
```

AST · строки 75–79

```
77 Записывает в lp_lon значение RXF * xy_x
78 Записывает в lp_lat значение 2. * atan(xy_y * RYF)
```

<a id="sym-1655262"></a>

## boost::geometry::projections::detail::gall::base_gall_spheroid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/gall.hpp, строка 81 · function

```
std::string boost::geometry::projections::detail::gall::base_gall_spheroid::get_name()
```

AST · строки 81–84

```
83 Возвращает "gall_spheroid"
```

<a id="sym-1655263"></a>

## boost::geometry::projections::detail::gall::setup_gall

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/gall.hpp, строка 90 · function

```
void boost::geometry::projections::detail::gall::setup_gall(Parameters & par)
```

Выполняет присваивание par.es из 0.0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 90–93

```
92 Записывает в par.es значение 0.0
```

<a id="sym-1655264"></a>

## boost::geometry::projections::gall_spheroid::gall_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/gall.hpp, строка 114 · function

```
boost::geometry::projections::gall_spheroid::gall_spheroid(Params const &,Parameters & par)
```

Передаёт управление detail::gall::setup_gall с аргументами par. Сам вызов записан как отдельная инструкция.

AST · строки 114–117

```
116 Вызывает detail::gall::setup_gall(par)
```

<a id="sym-1655265"></a>

## boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/gall.hpp, строка 125 · function

```
boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI(srs::spar::proj_gall,gall_spheroid)
```

Передаёт управление BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY с аргументами gall, gall_entry. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 125–133

```
132 Вызывает BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(gall, gall_entry)
```

<a id="sym-1655266"></a>

## boost::geometry::projections::detail::geocent::base_geocent_other::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/geocent.hpp, строка 68 · function

```
void boost::geometry::projections::detail::geocent::base_geocent_other::fwd(Parameters const &,T const & lp_lon,T const & lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 68–72

```
70 Записывает в xy_x значение lp_lon
71 Записывает в xy_y значение lp_lat
```

<a id="sym-1655267"></a>

## boost::geometry::projections::detail::geocent::base_geocent_other::inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/geocent.hpp, строка 76 · function

```
void boost::geometry::projections::detail::geocent::base_geocent_other::inv(Parameters const &,T const & xy_x,T const & xy_y,T & lp_lon,T & lp_lat) const
```

AST · строки 76–80

```
78 Записывает в lp_lat значение xy_y
79 Записывает в lp_lon значение xy_x
```

<a id="sym-1655268"></a>

## boost::geometry::projections::detail::geocent::base_geocent_other::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/geocent.hpp, строка 82 · function

```
std::string boost::geometry::projections::detail::geocent::base_geocent_other::get_name()
```

AST · строки 82–85

```
84 Возвращает "geocent_other"
```

<a id="sym-1655269"></a>

## boost::geometry::projections::detail::geocent::setup_geocent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/geocent.hpp, строка 91 · function

```
void boost::geometry::projections::detail::geocent::setup_geocent(Parameters & par)
```

AST · строки 91–96

```
93 Записывает в par.is_geocent значение true
94 Записывает в par.x0 значение 0.0
95 Записывает в par.y0 значение 0.0
```

<a id="sym-1655270"></a>

## boost::geometry::projections::geocent_other::geocent_other

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/geocent.hpp, строка 114 · function

```
boost::geometry::projections::geocent_other::geocent_other(Params const &,Parameters & par)
```

Передаёт управление detail::geocent::setup_geocent с аргументами par. Сам вызов записан как отдельная инструкция.

AST · строки 114–117

```
116 Вызывает detail::geocent::setup_geocent(par)
```

<a id="sym-1655271"></a>

## boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/geocent.hpp, строка 125 · function

```
boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI(srs::spar::proj_geocent,geocent_other)
```

Передаёт управление BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY с аргументами geocent, geocent_entry. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 125–133

```
132 Вызывает BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(geocent, geocent_entry)
```

<a id="sym-1655272"></a>

## boost::geometry::projections::detail::geos::base_geos_ellipsoid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/geos.hpp, строка 85 · function

```
void boost::geometry::projections::detail::geos::base_geos_ellipsoid::fwd(Parameters const &,T const & lp_lon,T lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 85–114

```
87 Объявляет — T r, Vx, Vy, Vz, tmp;
90 Записывает в lp_lat значение atan (this->m_proj_parm.radius_p2 * tan (lp_lat))
94 Записывает в r значение (this->m_proj_parm.radius_p) / boost::math::hypot(this->m_proj_parm.radius_p * cos (lp_lat), sin (lp_lat))
95 Записывает в Vx значение r * cos (lp_lon) * cos (lp_lat)
96 Записывает в Vy значение r * sin (lp_lon) * cos (lp_lat)
97 Записывает в Vz значение r * sin (lp_lat)
100 Если (((this->m_proj_parm.radius_g - Vx) * Vx - Vy * Vy - Vz * Vz * this->m_proj_parm.radius_p_inv2) < 0.)
101   Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_tolerance_condition) )
105 Записывает в tmp значение this->m_proj_parm.radius_g - Vx
107 Если (this->m_proj_parm.flip_axis)
108   Записывает в xy_x значение this->m_proj_parm.radius_g_1 * atan (Vy / boost::math::hypot (Vz, tmp))
109   Записывает в xy_y значение this->m_proj_parm.radius_g_1 * atan (Vz / tmp)
110 Иначе
111   Записывает в xy_x значение this->m_proj_parm.radius_g_1 * atan (Vy / tmp)
112   Записывает в xy_y значение this->m_proj_parm.radius_g_1 * atan (Vz / boost::math::hypot (Vy, tmp))
```

<a id="sym-1655273"></a>

## boost::geometry::projections::detail::geos::base_geos_ellipsoid::inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/geos.hpp, строка 118 · function

```
void boost::geometry::projections::detail::geos::base_geos_ellipsoid::inv(Parameters const &,T const & xy_x,T const & xy_y,T & lp_lon,T & lp_lat) const
```

AST · строки 118–151

```
120 Объявляет — T Vx, Vy, Vz, a, b, det, k;
123 Записывает в Vx значение -1.0
125 Если (this->m_proj_parm.flip_axis)
126   Записывает в Vz значение tan (xy_y / this->m_proj_parm.radius_g_1)
127   Записывает в Vy значение tan (xy_x / this->m_proj_parm.radius_g_1) * boost::math::hypot(1.0, Vz)
128 Иначе
129   Записывает в Vy значение tan (xy_x / this->m_proj_parm.radius_g_1)
130   Записывает в Vz значение tan (xy_y / this->m_proj_parm.radius_g_1) * boost::math::hypot(1.0, Vy)
134 Записывает в a значение Vz / this->m_proj_parm.radius_p
135 Записывает в a значение Vy * Vy + a * a + Vx * Vx
136 Записывает в b значение 2 * this->m_proj_parm.radius_g * Vx
137 Если ((det = (b * b) - 4 * a * this->m_proj_parm.C) < 0.)
138   Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_tolerance_condition) )
142 Записывает в k значение (-b - sqrt(det)) / (2. * a)
143 Записывает в Vx значение this->m_proj_parm.radius_g + k * Vx
144 Обновляет Vy операцией *= с k
145 Обновляет Vz операцией *= с k
148 Записывает в lp_lon значение atan2 (Vy, Vx)
149 Записывает в lp_lat значение atan (Vz * cos (lp_lon) / Vx)
150 Записывает в lp_lat значение atan (this->m_proj_parm.radius_p_inv2 * tan (lp_lat))
```

<a id="sym-1655274"></a>

## boost::geometry::projections::detail::geos::base_geos_ellipsoid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/geos.hpp, строка 153 · function

```
std::string boost::geometry::projections::detail::geos::base_geos_ellipsoid::get_name()
```

AST · строки 153–156

```
155 Возвращает "geos_ellipsoid"
```

<a id="sym-1655275"></a>

## boost::geometry::projections::detail::geos::base_geos_spheroid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/geos.hpp, строка 167 · function

```
void boost::geometry::projections::detail::geos::base_geos_spheroid::fwd(Parameters const &,T const & lp_lon,T const & lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 167–193

```
169 Объявляет — T Vx, Vy, Vz, tmp;
173 Записывает в tmp значение cos(lp_lat)
174 Записывает в Vx значение cos (lp_lon) * tmp
175 Записывает в Vy значение sin (lp_lon) * tmp
176 Записывает в Vz значение sin (lp_lat)
180 Если (((this->m_proj_parm.radius_g - Vx) * Vx - Vy * Vy - Vz * Vz) < 0.)
181   Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_tolerance_condition) )
184 Записывает в tmp значение this->m_proj_parm.radius_g - Vx
186 Если (this->m_proj_parm.flip_axis)
187   Записывает в xy_x значение this->m_proj_parm.radius_g_1 * atan(Vy / boost::math::hypot(Vz, tmp))
188   Записывает в xy_y значение this->m_proj_parm.radius_g_1 * atan(Vz / tmp)
189 Иначе
190   Записывает в xy_x значение this->m_proj_parm.radius_g_1 * atan(Vy / tmp)
191   Записывает в xy_y значение this->m_proj_parm.radius_g_1 * atan(Vz / boost::math::hypot(Vy, tmp))
```

<a id="sym-1655276"></a>

## boost::geometry::projections::detail::geos::base_geos_spheroid::inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/geos.hpp, строка 197 · function

```
void boost::geometry::projections::detail::geos::base_geos_spheroid::inv(Parameters const &,T const & xy_x,T const & xy_y,T & lp_lon,T & lp_lat) const
```

AST · строки 197–227

```
199 Объявляет — T Vx, Vy, Vz, a, b, det, k;
202 Записывает в Vx значение -1.0
203 Если (this->m_proj_parm.flip_axis)
204   Записывает в Vz значение tan (xy_y / (this->m_proj_parm.radius_g - 1.0))
205   Записывает в Vy значение tan (xy_x / (this->m_proj_parm.radius_g - 1.0)) * sqrt (1.0 + Vz * Vz)
206 Иначе
207   Записывает в Vy значение tan (xy_x / (this->m_proj_parm.radius_g - 1.0))
208   Записывает в Vz значение tan (xy_y / (this->m_proj_parm.radius_g - 1.0)) * sqrt (1.0 + Vy * Vy)
212 Записывает в a значение Vy * Vy + Vz * Vz + Vx * Vx
213 Записывает в b значение 2 * this->m_proj_parm.radius_g * Vx
214 Если ((det = (b * b) - 4 * a * this->m_proj_parm.C) < 0.)
215   Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_tolerance_condition) )
219 Записывает в k значение (-b - sqrt(det)) / (2 * a)
220 Записывает в Vx значение this->m_proj_parm.radius_g + k * Vx
221 Обновляет Vy операцией *= с k
222 Обновляет Vz операцией *= с k
225 Записывает в lp_lon значение atan2 (Vy, Vx)
226 Записывает в lp_lat значение atan (Vz * cos (lp_lon) / Vx)
```

<a id="sym-1655277"></a>

## boost::geometry::projections::detail::geos::base_geos_spheroid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/geos.hpp, строка 229 · function

```
std::string boost::geometry::projections::detail::geos::base_geos_spheroid::get_name()
```

AST · строки 229–232

```
231 Возвращает "geos_spheroid"
```

<a id="sym-1655278"></a>

## boost::geometry::projections::detail::geos::geos_flip_axis

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/geos.hpp, строка 236 · function

```
bool boost::geometry::projections::detail::geos::geos_flip_axis(srs::detail::proj4_parameters const & params)
```

AST · строки 236–250

```
238 Объявляет — std::string sweep_axis = pj_get_param_s(params, "sweep");
239 Если (sweep_axis.empty())
240   Возвращает false
241 Иначе
242   Если (sweep_axis[1] != '\0' || (sweep_axis[0] != 'x' && sweep_axis[0] != 'y'))
243     Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_invalid_sweep_axis) )
245   Если (sweep_axis[0] == 'x')
246     Возвращает true
247   Иначе
248     Возвращает false
```

<a id="sym-1655279"></a>

## boost::geometry::projections::detail::geos::geos_flip_axis

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/geos.hpp, строка 253 · function

```
bool boost::geometry::projections::detail::geos::geos_flip_axis(srs::dpar::parameters<T> const & params)
```

AST · строки 253–263

```
255 Объявляет — typename srs::dpar::parameters<T>::const_iterator it = pj_param_find(params, srs::dpar::sweep);
257 Если (it == params.end())
258   Возвращает false
259 Иначе
260   Объявляет — srs::dpar::value_sweep s = static_cast<srs::dpar::value_sweep>(it->template get_value<int>());
261   Возвращает s == srs::dpar::sweep_x
```

<a id="sym-1655280"></a>

## boost::geometry::projections::detail::geos::setup_geos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/geos.hpp, строка 267 · function

```
void boost::geometry::projections::detail::geos::setup_geos(Params const & params,Parameters & par,par_geos<T> & proj_parm)
```

AST · строки 267–290

```
269 Объявляет — std::string sweep_axis;
271 Если ((proj_parm.h = pj_get_param_f<T, srs::spar::h>(params, "h", srs::dpar::h)) <= 0.)
272   Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_h_less_than_zero) )
274 Если (par.phi0 != 0.0)
275   Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_unknown_prime_meridian) )
278 Записывает в proj_parm.flip_axis значение geos_flip_axis(params)
280 Записывает в proj_parm.radius_g_1 значение proj_parm.h / par.a
281 Записывает в proj_parm.radius_g значение 1. + proj_parm.radius_g_1
282 Записывает в proj_parm.C значение proj_parm.radius_g * proj_parm.radius_g - 1.0
283 Если (par.es != 0.0)
284   Записывает в proj_parm.radius_p значение sqrt (par.one_es)
285   Записывает в proj_parm.radius_p2 значение par.one_es
286   Записывает в proj_parm.radius_p_inv2 значение par.rone_es
287 Иначе
288   Записывает в proj_parm.radius_p значение proj_parm.radius_p2 = proj_parm.radius_p_inv2 = 1.0
```

<a id="sym-1655281"></a>

## boost::geometry::projections::geos_ellipsoid::geos_ellipsoid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/geos.hpp, строка 315 · function

```
boost::geometry::projections::geos_ellipsoid::geos_ellipsoid(Params const & params,Parameters const & par)
```

Передаёт управление detail::geos::setup_geos с аргументами params, par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 315–318

```
317 Вызывает detail::geos::setup_geos(params, par, this->m_proj_parm)
```

<a id="sym-1655282"></a>

## boost::geometry::projections::geos_spheroid::geos_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/geos.hpp, строка 341 · function

```
boost::geometry::projections::geos_spheroid::geos_spheroid(Params const & params,Parameters const & par)
```

Передаёт управление detail::geos::setup_geos с аргументами params, par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 341–344

```
343 Вызывает detail::geos::setup_geos(params, par, this->m_proj_parm)
```

<a id="sym-1655283"></a>

## boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/geos.hpp, строка 352 · function

```
boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI2(srs::spar::proj_geos,geos_spheroid,geos_ellipsoid)
```

Передаёт управление BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY с аргументами geos, geos_entry. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 352–360

```
359 Вызывает BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(geos, geos_entry)
```

<a id="sym-1655284"></a>

## boost::geometry::projections::detail::gins8::C12

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/gins8.hpp, строка 62 · function

```
T boost::geometry::projections::detail::gins8::C12()
```

AST · строки 62–62

```
62 Возвращает 0.083333333333333333333333333333333333
```

<a id="sym-1655285"></a>

## boost::geometry::projections::detail::gins8::base_gins8_spheroid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/gins8.hpp, строка 69 · function

```
void boost::geometry::projections::detail::gins8::base_gins8_spheroid::fwd(Parameters const &,T const & lp_lon,T const & lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 69–79

```
71 Объявляет — static const T C12 = gins8::C12<T>();
73 Объявляет — T t = lp_lat * lp_lat;
75 Записывает в xy_y значение lp_lat * (1. + t * C12)
76 Записывает в xy_x значение lp_lon * (1. - Cp * t)
77 Записывает в t значение lp_lon * lp_lon
78 Обновляет xy_x операцией *= с (0.87 - Cl * t * t)
```

<a id="sym-1655286"></a>

## boost::geometry::projections::detail::gins8::base_gins8_spheroid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/gins8.hpp, строка 81 · function

```
std::string boost::geometry::projections::detail::gins8::base_gins8_spheroid::get_name()
```

AST · строки 81–84

```
83 Возвращает "gins8_spheroid"
```

<a id="sym-1655287"></a>

## boost::geometry::projections::detail::gins8::setup_gins8

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/gins8.hpp, строка 90 · function

```
void boost::geometry::projections::detail::gins8::setup_gins8(Parameters & par)
```

AST · строки 90–93

```
92 Записывает в par.es значение 0.
```

<a id="sym-1655288"></a>

## boost::geometry::projections::gins8_spheroid::gins8_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/gins8.hpp, строка 115 · function

```
boost::geometry::projections::gins8_spheroid::gins8_spheroid(Params const &,Parameters & par)
```

Передаёт управление detail::gins8::setup_gins8 с аргументами par. Сам вызов записан как отдельная инструкция.

AST · строки 115–118

```
117 Вызывает detail::gins8::setup_gins8(par)
```

<a id="sym-1655289"></a>

## boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_F

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/gins8.hpp, строка 126 · function

```
boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_F(srs::spar::proj_gins8,gins8_spheroid)
```

Передаёт управление BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY с аргументами gins8, gins8_entry. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 126–134

```
133 Вызывает BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(gins8, gins8_entry)
```

<a id="sym-1655290"></a>

## boost::geometry::projections::detail::gn_sinu::base_gn_sinu_ellipsoid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/gn_sinu.hpp, строка 87 · function

```
void boost::geometry::projections::detail::gn_sinu::base_gn_sinu_ellipsoid::fwd(Parameters const & par,T const & lp_lon,T const & lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 87–93

```
89 Объявляет — T s, c;
91 Записывает в xy_y значение pj_mlfn(lp_lat, s = sin(lp_lat), c = cos(lp_lat), this->m_proj_parm.en)
92 Записывает в xy_x значение lp_lon * c / sqrt(1. - par.es * s * s)
```

<a id="sym-1655291"></a>

## boost::geometry::projections::detail::gn_sinu::base_gn_sinu_ellipsoid::inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/gn_sinu.hpp, строка 97 · function

```
void boost::geometry::projections::detail::gn_sinu::base_gn_sinu_ellipsoid::inv(Parameters const & par,T const & xy_x,T const & xy_y,T & lp_lon,T & lp_lat) const
```

AST · строки 97–110

```
99 Объявляет — static const T half_pi = detail::half_pi<T>();
101 Объявляет — T s;
103 Если ((s = fabs(lp_lat = pj_inv_mlfn(xy_y, par.es, this->m_proj_parm.en))) < half_pi)
104   Записывает в s значение sin(lp_lat)
105   Записывает в lp_lon значение xy_x * sqrt(1. - par.es * s * s) / cos(lp_lat)
106 Иначе
106   Если ((s - epsilon10) < half_pi)
107     Записывает в lp_lon значение 0.
108   Иначе
109     Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_tolerance_condition) )
```

<a id="sym-1655292"></a>

## boost::geometry::projections::detail::gn_sinu::base_gn_sinu_ellipsoid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/gn_sinu.hpp, строка 113 · function

```
std::string boost::geometry::projections::detail::gn_sinu::base_gn_sinu_ellipsoid::get_name()
```

AST · строки 113–116

```
115 Возвращает "gn_sinu_ellipsoid"
```

<a id="sym-1655293"></a>

## boost::geometry::projections::detail::gn_sinu::base_gn_sinu_spheroid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/gn_sinu.hpp, строка 127 · function

```
void boost::geometry::projections::detail::gn_sinu::base_gn_sinu_spheroid::fwd(Parameters const &,T const & lp_lon,T lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 127–148

```
129 Если (this->m_proj_parm.m == 0.0)
130   Записывает в lp_lat значение this->m_proj_parm.n != 1. ? aasin(this->m_proj_parm.n * sin(lp_lat)): lp_lat
131 Иначе
132   Объявляет — T k, V;
133   Объявляет — int i;
135   Записывает в k значение this->m_proj_parm.n * sin(lp_lat)
136   Цикл — for (i = max_iter; i ; --i)
137     Обновляет lp_lat операцией -= с V = (this->m_proj_parm.m * lp_lat + sin(lp_lat) - k) / (this->m_proj_parm.m + cos(lp_lat))
139     Если (fabs(V) < loop_tol)
140       Выходит из ближайшего цикла или switch — break;
142   Если (!i)
143     Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_tolerance_condition) )
146 Записывает в xy_x значение this->m_proj_parm.C_x * lp_lon * (this->m_proj_parm.m + cos(lp_lat))
147 Записывает в xy_y значение this->m_proj_parm.C_y * lp_lat
```

<a id="sym-1655294"></a>

## boost::geometry::projections::detail::gn_sinu::base_gn_sinu_spheroid::inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/gn_sinu.hpp, строка 152 · function

```
void boost::geometry::projections::detail::gn_sinu::base_gn_sinu_spheroid::inv(Parameters const &,T const & xy_x,T xy_y,T & lp_lon,T & lp_lat) const
```

AST · строки 152–158

```
154 Обновляет xy_y операцией /= с this->m_proj_parm.C_y
155 Записывает в lp_lat значение (this->m_proj_parm.m != 0.0) ? aasin((this->m_proj_parm.m * xy_y + sin(xy_y)) / this->m_proj_parm.n) : ( this->m_proj_parm.n != 1. ? aasin(sin(xy_y) / this->m_proj_parm.n) : xy_y )
157 Записывает в lp_lon значение xy_x / (this->m_proj_parm.C_x * (this->m_proj_parm.m + cos(xy_y)))
```

<a id="sym-1655295"></a>

## boost::geometry::projections::detail::gn_sinu::base_gn_sinu_spheroid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/gn_sinu.hpp, строка 160 · function

```
std::string boost::geometry::projections::detail::gn_sinu::base_gn_sinu_spheroid::get_name()
```

AST · строки 160–163

```
162 Возвращает "gn_sinu_spheroid"
```

<a id="sym-1655296"></a>

## boost::geometry::projections::detail::gn_sinu::setup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/gn_sinu.hpp, строка 168 · function

```
void boost::geometry::projections::detail::gn_sinu::setup(Parameters & par,par_gn_sinu_s<T> & proj_parm)
```

AST · строки 168–173

```
170 Записывает в par.es значение 0
172 Записывает в proj_parm.C_x значение (proj_parm.C_y = sqrt((proj_parm.m + 1.) / proj_parm.n))/(proj_parm.m + 1.)
```

<a id="sym-1655297"></a>

## boost::geometry::projections::detail::gn_sinu::setup_gn_sinu

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/gn_sinu.hpp, строка 178 · function

```
void boost::geometry::projections::detail::gn_sinu::setup_gn_sinu(Params const & params,Parameters & par,par_gn_sinu_s<T> & proj_parm)
```

AST · строки 178–188

```
180 Если (pj_param_f<srs::spar::n>(params, "n", srs::dpar::n, proj_parm.n) && pj_param_f<srs::spar::m>(params, "m", srs::dpar::m, proj_parm.m))
182   Если (proj_parm.n <= 0 || proj_parm.m < 0)
183     Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_invalid_m_or_n) )
184 Иначе
185   Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_invalid_m_or_n) )
187 Вызывает setup(par, proj_parm)
```

<a id="sym-1655298"></a>

## boost::geometry::projections::detail::gn_sinu::setup_sinu

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/gn_sinu.hpp, строка 192 · function

```
void boost::geometry::projections::detail::gn_sinu::setup_sinu(Parameters const & par,par_gn_sinu_e<T> & proj_parm)
```

AST · строки 192–195

```
194 Записывает в proj_parm.en значение pj_enfn<T>(par.es)
```

<a id="sym-1655299"></a>

## boost::geometry::projections::detail::gn_sinu::setup_sinu

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/gn_sinu.hpp, строка 199 · function

```
void boost::geometry::projections::detail::gn_sinu::setup_sinu(Parameters & par,par_gn_sinu_s<T> & proj_parm)
```

AST · строки 199–204

```
201 Записывает в proj_parm.n значение 1.
202 Записывает в proj_parm.m значение 0.
203 Вызывает setup(par, proj_parm)
```

<a id="sym-1655300"></a>

## boost::geometry::projections::detail::gn_sinu::setup_eck6

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/gn_sinu.hpp, строка 208 · function

```
void boost::geometry::projections::detail::gn_sinu::setup_eck6(Parameters & par,par_gn_sinu_s<T> & proj_parm)
```

AST · строки 208–213

```
210 Записывает в proj_parm.m значение 1.
211 Записывает в proj_parm.n значение 2.570796326794896619231321691
212 Вызывает setup(par, proj_parm)
```

<a id="sym-1655301"></a>

## boost::geometry::projections::detail::gn_sinu::setup_mbtfps

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/gn_sinu.hpp, строка 217 · function

```
void boost::geometry::projections::detail::gn_sinu::setup_mbtfps(Parameters & par,par_gn_sinu_s<T> & proj_parm)
```

AST · строки 217–222

```
219 Записывает в proj_parm.m значение 0.5
220 Записывает в proj_parm.n значение 1.785398163397448309615660845
221 Вызывает setup(par, proj_parm)
```

<a id="sym-1655302"></a>

## boost::geometry::projections::gn_sinu_spheroid::gn_sinu_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/gn_sinu.hpp, строка 246 · function

```
boost::geometry::projections::gn_sinu_spheroid::gn_sinu_spheroid(Params const & params,Parameters & par)
```

Передаёт управление detail::gn_sinu::setup_gn_sinu с аргументами params, par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 246–249

```
248 Вызывает detail::gn_sinu::setup_gn_sinu(params, par, this->m_proj_parm)
```

<a id="sym-1655303"></a>

## boost::geometry::projections::sinu_ellipsoid::sinu_ellipsoid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/gn_sinu.hpp, строка 269 · function

```
boost::geometry::projections::sinu_ellipsoid::sinu_ellipsoid(Params const &,Parameters & par)
```

Передаёт управление detail::gn_sinu::setup_sinu с аргументами par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 269–272

```
271 Вызывает detail::gn_sinu::setup_sinu(par, this->m_proj_parm)
```

<a id="sym-1655304"></a>

## boost::geometry::projections::sinu_spheroid::sinu_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/gn_sinu.hpp, строка 292 · function

```
boost::geometry::projections::sinu_spheroid::sinu_spheroid(Params const &,Parameters & par)
```

Передаёт управление detail::gn_sinu::setup_sinu с аргументами par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 292–295

```
294 Вызывает detail::gn_sinu::setup_sinu(par, this->m_proj_parm)
```

<a id="sym-1655305"></a>

## boost::geometry::projections::eck6_spheroid::eck6_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/gn_sinu.hpp, строка 314 · function

```
boost::geometry::projections::eck6_spheroid::eck6_spheroid(Params const &,Parameters & par)
```

Передаёт управление detail::gn_sinu::setup_eck6 с аргументами par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 314–317

```
316 Вызывает detail::gn_sinu::setup_eck6(par, this->m_proj_parm)
```

<a id="sym-1655306"></a>

## boost::geometry::projections::mbtfps_spheroid::mbtfps_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/gn_sinu.hpp, строка 336 · function

```
boost::geometry::projections::mbtfps_spheroid::mbtfps_spheroid(Params const &,Parameters & par)
```

Передаёт управление detail::gn_sinu::setup_mbtfps с аргументами par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 336–339

```
338 Вызывает detail::gn_sinu::setup_mbtfps(par, this->m_proj_parm)
```

<a id="sym-1655307"></a>

## boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/gn_sinu.hpp, строка 347 · function

```
boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI(srs::spar::proj_gn_sinu,gn_sinu_spheroid)
```

Границы Ctags · строки 347–364

```
360 Вызывает BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(gn_sinu, gn_sinu_entry)
361 Вызывает BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(sinu, sinu_entry)
362 Вызывает BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(eck6, eck6_entry)
363 Вызывает BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(mbtfps, mbtfps_entry)
```

<a id="sym-1655308"></a>

## boost::geometry::projections::detail::gnom::base_gnom_spheroid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/gnom.hpp, строка 84 · function

```
void boost::geometry::projections::detail::gnom::base_gnom_spheroid::fwd(Parameters const &,T const & lp_lon,T const & lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 84–126

```
86 Объявляет — T coslam, cosphi, sinphi;
88 Записывает в sinphi значение sin(lp_lat)
89 Записывает в cosphi значение cos(lp_lat)
90 Записывает в coslam значение cos(lp_lon)
92 Выбор ветви — switch (this->m_proj_parm.mode)
93   Ветка equit
94     Записывает в xy_y значение cosphi * coslam
95     Выходит из ближайшего цикла или switch — break;
96   Ветка obliq
97     Записывает в xy_y значение this->m_proj_parm.sinph0 * sinphi + this->m_proj_parm.cosph0 * cosphi * coslam
98     Выходит из ближайшего цикла или switch — break;
99   Ветка s_pole
100     Записывает в xy_y значение - sinphi
101     Выходит из ближайшего цикла или switch — break;
102   Ветка n_pole
103     Записывает в xy_y значение sinphi
104     Выходит из ближайшего цикла или switch — break;
107 Если (xy_y <= epsilon10)
108   Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_tolerance_condition) )
111 Записывает в xy_x значение (xy_y = 1. / xy_y) * cosphi * sin(lp_lon)
112 Выбор ветви — switch (this->m_proj_parm.mode)
113   Ветка equit
114     Обновляет xy_y операцией *= с sinphi
115     Выходит из ближайшего цикла или switch — break;
116   Ветка obliq
117     Обновляет xy_y операцией *= с this->m_proj_parm.cosph0 * sinphi - this->m_proj_parm.sinph0 * cosphi * coslam
118     Выходит из ближайшего цикла или switch — break;
119   Ветка n_pole
120     Записывает в coslam значение - coslam
121     Операция — BOOST_FALLTHROUGH
122   Ветка s_pole
123     Обновляет xy_y операцией *= с cosphi * coslam
124     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1655309"></a>

## boost::geometry::projections::detail::gnom::base_gnom_spheroid::inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/gnom.hpp, строка 130 · function

```
void boost::geometry::projections::detail::gnom::base_gnom_spheroid::inv(Parameters const & par,T xy_x,T xy_y,T & lp_lon,T & lp_lat) const
```

AST · строки 130–173

```
132 Объявляет — static const T half_pi = detail::half_pi<T>();
134 Объявляет — T rh, cosz, sinz;
136 Записывает в rh значение boost::math::hypot(xy_x, xy_y)
137 Записывает в sinz значение sin(lp_lat = atan(rh))
138 Записывает в cosz значение sqrt(1. - sinz * sinz)
140 Если (fabs(rh) <= epsilon10)
141   Записывает в lp_lat значение par.phi0
142   Записывает в lp_lon значение 0.
143 Иначе
144   Выбор ветви — switch (this->m_proj_parm.mode)
145     Ветка obliq
146       Записывает в lp_lat значение cosz * this->m_proj_parm.sinph0 + xy_y * sinz * this->m_proj_parm.cosph0 / rh
147       Если (fabs(lp_lat) >= 1.)
148         Записывает в lp_lat значение lp_lat > 0. ? half_pi : -half_pi
149       Иначе
150         Записывает в lp_lat значение asin(lp_lat)
151       Записывает в xy_y значение (cosz - this->m_proj_parm.sinph0 * sin(lp_lat)) * rh
152       Обновляет xy_x операцией *= с sinz * this->m_proj_parm.cosph0
153       Выходит из ближайшего цикла или switch — break;
154     Ветка equit
155       Записывает в lp_lat значение xy_y * sinz / rh
156       Если (fabs(lp_lat) >= 1.)
157         Записывает в lp_lat значение lp_lat > 0. ? half_pi : -half_pi
158       Иначе
159         Записывает в lp_lat значение asin(lp_lat)
160       Записывает в xy_y значение cosz * rh
161       Обновляет xy_x операцией *= с sinz
162       Выходит из ближайшего цикла или switch — break;
163     Ветка s_pole
164       Обновляет lp_lat операцией -= с half_pi
165       Выходит из ближайшего цикла или switch — break;
166     Ветка n_pole
167       Записывает в lp_lat значение half_pi - lp_lat
168       Записывает в xy_y значение -xy_y
169       Выходит из ближайшего цикла или switch — break;
171   Записывает в lp_lon значение atan2(xy_x, xy_y)
```

<a id="sym-1655310"></a>

## boost::geometry::projections::detail::gnom::base_gnom_spheroid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/gnom.hpp, строка 175 · function

```
std::string boost::geometry::projections::detail::gnom::base_gnom_spheroid::get_name()
```

AST · строки 175–178

```
177 Возвращает "gnom_spheroid"
```

<a id="sym-1655311"></a>

## boost::geometry::projections::detail::gnom::setup_gnom

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/gnom.hpp, строка 184 · function

```
void boost::geometry::projections::detail::gnom::setup_gnom(Parameters & par,par_gnom<T> & proj_parm)
```

AST · строки 184–199

```
186 Объявляет — static const T half_pi = detail::half_pi<T>();
188 Если (fabs(fabs(par.phi0) - half_pi) < epsilon10)
189   Записывает в proj_parm.mode значение par.phi0 < 0. ? s_pole : n_pole
190 Иначе
190   Если (fabs(par.phi0) < epsilon10)
191     Записывает в proj_parm.mode значение equit
192   Иначе
193     Записывает в proj_parm.mode значение obliq
194     Записывает в proj_parm.sinph0 значение sin(par.phi0)
195     Записывает в proj_parm.cosph0 значение cos(par.phi0)
198 Записывает в par.es значение 0.
```

<a id="sym-1655312"></a>

## boost::geometry::projections::gnom_spheroid::gnom_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/gnom.hpp, строка 220 · function

```
boost::geometry::projections::gnom_spheroid::gnom_spheroid(Params const &,Parameters & par)
```

Передаёт управление detail::gnom::setup_gnom с аргументами par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 220–223

```
222 Вызывает detail::gnom::setup_gnom(par, this->m_proj_parm)
```

<a id="sym-1655313"></a>

## boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/gnom.hpp, строка 231 · function

```
boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI(srs::spar::proj_gnom,gnom_spheroid)
```

Передаёт управление BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY с аргументами gnom, gnom_entry. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 231–239

```
238 Вызывает BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(gnom, gnom_entry)
```

<a id="sym-1655314"></a>

## boost::geometry::projections::detail::goode::par_goode::par_goode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/goode.hpp, строка 79 · function

```
boost::geometry::projections::detail::goode::par_goode::par_goode(Params const & params,Par & par)
```

AST · строки 79–82

```
80 Инициализирует — : sinu(params, par) , moll(params, par)
82 Пустое тело функции.
```

<a id="sym-1655315"></a>

## boost::geometry::projections::detail::goode::s_forward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/goode.hpp, строка 86 · function

```
void boost::geometry::projections::detail::goode::s_forward(T const & lp_lon,T const & lp_lat,T & xy_x,T & xy_y,Par const & par,par_goode<T,Par> const & proj_par)
```

AST · строки 86–95

```
89 Если (fabs(lp_lat) <= PHI_LIM)
90   Вызывает proj_par.sinu.fwd(par, lp_lon, lp_lat, xy_x, xy_y)
91 Иначе
92   Вызывает proj_par.moll.fwd(par, lp_lon, lp_lat, xy_x, xy_y)
93   Обновляет xy_y операцией -= с lp_lat >= 0.0 ? Y_COR : -Y_COR
```

<a id="sym-1655316"></a>

## boost::geometry::projections::detail::goode::s_inverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/goode.hpp, строка 98 · function

```
void boost::geometry::projections::detail::goode::s_inverse(T const & xy_x,T xy_y,T & lp_lon,T & lp_lat,Par const & par,par_goode<T,Par> const & proj_par)
```

AST · строки 98–107

```
101 Если (fabs(xy_y) <= PHI_LIM)
102   Вызывает proj_par.sinu.inv(par, xy_x, xy_y, lp_lon, lp_lat)
103 Иначе
104   Обновляет xy_y операцией += с xy_y >= 0.0 ? Y_COR : -Y_COR
105   Вызывает proj_par.moll.inv(par, xy_x, xy_y, lp_lon, lp_lat)
```

<a id="sym-1655317"></a>

## boost::geometry::projections::detail::goode::setup_goode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/goode.hpp, строка 111 · function

```
Par & boost::geometry::projections::detail::goode::setup_goode(Par & par)
```

Границы Ctags · строки 111–123

```
113 Записывает в par.es значение 0.
122 Возвращает par
```

<a id="sym-1655318"></a>

## boost::geometry::projections::goode_spheroid::goode_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/goode.hpp, строка 146 · function

```
boost::geometry::projections::goode_spheroid::goode_spheroid(Params const & params,Parameters & par)
```

AST · строки 146–148

```
147 Инициализирует — : m_proj_parm(params, detail::goode::setup_goode(par))
148 Пустое тело функции.
```

<a id="sym-1655319"></a>

## boost::geometry::projections::goode_spheroid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/goode.hpp, строка 152 · function

```
void boost::geometry::projections::goode_spheroid::fwd(Parameters const & par,T const & lp_lon,T const & lp_lat,T & xy_x,T & xy_y) const
```

Передаёт управление detail::goode::s_forward с аргументами lp_lon, lp_lat, xy_x, xy_y, par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 152–155

```
154 Вызывает detail::goode::s_forward(lp_lon, lp_lat, xy_x, xy_y, par, this->m_proj_parm)
```

<a id="sym-1655320"></a>

## boost::geometry::projections::goode_spheroid::inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/goode.hpp, строка 159 · function

```
void boost::geometry::projections::goode_spheroid::inv(Parameters const & par,T const & xy_x,T const & xy_y,T & lp_lon,T & lp_lat) const
```

Передаёт управление detail::goode::s_inverse с аргументами xy_x, xy_y, lp_lon, lp_lat, par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 159–162

```
161 Вызывает detail::goode::s_inverse(xy_x, xy_y, lp_lon, lp_lat, par, this->m_proj_parm)
```

<a id="sym-1655321"></a>

## boost::geometry::projections::goode_spheroid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/goode.hpp, строка 164 · function

```
std::string boost::geometry::projections::goode_spheroid::get_name()
```

AST · строки 164–167

```
166 Возвращает "goode_spheroid"
```

<a id="sym-1655322"></a>

## boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/goode.hpp, строка 175 · function

```
boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI(srs::spar::proj_goode,goode_spheroid)
```

Передаёт управление BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY с аргументами goode, goode_entry. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 175–183

```
182 Вызывает BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(goode, goode_entry)
```

<a id="sym-1655323"></a>

## boost::geometry::projections::detail::gstmerc::base_gstmerc_spheroid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/gstmerc.hpp, строка 77 · function

```
void boost::geometry::projections::detail::gstmerc::base_gstmerc_spheroid::fwd(Parameters const & par,T const & lp_lon,T const & lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 77–87

```
79 Объявляет — T L, Ls, sinLs1, Ls1;
81 Записывает в L значение this->m_proj_parm.n1*lp_lon
82 Записывает в Ls значение this->m_proj_parm.c+this->m_proj_parm.n1*log(pj_tsfn(-1.0*lp_lat,-1.0*sin(lp_lat), par.e))
83 Записывает в sinLs1 значение sin(L)/cosh(Ls)
84 Записывает в Ls1 значение log(pj_tsfn(-1.0*asin(sinLs1),0.0,0.0))
85 Записывает в xy_x значение (this->m_proj_parm.XS + this->m_proj_parm.n2*Ls1) * par.ra
86 Записывает в xy_y значение (this->m_proj_parm.YS + this->m_proj_parm.n2*atan(sinh(Ls)/cos(L))) * par.ra
```

<a id="sym-1655324"></a>

## boost::geometry::projections::detail::gstmerc::base_gstmerc_spheroid::inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/gstmerc.hpp, строка 91 · function

```
void boost::geometry::projections::detail::gstmerc::base_gstmerc_spheroid::inv(Parameters const & par,T const & xy_x,T const & xy_y,T & lp_lon,T & lp_lat) const
```

AST · строки 91–100

```
93 Объявляет — T L, LC, sinC;
95 Записывает в L значение atan(sinh((xy_x * par.a - this->m_proj_parm.XS)/this->m_proj_parm.n2)/cos((xy_y * par.a - this->m_proj_parm.YS)/this->m_proj_parm.n2))
96 Записывает в sinC значение sin((xy_y * par.a - this->m_proj_parm.YS)/this->m_proj_parm.n2)/cosh((xy_x * par.a - this->m_proj_parm.XS)/this->m_proj_parm.n2)
97 Записывает в LC значение log(pj_tsfn(-1.0*asin(sinC),0.0,0.0))
98 Записывает в lp_lon значение L/this->m_proj_parm.n1
99 Записывает в lp_lat значение -1.0*pj_phi2(exp((LC-this->m_proj_parm.c)/this->m_proj_parm.n1), par.e)
```

<a id="sym-1655325"></a>

## boost::geometry::projections::detail::gstmerc::base_gstmerc_spheroid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/gstmerc.hpp, строка 102 · function

```
std::string boost::geometry::projections::detail::gstmerc::base_gstmerc_spheroid::get_name()
```

AST · строки 102–105

```
104 Возвращает "gstmerc_spheroid"
```

<a id="sym-1655326"></a>

## boost::geometry::projections::detail::gstmerc::setup_gstmerc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/gstmerc.hpp, строка 111 · function

```
void boost::geometry::projections::detail::gstmerc::setup_gstmerc(Parameters const & par,par_gstmerc<T> & proj_parm)
```

AST · строки 111–121

```
113 Записывает в proj_parm.lamc значение par.lam0
114 Записывает в proj_parm.n1 значение sqrt(T(1)+par.es*math::pow(cos(par.phi0),4)/(T(1)-par.es))
115 Записывает в proj_parm.phic значение asin(sin(par.phi0)/proj_parm.n1)
116 Записывает в proj_parm.c значение log(pj_tsfn(-1.0*proj_parm.phic,0.0,0.0)) - proj_parm.n1*log(pj_tsfn(-1.0*par.phi0,-1.0*sin(par.phi0),par.e))
118 Записывает в proj_parm.n2 значение par.k0*par.a*sqrt(1.0-par.es)/(1.0-par.es*sin(par.phi0)*sin(par.phi0))
119 Записывает в proj_parm.XS значение 0
120 Записывает в proj_parm.YS значение -1.0*proj_parm.n2*proj_parm.phic
```

<a id="sym-1655327"></a>

## boost::geometry::projections::gstmerc_spheroid::gstmerc_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/gstmerc.hpp, строка 147 · function

```
boost::geometry::projections::gstmerc_spheroid::gstmerc_spheroid(Params const &,Parameters const & par)
```

Передаёт управление detail::gstmerc::setup_gstmerc с аргументами par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 147–150

```
149 Вызывает detail::gstmerc::setup_gstmerc(par, this->m_proj_parm)
```

<a id="sym-1655328"></a>

## boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/gstmerc.hpp, строка 158 · function

```
boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI(srs::spar::proj_gstmerc,gstmerc_spheroid)
```

Передаёт управление BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY с аргументами gstmerc, gstmerc_entry. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 158–166

```
165 Вызывает BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(gstmerc, gstmerc_entry)
```

<a id="sym-1655329"></a>

## boost::geometry::projections::detail::hammer::base_hammer_spheroid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/hammer.hpp, строка 73 · function

```
void boost::geometry::projections::detail::hammer::base_hammer_spheroid::fwd(Parameters const &,T lp_lon,T const & lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 73–80

```
75 Объявляет — T cosphi, d;
77 Записывает в d значение sqrt(2./(1. + (cosphi = cos(lp_lat)) * cos(lp_lon *= this->m_proj_parm.w)))
78 Записывает в xy_x значение this->m_proj_parm.m * d * cosphi * sin(lp_lon)
79 Записывает в xy_y значение this->m_proj_parm.rm * d * sin(lp_lat)
```

<a id="sym-1655330"></a>

## boost::geometry::projections::detail::hammer::base_hammer_spheroid::inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/hammer.hpp, строка 84 · function

```
void boost::geometry::projections::detail::hammer::base_hammer_spheroid::inv(Parameters const &,T const & xy_x,T const & xy_y,T & lp_lon,T & lp_lat) const
```

AST · строки 84–97

```
86 Объявляет — T z;
88 Записывает в z значение sqrt(1. - 0.25*this->m_proj_parm.w*this->m_proj_parm.w*xy_x*xy_x - 0.25*xy_y*xy_y)
89 Если (geometry::math::abs(2.*z*z-1.) < epsilon)
90   Записывает в lp_lon значение HUGE_VAL
91   Записывает в lp_lat значение HUGE_VAL
92   Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_lat_or_lon_exceed_limit) )
93 Иначе
94   Записывает в lp_lon значение aatan2(this->m_proj_parm.w * xy_x * z,2. * z * z - 1)/this->m_proj_parm.w
95   Записывает в lp_lat значение aasin(z * xy_y)
```

<a id="sym-1655331"></a>

## boost::geometry::projections::detail::hammer::base_hammer_spheroid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/hammer.hpp, строка 99 · function

```
std::string boost::geometry::projections::detail::hammer::base_hammer_spheroid::get_name()
```

AST · строки 99–102

```
101 Возвращает "hammer_spheroid"
```

<a id="sym-1655332"></a>

## boost::geometry::projections::detail::hammer::setup_hammer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/hammer.hpp, строка 108 · function

```
void boost::geometry::projections::detail::hammer::setup_hammer(Params const & params,Parameters & par,par_hammer<T> & proj_parm)
```

AST · строки 108–127

```
110 Объявляет — T tmp;
112 Если (pj_param_f<srs::spar::w>(params, "W", srs::dpar::w, tmp))
113   Если ((proj_parm.w = fabs(tmp)) <= 0.)
114     Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_w_or_m_zero_or_less) )
115 Иначе
116   Записывает в proj_parm.w значение .5
117 Если (pj_param_f<srs::spar::m>(params, "M", srs::dpar::m, tmp))
118   Если ((proj_parm.m = fabs(tmp)) <= 0.)
119     Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_w_or_m_zero_or_less) )
120 Иначе
121   Записывает в proj_parm.m значение 1.
123 Записывает в proj_parm.rm значение 1. / proj_parm.m
124 Обновляет proj_parm.m операцией /= с proj_parm.w
126 Записывает в par.es значение 0.
```

<a id="sym-1655333"></a>

## boost::geometry::projections::hammer_spheroid::hammer_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/hammer.hpp, строка 152 · function

```
boost::geometry::projections::hammer_spheroid::hammer_spheroid(Params const & params,Parameters & par)
```

Передаёт управление detail::hammer::setup_hammer с аргументами params, par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 152–155

```
154 Вызывает detail::hammer::setup_hammer(params, par, this->m_proj_parm)
```

<a id="sym-1655334"></a>

## boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/hammer.hpp, строка 163 · function

```
boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI(srs::spar::proj_hammer,hammer_spheroid)
```

Текст тела в диапазоне Ctags · строки 163–171

```
170 Строка реализации — BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(hammer, hammer_entry)
```

<a id="sym-1655335"></a>

## boost::geometry::projections::detail::hatano::base_hatano_spheroid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/hatano.hpp, строка 78 · function

```
void boost::geometry::projections::detail::hatano::base_hatano_spheroid::fwd(Parameters const &,T const & lp_lon,T lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 78–90

```
80 Объявляет — T th1, c;
81 Объявляет — int i;
83 Записывает в c значение sin(lp_lat) * (lp_lat < 0. ? CS_ : CN_)
84 Цикл — for (i = n_iter; i; --i)
85   Обновляет lp_lat операцией -= с th1 = (lp_lat + sin(lp_lat) - c) / (1. + cos(lp_lat))
86   Если (fabs(th1) < epsilon)
86     Выходит из ближайшего цикла или switch — break;
88 Записывает в xy_x значение FXC * lp_lon * cos(lp_lat *= .5)
89 Записывает в xy_y значение sin(lp_lat) * (lp_lat < 0. ? FYCS : FYCN)
```

<a id="sym-1655336"></a>

## boost::geometry::projections::detail::hatano::base_hatano_spheroid::inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/hatano.hpp, строка 94 · function

```
void boost::geometry::projections::detail::hatano::base_hatano_spheroid::inv(Parameters const &,T const & xy_x,T const & xy_y,T & lp_lon,T & lp_lat) const
```

AST · строки 94–123

```
96 Объявляет — static T const half_pi = detail::half_pi<T>();
98 Объявляет — T th;
100 Записывает в th значение xy_y * ( xy_y < 0. ? RYCS : RYCN)
101 Если (fabs(th) > 1.)
102   Если (fabs(th) > one_plus_tol)
103     Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_tolerance_condition) )
104   Иначе
105     Записывает в th значение th > 0. ? half_pi : - half_pi
107 Иначе
108   Записывает в th значение asin(th)
111 Записывает в lp_lon значение RXC * xy_x / cos(th)
112 Обновляет th операцией += с th
113 Записывает в lp_lat значение (th + sin(th)) * (xy_y < 0. ? RCS : RCN)
114 Если (fabs(lp_lat) > 1.)
115   Если (fabs(lp_lat) > one_plus_tol)
116     Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_tolerance_condition) )
117   Иначе
118     Записывает в lp_lat значение lp_lat > 0. ? half_pi : - half_pi
120 Иначе
121   Записывает в lp_lat значение asin(lp_lat)
```

<a id="sym-1655337"></a>

## boost::geometry::projections::detail::hatano::base_hatano_spheroid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/hatano.hpp, строка 125 · function

```
std::string boost::geometry::projections::detail::hatano::base_hatano_spheroid::get_name()
```

AST · строки 125–128

```
127 Возвращает "hatano_spheroid"
```

<a id="sym-1655338"></a>

## boost::geometry::projections::detail::hatano::setup_hatano

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/hatano.hpp, строка 134 · function

```
void boost::geometry::projections::detail::hatano::setup_hatano(Parameters & par)
```

AST · строки 134–137

```
136 Записывает в par.es значение 0.
```

<a id="sym-1655339"></a>

## boost::geometry::projections::hatano_spheroid::hatano_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/hatano.hpp, строка 158 · function

```
boost::geometry::projections::hatano_spheroid::hatano_spheroid(Params const &,Parameters & par)
```

Передаёт управление detail::hatano::setup_hatano с аргументами par. Сам вызов записан как отдельная инструкция.

AST · строки 158–161

```
160 Вызывает detail::hatano::setup_hatano(par)
```

<a id="sym-1655340"></a>

## boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/hatano.hpp, строка 169 · function

```
boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI(srs::spar::proj_hatano,hatano_spheroid)
```

Текст тела в диапазоне Ctags · строки 169–177

```
176 Строка реализации — BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(hatano, hatano_entry)
```

<a id="sym-1655341"></a>

## boost::geometry::projections::detail::healpix::pj_sign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/healpix.hpp, строка 117 · function

```
T boost::geometry::projections::detail::healpix::pj_sign(T const & v)
```

AST · строки 117–120

```
119 Возвращает v > 0 ? 1 : (v < 0 ? -1 : 0)
```

<a id="sym-1655342"></a>

## boost::geometry::projections::detail::healpix::get_rotate_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/healpix.hpp, строка 125 · function

```
int boost::geometry::projections::detail::healpix::get_rotate_index(int index)
```

AST · строки 125–144

```
127 Выбор ветви — switch(index)
128   Ветка 0
129     Возвращает 0
130   Ветка 1
131     Возвращает 1
132   Ветка 2
133     Возвращает 2
134   Ветка 3
135     Возвращает 3
136   Ветка -1
137     Возвращает 4
138   Ветка -2
139     Возвращает 5
140   Ветка -3
141     Возвращает 6
143 Возвращает 0
```

<a id="sym-1655343"></a>

## boost::geometry::projections::detail::healpix::pnpoly

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/healpix.hpp, строка 153 · function

```
int boost::geometry::projections::detail::healpix::pnpoly(int nvert,T vert[][2],T const & testx,T const & testy)
```

AST · строки 153–190

```
155 Объявляет — int i;
156 Объявляет — int counter = 0;
157 Объявляет — T xinters;
158 Объявляет — point_xy<T> p1, p2;
161 Цикл — for (i = 0; i < nvert; i++)
162   Если (testx == vert[i][0] && testy == vert[i][1])
163     Возвращает 1
167 Записывает в p1.x значение vert[0][0]
168 Записывает в p1.y значение vert[0][1]
170 Цикл — for (i = 1; i < nvert; i++)
171   Записывает в p2.x значение vert[i % nvert][0]
172   Записывает в p2.y значение vert[i % nvert][1]
173   Если (testy > (std::min)(p1.y, p2.y) && testy <= (std::max)(p1.y, p2.y) && testx <= (std::max)(p1.x, p2.x) && p1.y != p2.y)
178     Записывает в xinters значение (testy-p1.y)*(p2.x-p1.x)/(p2.y-p1.y)+p1.x
179     Если (p1.x == p2.x || testx <= xinters)
180       Операция — counter++
182   Записывает в p1 значение p2
185 Если (counter % 2 == 0)
186   Возвращает 0
187 Иначе
188   Возвращает 1
```

<a id="sym-1655344"></a>

## boost::geometry::projections::detail::healpix::in_image

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/healpix.hpp, строка 199 · function

```
int boost::geometry::projections::detail::healpix::in_image(T const & x,T const & y,int proj,int north_square,int south_square)
```

AST · строки 199–247

```
201 Объявляет — static const T pi = detail::pi<T>();
202 Объявляет — static const T half_pi = detail::half_pi<T>();
203 Объявляет — static const T fourth_pi = detail::fourth_pi<T>();
205 Если (proj == 0)
206   Объявляет — T healpixVertsJit[][2] = { {-pi - epsilon, fourth_pi}, {-3.0*fourth_pi, half_pi + epsilon}, {-half_pi, fourth_pi + epsilon}, {-fourth_pi, half_pi + epsilon}, {0.0, fourth_pi + epsilon}, {fourth_pi, half_pi + epsilon}, {half_pi, fourth_pi + epsilon}, {3.0*fourth_pi, half_pi + epsilon}, {pi + epsilon, fourth_pi}, {pi + epsilon, -fourth_pi}, {3.0*fourth_pi, -half_pi - epsilon}, {half_pi, -fourth_pi - epsilon}, {fourth_pi, -half_pi - epsilon}, {0.0, -fourth_pi - epsilon}, {-fourth_pi, -half_pi - epsilon}, {-half_pi, -fourth_pi - epsilon}, {-3.0*fourth_pi, -half_pi - epsilon}, {-pi - epsilon, -fourth_pi} };
226   Возвращает pnpoly((int)sizeof(healpixVertsJit)/ sizeof(healpixVertsJit[0]), healpixVertsJit, x, y)
228 Иначе
229   Объявляет — T rhealpixVertsJit[][2] = { {-pi - epsilon, fourth_pi + epsilon}, {-pi + north_square*half_pi - epsilon, fourth_pi + epsilon}, {-pi + north_square*half_pi - epsilon, 3.0*fourth_pi + epsilon}, {-pi + (north_square + 1.0)*half_pi + epsilon, 3.0*fourth_pi + epsilon}, {-pi + (north_square + 1.0)*half_pi + epsilon, fourth_pi + epsilon}, {pi + epsilon, fourth_pi + epsilon}, {pi + epsilon, -fourth_pi - epsilon}, {-pi + (south_square + 1.0)*half_pi + epsilon, -fourth_pi - epsilon}, {-pi + (south_square + 1.0)*half_pi + epsilon, -3.0*fourth_pi - epsilon}, {-pi + south_square*half_pi - epsilon, -3.0*fourth_pi - epsilon}, {-pi + south_square*half_pi - epsilon, -fourth_pi - epsilon}, {-pi - epsilon, -fourth_pi - epsilon} };
244   Возвращает pnpoly((int)sizeof(rhealpixVertsJit)/ sizeof(rhealpixVertsJit[0]), rhealpixVertsJit, x, y)
```

<a id="sym-1655345"></a>

## boost::geometry::projections::detail::healpix::auth_lat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/healpix.hpp, строка 254 · function

```
T boost::geometry::projections::detail::healpix::auth_lat(const Parameters & par,const par_healpix<T> & proj_parm,T const & alpha,int inverse)
```

AST · строки 254–272

```
256 Если (inverse == 0)
258   Объявляет — T q = pj_qsfn(sin(alpha), par.e, 1.0 - par.es);
259   Объявляет — T qp = proj_parm.qp;
260   Объявляет — T ratio = q/qp;
262   Если (math::abs(ratio) > 1)
264     Записывает в ratio значение pj_sign(ratio)
267   Возвращает asin(ratio)
268 Иначе
270   Возвращает pj_authlat(alpha, proj_parm.apa)
```

<a id="sym-1655346"></a>

## boost::geometry::projections::detail::healpix::healpix_sphere

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/healpix.hpp, строка 278 · function

```
void boost::geometry::projections::detail::healpix::healpix_sphere(T const & lp_lam,T const & lp_phi,T & xy_x,T & xy_y)
```

AST · строки 278–304

```
280 Объявляет — static const T pi = detail::pi<T>();
281 Объявляет — static const T half_pi = detail::half_pi<T>();
282 Объявляет — static const T fourth_pi = detail::fourth_pi<T>();
284 Объявляет — T lam = lp_lam;
285 Объявляет — T phi = lp_phi;
286 Объявляет — T phi0 = asin(T(2.0)/T(3.0));
289 Если ( fabsl(phi) <= phi0)
290   Записывает в xy_x значение lam
291   Записывает в xy_y значение 3.0*pi/8.0*sin(phi)
292 Иначе
293   Объявляет — T lamc;
294   Объявляет — T sigma = sqrt(3.0*(1 - math::abs(sin(phi))));
295   Объявляет — T cn = floor(2*lam / pi + 2);
296   Если (cn >= 4)
297     Записывает в cn значение 3
299   Записывает в lamc значение -3*fourth_pi + half_pi*cn
300   Записывает в xy_x значение lamc + (lam - lamc)*sigma
301   Записывает в xy_y значение pj_sign(phi)*fourth_pi*(2 - sigma)
303 Завершает вызов без значения
```

<a id="sym-1655347"></a>

## boost::geometry::projections::detail::healpix::healpix_sphere_inverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/healpix.hpp, строка 309 · function

```
void boost::geometry::projections::detail::healpix::healpix_sphere_inverse(T const & xy_x,T const & xy_y,T & lp_lam,T & lp_phi)
```

AST · строки 309–338

```
311 Объявляет — static const T pi = detail::pi<T>();
312 Объявляет — static const T half_pi = detail::half_pi<T>();
313 Объявляет — static const T fourth_pi = detail::fourth_pi<T>();
315 Объявляет — T x = xy_x;
316 Объявляет — T y = xy_y;
317 Объявляет — T y0 = fourth_pi;
320 Если (math::abs(y) <= y0)
321   Записывает в lp_lam значение x
322   Записывает в lp_phi значение asin(8.0*y/(3.0*pi))
323 Иначе
323   Если (fabsl(y) < half_pi)
324     Объявляет — T cn = floor(2.0*x/pi + 2.0);
325     Объявляет — T xc, tau;
326     Если (cn >= 4)
327       Записывает в cn значение 3
329     Записывает в xc значение -3.0*fourth_pi + (half_pi)*cn
330     Записывает в tau значение 2.0 - 4.0*fabsl(y)/pi
331     Записывает в lp_lam значение xc + (x - xc)/tau
332     Записывает в lp_phi значение pj_sign(y)*asin(1.0 - math::pow(tau, 2)/3.0)
333   Иначе
334     Записывает в lp_lam значение -1.0*pi
335     Записывает в lp_phi значение pj_sign(y)*half_pi
337 Завершает вызов без значения
```

<a id="sym-1655348"></a>

## boost::geometry::projections::detail::healpix::vector_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/healpix.hpp, строка 344 · function

```
void boost::geometry::projections::detail::healpix::vector_add(const T a[2],const T b[2],T ret[2])
```

AST · строки 344–350

```
346 Объявляет — int i;
347 Цикл — for(i = 0; i < 2; i++)
348   Записывает в ret[i] значение a[i] + b[i]
```

<a id="sym-1655349"></a>

## boost::geometry::projections::detail::healpix::vector_sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/healpix.hpp, строка 356 · function

```
void boost::geometry::projections::detail::healpix::vector_sub(const T a[2],const T b[2],T ret[2])
```

AST · строки 356–362

```
358 Объявляет — int i;
359 Цикл — for(i = 0; i < 2; i++)
360   Записывает в ret[i] значение a[i] - b[i]
```

<a id="sym-1655350"></a>

## boost::geometry::projections::detail::healpix::dot_product

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/healpix.hpp, строка 369 · function

```
void boost::geometry::projections::detail::healpix::dot_product(const T1 a[2][2],const T2 b[2],T2 ret[2])
```

AST · строки 369–379

```
371 Объявляет — int i, j;
372 Объявляет — int length = 2;
373 Цикл — for(i = 0; i < length; i++)
374   Записывает в ret[i] значение 0
375   Цикл — for(j = 0; j < length; j++)
376     Обновляет ret[i] операцией += с a[i][j]*b[j]
```

<a id="sym-1655351"></a>

## boost::geometry::projections::detail::healpix::get_cap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/healpix.hpp, строка 389 · function

```
cap_map<T> boost::geometry::projections::detail::healpix::get_cap(T x,T const & y,int north_square,int south_square,int inverse)
```

AST · строки 389–471

```
392 Объявляет — static const T pi = detail::pi<T>();
393 Объявляет — static const T half_pi = detail::half_pi<T>();
394 Объявляет — static const T fourth_pi = detail::fourth_pi<T>();
396 Объявляет — cap_map<T> capmap;
397 Объявляет — T c;
398 Записывает в capmap.x значение x
399 Записывает в capmap.y значение y
400 Если (inverse == 0)
401   Если (y > fourth_pi)
402     Записывает в capmap.region значение cap_map<T>::north
403     Записывает в c значение half_pi
404   Иначе
404     Если (y < -fourth_pi)
405       Записывает в capmap.region значение cap_map<T>::south
406       Записывает в c значение -half_pi
407     Иначе
408       Записывает в capmap.region значение cap_map<T>::equatorial
409       Записывает в capmap.cn значение 0
410       Возвращает capmap
413   Если (x < -half_pi)
414     Записывает в capmap.cn значение 0
415     Записывает в capmap.x значение (-3.0*fourth_pi)
416     Записывает в capmap.y значение c
417   Иначе
417     Если (x >= -half_pi && x < 0)
418       Записывает в capmap.cn значение 1
419       Записывает в capmap.x значение -fourth_pi
420       Записывает в capmap.y значение c
421     Иначе
421       Если (x >= 0 && x < half_pi)
422         Записывает в capmap.cn значение 2
423         Записывает в capmap.x значение fourth_pi
424         Записывает в capmap.y значение c
425       Иначе
426         Записывает в capmap.cn значение 3
427         Записывает в capmap.x значение 3.0*fourth_pi
428         Записывает в capmap.y значение c
430 Иначе
431   Если (y > fourth_pi)
432     Записывает в capmap.region значение cap_map<T>::north
433     Записывает в capmap.x значение (-3.0*fourth_pi + north_square*half_pi)
434     Записывает в capmap.y значение half_pi
435     Записывает в x значение x - north_square*half_pi
436   Иначе
436     Если (y < -fourth_pi)
437       Записывает в capmap.region значение cap_map<T>::south
438       Записывает в capmap.x значение (-3.0*fourth_pi + south_square*pi/2)
439       Записывает в capmap.y значение -half_pi
440       Записывает в x значение x - south_square*half_pi
441     Иначе
442       Записывает в capmap.region значение cap_map<T>::equatorial
443       Записывает в capmap.cn значение 0
444       Возвращает capmap
448   Если (capmap.region == cap_map<T>::north)
449     Если (y >= -x - fourth_pi - epsilon && y < x + 5.0*fourth_pi - epsilon)
450       Записывает в capmap.cn значение (north_square + 1) % 4
451     Иначе
451       Если (y > -x -fourth_pi + epsilon && y >= x + 5.0*fourth_pi - epsilon)
452         Записывает в capmap.cn значение (north_square + 2) % 4
453       Иначе
453         Если (y <= -x -fourth_pi + epsilon && y > x + 5.0*fourth_pi + epsilon)
454           Записывает в capmap.cn значение (north_square + 3) % 4
455         Иначе
456           Записывает в capmap.cn значение north_square
458   Иначе
458     Если (capmap.region == cap_map<T>::south)
459       Если (y <= x + fourth_pi + epsilon && y > -x - 5.0*fourth_pi + epsilon)
460         Записывает в capmap.cn значение (south_square + 1) % 4
461       Иначе
461         Если (y < x + fourth_pi - epsilon && y <= -x - 5.0*fourth_pi + epsilon)
462           Записывает в capmap.cn значение (south_square + 2) % 4
463         Иначе
463           Если (y >= x + fourth_pi - epsilon && y < -x - 5.0*fourth_pi - epsilon)
464             Записывает в capmap.cn значение (south_square + 3) % 4
465           Иначе
466             Записывает в capmap.cn значение south_square
470 Возвращает capmap
```

<a id="sym-1655352"></a>

## boost::geometry::projections::detail::healpix::combine_caps

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/healpix.hpp, строка 482 · function

```
void boost::geometry::projections::detail::healpix::combine_caps(T & xy_x,T & xy_y,int north_square,int south_square,int inverse)
```

AST · строки 482–547

```
485 Объявляет — static const T half_pi = detail::half_pi<T>();
486 Объявляет — static const T fourth_pi = detail::fourth_pi<T>();
488 Объявляет — T v[2];
489 Объявляет — T c[2];
490 Объявляет — T vector[2];
491 Объявляет — T v_min_c[2];
492 Объявляет — T ret_dot[2];
493 Объявляет — const double (*tmpRot)[2];
494 Объявляет — int pole = 0;
496 Объявляет — cap_map<T> capmap = get_cap(xy_x, xy_y, north_square, south_square, inverse);
497 Если (capmap.region == cap_map<T>::equatorial)
498   Записывает в xy_x значение capmap.x
499   Записывает в xy_y значение capmap.y
500   Завершает вызов без значения
503 Записывает в v[0] значение xy_x
503 Записывает в v[1] значение xy_y
504 Записывает в c[0] значение capmap.x
504 Записывает в c[1] значение capmap.y
506 Если (inverse == 0)
510   Если (capmap.region == cap_map<T>::north)
511     Записывает в pole значение north_square
512     Записывает в tmpRot значение rot[get_rotate_index(capmap.cn - pole)]
513   Иначе
514     Записывает в pole значение south_square
515     Записывает в tmpRot значение rot[get_rotate_index(-1*(capmap.cn - pole))]
517 Иначе
522   Если (capmap.region == cap_map<T>::north)
523     Записывает в pole значение north_square
524     Записывает в tmpRot значение rot[get_rotate_index(-1*(capmap.cn - pole))]
525   Иначе
526     Записывает в pole значение south_square
527     Записывает в tmpRot значение rot[get_rotate_index(capmap.cn - pole)]
531 Вызывает vector_sub(v, c, v_min_c)
532 Вызывает dot_product(tmpRot, v_min_c, ret_dot)
535 Объявляет — T a[2];
537 Объявляет — T* pa = a;
540 Записывает в pa[0] значение -3.0*fourth_pi + ((inverse == 0) ? pole : capmap.cn) *half_pi
541 Записывает в pa[1] значение half_pi
542 Вызывает vector_add(ret_dot, a, vector)
545 Записывает в xy_x значение vector[0]
546 Записывает в xy_y значение vector[1]
```

<a id="sym-1655353"></a>

## boost::geometry::projections::detail::healpix::base_healpix_ellipsoid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/healpix.hpp, строка 556 · function

```
void boost::geometry::projections::detail::healpix::base_healpix_ellipsoid::fwd(Parameters const & par,T const & lp_lon,T lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 556–560

```
558 Записывает в lp_lat значение auth_lat(par, m_proj_parm, lp_lat, 0)
559 Возвращает healpix_sphere(lp_lon, lp_lat, xy_x, xy_y)
```

<a id="sym-1655354"></a>

## boost::geometry::projections::detail::healpix::base_healpix_ellipsoid::inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/healpix.hpp, строка 564 · function

```
void boost::geometry::projections::detail::healpix::base_healpix_ellipsoid::inv(Parameters const & par,T const & xy_x,T const & xy_y,T & lp_lon,T & lp_lat) const
```

AST · строки 564–574

```
567 Если (in_image(xy_x, xy_y, 0, 0, 0) == 0)
568   Записывает в lp_lon значение HUGE_VAL
569   Записывает в lp_lat значение HUGE_VAL
570   Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_invalid_x_or_y) )
572 Вызывает healpix_sphere_inverse(xy_x, xy_y, lp_lon, lp_lat)
573 Записывает в lp_lat значение auth_lat(par, m_proj_parm, lp_lat, 1)
```

<a id="sym-1655355"></a>

## boost::geometry::projections::detail::healpix::base_healpix_ellipsoid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/healpix.hpp, строка 576 · function

```
std::string boost::geometry::projections::detail::healpix::base_healpix_ellipsoid::get_name()
```

AST · строки 576–579

```
578 Возвращает "healpix_ellipsoid"
```

<a id="sym-1655356"></a>

## boost::geometry::projections::detail::healpix::base_healpix_spheroid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/healpix.hpp, строка 590 · function

```
void boost::geometry::projections::detail::healpix::base_healpix_spheroid::fwd(Parameters const &,T const & lp_lon,T const & lp_lat,T & xy_x,T & xy_y) const
```

Возвращает результат healpix_sphere с аргументами lp_lon, lp_lat, xy_x, xy_y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 590–593

```
592 Возвращает healpix_sphere(lp_lon, lp_lat, xy_x, xy_y)
```

<a id="sym-1655357"></a>

## boost::geometry::projections::detail::healpix::base_healpix_spheroid::inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/healpix.hpp, строка 597 · function

```
void boost::geometry::projections::detail::healpix::base_healpix_spheroid::inv(Parameters const &,T const & xy_x,T const & xy_y,T & lp_lon,T & lp_lat) const
```

AST · строки 597–606

```
600 Если (in_image(xy_x, xy_y, 0, 0, 0) == 0)
601   Записывает в lp_lon значение HUGE_VAL
602   Записывает в lp_lat значение HUGE_VAL
603   Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_invalid_x_or_y) )
605 Возвращает healpix_sphere_inverse(xy_x, xy_y, lp_lon, lp_lat)
```

<a id="sym-1655358"></a>

## boost::geometry::projections::detail::healpix::base_healpix_spheroid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/healpix.hpp, строка 608 · function

```
std::string boost::geometry::projections::detail::healpix::base_healpix_spheroid::get_name()
```

AST · строки 608–611

```
610 Возвращает "healpix_spheroid"
```

<a id="sym-1655359"></a>

## boost::geometry::projections::detail::healpix::base_rhealpix_ellipsoid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/healpix.hpp, строка 622 · function

```
void boost::geometry::projections::detail::healpix::base_rhealpix_ellipsoid::fwd(Parameters const & par,T const & lp_lon,T lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 622–627

```
624 Записывает в lp_lat значение auth_lat(par, m_proj_parm, lp_lat, 0)
625 Вызывает healpix_sphere(lp_lon, lp_lat, xy_x, xy_y)
626 Вызывает combine_caps(xy_x, xy_y, this->m_proj_parm.north_square, this->m_proj_parm.south_square, 0)
```

<a id="sym-1655360"></a>

## boost::geometry::projections::detail::healpix::base_rhealpix_ellipsoid::inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/healpix.hpp, строка 631 · function

```
void boost::geometry::projections::detail::healpix::base_rhealpix_ellipsoid::inv(Parameters const & par,T xy_x,T xy_y,T & lp_lon,T & lp_lat) const
```

AST · строки 631–642

```
634 Если (in_image(xy_x, xy_y, 1, this->m_proj_parm.north_square, this->m_proj_parm.south_square) == 0)
635   Записывает в lp_lon значение HUGE_VAL
636   Записывает в lp_lat значение HUGE_VAL
637   Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_invalid_x_or_y) )
639 Вызывает combine_caps(xy_x, xy_y, this->m_proj_parm.north_square, this->m_proj_parm.south_square, 1)
640 Вызывает healpix_sphere_inverse(xy_x, xy_y, lp_lon, lp_lat)
641 Записывает в lp_lat значение auth_lat(par, m_proj_parm, lp_lat, 1)
```

<a id="sym-1655361"></a>

## boost::geometry::projections::detail::healpix::base_rhealpix_ellipsoid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/healpix.hpp, строка 644 · function

```
std::string boost::geometry::projections::detail::healpix::base_rhealpix_ellipsoid::get_name()
```

AST · строки 644–647

```
646 Возвращает "rhealpix_ellipsoid"
```

<a id="sym-1655362"></a>

## boost::geometry::projections::detail::healpix::base_rhealpix_spheroid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/healpix.hpp, строка 658 · function

```
void boost::geometry::projections::detail::healpix::base_rhealpix_spheroid::fwd(Parameters const &,T const & lp_lon,T const & lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 658–662

```
660 Вызывает healpix_sphere(lp_lon, lp_lat, xy_x, xy_y)
661 Вызывает combine_caps(xy_x, xy_y, this->m_proj_parm.north_square, this->m_proj_parm.south_square, 0)
```

<a id="sym-1655363"></a>

## boost::geometry::projections::detail::healpix::base_rhealpix_spheroid::inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/healpix.hpp, строка 666 · function

```
void boost::geometry::projections::detail::healpix::base_rhealpix_spheroid::inv(Parameters const &,T xy_x,T xy_y,T & lp_lon,T & lp_lat) const
```

AST · строки 666–676

```
669 Если (in_image(xy_x, xy_y, 1, this->m_proj_parm.north_square, this->m_proj_parm.south_square) == 0)
670   Записывает в lp_lon значение HUGE_VAL
671   Записывает в lp_lat значение HUGE_VAL
672   Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_invalid_x_or_y) )
674 Вызывает combine_caps(xy_x, xy_y, this->m_proj_parm.north_square, this->m_proj_parm.south_square, 1)
675 Возвращает healpix_sphere_inverse(xy_x, xy_y, lp_lon, lp_lat)
```

<a id="sym-1655364"></a>

## boost::geometry::projections::detail::healpix::base_rhealpix_spheroid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/healpix.hpp, строка 678 · function

```
std::string boost::geometry::projections::detail::healpix::base_rhealpix_spheroid::get_name()
```

AST · строки 678–681

```
680 Возвращает "rhealpix_spheroid"
```

<a id="sym-1655365"></a>

## boost::geometry::projections::detail::healpix::setup_healpix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/healpix.hpp, строка 687 · function

```
void boost::geometry::projections::detail::healpix::setup_healpix(Parameters & par,par_healpix<T> & proj_parm)
```

AST · строки 687–696

```
689 Если (par.es != 0.0)
690   Записывает в proj_parm.apa значение pj_authset<T>(par.es)
691   Записывает в proj_parm.qp значение pj_qsfn(1.0, par.e, par.one_es)
692   Записывает в par.a значение par.a*sqrt(0.5*proj_parm.qp)
693   Вызывает pj_calc_ellipsoid_params(par, par.a, par.es)
694 Иначе
```

<a id="sym-1655366"></a>

## boost::geometry::projections::detail::healpix::setup_rhealpix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/healpix.hpp, строка 700 · function

```
void boost::geometry::projections::detail::healpix::setup_rhealpix(Params const & params,Parameters & par,par_healpix<T> & proj_parm)
```

AST · строки 700–720

```
702 Записывает в proj_parm.north_square значение pj_get_param_i<srs::spar::north_square>(params, "north_square", srs::dpar::north_square)
703 Записывает в proj_parm.south_square значение pj_get_param_i<srs::spar::south_square>(params, "south_square", srs::dpar::south_square)
705 Если ((proj_parm.north_square < 0) || (proj_parm.north_square > 3))
706   Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_axis) )
708 Если ((proj_parm.south_square < 0) || (proj_parm.south_square > 3))
709   Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_axis) )
711 Если (par.es != 0.0)
712   Записывает в proj_parm.apa значение pj_authset<T>(par.es)
713   Записывает в proj_parm.qp значение pj_qsfn(1.0, par.e, par.one_es)
714   Записывает в par.a значение par.a*sqrt(0.5*proj_parm.qp)
717   Записывает в par.ra значение 1.0/par.a
718 Иначе
```

<a id="sym-1655367"></a>

## boost::geometry::projections::healpix_ellipsoid::healpix_ellipsoid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/healpix.hpp, строка 741 · function

```
boost::geometry::projections::healpix_ellipsoid::healpix_ellipsoid(Params const &,Parameters & par)
```

Передаёт управление detail::healpix::setup_healpix с аргументами par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 741–744

```
743 Вызывает detail::healpix::setup_healpix(par, this->m_proj_parm)
```

<a id="sym-1655368"></a>

## boost::geometry::projections::healpix_spheroid::healpix_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/healpix.hpp, строка 763 · function

```
boost::geometry::projections::healpix_spheroid::healpix_spheroid(Params const &,Parameters & par)
```

Передаёт управление detail::healpix::setup_healpix с аргументами par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 763–766

```
765 Вызывает detail::healpix::setup_healpix(par, this->m_proj_parm)
```

<a id="sym-1655369"></a>

## boost::geometry::projections::rhealpix_ellipsoid::rhealpix_ellipsoid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/healpix.hpp, строка 788 · function

```
boost::geometry::projections::rhealpix_ellipsoid::rhealpix_ellipsoid(Params const & params,Parameters & par)
```

Передаёт управление detail::healpix::setup_rhealpix с аргументами params, par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 788–791

```
790 Вызывает detail::healpix::setup_rhealpix(params, par, this->m_proj_parm)
```

<a id="sym-1655370"></a>

## boost::geometry::projections::rhealpix_spheroid::rhealpix_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/healpix.hpp, строка 813 · function

```
boost::geometry::projections::rhealpix_spheroid::rhealpix_spheroid(Params const & params,Parameters & par)
```

Передаёт управление detail::healpix::setup_rhealpix с аргументами params, par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 813–816

```
815 Вызывает detail::healpix::setup_rhealpix(params, par, this->m_proj_parm)
```

<a id="sym-1655371"></a>

## boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/healpix.hpp, строка 824 · function

```
boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI2(srs::spar::proj_healpix,healpix_spheroid,healpix_ellipsoid)
```

Текст тела в диапазоне Ctags · строки 824–835

```
833 Строка реализации — BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(healpix, healpix_entry)
834 Строка реализации — BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(rhealpix, rhealpix_entry)
```

<a id="sym-1655372"></a>

## boost::geometry::projections::detail::igh::par_igh::par_igh

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/igh.hpp, строка 92 · function

```
boost::geometry::projections::detail::igh::par_igh::par_igh(Params const & params,Parameters & par)
```

AST · строки 92–95

```
93 Инициализирует — : moll(params, par) , sinu(params, par)
95 Пустое тело функции.
```

<a id="sym-1655373"></a>

## boost::geometry::projections::detail::igh::par_igh::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/igh.hpp, строка 97 · function

```
void boost::geometry::projections::detail::igh::par_igh::fwd(int zone,Parameters const & par,T const & lp_lon,T const & lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 97–103

```
99 Если (zone <= 2 || zone >= 9)
100   Вызывает moll.fwd(par, lp_lon, lp_lat, xy_x, xy_y)
101 Иначе
102   Вызывает sinu.fwd(par, lp_lon, lp_lat, xy_x, xy_y)
```

<a id="sym-1655374"></a>

## boost::geometry::projections::detail::igh::par_igh::inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/igh.hpp, строка 105 · function

```
void boost::geometry::projections::detail::igh::par_igh::inv(int zone,Parameters const & par,T const & xy_x,T const & xy_y,T & lp_lon,T & lp_lat) const
```

AST · строки 105–111

```
107 Если (zone <= 2 || zone >= 9)
108   Вызывает moll.inv(par, xy_x, xy_y, lp_lon, lp_lat)
109 Иначе
110   Вызывает sinu.inv(par, xy_x, xy_y, lp_lon, lp_lat)
```

<a id="sym-1655375"></a>

## boost::geometry::projections::detail::igh::par_igh::set_zone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/igh.hpp, строка 113 · function

```
void boost::geometry::projections::detail::igh::par_igh::set_zone(int zone,T const & x_0,T const & y_0,T const & lon_0)
```

AST · строки 113–118

```
115 Записывает в zones[zone - 1].x0 значение x_0
116 Записывает в zones[zone - 1].y0 значение y_0
117 Записывает в zones[zone - 1].lam0 значение lon_0
```

<a id="sym-1655376"></a>

## boost::geometry::projections::detail::igh::par_igh::get_zone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/igh.hpp, строка 120 · function

```
par_igh_zone<T> const & boost::geometry::projections::detail::igh::par_igh::get_zone(int zone) const
```

Границы Ctags · строки 120–123

```
122 Возвращает zones[zone - 1]
```

<a id="sym-1655377"></a>

## boost::geometry::projections::detail::igh::d4044118

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/igh.hpp, строка 128 · function

```
T boost::geometry::projections::detail::igh::d4044118()
```

AST · строки 128–128

```
128 Возвращает (T(40) + T(44)/T(60.) + T(11.8)/T(3600.)) * geometry::math::d2r<T>()
```

<a id="sym-1655378"></a>

## boost::geometry::projections::detail::igh::d10

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/igh.hpp, строка 131 · function

```
T boost::geometry::projections::detail::igh::d10()
```

AST · строки 131–131

```
131 Возвращает T(10) * geometry::math::d2r<T>()
```

<a id="sym-1655379"></a>

## boost::geometry::projections::detail::igh::d20

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/igh.hpp, строка 133 · function

```
T boost::geometry::projections::detail::igh::d20()
```

AST · строки 133–133

```
133 Возвращает T(20) * geometry::math::d2r<T>()
```

<a id="sym-1655380"></a>

## boost::geometry::projections::detail::igh::d30

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/igh.hpp, строка 135 · function

```
T boost::geometry::projections::detail::igh::d30()
```

AST · строки 135–135

```
135 Возвращает T(30) * geometry::math::d2r<T>()
```

<a id="sym-1655381"></a>

## boost::geometry::projections::detail::igh::d40

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/igh.hpp, строка 137 · function

```
T boost::geometry::projections::detail::igh::d40()
```

AST · строки 137–137

```
137 Возвращает T(40) * geometry::math::d2r<T>()
```

<a id="sym-1655382"></a>

## boost::geometry::projections::detail::igh::d50

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/igh.hpp, строка 139 · function

```
T boost::geometry::projections::detail::igh::d50()
```

AST · строки 139–139

```
139 Возвращает T(50) * geometry::math::d2r<T>()
```

<a id="sym-1655383"></a>

## boost::geometry::projections::detail::igh::d60

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/igh.hpp, строка 141 · function

```
T boost::geometry::projections::detail::igh::d60()
```

AST · строки 141–141

```
141 Возвращает T(60) * geometry::math::d2r<T>()
```

<a id="sym-1655384"></a>

## boost::geometry::projections::detail::igh::d80

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/igh.hpp, строка 143 · function

```
T boost::geometry::projections::detail::igh::d80()
```

AST · строки 143–143

```
143 Возвращает T(80) * geometry::math::d2r<T>()
```

<a id="sym-1655385"></a>

## boost::geometry::projections::detail::igh::d90

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/igh.hpp, строка 145 · function

```
T boost::geometry::projections::detail::igh::d90()
```

AST · строки 145–145

```
145 Возвращает T(90) * geometry::math::d2r<T>()
```

<a id="sym-1655386"></a>

## boost::geometry::projections::detail::igh::d100

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/igh.hpp, строка 147 · function

```
T boost::geometry::projections::detail::igh::d100()
```

AST · строки 147–147

```
147 Возвращает T(100) * geometry::math::d2r<T>()
```

<a id="sym-1655387"></a>

## boost::geometry::projections::detail::igh::d140

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/igh.hpp, строка 149 · function

```
T boost::geometry::projections::detail::igh::d140()
```

AST · строки 149–149

```
149 Возвращает T(140) * geometry::math::d2r<T>()
```

<a id="sym-1655388"></a>

## boost::geometry::projections::detail::igh::d160

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/igh.hpp, строка 151 · function

```
T boost::geometry::projections::detail::igh::d160()
```

AST · строки 151–151

```
151 Возвращает T(160) * geometry::math::d2r<T>()
```

<a id="sym-1655389"></a>

## boost::geometry::projections::detail::igh::d180

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/igh.hpp, строка 153 · function

```
T boost::geometry::projections::detail::igh::d180()
```

AST · строки 153–153

```
153 Возвращает T(180) * geometry::math::d2r<T>()
```

<a id="sym-1655390"></a>

## boost::geometry::projections::detail::igh::base_igh_spheroid::base_igh_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/igh.hpp, строка 163 · function

```
boost::geometry::projections::detail::igh::base_igh_spheroid::base_igh_spheroid(Params const & params,Parameters & par)
```

AST · строки 163–165

```
164 Инициализирует — : m_proj_parm(params, par)
165 Пустое тело функции.
```

<a id="sym-1655391"></a>

## boost::geometry::projections::detail::igh::base_igh_spheroid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/igh.hpp, строка 169 · function

```
void boost::geometry::projections::detail::igh::base_igh_spheroid::fwd(Parameters const & par,T lp_lon,T const & lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 169–201

```
171 Объявляет — static const T d4044118 = igh::d4044118<T>();
172 Объявляет — static const T d20 = igh::d20<T>();
173 Объявляет — static const T d40 = igh::d40<T>();
174 Объявляет — static const T d80 = igh::d80<T>();
175 Объявляет — static const T d100 = igh::d100<T>();
177 Объявляет — int z;
178 Если (lp_lat >= d4044118)
179   Записывает в z значение (lp_lon <= -d40 ? 1: 2)
181 Иначе
181   Если (lp_lat >= 0)
182     Записывает в z значение (lp_lon <= -d40 ? 3: 4)
184   Иначе
184     Если (lp_lat >= -d4044118)
185       Если (lp_lon <= -d100)
185         Записывает в z значение 5
186       Иначе
186         Если (lp_lon <= -d20)
186           Записывает в z значение 6
187         Иначе
187           Если (lp_lon <= d80)
187             Записывает в z значение 7
188           Иначе
188             Записывает в z значение 8
190     Иначе
191       Если (lp_lon <= -d100)
191         Записывает в z значение 9
192       Иначе
192         Если (lp_lon <= -d20)
192           Записывает в z значение 10
193         Иначе
193           Если (lp_lon <= d80)
193             Записывает в z значение 11
194           Иначе
194             Записывает в z значение 12
197 Обновляет lp_lon операцией -= с this->m_proj_parm.get_zone(z).lam0
198 Вызывает this->m_proj_parm.fwd(z, par, lp_lon, lp_lat, xy_x, xy_y)
199 Обновляет xy_x операцией += с this->m_proj_parm.get_zone(z).x0
200 Обновляет xy_y операцией += с this->m_proj_parm.get_zone(z).y0
```

<a id="sym-1655392"></a>

## boost::geometry::projections::detail::igh::base_igh_spheroid::inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/igh.hpp, строка 205 · function

```
void boost::geometry::projections::detail::igh::base_igh_spheroid::inv(Parameters const & par,T xy_x,T xy_y,T & lp_lon,T & lp_lat) const
```

AST · строки 205–278

```
207 Объявляет — static const T d4044118 = igh::d4044118<T>();
208 Объявляет — static const T d10 = igh::d10<T>();
209 Объявляет — static const T d20 = igh::d20<T>();
210 Объявляет — static const T d40 = igh::d40<T>();
211 Объявляет — static const T d50 = igh::d50<T>();
212 Объявляет — static const T d60 = igh::d60<T>();
213 Объявляет — static const T d80 = igh::d80<T>();
214 Объявляет — static const T d90 = igh::d90<T>();
215 Объявляет — static const T d100 = igh::d100<T>();
216 Объявляет — static const T d160 = igh::d160<T>();
217 Объявляет — static const T d180 = igh::d180<T>();
219 Объявляет — static const T c2 = 2.0;
221 Объявляет — const T y90 = this->m_proj_parm.dy0 + sqrt(c2);
223 Объявляет — int z = 0;
224 Если (xy_y > y90+epsilon || xy_y < -y90+epsilon)
225   Записывает в z значение 0
226 Иначе
226   Если (xy_y >= d4044118)
227     Записывает в z значение (xy_x <= -d40? 1: 2)
228   Иначе
228     Если (xy_y >= 0)
229       Записывает в z значение (xy_x <= -d40? 3: 4)
230     Иначе
230       Если (xy_y >= -d4044118)
231         Если (xy_x <= -d100)
231           Записывает в z значение 5
232         Иначе
232           Если (xy_x <= -d20)
232             Записывает в z значение 6
233           Иначе
233             Если (xy_x <= d80)
233               Записывает в z значение 7
234             Иначе
234               Записывает в z значение 8
236       Иначе
237         Если (xy_x <= -d100)
237           Записывает в z значение 9
238         Иначе
238           Если (xy_x <= -d20)
238             Записывает в z значение 10
239           Иначе
239             Если (xy_x <= d80)
239               Записывает в z значение 11
240             Иначе
240               Записывает в z значение 12
243 Если (z)
245   Объявляет — int ok = 0;
247   Обновляет xy_x операцией -= с this->m_proj_parm.get_zone(z).x0
248   Обновляет xy_y операцией -= с this->m_proj_parm.get_zone(z).y0
249   Вызывает this->m_proj_parm.inv(z, par, xy_x, xy_y, lp_lon, lp_lat)
250   Обновляет lp_lon операцией += с this->m_proj_parm.get_zone(z).lam0
252   Выбор ветви — switch (z)
253     Ветка 1
253       Записывает в ok значение (lp_lon >= -d180-epsilon && lp_lon <= -d40+epsilon) || ((lp_lon >= -d40-epsilon && lp_lon <= -d10+epsilon) && (lp_lat >= d60-epsilon && lp_lat <= d90+epsilon))
255       Выходит из ближайшего цикла или switch — break;
256     Ветка 2
256       Записывает в ok значение (lp_lon >= -d40-epsilon && lp_lon <= d180+epsilon) || ((lp_lon >= -d180-epsilon && lp_lon <= -d160+epsilon) && (lp_lat >= d50-epsilon && lp_lat <= d90+epsilon)) || ((lp_lon >= -d50-epsilon && lp_lon <= -d40+epsilon) && (lp_lat >= d60-epsilon && lp_lat <= d90+epsilon))
260       Выходит из ближайшего цикла или switch — break;
261     Ветка 3
261       Записывает в ok значение (lp_lon >= -d180-epsilon && lp_lon <= -d40+epsilon)
261       Выходит из ближайшего цикла или switch — break;
262     Ветка 4
262       Записывает в ok значение (lp_lon >= -d40-epsilon && lp_lon <= d180+epsilon)
262       Выходит из ближайшего цикла или switch — break;
263     Ветка 5
263       Записывает в ok значение (lp_lon >= -d180-epsilon && lp_lon <= -d100+epsilon)
263       Выходит из ближайшего цикла или switch — break;
264     Ветка 6
264       Записывает в ok значение (lp_lon >= -d100-epsilon && lp_lon <= -d20+epsilon)
264       Выходит из ближайшего цикла или switch — break;
265     Ветка 7
265       Записывает в ok значение (lp_lon >= -d20-epsilon && lp_lon <= d80+epsilon)
265       Выходит из ближайшего цикла или switch — break;
266     Ветка 8
266       Записывает в ok значение (lp_lon >= d80-epsilon && lp_lon <= d180+epsilon)
266       Выходит из ближайшего цикла или switch — break;
267     Ветка 9
267       Записывает в ok значение (lp_lon >= -d180-epsilon && lp_lon <= -d100+epsilon)
267       Выходит из ближайшего цикла или switch — break;
268     Ветка 10
268       Записывает в ok значение (lp_lon >= -d100-epsilon && lp_lon <= -d20+epsilon)
268       Выходит из ближайшего цикла или switch — break;
269     Ветка 11
269       Записывает в ok значение (lp_lon >= -d20-epsilon && lp_lon <= d80+epsilon)
269       Выходит из ближайшего цикла или switch — break;
270     Ветка 12
270       Записывает в ok значение (lp_lon >= d80-epsilon && lp_lon <= d180+epsilon)
270       Выходит из ближайшего цикла или switch — break;
273   Записывает в z значение (!ok? 0: z)
276 Если (!z)
276   Записывает в lp_lon значение HUGE_VAL
277 Если (!z)
277   Записывает в lp_lat значение HUGE_VAL
```

<a id="sym-1655393"></a>

## boost::geometry::projections::detail::igh::base_igh_spheroid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/igh.hpp, строка 280 · function

```
std::string boost::geometry::projections::detail::igh::base_igh_spheroid::get_name()
```

AST · строки 280–283

```
282 Возвращает "igh_spheroid"
```

<a id="sym-1655394"></a>

## boost::geometry::projections::detail::igh::setup_igh

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/igh.hpp, строка 289 · function

```
void boost::geometry::projections::detail::igh::setup_igh(Params const &,Parameters & par,par_igh<T,Parameters> & proj_parm)
```

AST · строки 289–356

```
291 Объявляет — static const T d0 = 0;
292 Объявляет — static const T d4044118 = igh::d4044118<T>();
293 Объявляет — static const T d20 = igh::d20<T>();
294 Объявляет — static const T d30 = igh::d30<T>();
295 Объявляет — static const T d60 = igh::d60<T>();
296 Объявляет — static const T d100 = igh::d100<T>();
297 Объявляет — static const T d140 = igh::d140<T>();
298 Объявляет — static const T d160 = igh::d160<T>();
320 Объявляет — T lp_lam = 0, lp_phi = d4044118;
321 Объявляет — T xy1_x, xy1_y;
322 Объявляет — T xy3_x, xy3_y;
325 Вызывает proj_parm.set_zone(3, -d100, d0, -d100)
326 Вызывает proj_parm.set_zone(4, d30, d0, d30)
327 Вызывает proj_parm.set_zone(5, -d160, d0, -d160)
328 Вызывает proj_parm.set_zone(6, -d60, d0, -d60)
329 Вызывает proj_parm.set_zone(7, d20, d0, d20)
330 Вызывает proj_parm.set_zone(8, d140, d0, d140)
333 Вызывает proj_parm.set_zone(1, -d100, d0, -d100)
340 Вызывает proj_parm.fwd(1, par, lp_lam, lp_phi, xy1_x, xy1_y)
341 Вызывает proj_parm.fwd(3, par, lp_lam, lp_phi, xy3_x, xy3_y)
343 Записывает в proj_parm.dy0 значение xy3_y - xy1_y
345 Записывает в proj_parm.zones[0].y0 значение proj_parm.dy0
348 Вызывает proj_parm.set_zone(2, d30, proj_parm.dy0, d30)
349 Вызывает proj_parm.set_zone(9, -d160, -proj_parm.dy0, -d160)
350 Вызывает proj_parm.set_zone(10, -d60, -proj_parm.dy0, -d60)
351 Вызывает proj_parm.set_zone(11, d20, -proj_parm.dy0, d20)
352 Вызывает proj_parm.set_zone(12, d140, -proj_parm.dy0, d140)
```

<a id="sym-1655395"></a>

## boost::geometry::projections::igh_spheroid::igh_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/igh.hpp, строка 377 · function

```
boost::geometry::projections::igh_spheroid::igh_spheroid(Params const & params,Parameters & par)
```

AST · строки 377–381

```
378 Инициализирует — : detail::igh::base_igh_spheroid<T, Parameters>(params, par)
380 Вызывает detail::igh::setup_igh(params, par, this->m_proj_parm)
```

<a id="sym-1655396"></a>

## boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/igh.hpp, строка 389 · function

```
boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI(srs::spar::proj_igh,igh_spheroid)
```

Текст тела в диапазоне Ctags · строки 389–397

```
396 Строка реализации — BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(igh, igh_entry)
```

<a id="sym-1655397"></a>

## boost::geometry::projections::detail::imw_p::phi12

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/imw_p.hpp, строка 83 · function

```
int boost::geometry::projections::detail::imw_p::phi12(Params const & params,par_imw_p<T> & proj_parm,T * del,T * sig)
```

AST · строки 83–99

```
86 Объявляет — int err = 0;
88 Если (!pj_param_r<srs::spar::lat_1>(params, "lat_1", srs::dpar::lat_1, proj_parm.phi_1) || !pj_param_r<srs::spar::lat_2>(params, "lat_2", srs::dpar::lat_2, proj_parm.phi_2))
90   Записывает в err значение -41
91 Иначе
94   Записывает в *del значение 0.5 * (proj_parm.phi_2 - proj_parm.phi_1)
95   Записывает в *sig значение 0.5 * (proj_parm.phi_2 + proj_parm.phi_1)
96   Записывает в err значение (fabs(*del) < epsilon || fabs(*sig) < epsilon) ? -42 : 0
98 Возвращает err
```

<a id="sym-1655398"></a>

## boost::geometry::projections::detail::imw_p::loc_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/imw_p.hpp, строка 101 · function

```
point_xy<T> boost::geometry::projections::detail::imw_p::loc_for(T const & lp_lam,T const & lp_phi,Parameters const & par,par_imw_p<T> const & proj_parm,T * yc)
```

AST · строки 101–150

```
106 Объявляет — point_xy<T> xy;
108 Если (lp_phi == 0.0)
109   Записывает в xy.x значение lp_lam
110   Записывает в xy.y значение 0.
111 Иначе
112   Объявляет — T xa, ya, xb, yb, xc, D, B, m, sp, t, R, C;
114   Записывает в sp значение sin(lp_phi)
115   Записывает в m значение pj_mlfn(lp_phi, sp, cos(lp_phi), proj_parm.en)
116   Записывает в xa значение proj_parm.Pp + proj_parm.Qp * m
117   Записывает в ya значение proj_parm.P + proj_parm.Q * m
118   Записывает в R значение 1. / (tan(lp_phi) * sqrt(1. - par.es * sp * sp))
119   Записывает в C значение sqrt(R * R - xa * xa)
120   Если (lp_phi < 0.)
120     Записывает в C значение - C
121   Обновляет C операцией += с ya - R
122   Если (proj_parm.mode == phi_2_is_zero)
123     Записывает в xb значение lp_lam
124     Записывает в yb значение proj_parm.C2
125   Иначе
126     Записывает в t значение lp_lam * proj_parm.sphi_2
127     Записывает в xb значение proj_parm.R_2 * sin(t)
128     Записывает в yb значение proj_parm.C2 + proj_parm.R_2 * (1. - cos(t))
130   Если (proj_parm.mode == phi_1_is_zero)
131     Записывает в xc значение lp_lam
132     Записывает в *yc значение 0.
133   Иначе
134     Записывает в t значение lp_lam * proj_parm.sphi_1
135     Записывает в xc значение proj_parm.R_1 * sin(t)
136     Записывает в *yc значение proj_parm.R_1 * (1. - cos(t))
138   Записывает в D значение (xb - xc)/(yb - *yc)
139   Записывает в B значение xc + D * (C + R - *yc)
140   Записывает в xy.x значение D * sqrt(R * R * (1 + D * D) - B * B)
141   Если (lp_phi > 0)
142     Записывает в xy.x значение - xy.x
143   Записывает в xy.x значение (B + xy.x) / (1. + D * D)
144   Записывает в xy.y значение sqrt(R * R - xy.x * xy.x)
145   Если (lp_phi > 0)
146     Записывает в xy.y значение - xy.y
147   Обновляет xy.y операцией += с C + R
149 Возвращает (xy)
```

<a id="sym-1655399"></a>

## boost::geometry::projections::detail::imw_p::xy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/imw_p.hpp, строка 152 · function

```
void boost::geometry::projections::detail::imw_p::xy(Parameters const & par,par_imw_p<T> const & proj_parm,T const & phi,T * x,T * y,T * sp,T * R)
```

AST · строки 152–163

```
156 Объявляет — T F;
158 Записывает в *sp значение sin(phi)
159 Записывает в *R значение 1./(tan(phi) * sqrt(1. - par.es * *sp * *sp ))
160 Записывает в F значение proj_parm.lam_1 * *sp
161 Записывает в *y значение *R * (1 - cos(F))
162 Записывает в *x значение *R * sin(F)
```

<a id="sym-1655400"></a>

## boost::geometry::projections::detail::imw_p::base_imw_p_ellipsoid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/imw_p.hpp, строка 172 · function

```
void boost::geometry::projections::detail::imw_p::base_imw_p_ellipsoid::fwd(Parameters const & par,T const & lp_lon,T const & lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 172–177

```
174 Объявляет — T yc = 0;
175 Объявляет — point_xy<T> xy = loc_for(lp_lon, lp_lat, par, m_proj_parm, &yc);
176 Записывает в xy_x значение xy.x
176 Записывает в xy_y значение xy.y
```

<a id="sym-1655401"></a>

## boost::geometry::projections::detail::imw_p::base_imw_p_ellipsoid::inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/imw_p.hpp, строка 181 · function

```
void boost::geometry::projections::detail::imw_p::base_imw_p_ellipsoid::inv(Parameters const & par,T const & xy_x,T const & xy_y,T & lp_lon,T & lp_lat) const
```

AST · строки 181–202

```
183 Объявляет — point_xy<T> t;
184 Объявляет — T yc = 0.0;
185 Объявляет — int i = 0;
186 Объявляет — const int n_max_iter = 1000;
188 Записывает в lp_lat значение this->m_proj_parm.phi_2
189 Записывает в lp_lon значение xy_x / cos(lp_lat)
190 Тело цикла — do
191   Записывает в t значение loc_for(lp_lon, lp_lat, par, m_proj_parm, &yc)
192   Записывает в lp_lat значение ((lp_lat - this->m_proj_parm.phi_1) * (xy_y - yc) / (t.y - yc)) + this->m_proj_parm.phi_1
193   Записывает в lp_lon значение lp_lon * xy_x / t.x
194   Операция — i++
190 Условие продолжения — (i < n_max_iter && (fabs(t.x - xy_x) > tolerance || fabs(t.y - xy_y) > tolerance))
198 Если ( i == n_max_iter )
200   Записывает в lp_lon значение lp_lat = HUGE_VAL
```

<a id="sym-1655402"></a>

## boost::geometry::projections::detail::imw_p::base_imw_p_ellipsoid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/imw_p.hpp, строка 204 · function

```
std::string boost::geometry::projections::detail::imw_p::base_imw_p_ellipsoid::get_name()
```

AST · строки 204–207

```
206 Возвращает "imw_p_ellipsoid"
```

<a id="sym-1655403"></a>

## boost::geometry::projections::detail::imw_p::setup_imw_p

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/imw_p.hpp, строка 213 · function

```
void boost::geometry::projections::detail::imw_p::setup_imw_p(Params const & params,Parameters const & par,par_imw_p<T> & proj_parm)
```

AST · строки 213–261

```
215 Объявляет — T del, sig, s, t, x1, x2, T2, y1, m1, m2, y2;
216 Объявляет — int err;
218 Записывает в proj_parm.en значение pj_enfn<T>(par.es)
219 Если ( (err = phi12(params, proj_parm, &del, &sig)) != 0)
220   Вызывает BOOST_THROW_EXCEPTION( projection_exception(err) )
221 Если (proj_parm.phi_2 < proj_parm.phi_1)
222   Записывает в del значение proj_parm.phi_1
223   Записывает в proj_parm.phi_1 значение proj_parm.phi_2
224   Записывает в proj_parm.phi_2 значение del
226 Если (pj_param_r<srs::spar::lon_1>(params, "lon_1", srs::dpar::lon_1, proj_parm.lam_1))
228 Иначе
229   Записывает в sig значение fabs(sig * geometry::math::r2d<T>())
230   Если (sig <= 60)
230     Записывает в sig значение 2.
231   Иначе
231     Если (sig <= 76)
231       Записывает в sig значение 4.
232     Иначе
232       Записывает в sig значение 8.
233   Записывает в proj_parm.lam_1 значение sig * geometry::math::d2r<T>()
235 Записывает в proj_parm.mode значение none_is_zero
236 Если (proj_parm.phi_1 != 0.0)
237   Вызывает xy(par, proj_parm, proj_parm.phi_1, &x1, &y1, &proj_parm.sphi_1, &proj_parm.R_1)
238 Иначе
239   Записывает в proj_parm.mode значение phi_1_is_zero
240   Записывает в y1 значение 0.
241   Записывает в x1 значение proj_parm.lam_1
243 Если (proj_parm.phi_2 != 0.0)
244   Вызывает xy(par, proj_parm, proj_parm.phi_2, &x2, &T2, &proj_parm.sphi_2, &proj_parm.R_2)
245 Иначе
246   Записывает в proj_parm.mode значение phi_2_is_zero
247   Записывает в T2 значение 0.
248   Записывает в x2 значение proj_parm.lam_1
250 Записывает в m1 значение pj_mlfn(proj_parm.phi_1, proj_parm.sphi_1, cos(proj_parm.phi_1), proj_parm.en)
251 Записывает в m2 значение pj_mlfn(proj_parm.phi_2, proj_parm.sphi_2, cos(proj_parm.phi_2), proj_parm.en)
252 Записывает в t значение m2 - m1
253 Записывает в s значение x2 - x1
254 Записывает в y2 значение sqrt(t * t - s * s) + y1
255 Записывает в proj_parm.C2 значение y2 - T2
256 Записывает в t значение 1. / t
257 Записывает в proj_parm.P значение (m2 * y1 - m1 * y2) * t
258 Записывает в proj_parm.Q значение (y2 - y1) * t
259 Записывает в proj_parm.Pp значение (m2 * x1 - m1 * x2) * t
260 Записывает в proj_parm.Qp значение (x2 - x1) * t
```

<a id="sym-1655404"></a>

## boost::geometry::projections::imw_p_ellipsoid::imw_p_ellipsoid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/imw_p.hpp, строка 286 · function

```
boost::geometry::projections::imw_p_ellipsoid::imw_p_ellipsoid(Params const & params,Parameters const & par)
```

Передаёт управление detail::imw_p::setup_imw_p с аргументами params, par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 286–289

```
288 Вызывает detail::imw_p::setup_imw_p(params, par, this->m_proj_parm)
```

<a id="sym-1655405"></a>

## boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/imw_p.hpp, строка 297 · function

```
boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI(srs::spar::proj_imw_p,imw_p_ellipsoid)
```

Текст тела в диапазоне Ctags · строки 297–305

```
304 Строка реализации — BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(imw_p, imw_p_entry)
```

<a id="sym-1655406"></a>

## boost::geometry::projections::detail::isea::deg30_rad

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/isea.hpp, строка 87 · function

```
T boost::geometry::projections::detail::isea::deg30_rad()
```

AST · строки 87–87

```
87 Возвращает T(30) * geometry::math::d2r<T>()
```

<a id="sym-1655407"></a>

## boost::geometry::projections::detail::isea::deg120_rad

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/isea.hpp, строка 89 · function

```
T boost::geometry::projections::detail::isea::deg120_rad()
```

AST · строки 89–89

```
89 Возвращает T(120) * geometry::math::d2r<T>()
```

<a id="sym-1655408"></a>

## boost::geometry::projections::detail::isea::deg72_rad

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/isea.hpp, строка 91 · function

```
T boost::geometry::projections::detail::isea::deg72_rad()
```

AST · строки 91–91

```
91 Возвращает T(72) * geometry::math::d2r<T>()
```

<a id="sym-1655409"></a>

## boost::geometry::projections::detail::isea::deg90_rad

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/isea.hpp, строка 93 · function

```
T boost::geometry::projections::detail::isea::deg90_rad()
```

AST · строки 93–93

```
93 Возвращает geometry::math::half_pi<T>()
```

<a id="sym-1655410"></a>

## boost::geometry::projections::detail::isea::deg144_rad

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/isea.hpp, строка 95 · function

```
T boost::geometry::projections::detail::isea::deg144_rad()
```

AST · строки 95–95

```
95 Возвращает T(144) * geometry::math::d2r<T>()
```

<a id="sym-1655411"></a>

## boost::geometry::projections::detail::isea::deg36_rad

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/isea.hpp, строка 97 · function

```
T boost::geometry::projections::detail::isea::deg36_rad()
```

AST · строки 97–97

```
97 Возвращает T(36) * geometry::math::d2r<T>()
```

<a id="sym-1655412"></a>

## boost::geometry::projections::detail::isea::deg108_rad

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/isea.hpp, строка 99 · function

```
T boost::geometry::projections::detail::isea::deg108_rad()
```

AST · строки 99–99

```
99 Возвращает T(108) * geometry::math::d2r<T>()
```

<a id="sym-1655413"></a>

## boost::geometry::projections::detail::isea::deg180_rad

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/isea.hpp, строка 101 · function

```
T boost::geometry::projections::detail::isea::deg180_rad()
```

AST · строки 101–101

```
101 Возвращает geometry::math::pi<T>()
```

<a id="sym-1655414"></a>

## boost::geometry::projections::detail::isea::downtri

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/isea.hpp, строка 103 · function

```
bool boost::geometry::projections::detail::isea::downtri(int tri)
```

AST · строки 103–103

```
103 Возвращает (((tri - 1) / 5) % 2 == 1)
```

<a id="sym-1655415"></a>

## boost::geometry::projections::detail::isea::hex_xy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/isea.hpp, строка 118 · function

```
int boost::geometry::projections::detail::isea::hex_xy(struct hex * h)
```

AST · строки 118–129

```
119 Если (!h->iso)
119   Возвращает 1
120 Если (h->x >= 0)
121   Записывает в h->y значение -h->y - (h->x+1)/2
122 Иначе
124   Записывает в h->y значение -h->y - h->x/2
126 Записывает в h->iso значение 0
128 Возвращает 1
```

<a id="sym-1655416"></a>

## boost::geometry::projections::detail::isea::hex_iso

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/isea.hpp, строка 132 · function

```
int boost::geometry::projections::detail::isea::hex_iso(struct hex * h)
```

AST · строки 132–145

```
133 Если (h->iso)
133   Возвращает 1
135 Если (h->x >= 0)
136   Записывает в h->y значение (-h->y - (h->x+1)/2)
137 Иначе
139   Записывает в h->y значение (-h->y - (h->x)/2)
142 Записывает в h->z значение -h->x - h->y
143 Записывает в h->iso значение 1
144 Возвращает 1
```

<a id="sym-1655417"></a>

## boost::geometry::projections::detail::isea::hexbin2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/isea.hpp, строка 149 · function

```
int boost::geometry::projections::detail::isea::hexbin2(T const & width,T x,T y,int * i,int * j)
```

AST · строки 149–198

```
151 Объявляет — T z, rx, ry, rz;
152 Объявляет — T abs_dx, abs_dy, abs_dz;
153 Объявляет — int ix, iy, iz, s;
154 Объявляет — struct hex h;
156 Объявляет — static const T cos_deg30 = cos(deg30_rad<T>());
158 Записывает в x значение x / cos_deg30
159 Записывает в y значение y - x / 2.0
162 Обновляет x операцией /= с width
163 Обновляет y операцией /= с width
165 Записывает в z значение -x - y
167 Записывает в rx значение floor(x + 0.5)
168 Записывает в ix значение (int)rx
169 Записывает в ry значение floor(y + 0.5)
170 Записывает в iy значение (int)ry
171 Записывает в rz значение floor(z + 0.5)
172 Записывает в iz значение (int)rz
174 Записывает в s значение ix + iy + iz
176 Если (s)
177   Записывает в abs_dx значение fabs(rx - x)
178   Записывает в abs_dy значение fabs(ry - y)
179   Записывает в abs_dz значение fabs(rz - z)
181   Если (abs_dx >= abs_dy && abs_dx >= abs_dz)
182     Обновляет ix операцией -= с s
183   Иначе
183     Если (abs_dy >= abs_dx && abs_dy >= abs_dz)
184       Обновляет iy операцией -= с s
185     Иначе
186       Обновляет iz операцией -= с s
189 Записывает в h.x значение ix
190 Записывает в h.y значение iy
191 Записывает в h.z значение iz
192 Записывает в h.iso значение 1
194 Вызывает hex_xy(&h)
195 Записывает в *i значение h.x
196 Записывает в *j значение h.y
197 Возвращает ix * 100 + iy
```

<a id="sym-1655418"></a>

## boost::geometry::projections::detail::isea::constants

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/isea.hpp, строка 255 · function

```
const snyder_constants<T> * boost::geometry::projections::detail::isea::constants()
```

AST · строки 255–268

```
258 Объявляет — static snyder_constants<T> result[] = { {23.80018260, 62.15458023, 60.0, 3.75, 1.033, 0.968, 5.09, 1.195, 1.0}, {20.07675127, 55.69063953, 54.0, 2.65, 1.030, 0.983, 3.59, 1.141, 1.027}, {0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0}, {0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0}, {0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0}, {0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0}, {37.37736814, 36.0, 30.0, 17.27, 1.163, 0.860, 13.14, 1.584, 1.0} };
267 Возвращает result
```

<a id="sym-1655419"></a>

## boost::geometry::projections::detail::isea::vertex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/isea.hpp, строка 271 · function

```
const isea_geo<T> * boost::geometry::projections::detail::isea::vertex()
```

AST · строки 271–288

```
273 Объявляет — static isea_geo<T> result[] = { { 0.0, deg90_rad<T>()}, { deg180_rad<T>(), v_lat}, {-deg108_rad<T>(), v_lat}, {-deg36_rad<T>(), v_lat}, { deg36_rad<T>(), v_lat}, { deg108_rad<T>(), v_lat}, {-deg144_rad<T>(), -v_lat}, {-deg72_rad<T>(), -v_lat}, { 0.0, -v_lat}, { deg72_rad<T>(), -v_lat}, { deg144_rad<T>(), -v_lat}, { 0.0, -deg90_rad<T>()} };
287 Возвращает result
```

<a id="sym-1655420"></a>

## boost::geometry::projections::detail::isea::icostriangles

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/isea.hpp, строка 296 · function

```
const isea_geo<T> * boost::geometry::projections::detail::isea::icostriangles()
```

AST · строки 296–322

```
298 Объявляет — static isea_geo<T> result[] = { { 0.0, 0.0}, {-deg144_rad<T>(), e_rad}, {-deg72_rad<T>(), e_rad}, { 0.0, e_rad}, { deg72_rad<T>(), e_rad}, { deg144_rad<T>(), e_rad}, {-deg144_rad<T>(), f_rad}, {-deg72_rad<T>(), f_rad}, { 0.0, f_rad}, { deg72_rad<T>(), f_rad}, { deg144_rad<T>(), f_rad}, {-deg108_rad<T>(), -f_rad}, {-deg36_rad<T>(), -f_rad}, { deg36_rad<T>(), -f_rad}, { deg108_rad<T>(), -f_rad}, { deg180_rad<T>(), -f_rad}, {-deg108_rad<T>(), -e_rad}, {-deg36_rad<T>(), -e_rad}, { deg36_rad<T>(), -e_rad}, { deg108_rad<T>(), -e_rad}, { deg180_rad<T>(), -e_rad}, };
321 Возвращает result
```

<a id="sym-1655421"></a>

## boost::geometry::projections::detail::isea::az_adjustment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/isea.hpp, строка 325 · function

```
T boost::geometry::projections::detail::isea::az_adjustment(int triangle)
```

AST · строки 325–341

```
327 Объявляет — T adj;
329 Объявляет — isea_geo<T> v;
330 Объявляет — isea_geo<T> c;
332 Записывает в v значение vertex<T>()[tri_v1[triangle]]
333 Записывает в c значение icostriangles<T>()[triangle]
337 Записывает в adj значение atan2(cos(v.lat) * sin(v.lon - c.lon), cos(c.lat) * sin(v.lat) - sin(c.lat) * cos(v.lat) * cos(v.lon - c.lon))
340 Возвращает adj
```

<a id="sym-1655422"></a>

## boost::geometry::projections::detail::isea::isea_triangle_xy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/isea.hpp, строка 344 · function

```
isea_pt<T> boost::geometry::projections::detail::isea::isea_triangle_xy(int triangle)
```

AST · строки 344–376

```
346 Объявляет — isea_pt<T> c;
347 Объявляет — T Rprime = 0.91038328153090290025;
349 Записывает в triangle значение (triangle - 1) % 20
351 Записывает в c.x значение table_g * ((triangle % 5) - 2) * 2.0
352 Если (triangle > 9)
353   Обновляет c.x операцией += с table_g
355 Выбор ветви — switch (triangle / 5)
356   Ветка 0
357     Записывает в c.y значение 5.0 * table_h
358     Выходит из ближайшего цикла или switch — break;
359   Ветка 1
360     Записывает в c.y значение table_h
361     Выходит из ближайшего цикла или switch — break;
362   Ветка 2
363     Записывает в c.y значение -table_h
364     Выходит из ближайшего цикла или switch — break;
365   Ветка 3
366     Записывает в c.y значение -5.0 * table_h
367     Выходит из ближайшего цикла или switch — break;
368   Ветка default
370     Вызывает BOOST_THROW_EXCEPTION( projection_exception() )
371 Операция — ;
372 Обновляет c.x операцией *= с Rprime
373 Обновляет c.y операцией *= с Rprime
375 Возвращает c
```

<a id="sym-1655423"></a>

## boost::geometry::projections::detail::isea::sph_azimuth

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/isea.hpp, строка 380 · function

```
T boost::geometry::projections::detail::isea::sph_azimuth(T const & f_lon,T const & f_lat,T const & t_lon,T const & t_lat)
```

AST · строки 380–389

```
382 Объявляет — T az;
384 Записывает в az значение atan2(cos(t_lat) * sin(t_lon - f_lon), cos(f_lat) * sin(t_lat) - sin(f_lat) * cos(t_lat) * cos(t_lon - f_lon) )
388 Возвращает az
```

<a id="sym-1655424"></a>

## boost::geometry::projections::detail::isea::isea_snyder_forward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/isea.hpp, строка 393 · function

```
int boost::geometry::projections::detail::isea::isea_snyder_forward(isea_geo<T> * ll,isea_pt<T> * out)
```

AST · строки 393–569

```
395 Объявляет — static T const two_pi = detail::two_pi<T>();
396 Объявляет — static T const d2r = geometry::math::d2r<T>();
398 Объявляет — int i;
404 Объявляет — T g;
410 Объявляет — T G;
416 Объявляет — T theta;
419 Объявляет — T q, Rprime, H, Ag, Azprime, Az, dprime, f, rho, x, y;
423 Объявляет — T cot_theta, tan_g, az_offset;
426 Объявляет — int Az_adjust_multiples;
428 Объявляет — snyder_constants<T> c;
436 Записывает в c значение constants<T>()[snyder_poly_icosahedron]
437 Записывает в theta значение c.theta * d2r
438 Записывает в g значение c.g * d2r
439 Записывает в G значение c.G * d2r
441 Цикл — for (i = 1; i <= 20; i++)
442   Объявляет — T z;
443   Объявляет — isea_geo<T> center;
445   Записывает в center значение icostriangles<T>()[i]
448   Записывает в z значение acos(sin(center.lat) * sin(ll->lat) + cos(center.lat) * cos(ll->lat) * cos(ll->lon - center.lon))
452   Если (z > g + 0.000005)
453     Переходит к следующей итерации — continue;
456   Записывает в Az значение sph_azimuth(center.lon, center.lat, ll->lon, ll->lat)
461   Записывает в az_offset значение az_adjustment<T>(i)
463   Обновляет Az операцией -= с az_offset
467   Если (Az < 0.0)
468     Обновляет Az операцией += с two_pi
479   Записывает в Az_adjust_multiples значение 0
480   Цикл с условием — while (Az < 0.0)
481     Обновляет Az операцией += с deg120_rad<T>()
482     Операция — Az_adjust_multiples--
484   Цикл с условием — while (Az > deg120_rad<T>() + epsilon)
485     Обновляет Az операцией -= с deg120_rad<T>()
486     Операция — Az_adjust_multiples++
490   Записывает в cot_theta значение 1.0 / tan(theta)
491   Записывает в tan_g значение tan(g)
495   Записывает в q значение atan2(tan_g, cos(Az) + sin(Az) * cot_theta)
498   Если (z > q + 0.000005)
499     Переходит к следующей итерации — continue;
508   Записывает в Rprime значение 0.91038328153090290025
511   Записывает в H значение acos(sin(Az) * sin(G) * cos(g) - cos(Az) * cos(G))
515   Записывает в Ag значение Az + G + H - deg180_rad<T>()
518   Записывает в Azprime значение atan2(2.0 * Ag, Rprime * Rprime * tan_g * tan_g - 2.0 * Ag * cot_theta)
522   Записывает в dprime значение Rprime * tan_g / (cos(Azprime) + sin(Azprime) * cot_theta)
525   Записывает в f значение dprime / (2.0 * Rprime * sin(q / 2.0))
528   Записывает в rho значение 2.0 * Rprime * f * sin(z / 2.0)
535   Обновляет Azprime операцией += с deg120_rad<T>() * Az_adjust_multiples
539   Записывает в x значение rho * sin(Azprime)
540   Записывает в y значение rho * cos(Azprime)
548   Записывает в out->x значение x
549   Записывает в out->y значение y
551   Возвращает i
561 Объявляет — std::stringstream ss;
562 Операция — ss << "impossible transform: " << ll->lon * geometry::math::r2d<T>() << " " << ll->lat * geometry::math::r2d<T>() << " is not on any triangle."
565 Вызывает BOOST_THROW_EXCEPTION( projection_exception(ss.str()) )
568 Возвращает 0
```

<a id="sym-1655425"></a>

## boost::geometry::projections::detail::isea::snyder_ctran

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/isea.hpp, строка 588 · function

```
isea_geo<T> boost::geometry::projections::detail::isea::snyder_ctran(isea_geo<T> * np,isea_geo<T> * pt)
```

AST · строки 588–633

```
590 Объявляет — static T const pi = detail::pi<T>();
591 Объявляет — static T const two_pi = detail::two_pi<T>();
593 Объявляет — isea_geo<T> npt;
594 Объявляет — T alpha, phi, lambda, lambda0, beta, lambdap, phip;
595 Объявляет — T sin_phip;
596 Объявляет — T lp_b;
597 Объявляет — T cos_p, sin_a;
599 Записывает в phi значение pt->lat
600 Записывает в lambda значение pt->lon
601 Записывает в alpha значение np->lat
602 Записывает в beta значение np->lon
603 Записывает в lambda0 значение beta
605 Записывает в cos_p значение cos(phi)
606 Записывает в sin_a значение sin(alpha)
609 Записывает в sin_phip значение sin_a * sin(phi) - cos(alpha) * cos_p * cos(lambda - lambda0)
614 Записывает в lp_b значение atan2(cos_p * sin(lambda - lambda0), (sin_a * cos_p * cos(lambda - lambda0) + cos(alpha) * sin(phi)))
617 Записывает в lambdap значение lp_b + beta
621 Записывает в lambdap значение fmod(lambdap, two_pi)
622 Цикл с условием — while (lambdap > pi)
623   Обновляет lambdap операцией -= с two_pi
624 Цикл с условием — while (lambdap < -pi)
625   Обновляет lambdap операцией += с two_pi
627 Записывает в phip значение asin(sin_phip)
629 Записывает в npt.lat значение phip
630 Записывает в npt.lon значение lambdap
632 Возвращает npt
```

<a id="sym-1655426"></a>

## boost::geometry::projections::detail::isea::isea_ctran

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/isea.hpp, строка 636 · function

```
isea_geo<T> boost::geometry::projections::detail::isea::isea_ctran(isea_geo<T> * np,isea_geo<T> * pt,T const & lon0)
```

AST · строки 636–662

```
638 Объявляет — static T const pi = detail::pi<T>();
639 Объявляет — static T const two_pi = detail::two_pi<T>();
641 Объявляет — isea_geo<T> npt;
643 Обновляет np->lon операцией += с pi
644 Записывает в npt значение snyder_ctran(np, pt)
645 Обновляет np->lon операцией -= с pi
647 Обновляет npt.lon операцией -= с (pi - lon0 + np->lon)
653 Обновляет npt.lon операцией += с pi
655 Записывает в npt.lon значение fmod(npt.lon, two_pi)
656 Цикл с условием — while (npt.lon > pi)
657   Обновляет npt.lon операцией -= с two_pi
658 Цикл с условием — while (npt.lon < -pi)
659   Обновляет npt.lon операцией += с two_pi
661 Возвращает npt
```

<a id="sym-1655427"></a>

## boost::geometry::projections::detail::isea::isea_grid_init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/isea.hpp, строка 669 · function

```
int boost::geometry::projections::detail::isea::isea_grid_init(isea_dgg<T> * g)
```

AST · строки 669–684

```
671 Если (!g)
672   Возвращает 0
675 Записывает в g->o_lat значение isea_std_lat
676 Записывает в g->o_lon значение isea_std_lon
677 Записывает в g->o_az значение 0.0
678 Записывает в g->aperture значение 4
679 Записывает в g->resolution значение 6
680 Записывает в g->radius значение 1.0
683 Возвращает 1
```

<a id="sym-1655428"></a>

## boost::geometry::projections::detail::isea::isea_orient_isea

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/isea.hpp, строка 687 · function

```
int boost::geometry::projections::detail::isea::isea_orient_isea(isea_dgg<T> * g)
```

AST · строки 687–695

```
689 Если (!g)
690   Возвращает 0
691 Записывает в g->o_lat значение isea_std_lat
692 Записывает в g->o_lon значение isea_std_lon
693 Записывает в g->o_az значение 0.0
694 Возвращает 1
```

<a id="sym-1655429"></a>

## boost::geometry::projections::detail::isea::isea_orient_pole

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/isea.hpp, строка 698 · function

```
int boost::geometry::projections::detail::isea::isea_orient_pole(isea_dgg<T> * g)
```

AST · строки 698–708

```
700 Объявляет — static T const half_pi = detail::half_pi<T>();
702 Если (!g)
703   Возвращает 0
704 Записывает в g->o_lat значение half_pi
705 Записывает в g->o_lon значение 0.0
706 Записывает в g->o_az значение 0
707 Возвращает 1
```

<a id="sym-1655430"></a>

## boost::geometry::projections::detail::isea::isea_transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/isea.hpp, строка 711 · function

```
int boost::geometry::projections::detail::isea::isea_transform(isea_dgg<T> * g,isea_geo<T> * in,isea_pt<T> * out)
```

AST · строки 711–728

```
714 Объявляет — isea_geo<T> i, pole;
715 Объявляет — int tri;
717 Записывает в pole.lat значение g->o_lat
718 Записывает в pole.lon значение g->o_lon
720 Записывает в i значение isea_ctran(&pole, in, g->o_az)
722 Записывает в tri значение isea_snyder_forward(&i, out)
723 Обновляет out->x операцией *= с g->radius
724 Обновляет out->y операцией *= с g->radius
725 Записывает в g->triangle значение tri
727 Возвращает tri
```

<a id="sym-1655431"></a>

## boost::geometry::projections::detail::isea::isea_rotate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/isea.hpp, строка 732 · function

```
void boost::geometry::projections::detail::isea::isea_rotate(isea_pt<T> * pt,T const & degrees)
```

AST · строки 732–750

```
734 Объявляет — static T const d2r = geometry::math::d2r<T>();
735 Объявляет — static T const two_pi = detail::two_pi<T>();
737 Объявляет — T rad;
739 Объявляет — T x, y;
741 Записывает в rad значение -degrees * d2r
742 Цикл с условием — while (rad >= two_pi)
742   Обновляет rad операцией -= с two_pi
743 Цикл с условием — while (rad <= -two_pi)
743   Обновляет rad операцией += с two_pi
745 Записывает в x значение pt->x * cos(rad) + pt->y * sin(rad)
746 Записывает в y значение -pt->x * sin(rad) + pt->y * cos(rad)
748 Записывает в pt->x значение x
749 Записывает в pt->y значение y
```

<a id="sym-1655432"></a>

## boost::geometry::projections::detail::isea::isea_tri_plane

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/isea.hpp, строка 753 · function

```
int boost::geometry::projections::detail::isea::isea_tri_plane(int tri,isea_pt<T> * pt,T const & radius)
```

AST · строки 753–767

```
755 Объявляет — isea_pt<T> tc;
757 Если (downtri(tri))
758   Вызывает isea_rotate(pt, 180.0)
760 Записывает в tc значение isea_triangle_xy<T>(tri)
761 Обновляет tc.x операцией *= с radius
762 Обновляет tc.y операцией *= с radius
763 Обновляет pt->x операцией += с tc.x
764 Обновляет pt->y операцией += с tc.y
766 Возвращает tri
```

<a id="sym-1655433"></a>

## boost::geometry::projections::detail::isea::isea_ptdd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/isea.hpp, строка 771 · function

```
int boost::geometry::projections::detail::isea::isea_ptdd(int tri,isea_pt<T> * pt)
```

AST · строки 771–785

```
773 Объявляет — int downtri, quad;
775 Записывает в downtri значение (((tri - 1) / 5) % 2 == 1)
776 Записывает в quad значение ((tri - 1) % 5) + ((tri - 1) / 10) * 5 + 1
778 Вызывает isea_rotate(pt, downtri ? 240.0 : 60.0)
779 Если (downtri)
780   Обновляет pt->x операцией += с 0.5
782   Обновляет pt->y операцией += с .86602540378443864672
784 Возвращает quad
```

<a id="sym-1655434"></a>

## boost::geometry::projections::detail::isea::isea_dddi_ap3odd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/isea.hpp, строка 788 · function

```
int boost::geometry::projections::detail::isea::isea_dddi_ap3odd(isea_dgg<T> * g,int quad,isea_pt<T> * pt,isea_pt<T> * di)
```

AST · строки 788–865

```
790 Объявляет — static T const pi = detail::pi<T>();
792 Объявляет — isea_pt<T> v;
793 Объявляет — T hexwidth;
794 Объявляет — T sidelength;
795 Объявляет — int d, i;
796 Объявляет — int maxcoord;
797 Объявляет — hex h;
800 Записывает в sidelength значение (math::pow(T(2), g->resolution) + T(1)) / T(2)
803 Записывает в hexwidth значение cos(pi / 6.0) / sidelength
808 Записывает в maxcoord значение (int) (sidelength * 2.0 + 0.5)
810 Записывает в v значение *pt
811 Вызывает hexbin2(hexwidth, v.x, v.y, &h.x, &h.y)
812 Записывает в h.iso значение 0
813 Вызывает hex_iso(&h)
815 Записывает в d значение h.x - h.z
816 Записывает в i значение h.x + h.y + h.y
822 Если (quad <= 5)
823   Если (d == 0 && i == maxcoord)
825     Записывает в quad значение 0
826     Записывает в d значение 0
827     Записывает в i значение 0
828   Иначе
828     Если (i == maxcoord)
830       Обновляет quad операцией += с 1
831       Если (quad == 6)
832         Записывает в quad значение 1
833       Записывает в i значение maxcoord - d
834       Записывает в d значение 0
835     Иначе
835       Если (d == maxcoord)
837         Обновляет quad операцией += с 5
838         Записывает в d значение 0
840 Иначе
840   Если (quad >= 6)
841     Если (i == 0 && d == maxcoord)
843       Записывает в quad значение 11
844       Записывает в d значение 0
845       Записывает в i значение 0
846     Иначе
846       Если (d == maxcoord)
848         Обновляет quad операцией += с 1
849         Если (quad == 11)
850           Записывает в quad значение 6
851         Записывает в d значение maxcoord - i
852         Записывает в i значение 0
853       Иначе
853         Если (i == maxcoord)
855           Записывает в quad значение (quad - 4) % 5
856           Записывает в i значение 0
860 Записывает в di->x значение d
861 Записывает в di->y значение i
863 Записывает в g->quad значение quad
864 Возвращает quad
```

<a id="sym-1655435"></a>

## boost::geometry::projections::detail::isea::isea_dddi

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/isea.hpp, строка 868 · function

```
int boost::geometry::projections::detail::isea::isea_dddi(isea_dgg<T> * g,int quad,isea_pt<T> * pt,isea_pt<T> * di)
```

AST · строки 868–938

```
870 Объявляет — isea_pt<T> v;
871 Объявляет — T hexwidth;
872 Объявляет — int sidelength;
873 Объявляет — hex h;
875 Если (g->aperture == 3 && g->resolution % 2 != 0)
876   Возвращает isea_dddi_ap3odd(g, quad, pt, di)
879 Если (g->aperture >0)
880   Записывает в sidelength значение (int) (math::pow(T(g->aperture), T(g->resolution / T(2))) + T(0.5))
881 Иначе
882   Записывает в sidelength значение g->resolution
885 Записывает в hexwidth значение 1.0 / sidelength
887 Записывает в v значение *pt
888 Вызывает isea_rotate(&v, -30.0)
889 Вызывает hexbin2(hexwidth, v.x, v.y, &h.x, &h.y)
890 Записывает в h.iso значение 0
891 Вызывает hex_iso(&h)
894 Если (quad <= 5)
895   Если (h.x == 0 && h.z == -sidelength)
897     Записывает в quad значение 0
898     Записывает в h.z значение 0
899     Записывает в h.y значение 0
900     Записывает в h.x значение 0
901   Иначе
901     Если (h.z == -sidelength)
902       Записывает в quad значение quad + 1
903       Если (quad == 6)
904         Записывает в quad значение 1
905       Записывает в h.y значение sidelength - h.x
906       Записывает в h.z значение h.x - sidelength
907       Записывает в h.x значение 0
908     Иначе
908       Если (h.x == sidelength)
909         Обновляет quad операцией += с 5
910         Записывает в h.y значение -h.z
911         Записывает в h.x значение 0
913 Иначе
913   Если (quad >= 6)
914     Если (h.z == 0 && h.x == sidelength)
916       Записывает в quad значение 11
917       Записывает в h.x значение 0
918       Записывает в h.y значение 0
919       Записывает в h.z значение 0
920     Иначе
920       Если (h.x == sidelength)
921         Записывает в quad значение quad + 1
922         Если (quad == 11)
923           Записывает в quad значение 6
924         Записывает в h.x значение h.y + sidelength
925         Записывает в h.y значение 0
926         Записывает в h.z значение -h.x
927       Иначе
927         Если (h.y == -sidelength)
928           Обновляет quad операцией -= с 4
929           Записывает в h.y значение 0
930           Записывает в h.z значение -h.x
933 Записывает в di->x значение h.x
934 Записывает в di->y значение -h.z
936 Записывает в g->quad значение quad
937 Возвращает quad
```

<a id="sym-1655436"></a>

## boost::geometry::projections::detail::isea::isea_ptdi

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/isea.hpp, строка 941 · function

```
int boost::geometry::projections::detail::isea::isea_ptdi(isea_dgg<T> * g,int tri,isea_pt<T> * pt,isea_pt<T> * di)
```

AST · строки 941–951

```
944 Объявляет — isea_pt<T> v;
945 Объявляет — int quad;
947 Записывает в v значение *pt
948 Записывает в quad значение isea_ptdd(tri, &v)
949 Записывает в quad значение isea_dddi(g, quad, &v, di)
950 Возвращает quad
```

<a id="sym-1655437"></a>

## boost::geometry::projections::detail::isea::isea_disn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/isea.hpp, строка 955 · function

```
int boost::geometry::projections::detail::isea::isea_disn(isea_dgg<T> * g,int quad,isea_pt<T> * di)
```

AST · строки 955–984

```
957 Объявляет — int sidelength;
958 Объявляет — int sn, height;
959 Объявляет — int hexes;
961 Если (quad == 0)
962   Записывает в g->serial значение 1
963   Возвращает g->serial
966 Записывает в hexes значение (int) (math::pow(T(g->aperture), T(g->resolution)) + T(0.5))
967 Если (quad == 11)
968   Записывает в g->serial значение 1 + 10 * hexes + 1
969   Возвращает g->serial
971 Если (g->aperture == 3 && g->resolution % 2 == 1)
972   Записывает в height значение (int) (math::pow(T(g->aperture), T((g->resolution - 1) / T(2))))
973   Записывает в sn значение ((int) di->x) * height
974   Обновляет sn операцией += с ((int) di->y) / height
975   Обновляет sn операцией += с (quad - 1) * hexes
976   Обновляет sn операцией += с 2
977 Иначе
978   Записывает в sidelength значение (int) (math::pow(T(g->aperture), T(g->resolution / T(2))) + T(0.5))
979   Записывает в sn значение (int) ((quad - 1) * hexes + sidelength * di->x + di->y + 2)
982 Записывает в g->serial значение sn
983 Возвращает sn
```

<a id="sym-1655438"></a>

## boost::geometry::projections::detail::isea::isea_hex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/isea.hpp, строка 992 · function

```
int boost::geometry::projections::detail::isea::isea_hex(isea_dgg<T> * g,int tri,isea_pt<T> * pt,isea_pt<T> * hex)
```

AST · строки 992–1053

```
995 Объявляет — isea_pt<T> v;
996 Ветка препроцессора — #ifdef BOOST_GEOMETRY_PROJECTIONS_FIXME
997   Объявляет — int sidelength;
998   Объявляет — int d, i, x, y;
1000 Объявляет — int quad;
1002 Записывает в quad значение isea_ptdi(g, tri, pt, &v)
1004 Записывает в hex->x значение ((int)v.x << 4) + quad
1005 Записывает в hex->y значение v.y
1007 Возвращает 1
1008 Ветка препроцессора — #ifdef BOOST_GEOMETRY_PROJECTIONS_FIXME
1009   Записывает в d значение (int)v.x
1010   Записывает в i значение (int)v.y
1013   Если (g->aperture == 3 && g->resolution % 2 != 0)
1014     Объявляет — int offset = (int)(pow(T(3.0), T(g->resolution - 1)) + 0.5);
1016     Обновляет d операцией += с offset * ((g->quad-1) % 5)
1017     Обновляет i операцией += с offset * ((g->quad-1) % 5)
1019     Если (quad == 0)
1020       Записывает в d значение 0
1021       Записывает в i значение offset
1022     Иначе
1022       Если (quad == 11)
1023         Записывает в d значение 2 * offset
1024         Записывает в i значение 0
1025       Иначе
1025         Если (quad > 5)
1026           Обновляет d операцией += с offset
1029     Записывает в x значение (2*d - i) /3
1030     Записывает в y значение (2*i - d) /3
1032     Записывает в hex->x значение x + offset / 3
1033     Записывает в hex->y значение y + 2 * offset / 3
1034     Возвращает 1
1038   Записывает в sidelength значение (int) (pow(T(g->aperture), T(g->resolution / 2.0)) + 0.5)
1039   Если (g->quad == 0)
1040     Записывает в hex->x значение 0
1041     Записывает в hex->y значение sidelength
1042   Иначе
1042     Если (g->quad == 11)
1043       Записывает в hex->x значение sidelength * 2
1044       Записывает в hex->y значение 0
1045     Иначе
1046       Записывает в hex->x значение d + sidelength * ((g->quad-1) % 5)
1047       Если (g->quad > 5)
1047         Обновляет hex->x операцией += с sidelength
1048       Записывает в hex->y значение i + sidelength * ((g->quad-1) % 5)
1051   Возвращает 1
```

<a id="sym-1655439"></a>

## boost::geometry::projections::detail::isea::isea_forward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/isea.hpp, строка 1056 · function

```
isea_pt<T> boost::geometry::projections::detail::isea::isea_forward(isea_dgg<T> * g,isea_geo<T> * in)
```

AST · строки 1056–1106

```
1058 Объявляет — int tri;
1059 Объявляет — isea_pt<T> out, coord;
1061 Записывает в tri значение isea_transform(g, in, &out)
1063 Если (g->output == isea_addr_plane)
1064   Вызывает isea_tri_plane(tri, &out, g->radius)
1065   Возвращает out
1069 Записывает в out.x значение out.x / g->radius * isea_scale
1070 Записывает в out.y значение out.y / g->radius * isea_scale
1071 Обновляет out.x операцией += с 0.5
1072 Обновляет out.y операцией += с 2.0 * .14433756729740644112
1074 Выбор ветви — switch (g->output)
1075   Ветка isea_addr_projtri
1077     Выходит из ближайшего цикла или switch — break;
1078   Ветка isea_addr_vertex2dd
1079     Записывает в g->quad значение isea_ptdd(tri, &out)
1080     Выходит из ближайшего цикла или switch — break;
1081   Ветка isea_addr_q2dd
1083     Записывает в g->quad значение isea_ptdd(tri, &out)
1084     Выходит из ближайшего цикла или switch — break;
1085   Ветка isea_addr_q2di
1086     Записывает в g->quad значение isea_ptdi(g, tri, &out, &coord)
1087     Возвращает coord
1088     Выходит из ближайшего цикла или switch — break;
1089   Ветка isea_addr_seqnum
1090     Вызывает isea_ptdi(g, tri, &out, &coord)
1092     Вызывает isea_disn(g, g->quad, &coord)
1093     Возвращает coord
1094     Выходит из ближайшего цикла или switch — break;
1095   Ветка isea_addr_hex
1096     Вызывает isea_hex(g, tri, &out, &coord)
1097     Возвращает coord
1098     Выходит из ближайшего цикла или switch — break;
1099   Ветка default
1101     Вызывает BOOST_GEOMETRY_ASSERT(false)
1102     Выходит из ближайшего цикла или switch — break;
1105 Возвращает out
```

<a id="sym-1655440"></a>

## boost::geometry::projections::detail::isea::base_isea_spheroid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/isea.hpp, строка 1124 · function

```
void boost::geometry::projections::detail::isea::base_isea_spheroid::fwd(Parameters const &,T const & lp_lon,T const & lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 1124–1137

```
1126 Объявляет — isea_pt<T> out;
1127 Объявляет — isea_geo<T> in;
1129 Записывает в in.lon значение lp_lon
1130 Записывает в in.lat значение lp_lat
1132 Объявляет — isea_dgg<T> copy = this->m_proj_parm.dgg;
1133 Записывает в out значение isea_forward(&copy, &in)
1135 Записывает в xy_x значение out.x
1136 Записывает в xy_y значение out.y
```

<a id="sym-1655441"></a>

## boost::geometry::projections::detail::isea::base_isea_spheroid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/isea.hpp, строка 1139 · function

```
std::string boost::geometry::projections::detail::isea::base_isea_spheroid::get_name()
```

AST · строки 1139–1142

```
1141 Возвращает "isea_spheroid"
```

<a id="sym-1655442"></a>

## boost::geometry::projections::detail::isea::isea_orient_init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/isea.hpp, строка 1147 · function

```
void boost::geometry::projections::detail::isea::isea_orient_init(srs::detail::proj4_parameters const & params,par_isea<T> & proj_parm)
```

AST · строки 1147–1160

```
1150 Объявляет — std::string opt = pj_get_param_s(params, "orient");
1151 Если (! opt.empty())
1152   Если (opt == std::string("isea"))
1153     Вызывает isea_orient_isea(&proj_parm.dgg)
1154   Иначе
1154     Если (opt == std::string("pole"))
1155       Вызывает isea_orient_pole(&proj_parm.dgg)
1156     Иначе
1157       Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_ellipsoid_use_required) )
```

<a id="sym-1655443"></a>

## boost::geometry::projections::detail::isea::isea_orient_init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/isea.hpp, строка 1163 · function

```
void boost::geometry::projections::detail::isea::isea_orient_init(srs::dpar::parameters<T> const & params,par_isea<T> & proj_parm)
```

AST · строки 1163–1178

```
1166 Объявляет — typename srs::dpar::parameters<T>::const_iterator it = pj_param_find(params, srs::dpar::orient);
1168 Если (it != params.end())
1169   Объявляет — srs::dpar::value_orient o = static_cast<srs::dpar::value_orient>(it->template get_value<int>());
1170   Если (o == srs::dpar::orient_isea)
1171     Вызывает isea_orient_isea(&proj_parm.dgg)
1172   Иначе
1172     Если (o == srs::dpar::orient_pole)
1173       Вызывает isea_orient_pole(&proj_parm.dgg)
1174     Иначе
1175       Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_ellipsoid_use_required) )
```

<a id="sym-1655444"></a>

## boost::geometry::projections::detail::isea::isea_mode_init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/isea.hpp, строка 1181 · function

```
void boost::geometry::projections::detail::isea::isea_mode_init(srs::detail::proj4_parameters const & params,par_isea<T> & proj_parm)
```

AST · строки 1181–1198

```
1184 Объявляет — std::string opt = pj_get_param_s(params, "mode");
1185 Если (! opt.empty())
1186   Если (opt == std::string("plane"))
1187     Записывает в proj_parm.dgg.output значение isea_addr_plane
1188   Иначе
1188     Если (opt == std::string("di"))
1189       Записывает в proj_parm.dgg.output значение isea_addr_q2di
1190     Иначе
1190       Если (opt == std::string("dd"))
1191         Записывает в proj_parm.dgg.output значение isea_addr_q2dd
1192       Иначе
1192         Если (opt == std::string("hex"))
1193           Записывает в proj_parm.dgg.output значение isea_addr_hex
1194         Иначе
1195           Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_ellipsoid_use_required) )
```

<a id="sym-1655445"></a>

## boost::geometry::projections::detail::isea::isea_mode_init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/isea.hpp, строка 1201 · function

```
void boost::geometry::projections::detail::isea::isea_mode_init(srs::dpar::parameters<T> const & params,par_isea<T> & proj_parm)
```

AST · строки 1201–1220

```
1204 Объявляет — typename srs::dpar::parameters<T>::const_iterator it = pj_param_find(params, srs::dpar::mode);
1206 Если (it != params.end())
1207   Объявляет — srs::dpar::value_mode m = static_cast<srs::dpar::value_mode>(it->template get_value<int>());
1208   Если (m == srs::dpar::mode_plane)
1209     Записывает в proj_parm.dgg.output значение isea_addr_plane
1210   Иначе
1210     Если (m == srs::dpar::mode_di)
1211       Записывает в proj_parm.dgg.output значение isea_addr_q2di
1212     Иначе
1212       Если (m == srs::dpar::mode_dd)
1213         Записывает в proj_parm.dgg.output значение isea_addr_q2dd
1214       Иначе
1214         Если (m == srs::dpar::mode_hex)
1215           Записывает в proj_parm.dgg.output значение isea_addr_hex
1216         Иначе
1217           Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_ellipsoid_use_required) )
```

<a id="sym-1655446"></a>

## boost::geometry::projections::detail::isea::setup_isea

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/isea.hpp, строка 1224 · function

```
void boost::geometry::projections::detail::isea::setup_isea(Params const & params,par_isea<T> & proj_parm)
```

AST · строки 1224–1262

```
1226 Объявляет — std::string opt;
1228 Вызывает isea_grid_init(&proj_parm.dgg)
1230 Записывает в proj_parm.dgg.output значение isea_addr_plane
1234 Вызывает isea_orient_init(params, proj_parm)
1236 Вызывает pj_param_r<srs::spar::azi>(params, "azi", srs::dpar::azi, proj_parm.dgg.o_az)
1237 Вызывает pj_param_r<srs::spar::lon_0>(params, "lon_0", srs::dpar::lon_0, proj_parm.dgg.o_lon)
1238 Вызывает pj_param_r<srs::spar::lat_0>(params, "lat_0", srs::dpar::lat_0, proj_parm.dgg.o_lat)
1240 Вызывает pj_param_i<srs::spar::aperture>(params, "aperture", srs::dpar::aperture, proj_parm.dgg.aperture)
1242 Вызывает pj_param_i<srs::spar::resolution>(params, "resolution", srs::dpar::resolution, proj_parm.dgg.resolution)
1244 Вызывает isea_mode_init(params, proj_parm)
1247 Если (pj_param_exists<srs::spar::rescale>(params, "rescale", srs::dpar::rescale))
1248   Записывает в proj_parm.dgg.radius значение isea_scale
1251 Если (pj_param_i<srs::spar::resolution>(params, "resolution", srs::dpar::resolution, proj_parm.dgg.resolution))
1253 Иначе
1254   Записывает в proj_parm.dgg.resolution значение 4
1257 Если (pj_param_i<srs::spar::aperture>(params, "aperture", srs::dpar::aperture, proj_parm.dgg.aperture))
1259 Иначе
1260   Записывает в proj_parm.dgg.aperture значение 3
```

<a id="sym-1655447"></a>

## boost::geometry::projections::isea_spheroid::isea_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/isea.hpp, строка 1291 · function

```
boost::geometry::projections::isea_spheroid::isea_spheroid(Params const & params,Parameters const &)
```

Передаёт управление detail::isea::setup_isea с аргументами params, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 1291–1294

```
1293 Вызывает detail::isea::setup_isea(params, this->m_proj_parm)
```

<a id="sym-1655448"></a>

## boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_F

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/isea.hpp, строка 1302 · function

```
boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_F(srs::spar::proj_isea,isea_spheroid)
```

Текст тела в диапазоне Ctags · строки 1302–1310

```
1309 Строка реализации — BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(isea, isea_entry)
```

<a id="sym-1655449"></a>

## boost::geometry::projections::detail::krovak::base_krovak_ellipsoid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/krovak.hpp, строка 112 · function

```
void boost::geometry::projections::detail::krovak::base_krovak_ellipsoid::fwd(Parameters const & par,T const & lp_lon,T const & lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 112–133

```
114 Объявляет — T gfi, u, deltav, s, d, eps, rho;
116 Записывает в gfi значение math::pow( (T(1) + par.e * sin(lp_lat)) / (T(1) - par.e * sin(lp_lat)), this->m_proj_parm.alpha * par.e / T(2))
118 Записывает в u значение 2. * (atan(this->m_proj_parm.k * math::pow( tan(lp_lat / T(2) + S45), this->m_proj_parm.alpha) / gfi)-S45)
119 Записывает в deltav значение -lp_lon * this->m_proj_parm.alpha
121 Записывает в s значение asin(cos(this->m_proj_parm.ad) * sin(u) + sin(this->m_proj_parm.ad) * cos(u) * cos(deltav))
122 Записывает в d значение asin(cos(u) * sin(deltav) / cos(s))
124 Записывает в eps значение this->m_proj_parm.n * d
125 Записывает в rho значение this->m_proj_parm.rho0 * math::pow(tan(S0 / T(2) + S45) , this->m_proj_parm.n) / math::pow(tan(s / T(2) + S45) , this->m_proj_parm.n)
127 Записывает в xy_y значение rho * cos(eps)
128 Записывает в xy_x значение rho * sin(eps)
130 Обновляет xy_y операцией *= с this->m_proj_parm.czech
131 Обновляет xy_x операцией *= с this->m_proj_parm.czech
132 Если (this->m_proj_parm.czech == 1)
132   Вызывает std::swap(xy_x, xy_y)
```

<a id="sym-1655450"></a>

## boost::geometry::projections::detail::krovak::base_krovak_ellipsoid::inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/krovak.hpp, строка 137 · function

```
void boost::geometry::projections::detail::krovak::base_krovak_ellipsoid::inv(Parameters const & par,T xy_x,T xy_y,T & lp_lon,T & lp_lat) const
```

AST · строки 137–175

```
139 Объявляет — T u, deltav, s, d, eps, rho, fi1;
140 Объявляет — int i;
142 Если (this->m_proj_parm.czech == -1)
142   Вызывает std::swap(xy_x, xy_y)
144 Обновляет xy_x операцией *= с this->m_proj_parm.czech
145 Обновляет xy_y операцией *= с this->m_proj_parm.czech
147 Записывает в rho значение sqrt(xy_x * xy_x + xy_y * xy_y)
148 Записывает в eps значение atan2(xy_y, xy_x)
150 Записывает в d значение eps / sin(S0)
151 Записывает в s значение T(2) * (atan(math::pow(this->m_proj_parm.rho0 / rho, T(1) / this->m_proj_parm.n) * tan(S0 / T(2) + S45)) - S45)
153 Записывает в u значение asin(cos(this->m_proj_parm.ad) * sin(s) - sin(this->m_proj_parm.ad) * cos(s) * cos(d))
154 Записывает в deltav значение asin(cos(s) * sin(d) / cos(u))
156 Записывает в lp_lon значение par.lam0 - deltav / this->m_proj_parm.alpha
159 Записывает в fi1 значение u
161 Цикл — for (i = max_iter; i ; --i)
162   Записывает в lp_lat значение T(2) * ( atan( math::pow( this->m_proj_parm.k, T(-1) / this->m_proj_parm.alpha) * math::pow( tan(u / T(2) + S45) , T(1) / this->m_proj_parm.alpha) * math::pow( (T(1) + par.e * sin(fi1)) / (T(1) - par.e * sin(fi1)) , par.e / T(2)) ) - S45)
167   Если (fabs(fi1 - lp_lat) < epsilon)
168     Выходит из ближайшего цикла или switch — break;
169   Записывает в fi1 значение lp_lat
171 Если ( i == 0 )
172   Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_non_convergent) )
174 Обновляет lp_lon операцией -= с par.lam0
```

<a id="sym-1655451"></a>

## boost::geometry::projections::detail::krovak::base_krovak_ellipsoid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/krovak.hpp, строка 177 · function

```
std::string boost::geometry::projections::detail::krovak::base_krovak_ellipsoid::get_name()
```

AST · строки 177–180

```
179 Возвращает "krovak_ellipsoid"
```

<a id="sym-1655452"></a>

## boost::geometry::projections::detail::krovak::setup_krovak

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/krovak.hpp, строка 186 · function

```
void boost::geometry::projections::detail::krovak::setup_krovak(Params const & params,Parameters & par,par_krovak<T> & proj_parm)
```

AST · строки 186–222

```
188 Объявляет — T u0, n0, g;
191 Записывает в par.a значение 6377397.155
192 Записывает в par.es значение 0.006674372230614
193 Записывает в par.e значение sqrt(par.es)
196 Если (!pj_param_exists<srs::spar::lat_0>(params, "lat_0", srs::dpar::lat_0))
197   Записывает в par.phi0 значение 0.863937979737193
202 Если (!pj_param_exists<srs::spar::lon_0>(params, "lon_0", srs::dpar::lon_0))
203   Записывает в par.lam0 значение 0.7417649320975901 - 0.308341501185665
206 Если (!pj_param_exists<srs::spar::k>(params, "k", srs::dpar::k))
207   Записывает в par.k0 значение 0.9999
209 Записывает в proj_parm.czech значение 1
210 Если ( !pj_param_exists<srs::spar::czech>(params, "czech", srs::dpar::czech) )
211   Записывает в proj_parm.czech значение -1
214 Записывает в proj_parm.alpha значение sqrt(T(1) + (par.es * math::pow(cos(par.phi0), 4)) / (T(1) - par.es))
215 Записывает в u0 значение asin(sin(par.phi0) / proj_parm.alpha)
216 Записывает в g значение math::pow( (T(1) + par.e * sin(par.phi0)) / (T(1) - par.e * sin(par.phi0)) , proj_parm.alpha * par.e / T(2) )
217 Записывает в proj_parm.k значение tan( u0 / 2. + S45) / math::pow(tan(par.phi0 / T(2) + S45) , proj_parm.alpha) * g
218 Записывает в n0 значение sqrt(T(1) - par.es) / (T(1) - par.es * math::pow(sin(par.phi0), 2))
219 Записывает в proj_parm.n значение sin(S0)
220 Записывает в proj_parm.rho0 значение par.k0 * n0 / tan(S0)
221 Записывает в proj_parm.ad значение S90 - UQ
```

<a id="sym-1655453"></a>

## boost::geometry::projections::krovak_ellipsoid::krovak_ellipsoid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/krovak.hpp, строка 248 · function

```
boost::geometry::projections::krovak_ellipsoid::krovak_ellipsoid(Params const & params,Parameters & par)
```

Передаёт управление detail::krovak::setup_krovak с аргументами params, par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 248–251

```
250 Вызывает detail::krovak::setup_krovak(params, par, this->m_proj_parm)
```

<a id="sym-1655454"></a>

## boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/krovak.hpp, строка 259 · function

```
boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI(srs::spar::proj_krovak,krovak_ellipsoid)
```

Текст тела в диапазоне Ctags · строки 259–267

```
266 Строка реализации — BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(krovak, krovak_entry)
```

<a id="sym-1655455"></a>

## boost::geometry::projections::detail::labrd::base_labrd_ellipsoid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/labrd.hpp, строка 72 · function

```
void boost::geometry::projections::detail::labrd::base_labrd_ellipsoid::fwd(Parameters const & par,T const & lp_lon,T const & lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 72–102

```
74 Объявляет — static const T fourth_pi = detail::fourth_pi<T>();
76 Объявляет — T V1, V2, ps, sinps, cosps, sinps2, cosps2;
77 Объявляет — T I1, I2, I3, I4, I5, I6, x2, y2, t;
79 Записывает в V1 значение this->m_proj_parm.A * log( tan(fourth_pi + .5 * lp_lat) )
80 Записывает в t значение par.e * sin(lp_lat)
81 Записывает в V2 значение .5 * par.e * this->m_proj_parm.A * log ((1. + t)/(1. - t))
82 Записывает в ps значение 2. * (atan(exp(V1 - V2 + this->m_proj_parm.C)) - fourth_pi)
83 Записывает в I1 значение ps - this->m_proj_parm.p0s
84 Записывает в cosps значение cos(ps)
84 Записывает в cosps2 значение cosps * cosps
85 Записывает в sinps значение sin(ps)
85 Записывает в sinps2 значение sinps * sinps
86 Записывает в I4 значение this->m_proj_parm.A * cosps
87 Записывает в I2 значение .5 * this->m_proj_parm.A * I4 * sinps
88 Записывает в I3 значение I2 * this->m_proj_parm.A * this->m_proj_parm.A * (5. * cosps2 - sinps2) / 12.
89 Записывает в I6 значение I4 * this->m_proj_parm.A * this->m_proj_parm.A
90 Записывает в I5 значение I6 * (cosps2 - sinps2) / 6.
91 Обновляет I6 операцией *= с this->m_proj_parm.A * this->m_proj_parm.A * (5. * cosps2 * cosps2 + sinps2 * (sinps2 - 18. * cosps2)) / 120.
93 Записывает в t значение lp_lon * lp_lon
94 Записывает в xy_x значение this->m_proj_parm.kRg * lp_lon * (I4 + t * (I5 + t * I6))
95 Записывает в xy_y значение this->m_proj_parm.kRg * (I1 + t * (I2 + t * I3))
96 Записывает в x2 значение xy_x * xy_x
97 Записывает в y2 значение xy_y * xy_y
98 Записывает в V1 значение 3. * xy_x * y2 - xy_x * x2
99 Записывает в V2 значение xy_y * y2 - 3. * x2 * xy_y
100 Обновляет xy_x операцией += с this->m_proj_parm.Ca * V1 + this->m_proj_parm.Cb * V2
101 Обновляет xy_y операцией += с this->m_proj_parm.Ca * V2 - this->m_proj_parm.Cb * V1
```

<a id="sym-1655456"></a>

## boost::geometry::projections::detail::labrd::base_labrd_ellipsoid::inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/labrd.hpp, строка 106 · function

```
void boost::geometry::projections::detail::labrd::base_labrd_ellipsoid::inv(Parameters const & par,T xy_x,T xy_y,T & lp_lon,T & lp_lat) const
```

AST · строки 106–155

```
108 Объявляет — static const T fourth_pi = detail::fourth_pi<T>();
113 Объявляет — T x2, y2, V1, V2, V3, V4, t = 0.0, t2, ps, pe, tpe, s;
114 Объявляет — T I7, I8, I9, I10, I11, d, Re;
115 Объявляет — int i;
117 Записывает в x2 значение xy_x * xy_x
118 Записывает в y2 значение xy_y * xy_y
119 Записывает в V1 значение 3. * xy_x * y2 - xy_x * x2
120 Записывает в V2 значение xy_y * y2 - 3. * x2 * xy_y
121 Записывает в V3 значение xy_x * (5. * y2 * y2 + x2 * (-10. * y2 + x2 ))
122 Записывает в V4 значение xy_y * (5. * x2 * x2 + y2 * (-10. * x2 + y2 ))
123 Обновляет xy_x операцией += с - this->m_proj_parm.Ca * V1 - this->m_proj_parm.Cb * V2 + this->m_proj_parm.Cc * V3 + this->m_proj_parm.Cd * V4
124 Обновляет xy_y операцией += с this->m_proj_parm.Cb * V1 - this->m_proj_parm.Ca * V2 - this->m_proj_parm.Cd * V3 + this->m_proj_parm.Cc * V4
125 Записывает в ps значение this->m_proj_parm.p0s + xy_y / this->m_proj_parm.kRg
126 Записывает в pe значение ps + par.phi0 - this->m_proj_parm.p0s
128 Цикл — for ( i = 20; i; --i)
129   Записывает в V1 значение this->m_proj_parm.A * log(tan(fourth_pi + .5 * pe))
130   Записывает в tpe значение par.e * sin(pe)
131   Записывает в V2 значение .5 * par.e * this->m_proj_parm.A * log((1. + tpe)/(1. - tpe))
132   Записывает в t значение ps - 2. * (atan(exp(V1 - V2 + this->m_proj_parm.C)) - fourth_pi)
133   Обновляет pe операцией += с t
134   Если (fabs(t) < epsilon)
135     Выходит из ближайшего цикла или switch — break;
138 Записывает в t значение par.e * sin(pe)
139 Записывает в t значение 1. - t * t
140 Записывает в Re значение par.one_es / ( t * sqrt(t) )
141 Записывает в t значение tan(ps)
142 Записывает в t2 значение t * t
143 Записывает в s значение this->m_proj_parm.kRg * this->m_proj_parm.kRg
144 Записывает в d значение Re * par.k0 * this->m_proj_parm.kRg
145 Записывает в I7 значение t / (2. * d)
146 Записывает в I8 значение t * (5. + 3. * t2) / (24. * d * s)
147 Записывает в d значение cos(ps) * this->m_proj_parm.kRg * this->m_proj_parm.A
148 Записывает в I9 значение 1. / d
149 Обновляет d операцией *= с s
150 Записывает в I10 значение (1. + 2. * t2) / (6. * d)
151 Записывает в I11 значение (5. + t2 * (28. + 24. * t2)) / (120. * d * s)
152 Записывает в x2 значение xy_x * xy_x
153 Записывает в lp_lat значение pe + x2 * (-I7 + I8 * x2)
154 Записывает в lp_lon значение xy_x * (I9 + x2 * (-I10 + x2 * I11))
```

<a id="sym-1655457"></a>

## boost::geometry::projections::detail::labrd::base_labrd_ellipsoid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/labrd.hpp, строка 157 · function

```
std::string boost::geometry::projections::detail::labrd::base_labrd_ellipsoid::get_name()
```

AST · строки 157–160

```
159 Возвращает "labrd_ellipsoid"
```

<a id="sym-1655458"></a>

## boost::geometry::projections::detail::labrd::setup_labrd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/labrd.hpp, строка 166 · function

```
void boost::geometry::projections::detail::labrd::setup_labrd(Params const & params,Parameters const & par,par_labrd<T> & proj_parm)
```

AST · строки 166–189

```
168 Объявляет — static const T fourth_pi = detail::fourth_pi<T>();
170 Объявляет — T Az, sinp, R, N, t;
172 Записывает в Az значение pj_get_param_r<T, srs::spar::azi>(params, "azi", srs::dpar::azi)
173 Записывает в sinp значение sin(par.phi0)
174 Записывает в t значение 1. - par.es * sinp * sinp
175 Записывает в N значение 1. / sqrt(t)
176 Записывает в R значение par.one_es * N / t
177 Записывает в proj_parm.kRg значение par.k0 * sqrt( N * R )
178 Записывает в proj_parm.p0s значение atan( sqrt(R / N) * tan(par.phi0) )
179 Записывает в proj_parm.A значение sinp / sin(proj_parm.p0s)
180 Записывает в t значение par.e * sinp
181 Записывает в proj_parm.C значение .5 * par.e * proj_parm.A * log((1. + t)/(1. - t)) + - proj_parm.A * log( tan(fourth_pi + .5 * par.phi0)) + log( tan(fourth_pi + .5 * proj_parm.p0s))
184 Записывает в t значение Az + Az
185 Записывает в proj_parm.Ca значение (1. - cos(t)) * ( proj_parm.Cb = 1. / (12. * proj_parm.kRg * proj_parm.kRg) )
186 Обновляет proj_parm.Cb операцией *= с sin(t)
187 Записывает в proj_parm.Cc значение 3. * (proj_parm.Ca * proj_parm.Ca - proj_parm.Cb * proj_parm.Cb)
188 Записывает в proj_parm.Cd значение 6. * proj_parm.Ca * proj_parm.Cb
```

<a id="sym-1655459"></a>

## boost::geometry::projections::labrd_ellipsoid::labrd_ellipsoid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/labrd.hpp, строка 214 · function

```
boost::geometry::projections::labrd_ellipsoid::labrd_ellipsoid(Params const & params,Parameters const & par)
```

Передаёт управление detail::labrd::setup_labrd с аргументами params, par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 214–217

```
216 Вызывает detail::labrd::setup_labrd(params, par, this->m_proj_parm)
```

<a id="sym-1655460"></a>

## boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/labrd.hpp, строка 225 · function

```
boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI(srs::spar::proj_labrd,labrd_ellipsoid)
```

Текст тела в диапазоне Ctags · строки 225–233

```
232 Строка реализации — BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(labrd, labrd_entry)
```

<a id="sym-1655461"></a>

## boost::geometry::projections::detail::laea::base_laea_ellipsoid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/laea.hpp, строка 93 · function

```
void boost::geometry::projections::detail::laea::base_laea_ellipsoid::fwd(Parameters const & par,T const & lp_lon,T const & lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 93–151

```
95 Объявляет — static const T half_pi = detail::half_pi<T>();
97 Объявляет — T coslam, sinlam, sinphi, q, sinb=0.0, cosb=0.0, b=0.0;
99 Записывает в coslam значение cos(lp_lon)
100 Записывает в sinlam значение sin(lp_lon)
101 Записывает в sinphi значение sin(lp_lat)
102 Записывает в q значение pj_qsfn(sinphi, par.e, par.one_es)
104 Если (this->m_proj_parm.mode == obliq || this->m_proj_parm.mode == equit)
105   Записывает в sinb значение q / this->m_proj_parm.qp
106   Записывает в cosb значение sqrt(1. - sinb * sinb)
109 Выбор ветви — switch (this->m_proj_parm.mode)
110   Ветка obliq
111     Записывает в b значение 1. + this->m_proj_parm.sinb1 * sinb + this->m_proj_parm.cosb1 * cosb * coslam
112     Выходит из ближайшего цикла или switch — break;
113   Ветка equit
114     Записывает в b значение 1. + cosb * coslam
115     Выходит из ближайшего цикла или switch — break;
116   Ветка n_pole
117     Записывает в b значение half_pi + lp_lat
118     Записывает в q значение this->m_proj_parm.qp - q
119     Выходит из ближайшего цикла или switch — break;
120   Ветка s_pole
121     Записывает в b значение lp_lat - half_pi
122     Записывает в q значение this->m_proj_parm.qp + q
123     Выходит из ближайшего цикла или switch — break;
125 Если (fabs(b) < epsilon10)
126   Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_tolerance_condition) )
129 Выбор ветви — switch (this->m_proj_parm.mode)
130   Ветка obliq
131     Записывает в b значение sqrt(2. / b)
132     Записывает в xy_y значение this->m_proj_parm.ymf * b * (this->m_proj_parm.cosb1 * sinb - this->m_proj_parm.sinb1 * cosb * coslam)
133     Переходит к метке — goto eqcon;
134     Выходит из ближайшего цикла или switch — break;
135   Ветка equit
136     Записывает в b значение sqrt(2. / (1. + cosb * coslam))
137     Записывает в xy_y значение b * sinb * this->m_proj_parm.ymf
138     Операция — eqcon: xy_x = this->m_proj_parm.xmf * b * cosb * sinlam;
140     Выходит из ближайшего цикла или switch — break;
141   Ветка n_pole
142   Ветка s_pole
143     Если (q >= 0.)
144       Записывает в b значение sqrt(q)
145       Записывает в xy_x значение b * sinlam
146       Записывает в xy_y значение coslam * (this->m_proj_parm.mode == s_pole ? b : -b)
147     Иначе
148       Записывает в xy_x значение xy_y = 0.
149     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1655462"></a>

## boost::geometry::projections::detail::laea::base_laea_ellipsoid::inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/laea.hpp, строка 155 · function

```
void boost::geometry::projections::detail::laea::base_laea_ellipsoid::inv(Parameters const & par,T xy_x,T xy_y,T & lp_lon,T & lp_lat) const
```

AST · строки 155–199

```
157 Объявляет — T cCe, sCe, q, rho, ab=0.0;
159 Выбор ветви — switch (this->m_proj_parm.mode)
160   Ветка equit
161   Ветка obliq
162     Обновляет xy_x операцией /= с this->m_proj_parm.dd
163     Обновляет xy_y операцией *= с this->m_proj_parm.dd
164     Записывает в rho значение boost::math::hypot(xy_x, xy_y)
165     Если (rho < epsilon10)
166       Записывает в lp_lon значение 0.
167       Записывает в lp_lat значение par.phi0
168       Завершает вызов без значения
170     Записывает в sCe значение 2. * asin(.5 * rho / this->m_proj_parm.rq)
171     Записывает в cCe значение cos(sCe)
172     Записывает в sCe значение sin(sCe)
173     Обновляет xy_x операцией *= с sCe
174     Если (this->m_proj_parm.mode == obliq)
175       Записывает в ab значение cCe * this->m_proj_parm.sinb1 + xy_y * sCe * this->m_proj_parm.cosb1 / rho
176       Записывает в xy_y значение rho * this->m_proj_parm.cosb1 * cCe - xy_y * this->m_proj_parm.sinb1 * sCe
177     Иначе
178       Записывает в ab значение xy_y * sCe / rho
179       Записывает в xy_y значение rho * cCe
181     Выходит из ближайшего цикла или switch — break;
182   Ветка n_pole
183     Записывает в xy_y значение -xy_y
184     Операция — BOOST_FALLTHROUGH
185   Ветка s_pole
186     Записывает в q значение (xy_x * xy_x + xy_y * xy_y)
187     Если (q == 0.0)
188       Записывает в lp_lon значение 0.
189       Записывает в lp_lat значение par.phi0
190       Завершает вызов без значения
192     Записывает в ab значение 1. - q / this->m_proj_parm.qp
193     Если (this->m_proj_parm.mode == s_pole)
194       Записывает в ab значение - ab
195     Выходит из ближайшего цикла или switch — break;
197 Записывает в lp_lon значение atan2(xy_x, xy_y)
198 Записывает в lp_lat значение pj_authlat(asin(ab), this->m_proj_parm.apa)
```

<a id="sym-1655463"></a>

## boost::geometry::projections::detail::laea::base_laea_ellipsoid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/laea.hpp, строка 201 · function

```
std::string boost::geometry::projections::detail::laea::base_laea_ellipsoid::get_name()
```

AST · строки 201–204

```
203 Возвращает "laea_ellipsoid"
```

<a id="sym-1655464"></a>

## boost::geometry::projections::detail::laea::base_laea_spheroid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/laea.hpp, строка 215 · function

```
void boost::geometry::projections::detail::laea::base_laea_spheroid::fwd(Parameters const & par,T const & lp_lon,T const & lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 215–252

```
217 Объявляет — static const T fourth_pi = detail::fourth_pi<T>();
219 Объявляет — T coslam, cosphi, sinphi;
221 Записывает в sinphi значение sin(lp_lat)
222 Записывает в cosphi значение cos(lp_lat)
223 Записывает в coslam значение cos(lp_lon)
224 Выбор ветви — switch (this->m_proj_parm.mode)
225   Ветка equit
226     Записывает в xy_y значение 1. + cosphi * coslam
227     Переходит к метке — goto oblcon;
228   Ветка obliq
229     Записывает в xy_y значение 1. + this->m_proj_parm.sinb1 * sinphi + this->m_proj_parm.cosb1 * cosphi * coslam
230     Операция — oblcon: if (xy_y <= epsilon10) { BOOST_THROW_EXCEPTION( projection_exception(error_tolerance_condition) ); }
234     Записывает в xy_y значение sqrt(2. / xy_y)
235     Записывает в xy_x значение xy_y * cosphi * sin(lp_lon)
236     Обновляет xy_y операцией *= с this->m_proj_parm.mode == equit ? sinphi : this->m_proj_parm.cosb1 * sinphi - this->m_proj_parm.sinb1 * cosphi * coslam
238     Выходит из ближайшего цикла или switch — break;
239   Ветка n_pole
240     Записывает в coslam значение -coslam
241     Операция — BOOST_FALLTHROUGH
242   Ветка s_pole
243     Если (fabs(lp_lat + par.phi0) < epsilon10)
244       Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_tolerance_condition) )
246     Записывает в xy_y значение fourth_pi - lp_lat * .5
247     Записывает в xy_y значение 2. * (this->m_proj_parm.mode == s_pole ? cos(xy_y) : sin(xy_y))
248     Записывает в xy_x значение xy_y * sin(lp_lon)
249     Обновляет xy_y операцией *= с coslam
250     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1655465"></a>

## boost::geometry::projections::detail::laea::base_laea_spheroid::inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/laea.hpp, строка 256 · function

```
void boost::geometry::projections::detail::laea::base_laea_spheroid::inv(Parameters const & par,T xy_x,T xy_y,T & lp_lon,T & lp_lat) const
```

AST · строки 256–293

```
258 Объявляет — static const T half_pi = detail::half_pi<T>();
260 Объявляет — T cosz=0.0, rh, sinz=0.0;
262 Записывает в rh значение boost::math::hypot(xy_x, xy_y)
263 Если ((lp_lat = rh * .5 ) > 1.)
264   Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_tolerance_condition) )
266 Записывает в lp_lat значение 2. * asin(lp_lat)
267 Если (this->m_proj_parm.mode == obliq || this->m_proj_parm.mode == equit)
268   Записывает в sinz значение sin(lp_lat)
269   Записывает в cosz значение cos(lp_lat)
271 Выбор ветви — switch (this->m_proj_parm.mode)
272   Ветка equit
273     Записывает в lp_lat значение fabs(rh) <= epsilon10 ? 0. : asin(xy_y * sinz / rh)
274     Обновляет xy_x операцией *= с sinz
275     Записывает в xy_y значение cosz * rh
276     Выходит из ближайшего цикла или switch — break;
277   Ветка obliq
278     Записывает в lp_lat значение fabs(rh) <= epsilon10 ? par.phi0 : asin(cosz * this->m_proj_parm.sinb1 + xy_y * sinz * this->m_proj_parm.cosb1 / rh)
280     Обновляет xy_x операцией *= с sinz * this->m_proj_parm.cosb1
281     Записывает в xy_y значение (cosz - sin(lp_lat) * this->m_proj_parm.sinb1) * rh
282     Выходит из ближайшего цикла или switch — break;
283   Ветка n_pole
284     Записывает в xy_y значение -xy_y
285     Записывает в lp_lat значение half_pi - lp_lat
286     Выходит из ближайшего цикла или switch — break;
287   Ветка s_pole
288     Обновляет lp_lat операцией -= с half_pi
289     Выходит из ближайшего цикла или switch — break;
291 Записывает в lp_lon значение (xy_y == 0. && (this->m_proj_parm.mode == equit || this->m_proj_parm.mode == obliq)) ? 0. : atan2(xy_x, xy_y)
```

<a id="sym-1655466"></a>

## boost::geometry::projections::detail::laea::base_laea_spheroid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/laea.hpp, строка 295 · function

```
std::string boost::geometry::projections::detail::laea::base_laea_spheroid::get_name()
```

AST · строки 295–298

```
297 Возвращает "laea_spheroid"
```

<a id="sym-1655467"></a>

## boost::geometry::projections::detail::laea::setup_laea

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/laea.hpp, строка 304 · function

```
void boost::geometry::projections::detail::laea::setup_laea(Parameters & par,par_laea<T> & proj_parm)
```

AST · строки 304–351

```
306 Объявляет — static const T half_pi = detail::half_pi<T>();
308 Объявляет — T t;
310 Записывает в t значение fabs(par.phi0)
311 Если (fabs(t - half_pi) < epsilon10)
312   Записывает в proj_parm.mode значение par.phi0 < 0. ? s_pole : n_pole
313 Иначе
313   Если (fabs(t) < epsilon10)
314     Записывает в proj_parm.mode значение equit
315   Иначе
316     Записывает в proj_parm.mode значение obliq
317 Если (par.es != 0.0)
318   Объявляет — double sinphi;
320   Записывает в par.e значение sqrt(par.es)
321   Записывает в proj_parm.qp значение pj_qsfn(1., par.e, par.one_es)
322   Записывает в proj_parm.mmf значение .5 / (1. - par.es)
323   Записывает в proj_parm.apa значение pj_authset<T>(par.es)
324   Выбор ветви — switch (proj_parm.mode)
325     Ветка n_pole
326     Ветка s_pole
327       Записывает в proj_parm.dd значение 1.
328       Выходит из ближайшего цикла или switch — break;
329     Ветка equit
330       Записывает в proj_parm.dd значение 1. / (proj_parm.rq = sqrt(.5 * proj_parm.qp))
331       Записывает в proj_parm.xmf значение 1.
332       Записывает в proj_parm.ymf значение .5 * proj_parm.qp
333       Выходит из ближайшего цикла или switch — break;
334     Ветка obliq
335       Записывает в proj_parm.rq значение sqrt(.5 * proj_parm.qp)
336       Записывает в sinphi значение sin(par.phi0)
337       Записывает в proj_parm.sinb1 значение pj_qsfn(sinphi, par.e, par.one_es) / proj_parm.qp
338       Записывает в proj_parm.cosb1 значение sqrt(1. - proj_parm.sinb1 * proj_parm.sinb1)
339       Записывает в proj_parm.dd значение cos(par.phi0) / (sqrt(1. - par.es * sinphi * sinphi) * proj_parm.rq * proj_parm.cosb1)
341       Записывает в proj_parm.ymf значение (proj_parm.xmf = proj_parm.rq) / proj_parm.dd
342       Обновляет proj_parm.xmf операцией *= с proj_parm.dd
343       Выходит из ближайшего цикла или switch — break;
345 Иначе
346   Если (proj_parm.mode == obliq)
347     Записывает в proj_parm.sinb1 значение sin(par.phi0)
348     Записывает в proj_parm.cosb1 значение cos(par.phi0)
```

<a id="sym-1655468"></a>

## boost::geometry::projections::laea_ellipsoid::laea_ellipsoid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/laea.hpp, строка 373 · function

```
boost::geometry::projections::laea_ellipsoid::laea_ellipsoid(Params const &,Parameters & par)
```

Передаёт управление detail::laea::setup_laea с аргументами par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 373–376

```
375 Вызывает detail::laea::setup_laea(par, this->m_proj_parm)
```

<a id="sym-1655469"></a>

## boost::geometry::projections::laea_spheroid::laea_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/laea.hpp, строка 396 · function

```
boost::geometry::projections::laea_spheroid::laea_spheroid(Params const &,Parameters & par)
```

Передаёт управление detail::laea::setup_laea с аргументами par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 396–399

```
398 Вызывает detail::laea::setup_laea(par, this->m_proj_parm)
```

<a id="sym-1655470"></a>

## boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/laea.hpp, строка 407 · function

```
boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI2(srs::spar::proj_laea,laea_spheroid,laea_ellipsoid)
```

Текст тела в диапазоне Ctags · строки 407–415

```
414 Строка реализации — BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(laea, laea_entry)
```

<a id="sym-1655471"></a>

## boost::geometry::projections::detail::lagrng::base_lagrng_spheroid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/lagrng.hpp, строка 77 · function

```
void boost::geometry::projections::detail::lagrng::base_lagrng_spheroid::fwd(Parameters const &,T lp_lon,T lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 77–95

```
79 Объявляет — static const T half_pi = detail::half_pi<T>();
81 Объявляет — T v, c;
83 Если (fabs(fabs(lp_lat) - half_pi) < tolerance)
84   Записывает в xy_x значение 0
85   Записывает в xy_y значение lp_lat < 0 ? -2. : 2.
86 Иначе
87   Записывает в lp_lat значение sin(lp_lat)
88   Записывает в v значение this->m_proj_parm.a1 * math::pow((T(1) + lp_lat)/(T(1) - lp_lat), this->m_proj_parm.hrw)
89   Если ((c = 0.5 * (v + 1./v) + cos(lp_lon *= this->m_proj_parm.rw)) < tolerance)
90     Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_tolerance_condition) )
92   Записывает в xy_x значение 2. * sin(lp_lon) / c
93   Записывает в xy_y значение (v - 1./v) / c
```

<a id="sym-1655472"></a>

## boost::geometry::projections::detail::lagrng::base_lagrng_spheroid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/lagrng.hpp, строка 97 · function

```
std::string boost::geometry::projections::detail::lagrng::base_lagrng_spheroid::get_name()
```

AST · строки 97–100

```
99 Возвращает "lagrng_spheroid"
```

<a id="sym-1655473"></a>

## boost::geometry::projections::detail::lagrng::setup_lagrng

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/lagrng.hpp, строка 106 · function

```
void boost::geometry::projections::detail::lagrng::setup_lagrng(Params const & params,Parameters & par,par_lagrng<T> & proj_parm)
```

AST · строки 106–133

```
108 Объявляет — T phi1;
110 Записывает в proj_parm.rw значение 0.0
111 Объявляет — bool is_w_set = pj_param_f<srs::spar::w>(params, "W", srs::dpar::w, proj_parm.rw);
114 Если (! is_w_set)
115   Объявляет — bool const use_defaults = ! pj_get_param_b<srs::spar::no_defs>(params, "no_defs", srs::dpar::no_defs);
116   Если (use_defaults)
117     Записывает в proj_parm.rw значение 2
121 Если (proj_parm.rw <= 0)
122   Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_w_or_m_zero_or_less) )
124 Записывает в proj_parm.rw значение 1. / proj_parm.rw
125 Записывает в proj_parm.hrw значение 0.5 * proj_parm.rw
126 Записывает в phi1 значение pj_get_param_r<T, srs::spar::lat_1>(params, "lat_1", srs::dpar::lat_1)
127 Если (fabs(fabs(phi1 = sin(phi1)) - 1.) < tolerance)
128   Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_lat_larger_than_90) )
130 Записывает в proj_parm.a1 значение math::pow((T(1) - phi1)/(T(1) + phi1), proj_parm.hrw)
132 Записывает в par.es значение 0.
```

<a id="sym-1655474"></a>

## boost::geometry::projections::lagrng_spheroid::lagrng_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/lagrng.hpp, строка 158 · function

```
boost::geometry::projections::lagrng_spheroid::lagrng_spheroid(Params const & params,Parameters & par)
```

Передаёт управление detail::lagrng::setup_lagrng с аргументами params, par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 158–161

```
160 Вызывает detail::lagrng::setup_lagrng(params, par, this->m_proj_parm)
```

<a id="sym-1655475"></a>

## boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_F

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/lagrng.hpp, строка 169 · function

```
boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_F(srs::spar::proj_lagrng,lagrng_spheroid)
```

Передаёт управление BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY с аргументами lagrng, lagrng_entry. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 169–177

```
176 Вызывает BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(lagrng, lagrng_entry)
```

<a id="sym-1655476"></a>

## boost::geometry::projections::detail::larr::base_larr_spheroid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/larr.hpp, строка 62 · function

```
void boost::geometry::projections::detail::larr::base_larr_spheroid::fwd(Parameters const &,T const & lp_lon,T const & lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 62–68

```
64 Объявляет — static const T sixth = detail::sixth<T>();
66 Записывает в xy_x значение 0.5 * lp_lon * (1. + sqrt(cos(lp_lat)))
67 Записывает в xy_y значение lp_lat / (cos(0.5 * lp_lat) * cos(sixth * lp_lon))
```

<a id="sym-1655477"></a>

## boost::geometry::projections::detail::larr::base_larr_spheroid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/larr.hpp, строка 70 · function

```
std::string boost::geometry::projections::detail::larr::base_larr_spheroid::get_name()
```

AST · строки 70–73

```
72 Возвращает "larr_spheroid"
```

<a id="sym-1655478"></a>

## boost::geometry::projections::detail::larr::setup_larr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/larr.hpp, строка 79 · function

```
void boost::geometry::projections::detail::larr::setup_larr(Parameters & par)
```

AST · строки 79–82

```
81 Записывает в par.es значение 0.
```

<a id="sym-1655479"></a>

## boost::geometry::projections::larr_spheroid::larr_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/larr.hpp, строка 104 · function

```
boost::geometry::projections::larr_spheroid::larr_spheroid(Params const &,Parameters & par)
```

Передаёт управление detail::larr::setup_larr с аргументами par. Сам вызов записан как отдельная инструкция.

AST · строки 104–107

```
106 Вызывает detail::larr::setup_larr(par)
```

<a id="sym-1655480"></a>

## boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_F

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/larr.hpp, строка 115 · function

```
boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_F(srs::spar::proj_larr,larr_spheroid)
```

Передаёт управление BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY с аргументами larr, larr_entry. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 115–123

```
122 Вызывает BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(larr, larr_entry)
```

<a id="sym-1655481"></a>

## boost::geometry::projections::detail::lask::base_lask_spheroid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/lask.hpp, строка 73 · function

```
void boost::geometry::projections::detail::lask::base_lask_spheroid::fwd(Parameters const &,T const & lp_lon,T const & lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 73–82

```
75 Объявляет — T l2, p2;
77 Записывает в l2 значение lp_lon * lp_lon
78 Записывает в p2 значение lp_lat * lp_lat
79 Записывает в xy_x значение lp_lon * (a10 + p2 * (a12 + l2 * a32 + p2 * a14))
80 Записывает в xy_y значение lp_lat * (b01 + l2 * (b21 + p2 * b23 + l2 * b41) + p2 * (b03 + p2 * b05))
```

<a id="sym-1655482"></a>

## boost::geometry::projections::detail::lask::base_lask_spheroid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/lask.hpp, строка 84 · function

```
std::string boost::geometry::projections::detail::lask::base_lask_spheroid::get_name()
```

AST · строки 84–87

```
86 Возвращает "lask_spheroid"
```

<a id="sym-1655483"></a>

## boost::geometry::projections::detail::lask::setup_lask

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/lask.hpp, строка 93 · function

```
void boost::geometry::projections::detail::lask::setup_lask(Parameters & par)
```

AST · строки 93–96

```
95 Записывает в par.es значение 0.
```

<a id="sym-1655484"></a>

## boost::geometry::projections::lask_spheroid::lask_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/lask.hpp, строка 118 · function

```
boost::geometry::projections::lask_spheroid::lask_spheroid(Params const &,Parameters & par)
```

Передаёт управление detail::lask::setup_lask с аргументами par. Сам вызов записан как отдельная инструкция.

AST · строки 118–121

```
120 Вызывает detail::lask::setup_lask(par)
```

<a id="sym-1655485"></a>

## boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_F

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/lask.hpp, строка 129 · function

```
boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_F(srs::spar::proj_lask,lask_spheroid)
```

Передаёт управление BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY с аргументами lask, lask_entry. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 129–137

```
136 Вызывает BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(lask, lask_entry)
```

<a id="sym-1655486"></a>

## boost::geometry::projections::detail::latlong::base_latlong_other::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/latlong.hpp, строка 71 · function

```
void boost::geometry::projections::detail::latlong::base_latlong_other::fwd(Parameters const & par,T const & lp_lon,T const & lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 71–77

```
75 Записывает в xy_x значение lp_lon / par.a
76 Записывает в xy_y значение lp_lat / par.a
```

<a id="sym-1655487"></a>

## boost::geometry::projections::detail::latlong::base_latlong_other::inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/latlong.hpp, строка 81 · function

```
void boost::geometry::projections::detail::latlong::base_latlong_other::inv(Parameters const & par,T const & xy_x,T const & xy_y,T & lp_lon,T & lp_lat) const
```

AST · строки 81–87

```
85 Записывает в lp_lat значение xy_y * par.a
86 Записывает в lp_lon значение xy_x * par.a
```

<a id="sym-1655488"></a>

## boost::geometry::projections::detail::latlong::base_latlong_other::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/latlong.hpp, строка 89 · function

```
std::string boost::geometry::projections::detail::latlong::base_latlong_other::get_name()
```

AST · строки 89–92

```
91 Возвращает "latlong_other"
```

<a id="sym-1655489"></a>

## boost::geometry::projections::detail::latlong::setup_latlong

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/latlong.hpp, строка 98 · function

```
void boost::geometry::projections::detail::latlong::setup_latlong(Parameters & par)
```

AST · строки 98–103

```
100 Записывает в par.is_latlong значение 1
101 Записывает в par.x0 значение 0.0
102 Записывает в par.y0 значение 0.0
```

<a id="sym-1655490"></a>

## boost::geometry::projections::latlong_other::latlong_other

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/latlong.hpp, строка 121 · function

```
boost::geometry::projections::latlong_other::latlong_other(Params const &,Parameters & par)
```

Передаёт управление detail::latlong::setup_latlong с аргументами par. Сам вызов записан как отдельная инструкция.

AST · строки 121–124

```
123 Вызывает detail::latlong::setup_latlong(par)
```

<a id="sym-1655491"></a>

## boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/latlong.hpp, строка 132 · function

```
boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI(srs::spar::proj_lonlat,latlong_other)
```

Границы Ctags с фрагментами · строки 132–146

```
142 Вызывает BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(lonlat, latlong_entry)
143 Вызывает BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(latlon, latlong_entry)
144 Вызывает BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(latlong, latlong_entry)
145 Вызывает BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(longlat, latlong_entry)
```

<a id="sym-1655492"></a>

## boost::geometry::projections::detail::lcc::base_lcc_ellipsoid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/lcc.hpp, строка 84 · function

```
void boost::geometry::projections::detail::lcc::base_lcc_ellipsoid::fwd(Parameters const & par,T lp_lon,T const & lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 84–104

```
86 Объявляет — static const T fourth_pi = detail::fourth_pi<T>();
87 Объявляет — static const T half_pi = detail::half_pi<T>();
89 Объявляет — T rho;
91 Если (fabs(fabs(lp_lat) - half_pi) < epsilon10)
92   Если ((lp_lat * this->m_proj_parm.n) <= 0.)
93     Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_tolerance_condition) )
95   Записывает в rho значение 0.
96 Иначе
97   Записывает в rho значение this->m_proj_parm.c * (this->m_proj_parm.ellips ? math::pow(pj_tsfn(lp_lat, sin(lp_lat), par.e), this->m_proj_parm.n) : math::pow(tan(fourth_pi + T(0.5) * lp_lat), -this->m_proj_parm.n))
101 Обновляет lp_lon операцией *= с this->m_proj_parm.n
102 Записывает в xy_x значение par.k0 * (rho * sin( lp_lon) )
103 Записывает в xy_y значение par.k0 * (this->m_proj_parm.rho0 - rho * cos(lp_lon) )
```

<a id="sym-1655493"></a>

## boost::geometry::projections::detail::lcc::base_lcc_ellipsoid::inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/lcc.hpp, строка 108 · function

```
void boost::geometry::projections::detail::lcc::base_lcc_ellipsoid::inv(Parameters const & par,T xy_x,T xy_y,T & lp_lon,T & lp_lat) const
```

AST · строки 108–137

```
110 Объявляет — static const T half_pi = detail::half_pi<T>();
112 Объявляет — T rho;
114 Обновляет xy_x операцией /= с par.k0
115 Обновляет xy_y операцией /= с par.k0
117 Записывает в xy_y значение this->m_proj_parm.rho0 - xy_y
118 Записывает в rho значение boost::math::hypot(xy_x, xy_y)
119 Если (rho != 0.0)
120   Если (this->m_proj_parm.n < 0.)
121     Записывает в rho значение -rho
122     Записывает в xy_x значение -xy_x
123     Записывает в xy_y значение -xy_y
125   Если (this->m_proj_parm.ellips)
126     Записывает в lp_lat значение pj_phi2(math::pow(rho / this->m_proj_parm.c, T(1)/this->m_proj_parm.n), par.e)
127     Если (lp_lat == HUGE_VAL)
128       Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_tolerance_condition) )
130   Иначе
131     Записывает в lp_lat значение 2. * atan(math::pow(this->m_proj_parm.c / rho, T(1)/this->m_proj_parm.n)) - half_pi
132   Записывает в lp_lon значение atan2(xy_x, xy_y) / this->m_proj_parm.n
133 Иначе
134   Записывает в lp_lon значение 0.
135   Записывает в lp_lat значение this->m_proj_parm.n > 0. ? half_pi : -half_pi
```

<a id="sym-1655494"></a>

## boost::geometry::projections::detail::lcc::base_lcc_ellipsoid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/lcc.hpp, строка 139 · function

```
std::string boost::geometry::projections::detail::lcc::base_lcc_ellipsoid::get_name()
```

AST · строки 139–142

```
141 Возвращает "lcc_ellipsoid"
```

<a id="sym-1655495"></a>

## boost::geometry::projections::detail::lcc::setup_lcc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/lcc.hpp, строка 148 · function

```
void boost::geometry::projections::detail::lcc::setup_lcc(Params const & params,Parameters & par,par_lcc<T> & proj_parm)
```

AST · строки 148–210

```
150 Объявляет — static const T fourth_pi = detail::fourth_pi<T>();
151 Объявляет — static const T half_pi = detail::half_pi<T>();
153 Объявляет — T cosphi, sinphi;
154 Объявляет — int secant;
156 Записывает в proj_parm.phi1 значение 0.0
157 Записывает в proj_parm.phi2 значение 0.0
158 Объявляет — bool is_phi1_set = pj_param_r<srs::spar::lat_1>(params, "lat_1", srs::dpar::lat_1, proj_parm.phi1);
159 Объявляет — bool is_phi2_set = pj_param_r<srs::spar::lat_2>(params, "lat_2", srs::dpar::lat_2, proj_parm.phi2);
162 Если (! is_phi1_set || ! is_phi2_set)
163   Объявляет — bool const use_defaults = ! pj_get_param_b<srs::spar::no_defs>(params, "no_defs", srs::dpar::no_defs);
164   Если (use_defaults)
165     Если (!is_phi1_set)
166       Записывает в proj_parm.phi1 значение 33
167       Записывает в is_phi1_set значение true
169     Если (!is_phi2_set)
170       Записывает в proj_parm.phi2 значение 45
171       Записывает в is_phi2_set значение true
176 Если (! is_phi2_set)
177   Записывает в proj_parm.phi2 значение proj_parm.phi1
178   Если (! pj_param_exists<srs::spar::lat_0>(params, "lat_0", srs::dpar::lat_0))
179     Записывает в par.phi0 значение proj_parm.phi1
181 Если (fabs(proj_parm.phi1 + proj_parm.phi2) < epsilon10)
182   Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_conic_lat_equal) )
184 Записывает в proj_parm.n значение sinphi = sin(proj_parm.phi1)
185 Записывает в cosphi значение cos(proj_parm.phi1)
186 Записывает в secant значение fabs(proj_parm.phi1 - proj_parm.phi2) >= epsilon10
187 Если ( (proj_parm.ellips = (par.es != 0.)) )
188   Объявляет — double ml1, m1;
190   Записывает в par.e значение sqrt(par.es)
191   Записывает в m1 значение pj_msfn(sinphi, cosphi, par.es)
192   Записывает в ml1 значение pj_tsfn(proj_parm.phi1, sinphi, par.e)
193   Если (secant)
194     Записывает в sinphi значение sin(proj_parm.phi2)
195     Записывает в proj_parm.n значение log(m1 / pj_msfn(sinphi, cos(proj_parm.phi2), par.es))
196     Обновляет proj_parm.n операцией /= с log(ml1 / pj_tsfn(proj_parm.phi2, sinphi, par.e))
198   Записывает в proj_parm.c значение (proj_parm.rho0 = m1 * math::pow(ml1, -proj_parm.n) / proj_parm.n)
199   Обновляет proj_parm.rho0 операцией *= с (fabs(fabs(par.phi0) - half_pi) < epsilon10) ? T(0) : math::pow(pj_tsfn(par.phi0, sin(par.phi0), par.e), proj_parm.n)
201 Иначе
202   Если (secant)
203     Записывает в proj_parm.n значение log(cosphi / cos(proj_parm.phi2)) / log(tan(fourth_pi + .5 * proj_parm.phi2) / tan(fourth_pi + .5 * proj_parm.phi1))
206   Записывает в proj_parm.c значение cosphi * math::pow(tan(fourth_pi + T(0.5) * proj_parm.phi1), proj_parm.n) / proj_parm.n
207   Записывает в proj_parm.rho0 значение (fabs(fabs(par.phi0) - half_pi) < epsilon10) ? 0. : proj_parm.c * math::pow(tan(fourth_pi + T(0.5) * par.phi0), -proj_parm.n)
```

<a id="sym-1655496"></a>

## boost::geometry::projections::lcc_ellipsoid::lcc_ellipsoid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/lcc.hpp, строка 236 · function

```
boost::geometry::projections::lcc_ellipsoid::lcc_ellipsoid(Params const & params,Parameters & par)
```

Передаёт управление detail::lcc::setup_lcc с аргументами params, par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 236–239

```
238 Вызывает detail::lcc::setup_lcc(params, par, this->m_proj_parm)
```

<a id="sym-1655497"></a>

## boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/lcc.hpp, строка 247 · function

```
boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI(srs::spar::proj_lcc,lcc_ellipsoid)
```

Передаёт управление BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY с аргументами lcc, lcc_entry. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 247–255

```
254 Вызывает BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(lcc, lcc_entry)
```

<a id="sym-1655498"></a>

## boost::geometry::projections::detail::lcca::fS

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/lcca.hpp, строка 117 · function

```
T boost::geometry::projections::detail::lcca::fS(T const & S,T const & C)
```

AST · строки 117–120

```
119 Возвращает (S * ( 1. + S * S * C))
```

<a id="sym-1655499"></a>

## boost::geometry::projections::detail::lcca::fSp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/lcca.hpp, строка 123 · function

```
T boost::geometry::projections::detail::lcca::fSp(T const & S,T const & C)
```

AST · строки 123–126

```
125 Возвращает (1. + 3.* S * S * C)
```

<a id="sym-1655500"></a>

## boost::geometry::projections::detail::lcca::base_lcca_ellipsoid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/lcca.hpp, строка 135 · function

```
void boost::geometry::projections::detail::lcca::base_lcca_ellipsoid::fwd(Parameters const & par,T lp_lon,T const & lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 135–144

```
137 Объявляет — T S, r, dr;
139 Записывает в S значение pj_mlfn(lp_lat, sin(lp_lat), cos(lp_lat), this->m_proj_parm.en) - this->m_proj_parm.M0
140 Записывает в dr значение fS(S, this->m_proj_parm.C)
141 Записывает в r значение this->m_proj_parm.r0 - dr
142 Записывает в xy_x значение par.k0 * (r * sin( lp_lon *= this->m_proj_parm.l ) )
143 Записывает в xy_y значение par.k0 * (this->m_proj_parm.r0 - r * cos(lp_lon) )
```

<a id="sym-1655501"></a>

## boost::geometry::projections::detail::lcca::base_lcca_ellipsoid::inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/lcca.hpp, строка 148 · function

```
void boost::geometry::projections::detail::lcca::base_lcca_ellipsoid::inv(Parameters const & par,T xy_x,T xy_y,T & lp_lon,T & lp_lat) const
```

AST · строки 148–167

```
150 Объявляет — T theta, dr, S, dif;
151 Объявляет — int i;
153 Обновляет xy_x операцией /= с par.k0
154 Обновляет xy_y операцией /= с par.k0
155 Записывает в theta значение atan2(xy_x , this->m_proj_parm.r0 - xy_y)
156 Записывает в dr значение xy_y - xy_x * tan(0.5 * theta)
157 Записывает в lp_lon значение theta / this->m_proj_parm.l
158 Записывает в S значение dr
159 Цикл — for (i = max_iter; i ; --i)
160   Обновляет S операцией -= с (dif = (fS(S, this->m_proj_parm.C) - dr) / fSp(S, this->m_proj_parm.C))
161   Если (fabs(dif) < del_tol)
161     Выходит из ближайшего цикла или switch — break;
163 Если (!i)
164   Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_tolerance_condition) )
166 Записывает в lp_lat значение pj_inv_mlfn(S + this->m_proj_parm.M0, par.es, this->m_proj_parm.en)
```

<a id="sym-1655502"></a>

## boost::geometry::projections::detail::lcca::base_lcca_ellipsoid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/lcca.hpp, строка 169 · function

```
std::string boost::geometry::projections::detail::lcca::base_lcca_ellipsoid::get_name()
```

AST · строки 169–172

```
171 Возвращает "lcca_ellipsoid"
```

<a id="sym-1655503"></a>

## boost::geometry::projections::detail::lcca::setup_lcca

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/lcca.hpp, строка 178 · function

```
void boost::geometry::projections::detail::lcca::setup_lcca(Parameters const & par,par_lcca<T> & proj_parm)
```

AST · строки 178–196

```
180 Объявляет — T s2p0, N0, R0, tan0;
182 Записывает в proj_parm.en значение pj_enfn<T>(par.es)
184 Если (par.phi0 == 0.)
185   Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_lat_0_is_zero) )
187 Записывает в proj_parm.l значение sin(par.phi0)
188 Записывает в proj_parm.M0 значение pj_mlfn(par.phi0, proj_parm.l, cos(par.phi0), proj_parm.en)
189 Записывает в s2p0 значение proj_parm.l * proj_parm.l
190 Записывает в R0 значение 1. / (1. - par.es * s2p0)
191 Записывает в N0 значение sqrt(R0)
192 Обновляет R0 операцией *= с par.one_es * N0
193 Записывает в tan0 значение tan(par.phi0)
194 Записывает в proj_parm.r0 значение N0 / tan0
195 Записывает в proj_parm.C значение 1. / (6. * R0 * N0)
```

<a id="sym-1655504"></a>

## boost::geometry::projections::lcca_ellipsoid::lcca_ellipsoid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/lcca.hpp, строка 220 · function

```
boost::geometry::projections::lcca_ellipsoid::lcca_ellipsoid(Params const &,Parameters const & par)
```

Передаёт управление detail::lcca::setup_lcca с аргументами par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 220–223

```
222 Вызывает detail::lcca::setup_lcca(par, this->m_proj_parm)
```

<a id="sym-1655505"></a>

## boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/lcca.hpp, строка 231 · function

```
boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI(srs::spar::proj_lcca,lcca_ellipsoid)
```

Текст тела в диапазоне Ctags · строки 231–239

```
238 Строка реализации — BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(lcca, lcca_entry)
```

<a id="sym-1655506"></a>

## boost::geometry::projections::detail::loxim::base_loxim_spheroid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/loxim.hpp, строка 76 · function

```
void boost::geometry::projections::detail::loxim::base_loxim_spheroid::fwd(Parameters const &,T const & lp_lon,T const & lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 76–91

```
78 Объявляет — static const T fourth_pi = detail::fourth_pi<T>();
79 Объявляет — static const T half_pi = detail::half_pi<T>();
81 Записывает в xy_y значение lp_lat - this->m_proj_parm.phi1
82 Если (fabs(xy_y) < epsilon)
83   Записывает в xy_x значение lp_lon * this->m_proj_parm.cosphi1
84 Иначе
85   Записывает в xy_x значение fourth_pi + 0.5 * lp_lat
86   Если (fabs(xy_x) < epsilon || fabs(fabs(xy_x) - half_pi) < epsilon)
87     Записывает в xy_x значение 0.
88   Иначе
89     Записывает в xy_x значение lp_lon * xy_y / log( tan(xy_x) / this->m_proj_parm.tanphi1 )
```

<a id="sym-1655507"></a>

## boost::geometry::projections::detail::loxim::base_loxim_spheroid::inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/loxim.hpp, строка 95 · function

```
void boost::geometry::projections::detail::loxim::base_loxim_spheroid::inv(Parameters const &,T const & xy_x,T const & xy_y,T & lp_lon,T & lp_lat) const
```

AST · строки 95–110

```
97 Объявляет — static const T fourth_pi = detail::fourth_pi<T>();
98 Объявляет — static const T half_pi = detail::half_pi<T>();
100 Записывает в lp_lat значение xy_y + this->m_proj_parm.phi1
101 Если (fabs(xy_y) < epsilon)
102   Записывает в lp_lon значение xy_x / this->m_proj_parm.cosphi1
103 Иначе
104   Записывает в lp_lon значение fourth_pi + 0.5 * lp_lat
105   Если (fabs(lp_lon) < epsilon || fabs(fabs(lp_lon) - half_pi) < epsilon)
106     Записывает в lp_lon значение 0.
107   Иначе
108     Записывает в lp_lon значение xy_x * log( tan(lp_lon) / this->m_proj_parm.tanphi1 ) / xy_y
```

<a id="sym-1655508"></a>

## boost::geometry::projections::detail::loxim::base_loxim_spheroid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/loxim.hpp, строка 112 · function

```
std::string boost::geometry::projections::detail::loxim::base_loxim_spheroid::get_name()
```

AST · строки 112–115

```
114 Возвращает "loxim_spheroid"
```

<a id="sym-1655509"></a>

## boost::geometry::projections::detail::loxim::setup_loxim

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/loxim.hpp, строка 121 · function

```
void boost::geometry::projections::detail::loxim::setup_loxim(Params const & params,Parameters & par,par_loxim<T> & proj_parm)
```

AST · строки 121–133

```
123 Объявляет — static const T fourth_pi = detail::fourth_pi<T>();
125 Записывает в proj_parm.phi1 значение pj_get_param_r<T, srs::spar::lat_1>(params, "lat_1", srs::dpar::lat_1)
126 Записывает в proj_parm.cosphi1 значение cos(proj_parm.phi1)
127 Если (proj_parm.cosphi1 < epsilon)
128   Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_lat_larger_than_90) )
130 Записывает в proj_parm.tanphi1 значение tan(fourth_pi + 0.5 * proj_parm.phi1)
132 Записывает в par.es значение 0.
```

<a id="sym-1655510"></a>

## boost::geometry::projections::loxim_spheroid::loxim_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/loxim.hpp, строка 156 · function

```
boost::geometry::projections::loxim_spheroid::loxim_spheroid(Params const & params,Parameters & par)
```

Передаёт управление detail::loxim::setup_loxim с аргументами params, par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 156–159

```
158 Вызывает detail::loxim::setup_loxim(params, par, this->m_proj_parm)
```

<a id="sym-1655511"></a>

## boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/loxim.hpp, строка 167 · function

```
boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI(srs::spar::proj_loxim,loxim_spheroid)
```

Текст тела в диапазоне Ctags · строки 167–175

```
174 Строка реализации — BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(loxim, loxim_entry)
```

<a id="sym-1655512"></a>

## boost::geometry::projections::detail::lsat::seraz0

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/lsat.hpp, строка 72 · function

```
void boost::geometry::projections::detail::lsat::seraz0(T lam,T const & mult,par_lsat<T> & proj_parm)
```

AST · строки 72–94

```
74 Объявляет — T sdsq, h, s, fc, sd, sq, d__1 = 0;
76 Обновляет lam операцией *= с geometry::math::d2r<T>()
77 Записывает в sd значение sin(lam)
78 Записывает в sdsq значение sd * sd
79 Записывает в s значение proj_parm.p22 * proj_parm.sa * cos(lam) * sqrt((1. + proj_parm.t * sdsq) / ((1. + proj_parm.w * sdsq) * (1. + proj_parm.q * sdsq)))
82 Записывает в d__1 значение 1. + proj_parm.q * sdsq
83 Записывает в h значение sqrt((1. + proj_parm.q * sdsq) / (1. + proj_parm.w * sdsq)) * ((1. + proj_parm.w * sdsq) / (d__1 * d__1) - proj_parm.p22 * proj_parm.ca)
86 Записывает в sq значение sqrt(proj_parm.xj * proj_parm.xj + s * s)
87 Записывает в fc значение mult * (h * proj_parm.xj - s * s) / sq
88 Обновляет proj_parm.b операцией += с fc
89 Обновляет proj_parm.a2 операцией += с fc * cos(lam + lam)
90 Обновляет proj_parm.a4 операцией += с fc * cos(lam * 4.)
91 Записывает в fc значение mult * s * (h + proj_parm.xj) / sq
92 Обновляет proj_parm.c1 операцией += с fc * cos(lam)
93 Обновляет proj_parm.c3 операцией += с fc * cos(lam * 3.)
```

<a id="sym-1655513"></a>

## boost::geometry::projections::detail::lsat::base_lsat_ellipsoid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/lsat.hpp, строка 103 · function

```
void boost::geometry::projections::detail::lsat::base_lsat_ellipsoid::fwd(Parameters const & par,T const & lp_lon,T lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 103–168

```
105 Объявляет — static const T fourth_pi = detail::fourth_pi<T>();
106 Объявляет — static const T half_pi = detail::half_pi<T>();
107 Объявляет — static const T one_and_half_pi = detail::one_and_half_pi<T>();
108 Объявляет — static const T two_and_half_pi = detail::two_and_half_pi<T>();
110 Объявляет — int l, nn;
111 Объявляет — T lamt = 0.0, xlam, sdsq, c, d, s, lamdp = 0.0, phidp, lampp, tanph;
112 Объявляет — T lamtp, cl, sd, sp, sav, tanphi;
114 Если (lp_lat > half_pi)
115   Записывает в lp_lat значение half_pi
116 Иначе
116   Если (lp_lat < -half_pi)
117     Записывает в lp_lat значение -half_pi
119 Если (lp_lat >= 0. )
120   Записывает в lampp значение half_pi
121 Иначе
122   Записывает в lampp значение one_and_half_pi
123 Записывает в tanphi значение tan(lp_lat)
124 Цикл — for (nn = 0;;)
125   Объявляет — T fac;
126   Записывает в sav значение lampp
127   Записывает в lamtp значение lp_lon + this->m_proj_parm.p22 * lampp
128   Записывает в cl значение cos(lamtp)
129   Если (fabs(cl) < tolerance)
130     Обновляет lamtp операцией -= с tolerance
131   Если ( cl < 0 )
132     Записывает в fac значение lampp + sin(lampp) * half_pi
133   Иначе
134     Записывает в fac значение lampp - sin(lampp) * half_pi
135   Цикл — for (l = 50; l; --l)
136     Записывает в lamt значение lp_lon + this->m_proj_parm.p22 * sav
137     Записывает в c значение cos(lamt)
138     Если (fabs(c) < tolerance)
139       Обновляет lamt операцией -= с tolerance
140     Записывает в xlam значение (par.one_es * tanphi * this->m_proj_parm.sa + sin(lamt) * this->m_proj_parm.ca) / c
141     Записывает в lamdp значение atan(xlam) + fac
142     Если (fabs(fabs(sav) - fabs(lamdp)) < tolerance)
143       Выходит из ближайшего цикла или switch — break;
144     Записывает в sav значение lamdp
146   Если (!l || ++nn >= 3 || (lamdp > this->m_proj_parm.rlm && lamdp < this->m_proj_parm.rlm2))
147     Выходит из ближайшего цикла или switch — break;
148   Если (lamdp <= this->m_proj_parm.rlm)
149     Записывает в lampp значение two_and_half_pi
150   Иначе
150     Если (lamdp >= this->m_proj_parm.rlm2)
151       Записывает в lampp значение half_pi
153 Если (l)
154   Записывает в sp значение sin(lp_lat)
155   Записывает в phidp значение aasin((par.one_es * this->m_proj_parm.ca * sp - this->m_proj_parm.sa * cos(lp_lat) * sin(lamt)) / sqrt(1. - par.es * sp * sp))
157   Записывает в tanph значение log(tan(fourth_pi + .5 * phidp))
158   Записывает в sd значение sin(lamdp)
159   Записывает в sdsq значение sd * sd
160   Записывает в s значение this->m_proj_parm.p22 * this->m_proj_parm.sa * cos(lamdp) * sqrt((1. + this->m_proj_parm.t * sdsq) / ((1. + this->m_proj_parm.w * sdsq) * (1. + this->m_proj_parm.q * sdsq)))
162   Записывает в d значение sqrt(this->m_proj_parm.xj * this->m_proj_parm.xj + s * s)
163   Записывает в xy_x значение this->m_proj_parm.b * lamdp + this->m_proj_parm.a2 * sin(2. * lamdp) + this->m_proj_parm.a4 * sin(lamdp * 4.) - tanph * s / d
165   Записывает в xy_y значение this->m_proj_parm.c1 * sd + this->m_proj_parm.c3 * sin(lamdp * 3.) + tanph * this->m_proj_parm.xj / d
166 Иначе
167   Записывает в xy_x значение xy_y = HUGE_VAL
```

<a id="sym-1655514"></a>

## boost::geometry::projections::detail::lsat::base_lsat_ellipsoid::inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/lsat.hpp, строка 172 · function

```
void boost::geometry::projections::detail::lsat::base_lsat_ellipsoid::inv(Parameters const & par,T const & xy_x,T const & xy_y,T & lp_lon,T & lp_lat) const
```

AST · строки 172–215

```
174 Объявляет — static const T fourth_pi = detail::fourth_pi<T>();
175 Объявляет — static const T half_pi = detail::half_pi<T>();
177 Объявляет — int nn;
178 Объявляет — T lamt, sdsq, s, lamdp, phidp, sppsq, dd, sd, sl, fac, scl, sav, spp;
180 Записывает в lamdp значение xy_x / this->m_proj_parm.b
181 Записывает в nn значение 50
182 Тело цикла — do
183   Записывает в sav значение lamdp
184   Записывает в sd значение sin(lamdp)
185   Записывает в sdsq значение sd * sd
186   Записывает в s значение this->m_proj_parm.p22 * this->m_proj_parm.sa * cos(lamdp) * sqrt((1. + this->m_proj_parm.t * sdsq) / ((1. + this->m_proj_parm.w * sdsq) * (1. + this->m_proj_parm.q * sdsq)))
188   Записывает в lamdp значение xy_x + xy_y * s / this->m_proj_parm.xj - this->m_proj_parm.a2 * sin( 2. * lamdp) - this->m_proj_parm.a4 * sin(lamdp * 4.) - s / this->m_proj_parm.xj * ( this->m_proj_parm.c1 * sin(lamdp) + this->m_proj_parm.c3 * sin(lamdp * 3.))
191   Обновляет lamdp операцией /= с this->m_proj_parm.b
182 Условие продолжения — (fabs(lamdp - sav) >= tolerance && --nn)
193 Записывает в sl значение sin(lamdp)
194 Записывает в fac значение exp(sqrt(1. + s * s / this->m_proj_parm.xj / this->m_proj_parm.xj) * (xy_y - this->m_proj_parm.c1 * sl - this->m_proj_parm.c3 * sin(lamdp * 3.)))
196 Записывает в phidp значение 2. * (atan(fac) - fourth_pi)
197 Записывает в dd значение sl * sl
198 Если (fabs(cos(lamdp)) < tolerance)
199   Обновляет lamdp операцией -= с tolerance
200 Записывает в spp значение sin(phidp)
201 Записывает в sppsq значение spp * spp
202 Записывает в lamt значение atan(((1. - sppsq * par.rone_es) * tan(lamdp) * this->m_proj_parm.ca - spp * this->m_proj_parm.sa * sqrt((1. + this->m_proj_parm.q * dd) * ( 1. - sppsq) - sppsq * this->m_proj_parm.u) / cos(lamdp)) / (1. - sppsq * (1. + this->m_proj_parm.u)))
206 Записывает в sl значение lamt >= 0. ? 1. : -1.
207 Записывает в scl значение cos(lamdp) >= 0. ? 1. : -1
208 Обновляет lamt операцией -= с half_pi * (1. - scl) * sl
209 Записывает в lp_lon значение lamt - this->m_proj_parm.p22 * lamdp
210 Если (fabs(this->m_proj_parm.sa) < tolerance)
211   Записывает в lp_lat значение aasin(spp / sqrt(par.one_es * par.one_es + par.es * sppsq))
212 Иначе
213   Записывает в lp_lat значение atan((tan(lamdp) * cos(lamt) - this->m_proj_parm.ca * sin(lamt)) / (par.one_es * this->m_proj_parm.sa))
```

<a id="sym-1655515"></a>

## boost::geometry::projections::detail::lsat::base_lsat_ellipsoid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/lsat.hpp, строка 217 · function

```
std::string boost::geometry::projections::detail::lsat::base_lsat_ellipsoid::get_name()
```

AST · строки 217–220

```
219 Возвращает "lsat_ellipsoid"
```

<a id="sym-1655516"></a>

## boost::geometry::projections::detail::lsat::setup_lsat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/lsat.hpp, строка 226 · function

```
void boost::geometry::projections::detail::lsat::setup_lsat(Params const & params,Parameters & par,par_lsat<T> & proj_parm)
```

AST · строки 226–279

```
228 Объявляет — static T const d2r = geometry::math::d2r<T>();
229 Объявляет — static T const pi = detail::pi<T>();
230 Объявляет — static T const two_pi = detail::two_pi<T>();
232 Объявляет — int land, path;
233 Объявляет — T lam, alf, esc, ess;
235 Записывает в land значение pj_get_param_i<srs::spar::lsat>(params, "lsat", srs::dpar::lsat)
236 Если (land <= 0 || land > 5)
237   Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_lsat_not_in_range) )
239 Записывает в path значение pj_get_param_i<srs::spar::path>(params, "path", srs::dpar::path)
240 Если (path <= 0 || path > (land <= 3 ? 251 : 233))
241   Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_path_not_in_range) )
243 Если (land <= 3)
244   Записывает в par.lam0 значение d2r * 128.87 - two_pi / 251. * path
245   Записывает в proj_parm.p22 значение 103.2669323
246   Записывает в alf значение d2r * 99.092
247 Иначе
248   Записывает в par.lam0 значение d2r * 129.3 - two_pi / 233. * path
249   Записывает в proj_parm.p22 значение 98.8841202
250   Записывает в alf значение d2r * 98.2
252 Обновляет proj_parm.p22 операцией /= с 1440.
253 Записывает в proj_parm.sa значение sin(alf)
254 Записывает в proj_parm.ca значение cos(alf)
255 Если (fabs(proj_parm.ca) < 1e-9)
256   Записывает в proj_parm.ca значение 1e-9
257 Записывает в esc значение par.es * proj_parm.ca * proj_parm.ca
258 Записывает в ess значение par.es * proj_parm.sa * proj_parm.sa
259 Записывает в proj_parm.w значение (1. - esc) * par.rone_es
260 Записывает в proj_parm.w значение proj_parm.w * proj_parm.w - 1.
261 Записывает в proj_parm.q значение ess * par.rone_es
262 Записывает в proj_parm.t значение ess * (2. - par.es) * par.rone_es * par.rone_es
263 Записывает в proj_parm.u значение esc * par.rone_es
264 Записывает в proj_parm.xj значение par.one_es * par.one_es * par.one_es
265 Записывает в proj_parm.rlm значение pi * (1. / 248. + .5161290322580645)
266 Записывает в proj_parm.rlm2 значение proj_parm.rlm + two_pi
267 Записывает в proj_parm.a2 значение proj_parm.a4 = proj_parm.b = proj_parm.c1 = proj_parm.c3 = 0.
268 Вызывает seraz0(0., 1., proj_parm)
269 Цикл — for (lam = 9.; lam <= 81.0001; lam += 18.)
270   Вызывает seraz0(lam, 4., proj_parm)
271 Цикл — for (lam = 18; lam <= 72.0001; lam += 18.)
272   Вызывает seraz0(lam, 2., proj_parm)
273 Вызывает seraz0(90., 1., proj_parm)
274 Обновляет proj_parm.a2 операцией /= с 30.
275 Обновляет proj_parm.a4 операцией /= с 60.
276 Обновляет proj_parm.b операцией /= с 30.
277 Обновляет proj_parm.c1 операцией /= с 15.
278 Обновляет proj_parm.c3 операцией /= с 45.
```

<a id="sym-1655517"></a>

## boost::geometry::projections::lsat_ellipsoid::lsat_ellipsoid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/lsat.hpp, строка 304 · function

```
boost::geometry::projections::lsat_ellipsoid::lsat_ellipsoid(Params const & params,Parameters & par)
```

Передаёт управление detail::lsat::setup_lsat с аргументами params, par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 304–307

```
306 Вызывает detail::lsat::setup_lsat(params, par, this->m_proj_parm)
```

<a id="sym-1655518"></a>

## boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/lsat.hpp, строка 315 · function

```
boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI(srs::spar::proj_lsat,lsat_ellipsoid)
```

Текст тела в диапазоне Ctags · строки 315–323

```
322 Строка реализации — BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(lsat, lsat_entry)
```

<a id="sym-1655519"></a>

## boost::geometry::projections::detail::mbt_fps::C1_2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/mbt_fps.hpp, строка 68 · function

```
T boost::geometry::projections::detail::mbt_fps::C1_2()
```

AST · строки 68–68

```
68 Возвращает detail::third<T>()
```

<a id="sym-1655520"></a>

## boost::geometry::projections::detail::mbt_fps::base_mbt_fps_spheroid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/mbt_fps.hpp, строка 75 · function

```
void boost::geometry::projections::detail::mbt_fps::base_mbt_fps_spheroid::fwd(Parameters const &,T const & lp_lon,T lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 75–93

```
77 Объявляет — static const T C1_2 = mbt_fps::C1_2<T>();
79 Объявляет — T k, V, t;
80 Объявляет — int i;
82 Записывает в k значение C3 * sin(lp_lat)
83 Цикл — for (i = max_iter; i ; --i)
84   Записывает в t значение lp_lat / C2
85   Обновляет lp_lat операцией -= с V = (C1 * sin(t) + sin(lp_lat) - k) / (C1_2 * cos(t) + cos(lp_lat))
87   Если (fabs(V) < loop_tol)
88     Выходит из ближайшего цикла или switch — break;
90 Записывает в t значение lp_lat / C2
91 Записывает в xy_x значение C_x * lp_lon * (1. + 3. * cos(lp_lat)/cos(t) )
92 Записывает в xy_y значение C_y * sin(t)
```

<a id="sym-1655521"></a>

## boost::geometry::projections::detail::mbt_fps::base_mbt_fps_spheroid::inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/mbt_fps.hpp, строка 97 · function

```
void boost::geometry::projections::detail::mbt_fps::base_mbt_fps_spheroid::inv(Parameters const &,T const & xy_x,T const & xy_y,T & lp_lon,T & lp_lat) const
```

AST · строки 97–104

```
99 Объявляет — T t;
101 Записывает в lp_lat значение C2 * (t = aasin(xy_y / C_y))
102 Записывает в lp_lon значение xy_x / (C_x * (1. + 3. * cos(lp_lat)/cos(t)))
103 Записывает в lp_lat значение aasin((C1 * sin(t) + sin(lp_lat)) / C3)
```

<a id="sym-1655522"></a>

## boost::geometry::projections::detail::mbt_fps::base_mbt_fps_spheroid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/mbt_fps.hpp, строка 106 · function

```
std::string boost::geometry::projections::detail::mbt_fps::base_mbt_fps_spheroid::get_name()
```

AST · строки 106–109

```
108 Возвращает "mbt_fps_spheroid"
```

<a id="sym-1655523"></a>

## boost::geometry::projections::detail::mbt_fps::setup_mbt_fps

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/mbt_fps.hpp, строка 115 · function

```
void boost::geometry::projections::detail::mbt_fps::setup_mbt_fps(Parameters & par)
```

Выполняет присваивание par.es из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 115–118

```
117 Записывает в par.es значение 0
```

<a id="sym-1655524"></a>

## boost::geometry::projections::mbt_fps_spheroid::mbt_fps_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/mbt_fps.hpp, строка 139 · function

```
boost::geometry::projections::mbt_fps_spheroid::mbt_fps_spheroid(Params const &,Parameters & par)
```

Передаёт управление detail::mbt_fps::setup_mbt_fps с аргументами par. Сам вызов записан как отдельная инструкция.

AST · строки 139–142

```
141 Вызывает detail::mbt_fps::setup_mbt_fps(par)
```

<a id="sym-1655525"></a>

## boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/mbt_fps.hpp, строка 150 · function

```
boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI(srs::spar::proj_mbt_fps,mbt_fps_spheroid)
```

Текст тела в диапазоне Ctags · строки 150–158

```
157 Строка реализации — BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(mbt_fps, mbt_fps_entry)
```

<a id="sym-1655526"></a>

## boost::geometry::projections::detail::mbtfpp::base_mbtfpp_spheroid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/mbtfpp.hpp, строка 71 · function

```
void boost::geometry::projections::detail::mbtfpp::base_mbtfpp_spheroid::fwd(Parameters const &,T const & lp_lon,T lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 71–79

```
73 Объявляет — static const T C23 = detail::two_thirds<T>();
74 Объявляет — static const T C13 = detail::third<T>();
76 Записывает в lp_lat значение asin(CS_ * sin(lp_lat))
77 Записывает в xy_x значение FXC * lp_lon * (2. * cos(C23 * lp_lat) - 1.)
78 Записывает в xy_y значение FYC * sin(C13 * lp_lat)
```

<a id="sym-1655527"></a>

## boost::geometry::projections::detail::mbtfpp::base_mbtfpp_spheroid::inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/mbtfpp.hpp, строка 83 · function

```
void boost::geometry::projections::detail::mbtfpp::base_mbtfpp_spheroid::inv(Parameters const &,T const & xy_x,T const & xy_y,T & lp_lon,T & lp_lat) const
```

AST · строки 83–107

```
85 Объявляет — static const T half_pi = detail::half_pi<T>();
86 Объявляет — static const T C23 = detail::two_thirds<T>();
88 Записывает в lp_lat значение xy_y / FYC
89 Если (fabs(lp_lat) >= 1.)
90   Если (fabs(lp_lat) > one_plus_eps)
91     Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_tolerance_condition) )
92   Иначе
93     Записывает в lp_lat значение (lp_lat < 0.) ? -half_pi : half_pi
95 Иначе
96   Записывает в lp_lat значение asin(lp_lat)
98 Записывает в lp_lon значение xy_x / ( FXC * (2. * cos(C23 * (lp_lat *= 3.)) - 1.) )
99 Если (fabs(lp_lat = sin(lp_lat) / CS_) >= 1.)
100   Если (fabs(lp_lat) > one_plus_eps)
101     Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_tolerance_condition) )
102   Иначе
103     Записывает в lp_lat значение (lp_lat < 0.) ? -half_pi : half_pi
105 Иначе
106   Записывает в lp_lat значение asin(lp_lat)
```

<a id="sym-1655528"></a>

## boost::geometry::projections::detail::mbtfpp::base_mbtfpp_spheroid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/mbtfpp.hpp, строка 109 · function

```
std::string boost::geometry::projections::detail::mbtfpp::base_mbtfpp_spheroid::get_name()
```

AST · строки 109–112

```
111 Возвращает "mbtfpp_spheroid"
```

<a id="sym-1655529"></a>

## boost::geometry::projections::detail::mbtfpp::setup_mbtfpp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/mbtfpp.hpp, строка 118 · function

```
void boost::geometry::projections::detail::mbtfpp::setup_mbtfpp(Parameters & par)
```

AST · строки 118–121

```
120 Записывает в par.es значение 0.
```

<a id="sym-1655530"></a>

## boost::geometry::projections::mbtfpp_spheroid::mbtfpp_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/mbtfpp.hpp, строка 142 · function

```
boost::geometry::projections::mbtfpp_spheroid::mbtfpp_spheroid(Params const &,Parameters & par)
```

Передаёт управление detail::mbtfpp::setup_mbtfpp с аргументами par. Сам вызов записан как отдельная инструкция.

AST · строки 142–145

```
144 Вызывает detail::mbtfpp::setup_mbtfpp(par)
```

<a id="sym-1655531"></a>

## boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/mbtfpp.hpp, строка 153 · function

```
boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI(srs::spar::proj_mbtfpp,mbtfpp_spheroid)
```

Текст тела в диапазоне Ctags · строки 153–161

```
160 Строка реализации — BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(mbtfpp, mbtfpp_entry)
```

<a id="sym-1655532"></a>

## boost::geometry::projections::detail::mbtfpq::base_mbtfpq_spheroid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/mbtfpq.hpp, строка 74 · function

```
void boost::geometry::projections::detail::mbtfpq::base_mbtfpq_spheroid::fwd(Parameters const &,T const & lp_lon,T lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 74–87

```
76 Объявляет — T th1, c;
77 Объявляет — int i;
79 Записывает в c значение C * sin(lp_lat)
80 Цикл — for (i = n_iter; i; --i)
81   Обновляет lp_lat операцией -= с th1 = (sin(.5*lp_lat) + sin(lp_lat) - c) / (.5*cos(.5*lp_lat) + cos(lp_lat))
83   Если (fabs(th1) < epsilon)
83     Выходит из ближайшего цикла или switch — break;
85 Записывает в xy_x значение FXC * lp_lon * (1.0 + 2. * cos(lp_lat)/cos(0.5 * lp_lat))
86 Записывает в xy_y значение FYC * sin(0.5 * lp_lat)
```

<a id="sym-1655533"></a>

## boost::geometry::projections::detail::mbtfpq::base_mbtfpq_spheroid::inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/mbtfpq.hpp, строка 91 · function

```
void boost::geometry::projections::detail::mbtfpq::base_mbtfpq_spheroid::inv(Parameters const &,T const & xy_x,T const & xy_y,T & lp_lon,T & lp_lat) const
```

AST · строки 91–118

```
93 Объявляет — static const T pi = detail::pi<T>();
94 Объявляет — static const T half_pi = detail::half_pi<T>();
96 Объявляет — T t;
98 Записывает в lp_lat значение RYC * xy_y
99 Если (fabs(lp_lat) > 1.)
100   Если (fabs(lp_lat) > one_plus_tol)
101     Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_tolerance_condition) )
102   Иначе
102     Если (lp_lat < 0.)
103       Записывает в t значение -1.
103       Записывает в lp_lat значение -pi
104     Иначе
105       Записывает в t значение 1.
105       Записывает в lp_lat значение pi
107 Иначе
108   Записывает в lp_lat значение 2. * asin(t = lp_lat)
109 Записывает в lp_lon значение RXC * xy_x / (1. + 2. * cos(lp_lat)/cos(0.5 * lp_lat))
110 Записывает в lp_lat значение RC * (t + sin(lp_lat))
111 Если (fabs(lp_lat) > 1.)
112   Если (fabs(lp_lat) > one_plus_tol)
113     Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_tolerance_condition) )
114   Иначе
115     Записывает в lp_lat значение lp_lat < 0. ? -half_pi : half_pi
116 Иначе
117   Записывает в lp_lat значение asin(lp_lat)
```

<a id="sym-1655534"></a>

## boost::geometry::projections::detail::mbtfpq::base_mbtfpq_spheroid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/mbtfpq.hpp, строка 120 · function

```
std::string boost::geometry::projections::detail::mbtfpq::base_mbtfpq_spheroid::get_name()
```

AST · строки 120–123

```
122 Возвращает "mbtfpq_spheroid"
```

<a id="sym-1655535"></a>

## boost::geometry::projections::detail::mbtfpq::setup_mbtfpq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/mbtfpq.hpp, строка 129 · function

```
void boost::geometry::projections::detail::mbtfpq::setup_mbtfpq(Parameters & par)
```

AST · строки 129–132

```
131 Записывает в par.es значение 0.
```

<a id="sym-1655536"></a>

## boost::geometry::projections::mbtfpq_spheroid::mbtfpq_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/mbtfpq.hpp, строка 153 · function

```
boost::geometry::projections::mbtfpq_spheroid::mbtfpq_spheroid(Params const &,Parameters & par)
```

Передаёт управление detail::mbtfpq::setup_mbtfpq с аргументами par. Сам вызов записан как отдельная инструкция.

AST · строки 153–156

```
155 Вызывает detail::mbtfpq::setup_mbtfpq(par)
```

<a id="sym-1655537"></a>

## boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/mbtfpq.hpp, строка 164 · function

```
boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI(srs::spar::proj_mbtfpq,mbtfpq_spheroid)
```

Текст тела в диапазоне Ctags · строки 164–172

```
171 Строка реализации — BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(mbtfpq, mbtfpq_entry)
```

<a id="sym-1655538"></a>

## boost::geometry::projections::detail::merc::base_merc_ellipsoid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/merc.hpp, строка 71 · function

```
void boost::geometry::projections::detail::merc::base_merc_ellipsoid::fwd(Parameters const & par,T const & lp_lon,T const & lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 71–80

```
73 Объявляет — static const T half_pi = detail::half_pi<T>();
75 Если (fabs(fabs(lp_lat) - half_pi) <= epsilon10)
76   Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_tolerance_condition) )
78 Записывает в xy_x значение par.k0 * lp_lon
79 Записывает в xy_y значение - par.k0 * log(pj_tsfn(lp_lat, sin(lp_lat), par.e))
```

<a id="sym-1655539"></a>

## boost::geometry::projections::detail::merc::base_merc_ellipsoid::inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/merc.hpp, строка 84 · function

```
void boost::geometry::projections::detail::merc::base_merc_ellipsoid::inv(Parameters const & par,T const & xy_x,T const & xy_y,T & lp_lon,T & lp_lat) const
```

AST · строки 84–90

```
86 Если ((lp_lat = pj_phi2(exp(- xy_y / par.k0), par.e)) == HUGE_VAL)
87   Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_tolerance_condition) )
89 Записывает в lp_lon значение xy_x / par.k0
```

<a id="sym-1655540"></a>

## boost::geometry::projections::detail::merc::base_merc_ellipsoid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/merc.hpp, строка 92 · function

```
std::string boost::geometry::projections::detail::merc::base_merc_ellipsoid::get_name()
```

AST · строки 92–95

```
94 Возвращает "merc_ellipsoid"
```

<a id="sym-1655541"></a>

## boost::geometry::projections::detail::merc::base_merc_spheroid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/merc.hpp, строка 104 · function

```
void boost::geometry::projections::detail::merc::base_merc_spheroid::fwd(Parameters const & par,T const & lp_lon,T const & lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 104–114

```
106 Объявляет — static const T half_pi = detail::half_pi<T>();
107 Объявляет — static const T fourth_pi = detail::fourth_pi<T>();
109 Если (fabs(fabs(lp_lat) - half_pi) <= epsilon10)
110   Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_tolerance_condition) )
112 Записывает в xy_x значение par.k0 * lp_lon
113 Записывает в xy_y значение par.k0 * log(tan(fourth_pi + .5 * lp_lat))
```

<a id="sym-1655542"></a>

## boost::geometry::projections::detail::merc::base_merc_spheroid::inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/merc.hpp, строка 118 · function

```
void boost::geometry::projections::detail::merc::base_merc_spheroid::inv(Parameters const & par,T const & xy_x,T const & xy_y,T & lp_lon,T & lp_lat) const
```

AST · строки 118–124

```
120 Объявляет — static const T half_pi = detail::half_pi<T>();
122 Записывает в lp_lat значение half_pi - 2. * atan(exp(-xy_y / par.k0))
123 Записывает в lp_lon значение xy_x / par.k0
```

<a id="sym-1655543"></a>

## boost::geometry::projections::detail::merc::base_merc_spheroid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/merc.hpp, строка 126 · function

```
std::string boost::geometry::projections::detail::merc::base_merc_spheroid::get_name()
```

AST · строки 126–129

```
128 Возвращает "merc_spheroid"
```

<a id="sym-1655544"></a>

## boost::geometry::projections::detail::merc::setup_merc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/merc.hpp, строка 135 · function

```
void boost::geometry::projections::detail::merc::setup_merc(Params const & params,Parameters & par)
```

AST · строки 135–155

```
137 Операция — typedef typename Parameters::type calc_t;
138 Объявляет — static const calc_t half_pi = detail::half_pi<calc_t>();
140 Объявляет — calc_t phits=0.0;
141 Объявляет — int is_phits;
143 Если ( (is_phits = pj_param_r<srs::spar::lat_ts>(params, "lat_ts", srs::dpar::lat_ts, phits)) )
144   Записывает в phits значение fabs(phits)
145   Если (phits >= half_pi)
146     Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_lat_ts_larger_than_90) )
148 Если (par.es != 0.0)
149   Если (is_phits)
150     Записывает в par.k0 значение pj_msfn(sin(phits), cos(phits), par.es)
151 Иначе
152   Если (is_phits)
153     Записывает в par.k0 значение cos(phits)
```

<a id="sym-1655545"></a>

## boost::geometry::projections::merc_ellipsoid::merc_ellipsoid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/merc.hpp, строка 179 · function

```
boost::geometry::projections::merc_ellipsoid::merc_ellipsoid(Params const & params,Parameters & par)
```

Передаёт управление detail::merc::setup_merc с аргументами params, par. Сам вызов записан как отдельная инструкция.

AST · строки 179–182

```
181 Вызывает detail::merc::setup_merc(params, par)
```

<a id="sym-1655546"></a>

## boost::geometry::projections::merc_spheroid::merc_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/merc.hpp, строка 204 · function

```
boost::geometry::projections::merc_spheroid::merc_spheroid(Params const & params,Parameters & par)
```

Передаёт управление detail::merc::setup_merc с аргументами params, par. Сам вызов записан как отдельная инструкция.

AST · строки 204–207

```
206 Вызывает detail::merc::setup_merc(params, par)
```

<a id="sym-1655547"></a>

## boost::geometry::projections::webmerc_spheroid::webmerc_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/merc.hpp, строка 225 · function

```
boost::geometry::projections::webmerc_spheroid::webmerc_spheroid(Params const &,Parameters & par)
```

Выполняет присваивание par.k0 из 1. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 225–228

```
227 Записывает в par.k0 значение 1
```

<a id="sym-1655548"></a>

## boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/merc.hpp, строка 236 · function

```
boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI2(srs::spar::proj_merc,merc_spheroid,merc_ellipsoid)
```

Текст тела в диапазоне Ctags · строки 236–250

```
248 Строка реализации — BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(merc, merc_entry)
249 Строка реализации — BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(webmerc, webmerc_entry)
```

<a id="sym-1655549"></a>

## boost::geometry::projections::detail::mill::base_mill_spheroid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/mill.hpp, строка 61 · function

```
void boost::geometry::projections::detail::mill::base_mill_spheroid::fwd(Parameters const &,T const & lp_lon,T const & lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 61–67

```
63 Объявляет — static const T fourth_pi = detail::fourth_pi<T>();
65 Записывает в xy_x значение lp_lon
66 Записывает в xy_y значение log(tan(fourth_pi + lp_lat * .4)) * 1.25
```

<a id="sym-1655550"></a>

## boost::geometry::projections::detail::mill::base_mill_spheroid::inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/mill.hpp, строка 71 · function

```
void boost::geometry::projections::detail::mill::base_mill_spheroid::inv(Parameters const &,T const & xy_x,T const & xy_y,T & lp_lon,T & lp_lat) const
```

AST · строки 71–77

```
73 Объявляет — static const T fourth_pi = detail::fourth_pi<T>();
75 Записывает в lp_lon значение xy_x
76 Записывает в lp_lat значение 2.5 * (atan(exp(.8 * xy_y)) - fourth_pi)
```

<a id="sym-1655551"></a>

## boost::geometry::projections::detail::mill::base_mill_spheroid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/mill.hpp, строка 79 · function

```
std::string boost::geometry::projections::detail::mill::base_mill_spheroid::get_name()
```

AST · строки 79–82

```
81 Возвращает "mill_spheroid"
```

<a id="sym-1655552"></a>

## boost::geometry::projections::detail::mill::setup_mill

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/mill.hpp, строка 88 · function

```
void boost::geometry::projections::detail::mill::setup_mill(Parameters & par)
```

AST · строки 88–91

```
90 Записывает в par.es значение 0.
```

<a id="sym-1655553"></a>

## boost::geometry::projections::mill_spheroid::mill_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/mill.hpp, строка 112 · function

```
boost::geometry::projections::mill_spheroid::mill_spheroid(Params const &,Parameters & par)
```

Передаёт управление detail::mill::setup_mill с аргументами par. Сам вызов записан как отдельная инструкция.

AST · строки 112–115

```
114 Вызывает detail::mill::setup_mill(par)
```

<a id="sym-1655554"></a>

## boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/mill.hpp, строка 123 · function

```
boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI(srs::spar::proj_mill,mill_spheroid)
```

Текст тела в диапазоне Ctags · строки 123–131

```
130 Строка реализации — BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(mill, mill_entry)
```

<a id="sym-1655555"></a>

## boost::geometry::projections::detail::mod_ster::base_mod_ster_ellipsoid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/mod_ster.hpp, строка 81 · function

```
void boost::geometry::projections::detail::mod_ster::base_mod_ster_ellipsoid::fwd(Parameters const & par,T const & lp_lon,T const & lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 81–101

```
83 Объявляет — static const T half_pi = detail::half_pi<T>();
85 Объявляет — T sinlon, coslon, esphi, chi, schi, cchi, s;
86 Объявляет — pj_complex<T> p;
88 Записывает в sinlon значение sin(lp_lon)
89 Записывает в coslon значение cos(lp_lon)
90 Записывает в esphi значение par.e * sin(lp_lat)
91 Записывает в chi значение 2. * atan(tan((half_pi + lp_lat) * .5) * math::pow((T(1) - esphi) / (T(1) + esphi), par.e * T(0.5))) - half_pi
93 Записывает в schi значение sin(chi)
94 Записывает в cchi значение cos(chi)
95 Записывает в s значение 2. / (1. + this->m_proj_parm.schio * schi + this->m_proj_parm.cchio * cchi * coslon)
96 Записывает в p.r значение s * cchi * sinlon
97 Записывает в p.i значение s * (this->m_proj_parm.cchio * schi - this->m_proj_parm.schio * cchi * coslon)
98 Записывает в p значение pj_zpoly1(p, this->m_proj_parm.zcoeff, this->m_proj_parm.n)
99 Записывает в xy_x значение p.r
100 Записывает в xy_y значение p.i
```

<a id="sym-1655556"></a>

## boost::geometry::projections::detail::mod_ster::base_mod_ster_ellipsoid::inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/mod_ster.hpp, строка 105 · function

```
void boost::geometry::projections::detail::mod_ster::base_mod_ster_ellipsoid::inv(Parameters const & par,T const & xy_x,T const & xy_y,T & lp_lon,T & lp_lat) const
```

AST · строки 105–158

```
107 Объявляет — static const T half_pi = detail::half_pi<T>();
109 Объявляет — int nn;
110 Объявляет — pj_complex<T> p, fxy, fpxy, dp;
111 Объявляет — T den, rh = 0, z, sinz = 0, cosz = 0, chi, phi = 0, dphi, esphi;
113 Записывает в p.r значение xy_x
114 Записывает в p.i значение xy_y
115 Цикл — for (nn = 20; nn ;--nn)
116   Записывает в fxy значение pj_zpolyd1(p, this->m_proj_parm.zcoeff, this->m_proj_parm.n, &fpxy)
117   Обновляет fxy.r операцией -= с xy_x
118   Обновляет fxy.i операцией -= с xy_y
119   Записывает в den значение fpxy.r * fpxy.r + fpxy.i * fpxy.i
120   Записывает в dp.r значение -(fxy.r * fpxy.r + fxy.i * fpxy.i) / den
121   Записывает в dp.i значение -(fxy.i * fpxy.r - fxy.r * fpxy.i) / den
122   Обновляет p.r операцией += с dp.r
123   Обновляет p.i операцией += с dp.i
124   Если ((fabs(dp.r) + fabs(dp.i)) <= epsilon)
125     Выходит из ближайшего цикла или switch — break;
127 Если (nn)
128   Записывает в rh значение boost::math::hypot(p.r, p.i)
129   Записывает в z значение 2. * atan(.5 * rh)
130   Записывает в sinz значение sin(z)
131   Записывает в cosz значение cos(z)
132   Записывает в lp_lon значение par.lam0
133   Если (fabs(rh) <= epsilon)
137     Записывает в lp_lon значение 0.0
138     Записывает в lp_lat значение par.phi0
139     Завершает вызов без значения
141   Записывает в chi значение aasin(cosz * this->m_proj_parm.schio + p.i * sinz * this->m_proj_parm.cchio / rh)
142   Записывает в phi значение chi
143   Цикл — for (nn = 20; nn ;--nn)
144     Записывает в esphi значение par.e * sin(phi)
145     Записывает в dphi значение 2. * atan(tan((half_pi + chi) * .5) * math::pow((T(1) + esphi) / (T(1) - esphi), par.e * T(0.5))) - half_pi - phi
147     Обновляет phi операцией += с dphi
148     Если (fabs(dphi) <= epsilon)
149       Выходит из ближайшего цикла или switch — break;
152 Если (nn)
153   Записывает в lp_lat значение phi
154   Записывает в lp_lon значение atan2(p.r * sinz, rh * this->m_proj_parm.cchio * cosz - p.i * this->m_proj_parm.schio * sinz)
156 Иначе
157   Записывает в lp_lon значение lp_lat = HUGE_VAL
```

<a id="sym-1655557"></a>

## boost::geometry::projections::detail::mod_ster::base_mod_ster_ellipsoid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/mod_ster.hpp, строка 160 · function

```
std::string boost::geometry::projections::detail::mod_ster::base_mod_ster_ellipsoid::get_name()
```

AST · строки 160–163

```
162 Возвращает "mod_ster_ellipsoid"
```

<a id="sym-1655558"></a>

## boost::geometry::projections::detail::mod_ster::setup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/mod_ster.hpp, строка 168 · function

```
void boost::geometry::projections::detail::mod_ster::setup(Parameters & par,par_mod_ster<T> & proj_parm)
```

AST · строки 168–182

```
170 Объявляет — static T const half_pi = detail::half_pi<T>();
172 Объявляет — T esphi, chio;
174 Если (par.es != 0.0)
175   Записывает в esphi значение par.e * sin(par.phi0)
176   Записывает в chio значение 2. * atan(tan((half_pi + par.phi0) * .5) * math::pow((T(1) - esphi) / (T(1) + esphi), par.e * T(0.5))) - half_pi
178 Иначе
179   Записывает в chio значение par.phi0
180 Записывает в proj_parm.schio значение sin(chio)
181 Записывает в proj_parm.cchio значение cos(chio)
```

<a id="sym-1655559"></a>

## boost::geometry::projections::detail::mod_ster::setup_mil_os

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/mod_ster.hpp, строка 187 · function

```
void boost::geometry::projections::detail::mod_ster::setup_mil_os(Parameters & par,par_mod_ster<T> & proj_parm)
```

AST · строки 187–204

```
189 Объявляет — static const T d2r = geometry::math::d2r<T>();
191 Объявляет — static pj_complex<T> AB[] = { {0.924500, 0.}, {0., 0.}, {0.019430, 0.} };
197 Записывает в proj_parm.n значение 2
198 Записывает в par.lam0 значение d2r * 20.
199 Записывает в par.phi0 значение d2r * 18.
200 Записывает в proj_parm.zcoeff значение AB
201 Записывает в par.es значение 0.
203 Вызывает setup(par, proj_parm)
```

<a id="sym-1655560"></a>

## boost::geometry::projections::detail::mod_ster::setup_lee_os

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/mod_ster.hpp, строка 208 · function

```
void boost::geometry::projections::detail::mod_ster::setup_lee_os(Parameters & par,par_mod_ster<T> & proj_parm)
```

AST · строки 208–225

```
210 Объявляет — static const T d2r = geometry::math::d2r<T>();
212 Объявляет — static pj_complex<T> AB[] = { { 0.721316, 0.}, { 0., 0.}, {-0.0088162, -0.00617325} };
218 Записывает в proj_parm.n значение 2
219 Записывает в par.lam0 значение d2r * -165.
220 Записывает в par.phi0 значение d2r * -10.
221 Записывает в proj_parm.zcoeff значение AB
222 Записывает в par.es значение 0.
224 Вызывает setup(par, proj_parm)
```

<a id="sym-1655561"></a>

## boost::geometry::projections::detail::mod_ster::setup_gs48

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/mod_ster.hpp, строка 229 · function

```
void boost::geometry::projections::detail::mod_ster::setup_gs48(Parameters & par,par_mod_ster<T> & proj_parm)
```

AST · строки 229–249

```
231 Объявляет — static const T d2r = geometry::math::d2r<T>();
233 Объявляет — static pj_complex<T> AB[] = { /* 48 United States */ { 0.98879, 0.}, { 0., 0.}, {-0.050909, 0.}, { 0., 0.}, { 0.075528, 0.} };
241 Записывает в proj_parm.n значение 4
242 Записывает в par.lam0 значение d2r * -96.
243 Записывает в par.phi0 значение d2r * -39.
244 Записывает в proj_parm.zcoeff значение AB
245 Записывает в par.es значение 0.
246 Записывает в par.a значение 6370997.
248 Вызывает setup(par, proj_parm)
```

<a id="sym-1655562"></a>

## boost::geometry::projections::detail::mod_ster::setup_alsk

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/mod_ster.hpp, строка 253 · function

```
void boost::geometry::projections::detail::mod_ster::setup_alsk(Parameters & par,par_mod_ster<T> & proj_parm)
```

AST · строки 253–288

```
255 Объявляет — static const T d2r = geometry::math::d2r<T>();
257 Объявляет — static pj_complex<T> ABe[] = { /* Alaska ellipsoid */ { .9945303, 0.}, { .0052083, -.0027404}, { .0072721, .0048181}, {-.0151089, -.1932526}, { .0642675, -.1381226}, { .3582802, -.2884586} };
266 Объявляет — static pj_complex<T> ABs[] = { /* Alaska sphere */ { .9972523, 0.}, { .0052513, -.0041175}, { .0074606, .0048125}, {-.0153783, -.1968253}, { .0636871, -.1408027}, { .3660976, -.2937382} };
275 Записывает в proj_parm.n значение 5
276 Записывает в par.lam0 значение d2r * -152.
277 Записывает в par.phi0 значение d2r * 64.
278 Если (par.es != 0.0)
279   Записывает в proj_parm.zcoeff значение ABe
280   Записывает в par.a значение 6378206.4
281   Записывает в par.e значение sqrt(par.es = 0.00676866)
282 Иначе
283   Записывает в proj_parm.zcoeff значение ABs
284   Записывает в par.a значение 6370997.
287 Вызывает setup(par, proj_parm)
```

<a id="sym-1655563"></a>

## boost::geometry::projections::detail::mod_ster::setup_gs50

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/mod_ster.hpp, строка 292 · function

```
void boost::geometry::projections::detail::mod_ster::setup_gs50(Parameters & par,par_mod_ster<T> & proj_parm)
```

AST · строки 292–334

```
294 Объявляет — static const T d2r = geometry::math::d2r<T>();
296 Объявляет — static pj_complex<T> ABe[] = { /* GS50 ellipsoid */ { .9827497, 0.}, { .0210669, .0053804}, {-.1031415, -.0571664}, {-.0323337, -.0322847}, { .0502303, .1211983}, { .0251805, .0895678}, {-.0012315, -.1416121}, { .0072202, -.1317091}, {-.0194029, .0759677}, {-.0210072, .0834037} };
308 Объявляет — static pj_complex<T> ABs[] = { /* GS50 sphere */ { .9842990, 0.}, { .0211642, .0037608}, {-.1036018, -.0575102}, {-.0329095, -.0320119}, { .0499471, .1223335}, { .0260460, .0899805}, { .0007388, -.1435792}, { .0075848, -.1334108}, {-.0216473, .0776645}, {-.0225161, .0853673} };
321 Записывает в proj_parm.n значение 9
322 Записывает в par.lam0 значение d2r * -120.
323 Записывает в par.phi0 значение d2r * 45.
324 Если (par.es != 0.0)
325   Записывает в proj_parm.zcoeff значение ABe
326   Записывает в par.a значение 6378206.4
327   Записывает в par.e значение sqrt(par.es = 0.00676866)
328 Иначе
329   Записывает в proj_parm.zcoeff значение ABs
330   Записывает в par.a значение 6370997.
333 Вызывает setup(par, proj_parm)
```

<a id="sym-1655564"></a>

## boost::geometry::projections::mil_os_ellipsoid::mil_os_ellipsoid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/mod_ster.hpp, строка 354 · function

```
boost::geometry::projections::mil_os_ellipsoid::mil_os_ellipsoid(Params const &,Parameters & par)
```

Передаёт управление detail::mod_ster::setup_mil_os с аргументами par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 354–357

```
356 Вызывает detail::mod_ster::setup_mil_os(par, this->m_proj_parm)
```

<a id="sym-1655565"></a>

## boost::geometry::projections::lee_os_ellipsoid::lee_os_ellipsoid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/mod_ster.hpp, строка 375 · function

```
boost::geometry::projections::lee_os_ellipsoid::lee_os_ellipsoid(Params const &,Parameters & par)
```

Передаёт управление detail::mod_ster::setup_lee_os с аргументами par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 375–378

```
377 Вызывает detail::mod_ster::setup_lee_os(par, this->m_proj_parm)
```

<a id="sym-1655566"></a>

## boost::geometry::projections::gs48_ellipsoid::gs48_ellipsoid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/mod_ster.hpp, строка 396 · function

```
boost::geometry::projections::gs48_ellipsoid::gs48_ellipsoid(Params const &,Parameters & par)
```

Передаёт управление detail::mod_ster::setup_gs48 с аргументами par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 396–399

```
398 Вызывает detail::mod_ster::setup_gs48(par, this->m_proj_parm)
```

<a id="sym-1655567"></a>

## boost::geometry::projections::alsk_ellipsoid::alsk_ellipsoid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/mod_ster.hpp, строка 417 · function

```
boost::geometry::projections::alsk_ellipsoid::alsk_ellipsoid(Params const &,Parameters & par)
```

Передаёт управление detail::mod_ster::setup_alsk с аргументами par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 417–420

```
419 Вызывает detail::mod_ster::setup_alsk(par, this->m_proj_parm)
```

<a id="sym-1655568"></a>

## boost::geometry::projections::gs50_ellipsoid::gs50_ellipsoid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/mod_ster.hpp, строка 438 · function

```
boost::geometry::projections::gs50_ellipsoid::gs50_ellipsoid(Params const &,Parameters & par)
```

Передаёт управление detail::mod_ster::setup_gs50 с аргументами par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 438–441

```
440 Вызывает detail::mod_ster::setup_gs50(par, this->m_proj_parm)
```

<a id="sym-1655569"></a>

## boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/mod_ster.hpp, строка 449 · function

```
boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI(srs::spar::proj_mil_os,mil_os_ellipsoid)
```

Границы Ctags с фрагментами · строки 449–469

```
464 Вызывает BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(mil_os, mil_os_entry)
465 Вызывает BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(lee_os, lee_os_entry)
466 Вызывает BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(gs48, gs48_entry)
467 Вызывает BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(alsk, alsk_entry)
468 Вызывает BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(gs50, gs50_entry)
```

<a id="sym-1655570"></a>

## boost::geometry::projections::detail::moll::base_moll_spheroid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/moll.hpp, строка 76 · function

```
void boost::geometry::projections::detail::moll::base_moll_spheroid::fwd(Parameters const &,T const & lp_lon,T lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 76–96

```
78 Объявляет — static const T half_pi = detail::half_pi<T>();
80 Объявляет — T k, V;
81 Объявляет — int i;
83 Записывает в k значение this->m_proj_parm.C_p * sin(lp_lat)
84 Цикл — for (i = max_iter; i ; --i)
85   Обновляет lp_lat операцией -= с V = (lp_lat + sin(lp_lat) - k) / (1. + cos(lp_lat))
87   Если (fabs(V) < loop_tol)
88     Выходит из ближайшего цикла или switch — break;
90 Если (!i)
91   Записывает в lp_lat значение (lp_lat < 0.) ? -half_pi : half_pi
92 Иначе
93   Обновляет lp_lat операцией *= с 0.5
94 Записывает в xy_x значение this->m_proj_parm.C_x * lp_lon * cos(lp_lat)
95 Записывает в xy_y значение this->m_proj_parm.C_y * sin(lp_lat)
```

<a id="sym-1655571"></a>

## boost::geometry::projections::detail::moll::base_moll_spheroid::inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/moll.hpp, строка 100 · function

```
void boost::geometry::projections::detail::moll::base_moll_spheroid::inv(Parameters const &,T const & xy_x,T const & xy_y,T & lp_lon,T & lp_lat) const
```

AST · строки 100–112

```
102 Объявляет — static const T pi = detail::pi<T>();
104 Записывает в lp_lat значение aasin(xy_y / this->m_proj_parm.C_y)
105 Записывает в lp_lon значение xy_x / (this->m_proj_parm.C_x * cos(lp_lat))
106 Если (fabs(lp_lon) < pi)
107   Обновляет lp_lat операцией += с lp_lat
108   Записывает в lp_lat значение aasin((lp_lat + sin(lp_lat)) / this->m_proj_parm.C_p)
109 Иначе
110   Записывает в lp_lon значение lp_lat = HUGE_VAL
```

<a id="sym-1655572"></a>

## boost::geometry::projections::detail::moll::base_moll_spheroid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/moll.hpp, строка 114 · function

```
std::string boost::geometry::projections::detail::moll::base_moll_spheroid::get_name()
```

AST · строки 114–117

```
116 Возвращает "moll_spheroid"
```

<a id="sym-1655573"></a>

## boost::geometry::projections::detail::moll::setup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/moll.hpp, строка 122 · function

```
void boost::geometry::projections::detail::moll::setup(Parameters & par,par_moll<T> & proj_parm,T const & p)
```

AST · строки 122–133

```
124 Объявляет — T r, sp, p2 = p + p;
126 Записывает в par.es значение 0
127 Записывает в sp значение sin(p)
128 Записывает в r значение sqrt(geometry::math::two_pi<T>() * sp / (p2 + sin(p2)))
130 Записывает в proj_parm.C_x значение 2. * r / geometry::math::pi<T>()
131 Записывает в proj_parm.C_y значение r / sp
132 Записывает в proj_parm.C_p значение p2 + sin(p2)
```

<a id="sym-1655574"></a>

## boost::geometry::projections::detail::moll::setup_moll

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/moll.hpp, строка 138 · function

```
void boost::geometry::projections::detail::moll::setup_moll(Parameters & par,par_moll<T> & proj_parm)
```

AST · строки 138–141

```
140 Вызывает setup(par, proj_parm, geometry::math::half_pi<T>())
```

<a id="sym-1655575"></a>

## boost::geometry::projections::detail::moll::setup_wag4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/moll.hpp, строка 145 · function

```
void boost::geometry::projections::detail::moll::setup_wag4(Parameters & par,par_moll<T> & proj_parm)
```

AST · строки 145–148

```
147 Вызывает setup(par, proj_parm, geometry::math::pi<T>()/3.)
```

<a id="sym-1655576"></a>

## boost::geometry::projections::detail::moll::setup_wag5

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/moll.hpp, строка 152 · function

```
void boost::geometry::projections::detail::moll::setup_wag5(Parameters & par,par_moll<T> & proj_parm)
```

AST · строки 152–158

```
154 Записывает в par.es значение 0
155 Записывает в proj_parm.C_x значение 0.90977
156 Записывает в proj_parm.C_y значение 1.65014
157 Записывает в proj_parm.C_p значение 3.00896
```

<a id="sym-1655577"></a>

## boost::geometry::projections::moll_spheroid::moll_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/moll.hpp, строка 179 · function

```
boost::geometry::projections::moll_spheroid::moll_spheroid(Params const &,Parameters & par)
```

Передаёт управление detail::moll::setup_moll с аргументами par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 179–182

```
181 Вызывает detail::moll::setup_moll(par, this->m_proj_parm)
```

<a id="sym-1655578"></a>

## boost::geometry::projections::wag4_spheroid::wag4_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/moll.hpp, строка 201 · function

```
boost::geometry::projections::wag4_spheroid::wag4_spheroid(Params const &,Parameters & par)
```

Передаёт управление detail::moll::setup_wag4 с аргументами par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 201–204

```
203 Вызывает detail::moll::setup_wag4(par, this->m_proj_parm)
```

<a id="sym-1655579"></a>

## boost::geometry::projections::wag5_spheroid::wag5_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/moll.hpp, строка 223 · function

```
boost::geometry::projections::wag5_spheroid::wag5_spheroid(Params const &,Parameters & par)
```

Передаёт управление detail::moll::setup_wag5 с аргументами par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 223–226

```
225 Вызывает detail::moll::setup_wag5(par, this->m_proj_parm)
```

<a id="sym-1655580"></a>

## boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/moll.hpp, строка 234 · function

```
boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI(srs::spar::proj_moll,moll_spheroid)
```

Границы Ctags · строки 234–248

```
245 Вызывает BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(moll, moll_entry)
246 Вызывает BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(wag4, wag4_entry)
247 Вызывает BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(wag5, wag5_entry)
```

<a id="sym-1655581"></a>

## boost::geometry::projections::detail::natearth::max_y

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/natearth.hpp, строка 88 · function

```
T boost::geometry::projections::detail::natearth::max_y()
```

AST · строки 88–88

```
88 Возвращает (0.8707 * 0.52 * detail::pi<T>())
```

<a id="sym-1655582"></a>

## boost::geometry::projections::detail::natearth::base_natearth_spheroid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/natearth.hpp, строка 98 · function

```
void boost::geometry::projections::detail::natearth::base_natearth_spheroid::fwd(Parameters const &,T const & lp_lon,T const & lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 98–106

```
100 Объявляет — T phi2, phi4;
102 Записывает в phi2 значение lp_lat * lp_lat
103 Записывает в phi4 значение phi2 * phi2
104 Записывает в xy_x значение lp_lon * (A0 + phi2 * (A1 + phi2 * (A2 + phi4 * phi2 * (A3 + phi2 * A4))))
105 Записывает в xy_y значение lp_lat * (B0 + phi2 * (B1 + phi4 * (B2 + B3 * phi2 + B4 * phi4)))
```

<a id="sym-1655583"></a>

## boost::geometry::projections::detail::natearth::base_natearth_spheroid::inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/natearth.hpp, строка 110 · function

```
void boost::geometry::projections::detail::natearth::base_natearth_spheroid::inv(Parameters const &,T const & xy_x,T xy_y,T & lp_lon,T & lp_lat) const
```

AST · строки 110–143

```
112 Объявляет — static const T max_y = natearth::max_y<T>();
114 Объявляет — T yc, tol, y2, y4, f, fder;
115 Объявляет — int i;
118 Если (xy_y > max_y)
119   Записывает в xy_y значение max_y
120 Иначе
120   Если (xy_y < -max_y)
121     Записывает в xy_y значение -max_y
125 Записывает в yc значение xy_y
126 Цикл — for (i = max_iter; i ; --i)
127   Записывает в y2 значение yc * yc
128   Записывает в y4 значение y2 * y2
129   Записывает в f значение (yc * (B0 + y2 * (B1 + y4 * (B2 + B3 * y2 + B4 * y4)))) - xy_y
130   Записывает в fder значение C0 + y2 * (C1 + y4 * (C2 + C3 * y2 + C4 * y4))
131   Обновляет yc операцией -= с tol = f / fder
132   Если (fabs(tol) < epsilon)
133     Выходит из ближайшего цикла или switch — break;
136 Если ( i == 0 )
137   Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_non_convergent) )
138 Записывает в lp_lat значение yc
141 Записывает в y2 значение yc * yc
142 Записывает в lp_lon значение xy_x / (A0 + y2 * (A1 + y2 * (A2 + y2 * y2 * y2 * (A3 + y2 * A4))))
```

<a id="sym-1655584"></a>

## boost::geometry::projections::detail::natearth::base_natearth_spheroid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/natearth.hpp, строка 145 · function

```
std::string boost::geometry::projections::detail::natearth::base_natearth_spheroid::get_name()
```

AST · строки 145–148

```
147 Возвращает "natearth_spheroid"
```

<a id="sym-1655585"></a>

## boost::geometry::projections::detail::natearth::setup_natearth

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/natearth.hpp, строка 154 · function

```
void boost::geometry::projections::detail::natearth::setup_natearth(Parameters & par)
```

Выполняет присваивание par.es из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 154–157

```
156 Записывает в par.es значение 0
```

<a id="sym-1655586"></a>

## boost::geometry::projections::natearth_spheroid::natearth_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/natearth.hpp, строка 178 · function

```
boost::geometry::projections::natearth_spheroid::natearth_spheroid(Params const &,Parameters & par)
```

Передаёт управление detail::natearth::setup_natearth с аргументами par. Сам вызов записан как отдельная инструкция.

AST · строки 178–181

```
180 Вызывает detail::natearth::setup_natearth(par)
```

<a id="sym-1655587"></a>

## boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/natearth.hpp, строка 189 · function

```
boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI(srs::spar::proj_natearth,natearth_spheroid)
```

Текст тела в диапазоне Ctags · строки 189–197

```
196 Строка реализации — BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(natearth, natearth_entry)
```

<a id="sym-1655588"></a>

## boost::geometry::projections::detail::nell::base_nell_spheroid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/nell.hpp, строка 66 · function

```
void boost::geometry::projections::detail::nell::base_nell_spheroid::fwd(Parameters const &,T const & lp_lon,T lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 66–82

```
68 Объявляет — T k, V;
69 Объявляет — int i;
71 Записывает в k значение 2. * sin(lp_lat)
72 Записывает в V значение lp_lat * lp_lat
73 Обновляет lp_lat операцией *= с 1.00371 + V * (-0.0935382 + V * -0.011412)
74 Цикл — for (i = max_iter; i ; --i)
75   Обновляет lp_lat операцией -= с V = (lp_lat + sin(lp_lat) - k) / (1. + cos(lp_lat))
77   Если (fabs(V) < loop_tol)
78     Выходит из ближайшего цикла или switch — break;
80 Записывает в xy_x значение 0.5 * lp_lon * (1. + cos(lp_lat))
81 Записывает в xy_y значение lp_lat
```

<a id="sym-1655589"></a>

## boost::geometry::projections::detail::nell::base_nell_spheroid::inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/nell.hpp, строка 86 · function

```
void boost::geometry::projections::detail::nell::base_nell_spheroid::inv(Parameters const &,T const & xy_x,T const & xy_y,T & lp_lon,T & lp_lat) const
```

AST · строки 86–90

```
88 Записывает в lp_lon значение 2. * xy_x / (1. + cos(xy_y))
89 Записывает в lp_lat значение aasin(0.5 * (xy_y + sin(xy_y)))
```

<a id="sym-1655590"></a>

## boost::geometry::projections::detail::nell::base_nell_spheroid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/nell.hpp, строка 92 · function

```
std::string boost::geometry::projections::detail::nell::base_nell_spheroid::get_name()
```

AST · строки 92–95

```
94 Возвращает "nell_spheroid"
```

<a id="sym-1655591"></a>

## boost::geometry::projections::detail::nell::setup_nell

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/nell.hpp, строка 101 · function

```
void boost::geometry::projections::detail::nell::setup_nell(Parameters & par)
```

Выполняет присваивание par.es из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 101–104

```
103 Записывает в par.es значение 0
```

<a id="sym-1655592"></a>

## boost::geometry::projections::nell_spheroid::nell_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/nell.hpp, строка 125 · function

```
boost::geometry::projections::nell_spheroid::nell_spheroid(Params const &,Parameters & par)
```

Передаёт управление detail::nell::setup_nell с аргументами par. Сам вызов записан как отдельная инструкция.

AST · строки 125–128

```
127 Вызывает detail::nell::setup_nell(par)
```

<a id="sym-1655593"></a>

## boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/nell.hpp, строка 136 · function

```
boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI(srs::spar::proj_nell,nell_spheroid)
```

Текст тела в диапазоне Ctags · строки 136–144

```
143 Строка реализации — BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(nell, nell_entry)
```

<a id="sym-1655594"></a>

## boost::geometry::projections::detail::nell_h::base_nell_h_spheroid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/nell_h.hpp, строка 67 · function

```
void boost::geometry::projections::detail::nell_h::base_nell_h_spheroid::fwd(Parameters const &,T const & lp_lon,T const & lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 67–71

```
69 Записывает в xy_x значение 0.5 * lp_lon * (1. + cos(lp_lat))
70 Записывает в xy_y значение 2.0 * (lp_lat - tan(0.5 *lp_lat))
```

<a id="sym-1655595"></a>

## boost::geometry::projections::detail::nell_h::base_nell_h_spheroid::inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/nell_h.hpp, строка 75 · function

```
void boost::geometry::projections::detail::nell_h::base_nell_h_spheroid::inv(Parameters const &,T const & xy_x,T const & xy_y,T & lp_lon,T & lp_lat) const
```

AST · строки 75–94

```
77 Объявляет — static const T half_pi = detail::half_pi<T>();
79 Объявляет — T V, c, p;
80 Объявляет — int i;
82 Записывает в p значение 0.5 * xy_y
83 Цикл — for (i = n_iter; i ; --i)
84   Записывает в c значение cos(0.5 * lp_lat)
85   Обновляет lp_lat операцией -= с V = (lp_lat - tan(lp_lat/2) - p)/(1. - 0.5/(c*c))
86   Если (fabs(V) < epsilon)
87     Выходит из ближайшего цикла или switch — break;
89 Если (!i)
90   Записывает в lp_lat значение p < 0. ? -half_pi : half_pi
91   Записывает в lp_lon значение 2. * xy_x
92 Иначе
93   Записывает в lp_lon значение 2. * xy_x / (1. + cos(lp_lat))
```

<a id="sym-1655596"></a>

## boost::geometry::projections::detail::nell_h::base_nell_h_spheroid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/nell_h.hpp, строка 96 · function

```
std::string boost::geometry::projections::detail::nell_h::base_nell_h_spheroid::get_name()
```

AST · строки 96–99

```
98 Возвращает "nell_h_spheroid"
```

<a id="sym-1655597"></a>

## boost::geometry::projections::detail::nell_h::setup_nell_h

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/nell_h.hpp, строка 105 · function

```
void boost::geometry::projections::detail::nell_h::setup_nell_h(Parameters & par)
```

AST · строки 105–108

```
107 Записывает в par.es значение 0.
```

<a id="sym-1655598"></a>

## boost::geometry::projections::nell_h_spheroid::nell_h_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/nell_h.hpp, строка 129 · function

```
boost::geometry::projections::nell_h_spheroid::nell_h_spheroid(Params const &,Parameters & par)
```

Передаёт управление detail::nell_h::setup_nell_h с аргументами par. Сам вызов записан как отдельная инструкция.

AST · строки 129–132

```
131 Вызывает detail::nell_h::setup_nell_h(par)
```

<a id="sym-1655599"></a>

## boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/nell_h.hpp, строка 140 · function

```
boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI(srs::spar::proj_nell_h,nell_h_spheroid)
```

Текст тела в диапазоне Ctags · строки 140–148

```
147 Строка реализации — BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(nell_h, nell_h_entry)
```

<a id="sym-1655600"></a>

## boost::geometry::projections::detail::nocol::base_nocol_spheroid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/nocol.hpp, строка 66 · function

```
void boost::geometry::projections::detail::nocol::base_nocol_spheroid::fwd(Parameters const &,T const & lp_lon,T const & lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 66–99

```
68 Объявляет — static const T half_pi = detail::half_pi<T>();
70 Если (fabs(lp_lon) < epsilon)
71   Записывает в xy_x значение 0
72   Записывает в xy_y значение lp_lat
73 Иначе
73   Если (fabs(lp_lat) < epsilon)
74     Записывает в xy_x значение lp_lon
75     Записывает в xy_y значение 0.
76   Иначе
76     Если (fabs(fabs(lp_lon) - half_pi) < epsilon)
77       Записывает в xy_x значение lp_lon * cos(lp_lat)
78       Записывает в xy_y значение half_pi * sin(lp_lat)
79     Иначе
79       Если (fabs(fabs(lp_lat) - half_pi) < epsilon)
80         Записывает в xy_x значение 0
81         Записывает в xy_y значение lp_lat
82       Иначе
83         Объявляет — T tb, c, d, m, n, r2, sp;
85         Записывает в tb значение half_pi / lp_lon - lp_lon / half_pi
86         Записывает в c значение lp_lat / half_pi
87         Записывает в d значение (1 - c * c)/((sp = sin(lp_lat)) - c)
88         Записывает в r2 значение tb / d
89         Обновляет r2 операцией *= с r2
90         Записывает в m значение (tb * sp / d - 0.5 * tb)/(1. + r2)
91         Записывает в n значение (sp / r2 + 0.5 * d)/(1. + 1./r2)
92         Записывает в xy_x значение cos(lp_lat)
93         Записывает в xy_x значение sqrt(m * m + xy_x * xy_x / (1. + r2))
94         Записывает в xy_x значение half_pi * ( m + (lp_lon < 0. ? -xy_x : xy_x))
95         Записывает в xy_y значение sqrt(n * n - (sp * sp / r2 + d * sp - 1.) / (1. + 1./r2))
97         Записывает в xy_y значение half_pi * ( n + (lp_lat < 0. ? xy_y : -xy_y ))
```

<a id="sym-1655601"></a>

## boost::geometry::projections::detail::nocol::base_nocol_spheroid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/nocol.hpp, строка 101 · function

```
std::string boost::geometry::projections::detail::nocol::base_nocol_spheroid::get_name()
```

AST · строки 101–104

```
103 Возвращает "nocol_spheroid"
```

<a id="sym-1655602"></a>

## boost::geometry::projections::detail::nocol::setup_nicol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/nocol.hpp, строка 110 · function

```
void boost::geometry::projections::detail::nocol::setup_nicol(Parameters & par)
```

AST · строки 110–113

```
112 Записывает в par.es значение 0.
```

<a id="sym-1655603"></a>

## boost::geometry::projections::nicol_spheroid::nicol_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/nocol.hpp, строка 135 · function

```
boost::geometry::projections::nicol_spheroid::nicol_spheroid(Params const &,Parameters & par)
```

Передаёт управление detail::nocol::setup_nicol с аргументами par. Сам вызов записан как отдельная инструкция.

AST · строки 135–138

```
137 Вызывает detail::nocol::setup_nicol(par)
```

<a id="sym-1655604"></a>

## boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_F

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/nocol.hpp, строка 146 · function

```
boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_F(srs::spar::proj_nicol,nicol_spheroid)
```

Текст тела в диапазоне Ctags · строки 146–154

```
153 Строка реализации — BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(nicol, nicol_entry)
```

<a id="sym-1655605"></a>

## boost::geometry::projections::detail::nsper::base_nsper_spheroid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/nsper.hpp, строка 98 · function

```
void boost::geometry::projections::detail::nsper::base_nsper_spheroid::fwd(Parameters const &,T const & lp_lon,T const & lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 98–147

```
100 Объявляет — T coslam, cosphi, sinphi;
102 Записывает в sinphi значение sin(lp_lat)
103 Записывает в cosphi значение cos(lp_lat)
104 Записывает в coslam значение cos(lp_lon)
105 Выбор ветви — switch (this->m_proj_parm.mode)
106   Ветка obliq
107     Записывает в xy_y значение this->m_proj_parm.sinph0 * sinphi + this->m_proj_parm.cosph0 * cosphi * coslam
108     Выходит из ближайшего цикла или switch — break;
109   Ветка equit
110     Записывает в xy_y значение cosphi * coslam
111     Выходит из ближайшего цикла или switch — break;
112   Ветка s_pole
113     Записывает в xy_y значение - sinphi
114     Выходит из ближайшего цикла или switch — break;
115   Ветка n_pole
116     Записывает в xy_y значение sinphi
117     Выходит из ближайшего цикла или switch — break;
119 Если (xy_y < this->m_proj_parm.rp)
120   Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_tolerance_condition) )
122 Записывает в xy_y значение this->m_proj_parm.pn1 / (this->m_proj_parm.p - xy_y)
123 Записывает в xy_x значение xy_y * cosphi * sin(lp_lon)
124 Выбор ветви — switch (this->m_proj_parm.mode)
125   Ветка obliq
126     Обновляет xy_y операцией *= с (this->m_proj_parm.cosph0 * sinphi - this->m_proj_parm.sinph0 * cosphi * coslam)
128     Выходит из ближайшего цикла или switch — break;
129   Ветка equit
130     Обновляет xy_y операцией *= с sinphi
131     Выходит из ближайшего цикла или switch — break;
132   Ветка n_pole
133     Записывает в coslam значение - coslam
134     Операция — BOOST_FALLTHROUGH
135   Ветка s_pole
136     Обновляет xy_y операцией *= с cosphi * coslam
137     Выходит из ближайшего цикла или switch — break;
139 Если (this->m_proj_parm.tilt)
140   Объявляет — T yt, ba;
142   Записывает в yt значение xy_y * this->m_proj_parm.cg + xy_x * this->m_proj_parm.sg
143   Записывает в ba значение 1. / (yt * this->m_proj_parm.sw * this->m_proj_parm.h + this->m_proj_parm.cw)
144   Записывает в xy_x значение (xy_x * this->m_proj_parm.cg - xy_y * this->m_proj_parm.sg) * this->m_proj_parm.cw * ba
145   Записывает в xy_y значение yt * ba
```

<a id="sym-1655606"></a>

## boost::geometry::projections::detail::nsper::base_nsper_spheroid::inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/nsper.hpp, строка 151 · function

```
void boost::geometry::projections::detail::nsper::base_nsper_spheroid::inv(Parameters const & par,T xy_x,T xy_y,T & lp_lon,T & lp_lat) const
```

AST · строки 151–195

```
153 Объявляет — T rh, cosz, sinz;
155 Если (this->m_proj_parm.tilt)
156   Объявляет — T bm, bq, yt;
158   Записывает в yt значение 1./(this->m_proj_parm.pn1 - xy_y * this->m_proj_parm.sw)
159   Записывает в bm значение this->m_proj_parm.pn1 * xy_x * yt
160   Записывает в bq значение this->m_proj_parm.pn1 * xy_y * this->m_proj_parm.cw * yt
161   Записывает в xy_x значение bm * this->m_proj_parm.cg + bq * this->m_proj_parm.sg
162   Записывает в xy_y значение bq * this->m_proj_parm.cg - bm * this->m_proj_parm.sg
164 Записывает в rh значение boost::math::hypot(xy_x, xy_y)
165 Если ((sinz = 1. - rh * rh * this->m_proj_parm.pfact) < 0.)
166   Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_tolerance_condition) )
168 Записывает в sinz значение (this->m_proj_parm.p - sqrt(sinz)) / (this->m_proj_parm.pn1 / rh + rh / this->m_proj_parm.pn1)
169 Записывает в cosz значение sqrt(1. - sinz * sinz)
170 Если (fabs(rh) <= epsilon10)
171   Записывает в lp_lon значение 0.
172   Записывает в lp_lat значение par.phi0
173 Иначе
174   Выбор ветви — switch (this->m_proj_parm.mode)
175     Ветка obliq
176       Записывает в lp_lat значение asin(cosz * this->m_proj_parm.sinph0 + xy_y * sinz * this->m_proj_parm.cosph0 / rh)
177       Записывает в xy_y значение (cosz - this->m_proj_parm.sinph0 * sin(lp_lat)) * rh
178       Обновляет xy_x операцией *= с sinz * this->m_proj_parm.cosph0
179       Выходит из ближайшего цикла или switch — break;
180     Ветка equit
181       Записывает в lp_lat значение asin(xy_y * sinz / rh)
182       Записывает в xy_y значение cosz * rh
183       Обновляет xy_x операцией *= с sinz
184       Выходит из ближайшего цикла или switch — break;
185     Ветка n_pole
186       Записывает в lp_lat значение asin(cosz)
187       Записывает в xy_y значение -xy_y
188       Выходит из ближайшего цикла или switch — break;
189     Ветка s_pole
190       Записывает в lp_lat значение - asin(cosz)
191       Выходит из ближайшего цикла или switch — break;
193   Записывает в lp_lon значение atan2(xy_x, xy_y)
```

<a id="sym-1655607"></a>

## boost::geometry::projections::detail::nsper::base_nsper_spheroid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/nsper.hpp, строка 197 · function

```
std::string boost::geometry::projections::detail::nsper::base_nsper_spheroid::get_name()
```

AST · строки 197–200

```
199 Возвращает "nsper_spheroid"
```

<a id="sym-1655608"></a>

## boost::geometry::projections::detail::nsper::setup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/nsper.hpp, строка 205 · function

```
void boost::geometry::projections::detail::nsper::setup(Params const & params,Parameters & par,par_nsper<T> & proj_parm)
```

AST · строки 205–226

```
207 Записывает в proj_parm.height значение pj_get_param_f<T, srs::spar::h>(params, "h", srs::dpar::h)
208 Если (proj_parm.height <= 0.)
209   Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_h_less_than_zero) )
211 Если (fabs(fabs(par.phi0) - geometry::math::half_pi<T>()) < epsilon10)
212   Записывает в proj_parm.mode значение par.phi0 < 0. ? s_pole : n_pole
213 Иначе
213   Если (fabs(par.phi0) < epsilon10)
214     Записывает в proj_parm.mode значение equit
215   Иначе
216     Записывает в proj_parm.mode значение obliq
217     Записывает в proj_parm.sinph0 значение sin(par.phi0)
218     Записывает в proj_parm.cosph0 значение cos(par.phi0)
220 Записывает в proj_parm.pn1 значение proj_parm.height / par.a
221 Записывает в proj_parm.p значение 1. + proj_parm.pn1
222 Записывает в proj_parm.rp значение 1. / proj_parm.p
223 Записывает в proj_parm.h значение 1. / proj_parm.pn1
224 Записывает в proj_parm.pfact значение (proj_parm.p + 1.) * proj_parm.h
225 Записывает в par.es значение 0.
```

<a id="sym-1655609"></a>

## boost::geometry::projections::detail::nsper::setup_nsper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/nsper.hpp, строка 231 · function

```
void boost::geometry::projections::detail::nsper::setup_nsper(Params const & params,Parameters & par,par_nsper<T> & proj_parm)
```

AST · строки 231–236

```
233 Записывает в proj_parm.tilt значение false
235 Вызывает setup(params, par, proj_parm)
```

<a id="sym-1655610"></a>

## boost::geometry::projections::detail::nsper::setup_tpers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/nsper.hpp, строка 240 · function

```
void boost::geometry::projections::detail::nsper::setup_tpers(Params const & params,Parameters & par,par_nsper<T> & proj_parm)
```

AST · строки 240–249

```
242 Объявляет — T const omega = pj_get_param_r<T, srs::spar::tilt>(params, "tilt", srs::dpar::tilt);
243 Объявляет — T const gamma = pj_get_param_r<T, srs::spar::azi>(params, "azi", srs::dpar::azi);
244 Записывает в proj_parm.tilt значение true
245 Записывает в proj_parm.cg значение cos(gamma)
245 Записывает в proj_parm.sg значение sin(gamma)
246 Записывает в proj_parm.cw значение cos(omega)
246 Записывает в proj_parm.sw значение sin(omega)
248 Вызывает setup(params, par, proj_parm)
```

<a id="sym-1655611"></a>

## boost::geometry::projections::nsper_spheroid::nsper_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/nsper.hpp, строка 272 · function

```
boost::geometry::projections::nsper_spheroid::nsper_spheroid(Params const & params,Parameters & par)
```

Передаёт управление detail::nsper::setup_nsper с аргументами params, par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 272–275

```
274 Вызывает detail::nsper::setup_nsper(params, par, this->m_proj_parm)
```

<a id="sym-1655612"></a>

## boost::geometry::projections::tpers_spheroid::tpers_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/nsper.hpp, строка 298 · function

```
boost::geometry::projections::tpers_spheroid::tpers_spheroid(Params const & params,Parameters & par)
```

Передаёт управление detail::nsper::setup_tpers с аргументами params, par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 298–301

```
300 Вызывает detail::nsper::setup_tpers(params, par, this->m_proj_parm)
```

<a id="sym-1655613"></a>

## boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_F

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/nsper.hpp, строка 309 · function

```
boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_F(srs::spar::proj_nsper,nsper_spheroid)
```

Текст тела в диапазоне Ctags · строки 309–320

```
318 Строка реализации — BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(nsper, nsper_entry)
319 Строка реализации — BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(tpers, tpers_entry)
```

<a id="sym-1655614"></a>

## boost::geometry::projections::detail::nzmg::sec5_to_rad

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/nzmg.hpp, строка 71 · function

```
T boost::geometry::projections::detail::nzmg::sec5_to_rad()
```

AST · строки 71–71

```
71 Возвращает 0.4848136811095359935899141023
```

<a id="sym-1655615"></a>

## boost::geometry::projections::detail::nzmg::rad_to_sec5

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/nzmg.hpp, строка 73 · function

```
T boost::geometry::projections::detail::nzmg::rad_to_sec5()
```

AST · строки 73–73

```
73 Возвращает 2.062648062470963551564733573
```

<a id="sym-1655616"></a>

## boost::geometry::projections::detail::nzmg::bf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/nzmg.hpp, строка 76 · function

```
const pj_complex<T> * boost::geometry::projections::detail::nzmg::bf()
```

AST · строки 76–87

```
78 Объявляет — static const pj_complex<T> result[] = { {.7557853228, 0.0}, {.249204646, .003371507}, {-.001541739, .041058560}, {-.10162907, .01727609}, {-.26623489, -.36249218}, {-.6870983, -1.1651967} };
86 Возвращает result
```

<a id="sym-1655617"></a>

## boost::geometry::projections::detail::nzmg::tphi

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/nzmg.hpp, строка 90 · function

```
const T * boost::geometry::projections::detail::nzmg::tphi()
```

AST · строки 90–96

```
92 Объявляет — static const T result[] = { 1.5627014243, .5185406398, -.03333098, -.1052906, -.0368594, .007317, .01220, .00394, -.0013 };
95 Возвращает result
```

<a id="sym-1655618"></a>

## boost::geometry::projections::detail::nzmg::tpsi

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/nzmg.hpp, строка 98 · function

```
const T * boost::geometry::projections::detail::nzmg::tpsi()
```

AST · строки 98–103

```
100 Объявляет — static const T result[] = { .6399175073, -.1358797613, .063294409, -.02526853, .0117879, -.0055161, .0026906, -.001333, .00067, -.00034 };
102 Возвращает result
```

<a id="sym-1655619"></a>

## boost::geometry::projections::detail::nzmg::base_nzmg_ellipsoid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/nzmg.hpp, строка 110 · function

```
void boost::geometry::projections::detail::nzmg::base_nzmg_ellipsoid::fwd(Parameters const & par,T const & lp_lon,T lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 110–126

```
112 Объявляет — static const T rad_to_sec5 = nzmg::rad_to_sec5<T>();
114 Объявляет — pj_complex<T> p;
115 Объявляет — const T * C;
116 Объявляет — int i;
118 Записывает в lp_lat значение (lp_lat - par.phi0) * rad_to_sec5
119 Цикл — for (p.r = *(C = tpsi<T>() + (i = Ntpsi)); i ; --i)
120   Записывает в p.r значение *--C + lp_lat * p.r
121 Обновляет p.r операцией *= с lp_lat
122 Записывает в p.i значение lp_lon
123 Записывает в p значение pj_zpoly1(p, bf<T>(), Nbf)
124 Записывает в xy_x значение p.i
125 Записывает в xy_y значение p.r
```

<a id="sym-1655620"></a>

## boost::geometry::projections::detail::nzmg::base_nzmg_ellipsoid::inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/nzmg.hpp, строка 130 · function

```
void boost::geometry::projections::detail::nzmg::base_nzmg_ellipsoid::inv(Parameters const & par,T const & xy_x,T const & xy_y,T & lp_lon,T & lp_lat) const
```

AST · строки 130–158

```
132 Объявляет — static const T sec5_to_rad = nzmg::sec5_to_rad<T>();
134 Объявляет — int nn, i;
135 Объявляет — pj_complex<T> p, f, fp, dp;
136 Объявляет — T den;
137 Объявляет — const T* C;
139 Записывает в p.r значение xy_y
140 Записывает в p.i значение xy_x
141 Цикл — for (nn = 20; nn ;--nn)
142   Записывает в f значение pj_zpolyd1(p, bf<T>(), Nbf, &fp)
143   Обновляет f.r операцией -= с xy_y
144   Обновляет f.i операцией -= с xy_x
145   Записывает в den значение fp.r * fp.r + fp.i * fp.i
146   Обновляет p.r операцией += с dp.r = -(f.r * fp.r + f.i * fp.i) / den
147   Обновляет p.i операцией += с dp.i = -(f.i * fp.r - f.r * fp.i) / den
148   Если ((fabs(dp.r) + fabs(dp.i)) <= epsilon)
149     Выходит из ближайшего цикла или switch — break;
151 Если (nn)
152   Записывает в lp_lon значение p.i
153   Цикл — for (lp_lat = *(C = tphi<T>() + (i = Ntphi)); i ; --i)
154     Записывает в lp_lat значение *--C + p.r * lp_lat
155   Записывает в lp_lat значение par.phi0 + p.r * lp_lat * sec5_to_rad
156 Иначе
157   Записывает в lp_lon значение lp_lat = HUGE_VAL
```

<a id="sym-1655621"></a>

## boost::geometry::projections::detail::nzmg::base_nzmg_ellipsoid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/nzmg.hpp, строка 160 · function

```
std::string boost::geometry::projections::detail::nzmg::base_nzmg_ellipsoid::get_name()
```

AST · строки 160–163

```
162 Возвращает "nzmg_ellipsoid"
```

<a id="sym-1655622"></a>

## boost::geometry::projections::detail::nzmg::setup_nzmg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/nzmg.hpp, строка 169 · function

```
void boost::geometry::projections::detail::nzmg::setup_nzmg(Parameters & par)
```

AST · строки 169–181

```
171 Операция — typedef typename Parameters::type calc_t;
172 Объявляет — static const calc_t d2r = geometry::math::d2r<calc_t>();
175 Записывает в par.a значение 6378388.0
176 Записывает в par.ra значение 1. / par.a
177 Записывает в par.lam0 значение 173. * d2r
178 Записывает в par.phi0 значение -41. * d2r
179 Записывает в par.x0 значение 2510000.
180 Записывает в par.y0 значение 6023150.
```

<a id="sym-1655623"></a>

## boost::geometry::projections::nzmg_ellipsoid::nzmg_ellipsoid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/nzmg.hpp, строка 201 · function

```
boost::geometry::projections::nzmg_ellipsoid::nzmg_ellipsoid(Params const &,Parameters & par)
```

Передаёт управление detail::nzmg::setup_nzmg с аргументами par. Сам вызов записан как отдельная инструкция.

AST · строки 201–204

```
203 Вызывает detail::nzmg::setup_nzmg(par)
```

<a id="sym-1655624"></a>

## boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/nzmg.hpp, строка 212 · function

```
boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI(srs::spar::proj_nzmg,nzmg_ellipsoid)
```

Текст тела в диапазоне Ctags · строки 212–220

```
219 Строка реализации — BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(nzmg, nzmg_entry)
```

<a id="sym-1655625"></a>

## boost::geometry::projections::detail::create_new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/ob_tran.hpp, строка 68 · prototype

```
detail::dynamic_wrapper_b<T,projections::parameters<T>> * boost::geometry::projections::detail::create_new(srs::detail::proj4_parameters const & params,projections::parameters<T> const & parameters)
```

[Разбор связанной реализации](symbols-1655.md#sym-1654719)

<a id="sym-1655626"></a>

## boost::geometry::projections::detail::create_new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/ob_tran.hpp, строка 73 · prototype

```
detail::dynamic_wrapper_b<T,projections::parameters<T>> * boost::geometry::projections::detail::create_new(srs::dpar::parameters<T> const & params,projections::parameters<T> const & parameters)
```

[Разбор связанной реализации](symbols-1655.md#sym-1654720)

<a id="sym-1655627"></a>

## boost::geometry::projections::detail::ob_tran::o_proj_parameters

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/ob_tran.hpp, строка 84 · function

```
Parameters boost::geometry::projections::detail::ob_tran::o_proj_parameters(srs::detail::proj4_parameters const & params,Parameters const & par)
```

AST · строки 84–105

```
88 Объявляет — Parameters pj = par;
91 Записывает в pj.id значение pj_get_param_s(params, "o_proj")
92 Если (pj.id.is_unknown())
93   Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_no_rotation_proj) )
96 Если ( pj.id.name == "ob_tran")
97   Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_failed_to_find_proj) )
104 Возвращает pj
```

<a id="sym-1655628"></a>

## boost::geometry::projections::detail::ob_tran::o_proj_parameters

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/ob_tran.hpp, строка 108 · function

```
Parameters boost::geometry::projections::detail::ob_tran::o_proj_parameters(srs::dpar::parameters<T> const & params,Parameters const & par)
```

AST · строки 108–132

```
112 Объявляет — Parameters pj = par;
115 Объявляет — typename srs::dpar::parameters<T>::const_iterator it = pj_param_find(params, srs::dpar::o_proj);
117 Если (it != params.end())
118   Записывает в pj.id значение static_cast<srs::dpar::value_proj>(it->template get_value<int>())
119 Иначе
120   Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_no_rotation_proj) )
123 Если ( pj.id.id == srs::dpar::proj_ob_tran)
124   Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_failed_to_find_proj) )
131 Возвращает pj
```

<a id="sym-1655629"></a>

## boost::geometry::projections::detail::ob_tran::o_proj_parameters

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/ob_tran.hpp, строка 135 · function

```
Parameters boost::geometry::projections::detail::ob_tran::o_proj_parameters(srs::spar::parameters<Ps...> const &,Parameters const & par)
```

AST · строки 135–174

```
139 Объявляет — Parameters pj = par;
142 Операция — typedef srs::spar::parameters<Ps...> params_type;
143 Операция — typedef typename geometry::tuples::find_if < params_type, srs::spar::detail::is_param_t<srs::spar::o_proj>::pred >::type o_proj_type;
149 Объявляет — static const bool is_found = geometry::tuples::is_found<o_proj_type>::value;
150 Вызывает BOOST_GEOMETRY_STATIC_ASSERT((is_found), "Rotation projection not specified.", params_type)
154 Операция — typedef typename o_proj_type::type proj_type;
155 Объявляет — static const bool is_specialized = srs::spar::detail::proj_traits<proj_type>::is_specialized;
156 Вызывает BOOST_GEOMETRY_STATIC_ASSERT((is_specialized), "Rotation projection not specified.", params_type)
160 Записывает в pj.id значение srs::spar::detail::proj_traits<proj_type>::id
163 Объявляет — static const bool is_non_resursive = ! std::is_same<proj_type, srs::spar::proj_ob_tran>::value;
164 Вызывает BOOST_GEOMETRY_STATIC_ASSERT((is_non_resursive), "o_proj parameter can not be set to ob_tran projection.", params_type)
173 Возвращает pj
```

<a id="sym-1655630"></a>

## boost::geometry::projections::detail::ob_tran::par_ob_tran::par_ob_tran

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/ob_tran.hpp, строка 185 · function

```
boost::geometry::projections::detail::ob_tran::par_ob_tran::par_ob_tran(Params const & params,Parameters const & par)
```

AST · строки 185–190

```
186 Инициализирует — : link(projections::detail::create_new(params, o_proj_parameters(params, par)))
188 Если (! link.get())
189   Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_unknown_projection_id) )
```

<a id="sym-1655631"></a>

## boost::geometry::projections::detail::ob_tran::par_ob_tran::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/ob_tran.hpp, строка 192 · function

```
void boost::geometry::projections::detail::ob_tran::par_ob_tran::fwd(T const & lp_lon,T const & lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 192–195

```
194 Вызывает link->fwd(link->params(), lp_lon, lp_lat, xy_x, xy_y)
```

<a id="sym-1655632"></a>

## boost::geometry::projections::detail::ob_tran::par_ob_tran::inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/ob_tran.hpp, строка 197 · function

```
void boost::geometry::projections::detail::ob_tran::par_ob_tran::inv(T const & xy_x,T const & xy_y,T & lp_lon,T & lp_lat) const
```

AST · строки 197–200

```
199 Вызывает link->inv(link->params(), xy_x, xy_y, lp_lon, lp_lat)
```

<a id="sym-1655633"></a>

## boost::geometry::projections::detail::ob_tran::par_ob_tran_static::par_ob_tran_static

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/ob_tran.hpp, строка 234 · function

```
boost::geometry::projections::detail::ob_tran::par_ob_tran_static::par_ob_tran_static(StaticParameters const & params,Parameters const & par)
```

AST · строки 234–236

```
235 Инициализирует — : link(params, o_proj_parameters(params, par))
236 Пустое тело функции.
```

<a id="sym-1655634"></a>

## boost::geometry::projections::detail::ob_tran::par_ob_tran_static::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/ob_tran.hpp, строка 238 · function

```
void boost::geometry::projections::detail::ob_tran::par_ob_tran_static::fwd(T const & lp_lon,T const & lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 238–241

```
240 Вызывает link.fwd(link.params(), lp_lon, lp_lat, xy_x, xy_y)
```

<a id="sym-1655635"></a>

## boost::geometry::projections::detail::ob_tran::par_ob_tran_static::inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/ob_tran.hpp, строка 243 · function

```
void boost::geometry::projections::detail::ob_tran::par_ob_tran_static::inv(T const & xy_x,T const & xy_y,T & lp_lon,T & lp_lat) const
```

AST · строки 243–246

```
245 Вызывает link.inv(link.params(), xy_x, xy_y, lp_lon, lp_lat)
```

<a id="sym-1655636"></a>

## boost::geometry::projections::detail::ob_tran::o_forward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/ob_tran.hpp, строка 255 · function

```
void boost::geometry::projections::detail::ob_tran::o_forward(T lp_lon,T lp_lat,T & xy_x,T & xy_y,Par const & proj_parm)
```

AST · строки 255–267

```
257 Объявляет — T coslam, sinphi, cosphi;
259 Записывает в coslam значение cos(lp_lon)
260 Записывает в sinphi значение sin(lp_lat)
261 Записывает в cosphi значение cos(lp_lat)
262 Записывает в lp_lon значение adjlon(aatan2(cosphi * sin(lp_lon), proj_parm.sphip * cosphi * coslam + proj_parm.cphip * sinphi) + proj_parm.lamp)
264 Записывает в lp_lat значение aasin(proj_parm.sphip * sinphi - proj_parm.cphip * cosphi * coslam)
266 Вызывает proj_parm.fwd(lp_lon, lp_lat, xy_x, xy_y)
```

<a id="sym-1655637"></a>

## boost::geometry::projections::detail::ob_tran::o_inverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/ob_tran.hpp, строка 270 · function

```
void boost::geometry::projections::detail::ob_tran::o_inverse(T const & xy_x,T const & xy_y,T & lp_lon,T & lp_lat,Par const & proj_parm)
```

AST · строки 270–283

```
272 Объявляет — T coslam, sinphi, cosphi;
274 Вызывает proj_parm.inv(xy_x, xy_y, lp_lon, lp_lat)
275 Если (lp_lon != HUGE_VAL)
276   Записывает в coslam значение cos(lp_lon -= proj_parm.lamp)
277   Записывает в sinphi значение sin(lp_lat)
278   Записывает в cosphi значение cos(lp_lat)
279   Записывает в lp_lat значение aasin(proj_parm.sphip * sinphi + proj_parm.cphip * cosphi * coslam)
280   Записывает в lp_lon значение aatan2(cosphi * sin(lp_lon), proj_parm.sphip * cosphi * coslam - proj_parm.cphip * sinphi)
```

<a id="sym-1655638"></a>

## boost::geometry::projections::detail::ob_tran::t_forward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/ob_tran.hpp, строка 286 · function

```
void boost::geometry::projections::detail::ob_tran::t_forward(T lp_lon,T lp_lat,T & xy_x,T & xy_y,Par const & proj_parm)
```

AST · строки 286–296

```
288 Объявляет — T cosphi, coslam;
290 Записывает в cosphi значение cos(lp_lat)
291 Записывает в coslam значение cos(lp_lon)
292 Записывает в lp_lon значение adjlon(aatan2(cosphi * sin(lp_lon), sin(lp_lat)) + proj_parm.lamp)
293 Записывает в lp_lat значение aasin(- cosphi * coslam)
295 Вызывает proj_parm.fwd(lp_lon, lp_lat, xy_x, xy_y)
```

<a id="sym-1655639"></a>

## boost::geometry::projections::detail::ob_tran::t_inverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/ob_tran.hpp, строка 299 · function

```
void boost::geometry::projections::detail::ob_tran::t_inverse(T const & xy_x,T const & xy_y,T & lp_lon,T & lp_lat,Par const & proj_parm)
```

AST · строки 299–310

```
301 Объявляет — T cosphi, t;
303 Вызывает proj_parm.inv(xy_x, xy_y, lp_lon, lp_lat)
304 Если (lp_lon != HUGE_VAL)
305   Записывает в cosphi значение cos(lp_lat)
306   Записывает в t значение lp_lon - proj_parm.lamp
307   Записывает в lp_lon значение aatan2(cosphi * sin(t), - sin(lp_lat))
308   Записывает в lp_lat значение aasin(cosphi * cos(t))
```

<a id="sym-1655640"></a>

## boost::geometry::projections::detail::ob_tran::setup_ob_tran

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/ob_tran.hpp, строка 314 · function

```
T boost::geometry::projections::detail::ob_tran::setup_ob_tran(Params const & params,Parameters &,ProjParameters & proj_parm)
```

AST · строки 314–372

```
316 Объявляет — static const T half_pi = detail::half_pi<T>();
318 Объявляет — T phip, alpha;
325 Если (pj_param_r<srs::spar::o_alpha>(params, "o_alpha", srs::dpar::o_alpha, alpha))
326   Объявляет — T lamc, phic;
328   Записывает в lamc значение pj_get_param_r<T, srs::spar::o_lon_c>(params, "o_lon_c", srs::dpar::o_lon_c)
329   Записывает в phic значение pj_get_param_r<T, srs::spar::o_lon_c>(params, "o_lat_c", srs::dpar::o_lat_c)
332   Если (fabs(fabs(phic) - half_pi) <= tolerance)
333     Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_lat_0_or_alpha_eq_90) )
335   Записывает в proj_parm.lamp значение lamc + aatan2(-cos(alpha), -sin(alpha) * sin(phic))
336   Записывает в phip значение aasin(cos(phic) * sin(alpha))
337 Иначе
337   Если (pj_param_r<srs::spar::o_lat_p>(params, "o_lat_p", srs::dpar::o_lat_p, phip))
338     Записывает в proj_parm.lamp значение pj_get_param_r<T, srs::spar::o_lon_p>(params, "o_lon_p", srs::dpar::o_lon_p)
340   Иначе
341     Объявляет — T lam1, lam2, phi1, phi2, con;
343     Записывает в lam1 значение pj_get_param_r<T, srs::spar::o_lon_1>(params, "o_lon_1", srs::dpar::o_lon_1)
344     Записывает в phi1 значение pj_get_param_r<T, srs::spar::o_lat_1>(params, "o_lat_1", srs::dpar::o_lat_1)
345     Записывает в lam2 значение pj_get_param_r<T, srs::spar::o_lon_2>(params, "o_lon_2", srs::dpar::o_lon_2)
346     Записывает в phi2 значение pj_get_param_r<T, srs::spar::o_lat_2>(params, "o_lat_2", srs::dpar::o_lat_2)
347     Если (fabs(phi1 - phi2) <= tolerance || (con = fabs(phi1)) <= tolerance || fabs(con - half_pi) <= tolerance || fabs(fabs(phi2) - half_pi) <= tolerance)
349       Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_lat_1_or_2_zero_or_90) )
351     Записывает в proj_parm.lamp значение atan2(cos(phi1) * sin(phi2) * cos(lam1) - sin(phi1) * cos(phi2) * cos(lam2), sin(phi1) * cos(phi2) * sin(lam2) - cos(phi1) * sin(phi2) * sin(lam1))
355     Записывает в phip значение atan(-cos(proj_parm.lamp - lam1) / tan(phi1))
358 Если (fabs(phip) > tolerance)
359   Записывает в proj_parm.cphip значение cos(phip)
360   Записывает в proj_parm.sphip значение sin(phip)
361 Иначе
371 Возвращает phip
```

<a id="sym-1655641"></a>

## boost::geometry::projections::detail::ob_tran::base_ob_tran_oblique::base_ob_tran_oblique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/ob_tran.hpp, строка 379 · function

```
boost::geometry::projections::detail::ob_tran::base_ob_tran_oblique::base_ob_tran_oblique(par_ob_tran<T,Parameters> const & proj_parm)
```

AST · строки 379–381

```
380 Инициализирует — : m_proj_parm(proj_parm)
381 Пустое тело функции.
```

<a id="sym-1655642"></a>

## boost::geometry::projections::detail::ob_tran::base_ob_tran_oblique::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/ob_tran.hpp, строка 385 · function

```
void boost::geometry::projections::detail::ob_tran::base_ob_tran_oblique::fwd(Parameters const &,T const & lp_lon,T const & lp_lat,T & xy_x,T & xy_y) const
```

Передаёт управление o_forward с аргументами lp_lon, lp_lat, xy_x, xy_y, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 385–389

```
388 Вызывает o_forward(lp_lon, lp_lat, xy_x, xy_y, this->m_proj_parm)
```

<a id="sym-1655643"></a>

## boost::geometry::projections::detail::ob_tran::base_ob_tran_oblique::inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/ob_tran.hpp, строка 393 · function

```
void boost::geometry::projections::detail::ob_tran::base_ob_tran_oblique::inv(Parameters const &,T const & xy_x,T const & xy_y,T & lp_lon,T & lp_lat) const
```

Передаёт управление o_inverse с аргументами xy_x, xy_y, lp_lon, lp_lat, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 393–397

```
396 Вызывает o_inverse(xy_x, xy_y, lp_lon, lp_lat, this->m_proj_parm)
```

<a id="sym-1655644"></a>

## boost::geometry::projections::detail::ob_tran::base_ob_tran_oblique::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/ob_tran.hpp, строка 399 · function

```
std::string boost::geometry::projections::detail::ob_tran::base_ob_tran_oblique::get_name()
```

AST · строки 399–402

```
401 Возвращает "ob_tran_oblique"
```

<a id="sym-1655645"></a>

## boost::geometry::projections::detail::ob_tran::base_ob_tran_transverse::base_ob_tran_transverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/ob_tran.hpp, строка 411 · function

```
boost::geometry::projections::detail::ob_tran::base_ob_tran_transverse::base_ob_tran_transverse(par_ob_tran<T,Parameters> const & proj_parm)
```

AST · строки 411–413

```
412 Инициализирует — : m_proj_parm(proj_parm)
413 Пустое тело функции.
```

<a id="sym-1655646"></a>

## boost::geometry::projections::detail::ob_tran::base_ob_tran_transverse::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/ob_tran.hpp, строка 417 · function

```
void boost::geometry::projections::detail::ob_tran::base_ob_tran_transverse::fwd(Parameters const &,T const & lp_lon,T const & lp_lat,T & xy_x,T & xy_y) const
```

Передаёт управление t_forward с аргументами lp_lon, lp_lat, xy_x, xy_y, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 417–421

```
420 Вызывает t_forward(lp_lon, lp_lat, xy_x, xy_y, this->m_proj_parm)
```

<a id="sym-1655647"></a>

## boost::geometry::projections::detail::ob_tran::base_ob_tran_transverse::inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/ob_tran.hpp, строка 425 · function

```
void boost::geometry::projections::detail::ob_tran::base_ob_tran_transverse::inv(Parameters const &,T const & xy_x,T const & xy_y,T & lp_lon,T & lp_lat) const
```

Передаёт управление t_inverse с аргументами xy_x, xy_y, lp_lon, lp_lat, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 425–429

```
428 Вызывает t_inverse(xy_x, xy_y, lp_lon, lp_lat, this->m_proj_parm)
```

<a id="sym-1655648"></a>

## boost::geometry::projections::detail::ob_tran::base_ob_tran_transverse::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/ob_tran.hpp, строка 431 · function

```
std::string boost::geometry::projections::detail::ob_tran::base_ob_tran_transverse::get_name()
```

AST · строки 431–434

```
433 Возвращает "ob_tran_transverse"
```

<a id="sym-1655649"></a>

## boost::geometry::projections::detail::ob_tran::base_ob_tran_static::base_ob_tran_static

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/ob_tran.hpp, строка 444 · function

```
boost::geometry::projections::detail::ob_tran::base_ob_tran_static::base_ob_tran_static(StaticParameters const & params,Parameters const & par)
```

AST · строки 444–446

```
445 Инициализирует — : m_proj_parm(params, par)
446 Пустое тело функции.
```

<a id="sym-1655650"></a>

## boost::geometry::projections::detail::ob_tran::base_ob_tran_static::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/ob_tran.hpp, строка 450 · function

```
void boost::geometry::projections::detail::ob_tran::base_ob_tran_static::fwd(Parameters const &,T const & lp_lon,T const & lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 450–458

```
453 Если (m_is_oblique)
454   Вызывает o_forward(lp_lon, lp_lat, xy_x, xy_y, this->m_proj_parm)
455 Иначе
456   Вызывает t_forward(lp_lon, lp_lat, xy_x, xy_y, this->m_proj_parm)
```

<a id="sym-1655651"></a>

## boost::geometry::projections::detail::ob_tran::base_ob_tran_static::inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/ob_tran.hpp, строка 462 · function

```
void boost::geometry::projections::detail::ob_tran::base_ob_tran_static::inv(Parameters const &,T const & xy_x,T const & xy_y,T & lp_lon,T & lp_lat) const
```

AST · строки 462–470

```
465 Если (m_is_oblique)
466   Вызывает o_inverse(xy_x, xy_y, lp_lon, lp_lat, this->m_proj_parm)
467 Иначе
468   Вызывает t_inverse(xy_x, xy_y, lp_lon, lp_lat, this->m_proj_parm)
```

<a id="sym-1655652"></a>

## boost::geometry::projections::detail::ob_tran::base_ob_tran_static::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/ob_tran.hpp, строка 472 · function

```
std::string boost::geometry::projections::detail::ob_tran::base_ob_tran_static::get_name()
```

AST · строки 472–475

```
474 Возвращает "ob_tran"
```

<a id="sym-1655653"></a>

## boost::geometry::projections::ob_tran_oblique::ob_tran_oblique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/ob_tran.hpp, строка 511 · function

```
boost::geometry::projections::ob_tran_oblique::ob_tran_oblique(Params const &,Parameters const &,detail::ob_tran::par_ob_tran<T,Parameters> const & proj_parm)
```

AST · строки 511–517

```
513 Инициализирует — : detail::ob_tran::base_ob_tran_oblique<T, Parameters>(proj_parm)
514 Пустое тело функции.
```

<a id="sym-1655654"></a>

## boost::geometry::projections::ob_tran_transverse::ob_tran_transverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/ob_tran.hpp, строка 549 · function

```
boost::geometry::projections::ob_tran_transverse::ob_tran_transverse(Params const &,Parameters const &,detail::ob_tran::par_ob_tran<T,Parameters> const & proj_parm)
```

AST · строки 549–555

```
551 Инициализирует — : detail::ob_tran::base_ob_tran_transverse<T, Parameters>(proj_parm)
552 Пустое тело функции.
```

<a id="sym-1655655"></a>

## boost::geometry::projections::ob_tran_static::ob_tran_static

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/ob_tran.hpp, строка 586 · function

```
boost::geometry::projections::ob_tran_static::ob_tran_static(StaticParameters const & params,Parameters const & par)
```

AST · строки 586–591

```
587 Инициализирует — : detail::ob_tran::base_ob_tran_static<StaticParameters, T, Parameters>(params, par)
589 Объявляет — T phip = detail::ob_tran::setup_ob_tran<T>(params, par, this->m_proj_parm);
590 Записывает в this->m_is_oblique значение fabs(phip) > detail::ob_tran::tolerance
```

<a id="sym-1655656"></a>

## boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_ENTRY_BEGIN

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/ob_tran.hpp, строка 611 · function

```
boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_ENTRY_BEGIN(ob_tran_entry)
```

AST · строки 611–621

```
613 Объявляет — Parameters parameters_copy = parameters;
614 Объявляет — detail::ob_tran::par_ob_tran<T, Parameters> proj_parm(params, parameters_copy);
615 Объявляет — T phip = detail::ob_tran::setup_ob_tran<T>(params, parameters_copy, proj_parm);
617 Если (fabs(phip) > detail::ob_tran::tolerance)
618   Возвращает new dynamic_wrapper_fi<ob_tran_oblique<T, Parameters>, T, Parameters>(params, parameters_copy, proj_parm)
619 Иначе
620   Возвращает new dynamic_wrapper_fi<ob_tran_transverse<T, Parameters>, T, Parameters>(params, parameters_copy, proj_parm)
```

<a id="sym-1655657"></a>

## boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_BEGIN

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/ob_tran.hpp, строка 624 · function

```
BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_ENTRY_END boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_BEGIN(ob_tran_init)
```

Текст тела в диапазоне Ctags · строки 624–627

```
626 Строка реализации — BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(ob_tran, ob_tran_entry)
```

<a id="sym-1655658"></a>

## boost::geometry::projections::detail::ocea::base_ocea_spheroid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/ocea.hpp, строка 77 · function

```
void boost::geometry::projections::detail::ocea::base_ocea_spheroid::fwd(Parameters const &,T const & lp_lon,T const & lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 77–90

```
79 Объявляет — static const T pi = detail::pi<T>();
81 Объявляет — T t;
83 Записывает в xy_y значение sin(lp_lon)
84 Записывает в t значение cos(lp_lon)
85 Записывает в xy_x значение atan((tan(lp_lat) * this->m_proj_parm.cosphi + this->m_proj_parm.sinphi * xy_y) / t)
86 Если (t < 0.)
87   Обновляет xy_x операцией += с pi
88 Обновляет xy_x операцией *= с this->m_proj_parm.rtk
89 Записывает в xy_y значение this->m_proj_parm.rok * (this->m_proj_parm.sinphi * sin(lp_lat) - this->m_proj_parm.cosphi * cos(lp_lat) * xy_y)
```

<a id="sym-1655659"></a>

## boost::geometry::projections::detail::ocea::base_ocea_spheroid::inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/ocea.hpp, строка 94 · function

```
void boost::geometry::projections::detail::ocea::base_ocea_spheroid::inv(Parameters const &,T xy_x,T xy_y,T & lp_lon,T & lp_lat) const
```

AST · строки 94–104

```
96 Объявляет — T t, s;
98 Обновляет xy_y операцией /= с this->m_proj_parm.rok
99 Обновляет xy_x операцией /= с this->m_proj_parm.rtk
100 Записывает в t значение sqrt(1. - xy_y * xy_y)
101 Записывает в lp_lat значение asin(xy_y * this->m_proj_parm.sinphi + t * this->m_proj_parm.cosphi * (s = sin(xy_x)))
102 Записывает в lp_lon значение atan2(t * this->m_proj_parm.sinphi * s - xy_y * this->m_proj_parm.cosphi, t * cos(xy_x))
```

<a id="sym-1655660"></a>

## boost::geometry::projections::detail::ocea::base_ocea_spheroid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/ocea.hpp, строка 106 · function

```
std::string boost::geometry::projections::detail::ocea::base_ocea_spheroid::get_name()
```

AST · строки 106–109

```
108 Возвращает "ocea_spheroid"
```

<a id="sym-1655661"></a>

## boost::geometry::projections::detail::ocea::setup_ocea

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/ocea.hpp, строка 115 · function

```
void boost::geometry::projections::detail::ocea::setup_ocea(Params const & params,Parameters & par,par_ocea<T> & proj_parm)
```

AST · строки 115–158

```
117 Объявляет — static const T half_pi = detail::half_pi<T>();
119 Объявляет — T phi_0=0.0, phi_1, phi_2, lam_1, lam_2, lonz, alpha;
121 Записывает в proj_parm.rok значение 1. / par.k0
122 Записывает в proj_parm.rtk значение par.k0
124 Если ( pj_param_r<srs::spar::alpha>(params, "alpha", srs::dpar::alpha, alpha))
127   Записывает в lonz значение pj_get_param_r<T, srs::spar::lonc>(params, "lonc", srs::dpar::lonc)
129   Записывает в proj_parm.singam значение atan(-cos(alpha)/(-sin(phi_0) * sin(alpha))) + lonz
131   Записывает в proj_parm.sinphi значение asin(cos(phi_0) * sin(alpha))
133 Иначе
135   Записывает в phi_1 значение pj_get_param_r<T, srs::spar::lat_1>(params, "lat_1", srs::dpar::lat_1)
136   Записывает в phi_2 значение pj_get_param_r<T, srs::spar::lat_2>(params, "lat_2", srs::dpar::lat_2)
137   Записывает в lam_1 значение pj_get_param_r<T, srs::spar::lon_1>(params, "lon_1", srs::dpar::lon_1)
138   Записывает в lam_2 значение pj_get_param_r<T, srs::spar::lon_2>(params, "lon_2", srs::dpar::lon_2)
140   Записывает в proj_parm.singam значение atan2(cos(phi_1) * sin(phi_2) * cos(lam_1) - sin(phi_1) * cos(phi_2) * cos(lam_2), sin(phi_1) * cos(phi_2) * sin(lam_2) - cos(phi_1) * sin(phi_2) * sin(lam_1) )
146   Если (lam_1 == -half_pi)
147     Записывает в proj_parm.singam значение -proj_parm.singam
150   Записывает в proj_parm.sinphi значение atan(-cos(proj_parm.singam - lam_1) / tan(phi_1))
152 Записывает в par.lam0 значение proj_parm.singam + half_pi
153 Записывает в proj_parm.cosphi значение cos(proj_parm.sinphi)
154 Записывает в proj_parm.sinphi значение sin(proj_parm.sinphi)
155 Записывает в proj_parm.cosgam значение cos(proj_parm.singam)
156 Записывает в proj_parm.singam значение sin(proj_parm.singam)
157 Записывает в par.es значение 0.
```

<a id="sym-1655662"></a>

## boost::geometry::projections::ocea_spheroid::ocea_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/ocea.hpp, строка 186 · function

```
boost::geometry::projections::ocea_spheroid::ocea_spheroid(Params const & params,Parameters & par)
```

Передаёт управление detail::ocea::setup_ocea с аргументами params, par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 186–189

```
188 Вызывает detail::ocea::setup_ocea(params, par, this->m_proj_parm)
```

<a id="sym-1655663"></a>

## boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/ocea.hpp, строка 197 · function

```
boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI(srs::spar::proj_ocea,ocea_spheroid)
```

Текст тела в диапазоне Ctags · строки 197–205

```
204 Строка реализации — BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(ocea, ocea_entry)
```

<a id="sym-1655664"></a>

## boost::geometry::projections::detail::oea::base_oea_spheroid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/oea.hpp, строка 76 · function

```
void boost::geometry::projections::detail::oea::base_oea_spheroid::fwd(Parameters const &,T const & lp_lon,T const & lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 76–89

```
78 Объявляет — T Az, M, N, cp, sp, cl, shz;
80 Записывает в cp значение cos(lp_lat)
81 Записывает в sp значение sin(lp_lat)
82 Записывает в cl значение cos(lp_lon)
83 Записывает в Az значение aatan2(cp * sin(lp_lon), this->m_proj_parm.cp0 * sp - this->m_proj_parm.sp0 * cp * cl) + this->m_proj_parm.theta
84 Записывает в shz значение sin(0.5 * aacos(this->m_proj_parm.sp0 * sp + this->m_proj_parm.cp0 * cp * cl))
85 Записывает в M значение aasin(shz * sin(Az))
86 Записывает в N значение aasin(shz * cos(Az) * cos(M) / cos(M * this->m_proj_parm.two_r_m))
87 Записывает в xy_y значение this->m_proj_parm.n * sin(N * this->m_proj_parm.two_r_n)
88 Записывает в xy_x значение this->m_proj_parm.m * sin(M * this->m_proj_parm.two_r_m) * cos(N) / cos(N * this->m_proj_parm.two_r_n)
```

<a id="sym-1655665"></a>

## boost::geometry::projections::detail::oea::base_oea_spheroid::inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/oea.hpp, строка 93 · function

```
void boost::geometry::projections::detail::oea::base_oea_spheroid::inv(Parameters const &,T const & xy_x,T const & xy_y,T & lp_lon,T & lp_lat) const
```

AST · строки 93–108

```
95 Объявляет — T N, M, xp, yp, z, Az, cz, sz, cAz;
97 Записывает в N значение this->m_proj_parm.hn * aasin(xy_y * this->m_proj_parm.rn)
98 Записывает в M значение this->m_proj_parm.hm * aasin(xy_x * this->m_proj_parm.rm * cos(N * this->m_proj_parm.two_r_n) / cos(N))
99 Записывает в xp значение 2. * sin(M)
100 Записывает в yp значение 2. * sin(N) * cos(M * this->m_proj_parm.two_r_m) / cos(M)
101 Записывает в cAz значение cos(Az = aatan2(xp, yp) - this->m_proj_parm.theta)
102 Записывает в z значение 2. * aasin(0.5 * boost::math::hypot(xp, yp))
103 Записывает в sz значение sin(z)
104 Записывает в cz значение cos(z)
105 Записывает в lp_lat значение aasin(this->m_proj_parm.sp0 * cz + this->m_proj_parm.cp0 * sz * cAz)
106 Записывает в lp_lon значение aatan2(sz * sin(Az), this->m_proj_parm.cp0 * cz - this->m_proj_parm.sp0 * sz * cAz)
```

<a id="sym-1655666"></a>

## boost::geometry::projections::detail::oea::base_oea_spheroid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/oea.hpp, строка 110 · function

```
std::string boost::geometry::projections::detail::oea::base_oea_spheroid::get_name()
```

AST · строки 110–113

```
112 Возвращает "oea_spheroid"
```

<a id="sym-1655667"></a>

## boost::geometry::projections::detail::oea::setup_oea

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/oea.hpp, строка 119 · function

```
void boost::geometry::projections::detail::oea::setup_oea(Params const & params,Parameters & par,par_oea<T> & proj_parm)
```

AST · строки 119–136

```
121 Если (((proj_parm.n = pj_get_param_f<T, srs::spar::n>(params, "n", srs::dpar::n)) <= 0.) || ((proj_parm.m = pj_get_param_f<T, srs::spar::m>(params, "m", srs::dpar::m)) <= 0.))
123   Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_invalid_m_or_n) )
124 Иначе
125   Записывает в proj_parm.theta значение pj_get_param_r<T, srs::spar::theta>(params, "theta", srs::dpar::theta)
126   Записывает в proj_parm.sp0 значение sin(par.phi0)
127   Записывает в proj_parm.cp0 значение cos(par.phi0)
128   Записывает в proj_parm.rn значение 1./ proj_parm.n
129   Записывает в proj_parm.rm значение 1./ proj_parm.m
130   Записывает в proj_parm.two_r_n значение 2. * proj_parm.rn
131   Записывает в proj_parm.two_r_m значение 2. * proj_parm.rm
132   Записывает в proj_parm.hm значение 0.5 * proj_parm.m
133   Записывает в proj_parm.hn значение 0.5 * proj_parm.n
134   Записывает в par.es значение 0.
```

<a id="sym-1655668"></a>

## boost::geometry::projections::oea_spheroid::oea_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/oea.hpp, строка 161 · function

```
boost::geometry::projections::oea_spheroid::oea_spheroid(Params const & params,Parameters & par)
```

Передаёт управление detail::oea::setup_oea с аргументами params, par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 161–164

```
163 Вызывает detail::oea::setup_oea(params, par, this->m_proj_parm)
```

<a id="sym-1655669"></a>

## boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/oea.hpp, строка 172 · function

```
boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI(srs::spar::proj_oea,oea_spheroid)
```

Текст тела в диапазоне Ctags · строки 172–180

```
179 Строка реализации — BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(oea, oea_entry)
```

<a id="sym-1655670"></a>

## boost::geometry::projections::detail::omerc::base_omerc_ellipsoid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/omerc.hpp, строка 82 · function

```
void boost::geometry::projections::detail::omerc::base_omerc_ellipsoid::fwd(Parameters const & par,T const & lp_lon,T const & lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 82–120

```
85 Объявляет — static const T half_pi = detail::half_pi<T>();
87 Объявляет — T s, t, U, V, W, temp, u, v;
89 Если (fabs(fabs(lp_lat) - half_pi) > epsilon)
90   Записывает в W значение this->m_proj_parm.E / math::pow(pj_tsfn(lp_lat, sin(lp_lat), par.e), this->m_proj_parm.B)
92   Записывает в temp значение 1. / W
93   Записывает в s значение .5 * (W - temp)
94   Записывает в t значение .5 * (W + temp)
95   Записывает в V значение sin(this->m_proj_parm.B * lp_lon)
96   Записывает в U значение (s * this->m_proj_parm.singam - V * this->m_proj_parm.cosgam) / t
97   Если (fabs(fabs(U) - 1.0) < epsilon)
98     Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_tolerance_condition) )
100   Записывает в v значение 0.5 * this->m_proj_parm.ArB * log((1. - U)/(1. + U))
101   Записывает в temp значение cos(this->m_proj_parm.B * lp_lon)
102   Если (fabs(temp) < tolerance)
103     Записывает в u значение this->m_proj_parm.A * lp_lon
104   Иначе
105     Записывает в u значение this->m_proj_parm.ArB * atan2((s * this->m_proj_parm.cosgam + V * this->m_proj_parm.singam), temp)
108 Иначе
109   Записывает в v значение lp_lat > 0 ? this->m_proj_parm.v_pole_n : this->m_proj_parm.v_pole_s
110   Записывает в u значение this->m_proj_parm.ArB * lp_lat
112 Если (this->m_proj_parm.no_rot)
113   Записывает в xy_x значение u
114   Записывает в xy_y значение v
115 Иначе
116   Обновляет u операцией -= с this->m_proj_parm.u_0
117   Записывает в xy_x значение v * this->m_proj_parm.cosrot + u * this->m_proj_parm.sinrot
118   Записывает в xy_y значение u * this->m_proj_parm.cosrot - v * this->m_proj_parm.sinrot
```

<a id="sym-1655671"></a>

## boost::geometry::projections::detail::omerc::base_omerc_ellipsoid::inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/omerc.hpp, строка 124 · function

```
void boost::geometry::projections::detail::omerc::base_omerc_ellipsoid::inv(Parameters const & par,T const & xy_x,T const & xy_y,T & lp_lon,T & lp_lat) const
```

AST · строки 124–156

```
127 Объявляет — static const T half_pi = detail::half_pi<T>();
129 Объявляет — T u, v, Qp, Sp, Tp, Vp, Up;
131 Если (this->m_proj_parm.no_rot)
132   Записывает в v значение xy_y
133   Записывает в u значение xy_x
134 Иначе
135   Записывает в v значение xy_x * this->m_proj_parm.cosrot - xy_y * this->m_proj_parm.sinrot
136   Записывает в u значение xy_y * this->m_proj_parm.cosrot + xy_x * this->m_proj_parm.sinrot + this->m_proj_parm.u_0
139 Записывает в Qp значение exp(- this->m_proj_parm.BrA * v)
140 Записывает в Sp значение .5 * (Qp - 1. / Qp)
141 Записывает в Tp значение .5 * (Qp + 1. / Qp)
142 Записывает в Vp значение sin(this->m_proj_parm.BrA * u)
143 Записывает в Up значение (Vp * this->m_proj_parm.cosgam + Sp * this->m_proj_parm.singam) / Tp
144 Если (fabs(fabs(Up) - 1.) < epsilon)
145   Записывает в lp_lon значение 0.
146   Записывает в lp_lat значение Up < 0. ? -half_pi : half_pi
147 Иначе
148   Записывает в lp_lat значение this->m_proj_parm.E / sqrt((1. + Up) / (1. - Up))
149   Если ((lp_lat = pj_phi2(math::pow(lp_lat, T(1) / this->m_proj_parm.B), par.e)) == HUGE_VAL)
151     Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_tolerance_condition) )
153   Записывает в lp_lon значение - this->m_proj_parm.rB * atan2((Sp * this->m_proj_parm.cosgam - Vp * this->m_proj_parm.singam), cos(this->m_proj_parm.BrA * u))
```

<a id="sym-1655672"></a>

## boost::geometry::projections::detail::omerc::base_omerc_ellipsoid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/omerc.hpp, строка 158 · function

```
std::string boost::geometry::projections::detail::omerc::base_omerc_ellipsoid::get_name()
```

AST · строки 158–161

```
160 Возвращает "omerc_ellipsoid"
```

<a id="sym-1655673"></a>

## boost::geometry::projections::detail::omerc::setup_omerc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/omerc.hpp, строка 167 · function

```
void boost::geometry::projections::detail::omerc::setup_omerc(Params const & params,Parameters & par,par_omerc<T> & proj_parm)
```

AST · строки 167–263

```
169 Объявляет — static const T fourth_pi = detail::fourth_pi<T>();
170 Объявляет — static const T half_pi = detail::half_pi<T>();
171 Объявляет — static const T pi = detail::pi<T>();
172 Объявляет — static const T two_pi = detail::two_pi<T>();
174 Объявляет — T con, com, cosph0, D, F, H, L, sinph0, p, J, gamma=0, gamma0, lamc=0, lam1=0, lam2=0, phi1=0, phi2=0, alpha_c=0;
176 Объявляет — int alp, gam, no_off = 0;
178 Записывает в proj_parm.no_rot значение pj_get_param_b<srs::spar::no_rot>(params, "no_rot", srs::dpar::no_rot)
180 Записывает в alp значение pj_param_r<srs::spar::alpha>(params, "alpha", srs::dpar::alpha, alpha_c)
181 Записывает в gam значение pj_param_r<srs::spar::gamma>(params, "gamma", srs::dpar::gamma, gamma)
182 Если (alp || gam)
183   Записывает в lamc значение pj_get_param_r<T, srs::spar::lonc>(params, "lonc", srs::dpar::lonc)
185   Записывает в no_off значение pj_get_param_b<srs::spar::no_off>(params, "no_off", srs::dpar::no_off)
186 Иначе
187   Записывает в lam1 значение pj_get_param_r<T, srs::spar::lon_1>(params, "lon_1", srs::dpar::lon_1)
188   Записывает в phi1 значение pj_get_param_r<T, srs::spar::lat_1>(params, "lat_1", srs::dpar::lat_1)
189   Записывает в lam2 значение pj_get_param_r<T, srs::spar::lon_2>(params, "lon_2", srs::dpar::lon_2)
190   Записывает в phi2 значение pj_get_param_r<T, srs::spar::lat_2>(params, "lat_2", srs::dpar::lat_2)
191   Если (fabs(phi1 - phi2) <= tolerance || (con = fabs(phi1)) <= tolerance || fabs(con - half_pi) <= tolerance || fabs(fabs(par.phi0) - half_pi) <= tolerance || fabs(fabs(phi2) - half_pi) <= tolerance)
196     Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_lat_0_or_alpha_eq_90) )
198 Записывает в com значение sqrt(par.one_es)
199 Если (fabs(par.phi0) > epsilon)
200   Записывает в sinph0 значение sin(par.phi0)
201   Записывает в cosph0 значение cos(par.phi0)
202   Записывает в con значение 1. - par.es * sinph0 * sinph0
203   Записывает в proj_parm.B значение cosph0 * cosph0
204   Записывает в proj_parm.B значение sqrt(1. + par.es * proj_parm.B * proj_parm.B / par.one_es)
205   Записывает в proj_parm.A значение proj_parm.B * par.k0 * com / con
206   Записывает в D значение proj_parm.B * com / (cosph0 * sqrt(con))
207   Если ((F = D * D - 1.) <= 0.)
208     Записывает в F значение 0.
209   Иначе
210     Записывает в F значение sqrt(F)
211     Если (par.phi0 < 0.)
212       Записывает в F значение -F
214   Записывает в proj_parm.E значение F += D
215   Обновляет proj_parm.E операцией *= с math::pow(pj_tsfn(par.phi0, sinph0, par.e), proj_parm.B)
216 Иначе
217   Записывает в proj_parm.B значение 1. / com
218   Записывает в proj_parm.A значение par.k0
219   Записывает в proj_parm.E значение D = F = 1.
221 Если (alp || gam)
222   Если (alp)
223     Записывает в gamma0 значение aasin(sin(alpha_c) / D)
224     Если (!gam)
225       Записывает в gamma значение alpha_c
226   Иначе
227     Записывает в alpha_c значение aasin(D*sin(gamma0 = gamma))
228   Записывает в par.lam0 значение lamc - aasin(.5 * (F - 1. / F) * tan(gamma0)) / proj_parm.B
230 Иначе
231   Записывает в H значение math::pow(pj_tsfn(phi1, sin(phi1), par.e), proj_parm.B)
232   Записывает в L значение math::pow(pj_tsfn(phi2, sin(phi2), par.e), proj_parm.B)
233   Записывает в F значение proj_parm.E / H
234   Записывает в p значение (L - H) / (L + H)
235   Записывает в J значение proj_parm.E * proj_parm.E
236   Записывает в J значение (J - L * H) / (J + L * H)
237   Если ((con = lam1 - lam2) < -pi)
238     Обновляет lam2 операцией -= с two_pi
239   Иначе
239     Если (con > pi)
240       Обновляет lam2 операцией += с two_pi
241   Записывает в par.lam0 значение adjlon(.5 * (lam1 + lam2) - atan( J * tan(.5 * proj_parm.B * (lam1 - lam2)) / p) / proj_parm.B)
243   Записывает в gamma0 значение atan(2. * sin(proj_parm.B * adjlon(lam1 - par.lam0)) / (F - 1. / F))
245   Записывает в gamma значение alpha_c = aasin(D * sin(gamma0))
247 Записывает в proj_parm.singam значение sin(gamma0)
248 Записывает в proj_parm.cosgam значение cos(gamma0)
249 Записывает в proj_parm.sinrot значение sin(gamma)
250 Записывает в proj_parm.cosrot значение cos(gamma)
251 Записывает в proj_parm.BrA значение 1. / (proj_parm.ArB = proj_parm.A * (proj_parm.rB = 1. / proj_parm.B))
252 Записывает в proj_parm.AB значение proj_parm.A * proj_parm.B
253 Если (no_off)
254   Записывает в proj_parm.u_0 значение 0
255 Иначе
256   Записывает в proj_parm.u_0 значение fabs(proj_parm.ArB * atan(sqrt(D * D - 1.) / cos(alpha_c)))
257   Если (par.phi0 < 0.)
258     Записывает в proj_parm.u_0 значение - proj_parm.u_0
260 Записывает в F значение 0.5 * gamma0
261 Записывает в proj_parm.v_pole_n значение proj_parm.ArB * log(tan(fourth_pi - F))
262 Записывает в proj_parm.v_pole_s значение proj_parm.ArB * log(tan(fourth_pi + F))
```

<a id="sym-1655674"></a>

## boost::geometry::projections::omerc_ellipsoid::omerc_ellipsoid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/omerc.hpp, строка 297 · function

```
boost::geometry::projections::omerc_ellipsoid::omerc_ellipsoid(Params const & params,Parameters & par)
```

Передаёт управление detail::omerc::setup_omerc с аргументами params, par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 297–300

```
299 Вызывает detail::omerc::setup_omerc(params, par, this->m_proj_parm)
```

<a id="sym-1655675"></a>

## boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/omerc.hpp, строка 308 · function

```
boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI(srs::spar::proj_omerc,omerc_ellipsoid)
```

Текст тела в диапазоне Ctags · строки 308–316

```
315 Строка реализации — BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(omerc, omerc_entry)
```

<a id="sym-1655676"></a>

## boost::geometry::projections::detail::ortho::base_ortho_spheroid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/ortho.hpp, строка 85 · function

```
void boost::geometry::projections::detail::ortho::base_ortho_spheroid::fwd(Parameters const & par,T const & lp_lon,T const & lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 85–118

```
87 Объявляет — static const T half_pi = detail::half_pi<T>();
89 Объявляет — T coslam, cosphi, sinphi;
91 Записывает в cosphi значение cos(lp_lat)
92 Записывает в coslam значение cos(lp_lon)
93 Выбор ветви — switch (this->m_proj_parm.mode)
94   Ветка equit
95     Если (cosphi * coslam < - epsilon10)
96       Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_tolerance_condition) )
98     Записывает в xy_y значение sin(lp_lat)
99     Выходит из ближайшего цикла или switch — break;
100   Ветка obliq
101     Если (this->m_proj_parm.sinph0 * (sinphi = sin(lp_lat)) + this->m_proj_parm.cosph0 * cosphi * coslam < - epsilon10)
103       Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_tolerance_condition) )
105     Записывает в xy_y значение this->m_proj_parm.cosph0 * sinphi - this->m_proj_parm.sinph0 * cosphi * coslam
106     Выходит из ближайшего цикла или switch — break;
107   Ветка n_pole
108     Записывает в coslam значение - coslam
109     Операция — BOOST_FALLTHROUGH
110   Ветка s_pole
111     Если (fabs(lp_lat - par.phi0) - epsilon10 > half_pi)
112       Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_tolerance_condition) )
114     Записывает в xy_y значение cosphi * coslam
115     Выходит из ближайшего цикла или switch — break;
117 Записывает в xy_x значение cosphi * sin(lp_lon)
```

<a id="sym-1655677"></a>

## boost::geometry::projections::detail::ortho::base_ortho_spheroid::inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/ortho.hpp, строка 122 · function

```
void boost::geometry::projections::detail::ortho::base_ortho_spheroid::inv(Parameters const & par,T xy_x,T xy_y,T & lp_lon,T & lp_lat) const
```

AST · строки 122–167

```
124 Объявляет — static const T half_pi = detail::half_pi<T>();
126 Объявляет — T rh, cosc, sinc;
128 Если ((sinc = (rh = boost::math::hypot(xy_x, xy_y))) > 1.)
129   Если ((sinc - 1.) > epsilon10)
130     Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_tolerance_condition) )
132   Записывает в sinc значение 1.
134 Записывает в cosc значение sqrt(1. - sinc * sinc)
135 Если (fabs(rh) <= epsilon10)
136   Записывает в lp_lat значение par.phi0
137   Записывает в lp_lon значение 0.0
138 Иначе
139   Выбор ветви — switch (this->m_proj_parm.mode)
140     Ветка n_pole
141       Записывает в xy_y значение -xy_y
142       Записывает в lp_lat значение acos(sinc)
143       Выходит из ближайшего цикла или switch — break;
144     Ветка s_pole
145       Записывает в lp_lat значение - acos(sinc)
146       Выходит из ближайшего цикла или switch — break;
147     Ветка equit
148       Записывает в lp_lat значение xy_y * sinc / rh
149       Обновляет xy_x операцией *= с sinc
150       Записывает в xy_y значение cosc * rh
151       Переходит к метке — goto sinchk;
152     Ветка obliq
153       Записывает в lp_lat значение cosc * this->m_proj_parm.sinph0 + xy_y * sinc * this->m_proj_parm.cosph0 /rh
154       Записывает в xy_y значение (cosc - this->m_proj_parm.sinph0 * lp_lat) * rh
155       Обновляет xy_x операцией *= с sinc * this->m_proj_parm.cosph0
156       Операция — sinchk: if (fabs(lp_lat) >= 1.) lp_lat = lp_lat < 0. ? -half_pi : half_pi; else lp_lat = asin(lp_lat);
161       Выходит из ближайшего цикла или switch — break;
163   Записывает в lp_lon значение (xy_y == 0. && (this->m_proj_parm.mode == obliq || this->m_proj_parm.mode == equit)) ? (xy_x == 0. ? 0. : xy_x < 0. ? -half_pi : half_pi) : atan2(xy_x, xy_y)
```

<a id="sym-1655678"></a>

## boost::geometry::projections::detail::ortho::base_ortho_spheroid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/ortho.hpp, строка 169 · function

```
std::string boost::geometry::projections::detail::ortho::base_ortho_spheroid::get_name()
```

AST · строки 169–172

```
171 Возвращает "ortho_spheroid"
```

<a id="sym-1655679"></a>

## boost::geometry::projections::detail::ortho::setup_ortho

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/ortho.hpp, строка 178 · function

```
void boost::geometry::projections::detail::ortho::setup_ortho(Parameters & par,par_ortho<T> & proj_parm)
```

AST · строки 178–189

```
180 Если (fabs(fabs(par.phi0) - geometry::math::half_pi<T>()) <= epsilon10)
181   Записывает в proj_parm.mode значение par.phi0 < 0. ? s_pole : n_pole
182 Иначе
182   Если (fabs(par.phi0) > epsilon10)
183     Записывает в proj_parm.mode значение obliq
184     Записывает в proj_parm.sinph0 значение sin(par.phi0)
185     Записывает в proj_parm.cosph0 значение cos(par.phi0)
186   Иначе
187     Записывает в proj_parm.mode значение equit
188 Записывает в par.es значение 0.
```

<a id="sym-1655680"></a>

## boost::geometry::projections::ortho_spheroid::ortho_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/ortho.hpp, строка 210 · function

```
boost::geometry::projections::ortho_spheroid::ortho_spheroid(Params const &,Parameters & par)
```

Передаёт управление detail::ortho::setup_ortho с аргументами par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 210–213

```
212 Вызывает detail::ortho::setup_ortho(par, this->m_proj_parm)
```

<a id="sym-1655681"></a>

## boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/ortho.hpp, строка 221 · function

```
boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI(srs::spar::proj_ortho,ortho_spheroid)
```

Текст тела в диапазоне Ctags · строки 221–229

```
228 Строка реализации — BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(ortho, ortho_entry)
```

<a id="sym-1655682"></a>

## boost::geometry::projections::detail::poly::base_poly_ellipsoid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/poly.hpp, строка 79 · function

```
void boost::geometry::projections::detail::poly::base_poly_ellipsoid::fwd(Parameters const & par,T lp_lon,T const & lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 79–92

```
81 Объявляет — T ms, sp, cp;
83 Если (fabs(lp_lat) <= tolerance)
84   Записывает в xy_x значение lp_lon
85   Записывает в xy_y значение -this->m_proj_parm.ml0
86 Иначе
87   Записывает в sp значение sin(lp_lat)
88   Записывает в ms значение fabs(cp = cos(lp_lat)) > tolerance ? pj_msfn(sp, cp, par.es) / sp : 0.
89   Записывает в xy_x значение ms * sin(lp_lon *= sp)
90   Записывает в xy_y значение (pj_mlfn(lp_lat, sp, cp, this->m_proj_parm.en) - this->m_proj_parm.ml0) + ms * (1. - cos(lp_lon))
```

<a id="sym-1655683"></a>

## boost::geometry::projections::detail::poly::base_poly_ellipsoid::inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/poly.hpp, строка 96 · function

```
void boost::geometry::projections::detail::poly::base_poly_ellipsoid::inv(Parameters const & par,T const & xy_x,T xy_y,T & lp_lon,T & lp_lat) const
```

AST · строки 96–130

```
98 Обновляет xy_y операцией += с this->m_proj_parm.ml0
99 Если (fabs(xy_y) <= tolerance)
100   Записывает в lp_lon значение xy_x
101   Записывает в lp_lat значение 0.
102 Иначе
103   Объявляет — T r, c, sp, cp, s2ph, ml, mlb, mlp, dPhi;
104   Объявляет — int i;
106   Записывает в r значение xy_y * xy_y + xy_x * xy_x
107   Цикл — for (lp_lat = xy_y, i = i_iter; i ; --i)
108     Записывает в sp значение sin(lp_lat)
109     Записывает в s2ph значение sp * ( cp = cos(lp_lat))
110     Если (fabs(cp) < i_tolerance)
111       Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_tolerance_condition) )
113     Записывает в c значение sp * (mlp = sqrt(1. - par.es * sp * sp)) / cp
114     Записывает в ml значение pj_mlfn(lp_lat, sp, cp, this->m_proj_parm.en)
115     Записывает в mlb значение ml * ml + r
116     Записывает в mlp значение par.one_es / (mlp * mlp * mlp)
117     Обновляет lp_lat операцией += с ( dPhi = ( ml + ml + c * mlb - 2. * xy_y * (c * ml + 1.) ) / ( par.es * s2ph * (mlb - 2. * xy_y * ml) / c + 2.* (xy_y - ml) * (c * mlp - 1. / s2ph) - mlp - mlp ))
121     Если (fabs(dPhi) <= i_tolerance)
122       Выходит из ближайшего цикла или switch — break;
124   Если (!i)
125     Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_tolerance_condition) )
127   Записывает в c значение sin(lp_lat)
128   Записывает в lp_lon значение asin(xy_x * tan(lp_lat) * sqrt(1. - par.es * c * c)) / sin(lp_lat)
```

<a id="sym-1655684"></a>

## boost::geometry::projections::detail::poly::base_poly_ellipsoid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/poly.hpp, строка 132 · function

```
std::string boost::geometry::projections::detail::poly::base_poly_ellipsoid::get_name()
```

AST · строки 132–135

```
134 Возвращает "poly_ellipsoid"
```

<a id="sym-1655685"></a>

## boost::geometry::projections::detail::poly::base_poly_spheroid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/poly.hpp, строка 146 · function

```
void boost::geometry::projections::detail::poly::base_poly_spheroid::fwd(Parameters const & par,T const & lp_lon,T const & lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 146–158

```
148 Объявляет — T cot, E;
150 Если (fabs(lp_lat) <= tolerance)
151   Записывает в xy_x значение lp_lon
152   Записывает в xy_y значение this->m_proj_parm.ml0
153 Иначе
154   Записывает в cot значение 1. / tan(lp_lat)
155   Записывает в xy_x значение sin(E = lp_lon * sin(lp_lat)) * cot
156   Записывает в xy_y значение lp_lat - par.phi0 + cot * (1. - cos(E))
```

<a id="sym-1655686"></a>

## boost::geometry::projections::detail::poly::base_poly_spheroid::inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/poly.hpp, строка 162 · function

```
void boost::geometry::projections::detail::poly::base_poly_spheroid::inv(Parameters const & par,T const & xy_x,T xy_y,T & lp_lon,T & lp_lat) const
```

AST · строки 162–185

```
164 Объявляет — T B, dphi, tp;
165 Объявляет — int i;
167 Если (fabs(xy_y = par.phi0 + xy_y) <= tolerance)
168   Записывает в lp_lon значение xy_x
169   Записывает в lp_lat значение 0.
170 Иначе
171   Записывает в lp_lat значение xy_y
172   Записывает в B значение xy_x * xy_x + xy_y * xy_y
173   Записывает в i значение n_iter
174   Тело цикла — do
175     Записывает в tp значение tan(lp_lat)
176     Обновляет lp_lat операцией -= с (dphi = (xy_y * (lp_lat * tp + 1.) - lp_lat - .5 * ( lp_lat * lp_lat + B) * tp) / ((lp_lat - xy_y) / tp - 1.))
174   Условие продолжения — (fabs(dphi) > conv_tolerance && --i)
180   Если (! i)
181     Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_tolerance_condition) )
183   Записывает в lp_lon значение asin(xy_x * tan(lp_lat)) / sin(lp_lat)
```

<a id="sym-1655687"></a>

## boost::geometry::projections::detail::poly::base_poly_spheroid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/poly.hpp, строка 187 · function

```
std::string boost::geometry::projections::detail::poly::base_poly_spheroid::get_name()
```

AST · строки 187–190

```
189 Возвращает "poly_spheroid"
```

<a id="sym-1655688"></a>

## boost::geometry::projections::detail::poly::setup_poly

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/poly.hpp, строка 196 · function

```
void boost::geometry::projections::detail::poly::setup_poly(Parameters const & par,par_poly<T> & proj_parm)
```

AST · строки 196–204

```
198 Если (par.es != 0.0)
199   Записывает в proj_parm.en значение pj_enfn<T>(par.es)
200   Записывает в proj_parm.ml0 значение pj_mlfn(par.phi0, sin(par.phi0), cos(par.phi0), proj_parm.en)
201 Иначе
202   Записывает в proj_parm.ml0 значение -par.phi0
```

<a id="sym-1655689"></a>

## boost::geometry::projections::poly_ellipsoid::poly_ellipsoid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/poly.hpp, строка 226 · function

```
boost::geometry::projections::poly_ellipsoid::poly_ellipsoid(Params const &,Parameters const & par)
```

Передаёт управление detail::poly::setup_poly с аргументами par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 226–229

```
228 Вызывает detail::poly::setup_poly(par, this->m_proj_parm)
```

<a id="sym-1655690"></a>

## boost::geometry::projections::poly_spheroid::poly_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/poly.hpp, строка 249 · function

```
boost::geometry::projections::poly_spheroid::poly_spheroid(Params const &,Parameters const & par)
```

Передаёт управление detail::poly::setup_poly с аргументами par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 249–252

```
251 Вызывает detail::poly::setup_poly(par, this->m_proj_parm)
```

<a id="sym-1655691"></a>

## boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/poly.hpp, строка 260 · function

```
boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI2(srs::spar::proj_poly,poly_spheroid,poly_ellipsoid)
```

Текст тела в диапазоне Ctags · строки 260–268

```
267 Строка реализации — BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(poly, poly_entry)
```

<a id="sym-1655692"></a>

## boost::geometry::projections::detail::putp2::base_putp2_spheroid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/putp2.hpp, строка 70 · function

```
void boost::geometry::projections::detail::putp2::base_putp2_spheroid::fwd(Parameters const &,T const & lp_lon,T lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 70–92

```
72 Объявляет — static const T third_pi = detail::third_pi<T>();
74 Объявляет — T p, c, s, V;
75 Объявляет — int i;
77 Записывает в p значение C_p * sin(lp_lat)
78 Записывает в s значение lp_lat * lp_lat
79 Обновляет lp_lat операцией *= с 0.615709 + s * ( 0.00909953 + s * 0.0046292 )
80 Цикл — for (i = n_iter; i ; --i)
81   Записывает в c значение cos(lp_lat)
82   Записывает в s значение sin(lp_lat)
83   Обновляет lp_lat операцией -= с V = (lp_lat + s * (c - 1.) - p) / (1. + c * (c - 1.) - s * s)
85   Если (fabs(V) < epsilon)
86     Выходит из ближайшего цикла или switch — break;
88 Если (!i)
89   Записывает в lp_lat значение lp_lat < 0 ? - third_pi : third_pi
90 Записывает в xy_x значение C_x * lp_lon * (cos(lp_lat) - 0.5)
91 Записывает в xy_y значение C_y * sin(lp_lat)
```

<a id="sym-1655693"></a>

## boost::geometry::projections::detail::putp2::base_putp2_spheroid::inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/putp2.hpp, строка 96 · function

```
void boost::geometry::projections::detail::putp2::base_putp2_spheroid::inv(Parameters const &,T const & xy_x,T const & xy_y,T & lp_lon,T & lp_lat) const
```

AST · строки 96–103

```
98 Объявляет — T c;
100 Записывает в lp_lat значение aasin(xy_y / C_y)
101 Записывает в lp_lon значение xy_x / (C_x * ((c = cos(lp_lat)) - 0.5))
102 Записывает в lp_lat значение aasin((lp_lat + sin(lp_lat) * (c - 1.)) / C_p)
```

<a id="sym-1655694"></a>

## boost::geometry::projections::detail::putp2::base_putp2_spheroid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/putp2.hpp, строка 105 · function

```
std::string boost::geometry::projections::detail::putp2::base_putp2_spheroid::get_name()
```

AST · строки 105–108

```
107 Возвращает "putp2_spheroid"
```

<a id="sym-1655695"></a>

## boost::geometry::projections::detail::putp2::setup_putp2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/putp2.hpp, строка 114 · function

```
void boost::geometry::projections::detail::putp2::setup_putp2(Parameters & par)
```

AST · строки 114–117

```
116 Записывает в par.es значение 0.
```

<a id="sym-1655696"></a>

## boost::geometry::projections::putp2_spheroid::putp2_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/putp2.hpp, строка 138 · function

```
boost::geometry::projections::putp2_spheroid::putp2_spheroid(Params const &,Parameters & par)
```

Передаёт управление detail::putp2::setup_putp2 с аргументами par. Сам вызов записан как отдельная инструкция.

AST · строки 138–141

```
140 Вызывает detail::putp2::setup_putp2(par)
```

<a id="sym-1655697"></a>

## boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/putp2.hpp, строка 149 · function

```
boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI(srs::spar::proj_putp2,putp2_spheroid)
```

Текст тела в диапазоне Ctags · строки 149–157

```
156 Строка реализации — BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(putp2, putp2_entry)
```

<a id="sym-1655698"></a>

## boost::geometry::projections::detail::putp3::base_putp3_spheroid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/putp3.hpp, строка 73 · function

```
void boost::geometry::projections::detail::putp3::base_putp3_spheroid::fwd(Parameters const &,T const & lp_lon,T const & lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 73–77

```
75 Записывает в xy_x значение C * lp_lon * (1. - this->m_proj_parm.A * lp_lat * lp_lat)
76 Записывает в xy_y значение C * lp_lat
```

<a id="sym-1655699"></a>

## boost::geometry::projections::detail::putp3::base_putp3_spheroid::inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/putp3.hpp, строка 81 · function

```
void boost::geometry::projections::detail::putp3::base_putp3_spheroid::inv(Parameters const &,T const & xy_x,T const & xy_y,T & lp_lon,T & lp_lat) const
```

AST · строки 81–85

```
83 Записывает в lp_lat значение xy_y / C
84 Записывает в lp_lon значение xy_x / (C * (1. - this->m_proj_parm.A * lp_lat * lp_lat))
```

<a id="sym-1655700"></a>

## boost::geometry::projections::detail::putp3::base_putp3_spheroid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/putp3.hpp, строка 87 · function

```
std::string boost::geometry::projections::detail::putp3::base_putp3_spheroid::get_name()
```

AST · строки 87–90

```
89 Возвращает "putp3_spheroid"
```

<a id="sym-1655701"></a>

## boost::geometry::projections::detail::putp3::setup_putp3

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/putp3.hpp, строка 97 · function

```
void boost::geometry::projections::detail::putp3::setup_putp3(Parameters & par,par_putp3<T> & proj_parm)
```

AST · строки 97–102

```
99 Записывает в proj_parm.A значение 4. * RPISQ
101 Записывает в par.es значение 0.
```

<a id="sym-1655702"></a>

## boost::geometry::projections::detail::putp3::setup_putp3p

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/putp3.hpp, строка 106 · function

```
void boost::geometry::projections::detail::putp3::setup_putp3p(Parameters & par,par_putp3<T> & proj_parm)
```

AST · строки 106–111

```
108 Записывает в proj_parm.A значение 2. * RPISQ
110 Записывает в par.es значение 0.
```

<a id="sym-1655703"></a>

## boost::geometry::projections::putp3_spheroid::putp3_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/putp3.hpp, строка 132 · function

```
boost::geometry::projections::putp3_spheroid::putp3_spheroid(Params const &,Parameters & par)
```

Передаёт управление detail::putp3::setup_putp3 с аргументами par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 132–135

```
134 Вызывает detail::putp3::setup_putp3(par, this->m_proj_parm)
```

<a id="sym-1655704"></a>

## boost::geometry::projections::putp3p_spheroid::putp3p_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/putp3.hpp, строка 154 · function

```
boost::geometry::projections::putp3p_spheroid::putp3p_spheroid(Params const &,Parameters & par)
```

Передаёт управление detail::putp3::setup_putp3p с аргументами par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 154–157

```
156 Вызывает detail::putp3::setup_putp3p(par, this->m_proj_parm)
```

<a id="sym-1655705"></a>

## boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/putp3.hpp, строка 165 · function

```
boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI(srs::spar::proj_putp3,putp3_spheroid)
```

Текст тела в диапазоне Ctags · строки 165–176

```
174 Строка реализации — BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(putp3, putp3_entry)
175 Строка реализации — BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(putp3p, putp3p_entry)
```

<a id="sym-1655706"></a>

## boost::geometry::projections::detail::putp4p::base_putp4p_spheroid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/putp4p.hpp, строка 70 · function

```
void boost::geometry::projections::detail::putp4p::base_putp4p_spheroid::fwd(Parameters const &,T const & lp_lon,T lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 70–78

```
72 Объявляет — static T const third = detail::third<T>();
74 Записывает в lp_lat значение aasin(0.883883476 * sin(lp_lat))
75 Записывает в xy_x значение this->m_proj_parm.C_x * lp_lon * cos(lp_lat)
76 Обновляет xy_x операцией /= с cos(lp_lat *= third)
77 Записывает в xy_y значение this->m_proj_parm.C_y * sin(lp_lat)
```

<a id="sym-1655707"></a>

## boost::geometry::projections::detail::putp4p::base_putp4p_spheroid::inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/putp4p.hpp, строка 82 · function

```
void boost::geometry::projections::detail::putp4p::base_putp4p_spheroid::inv(Parameters const &,T const & xy_x,T const & xy_y,T & lp_lon,T & lp_lat) const
```

AST · строки 82–89

```
84 Записывает в lp_lat значение aasin(xy_y / this->m_proj_parm.C_y)
85 Записывает в lp_lon значение xy_x * cos(lp_lat) / this->m_proj_parm.C_x
86 Обновляет lp_lat операцией *= с 3.
87 Обновляет lp_lon операцией /= с cos(lp_lat)
88 Записывает в lp_lat значение aasin(1.13137085 * sin(lp_lat))
```

<a id="sym-1655708"></a>

## boost::geometry::projections::detail::putp4p::base_putp4p_spheroid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/putp4p.hpp, строка 91 · function

```
std::string boost::geometry::projections::detail::putp4p::base_putp4p_spheroid::get_name()
```

AST · строки 91–94

```
93 Возвращает "putp4p_spheroid"
```

<a id="sym-1655709"></a>

## boost::geometry::projections::detail::putp4p::setup_putp4p

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/putp4p.hpp, строка 101 · function

```
void boost::geometry::projections::detail::putp4p::setup_putp4p(Parameters & par,par_putp4p<T> & proj_parm)
```

AST · строки 101–107

```
103 Записывает в proj_parm.C_x значение 0.874038744
104 Записывает в proj_parm.C_y значение 3.883251825
106 Записывает в par.es значение 0.
```

<a id="sym-1655710"></a>

## boost::geometry::projections::detail::putp4p::setup_weren

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/putp4p.hpp, строка 111 · function

```
void boost::geometry::projections::detail::putp4p::setup_weren(Parameters & par,par_putp4p<T> & proj_parm)
```

AST · строки 111–117

```
113 Записывает в proj_parm.C_x значение 1.
114 Записывает в proj_parm.C_y значение 4.442882938
116 Записывает в par.es значение 0.
```

<a id="sym-1655711"></a>

## boost::geometry::projections::putp4p_spheroid::putp4p_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/putp4p.hpp, строка 138 · function

```
boost::geometry::projections::putp4p_spheroid::putp4p_spheroid(Params const &,Parameters & par)
```

Передаёт управление detail::putp4p::setup_putp4p с аргументами par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 138–141

```
140 Вызывает detail::putp4p::setup_putp4p(par, this->m_proj_parm)
```

<a id="sym-1655712"></a>

## boost::geometry::projections::weren_spheroid::weren_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/putp4p.hpp, строка 160 · function

```
boost::geometry::projections::weren_spheroid::weren_spheroid(Params const &,Parameters & par)
```

Передаёт управление detail::putp4p::setup_weren с аргументами par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 160–163

```
162 Вызывает detail::putp4p::setup_weren(par, this->m_proj_parm)
```

<a id="sym-1655713"></a>

## boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/putp4p.hpp, строка 171 · function

```
boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI(srs::spar::proj_putp4p,putp4p_spheroid)
```

Текст тела в диапазоне Ctags · строки 171–182

```
180 Строка реализации — BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(putp4p, putp4p_entry)
181 Строка реализации — BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(weren, weren_entry)
```

<a id="sym-1655714"></a>

## boost::geometry::projections::detail::putp5::base_putp5_spheroid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/putp5.hpp, строка 73 · function

```
void boost::geometry::projections::detail::putp5::base_putp5_spheroid::fwd(Parameters const &,T const & lp_lon,T const & lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 73–77

```
75 Записывает в xy_x значение C * lp_lon * (this->m_proj_parm.A - this->m_proj_parm.B * sqrt(1. + D * lp_lat * lp_lat))
76 Записывает в xy_y значение C * lp_lat
```

<a id="sym-1655715"></a>

## boost::geometry::projections::detail::putp5::base_putp5_spheroid::inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/putp5.hpp, строка 81 · function

```
void boost::geometry::projections::detail::putp5::base_putp5_spheroid::inv(Parameters const &,T const & xy_x,T const & xy_y,T & lp_lon,T & lp_lat) const
```

AST · строки 81–85

```
83 Записывает в lp_lat значение xy_y / C
84 Записывает в lp_lon значение xy_x / (C * (this->m_proj_parm.A - this->m_proj_parm.B * sqrt(1. + D * lp_lat * lp_lat)))
```

<a id="sym-1655716"></a>

## boost::geometry::projections::detail::putp5::base_putp5_spheroid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/putp5.hpp, строка 87 · function

```
std::string boost::geometry::projections::detail::putp5::base_putp5_spheroid::get_name()
```

AST · строки 87–90

```
89 Возвращает "putp5_spheroid"
```

<a id="sym-1655717"></a>

## boost::geometry::projections::detail::putp5::setup_putp5

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/putp5.hpp, строка 97 · function

```
void boost::geometry::projections::detail::putp5::setup_putp5(Parameters & par,par_putp5<T> & proj_parm)
```

AST · строки 97–103

```
99 Записывает в proj_parm.A значение 2.
100 Записывает в proj_parm.B значение 1.
102 Записывает в par.es значение 0.
```

<a id="sym-1655718"></a>

## boost::geometry::projections::detail::putp5::setup_putp5p

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/putp5.hpp, строка 107 · function

```
void boost::geometry::projections::detail::putp5::setup_putp5p(Parameters & par,par_putp5<T> & proj_parm)
```

AST · строки 107–113

```
109 Записывает в proj_parm.A значение 1.5
110 Записывает в proj_parm.B значение 0.5
112 Записывает в par.es значение 0.
```

<a id="sym-1655719"></a>

## boost::geometry::projections::putp5_spheroid::putp5_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/putp5.hpp, строка 134 · function

```
boost::geometry::projections::putp5_spheroid::putp5_spheroid(Params const &,Parameters & par)
```

Передаёт управление detail::putp5::setup_putp5 с аргументами par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 134–137

```
136 Вызывает detail::putp5::setup_putp5(par, this->m_proj_parm)
```

<a id="sym-1655720"></a>

## boost::geometry::projections::putp5p_spheroid::putp5p_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/putp5.hpp, строка 156 · function

```
boost::geometry::projections::putp5p_spheroid::putp5p_spheroid(Params const &,Parameters & par)
```

Передаёт управление detail::putp5::setup_putp5p с аргументами par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 156–159

```
158 Вызывает detail::putp5::setup_putp5p(par, this->m_proj_parm)
```

<a id="sym-1655721"></a>

## boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/putp5.hpp, строка 167 · function

```
boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI(srs::spar::proj_putp5,putp5_spheroid)
```

Текст тела в диапазоне Ctags · строки 167–178

```
176 Строка реализации — BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(putp5, putp5_entry)
177 Строка реализации — BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(putp5p, putp5p_entry)
```

<a id="sym-1655722"></a>

## boost::geometry::projections::detail::putp6::base_putp6_spheroid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/putp6.hpp, строка 75 · function

```
void boost::geometry::projections::detail::putp6::base_putp6_spheroid::fwd(Parameters const &,T const & lp_lon,T lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 75–93

```
77 Объявляет — T p, r, V;
78 Объявляет — int i;
80 Записывает в p значение this->m_proj_parm.B * sin(lp_lat)
81 Обновляет lp_lat операцией *= с 1.10265779
82 Цикл — for (i = n_iter; i ; --i)
83   Записывает в r значение sqrt(1. + lp_lat * lp_lat)
84   Обновляет lp_lat операцией -= с V = ( (this->m_proj_parm.A - r) * lp_lat - log(lp_lat + r) - p ) / (this->m_proj_parm.A - 2. * r)
86   Если (fabs(V) < epsilon)
87     Выходит из ближайшего цикла или switch — break;
89 Если (!i)
90   Записывает в lp_lat значение p < 0. ? -CON_POLE : CON_POLE
91 Записывает в xy_x значение this->m_proj_parm.C_x * lp_lon * (this->m_proj_parm.D - sqrt(1. + lp_lat * lp_lat))
92 Записывает в xy_y значение this->m_proj_parm.C_y * lp_lat
```

<a id="sym-1655723"></a>

## boost::geometry::projections::detail::putp6::base_putp6_spheroid::inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/putp6.hpp, строка 97 · function

```
void boost::geometry::projections::detail::putp6::base_putp6_spheroid::inv(Parameters const &,T const & xy_x,T const & xy_y,T & lp_lon,T & lp_lat) const
```

AST · строки 97–105

```
99 Объявляет — T r;
101 Записывает в lp_lat значение xy_y / this->m_proj_parm.C_y
102 Записывает в r значение sqrt(1. + lp_lat * lp_lat)
103 Записывает в lp_lon значение xy_x / (this->m_proj_parm.C_x * (this->m_proj_parm.D - r))
104 Записывает в lp_lat значение aasin(( (this->m_proj_parm.A - r) * lp_lat - log(lp_lat + r) ) / this->m_proj_parm.B)
```

<a id="sym-1655724"></a>

## boost::geometry::projections::detail::putp6::base_putp6_spheroid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/putp6.hpp, строка 107 · function

```
std::string boost::geometry::projections::detail::putp6::base_putp6_spheroid::get_name()
```

AST · строки 107–110

```
109 Возвращает "putp6_spheroid"
```

<a id="sym-1655725"></a>

## boost::geometry::projections::detail::putp6::setup_putp6

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/putp6.hpp, строка 117 · function

```
void boost::geometry::projections::detail::putp6::setup_putp6(Parameters & par,par_putp6<T> & proj_parm)
```

AST · строки 117–126

```
119 Записывает в proj_parm.C_x значение 1.01346
120 Записывает в proj_parm.C_y значение 0.91910
121 Записывает в proj_parm.A значение 4.
122 Записывает в proj_parm.B значение 2.1471437182129378784
123 Записывает в proj_parm.D значение 2.
125 Записывает в par.es значение 0.
```

<a id="sym-1655726"></a>

## boost::geometry::projections::detail::putp6::setup_putp6p

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/putp6.hpp, строка 130 · function

```
void boost::geometry::projections::detail::putp6::setup_putp6p(Parameters & par,par_putp6<T> & proj_parm)
```

AST · строки 130–139

```
132 Записывает в proj_parm.C_x значение 0.44329
133 Записывает в proj_parm.C_y значение 0.80404
134 Записывает в proj_parm.A значение 6.
135 Записывает в proj_parm.B значение 5.61125
136 Записывает в proj_parm.D значение 3.
138 Записывает в par.es значение 0.
```

<a id="sym-1655727"></a>

## boost::geometry::projections::putp6_spheroid::putp6_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/putp6.hpp, строка 160 · function

```
boost::geometry::projections::putp6_spheroid::putp6_spheroid(Params const &,Parameters & par)
```

Передаёт управление detail::putp6::setup_putp6 с аргументами par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 160–163

```
162 Вызывает detail::putp6::setup_putp6(par, this->m_proj_parm)
```

<a id="sym-1655728"></a>

## boost::geometry::projections::putp6p_spheroid::putp6p_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/putp6.hpp, строка 182 · function

```
boost::geometry::projections::putp6p_spheroid::putp6p_spheroid(Params const &,Parameters & par)
```

Передаёт управление detail::putp6::setup_putp6p с аргументами par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 182–185

```
184 Вызывает detail::putp6::setup_putp6p(par, this->m_proj_parm)
```

<a id="sym-1655729"></a>

## boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/putp6.hpp, строка 193 · function

```
boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI(srs::spar::proj_putp6,putp6_spheroid)
```

Текст тела в диапазоне Ctags · строки 193–204

```
202 Строка реализации — BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(putp6, putp6_entry)
203 Строка реализации — BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(putp6p, putp6p_entry)
```

<a id="sym-1655730"></a>

## boost::geometry::projections::detail::qsc::qsc_fwd_equat_face_theta

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/qsc.hpp, строка 131 · function

```
T boost::geometry::projections::detail::qsc::qsc_fwd_equat_face_theta(T const & phi,T const & y,T const & x,area_type * area)
```

AST · строки 131–157

```
133 Объявляет — static const T fourth_pi = detail::fourth_pi<T>();
134 Объявляет — static const T half_pi = detail::half_pi<T>();
135 Объявляет — static const T pi = detail::pi<T>();
137 Объявляет — T theta;
138 Если (phi < epsilon10)
139   Записывает в *area значение area_0
140   Записывает в theta значение 0.0
141 Иначе
142   Записывает в theta значение atan2(y, x)
143   Если (fabs(theta) <= fourth_pi)
144     Записывает в *area значение area_0
145   Иначе
145     Если (theta > fourth_pi && theta <= half_pi + fourth_pi)
146       Записывает в *area значение area_1
147       Обновляет theta операцией -= с half_pi
148     Иначе
148       Если (theta > half_pi + fourth_pi || theta <= -(half_pi + fourth_pi))
149         Записывает в *area значение area_2
150         Записывает в theta значение (theta >= 0.0 ? theta - pi : theta + pi)
151       Иначе
152         Записывает в *area значение area_3
153         Обновляет theta операцией += с half_pi
156 Возвращает theta
```

<a id="sym-1655731"></a>

## boost::geometry::projections::detail::qsc::qsc_shift_lon_origin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/qsc.hpp, строка 161 · function

```
T boost::geometry::projections::detail::qsc::qsc_shift_lon_origin(T const & lon,T const & offset)
```

AST · строки 161–173

```
163 Объявляет — static const T pi = detail::pi<T>();
164 Объявляет — static const T two_pi = detail::two_pi<T>();
166 Объявляет — T slon = lon + offset;
167 Если (slon < -pi)
168   Обновляет slon операцией += с two_pi
169 Иначе
169   Если (slon > +pi)
170     Обновляет slon операцией -= с two_pi
172 Возвращает slon
```

<a id="sym-1655732"></a>

## boost::geometry::projections::detail::qsc::base_qsc_ellipsoid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/qsc.hpp, строка 184 · function

```
void boost::geometry::projections::detail::qsc::base_qsc_ellipsoid::fwd(Parameters const & par,T const & lp_lon,T const & lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 184–300

```
186 Объявляет — static const T fourth_pi = detail::fourth_pi<T>();
187 Объявляет — static const T half_pi = detail::half_pi<T>();
188 Объявляет — static const T pi = detail::pi<T>();
190 Объявляет — T lat, lon;
191 Объявляет — T theta, phi;
192 Объявляет — T t, mu;
193 Объявляет — area_type area;
198 Если (par.es != 0.0)
199   Записывает в lat значение atan(this->m_proj_parm.one_minus_f_squared * tan(lp_lat))
200 Иначе
201   Записывает в lat значение lp_lat
209 Записывает в lon значение lp_lon
210 Если (this->m_proj_parm.face == face_top)
211   Записывает в phi значение half_pi - lat
212   Если (lon >= fourth_pi && lon <= half_pi + fourth_pi)
213     Записывает в area значение area_0
214     Записывает в theta значение lon - half_pi
215   Иначе
215     Если (lon > half_pi + fourth_pi || lon <= -(half_pi + fourth_pi))
216       Записывает в area значение area_1
217       Записывает в theta значение (lon > 0.0 ? lon - pi : lon + pi)
218     Иначе
218       Если (lon > -(half_pi + fourth_pi) && lon <= -fourth_pi)
219         Записывает в area значение area_2
220         Записывает в theta значение lon + half_pi
221       Иначе
222         Записывает в area значение area_3
223         Записывает в theta значение lon
225 Иначе
225   Если (this->m_proj_parm.face == face_bottom)
226     Записывает в phi значение half_pi + lat
227     Если (lon >= fourth_pi && lon <= half_pi + fourth_pi)
228       Записывает в area значение area_0
229       Записывает в theta значение -lon + half_pi
230     Иначе
230       Если (lon < fourth_pi && lon >= -fourth_pi)
231         Записывает в area значение area_1
232         Записывает в theta значение -lon
233       Иначе
233         Если (lon < -fourth_pi && lon >= -(half_pi + fourth_pi))
234           Записывает в area значение area_2
235           Записывает в theta значение -lon - half_pi
236         Иначе
237           Записывает в area значение area_3
238           Записывает в theta значение (lon > 0.0 ? -lon + pi : -lon - pi)
240   Иначе
241     Объявляет — T q, r, s;
242     Объявляет — T sinlat, coslat;
243     Объявляет — T sinlon, coslon;
245     Если (this->m_proj_parm.face == face_right)
246       Записывает в lon значение qsc_shift_lon_origin(lon, +half_pi)
247     Иначе
247       Если (this->m_proj_parm.face == face_back)
248         Записывает в lon значение qsc_shift_lon_origin(lon, +pi)
249       Иначе
249         Если (this->m_proj_parm.face == face_left)
250           Записывает в lon значение qsc_shift_lon_origin(lon, -half_pi)
252     Записывает в sinlat значение sin(lat)
253     Записывает в coslat значение cos(lat)
254     Записывает в sinlon значение sin(lon)
255     Записывает в coslon значение cos(lon)
256     Записывает в q значение coslat * coslon
257     Записывает в r значение coslat * sinlon
258     Записывает в s значение sinlat
260     Если (this->m_proj_parm.face == face_front)
261       Записывает в phi значение acos(q)
262       Записывает в theta значение qsc_fwd_equat_face_theta(phi, s, r, &area)
263     Иначе
263       Если (this->m_proj_parm.face == face_right)
264         Записывает в phi значение acos(r)
265         Записывает в theta значение qsc_fwd_equat_face_theta(phi, s, -q, &area)
266       Иначе
266         Если (this->m_proj_parm.face == face_back)
267           Записывает в phi значение acos(-q)
268           Записывает в theta значение qsc_fwd_equat_face_theta(phi, s, -r, &area)
269         Иначе
269           Если (this->m_proj_parm.face == face_left)
270             Записывает в phi значение acos(-r)
271             Записывает в theta значение qsc_fwd_equat_face_theta(phi, s, q, &area)
272           Иначе
274             Записывает в phi значение theta = 0.0
275             Записывает в area значение area_0
282 Записывает в mu значение atan((12.0 / pi) * (theta + acos(sin(theta) * cos(fourth_pi)) - half_pi))
284 Записывает в t значение sqrt((1.0 - cos(phi)) / (cos(mu) * cos(mu)) / (1.0 - cos(atan(1.0 / cos(theta)))))
288 Если (area == area_1)
289   Обновляет mu операцией += с half_pi
290 Иначе
290   Если (area == area_2)
291     Обновляет mu операцией += с pi
292   Иначе
292     Если (area == area_3)
293       Обновляет mu операцией += с half_pi + pi
298 Записывает в xy_x значение t * cos(mu)
299 Записывает в xy_y значение t * sin(mu)
```

<a id="sym-1655733"></a>

## boost::geometry::projections::detail::qsc::base_qsc_ellipsoid::inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/qsc.hpp, строка 305 · function

```
void boost::geometry::projections::detail::qsc::base_qsc_ellipsoid::inv(Parameters const & par,T const & xy_x,T const & xy_y,T & lp_lon,T & lp_lat) const
```

AST · строки 305–444

```
307 Объявляет — static const T half_pi = detail::half_pi<T>();
308 Объявляет — static const T pi = detail::pi<T>();
310 Объявляет — T mu, nu, cosmu, tannu;
311 Объявляет — T tantheta, theta, cosphi, phi;
312 Объявляет — T t;
313 Объявляет — int area;
317 Записывает в nu значение atan(sqrt(xy_x * xy_x + xy_y * xy_y))
318 Записывает в mu значение atan2(xy_y, xy_x)
319 Если (xy_x >= 0.0 && xy_x >= fabs(xy_y))
320   Записывает в area значение area_0
321 Иначе
321   Если (xy_y >= 0.0 && xy_y >= fabs(xy_x))
322     Записывает в area значение area_1
323     Обновляет mu операцией -= с half_pi
324   Иначе
324     Если (xy_x < 0.0 && -xy_x >= fabs(xy_y))
325       Записывает в area значение area_2
326       Записывает в mu значение (mu < 0.0 ? mu + pi : mu - pi)
327     Иначе
328       Записывает в area значение area_3
329       Обновляет mu операцией += с half_pi
337 Записывает в t значение (pi / 12.0) * tan(mu)
338 Записывает в tantheta значение sin(t) / (cos(t) - (1.0 / sqrt(2.0)))
339 Записывает в theta значение atan(tantheta)
340 Записывает в cosmu значение cos(mu)
341 Записывает в tannu значение tan(nu)
342 Записывает в cosphi значение 1.0 - cosmu * cosmu * tannu * tannu * (1.0 - cos(atan(1.0 / cos(theta))))
343 Если (cosphi < -1.0)
344   Записывает в cosphi значение -1.0
345 Иначе
345   Если (cosphi > +1.0)
346     Записывает в cosphi значение +1.0
353 Если (this->m_proj_parm.face == face_top)
354   Записывает в phi значение acos(cosphi)
355   Записывает в lp_lat значение half_pi - phi
356   Если (area == area_0)
357     Записывает в lp_lon значение theta + half_pi
358   Иначе
358     Если (area == area_1)
359       Записывает в lp_lon значение (theta < 0.0 ? theta + pi : theta - pi)
360     Иначе
360       Если (area == area_2)
361         Записывает в lp_lon значение theta - half_pi
362       Иначе
363         Записывает в lp_lon значение theta
365 Иначе
365   Если (this->m_proj_parm.face == face_bottom)
366     Записывает в phi значение acos(cosphi)
367     Записывает в lp_lat значение phi - half_pi
368     Если (area == area_0)
369       Записывает в lp_lon значение -theta + half_pi
370     Иначе
370       Если (area == area_1)
371         Записывает в lp_lon значение -theta
372       Иначе
372         Если (area == area_2)
373           Записывает в lp_lon значение -theta - half_pi
374         Иначе
375           Записывает в lp_lon значение (theta < 0.0 ? -theta - pi : -theta + pi)
377   Иначе
379     Объявляет — T q, r, s;
380     Записывает в q значение cosphi
381     Записывает в t значение q * q
382     Если (t >= 1.0)
383       Записывает в s значение 0.0
384     Иначе
385       Записывает в s значение sqrt(1.0 - t) * sin(theta)
387     Обновляет t операцией += с s * s
388     Если (t >= 1.0)
389       Записывает в r значение 0.0
390     Иначе
391       Записывает в r значение sqrt(1.0 - t)
394     Если (area == area_1)
395       Записывает в t значение r
396       Записывает в r значение -s
397       Записывает в s значение t
398     Иначе
398       Если (area == area_2)
399         Записывает в r значение -r
400         Записывает в s значение -s
401       Иначе
401         Если (area == area_3)
402           Записывает в t значение r
403           Записывает в r значение s
404           Записывает в s значение -t
407     Если (this->m_proj_parm.face == face_right)
408       Записывает в t значение q
409       Записывает в q значение -r
410       Записывает в r значение t
411     Иначе
411       Если (this->m_proj_parm.face == face_back)
412         Записывает в q значение -q
413         Записывает в r значение -r
414       Иначе
414         Если (this->m_proj_parm.face == face_left)
415           Записывает в t значение q
416           Записывает в q значение r
417           Записывает в r значение -t
420     Записывает в lp_lat значение acos(-s) - half_pi
421     Записывает в lp_lon значение atan2(r, q)
422     Если (this->m_proj_parm.face == face_right)
423       Записывает в lp_lon значение qsc_shift_lon_origin(lp_lon, -half_pi)
424     Иначе
424       Если (this->m_proj_parm.face == face_back)
425         Записывает в lp_lon значение qsc_shift_lon_origin(lp_lon, -pi)
426       Иначе
426         Если (this->m_proj_parm.face == face_left)
427           Записывает в lp_lon значение qsc_shift_lon_origin(lp_lon, +half_pi)
433 Если (par.es != 0.0)
434   Объявляет — int invert_sign;
435   Объявляет — T tanphi, xa;
436   Записывает в invert_sign значение (lp_lat < 0.0 ? 1 : 0)
437   Записывает в tanphi значение tan(lp_lat)
438   Записывает в xa значение this->m_proj_parm.b / sqrt(tanphi * tanphi + this->m_proj_parm.one_minus_f_squared)
439   Записывает в lp_lat значение atan(sqrt(par.a * par.a - xa * xa) / (this->m_proj_parm.one_minus_f * xa))
440   Если (invert_sign)
441     Записывает в lp_lat значение -lp_lat
```

<a id="sym-1655734"></a>

## boost::geometry::projections::detail::qsc::base_qsc_ellipsoid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/qsc.hpp, строка 446 · function

```
std::string boost::geometry::projections::detail::qsc::base_qsc_ellipsoid::get_name()
```

AST · строки 446–449

```
448 Возвращает "qsc_ellipsoid"
```

<a id="sym-1655735"></a>

## boost::geometry::projections::detail::qsc::setup_qsc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/qsc.hpp, строка 455 · function

```
void boost::geometry::projections::detail::qsc::setup_qsc(Parameters const & par,par_qsc<T> & proj_parm)
```

AST · строки 455–480

```
457 Объявляет — static const T fourth_pi = detail::fourth_pi<T>();
458 Объявляет — static const T half_pi = detail::half_pi<T>();
461 Если (par.phi0 >= half_pi - fourth_pi / 2.0)
462   Записывает в proj_parm.face значение face_top
463 Иначе
463   Если (par.phi0 <= -(half_pi - fourth_pi / 2.0))
464     Записывает в proj_parm.face значение face_bottom
465   Иначе
465     Если (fabs(par.lam0) <= fourth_pi)
466       Записывает в proj_parm.face значение face_front
467     Иначе
467       Если (fabs(par.lam0) <= half_pi + fourth_pi)
468         Записывает в proj_parm.face значение (par.lam0 > 0.0 ? face_right : face_left)
469       Иначе
470         Записывает в proj_parm.face значение face_back
474 Если (par.es != 0.0)
475   Записывает в proj_parm.a_squared значение par.a * par.a
476   Записывает в proj_parm.b значение par.a * sqrt(1.0 - par.es)
477   Записывает в proj_parm.one_minus_f значение 1.0 - (par.a - proj_parm.b) / par.a
478   Записывает в proj_parm.one_minus_f_squared значение proj_parm.one_minus_f * proj_parm.one_minus_f
```

<a id="sym-1655736"></a>

## boost::geometry::projections::qsc_ellipsoid::qsc_ellipsoid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/qsc.hpp, строка 501 · function

```
boost::geometry::projections::qsc_ellipsoid::qsc_ellipsoid(Params const &,Parameters const & par)
```

Передаёт управление detail::qsc::setup_qsc с аргументами par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 501–504

```
503 Вызывает detail::qsc::setup_qsc(par, this->m_proj_parm)
```

<a id="sym-1655737"></a>

## boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/qsc.hpp, строка 512 · function

```
boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI(srs::spar::proj_qsc,qsc_ellipsoid)
```

Текст тела в диапазоне Ctags · строки 512–520

```
519 Строка реализации — BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(qsc, qsc_entry)
```

<a id="sym-1655738"></a>

## boost::geometry::projections::detail::robin::coefs_x

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/robin.hpp, строка 85 · function

```
const coefs<T> * boost::geometry::projections::detail::robin::coefs_x()
```

AST · строки 85–109

```
87 Объявляет — static const coefs<T> result[] = { {1.0, 2.2199e-17, -7.15515e-05, 3.1103e-06}, {0.9986, -0.000482243, -2.4897e-05, -1.3309e-06}, {0.9954, -0.00083103, -4.48605e-05, -9.86701e-07}, {0.99, -0.00135364, -5.9661e-05, 3.6777e-06}, {0.9822, -0.00167442, -4.49547e-06, -5.72411e-06}, {0.973, -0.00214868, -9.03571e-05, 1.8736e-08}, {0.96, -0.00305085, -9.00761e-05, 1.64917e-06}, {0.9427, -0.00382792, -6.53386e-05, -2.6154e-06}, {0.9216, -0.00467746, -0.00010457, 4.81243e-06}, {0.8962, -0.00536223, -3.23831e-05, -5.43432e-06}, {0.8679, -0.00609363, -0.000113898, 3.32484e-06}, {0.835, -0.00698325, -6.40253e-05, 9.34959e-07}, {0.7986, -0.00755338, -5.00009e-05, 9.35324e-07}, {0.7597, -0.00798324, -3.5971e-05, -2.27626e-06}, {0.7186, -0.00851367, -7.01149e-05, -8.6303e-06}, {0.6732, -0.00986209, -0.000199569, 1.91974e-05}, {0.6213, -0.010418, 8.83923e-05, 6.24051e-06}, {0.5722, -0.00906601, 0.000182, 6.24051e-06}, {0.5322, -0.00677797, 0.000275608, 6.24051e-06} };
108 Возвращает result
```

<a id="sym-1655739"></a>

## boost::geometry::projections::detail::robin::coefs_y

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/robin.hpp, строка 112 · function

```
const coefs<T> * boost::geometry::projections::detail::robin::coefs_y()
```

AST · строки 112–136

```
114 Объявляет — static const coefs<T> result[] = { {-5.20417e-18, 0.0124, 1.21431e-18, -8.45284e-11}, {0.062, 0.0124, -1.26793e-09, 4.22642e-10}, {0.124, 0.0124, 5.07171e-09, -1.60604e-09}, {0.186, 0.0123999, -1.90189e-08, 6.00152e-09}, {0.248, 0.0124002, 7.10039e-08, -2.24e-08}, {0.31, 0.0123992, -2.64997e-07, 8.35986e-08}, {0.372, 0.0124029, 9.88983e-07, -3.11994e-07}, {0.434, 0.0123893, -3.69093e-06, -4.35621e-07}, {0.4958, 0.0123198, -1.02252e-05, -3.45523e-07}, {0.5571, 0.0121916, -1.54081e-05, -5.82288e-07}, {0.6176, 0.0119938, -2.41424e-05, -5.25327e-07}, {0.6769, 0.011713, -3.20223e-05, -5.16405e-07}, {0.7346, 0.0113541, -3.97684e-05, -6.09052e-07}, {0.7903, 0.0109107, -4.89042e-05, -1.04739e-06}, {0.8435, 0.0103431, -6.4615e-05, -1.40374e-09}, {0.8936, 0.00969686, -6.4636e-05, -8.547e-06}, {0.9394, 0.00840947, -0.000192841, -4.2106e-06}, {0.9761, 0.00616527, -0.000256, -4.2106e-06}, {1.0, 0.00328947, -0.000319159, -4.2106e-06} };
135 Возвращает result
```

<a id="sym-1655740"></a>

## boost::geometry::projections::detail::robin::base_robin_spheroid::v

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/robin.hpp, строка 141 · function

```
T boost::geometry::projections::detail::robin::base_robin_spheroid::v(coefs<T> const & c,T const & z) const
```

AST · строки 141–142

```
142 Возвращает (c.c0 + z * (c.c1 + z * (c.c2 + z * c.c3)))
```

<a id="sym-1655741"></a>

## boost::geometry::projections::detail::robin::base_robin_spheroid::dv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/robin.hpp, строка 143 · function

```
T boost::geometry::projections::detail::robin::base_robin_spheroid::dv(coefs<T> const & c,T const & z) const
```

AST · строки 143–144

```
144 Возвращает (c.c1 + z * (c.c2 + c.c2 + z * 3. * c.c3))
```

<a id="sym-1655742"></a>

## boost::geometry::projections::detail::robin::base_robin_spheroid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/robin.hpp, строка 148 · function

```
void boost::geometry::projections::detail::robin::base_robin_spheroid::fwd(Parameters const &,T const & lp_lon,T const & lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 148–162

```
150 Объявляет — int i;
151 Объявляет — T dphi;
153 Записывает в i значение int_floor((dphi = fabs(lp_lat)) * C1)
154 Если (i < 0)
155   Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_tolerance_condition) )
157 Если (i >= n_nodes)
157   Записывает в i значение n_nodes - 1
158 Записывает в dphi значение geometry::math::r2d<T>() * (dphi - RC1 * i)
159 Записывает в xy_x значение v(coefs_x<T>()[i], dphi) * FXC * lp_lon
160 Записывает в xy_y значение v(coefs_y<T>()[i], dphi) * FYC
161 Если (lp_lat < 0.)
161   Записывает в xy_y значение -xy_y
```

<a id="sym-1655743"></a>

## boost::geometry::projections::detail::robin::base_robin_spheroid::inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/robin.hpp, строка 166 · function

```
void boost::geometry::projections::detail::robin::base_robin_spheroid::inv(Parameters const &,T const & xy_x,T const & xy_y,T & lp_lon,T & lp_lat) const
```

AST · строки 166–213

```
168 Объявляет — static const T half_pi = detail::half_pi<T>();
169 Объявляет — const coefs<T> * coefs_x = robin::coefs_x<T>();
170 Объявляет — const coefs<T> * coefs_y = robin::coefs_y<T>();
172 Объявляет — int i;
173 Объявляет — T t, t1;
174 Объявляет — coefs<T> coefs_t;
175 Объявляет — int iters;
177 Записывает в lp_lon значение xy_x / FXC
178 Записывает в lp_lat значение fabs(xy_y / FYC)
179 Если (lp_lat >= 1.)
180   Если (lp_lat > one_plus_eps)
181     Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_tolerance_condition) )
182   Иначе
183     Записывает в lp_lat значение xy_y < 0. ? -half_pi : half_pi
184     Обновляет lp_lon операцией /= с coefs_x[n_nodes].c0
186 Иначе
188   Записывает в i значение int_floor(lp_lat * n_nodes)
189   Если ( i < 0 || i >= n_nodes )
190     Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_tolerance_condition) )
192   Цикл — for (;;)
193     Если (coefs_y[i].c0 > lp_lat)
193       Операция — --i
194     Иначе
194       Если (coefs_y[i+1].c0 <= lp_lat)
194         Операция — ++i
195       Иначе
195         Выходит из ближайшего цикла или switch — break;
197   Записывает в coefs_t значение coefs_y[i]
199   Записывает в t значение 5. * (lp_lat - coefs_t.c0)/(coefs_y[i+1].c0 - coefs_t.c0)
201   Записывает в coefs_t.c0 значение (T)(coefs_t.c0 - lp_lat)
202   Цикл — for (iters = max_iter; iters ; --iters)
203     Обновляет t операцией -= с t1 = v(coefs_t,t) / dv(coefs_t,t)
204     Если (fabs(t1) < epsilon)
205       Выходит из ближайшего цикла или switch — break;
207   Если ( iters == 0 )
208     Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_non_convergent) )
209   Записывает в lp_lat значение (5 * i + t) * geometry::math::d2r<T>()
210   Если (xy_y < 0.)
210     Записывает в lp_lat значение -lp_lat
211   Обновляет lp_lon операцией /= с v(coefs_x[i], t)
```

<a id="sym-1655744"></a>

## boost::geometry::projections::detail::robin::base_robin_spheroid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/robin.hpp, строка 215 · function

```
std::string boost::geometry::projections::detail::robin::base_robin_spheroid::get_name()
```

AST · строки 215–218

```
217 Возвращает "robin_spheroid"
```

<a id="sym-1655745"></a>

## boost::geometry::projections::detail::robin::setup_robin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/robin.hpp, строка 224 · function

```
void boost::geometry::projections::detail::robin::setup_robin(Parameters & par)
```

AST · строки 224–227

```
226 Записывает в par.es значение 0.
```

<a id="sym-1655746"></a>

## boost::geometry::projections::robin_spheroid::robin_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/robin.hpp, строка 248 · function

```
boost::geometry::projections::robin_spheroid::robin_spheroid(Params const &,Parameters & par)
```

Передаёт управление detail::robin::setup_robin с аргументами par. Сам вызов записан как отдельная инструкция.

AST · строки 248–251

```
250 Вызывает detail::robin::setup_robin(par)
```

<a id="sym-1655747"></a>

## boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/robin.hpp, строка 259 · function

```
boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI(srs::spar::proj_robin,robin_spheroid)
```

Текст тела в диапазоне Ctags · строки 259–267

```
266 Строка реализации — BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(robin, robin_entry)
```

<a id="sym-1655748"></a>

## boost::geometry::projections::detail::rouss::base_rouss_ellipsoid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/rouss.hpp, строка 77 · function

```
void boost::geometry::projections::detail::rouss::base_rouss_ellipsoid::fwd(Parameters const & par,T const & lp_lon,T const & lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 77–92

```
79 Объявляет — T s, al, cp, sp, al2, s2;
81 Записывает в cp значение cos(lp_lat)
82 Записывает в sp значение sin(lp_lat)
83 Записывает в s значение proj_mdist(lp_lat, sp, cp, this->m_proj_parm.en) - this->m_proj_parm.s0
84 Записывает в s2 значение s * s
85 Записывает в al значение lp_lon * cp / sqrt(1. - par.es * sp * sp)
86 Записывает в al2 значение al * al
87 Записывает в xy_x значение par.k0 * al*(1.+s2*(this->m_proj_parm.A1+s2*this->m_proj_parm.A4)-al2*(this->m_proj_parm.A2+s*this->m_proj_parm.A3+s2*this->m_proj_parm.A5 +al2*this->m_proj_parm.A6))
89 Записывает в xy_y значение par.k0 * (al2*(this->m_proj_parm.B1+al2*this->m_proj_parm.B4)+ s*(1.+al2*(this->m_proj_parm.B3-al2*this->m_proj_parm.B6)+s2*(this->m_proj_parm.B2+s2*this->m_proj_parm.B8)+ s*al2*(this->m_proj_parm.B5+s*this->m_proj_parm.B7)))
```

<a id="sym-1655749"></a>

## boost::geometry::projections::detail::rouss::base_rouss_ellipsoid::inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/rouss.hpp, строка 96 · function

```
void boost::geometry::projections::detail::rouss::base_rouss_ellipsoid::inv(Parameters const & par,T const & xy_x,T const & xy_y,T & lp_lon,T & lp_lat) const
```

AST · строки 96–110

```
98 Объявляет — T s, al, x = xy_x / par.k0, y = xy_y / par.k0, x2, y2;
100 Записывает в x2 значение x * x
101 Записывает в y2 значение y * y
102 Записывает в al значение x*(1.-this->m_proj_parm.C1*y2+x2*(this->m_proj_parm.C2+this->m_proj_parm.C3*y-this->m_proj_parm.C4*x2+this->m_proj_parm.C5*y2-this->m_proj_parm.C7*x2*y) +y2*(this->m_proj_parm.C6*y2-this->m_proj_parm.C8*x2*y))
104 Записывает в s значение this->m_proj_parm.s0 + y*(1.+y2*(-this->m_proj_parm.D2+this->m_proj_parm.D8*y2))+ x2*(-this->m_proj_parm.D1+y*(-this->m_proj_parm.D3+y*(-this->m_proj_parm.D5+y*(-this->m_proj_parm.D7+y*this->m_proj_parm.D11)))+ x2*(this->m_proj_parm.D4+y*(this->m_proj_parm.D6+y*this->m_proj_parm.D10)-x2*this->m_proj_parm.D9))
107 Записывает в lp_lat значение proj_inv_mdist(s, this->m_proj_parm.en)
108 Записывает в s значение sin(lp_lat)
109 Записывает в lp_lon значение al * sqrt(1. - par.es * s * s)/cos(lp_lat)
```

<a id="sym-1655750"></a>

## boost::geometry::projections::detail::rouss::base_rouss_ellipsoid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/rouss.hpp, строка 112 · function

```
std::string boost::geometry::projections::detail::rouss::base_rouss_ellipsoid::get_name()
```

AST · строки 112–115

```
114 Возвращает "rouss_ellipsoid"
```

<a id="sym-1655751"></a>

## boost::geometry::projections::detail::rouss::setup_rouss

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/rouss.hpp, строка 121 · function

```
void boost::geometry::projections::detail::rouss::setup_rouss(Parameters const & par,par_rouss<T> & proj_parm)
```

AST · строки 121–167

```
123 Объявляет — T N0, es2, t, t2, R_R0_2, R_R0_4;
125 Если (!proj_mdist_ini(par.es, proj_parm.en))
126   Вызывает BOOST_THROW_EXCEPTION( projection_exception(0) )
128 Записывает в es2 значение sin(par.phi0)
129 Записывает в proj_parm.s0 значение proj_mdist(par.phi0, es2, cos(par.phi0), proj_parm.en)
130 Записывает в t значение 1. - (es2 = par.es * es2 * es2)
131 Записывает в N0 значение 1./sqrt(t)
132 Записывает в R_R0_2 значение t * t / par.one_es
133 Записывает в R_R0_4 значение R_R0_2 * R_R0_2
134 Записывает в t значение tan(par.phi0)
135 Записывает в t2 значение t * t
136 Записывает в proj_parm.C1 значение proj_parm.A1 = R_R0_2 / 4.
137 Записывает в proj_parm.C2 значение proj_parm.A2 = R_R0_2 * (2 * t2 - 1. - 2. * es2) / 12.
138 Записывает в proj_parm.A3 значение R_R0_2 * t * (1. + 4. * t2)/ ( 12. * N0)
139 Записывает в proj_parm.A4 значение R_R0_4 / 24.
140 Записывает в proj_parm.A5 значение R_R0_4 * ( -1. + t2 * (11. + 12. * t2))/24.
141 Записывает в proj_parm.A6 значение R_R0_4 * ( -2. + t2 * (11. - 2. * t2))/240.
142 Записывает в proj_parm.B1 значение t / (2. * N0)
143 Записывает в proj_parm.B2 значение R_R0_2 / 12.
144 Записывает в proj_parm.B3 значение R_R0_2 * (1. + 2. * t2 - 2. * es2)/4.
145 Записывает в proj_parm.B4 значение R_R0_2 * t * (2. - t2)/(24. * N0)
146 Записывает в proj_parm.B5 значение R_R0_2 * t * (5. + 4.* t2)/(8. * N0)
147 Записывает в proj_parm.B6 значение R_R0_4 * (-2. + t2 * (-5. + 6. * t2))/48.
148 Записывает в proj_parm.B7 значение R_R0_4 * (5. + t2 * (19. + 12. * t2))/24.
149 Записывает в proj_parm.B8 значение R_R0_4 / 120.
150 Записывает в proj_parm.C3 значение R_R0_2 * t * (1. + t2)/(3. * N0)
151 Записывает в proj_parm.C4 значение R_R0_4 * (-3. + t2 * (34. + 22. * t2))/240.
152 Записывает в proj_parm.C5 значение R_R0_4 * (4. + t2 * (13. + 12. * t2))/24.
153 Записывает в proj_parm.C6 значение R_R0_4 / 16.
154 Записывает в proj_parm.C7 значение R_R0_4 * t * (11. + t2 * (33. + t2 * 16.))/(48. * N0)
155 Записывает в proj_parm.C8 значение R_R0_4 * t * (1. + t2 * 4.)/(36. * N0)
156 Записывает в proj_parm.D1 значение t / (2. * N0)
157 Записывает в proj_parm.D2 значение R_R0_2 / 12.
158 Записывает в proj_parm.D3 значение R_R0_2 * (2 * t2 + 1. - 2. * es2) / 4.
159 Записывает в proj_parm.D4 значение R_R0_2 * t * (1. + t2)/(8. * N0)
160 Записывает в proj_parm.D5 значение R_R0_2 * t * (1. + t2 * 2.)/(4. * N0)
161 Записывает в proj_parm.D6 значение R_R0_4 * (1. + t2 * (6. + t2 * 6.))/16.
162 Записывает в proj_parm.D7 значение R_R0_4 * t2 * (3. + t2 * 4.)/8.
163 Записывает в proj_parm.D8 значение R_R0_4 / 80.
164 Записывает в proj_parm.D9 значение R_R0_4 * t * (-21. + t2 * (178. - t2 * 26.))/720.
165 Записывает в proj_parm.D10 значение R_R0_4 * t * (29. + t2 * (86. + t2 * 48.))/(96. * N0)
166 Записывает в proj_parm.D11 значение R_R0_4 * t * (37. + t2 * 44.)/(96. * N0)
```

<a id="sym-1655752"></a>

## boost::geometry::projections::rouss_ellipsoid::rouss_ellipsoid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/rouss.hpp, строка 188 · function

```
boost::geometry::projections::rouss_ellipsoid::rouss_ellipsoid(Params const &,Parameters const & par)
```

Передаёт управление detail::rouss::setup_rouss с аргументами par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 188–191

```
190 Вызывает detail::rouss::setup_rouss(par, this->m_proj_parm)
```

<a id="sym-1655753"></a>

## boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/rouss.hpp, строка 199 · function

```
boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI(srs::spar::proj_rouss,rouss_ellipsoid)
```

Текст тела в диапазоне Ctags · строки 199–207

```
206 Строка реализации — BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(rouss, rouss_entry)
```

<a id="sym-1655754"></a>

## boost::geometry::projections::detail::rpoly::base_rpoly_spheroid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/rpoly.hpp, строка 76 · function

```
void boost::geometry::projections::detail::rpoly::base_rpoly_spheroid::fwd(Parameters const & par,T const & lp_lon,T const & lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 76–92

```
78 Объявляет — T fa;
80 Если (this->m_proj_parm.mode)
81   Записывает в fa значение tan(lp_lon * this->m_proj_parm.fxb) * this->m_proj_parm.fxa
82 Иначе
83   Записывает в fa значение 0.5 * lp_lon
84 Если (fabs(lp_lat) < epsilon)
85   Записывает в xy_x значение fa + fa
86   Записывает в xy_y значение - par.phi0
87 Иначе
88   Записывает в xy_y значение 1. / tan(lp_lat)
89   Записывает в xy_x значение sin(fa = 2. * atan(fa * sin(lp_lat))) * xy_y
90   Записывает в xy_y значение lp_lat - par.phi0 + (1. - cos(fa)) * xy_y
```

<a id="sym-1655755"></a>

## boost::geometry::projections::detail::rpoly::base_rpoly_spheroid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/rpoly.hpp, строка 94 · function

```
std::string boost::geometry::projections::detail::rpoly::base_rpoly_spheroid::get_name()
```

AST · строки 94–97

```
96 Возвращает "rpoly_spheroid"
```

<a id="sym-1655756"></a>

## boost::geometry::projections::detail::rpoly::setup_rpoly

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/rpoly.hpp, строка 103 · function

```
void boost::geometry::projections::detail::rpoly::setup_rpoly(Params const & params,Parameters & par,par_rpoly<T> & proj_parm)
```

AST · строки 103–112

```
105 Записывает в proj_parm.phi1 значение fabs(pj_get_param_r<T, srs::spar::lat_ts>(params, "lat_ts", srs::dpar::lat_ts))
106 Если ((proj_parm.mode = (proj_parm.phi1 > epsilon)))
108   Записывает в proj_parm.fxb значение 0.5 * sin(proj_parm.phi1)
109   Записывает в proj_parm.fxa значение 0.5 / proj_parm.fxb
111 Записывает в par.es значение 0.
```

<a id="sym-1655757"></a>

## boost::geometry::projections::rpoly_spheroid::rpoly_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/rpoly.hpp, строка 136 · function

```
boost::geometry::projections::rpoly_spheroid::rpoly_spheroid(Params const & params,Parameters & par)
```

Передаёт управление detail::rpoly::setup_rpoly с аргументами params, par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 136–139

```
138 Вызывает detail::rpoly::setup_rpoly(params, par, this->m_proj_parm)
```

<a id="sym-1655758"></a>

## boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_F

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/rpoly.hpp, строка 147 · function

```
boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_F(srs::spar::proj_rpoly,rpoly_spheroid)
```

Текст тела в диапазоне Ctags · строки 147–155

```
154 Строка реализации — BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(rpoly, rpoly_entry)
```

<a id="sym-1655759"></a>

## boost::geometry::projections::detail::sconics::phi12

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/sconics.hpp, строка 87 · function

```
int boost::geometry::projections::detail::sconics::phi12(Params const & params,par_sconics<T> & proj_parm,T * del)
```

AST · строки 87–103

```
89 Объявляет — T p1, p2;
90 Объявляет — int err = 0;
92 Если (!pj_param_r<srs::spar::lat_1>(params, "lat_1", srs::dpar::lat_1, p1) || !pj_param_r<srs::spar::lat_2>(params, "lat_2", srs::dpar::lat_2, p2))
94   Записывает в err значение -41
95 Иначе
98   Записывает в *del значение 0.5 * (p2 - p1)
99   Записывает в proj_parm.sig значение 0.5 * (p2 + p1)
100   Записывает в err значение (fabs(*del) < epsilon || fabs(proj_parm.sig) < epsilon) ? -42 : 0
102 Возвращает err
```

<a id="sym-1655760"></a>

## boost::geometry::projections::detail::sconics::base_sconics_spheroid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/sconics.hpp, строка 112 · function

```
void boost::geometry::projections::detail::sconics::base_sconics_spheroid::fwd(Parameters const &,T lp_lon,T const & lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 112–129

```
114 Объявляет — T rho;
116 Выбор ветви — switch (this->m_proj_parm.type)
117   Ветка proj_murd2
118     Записывает в rho значение this->m_proj_parm.rho_c + tan(this->m_proj_parm.sig - lp_lat)
119     Выходит из ближайшего цикла или switch — break;
120   Ветка proj_pconic
121     Записывает в rho значение this->m_proj_parm.c2 * (this->m_proj_parm.c1 - tan(lp_lat - this->m_proj_parm.sig))
122     Выходит из ближайшего цикла или switch — break;
123   Ветка default
124     Записывает в rho значение this->m_proj_parm.rho_c - lp_lat
125     Выходит из ближайшего цикла или switch — break;
127 Записывает в xy_x значение rho * sin( lp_lon *= this->m_proj_parm.n )
128 Записывает в xy_y значение this->m_proj_parm.rho_0 - rho * cos(lp_lon)
```

<a id="sym-1655761"></a>

## boost::geometry::projections::detail::sconics::base_sconics_spheroid::inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/sconics.hpp, строка 133 · function

```
void boost::geometry::projections::detail::sconics::base_sconics_spheroid::inv(Parameters const &,T xy_x,T xy_y,T & lp_lon,T & lp_lat) const
```

AST · строки 133–156

```
135 Объявляет — T rho;
137 Записывает в rho значение boost::math::hypot(xy_x, xy_y = this->m_proj_parm.rho_0 - xy_y)
138 Если (this->m_proj_parm.n < 0.)
139   Записывает в rho значение - rho
140   Записывает в xy_x значение - xy_x
141   Записывает в xy_y значение - xy_y
144 Записывает в lp_lon значение atan2(xy_x, xy_y) / this->m_proj_parm.n
146 Выбор ветви — switch (this->m_proj_parm.type)
147   Ветка proj_pconic
148     Записывает в lp_lat значение atan(this->m_proj_parm.c1 - rho / this->m_proj_parm.c2) + this->m_proj_parm.sig
149     Выходит из ближайшего цикла или switch — break;
150   Ветка proj_murd2
151     Записывает в lp_lat значение this->m_proj_parm.sig - atan(rho - this->m_proj_parm.rho_c)
152     Выходит из ближайшего цикла или switch — break;
153   Ветка default
154     Записывает в lp_lat значение this->m_proj_parm.rho_c - rho
```

<a id="sym-1655762"></a>

## boost::geometry::projections::detail::sconics::base_sconics_spheroid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/sconics.hpp, строка 158 · function

```
std::string boost::geometry::projections::detail::sconics::base_sconics_spheroid::get_name()
```

AST · строки 158–161

```
160 Возвращает "sconics_spheroid"
```

<a id="sym-1655763"></a>

## boost::geometry::projections::detail::sconics::setup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/sconics.hpp, строка 166 · function

```
void boost::geometry::projections::detail::sconics::setup(Params const & params,Parameters & par,par_sconics<T> & proj_parm,proj_type type)
```

AST · строки 166–223

```
168 Объявляет — static const T half_pi = detail::half_pi<T>();
170 Объявляет — T del, cs;
171 Объявляет — int err;
173 Записывает в proj_parm.type значение type
175 Записывает в err значение phi12(params, proj_parm, &del)
176 Если (err)
177   Вызывает BOOST_THROW_EXCEPTION( projection_exception(err) )
179 Выбор ветви — switch (proj_parm.type)
180   Ветка proj_tissot
181     Записывает в proj_parm.n значение sin(proj_parm.sig)
182     Записывает в cs значение cos(del)
183     Записывает в proj_parm.rho_c значение proj_parm.n / cs + cs / proj_parm.n
184     Записывает в proj_parm.rho_0 значение sqrt((proj_parm.rho_c - 2 * sin(par.phi0))/proj_parm.n)
185     Выходит из ближайшего цикла или switch — break;
186   Ветка proj_murd1
187     Записывает в proj_parm.rho_c значение sin(del)/(del * tan(proj_parm.sig)) + proj_parm.sig
188     Записывает в proj_parm.rho_0 значение proj_parm.rho_c - par.phi0
189     Записывает в proj_parm.n значение sin(proj_parm.sig)
190     Выходит из ближайшего цикла или switch — break;
191   Ветка proj_murd2
192     Записывает в proj_parm.rho_c значение (cs = sqrt(cos(del))) / tan(proj_parm.sig)
193     Записывает в proj_parm.rho_0 значение proj_parm.rho_c + tan(proj_parm.sig - par.phi0)
194     Записывает в proj_parm.n значение sin(proj_parm.sig) * cs
195     Выходит из ближайшего цикла или switch — break;
196   Ветка proj_murd3
197     Записывает в proj_parm.rho_c значение del / (tan(proj_parm.sig) * tan(del)) + proj_parm.sig
198     Записывает в proj_parm.rho_0 значение proj_parm.rho_c - par.phi0
199     Записывает в proj_parm.n значение sin(proj_parm.sig) * sin(del) * tan(del) / (del * del)
200     Выходит из ближайшего цикла или switch — break;
201   Ветка proj_euler
202     Записывает в proj_parm.n значение sin(proj_parm.sig) * sin(del) / del
203     Обновляет del операцией *= с 0.5
204     Записывает в proj_parm.rho_c значение del / (tan(del) * tan(proj_parm.sig)) + proj_parm.sig
205     Записывает в proj_parm.rho_0 значение proj_parm.rho_c - par.phi0
206     Выходит из ближайшего цикла или switch — break;
207   Ветка proj_pconic
208     Записывает в proj_parm.n значение sin(proj_parm.sig)
209     Записывает в proj_parm.c2 значение cos(del)
210     Записывает в proj_parm.c1 значение 1./tan(proj_parm.sig)
211     Если (fabs(del = par.phi0 - proj_parm.sig) - epsilon10 >= half_pi)
212       Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_lat_0_half_pi_from_mean) )
213     Записывает в proj_parm.rho_0 значение proj_parm.c2 * (proj_parm.c1 - tan(del))
214     Выходит из ближайшего цикла или switch — break;
215   Ветка proj_vitk1
216     Записывает в proj_parm.n значение (cs = tan(del)) * sin(proj_parm.sig) / del
217     Записывает в proj_parm.rho_c значение del / (cs * tan(proj_parm.sig)) + proj_parm.sig
218     Записывает в proj_parm.rho_0 значение proj_parm.rho_c - par.phi0
219     Выходит из ближайшего цикла или switch — break;
222 Записывает в par.es значение 0
```

<a id="sym-1655764"></a>

## boost::geometry::projections::detail::sconics::setup_euler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/sconics.hpp, строка 228 · function

```
void boost::geometry::projections::detail::sconics::setup_euler(Params const & params,Parameters & par,par_sconics<T> & proj_parm)
```

Передаёт управление setup с аргументами params, par, proj_parm, proj_euler. Сам вызов записан как отдельная инструкция.

AST · строки 228–231

```
230 Вызывает setup(params, par, proj_parm, proj_euler)
```

<a id="sym-1655765"></a>

## boost::geometry::projections::detail::sconics::setup_tissot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/sconics.hpp, строка 235 · function

```
void boost::geometry::projections::detail::sconics::setup_tissot(Params const & params,Parameters & par,par_sconics<T> & proj_parm)
```

Передаёт управление setup с аргументами params, par, proj_parm, proj_tissot. Сам вызов записан как отдельная инструкция.

AST · строки 235–238

```
237 Вызывает setup(params, par, proj_parm, proj_tissot)
```

<a id="sym-1655766"></a>

## boost::geometry::projections::detail::sconics::setup_murd1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/sconics.hpp, строка 242 · function

```
void boost::geometry::projections::detail::sconics::setup_murd1(Params const & params,Parameters & par,par_sconics<T> & proj_parm)
```

Передаёт управление setup с аргументами params, par, proj_parm, proj_murd1. Сам вызов записан как отдельная инструкция.

AST · строки 242–245

```
244 Вызывает setup(params, par, proj_parm, proj_murd1)
```

<a id="sym-1655767"></a>

## boost::geometry::projections::detail::sconics::setup_murd2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/sconics.hpp, строка 249 · function

```
void boost::geometry::projections::detail::sconics::setup_murd2(Params const & params,Parameters & par,par_sconics<T> & proj_parm)
```

Передаёт управление setup с аргументами params, par, proj_parm, proj_murd2. Сам вызов записан как отдельная инструкция.

AST · строки 249–252

```
251 Вызывает setup(params, par, proj_parm, proj_murd2)
```

<a id="sym-1655768"></a>

## boost::geometry::projections::detail::sconics::setup_murd3

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/sconics.hpp, строка 256 · function

```
void boost::geometry::projections::detail::sconics::setup_murd3(Params const & params,Parameters & par,par_sconics<T> & proj_parm)
```

Передаёт управление setup с аргументами params, par, proj_parm, proj_murd3. Сам вызов записан как отдельная инструкция.

AST · строки 256–259

```
258 Вызывает setup(params, par, proj_parm, proj_murd3)
```

<a id="sym-1655769"></a>

## boost::geometry::projections::detail::sconics::setup_pconic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/sconics.hpp, строка 263 · function

```
void boost::geometry::projections::detail::sconics::setup_pconic(Params const & params,Parameters & par,par_sconics<T> & proj_parm)
```

Передаёт управление setup с аргументами params, par, proj_parm, proj_pconic. Сам вызов записан как отдельная инструкция.

AST · строки 263–266

```
265 Вызывает setup(params, par, proj_parm, proj_pconic)
```

<a id="sym-1655770"></a>

## boost::geometry::projections::detail::sconics::setup_vitk1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/sconics.hpp, строка 270 · function

```
void boost::geometry::projections::detail::sconics::setup_vitk1(Params const & params,Parameters & par,par_sconics<T> & proj_parm)
```

Передаёт управление setup с аргументами params, par, proj_parm, proj_vitk1. Сам вызов записан как отдельная инструкция.

AST · строки 270–273

```
272 Вызывает setup(params, par, proj_parm, proj_vitk1)
```

<a id="sym-1655771"></a>

## boost::geometry::projections::tissot_spheroid::tissot_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/sconics.hpp, строка 297 · function

```
boost::geometry::projections::tissot_spheroid::tissot_spheroid(Params const & params,Parameters & par)
```

Передаёт управление detail::sconics::setup_tissot с аргументами params, par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 297–300

```
299 Вызывает detail::sconics::setup_tissot(params, par, this->m_proj_parm)
```

<a id="sym-1655772"></a>

## boost::geometry::projections::murd1_spheroid::murd1_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/sconics.hpp, строка 322 · function

```
boost::geometry::projections::murd1_spheroid::murd1_spheroid(Params const & params,Parameters & par)
```

Передаёт управление detail::sconics::setup_murd1 с аргументами params, par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 322–325

```
324 Вызывает detail::sconics::setup_murd1(params, par, this->m_proj_parm)
```

<a id="sym-1655773"></a>

## boost::geometry::projections::murd2_spheroid::murd2_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/sconics.hpp, строка 347 · function

```
boost::geometry::projections::murd2_spheroid::murd2_spheroid(Params const & params,Parameters & par)
```

Передаёт управление detail::sconics::setup_murd2 с аргументами params, par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 347–350

```
349 Вызывает detail::sconics::setup_murd2(params, par, this->m_proj_parm)
```

<a id="sym-1655774"></a>

## boost::geometry::projections::murd3_spheroid::murd3_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/sconics.hpp, строка 372 · function

```
boost::geometry::projections::murd3_spheroid::murd3_spheroid(Params const & params,Parameters & par)
```

Передаёт управление detail::sconics::setup_murd3 с аргументами params, par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 372–375

```
374 Вызывает detail::sconics::setup_murd3(params, par, this->m_proj_parm)
```

<a id="sym-1655775"></a>

## boost::geometry::projections::euler_spheroid::euler_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/sconics.hpp, строка 397 · function

```
boost::geometry::projections::euler_spheroid::euler_spheroid(Params const & params,Parameters & par)
```

Передаёт управление detail::sconics::setup_euler с аргументами params, par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 397–400

```
399 Вызывает detail::sconics::setup_euler(params, par, this->m_proj_parm)
```

<a id="sym-1655776"></a>

## boost::geometry::projections::pconic_spheroid::pconic_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/sconics.hpp, строка 422 · function

```
boost::geometry::projections::pconic_spheroid::pconic_spheroid(Params const & params,Parameters & par)
```

Передаёт управление detail::sconics::setup_pconic с аргументами params, par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 422–425

```
424 Вызывает detail::sconics::setup_pconic(params, par, this->m_proj_parm)
```

<a id="sym-1655777"></a>

## boost::geometry::projections::vitk1_spheroid::vitk1_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/sconics.hpp, строка 447 · function

```
boost::geometry::projections::vitk1_spheroid::vitk1_spheroid(Params const & params,Parameters & par)
```

Передаёт управление detail::sconics::setup_vitk1 с аргументами params, par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 447–450

```
449 Вызывает detail::sconics::setup_vitk1(params, par, this->m_proj_parm)
```

<a id="sym-1655778"></a>

## boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/sconics.hpp, строка 458 · function

```
boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI(srs::spar::proj_euler,euler_spheroid)
```

Границы Ctags с фрагментами · строки 458–484

```
477 Вызывает BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(euler, euler_entry)
478 Вызывает BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(murd1, murd1_entry)
479 Вызывает BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(murd2, murd2_entry)
480 Вызывает BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(murd3, murd3_entry)
481 Вызывает BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(pconic, pconic_entry)
482 Вызывает BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(tissot, tissot_entry)
483 Вызывает BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(vitk1, vitk1_entry)
```

<a id="sym-1655779"></a>

## boost::geometry::projections::detail::somerc::base_somerc_ellipsoid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/somerc.hpp, строка 75 · function

```
void boost::geometry::projections::detail::somerc::base_somerc_ellipsoid::fwd(Parameters const & par,T const & lp_lon,T const & lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 75–92

```
77 Объявляет — static const T fourth_pi = detail::fourth_pi<T>();
78 Объявляет — static const T half_pi = detail::half_pi<T>();
80 Объявляет — T phip, lamp, phipp, lampp, sp, cp;
82 Записывает в sp значение par.e * sin(lp_lat)
83 Записывает в phip значение 2.* atan( exp( this->m_proj_parm.c * ( log(tan(fourth_pi + 0.5 * lp_lat)) - this->m_proj_parm.hlf_e * log((1. + sp)/(1. - sp))) + this->m_proj_parm.K)) - half_pi
86 Записывает в lamp значение this->m_proj_parm.c * lp_lon
87 Записывает в cp значение cos(phip)
88 Записывает в phipp значение aasin(this->m_proj_parm.cosp0 * sin(phip) - this->m_proj_parm.sinp0 * cp * cos(lamp))
89 Записывает в lampp значение aasin(cp * sin(lamp) / cos(phipp))
90 Записывает в xy_x значение this->m_proj_parm.kR * lampp
91 Записывает в xy_y значение this->m_proj_parm.kR * log(tan(fourth_pi + 0.5 * phipp))
```

<a id="sym-1655780"></a>

## boost::geometry::projections::detail::somerc::base_somerc_ellipsoid::inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/somerc.hpp, строка 96 · function

```
void boost::geometry::projections::detail::somerc::base_somerc_ellipsoid::inv(Parameters const & par,T const & xy_x,T const & xy_y,T & lp_lon,T & lp_lat) const
```

AST · строки 96–124

```
98 Объявляет — static const T fourth_pi = detail::fourth_pi<T>();
100 Объявляет — T phip, lamp, phipp, lampp, cp, esp, con, delp;
101 Объявляет — int i;
103 Записывает в phipp значение 2. * (atan(exp(xy_y / this->m_proj_parm.kR)) - fourth_pi)
104 Записывает в lampp значение xy_x / this->m_proj_parm.kR
105 Записывает в cp значение cos(phipp)
106 Записывает в phip значение aasin(this->m_proj_parm.cosp0 * sin(phipp) + this->m_proj_parm.sinp0 * cp * cos(lampp))
107 Записывает в lamp значение aasin(cp * sin(lampp) / cos(phip))
108 Записывает в con значение (this->m_proj_parm.K - log(tan(fourth_pi + 0.5 * phip)))/this->m_proj_parm.c
109 Цикл — for (i = n_iter; i ; --i)
110   Записывает в esp значение par.e * sin(phip)
111   Записывает в delp значение (con + log(tan(fourth_pi + 0.5 * phip)) - this->m_proj_parm.hlf_e * log((1. + esp)/(1. - esp)) ) * (1. - esp * esp) * cos(phip) * par.rone_es
114   Обновляет phip операцией -= с delp
115   Если (fabs(delp) < epsilon)
116     Выходит из ближайшего цикла или switch — break;
118 Если (i)
119   Записывает в lp_lat значение phip
120   Записывает в lp_lon значение lamp / this->m_proj_parm.c
121 Иначе
122   Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_tolerance_condition) )
```

<a id="sym-1655781"></a>

## boost::geometry::projections::detail::somerc::base_somerc_ellipsoid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/somerc.hpp, строка 126 · function

```
std::string boost::geometry::projections::detail::somerc::base_somerc_ellipsoid::get_name()
```

AST · строки 126–129

```
128 Возвращает "somerc_ellipsoid"
```

<a id="sym-1655782"></a>

## boost::geometry::projections::detail::somerc::setup_somerc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/somerc.hpp, строка 135 · function

```
void boost::geometry::projections::detail::somerc::setup_somerc(Parameters const & par,par_somerc<T> & proj_parm)
```

AST · строки 135–152

```
137 Объявляет — static const T fourth_pi = detail::fourth_pi<T>();
139 Объявляет — T cp, phip0, sp;
141 Записывает в proj_parm.hlf_e значение 0.5 * par.e
142 Записывает в cp значение cos(par.phi0)
143 Обновляет cp операцией *= с cp
144 Записывает в proj_parm.c значение sqrt(1 + par.es * cp * cp * par.rone_es)
145 Записывает в sp значение sin(par.phi0)
146 Записывает в proj_parm.cosp0 значение cos( phip0 = aasin(proj_parm.sinp0 = sp / proj_parm.c) )
147 Обновляет sp операцией *= с par.e
148 Записывает в proj_parm.K значение log(tan(fourth_pi + 0.5 * phip0)) - proj_parm.c * ( log(tan(fourth_pi + 0.5 * par.phi0)) - proj_parm.hlf_e * log((1. + sp) / (1. - sp)))
151 Записывает в proj_parm.kR значение par.k0 * sqrt(par.one_es) / (1. - sp * sp)
```

<a id="sym-1655783"></a>

## boost::geometry::projections::somerc_ellipsoid::somerc_ellipsoid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/somerc.hpp, строка 174 · function

```
boost::geometry::projections::somerc_ellipsoid::somerc_ellipsoid(Params const &,Parameters const & par)
```

Передаёт управление detail::somerc::setup_somerc с аргументами par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 174–177

```
176 Вызывает detail::somerc::setup_somerc(par, this->m_proj_parm)
```

<a id="sym-1655784"></a>

## boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/somerc.hpp, строка 185 · function

```
boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI(srs::spar::proj_somerc,somerc_ellipsoid)
```

Текст тела в диапазоне Ctags · строки 185–193

```
192 Строка реализации — BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(somerc, somerc_entry)
```

<a id="sym-1655785"></a>

## boost::geometry::projections::detail::stere::ssfn_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/stere.hpp, строка 86 · function

```
T boost::geometry::projections::detail::stere::ssfn_(T const & phit,T sinphi,T const & eccen)
```

AST · строки 86–93

```
88 Объявляет — static const T half_pi = detail::half_pi<T>();
90 Обновляет sinphi операцией *= с eccen
91 Возвращает (tan (.5 * (half_pi + phit)) * math::pow((T(1) - sinphi) / (T(1) + sinphi), T(0.5) * eccen))
```

<a id="sym-1655786"></a>

## boost::geometry::projections::detail::stere::base_stere_ellipsoid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/stere.hpp, строка 102 · function

```
void boost::geometry::projections::detail::stere::base_stere_ellipsoid::fwd(Parameters const & par,T const & lp_lon,T lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 102–160

```
104 Объявляет — static const T half_pi = detail::half_pi<T>();
106 Объявляет — T coslam, sinlam, sinX=0.0, cosX=0.0, X, A = 0.0, sinphi;
108 Записывает в coslam значение cos(lp_lon)
109 Записывает в sinlam значение sin(lp_lon)
110 Записывает в sinphi значение sin(lp_lat)
111 Если (this->m_proj_parm.mode == obliq || this->m_proj_parm.mode == equit)
112   Записывает в sinX значение sin(X = 2. * atan(ssfn_(lp_lat, sinphi, par.e)) - half_pi)
113   Записывает в cosX значение cos(X)
115 Выбор ветви — switch (this->m_proj_parm.mode)
116   Ветка obliq
117     Записывает в A значение this->m_proj_parm.akm1 / (this->m_proj_parm.cosX1 * (1. + this->m_proj_parm.sinX1 * sinX + this->m_proj_parm.cosX1 * cosX * coslam))
119     Записывает в xy_y значение A * (this->m_proj_parm.cosX1 * sinX - this->m_proj_parm.sinX1 * cosX * coslam)
120     Переходит к метке — goto xmul;
122   Ветка equit
125     Если (1. + cosX * coslam == 0.0)
126       Записывает в xy_y значение HUGE_VAL
127     Иначе
128       Записывает в A значение this->m_proj_parm.akm1 / (1. + cosX * coslam)
129       Записывает в xy_y значение A * sinX
131     Операция — xmul: xy_x = A * cosX;
133     Выходит из ближайшего цикла или switch — break;
135   Ветка s_pole
136     Записывает в lp_lat значение -lp_lat
137     Записывает в coslam значение - coslam
138     Записывает в sinphi значение -sinphi
139     Операция — BOOST_FALLTHROUGH
140   Ветка n_pole
143     Если ( m_proj_parm.variant_c )
145       Объявляет — auto t = pj_tsfn(lp_lat, sinphi, par.e);
146       Объявляет — auto tf = pj_tsfn(this->m_proj_parm.phits, sin(this->m_proj_parm.phits), par.e);
149       Записывает в xy_x значение this->m_proj_parm.akm1 * t
150       Объявляет — auto mf = this->m_proj_parm.akm1 * tf;
151       Записывает в xy_y значение - xy_x * coslam - mf
152     Иначе
153       Записывает в xy_x значение this->m_proj_parm.akm1 * pj_tsfn(lp_lat, sinphi, par.e)
154       Записывает в xy_y значение - xy_x * coslam
156     Выходит из ближайшего цикла или switch — break;
159 Записывает в xy_x значение xy_x * sinlam
```

<a id="sym-1655787"></a>

## boost::geometry::projections::detail::stere::base_stere_ellipsoid::inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/stere.hpp, строка 164 · function

```
void boost::geometry::projections::detail::stere::base_stere_ellipsoid::inv(Parameters const & par,T xy_x,T xy_y,T & lp_lon,T & lp_lat) const
```

AST · строки 164–219

```
166 Объявляет — static const T half_pi = detail::half_pi<T>();
168 Объявляет — T cosphi, sinphi, tp=0.0, phi_l=0.0, rho, halfe=0.0, halfpi=0.0;
169 Объявляет — T mf = 0;
170 Объявляет — int i;
172 Записывает в rho значение boost::math::hypot(xy_x, xy_y)
173 Выбор ветви — switch (this->m_proj_parm.mode)
174   Ветка obliq
175   Ветка equit
176     Записывает в cosphi значение cos( tp = 2. * atan2(rho * this->m_proj_parm.cosX1 , this->m_proj_parm.akm1) )
177     Записывает в sinphi значение sin(tp)
178     Если ( rho == 0.0 )
179       Записывает в phi_l значение asin(cosphi * this->m_proj_parm.sinX1)
180     Иначе
181       Записывает в phi_l значение asin(cosphi * this->m_proj_parm.sinX1 + (xy_y * sinphi * this->m_proj_parm.cosX1 / rho))
183     Записывает в tp значение tan(.5 * (half_pi + phi_l))
184     Обновляет xy_x операцией *= с sinphi
185     Записывает в xy_y значение rho * this->m_proj_parm.cosX1 * cosphi - xy_y * this->m_proj_parm.sinX1* sinphi
186     Записывает в halfpi значение half_pi
187     Записывает в halfe значение .5 * par.e
188     Выходит из ближайшего цикла или switch — break;
189   Ветка n_pole
190     Записывает в xy_y значение -xy_y
191     Операция — BOOST_FALLTHROUGH
192   Ветка s_pole
195     Если ( m_proj_parm.variant_c )
197       Объявляет — auto tf = pj_tsfn(this->m_proj_parm.phits, sin(this->m_proj_parm.phits), par.e);
200       Записывает в mf значение this->m_proj_parm.akm1 * tf
201       Записывает в rho значение boost::math::hypot(xy_x, xy_y + mf)
203     Записывает в phi_l значение half_pi - 2. * atan(tp = - rho / this->m_proj_parm.akm1)
204     Записывает в halfpi значение -half_pi
205     Записывает в halfe значение -.5 * par.e
206     Выходит из ближайшего цикла или switch — break;
208 Цикл — for (i = n_iter; i--; phi_l = lp_lat)
209   Записывает в sinphi значение par.e * sin(phi_l)
210   Записывает в lp_lat значение T(2) * atan(tp * math::pow((T(1)+sinphi)/(T(1)-sinphi), halfe)) - halfpi
211   Если (fabs(phi_l - lp_lat) < conv_tolerance)
212     Если (this->m_proj_parm.mode == s_pole)
213       Записывает в lp_lat значение -lp_lat
214     Записывает в lp_lon значение (xy_x == 0. && xy_y == 0.) ? 0. : atan2(xy_x, xy_y + mf)
215     Завершает вызов без значения
218 Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_tolerance_condition) )
```

<a id="sym-1655788"></a>

## boost::geometry::projections::detail::stere::base_stere_ellipsoid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/stere.hpp, строка 221 · function

```
std::string boost::geometry::projections::detail::stere::base_stere_ellipsoid::get_name()
```

AST · строки 221–224

```
223 Возвращает "stere_ellipsoid"
```

<a id="sym-1655789"></a>

## boost::geometry::projections::detail::stere::base_stere_spheroid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/stere.hpp, строка 235 · function

```
void boost::geometry::projections::detail::stere::base_stere_spheroid::fwd(Parameters const &,T const & lp_lon,T lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 235–272

```
237 Объявляет — static const T fourth_pi = detail::fourth_pi<T>();
238 Объявляет — static const T half_pi = detail::half_pi<T>();
240 Объявляет — T sinphi, cosphi, coslam, sinlam;
242 Записывает в sinphi значение sin(lp_lat)
243 Записывает в cosphi значение cos(lp_lat)
244 Записывает в coslam значение cos(lp_lon)
245 Записывает в sinlam значение sin(lp_lon)
246 Выбор ветви — switch (this->m_proj_parm.mode)
247   Ветка equit
248     Записывает в xy_y значение 1. + cosphi * coslam
249     Переходит к метке — goto oblcon;
250   Ветка obliq
251     Записывает в xy_y значение 1. + this->m_proj_parm.sinX1 * sinphi + this->m_proj_parm.cosX1 * cosphi * coslam
252     Операция — oblcon: if (xy_y <= epsilon10) { BOOST_THROW_EXCEPTION( projection_exception(error_tolerance_condition) ); }
256     Записывает в xy_x значение (xy_y = this->m_proj_parm.akm1 / xy_y) * cosphi * sinlam
257     Обновляет xy_y операцией *= с (this->m_proj_parm.mode == equit) ? sinphi : this->m_proj_parm.cosX1 * sinphi - this->m_proj_parm.sinX1 * cosphi * coslam
259     Выходит из ближайшего цикла или switch — break;
260   Ветка n_pole
261     Записывает в coslam значение - coslam
262     Записывает в lp_lat значение - lp_lat
263     Операция — BOOST_FALLTHROUGH
264   Ветка s_pole
265     Если (fabs(lp_lat - half_pi) < tolerance)
266       Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_tolerance_condition) )
268     Записывает в xy_x значение sinlam * ( xy_y = this->m_proj_parm.akm1 * tan(fourth_pi + .5 * lp_lat) )
269     Обновляет xy_y операцией *= с coslam
270     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1655790"></a>

## boost::geometry::projections::detail::stere::base_stere_spheroid::inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/stere.hpp, строка 276 · function

```
void boost::geometry::projections::detail::stere::base_stere_spheroid::inv(Parameters const & par,T const & xy_x,T xy_y,T & lp_lon,T & lp_lat) const
```

AST · строки 276–312

```
278 Объявляет — T c, rh, sinc, cosc;
280 Записывает в sinc значение sin(c = 2. * atan((rh = boost::math::hypot(xy_x, xy_y)) / this->m_proj_parm.akm1))
281 Записывает в cosc значение cos(c)
282 Записывает в lp_lon значение 0.
284 Выбор ветви — switch (this->m_proj_parm.mode)
285   Ветка equit
286     Если (fabs(rh) <= epsilon10)
287       Записывает в lp_lat значение 0.
288     Иначе
289       Записывает в lp_lat значение asin(xy_y * sinc / rh)
290     Если (cosc != 0. || xy_x != 0.)
291       Записывает в lp_lon значение atan2(xy_x * sinc, cosc * rh)
292     Выходит из ближайшего цикла или switch — break;
293   Ветка obliq
294     Если (fabs(rh) <= epsilon10)
295       Записывает в lp_lat значение par.phi0
296     Иначе
297       Записывает в lp_lat значение asin(cosc * this->m_proj_parm.sinX1 + xy_y * sinc * this->m_proj_parm.cosX1 / rh)
298     Если ((c = cosc - this->m_proj_parm.sinX1 * sin(lp_lat)) != 0. || xy_x != 0.)
299       Записывает в lp_lon значение atan2(xy_x * sinc * this->m_proj_parm.cosX1, c * rh)
300     Выходит из ближайшего цикла или switch — break;
301   Ветка n_pole
302     Записывает в xy_y значение -xy_y
303     Операция — BOOST_FALLTHROUGH
304   Ветка s_pole
305     Если (fabs(rh) <= epsilon10)
306       Записывает в lp_lat значение par.phi0
307     Иначе
308       Записывает в lp_lat значение asin(this->m_proj_parm.mode == s_pole ? - cosc : cosc)
309     Записывает в lp_lon значение (xy_x == 0. && xy_y == 0.) ? 0. : atan2(xy_x, xy_y)
310     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1655791"></a>

## boost::geometry::projections::detail::stere::base_stere_spheroid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/stere.hpp, строка 314 · function

```
std::string boost::geometry::projections::detail::stere::base_stere_spheroid::get_name()
```

AST · строки 314–317

```
316 Возвращает "stere_spheroid"
```

<a id="sym-1655792"></a>

## boost::geometry::projections::detail::stere::setup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/stere.hpp, строка 322 · function

```
void boost::geometry::projections::detail::stere::setup(Parameters const & par,par_stere<T> & proj_parm)
```

AST · строки 322–378

```
324 Объявляет — static const T fourth_pi = detail::fourth_pi<T>();
325 Объявляет — static const T half_pi = detail::half_pi<T>();
327 Объявляет — T t;
329 Если (fabs((t = fabs(par.phi0)) - half_pi) < epsilon10)
330   Записывает в proj_parm.mode значение par.phi0 < 0. ? s_pole : n_pole
331 Иначе
332   Записывает в proj_parm.mode значение t > epsilon10 ? obliq : equit
333 Записывает в proj_parm.phits значение fabs(proj_parm.phits)
335 Если (par.es != 0.0)
336   Объявляет — T X;
338   Выбор ветви — switch (proj_parm.mode)
339     Ветка n_pole
340     Ветка s_pole
341       Если (fabs(proj_parm.phits - half_pi) < epsilon10)
342         Записывает в proj_parm.akm1 значение 2. * par.k0 / sqrt(math::pow(T(1)+par.e,T(1)+par.e)*math::pow(T(1)-par.e,T(1)-par.e))
344       Иначе
345         Записывает в proj_parm.akm1 значение cos(proj_parm.phits) / pj_tsfn(proj_parm.phits, t = sin(proj_parm.phits), par.e)
347         Обновляет t операцией *= с par.e
348         Обновляет proj_parm.akm1 операцией /= с sqrt(1. - t * t)
350       Выходит из ближайшего цикла или switch — break;
351     Ветка equit
352     Ветка obliq
353       Записывает в t значение sin(par.phi0)
354       Записывает в X значение 2. * atan(ssfn_(par.phi0, t, par.e)) - half_pi
355       Обновляет t операцией *= с par.e
356       Записывает в proj_parm.akm1 значение 2. * par.k0 * cos(par.phi0) / sqrt(1. - t * t)
357       Записывает в proj_parm.sinX1 значение sin(X)
358       Записывает в proj_parm.cosX1 значение cos(X)
359       Выходит из ближайшего цикла или switch — break;
361 Иначе
362   Выбор ветви — switch (proj_parm.mode)
363     Ветка obliq
364       Записывает в proj_parm.sinX1 значение sin(par.phi0)
365       Записывает в proj_parm.cosX1 значение cos(par.phi0)
366       Операция — BOOST_FALLTHROUGH
367     Ветка equit
368       Записывает в proj_parm.akm1 значение 2. * par.k0
369       Выходит из ближайшего цикла или switch — break;
370     Ветка s_pole
371     Ветка n_pole
372       Записывает в proj_parm.akm1 значение fabs(proj_parm.phits - half_pi) >= epsilon10 ? cos(proj_parm.phits) / tan(fourth_pi - .5 * proj_parm.phits) : 2. * par.k0
375       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1655793"></a>

## boost::geometry::projections::detail::stere::setup_stere

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/stere.hpp, строка 383 · function

```
void boost::geometry::projections::detail::stere::setup_stere(Params const & params,Parameters const & par,par_stere<T> & proj_parm)
```

AST · строки 383–395

```
385 Объявляет — static const T half_pi = detail::half_pi<T>();
387 Если (! pj_param_r<srs::spar::lat_ts>(params, "lat_ts", srs::dpar::lat_ts, proj_parm.phits))
388   Записывает в proj_parm.phits значение half_pi
390 Записывает в proj_parm.variant_c значение false
391 Если (pj_param_exists<srs::spar::variant_c>(params, "variant_c", srs::dpar::variant_c))
392   Записывает в proj_parm.variant_c значение true
394 Вызывает setup(par, proj_parm)
```

<a id="sym-1655794"></a>

## boost::geometry::projections::detail::stere::setup_ups

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/stere.hpp, строка 399 · function

```
void boost::geometry::projections::detail::stere::setup_ups(Params const & params,Parameters & par,par_stere<T> & proj_parm)
```

AST · строки 399–415

```
401 Объявляет — static const T half_pi = detail::half_pi<T>();
404 Записывает в par.phi0 значение pj_get_param_b<srs::spar::south>(params, "south", srs::dpar::south) ? -half_pi: half_pi
405 Если (par.es == 0.0)
406   Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_ellipsoid_use_required) )
408 Записывает в par.k0 значение .994
409 Записывает в par.x0 значение 2000000.
410 Записывает в par.y0 значение 2000000.
411 Записывает в proj_parm.phits значение half_pi
412 Записывает в par.lam0 значение 0.
414 Вызывает setup(par, proj_parm)
```

<a id="sym-1655795"></a>

## boost::geometry::projections::stere_ellipsoid::stere_ellipsoid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/stere.hpp, строка 439 · function

```
boost::geometry::projections::stere_ellipsoid::stere_ellipsoid(Params const & params,Parameters const & par)
```

Передаёт управление detail::stere::setup_stere с аргументами params, par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 439–442

```
441 Вызывает detail::stere::setup_stere(params, par, this->m_proj_parm)
```

<a id="sym-1655796"></a>

## boost::geometry::projections::stere_spheroid::stere_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/stere.hpp, строка 464 · function

```
boost::geometry::projections::stere_spheroid::stere_spheroid(Params const & params,Parameters const & par)
```

Передаёт управление detail::stere::setup_stere с аргументами params, par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 464–467

```
466 Вызывает detail::stere::setup_stere(params, par, this->m_proj_parm)
```

<a id="sym-1655797"></a>

## boost::geometry::projections::ups_ellipsoid::ups_ellipsoid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/stere.hpp, строка 489 · function

```
boost::geometry::projections::ups_ellipsoid::ups_ellipsoid(Params const & params,Parameters & par)
```

Передаёт управление detail::stere::setup_ups с аргументами params, par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 489–492

```
491 Вызывает detail::stere::setup_ups(params, par, this->m_proj_parm)
```

<a id="sym-1655798"></a>

## boost::geometry::projections::ups_spheroid::ups_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/stere.hpp, строка 514 · function

```
boost::geometry::projections::ups_spheroid::ups_spheroid(Params const & params,Parameters & par)
```

Передаёт управление detail::stere::setup_ups с аргументами params, par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 514–517

```
516 Вызывает detail::stere::setup_ups(params, par, this->m_proj_parm)
```

<a id="sym-1655799"></a>

## boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/stere.hpp, строка 525 · function

```
boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI2(srs::spar::proj_stere,stere_spheroid,stere_ellipsoid)
```

Текст тела в диапазоне Ctags · строки 525–536

```
534 Строка реализации — BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(stere, stere_entry)
535 Строка реализации — BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(ups, ups_entry)
```

<a id="sym-1655800"></a>

## boost::geometry::projections::detail::sterea::base_sterea_ellipsoid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/sterea.hpp, строка 79 · function

```
void boost::geometry::projections::detail::sterea::base_sterea_ellipsoid::fwd(Parameters const & par,T lp_lon,T lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 79–90

```
81 Объявляет — T cosc, sinc, cosl_, k;
83 Вызывает detail::gauss_fwd(m_proj_parm.en, lp_lon, lp_lat)
84 Записывает в sinc значение sin(lp_lat)
85 Записывает в cosc значение cos(lp_lat)
86 Записывает в cosl_ значение cos(lp_lon)
87 Записывает в k значение par.k0 * this->m_proj_parm.R2 / (1. + this->m_proj_parm.sinc0 * sinc + this->m_proj_parm.cosc0 * cosc * cosl_)
88 Записывает в xy_x значение k * cosc * sin(lp_lon)
89 Записывает в xy_y значение k * (this->m_proj_parm.cosc0 * sinc - this->m_proj_parm.sinc0 * cosc * cosl_)
```

<a id="sym-1655801"></a>

## boost::geometry::projections::detail::sterea::base_sterea_ellipsoid::inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/sterea.hpp, строка 94 · function

```
void boost::geometry::projections::detail::sterea::base_sterea_ellipsoid::inv(Parameters const & par,T xy_x,T xy_y,T & lp_lon,T & lp_lat) const
```

AST · строки 94–112

```
96 Объявляет — T rho, c, sinc, cosc;
98 Обновляет xy_x операцией /= с par.k0
99 Обновляет xy_y операцией /= с par.k0
100 Если ((rho = boost::math::hypot(xy_x, xy_y)) != 0.0)
101   Записывает в c значение 2. * atan2(rho, this->m_proj_parm.R2)
102   Записывает в sinc значение sin(c)
103   Записывает в cosc значение cos(c)
104   Записывает в lp_lat значение asin(cosc * this->m_proj_parm.sinc0 + xy_y * sinc * this->m_proj_parm.cosc0 / rho)
105   Записывает в lp_lon значение atan2(xy_x * sinc, rho * this->m_proj_parm.cosc0 * cosc - xy_y * this->m_proj_parm.sinc0 * sinc)
107 Иначе
108   Записывает в lp_lat значение this->m_proj_parm.phic0
109   Записывает в lp_lon значение 0.
111 Вызывает detail::gauss_inv(m_proj_parm.en, lp_lon, lp_lat)
```

<a id="sym-1655802"></a>

## boost::geometry::projections::detail::sterea::base_sterea_ellipsoid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/sterea.hpp, строка 114 · function

```
std::string boost::geometry::projections::detail::sterea::base_sterea_ellipsoid::get_name()
```

AST · строки 114–117

```
116 Возвращает "sterea_ellipsoid"
```

<a id="sym-1655803"></a>

## boost::geometry::projections::detail::sterea::setup_sterea

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/sterea.hpp, строка 123 · function

```
void boost::geometry::projections::detail::sterea::setup_sterea(Parameters const & par,par_sterea<T> & proj_parm)
```

AST · строки 123–131

```
125 Объявляет — T R;
127 Записывает в proj_parm.en значение detail::gauss_ini(par.e, par.phi0, proj_parm.phic0, R)
128 Записывает в proj_parm.sinc0 значение sin(proj_parm.phic0)
129 Записывает в proj_parm.cosc0 значение cos(proj_parm.phic0)
130 Записывает в proj_parm.R2 значение 2. * R
```

<a id="sym-1655804"></a>

## boost::geometry::projections::sterea_ellipsoid::sterea_ellipsoid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/sterea.hpp, строка 153 · function

```
boost::geometry::projections::sterea_ellipsoid::sterea_ellipsoid(Params const &,Parameters const & par)
```

Передаёт управление detail::sterea::setup_sterea с аргументами par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 153–156

```
155 Вызывает detail::sterea::setup_sterea(par, this->m_proj_parm)
```

<a id="sym-1655805"></a>

## boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/sterea.hpp, строка 164 · function

```
boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI(srs::spar::proj_sterea,sterea_ellipsoid)
```

Текст тела в диапазоне Ctags · строки 164–172

```
171 Строка реализации — BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(sterea, sterea_entry)
```

<a id="sym-1655806"></a>

## boost::geometry::projections::detail::sts::base_sts_spheroid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/sts.hpp, строка 71 · function

```
void boost::geometry::projections::detail::sts::base_sts_spheroid::fwd(Parameters const &,T const & lp_lon,T lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 71–86

```
73 Объявляет — T c;
75 Записывает в xy_x значение this->m_proj_parm.C_x * lp_lon * cos(lp_lat)
76 Записывает в xy_y значение this->m_proj_parm.C_y
77 Обновляет lp_lat операцией *= с this->m_proj_parm.C_p
78 Записывает в c значение cos(lp_lat)
79 Если (this->m_proj_parm.tan_mode)
80   Обновляет xy_x операцией *= с c * c
81   Обновляет xy_y операцией *= с tan(lp_lat)
82 Иначе
83   Обновляет xy_x операцией /= с c
84   Обновляет xy_y операцией *= с sin(lp_lat)
```

<a id="sym-1655807"></a>

## boost::geometry::projections::detail::sts::base_sts_spheroid::inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/sts.hpp, строка 90 · function

```
void boost::geometry::projections::detail::sts::base_sts_spheroid::inv(Parameters const &,T const & xy_x,T xy_y,T & lp_lon,T & lp_lat) const
```

AST · строки 90–102

```
92 Объявляет — T c;
94 Обновляет xy_y операцией /= с this->m_proj_parm.C_y
95 Записывает в c значение cos(lp_lat = this->m_proj_parm.tan_mode ? atan(xy_y) : aasin(xy_y))
96 Обновляет lp_lat операцией /= с this->m_proj_parm.C_p
97 Записывает в lp_lon значение xy_x / (this->m_proj_parm.C_x * cos(lp_lat))
98 Если (this->m_proj_parm.tan_mode)
99   Обновляет lp_lon операцией /= с c * c
100 Иначе
101   Обновляет lp_lon операцией *= с c
```

<a id="sym-1655808"></a>

## boost::geometry::projections::detail::sts::base_sts_spheroid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/sts.hpp, строка 104 · function

```
std::string boost::geometry::projections::detail::sts::base_sts_spheroid::get_name()
```

AST · строки 104–107

```
106 Возвращает "sts_spheroid"
```

<a id="sym-1655809"></a>

## boost::geometry::projections::detail::sts::setup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/sts.hpp, строка 112 · function

```
void boost::geometry::projections::detail::sts::setup(Parameters & par,par_sts<T> & proj_parm,T const & p,T const & q,bool mode)
```

AST · строки 112–119

```
114 Записывает в par.es значение 0.
115 Записывает в proj_parm.C_x значение q / p
116 Записывает в proj_parm.C_y значение p
117 Записывает в proj_parm.C_p значение 1/ q
118 Записывает в proj_parm.tan_mode значение mode
```

<a id="sym-1655810"></a>

## boost::geometry::projections::detail::sts::setup_fouc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/sts.hpp, строка 124 · function

```
void boost::geometry::projections::detail::sts::setup_fouc(Parameters & par,par_sts<T> & proj_parm)
```

Передаёт управление setup с аргументами par, proj_parm, 2., 2., true. Сам вызов записан как отдельная инструкция.

AST · строки 124–127

```
126 Вызывает setup(par, proj_parm, 2., 2., true)
```

<a id="sym-1655811"></a>

## boost::geometry::projections::detail::sts::setup_kav5

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/sts.hpp, строка 131 · function

```
void boost::geometry::projections::detail::sts::setup_kav5(Parameters & par,par_sts<T> & proj_parm)
```

Передаёт управление setup с аргументами par, proj_parm, 1.50488, 1.35439, false. Сам вызов записан как отдельная инструкция.

AST · строки 131–134

```
133 Вызывает setup(par, proj_parm, 1.50488, 1.35439, false)
```

<a id="sym-1655812"></a>

## boost::geometry::projections::detail::sts::setup_qua_aut

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/sts.hpp, строка 138 · function

```
void boost::geometry::projections::detail::sts::setup_qua_aut(Parameters & par,par_sts<T> & proj_parm)
```

Передаёт управление setup с аргументами par, proj_parm, 2., 2., false. Сам вызов записан как отдельная инструкция.

AST · строки 138–141

```
140 Вызывает setup(par, proj_parm, 2., 2., false)
```

<a id="sym-1655813"></a>

## boost::geometry::projections::detail::sts::setup_mbt_s

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/sts.hpp, строка 145 · function

```
void boost::geometry::projections::detail::sts::setup_mbt_s(Parameters & par,par_sts<T> & proj_parm)
```

Передаёт управление setup с аргументами par, proj_parm, 1.48875, 1.36509, false. Сам вызов записан как отдельная инструкция.

AST · строки 145–148

```
147 Вызывает setup(par, proj_parm, 1.48875, 1.36509, false)
```

<a id="sym-1655814"></a>

## boost::geometry::projections::kav5_spheroid::kav5_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/sts.hpp, строка 169 · function

```
boost::geometry::projections::kav5_spheroid::kav5_spheroid(Params const &,Parameters & par)
```

Передаёт управление detail::sts::setup_kav5 с аргументами par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 169–172

```
171 Вызывает detail::sts::setup_kav5(par, this->m_proj_parm)
```

<a id="sym-1655815"></a>

## boost::geometry::projections::qua_aut_spheroid::qua_aut_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/sts.hpp, строка 191 · function

```
boost::geometry::projections::qua_aut_spheroid::qua_aut_spheroid(Params const &,Parameters & par)
```

Передаёт управление detail::sts::setup_qua_aut с аргументами par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 191–194

```
193 Вызывает detail::sts::setup_qua_aut(par, this->m_proj_parm)
```

<a id="sym-1655816"></a>

## boost::geometry::projections::mbt_s_spheroid::mbt_s_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/sts.hpp, строка 213 · function

```
boost::geometry::projections::mbt_s_spheroid::mbt_s_spheroid(Params const &,Parameters & par)
```

Передаёт управление detail::sts::setup_mbt_s с аргументами par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 213–216

```
215 Вызывает detail::sts::setup_mbt_s(par, this->m_proj_parm)
```

<a id="sym-1655817"></a>

## boost::geometry::projections::fouc_spheroid::fouc_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/sts.hpp, строка 235 · function

```
boost::geometry::projections::fouc_spheroid::fouc_spheroid(Params const &,Parameters & par)
```

Передаёт управление detail::sts::setup_fouc с аргументами par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 235–238

```
237 Вызывает detail::sts::setup_fouc(par, this->m_proj_parm)
```

<a id="sym-1655818"></a>

## boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/sts.hpp, строка 246 · function

```
boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI(srs::spar::proj_kav5,kav5_spheroid)
```

Границы Ctags с фрагментами · строки 246–263

```
259 Вызывает BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(kav5, kav5_entry)
260 Вызывает BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(qua_aut, qua_aut_entry)
261 Вызывает BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(mbt_s, mbt_s_entry)
262 Вызывает BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(fouc, fouc_entry)
```

<a id="sym-1655819"></a>

## boost::geometry::projections::detail::tcc::base_tcc_spheroid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/tcc.hpp, строка 64 · function

```
void boost::geometry::projections::detail::tcc::base_tcc_spheroid::fwd(Parameters const &,T const & lp_lon,T const & lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 64–74

```
66 Объявляет — T b, bt;
68 Записывает в b значение cos(lp_lat) * sin(lp_lon)
69 Если ((bt = 1. - b * b) < epsilon10)
70   Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_tolerance_condition) )
72 Записывает в xy_x значение b / sqrt(bt)
73 Записывает в xy_y значение atan2(tan(lp_lat) , cos(lp_lon))
```

<a id="sym-1655820"></a>

## boost::geometry::projections::detail::tcc::base_tcc_spheroid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/tcc.hpp, строка 76 · function

```
std::string boost::geometry::projections::detail::tcc::base_tcc_spheroid::get_name()
```

AST · строки 76–79

```
78 Возвращает "tcc_spheroid"
```

<a id="sym-1655821"></a>

## boost::geometry::projections::detail::tcc::setup_tcc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/tcc.hpp, строка 85 · function

```
void boost::geometry::projections::detail::tcc::setup_tcc(Parameters & par)
```

AST · строки 85–88

```
87 Записывает в par.es значение 0.
```

<a id="sym-1655822"></a>

## boost::geometry::projections::tcc_spheroid::tcc_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/tcc.hpp, строка 110 · function

```
boost::geometry::projections::tcc_spheroid::tcc_spheroid(Params const &,Parameters & par)
```

Передаёт управление detail::tcc::setup_tcc с аргументами par. Сам вызов записан как отдельная инструкция.

AST · строки 110–113

```
112 Вызывает detail::tcc::setup_tcc(par)
```

<a id="sym-1655823"></a>

## boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_F

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/tcc.hpp, строка 121 · function

```
boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_F(srs::spar::proj_tcc,tcc_spheroid)
```

Текст тела в диапазоне Ctags · строки 121–129

```
128 Строка реализации — BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(tcc, tcc_entry)
```

<a id="sym-1655824"></a>

## boost::geometry::projections::detail::tcea::base_tcea_spheroid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/tcea.hpp, строка 61 · function

```
void boost::geometry::projections::detail::tcea::base_tcea_spheroid::fwd(Parameters const & par,T const & lp_lon,T const & lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 61–65

```
63 Записывает в xy_x значение cos(lp_lat) * sin(lp_lon) / par.k0
64 Записывает в xy_y значение par.k0 * (atan2(tan(lp_lat), cos(lp_lon)) - par.phi0)
```

<a id="sym-1655825"></a>

## boost::geometry::projections::detail::tcea::base_tcea_spheroid::inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/tcea.hpp, строка 69 · function

```
void boost::geometry::projections::detail::tcea::base_tcea_spheroid::inv(Parameters const & par,T xy_x,T xy_y,T & lp_lon,T & lp_lat) const
```

AST · строки 69–78

```
71 Объявляет — T t;
73 Записывает в xy_y значение xy_y / par.k0 + par.phi0
74 Обновляет xy_x операцией *= с par.k0
75 Записывает в t значение sqrt(1. - xy_x * xy_x)
76 Записывает в lp_lat значение asin(t * sin(xy_y))
77 Записывает в lp_lon значение atan2(xy_x, t * cos(xy_y))
```

<a id="sym-1655826"></a>

## boost::geometry::projections::detail::tcea::base_tcea_spheroid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/tcea.hpp, строка 80 · function

```
std::string boost::geometry::projections::detail::tcea::base_tcea_spheroid::get_name()
```

AST · строки 80–83

```
82 Возвращает "tcea_spheroid"
```

<a id="sym-1655827"></a>

## boost::geometry::projections::detail::tcea::setup_tcea

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/tcea.hpp, строка 89 · function

```
void boost::geometry::projections::detail::tcea::setup_tcea(Parameters & par)
```

AST · строки 89–92

```
91 Записывает в par.es значение 0.
```

<a id="sym-1655828"></a>

## boost::geometry::projections::tcea_spheroid::tcea_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/tcea.hpp, строка 113 · function

```
boost::geometry::projections::tcea_spheroid::tcea_spheroid(Params const &,Parameters & par)
```

Передаёт управление detail::tcea::setup_tcea с аргументами par. Сам вызов записан как отдельная инструкция.

AST · строки 113–116

```
115 Вызывает detail::tcea::setup_tcea(par)
```

<a id="sym-1655829"></a>

## boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/tcea.hpp, строка 124 · function

```
boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI(srs::spar::proj_tcea,tcea_spheroid)
```

Текст тела в диапазоне Ctags · строки 124–132

```
131 Строка реализации — BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(tcea, tcea_entry)
```

<a id="sym-1655830"></a>

## boost::geometry::projections::detail::tmerc::FC1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/tmerc.hpp, строка 71 · function

```
T boost::geometry::projections::detail::tmerc::FC1()
```

AST · строки 71–71

```
71 Возвращает 1.
```

<a id="sym-1655831"></a>

## boost::geometry::projections::detail::tmerc::FC2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/tmerc.hpp, строка 73 · function

```
T boost::geometry::projections::detail::tmerc::FC2()
```

AST · строки 73–73

```
73 Возвращает .5
```

<a id="sym-1655832"></a>

## boost::geometry::projections::detail::tmerc::FC3

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/tmerc.hpp, строка 75 · function

```
T boost::geometry::projections::detail::tmerc::FC3()
```

AST · строки 75–75

```
75 Возвращает .16666666666666666666666666666666666666
```

<a id="sym-1655833"></a>

## boost::geometry::projections::detail::tmerc::FC4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/tmerc.hpp, строка 77 · function

```
T boost::geometry::projections::detail::tmerc::FC4()
```

AST · строки 77–77

```
77 Возвращает .08333333333333333333333333333333333333
```

<a id="sym-1655834"></a>

## boost::geometry::projections::detail::tmerc::FC5

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/tmerc.hpp, строка 79 · function

```
T boost::geometry::projections::detail::tmerc::FC5()
```

AST · строки 79–79

```
79 Возвращает .05
```

<a id="sym-1655835"></a>

## boost::geometry::projections::detail::tmerc::FC6

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/tmerc.hpp, строка 81 · function

```
T boost::geometry::projections::detail::tmerc::FC6()
```

AST · строки 81–81

```
81 Возвращает .03333333333333333333333333333333333333
```

<a id="sym-1655836"></a>

## boost::geometry::projections::detail::tmerc::FC7

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/tmerc.hpp, строка 83 · function

```
T boost::geometry::projections::detail::tmerc::FC7()
```

AST · строки 83–83

```
83 Возвращает .02380952380952380952380952380952380952
```

<a id="sym-1655837"></a>

## boost::geometry::projections::detail::tmerc::FC8

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/tmerc.hpp, строка 85 · function

```
T boost::geometry::projections::detail::tmerc::FC8()
```

AST · строки 85–85

```
85 Возвращает .01785714285714285714285714285714285714
```

<a id="sym-1655838"></a>

## boost::geometry::projections::detail::tmerc::base_tmerc_ellipsoid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/tmerc.hpp, строка 114 · function

```
void boost::geometry::projections::detail::tmerc::base_tmerc_ellipsoid::fwd(Parameters const & par,T const & lp_lon,T const & lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 114–162

```
116 Объявляет — static const T half_pi = detail::half_pi<T>();
117 Объявляет — static const T FC1 = tmerc::FC1<T>();
118 Объявляет — static const T FC2 = tmerc::FC2<T>();
119 Объявляет — static const T FC3 = tmerc::FC3<T>();
120 Объявляет — static const T FC4 = tmerc::FC4<T>();
121 Объявляет — static const T FC5 = tmerc::FC5<T>();
122 Объявляет — static const T FC6 = tmerc::FC6<T>();
123 Объявляет — static const T FC7 = tmerc::FC7<T>();
124 Объявляет — static const T FC8 = tmerc::FC8<T>();
126 Объявляет — T al, als, n, cosphi, sinphi, t;
135 Если ( lp_lon < -half_pi || lp_lon > half_pi )
137   Записывает в xy_x значение HUGE_VAL
138   Записывает в xy_y значение HUGE_VAL
139   Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_lat_or_lon_exceed_limit) )
140   Завершает вызов без значения
143 Записывает в sinphi значение sin(lp_lat)
144 Записывает в cosphi значение cos(lp_lat)
145 Записывает в t значение fabs(cosphi) > 1e-10 ? sinphi/cosphi : 0.
146 Обновляет t операцией *= с t
147 Записывает в al значение cosphi * lp_lon
148 Записывает в als значение al * al
149 Обновляет al операцией /= с sqrt(1. - par.es * sinphi * sinphi)
150 Записывает в n значение this->m_proj_parm.esp * cosphi * cosphi
151 Записывает в xy_x значение par.k0 * al * (FC1 + FC3 * als * (1. - t + n + FC5 * als * (5. + t * (t - 18.) + n * (14. - 58. * t) + FC7 * als * (61. + t * ( t * (179. - t) - 479. ) ) )))
156 Записывает в xy_y значение par.k0 * (pj_mlfn(lp_lat, sinphi, cosphi, this->m_proj_parm.en) - this->m_proj_parm.ml0 + sinphi * al * lp_lon * FC2 * ( 1. + FC4 * als * (5. - t + n * (9. + 4. * n) + FC6 * als * (61. + t * (t - 58.) + n * (270. - 330 * t) + FC8 * als * (1385. + t * ( t * (543. - t) - 3111.) ) ))))
```

<a id="sym-1655839"></a>

## boost::geometry::projections::detail::tmerc::base_tmerc_ellipsoid::inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/tmerc.hpp, строка 166 · function

```
void boost::geometry::projections::detail::tmerc::base_tmerc_ellipsoid::inv(Parameters const & par,T const & xy_x,T const & xy_y,T & lp_lon,T & lp_lat) const
```

AST · строки 166–205

```
168 Объявляет — static const T half_pi = detail::half_pi<T>();
169 Объявляет — static const T FC1 = tmerc::FC1<T>();
170 Объявляет — static const T FC2 = tmerc::FC2<T>();
171 Объявляет — static const T FC3 = tmerc::FC3<T>();
172 Объявляет — static const T FC4 = tmerc::FC4<T>();
173 Объявляет — static const T FC5 = tmerc::FC5<T>();
174 Объявляет — static const T FC6 = tmerc::FC6<T>();
175 Объявляет — static const T FC7 = tmerc::FC7<T>();
176 Объявляет — static const T FC8 = tmerc::FC8<T>();
178 Объявляет — T n, con, cosphi, d, ds, sinphi, t;
180 Записывает в lp_lat значение pj_inv_mlfn(this->m_proj_parm.ml0 + xy_y / par.k0, par.es, this->m_proj_parm.en)
181 Если (fabs(lp_lat) >= half_pi)
182   Записывает в lp_lat значение xy_y < 0. ? -half_pi : half_pi
183   Записывает в lp_lon значение 0.
184 Иначе
185   Записывает в sinphi значение sin(lp_lat)
186   Записывает в cosphi значение cos(lp_lat)
187   Записывает в t значение fabs(cosphi) > 1e-10 ? sinphi/cosphi : 0.
188   Записывает в n значение this->m_proj_parm.esp * cosphi * cosphi
189   Записывает в d значение xy_x * sqrt(con = 1. - par.es * sinphi * sinphi) / par.k0
190   Обновляет con операцией *= с t
191   Обновляет t операцией *= с t
192   Записывает в ds значение d * d
193   Обновляет lp_lat операцией -= с (con * ds / (1.-par.es)) * FC2 * (1. - ds * FC4 * (5. + t * (3. - 9. * n) + n * (1. - 4 * n) - ds * FC6 * (61. + t * (90. - 252. * n + 45. * t) + 46. * n - ds * FC8 * (1385. + t * (3633. + t * (4095. + 1574. * t)) ) )))
199   Записывает в lp_lon значение d*(FC1 - ds*FC3*( 1. + 2.*t + n - ds*FC5*(5. + t*(28. + 24.*t + 8.*n) + 6.*n - ds * FC7 * (61. + t * (662. + t * (1320. + 720. * t)) ) ))) / cosphi
```

<a id="sym-1655840"></a>

## boost::geometry::projections::detail::tmerc::base_tmerc_ellipsoid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/tmerc.hpp, строка 207 · function

```
std::string boost::geometry::projections::detail::tmerc::base_tmerc_ellipsoid::get_name()
```

AST · строки 207–210

```
209 Возвращает "tmerc_ellipsoid"
```

<a id="sym-1655841"></a>

## boost::geometry::projections::detail::tmerc::base_tmerc_ellipsoid_exact::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/tmerc.hpp, строка 219 · function

```
std::string boost::geometry::projections::detail::tmerc::base_tmerc_ellipsoid_exact::get_name()
```

AST · строки 219–222

```
221 Возвращает "tmerc_ellipsoid"
```

<a id="sym-1655842"></a>

## boost::geometry::projections::detail::tmerc::base_tmerc_ellipsoid_exact::gatg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/tmerc.hpp, строка 226 · function

```
T boost::geometry::projections::detail::tmerc::base_tmerc_ellipsoid_exact::gatg(const T * p1,int len_p1,T B,T cos_2B,T sin_2B)
```

AST · строки 226–239

```
228 Объявляет — T h = 0, h1, h2 = 0;
230 Объявляет — const T two_cos_2B = 2*cos_2B;
231 Объявляет — const T* p = p1 + len_p1;
232 Записывает в h1 значение *--p
233 Цикл с условием — while (p - p1)
234   Записывает в h значение -h2 + two_cos_2B*h1 + *--p
235   Записывает в h2 значение h1
236   Записывает в h1 значение h
238 Возвращает (B + h*sin_2B)
```

<a id="sym-1655843"></a>

## boost::geometry::projections::detail::tmerc::base_tmerc_ellipsoid_exact::clenS

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/tmerc.hpp, строка 243 · function

```
T boost::geometry::projections::detail::tmerc::base_tmerc_ellipsoid_exact::clenS(const T * a,int size,T sin_arg_r,T cos_arg_r,T sinh_arg_i,T cosh_arg_i,T * R,T * I)
```

AST · строки 243–272

```
248 Объявляет — T r, i, hr, hr1, hr2, hi, hi1, hi2;
251 Объявляет — const T* p = a + size;
252 Записывает в r значение 2*cos_arg_r*cosh_arg_i
253 Записывает в i значение -2*sin_arg_r*sinh_arg_i
256 Записывает в hi1 значение hr1 = hi = 0
257 Записывает в hr значение *--p
258 Цикл — for (; a - p;)
259   Записывает в hr2 значение hr1
260   Записывает в hi2 значение hi1
261   Записывает в hr1 значение hr
262   Записывает в hi1 значение hi
263   Записывает в hr значение -hr2 + r*hr1 - i*hi1 + *--p
264   Записывает в hi значение -hi2 + i*hr1 + r*hi1
267 Записывает в r значение sin_arg_r*cosh_arg_i
268 Записывает в i значение cos_arg_r*sinh_arg_i
269 Записывает в *R значение r*hr - i*hi
270 Записывает в *I значение r*hi + i*hr
271 Возвращает *R
```

<a id="sym-1655844"></a>

## boost::geometry::projections::detail::tmerc::base_tmerc_ellipsoid_exact::clens

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/tmerc.hpp, строка 275 · function

```
T boost::geometry::projections::detail::tmerc::base_tmerc_ellipsoid_exact::clens(const T * a,int size,T arg_r)
```

AST · строки 275–292

```
277 Объявляет — T r, hr, hr1, hr2, cos_arg_r;
279 Объявляет — const T* p = a + size;
280 Записывает в cos_arg_r значение cos(arg_r)
281 Записывает в r значение 2*cos_arg_r
284 Записывает в hr1 значение 0
285 Записывает в hr значение *--p
286 Цикл — for (; a - p;)
287   Записывает в hr2 значение hr1
288   Записывает в hr1 значение hr
289   Записывает в hr значение -hr2 + r*hr1 + *--p
291 Возвращает sin(arg_r)*hr
```

<a id="sym-1655845"></a>

## boost::geometry::projections::detail::tmerc::base_tmerc_ellipsoid_exact::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/tmerc.hpp, строка 296 · function

```
void boost::geometry::projections::detail::tmerc::base_tmerc_ellipsoid_exact::fwd(Parameters const &,T const & lp_lon,T const & lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 296–383

```
305 Объявляет — T Cn = gatg (this->m_proj_parm.cbg, proj_etmerc_order, lp_lat, cos(2*lp_lat), sin(2*lp_lat));
308 Объявляет — const T sin_Cn = sin (Cn);
309 Объявляет — const T cos_Cn = cos (Cn);
310 Объявляет — const T sin_Ce = sin (lp_lon);
311 Объявляет — const T cos_Ce = cos (lp_lon);
313 Объявляет — const T cos_Cn_cos_Ce = cos_Cn*cos_Ce;
314 Записывает в Cn значение atan2 (sin_Cn, cos_Cn_cos_Ce)
316 Объявляет — const T inv_denom_tan_Ce = 1. / hypot (sin_Cn, cos_Cn_cos_Ce);
317 Объявляет — const T tan_Ce = sin_Ce*cos_Cn * inv_denom_tan_Ce;
318 Ветка препроцессора — #if 0
320   Объявляет — const T sin_Ce_cos_Cn = sin_Ce*cos_Cn;
321   Объявляет — const T denom = sqrt(1 - sin_Ce_cos_Cn * sin_Ce_cos_Cn);
322   Объявляет — const T tan_Ce = sin_Ce_cos_Cn / denom;
326 Объявляет — T Ce = asinh ( tan_Ce );
342 Объявляет — const T two_inv_denom_tan_Ce = 2 * inv_denom_tan_Ce;
343 Объявляет — const T two_inv_denom_tan_Ce_square = two_inv_denom_tan_Ce * inv_denom_tan_Ce;
344 Объявляет — const T tmp_r = cos_Cn_cos_Ce * two_inv_denom_tan_Ce_square;
345 Объявляет — const T sin_arg_r = sin_Cn * tmp_r;
346 Объявляет — const T cos_arg_r = cos_Cn_cos_Ce * tmp_r - 1;
368 Объявляет — const T sinh_arg_i = tan_Ce * two_inv_denom_tan_Ce;
369 Объявляет — const T cosh_arg_i = two_inv_denom_tan_Ce_square - 1;
371 Объявляет — T dCn, dCe;
372 Обновляет Cn операцией += с clenS (this->m_proj_parm.gtu, proj_etmerc_order, sin_arg_r, cos_arg_r, sinh_arg_i, cosh_arg_i, &dCn, &dCe)
375 Обновляет Ce операцией += с dCe
376 Если (fabs (Ce) <= 2.623395162778)
377   Записывает в xy_y значение this->m_proj_parm.Qn * Cn + this->m_proj_parm.Zb
378   Записывает в xy_x значение this->m_proj_parm.Qn * Ce
379 Иначе
380   Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_tolerance_condition) )
381   Записывает в xy_x значение xy_y = HUGE_VAL
```

<a id="sym-1655846"></a>

## boost::geometry::projections::detail::tmerc::base_tmerc_ellipsoid_exact::inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/tmerc.hpp, строка 387 · function

```
void boost::geometry::projections::detail::tmerc::base_tmerc_ellipsoid_exact::inv(Parameters const &,T const & xy_x,T const & xy_y,T & lp_lon,T & lp_lat) const
```

AST · строки 387–463

```
397 Объявляет — T Cn = (xy_y - this->m_proj_parm.Zb)/this->m_proj_parm.Qn;
398 Объявляет — T Ce = xy_x/this->m_proj_parm.Qn;
400 Если (fabs(Ce) <= 2.623395162778)
402   Объявляет — const T sin_arg_r = sin(2*Cn);
403   Объявляет — const T cos_arg_r = cos(2*Cn);
407   Объявляет — const T exp_2_Ce = exp(2*Ce);
408   Объявляет — const T half_inv_exp_2_Ce = 0.5 / exp_2_Ce;
409   Объявляет — const T sinh_arg_i = 0.5 * exp_2_Ce - half_inv_exp_2_Ce;
410   Объявляет — const T cosh_arg_i = 0.5 * exp_2_Ce + half_inv_exp_2_Ce;
412   Объявляет — T dCn_ignored, dCe;
413   Обновляет Cn операцией += с clenS(this->m_proj_parm.utg, proj_etmerc_order, sin_arg_r, cos_arg_r, sinh_arg_i, cosh_arg_i, &dCn_ignored, &dCe)
416   Обновляет Ce операцией += с dCe
419   Объявляет — const T sin_Cn = sin (Cn);
420   Объявляет — const T cos_Cn = cos (Cn);
422   Ветка препроцессора — #if 0
424     Объявляет — T sin_Ce, cos_Ce;
425     Записывает в Ce значение atan (sinh (Ce))
426     Записывает в sin_Ce значение sin (Ce)
427     Записывает в cos_Ce значение cos (Ce)
428     Записывает в Ce значение atan2 (sin_Ce, cos_Ce*cos_Cn)
429     Записывает в Cn значение atan2 (sin_Cn*cos_Ce, hypot (sin_Ce, cos_Ce*cos_Cn))
430     Ветка препроцессора — #else
441       Объявляет — const T sinhCe = sinh (Ce);
442       Записывает в Ce значение atan2 (sinhCe, cos_Cn)
443       Объявляет — const T modulus_Ce = hypot (sinhCe, cos_Cn);
444       Записывает в Cn значение atan2 (sin_Cn, modulus_Ce)
450   Объявляет — const T tmp = 2 * modulus_Ce / (sinhCe * sinhCe + 1);
451   Объявляет — const T sin_2_Cn = sin_Cn * tmp;
452   Объявляет — const T cos_2_Cn = tmp * modulus_Ce - 1.;
456   Записывает в lp_lat значение gatg (this->m_proj_parm.cgb, proj_etmerc_order, Cn, cos_2_Cn, sin_2_Cn)
457   Записывает в lp_lon значение Ce
459 Иначе
460   Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_tolerance_condition) )
461   Записывает в lp_lat значение lp_lon = HUGE_VAL
```

<a id="sym-1655847"></a>

## boost::geometry::projections::detail::tmerc::base_tmerc_spheroid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/tmerc.hpp, строка 474 · function

```
void boost::geometry::projections::detail::tmerc::base_tmerc_spheroid::fwd(Parameters const & par,T const & lp_lon,T const & lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 474–514

```
476 Объявляет — static const T half_pi = detail::half_pi<T>();
478 Объявляет — T b, cosphi;
487 Если ( lp_lon < -half_pi || lp_lon > half_pi )
489   Записывает в xy_x значение HUGE_VAL
490   Записывает в xy_y значение HUGE_VAL
491   Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_lat_or_lon_exceed_limit) )
492   Завершает вызов без значения
495 Записывает в cosphi значение cos(lp_lat)
496 Записывает в b значение cosphi * sin(lp_lon)
497 Если (fabs(fabs(b) - 1.) <= epsilon10)
498   Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_tolerance_condition) )
500 Записывает в xy_x значение this->m_proj_parm.ml0 * log((1. + b) / (1. - b))
501 Записывает в xy_y значение cosphi * cos(lp_lon) / sqrt(1. - b * b)
503 Записывает в b значение fabs( xy_y )
504 Если (b >= 1.)
505   Если ((b - 1.) > epsilon10)
506     Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_tolerance_condition) )
507   Иначе
507     Записывает в xy_y значение 0.
508 Иначе
509   Записывает в xy_y значение acos(xy_y)
511 Если (lp_lat < 0.)
512   Записывает в xy_y значение -xy_y
513 Записывает в xy_y значение this->m_proj_parm.esp * (xy_y - par.phi0)
```

<a id="sym-1655848"></a>

## boost::geometry::projections::detail::tmerc::base_tmerc_spheroid::inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/tmerc.hpp, строка 518 · function

```
void boost::geometry::projections::detail::tmerc::base_tmerc_spheroid::inv(Parameters const & par,T const & xy_x,T const & xy_y,T & lp_lon,T & lp_lat) const
```

AST · строки 518–531

```
520 Объявляет — T h, g;
522 Записывает в h значение exp(xy_x / this->m_proj_parm.esp)
523 Записывает в g значение .5 * (h - 1. / h)
524 Записывает в h значение cos(par.phi0 + xy_y / this->m_proj_parm.esp)
525 Записывает в lp_lat значение asin(sqrt((1. - h * h) / (1. + g * g)))
528 Если (xy_y < 0. && -lp_lat+par.phi0 < 0.0)
528   Записывает в lp_lat значение -lp_lat
530 Записывает в lp_lon значение (g != 0.0 || h != 0.0) ? atan2(g, h) : 0.
```

<a id="sym-1655849"></a>

## boost::geometry::projections::detail::tmerc::base_tmerc_spheroid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/tmerc.hpp, строка 533 · function

```
std::string boost::geometry::projections::detail::tmerc::base_tmerc_spheroid::get_name()
```

AST · строки 533–536

```
535 Возвращает "tmerc_spheroid"
```

<a id="sym-1655850"></a>

## boost::geometry::projections::detail::tmerc::setup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/tmerc.hpp, строка 541 · function

```
void boost::geometry::projections::detail::tmerc::setup(Parameters const & par,par_tmerc<T> & proj_parm)
```

AST · строки 541–551

```
543 Если (par.es != 0.0)
544   Записывает в proj_parm.en значение pj_enfn<T>(par.es)
545   Записывает в proj_parm.ml0 значение pj_mlfn(par.phi0, sin(par.phi0), cos(par.phi0), proj_parm.en)
546   Записывает в proj_parm.esp значение par.es / (1. - par.es)
547 Иначе
548   Записывает в proj_parm.esp значение par.k0
549   Записывает в proj_parm.ml0 значение .5 * proj_parm.esp
```

<a id="sym-1655851"></a>

## boost::geometry::projections::detail::tmerc::setup_exact

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/tmerc.hpp, строка 554 · function

```
void boost::geometry::projections::detail::tmerc::setup_exact(Parameters const & par,par_tmerc_exact<T> & proj_parm)
```

AST · строки 554–631

```
556 Вызывает assert( par.es > 0 )
560 Объявляет — const T n = pow(tan(asin(par.e)/2),2);
561 Объявляет — T np = n;
568 Записывает в proj_parm.cgb[0] значение n*( 2 + n*(-2/3.0 + n*(-2 + n*(116/45.0 + n*(26/45.0 + n*(-2854/675.0 ))))))
570 Записывает в proj_parm.cbg[0] значение n*(-2 + n*( 2/3.0 + n*( 4/3.0 + n*(-82/45.0 + n*(32/45.0 + n*( 4642/4725.0))))))
572 Обновляет np операцией *= с n
573 Записывает в proj_parm.cgb[1] значение np*(7/3.0 + n*( -8/5.0 + n*(-227/45.0 + n*(2704/315.0 + n*( 2323/945.0)))))
575 Записывает в proj_parm.cbg[1] значение np*(5/3.0 + n*(-16/15.0 + n*( -13/9.0 + n*( 904/315.0 + n*(-1522/945.0)))))
577 Обновляет np операцией *= с n
579 Записывает в proj_parm.cgb[2] значение np*( 56/15.0 + n*(-136/35.0 + n*(-1262/105.0 + n*( 73814/2835.0))))
581 Записывает в proj_parm.cbg[2] значение np*(-26/15.0 + n*( 34/21.0 + n*( 8/5.0 + n*(-12686/2835.0))))
583 Обновляет np операцией *= с n
585 Записывает в proj_parm.cgb[3] значение np*(4279/630.0 + n*(-332/35.0 + n*(-399572/14175.0)))
586 Записывает в proj_parm.cbg[3] значение np*(1237/630.0 + n*( -12/5.0 + n*( -24832/14175.0)))
587 Обновляет np операцией *= с n
588 Записывает в proj_parm.cgb[4] значение np*(4174/315.0 + n*(-144838/6237.0 ))
589 Записывает в proj_parm.cbg[4] значение np*(-734/315.0 + n*( 109598/31185.0))
590 Обновляет np операцией *= с n
591 Записывает в proj_parm.cgb[5] значение np*(601676/22275.0 )
592 Записывает в proj_parm.cbg[5] значение np*(444337/155925.0)
596 Записывает в np значение n*n
598 Записывает в proj_parm.Qn значение par.k0/(1 + n) * (1 + np*(1/4.0 + np*(1/64.0 + np/256.0)))
602 Записывает в proj_parm.utg[0] значение n*(-0.5 + n*( 2/3.0 + n*(-37/96.0 + n*( 1/360.0 + n*( 81/512.0 + n*(-96199/604800.0))))))
604 Записывает в proj_parm.gtu[0] значение n*( 0.5 + n*(-2/3.0 + n*( 5/16.0 + n*(41/180.0 + n*(-127/288.0 + n*( 7891/37800.0 ))))))
606 Записывает в proj_parm.utg[1] значение np*(-1/48.0 + n*(-1/15.0 + n*(437/1440.0 + n*(-46/105.0 + n*( 1118711/3870720.0)))))
608 Записывает в proj_parm.gtu[1] значение np*(13/48.0 + n*(-3/5.0 + n*(557/1440.0 + n*(281/630.0 + n*(-1983433/1935360.0)))))
610 Обновляет np операцией *= с n
611 Записывает в proj_parm.utg[2] значение np*(-17/480.0 + n*( 37/840.0 + n*( 209/4480.0 + n*( -5569/90720.0 ))))
613 Записывает в proj_parm.gtu[2] значение np*( 61/240.0 + n*(-103/140.0 + n*(15061/26880.0 + n*(167603/181440.0))))
615 Обновляет np операцией *= с n
616 Записывает в proj_parm.utg[3] значение np*(-4397/161280.0 + n*( 11/504.0 + n*( 830251/7257600.0)))
617 Записывает в proj_parm.gtu[3] значение np*(49561/161280.0 + n*(-179/168.0 + n*(6601661/7257600.0)))
618 Обновляет np операцией *= с n
619 Записывает в proj_parm.utg[4] значение np*(-4583/161280.0 + n*( 108847/3991680.0))
620 Записывает в proj_parm.gtu[4] значение np*(34729/80640.0 + n*(-3418889/1995840.0))
621 Обновляет np операцией *= с n
622 Записывает в proj_parm.utg[5] значение np*(-20648693/638668800.0)
623 Записывает в proj_parm.gtu[5] значение np*(212378941/319334400.0)
626 Объявляет — const T Z = base_tmerc_ellipsoid_exact<T, Parameters>::gatg (proj_parm.cbg, proj_etmerc_order, par.phi0, cos(2*par.phi0), sin(2*par.phi0));
630 Записывает в proj_parm.Zb значение - proj_parm.Qn*(Z + base_tmerc_ellipsoid_exact<T, Parameters>::clens(proj_parm.gtu, proj_etmerc_order, 2*Z))
```

<a id="sym-1655852"></a>

## boost::geometry::projections::tmerc_ellipsoid::tmerc_ellipsoid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/tmerc.hpp, строка 665 · function

```
boost::geometry::projections::tmerc_ellipsoid::tmerc_ellipsoid(Params const &,Parameters const & par)
```

Передаёт управление detail::tmerc::setup_exact с аргументами par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 665–668

```
667 Вызывает detail::tmerc::setup_exact(par, this->m_proj_parm)
```

<a id="sym-1655853"></a>

## boost::geometry::projections::tmerc_spheroid::tmerc_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/tmerc.hpp, строка 688 · function

```
boost::geometry::projections::tmerc_spheroid::tmerc_spheroid(Params const &,Parameters const & par)
```

Передаёт управление detail::tmerc::setup с аргументами par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 688–691

```
690 Вызывает detail::tmerc::setup(par, this->m_proj_parm)
```

<a id="sym-1655854"></a>

## boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/tmerc.hpp, строка 699 · function

```
boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI2(srs::spar::proj_tmerc,tmerc_spheroid,tmerc_ellipsoid)
```

Текст тела в диапазоне Ctags · строки 699–707

```
706 Строка реализации — BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(tmerc, tmerc_entry)
```

<a id="sym-1655855"></a>

## boost::geometry::projections::detail::tpeqd::base_tpeqd_spheroid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/tpeqd.hpp, строка 75 · function

```
void boost::geometry::projections::detail::tpeqd::base_tpeqd_spheroid::fwd(Parameters const &,T const & lp_lon,T const & lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 75–91

```
77 Объявляет — T t, z1, z2, dl1, dl2, sp, cp;
79 Записывает в sp значение sin(lp_lat)
80 Записывает в cp значение cos(lp_lat)
81 Записывает в z1 значение aacos(this->m_proj_parm.sp1 * sp + this->m_proj_parm.cp1 * cp * cos(dl1 = lp_lon + this->m_proj_parm.dlam2))
82 Записывает в z2 значение aacos(this->m_proj_parm.sp2 * sp + this->m_proj_parm.cp2 * cp * cos(dl2 = lp_lon - this->m_proj_parm.dlam2))
83 Обновляет z1 операцией *= с z1
84 Обновляет z2 операцией *= с z2
86 Записывает в xy_x значение this->m_proj_parm.r2z0 * (t = z1 - z2)
87 Записывает в t значение this->m_proj_parm.z02 - t
88 Записывает в xy_y значение this->m_proj_parm.r2z0 * asqrt(4. * this->m_proj_parm.z02 * z2 - t * t)
89 Если ((this->m_proj_parm.ccs * sp - cp * (this->m_proj_parm.cs * sin(dl1) - this->m_proj_parm.sc * sin(dl2))) < 0.)
90   Записывает в xy_y значение -xy_y
```

<a id="sym-1655856"></a>

## boost::geometry::projections::detail::tpeqd::base_tpeqd_spheroid::inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/tpeqd.hpp, строка 95 · function

```
void boost::geometry::projections::detail::tpeqd::base_tpeqd_spheroid::inv(Parameters const &,T const & xy_x,T const & xy_y,T & lp_lon,T & lp_lat) const
```

AST · строки 95–112

```
97 Объявляет — T cz1, cz2, s, d, cp, sp;
99 Записывает в cz1 значение cos(boost::math::hypot(xy_y, xy_x + this->m_proj_parm.hz0))
100 Записывает в cz2 значение cos(boost::math::hypot(xy_y, xy_x - this->m_proj_parm.hz0))
101 Записывает в s значение cz1 + cz2
102 Записывает в d значение cz1 - cz2
103 Записывает в lp_lon значение - atan2(d, (s * this->m_proj_parm.thz0))
104 Записывает в lp_lat значение aacos(boost::math::hypot(this->m_proj_parm.thz0 * s, d) * this->m_proj_parm.rhshz0)
105 Если ( xy_y < 0. )
106   Записывает в lp_lat значение - lp_lat
108 Записывает в sp значение sin(lp_lat)
109 Записывает в cp значение cos(lp_lat)
110 Записывает в lp_lat значение aasin(this->m_proj_parm.sa * sp + this->m_proj_parm.ca * cp * (s = cos(lp_lon -= this->m_proj_parm.lp)))
111 Записывает в lp_lon значение atan2(cp * sin(lp_lon), this->m_proj_parm.sa * cp * s - this->m_proj_parm.ca * sp) + this->m_proj_parm.lamc
```

<a id="sym-1655857"></a>

## boost::geometry::projections::detail::tpeqd::base_tpeqd_spheroid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/tpeqd.hpp, строка 114 · function

```
std::string boost::geometry::projections::detail::tpeqd::base_tpeqd_spheroid::get_name()
```

AST · строки 114–117

```
116 Возвращает "tpeqd_spheroid"
```

<a id="sym-1655858"></a>

## boost::geometry::projections::detail::tpeqd::setup_tpeqd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/tpeqd.hpp, строка 123 · function

```
void boost::geometry::projections::detail::tpeqd::setup_tpeqd(Params const & params,Parameters & par,par_tpeqd<T> & proj_parm)
```

AST · строки 123–161

```
125 Объявляет — T lam_1, lam_2, phi_1, phi_2, A12, pp;
128 Записывает в phi_1 значение pj_get_param_r<T, srs::spar::lat_1>(params, "lat_1", srs::dpar::lat_1)
129 Записывает в lam_1 значение pj_get_param_r<T, srs::spar::lon_1>(params, "lon_1", srs::dpar::lon_1)
130 Записывает в phi_2 значение pj_get_param_r<T, srs::spar::lat_2>(params, "lat_2", srs::dpar::lat_2)
131 Записывает в lam_2 значение pj_get_param_r<T, srs::spar::lon_2>(params, "lon_2", srs::dpar::lon_2)
133 Если (phi_1 == phi_2 && lam_1 == lam_2)
134   Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_control_point_no_dist) )
136 Записывает в par.lam0 значение adjlon(0.5 * (lam_1 + lam_2))
137 Записывает в proj_parm.dlam2 значение adjlon(lam_2 - lam_1)
139 Записывает в proj_parm.cp1 значение cos(phi_1)
140 Записывает в proj_parm.cp2 значение cos(phi_2)
141 Записывает в proj_parm.sp1 значение sin(phi_1)
142 Записывает в proj_parm.sp2 значение sin(phi_2)
143 Записывает в proj_parm.cs значение proj_parm.cp1 * proj_parm.sp2
144 Записывает в proj_parm.sc значение proj_parm.sp1 * proj_parm.cp2
145 Записывает в proj_parm.ccs значение proj_parm.cp1 * proj_parm.cp2 * sin(proj_parm.dlam2)
146 Записывает в proj_parm.z02 значение aacos(proj_parm.sp1 * proj_parm.sp2 + proj_parm.cp1 * proj_parm.cp2 * cos(proj_parm.dlam2))
147 Записывает в proj_parm.hz0 значение .5 * proj_parm.z02
148 Записывает в A12 значение atan2(proj_parm.cp2 * sin(proj_parm.dlam2), proj_parm.cp1 * proj_parm.sp2 - proj_parm.sp1 * proj_parm.cp2 * cos(proj_parm.dlam2))
150 Записывает в proj_parm.ca значение cos(pp = aasin(proj_parm.cp1 * sin(A12)))
151 Записывает в proj_parm.sa значение sin(pp)
152 Записывает в proj_parm.lp значение adjlon(atan2(proj_parm.cp1 * cos(A12), proj_parm.sp1) - proj_parm.hz0)
153 Обновляет proj_parm.dlam2 операцией *= с .5
154 Записывает в proj_parm.lamc значение geometry::math::half_pi<T>() - atan2(sin(A12) * proj_parm.sp1, cos(A12)) - proj_parm.dlam2
155 Записывает в proj_parm.thz0 значение tan(proj_parm.hz0)
156 Записывает в proj_parm.rhshz0 значение .5 / sin(proj_parm.hz0)
157 Записывает в proj_parm.r2z0 значение 0.5 / proj_parm.z02
158 Обновляет proj_parm.z02 операцией *= с proj_parm.z02
160 Записывает в par.es значение 0.
```

<a id="sym-1655859"></a>

## boost::geometry::projections::tpeqd_spheroid::tpeqd_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/tpeqd.hpp, строка 187 · function

```
boost::geometry::projections::tpeqd_spheroid::tpeqd_spheroid(Params const & params,Parameters & par)
```

Передаёт управление detail::tpeqd::setup_tpeqd с аргументами params, par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 187–190

```
189 Вызывает detail::tpeqd::setup_tpeqd(params, par, this->m_proj_parm)
```

<a id="sym-1655860"></a>

## boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/tpeqd.hpp, строка 198 · function

```
boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI(srs::spar::proj_tpeqd,tpeqd_spheroid)
```

Текст тела в диапазоне Ctags · строки 198–206

```
205 Строка реализации — BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(tpeqd, tpeqd_entry)
```

<a id="sym-1655861"></a>

## boost::geometry::projections::detail::urm5::base_urm5_spheroid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/urm5.hpp, строка 71 · function

```
void boost::geometry::projections::detail::urm5::base_urm5_spheroid::fwd(Parameters const &,T const & lp_lon,T lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 71–79

```
73 Объявляет — T t;
75 Записывает в t значение lp_lat = aasin(this->m_proj_parm.n * sin(lp_lat))
76 Записывает в xy_x значение this->m_proj_parm.m * lp_lon * cos(lp_lat)
77 Обновляет t операцией *= с t
78 Записывает в xy_y значение lp_lat * (1. + t * this->m_proj_parm.q3) * this->m_proj_parm.rmn
```

<a id="sym-1655862"></a>

## boost::geometry::projections::detail::urm5::base_urm5_spheroid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/urm5.hpp, строка 81 · function

```
std::string boost::geometry::projections::detail::urm5::base_urm5_spheroid::get_name()
```

AST · строки 81–84

```
83 Возвращает "urm5_spheroid"
```

<a id="sym-1655863"></a>

## boost::geometry::projections::detail::urm5::setup_urm5

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/urm5.hpp, строка 90 · function

```
void boost::geometry::projections::detail::urm5::setup_urm5(Params const & params,Parameters & par,par_urm5<T> & proj_parm)
```

AST · строки 90–107

```
92 Объявляет — T alpha, t;
94 Если (pj_param_f<srs::spar::n>(params, "n", srs::dpar::n, proj_parm.n))
95   Если (proj_parm.n <= 0. || proj_parm.n > 1.)
96     Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_n_out_of_range) )
97 Иначе
98   Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_n_out_of_range) )
100 Записывает в proj_parm.q3 значение pj_get_param_f<T, srs::spar::q>(params, "q", srs::dpar::q) / 3.
101 Записывает в alpha значение pj_get_param_r<T, srs::spar::alpha>(params, "alpha", srs::dpar::alpha)
102 Записывает в t значение proj_parm.n * sin(alpha)
103 Записывает в proj_parm.m значение cos(alpha) / sqrt(1. - t * t)
104 Записывает в proj_parm.rmn значение 1. / (proj_parm.m * proj_parm.n)
106 Записывает в par.es значение 0.
```

<a id="sym-1655864"></a>

## boost::geometry::projections::urm5_spheroid::urm5_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/urm5.hpp, строка 133 · function

```
boost::geometry::projections::urm5_spheroid::urm5_spheroid(Params const & params,Parameters & par)
```

Передаёт управление detail::urm5::setup_urm5 с аргументами params, par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 133–136

```
135 Вызывает detail::urm5::setup_urm5(params, par, this->m_proj_parm)
```

<a id="sym-1655865"></a>

## boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_F

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/urm5.hpp, строка 144 · function

```
boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_F(srs::spar::proj_urm5,urm5_spheroid)
```

Текст тела в диапазоне Ctags · строки 144–152

```
151 Строка реализации — BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(urm5, urm5_entry)
```

<a id="sym-1655866"></a>

## boost::geometry::projections::detail::urmfps::base_urmfps_spheroid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/urmfps.hpp, строка 75 · function

```
void boost::geometry::projections::detail::urmfps::base_urmfps_spheroid::fwd(Parameters const &,T const & lp_lon,T lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 75–80

```
77 Записывает в lp_lat значение aasin(this->m_proj_parm.n * sin(lp_lat))
78 Записывает в xy_x значение C_x * lp_lon * cos(lp_lat)
79 Записывает в xy_y значение this->m_proj_parm.C_y * lp_lat
```

<a id="sym-1655867"></a>

## boost::geometry::projections::detail::urmfps::base_urmfps_spheroid::inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/urmfps.hpp, строка 84 · function

```
void boost::geometry::projections::detail::urmfps::base_urmfps_spheroid::inv(Parameters const &,T const & xy_x,T xy_y,T & lp_lon,T & lp_lat) const
```

AST · строки 84–89

```
86 Обновляет xy_y операцией /= с this->m_proj_parm.C_y
87 Записывает в lp_lat значение aasin(sin(xy_y) / this->m_proj_parm.n)
88 Записывает в lp_lon значение xy_x / (C_x * cos(xy_y))
```

<a id="sym-1655868"></a>

## boost::geometry::projections::detail::urmfps::base_urmfps_spheroid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/urmfps.hpp, строка 91 · function

```
std::string boost::geometry::projections::detail::urmfps::base_urmfps_spheroid::get_name()
```

AST · строки 91–94

```
93 Возвращает "urmfps_spheroid"
```

<a id="sym-1655869"></a>

## boost::geometry::projections::detail::urmfps::setup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/urmfps.hpp, строка 99 · function

```
void boost::geometry::projections::detail::urmfps::setup(Parameters & par,par_urmfps<T> & proj_parm)
```

AST · строки 99–103

```
101 Записывает в proj_parm.C_y значение Cy / proj_parm.n
102 Записывает в par.es значение 0.
```

<a id="sym-1655870"></a>

## boost::geometry::projections::detail::urmfps::setup_urmfps

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/urmfps.hpp, строка 108 · function

```
void boost::geometry::projections::detail::urmfps::setup_urmfps(Params const & params,Parameters & par,par_urmfps<T> & proj_parm)
```

AST · строки 108–117

```
110 Если (pj_param_f<srs::spar::n>(params, "n", srs::dpar::n, proj_parm.n))
111   Если (proj_parm.n <= 0. || proj_parm.n > 1.)
112     Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_n_out_of_range) )
113 Иначе
114   Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_n_out_of_range) )
116 Вызывает setup(par, proj_parm)
```

<a id="sym-1655871"></a>

## boost::geometry::projections::detail::urmfps::setup_wag1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/urmfps.hpp, строка 121 · function

```
void boost::geometry::projections::detail::urmfps::setup_wag1(Parameters & par,par_urmfps<T> & proj_parm)
```

AST · строки 121–125

```
123 Записывает в proj_parm.n значение 0.8660254037844386467637231707
124 Вызывает setup(par, proj_parm)
```

<a id="sym-1655872"></a>

## boost::geometry::projections::urmfps_spheroid::urmfps_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/urmfps.hpp, строка 148 · function

```
boost::geometry::projections::urmfps_spheroid::urmfps_spheroid(Params const & params,Parameters & par)
```

Передаёт управление detail::urmfps::setup_urmfps с аргументами params, par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 148–151

```
150 Вызывает detail::urmfps::setup_urmfps(params, par, this->m_proj_parm)
```

<a id="sym-1655873"></a>

## boost::geometry::projections::wag1_spheroid::wag1_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/urmfps.hpp, строка 170 · function

```
boost::geometry::projections::wag1_spheroid::wag1_spheroid(Params const &,Parameters & par)
```

Передаёт управление detail::urmfps::setup_wag1 с аргументами par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 170–173

```
172 Вызывает detail::urmfps::setup_wag1(par, this->m_proj_parm)
```

<a id="sym-1655874"></a>

## boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/urmfps.hpp, строка 181 · function

```
boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI(srs::spar::proj_urmfps,urmfps_spheroid)
```

Текст тела в диапазоне Ctags · строки 181–192

```
190 Строка реализации — BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(urmfps, urmfps_entry)
191 Строка реализации — BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(wag1, wag1_entry)
```

<a id="sym-1655875"></a>

## boost::geometry::projections::detail::vandg::C2_27

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/vandg.hpp, строка 62 · function

```
T boost::geometry::projections::detail::vandg::C2_27()
```

AST · строки 62–62

```
62 Возвращает .07407407407407407407407407407407
```

<a id="sym-1655876"></a>

## boost::geometry::projections::detail::vandg::PI4_3

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/vandg.hpp, строка 64 · function

```
T boost::geometry::projections::detail::vandg::PI4_3()
```

AST · строки 64–64

```
64 Возвращает boost::math::constants::four_thirds_pi<T>()
```

<a id="sym-1655877"></a>

## boost::geometry::projections::detail::vandg::TPISQ

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/vandg.hpp, строка 66 · function

```
T boost::geometry::projections::detail::vandg::TPISQ()
```

AST · строки 66–66

```
66 Возвращает 19.739208802178717237668981999752
```

<a id="sym-1655878"></a>

## boost::geometry::projections::detail::vandg::HPISQ

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/vandg.hpp, строка 68 · function

```
T boost::geometry::projections::detail::vandg::HPISQ()
```

AST · строки 68–68

```
68 Возвращает 4.9348022005446793094172454999381
```

<a id="sym-1655879"></a>

## boost::geometry::projections::detail::vandg::base_vandg_spheroid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/vandg.hpp, строка 75 · function

```
void boost::geometry::projections::detail::vandg::base_vandg_spheroid::fwd(Parameters const &,T const & lp_lon,T const & lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 75–116

```
77 Объявляет — static const T half_pi = detail::half_pi<T>();
78 Объявляет — static const T pi = detail::pi<T>();
80 Объявляет — T al, al2, g, g2, p2;
82 Записывает в p2 значение fabs(lp_lat / half_pi)
83 Если ((p2 - tolerance) > 1.)
84   Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_tolerance_condition) )
86 Если (p2 > 1.)
87   Записывает в p2 значение 1.
88 Если (fabs(lp_lat) <= tolerance)
89   Записывает в xy_x значение lp_lon
90   Записывает в xy_y значение 0.
91 Иначе
91   Если (fabs(lp_lon) <= tolerance || fabs(p2 - 1.) < tolerance)
92     Записывает в xy_x значение 0.
93     Записывает в xy_y значение pi * tan(.5 * asin(p2))
94     Если (lp_lat < 0.)
94       Записывает в xy_y значение -xy_y
95   Иначе
96     Записывает в al значение .5 * fabs(pi / lp_lon - lp_lon / pi)
97     Записывает в al2 значение al * al
98     Записывает в g значение sqrt(1. - p2 * p2)
99     Записывает в g значение g / (p2 + g - 1.)
100     Записывает в g2 значение g * g
101     Записывает в p2 значение g * (2. / p2 - 1.)
102     Записывает в p2 значение p2 * p2
103     Записывает в xy_x значение g - p2
103     Записывает в g значение p2 + al2
104     Записывает в xy_x значение pi * (al * xy_x + sqrt(al2 * xy_x * xy_x - g * (g2 - p2))) / g
105     Если (lp_lon < 0.)
105       Записывает в xy_x значение -xy_x
106     Записывает в xy_y значение fabs(xy_x / pi)
107     Записывает в xy_y значение 1. - xy_y * (xy_y + 2. * al)
108     Если (xy_y < -tolerance)
109       Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_tolerance_condition) )
111     Если (xy_y < 0.)
112       Записывает в xy_y значение 0.
113     Иначе
114       Записывает в xy_y значение sqrt(xy_y) * (lp_lat < 0. ? -pi : pi)
```

<a id="sym-1655880"></a>

## boost::geometry::projections::detail::vandg::base_vandg_spheroid::inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/vandg.hpp, строка 120 · function

```
void boost::geometry::projections::detail::vandg::base_vandg_spheroid::inv(Parameters const &,T const & xy_x,T const & xy_y,T & lp_lon,T & lp_lat) const
```

AST · строки 120–163

```
122 Объявляет — static const T half_pi = detail::half_pi<T>();
123 Объявляет — static const T pi = detail::pi<T>();
124 Объявляет — static const T pi_sqr = detail::pi_sqr<T>();
125 Объявляет — static const T third = detail::third<T>();
126 Объявляет — static const T two_pi = detail::two_pi<T>();
128 Объявляет — static const T C2_27 = vandg::C2_27<T>();
129 Объявляет — static const T PI4_3 = vandg::PI4_3<T>();
130 Объявляет — static const T TPISQ = vandg::TPISQ<T>();
131 Объявляет — static const T HPISQ = vandg::HPISQ<T>();
133 Объявляет — T t, c0, c1, c2, c3, al, r2, r, m, d, ay, x2, y2;
135 Записывает в x2 значение xy_x * xy_x
136 Если ((ay = fabs(xy_y)) < tolerance)
137   Записывает в lp_lat значение 0.
138   Записывает в t значение x2 * x2 + TPISQ * (x2 + HPISQ)
139   Записывает в lp_lon значение fabs(xy_x) <= tolerance ? 0. : .5 * (x2 - pi_sqr + sqrt(t)) / xy_x
141   Завершает вызов без значения
143 Записывает в y2 значение xy_y * xy_y
144 Записывает в r значение x2 + y2
144 Записывает в r2 значение r * r
145 Записывает в c1 значение - pi * ay * (r + pi_sqr)
146 Записывает в c3 значение r2 + two_pi * (ay * r + pi * (y2 + pi * (ay + half_pi)))
147 Записывает в c2 значение c1 + pi_sqr * (r - 3. * y2)
148 Записывает в c0 значение pi * ay
149 Обновляет c2 операцией /= с c3
150 Записывает в al значение c1 / c3 - third * c2 * c2
151 Записывает в m значение 2. * sqrt(-third * al)
152 Записывает в d значение C2_27 * c2 * c2 * c2 + (c0 * c0 - third * c2 * c1) / c3
153 Если (((t = fabs(d = 3. * d / (al * m))) - tolerance) <= 1.)
154   Записывает в d значение t > 1. ? (d > 0. ? 0. : pi) : acos(d)
155   Записывает в lp_lat значение pi * (m * cos(d * third + PI4_3) - third * c2)
156   Если (xy_y < 0.)
156     Записывает в lp_lat значение -lp_lat
157   Записывает в t значение r2 + TPISQ * (x2 - y2 + HPISQ)
158   Записывает в lp_lon значение fabs(xy_x) <= tolerance ? 0. : .5 * (r - pi_sqr + (t <= 0. ? 0. : sqrt(t))) / xy_x
160 Иначе
161   Вызывает BOOST_THROW_EXCEPTION( projection_exception(error_tolerance_condition) )
```

<a id="sym-1655881"></a>

## boost::geometry::projections::detail::vandg::base_vandg_spheroid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/vandg.hpp, строка 165 · function

```
std::string boost::geometry::projections::detail::vandg::base_vandg_spheroid::get_name()
```

AST · строки 165–168

```
167 Возвращает "vandg_spheroid"
```

<a id="sym-1655882"></a>

## boost::geometry::projections::detail::vandg::setup_vandg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/vandg.hpp, строка 174 · function

```
void boost::geometry::projections::detail::vandg::setup_vandg(Parameters & par)
```

AST · строки 174–177

```
176 Записывает в par.es значение 0.
```

<a id="sym-1655883"></a>

## boost::geometry::projections::vandg_spheroid::vandg_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/vandg.hpp, строка 198 · function

```
boost::geometry::projections::vandg_spheroid::vandg_spheroid(Params const &,Parameters & par)
```

Передаёт управление detail::vandg::setup_vandg с аргументами par. Сам вызов записан как отдельная инструкция.

AST · строки 198–201

```
200 Вызывает detail::vandg::setup_vandg(par)
```

<a id="sym-1655884"></a>

## boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/vandg.hpp, строка 209 · function

```
boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI(srs::spar::proj_vandg,vandg_spheroid)
```

Текст тела в диапазоне Ctags · строки 209–217

```
216 Строка реализации — BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(vandg, vandg_entry)
```

<a id="sym-1655885"></a>

## boost::geometry::projections::detail::vandg2::base_vandg2_spheroid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/vandg2.hpp, строка 73 · function

```
void boost::geometry::projections::detail::vandg2::base_vandg2_spheroid::fwd(Parameters const &,T const & lp_lon,T const & lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 73–103

```
75 Объявляет — static const T pi = detail::pi<T>();
76 Объявляет — static const T two_div_pi = detail::two_div_pi<T>();
78 Объявляет — T x1, at, bt, ct;
80 Записывает в bt значение fabs(two_div_pi * lp_lat)
81 Если ((ct = 1. - bt * bt) < 0.)
82   Записывает в ct значение 0.
83 Иначе
84   Записывает в ct значение sqrt(ct)
85 Если (fabs(lp_lon) < tolerance)
86   Записывает в xy_x значение 0.
87   Записывает в xy_y значение pi * (lp_lat < 0. ? -bt : bt) / (1. + ct)
88 Иначе
89   Записывает в at значение 0.5 * fabs(pi / lp_lon - lp_lon / pi)
90   Если (this->m_proj_parm.vdg3)
91     Записывает в x1 значение bt / (1. + ct)
92     Записывает в xy_x значение pi * (sqrt(at * at + 1. - x1 * x1) - at)
93     Записывает в xy_y значение pi * x1
94   Иначе
95     Записывает в x1 значение (ct * sqrt(1. + at * at) - at * ct * ct) / (1. + at * at * bt * bt)
97     Записывает в xy_x значение pi * x1
98     Записывает в xy_y значение pi * sqrt(1. - x1 * (x1 + 2. * at) + tolerance)
100   Если ( lp_lon < 0.)
100     Записывает в xy_x значение -xy_x
101   Если ( lp_lat < 0.)
101     Записывает в xy_y значение -xy_y
```

<a id="sym-1655886"></a>

## boost::geometry::projections::detail::vandg2::base_vandg2_spheroid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/vandg2.hpp, строка 105 · function

```
std::string boost::geometry::projections::detail::vandg2::base_vandg2_spheroid::get_name()
```

AST · строки 105–108

```
107 Возвращает "vandg2_spheroid"
```

<a id="sym-1655887"></a>

## boost::geometry::projections::detail::vandg2::setup_vandg2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/vandg2.hpp, строка 113 · function

```
void boost::geometry::projections::detail::vandg2::setup_vandg2(par_vandg2 & proj_parm)
```

Выполняет присваивание proj_parm.vdg3 из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 113–116

```
115 Записывает в proj_parm.vdg3 значение false
```

<a id="sym-1655888"></a>

## boost::geometry::projections::detail::vandg2::setup_vandg3

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/vandg2.hpp, строка 120 · function

```
void boost::geometry::projections::detail::vandg2::setup_vandg3(Parameters & par,par_vandg2 & proj_parm)
```

AST · строки 120–124

```
122 Записывает в proj_parm.vdg3 значение true
123 Записывает в par.es значение 0.
```

<a id="sym-1655889"></a>

## boost::geometry::projections::vandg2_spheroid::vandg2_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/vandg2.hpp, строка 146 · function

```
boost::geometry::projections::vandg2_spheroid::vandg2_spheroid(Params const &,Parameters const &)
```

Передаёт управление detail::vandg2::setup_vandg2 с аргументами this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 146–149

```
148 Вызывает detail::vandg2::setup_vandg2(this->m_proj_parm)
```

<a id="sym-1655890"></a>

## boost::geometry::projections::vandg3_spheroid::vandg3_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/vandg2.hpp, строка 169 · function

```
boost::geometry::projections::vandg3_spheroid::vandg3_spheroid(Params const &,Parameters & par)
```

Передаёт управление detail::vandg2::setup_vandg3 с аргументами par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 169–172

```
171 Вызывает detail::vandg2::setup_vandg3(par, this->m_proj_parm)
```

<a id="sym-1655891"></a>

## boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_F

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/vandg2.hpp, строка 180 · function

```
boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_F(srs::spar::proj_vandg2,vandg2_spheroid)
```

Текст тела в диапазоне Ctags · строки 180–191

```
189 Строка реализации — BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(vandg2, vandg2_entry)
190 Строка реализации — BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(vandg3, vandg3_entry)
```

<a id="sym-1655892"></a>

## boost::geometry::projections::detail::vandg4::base_vandg4_spheroid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/vandg4.hpp, строка 66 · function

```
void boost::geometry::projections::detail::vandg4::base_vandg4_spheroid::fwd(Parameters const &,T const & lp_lon,T const & lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 66–102

```
68 Объявляет — static const T half_pi = detail::half_pi<T>();
69 Объявляет — static const T two_div_pi = detail::two_div_pi<T>();
71 Объявляет — T x1, t, bt, ct, ft, bt2, ct2, dt, dt2;
73 Если (fabs(lp_lat) < tolerance)
74   Записывает в xy_x значение lp_lon
75   Записывает в xy_y значение 0.
76 Иначе
76   Если (fabs(lp_lon) < tolerance || fabs(fabs(lp_lat) - half_pi) < tolerance)
77     Записывает в xy_x значение 0.
78     Записывает в xy_y значение lp_lat
79   Иначе
80     Записывает в bt значение fabs(two_div_pi * lp_lat)
81     Записывает в bt2 значение bt * bt
82     Записывает в ct значение 0.5 * (bt * (8. - bt * (2. + bt2)) - 5.) / (bt2 * (bt - 1.))
84     Записывает в ct2 значение ct * ct
85     Записывает в dt значение two_div_pi * lp_lon
86     Записывает в dt значение dt + 1. / dt
87     Записывает в dt значение sqrt(dt * dt - 4.)
88     Если ((fabs(lp_lon) - half_pi) < 0.)
88       Записывает в dt значение -dt
89     Записывает в dt2 значение dt * dt
90     Записывает в x1 значение bt + ct
90     Обновляет x1 операцией *= с x1
91     Записывает в t значение bt + 3.*ct
92     Записывает в ft значение x1 * (bt2 + ct2 * dt2 - 1.) + (1.-bt2) * ( bt2 * (t * t + 4. * ct2) + ct2 * (12. * bt * ct + 4. * ct2) )
95     Записывает в x1 значение (dt*(x1 + ct2 - 1.) + 2.*sqrt(ft)) / (4.* x1 + dt2)
97     Записывает в xy_x значение half_pi * x1
98     Записывает в xy_y значение half_pi * sqrt(1. + dt * fabs(x1) - x1 * x1)
99     Если (lp_lon < 0.)
99       Записывает в xy_x значение -xy_x
100     Если (lp_lat < 0.)
100       Записывает в xy_y значение -xy_y
```

<a id="sym-1655893"></a>

## boost::geometry::projections::detail::vandg4::base_vandg4_spheroid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/vandg4.hpp, строка 104 · function

```
std::string boost::geometry::projections::detail::vandg4::base_vandg4_spheroid::get_name()
```

AST · строки 104–107

```
106 Возвращает "vandg4_spheroid"
```

<a id="sym-1655894"></a>

## boost::geometry::projections::detail::vandg4::setup_vandg4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/vandg4.hpp, строка 113 · function

```
void boost::geometry::projections::detail::vandg4::setup_vandg4(Parameters & par)
```

AST · строки 113–116

```
115 Записывает в par.es значение 0.
```

<a id="sym-1655895"></a>

## boost::geometry::projections::vandg4_spheroid::vandg4_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/vandg4.hpp, строка 138 · function

```
boost::geometry::projections::vandg4_spheroid::vandg4_spheroid(Params const &,Parameters & par)
```

Передаёт управление detail::vandg4::setup_vandg4 с аргументами par. Сам вызов записан как отдельная инструкция.

AST · строки 138–141

```
140 Вызывает detail::vandg4::setup_vandg4(par)
```

<a id="sym-1655896"></a>

## boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_F

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/vandg4.hpp, строка 149 · function

```
boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_F(srs::spar::proj_vandg4,vandg4_spheroid)
```

Текст тела в диапазоне Ctags · строки 149–157

```
156 Строка реализации — BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(vandg4, vandg4_entry)
```

<a id="sym-1655897"></a>

## boost::geometry::projections::detail::wag2::base_wag2_spheroid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/wag2.hpp, строка 68 · function

```
void boost::geometry::projections::detail::wag2::base_wag2_spheroid::fwd(Parameters const &,T const & lp_lon,T lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 68–73

```
70 Записывает в lp_lat значение aasin(C_p1 * sin(C_p2 * lp_lat))
71 Записывает в xy_x значение C_x * lp_lon * cos(lp_lat)
72 Записывает в xy_y значение C_y * lp_lat
```

<a id="sym-1655898"></a>

## boost::geometry::projections::detail::wag2::base_wag2_spheroid::inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/wag2.hpp, строка 77 · function

```
void boost::geometry::projections::detail::wag2::base_wag2_spheroid::inv(Parameters const &,T const & xy_x,T const & xy_y,T & lp_lon,T & lp_lat) const
```

AST · строки 77–82

```
79 Записывает в lp_lat значение xy_y / C_y
80 Записывает в lp_lon значение xy_x / (C_x * cos(lp_lat))
81 Записывает в lp_lat значение aasin(sin(lp_lat) / C_p1) / C_p2
```

<a id="sym-1655899"></a>

## boost::geometry::projections::detail::wag2::base_wag2_spheroid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/wag2.hpp, строка 84 · function

```
std::string boost::geometry::projections::detail::wag2::base_wag2_spheroid::get_name()
```

AST · строки 84–87

```
86 Возвращает "wag2_spheroid"
```

<a id="sym-1655900"></a>

## boost::geometry::projections::detail::wag2::setup_wag2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/wag2.hpp, строка 93 · function

```
void boost::geometry::projections::detail::wag2::setup_wag2(Parameters & par)
```

AST · строки 93–96

```
95 Записывает в par.es значение 0.
```

<a id="sym-1655901"></a>

## boost::geometry::projections::wag2_spheroid::wag2_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/wag2.hpp, строка 117 · function

```
boost::geometry::projections::wag2_spheroid::wag2_spheroid(Params const &,Parameters & par)
```

Передаёт управление detail::wag2::setup_wag2 с аргументами par. Сам вызов записан как отдельная инструкция.

AST · строки 117–120

```
119 Вызывает detail::wag2::setup_wag2(par)
```

<a id="sym-1655902"></a>

## boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/wag2.hpp, строка 128 · function

```
boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI(srs::spar::proj_wag2,wag2_spheroid)
```

Текст тела в диапазоне Ctags · строки 128–136

```
135 Строка реализации — BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(wag2, wag2_entry)
```

<a id="sym-1655903"></a>

## boost::geometry::projections::detail::wag3::base_wag3_spheroid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/wag3.hpp, строка 70 · function

```
void boost::geometry::projections::detail::wag3::base_wag3_spheroid::fwd(Parameters const &,T const & lp_lon,T const & lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 70–76

```
72 Объявляет — static const T two_thirds = detail::two_thirds<T>();
74 Записывает в xy_x значение this->m_proj_parm.C_x * lp_lon * cos(two_thirds * lp_lat)
75 Записывает в xy_y значение lp_lat
```

<a id="sym-1655904"></a>

## boost::geometry::projections::detail::wag3::base_wag3_spheroid::inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/wag3.hpp, строка 80 · function

```
void boost::geometry::projections::detail::wag3::base_wag3_spheroid::inv(Parameters const &,T const & xy_x,T const & xy_y,T & lp_lon,T & lp_lat) const
```

AST · строки 80–86

```
82 Объявляет — static const T two_thirds = detail::two_thirds<T>();
84 Записывает в lp_lat значение xy_y
85 Записывает в lp_lon значение xy_x / (this->m_proj_parm.C_x * cos(two_thirds * lp_lat))
```

<a id="sym-1655905"></a>

## boost::geometry::projections::detail::wag3::base_wag3_spheroid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/wag3.hpp, строка 88 · function

```
std::string boost::geometry::projections::detail::wag3::base_wag3_spheroid::get_name()
```

AST · строки 88–91

```
90 Возвращает "wag3_spheroid"
```

<a id="sym-1655906"></a>

## boost::geometry::projections::detail::wag3::setup_wag3

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/wag3.hpp, строка 97 · function

```
void boost::geometry::projections::detail::wag3::setup_wag3(Params const & params,Parameters & par,par_wag3<T> & proj_parm)
```

AST · строки 97–102

```
99 Объявляет — T const ts = pj_get_param_r<T, srs::spar::lat_ts>(params, "lat_ts", srs::dpar::lat_ts);
100 Записывает в proj_parm.C_x значение cos(ts) / cos(2.*ts/3.)
101 Записывает в par.es значение 0.
```

<a id="sym-1655907"></a>

## boost::geometry::projections::wag3_spheroid::wag3_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/wag3.hpp, строка 125 · function

```
boost::geometry::projections::wag3_spheroid::wag3_spheroid(Params const & params,Parameters & par)
```

Передаёт управление detail::wag3::setup_wag3 с аргументами params, par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 125–128

```
127 Вызывает detail::wag3::setup_wag3(params, par, this->m_proj_parm)
```

<a id="sym-1655908"></a>

## boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/wag3.hpp, строка 136 · function

```
boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI(srs::spar::proj_wag3,wag3_spheroid)
```

Текст тела в диапазоне Ctags · строки 136–144

```
143 Строка реализации — BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(wag3, wag3_entry)
```

<a id="sym-1655909"></a>

## boost::geometry::projections::detail::wag7::base_wag7_spheroid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/wag7.hpp, строка 62 · function

```
void boost::geometry::projections::detail::wag7::base_wag7_spheroid::fwd(Parameters const &,T lp_lon,T const & lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 62–70

```
64 Объявляет — T theta, ct, D;
66 Записывает в theta значение asin(xy_y = 0.90630778703664996 * sin(lp_lat))
67 Записывает в xy_x значение 2.66723 * (ct = cos(theta)) * sin(lp_lon /= 3.)
68 Обновляет xy_y операцией *= с 1.24104 * (D = 1/(sqrt(0.5 * (1 + ct * cos(lp_lon)))))
69 Обновляет xy_x операцией *= с D
```

<a id="sym-1655910"></a>

## boost::geometry::projections::detail::wag7::base_wag7_spheroid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/wag7.hpp, строка 72 · function

```
std::string boost::geometry::projections::detail::wag7::base_wag7_spheroid::get_name()
```

AST · строки 72–75

```
74 Возвращает "wag7_spheroid"
```

<a id="sym-1655911"></a>

## boost::geometry::projections::detail::wag7::setup_wag7

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/wag7.hpp, строка 81 · function

```
void boost::geometry::projections::detail::wag7::setup_wag7(Parameters & par)
```

AST · строки 81–84

```
83 Записывает в par.es значение 0.
```

<a id="sym-1655912"></a>

## boost::geometry::projections::wag7_spheroid::wag7_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/wag7.hpp, строка 106 · function

```
boost::geometry::projections::wag7_spheroid::wag7_spheroid(Params const &,Parameters & par)
```

Передаёт управление detail::wag7::setup_wag7 с аргументами par. Сам вызов записан как отдельная инструкция.

AST · строки 106–109

```
108 Вызывает detail::wag7::setup_wag7(par)
```

<a id="sym-1655913"></a>

## boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_F

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/wag7.hpp, строка 117 · function

```
boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_F(srs::spar::proj_wag7,wag7_spheroid)
```

Текст тела в диапазоне Ctags · строки 117–125

```
124 Строка реализации — BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(wag7, wag7_entry)
```

<a id="sym-1655914"></a>

## boost::geometry::projections::detail::wink1::base_wink1_spheroid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/wink1.hpp, строка 71 · function

```
void boost::geometry::projections::detail::wink1::base_wink1_spheroid::fwd(Parameters const &,T const & lp_lon,T const & lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 71–75

```
73 Записывает в xy_x значение .5 * lp_lon * (this->m_proj_parm.cosphi1 + cos(lp_lat))
74 Записывает в xy_y значение lp_lat
```

<a id="sym-1655915"></a>

## boost::geometry::projections::detail::wink1::base_wink1_spheroid::inv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/wink1.hpp, строка 79 · function

```
void boost::geometry::projections::detail::wink1::base_wink1_spheroid::inv(Parameters const &,T const & xy_x,T const & xy_y,T & lp_lon,T & lp_lat) const
```

AST · строки 79–83

```
81 Записывает в lp_lat значение xy_y
82 Записывает в lp_lon значение 2. * xy_x / (this->m_proj_parm.cosphi1 + cos(lp_lat))
```

<a id="sym-1655916"></a>

## boost::geometry::projections::detail::wink1::base_wink1_spheroid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/wink1.hpp, строка 85 · function

```
std::string boost::geometry::projections::detail::wink1::base_wink1_spheroid::get_name()
```

AST · строки 85–88

```
87 Возвращает "wink1_spheroid"
```

<a id="sym-1655917"></a>

## boost::geometry::projections::detail::wink1::setup_wink1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/wink1.hpp, строка 94 · function

```
void boost::geometry::projections::detail::wink1::setup_wink1(Params const & params,Parameters & par,par_wink1<T> & proj_parm)
```

AST · строки 94–98

```
96 Записывает в proj_parm.cosphi1 значение cos(pj_get_param_r<T, srs::spar::lat_ts>(params, "lat_ts", srs::dpar::lat_ts))
97 Записывает в par.es значение 0.
```

<a id="sym-1655918"></a>

## boost::geometry::projections::wink1_spheroid::wink1_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/wink1.hpp, строка 121 · function

```
boost::geometry::projections::wink1_spheroid::wink1_spheroid(Params const & params,Parameters & par)
```

Передаёт управление detail::wink1::setup_wink1 с аргументами params, par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 121–124

```
123 Вызывает detail::wink1::setup_wink1(params, par, this->m_proj_parm)
```

<a id="sym-1655919"></a>

## boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/wink1.hpp, строка 132 · function

```
boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_FI(srs::spar::proj_wink1,wink1_spheroid)
```

Текст тела в диапазоне Ctags · строки 132–140

```
139 Строка реализации — BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(wink1, wink1_entry)
```

<a id="sym-1655920"></a>

## boost::geometry::projections::detail::wink2::base_wink2_spheroid::fwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/wink2.hpp, строка 76 · function

```
void boost::geometry::projections::detail::wink2::base_wink2_spheroid::fwd(Parameters const &,T const & lp_lon,T lp_lat,T & xy_x,T & xy_y) const
```

AST · строки 76–101

```
78 Объявляет — static const T pi = detail::pi<T>();
79 Объявляет — static const T half_pi = detail::half_pi<T>();
80 Объявляет — static const T fourth_pi = detail::fourth_pi<T>();
81 Объявляет — static const T two_div_pi = detail::two_div_pi<T>();
83 Объявляет — T k, V;
84 Объявляет — int i;
86 Записывает в xy_y значение lp_lat * two_div_pi
87 Записывает в k значение pi * sin(lp_lat)
88 Обновляет lp_lat операцией *= с 1.8
89 Цикл — for (i = max_iter; i ; --i)
90   Обновляет lp_lat операцией -= с V = (lp_lat + sin(lp_lat) - k) / (1. + cos(lp_lat))
92   Если (fabs(V) < loop_tol)
93     Выходит из ближайшего цикла или switch — break;
95 Если (!i)
96   Записывает в lp_lat значение (lp_lat < 0.) ? -half_pi : half_pi
97 Иначе
98   Обновляет lp_lat операцией *= с 0.5
99 Записывает в xy_x значение 0.5 * lp_lon * (cos(lp_lat) + this->m_proj_parm.cosphi1)
100 Записывает в xy_y значение fourth_pi * (sin(lp_lat) + xy_y)
```

<a id="sym-1655921"></a>

## boost::geometry::projections::detail::wink2::base_wink2_spheroid::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/wink2.hpp, строка 103 · function

```
std::string boost::geometry::projections::detail::wink2::base_wink2_spheroid::get_name()
```

AST · строки 103–106

```
105 Возвращает "wink2_spheroid"
```

<a id="sym-1655922"></a>

## boost::geometry::projections::detail::wink2::setup_wink2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/wink2.hpp, строка 112 · function

```
void boost::geometry::projections::detail::wink2::setup_wink2(Params const & params,Parameters & par,par_wink2<T> & proj_parm)
```

AST · строки 112–116

```
114 Записывает в proj_parm.cosphi1 значение cos(pj_get_param_r<T, srs::spar::lat_1>(params, "lat_1", srs::dpar::lat_1))
115 Записывает в par.es значение 0.
```

<a id="sym-1655923"></a>

## boost::geometry::projections::wink2_spheroid::wink2_spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/wink2.hpp, строка 140 · function

```
boost::geometry::projections::wink2_spheroid::wink2_spheroid(Params const & params,Parameters & par)
```

Передаёт управление detail::wink2::setup_wink2 с аргументами params, par, this->m_proj_parm. Сам вызов записан как отдельная инструкция.

AST · строки 140–143

```
142 Вызывает detail::wink2::setup_wink2(params, par, this->m_proj_parm)
```

<a id="sym-1655924"></a>

## boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_F

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj/wink2.hpp, строка 151 · function

```
boost::geometry::projections::detail::BOOST_GEOMETRY_PROJECTIONS_DETAIL_STATIC_PROJECTION_F(srs::spar::proj_wink2,wink2_spheroid)
```

Текст тела в диапазоне Ctags · строки 151–159

```
158 Строка реализации — BOOST_GEOMETRY_PROJECTIONS_DETAIL_FACTORY_INIT_ENTRY(wink2, wink2_entry)
```

<a id="sym-1655925"></a>

## boost::geometry::srs::proj4::proj4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj4.hpp, строка 34 · function

```
boost::geometry::srs::proj4::proj4(const char * s)
```

AST · строки 34–36

```
35 Инициализирует — : m_str(s)
36 Пустое тело функции.
```

<a id="sym-1655926"></a>

## boost::geometry::srs::proj4::proj4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj4.hpp, строка 38 · function

```
boost::geometry::srs::proj4::proj4(std::string const & s)
```

AST · строки 38–40

```
39 Инициализирует — : m_str(s)
40 Пустое тело функции.
```

<a id="sym-1655927"></a>

## boost::geometry::srs::proj4::str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj4.hpp, строка 42 · function

```
std::string const & boost::geometry::srs::proj4::str() const
```

Границы Ctags · строки 42–45

```
44 Возвращает m_str
```

<a id="sym-1655928"></a>

## boost::geometry::srs::detail::proj4_parameter::proj4_parameter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj4.hpp, строка 57 · function

```
boost::geometry::srs::detail::proj4_parameter::proj4_parameter()
```

AST · строки 57–57

```
57 Пустое тело функции.
```

<a id="sym-1655929"></a>

## boost::geometry::srs::detail::proj4_parameter::proj4_parameter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj4.hpp, строка 58 · function

```
boost::geometry::srs::detail::proj4_parameter::proj4_parameter(std::string const & n,std::string const & v)
```

AST · строки 58–58

```
58 Инициализирует — : name(n), value(v)
58 Пустое тело функции.
```

<a id="sym-1655930"></a>

## boost::geometry::srs::detail::proj4_parameters::proj4_parameters

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj4.hpp, строка 67 · function

```
boost::geometry::srs::detail::proj4_parameters::proj4_parameters(std::string const & proj4_str)
```

AST · строки 67–97

```
69 Объявляет — const char* sep = " +";
75 Объявляет — std::string def = boost::trim_copy(proj4_str);
76 Вызывает boost::trim_left_if(def, boost::is_any_of(sep))
78 Объявляет — std::string::size_type loc = def.find(sep);
79 Цикл с условием — while (loc != std::string::npos)
81   Объявляет — std::string par = def.substr(0, loc);
82   Вызывает boost::trim(par)
83   Если (! par.empty())
85     Вызывает this->add(par)
88   Вызывает def.erase(0, loc)
89   Вызывает boost::trim_left_if(def, boost::is_any_of(sep))
90   Записывает в loc значение def.find(sep)
93 Если (! def.empty())
95   Вызывает this->add(def)
```

<a id="sym-1655931"></a>

## boost::geometry::srs::detail::proj4_parameters::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj4.hpp, строка 99 · function

```
void boost::geometry::srs::detail::proj4_parameters::add(std::string const & str)
```

AST · строки 99–112

```
101 Объявляет — std::string name = str;
102 Объявляет — std::string value;
103 Вызывает boost::trim_left_if(name, boost::is_any_of("+"))
104 Объявляет — std::string::size_type loc = name.find("=");
105 Если (loc != std::string::npos)
107   Записывает в value значение name.substr(loc + 1)
108   Вызывает name.erase(loc)
111 Вызывает this->add(name, value)
```

<a id="sym-1655932"></a>

## boost::geometry::srs::detail::proj4_parameters::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/proj4.hpp, строка 114 · function

```
void boost::geometry::srs::detail::proj4_parameters::add(std::string const & name,std::string const & value)
```

AST · строки 114–117

```
116 Вызывает this->push_back(proj4_parameter(name, value))
```

<a id="sym-1655933"></a>

## boost::geometry::srs::spar::parameters::parameters

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/spar.hpp, строка 79 · prototype

```
boost::geometry::srs::spar::parameters::parameters()
```

Явное объявление · строки 79–79

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1655934"></a>

## boost::geometry::srs::spar::parameters::parameters

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/spar.hpp, строка 80 · prototype

```
boost::geometry::srs::spar::parameters::parameters(parameters const &)
```

Явное объявление · строки 80–80

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1655935"></a>

## boost::geometry::srs::spar::parameters::parameters

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/spar.hpp, строка 81 · prototype

```
boost::geometry::srs::spar::parameters::parameters(parameters &&)
```

Явное объявление · строки 81–81

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1655936"></a>

## boost::geometry::srs::spar::parameters::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/spar.hpp, строка 82 · prototype

```
parameters & boost::geometry::srs::spar::parameters::operator =(parameters const &)
```

Явное объявление · строки 82–82

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1655937"></a>

## boost::geometry::srs::spar::parameters::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/spar.hpp, строка 83 · prototype

```
parameters & boost::geometry::srs::spar::parameters::operator =(parameters &&)
```

Явное объявление · строки 83–83

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1655938"></a>

## boost::geometry::srs::spar::parameters::parameters

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/spar.hpp, строка 90 · function

```
boost::geometry::srs::spar::parameters::parameters(R && r,Rs &&...rs)
```

AST · строки 90–93

```
91 Инициализирует — : parameters<Ps...>(std::forward<Rs>(rs)...) , m_p(std::forward<R>(r))
93 Пустое тело функции.
```

<a id="sym-1655939"></a>

## boost::geometry::srs::spar::parameters::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/spar.hpp, строка 96 · function

```
auto const & boost::geometry::srs::spar::parameters::get() const
```

Границы Ctags · строки 96–100

```
98 Операция — typedef typename detail::parameters_base<I, P, Ps...>::type base_t;
99 Возвращает static_cast<base_t const&>(*this).m_p
```

<a id="sym-1655940"></a>

## boost::geometry::tuples::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/spar.hpp, строка 129 · function

```
element<I,srs::spar::parameters<Ts...>>::type const & boost::geometry::tuples::get(srs::spar::parameters<Ts...> const & tup)
```

AST · строки 129–132

```
131 Возвращает tup.template get<I>()
```

<a id="sym-1655941"></a>

## boost::geometry::srs::spar::ellps::ellps

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/spar.hpp, строка 453 · function

```
boost::geometry::srs::spar::ellps::ellps()
```

AST · строки 453–453

```
453 Инициализирует — : model()
453 Пустое тело функции.
```

<a id="sym-1655942"></a>

## boost::geometry::srs::spar::ellps::ellps

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/spar.hpp, строка 454 · function

```
boost::geometry::srs::spar::ellps::ellps(SpheroidOrSphere const & sph)
```

AST · строки 454–454

```
454 Инициализирует — : model(sph)
454 Пустое тело функции.
```

<a id="sym-1655943"></a>

## boost::geometry::srs::spar::nadgrids::nadgrids

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/spar.hpp, строка 463 · function

```
boost::geometry::srs::spar::nadgrids::nadgrids(std::string const & g0)
```

AST · строки 463–463

```
463 Инициализирует — : base_t(g0)
463 Пустое тело функции.
```

<a id="sym-1655944"></a>

## boost::geometry::srs::spar::nadgrids::nadgrids

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/spar.hpp, строка 464 · function

```
boost::geometry::srs::spar::nadgrids::nadgrids(std::string const & g0,std::string const & g1)
```

AST · строки 464–464

```
464 Инициализирует — : base_t(g0, g1)
464 Пустое тело функции.
```

<a id="sym-1655945"></a>

## boost::geometry::srs::spar::nadgrids::nadgrids

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/spar.hpp, строка 465 · function

```
boost::geometry::srs::spar::nadgrids::nadgrids(std::string const & g0,std::string const & g1,std::string const & g2)
```

AST · строки 465–465

```
465 Инициализирует — : base_t(g0, g1, g2)
465 Пустое тело функции.
```

<a id="sym-1655946"></a>

## boost::geometry::srs::spar::nadgrids::nadgrids

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/spar.hpp, строка 466 · function

```
boost::geometry::srs::spar::nadgrids::nadgrids(std::string const & g0,std::string const & g1,std::string const & g2,std::string const & g3)
```

AST · строки 466–466

```
466 Инициализирует — : base_t(g0, g1, g2, g3)
466 Пустое тело функции.
```

<a id="sym-1655947"></a>

## boost::geometry::srs::spar::nadgrids::nadgrids

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/spar.hpp, строка 467 · function

```
boost::geometry::srs::spar::nadgrids::nadgrids(std::string const & g0,std::string const & g1,std::string const & g2,std::string const & g3,std::string const & g4)
```

AST · строки 467–467

```
467 Инициализирует — : base_t(g0, g1, g2, g3, g4)
467 Пустое тело функции.
```

<a id="sym-1655948"></a>

## boost::geometry::srs::spar::nadgrids::nadgrids

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/spar.hpp, строка 468 · function

```
boost::geometry::srs::spar::nadgrids::nadgrids(std::initializer_list<std::string> l)
```

AST · строки 468–468

```
468 Инициализирует — : base_t(l)
468 Пустое тело функции.
```

<a id="sym-1655949"></a>

## boost::geometry::srs::spar::towgs84::towgs84

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/spar.hpp, строка 483 · function

```
boost::geometry::srs::spar::towgs84::towgs84(T const & v0,T const & v1,T const & v2)
```

AST · строки 483–485

```
484 Инициализирует — : base_t(v0, v1, v2)
485 Пустое тело функции.
```

<a id="sym-1655950"></a>

## boost::geometry::srs::spar::towgs84::towgs84

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/spar.hpp, строка 486 · function

```
boost::geometry::srs::spar::towgs84::towgs84(T const & v0,T const & v1,T const & v2,T const & v3,T const & v4,T const & v5,T const & v6)
```

AST · строки 486–488

```
487 Инициализирует — : base_t(v0, v1, v2, v3, v4, v5, v6)
488 Пустое тело функции.
```

<a id="sym-1655951"></a>

## boost::geometry::srs::spar::towgs84::towgs84

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/spar.hpp, строка 489 · function

```
boost::geometry::srs::spar::towgs84::towgs84(std::initializer_list<T> l)
```

AST · строки 489–489

```
489 Инициализирует — : base_t(l)
489 Пустое тело функции.
```

<a id="sym-1655952"></a>

## boost::geometry::srs::spar::axis::axis

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/spar.hpp, строка 497 · function

```
boost::geometry::srs::spar::axis::axis(int const & v0,int const & v1,int const & v2)
```

AST · строки 497–499

```
498 Инициализирует — : base_t(v0, v1, v2)
499 Пустое тело функции.
```

<a id="sym-1655953"></a>

## boost::geometry::srs::spar::axis::axis

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/spar.hpp, строка 500 · function

```
boost::geometry::srs::spar::axis::axis(std::initializer_list<int> l)
```

AST · строки 500–500

```
500 Инициализирует — : base_t(l)
500 Пустое тело функции.
```

<a id="sym-1655954"></a>

## boost::geometry::srs::spar::detail::ellps_traits::model

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/spar.hpp, строка 567 · function

```
spar::ellps<E>::model_type const & boost::geometry::srs::spar::detail::ellps_traits::model(spar::ellps<E> const & e)
```

Границы Ctags · строки 567–570

```
569 Возвращает e.model
```

<a id="sym-1655955"></a>

## boost::geometry::srs::spar::detail::pm_traits::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/spar.hpp, строка 700 · function

```
T const & boost::geometry::srs::spar::detail::pm_traits::value(spar::pm<T> const & p)
```

Границы Ctags · строки 700–700

```
700 Возвращает p.value
```

<a id="sym-1655956"></a>

## boost::geometry::bad_str_cast::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/str_cast.hpp, строка 24 · function

```
char const * boost::geometry::bad_str_cast::what() const
```

AST · строки 24–27

```
26 Возвращает "Unable to convert from string."
```

<a id="sym-1655957"></a>

## boost::geometry::detail::str_cast_traits_strtox::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/str_cast.hpp, строка 42 · function

```
T boost::geometry::detail::str_cast_traits_strtox::apply(const char * str,char ** str_end)
```

Возвращает результат strtod с аргументами str, str_end. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает strtod(str, str_end)
```

<a id="sym-1655958"></a>

## boost::geometry::detail::str_cast_traits_strtox::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/str_cast.hpp, строка 51 · function

```
T boost::geometry::detail::str_cast_traits_strtox::apply(const char * str,char ** str_end)
```

Возвращает результат strtol с аргументами str, str_end, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает strtol(str, str_end, 0)
```

<a id="sym-1655959"></a>

## boost::geometry::detail::str_cast_traits_strtox::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/str_cast.hpp, строка 60 · function

```
T boost::geometry::detail::str_cast_traits_strtox::apply(const char * str,char ** str_end)
```

Возвращает результат strtoul с аргументами str, str_end, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает strtoul(str, str_end, 0)
```

<a id="sym-1655960"></a>

## boost::geometry::detail::str_cast_traits_strtox::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/str_cast.hpp, строка 69 · function

```
T boost::geometry::detail::str_cast_traits_strtox::apply(const char * str,char ** str_end)
```

Возвращает результат strtod с аргументами str, str_end. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает strtod(str, str_end)
```

<a id="sym-1655961"></a>

## boost::geometry::detail::str_cast_traits_strtox::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/str_cast.hpp, строка 78 · function

```
long long boost::geometry::detail::str_cast_traits_strtox::apply(const char * str,char ** str_end)
```

Возвращает результат strtoll с аргументами str, str_end, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–81

```
80 Возвращает strtoll(str, str_end, 0)
```

<a id="sym-1655962"></a>

## boost::geometry::detail::str_cast_traits_strtox::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/str_cast.hpp, строка 87 · function

```
unsigned long long boost::geometry::detail::str_cast_traits_strtox::apply(const char * str,char ** str_end)
```

Возвращает результат strtoull с аргументами str, str_end, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–90

```
89 Возвращает strtoull(str, str_end, 0)
```

<a id="sym-1655963"></a>

## boost::geometry::detail::str_cast_traits_strtox::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/str_cast.hpp, строка 96 · function

```
float boost::geometry::detail::str_cast_traits_strtox::apply(const char * str,char ** str_end)
```

Возвращает результат strtof с аргументами str, str_end. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–99

```
98 Возвращает strtof(str, str_end)
```

<a id="sym-1655964"></a>

## boost::geometry::detail::str_cast_traits_strtox::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/str_cast.hpp, строка 105 · function

```
long double boost::geometry::detail::str_cast_traits_strtox::apply(const char * str,char ** str_end)
```

Возвращает результат strtold с аргументами str, str_end. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–108

```
107 Возвращает strtold(str, str_end)
```

<a id="sym-1655965"></a>

## boost::geometry::detail::str_cast_traits_generic::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/str_cast.hpp, строка 114 · function

```
T boost::geometry::detail::str_cast_traits_generic::apply(const char * str)
```

AST · строки 114–126

```
116 Объявляет — char * str_end = (char*)(void*)str;
117 Объявляет — T res = str_cast_traits_strtox < typename boost::remove_cv<T>::type >::apply(str, &str_end);
121 Если (str_end == str)
123   Вызывает BOOST_THROW_EXCEPTION( bad_str_cast() )
125 Возвращает res
```

<a id="sym-1655966"></a>

## boost::geometry::str_cast_traits::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/str_cast.hpp, строка 136 · function

```
T boost::geometry::str_cast_traits::apply(String const & str)
```

AST · строки 136–139

```
138 Возвращает detail::str_cast_traits_generic<T>::apply(str.c_str())
```

<a id="sym-1655967"></a>

## boost::geometry::str_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/projections/str_cast.hpp, строка 143 · function

```
T boost::geometry::str_cast(String const & str)
```

AST · строки 143–146

```
145 Возвращает str_cast_traits<T>::apply(str)
```

<a id="sym-1655968"></a>

## boost::geometry::srs::shared_grids_boost::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/shared_grids_boost.hpp, строка 30 · function

```
std::size_t boost::geometry::srs::shared_grids_boost::size() const
```

AST · строки 30–34

```
32 Объявляет — boost::shared_lock<boost::shared_mutex> lock(mutex);
33 Возвращает gridinfo.size()
```

<a id="sym-1655969"></a>

## boost::geometry::srs::shared_grids_boost::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/shared_grids_boost.hpp, строка 36 · function

```
bool boost::geometry::srs::shared_grids_boost::empty() const
```

AST · строки 36–40

```
38 Объявляет — boost::shared_lock<boost::shared_mutex> lock(mutex);
39 Возвращает gridinfo.empty()
```

<a id="sym-1655970"></a>

## boost::geometry::srs::shared_grids_boost::read_locked::read_locked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/shared_grids_boost.hpp, строка 46 · function

```
boost::geometry::srs::shared_grids_boost::read_locked::read_locked(shared_grids_boost & g)
```

AST · строки 46–49

```
47 Инициализирует — : gridinfo(g.gridinfo) , lock(g.mutex)
49 Пустое тело функции.
```

<a id="sym-1655971"></a>

## boost::geometry::srs::shared_grids_boost::write_locked::write_locked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/shared_grids_boost.hpp, строка 60 · function

```
boost::geometry::srs::shared_grids_boost::write_locked::write_locked(shared_grids_boost & g)
```

AST · строки 60–63

```
61 Инициализирует — : gridinfo(g.gridinfo) , lock(g.mutex)
63 Пустое тело функции.
```

<a id="sym-1655972"></a>

## boost::geometry::srs::shared_grids_std::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/shared_grids_std.hpp, строка 46 · function

```
std::size_t boost::geometry::srs::shared_grids_std::size() const
```

AST · строки 46–50

```
48 Объявляет — std::shared_lock<mutex_type> lock(mutex);
49 Возвращает gridinfo.size()
```

<a id="sym-1655973"></a>

## boost::geometry::srs::shared_grids_std::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/shared_grids_std.hpp, строка 52 · function

```
bool boost::geometry::srs::shared_grids_std::empty() const
```

AST · строки 52–56

```
54 Объявляет — std::shared_lock<mutex_type> lock(mutex);
55 Возвращает gridinfo.empty()
```

<a id="sym-1655974"></a>

## boost::geometry::srs::shared_grids_std::read_locked::read_locked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/shared_grids_std.hpp, строка 62 · function

```
boost::geometry::srs::shared_grids_std::read_locked::read_locked(shared_grids_std & g)
```

AST · строки 62–65

```
63 Инициализирует — : gridinfo(g.gridinfo) , lock(g.mutex)
65 Пустое тело функции.
```

<a id="sym-1655975"></a>

## boost::geometry::srs::shared_grids_std::write_locked::write_locked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/shared_grids_std.hpp, строка 76 · function

```
boost::geometry::srs::shared_grids_std::write_locked::write_locked(shared_grids_std & g)
```

AST · строки 76–79

```
77 Инициализирует — : gridinfo(g.gridinfo) , lock(g.mutex)
79 Пустое тело функции.
```

<a id="sym-1655976"></a>

## boost::geometry::srs::sphere::sphere

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/sphere.hpp, строка 47 · function

```
boost::geometry::srs::sphere::sphere(RadiusType const & r)
```

AST · строки 47–49

```
48 Инициализирует — : m_r(r)
49 Пустое тело функции.
```

<a id="sym-1655977"></a>

## boost::geometry::srs::sphere::sphere

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/sphere.hpp, строка 51 · function

```
boost::geometry::srs::sphere::sphere()
```

AST · строки 51–53

```
52 Инициализирует — : m_r(RadiusType((2.0 * 6378137.0 + 6356752.3142451793) / 3.0))
53 Пустое тело функции.
```

<a id="sym-1655978"></a>

## boost::geometry::srs::sphere::get_radius

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/sphere.hpp, строка 56 · function

```
RadiusType boost::geometry::srs::sphere::get_radius() const
```

AST · строки 56–61

```
58 Вызывает BOOST_STATIC_ASSERT(I < 3)
60 Возвращает m_r
```

<a id="sym-1655979"></a>

## boost::geometry::srs::sphere::set_radius

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/sphere.hpp, строка 64 · function

```
void boost::geometry::srs::sphere::set_radius(RadiusType const & radius)
```

AST · строки 64–69

```
66 Вызывает BOOST_STATIC_ASSERT(I < 3)
68 Записывает в m_r значение radius
```

<a id="sym-1655980"></a>

## boost::geometry::traits::radius_access::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/sphere.hpp, строка 99 · function

```
RadiusType boost::geometry::traits::radius_access::get(sphere_type const & s)
```

AST · строки 99–102

```
101 Возвращает s.template get_radius<Dimension>()
```

<a id="sym-1655981"></a>

## boost::geometry::traits::radius_access::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/sphere.hpp, строка 104 · function

```
void boost::geometry::traits::radius_access::set(sphere_type & s,RadiusType const & value)
```

AST · строки 104–107

```
106 Вызывает s.template set_radius<Dimension>(value)
```

<a id="sym-1655982"></a>

## boost::geometry::srs::spheroid::spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/spheroid.hpp, строка 53 · function

```
boost::geometry::srs::spheroid::spheroid(RadiusType const & a,RadiusType const & b)
```

AST · строки 53–60

```
54 Инициализирует — : m_a(a) , m_b(b)
57 Ветка препроцессора — #if defined(BOOST_GEOMETRY_ENABLE_ACCESS_DEBUGGING)
58   Записывает в m_created значение 1
```

<a id="sym-1655983"></a>

## boost::geometry::srs::spheroid::spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/spheroid.hpp, строка 62 · function

```
boost::geometry::srs::spheroid::spheroid()
```

AST · строки 62–69

```
63 Инициализирует — : m_a(RadiusType(6378137.0)) , m_b(RadiusType(6356752.3142451793))
66 Ветка препроцессора — #if defined(BOOST_GEOMETRY_ENABLE_ACCESS_DEBUGGING)
67   Записывает в m_created значение 1
```

<a id="sym-1655984"></a>

## boost::geometry::srs::spheroid::~spheroid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/spheroid.hpp, строка 72 · function

```
boost::geometry::srs::spheroid::~spheroid()
```

Выполняет присваивание m_created из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 72–75

```
74 Записывает в m_created значение 0
```

<a id="sym-1655985"></a>

## boost::geometry::srs::spheroid::get_radius

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/spheroid.hpp, строка 79 · function

```
RadiusType boost::geometry::srs::spheroid::get_radius() const
```

AST · строки 79–92

```
81 Ветка препроцессора — #if defined(BOOST_GEOMETRY_ENABLE_ACCESS_DEBUGGING)
82   Если (m_created != 1)
84     Объявляет — int a = 10;
86   Вызывает BOOST_GEOMETRY_ASSERT(m_created == 1)
89 Вызывает BOOST_STATIC_ASSERT(I < 3)
91 Возвращает I < 2 ? m_a : m_b
```

<a id="sym-1655986"></a>

## boost::geometry::srs::spheroid::set_radius

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/spheroid.hpp, строка 95 · function

```
void boost::geometry::srs::spheroid::set_radius(RadiusType const & radius)
```

AST · строки 95–104

```
97 Ветка препроцессора — #if defined(BOOST_GEOMETRY_ENABLE_ACCESS_DEBUGGING)
98   Вызывает BOOST_GEOMETRY_ASSERT(m_created == 1)
101 Вызывает BOOST_STATIC_ASSERT(I < 3)
103 Записывает в (I < 2 ? m_a : m_b) значение radius
```

<a id="sym-1655987"></a>

## boost::geometry::traits::radius_access::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/spheroid.hpp, строка 138 · function

```
RadiusType boost::geometry::traits::radius_access::get(spheroid_type const & s)
```

AST · строки 138–141

```
140 Возвращает s.template get_radius<Dimension>()
```

<a id="sym-1655988"></a>

## boost::geometry::traits::radius_access::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/spheroid.hpp, строка 143 · function

```
void boost::geometry::traits::radius_access::set(spheroid_type & s,RadiusType const & value)
```

AST · строки 143–146

```
145 Вызывает s.template set_radius<Dimension>(value)
```

<a id="sym-1655989"></a>

## boost::geometry::projections::detail::same_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/transformation.hpp, строка 45 · function

```
bool boost::geometry::projections::detail::same_object(T1 const &,T2 const &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 45–48

```
47 Возвращает false
```

<a id="sym-1655990"></a>

## boost::geometry::projections::detail::same_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/transformation.hpp, строка 51 · function

```
bool boost::geometry::projections::detail::same_object(T const & o1,T const & o2)
```

AST · строки 51–54

```
53 Возвращает boost::addressof(o1) == boost::addressof(o2)
```

<a id="sym-1655991"></a>

## boost::geometry::projections::detail::transform_geometry_point_coordinates::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/transformation.hpp, строка 68 · function

```
void boost::geometry::projections::detail::transform_geometry_point_coordinates::apply(PtIn const & in,PtOut & out,bool)
```

AST · строки 68–72

```
70 Вызывает geometry::set<0>(out, geometry::get<0>(in))
71 Вызывает geometry::set<1>(out, geometry::get<1>(in))
```

<a id="sym-1655992"></a>

## boost::geometry::projections::detail::transform_geometry_point_coordinates::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/transformation.hpp, строка 78 · function

```
void boost::geometry::projections::detail::transform_geometry_point_coordinates::apply(PtIn const & in,PtOut & out,bool enable_angles)
```

AST · строки 78–90

```
80 Если (enable_angles)
82   Вызывает geometry::set_from_radian<0>(out, geometry::get_as_radian<0>(in))
83   Вызывает geometry::set_from_radian<1>(out, geometry::get_as_radian<1>(in))
85 Иначе
87   Вызывает geometry::set<0>(out, geometry::get<0>(in))
88   Вызывает geometry::set<1>(out, geometry::get<1>(in))
```

<a id="sym-1655993"></a>

## boost::geometry::projections::detail::transform_geometry_point::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/transformation.hpp, строка 110 · function

```
void boost::geometry::projections::detail::transform_geometry_point::apply(PtIn const & in,PtOut & out,bool enable_angles)
```

AST · строки 110–114

```
112 Вызывает transform_geometry_point_coordinates<PtIn, PtOut>::apply(in, out, enable_angles)
113 Вызывает projections::detail::copy_higher_dimensions<2>(in, out)
```

<a id="sym-1655994"></a>

## boost::geometry::projections::detail::transform_geometry_range_base::convert_strategy::convert_strategy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/transformation.hpp, строка 122 · function

```
boost::geometry::projections::detail::transform_geometry_range_base::convert_strategy::convert_strategy(bool enable_angles)
```

AST · строки 122–124

```
123 Инициализирует — : m_enable_angles(enable_angles)
124 Пустое тело функции.
```

<a id="sym-1655995"></a>

## boost::geometry::projections::detail::transform_geometry_range_base::convert_strategy::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/transformation.hpp, строка 127 · function

```
void boost::geometry::projections::detail::transform_geometry_range_base::convert_strategy::apply(PtIn const & in,PtOut & out)
```

AST · строки 127–130

```
129 Вызывает transform_geometry_point<Geometry, CT>::apply(in, out, m_enable_angles)
```

<a id="sym-1655996"></a>

## boost::geometry::projections::detail::transform_geometry_range_base::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/transformation.hpp, строка 136 · function

```
void boost::geometry::projections::detail::transform_geometry_range_base::apply(In const & in,Out & out,bool enable_angles)
```

AST · строки 136–149

```
143 Вызывает geometry::detail::conversion::range_to_range < In, Out, geometry::point_order<In>::value != geometry::point_order<Out>::value >::apply(in, out, convert_strategy(enable_angles))
```

<a id="sym-1655997"></a>

## boost::geometry::projections::detail::transform_geometry::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/transformation.hpp, строка 175 · function

```
void boost::geometry::projections::detail::transform_geometry::apply(In const & in,Out & out,bool enable_angles)
```

AST · строки 175–179

```
177 Вызывает apply<0>(in, out, enable_angles)
178 Вызывает apply<1>(in, out, enable_angles)
```

<a id="sym-1655998"></a>

## boost::geometry::projections::detail::transform_geometry::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/transformation.hpp, строка 183 · function

```
void boost::geometry::projections::detail::transform_geometry::apply(In const & in,Out & out,bool enable_angles)
```

AST · строки 183–188

```
185 Объявляет — geometry::detail::indexed_point_view<In const, Index> in_pt(in);
186 Объявляет — geometry::detail::indexed_point_view<Out, Index> out_pt(out);
187 Вызывает transform_geometry_point<Segment, CT>::apply(in_pt, out_pt, enable_angles)
```

<a id="sym-1655999"></a>

## boost::geometry::projections::detail::transform_geometry_wrapper::transform_geometry_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/transformation.hpp, строка 244 · function

```
boost::geometry::projections::detail::transform_geometry_wrapper::transform_geometry_wrapper(InGeometry const & in,OutGeometry & out,bool input_angles)
```

AST · строки 244–248

```
245 Инициализирует — : m_out(out)
247 Вызывает transform::apply(in, m_temp, input_angles)
```

<a id="sym-1656000"></a>

## boost::geometry::projections::detail::transform_geometry_wrapper::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/geometry/srs/transformation.hpp, строка 250 · function

```
type & boost::geometry::projections::detail::transform_geometry_wrapper::get()
```

Границы Ctags · строки 250–250

```
250 Возвращает m_temp
```

