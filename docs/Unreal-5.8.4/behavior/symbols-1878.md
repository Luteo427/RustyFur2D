# Записи 1877001–1878000

[По модулям](README.md) · [Предыдущий том](symbols-1877.md) · [Следующий том](symbols-1879.md)

<a id="sym-1877001"></a>

## openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::evalFirstCached::__anone20690771402

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/tree/ValueAccessor.h, строка 998 · function

```
bool openvdb::OPENVDB_VERSION_NAME::tree::ValueAccessorImpl::evalFirstCached::__anone20690771402(const auto Idx)
```

Лямбда AST · строки 998–1003

```
997 Захват лямбды — [&]
999 Если (Idx < Start)
999   Возвращает false
1000 Если (Idx > NumCacheLevels+1)
1000   Возвращает false
1001 Операция — using NodeType = typename NodeLevelList::template Get<Idx>;
1002 Возвращает this->isHashed<NodeType>(xyz)
```

<a id="sym-1877002"></a>

## openvdb::OPENVDB_VERSION_NAME::assertAbort

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/Assert.h, строка 25 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::assertAbort(const char * assertion,const char * file,const unsigned line,const char * function,const char * msg=nullptr)
```

Комментарий исходника

```
@brief  Trigger a SIGABRT after printing a formatted assertion message.
Effectively performs the same functionality as cassert, but allows
VDB code to call this independently of the NDEBUG define.
@param assertion  The variable or expression that triggered the assertion
as a string
@param file  The name of the file the assertion occurred
@param line  The line in the file the assertion occurred
@param function  The name of the function the assertion occurred in
@param msg  An optional descriptive message
```

<a id="sym-1877003"></a>

## openvdb::OPENVDB_VERSION_NAME::util::CpuTimer::CpuTimer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/CpuTimer.h, строка 70 · function

```
openvdb::OPENVDB_VERSION_NAME::util::CpuTimer::CpuTimer(std::ostream & os=std::cerr)
```

AST · строки 70–70

```
70 Инициализирует — : mOutStream(os), mT0(this->now())
70 Пустое тело функции.
```

<a id="sym-1877004"></a>

## openvdb::OPENVDB_VERSION_NAME::util::CpuTimer::CpuTimer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/CpuTimer.h, строка 75 · function

```
openvdb::OPENVDB_VERSION_NAME::util::CpuTimer::CpuTimer(const std::string & msg,std::ostream & os=std::cerr)
```

AST · строки 75–75

```
75 Инициализирует — : mOutStream(os)
75 Вызывает this->start(msg)
```

<a id="sym-1877005"></a>

## openvdb::OPENVDB_VERSION_NAME::util::CpuTimer::start

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/CpuTimer.h, строка 80 · function

```
void openvdb::OPENVDB_VERSION_NAME::util::CpuTimer::start()
```

AST · строки 80–80

```
80 Записывает в mT0 значение this->now()
```

<a id="sym-1877006"></a>

## openvdb::OPENVDB_VERSION_NAME::util::CpuTimer::start

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/CpuTimer.h, строка 85 · function

```
void openvdb::OPENVDB_VERSION_NAME::util::CpuTimer::start(const std::string & msg)
```

AST · строки 85–89

```
87 Операция — mOutStream << msg << " ..."
88 Вызывает this->start()
```

<a id="sym-1877007"></a>

## openvdb::OPENVDB_VERSION_NAME::util::CpuTimer::microseconds

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/CpuTimer.h, строка 94 · function

```
int64_t openvdb::OPENVDB_VERSION_NAME::util::CpuTimer::microseconds() const
```

AST · строки 94–97

```
96 Возвращает (this->now() - mT0)
```

<a id="sym-1877008"></a>

## openvdb::OPENVDB_VERSION_NAME::util::CpuTimer::milliseconds

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/CpuTimer.h, строка 102 · function

```
double openvdb::OPENVDB_VERSION_NAME::util::CpuTimer::milliseconds() const
```

AST · строки 102–106

```
104 Объявляет — static constexpr double resolution = 1.0 / 1E3;
105 Возвращает static_cast<double>(this->microseconds()) * resolution
```

<a id="sym-1877009"></a>

## openvdb::OPENVDB_VERSION_NAME::util::CpuTimer::seconds

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/CpuTimer.h, строка 111 · function

```
double openvdb::OPENVDB_VERSION_NAME::util::CpuTimer::seconds() const
```

AST · строки 111–115

```
113 Объявляет — static constexpr double resolution = 1.0 / 1E6;
114 Возвращает static_cast<double>(this->microseconds()) * resolution
```

<a id="sym-1877010"></a>

## openvdb::OPENVDB_VERSION_NAME::util::CpuTimer::time

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/CpuTimer.h, строка 117 · function

```
std::string openvdb::OPENVDB_VERSION_NAME::util::CpuTimer::time() const
```

AST · строки 117–123

```
119 Объявляет — const double msec = this->milliseconds();
120 Объявляет — std::ostringstream os;
121 Вызывает printTime(os, msec, "", "", 4, 1, 1)
122 Возвращает os.str()
```

<a id="sym-1877011"></a>

## openvdb::OPENVDB_VERSION_NAME::util::CpuTimer::stop

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/CpuTimer.h, строка 128 · function

```
double openvdb::OPENVDB_VERSION_NAME::util::CpuTimer::stop() const
```

AST · строки 128–133

```
130 Объявляет — const double msec = this->milliseconds();
131 Вызывает printTime(mOutStream, msec, " completed in ", "\n", 4, 3, 1)
132 Возвращает msec
```

<a id="sym-1877012"></a>

## openvdb::OPENVDB_VERSION_NAME::util::CpuTimer::stop

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/CpuTimer.h, строка 138 · function

```
double openvdb::OPENVDB_VERSION_NAME::util::CpuTimer::stop(const std::string & msg) const
```

AST · строки 138–144

```
140 Объявляет — const double msec = this->milliseconds();
141 Операция — mOutStream << msg << " ..."
142 Вызывает printTime(mOutStream, msec, " completed in ", "\n", 4, 3, 1)
143 Возвращает msec
```

<a id="sym-1877013"></a>

## openvdb::OPENVDB_VERSION_NAME::util::CpuTimer::restart

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/CpuTimer.h, строка 150 · function

```
double openvdb::OPENVDB_VERSION_NAME::util::CpuTimer::restart()
```

AST · строки 150–155

```
152 Объявляет — const double msec = this->milliseconds();
153 Вызывает this->start()
154 Возвращает msec
```

<a id="sym-1877014"></a>

## openvdb::OPENVDB_VERSION_NAME::util::CpuTimer::restart

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/CpuTimer.h, строка 161 · function

```
double openvdb::OPENVDB_VERSION_NAME::util::CpuTimer::restart(const std::string & msg)
```

AST · строки 161–166

```
163 Объявляет — const double delta = this->stop();
164 Вызывает this->start(msg)
165 Возвращает delta
```

<a id="sym-1877015"></a>

## openvdb::OPENVDB_VERSION_NAME::util::CpuTimer::now

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/CpuTimer.h, строка 169 · function

```
int64_t openvdb::OPENVDB_VERSION_NAME::util::CpuTimer::now()
```

AST · строки 169–181

```
174 Объявляет — const auto time_since_epoch = std::chrono::steady_clock::now().time_since_epoch();
177 Объявляет — const auto microseconds = std::chrono::duration_cast<std::chrono::microseconds>(time_since_epoch).count();
180 Возвращает static_cast<int64_t>(microseconds)
```

<a id="sym-1877016"></a>

## openvdb::OPENVDB_VERSION_NAME::util::printBytes

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/Formats.h, строка 36 · prototype

```
int openvdb::OPENVDB_VERSION_NAME::util::printBytes(std::ostream & os,uint64_t bytes,const std::string & head="",const std::string & tail="\n",bool exact=false,int width=8,int precision=3)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877017"></a>

## openvdb::OPENVDB_VERSION_NAME::util::printNumber

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/Formats.h, строка 51 · prototype

```
int openvdb::OPENVDB_VERSION_NAME::util::printNumber(std::ostream & os,uint64_t number,const std::string & head="",const std::string & tail="\n",bool exact=true,int width=8,int precision=3)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877018"></a>

## openvdb::OPENVDB_VERSION_NAME::util::printTime

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/Formats.h, строка 66 · prototype

```
int openvdb::OPENVDB_VERSION_NAME::util::printTime(std::ostream & os,double milliseconds,const std::string & head="",const std::string & tail="\n",int width=4,int precision=1,int verbose=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877019"></a>

## openvdb::OPENVDB_VERSION_NAME::util::FormattedInt::sep

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/Formats.h, строка 80 · function

```
char openvdb::OPENVDB_VERSION_NAME::util::FormattedInt::sep()
```

AST · строки 80–80

```
80 Возвращает ','
```

<a id="sym-1877020"></a>

## openvdb::OPENVDB_VERSION_NAME::util::FormattedInt::FormattedInt

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/Formats.h, строка 82 · function

```
openvdb::OPENVDB_VERSION_NAME::util::FormattedInt::FormattedInt(IntT n)
```

AST · строки 82–82

```
82 Инициализирует — : mInt(n)
82 Пустое тело функции.
```

<a id="sym-1877021"></a>

## openvdb::OPENVDB_VERSION_NAME::util::FormattedInt::put

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/Formats.h, строка 84 · function

```
std::ostream & openvdb::OPENVDB_VERSION_NAME::util::FormattedInt::put(std::ostream & os) const
```

Границы Ctags · строки 84–107

```
87 Объявляет — std::ostringstream ostr;
88 Операция — ostr << mInt
89 Объявляет — std::string s = ostr.str();
91 Объявляет — size_t padding = (s.size() % 3) ? 3 - (s.size() % 3) : 0;
92 Записывает в s значение std::string(padding, ' ') + s
95 Вызывает ostr.str("")
96 Цикл — for (size_t i = 0, N = s.size(); i < N; )
97   Операция — ostr << s[i]
98   Операция — ++i
99   Если (i >= padding && i % 3 == 0 && i < s.size())
100     Операция — ostr << sep()
104 Записывает в s значение ostr.str()
105 Операция — os << s.substr(padding, s.size())
106 Возвращает os
```

<a id="sym-1877022"></a>

## openvdb::OPENVDB_VERSION_NAME::util::operator <<

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/Formats.h, строка 114 · function

```
std::ostream & openvdb::OPENVDB_VERSION_NAME::util::operator <<(std::ostream & os,const FormattedInt<IntT> & n)
```

Возвращает результат n.put с аргументами os. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 114–114

```
114 Возвращает n.put(os)
```

<a id="sym-1877023"></a>

## openvdb::OPENVDB_VERSION_NAME::util::formattedInt

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/Formats.h, строка 118 · function

```
FormattedInt<IntT> openvdb::OPENVDB_VERSION_NAME::util::formattedInt(IntT n)
```

AST · строки 118–118

```
118 Возвращает FormattedInt<IntT>(n)
```

<a id="sym-1877024"></a>

## openvdb::OPENVDB_VERSION_NAME::util::calculateBounds

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/MapsUtil.h, строка 27 · function

```
void openvdb::OPENVDB_VERSION_NAME::util::calculateBounds(const MapType & map,const BBoxd & in,BBoxd & out)
```

AST · строки 27–55

```
29 Объявляет — const Vec3d& min = in.min();
30 Объявляет — const Vec3d& max = in.max();
33 Объявляет — Vec3d corners[8];
34 Записывает в corners[0] значение in.min()
34 Операция — ;
35 Записывает в corners[1] значение Vec3d(min(0), min(1), min(2))
36 Записывает в corners[2] значение Vec3d(max(0), max(1), min(2))
37 Записывает в corners[3] значение Vec3d(min(0), max(1), min(2))
38 Записывает в corners[4] значение Vec3d(min(0), min(1), max(2))
39 Записывает в corners[5] значение Vec3d(max(0), min(1), max(2))
40 Записывает в corners[6] значение max
41 Записывает в corners[7] значение Vec3d(min(0), max(1), max(2))
43 Объявляет — Vec3d pre_image;
44 Объявляет — Vec3d& out_min = out.min();
45 Объявляет — Vec3d& out_max = out.max();
46 Записывает в out_min значение map.applyInverseMap(corners[0])
47 Записывает в out_max значение min
48 Цикл — for (int i = 1; i < 8; ++i)
49   Записывает в pre_image значение map.applyInverseMap(corners[i])
50   Цикл — for (int j = 0; j < 3; ++j)
51     Записывает в out_min(j) значение std::min( out_min(j), pre_image(j))
52     Записывает в out_max(j) значение std::max( out_max(j), pre_image(j))
```

<a id="sym-1877025"></a>

## openvdb::OPENVDB_VERSION_NAME::util::calculateBounds

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/MapsUtil.h, строка 62 · function

```
void openvdb::OPENVDB_VERSION_NAME::util::calculateBounds(const MapType & map,const Vec3d & center,const Real radius,BBoxd & out)
```

AST · строки 62–106

```
69 Если (math::is_linear<MapType>::value)
81   Объявляет — Vec3d center_pre_image = map.applyInverseMap(center);
83   Объявляет — std::vector<Vec3d> coordinate_units;
84   Вызывает coordinate_units.push_back(Vec3d(1,0,0))
85   Вызывает coordinate_units.push_back(Vec3d(0,1,0))
86   Вызывает coordinate_units.push_back(Vec3d(0,0,1))
88   Объявляет — Vec3d& out_min = out.min();
89   Объявляет — Vec3d& out_max = out.max();
90   Цикл — for (int direction = 0; direction < 3; ++direction)
91     Объявляет — Vec3d temp = map.applyIJT(coordinate_units[direction]);
92     Объявляет — double offset = radius * sqrt(temp.x()*temp.x() + temp.y()*temp.y() + temp.z()*temp.z());
94     Записывает в out_min(direction) значение center_pre_image(direction) - offset
95     Записывает в out_max(direction) значение center_pre_image(direction) + offset
98 Иначе
103   Объявляет — BBoxd bounding_box(center - radius*Vec3d(1,1,1), center + radius*Vec3d(1,1,1));
104   Вызывает calculateBounds<MapType>(map, bounding_box, out)
```

<a id="sym-1877026"></a>

## openvdb::OPENVDB_VERSION_NAME::util::__anonc4d9aaa40111::findTangentPoints

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/MapsUtil.h, строка 118 · function

```
int openvdb::OPENVDB_VERSION_NAME::util::__anonc4d9aaa40111::findTangentPoints(const double g,const double xo,const double zo,const double r,double & xp,double & zp,double & xm,double & zm)
```

AST · строки 118–152

```
121 Объявляет — double x2 = xo * xo;
122 Объявляет — double r2 = r * r;
123 Объявляет — double xd = g * xo;
124 Объявляет — double xd2 = xd*xd;
125 Объявляет — double zd = g * zo + 1.;
126 Объявляет — double zd2 = zd*zd;
127 Объявляет — double rd2 = r2*g*g;
129 Объявляет — double distA = xd2 + zd2;
130 Объявляет — double distB = distA - rd2;
132 Если (distB > 0)
133   Объявляет — double discriminate = sqrt(distB);
135   Записывает в xp значение xo - xo*rd2/distA + r * zd *discriminate / distA
136   Записывает в xm значение xo - xo*rd2/distA - r * zd *discriminate / distA
138   Записывает в zp значение (zo*zd2 + zd*g*(x2 - r2) - xo*xo*g - r*xd*discriminate) / distA
139   Записывает в zm значение (zo*zd2 + zd*g*(x2 - r2) - xo*xo*g + r*xd*discriminate) / distA
141   Возвращает 2
143 Если (0 >= distB && distB >= -1e-9)
145   Записывает в xp значение 0
145   Записывает в xm значение 0
146   Записывает в zp значение -1/g
146   Записывает в zm значение -1/g
148   Возвращает 1
151 Возвращает 0
```

<a id="sym-1877027"></a>

## openvdb::OPENVDB_VERSION_NAME::util::calculateBounds

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/MapsUtil.h, строка 162 · function

```
void openvdb::OPENVDB_VERSION_NAME::util::calculateBounds(const math::NonlinearFrustumMap & frustum,const Vec3d & center,const Real radius,BBoxd & out)
```

AST · строки 162–288

```
171 Объявляет — const math::AffineMap& secondMap = frustum.secondMap();
173 Если (!frustum.hasSimpleAffine())
178   Объявляет — BBoxd bounding_box(center - radius*Vec3d(1,1,1), center + radius*Vec3d(1,1,1));
179   Вызывает calculateBounds<math::NonlinearFrustumMap>(frustum, bounding_box, out)
180   Завершает вызов без значения
184 Объявляет — Vec3d& out_min = out.min();
185 Объявляет — Vec3d& out_max = out.max();
187 Объявляет — Vec3d centerLS = secondMap.applyInverseMap(center);
188 Объявляет — Vec3d voxelSize = secondMap.voxelSize();
191 Объявляет — double radiusLS = radius / voxelSize(0);
193 Объявляет — double gamma = frustum.getGamma();
194 Объявляет — double xp;
195 Объявляет — double zp;
196 Объявляет — double xm;
197 Объявляет — double zm;
198 Объявляет — int soln_number;
201 Объявляет — const BBoxd& bbox = frustum.getBBox();
203 Объявляет — const double x_min = bbox.min().x();
204 Объявляет — const double y_min = bbox.min().y();
205 Объявляет — const double z_min = bbox.min().z();
207 Объявляет — const double x_max = bbox.max().x();
208 Объявляет — const double y_max = bbox.max().y();
209 Объявляет — const double z_max = bbox.max().z();
211 Записывает в out_min.x() значение x_min
212 Записывает в out_max.x() значение x_max
213 Записывает в out_min.y() значение y_min
214 Записывает в out_max.y() значение y_max
216 Объявляет — Vec3d extreme;
217 Объявляет — Vec3d extreme2;
218 Объявляет — Vec3d pre_image;
220 Записывает в soln_number значение findTangentPoints(gamma, centerLS.x(), centerLS.z(), radiusLS, xp, zp, xm, zm)
221 Если (soln_number == 2)
222   Записывает в extreme.x() значение xp
223   Записывает в extreme.y() значение centerLS.y()
224   Записывает в extreme.z() значение zp
227   Записывает в extreme2 значение secondMap.applyMap(extreme)
229   Записывает в pre_image значение frustum.applyInverseMap(extreme2)
230   Записывает в out_max.x() значение std::max(x_min, std::min(x_max, pre_image.x()))
232   Записывает в extreme.x() значение xm
233   Записывает в extreme.y() значение centerLS.y()
234   Записывает в extreme.z() значение zm
236   Записывает в extreme2 значение secondMap.applyMap(extreme)
239   Записывает в pre_image значение frustum.applyInverseMap(extreme2)
240   Записывает в out_min.x() значение std::max(x_min, std::min(x_max, pre_image.x()))
242 Иначе
242   Если (soln_number == 1)
244   Иначе
244     Если (soln_number == 0)
249 Записывает в soln_number значение findTangentPoints(gamma, centerLS.y(), centerLS.z(), radiusLS, xp, zp, xm, zm)
250 Если (soln_number == 2)
251   Записывает в extreme.x() значение centerLS.x()
252   Записывает в extreme.y() значение xp
253   Записывает в extreme.z() значение zp
256   Записывает в extreme2 значение secondMap.applyMap(extreme)
258   Записывает в pre_image значение frustum.applyInverseMap(extreme2)
259   Записывает в out_max.y() значение std::max(y_min, std::min(y_max, pre_image.y()))
261   Записывает в extreme.x() значение centerLS.x()
262   Записывает в extreme.y() значение xm
263   Записывает в extreme.z() значение zm
264   Записывает в extreme2 значение secondMap.applyMap(extreme)
267   Записывает в pre_image значение frustum.applyInverseMap(extreme2)
268   Записывает в out_min.y() значение std::max(y_min, std::min(y_max, pre_image.y()))
270 Иначе
270   Если (soln_number == 1)
272   Иначе
272     Если (soln_number == 0)
278 Объявляет — double near_dist = std::max(centerLS.z() - radiusLS, 0.);
280 Объявляет — double far_dist = std::min(centerLS.z() + radiusLS, frustum.getDepth() );
282 Объявляет — Vec3d near_point(0.f, 0.f, near_dist);
283 Объявляет — Vec3d far_point(0.f, 0.f, far_dist);
285 Записывает в out_min.z() значение std::max(z_min, frustum.applyInverseMap(secondMap.applyMap(near_point)).z())
286 Записывает в out_max.z() значение std::min(z_max, frustum.applyInverseMap(secondMap.applyMap(far_point)).z())
```

<a id="sym-1877028"></a>

## openvdb::OPENVDB_VERSION_NAME::readString

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/Name.h, строка 22 · function

```
Name openvdb::OPENVDB_VERSION_NAME::readString(std::istream & is)
```

AST · строки 22–29

```
24 Объявляет — uint32_t size;
25 Вызывает is.read(reinterpret_cast<char*>(&size), sizeof(uint32_t))
26 Объявляет — std::string buffer(size, ' ');
27 Если (size>0)
27   Вызывает is.read(&buffer[0], size)
28 Возвращает buffer
```

<a id="sym-1877029"></a>

## openvdb::OPENVDB_VERSION_NAME::writeString

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/Name.h, строка 33 · function

```
void openvdb::OPENVDB_VERSION_NAME::writeString(std::ostream & os,const Name & name)
```

AST · строки 33–38

```
35 Объявляет — uint32_t size = uint32_t(name.size());
36 Вызывает os.write(reinterpret_cast<char*>(&size), sizeof(uint32_t))
37 Вызывает os.write(&name[0], size)
```

<a id="sym-1877030"></a>

## openvdb::OPENVDB_VERSION_NAME::string::split

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/Name.h, строка 43 · function

```
void openvdb::OPENVDB_VERSION_NAME::string::split(ContainerT & out,const std::string & in,const char delim)
```

AST · строки 43–54

```
45 Вызывает out.clear()
46 Если (in.empty())
46   Завершает вызов без значения
47 Объявляет — std::string::size_type pos = 0u, old = 0u;
48 Цикл с условием — while ((pos = in.find(delim, pos)) != std::string::npos)
49   Вызывает out.insert(out.end(), in.substr(old, (pos-old)))
50   Записывает в old значение ++pos
53 Вызывает out.insert(out.end(), in.substr(old, in.length()-old))
```

<a id="sym-1877031"></a>

## openvdb::OPENVDB_VERSION_NAME::string::split

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/Name.h, строка 57 · function

```
void openvdb::OPENVDB_VERSION_NAME::string::split(ContainerT & out,const std::string & in,const std::set<char> & delims)
```

AST · строки 57–69

```
59 Вызывает out.clear()
60 Если (in.empty())
60   Завершает вызов без значения
61 Объявляет — std::string::size_type pos = 0u, old = 0u;
62 Объявляет — const std::string seq(delims.begin(), delims.end());
63 Цикл с условием — while ((pos = in.find_first_of(seq, pos)) != std::string::npos)
64   Вызывает out.insert(out.end(), in.substr(old, (pos-old)))
65   Записывает в old значение ++pos
68 Вызывает out.insert(out.end(), in.substr(old, in.length()-old))
```

<a id="sym-1877032"></a>

## openvdb::OPENVDB_VERSION_NAME::string::starts_with

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/Name.h, строка 71 · function

```
bool openvdb::OPENVDB_VERSION_NAME::string::starts_with(const std::string & in,const std::string & start)
```

AST · строки 71–75

```
73 Если (start.length() > in.length())
73   Возвращает false
74 Возвращает std::equal(start.begin(), start.end(), in.begin())
```

<a id="sym-1877033"></a>

## openvdb::OPENVDB_VERSION_NAME::string::ends_with

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/Name.h, строка 77 · function

```
bool openvdb::OPENVDB_VERSION_NAME::string::ends_with(const std::string & in,const std::string & end)
```

AST · строки 77–81

```
79 Если (end.length() > in.length())
79   Возвращает false
80 Возвращает std::equal(end.rbegin(), end.rend(), in.rbegin())
```

<a id="sym-1877034"></a>

## openvdb::OPENVDB_VERSION_NAME::string::trim

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/Name.h, строка 83 · function

```
void openvdb::OPENVDB_VERSION_NAME::string::trim(std::string & s)
```

AST · строки 83–94

```
86 Вызывает s.erase(s.begin(), std::find_if(s.begin(), s.end(), [](int ch) { return !std::isspace(ch); }))
91 Вызывает s.erase(std::find_if(s.rbegin(), s.rend(), [](int ch) { return !std::isspace(ch); }).base(), s.end())
```

<a id="sym-1877035"></a>

## openvdb::OPENVDB_VERSION_NAME::string::trim::__anonb650e3760102

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/Name.h, строка 86 · function

```
openvdb::OPENVDB_VERSION_NAME::string::trim::__anonb650e3760102(int ch)
```

Лямбда AST · строки 86–88

```
86 Захват лямбды — []
87 Возвращает !std::isspace(ch)
```

<a id="sym-1877036"></a>

## openvdb::OPENVDB_VERSION_NAME::string::trim::__anonb650e3760202

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/Name.h, строка 91 · function

```
openvdb::OPENVDB_VERSION_NAME::string::trim::__anonb650e3760202(int ch)
```

Лямбда AST · строки 91–93

```
91 Захват лямбды — []
92 Возвращает !std::isspace(ch)
```

<a id="sym-1877037"></a>

## openvdb::OPENVDB_VERSION_NAME::string::to_lower

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/Name.h, строка 96 · function

```
void openvdb::OPENVDB_VERSION_NAME::string::to_lower(std::string & s)
```

AST · строки 96–100

```
98 Вызывает std::transform(s.begin(), s.end(), s.begin(), [](auto c){ return std::tolower(c); })
```

<a id="sym-1877038"></a>

## openvdb::OPENVDB_VERSION_NAME::string::to_lower::__anonb650e3760302

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/Name.h, строка 99 · function

```
openvdb::OPENVDB_VERSION_NAME::string::to_lower::__anonb650e3760302(auto c)
```

Лямбда AST · строки 99–99

```
99 Захват лямбды — []
99 Возвращает std::tolower(c)
```

<a id="sym-1877039"></a>

## openvdb::OPENVDB_VERSION_NAME::util::CountOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 27 · function

```
Index32 openvdb::OPENVDB_VERSION_NAME::util::CountOn(Byte v)
```

AST с фрагментами · строки 27–46

```
29 Ветка препроцессора — #if defined(OPENVDB_USE_SSE42) && defined(_MSC_VER)
30   Возвращает __popcnt16(v)
31   Ветка препроцессора — #elif defined(OPENVDB_USE_SSE42) && (defined(__GNUC__) || defined(__clang__))
32     Возвращает __builtin_popcount(v)
33     Ветка препроцессора — #else
35       Объявляет — static const Byte numBits[256] = { #define COUNTONB2(n) n, n+1, n+1, n+2 #define COUNTONB4(n) COUNTONB2(n), COUNTONB2(n+1), COUNTONB2(n+1), COUNTONB2(n+2) #define COUNTONB6(n) COUNTONB4(n), COUNTONB4(n+1), COUNTONB4(n+1), COUNTONB4(n+2) COUNTONB6(0), COUNTONB6(1), COUNTONB6(1), COUNTONB6(2) };
41       Возвращает numBits[v]
42       Операция — #undef COUNTONB6
43       Операция — #undef COUNTONB4
44       Операция — #undef COUNTONB2
```

<a id="sym-1877040"></a>

## openvdb::OPENVDB_VERSION_NAME::util::CountOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 49 · function

```
Index32 openvdb::OPENVDB_VERSION_NAME::util::CountOff(Byte v)
```

AST · строки 49–49

```
49 Возвращает CountOn(static_cast<Byte>(~v))
```

<a id="sym-1877041"></a>

## openvdb::OPENVDB_VERSION_NAME::util::CountOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 53 · function

```
Index32 openvdb::OPENVDB_VERSION_NAME::util::CountOn(Index32 v)
```

AST · строки 53–58

```
55 Записывает в v значение v - ((v >> 1) & 0x55555555U)
56 Записывает в v значение (v & 0x33333333U) + ((v >> 2) & 0x33333333U)
57 Возвращает (((v + (v >> 4)) & 0xF0F0F0FU) * 0x1010101U) >> 24
```

<a id="sym-1877042"></a>

## openvdb::OPENVDB_VERSION_NAME::util::CountOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 61 · function

```
Index32 openvdb::OPENVDB_VERSION_NAME::util::CountOff(Index32 v)
```

Возвращает результат CountOn с аргументами ~v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–61

```
61 Возвращает CountOn(~v)
```

<a id="sym-1877043"></a>

## openvdb::OPENVDB_VERSION_NAME::util::CountOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 65 · function

```
Index32 openvdb::OPENVDB_VERSION_NAME::util::CountOn(Index64 v)
```

AST · строки 65–78

```
67 Ветка препроцессора — #if defined(OPENVDB_USE_SSE42) && defined(_MSC_VER) && defined(_M_X64)
68   Записывает в v значение __popcnt64(v)
69   Ветка препроцессора — #elif defined(OPENVDB_USE_SSE42) && (defined(__GNUC__) || defined(__clang__))
70     Записывает в v значение __builtin_popcountll(v)
71     Ветка препроцессора — #else
73       Записывает в v значение v - ((v >> 1) & UINT64_C(0x5555555555555555))
74       Записывает в v значение (v & UINT64_C(0x3333333333333333)) + ((v >> 2) & UINT64_C(0x3333333333333333))
75       Записывает в v значение (((v + (v >> 4)) & UINT64_C(0xF0F0F0F0F0F0F0F)) * UINT64_C(0x101010101010101)) >> 56
77 Возвращает static_cast<Index32>(v)
```

<a id="sym-1877044"></a>

## openvdb::OPENVDB_VERSION_NAME::util::CountOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 81 · function

```
Index32 openvdb::OPENVDB_VERSION_NAME::util::CountOff(Index64 v)
```

Возвращает результат CountOn с аргументами ~v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–81

```
81 Возвращает CountOn(~v)
```

<a id="sym-1877045"></a>

## openvdb::OPENVDB_VERSION_NAME::util::FindLowestOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 85 · function

```
Index32 openvdb::OPENVDB_VERSION_NAME::util::FindLowestOn(Byte v)
```

AST · строки 85–99

```
87 Вызывает OPENVDB_ASSERT(v)
88 Ветка препроцессора — #if defined(OPENVDB_USE_SSE42) && defined(_MSC_VER)
89   Объявляет — unsigned long index;
90   Вызывает _BitScanForward(&index, static_cast<Index32>(v))
91   Возвращает static_cast<Index32>(index)
92   Ветка препроцессора — #elif defined(OPENVDB_USE_SSE42) && (defined(__GNUC__) || defined(__clang__))
93     Возвращает __builtin_ctz(v)
94     Ветка препроцессора — #else
96       Объявляет — static const Byte DeBruijn[8] = {0, 1, 6, 2, 7, 5, 4, 3};
97       Возвращает DeBruijn[Byte((v & -v) * 0x1DU) >> 5]
```

<a id="sym-1877046"></a>

## openvdb::OPENVDB_VERSION_NAME::util::FindLowestOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 103 · function

```
Index32 openvdb::OPENVDB_VERSION_NAME::util::FindLowestOn(Index32 v)
```

AST · строки 103–121

```
105 Вызывает OPENVDB_ASSERT(v)
107 Объявляет — static const Byte DeBruijn[32] = { 0, 1, 28, 2, 29, 14, 24, 3, 30, 22, 20, 15, 25, 17, 4, 8, 31, 27, 13, 23, 21, 19, 16, 7, 26, 12, 18, 6, 11, 5, 10, 9 };
113 Ветка препроцессора — #if defined(_MSC_VER)
114   Операция — #pragma warning(push)
115   Операция — #pragma warning(disable:4146)
117 Возвращает DeBruijn[Index32((v & -v) * 0x077CB531U) >> 27]
118 Ветка препроцессора — #if defined(_MSC_VER)
119   Операция — #pragma warning(pop)
```

<a id="sym-1877047"></a>

## openvdb::OPENVDB_VERSION_NAME::util::FindLowestOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 125 · function

```
Index32 openvdb::OPENVDB_VERSION_NAME::util::FindLowestOn(Index64 v)
```

AST · строки 125–155

```
127 Вызывает OPENVDB_ASSERT(v)
128 Ветка препроцессора — #if defined(OPENVDB_USE_SSE42) && defined(_MSC_VER)
129   Объявляет — unsigned long index;
130   Вызывает _BitScanForward64(&index, v)
131   Возвращает static_cast<Index32>(index)
132   Ветка препроцессора — #elif defined(OPENVDB_USE_SSE42) && (defined(__GNUC__) || defined(__clang__))
133     Возвращает static_cast<Index32>(__builtin_ctzll(v))
134     Ветка препроцессора — #else
136       Объявляет — static const Byte DeBruijn[64] = { 0, 1, 2, 53, 3, 7, 54, 27, 4, 38, 41, 8, 34, 55, 48, 28, 62, 5, 39, 46, 44, 42, 22, 9, 24, 35, 59, 56, 49, 18, 29, 11, 63, 52, 6, 26, 37, 40, 33, 47, 61, 45, 43, 21, 23, 58, 17, 10, 51, 25, 36, 32, 60, 20, 57, 16, 50, 31, 19, 15, 30, 14, 13, 12, };
145       Ветка препроцессора — #if defined(_MSC_VER)
146         Операция — #pragma warning(push)
147         Операция — #pragma warning(disable:4146)
149       Возвращает DeBruijn[Index64((v & -v) * UINT64_C(0x022FDD63CC95386D)) >> 58]
150       Ветка препроцессора — #if defined(_MSC_VER)
151         Операция — #pragma warning(pop)
```

<a id="sym-1877048"></a>

## openvdb::OPENVDB_VERSION_NAME::util::FindHighestOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 159 · function

```
Index32 openvdb::OPENVDB_VERSION_NAME::util::FindHighestOn(Index32 v)
```

AST · строки 159–171

```
161 Объявляет — static const Byte DeBruijn[32] = { 0, 9, 1, 10, 13, 21, 2, 29, 11, 14, 16, 18, 22, 25, 3, 30, 8, 12, 20, 28, 15, 17, 24, 7, 19, 27, 23, 6, 26, 5, 4, 31 };
165 Обновляет v операцией |= с v >> 1
166 Обновляет v операцией |= с v >> 2
167 Обновляет v операцией |= с v >> 4
168 Обновляет v операцией |= с v >> 8
169 Обновляет v операцией |= с v >> 16
170 Возвращает DeBruijn[Index32(v * 0x07C4ACDDU) >> 27]
```

<a id="sym-1877049"></a>

## openvdb::OPENVDB_VERSION_NAME::util::BaseMaskIterator::BaseMaskIterator

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 186 · function

```
openvdb::OPENVDB_VERSION_NAME::util::BaseMaskIterator::BaseMaskIterator()
```

AST · строки 186–186

```
186 Инициализирует — : mPos(NodeMask::SIZE), mParent(nullptr)
186 Пустое тело функции.
```

<a id="sym-1877050"></a>

## openvdb::OPENVDB_VERSION_NAME::util::BaseMaskIterator::BaseMaskIterator

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 187 · prototype

```
openvdb::OPENVDB_VERSION_NAME::util::BaseMaskIterator::BaseMaskIterator(const BaseMaskIterator &)
```

Явное объявление · строки 187–187

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1877051"></a>

## openvdb::OPENVDB_VERSION_NAME::util::BaseMaskIterator::BaseMaskIterator

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 188 · function

```
openvdb::OPENVDB_VERSION_NAME::util::BaseMaskIterator::BaseMaskIterator(Index32 pos,const NodeMask * parent)
```

AST · строки 188–191

```
188 Инициализирует — : mPos(pos), mParent(parent)
190 Вызывает OPENVDB_ASSERT((parent == nullptr && pos == 0) || (parent != nullptr && pos <= NodeMask::SIZE))
```

<a id="sym-1877052"></a>

## openvdb::OPENVDB_VERSION_NAME::util::BaseMaskIterator::operator ==

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 192 · function

```
bool openvdb::OPENVDB_VERSION_NAME::util::BaseMaskIterator::operator ==(const BaseMaskIterator & iter) const
```

Результат определяет оператор == для левого операнда mPos и правого операнда iter.mPos.

AST · строки 192–192

```
192 Возвращает mPos == iter.mPos
```

<a id="sym-1877053"></a>

## openvdb::OPENVDB_VERSION_NAME::util::BaseMaskIterator::operator !=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 193 · function

```
bool openvdb::OPENVDB_VERSION_NAME::util::BaseMaskIterator::operator !=(const BaseMaskIterator & iter) const
```

Результат определяет оператор != для левого операнда mPos и правого операнда iter.mPos.

AST · строки 193–193

```
193 Возвращает mPos != iter.mPos
```

<a id="sym-1877054"></a>

## openvdb::OPENVDB_VERSION_NAME::util::BaseMaskIterator::operator <

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 194 · function

```
bool openvdb::OPENVDB_VERSION_NAME::util::BaseMaskIterator::operator <(const BaseMaskIterator & iter) const
```

Результат определяет оператор < для левого операнда mPos и правого операнда iter.mPos.

AST · строки 194–194

```
194 Возвращает mPos < iter.mPos
```

<a id="sym-1877055"></a>

## openvdb::OPENVDB_VERSION_NAME::util::BaseMaskIterator::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 195 · function

```
BaseMaskIterator & openvdb::OPENVDB_VERSION_NAME::util::BaseMaskIterator::operator =(const BaseMaskIterator & iter)
```

Границы Ctags · строки 195–198

```
197 Записывает в mPos значение iter.mPos
197 Записывает в mParent значение iter.mParent
197 Возвращает *this
```

<a id="sym-1877056"></a>

## openvdb::OPENVDB_VERSION_NAME::util::BaseMaskIterator::offset

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 199 · function

```
Index32 openvdb::OPENVDB_VERSION_NAME::util::BaseMaskIterator::offset() const
```

AST · строки 199–199

```
199 Возвращает mPos
```

<a id="sym-1877057"></a>

## openvdb::OPENVDB_VERSION_NAME::util::BaseMaskIterator::pos

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 200 · function

```
Index32 openvdb::OPENVDB_VERSION_NAME::util::BaseMaskIterator::pos() const
```

AST · строки 200–200

```
200 Возвращает mPos
```

<a id="sym-1877058"></a>

## openvdb::OPENVDB_VERSION_NAME::util::BaseMaskIterator::test

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 201 · function

```
bool openvdb::OPENVDB_VERSION_NAME::util::BaseMaskIterator::test() const
```

AST · строки 201–201

```
201 Вызывает OPENVDB_ASSERT(mPos <= NodeMask::SIZE)
201 Возвращает (mPos != NodeMask::SIZE)
```

<a id="sym-1877059"></a>

## openvdb::OPENVDB_VERSION_NAME::util::BaseMaskIterator::operator bool

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 202 · function

```
openvdb::OPENVDB_VERSION_NAME::util::BaseMaskIterator::operator bool() const
```

Возвращает результат this->test без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 202–202

```
202 Возвращает this->test()
```

<a id="sym-1877060"></a>

## openvdb::OPENVDB_VERSION_NAME::util::OnMaskIterator::OnMaskIterator

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 215 · function

```
openvdb::OPENVDB_VERSION_NAME::util::OnMaskIterator::OnMaskIterator()
```

AST · строки 215–215

```
215 Инициализирует — : BaseType()
215 Пустое тело функции.
```

<a id="sym-1877061"></a>

## openvdb::OPENVDB_VERSION_NAME::util::OnMaskIterator::OnMaskIterator

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 216 · function

```
openvdb::OPENVDB_VERSION_NAME::util::OnMaskIterator::OnMaskIterator(Index32 pos,const NodeMask * parent)
```

AST · строки 216–216

```
216 Инициализирует — : BaseType(pos,parent)
216 Пустое тело функции.
```

<a id="sym-1877062"></a>

## openvdb::OPENVDB_VERSION_NAME::util::OnMaskIterator::increment

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 217 · function

```
void openvdb::OPENVDB_VERSION_NAME::util::OnMaskIterator::increment()
```

AST · строки 217–222

```
219 Вызывает OPENVDB_ASSERT(mParent != nullptr)
220 Записывает в mPos значение mParent->findNextOn(mPos+1)
221 Вызывает OPENVDB_ASSERT(mPos <= NodeMask::SIZE)
```

<a id="sym-1877063"></a>

## openvdb::OPENVDB_VERSION_NAME::util::OnMaskIterator::increment

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 223 · function

```
void openvdb::OPENVDB_VERSION_NAME::util::OnMaskIterator::increment(Index n)
```

AST · строки 223–223

```
223 Цикл с условием — while(n-- && this->next())
223   Операция — ;
```

<a id="sym-1877064"></a>

## openvdb::OPENVDB_VERSION_NAME::util::OnMaskIterator::next

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 224 · function

```
bool openvdb::OPENVDB_VERSION_NAME::util::OnMaskIterator::next()
```

AST · строки 224–228

```
226 Вызывает this->increment()
227 Возвращает this->test()
```

<a id="sym-1877065"></a>

## openvdb::OPENVDB_VERSION_NAME::util::OnMaskIterator::operator *

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 229 · function

```
bool openvdb::OPENVDB_VERSION_NAME::util::OnMaskIterator::operator *() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 229–229

```
229 Возвращает true
```

<a id="sym-1877066"></a>

## openvdb::OPENVDB_VERSION_NAME::util::OnMaskIterator::operator ++

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 230 · function

```
OnMaskIterator & openvdb::OPENVDB_VERSION_NAME::util::OnMaskIterator::operator ++()
```

Границы Ctags · строки 230–234

```
232 Вызывает this->increment()
233 Возвращает *this
```

<a id="sym-1877067"></a>

## openvdb::OPENVDB_VERSION_NAME::util::OffMaskIterator::OffMaskIterator

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 246 · function

```
openvdb::OPENVDB_VERSION_NAME::util::OffMaskIterator::OffMaskIterator()
```

AST · строки 246–246

```
246 Инициализирует — : BaseType()
246 Пустое тело функции.
```

<a id="sym-1877068"></a>

## openvdb::OPENVDB_VERSION_NAME::util::OffMaskIterator::OffMaskIterator

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 247 · function

```
openvdb::OPENVDB_VERSION_NAME::util::OffMaskIterator::OffMaskIterator(Index32 pos,const NodeMask * parent)
```

AST · строки 247–247

```
247 Инициализирует — : BaseType(pos,parent)
247 Пустое тело функции.
```

<a id="sym-1877069"></a>

## openvdb::OPENVDB_VERSION_NAME::util::OffMaskIterator::increment

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 248 · function

```
void openvdb::OPENVDB_VERSION_NAME::util::OffMaskIterator::increment()
```

AST · строки 248–253

```
250 Вызывает OPENVDB_ASSERT(mParent != nullptr)
251 Записывает в mPos значение mParent->findNextOff(mPos+1)
252 Вызывает OPENVDB_ASSERT(mPos <= NodeMask::SIZE)
```

<a id="sym-1877070"></a>

## openvdb::OPENVDB_VERSION_NAME::util::OffMaskIterator::increment

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 254 · function

```
void openvdb::OPENVDB_VERSION_NAME::util::OffMaskIterator::increment(Index n)
```

AST · строки 254–254

```
254 Цикл с условием — while(n-- && this->next())
254   Операция — ;
```

<a id="sym-1877071"></a>

## openvdb::OPENVDB_VERSION_NAME::util::OffMaskIterator::next

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 255 · function

```
bool openvdb::OPENVDB_VERSION_NAME::util::OffMaskIterator::next()
```

AST · строки 255–259

```
257 Вызывает this->increment()
258 Возвращает this->test()
```

<a id="sym-1877072"></a>

## openvdb::OPENVDB_VERSION_NAME::util::OffMaskIterator::operator *

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 260 · function

```
bool openvdb::OPENVDB_VERSION_NAME::util::OffMaskIterator::operator *() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 260–260

```
260 Возвращает false
```

<a id="sym-1877073"></a>

## openvdb::OPENVDB_VERSION_NAME::util::OffMaskIterator::operator ++

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 261 · function

```
OffMaskIterator & openvdb::OPENVDB_VERSION_NAME::util::OffMaskIterator::operator ++()
```

Границы Ctags · строки 261–265

```
263 Вызывает this->increment()
264 Возвращает *this
```

<a id="sym-1877074"></a>

## openvdb::OPENVDB_VERSION_NAME::util::DenseMaskIterator::DenseMaskIterator

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 278 · function

```
openvdb::OPENVDB_VERSION_NAME::util::DenseMaskIterator::DenseMaskIterator()
```

AST · строки 278–278

```
278 Инициализирует — : BaseType()
278 Пустое тело функции.
```

<a id="sym-1877075"></a>

## openvdb::OPENVDB_VERSION_NAME::util::DenseMaskIterator::DenseMaskIterator

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 279 · function

```
openvdb::OPENVDB_VERSION_NAME::util::DenseMaskIterator::DenseMaskIterator(Index32 pos,const NodeMask * parent)
```

AST · строки 279–279

```
279 Инициализирует — : BaseType(pos,parent)
279 Пустое тело функции.
```

<a id="sym-1877076"></a>

## openvdb::OPENVDB_VERSION_NAME::util::DenseMaskIterator::increment

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 280 · function

```
void openvdb::OPENVDB_VERSION_NAME::util::DenseMaskIterator::increment()
```

AST · строки 280–285

```
282 Вызывает OPENVDB_ASSERT(mParent != nullptr)
283 Обновляет mPos операцией += с 1
284 Вызывает OPENVDB_ASSERT(mPos<= NodeMask::SIZE)
```

<a id="sym-1877077"></a>

## openvdb::OPENVDB_VERSION_NAME::util::DenseMaskIterator::increment

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 286 · function

```
void openvdb::OPENVDB_VERSION_NAME::util::DenseMaskIterator::increment(Index n)
```

AST · строки 286–286

```
286 Цикл с условием — while(n-- && this->next())
286   Операция — ;
```

<a id="sym-1877078"></a>

## openvdb::OPENVDB_VERSION_NAME::util::DenseMaskIterator::next

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 287 · function

```
bool openvdb::OPENVDB_VERSION_NAME::util::DenseMaskIterator::next()
```

AST · строки 287–291

```
289 Вызывает this->increment()
290 Возвращает this->test()
```

<a id="sym-1877079"></a>

## openvdb::OPENVDB_VERSION_NAME::util::DenseMaskIterator::operator *

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 292 · function

```
bool openvdb::OPENVDB_VERSION_NAME::util::DenseMaskIterator::operator *() const
```

Возвращает результат mParent->isOn с аргументами mPos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 292–292

```
292 Возвращает mParent->isOn(mPos)
```

<a id="sym-1877080"></a>

## openvdb::OPENVDB_VERSION_NAME::util::DenseMaskIterator::operator ++

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 293 · function

```
DenseMaskIterator & openvdb::OPENVDB_VERSION_NAME::util::DenseMaskIterator::operator ++()
```

Границы Ctags · строки 293–297

```
295 Вызывает this->increment()
296 Возвращает *this
```

<a id="sym-1877081"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::NodeMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 332 · function

```
openvdb::OPENVDB_VERSION_NAME::util::NodeMask::NodeMask()
```

Передаёт управление this->setOff без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 332–332

```
332 Вызывает this->setOff()
```

<a id="sym-1877082"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::NodeMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 334 · function

```
openvdb::OPENVDB_VERSION_NAME::util::NodeMask::NodeMask(bool on)
```

Передаёт управление this->set с аргументами on. Сам вызов записан как отдельная инструкция.

AST · строки 334–334

```
334 Вызывает this->set(on)
```

<a id="sym-1877083"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::NodeMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 336 · function

```
openvdb::OPENVDB_VERSION_NAME::util::NodeMask::NodeMask(const NodeMask & other)
```

AST · строки 336–336

```
336 Записывает в *this значение other
```

<a id="sym-1877084"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::~NodeMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 338 · function

```
openvdb::OPENVDB_VERSION_NAME::util::NodeMask::~NodeMask()
```

AST · строки 338–338

```
338 Пустое тело функции.
```

<a id="sym-1877085"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 340 · function

```
NodeMask & openvdb::OPENVDB_VERSION_NAME::util::NodeMask::operator =(const NodeMask & other)
```

Границы Ctags · строки 340–346

```
342 Объявляет — Index32 n = WORD_COUNT;
343 Объявляет — const Word* w2 = other.mWords;
344 Цикл — for (Word* w1 = mWords; n--; ++w1, ++w2)
344   Записывает в *w1 значение *w2
345 Возвращает *this
```

<a id="sym-1877086"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::beginOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 352 · function

```
OnIterator openvdb::OPENVDB_VERSION_NAME::util::NodeMask::beginOn() const
```

AST · строки 352–352

```
352 Возвращает OnIterator(this->findFirstOn(),this)
```

<a id="sym-1877087"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::endOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 353 · function

```
OnIterator openvdb::OPENVDB_VERSION_NAME::util::NodeMask::endOn() const
```

Возвращает результат OnIterator с аргументами SIZE,this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 353–353

```
353 Возвращает OnIterator(SIZE,this)
```

<a id="sym-1877088"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::beginOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 354 · function

```
OffIterator openvdb::OPENVDB_VERSION_NAME::util::NodeMask::beginOff() const
```

AST · строки 354–354

```
354 Возвращает OffIterator(this->findFirstOff(),this)
```

<a id="sym-1877089"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::endOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 355 · function

```
OffIterator openvdb::OPENVDB_VERSION_NAME::util::NodeMask::endOff() const
```

Возвращает результат OffIterator с аргументами SIZE,this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 355–355

```
355 Возвращает OffIterator(SIZE,this)
```

<a id="sym-1877090"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::beginDense

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 356 · function

```
DenseIterator openvdb::OPENVDB_VERSION_NAME::util::NodeMask::beginDense() const
```

Возвращает результат DenseIterator с аргументами 0,this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 356–356

```
356 Возвращает DenseIterator(0,this)
```

<a id="sym-1877091"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::endDense

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 357 · function

```
DenseIterator openvdb::OPENVDB_VERSION_NAME::util::NodeMask::endDense() const
```

Возвращает результат DenseIterator с аргументами SIZE,this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 357–357

```
357 Возвращает DenseIterator(SIZE,this)
```

<a id="sym-1877092"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::operator ==

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 359 · function

```
bool openvdb::OPENVDB_VERSION_NAME::util::NodeMask::operator ==(const NodeMask & other) const
```

AST · строки 359–364

```
361 Объявляет — int n = WORD_COUNT;
362 Цикл — for (const Word *w1=mWords, *w2=other.mWords; n-- && *w1++ == *w2++;)
362   Операция — ;
363 Возвращает n == -1
```

<a id="sym-1877093"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::operator !=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 366 · function

```
bool openvdb::OPENVDB_VERSION_NAME::util::NodeMask::operator !=(const NodeMask & other) const
```

AST · строки 366–366

```
366 Возвращает !(*this == other)
```

<a id="sym-1877094"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::foreach

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 379 · function

```
const NodeMask & openvdb::OPENVDB_VERSION_NAME::util::NodeMask::foreach(const NodeMask & other,const WordOp & op)
```

Границы Ctags · строки 379–385

```
381 Объявляет — Word *w1 = mWords;
382 Объявляет — const Word *w2 = other.mWords;
383 Цикл — for (Index32 n = WORD_COUNT; n--; ++w1, ++w2)
383   Вызывает op( *w1, *w2)
384 Возвращает *this
```

<a id="sym-1877095"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::foreach

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 387 · function

```
const NodeMask & openvdb::OPENVDB_VERSION_NAME::util::NodeMask::foreach(const NodeMask & other1,const NodeMask & other2,const WordOp & op)
```

Границы Ctags · строки 387–393

```
389 Объявляет — Word *w1 = mWords;
390 Объявляет — const Word *w2 = other1.mWords, *w3 = other2.mWords;
391 Цикл — for (Index32 n = WORD_COUNT; n--; ++w1, ++w2, ++w3)
391   Вызывает op( *w1, *w2, *w3)
392 Возвращает *this
```

<a id="sym-1877096"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::foreach

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 395 · function

```
const NodeMask & openvdb::OPENVDB_VERSION_NAME::util::NodeMask::foreach(const NodeMask & other1,const NodeMask & other2,const NodeMask & other3,const WordOp & op)
```

Границы Ctags · строки 395–402

```
398 Объявляет — Word *w1 = mWords;
399 Объявляет — const Word *w2 = other1.mWords, *w3 = other2.mWords, *w4 = other3.mWords;
400 Цикл — for (Index32 n = WORD_COUNT; n--; ++w1, ++w2, ++w3, ++w4)
400   Вызывает op( *w1, *w2, *w3, *w4)
401 Возвращает *this
```

<a id="sym-1877097"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::operator &=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 404 · function

```
const NodeMask & openvdb::OPENVDB_VERSION_NAME::util::NodeMask::operator &=(const NodeMask & other)
```

Границы Ctags · строки 404–410

```
406 Объявляет — Word *w1 = mWords;
407 Объявляет — const Word *w2 = other.mWords;
408 Цикл — for (Index32 n = WORD_COUNT; n--; ++w1, ++w2)
408   Обновляет *w1 операцией &= с *w2
409 Возвращает *this
```

<a id="sym-1877098"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::operator |=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 412 · function

```
const NodeMask & openvdb::OPENVDB_VERSION_NAME::util::NodeMask::operator |=(const NodeMask & other)
```

Границы Ctags · строки 412–418

```
414 Объявляет — Word *w1 = mWords;
415 Объявляет — const Word *w2 = other.mWords;
416 Цикл — for (Index32 n = WORD_COUNT; n--; ++w1, ++w2)
416   Обновляет *w1 операцией |= с *w2
417 Возвращает *this
```

<a id="sym-1877099"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::operator -=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 420 · function

```
const NodeMask & openvdb::OPENVDB_VERSION_NAME::util::NodeMask::operator -=(const NodeMask & other)
```

Границы Ctags · строки 420–426

```
422 Объявляет — Word *w1 = mWords;
423 Объявляет — const Word *w2 = other.mWords;
424 Цикл — for (Index32 n = WORD_COUNT; n--; ++w1, ++w2)
424   Обновляет *w1 операцией &= с ~*w2
425 Возвращает *this
```

<a id="sym-1877100"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::operator ^=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 428 · function

```
const NodeMask & openvdb::OPENVDB_VERSION_NAME::util::NodeMask::operator ^=(const NodeMask & other)
```

Границы Ctags · строки 428–434

```
430 Объявляет — Word *w1 = mWords;
431 Объявляет — const Word *w2 = other.mWords;
432 Цикл — for (Index32 n = WORD_COUNT; n--; ++w1, ++w2)
432   Обновляет *w1 операцией ^= с *w2
433 Возвращает *this
```

<a id="sym-1877101"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::operator !

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 435 · function

```
NodeMask openvdb::OPENVDB_VERSION_NAME::util::NodeMask::operator !() const
```

AST · строки 435–435

```
435 Объявляет — NodeMask m(*this);
435 Вызывает m.toggle()
435 Возвращает m
```

<a id="sym-1877102"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::operator &

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 436 · function

```
NodeMask openvdb::OPENVDB_VERSION_NAME::util::NodeMask::operator &(const NodeMask & other) const
```

AST · строки 436–436

```
436 Объявляет — NodeMask m(*this);
436 Обновляет m операцией &= с other
436 Возвращает m
```

<a id="sym-1877103"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::operator |

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 437 · function

```
NodeMask openvdb::OPENVDB_VERSION_NAME::util::NodeMask::operator |(const NodeMask & other) const
```

AST · строки 437–437

```
437 Объявляет — NodeMask m(*this);
437 Обновляет m операцией |= с other
437 Возвращает m
```

<a id="sym-1877104"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::operator ^

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 438 · function

```
NodeMask openvdb::OPENVDB_VERSION_NAME::util::NodeMask::operator ^(const NodeMask & other) const
```

AST · строки 438–438

```
438 Объявляет — NodeMask m(*this);
438 Обновляет m операцией ^= с other
438 Возвращает m
```

<a id="sym-1877105"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::memUsage

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 441 · function

```
Index32 openvdb::OPENVDB_VERSION_NAME::util::NodeMask::memUsage()
```

AST · строки 441–441

```
441 Возвращает static_cast<Index32>(WORD_COUNT*sizeof(Word))
```

<a id="sym-1877106"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::countOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 443 · function

```
Index32 openvdb::OPENVDB_VERSION_NAME::util::NodeMask::countOn() const
```

AST · строки 443–448

```
445 Объявляет — Index32 sum = 0, n = WORD_COUNT;
446 Цикл — for (const Word* w = mWords; n--; ++w)
446   Обновляет sum операцией += с CountOn(*w)
447 Возвращает sum
```

<a id="sym-1877107"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::countOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 450 · function

```
Index32 openvdb::OPENVDB_VERSION_NAME::util::NodeMask::countOff() const
```

AST · строки 450–450

```
450 Возвращает SIZE-this->countOn()
```

<a id="sym-1877108"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::setOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 452 · function

```
void openvdb::OPENVDB_VERSION_NAME::util::NodeMask::setOn(Index32 n)
```

AST · строки 452–455

```
453 Вызывает OPENVDB_ASSERT( (n >> 6) < WORD_COUNT )
454 Обновляет mWords[n >> 6] операцией |= с Word(1) << (n & 63)
```

<a id="sym-1877109"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::setOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 457 · function

```
void openvdb::OPENVDB_VERSION_NAME::util::NodeMask::setOff(Index32 n)
```

AST · строки 457–460

```
458 Вызывает OPENVDB_ASSERT( (n >> 6) < WORD_COUNT )
459 Обновляет mWords[n >> 6] операцией &= с ~(Word(1) << (n & 63))
```

<a id="sym-1877110"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::set

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 462 · function

```
void openvdb::OPENVDB_VERSION_NAME::util::NodeMask::set(Index32 n,bool On)
```

AST · строки 462–462

```
462 Операция — On ? this->setOn(n) : this->setOff(n)
```

<a id="sym-1877111"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::set

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 464 · function

```
void openvdb::OPENVDB_VERSION_NAME::util::NodeMask::set(bool on)
```

AST · строки 464–469

```
466 Объявляет — const Word state = on ? ~Word(0) : Word(0);
467 Объявляет — Index32 n = WORD_COUNT;
468 Цикл — for (Word* w = mWords; n--; ++w)
468   Записывает в *w значение state
```

<a id="sym-1877112"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::setOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 471 · function

```
void openvdb::OPENVDB_VERSION_NAME::util::NodeMask::setOn()
```

AST · строки 471–475

```
473 Объявляет — Index32 n = WORD_COUNT;
474 Цикл — for (Word* w = mWords; n--; ++w)
474   Записывает в *w значение ~Word(0)
```

<a id="sym-1877113"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::setOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 477 · function

```
void openvdb::OPENVDB_VERSION_NAME::util::NodeMask::setOff()
```

AST · строки 477–481

```
479 Объявляет — Index32 n = WORD_COUNT;
480 Цикл — for (Word* w = mWords; n--; ++w)
480   Записывает в *w значение Word(0)
```

<a id="sym-1877114"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::toggle

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 483 · function

```
void openvdb::OPENVDB_VERSION_NAME::util::NodeMask::toggle(Index32 n)
```

AST · строки 483–486

```
484 Вызывает OPENVDB_ASSERT( (n >> 6) < WORD_COUNT )
485 Обновляет mWords[n >> 6] операцией ^= с Word(1) << (n & 63)
```

<a id="sym-1877115"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::toggle

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 488 · function

```
void openvdb::OPENVDB_VERSION_NAME::util::NodeMask::toggle()
```

AST · строки 488–492

```
490 Объявляет — Index32 n = WORD_COUNT;
491 Цикл — for (Word* w = mWords; n--; ++w)
491   Записывает в *w значение ~*w
```

<a id="sym-1877116"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::setFirstOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 494 · function

```
void openvdb::OPENVDB_VERSION_NAME::util::NodeMask::setFirstOn()
```

Передаёт управление this->setOn с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 494–494

```
494 Вызывает this->setOn(0)
```

<a id="sym-1877117"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::setLastOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 496 · function

```
void openvdb::OPENVDB_VERSION_NAME::util::NodeMask::setLastOn()
```

Передаёт управление this->setOn с аргументами SIZE-1. Сам вызов записан как отдельная инструкция.

AST · строки 496–496

```
496 Вызывает this->setOn(SIZE-1)
```

<a id="sym-1877118"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::setFirstOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 498 · function

```
void openvdb::OPENVDB_VERSION_NAME::util::NodeMask::setFirstOff()
```

Передаёт управление this->setOff с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 498–498

```
498 Вызывает this->setOff(0)
```

<a id="sym-1877119"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::setLastOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 500 · function

```
void openvdb::OPENVDB_VERSION_NAME::util::NodeMask::setLastOff()
```

Передаёт управление this->setOff с аргументами SIZE-1. Сам вызов записан как отдельная инструкция.

AST · строки 500–500

```
500 Вызывает this->setOff(SIZE-1)
```

<a id="sym-1877120"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::isOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 502 · function

```
bool openvdb::OPENVDB_VERSION_NAME::util::NodeMask::isOn(Index32 n) const
```

AST · строки 502–506

```
504 Вызывает OPENVDB_ASSERT( (n >> 6) < WORD_COUNT )
505 Возвращает 0 != (mWords[n >> 6] & (Word(1) << (n & 63)))
```

<a id="sym-1877121"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::isOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 508 · function

```
bool openvdb::OPENVDB_VERSION_NAME::util::NodeMask::isOff(Index32 n) const
```

AST · строки 508–508

```
508 Возвращает !this->isOn(n)
```

<a id="sym-1877122"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::isOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 510 · function

```
bool openvdb::OPENVDB_VERSION_NAME::util::NodeMask::isOn() const
```

AST · строки 510–515

```
512 Объявляет — int n = WORD_COUNT;
513 Цикл — for (const Word *w = mWords; n-- && *w++ == ~Word(0);)
513   Операция — ;
514 Возвращает n == -1
```

<a id="sym-1877123"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::isOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 517 · function

```
bool openvdb::OPENVDB_VERSION_NAME::util::NodeMask::isOff() const
```

AST · строки 517–522

```
519 Объявляет — int n = WORD_COUNT;
520 Цикл — for (const Word *w = mWords; n-- && *w++ == Word(0);)
520   Операция — ;
521 Возвращает n == -1
```

<a id="sym-1877124"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::isConstant

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 526 · function

```
bool openvdb::OPENVDB_VERSION_NAME::util::NodeMask::isConstant(bool & isOn) const
```

AST · строки 526–533

```
528 Записывает в isOn значение (mWords[0] == ~Word(0))
529 Если ( !isOn && mWords[0] != Word(0))
529   Возвращает false
530 Объявляет — const Word *w = mWords + 1, *n = mWords + WORD_COUNT;
531 Цикл с условием — while( w<n && *w == mWords[0] )
531   Операция — ++w
532 Возвращает w == n
```

<a id="sym-1877125"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::findFirstOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 534 · function

```
Index32 openvdb::OPENVDB_VERSION_NAME::util::NodeMask::findFirstOn() const
```

AST · строки 534–540

```
536 Объявляет — Index32 n = 0;
537 Объявляет — const Word* w = mWords;
538 Цикл — for (; n<WORD_COUNT && !*w; ++w, ++n)
538   Операция — ;
539 Возвращает n==WORD_COUNT ? SIZE : (n << 6) + FindLowestOn(*w)
```

<a id="sym-1877126"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::findFirstOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 541 · function

```
Index32 openvdb::OPENVDB_VERSION_NAME::util::NodeMask::findFirstOff() const
```

AST · строки 541–547

```
543 Объявляет — Index32 n = 0;
544 Объявляет — const Word* w = mWords;
545 Цикл — for (; n<WORD_COUNT && !~*w; ++w, ++n)
545   Операция — ;
546 Возвращает n==WORD_COUNT ? SIZE : (n << 6) + FindLowestOn(~*w)
```

<a id="sym-1877127"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::getWord

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 552 · function

```
WordT openvdb::OPENVDB_VERSION_NAME::util::NodeMask::getWord(Index n) const
```

AST · строки 552–556

```
554 Вызывает OPENVDB_ASSERT(n*8*sizeof(WordT) < SIZE)
555 Возвращает reinterpret_cast<const WordT*>(mWords)[n]
```

<a id="sym-1877128"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::getWord

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 558 · function

```
WordT & openvdb::OPENVDB_VERSION_NAME::util::NodeMask::getWord(Index n)
```

Границы Ctags · строки 558–562

```
560 Вызывает OPENVDB_ASSERT(n*8*sizeof(WordT) < SIZE)
561 Возвращает reinterpret_cast<WordT*>(mWords)[n]
```

<a id="sym-1877129"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::save

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 565 · function

```
void openvdb::OPENVDB_VERSION_NAME::util::NodeMask::save(std::ostream & os) const
```

AST · строки 565–568

```
567 Вызывает os.write(reinterpret_cast<const char*>(mWords), this->memUsage())
```

<a id="sym-1877130"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::load

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 569 · function

```
void openvdb::OPENVDB_VERSION_NAME::util::NodeMask::load(std::istream & is)
```

AST · строки 569–569

```
569 Вызывает is.read(reinterpret_cast<char*>(mWords), this->memUsage())
```

<a id="sym-1877131"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::seek

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 570 · function

```
void openvdb::OPENVDB_VERSION_NAME::util::NodeMask::seek(std::istream & is) const
```

AST · строки 570–570

```
570 Вызывает is.seekg(this->memUsage(), std::ios_base::cur)
```

<a id="sym-1877132"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::printInfo

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 572 · function

```
void openvdb::OPENVDB_VERSION_NAME::util::NodeMask::printInfo(std::ostream & os=std::cout) const
```

AST · строки 572–576

```
574 Операция — os << "NodeMask: Dim=" << DIM << " Log2Dim=" << Log2Dim << " Bit count=" << SIZE << " word count=" << WORD_COUNT << std::endl
```

<a id="sym-1877133"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::printBits

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 577 · function

```
void openvdb::OPENVDB_VERSION_NAME::util::NodeMask::printBits(std::ostream & os=std::cout,Index32 max_out=80u) const
```

AST · строки 577–588

```
579 Объявляет — const Index32 n=(SIZE>max_out ? max_out : SIZE);
580 Цикл — for (Index32 i=0; i < n; ++i)
581   Если ( !(i & 63) )
582     Операция — os << "||"
583   Иначе
583     Если ( !(i%8) )
584       Операция — os << "|"
585   Операция — os << this->isOn(i)
587 Операция — os << "|" << std::endl
```

<a id="sym-1877134"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::printAll

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 589 · function

```
void openvdb::OPENVDB_VERSION_NAME::util::NodeMask::printAll(std::ostream & os=std::cout,Index32 max_out=80u) const
```

AST · строки 589–593

```
591 Вызывает this->printInfo(os)
592 Вызывает this->printBits(os, max_out)
```

<a id="sym-1877135"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::findNextOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 595 · function

```
Index32 openvdb::OPENVDB_VERSION_NAME::util::NodeMask::findNextOn(Index32 start) const
```

AST · строки 595–605

```
597 Объявляет — Index32 n = start >> 6;
598 Если (n >= WORD_COUNT)
598   Возвращает SIZE
599 Объявляет — Index32 m = start & 63;
600 Объявляет — Word b = mWords[n];
601 Если (b & (Word(1) << m))
601   Возвращает start
602 Обновляет b операцией &= с ~Word(0) << m
603 Цикл с условием — while(!b && ++n<WORD_COUNT)
603   Записывает в b значение mWords[n]
604 Возвращает (!b ? SIZE : (n << 6) + FindLowestOn(b))
```

<a id="sym-1877136"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::findNextOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 607 · function

```
Index32 openvdb::OPENVDB_VERSION_NAME::util::NodeMask::findNextOff(Index32 start) const
```

AST · строки 607–617

```
609 Объявляет — Index32 n = start >> 6;
610 Если (n >= WORD_COUNT)
610   Возвращает SIZE
611 Объявляет — Index32 m = start & 63;
612 Объявляет — Word b = ~mWords[n];
613 Если (b & (Word(1) << m))
613   Возвращает start
614 Обновляет b операцией &= с ~Word(0) << m
615 Цикл с условием — while(!b && ++n<WORD_COUNT)
615   Записывает в b значение ~mWords[n]
616 Возвращает (!b ? SIZE : (n << 6) + FindLowestOn(b))
```

<a id="sym-1877137"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::NodeMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 639 · function

```
openvdb::OPENVDB_VERSION_NAME::util::NodeMask::NodeMask()
```

AST · строки 639–639

```
639 Инициализирует — : mByte(0x00U)
639 Пустое тело функции.
```

<a id="sym-1877138"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::NodeMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 641 · function

```
openvdb::OPENVDB_VERSION_NAME::util::NodeMask::NodeMask(bool on)
```

AST · строки 641–641

```
641 Инициализирует — : mByte(on ? 0xFFU : 0x00U)
641 Пустое тело функции.
```

<a id="sym-1877139"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::NodeMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 643 · function

```
openvdb::OPENVDB_VERSION_NAME::util::NodeMask::NodeMask(const NodeMask & other)
```

AST · строки 643–643

```
643 Инициализирует — : mByte(other.mByte)
643 Пустое тело функции.
```

<a id="sym-1877140"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::~NodeMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 645 · function

```
openvdb::OPENVDB_VERSION_NAME::util::NodeMask::~NodeMask()
```

AST · строки 645–645

```
645 Пустое тело функции.
```

<a id="sym-1877141"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 647 · function

```
void openvdb::OPENVDB_VERSION_NAME::util::NodeMask::operator =(const NodeMask & other)
```

Выполняет присваивание mByte из other.mByte. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 647–647

```
647 Записывает в mByte значение other.mByte
```

<a id="sym-1877142"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::beginOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 653 · function

```
OnIterator openvdb::OPENVDB_VERSION_NAME::util::NodeMask::beginOn() const
```

AST · строки 653–653

```
653 Возвращает OnIterator(this->findFirstOn(),this)
```

<a id="sym-1877143"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::endOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 654 · function

```
OnIterator openvdb::OPENVDB_VERSION_NAME::util::NodeMask::endOn() const
```

Возвращает результат OnIterator с аргументами SIZE,this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 654–654

```
654 Возвращает OnIterator(SIZE,this)
```

<a id="sym-1877144"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::beginOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 655 · function

```
OffIterator openvdb::OPENVDB_VERSION_NAME::util::NodeMask::beginOff() const
```

AST · строки 655–655

```
655 Возвращает OffIterator(this->findFirstOff(),this)
```

<a id="sym-1877145"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::endOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 656 · function

```
OffIterator openvdb::OPENVDB_VERSION_NAME::util::NodeMask::endOff() const
```

Возвращает результат OffIterator с аргументами SIZE,this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 656–656

```
656 Возвращает OffIterator(SIZE,this)
```

<a id="sym-1877146"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::beginDense

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 657 · function

```
DenseIterator openvdb::OPENVDB_VERSION_NAME::util::NodeMask::beginDense() const
```

Возвращает результат DenseIterator с аргументами 0,this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 657–657

```
657 Возвращает DenseIterator(0,this)
```

<a id="sym-1877147"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::endDense

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 658 · function

```
DenseIterator openvdb::OPENVDB_VERSION_NAME::util::NodeMask::endDense() const
```

Возвращает результат DenseIterator с аргументами SIZE,this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 658–658

```
658 Возвращает DenseIterator(SIZE,this)
```

<a id="sym-1877148"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::operator ==

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 660 · function

```
bool openvdb::OPENVDB_VERSION_NAME::util::NodeMask::operator ==(const NodeMask & other) const
```

Результат определяет оператор == для левого операнда mByte и правого операнда other.mByte.

AST · строки 660–660

```
660 Возвращает mByte == other.mByte
```

<a id="sym-1877149"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::operator !=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 662 · function

```
bool openvdb::OPENVDB_VERSION_NAME::util::NodeMask::operator !=(const NodeMask & other) const
```

Результат определяет оператор != для левого операнда mByte и правого операнда other.mByte.

AST · строки 662–662

```
662 Возвращает mByte != other.mByte
```

<a id="sym-1877150"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::foreach

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 675 · function

```
const NodeMask & openvdb::OPENVDB_VERSION_NAME::util::NodeMask::foreach(const NodeMask & other,const WordOp & op)
```

Границы Ctags · строки 675–679

```
677 Вызывает op(mByte, other.mByte)
678 Возвращает *this
```

<a id="sym-1877151"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::foreach

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 681 · function

```
const NodeMask & openvdb::OPENVDB_VERSION_NAME::util::NodeMask::foreach(const NodeMask & other1,const NodeMask & other2,const WordOp & op)
```

Границы Ctags · строки 681–685

```
683 Вызывает op(mByte, other1.mByte, other2.mByte)
684 Возвращает *this
```

<a id="sym-1877152"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::foreach

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 687 · function

```
const NodeMask & openvdb::OPENVDB_VERSION_NAME::util::NodeMask::foreach(const NodeMask & other1,const NodeMask & other2,const NodeMask & other3,const WordOp & op)
```

Границы Ctags · строки 687–692

```
690 Вызывает op(mByte, other1.mByte, other2.mByte, other3.mByte)
691 Возвращает *this
```

<a id="sym-1877153"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::operator &=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 694 · function

```
const NodeMask & openvdb::OPENVDB_VERSION_NAME::util::NodeMask::operator &=(const NodeMask & other)
```

Границы Ctags · строки 694–698

```
696 Обновляет mByte операцией &= с other.mByte
697 Возвращает *this
```

<a id="sym-1877154"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::operator |=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 700 · function

```
const NodeMask & openvdb::OPENVDB_VERSION_NAME::util::NodeMask::operator |=(const NodeMask & other)
```

Границы Ctags · строки 700–704

```
702 Обновляет mByte операцией |= с other.mByte
703 Возвращает *this
```

<a id="sym-1877155"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::operator -=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 706 · function

```
const NodeMask & openvdb::OPENVDB_VERSION_NAME::util::NodeMask::operator -=(const NodeMask & other)
```

Границы Ctags · строки 706–710

```
708 Обновляет mByte операцией &= с static_cast<Byte>(~other.mByte)
709 Возвращает *this
```

<a id="sym-1877156"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::operator ^=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 712 · function

```
const NodeMask & openvdb::OPENVDB_VERSION_NAME::util::NodeMask::operator ^=(const NodeMask & other)
```

Границы Ctags · строки 712–716

```
714 Обновляет mByte операцией ^= с other.mByte
715 Возвращает *this
```

<a id="sym-1877157"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::operator !

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 717 · function

```
NodeMask openvdb::OPENVDB_VERSION_NAME::util::NodeMask::operator !() const
```

AST · строки 717–717

```
717 Объявляет — NodeMask m(*this);
717 Вызывает m.toggle()
717 Возвращает m
```

<a id="sym-1877158"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::operator &

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 718 · function

```
NodeMask openvdb::OPENVDB_VERSION_NAME::util::NodeMask::operator &(const NodeMask & other) const
```

AST · строки 718–718

```
718 Объявляет — NodeMask m(*this);
718 Обновляет m операцией &= с other
718 Возвращает m
```

<a id="sym-1877159"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::operator |

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 719 · function

```
NodeMask openvdb::OPENVDB_VERSION_NAME::util::NodeMask::operator |(const NodeMask & other) const
```

AST · строки 719–719

```
719 Объявляет — NodeMask m(*this);
719 Обновляет m операцией |= с other
719 Возвращает m
```

<a id="sym-1877160"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::operator ^

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 720 · function

```
NodeMask openvdb::OPENVDB_VERSION_NAME::util::NodeMask::operator ^(const NodeMask & other) const
```

AST · строки 720–720

```
720 Объявляет — NodeMask m(*this);
720 Обновляет m операцией ^= с other
720 Возвращает m
```

<a id="sym-1877161"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::memUsage

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 722 · function

```
Index32 openvdb::OPENVDB_VERSION_NAME::util::NodeMask::memUsage()
```

AST · строки 722–722

```
722 Возвращает 1
```

<a id="sym-1877162"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::countOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 724 · function

```
Index32 openvdb::OPENVDB_VERSION_NAME::util::NodeMask::countOn() const
```

Возвращает результат CountOn с аргументами mByte. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 724–724

```
724 Возвращает CountOn(mByte)
```

<a id="sym-1877163"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::countOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 726 · function

```
Index32 openvdb::OPENVDB_VERSION_NAME::util::NodeMask::countOff() const
```

Возвращает результат CountOff с аргументами mByte. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 726–726

```
726 Возвращает CountOff(mByte)
```

<a id="sym-1877164"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::setOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 728 · function

```
void openvdb::OPENVDB_VERSION_NAME::util::NodeMask::setOn(Index32 n)
```

AST · строки 728–731

```
729 Вызывает OPENVDB_ASSERT( n < 8 )
730 Записывает в mByte значение static_cast<Byte>(mByte | 0x01U << (n & 7))
```

<a id="sym-1877165"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::setOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 733 · function

```
void openvdb::OPENVDB_VERSION_NAME::util::NodeMask::setOff(Index32 n)
```

AST · строки 733–736

```
734 Вызывает OPENVDB_ASSERT( n < 8 )
735 Записывает в mByte значение static_cast<Byte>(mByte & ~(0x01U << (n & 7)))
```

<a id="sym-1877166"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::set

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 738 · function

```
void openvdb::OPENVDB_VERSION_NAME::util::NodeMask::set(Index32 n,bool On)
```

AST · строки 738–738

```
738 Операция — On ? this->setOn(n) : this->setOff(n)
```

<a id="sym-1877167"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::set

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 740 · function

```
void openvdb::OPENVDB_VERSION_NAME::util::NodeMask::set(bool on)
```

AST · строки 740–740

```
740 Записывает в mByte значение on ? 0xFFU : 0x00U
```

<a id="sym-1877168"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::setOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 742 · function

```
void openvdb::OPENVDB_VERSION_NAME::util::NodeMask::setOn()
```

AST · строки 742–742

```
742 Записывает в mByte значение 0xFFU
```

<a id="sym-1877169"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::setOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 744 · function

```
void openvdb::OPENVDB_VERSION_NAME::util::NodeMask::setOff()
```

AST · строки 744–744

```
744 Записывает в mByte значение 0x00U
```

<a id="sym-1877170"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::toggle

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 746 · function

```
void openvdb::OPENVDB_VERSION_NAME::util::NodeMask::toggle(Index32 n)
```

AST · строки 746–749

```
747 Вызывает OPENVDB_ASSERT( n < 8 )
748 Записывает в mByte значение static_cast<Byte>(mByte ^ 0x01U << (n & 7))
```

<a id="sym-1877171"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::toggle

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 751 · function

```
void openvdb::OPENVDB_VERSION_NAME::util::NodeMask::toggle()
```

AST · строки 751–751

```
751 Записывает в mByte значение static_cast<Byte>(~mByte)
```

<a id="sym-1877172"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::setFirstOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 753 · function

```
void openvdb::OPENVDB_VERSION_NAME::util::NodeMask::setFirstOn()
```

Передаёт управление this->setOn с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 753–753

```
753 Вызывает this->setOn(0)
```

<a id="sym-1877173"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::setLastOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 755 · function

```
void openvdb::OPENVDB_VERSION_NAME::util::NodeMask::setLastOn()
```

Передаёт управление this->setOn с аргументами 7. Сам вызов записан как отдельная инструкция.

AST · строки 755–755

```
755 Вызывает this->setOn(7)
```

<a id="sym-1877174"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::setFirstOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 757 · function

```
void openvdb::OPENVDB_VERSION_NAME::util::NodeMask::setFirstOff()
```

Передаёт управление this->setOff с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 757–757

```
757 Вызывает this->setOff(0)
```

<a id="sym-1877175"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::setLastOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 759 · function

```
void openvdb::OPENVDB_VERSION_NAME::util::NodeMask::setLastOff()
```

Передаёт управление this->setOff с аргументами 7. Сам вызов записан как отдельная инструкция.

AST · строки 759–759

```
759 Вызывает this->setOff(7)
```

<a id="sym-1877176"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::isOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 761 · function

```
bool openvdb::OPENVDB_VERSION_NAME::util::NodeMask::isOn(Index32 n) const
```

AST · строки 761–765

```
763 Вызывает OPENVDB_ASSERT( n < 8 )
764 Возвращает mByte & (0x01U << (n & 7))
```

<a id="sym-1877177"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::isOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 767 · function

```
bool openvdb::OPENVDB_VERSION_NAME::util::NodeMask::isOff(Index32 n) const
```

AST · строки 767–767

```
767 Возвращает !this->isOn(n)
```

<a id="sym-1877178"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::isOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 769 · function

```
bool openvdb::OPENVDB_VERSION_NAME::util::NodeMask::isOn() const
```

AST · строки 769–769

```
769 Возвращает mByte == 0xFFU
```

<a id="sym-1877179"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::isOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 771 · function

```
bool openvdb::OPENVDB_VERSION_NAME::util::NodeMask::isOff() const
```

Результат определяет оператор == для левого операнда mByte и правого операнда 0.

AST · строки 771–771

```
771 Возвращает mByte == 0
```

<a id="sym-1877180"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::isConstant

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 775 · function

```
bool openvdb::OPENVDB_VERSION_NAME::util::NodeMask::isConstant(bool & isOn) const
```

AST · строки 775–779

```
777 Записывает в isOn значение this->isOn()
778 Возвращает isOn || this->isOff()
```

<a id="sym-1877181"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::findFirstOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 780 · function

```
Index32 openvdb::OPENVDB_VERSION_NAME::util::NodeMask::findFirstOn() const
```

AST · строки 780–780

```
780 Возвращает mByte ? FindLowestOn(mByte) : 8
```

<a id="sym-1877182"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::findFirstOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 781 · function

```
Index32 openvdb::OPENVDB_VERSION_NAME::util::NodeMask::findFirstOff() const
```

AST · строки 781–785

```
783 Объявляет — const Byte b = static_cast<Byte>(~mByte);
784 Возвращает b ? FindLowestOn(b) : 8
```

<a id="sym-1877183"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::save

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 806 · function

```
void openvdb::OPENVDB_VERSION_NAME::util::NodeMask::save(std::ostream & os) const
```

AST · строки 806–806

```
806 Вызывает os.write(reinterpret_cast<const char*>(&mByte), 1)
```

<a id="sym-1877184"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::load

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 807 · function

```
void openvdb::OPENVDB_VERSION_NAME::util::NodeMask::load(std::istream & is)
```

AST · строки 807–807

```
807 Вызывает is.read(reinterpret_cast<char*>(&mByte), 1)
```

<a id="sym-1877185"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::seek

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 808 · function

```
void openvdb::OPENVDB_VERSION_NAME::util::NodeMask::seek(std::istream & is) const
```

Передаёт управление is.seekg с аргументами 1, std::ios_base::cur. Сам вызов записан как отдельная инструкция.

AST · строки 808–808

```
808 Вызывает is.seekg(1, std::ios_base::cur)
```

<a id="sym-1877186"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::printInfo

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 810 · function

```
void openvdb::OPENVDB_VERSION_NAME::util::NodeMask::printInfo(std::ostream & os=std::cout) const
```

AST · строки 810–813

```
812 Операция — os << "NodeMask: Dim=2, Log2Dim=1, Bit count=8, Word count=1"<<std::endl
```

<a id="sym-1877187"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::printBits

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 814 · function

```
void openvdb::OPENVDB_VERSION_NAME::util::NodeMask::printBits(std::ostream & os=std::cout) const
```

AST · строки 814–819

```
816 Операция — os << "||"
817 Цикл — for (Index32 i=0; i < 8; ++i)
817   Операция — os << this->isOn(i)
818 Операция — os << "||" << std::endl
```

<a id="sym-1877188"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::printAll

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 820 · function

```
void openvdb::OPENVDB_VERSION_NAME::util::NodeMask::printAll(std::ostream & os=std::cout) const
```

AST · строки 820–824

```
822 Вызывает this->printInfo(os)
823 Вызывает this->printBits(os)
```

<a id="sym-1877189"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::findNextOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 826 · function

```
Index32 openvdb::OPENVDB_VERSION_NAME::util::NodeMask::findNextOn(Index32 start) const
```

AST · строки 826–831

```
828 Если (start>=8)
828   Возвращает 8
829 Объявляет — const Byte b = static_cast<Byte>(mByte & (0xFFU << start));
830 Возвращает b ? FindLowestOn(b) : 8
```

<a id="sym-1877190"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::findNextOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 833 · function

```
Index32 openvdb::OPENVDB_VERSION_NAME::util::NodeMask::findNextOff(Index32 start) const
```

AST · строки 833–838

```
835 Если (start>=8)
835   Возвращает 8
836 Объявляет — const Byte b = static_cast<Byte>(~mByte & (0xFFU << start));
837 Возвращает b ? FindLowestOn(b) : 8
```

<a id="sym-1877191"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::NodeMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 861 · function

```
openvdb::OPENVDB_VERSION_NAME::util::NodeMask::NodeMask()
```

AST · строки 861–861

```
861 Инициализирует — : mWord(UINT64_C(0x00))
861 Пустое тело функции.
```

<a id="sym-1877192"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::NodeMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 863 · function

```
openvdb::OPENVDB_VERSION_NAME::util::NodeMask::NodeMask(bool on)
```

AST · строки 863–863

```
863 Инициализирует — : mWord(on ? UINT64_C(0xFFFFFFFFFFFFFFFF) : UINT64_C(0x00))
863 Пустое тело функции.
```

<a id="sym-1877193"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::NodeMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 865 · function

```
openvdb::OPENVDB_VERSION_NAME::util::NodeMask::NodeMask(const NodeMask & other)
```

AST · строки 865–865

```
865 Инициализирует — : mWord(other.mWord)
865 Пустое тело функции.
```

<a id="sym-1877194"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::~NodeMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 867 · function

```
openvdb::OPENVDB_VERSION_NAME::util::NodeMask::~NodeMask()
```

AST · строки 867–867

```
867 Пустое тело функции.
```

<a id="sym-1877195"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 869 · function

```
void openvdb::OPENVDB_VERSION_NAME::util::NodeMask::operator =(const NodeMask & other)
```

Выполняет присваивание mWord из other.mWord. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 869–869

```
869 Записывает в mWord значение other.mWord
```

<a id="sym-1877196"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::beginOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 875 · function

```
OnIterator openvdb::OPENVDB_VERSION_NAME::util::NodeMask::beginOn() const
```

AST · строки 875–875

```
875 Возвращает OnIterator(this->findFirstOn(),this)
```

<a id="sym-1877197"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::endOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 876 · function

```
OnIterator openvdb::OPENVDB_VERSION_NAME::util::NodeMask::endOn() const
```

Возвращает результат OnIterator с аргументами SIZE,this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 876–876

```
876 Возвращает OnIterator(SIZE,this)
```

<a id="sym-1877198"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::beginOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 877 · function

```
OffIterator openvdb::OPENVDB_VERSION_NAME::util::NodeMask::beginOff() const
```

AST · строки 877–877

```
877 Возвращает OffIterator(this->findFirstOff(),this)
```

<a id="sym-1877199"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::endOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 878 · function

```
OffIterator openvdb::OPENVDB_VERSION_NAME::util::NodeMask::endOff() const
```

Возвращает результат OffIterator с аргументами SIZE,this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 878–878

```
878 Возвращает OffIterator(SIZE,this)
```

<a id="sym-1877200"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::beginDense

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 879 · function

```
DenseIterator openvdb::OPENVDB_VERSION_NAME::util::NodeMask::beginDense() const
```

Возвращает результат DenseIterator с аргументами 0,this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 879–879

```
879 Возвращает DenseIterator(0,this)
```

<a id="sym-1877201"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::endDense

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 880 · function

```
DenseIterator openvdb::OPENVDB_VERSION_NAME::util::NodeMask::endDense() const
```

Возвращает результат DenseIterator с аргументами SIZE,this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 880–880

```
880 Возвращает DenseIterator(SIZE,this)
```

<a id="sym-1877202"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::operator ==

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 882 · function

```
bool openvdb::OPENVDB_VERSION_NAME::util::NodeMask::operator ==(const NodeMask & other) const
```

Результат определяет оператор == для левого операнда mWord и правого операнда other.mWord.

AST · строки 882–882

```
882 Возвращает mWord == other.mWord
```

<a id="sym-1877203"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::operator !=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 884 · function

```
bool openvdb::OPENVDB_VERSION_NAME::util::NodeMask::operator !=(const NodeMask & other) const
```

Результат определяет оператор != для левого операнда mWord и правого операнда other.mWord.

AST · строки 884–884

```
884 Возвращает mWord != other.mWord
```

<a id="sym-1877204"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::foreach

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 897 · function

```
const NodeMask & openvdb::OPENVDB_VERSION_NAME::util::NodeMask::foreach(const NodeMask & other,const WordOp & op)
```

Границы Ctags · строки 897–901

```
899 Вызывает op(mWord, other.mWord)
900 Возвращает *this
```

<a id="sym-1877205"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::foreach

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 903 · function

```
const NodeMask & openvdb::OPENVDB_VERSION_NAME::util::NodeMask::foreach(const NodeMask & other1,const NodeMask & other2,const WordOp & op)
```

Границы Ctags · строки 903–907

```
905 Вызывает op(mWord, other1.mWord, other2.mWord)
906 Возвращает *this
```

<a id="sym-1877206"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::foreach

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 909 · function

```
const NodeMask & openvdb::OPENVDB_VERSION_NAME::util::NodeMask::foreach(const NodeMask & other1,const NodeMask & other2,const NodeMask & other3,const WordOp & op)
```

Границы Ctags · строки 909–914

```
912 Вызывает op(mWord, other1.mWord, other2.mWord, other3.mWord)
913 Возвращает *this
```

<a id="sym-1877207"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::operator &=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 916 · function

```
const NodeMask & openvdb::OPENVDB_VERSION_NAME::util::NodeMask::operator &=(const NodeMask & other)
```

Границы Ctags · строки 916–920

```
918 Обновляет mWord операцией &= с other.mWord
919 Возвращает *this
```

<a id="sym-1877208"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::operator |=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 922 · function

```
const NodeMask & openvdb::OPENVDB_VERSION_NAME::util::NodeMask::operator |=(const NodeMask & other)
```

Границы Ctags · строки 922–926

```
924 Обновляет mWord операцией |= с other.mWord
925 Возвращает *this
```

<a id="sym-1877209"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::operator -=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 928 · function

```
const NodeMask & openvdb::OPENVDB_VERSION_NAME::util::NodeMask::operator -=(const NodeMask & other)
```

Границы Ctags · строки 928–932

```
930 Обновляет mWord операцией &= с ~other.mWord
931 Возвращает *this
```

<a id="sym-1877210"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::operator ^=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 934 · function

```
const NodeMask & openvdb::OPENVDB_VERSION_NAME::util::NodeMask::operator ^=(const NodeMask & other)
```

Границы Ctags · строки 934–938

```
936 Обновляет mWord операцией ^= с other.mWord
937 Возвращает *this
```

<a id="sym-1877211"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::operator !

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 939 · function

```
NodeMask openvdb::OPENVDB_VERSION_NAME::util::NodeMask::operator !() const
```

AST · строки 939–939

```
939 Объявляет — NodeMask m(*this);
939 Вызывает m.toggle()
939 Возвращает m
```

<a id="sym-1877212"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::operator &

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 940 · function

```
NodeMask openvdb::OPENVDB_VERSION_NAME::util::NodeMask::operator &(const NodeMask & other) const
```

AST · строки 940–940

```
940 Объявляет — NodeMask m(*this);
940 Обновляет m операцией &= с other
940 Возвращает m
```

<a id="sym-1877213"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::operator |

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 941 · function

```
NodeMask openvdb::OPENVDB_VERSION_NAME::util::NodeMask::operator |(const NodeMask & other) const
```

AST · строки 941–941

```
941 Объявляет — NodeMask m(*this);
941 Обновляет m операцией |= с other
941 Возвращает m
```

<a id="sym-1877214"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::operator ^

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 942 · function

```
NodeMask openvdb::OPENVDB_VERSION_NAME::util::NodeMask::operator ^(const NodeMask & other) const
```

AST · строки 942–942

```
942 Объявляет — NodeMask m(*this);
942 Обновляет m операцией ^= с other
942 Возвращает m
```

<a id="sym-1877215"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::memUsage

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 944 · function

```
Index32 openvdb::OPENVDB_VERSION_NAME::util::NodeMask::memUsage()
```

AST · строки 944–944

```
944 Возвращает 8
```

<a id="sym-1877216"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::countOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 946 · function

```
Index32 openvdb::OPENVDB_VERSION_NAME::util::NodeMask::countOn() const
```

Возвращает результат CountOn с аргументами mWord. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 946–946

```
946 Возвращает CountOn(mWord)
```

<a id="sym-1877217"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::countOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 948 · function

```
Index32 openvdb::OPENVDB_VERSION_NAME::util::NodeMask::countOff() const
```

Возвращает результат CountOff с аргументами mWord. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 948–948

```
948 Возвращает CountOff(mWord)
```

<a id="sym-1877218"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::setOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 950 · function

```
void openvdb::OPENVDB_VERSION_NAME::util::NodeMask::setOn(Index32 n)
```

AST · строки 950–953

```
951 Вызывает OPENVDB_ASSERT( n < 64 )
952 Обновляет mWord операцией |= с UINT64_C(0x01) << (n & 63)
```

<a id="sym-1877219"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::setOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 955 · function

```
void openvdb::OPENVDB_VERSION_NAME::util::NodeMask::setOff(Index32 n)
```

AST · строки 955–958

```
956 Вызывает OPENVDB_ASSERT( n < 64 )
957 Обновляет mWord операцией &= с ~(UINT64_C(0x01) << (n & 63))
```

<a id="sym-1877220"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::set

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 960 · function

```
void openvdb::OPENVDB_VERSION_NAME::util::NodeMask::set(Index32 n,bool On)
```

AST · строки 960–960

```
960 Операция — On ? this->setOn(n) : this->setOff(n)
```

<a id="sym-1877221"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::set

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 962 · function

```
void openvdb::OPENVDB_VERSION_NAME::util::NodeMask::set(bool on)
```

AST · строки 962–962

```
962 Записывает в mWord значение on ? UINT64_C(0xFFFFFFFFFFFFFFFF) : UINT64_C(0x00)
```

<a id="sym-1877222"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::setOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 964 · function

```
void openvdb::OPENVDB_VERSION_NAME::util::NodeMask::setOn()
```

AST · строки 964–964

```
964 Записывает в mWord значение UINT64_C(0xFFFFFFFFFFFFFFFF)
```

<a id="sym-1877223"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::setOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 966 · function

```
void openvdb::OPENVDB_VERSION_NAME::util::NodeMask::setOff()
```

AST · строки 966–966

```
966 Записывает в mWord значение UINT64_C(0x00)
```

<a id="sym-1877224"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::toggle

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 968 · function

```
void openvdb::OPENVDB_VERSION_NAME::util::NodeMask::toggle(Index32 n)
```

AST · строки 968–971

```
969 Вызывает OPENVDB_ASSERT( n < 64 )
970 Обновляет mWord операцией ^= с UINT64_C(0x01) << (n & 63)
```

<a id="sym-1877225"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::toggle

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 973 · function

```
void openvdb::OPENVDB_VERSION_NAME::util::NodeMask::toggle()
```

AST · строки 973–973

```
973 Записывает в mWord значение ~mWord
```

<a id="sym-1877226"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::setFirstOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 975 · function

```
void openvdb::OPENVDB_VERSION_NAME::util::NodeMask::setFirstOn()
```

Передаёт управление this->setOn с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 975–975

```
975 Вызывает this->setOn(0)
```

<a id="sym-1877227"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::setLastOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 977 · function

```
void openvdb::OPENVDB_VERSION_NAME::util::NodeMask::setLastOn()
```

Передаёт управление this->setOn с аргументами 63. Сам вызов записан как отдельная инструкция.

AST · строки 977–977

```
977 Вызывает this->setOn(63)
```

<a id="sym-1877228"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::setFirstOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 979 · function

```
void openvdb::OPENVDB_VERSION_NAME::util::NodeMask::setFirstOff()
```

Передаёт управление this->setOff с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 979–979

```
979 Вызывает this->setOff(0)
```

<a id="sym-1877229"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::setLastOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 981 · function

```
void openvdb::OPENVDB_VERSION_NAME::util::NodeMask::setLastOff()
```

Передаёт управление this->setOff с аргументами 63. Сам вызов записан как отдельная инструкция.

AST · строки 981–981

```
981 Вызывает this->setOff(63)
```

<a id="sym-1877230"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::isOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 983 · function

```
bool openvdb::OPENVDB_VERSION_NAME::util::NodeMask::isOn(Index32 n) const
```

AST · строки 983–987

```
985 Вызывает OPENVDB_ASSERT( n < 64 )
986 Возвращает 0 != (mWord & (UINT64_C(0x01) << (n & 63)))
```

<a id="sym-1877231"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::isOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 989 · function

```
bool openvdb::OPENVDB_VERSION_NAME::util::NodeMask::isOff(Index32 n) const
```

AST · строки 989–989

```
989 Возвращает !this->isOn(n)
```

<a id="sym-1877232"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::isOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 991 · function

```
bool openvdb::OPENVDB_VERSION_NAME::util::NodeMask::isOn() const
```

AST · строки 991–991

```
991 Возвращает mWord == UINT64_C(0xFFFFFFFFFFFFFFFF)
```

<a id="sym-1877233"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::isOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 993 · function

```
bool openvdb::OPENVDB_VERSION_NAME::util::NodeMask::isOff() const
```

Результат определяет оператор == для левого операнда mWord и правого операнда 0.

AST · строки 993–993

```
993 Возвращает mWord == 0
```

<a id="sym-1877234"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::isConstant

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 997 · function

```
bool openvdb::OPENVDB_VERSION_NAME::util::NodeMask::isConstant(bool & isOn) const
```

AST · строки 997–1000

```
998 Записывает в isOn значение this->isOn()
999 Возвращает isOn || this->isOff()
```

<a id="sym-1877235"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::findFirstOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 1001 · function

```
Index32 openvdb::OPENVDB_VERSION_NAME::util::NodeMask::findFirstOn() const
```

AST · строки 1001–1001

```
1001 Возвращает mWord ? FindLowestOn(mWord) : 64
```

<a id="sym-1877236"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::findFirstOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 1002 · function

```
Index32 openvdb::OPENVDB_VERSION_NAME::util::NodeMask::findFirstOff() const
```

AST · строки 1002–1006

```
1004 Объявляет — const Word w = ~mWord;
1005 Возвращает w ? FindLowestOn(w) : 64
```

<a id="sym-1877237"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::getWord

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 1010 · function

```
WordT openvdb::OPENVDB_VERSION_NAME::util::NodeMask::getWord(Index n) const
```

AST · строки 1010–1014

```
1012 Вызывает OPENVDB_ASSERT(n*8*sizeof(WordT) < SIZE)
1013 Возвращает reinterpret_cast<const WordT*>(&mWord)[n]
```

<a id="sym-1877238"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::getWord

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 1016 · function

```
WordT & openvdb::OPENVDB_VERSION_NAME::util::NodeMask::getWord(Index n)
```

Границы Ctags · строки 1016–1020

```
1018 Вызывает OPENVDB_ASSERT(n*8*sizeof(WordT) < SIZE)
1019 Возвращает reinterpret_cast<WordT*>(mWord)[n]
```

<a id="sym-1877239"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::save

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 1022 · function

```
void openvdb::OPENVDB_VERSION_NAME::util::NodeMask::save(std::ostream & os) const
```

AST · строки 1022–1022

```
1022 Вызывает os.write(reinterpret_cast<const char*>(&mWord), 8)
```

<a id="sym-1877240"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::load

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 1023 · function

```
void openvdb::OPENVDB_VERSION_NAME::util::NodeMask::load(std::istream & is)
```

AST · строки 1023–1023

```
1023 Вызывает is.read(reinterpret_cast<char*>(&mWord), 8)
```

<a id="sym-1877241"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::seek

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 1024 · function

```
void openvdb::OPENVDB_VERSION_NAME::util::NodeMask::seek(std::istream & is) const
```

Передаёт управление is.seekg с аргументами 8, std::ios_base::cur. Сам вызов записан как отдельная инструкция.

AST · строки 1024–1024

```
1024 Вызывает is.seekg(8, std::ios_base::cur)
```

<a id="sym-1877242"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::printInfo

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 1026 · function

```
void openvdb::OPENVDB_VERSION_NAME::util::NodeMask::printInfo(std::ostream & os=std::cout) const
```

AST · строки 1026–1029

```
1028 Операция — os << "NodeMask: Dim=4, Log2Dim=2, Bit count=64, Word count=1"<<std::endl
```

<a id="sym-1877243"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::printBits

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 1030 · function

```
void openvdb::OPENVDB_VERSION_NAME::util::NodeMask::printBits(std::ostream & os=std::cout) const
```

AST · строки 1030–1038

```
1032 Операция — os << "|"
1033 Цикл — for (Index32 i=0; i < 64; ++i)
1034   Если ( !(i%8) )
1034     Операция — os << "|"
1035   Операция — os << this->isOn(i)
1037 Операция — os << "||" << std::endl
```

<a id="sym-1877244"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::printAll

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 1039 · function

```
void openvdb::OPENVDB_VERSION_NAME::util::NodeMask::printAll(std::ostream & os=std::cout) const
```

AST · строки 1039–1043

```
1041 Вызывает this->printInfo(os)
1042 Вызывает this->printBits(os)
```

<a id="sym-1877245"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::findNextOn

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 1045 · function

```
Index32 openvdb::OPENVDB_VERSION_NAME::util::NodeMask::findNextOn(Index32 start) const
```

AST · строки 1045–1050

```
1047 Если (start>=64)
1047   Возвращает 64
1048 Объявляет — const Word w = mWord & (UINT64_C(0xFFFFFFFFFFFFFFFF) << start);
1049 Возвращает w ? FindLowestOn(w) : 64
```

<a id="sym-1877246"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NodeMask::findNextOff

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NodeMasks.h, строка 1052 · function

```
Index32 openvdb::OPENVDB_VERSION_NAME::util::NodeMask::findNextOff(Index32 start) const
```

AST · строки 1052–1057

```
1054 Если (start>=64)
1054   Возвращает 64
1055 Объявляет — const Word w = ~mWord & (UINT64_C(0xFFFFFFFFFFFFFFFF) << start);
1056 Возвращает w ? FindLowestOn(w) : 64
```

<a id="sym-1877247"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NullInterrupter::NullInterrupter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NullInterrupter.h, строка 28 · prototype

```
openvdb::OPENVDB_VERSION_NAME::util::NullInterrupter::NullInterrupter()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1877248"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NullInterrupter::~NullInterrupter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NullInterrupter.h, строка 29 · prototype

```
openvdb::OPENVDB_VERSION_NAME::util::NullInterrupter::~NullInterrupter()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1877249"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NullInterrupter::start

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NullInterrupter.h, строка 32 · function

```
void openvdb::OPENVDB_VERSION_NAME::util::NullInterrupter::start(const char * name=nullptr)
```

AST · строки 32–32

```
32 Операция — (void)name
```

<a id="sym-1877250"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NullInterrupter::end

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NullInterrupter.h, строка 34 · function

```
void openvdb::OPENVDB_VERSION_NAME::util::NullInterrupter::end()
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-1877251"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NullInterrupter::wasInterrupted

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NullInterrupter.h, строка 39 · function

```
bool openvdb::OPENVDB_VERSION_NAME::util::NullInterrupter::wasInterrupted(int percent=-1)
```

AST · строки 39–39

```
39 Операция — (void)percent
39 Возвращает false
```

<a id="sym-1877252"></a>

## openvdb::OPENVDB_VERSION_NAME::util::NullInterrupter::interrupter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NullInterrupter.h, строка 41 · function

```
NullInterrupter & openvdb::OPENVDB_VERSION_NAME::util::NullInterrupter::interrupter()
```

Границы Ctags · строки 41–43

```
42 Возвращает static_cast<NullInterrupter&>(*this)
```

<a id="sym-1877253"></a>

## openvdb::OPENVDB_VERSION_NAME::util::wasInterrupted

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/NullInterrupter.h, строка 49 · function

```
bool openvdb::OPENVDB_VERSION_NAME::util::wasInterrupted(T * i,int percent=-1)
```

AST · строки 49–49

```
49 Возвращает i && i->wasInterrupted(percent)
```

<a id="sym-1877254"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::PagedArray

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 157 · function

```
openvdb::OPENVDB_VERSION_NAME::util::PagedArray::PagedArray()
```

AST · строки 157–157

```
157 Инициализирует — : mCapacity{0}
157 Записывает в mSize значение 0
```

<a id="sym-1877255"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::~PagedArray

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 160 · function

```
openvdb::OPENVDB_VERSION_NAME::util::PagedArray::~PagedArray()
```

Передаёт управление this->clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 160–160

```
160 Вызывает this->clear()
```

<a id="sym-1877256"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::PagedArray

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 163 · prototype

```
openvdb::OPENVDB_VERSION_NAME::util::PagedArray::PagedArray(const PagedArray &)
```

Явное объявление · строки 163–163

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1877257"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 164 · prototype

```
PagedArray & openvdb::OPENVDB_VERSION_NAME::util::PagedArray::operator =(const PagedArray &)
```

Явное объявление · строки 164–164

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1877258"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::create

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 167 · function

```
Ptr openvdb::OPENVDB_VERSION_NAME::util::PagedArray::create()
```

Возвращает результат Ptr с аргументами new PagedArray. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 167–167

```
167 Возвращает Ptr(new PagedArray)
```

<a id="sym-1877259"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::getBuffer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 180 · function

```
ValueBuffer openvdb::OPENVDB_VERSION_NAME::util::PagedArray::getBuffer()
```

Возвращает результат ValueBuffer с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 180–180

```
180 Возвращает ValueBuffer(*this)
```

<a id="sym-1877260"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::push_back_unsafe

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 193 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::util::PagedArray::push_back_unsafe(const ValueType & value)
```

AST · строки 193–202

```
195 Объявляет — const size_t index = mSize.fetch_add(1);
196 Если (index >= mCapacity)
197   Вызывает mPageTable.push_back( new Page() )
198   Обновляет mCapacity операцией += с Page::Size
200 Записывает в (*mPageTable[index >> Log2PageSize])[index] значение value
201 Возвращает index
```

<a id="sym-1877261"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::shrink_to_fit

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 207 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::util::PagedArray::shrink_to_fit()
```

[Разбор связанной реализации](symbols-1878.md#sym-1877296)

Комментарий исходника

```
@brief Reduce the page table to fix the current size.

@warning Not thread-safe!
```

<a id="sym-1877262"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::operator []

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 216 · function

```
ValueType & openvdb::OPENVDB_VERSION_NAME::util::PagedArray::operator [](size_t i)
```

Границы Ctags · строки 216–220

```
218 Вызывает OPENVDB_ASSERT(i<mCapacity)
219 Возвращает (*mPageTable[i>>Log2PageSize])[i]
```

<a id="sym-1877263"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::operator []

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 229 · function

```
const ValueType & openvdb::OPENVDB_VERSION_NAME::util::PagedArray::operator [](size_t i) const
```

Границы Ctags · строки 229–233

```
231 Вызывает OPENVDB_ASSERT(i<mCapacity)
232 Возвращает (*mPageTable[i>>Log2PageSize])[i]
```

<a id="sym-1877264"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::fill

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 240 · function

```
void openvdb::OPENVDB_VERSION_NAME::util::PagedArray::fill(const ValueType & v)
```

AST · строки 240–246

```
242 Объявляет — auto op = [&](const tbb::blocked_range<size_t>& r){ for(size_t i=r.begin(); i!=r.end(); ++i) mPageTable[i]->fill(v); };
245 Вызывает tbb::parallel_for(tbb::blocked_range<size_t>(0, this->pageCount()), op)
```

<a id="sym-1877265"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::fill::__anon092458f50102

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 242 · function

```
openvdb::OPENVDB_VERSION_NAME::util::PagedArray::fill::__anon092458f50102(const tbb::blocked_range<size_t>& r)
```

Лямбда AST · строки 242–244

```
242 Захват лямбды — [&]
243 Цикл — for(size_t i=r.begin(); i!=r.end(); ++i)
243   Вызывает mPageTable[i]->fill(v)
```

<a id="sym-1877266"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::copy

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 255 · function

```
bool openvdb::OPENVDB_VERSION_NAME::util::PagedArray::copy(ValueType * p,size_t count) const
```

AST · строки 255–271

```
257 Объявляет — size_t last_page = count >> Log2PageSize;
258 Если (last_page >= this->pageCount())
258   Возвращает false
259 Объявляет — auto op = [&](const tbb::blocked_range<size_t>& r){ for (size_t i=r.begin(); i!=r.end(); ++i) { mPageTable[i]->copy(p+i*Page::Size, Page::Size); } };
264 Если (size_t m = count & Page::Mask)
265   Вызывает tbb::parallel_for(tbb::blocked_range<size_t>(0, last_page, 32), op)
266   Вызывает mPageTable[last_page]->copy(p+last_page*Page::Size, m)
267 Иначе
268   Вызывает tbb::parallel_for(tbb::blocked_range<size_t>(0, last_page+1, 32), op)
270 Возвращает true
```

<a id="sym-1877267"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::copy::__anon092458f50202

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 259 · function

```
openvdb::OPENVDB_VERSION_NAME::util::PagedArray::copy::__anon092458f50202(const tbb::blocked_range<size_t>& r)
```

Лямбда AST · строки 259–263

```
259 Захват лямбды — [&]
260 Цикл — for (size_t i=r.begin(); i!=r.end(); ++i)
261   Вызывает mPageTable[i]->copy(p+i*Page::Size, Page::Size)
```

<a id="sym-1877268"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::copy

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 272 · function

```
void openvdb::OPENVDB_VERSION_NAME::util::PagedArray::copy(ValueType * p) const
```

Передаёт управление this->copy с аргументами p, mSize. Сам вызов записан как отдельная инструкция.

AST · строки 272–272

```
272 Вызывает this->copy(p, mSize)
```

<a id="sym-1877269"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::resize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 288 · function

```
void openvdb::OPENVDB_VERSION_NAME::util::PagedArray::resize(size_t size)
```

AST · строки 288–296

```
290 Записывает в mSize значение size
291 Если (size > mCapacity)
292   Вызывает this->grow(size-1)
293 Иначе
294   Вызывает this->shrink_to_fit()
```

<a id="sym-1877270"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::resize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 313 · function

```
void openvdb::OPENVDB_VERSION_NAME::util::PagedArray::resize(size_t size,const ValueType & v)
```

AST · строки 313–317

```
315 Вызывает this->resize(size)
316 Вызывает this->fill(v)
```

<a id="sym-1877271"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::size

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 320 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::util::PagedArray::size() const
```

AST · строки 320–320

```
320 Возвращает mSize
```

<a id="sym-1877272"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::capacity

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 324 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::util::PagedArray::capacity() const
```

AST · строки 324–324

```
324 Возвращает mCapacity
```

<a id="sym-1877273"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::freeCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 328 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::util::PagedArray::freeCount() const
```

AST · строки 328–328

```
328 Возвращает mCapacity - mSize
```

<a id="sym-1877274"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::pageCount

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 331 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::util::PagedArray::pageCount() const
```

Возвращает результат mPageTable.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 331–331

```
331 Возвращает mPageTable.size()
```

<a id="sym-1877275"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::pageSize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 334 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::util::PagedArray::pageSize()
```

AST · строки 334–334

```
334 Возвращает Page::Size
```

<a id="sym-1877276"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::log2PageSize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 337 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::util::PagedArray::log2PageSize()
```

AST · строки 337–337

```
337 Возвращает Log2PageSize
```

<a id="sym-1877277"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::memUsage

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 340 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::util::PagedArray::memUsage() const
```

AST · строки 340–343

```
342 Возвращает sizeof(*this) + mPageTable.size() * Page::memUsage()
```

<a id="sym-1877278"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::isEmpty

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 346 · function

```
bool openvdb::OPENVDB_VERSION_NAME::util::PagedArray::isEmpty() const
```

Результат определяет оператор == для левого операнда mSize и правого операнда 0.

AST · строки 346–346

```
346 Возвращает mSize == 0
```

<a id="sym-1877279"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::isPartiallyFull

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 354 · function

```
bool openvdb::OPENVDB_VERSION_NAME::util::PagedArray::isPartiallyFull() const
```

AST · строки 354–354

```
354 Возвращает (mSize & Page::Mask) > 0
```

<a id="sym-1877280"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::clear

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 359 · function

```
void openvdb::OPENVDB_VERSION_NAME::util::PagedArray::clear()
```

AST · строки 359–365

```
361 Цикл — for (size_t i=0, n=mPageTable.size(); i<n; ++i)
361   Операция — delete mPageTable[i]
362 Вызывает PageTableT().swap(mPageTable)
363 Записывает в mSize значение 0
364 Записывает в mCapacity значение 0
```

<a id="sym-1877281"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::begin

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 368 · function

```
Iterator openvdb::OPENVDB_VERSION_NAME::util::PagedArray::begin()
```

Возвращает результат Iterator с аргументами *this, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 368–368

```
368 Возвращает Iterator(*this, 0)
```

<a id="sym-1877282"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::end

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 375 · function

```
Iterator openvdb::OPENVDB_VERSION_NAME::util::PagedArray::end()
```

Возвращает результат Iterator с аргументами *this, mSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 375–375

```
375 Возвращает Iterator(*this, mSize)
```

<a id="sym-1877283"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::cbegin

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 379 · function

```
ConstIterator openvdb::OPENVDB_VERSION_NAME::util::PagedArray::cbegin() const
```

Возвращает результат ConstIterator с аргументами *this, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 379–379

```
379 Возвращает ConstIterator(*this, 0)
```

<a id="sym-1877284"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::begin

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 380 · function

```
ConstIterator openvdb::OPENVDB_VERSION_NAME::util::PagedArray::begin() const
```

Возвращает результат ConstIterator с аргументами *this, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 380–380

```
380 Возвращает ConstIterator(*this, 0)
```

<a id="sym-1877285"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::cend

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 389 · function

```
ConstIterator openvdb::OPENVDB_VERSION_NAME::util::PagedArray::cend() const
```

Возвращает результат ConstIterator с аргументами *this, mSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 389–389

```
389 Возвращает ConstIterator(*this, mSize)
```

<a id="sym-1877286"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::end

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 390 · function

```
ConstIterator openvdb::OPENVDB_VERSION_NAME::util::PagedArray::end() const
```

Возвращает результат ConstIterator с аргументами *this, mSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 390–390

```
390 Возвращает ConstIterator(*this, mSize)
```

<a id="sym-1877287"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::sort

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 394 · function

```
void openvdb::OPENVDB_VERSION_NAME::util::PagedArray::sort()
```

AST · строки 394–394

```
394 Вызывает tbb::parallel_sort(this->begin(), this->end(), std::less<ValueT>() )
```

<a id="sym-1877288"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::invSort

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 397 · function

```
void openvdb::OPENVDB_VERSION_NAME::util::PagedArray::invSort()
```

AST · строки 397–397

```
397 Вызывает tbb::parallel_sort(this->begin(), this->end(), std::greater<ValueT>())
```

<a id="sym-1877289"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::sort

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 405 · function

```
void openvdb::OPENVDB_VERSION_NAME::util::PagedArray::sort(Functor func)
```

AST · строки 405–405

```
405 Вызывает tbb::parallel_sort(this->begin(), this->end(), func )
```

<a id="sym-1877290"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::merge

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 415 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::util::PagedArray::merge(PagedArray & other)
```

[Разбор связанной реализации](symbols-1878.md#sym-1877297)

Комментарий исходника

```
@brief Transfer all the elements (and pages) from the other array to this array.

@param other non-const reference to the PagedArray that will be merged into this PagedArray.

@note The other PagedArray is empty on return.

@warning The ordering of elements is undefined if this page table is partially full!
```

<a id="sym-1877291"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::print

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 418 · function

```
void openvdb::OPENVDB_VERSION_NAME::util::PagedArray::print(std::ostream & os=std::cout) const
```

AST · строки 418–426

```
420 Операция — os << "PagedArray:\n" << "\tSize:       " << this->size() << " elements\n" << "\tPage table: " << this->pageCount() << " pages\n" << "\tPage size:  " << this->pageSize() << " elements\n" << "\tCapacity:   " << this->capacity() << " elements\n" << "\tFootprint:  " << this->memUsage() << " bytes\n"
```

<a id="sym-1877292"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::grow

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 432 · function

```
void openvdb::OPENVDB_VERSION_NAME::util::PagedArray::grow(size_t index)
```

AST · строки 432–439

```
434 Объявляет — tbb::spin_mutex::scoped_lock lock(mGrowthMutex);
435 Цикл с условием — while(index >= mCapacity)
436   Вызывает mPageTable.push_back( new Page() )
437   Обновляет mCapacity операцией += с Page::Size
```

<a id="sym-1877293"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::add_full

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 441 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::util::PagedArray::add_full(Page * & page,size_t size)
```

[Разбор связанной реализации](symbols-1878.md#sym-1877298)

<a id="sym-1877294"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::add_partially_full

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 443 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::util::PagedArray::add_partially_full(Page * & page,size_t size)
```

[Разбор связанной реализации](symbols-1878.md#sym-1877299)

<a id="sym-1877295"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::add

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 445 · function

```
void openvdb::OPENVDB_VERSION_NAME::util::PagedArray::add(Page * & page,size_t size)
```

AST · строки 445–452

```
446 Объявляет — tbb::spin_mutex::scoped_lock lock(mGrowthMutex);
447 Если (size == Page::Size)
448   Вызывает this->add_full(page, size)
449 Иначе
449   Если (size>0)
450     Вызывает this->add_partially_full(page, size)
```

<a id="sym-1877296"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::shrink_to_fit

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 462 · function

```
void openvdb::OPENVDB_VERSION_NAME::util::PagedArray::shrink_to_fit()
```

AST · строки 462–473

```
464 Если (mPageTable.size() > (mSize >> Log2PageSize) + 1)
465   Объявляет — tbb::spin_mutex::scoped_lock lock(mGrowthMutex);
466   Объявляет — const size_t pageCount = (mSize >> Log2PageSize) + 1;
467   Если (mPageTable.size() > pageCount)
468     Операция — delete mPageTable.back()
469     Вызывает mPageTable.pop_back()
470     Обновляет mCapacity операцией -= с Page::Size
```

<a id="sym-1877297"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::merge

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 476 · function

```
void openvdb::OPENVDB_VERSION_NAME::util::PagedArray::merge(PagedArray & other)
```

AST · строки 476–498

```
478 Если (&other != this && !other.isEmpty())
479   Объявляет — tbb::spin_mutex::scoped_lock lock(mGrowthMutex);
481   Объявляет — Page* page = nullptr;
482   Объявляет — const size_t size = mSize & Page::Mask;
483   Если ( size > 0 )
484     Записывает в page значение mPageTable.back()
485     Вызывает mPageTable.pop_back()
486     Обновляет mSize операцией -= с size
489   Вызывает mPageTable.insert(mPageTable.end(), other.mPageTable.begin(), other.mPageTable.end())
490   Обновляет mSize операцией += с other.mSize
491   Записывает в mCapacity значение Page::Size*mPageTable.size()
492   Записывает в other.mSize значение 0
493   Записывает в other.mCapacity значение 0
494   Вызывает PageTableT().swap(other.mPageTable)
496   Если (page)
496     Вызывает this->add_partially_full(page, size)
```

<a id="sym-1877298"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::add_full

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 501 · function

```
void openvdb::OPENVDB_VERSION_NAME::util::PagedArray::add_full(Page * & page,size_t size)
```

AST · строки 501–512

```
503 Вызывает OPENVDB_ASSERT(size == Page::Size)
504 Если (mSize & Page::Mask)
505   Объявляет — Page*& tmp = mPageTable.back();
506   Вызывает std::swap(tmp, page)
508 Вызывает mPageTable.push_back(page)
509 Обновляет mCapacity операцией += с Page::Size
510 Обновляет mSize операцией += с size
511 Записывает в page значение nullptr
```

<a id="sym-1877299"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::add_partially_full

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 515 · function

```
void openvdb::OPENVDB_VERSION_NAME::util::PagedArray::add_partially_full(Page * & page,size_t size)
```

AST · строки 515–533

```
517 Вызывает OPENVDB_ASSERT(size > 0 && size < Page::Size)
518 Если (size_t m = mSize & Page::Mask)
519   Объявляет — ValueT *s = page->data(), *t = mPageTable.back()->data() + m;
520   Цикл — for (size_t i=std::min(mSize+size, mCapacity)-mSize; i; --i)
520     Записывает в *t++ значение *s++
521   Если (mSize+size > mCapacity)
522     Вызывает mPageTable.push_back( new Page() )
523     Записывает в t значение mPageTable.back()->data()
524     Цикл — for (size_t i=mSize+size-mCapacity; i; --i)
524       Записывает в *t++ значение *s++
525     Обновляет mCapacity операцией += с Page::Size
527 Иначе
528   Вызывает mPageTable.push_back( page )
529   Обновляет mCapacity операцией += с Page::Size
530   Записывает в page значение nullptr
532 Обновляет mSize операцией += с size
```

<a id="sym-1877300"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::ValueBuffer::ValueBuffer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 545 · function

```
openvdb::OPENVDB_VERSION_NAME::util::PagedArray::ValueBuffer::ValueBuffer(PagedArray & parent)
```

AST · строки 545–545

```
545 Инициализирует — : mParent(&parent), mPage(new Page()), mSize(0)
545 Пустое тело функции.
```

<a id="sym-1877301"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::ValueBuffer::ValueBuffer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 548 · function

```
openvdb::OPENVDB_VERSION_NAME::util::PagedArray::ValueBuffer::ValueBuffer(const ValueBuffer & other)
```

AST · строки 548–548

```
548 Инициализирует — : mParent(other.mParent), mPage(new Page()), mSize(0)
548 Пустое тело функции.
```

<a id="sym-1877302"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::ValueBuffer::~ValueBuffer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 550 · function

```
openvdb::OPENVDB_VERSION_NAME::util::PagedArray::ValueBuffer::~ValueBuffer()
```

AST · строки 550–550

```
550 Вызывает mParent->add(mPage, mSize)
550 Операция — delete mPage
```

<a id="sym-1877303"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::ValueBuffer::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 552 · prototype

```
ValueBuffer & openvdb::OPENVDB_VERSION_NAME::util::PagedArray::ValueBuffer::operator =(const ValueBuffer &)
```

Явное объявление · строки 552–552

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1877304"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::ValueBuffer::push_back

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 558 · function

```
void openvdb::OPENVDB_VERSION_NAME::util::PagedArray::ValueBuffer::push_back(const ValueT & v)
```

AST · строки 558–561

```
559 Записывает в (*mPage)[mSize++] значение v
560 Если (mSize == Page::Size)
560   Вызывает this->flush()
```

<a id="sym-1877305"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::ValueBuffer::flush

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 567 · function

```
void openvdb::OPENVDB_VERSION_NAME::util::PagedArray::ValueBuffer::flush()
```

AST · строки 567–571

```
568 Вызывает mParent->add(mPage, mSize)
569 Если (mPage == nullptr)
569   Записывает в mPage значение new Page()
570 Записывает в mSize значение 0
```

<a id="sym-1877306"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::ValueBuffer::parent

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 573 · function

```
PagedArrayType & openvdb::OPENVDB_VERSION_NAME::util::PagedArray::ValueBuffer::parent() const
```

Границы Ctags · строки 573–573

```
573 Возвращает *mParent
```

<a id="sym-1877307"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::ValueBuffer::size

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 575 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::util::PagedArray::ValueBuffer::size() const
```

AST · строки 575–575

```
575 Возвращает mSize
```

<a id="sym-1877308"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::ValueBuffer::pageSize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 576 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::util::PagedArray::ValueBuffer::pageSize()
```

AST · строки 576–576

```
576 Возвращает 1UL << Log2PageSize
```

<a id="sym-1877309"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::ConstIterator::ConstIterator

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 598 · function

```
openvdb::OPENVDB_VERSION_NAME::util::PagedArray::ConstIterator::ConstIterator()
```

AST · строки 598–598

```
598 Инициализирует — : mPos(0), mParent(nullptr)
598 Пустое тело функции.
```

<a id="sym-1877310"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::ConstIterator::ConstIterator

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 599 · function

```
openvdb::OPENVDB_VERSION_NAME::util::PagedArray::ConstIterator::ConstIterator(const PagedArray & parent,size_t pos=0)
```

AST · строки 599–599

```
599 Инициализирует — : mPos(pos), mParent(&parent)
599 Пустое тело функции.
```

<a id="sym-1877311"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::ConstIterator::ConstIterator

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 600 · function

```
openvdb::OPENVDB_VERSION_NAME::util::PagedArray::ConstIterator::ConstIterator(const ConstIterator & other)
```

AST · строки 600–600

```
600 Инициализирует — : mPos(other.mPos), mParent(other.mParent)
600 Пустое тело функции.
```

<a id="sym-1877312"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::ConstIterator::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 601 · function

```
ConstIterator & openvdb::OPENVDB_VERSION_NAME::util::PagedArray::ConstIterator::operator =(const ConstIterator & other)
```

Границы Ctags · строки 601–605

```
602 Записывает в mPos значение other.mPos
603 Записывает в mParent значение other.mParent
604 Возвращает *this
```

<a id="sym-1877313"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::ConstIterator::operator ++

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 607 · function

```
ConstIterator & openvdb::OPENVDB_VERSION_NAME::util::PagedArray::ConstIterator::operator ++()
```

Границы Ctags · строки 607–607

```
607 Операция — ++mPos
607 Возвращает *this
```

<a id="sym-1877314"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::ConstIterator::operator --

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 608 · function

```
ConstIterator & openvdb::OPENVDB_VERSION_NAME::util::PagedArray::ConstIterator::operator --()
```

Границы Ctags · строки 608–608

```
608 Операция — --mPos
608 Возвращает *this
```

<a id="sym-1877315"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::ConstIterator::operator ++

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 610 · function

```
ConstIterator openvdb::OPENVDB_VERSION_NAME::util::PagedArray::ConstIterator::operator ++(int)
```

AST · строки 610–610

```
610 Объявляет — ConstIterator tmp(*this);
610 Операция — ++mPos
610 Возвращает tmp
```

<a id="sym-1877316"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::ConstIterator::operator --

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 611 · function

```
ConstIterator openvdb::OPENVDB_VERSION_NAME::util::PagedArray::ConstIterator::operator --(int)
```

AST · строки 611–611

```
611 Объявляет — ConstIterator tmp(*this);
611 Операция — --mPos
611 Возвращает tmp
```

<a id="sym-1877317"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::ConstIterator::operator *

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 613 · function

```
const ValueT & openvdb::OPENVDB_VERSION_NAME::util::PagedArray::ConstIterator::operator *() const
```

Границы Ctags · строки 613–613

```
613 Возвращает (*mParent)[mPos]
```

<a id="sym-1877318"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::ConstIterator::operator ->

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 614 · function

```
const ValueT * openvdb::OPENVDB_VERSION_NAME::util::PagedArray::ConstIterator::operator ->() const
```

AST с фрагментами · строки 614–614

```
614 Возвращает &(this->operator*())
```

<a id="sym-1877319"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::ConstIterator::operator []

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 615 · function

```
const ValueT & openvdb::OPENVDB_VERSION_NAME::util::PagedArray::ConstIterator::operator [](const difference_type & pos) const
```

Границы Ctags · строки 615–615

```
615 Возвращает (*mParent)[mPos+pos]
```

<a id="sym-1877320"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::ConstIterator::operator +=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 617 · function

```
ConstIterator & openvdb::OPENVDB_VERSION_NAME::util::PagedArray::ConstIterator::operator +=(const difference_type & pos)
```

Границы Ctags · строки 617–617

```
617 Обновляет mPos операцией += с pos
617 Возвращает *this
```

<a id="sym-1877321"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::ConstIterator::operator -=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 618 · function

```
ConstIterator & openvdb::OPENVDB_VERSION_NAME::util::PagedArray::ConstIterator::operator -=(const difference_type & pos)
```

Границы Ctags · строки 618–618

```
618 Обновляет mPos операцией -= с pos
618 Возвращает *this
```

<a id="sym-1877322"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::ConstIterator::operator +

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 619 · function

```
ConstIterator openvdb::OPENVDB_VERSION_NAME::util::PagedArray::ConstIterator::operator +(const difference_type & pos) const
```

Возвращает результат Iterator с аргументами *mParent,mPos+pos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 619–619

```
619 Возвращает Iterator(*mParent,mPos+pos)
```

<a id="sym-1877323"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::ConstIterator::operator -

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 620 · function

```
ConstIterator openvdb::OPENVDB_VERSION_NAME::util::PagedArray::ConstIterator::operator -(const difference_type & pos) const
```

Возвращает результат Iterator с аргументами *mParent,mPos-pos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 620–620

```
620 Возвращает Iterator(*mParent,mPos-pos)
```

<a id="sym-1877324"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::ConstIterator::operator -

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 621 · function

```
difference_type openvdb::OPENVDB_VERSION_NAME::util::PagedArray::ConstIterator::operator -(const ConstIterator & other) const
```

AST · строки 621–621

```
621 Возвращает mPos - other.pos()
```

<a id="sym-1877325"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::operator +

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 622 · function

```
ConstIterator openvdb::OPENVDB_VERSION_NAME::util::PagedArray::operator +(const difference_type & pos,const ConstIterator & other)
```

AST · строки 622–622

```
622 Возвращает other + pos
```

<a id="sym-1877326"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::ConstIterator::operator ==

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 624 · function

```
bool openvdb::OPENVDB_VERSION_NAME::util::PagedArray::ConstIterator::operator ==(const ConstIterator & other) const
```

Результат определяет оператор == для левого операнда mPos и правого операнда other.mPos.

AST · строки 624–624

```
624 Возвращает mPos == other.mPos
```

<a id="sym-1877327"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::ConstIterator::operator !=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 625 · function

```
bool openvdb::OPENVDB_VERSION_NAME::util::PagedArray::ConstIterator::operator !=(const ConstIterator & other) const
```

Результат определяет оператор != для левого операнда mPos и правого операнда other.mPos.

AST · строки 625–625

```
625 Возвращает mPos != other.mPos
```

<a id="sym-1877328"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::ConstIterator::operator >=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 626 · function

```
bool openvdb::OPENVDB_VERSION_NAME::util::PagedArray::ConstIterator::operator >=(const ConstIterator & other) const
```

Результат определяет оператор >= для левого операнда mPos и правого операнда other.mPos.

AST · строки 626–626

```
626 Возвращает mPos >= other.mPos
```

<a id="sym-1877329"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::ConstIterator::operator <=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 627 · function

```
bool openvdb::OPENVDB_VERSION_NAME::util::PagedArray::ConstIterator::operator <=(const ConstIterator & other) const
```

Результат определяет оператор <= для левого операнда mPos и правого операнда other.mPos.

AST · строки 627–627

```
627 Возвращает mPos <= other.mPos
```

<a id="sym-1877330"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::ConstIterator::operator <

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 628 · function

```
bool openvdb::OPENVDB_VERSION_NAME::util::PagedArray::ConstIterator::operator <(const ConstIterator & other) const
```

Результат определяет оператор < для левого операнда mPos и правого операнда other.mPos.

AST · строки 628–628

```
628 Возвращает mPos < other.mPos
```

<a id="sym-1877331"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::ConstIterator::operator >

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 629 · function

```
bool openvdb::OPENVDB_VERSION_NAME::util::PagedArray::ConstIterator::operator >(const ConstIterator & other) const
```

Результат определяет оператор > для левого операнда mPos и правого операнда other.mPos.

AST · строки 629–629

```
629 Возвращает mPos > other.mPos
```

<a id="sym-1877332"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::ConstIterator::isValid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 631 · function

```
bool openvdb::OPENVDB_VERSION_NAME::util::PagedArray::ConstIterator::isValid() const
```

AST · строки 631–631

```
631 Возвращает mParent != nullptr && mPos < mParent->size()
```

<a id="sym-1877333"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::ConstIterator::pos

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 632 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::util::PagedArray::ConstIterator::pos() const
```

AST · строки 632–632

```
632 Возвращает mPos
```

<a id="sym-1877334"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::Iterator::Iterator

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 654 · function

```
openvdb::OPENVDB_VERSION_NAME::util::PagedArray::Iterator::Iterator()
```

AST · строки 654–654

```
654 Инициализирует — : mPos(0), mParent(nullptr)
654 Пустое тело функции.
```

<a id="sym-1877335"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::Iterator::Iterator

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 655 · function

```
openvdb::OPENVDB_VERSION_NAME::util::PagedArray::Iterator::Iterator(PagedArray & parent,size_t pos=0)
```

AST · строки 655–655

```
655 Инициализирует — : mPos(pos), mParent(&parent)
655 Пустое тело функции.
```

<a id="sym-1877336"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::Iterator::Iterator

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 656 · function

```
openvdb::OPENVDB_VERSION_NAME::util::PagedArray::Iterator::Iterator(const Iterator & other)
```

AST · строки 656–656

```
656 Инициализирует — : mPos(other.mPos), mParent(other.mParent)
656 Пустое тело функции.
```

<a id="sym-1877337"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::Iterator::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 657 · function

```
Iterator & openvdb::OPENVDB_VERSION_NAME::util::PagedArray::Iterator::operator =(const Iterator & other)
```

Границы Ctags · строки 657–661

```
658 Записывает в mPos значение other.mPos
659 Записывает в mParent значение other.mParent
660 Возвращает *this
```

<a id="sym-1877338"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::Iterator::operator ++

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 663 · function

```
Iterator & openvdb::OPENVDB_VERSION_NAME::util::PagedArray::Iterator::operator ++()
```

Границы Ctags · строки 663–663

```
663 Операция — ++mPos
663 Возвращает *this
```

<a id="sym-1877339"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::Iterator::operator --

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 664 · function

```
Iterator & openvdb::OPENVDB_VERSION_NAME::util::PagedArray::Iterator::operator --()
```

Границы Ctags · строки 664–664

```
664 Операция — --mPos
664 Возвращает *this
```

<a id="sym-1877340"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::Iterator::operator ++

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 666 · function

```
Iterator openvdb::OPENVDB_VERSION_NAME::util::PagedArray::Iterator::operator ++(int)
```

AST · строки 666–666

```
666 Объявляет — Iterator tmp(*this);
666 Операция — ++mPos
666 Возвращает tmp
```

<a id="sym-1877341"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::Iterator::operator --

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 667 · function

```
Iterator openvdb::OPENVDB_VERSION_NAME::util::PagedArray::Iterator::operator --(int)
```

AST · строки 667–667

```
667 Объявляет — Iterator tmp(*this);
667 Операция — --mPos
667 Возвращает tmp
```

<a id="sym-1877342"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::Iterator::operator *

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 669 · function

```
ValueT & openvdb::OPENVDB_VERSION_NAME::util::PagedArray::Iterator::operator *() const
```

Границы Ctags · строки 669–669

```
669 Возвращает (*mParent)[mPos]
```

<a id="sym-1877343"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::Iterator::operator ->

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 670 · function

```
ValueT * openvdb::OPENVDB_VERSION_NAME::util::PagedArray::Iterator::operator ->() const
```

AST с фрагментами · строки 670–670

```
670 Возвращает &(this->operator*())
```

<a id="sym-1877344"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::Iterator::operator []

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 671 · function

```
ValueT & openvdb::OPENVDB_VERSION_NAME::util::PagedArray::Iterator::operator [](const difference_type & pos) const
```

Границы Ctags · строки 671–671

```
671 Возвращает (*mParent)[mPos+pos]
```

<a id="sym-1877345"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::Iterator::operator +=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 673 · function

```
Iterator & openvdb::OPENVDB_VERSION_NAME::util::PagedArray::Iterator::operator +=(const difference_type & pos)
```

Границы Ctags · строки 673–673

```
673 Обновляет mPos операцией += с pos
673 Возвращает *this
```

<a id="sym-1877346"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::Iterator::operator -=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 674 · function

```
Iterator & openvdb::OPENVDB_VERSION_NAME::util::PagedArray::Iterator::operator -=(const difference_type & pos)
```

Границы Ctags · строки 674–674

```
674 Обновляет mPos операцией -= с pos
674 Возвращает *this
```

<a id="sym-1877347"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::Iterator::operator +

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 675 · function

```
Iterator openvdb::OPENVDB_VERSION_NAME::util::PagedArray::Iterator::operator +(const difference_type & pos) const
```

Возвращает результат Iterator с аргументами *mParent, mPos+pos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 675–675

```
675 Возвращает Iterator(*mParent, mPos+pos)
```

<a id="sym-1877348"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::Iterator::operator -

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 676 · function

```
Iterator openvdb::OPENVDB_VERSION_NAME::util::PagedArray::Iterator::operator -(const difference_type & pos) const
```

Возвращает результат Iterator с аргументами *mParent, mPos-pos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 676–676

```
676 Возвращает Iterator(*mParent, mPos-pos)
```

<a id="sym-1877349"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::Iterator::operator -

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 677 · function

```
difference_type openvdb::OPENVDB_VERSION_NAME::util::PagedArray::Iterator::operator -(const Iterator & other) const
```

AST · строки 677–677

```
677 Возвращает mPos - other.pos()
```

<a id="sym-1877350"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::operator +

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 678 · function

```
Iterator openvdb::OPENVDB_VERSION_NAME::util::PagedArray::operator +(const difference_type & pos,const Iterator & other)
```

AST · строки 678–678

```
678 Возвращает other + pos
```

<a id="sym-1877351"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::Iterator::operator ==

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 680 · function

```
bool openvdb::OPENVDB_VERSION_NAME::util::PagedArray::Iterator::operator ==(const Iterator & other) const
```

Результат определяет оператор == для левого операнда mPos и правого операнда other.mPos.

AST · строки 680–680

```
680 Возвращает mPos == other.mPos
```

<a id="sym-1877352"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::Iterator::operator !=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 681 · function

```
bool openvdb::OPENVDB_VERSION_NAME::util::PagedArray::Iterator::operator !=(const Iterator & other) const
```

Результат определяет оператор != для левого операнда mPos и правого операнда other.mPos.

AST · строки 681–681

```
681 Возвращает mPos != other.mPos
```

<a id="sym-1877353"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::Iterator::operator >=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 682 · function

```
bool openvdb::OPENVDB_VERSION_NAME::util::PagedArray::Iterator::operator >=(const Iterator & other) const
```

Результат определяет оператор >= для левого операнда mPos и правого операнда other.mPos.

AST · строки 682–682

```
682 Возвращает mPos >= other.mPos
```

<a id="sym-1877354"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::Iterator::operator <=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 683 · function

```
bool openvdb::OPENVDB_VERSION_NAME::util::PagedArray::Iterator::operator <=(const Iterator & other) const
```

Результат определяет оператор <= для левого операнда mPos и правого операнда other.mPos.

AST · строки 683–683

```
683 Возвращает mPos <= other.mPos
```

<a id="sym-1877355"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::Iterator::operator <

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 684 · function

```
bool openvdb::OPENVDB_VERSION_NAME::util::PagedArray::Iterator::operator <(const Iterator & other) const
```

Результат определяет оператор < для левого операнда mPos и правого операнда other.mPos.

AST · строки 684–684

```
684 Возвращает mPos < other.mPos
```

<a id="sym-1877356"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::Iterator::operator >

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 685 · function

```
bool openvdb::OPENVDB_VERSION_NAME::util::PagedArray::Iterator::operator >(const Iterator & other) const
```

Результат определяет оператор > для левого операнда mPos и правого операнда other.mPos.

AST · строки 685–685

```
685 Возвращает mPos > other.mPos
```

<a id="sym-1877357"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::Iterator::isValid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 687 · function

```
bool openvdb::OPENVDB_VERSION_NAME::util::PagedArray::Iterator::isValid() const
```

AST · строки 687–687

```
687 Возвращает mParent != nullptr && mPos < mParent->size()
```

<a id="sym-1877358"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::Iterator::pos

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 688 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::util::PagedArray::Iterator::pos() const
```

AST · строки 688–688

```
688 Возвращает mPos
```

<a id="sym-1877359"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::Page::memUsage

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 704 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::util::PagedArray::Page::memUsage()
```

AST · строки 704–704

```
704 Возвращает sizeof(ValueT)*Size
```

<a id="sym-1877360"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::Page::Page

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 706 · function

```
openvdb::OPENVDB_VERSION_NAME::util::PagedArray::Page::Page()
```

AST · строки 706–706

```
706 Инициализирует — : mData(reinterpret_cast<ValueT*>(new char[sizeof(ValueT)*Size]))
706 Пустое тело функции.
```

<a id="sym-1877361"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::Page::~Page

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 707 · function

```
openvdb::OPENVDB_VERSION_NAME::util::PagedArray::Page::~Page()
```

AST · строки 707–707

```
707 Операция — delete [] mData
```

<a id="sym-1877362"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::Page::Page

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 708 · prototype

```
openvdb::OPENVDB_VERSION_NAME::util::PagedArray::Page::Page(const Page &)
```

Явное объявление · строки 708–708

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1877363"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::Page::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 709 · prototype

```
Page & openvdb::OPENVDB_VERSION_NAME::util::PagedArray::Page::operator =(const Page &)
```

Явное объявление · строки 709–709

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1877364"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::Page::operator []

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 710 · function

```
ValueT & openvdb::OPENVDB_VERSION_NAME::util::PagedArray::Page::operator [](const size_t i)
```

Границы Ctags · строки 710–710

```
710 Возвращает mData[i & Mask]
```

<a id="sym-1877365"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::Page::operator []

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 711 · function

```
const ValueT & openvdb::OPENVDB_VERSION_NAME::util::PagedArray::Page::operator [](const size_t i) const
```

Границы Ctags · строки 711–711

```
711 Возвращает mData[i & Mask]
```

<a id="sym-1877366"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::Page::fill

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 712 · function

```
void openvdb::OPENVDB_VERSION_NAME::util::PagedArray::Page::fill(const ValueT & v)
```

AST · строки 712–715

```
713 Объявляет — ValueT* dst = mData;
714 Цикл — for (size_t i=Size; i; --i)
714   Записывает в *dst++ значение v
```

<a id="sym-1877367"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::Page::data

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 716 · function

```
ValueT * openvdb::OPENVDB_VERSION_NAME::util::PagedArray::Page::data()
```

AST · строки 716–716

```
716 Возвращает mData
```

<a id="sym-1877368"></a>

## openvdb::OPENVDB_VERSION_NAME::util::PagedArray::Page::copy

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/PagedArray.h, строка 719 · function

```
void openvdb::OPENVDB_VERSION_NAME::util::PagedArray::Page::copy(ValueType * dst,size_t n) const
```

AST · строки 719–722

```
720 Объявляет — const ValueT* src = mData;
721 Цикл — for (size_t i=n; i; --i)
721   Записывает в *dst++ значение *src++
```

<a id="sym-1877369"></a>

## openvdb::OPENVDB_VERSION_NAME::util::nearestCoord

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/Util.h, строка 57 · function

```
Coord openvdb::OPENVDB_VERSION_NAME::util::nearestCoord(const Vec3d & voxelCoord)
```

AST · строки 57–64

```
59 Объявляет — Coord ijk;
60 Записывает в ijk[0] значение int(std::floor(voxelCoord[0]))
61 Записывает в ijk[1] значение int(std::floor(voxelCoord[1]))
62 Записывает в ijk[2] значение int(std::floor(voxelCoord[2]))
63 Возвращает ijk
```

<a id="sym-1877370"></a>

## openvdb::OPENVDB_VERSION_NAME::util::LeafTopologyIntOp::LeafTopologyIntOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/Util.h, строка 76 · function

```
openvdb::OPENVDB_VERSION_NAME::util::LeafTopologyIntOp::LeafTopologyIntOp(const TreeType2 & tree)
```

AST · строки 76–76

```
76 Инициализирует — : mOtherTree(&tree)
76 Пустое тело функции.
```

<a id="sym-1877371"></a>

## openvdb::OPENVDB_VERSION_NAME::util::LeafTopologyIntOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/Util.h, строка 78 · function

```
void openvdb::OPENVDB_VERSION_NAME::util::LeafTopologyIntOp::operator ()(const typename TreeType1::LeafIter & lIter) const
```

AST · строки 78–87

```
80 Объявляет — const Coord xyz = lIter->origin();
81 Объявляет — const typename TreeType2::LeafNodeType* leaf = mOtherTree->probeConstLeaf(xyz);
82 Если (leaf)
83   Вызывает lIter->topologyIntersection(*leaf, zeroVal<typename TreeType1::ValueType>())
84 Иначе
84   Если (!mOtherTree->isValueOn(xyz))
85     Вызывает lIter->setValuesOff()
```

<a id="sym-1877372"></a>

## openvdb::OPENVDB_VERSION_NAME::util::LeafTopologyDiffOp::LeafTopologyDiffOp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/Util.h, строка 100 · function

```
openvdb::OPENVDB_VERSION_NAME::util::LeafTopologyDiffOp::LeafTopologyDiffOp(const TreeType2 & tree)
```

AST · строки 100–100

```
100 Инициализирует — : mOtherTree(&tree)
100 Пустое тело функции.
```

<a id="sym-1877373"></a>

## openvdb::OPENVDB_VERSION_NAME::util::LeafTopologyDiffOp::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/Util.h, строка 102 · function

```
void openvdb::OPENVDB_VERSION_NAME::util::LeafTopologyDiffOp::operator ()(const typename TreeType1::LeafIter & lIter) const
```

AST · строки 102–111

```
104 Объявляет — const Coord xyz = lIter->origin();
105 Объявляет — const typename TreeType2::LeafNodeType* leaf = mOtherTree->probeConstLeaf(xyz);
106 Если (leaf)
107   Вызывает lIter->topologyDifference(*leaf, zeroVal<typename TreeType1::ValueType>())
108 Иначе
108   Если (mOtherTree->isValueOn(xyz))
109     Вызывает lIter->setValuesOff()
```

<a id="sym-1877374"></a>

## openvdb::OPENVDB_VERSION_NAME::util::leafTopologyIntersection

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/Util.h, строка 125 · function

```
TreeType1::ValueConverter::Type::Ptr openvdb::OPENVDB_VERSION_NAME::util::leafTopologyIntersection(const TreeType1 & lhs,const TreeType2 & rhs,bool threaded=true)
```

AST · строки 125–137

```
127 Операция — typedef typename TreeType1::template ValueConverter<bool>::Type BoolTreeType;
129 Объявляет — typename BoolTreeType::Ptr topologyTree(new BoolTreeType( lhs, /*inactiveValue=*/false, /*activeValue=*/true, TopologyCopy()));
132 Вызывает tools::foreach(topologyTree->beginLeaf(), LeafTopologyIntOp<BoolTreeType, TreeType2>(rhs), threaded)
135 Вызывает tools::pruneInactive(*topologyTree, threaded)
136 Возвращает topologyTree
```

<a id="sym-1877375"></a>

## openvdb::OPENVDB_VERSION_NAME::util::leafTopologyDifference

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/Util.h, строка 145 · function

```
TreeType1::ValueConverter::Type::Ptr openvdb::OPENVDB_VERSION_NAME::util::leafTopologyDifference(const TreeType1 & lhs,const TreeType2 & rhs,bool threaded=true)
```

AST · строки 145–157

```
147 Операция — typedef typename TreeType1::template ValueConverter<bool>::Type BoolTreeType;
149 Объявляет — typename BoolTreeType::Ptr topologyTree(new BoolTreeType( lhs, /*inactiveValue=*/false, /*activeValue=*/true, TopologyCopy()));
152 Вызывает tools::foreach(topologyTree->beginLeaf(), LeafTopologyDiffOp<BoolTreeType, TreeType2>(rhs), threaded)
155 Вызывает tools::pruneInactive(*topologyTree, threaded)
156 Возвращает topologyTree
```

<a id="sym-1877376"></a>

## openvdb::OPENVDB_VERSION_NAME::logging::internal::ColoredPatternLayout::ColoredPatternLayout

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/logging.h, строка 48 · function

```
openvdb::OPENVDB_VERSION_NAME::logging::internal::ColoredPatternLayout::ColoredPatternLayout(const std::string & progName_,bool useColor=true)
```

AST · строки 48–54

```
49 Инициализирует — : log4cplus::PatternLayout( progName_.empty() ? std::string{"%5p: %m%n"} : (progName_ + " %5p: %m%n")) , mUseColor(useColor) , mProgName(progName_)
53 Пустое тело функции.
```

<a id="sym-1877377"></a>

## openvdb::OPENVDB_VERSION_NAME::logging::internal::ColoredPatternLayout::~ColoredPatternLayout

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/logging.h, строка 56 · function

```
openvdb::OPENVDB_VERSION_NAME::logging::internal::ColoredPatternLayout::~ColoredPatternLayout()
```

AST · строки 56–56

```
56 Пустое тело функции.
```

<a id="sym-1877378"></a>

## openvdb::OPENVDB_VERSION_NAME::logging::internal::ColoredPatternLayout::progName

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/logging.h, строка 58 · function

```
const std::string & openvdb::OPENVDB_VERSION_NAME::logging::internal::ColoredPatternLayout::progName() const
```

Границы Ctags · строки 58–58

```
58 Возвращает mProgName
```

<a id="sym-1877379"></a>

## openvdb::OPENVDB_VERSION_NAME::logging::internal::ColoredPatternLayout::formatAndAppend

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/logging.h, строка 60 · function

```
void openvdb::OPENVDB_VERSION_NAME::logging::internal::ColoredPatternLayout::formatAndAppend(log4cplus::tostream & strm,const log4cplus::spi::InternalLoggingEvent & event)
```

AST · строки 60–77

```
63 Если (!mUseColor)
64   Вызывает log4cplus::PatternLayout::formatAndAppend(strm, event)
65   Завершает вызов без значения
67 Объявляет — log4cplus::tostringstream s;
68 Выбор ветви — switch (event.getLogLevel())
69   Ветка log4cplus::DEBUG_LOG_LEVEL
69     Операция — s << "\033[32m"
69     Выходит из ближайшего цикла или switch — break;
70   Ветка log4cplus::ERROR_LOG_LEVEL
71   Ветка log4cplus::FATAL_LOG_LEVEL
71     Операция — s << "\033[31m"
71     Выходит из ближайшего цикла или switch — break;
72   Ветка log4cplus::INFO_LOG_LEVEL
72     Операция — s << "\033[36m"
72     Выходит из ближайшего цикла или switch — break;
73   Ветка log4cplus::WARN_LOG_LEVEL
73     Операция — s << "\033[35m"
73     Выходит из ближайшего цикла или switch — break;
75 Вызывает log4cplus::PatternLayout::formatAndAppend(s, event)
76 Операция — strm << s.str() << "\033[0m" << std::flush
```

<a id="sym-1877380"></a>

## openvdb::OPENVDB_VERSION_NAME::logging::internal::ColoredPatternLayout::create

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/logging.h, строка 102 · function

```
Ptr openvdb::OPENVDB_VERSION_NAME::logging::internal::ColoredPatternLayout::create(const std::string & progName_,bool useColor=true)
```

AST · строки 102–105

```
104 Возвращает Ptr{new ColoredPatternLayout{progName_, useColor}}
```

<a id="sym-1877381"></a>

## openvdb::OPENVDB_VERSION_NAME::logging::internal::getLogger

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/logging.h, строка 122 · function

```
log4cplus::Logger openvdb::OPENVDB_VERSION_NAME::logging::internal::getLogger()
```

AST · строки 122–125

```
124 Возвращает log4cplus::Logger::getInstance(LOG4CPLUS_TEXT("openvdb"))
```

<a id="sym-1877382"></a>

## openvdb::OPENVDB_VERSION_NAME::logging::internal::getAppender

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/logging.h, строка 129 · function

```
log4cplus::SharedAppenderPtr openvdb::OPENVDB_VERSION_NAME::logging::internal::getAppender()
```

AST · строки 129–132

```
131 Возвращает getLogger().getAppender(LOG4CPLUS_TEXT("OPENVDB"))
```

<a id="sym-1877383"></a>

## openvdb::OPENVDB_VERSION_NAME::logging::getLevel

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/logging.h, строка 141 · function

```
Level openvdb::OPENVDB_VERSION_NAME::logging::getLevel()
```

AST · строки 141–151

```
143 Выбор ветви — switch (internal::getLogger().getLogLevel())
144   Ветка log4cplus::DEBUG_LOG_LEVEL
144     Возвращает Level::Debug
145   Ветка log4cplus::INFO_LOG_LEVEL
145     Возвращает Level::Info
146   Ветка log4cplus::WARN_LOG_LEVEL
146     Возвращает Level::Warn
147   Ветка log4cplus::ERROR_LOG_LEVEL
147     Возвращает Level::Error
148   Ветка log4cplus::FATAL_LOG_LEVEL
148     Выходит из ближайшего цикла или switch — break;
150 Возвращает Level::Fatal
```

<a id="sym-1877384"></a>

## openvdb::OPENVDB_VERSION_NAME::logging::setLevel

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/logging.h, строка 156 · function

```
void openvdb::OPENVDB_VERSION_NAME::logging::setLevel(Level lvl)
```

AST · строки 156–159

```
158 Вызывает internal::getLogger().setLogLevel(static_cast<log4cplus::LogLevel>(lvl))
```

<a id="sym-1877385"></a>

## openvdb::OPENVDB_VERSION_NAME::logging::setLevel

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/logging.h, строка 166 · function

```
void openvdb::OPENVDB_VERSION_NAME::logging::setLevel(int & argc,char * argv[])
```

AST · строки 166–181

```
168 Цикл — for (int i = 1; i < argc; ++i)
169   Объявляет — const std::string arg{argv[i]};
170   Объявляет — bool remove = true;
171   Если (arg == "-debug")
171     Вызывает setLevel(Level::Debug)
172   Иначе
172     Если (arg == "-error")
172       Вызывает setLevel(Level::Error)
173     Иначе
173       Если (arg == "-fatal")
173         Вызывает setLevel(Level::Fatal)
174       Иначе
174         Если (arg == "-info")
174           Вызывает setLevel(Level::Info)
175         Иначе
175           Если (arg == "-warn")
175             Вызывает setLevel(Level::Warn)
176           Иначе
176             Записывает в remove значение false
177   Если (remove)
177     Записывает в argv[i] значение nullptr
179 Объявляет — auto end = std::remove(argv + 1, argv + argc, nullptr);
180 Записывает в argc значение static_cast<int>(end - argv)
```

<a id="sym-1877386"></a>

## openvdb::OPENVDB_VERSION_NAME::logging::setProgramName

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/logging.h, строка 186 · function

```
void openvdb::OPENVDB_VERSION_NAME::logging::setProgramName(const std::string & progName,bool useColor=true)
```

AST · строки 186–193

```
190 Если (auto appender = internal::getAppender())
191   Вызывает appender->setLayout(internal::ColoredPatternLayout::create(progName, useColor))
```

<a id="sym-1877387"></a>

## openvdb::OPENVDB_VERSION_NAME::logging::initialize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/logging.h, строка 198 · function

```
void openvdb::OPENVDB_VERSION_NAME::logging::initialize(bool useColor=true)
```

AST · строки 198–219

```
200 Вызывает log4cplus::initialize()
202 Если (internal::getAppender())
202   Завершает вызов без значения
205 Объявляет — auto logger = internal::getLogger();
209 Вызывает logger.setAdditivity(false)
212 Если (auto appender = log4cplus::SharedAppenderPtr{new log4cplus::ConsoleAppender})
213   Вызывает appender->setName(LOG4CPLUS_TEXT("OPENVDB"))
214   Вызывает logger.addAppender(appender)
217 Вызывает setLevel(Level::Warn)
218 Вызывает setProgramName("", useColor)
```

<a id="sym-1877388"></a>

## openvdb::OPENVDB_VERSION_NAME::logging::initialize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/logging.h, строка 227 · function

```
void openvdb::OPENVDB_VERSION_NAME::logging::initialize(int & argc,char * argv[],bool useColor=true)
```

AST · строки 227–236

```
229 Вызывает initialize()
231 Вызывает setLevel(argc, argv)
233 Объявляет — auto progName = (argc > 0 ? argv[0] : "");
234 Если (const char* ptr = ::strrchr(progName, '/'))
234   Записывает в progName значение ptr + 1
235 Вызывает setProgramName(progName, useColor)
```

<a id="sym-1877389"></a>

## openvdb::OPENVDB_VERSION_NAME::logging::getLevel

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/logging.h, строка 290 · function

```
Level openvdb::OPENVDB_VERSION_NAME::logging::getLevel()
```

AST · строки 290–290

```
290 Возвращает Level::Warn
```

<a id="sym-1877390"></a>

## openvdb::OPENVDB_VERSION_NAME::logging::setLevel

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/logging.h, строка 291 · function

```
void openvdb::OPENVDB_VERSION_NAME::logging::setLevel(Level)
```

AST · строки 291–291

```
291 Пустое тело функции.
```

<a id="sym-1877391"></a>

## openvdb::OPENVDB_VERSION_NAME::logging::setLevel

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/logging.h, строка 292 · function

```
void openvdb::OPENVDB_VERSION_NAME::logging::setLevel(int &,char * [])
```

AST · строки 292–292

```
292 Пустое тело функции.
```

<a id="sym-1877392"></a>

## openvdb::OPENVDB_VERSION_NAME::logging::setProgramName

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/logging.h, строка 293 · function

```
void openvdb::OPENVDB_VERSION_NAME::logging::setProgramName(const std::string &,bool=true)
```

AST · строки 293–293

```
293 Пустое тело функции.
```

<a id="sym-1877393"></a>

## openvdb::OPENVDB_VERSION_NAME::logging::initialize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/logging.h, строка 294 · function

```
void openvdb::OPENVDB_VERSION_NAME::logging::initialize()
```

AST · строки 294–294

```
294 Пустое тело функции.
```

<a id="sym-1877394"></a>

## openvdb::OPENVDB_VERSION_NAME::logging::initialize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/logging.h, строка 295 · function

```
void openvdb::OPENVDB_VERSION_NAME::logging::initialize(int &,char * [],bool=true)
```

AST · строки 295–295

```
295 Пустое тело функции.
```

<a id="sym-1877395"></a>

## openvdb::OPENVDB_VERSION_NAME::logging::LevelScope::LevelScope

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/logging.h, строка 314 · function

```
openvdb::OPENVDB_VERSION_NAME::logging::LevelScope::LevelScope(Level newLevel)
```

AST · строки 314–314

```
314 Инициализирует — : level(getLevel())
314 Вызывает setLevel(newLevel)
```

<a id="sym-1877396"></a>

## openvdb::OPENVDB_VERSION_NAME::logging::LevelScope::~LevelScope

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/util/logging.h, строка 315 · function

```
openvdb::OPENVDB_VERSION_NAME::logging::LevelScope::~LevelScope()
```

Передаёт управление setLevel с аргументами level. Сам вызов записан как отдельная инструкция.

AST · строки 315–315

```
315 Вызывает setLevel(level)
```

<a id="sym-1877397"></a>

## openvdb::OPENVDB_VERSION_NAME::getLibraryVersionString

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/version.h, строка 271 · function

```
const char * openvdb::OPENVDB_VERSION_NAME::getLibraryVersionString()
```

AST · строки 271–271

```
271 Возвращает OPENVDB_LIBRARY_VERSION_STRING
```

<a id="sym-1877398"></a>

## openvdb::OPENVDB_VERSION_NAME::getLibraryAbiVersionString

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/version.h, строка 273 · function

```
const char * openvdb::OPENVDB_VERSION_NAME::getLibraryAbiVersionString()
```

AST · строки 273–275

```
274 Возвращает OPENVDB_LIBRARY_ABI_VERSION_STRING
```

<a id="sym-1877399"></a>

## openvdb::OPENVDB_VERSION_NAME::getPackageUrl

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/version.h, строка 276 · function

```
const char * openvdb::OPENVDB_VERSION_NAME::getPackageUrl()
```

AST · строки 276–276

```
276 Возвращает OPENVDB_PACKAGE_URL
```

<a id="sym-1877400"></a>

## openvdb::OPENVDB_VERSION_NAME::getPackageRevision

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/version.h, строка 277 · function

```
const char * openvdb::OPENVDB_VERSION_NAME::getPackageRevision()
```

AST · строки 277–277

```
277 Возвращает OPENVDB_PACKAGE_REVISION
```

<a id="sym-1877401"></a>

## openvdb::OPENVDB_VERSION_NAME::VersionId::VersionId

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/version.h, строка 282 · function

```
openvdb::OPENVDB_VERSION_NAME::VersionId::VersionId()
```

AST · строки 282–282

```
282 Инициализирует — : first(0), second(0)
282 Пустое тело функции.
```

<a id="sym-1877402"></a>

## openvdb::OPENVDB_VERSION_NAME::VersionId::VersionId

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/version.h, строка 283 · function

```
openvdb::OPENVDB_VERSION_NAME::VersionId::VersionId(uint32_t major,uint32_t minor)
```

AST · строки 283–283

```
283 Инициализирует — : first(major), second(minor)
283 Пустое тело функции.
```

<a id="sym-1877403"></a>

## xrGetInstanceProcAddr

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 1453 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrGetInstanceProcAddr(XrInstance instance,const char * name,PFN_xrVoidFunction * function)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877404"></a>

## xrEnumerateApiLayerProperties

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 1458 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrEnumerateApiLayerProperties(uint32_t propertyCapacityInput,uint32_t * propertyCountOutput,XrApiLayerProperties * properties)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877405"></a>

## xrEnumerateInstanceExtensionProperties

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 1463 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrEnumerateInstanceExtensionProperties(const char * layerName,uint32_t propertyCapacityInput,uint32_t * propertyCountOutput,XrExtensionProperties * properties)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877406"></a>

## xrCreateInstance

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 1469 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrCreateInstance(const XrInstanceCreateInfo * createInfo,XrInstance * instance)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877407"></a>

## xrDestroyInstance

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 1473 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrDestroyInstance(XrInstance instance)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877408"></a>

## xrGetInstanceProperties

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 1476 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrGetInstanceProperties(XrInstance instance,XrInstanceProperties * instanceProperties)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877409"></a>

## xrPollEvent

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 1480 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrPollEvent(XrInstance instance,XrEventDataBuffer * eventData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877410"></a>

## xrResultToString

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 1484 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrResultToString(XrInstance instance,XrResult value,char buffer[XR_MAX_RESULT_STRING_SIZE])
```

Реализация для этой записи пока не установлена.

<a id="sym-1877411"></a>

## xrStructureTypeToString

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 1489 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrStructureTypeToString(XrInstance instance,XrStructureType value,char buffer[XR_MAX_STRUCTURE_NAME_SIZE])
```

Реализация для этой записи пока не установлена.

<a id="sym-1877412"></a>

## xrGetSystem

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 1494 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrGetSystem(XrInstance instance,const XrSystemGetInfo * getInfo,XrSystemId * systemId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877413"></a>

## xrGetSystemProperties

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 1499 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrGetSystemProperties(XrInstance instance,XrSystemId systemId,XrSystemProperties * properties)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877414"></a>

## xrEnumerateEnvironmentBlendModes

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 1504 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrEnumerateEnvironmentBlendModes(XrInstance instance,XrSystemId systemId,XrViewConfigurationType viewConfigurationType,uint32_t environmentBlendModeCapacityInput,uint32_t * environmentBlendModeCountOutput,XrEnvironmentBlendMode * environmentBlendModes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877415"></a>

## xrCreateSession

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 1512 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrCreateSession(XrInstance instance,const XrSessionCreateInfo * createInfo,XrSession * session)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877416"></a>

## xrDestroySession

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 1517 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrDestroySession(XrSession session)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877417"></a>

## xrEnumerateReferenceSpaces

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 1520 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrEnumerateReferenceSpaces(XrSession session,uint32_t spaceCapacityInput,uint32_t * spaceCountOutput,XrReferenceSpaceType * spaces)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877418"></a>

## xrCreateReferenceSpace

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 1526 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrCreateReferenceSpace(XrSession session,const XrReferenceSpaceCreateInfo * createInfo,XrSpace * space)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877419"></a>

## xrGetReferenceSpaceBoundsRect

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 1531 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrGetReferenceSpaceBoundsRect(XrSession session,XrReferenceSpaceType referenceSpaceType,XrExtent2Df * bounds)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877420"></a>

## xrCreateActionSpace

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 1536 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrCreateActionSpace(XrSession session,const XrActionSpaceCreateInfo * createInfo,XrSpace * space)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877421"></a>

## xrLocateSpace

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 1541 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrLocateSpace(XrSpace space,XrSpace baseSpace,XrTime time,XrSpaceLocation * location)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877422"></a>

## xrDestroySpace

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 1547 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrDestroySpace(XrSpace space)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877423"></a>

## xrEnumerateViewConfigurations

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 1550 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrEnumerateViewConfigurations(XrInstance instance,XrSystemId systemId,uint32_t viewConfigurationTypeCapacityInput,uint32_t * viewConfigurationTypeCountOutput,XrViewConfigurationType * viewConfigurationTypes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877424"></a>

## xrGetViewConfigurationProperties

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 1557 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrGetViewConfigurationProperties(XrInstance instance,XrSystemId systemId,XrViewConfigurationType viewConfigurationType,XrViewConfigurationProperties * configurationProperties)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877425"></a>

## xrEnumerateViewConfigurationViews

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 1563 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrEnumerateViewConfigurationViews(XrInstance instance,XrSystemId systemId,XrViewConfigurationType viewConfigurationType,uint32_t viewCapacityInput,uint32_t * viewCountOutput,XrViewConfigurationView * views)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877426"></a>

## xrEnumerateSwapchainFormats

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 1571 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrEnumerateSwapchainFormats(XrSession session,uint32_t formatCapacityInput,uint32_t * formatCountOutput,int64_t * formats)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877427"></a>

## xrCreateSwapchain

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 1577 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrCreateSwapchain(XrSession session,const XrSwapchainCreateInfo * createInfo,XrSwapchain * swapchain)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877428"></a>

## xrDestroySwapchain

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 1582 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrDestroySwapchain(XrSwapchain swapchain)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877429"></a>

## xrEnumerateSwapchainImages

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 1585 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrEnumerateSwapchainImages(XrSwapchain swapchain,uint32_t imageCapacityInput,uint32_t * imageCountOutput,XrSwapchainImageBaseHeader * images)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877430"></a>

## xrAcquireSwapchainImage

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 1591 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrAcquireSwapchainImage(XrSwapchain swapchain,const XrSwapchainImageAcquireInfo * acquireInfo,uint32_t * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877431"></a>

## xrWaitSwapchainImage

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 1596 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrWaitSwapchainImage(XrSwapchain swapchain,const XrSwapchainImageWaitInfo * waitInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877432"></a>

## xrReleaseSwapchainImage

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 1600 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrReleaseSwapchainImage(XrSwapchain swapchain,const XrSwapchainImageReleaseInfo * releaseInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877433"></a>

## xrBeginSession

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 1604 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrBeginSession(XrSession session,const XrSessionBeginInfo * beginInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877434"></a>

## xrEndSession

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 1608 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrEndSession(XrSession session)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877435"></a>

## xrRequestExitSession

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 1611 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrRequestExitSession(XrSession session)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877436"></a>

## xrWaitFrame

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 1614 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrWaitFrame(XrSession session,const XrFrameWaitInfo * frameWaitInfo,XrFrameState * frameState)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877437"></a>

## xrBeginFrame

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 1619 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrBeginFrame(XrSession session,const XrFrameBeginInfo * frameBeginInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877438"></a>

## xrEndFrame

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 1623 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrEndFrame(XrSession session,const XrFrameEndInfo * frameEndInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877439"></a>

## xrLocateViews

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 1627 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrLocateViews(XrSession session,const XrViewLocateInfo * viewLocateInfo,XrViewState * viewState,uint32_t viewCapacityInput,uint32_t * viewCountOutput,XrView * views)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877440"></a>

## xrStringToPath

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 1635 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrStringToPath(XrInstance instance,const char * pathString,XrPath * path)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877441"></a>

## xrPathToString

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 1640 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrPathToString(XrInstance instance,XrPath path,uint32_t bufferCapacityInput,uint32_t * bufferCountOutput,char * buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877442"></a>

## xrCreateActionSet

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 1647 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrCreateActionSet(XrInstance instance,const XrActionSetCreateInfo * createInfo,XrActionSet * actionSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877443"></a>

## xrDestroyActionSet

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 1652 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrDestroyActionSet(XrActionSet actionSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877444"></a>

## xrCreateAction

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 1655 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrCreateAction(XrActionSet actionSet,const XrActionCreateInfo * createInfo,XrAction * action)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877445"></a>

## xrDestroyAction

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 1660 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrDestroyAction(XrAction action)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877446"></a>

## xrSuggestInteractionProfileBindings

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 1663 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrSuggestInteractionProfileBindings(XrInstance instance,const XrInteractionProfileSuggestedBinding * suggestedBindings)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877447"></a>

## xrAttachSessionActionSets

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 1667 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrAttachSessionActionSets(XrSession session,const XrSessionActionSetsAttachInfo * attachInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877448"></a>

## xrGetCurrentInteractionProfile

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 1671 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrGetCurrentInteractionProfile(XrSession session,XrPath topLevelUserPath,XrInteractionProfileState * interactionProfile)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877449"></a>

## xrGetActionStateBoolean

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 1676 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrGetActionStateBoolean(XrSession session,const XrActionStateGetInfo * getInfo,XrActionStateBoolean * state)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877450"></a>

## xrGetActionStateFloat

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 1681 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrGetActionStateFloat(XrSession session,const XrActionStateGetInfo * getInfo,XrActionStateFloat * state)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877451"></a>

## xrGetActionStateVector2f

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 1686 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrGetActionStateVector2f(XrSession session,const XrActionStateGetInfo * getInfo,XrActionStateVector2f * state)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877452"></a>

## xrGetActionStatePose

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 1691 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrGetActionStatePose(XrSession session,const XrActionStateGetInfo * getInfo,XrActionStatePose * state)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877453"></a>

## xrSyncActions

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 1696 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrSyncActions(XrSession session,const XrActionsSyncInfo * syncInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877454"></a>

## xrEnumerateBoundSourcesForAction

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 1700 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrEnumerateBoundSourcesForAction(XrSession session,const XrBoundSourcesForActionEnumerateInfo * enumerateInfo,uint32_t sourceCapacityInput,uint32_t * sourceCountOutput,XrPath * sources)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877455"></a>

## xrGetInputSourceLocalizedName

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 1707 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrGetInputSourceLocalizedName(XrSession session,const XrInputSourceLocalizedNameGetInfo * getInfo,uint32_t bufferCapacityInput,uint32_t * bufferCountOutput,char * buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877456"></a>

## xrApplyHapticFeedback

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 1714 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrApplyHapticFeedback(XrSession session,const XrHapticActionInfo * hapticActionInfo,const XrHapticBaseHeader * hapticFeedback)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877457"></a>

## xrStopHapticFeedback

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 1719 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrStopHapticFeedback(XrSession session,const XrHapticActionInfo * hapticActionInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877458"></a>

## xrLocateSpaces

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 1802 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrLocateSpaces(XrSession session,const XrSpacesLocateInfo * locateInfo,XrSpaceLocations * spaceLocations)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877459"></a>

## xrGetVisibilityMaskKHR

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 1915 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrGetVisibilityMaskKHR(XrSession session,XrViewConfigurationType viewConfigurationType,uint32_t viewIndex,XrVisibilityMaskTypeKHR visibilityMaskType,XrVisibilityMaskKHR * visibilityMask)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877460"></a>

## xrInitializeLoaderKHR

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 1952 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrInitializeLoaderKHR(const XrLoaderInitInfoBaseHeaderKHR * loaderInitInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877461"></a>

## xrStructureTypeToString2KHR

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 2006 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrStructureTypeToString2KHR(XrInstance instance,XrStructureType value,char buffer[XR_MAX_STRUCTURE_NAME_SIZE_EXTENDED_KHR])
```

Реализация для этой записи пока не установлена.

<a id="sym-1877462"></a>

## xrLocateSpacesKHR

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 2038 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrLocateSpacesKHR(XrSession session,const XrSpacesLocateInfo * locateInfo,XrSpaceLocations * spaceLocations)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877463"></a>

## xrPerfSettingsSetPerformanceLevelEXT

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 2107 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrPerfSettingsSetPerformanceLevelEXT(XrSession session,XrPerfSettingsDomainEXT domain,XrPerfSettingsLevelEXT level)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877464"></a>

## xrThermalGetTemperatureTrendEXT

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 2123 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrThermalGetTemperatureTrendEXT(XrSession session,XrPerfSettingsDomainEXT domain,XrPerfSettingsNotificationLevelEXT * notificationLevel,float * tempHeadroom,float * tempSlope)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877465"></a>

## xrSetDebugUtilsObjectNameEXT

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 2207 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrSetDebugUtilsObjectNameEXT(XrInstance instance,const XrDebugUtilsObjectNameInfoEXT * nameInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877466"></a>

## xrCreateDebugUtilsMessengerEXT

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 2211 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrCreateDebugUtilsMessengerEXT(XrInstance instance,const XrDebugUtilsMessengerCreateInfoEXT * createInfo,XrDebugUtilsMessengerEXT * messenger)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877467"></a>

## xrDestroyDebugUtilsMessengerEXT

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 2216 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrDestroyDebugUtilsMessengerEXT(XrDebugUtilsMessengerEXT messenger)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877468"></a>

## xrSubmitDebugUtilsMessageEXT

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 2219 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrSubmitDebugUtilsMessageEXT(XrInstance instance,XrDebugUtilsMessageSeverityFlagsEXT messageSeverity,XrDebugUtilsMessageTypeFlagsEXT messageTypes,const XrDebugUtilsMessengerCallbackDataEXT * callbackData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877469"></a>

## xrSessionBeginDebugUtilsLabelRegionEXT

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 2225 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrSessionBeginDebugUtilsLabelRegionEXT(XrSession session,const XrDebugUtilsLabelEXT * labelInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877470"></a>

## xrSessionEndDebugUtilsLabelRegionEXT

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 2229 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrSessionEndDebugUtilsLabelRegionEXT(XrSession session)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877471"></a>

## xrSessionInsertDebugUtilsLabelEXT

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 2232 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrSessionInsertDebugUtilsLabelEXT(XrSession session,const XrDebugUtilsLabelEXT * labelInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877472"></a>

## xrCreateSpatialAnchorMSFT

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 2327 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrCreateSpatialAnchorMSFT(XrSession session,const XrSpatialAnchorCreateInfoMSFT * createInfo,XrSpatialAnchorMSFT * anchor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877473"></a>

## xrCreateSpatialAnchorSpaceMSFT

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 2332 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrCreateSpatialAnchorSpaceMSFT(XrSession session,const XrSpatialAnchorSpaceCreateInfoMSFT * createInfo,XrSpace * space)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877474"></a>

## xrDestroySpatialAnchorMSFT

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 2337 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrDestroySpatialAnchorMSFT(XrSpatialAnchorMSFT anchor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877475"></a>

## xrSetInputDeviceActiveEXT

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 2427 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrSetInputDeviceActiveEXT(XrSession session,XrPath interactionProfile,XrPath topLevelPath,XrBool32 isActive)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877476"></a>

## xrSetInputDeviceStateBoolEXT

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 2433 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrSetInputDeviceStateBoolEXT(XrSession session,XrPath topLevelPath,XrPath inputSourcePath,XrBool32 state)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877477"></a>

## xrSetInputDeviceStateFloatEXT

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 2439 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrSetInputDeviceStateFloatEXT(XrSession session,XrPath topLevelPath,XrPath inputSourcePath,float state)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877478"></a>

## xrSetInputDeviceStateVector2fEXT

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 2445 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrSetInputDeviceStateVector2fEXT(XrSession session,XrPath topLevelPath,XrPath inputSourcePath,XrVector2f state)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877479"></a>

## xrSetInputDeviceLocationEXT

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 2451 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrSetInputDeviceLocationEXT(XrSession session,XrPath topLevelPath,XrPath inputSourcePath,XrSpace space,XrPosef pose)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877480"></a>

## xrCreateSpatialGraphNodeSpaceMSFT

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 2508 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrCreateSpatialGraphNodeSpaceMSFT(XrSession session,const XrSpatialGraphNodeSpaceCreateInfoMSFT * createInfo,XrSpace * space)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877481"></a>

## xrTryCreateSpatialGraphStaticNodeBindingMSFT

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 2513 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrTryCreateSpatialGraphStaticNodeBindingMSFT(XrSession session,const XrSpatialGraphStaticNodeBindingCreateInfoMSFT * createInfo,XrSpatialGraphNodeBindingMSFT * nodeBinding)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877482"></a>

## xrDestroySpatialGraphNodeBindingMSFT

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 2518 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrDestroySpatialGraphNodeBindingMSFT(XrSpatialGraphNodeBindingMSFT nodeBinding)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877483"></a>

## xrGetSpatialGraphNodeBindingPropertiesMSFT

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 2521 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrGetSpatialGraphNodeBindingPropertiesMSFT(XrSpatialGraphNodeBindingMSFT nodeBinding,const XrSpatialGraphNodeBindingPropertiesGetInfoMSFT * getInfo,XrSpatialGraphNodeBindingPropertiesMSFT * properties)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877484"></a>

## xrCreateHandTrackerEXT

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 2640 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrCreateHandTrackerEXT(XrSession session,const XrHandTrackerCreateInfoEXT * createInfo,XrHandTrackerEXT * handTracker)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877485"></a>

## xrDestroyHandTrackerEXT

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 2645 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrDestroyHandTrackerEXT(XrHandTrackerEXT handTracker)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877486"></a>

## xrLocateHandJointsEXT

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 2648 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrLocateHandJointsEXT(XrHandTrackerEXT handTracker,const XrHandJointsLocateInfoEXT * locateInfo,XrHandJointLocationsEXT * locations)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877487"></a>

## xrCreateHandMeshSpaceMSFT

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 2730 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrCreateHandMeshSpaceMSFT(XrHandTrackerEXT handTracker,const XrHandMeshSpaceCreateInfoMSFT * createInfo,XrSpace * space)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877488"></a>

## xrUpdateHandMeshMSFT

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 2735 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrUpdateHandMeshMSFT(XrHandTrackerEXT handTracker,const XrHandMeshUpdateInfoMSFT * updateInfo,XrHandMeshMSFT * handMesh)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877489"></a>

## xrGetControllerModelKeyMSFT

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 2853 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrGetControllerModelKeyMSFT(XrSession session,XrPath topLevelUserPath,XrControllerModelKeyStateMSFT * controllerModelKeyState)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877490"></a>

## xrLoadControllerModelMSFT

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 2858 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrLoadControllerModelMSFT(XrSession session,XrControllerModelKeyMSFT modelKey,uint32_t bufferCapacityInput,uint32_t * bufferCountOutput,uint8_t * buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877491"></a>

## xrGetControllerModelPropertiesMSFT

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 2865 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrGetControllerModelPropertiesMSFT(XrSession session,XrControllerModelKeyMSFT modelKey,XrControllerModelPropertiesMSFT * properties)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877492"></a>

## xrGetControllerModelStateMSFT

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 2870 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrGetControllerModelStateMSFT(XrSession session,XrControllerModelKeyMSFT modelKey,XrControllerModelStateMSFT * state)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877493"></a>

## xrEnumerateReprojectionModesMSFT

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 2930 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrEnumerateReprojectionModesMSFT(XrInstance instance,XrSystemId systemId,XrViewConfigurationType viewConfigurationType,uint32_t modeCapacityInput,uint32_t * modeCountOutput,XrReprojectionModeMSFT * modes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877494"></a>

## xrUpdateSwapchainFB

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 2961 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrUpdateSwapchainFB(XrSwapchain swapchain,const XrSwapchainStateBaseHeaderFB * state)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877495"></a>

## xrGetSwapchainStateFB

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 2965 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrGetSwapchainStateFB(XrSwapchain swapchain,XrSwapchainStateBaseHeaderFB * state)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877496"></a>

## xrCreateBodyTrackerFB

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 3133 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrCreateBodyTrackerFB(XrSession session,const XrBodyTrackerCreateInfoFB * createInfo,XrBodyTrackerFB * bodyTracker)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877497"></a>

## xrDestroyBodyTrackerFB

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 3138 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrDestroyBodyTrackerFB(XrBodyTrackerFB bodyTracker)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877498"></a>

## xrLocateBodyJointsFB

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 3141 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrLocateBodyJointsFB(XrBodyTrackerFB bodyTracker,const XrBodyJointsLocateInfoFB * locateInfo,XrBodyJointLocationsFB * locations)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877499"></a>

## xrGetBodySkeletonFB

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 3146 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrGetBodySkeletonFB(XrBodyTrackerFB bodyTracker,XrBodySkeletonFB * skeleton)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877500"></a>

## xrEnumerateSceneComputeFeaturesMSFT

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 3509 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrEnumerateSceneComputeFeaturesMSFT(XrInstance instance,XrSystemId systemId,uint32_t featureCapacityInput,uint32_t * featureCountOutput,XrSceneComputeFeatureMSFT * features)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877501"></a>

## xrCreateSceneObserverMSFT

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 3516 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrCreateSceneObserverMSFT(XrSession session,const XrSceneObserverCreateInfoMSFT * createInfo,XrSceneObserverMSFT * sceneObserver)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877502"></a>

## xrDestroySceneObserverMSFT

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 3521 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrDestroySceneObserverMSFT(XrSceneObserverMSFT sceneObserver)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877503"></a>

## xrCreateSceneMSFT

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 3524 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrCreateSceneMSFT(XrSceneObserverMSFT sceneObserver,const XrSceneCreateInfoMSFT * createInfo,XrSceneMSFT * scene)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877504"></a>

## xrDestroySceneMSFT

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 3529 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrDestroySceneMSFT(XrSceneMSFT scene)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877505"></a>

## xrComputeNewSceneMSFT

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 3532 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrComputeNewSceneMSFT(XrSceneObserverMSFT sceneObserver,const XrNewSceneComputeInfoMSFT * computeInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877506"></a>

## xrGetSceneComputeStateMSFT

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 3536 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrGetSceneComputeStateMSFT(XrSceneObserverMSFT sceneObserver,XrSceneComputeStateMSFT * state)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877507"></a>

## xrGetSceneComponentsMSFT

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 3540 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrGetSceneComponentsMSFT(XrSceneMSFT scene,const XrSceneComponentsGetInfoMSFT * getInfo,XrSceneComponentsMSFT * components)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877508"></a>

## xrLocateSceneComponentsMSFT

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 3545 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrLocateSceneComponentsMSFT(XrSceneMSFT scene,const XrSceneComponentsLocateInfoMSFT * locateInfo,XrSceneComponentLocationsMSFT * locations)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877509"></a>

## xrGetSceneMeshBuffersMSFT

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 3550 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrGetSceneMeshBuffersMSFT(XrSceneMSFT scene,const XrSceneMeshBuffersGetInfoMSFT * getInfo,XrSceneMeshBuffersMSFT * buffers)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877510"></a>

## xrDeserializeSceneMSFT

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 3585 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrDeserializeSceneMSFT(XrSceneObserverMSFT sceneObserver,const XrSceneDeserializeInfoMSFT * deserializeInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877511"></a>

## xrGetSerializedSceneFragmentDataMSFT

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 3589 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrGetSerializedSceneFragmentDataMSFT(XrSceneMSFT scene,const XrSerializedSceneFragmentDataGetInfoMSFT * getInfo,uint32_t countInput,uint32_t * readOutput,uint8_t * buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877512"></a>

## xrEnumerateDisplayRefreshRatesFB

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 3616 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrEnumerateDisplayRefreshRatesFB(XrSession session,uint32_t displayRefreshRateCapacityInput,uint32_t * displayRefreshRateCountOutput,float * displayRefreshRates)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877513"></a>

## xrGetDisplayRefreshRateFB

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 3622 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrGetDisplayRefreshRateFB(XrSession session,float * displayRefreshRate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877514"></a>

## xrRequestDisplayRefreshRateFB

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 3626 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrRequestDisplayRefreshRateFB(XrSession session,float displayRefreshRate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877515"></a>

## xrEnumerateViveTrackerPathsHTCX

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 3660 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrEnumerateViveTrackerPathsHTCX(XrInstance instance,uint32_t pathCapacityInput,uint32_t * pathCountOutput,XrViveTrackerPathsHTCX * paths)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877516"></a>

## xrCreateFacialTrackerHTC

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 3778 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrCreateFacialTrackerHTC(XrSession session,const XrFacialTrackerCreateInfoHTC * createInfo,XrFacialTrackerHTC * facialTracker)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877517"></a>

## xrDestroyFacialTrackerHTC

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 3783 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrDestroyFacialTrackerHTC(XrFacialTrackerHTC facialTracker)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877518"></a>

## xrGetFacialExpressionsHTC

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 3786 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrGetFacialExpressionsHTC(XrFacialTrackerHTC facialTracker,XrFacialExpressionsHTC * facialExpressions)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877519"></a>

## xrEnumerateColorSpacesFB

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 3839 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrEnumerateColorSpacesFB(XrSession session,uint32_t colorSpaceCapacityInput,uint32_t * colorSpaceCountOutput,XrColorSpaceFB * colorSpaces)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877520"></a>

## xrSetColorSpaceFB

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 3845 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrSetColorSpaceFB(XrSession session,const XrColorSpaceFB colorSpace)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877521"></a>

## xrGetHandMeshFB

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 3897 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrGetHandMeshFB(XrHandTrackerEXT handTracker,XrHandTrackingMeshFB * mesh)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877522"></a>

## xrCreateSpatialAnchorFB

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 4036 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrCreateSpatialAnchorFB(XrSession session,const XrSpatialAnchorCreateInfoFB * info,XrAsyncRequestIdFB * requestId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877523"></a>

## xrGetSpaceUuidFB

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 4041 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrGetSpaceUuidFB(XrSpace space,XrUuidEXT * uuid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877524"></a>

## xrEnumerateSpaceSupportedComponentsFB

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 4045 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrEnumerateSpaceSupportedComponentsFB(XrSpace space,uint32_t componentTypeCapacityInput,uint32_t * componentTypeCountOutput,XrSpaceComponentTypeFB * componentTypes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877525"></a>

## xrSetSpaceComponentStatusFB

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 4051 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrSetSpaceComponentStatusFB(XrSpace space,const XrSpaceComponentStatusSetInfoFB * info,XrAsyncRequestIdFB * requestId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877526"></a>

## xrGetSpaceComponentStatusFB

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 4056 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrGetSpaceComponentStatusFB(XrSpace space,XrSpaceComponentTypeFB componentType,XrSpaceComponentStatusFB * status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877527"></a>

## xrCreateFoveationProfileFB

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 4103 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrCreateFoveationProfileFB(XrSession session,const XrFoveationProfileCreateInfoFB * createInfo,XrFoveationProfileFB * profile)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877528"></a>

## xrDestroyFoveationProfileFB

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 4108 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrDestroyFoveationProfileFB(XrFoveationProfileFB profile)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877529"></a>

## xrQuerySystemTrackedKeyboardFB

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 4193 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrQuerySystemTrackedKeyboardFB(XrSession session,const XrKeyboardTrackingQueryFB * queryInfo,XrKeyboardTrackingDescriptionFB * keyboard)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877530"></a>

## xrCreateKeyboardSpaceFB

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 4198 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrCreateKeyboardSpaceFB(XrSession session,const XrKeyboardSpaceCreateInfoFB * createInfo,XrSpace * keyboardSpace)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877531"></a>

## xrCreateTriangleMeshFB

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 4245 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrCreateTriangleMeshFB(XrSession session,const XrTriangleMeshCreateInfoFB * createInfo,XrTriangleMeshFB * outTriangleMesh)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877532"></a>

## xrDestroyTriangleMeshFB

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 4250 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrDestroyTriangleMeshFB(XrTriangleMeshFB mesh)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877533"></a>

## xrTriangleMeshGetVertexBufferFB

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 4253 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrTriangleMeshGetVertexBufferFB(XrTriangleMeshFB mesh,XrVector3f ** outVertexBuffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877534"></a>

## xrTriangleMeshGetIndexBufferFB

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 4257 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrTriangleMeshGetIndexBufferFB(XrTriangleMeshFB mesh,uint32_t ** outIndexBuffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877535"></a>

## xrTriangleMeshBeginUpdateFB

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 4261 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrTriangleMeshBeginUpdateFB(XrTriangleMeshFB mesh)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877536"></a>

## xrTriangleMeshEndUpdateFB

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 4264 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrTriangleMeshEndUpdateFB(XrTriangleMeshFB mesh,uint32_t vertexCount,uint32_t triangleCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877537"></a>

## xrTriangleMeshBeginVertexBufferUpdateFB

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 4269 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrTriangleMeshBeginVertexBufferUpdateFB(XrTriangleMeshFB mesh,uint32_t * outVertexCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877538"></a>

## xrTriangleMeshEndVertexBufferUpdateFB

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 4273 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrTriangleMeshEndVertexBufferUpdateFB(XrTriangleMeshFB mesh)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877539"></a>

## xrCreatePassthroughFB

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 4422 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrCreatePassthroughFB(XrSession session,const XrPassthroughCreateInfoFB * createInfo,XrPassthroughFB * outPassthrough)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877540"></a>

## xrDestroyPassthroughFB

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 4427 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrDestroyPassthroughFB(XrPassthroughFB passthrough)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877541"></a>

## xrPassthroughStartFB

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 4430 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrPassthroughStartFB(XrPassthroughFB passthrough)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877542"></a>

## xrPassthroughPauseFB

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 4433 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrPassthroughPauseFB(XrPassthroughFB passthrough)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877543"></a>

## xrCreatePassthroughLayerFB

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 4436 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrCreatePassthroughLayerFB(XrSession session,const XrPassthroughLayerCreateInfoFB * createInfo,XrPassthroughLayerFB * outLayer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877544"></a>

## xrDestroyPassthroughLayerFB

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 4441 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrDestroyPassthroughLayerFB(XrPassthroughLayerFB layer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877545"></a>

## xrPassthroughLayerPauseFB

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 4444 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrPassthroughLayerPauseFB(XrPassthroughLayerFB layer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877546"></a>

## xrPassthroughLayerResumeFB

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 4447 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrPassthroughLayerResumeFB(XrPassthroughLayerFB layer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877547"></a>

## xrPassthroughLayerSetStyleFB

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 4450 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrPassthroughLayerSetStyleFB(XrPassthroughLayerFB layer,const XrPassthroughStyleFB * style)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877548"></a>

## xrCreateGeometryInstanceFB

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 4454 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrCreateGeometryInstanceFB(XrSession session,const XrGeometryInstanceCreateInfoFB * createInfo,XrGeometryInstanceFB * outGeometryInstance)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877549"></a>

## xrDestroyGeometryInstanceFB

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 4459 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrDestroyGeometryInstanceFB(XrGeometryInstanceFB instance)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877550"></a>

## xrGeometryInstanceSetTransformFB

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 4462 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrGeometryInstanceSetTransformFB(XrGeometryInstanceFB instance,const XrGeometryInstanceTransformFB * transformation)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877551"></a>

## xrEnumerateRenderModelPathsFB

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 4534 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrEnumerateRenderModelPathsFB(XrSession session,uint32_t pathCapacityInput,uint32_t * pathCountOutput,XrRenderModelPathInfoFB * paths)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877552"></a>

## xrGetRenderModelPropertiesFB

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 4540 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrGetRenderModelPropertiesFB(XrSession session,XrPath path,XrRenderModelPropertiesFB * properties)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877553"></a>

## xrLoadRenderModelFB

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 4545 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrLoadRenderModelFB(XrSession session,const XrRenderModelLoadInfoFB * info,XrRenderModelBufferFB * buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877554"></a>

## xrSetEnvironmentDepthEstimationVARJO

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 4602 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrSetEnvironmentDepthEstimationVARJO(XrSession session,XrBool32 enabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877555"></a>

## xrSetMarkerTrackingVARJO

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 4644 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrSetMarkerTrackingVARJO(XrSession session,XrBool32 enabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877556"></a>

## xrSetMarkerTrackingTimeoutVARJO

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 4648 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrSetMarkerTrackingTimeoutVARJO(XrSession session,uint64_t markerId,XrDuration timeout)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877557"></a>

## xrSetMarkerTrackingPredictionVARJO

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 4653 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrSetMarkerTrackingPredictionVARJO(XrSession session,uint64_t markerId,XrBool32 enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877558"></a>

## xrGetMarkerSizeVARJO

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 4658 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrGetMarkerSizeVARJO(XrSession session,uint64_t markerId,XrExtent2Df * size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877559"></a>

## xrCreateMarkerSpaceVARJO

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 4663 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrCreateMarkerSpaceVARJO(XrSession session,const XrMarkerSpaceCreateInfoVARJO * createInfo,XrSpace * space)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877560"></a>

## xrSetViewOffsetVARJO

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 4679 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrSetViewOffsetVARJO(XrSession session,float offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877561"></a>

## xrCreateMarkerDetectorML

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 4914 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrCreateMarkerDetectorML(XrSession session,const XrMarkerDetectorCreateInfoML * createInfo,XrMarkerDetectorML * markerDetector)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877562"></a>

## xrDestroyMarkerDetectorML

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 4919 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrDestroyMarkerDetectorML(XrMarkerDetectorML markerDetector)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877563"></a>

## xrSnapshotMarkerDetectorML

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 4922 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrSnapshotMarkerDetectorML(XrMarkerDetectorML markerDetector,XrMarkerDetectorSnapshotInfoML * snapshotInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877564"></a>

## xrGetMarkerDetectorStateML

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 4926 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrGetMarkerDetectorStateML(XrMarkerDetectorML markerDetector,XrMarkerDetectorStateML * state)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877565"></a>

## xrGetMarkersML

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 4930 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrGetMarkersML(XrMarkerDetectorML markerDetector,uint32_t markerCapacityInput,uint32_t * markerCountOutput,XrMarkerML * markers)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877566"></a>

## xrGetMarkerReprojectionErrorML

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 4936 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrGetMarkerReprojectionErrorML(XrMarkerDetectorML markerDetector,XrMarkerML marker,float * reprojectionErrorMeters)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877567"></a>

## xrGetMarkerLengthML

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 4941 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrGetMarkerLengthML(XrMarkerDetectorML markerDetector,XrMarkerML marker,float * meters)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877568"></a>

## xrGetMarkerNumberML

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 4946 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrGetMarkerNumberML(XrMarkerDetectorML markerDetector,XrMarkerML marker,uint64_t * number)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877569"></a>

## xrGetMarkerStringML

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 4951 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrGetMarkerStringML(XrMarkerDetectorML markerDetector,XrMarkerML marker,uint32_t bufferCapacityInput,uint32_t * bufferCountOutput,char * buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877570"></a>

## xrCreateMarkerSpaceML

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 4958 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrCreateMarkerSpaceML(XrSession session,const XrMarkerSpaceCreateInfoML * createInfo,XrSpace * space)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877571"></a>

## xrEnableLocalizationEventsML

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 5056 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrEnableLocalizationEventsML(XrSession session,const XrLocalizationEnableEventsInfoML * info)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877572"></a>

## xrQueryLocalizationMapsML

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 5060 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrQueryLocalizationMapsML(XrSession session,const XrLocalizationMapQueryInfoBaseHeaderML * queryInfo,uint32_t mapCapacityInput,uint32_t * mapCountOutput,XrLocalizationMapML * maps)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877573"></a>

## xrRequestMapLocalizationML

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 5067 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrRequestMapLocalizationML(XrSession session,const XrMapLocalizationRequestInfoML * requestInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877574"></a>

## xrImportLocalizationMapML

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 5071 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrImportLocalizationMapML(XrSession session,const XrLocalizationMapImportInfoML * importInfo,XrUuidEXT * mapUuid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877575"></a>

## xrCreateExportedLocalizationMapML

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 5076 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrCreateExportedLocalizationMapML(XrSession session,const XrUuidEXT * mapUuid,XrExportedLocalizationMapML * map)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877576"></a>

## xrDestroyExportedLocalizationMapML

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 5081 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrDestroyExportedLocalizationMapML(XrExportedLocalizationMapML map)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877577"></a>

## xrGetExportedLocalizationMapDataML

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 5084 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrGetExportedLocalizationMapDataML(XrExportedLocalizationMapML map,uint32_t bufferCapacityInput,uint32_t * bufferCountOutput,char * buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877578"></a>

## xrCreateSpatialAnchorsAsyncML

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 5138 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrCreateSpatialAnchorsAsyncML(XrSession session,const XrSpatialAnchorsCreateInfoBaseHeaderML * createInfo,XrFutureEXT * future)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877579"></a>

## xrCreateSpatialAnchorsCompleteML

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 5143 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrCreateSpatialAnchorsCompleteML(XrSession session,XrFutureEXT future,XrCreateSpatialAnchorsCompletionML * completion)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877580"></a>

## xrGetSpatialAnchorStateML

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 5148 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrGetSpatialAnchorStateML(XrSpace anchor,XrSpatialAnchorStateML * state)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877581"></a>

## xrCreateSpatialAnchorsStorageML

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 5281 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrCreateSpatialAnchorsStorageML(XrSession session,const XrSpatialAnchorsCreateStorageInfoML * createInfo,XrSpatialAnchorsStorageML * storage)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877582"></a>

## xrDestroySpatialAnchorsStorageML

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 5286 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrDestroySpatialAnchorsStorageML(XrSpatialAnchorsStorageML storage)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877583"></a>

## xrQuerySpatialAnchorsAsyncML

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 5289 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrQuerySpatialAnchorsAsyncML(XrSpatialAnchorsStorageML storage,const XrSpatialAnchorsQueryInfoBaseHeaderML * queryInfo,XrFutureEXT * future)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877584"></a>

## xrQuerySpatialAnchorsCompleteML

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 5294 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrQuerySpatialAnchorsCompleteML(XrSpatialAnchorsStorageML storage,XrFutureEXT future,XrSpatialAnchorsQueryCompletionML * completion)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877585"></a>

## xrPublishSpatialAnchorsAsyncML

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 5299 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrPublishSpatialAnchorsAsyncML(XrSpatialAnchorsStorageML storage,const XrSpatialAnchorsPublishInfoML * publishInfo,XrFutureEXT * future)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877586"></a>

## xrPublishSpatialAnchorsCompleteML

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 5304 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrPublishSpatialAnchorsCompleteML(XrSpatialAnchorsStorageML storage,XrFutureEXT future,XrSpatialAnchorsPublishCompletionML * completion)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877587"></a>

## xrDeleteSpatialAnchorsAsyncML

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 5309 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrDeleteSpatialAnchorsAsyncML(XrSpatialAnchorsStorageML storage,const XrSpatialAnchorsDeleteInfoML * deleteInfo,XrFutureEXT * future)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877588"></a>

## xrDeleteSpatialAnchorsCompleteML

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 5314 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrDeleteSpatialAnchorsCompleteML(XrSpatialAnchorsStorageML storage,XrFutureEXT future,XrSpatialAnchorsDeleteCompletionML * completion)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877589"></a>

## xrUpdateSpatialAnchorsExpirationAsyncML

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 5319 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrUpdateSpatialAnchorsExpirationAsyncML(XrSpatialAnchorsStorageML storage,const XrSpatialAnchorsUpdateExpirationInfoML * updateInfo,XrFutureEXT * future)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877590"></a>

## xrUpdateSpatialAnchorsExpirationCompleteML

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 5324 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrUpdateSpatialAnchorsExpirationCompleteML(XrSpatialAnchorsStorageML storage,XrFutureEXT future,XrSpatialAnchorsUpdateExpirationCompletionML * completion)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877591"></a>

## xrCreateSpatialAnchorStoreConnectionMSFT

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 5366 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrCreateSpatialAnchorStoreConnectionMSFT(XrSession session,XrSpatialAnchorStoreConnectionMSFT * spatialAnchorStore)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877592"></a>

## xrDestroySpatialAnchorStoreConnectionMSFT

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 5370 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrDestroySpatialAnchorStoreConnectionMSFT(XrSpatialAnchorStoreConnectionMSFT spatialAnchorStore)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877593"></a>

## xrPersistSpatialAnchorMSFT

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 5373 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrPersistSpatialAnchorMSFT(XrSpatialAnchorStoreConnectionMSFT spatialAnchorStore,const XrSpatialAnchorPersistenceInfoMSFT * spatialAnchorPersistenceInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877594"></a>

## xrEnumeratePersistedSpatialAnchorNamesMSFT

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 5377 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrEnumeratePersistedSpatialAnchorNamesMSFT(XrSpatialAnchorStoreConnectionMSFT spatialAnchorStore,uint32_t spatialAnchorNameCapacityInput,uint32_t * spatialAnchorNameCountOutput,XrSpatialAnchorPersistenceNameMSFT * spatialAnchorNames)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877595"></a>

## xrCreateSpatialAnchorFromPersistedNameMSFT

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 5383 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrCreateSpatialAnchorFromPersistedNameMSFT(XrSession session,const XrSpatialAnchorFromPersistedAnchorCreateInfoMSFT * spatialAnchorCreateInfo,XrSpatialAnchorMSFT * spatialAnchor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877596"></a>

## xrUnpersistSpatialAnchorMSFT

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 5388 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrUnpersistSpatialAnchorMSFT(XrSpatialAnchorStoreConnectionMSFT spatialAnchorStore,const XrSpatialAnchorPersistenceNameMSFT * spatialAnchorPersistenceName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877597"></a>

## xrClearSpatialAnchorStoreMSFT

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 5392 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrClearSpatialAnchorStoreMSFT(XrSpatialAnchorStoreConnectionMSFT spatialAnchorStore)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877598"></a>

## xrGetSceneMarkerRawDataMSFT

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 5454 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrGetSceneMarkerRawDataMSFT(XrSceneMSFT scene,const XrUuidMSFT * markerId,uint32_t bufferCapacityInput,uint32_t * bufferCountOutput,uint8_t * buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877599"></a>

## xrGetSceneMarkerDecodedStringMSFT

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 5461 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrGetSceneMarkerDecodedStringMSFT(XrSceneMSFT scene,const XrUuidMSFT * markerId,uint32_t bufferCapacityInput,uint32_t * bufferCountOutput,char * buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877600"></a>

## xrQuerySpacesFB

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 5598 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrQuerySpacesFB(XrSession session,const XrSpaceQueryInfoBaseHeaderFB * info,XrAsyncRequestIdFB * requestId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877601"></a>

## xrRetrieveSpaceQueryResultsFB

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 5603 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrRetrieveSpaceQueryResultsFB(XrSession session,XrAsyncRequestIdFB requestId,XrSpaceQueryResultsFB * results)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877602"></a>

## xrSaveSpaceFB

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 5661 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrSaveSpaceFB(XrSession session,const XrSpaceSaveInfoFB * info,XrAsyncRequestIdFB * requestId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877603"></a>

## xrEraseSpaceFB

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 5666 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrEraseSpaceFB(XrSession session,const XrSpaceEraseInfoFB * info,XrAsyncRequestIdFB * requestId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877604"></a>

## xrShareSpacesFB

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 5705 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrShareSpacesFB(XrSession session,const XrSpaceShareInfoFB * info,XrAsyncRequestIdFB * requestId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877605"></a>

## xrGetSpaceBoundingBox2DFB

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 5828 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrGetSpaceBoundingBox2DFB(XrSession session,XrSpace space,XrRect2Df * boundingBox2DOutput)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877606"></a>

## xrGetSpaceBoundingBox3DFB

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 5833 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrGetSpaceBoundingBox3DFB(XrSession session,XrSpace space,XrRect3DfFB * boundingBox3DOutput)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877607"></a>

## xrGetSpaceSemanticLabelsFB

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 5838 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrGetSpaceSemanticLabelsFB(XrSession session,XrSpace space,XrSemanticLabelsFB * semanticLabelsOutput)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877608"></a>

## xrGetSpaceBoundary2DFB

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 5843 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrGetSpaceBoundary2DFB(XrSession session,XrSpace space,XrBoundary2DFB * boundary2DOutput)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877609"></a>

## xrGetSpaceRoomLayoutFB

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 5848 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrGetSpaceRoomLayoutFB(XrSession session,XrSpace space,XrRoomLayoutFB * roomLayoutOutput)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877610"></a>

## xrSetDigitalLensControlALMALENCE

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 5881 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrSetDigitalLensControlALMALENCE(XrSession session,const XrDigitalLensControlALMALENCE * digitalLensControl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877611"></a>

## xrRequestSceneCaptureFB

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 5910 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrRequestSceneCaptureFB(XrSession session,const XrSceneCaptureRequestInfoFB * info,XrAsyncRequestIdFB * requestId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877612"></a>

## xrGetSpaceContainerFB

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 5934 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrGetSpaceContainerFB(XrSession session,XrSpace space,XrSpaceContainerFB * spaceContainerOutput)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877613"></a>

## xrGetFoveationEyeTrackedStateMETA

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 5981 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrGetFoveationEyeTrackedStateMETA(XrSession session,XrFoveationEyeTrackedStateMETA * foveationState)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877614"></a>

## xrCreateFaceTrackerFB

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 6117 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrCreateFaceTrackerFB(XrSession session,const XrFaceTrackerCreateInfoFB * createInfo,XrFaceTrackerFB * faceTracker)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877615"></a>

## xrDestroyFaceTrackerFB

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 6122 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrDestroyFaceTrackerFB(XrFaceTrackerFB faceTracker)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877616"></a>

## xrGetFaceExpressionWeightsFB

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 6125 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrGetFaceExpressionWeightsFB(XrFaceTrackerFB faceTracker,const XrFaceExpressionInfoFB * expressionInfo,XrFaceExpressionWeightsFB * expressionWeights)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877617"></a>

## xrCreateEyeTrackerFB

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 6183 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrCreateEyeTrackerFB(XrSession session,const XrEyeTrackerCreateInfoFB * createInfo,XrEyeTrackerFB * eyeTracker)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877618"></a>

## xrDestroyEyeTrackerFB

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 6188 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrDestroyEyeTrackerFB(XrEyeTrackerFB eyeTracker)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877619"></a>

## xrGetEyeGazesFB

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 6191 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrGetEyeGazesFB(XrEyeTrackerFB eyeTracker,const XrEyeGazesInfoFB * gazeInfo,XrEyeGazesFB * eyeGazes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877620"></a>

## xrPassthroughLayerSetKeyboardHandsIntensityFB

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 6214 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrPassthroughLayerSetKeyboardHandsIntensityFB(XrPassthroughLayerFB layer,const XrPassthroughKeyboardHandsIntensityFB * intensity)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877621"></a>

## xrGetDeviceSampleRateFB

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 6278 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrGetDeviceSampleRateFB(XrSession session,const XrHapticActionInfo * hapticActionInfo,XrDevicePcmSampleRateGetInfoFB * deviceSampleRate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877622"></a>

## xrGetPassthroughPreferencesMETA

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 6386 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrGetPassthroughPreferencesMETA(XrSession session,XrPassthroughPreferencesMETA * preferences)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877623"></a>

## xrCreateVirtualKeyboardMETA

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 6543 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrCreateVirtualKeyboardMETA(XrSession session,const XrVirtualKeyboardCreateInfoMETA * createInfo,XrVirtualKeyboardMETA * keyboard)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877624"></a>

## xrDestroyVirtualKeyboardMETA

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 6548 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrDestroyVirtualKeyboardMETA(XrVirtualKeyboardMETA keyboard)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877625"></a>

## xrCreateVirtualKeyboardSpaceMETA

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 6551 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrCreateVirtualKeyboardSpaceMETA(XrSession session,XrVirtualKeyboardMETA keyboard,const XrVirtualKeyboardSpaceCreateInfoMETA * createInfo,XrSpace * keyboardSpace)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877626"></a>

## xrSuggestVirtualKeyboardLocationMETA

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 6557 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrSuggestVirtualKeyboardLocationMETA(XrVirtualKeyboardMETA keyboard,const XrVirtualKeyboardLocationInfoMETA * locationInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877627"></a>

## xrGetVirtualKeyboardScaleMETA

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 6561 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrGetVirtualKeyboardScaleMETA(XrVirtualKeyboardMETA keyboard,float * scale)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877628"></a>

## xrSetVirtualKeyboardModelVisibilityMETA

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 6565 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrSetVirtualKeyboardModelVisibilityMETA(XrVirtualKeyboardMETA keyboard,const XrVirtualKeyboardModelVisibilitySetInfoMETA * modelVisibility)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877629"></a>

## xrGetVirtualKeyboardModelAnimationStatesMETA

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 6569 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrGetVirtualKeyboardModelAnimationStatesMETA(XrVirtualKeyboardMETA keyboard,XrVirtualKeyboardModelAnimationStatesMETA * animationStates)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877630"></a>

## xrGetVirtualKeyboardDirtyTexturesMETA

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 6573 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrGetVirtualKeyboardDirtyTexturesMETA(XrVirtualKeyboardMETA keyboard,uint32_t textureIdCapacityInput,uint32_t * textureIdCountOutput,uint64_t * textureIds)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877631"></a>

## xrGetVirtualKeyboardTextureDataMETA

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 6579 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrGetVirtualKeyboardTextureDataMETA(XrVirtualKeyboardMETA keyboard,uint64_t textureId,XrVirtualKeyboardTextureDataMETA * textureData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877632"></a>

## xrSendVirtualKeyboardInputMETA

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 6584 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrSendVirtualKeyboardInputMETA(XrVirtualKeyboardMETA keyboard,const XrVirtualKeyboardInputInfoMETA * info,XrPosef * interactorRootPose)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877633"></a>

## xrChangeVirtualKeyboardTextContextMETA

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 6589 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrChangeVirtualKeyboardTextContextMETA(XrVirtualKeyboardMETA keyboard,const XrVirtualKeyboardTextContextChangeInfoMETA * changeInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877634"></a>

## xrEnumerateExternalCamerasOCULUS

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 6645 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrEnumerateExternalCamerasOCULUS(XrSession session,uint32_t cameraCapacityInput,uint32_t * cameraCountOutput,XrExternalCameraOCULUS * cameras)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877635"></a>

## xrEnumeratePerformanceMetricsCounterPathsMETA

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 6696 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrEnumeratePerformanceMetricsCounterPathsMETA(XrInstance instance,uint32_t counterPathCapacityInput,uint32_t * counterPathCountOutput,XrPath * counterPaths)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877636"></a>

## xrSetPerformanceMetricsStateMETA

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 6702 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrSetPerformanceMetricsStateMETA(XrSession session,const XrPerformanceMetricsStateMETA * state)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877637"></a>

## xrGetPerformanceMetricsStateMETA

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 6706 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrGetPerformanceMetricsStateMETA(XrSession session,XrPerformanceMetricsStateMETA * state)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877638"></a>

## xrQueryPerformanceMetricsCounterMETA

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 6710 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrQueryPerformanceMetricsCounterMETA(XrSession session,XrPath counterPath,XrPerformanceMetricsCounterMETA * counter)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877639"></a>

## xrSaveSpaceListFB

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 6741 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrSaveSpaceListFB(XrSession session,const XrSpaceListSaveInfoFB * info,XrAsyncRequestIdFB * requestId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877640"></a>

## xrCreateSpaceUserFB

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 6766 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrCreateSpaceUserFB(XrSession session,const XrSpaceUserCreateInfoFB * info,XrSpaceUserFB * user)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877641"></a>

## xrGetSpaceUserIdFB

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 6771 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrGetSpaceUserIdFB(XrSpaceUserFB user,XrSpaceUserIdFB * userId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877642"></a>

## xrDestroySpaceUserFB

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 6775 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrDestroySpaceUserFB(XrSpaceUserFB user)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877643"></a>

## xrGetRecommendedLayerResolutionMETA

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 6822 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrGetRecommendedLayerResolutionMETA(XrSession session,const XrRecommendedLayerResolutionGetInfoMETA * info,XrRecommendedLayerResolutionMETA * resolution)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877644"></a>

## xrCreatePassthroughColorLutMETA

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 6890 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrCreatePassthroughColorLutMETA(XrPassthroughFB passthrough,const XrPassthroughColorLutCreateInfoMETA * createInfo,XrPassthroughColorLutMETA * colorLut)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877645"></a>

## xrDestroyPassthroughColorLutMETA

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 6895 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrDestroyPassthroughColorLutMETA(XrPassthroughColorLutMETA colorLut)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877646"></a>

## xrUpdatePassthroughColorLutMETA

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 6898 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrUpdatePassthroughColorLutMETA(XrPassthroughColorLutMETA colorLut,const XrPassthroughColorLutUpdateInfoMETA * updateInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877647"></a>

## xrGetSpaceTriangleMeshMETA

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 6929 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrGetSpaceTriangleMeshMETA(XrSpace space,const XrSpaceTriangleMeshGetInfoMETA * getInfo,XrSpaceTriangleMeshMETA * triangleMeshOutput)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877648"></a>

## xrCreateFaceTracker2FB

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 7100 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrCreateFaceTracker2FB(XrSession session,const XrFaceTrackerCreateInfo2FB * createInfo,XrFaceTracker2FB * faceTracker)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877649"></a>

## xrDestroyFaceTracker2FB

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 7105 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrDestroyFaceTracker2FB(XrFaceTracker2FB faceTracker)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877650"></a>

## xrGetFaceExpressionWeights2FB

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 7108 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrGetFaceExpressionWeights2FB(XrFaceTracker2FB faceTracker,const XrFaceExpressionInfo2FB * expressionInfo,XrFaceExpressionWeights2FB * expressionWeights)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877651"></a>

## xrShareSpacesMETA

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 7152 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrShareSpacesMETA(XrSession session,const XrShareSpacesInfoMETA * info,XrAsyncRequestIdFB * requestId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877652"></a>

## xrCreateEnvironmentDepthProviderMETA

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 7243 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrCreateEnvironmentDepthProviderMETA(XrSession session,const XrEnvironmentDepthProviderCreateInfoMETA * createInfo,XrEnvironmentDepthProviderMETA * environmentDepthProvider)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877653"></a>

## xrDestroyEnvironmentDepthProviderMETA

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 7248 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrDestroyEnvironmentDepthProviderMETA(XrEnvironmentDepthProviderMETA environmentDepthProvider)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877654"></a>

## xrStartEnvironmentDepthProviderMETA

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 7251 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrStartEnvironmentDepthProviderMETA(XrEnvironmentDepthProviderMETA environmentDepthProvider)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877655"></a>

## xrStopEnvironmentDepthProviderMETA

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 7254 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrStopEnvironmentDepthProviderMETA(XrEnvironmentDepthProviderMETA environmentDepthProvider)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877656"></a>

## xrCreateEnvironmentDepthSwapchainMETA

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 7257 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrCreateEnvironmentDepthSwapchainMETA(XrEnvironmentDepthProviderMETA environmentDepthProvider,const XrEnvironmentDepthSwapchainCreateInfoMETA * createInfo,XrEnvironmentDepthSwapchainMETA * swapchain)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877657"></a>

## xrDestroyEnvironmentDepthSwapchainMETA

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 7262 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrDestroyEnvironmentDepthSwapchainMETA(XrEnvironmentDepthSwapchainMETA swapchain)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877658"></a>

## xrEnumerateEnvironmentDepthSwapchainImagesMETA

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 7265 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrEnumerateEnvironmentDepthSwapchainImagesMETA(XrEnvironmentDepthSwapchainMETA swapchain,uint32_t imageCapacityInput,uint32_t * imageCountOutput,XrSwapchainImageBaseHeader * images)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877659"></a>

## xrGetEnvironmentDepthSwapchainStateMETA

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 7271 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrGetEnvironmentDepthSwapchainStateMETA(XrEnvironmentDepthSwapchainMETA swapchain,XrEnvironmentDepthSwapchainStateMETA * state)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877660"></a>

## xrAcquireEnvironmentDepthImageMETA

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 7275 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrAcquireEnvironmentDepthImageMETA(XrEnvironmentDepthProviderMETA environmentDepthProvider,const XrEnvironmentDepthImageAcquireInfoMETA * acquireInfo,XrEnvironmentDepthImageMETA * environmentDepthImage)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877661"></a>

## xrSetEnvironmentDepthHandRemovalMETA

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 7280 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrSetEnvironmentDepthHandRemovalMETA(XrEnvironmentDepthProviderMETA environmentDepthProvider,const XrEnvironmentDepthHandRemovalSetInfoMETA * setInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877662"></a>

## xrSetTrackingOptimizationSettingsHintQCOM

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 7322 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrSetTrackingOptimizationSettingsHintQCOM(XrSession session,XrTrackingOptimizationSettingsDomainQCOM domain,XrTrackingOptimizationSettingsHintQCOM hint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877663"></a>

## xrCreatePassthroughHTC

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 7381 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrCreatePassthroughHTC(XrSession session,const XrPassthroughCreateInfoHTC * createInfo,XrPassthroughHTC * passthrough)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877664"></a>

## xrDestroyPassthroughHTC

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 7386 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrDestroyPassthroughHTC(XrPassthroughHTC passthrough)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877665"></a>

## xrApplyFoveationHTC

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 7452 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrApplyFoveationHTC(XrSession session,const XrFoveationApplyInfoHTC * applyInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877666"></a>

## xrCreateSpatialAnchorHTC

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 7488 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrCreateSpatialAnchorHTC(XrSession session,const XrSpatialAnchorCreateInfoHTC * createInfo,XrSpace * anchor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877667"></a>

## xrGetSpatialAnchorNameHTC

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 7493 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrGetSpatialAnchorNameHTC(XrSpace anchor,XrSpatialAnchorNameHTC * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877668"></a>

## xrCreateBodyTrackerHTC

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 7603 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrCreateBodyTrackerHTC(XrSession session,const XrBodyTrackerCreateInfoHTC * createInfo,XrBodyTrackerHTC * bodyTracker)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877669"></a>

## xrDestroyBodyTrackerHTC

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 7608 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrDestroyBodyTrackerHTC(XrBodyTrackerHTC bodyTracker)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877670"></a>

## xrLocateBodyJointsHTC

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 7611 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrLocateBodyJointsHTC(XrBodyTrackerHTC bodyTracker,const XrBodyJointsLocateInfoHTC * locateInfo,XrBodyJointLocationsHTC * locations)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877671"></a>

## xrGetBodySkeletonHTC

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 7616 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrGetBodySkeletonHTC(XrBodyTrackerHTC bodyTracker,XrSpace baseSpace,uint32_t skeletonGenerationId,XrBodySkeletonHTC * skeleton)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877672"></a>

## xrApplyForceFeedbackCurlMNDX

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 7680 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrApplyForceFeedbackCurlMNDX(XrHandTrackerEXT handTracker,const XrForceFeedbackCurlApplyLocationsMNDX * locations)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877673"></a>

## xrCreateBodyTrackerBD

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 7777 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrCreateBodyTrackerBD(XrSession session,const XrBodyTrackerCreateInfoBD * createInfo,XrBodyTrackerBD * bodyTracker)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877674"></a>

## xrDestroyBodyTrackerBD

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 7782 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrDestroyBodyTrackerBD(XrBodyTrackerBD bodyTracker)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877675"></a>

## xrLocateBodyJointsBD

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 7785 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrLocateBodyJointsBD(XrBodyTrackerBD bodyTracker,const XrBodyJointsLocateInfoBD * locateInfo,XrBodyJointLocationsBD * locations)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877676"></a>

## xrCreatePlaneDetectorEXT

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 7948 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrCreatePlaneDetectorEXT(XrSession session,const XrPlaneDetectorCreateInfoEXT * createInfo,XrPlaneDetectorEXT * planeDetector)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877677"></a>

## xrDestroyPlaneDetectorEXT

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 7953 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrDestroyPlaneDetectorEXT(XrPlaneDetectorEXT planeDetector)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877678"></a>

## xrBeginPlaneDetectionEXT

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 7956 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrBeginPlaneDetectionEXT(XrPlaneDetectorEXT planeDetector,const XrPlaneDetectorBeginInfoEXT * beginInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877679"></a>

## xrGetPlaneDetectionStateEXT

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 7960 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrGetPlaneDetectionStateEXT(XrPlaneDetectorEXT planeDetector,XrPlaneDetectionStateEXT * state)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877680"></a>

## xrGetPlaneDetectionsEXT

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 7964 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrGetPlaneDetectionsEXT(XrPlaneDetectorEXT planeDetector,const XrPlaneDetectorGetInfoEXT * info,XrPlaneDetectorLocationsEXT * locations)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877681"></a>

## xrGetPlanePolygonBufferEXT

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 7969 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrGetPlanePolygonBufferEXT(XrPlaneDetectorEXT planeDetector,uint64_t planeId,uint32_t polygonBufferIndex,XrPlaneDetectorPolygonBufferEXT * polygonBuffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877682"></a>

## xrPollFutureEXT

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 8030 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrPollFutureEXT(XrInstance instance,const XrFuturePollInfoEXT * pollInfo,XrFuturePollResultEXT * pollResult)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877683"></a>

## xrCancelFutureEXT

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 8035 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrCancelFutureEXT(XrInstance instance,const XrFutureCancelInfoEXT * cancelInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877684"></a>

## xrEnableUserCalibrationEventsML

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 8105 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrEnableUserCalibrationEventsML(XrInstance instance,const XrUserCalibrationEnableEventsInfoML * enableInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877685"></a>

## xrSetSystemNotificationsML

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 8126 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrSetSystemNotificationsML(XrInstance instance,const XrSystemNotificationsSetInfoML * info)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877686"></a>

## xrCreateWorldMeshDetectorML

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 8285 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrCreateWorldMeshDetectorML(XrSession session,const XrWorldMeshDetectorCreateInfoML * createInfo,XrWorldMeshDetectorML * detector)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877687"></a>

## xrDestroyWorldMeshDetectorML

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 8290 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrDestroyWorldMeshDetectorML(XrWorldMeshDetectorML detector)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877688"></a>

## xrRequestWorldMeshStateAsyncML

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 8293 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrRequestWorldMeshStateAsyncML(XrWorldMeshDetectorML detector,const XrWorldMeshStateRequestInfoML * stateRequest,XrFutureEXT * future)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877689"></a>

## xrRequestWorldMeshStateCompleteML

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 8298 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrRequestWorldMeshStateCompleteML(XrWorldMeshDetectorML detector,XrFutureEXT future,XrWorldMeshStateRequestCompletionML * completion)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877690"></a>

## xrGetWorldMeshBufferRecommendSizeML

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 8303 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrGetWorldMeshBufferRecommendSizeML(XrWorldMeshDetectorML detector,const XrWorldMeshBufferRecommendedSizeInfoML * sizeInfo,XrWorldMeshBufferSizeML * size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877691"></a>

## xrAllocateWorldMeshBufferML

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 8308 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrAllocateWorldMeshBufferML(XrWorldMeshDetectorML detector,const XrWorldMeshBufferSizeML * size,XrWorldMeshBufferML * buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877692"></a>

## xrFreeWorldMeshBufferML

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 8313 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrFreeWorldMeshBufferML(XrWorldMeshDetectorML detector,const XrWorldMeshBufferML * buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877693"></a>

## xrRequestWorldMeshAsyncML

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 8317 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrRequestWorldMeshAsyncML(XrWorldMeshDetectorML detector,const XrWorldMeshGetInfoML * getInfo,XrWorldMeshBufferML * buffer,XrFutureEXT * future)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877694"></a>

## xrRequestWorldMeshCompleteML

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 8323 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrRequestWorldMeshCompleteML(XrWorldMeshDetectorML detector,const XrWorldMeshRequestCompletionInfoML * completionInfo,XrFutureEXT future,XrWorldMeshRequestCompletionML * completion)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877695"></a>

## xrCreateFacialExpressionClientML

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 8427 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrCreateFacialExpressionClientML(XrSession session,const XrFacialExpressionClientCreateInfoML * createInfo,XrFacialExpressionClientML * facialExpressionClient)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877696"></a>

## xrDestroyFacialExpressionClientML

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 8432 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrDestroyFacialExpressionClientML(XrFacialExpressionClientML facialExpressionClient)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877697"></a>

## xrGetFacialExpressionBlendShapePropertiesML

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 8435 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrGetFacialExpressionBlendShapePropertiesML(XrFacialExpressionClientML facialExpressionClient,const XrFacialExpressionBlendShapeGetInfoML * blendShapeGetInfo,uint32_t blendShapeCount,XrFacialExpressionBlendShapePropertiesML * blendShapes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877698"></a>

## xrStartColocationDiscoveryMETA

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 8555 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrStartColocationDiscoveryMETA(XrSession session,const XrColocationDiscoveryStartInfoMETA * info,XrAsyncRequestIdFB * discoveryRequestId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877699"></a>

## xrStopColocationDiscoveryMETA

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 8560 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrStopColocationDiscoveryMETA(XrSession session,const XrColocationDiscoveryStopInfoMETA * info,XrAsyncRequestIdFB * requestId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877700"></a>

## xrStartColocationAdvertisementMETA

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 8565 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrStartColocationAdvertisementMETA(XrSession session,const XrColocationAdvertisementStartInfoMETA * info,XrAsyncRequestIdFB * advertisementRequestId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877701"></a>

## xrStopColocationAdvertisementMETA

Source/ThirdParty/OpenXR/include/openxr/openxr.h, строка 8570 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrStopColocationAdvertisementMETA(XrSession session,const XrColocationAdvertisementStopInfoMETA * info,XrAsyncRequestIdFB * requestId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877702"></a>

## xrSetAndroidApplicationThreadKHR

Source/ThirdParty/OpenXR/include/openxr/openxr_platform.h, строка 40 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrSetAndroidApplicationThreadKHR(XrSession session,XrAndroidThreadTypeKHR threadType,uint32_t threadId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877703"></a>

## xrCreateSwapchainAndroidSurfaceKHR

Source/ThirdParty/OpenXR/include/openxr/openxr_platform.h, строка 58 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrCreateSwapchainAndroidSurfaceKHR(XrSession session,const XrSwapchainCreateInfo * info,XrSwapchain * swapchain,jobject * surface)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877704"></a>

## xrGetOpenGLGraphicsRequirementsKHR

Source/ThirdParty/OpenXR/include/openxr/openxr_platform.h, строка 167 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrGetOpenGLGraphicsRequirementsKHR(XrInstance instance,XrSystemId systemId,XrGraphicsRequirementsOpenGLKHR * graphicsRequirements)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877705"></a>

## xrGetOpenGLESGraphicsRequirementsKHR

Source/ThirdParty/OpenXR/include/openxr/openxr_platform.h, строка 209 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrGetOpenGLESGraphicsRequirementsKHR(XrInstance instance,XrSystemId systemId,XrGraphicsRequirementsOpenGLESKHR * graphicsRequirements)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877706"></a>

## xrGetVulkanInstanceExtensionsKHR

Source/ThirdParty/OpenXR/include/openxr/openxr_platform.h, строка 254 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrGetVulkanInstanceExtensionsKHR(XrInstance instance,XrSystemId systemId,uint32_t bufferCapacityInput,uint32_t * bufferCountOutput,char * buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877707"></a>

## xrGetVulkanDeviceExtensionsKHR

Source/ThirdParty/OpenXR/include/openxr/openxr_platform.h, строка 261 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrGetVulkanDeviceExtensionsKHR(XrInstance instance,XrSystemId systemId,uint32_t bufferCapacityInput,uint32_t * bufferCountOutput,char * buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877708"></a>

## xrGetVulkanGraphicsDeviceKHR

Source/ThirdParty/OpenXR/include/openxr/openxr_platform.h, строка 268 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrGetVulkanGraphicsDeviceKHR(XrInstance instance,XrSystemId systemId,VkInstance vkInstance,VkPhysicalDevice * vkPhysicalDevice)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877709"></a>

## xrGetVulkanGraphicsRequirementsKHR

Source/ThirdParty/OpenXR/include/openxr/openxr_platform.h, строка 274 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrGetVulkanGraphicsRequirementsKHR(XrInstance instance,XrSystemId systemId,XrGraphicsRequirementsVulkanKHR * graphicsRequirements)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877710"></a>

## xrGetD3D11GraphicsRequirementsKHR

Source/ThirdParty/OpenXR/include/openxr/openxr_platform.h, строка 312 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrGetD3D11GraphicsRequirementsKHR(XrInstance instance,XrSystemId systemId,XrGraphicsRequirementsD3D11KHR * graphicsRequirements)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877711"></a>

## xrGetD3D12GraphicsRequirementsKHR

Source/ThirdParty/OpenXR/include/openxr/openxr_platform.h, строка 351 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrGetD3D12GraphicsRequirementsKHR(XrInstance instance,XrSystemId systemId,XrGraphicsRequirementsD3D12KHR * graphicsRequirements)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877712"></a>

## xrGetMetalGraphicsRequirementsKHR

Source/ThirdParty/OpenXR/include/openxr/openxr_platform.h, строка 388 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrGetMetalGraphicsRequirementsKHR(XrInstance instance,XrSystemId systemId,XrGraphicsRequirementsMetalKHR * graphicsRequirements)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877713"></a>

## xrConvertWin32PerformanceCounterToTimeKHR

Source/ThirdParty/OpenXR/include/openxr/openxr_platform.h, строка 407 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrConvertWin32PerformanceCounterToTimeKHR(XrInstance instance,const LARGE_INTEGER * performanceCounter,XrTime * time)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877714"></a>

## xrConvertTimeToWin32PerformanceCounterKHR

Source/ThirdParty/OpenXR/include/openxr/openxr_platform.h, строка 412 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrConvertTimeToWin32PerformanceCounterKHR(XrInstance instance,XrTime time,LARGE_INTEGER * performanceCounter)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877715"></a>

## xrConvertTimespecTimeToTimeKHR

Source/ThirdParty/OpenXR/include/openxr/openxr_platform.h, строка 431 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrConvertTimespecTimeToTimeKHR(XrInstance instance,const struct timespec * timespecTime,XrTime * time)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877716"></a>

## xrConvertTimeToTimespecTimeKHR

Source/ThirdParty/OpenXR/include/openxr/openxr_platform.h, строка 436 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrConvertTimeToTimespecTimeKHR(XrInstance instance,XrTime time,struct timespec * timespecTime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877717"></a>

## xrCreateVulkanInstanceKHR

Source/ThirdParty/OpenXR/include/openxr/openxr_platform.h, строка 514 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrCreateVulkanInstanceKHR(XrInstance instance,const XrVulkanInstanceCreateInfoKHR * createInfo,VkInstance * vulkanInstance,VkResult * vulkanResult)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877718"></a>

## xrCreateVulkanDeviceKHR

Source/ThirdParty/OpenXR/include/openxr/openxr_platform.h, строка 520 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrCreateVulkanDeviceKHR(XrInstance instance,const XrVulkanDeviceCreateInfoKHR * createInfo,VkDevice * vulkanDevice,VkResult * vulkanResult)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877719"></a>

## xrGetVulkanGraphicsDevice2KHR

Source/ThirdParty/OpenXR/include/openxr/openxr_platform.h, строка 526 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrGetVulkanGraphicsDevice2KHR(XrInstance instance,const XrVulkanGraphicsDeviceGetInfoKHR * getInfo,VkPhysicalDevice * vulkanPhysicalDevice)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877720"></a>

## xrGetVulkanGraphicsRequirements2KHR

Source/ThirdParty/OpenXR/include/openxr/openxr_platform.h, строка 531 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrGetVulkanGraphicsRequirements2KHR(XrInstance instance,XrSystemId systemId,XrGraphicsRequirementsVulkanKHR * graphicsRequirements)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877721"></a>

## xrCreateSpatialAnchorFromPerceptionAnchorMSFT

Source/ThirdParty/OpenXR/include/openxr/openxr_platform.h, строка 569 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrCreateSpatialAnchorFromPerceptionAnchorMSFT(XrSession session,IUnknown * perceptionAnchor,XrSpatialAnchorMSFT * anchor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877722"></a>

## xrTryGetPerceptionAnchorFromSpatialAnchorMSFT

Source/ThirdParty/OpenXR/include/openxr/openxr_platform.h, строка 574 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrTryGetPerceptionAnchorFromSpatialAnchorMSFT(XrSession session,XrSpatialAnchorMSFT anchor,IUnknown ** perceptionAnchor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877723"></a>

## xrCreateSpaceFromCoordinateFrameUIDML

Source/ThirdParty/OpenXR/include/openxr/openxr_platform.h, строка 640 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrCreateSpaceFromCoordinateFrameUIDML(XrSession session,const XrCoordinateSpaceCreateInfoML * createInfo,XrSpace * space)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877724"></a>

## xrGetAudioOutputDeviceGuidOculus

Source/ThirdParty/OpenXR/include/openxr/openxr_platform.h, строка 660 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrGetAudioOutputDeviceGuidOculus(XrInstance instance,wchar_t buffer[XR_MAX_AUDIO_DEVICE_STR_SIZE_OCULUS])
```

Реализация для этой записи пока не установлена.

<a id="sym-1877725"></a>

## xrGetAudioInputDeviceGuidOculus

Source/ThirdParty/OpenXR/include/openxr/openxr_platform.h, строка 664 · prototype

```
XRAPI_ATTR XrResult XRAPI_CALL xrGetAudioInputDeviceGuidOculus(XrInstance instance,wchar_t buffer[XR_MAX_AUDIO_DEVICE_STR_SIZE_OCULUS])
```

Реализация для этой записи пока не установлена.

<a id="sym-1877726"></a>

## plcrash_async_strerror

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsync.h, строка 202 · prototype

```
const char * plcrash_async_strerror(plcrash_error_t error)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877727"></a>

## plcrash_async_address_apply_offset

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsync.h, строка 204 · prototype

```
bool plcrash_async_address_apply_offset(pl_vm_address_t base_address,pl_vm_off_t offset,pl_vm_address_t * result)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877728"></a>

## pl_mach_thread_self

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsync.h, строка 206 · prototype

```
thread_t pl_mach_thread_self(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877729"></a>

## plcrash_async_byteorder::swap

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsync.h, строка 228 · function

```
uint16_t plcrash_async_byteorder::swap(uint16_t v) const
```

Возвращает результат swap16 с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 228–228

```
228 Возвращает swap16(v)
```

<a id="sym-1877730"></a>

## plcrash_async_byteorder::swap

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsync.h, строка 231 · function

```
uint32_t plcrash_async_byteorder::swap(uint32_t v) const
```

Возвращает результат swap32 с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 231–231

```
231 Возвращает swap32(v)
```

<a id="sym-1877731"></a>

## plcrash_async_byteorder::swap

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsync.h, строка 234 · function

```
uint64_t plcrash_async_byteorder::swap(uint64_t v) const
```

Возвращает результат swap64 с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 234–234

```
234 Возвращает swap64(v)
```

<a id="sym-1877732"></a>

## plcrash_async_byteorder_little_endian

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsync.h, строка 241 · prototype

```
const plcrash_async_byteorder_t * plcrash_async_byteorder_little_endian(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877733"></a>

## plcrash_async_byteorder_big_endian

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsync.h, строка 242 · prototype

```
const plcrash_async_byteorder_t * plcrash_async_byteorder_big_endian(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877734"></a>

## plcrash_async_task_memcpy

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsync.h, строка 245 · prototype

```
plcrash_error_t plcrash_async_task_memcpy(mach_port_t task,pl_vm_address_t address,pl_vm_off_t offset,void * dest,pl_vm_size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877735"></a>

## plcrash_async_task_read_uint8

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsync.h, строка 247 · prototype

```
plcrash_error_t plcrash_async_task_read_uint8(task_t task,pl_vm_address_t address,pl_vm_off_t offset,uint8_t * result)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877736"></a>

## plcrash_async_task_read_uint16

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsync.h, строка 249 · prototype

```
plcrash_error_t plcrash_async_task_read_uint16(task_t task,const plcrash_async_byteorder_t * byteorder,pl_vm_address_t address,pl_vm_off_t offset,uint16_t * result)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877737"></a>

## plcrash_async_task_read_uint32

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsync.h, строка 252 · prototype

```
plcrash_error_t plcrash_async_task_read_uint32(task_t task,const plcrash_async_byteorder_t * byteorder,pl_vm_address_t address,pl_vm_off_t offset,uint32_t * result)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877738"></a>

## plcrash_async_task_read_uint64

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsync.h, строка 255 · prototype

```
plcrash_error_t plcrash_async_task_read_uint64(task_t task,const plcrash_async_byteorder_t * byteorder,pl_vm_address_t address,pl_vm_off_t offset,uint64_t * result)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877739"></a>

## plcrash_async_strcmp

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsync.h, строка 258 · prototype

```
int plcrash_async_strcmp(const char * s1,const char * s2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877740"></a>

## plcrash_async_strncmp

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsync.h, строка 259 · prototype

```
int plcrash_async_strncmp(const char * s1,const char * s2,size_t n)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877741"></a>

## plcrash_async_memcpy

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsync.h, строка 260 · prototype

```
void * plcrash_async_memcpy(void * dest,const void * source,size_t n)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877742"></a>

## plcrash_async_memset

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsync.h, строка 261 · prototype

```
void * plcrash_async_memset(void * dest,uint8_t value,size_t n)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877743"></a>

## plcrash_async_writen

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsync.h, строка 263 · prototype

```
ssize_t plcrash_async_writen(int fd,const void * data,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877744"></a>

## plcrash_async_file_init

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsync.h, строка 290 · prototype

```
void plcrash_async_file_init(plcrash_async_file_t * file,int fd,off_t output_limit)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877745"></a>

## plcrash_async_file_write

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsync.h, строка 291 · prototype

```
bool plcrash_async_file_write(plcrash_async_file_t * file,const void * data,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877746"></a>

## plcrash_async_file_flush

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsync.h, строка 292 · prototype

```
bool plcrash_async_file_flush(plcrash_async_file_t * file)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877747"></a>

## plcrash_async_file_close

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsync.h, строка 293 · prototype

```
bool plcrash_async_file_close(plcrash_async_file_t * file)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877748"></a>

## plcrash_async_cfe_reader_init

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncCompactUnwindEncoding.h, строка 192 · prototype

```
plcrash_error_t plcrash_async_cfe_reader_init(plcrash_async_cfe_reader_t * reader,plcrash_async_mobject_t * mobj,cpu_type_t cputype)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877749"></a>

## plcrash_async_cfe_reader_find_pc

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncCompactUnwindEncoding.h, строка 194 · prototype

```
plcrash_error_t plcrash_async_cfe_reader_find_pc(plcrash_async_cfe_reader_t * reader,pl_vm_address_t pc,pl_vm_address_t * function_base,uint32_t * encoding)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877750"></a>

## plcrash_async_cfe_reader_free

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncCompactUnwindEncoding.h, строка 196 · prototype

```
void plcrash_async_cfe_reader_free(plcrash_async_cfe_reader_t * reader)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877751"></a>

## plcrash_async_cfe_entry_init

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncCompactUnwindEncoding.h, строка 199 · prototype

```
plcrash_error_t plcrash_async_cfe_entry_init(plcrash_async_cfe_entry_t * entry,cpu_type_t cpu_type,uint32_t encoding)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877752"></a>

## plcrash_async_cfe_entry_type

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncCompactUnwindEncoding.h, строка 201 · prototype

```
plcrash_async_cfe_entry_type_t plcrash_async_cfe_entry_type(plcrash_async_cfe_entry_t * entry)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877753"></a>

## plcrash_async_cfe_entry_stack_offset

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncCompactUnwindEncoding.h, строка 202 · prototype

```
intptr_t plcrash_async_cfe_entry_stack_offset(plcrash_async_cfe_entry_t * entry)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877754"></a>

## plcrash_async_cfe_entry_stack_adjustment

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncCompactUnwindEncoding.h, строка 203 · prototype

```
uint32_t plcrash_async_cfe_entry_stack_adjustment(plcrash_async_cfe_entry_t * entry)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877755"></a>

## plcrash_async_cfe_entry_return_address_register

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncCompactUnwindEncoding.h, строка 204 · prototype

```
plcrash_regnum_t plcrash_async_cfe_entry_return_address_register(plcrash_async_cfe_entry_t * entry)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877756"></a>

## plcrash_async_cfe_entry_register_count

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncCompactUnwindEncoding.h, строка 205 · prototype

```
uint32_t plcrash_async_cfe_entry_register_count(plcrash_async_cfe_entry_t * entry)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877757"></a>

## plcrash_async_cfe_entry_register_list

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncCompactUnwindEncoding.h, строка 206 · prototype

```
void plcrash_async_cfe_entry_register_list(plcrash_async_cfe_entry_t * entry,plcrash_regnum_t register_list[])
```

Реализация для этой записи пока не установлена.

<a id="sym-1877758"></a>

## plcrash_async_cfe_entry_apply

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncCompactUnwindEncoding.h, строка 208 · prototype

```
plcrash_error_t plcrash_async_cfe_entry_apply(task_t task,pl_vm_address_t function_address,const plcrash_async_thread_state_t * thread_state,plcrash_async_cfe_entry_t * entry,plcrash_async_thread_state_t * new_thread_state)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877759"></a>

## plcrash_async_cfe_entry_free

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncCompactUnwindEncoding.h, строка 214 · prototype

```
void plcrash_async_cfe_entry_free(plcrash_async_cfe_entry_t * entry)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877760"></a>

## plcrash_async_cfe_register_encode

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncCompactUnwindEncoding.h, строка 216 · prototype

```
uint32_t plcrash_async_cfe_register_encode(const uint32_t registers[],uint32_t count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877761"></a>

## plcrash_async_cfe_register_decode

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncCompactUnwindEncoding.h, строка 217 · prototype

```
plcrash_error_t plcrash_async_cfe_register_decode(uint32_t permutation,uint32_t count,uint32_t registers[])
```

Реализация для этой записи пока не установлена.

<a id="sym-1877762"></a>

## async::dwarf_cfa_rule::set_register_rule

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncDwarfCFAState.hpp, строка 145 · function

```
void async::dwarf_cfa_rule::set_register_rule(dwarf_cfa_state_regnum_t regnum,machine_ptr offset)
```

AST · строки 145–149

```
146 Записывает в _cfa_type значение DWARF_CFA_STATE_CFA_TYPE_REGISTER
147 Записывает в _cfa_data.reg.regnum значение regnum
148 Записывает в _cfa_data.reg.offset.u_off значение offset
```

<a id="sym-1877763"></a>

## async::dwarf_cfa_rule::set_register_rule_signed

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncDwarfCFAState.hpp, строка 157 · function

```
void async::dwarf_cfa_rule::set_register_rule_signed(dwarf_cfa_state_regnum_t regnum,machine_ptr offset)
```

AST · строки 157–161

```
158 Записывает в _cfa_type значение DWARF_CFA_STATE_CFA_TYPE_REGISTER_SIGNED
159 Записывает в _cfa_data.reg.regnum значение regnum
160 Записывает в _cfa_data.reg.offset.s_off значение offset
```

<a id="sym-1877764"></a>

## async::dwarf_cfa_rule::set_expression_rule

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncDwarfCFAState.hpp, строка 169 · function

```
void async::dwarf_cfa_rule::set_expression_rule(pl_vm_address_t address,pl_vm_address_t length)
```

AST · строки 169–173

```
170 Записывает в _cfa_type значение DWARF_CFA_STATE_CFA_TYPE_EXPRESSION
171 Записывает в _cfa_data.expression.address значение address
172 Записывает в _cfa_data.expression.length значение length
```

<a id="sym-1877765"></a>

## async::dwarf_cfa_rule::set_undefined_rule

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncDwarfCFAState.hpp, строка 178 · function

```
void async::dwarf_cfa_rule::set_undefined_rule(void)
```

Выполняет присваивание _cfa_type из DWARF_CFA_STATE_CFA_TYPE_UNDEFINED. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 178–180

```
179 Записывает в _cfa_type значение DWARF_CFA_STATE_CFA_TYPE_UNDEFINED
```

<a id="sym-1877766"></a>

## async::dwarf_cfa_rule::type

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncDwarfCFAState.hpp, строка 185 · function

```
dwarf_cfa_state_cfa_type_t async::dwarf_cfa_rule::type(void)
```

AST · строки 185–187

```
186 Возвращает _cfa_type
```

<a id="sym-1877767"></a>

## async::dwarf_cfa_rule::register_number

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncDwarfCFAState.hpp, строка 193 · function

```
dwarf_cfa_state_regnum_t async::dwarf_cfa_rule::register_number(void)
```

AST · строки 193–196

```
194 Вызывает PLCF_ASSERT(_cfa_type == DWARF_CFA_STATE_CFA_TYPE_REGISTER || _cfa_type == DWARF_CFA_STATE_CFA_TYPE_REGISTER_SIGNED)
195 Возвращает _cfa_data.reg.regnum
```

<a id="sym-1877768"></a>

## async::dwarf_cfa_rule::register_offset

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncDwarfCFAState.hpp, строка 202 · function

```
machine_ptr async::dwarf_cfa_rule::register_offset(void)
```

AST · строки 202–205

```
203 Вызывает PLCF_ASSERT(_cfa_type == DWARF_CFA_STATE_CFA_TYPE_REGISTER)
204 Возвращает _cfa_data.reg.offset.u_off
```

<a id="sym-1877769"></a>

## async::dwarf_cfa_rule::register_offset_signed

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncDwarfCFAState.hpp, строка 211 · function

```
machine_ptr_s async::dwarf_cfa_rule::register_offset_signed(void)
```

AST · строки 211–214

```
212 Вызывает PLCF_ASSERT(_cfa_type == DWARF_CFA_STATE_CFA_TYPE_REGISTER_SIGNED)
213 Возвращает _cfa_data.reg.offset.s_off
```

<a id="sym-1877770"></a>

## async::dwarf_cfa_rule::expression_address

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncDwarfCFAState.hpp, строка 221 · function

```
pl_vm_address_t async::dwarf_cfa_rule::expression_address(void)
```

AST · строки 221–224

```
222 Вызывает PLCF_ASSERT(_cfa_type == DWARF_CFA_STATE_CFA_TYPE_EXPRESSION)
223 Возвращает _cfa_data.expression.address
```

<a id="sym-1877771"></a>

## async::dwarf_cfa_rule::expression_length

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncDwarfCFAState.hpp, строка 230 · function

```
pl_vm_size_t async::dwarf_cfa_rule::expression_length(void)
```

AST · строки 230–233

```
231 Вызывает PLCF_ASSERT(_cfa_type == DWARF_CFA_STATE_CFA_TYPE_EXPRESSION)
232 Возвращает _cfa_data.expression.length
```

<a id="sym-1877772"></a>

## async::dwarf_cfa_state::dwarf_cfa_state

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncDwarfCFAState.hpp, строка 312 · prototype

```
async::dwarf_cfa_state::dwarf_cfa_state(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877773"></a>

## async::dwarf_cfa_state::eval_program

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncDwarfCFAState.hpp, строка 314 · prototype

```
plcrash_error_t async::dwarf_cfa_state::eval_program(plcrash_async_mobject_t * mobj,machine_ptr pc,machine_ptr initial_pc_value,plcrash_async_dwarf_cie_info_t * cie_info,gnu_ehptr_reader<machine_ptr> * ptr_reader,const plcrash_async_byteorder_t * byteorder,pl_vm_address_t address,pl_vm_off_t offset,pl_vm_size_t length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877774"></a>

## async::dwarf_cfa_state::apply_state

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncDwarfCFAState.hpp, строка 324 · prototype

```
plcrash_error_t async::dwarf_cfa_state::apply_state(task_t task,plcrash_async_dwarf_cie_info_t * cie_info,const plcrash_async_thread_state_t * thread_state,const plcrash_async_byteorder_t * byteorder,plcrash_async_thread_state_t * new_thread_state)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877775"></a>

## async::dwarf_cfa_state::set_register

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncDwarfCFAState.hpp, строка 330 · prototype

```
bool async::dwarf_cfa_state::set_register(dwarf_cfa_state_regnum_t regnum,plcrash_dwarf_cfa_reg_rule_t rule,machine_ptr value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877776"></a>

## async::dwarf_cfa_state::get_register_rule

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncDwarfCFAState.hpp, строка 331 · prototype

```
bool async::dwarf_cfa_state::get_register_rule(dwarf_cfa_state_regnum_t regnum,plcrash_dwarf_cfa_reg_rule_t * rule,machine_ptr * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877777"></a>

## async::dwarf_cfa_state::remove_register

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncDwarfCFAState.hpp, строка 333 · prototype

```
void async::dwarf_cfa_state::remove_register(dwarf_cfa_state_regnum_t regnum)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877778"></a>

## async::dwarf_cfa_state::get_register_count

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncDwarfCFAState.hpp, строка 334 · prototype

```
uint8_t async::dwarf_cfa_state::get_register_count(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877779"></a>

## async::dwarf_cfa_state::set_cfa_register

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncDwarfCFAState.hpp, строка 336 · prototype

```
void async::dwarf_cfa_state::set_cfa_register(dwarf_cfa_state_regnum_t regnum,machine_ptr offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877780"></a>

## async::dwarf_cfa_state::set_cfa_register_signed

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncDwarfCFAState.hpp, строка 337 · prototype

```
void async::dwarf_cfa_state::set_cfa_register_signed(dwarf_cfa_state_regnum_t regnum,machine_ptr_s offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877781"></a>

## async::dwarf_cfa_state::set_cfa_expression

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncDwarfCFAState.hpp, строка 338 · prototype

```
void async::dwarf_cfa_state::set_cfa_expression(pl_vm_address_t address,pl_vm_size_t length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877782"></a>

## async::dwarf_cfa_state::get_cfa_rule

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncDwarfCFAState.hpp, строка 339 · prototype

```
dwarf_cfa_rule<machine_ptr,machine_ptr_s> async::dwarf_cfa_state::get_cfa_rule(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877783"></a>

## async::dwarf_cfa_state::push_state

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncDwarfCFAState.hpp, строка 341 · prototype

```
bool async::dwarf_cfa_state::push_state(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877784"></a>

## async::dwarf_cfa_state::pop_state

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncDwarfCFAState.hpp, строка 342 · prototype

```
bool async::dwarf_cfa_state::pop_state(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877785"></a>

## async::dwarf_cfa_state_iterator::dwarf_cfa_state_iterator

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncDwarfCFAState.hpp, строка 366 · prototype

```
async::dwarf_cfa_state_iterator::dwarf_cfa_state_iterator(dwarf_cfa_state<machine_ptr,machine_ptr_s> * stack)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877786"></a>

## async::dwarf_cfa_state_iterator::next

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncDwarfCFAState.hpp, строка 367 · prototype

```
bool async::dwarf_cfa_state_iterator::next(dwarf_cfa_state_regnum_t * regnum,plcrash_dwarf_cfa_reg_rule_t * rule,machine_ptr * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877787"></a>

## async::plcrash_async_dwarf_cie_info_init

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncDwarfCIE.hpp, строка 167 · prototype

```
plcrash_error_t async::plcrash_async_dwarf_cie_info_init(plcrash_async_dwarf_cie_info_t * info,plcrash_async_mobject_t * mobj,const plcrash_async_byteorder_t * byteorder,gnu_ehptr_reader<machine_ptr> * ptr_reader,pl_vm_address_t address)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877788"></a>

## async::plcrash_async_dwarf_cie_info_initial_instructions_offset

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncDwarfCIE.hpp, строка 173 · prototype

```
pl_vm_address_t async::plcrash_async_dwarf_cie_info_initial_instructions_offset(plcrash_async_dwarf_cie_info_t * info)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877789"></a>

## async::plcrash_async_dwarf_cie_info_initial_instructions_length

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncDwarfCIE.hpp, строка 174 · prototype

```
pl_vm_size_t async::plcrash_async_dwarf_cie_info_initial_instructions_length(plcrash_async_dwarf_cie_info_t * info)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877790"></a>

## async::plcrash_async_dwarf_cie_info_free

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncDwarfCIE.hpp, строка 176 · prototype

```
void async::plcrash_async_dwarf_cie_info_free(plcrash_async_dwarf_cie_info_t * info)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877791"></a>

## async::dwarf_frame_reader::init

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncDwarfEncoding.hpp, строка 58 · prototype

```
plcrash_error_t async::dwarf_frame_reader::init(plcrash_async_mobject_t * mobj,const plcrash_async_byteorder_t * byteorder,bool m64,bool debug_frame)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877792"></a>

## async::dwarf_frame_reader::find_fde

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncDwarfEncoding.hpp, строка 63 · prototype

```
plcrash_error_t async::dwarf_frame_reader::find_fde(pl_vm_off_t offset,pl_vm_address_t pc,plcrash_async_dwarf_fde_info_t * fde_info)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877793"></a>

## async::plcrash_async_dwarf_expression_eval

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncDwarfExpression.hpp, строка 565 · prototype

```
plcrash_error_t async::plcrash_async_dwarf_expression_eval(plcrash_async_mobject_t * mobj,task_t task,const plcrash_async_thread_state_t * thread_state,const plcrash_async_byteorder_t * byteorder,pl_vm_address_t address,pl_vm_off_t offset,pl_vm_size_t length,machine_ptr initial_state[],size_t initial_count,machine_ptr * result)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877794"></a>

## async::plcrash_async_dwarf_fde_info_init

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncDwarfFDE.hpp, строка 77 · prototype

```
plcrash_error_t async::plcrash_async_dwarf_fde_info_init(plcrash_async_dwarf_fde_info_t * info,plcrash_async_mobject_t * mobj,const plcrash_async_byteorder_t * byteorder,pl_vm_address_t fde_address,bool debug_frame)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877795"></a>

## async::plcrash_async_dwarf_fde_info_instructions_offset

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncDwarfFDE.hpp, строка 83 · prototype

```
pl_vm_address_t async::plcrash_async_dwarf_fde_info_instructions_offset(plcrash_async_dwarf_fde_info_t * info)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877796"></a>

## async::plcrash_async_dwarf_fde_info_instructions_length

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncDwarfFDE.hpp, строка 84 · prototype

```
pl_vm_size_t async::plcrash_async_dwarf_fde_info_instructions_length(plcrash_async_dwarf_fde_info_t * info)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877797"></a>

## async::plcrash_async_dwarf_fde_info_free

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncDwarfFDE.hpp, строка 86 · prototype

```
void async::plcrash_async_dwarf_fde_info_free(plcrash_async_dwarf_fde_info_t * fde_info)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877798"></a>

## async::gnu_ehptr_reader::gnu_ehptr_reader

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncDwarfPrimitives.hpp, строка 289 · prototype

```
async::gnu_ehptr_reader::gnu_ehptr_reader(const plcrash_async_byteorder_t * byteorder)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877799"></a>

## async::gnu_ehptr_reader::set_frame_section_base

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncDwarfPrimitives.hpp, строка 290 · prototype

```
void async::gnu_ehptr_reader::set_frame_section_base(machine_ptr frame_section_base,machine_ptr frame_section_vm_addr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877800"></a>

## async::gnu_ehptr_reader::set_text_base

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncDwarfPrimitives.hpp, строка 291 · prototype

```
void async::gnu_ehptr_reader::set_text_base(machine_ptr text_base)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877801"></a>

## async::gnu_ehptr_reader::set_data_base

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncDwarfPrimitives.hpp, строка 292 · prototype

```
void async::gnu_ehptr_reader::set_data_base(machine_ptr data_base)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877802"></a>

## async::gnu_ehptr_reader::set_func_base

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncDwarfPrimitives.hpp, строка 293 · prototype

```
void async::gnu_ehptr_reader::set_func_base(machine_ptr func_base)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877803"></a>

## async::gnu_ehptr_reader::read

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncDwarfPrimitives.hpp, строка 295 · prototype

```
plcrash_error_t async::gnu_ehptr_reader::read(plcrash_async_mobject_t * mobj,pl_vm_address_t location,pl_vm_off_t offset,DW_EH_PE_t encoding,machine_ptr * result,size_t * size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877804"></a>

## async::plcrash_async_dwarf_read_uleb128

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncDwarfPrimitives.hpp, строка 342 · prototype

```
plcrash_error_t async::plcrash_async_dwarf_read_uleb128(plcrash_async_mobject_t * mobj,pl_vm_address_t location,pl_vm_off_t offset,uint64_t * result,pl_vm_size_t * size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877805"></a>

## async::plcrash_async_dwarf_read_sleb128

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncDwarfPrimitives.hpp, строка 343 · prototype

```
plcrash_error_t async::plcrash_async_dwarf_read_sleb128(plcrash_async_mobject_t * mobj,pl_vm_address_t location,pl_vm_off_t offset,int64_t * result,pl_vm_size_t * size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877806"></a>

## async::plcrash_async_dwarf_read_task_sleb128

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncDwarfPrimitives.hpp, строка 345 · prototype

```
plcrash_error_t async::plcrash_async_dwarf_read_task_sleb128(task_t task,pl_vm_address_t location,pl_vm_off_t offset,int64_t * result,pl_vm_size_t * size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877807"></a>

## async::plcrash_async_dwarf_read_task_uleb128

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncDwarfPrimitives.hpp, строка 346 · prototype

```
plcrash_error_t async::plcrash_async_dwarf_read_task_uleb128(task_t task,pl_vm_address_t location,pl_vm_off_t offset,uint64_t * result,pl_vm_size_t * size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877808"></a>

## async::plcrash_async_dwarf_read_uintmax64

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncDwarfPrimitives.hpp, строка 364 · function

```
plcrash_error_t async::plcrash_async_dwarf_read_uintmax64(plcrash_async_mobject_t * mobj,const plcrash_async_byteorder_t * byteorder,pl_vm_address_t base_addr,pl_vm_off_t offset,uint8_t data_size,T * dest)
```

AST с фрагментами · строки 364–405

```
371 Объявляет — union udata { uint8_t u8; uint16_t u16; uint32_t u32; uint64_t u64; } *data;
378 Записывает в data значение (union udata *) plcrash_async_mobject_remap_address(mobj, base_addr, offset, data_size)
379 Если (data == NULL)
380   Возвращает PLCRASH_EINVAL
382 Выбор ветви — switch (data_size)
383   Ветка 1
384     Записывает в *dest значение data->u8
385     Выходит из ближайшего цикла или switch — break;
387   Ветка 2
388     Записывает в *dest значение byteorder->swap16(data->u16)
389     Выходит из ближайшего цикла или switch — break;
391   Ветка 4
392     Записывает в *dest значение byteorder->swap32(data->u32)
393     Выходит из ближайшего цикла или switch — break;
395   Ветка 8
396     Записывает в *dest значение (T)byteorder->swap64(data->u64)
397     Выходит из ближайшего цикла или switch — break;
399   Ветка default
400     Вызывает PLCF_DEBUG("Unhandled data width %" PRIu64, (uint64_t) data_size)
401     Возвращает PLCRASH_EINVAL
404 Возвращает PLCRASH_ESUCCESS
```

<a id="sym-1877809"></a>

## async::plcrash_async_dwarf_read_task_uintmax64

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncDwarfPrimitives.hpp, строка 423 · function

```
plcrash_error_t async::plcrash_async_dwarf_read_task_uintmax64(task_t task,const plcrash_async_byteorder_t * byteorder,pl_vm_address_t base_addr,pl_vm_off_t offset,uint8_t data_size,T * dest)
```

AST с фрагментами · строки 423–469

```
430 Объявляет — plcrash_error_t err;
431 Объявляет — union { uint8_t u8; uint16_t u16; uint32_t u32; uint64_t u64; } data;
438 Выбор ветви — switch (data_size)
439   Ветка 1
440     Если ((err = plcrash_async_task_read_uint8(task, base_addr, offset, &data.u8)) != PLCRASH_ESUCCESS)
441       Возвращает err
442     Записывает в *dest значение data.u8
443     Выходит из ближайшего цикла или switch — break;
445   Ветка 2
446     Если ((err = plcrash_async_task_read_uint16(task, byteorder, base_addr, offset, &data.u16)) != PLCRASH_ESUCCESS)
447       Возвращает err
448     Записывает в *dest значение data.u16
449     Выходит из ближайшего цикла или switch — break;
451   Ветка 4
452     Если ((err = plcrash_async_task_read_uint32(task, byteorder, base_addr, offset, &data.u32)) != PLCRASH_ESUCCESS)
453       Возвращает err
454     Записывает в *dest значение data.u32
455     Выходит из ближайшего цикла или switch — break;
457   Ветка 8
458     Если ((err = plcrash_async_task_read_uint64(task, byteorder, base_addr, offset, &data.u64)) != PLCRASH_ESUCCESS)
459       Возвращает err
460     Записывает в *dest значение (T)data.u64
461     Выходит из ближайшего цикла или switch — break;
463   Ветка default
464     Вызывает PLCF_DEBUG("Unhandled data width %" PRIu64, (uint64_t) data_size)
465     Возвращает PLCRASH_EINVAL
468 Возвращает PLCRASH_ESUCCESS
```

<a id="sym-1877810"></a>

## plcrash_nasync_image_list_init

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncImageList.h, строка 89 · prototype

```
void plcrash_nasync_image_list_init(plcrash_async_image_list_t * list,mach_port_t task)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877811"></a>

## plcrash_nasync_image_list_free

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncImageList.h, строка 90 · prototype

```
void plcrash_nasync_image_list_free(plcrash_async_image_list_t * list)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877812"></a>

## plcrash_nasync_image_list_append

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncImageList.h, строка 91 · prototype

```
void plcrash_nasync_image_list_append(plcrash_async_image_list_t * list,pl_vm_address_t header,const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877813"></a>

## plcrash_nasync_image_list_remove

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncImageList.h, строка 92 · prototype

```
void plcrash_nasync_image_list_remove(plcrash_async_image_list_t * list,pl_vm_address_t header)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877814"></a>

## plcrash_async_image_list_set_reading

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncImageList.h, строка 94 · prototype

```
void plcrash_async_image_list_set_reading(plcrash_async_image_list_t * list,bool enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877815"></a>

## plcrash_async_image_containing_address

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncImageList.h, строка 96 · prototype

```
plcrash_async_image_t * plcrash_async_image_containing_address(plcrash_async_image_list_t * list,pl_vm_address_t address)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877816"></a>

## plcrash_async_image_list_next

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncImageList.h, строка 97 · prototype

```
plcrash_async_image_t * plcrash_async_image_list_next(plcrash_async_image_list_t * list,plcrash_async_image_t * current)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877817"></a>

## async::async_list::node::operator new

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncLinkedList.hpp, строка 68 · function

```
void * async::async_list::node::operator new(size_t size)
```

AST · строки 68–72

```
69 Объявляет — void *ptr = malloc(size);
70 Вызывает PLCF_ASSERT(ptr != NULL)
71 Возвращает ptr
```

<a id="sym-1877818"></a>

## async::async_list::node::operator delete

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncLinkedList.hpp, строка 73 · function

```
void async::async_list::node::operator delete(void * ptr)
```

Передаёт управление free с аргументами ptr. Сам вызов записан как отдельная инструкция.

AST · строки 73–75

```
74 Вызывает free(ptr)
```

<a id="sym-1877819"></a>

## async::async_list::node::value

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncLinkedList.hpp, строка 80 · function

```
V async::async_list::node::value(void)
```

AST · строки 80–82

```
81 Возвращает _value
```

<a id="sym-1877820"></a>

## async::async_list::node::node

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncLinkedList.hpp, строка 91 · function

```
async::async_list::node::node(V value)
```

AST · строки 91–95

```
92 Записывает в _value значение value
93 Записывает в _prev значение NULL
94 Записывает в _next значение NULL
```

<a id="sym-1877821"></a>

## async::async_list::node::reset

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncLinkedList.hpp, строка 102 · function

```
void async::async_list::node::reset(V value)
```

AST · строки 102–106

```
103 Записывает в _value значение value
104 Записывает в _prev значение NULL
105 Записывает в _next значение NULL
```

<a id="sym-1877822"></a>

## async::async_list::async_list

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncLinkedList.hpp, строка 118 · prototype

```
async::async_list::async_list(void)
```

[Разбор связанной реализации](symbols-1878.md#sym-1877834)

<a id="sym-1877823"></a>

## async::async_list::~async_list

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncLinkedList.hpp, строка 119 · prototype

```
async::async_list::~async_list(void)
```

[Разбор связанной реализации](symbols-1878.md#sym-1877835)

<a id="sym-1877824"></a>

## async::async_list::nasync_prepend

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncLinkedList.hpp, строка 121 · prototype

```
void async::async_list::nasync_prepend(V value)
```

[Разбор связанной реализации](symbols-1878.md#sym-1877836)

<a id="sym-1877825"></a>

## async::async_list::nasync_append

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncLinkedList.hpp, строка 122 · prototype

```
void async::async_list::nasync_append(V value)
```

[Разбор связанной реализации](symbols-1878.md#sym-1877837)

<a id="sym-1877826"></a>

## async::async_list::nasync_remove_first_value

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncLinkedList.hpp, строка 123 · prototype

```
void async::async_list::nasync_remove_first_value(V value)
```

[Разбор связанной реализации](symbols-1878.md#sym-1877838)

<a id="sym-1877827"></a>

## async::async_list::nasync_remove_node

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncLinkedList.hpp, строка 124 · prototype

```
void async::async_list::nasync_remove_node(node * deleted_node)
```

[Разбор связанной реализации](symbols-1878.md#sym-1877839)

<a id="sym-1877828"></a>

## async::async_list::set_reading

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncLinkedList.hpp, строка 125 · prototype

```
void async::async_list::set_reading(bool enable)
```

[Разбор связанной реализации](symbols-1878.md#sym-1877840)

<a id="sym-1877829"></a>

## async::async_list::next

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncLinkedList.hpp, строка 126 · prototype

```
node * async::async_list::next(node * current)
```

[Разбор связанной реализации](symbols-1878.md#sym-1877841)

<a id="sym-1877830"></a>

## async::async_list::operator new

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncLinkedList.hpp, строка 129 · function

```
void * async::async_list::operator new(size_t size)
```

AST · строки 129–133

```
130 Объявляет — void *ptr = malloc(size);
131 Вызывает PLCF_ASSERT(ptr != NULL)
132 Возвращает ptr
```

<a id="sym-1877831"></a>

## async::async_list::operator delete

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncLinkedList.hpp, строка 134 · function

```
void async::async_list::operator delete(void * ptr)
```

Передаёт управление free с аргументами ptr. Сам вызов записан как отдельная инструкция.

AST · строки 134–134

```
134 Вызывает free(ptr)
```

<a id="sym-1877832"></a>

## async::async_list::assert_list_valid

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncLinkedList.hpp, строка 143 · function

```
void async::async_list::assert_list_valid(void)
```

AST · строки 143–152

```
145 Объявляет — node *prev = NULL;
146 Цикл — for (node *cur = _head; cur != NULL; cur = cur->_next)
147   Вызывает PLCF_ASSERT(cur->_prev == prev)
148   Записывает в prev значение cur
151 Вызывает PLCF_ASSERT(prev == _tail)
```

<a id="sym-1877833"></a>

## async::async_list::free_list

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncLinkedList.hpp, строка 155 · prototype

```
void async::async_list::free_list(node * next)
```

[Разбор связанной реализации](symbols-1878.md#sym-1877842)

<a id="sym-1877834"></a>

## async::async_list::async_list

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncLinkedList.hpp, строка 175 · function

```
async::async_list::async_list(void)
```

AST · строки 175–181

```
176 Записывает в _head значение NULL
177 Записывает в _tail значение NULL
178 Записывает в _free значение NULL
179 Записывает в _refcount значение 0
180 Записывает в _write_lock значение PLCR_COMPAT_LOCK_INIT
```

<a id="sym-1877835"></a>

## async::async_list::~async_list

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncLinkedList.hpp, строка 183 · function

```
async::async_list::~async_list(void)
```

AST · строки 183–190

```
185 Если (_head != NULL)
186   Вызывает free_list(_head)
188 Если (_free != NULL)
189   Вызывает free_list(_free)
```

<a id="sym-1877836"></a>

## async::async_list::nasync_prepend

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncLinkedList.hpp, строка 199 · function

```
void async::async_list::nasync_prepend(V value)
```

AST · строки 199–251

```
201 Вызывает PLCR_COMPAT_LOCK_LOCK(&_write_lock)
203 Объявляет — node *new_node;
204 Если (_free != NULL)
206   Записывает в new_node значение _free
207   Вызывает new_node->reset(value)
210   Записывает в _free значение _free->_next
211 Иначе
212   Записывает в new_node значение new node(value)
216 Вызывает std::atomic_thread_fence(std::memory_order_seq_cst)
219 Если (_tail == NULL)
222   Записывает в _tail значение new_node
225   Объявляет — node *expected = NULL;
226   Если (!_head.compare_exchange_strong(expected, new_node))
228     Вызывает PLCF_DEBUG("An async image head was set with tail == NULL despite holding lock.")
233 Иначе
234   Записывает в new_node->_next значение (node *)_head
235   Записывает в new_node->_prev значение NULL
239   Записывает в ((node *)_head)->_prev значение new_node
242   Вызывает std::atomic_thread_fence(std::memory_order_seq_cst)
245   Объявляет — node *expected = new_node->_next;
246   Если (!_head.compare_exchange_strong(expected, new_node))
247     Вызывает PLCF_DEBUG("Failed to prepend to image list despite holding lock")
250 Вызывает PLCR_COMPAT_LOCK_UNLOCK(&_write_lock)
```

<a id="sym-1877837"></a>

## async::async_list::nasync_append

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncLinkedList.hpp, строка 261 · function

```
void async::async_list::nasync_append(V value)
```

AST · строки 261–309

```
264 Вызывает PLCR_COMPAT_LOCK_LOCK(&_write_lock)
266 Объявляет — node *new_node;
267 Если (_free != NULL)
269   Записывает в new_node значение _free
270   Вызывает new_node->reset(value)
273   Записывает в _free значение _free->_next
274 Иначе
275   Записывает в new_node значение new node(value)
279 Вызывает std::atomic_thread_fence(std::memory_order_seq_cst)
282 Если (_tail == NULL)
285   Записывает в _tail значение new_node
288   Объявляет — node *expected = NULL;
289   Если (!_head.compare_exchange_strong(expected, new_node))
291     Вызывает PLCF_DEBUG("An async image head was set with tail == NULL despite holding lock.")
296 Иначе
298   Объявляет — node *expected = NULL;
299   Если (!_tail->_next.compare_exchange_strong(expected, new_node))
300     Вызывает PLCF_DEBUG("Failed to append to image list despite holding lock")
305   Записывает в new_node->_prev значение _tail
306   Записывает в _tail значение new_node
308 Вызывает PLCR_COMPAT_LOCK_UNLOCK(&_write_lock)
```

<a id="sym-1877838"></a>

## async::async_list::nasync_remove_first_value

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncLinkedList.hpp, строка 319 · function

```
void async::async_list::nasync_remove_first_value(V value)
```

AST · строки 319–329

```
320 Вызывает set_reading(true)
321 Объявляет — node *n = NULL;
322 Цикл с условием — while ((n = next(n)) != NULL)
323   Если (n->value() == value)
324     Вызывает nasync_remove_node(n)
325     Выходит из ближайшего цикла или switch — break;
328 Вызывает set_reading(false)
```

<a id="sym-1877839"></a>

## async::async_list::nasync_remove_node

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncLinkedList.hpp, строка 338 · function

```
void async::async_list::nasync_remove_node(node * deleted_node)
```

AST · строки 338–396

```
340 Вызывает PLCR_COMPAT_LOCK_LOCK(&_write_lock)
342 Объявляет — node *item = _head;
343 Цикл с условием — while (item != NULL)
344   Если (item == deleted_node)
345     Выходит из ближайшего цикла или switch — break;
347   Записывает в item значение item->_next
351 Если (item == NULL)
352   Вызывает PLCR_COMPAT_LOCK_UNLOCK(&_write_lock)
353   Завершает вызов без значения
361 Если (item == _head)
362   Если (!_head.compare_exchange_strong(item, item->_next))
363     Вызывает PLCF_DEBUG("Failed to remove image list head despite holding lock")
365 Иначе
367   Если (!item->_prev->_next.compare_exchange_strong(item, item->_next))
368     Вызывает PLCF_DEBUG("Failed to remove image list item despite holding lock")
374 Если (item->_next != NULL)
376   Записывает в ((node *)item->_next)->_prev значение item->_prev
377 Иначе
379   Записывает в _tail значение item->_prev
385 Если (_refcount > 0)
386   Записывает в item->_prev значение NULL
387   Записывает в item->_next значение _free
389   Если (_free != NULL)
390     Записывает в _free->_prev значение item
391   Записывает в _free значение item
392 Иначе
393   Операция — delete item
395 Вызывает PLCR_COMPAT_LOCK_UNLOCK(&_write_lock)
```

<a id="sym-1877840"></a>

## async::async_list::set_reading

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncLinkedList.hpp, строка 405 · function

```
void async::async_list::set_reading(bool enable)
```

AST · строки 405–413

```
406 Если (enable)
408   Операция — _refcount++
409 Иначе
411   Операция — _refcount--
```

<a id="sym-1877841"></a>

## async::async_list::next

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncLinkedList.hpp, строка 422 · function

```
async_list<V>::node * async::async_list::next(node * current)
```

AST · строки 422–429

```
423 Вызывает PLCF_ASSERT(_refcount > 0)
425 Если (current != NULL)
426   Возвращает current->_next
428 Возвращает _head
```

<a id="sym-1877842"></a>

## async::async_list::free_list

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncLinkedList.hpp, строка 441 · function

```
void async::async_list::free_list(node * next)
```

AST · строки 441–450

```
442 Цикл с условием — while (next != NULL)
444   Объявляет — node *cur = next;
445   Записывает в next значение cur->_next
448   Операция — delete cur
```

<a id="sym-1877843"></a>

## plcrash_async_mobject_init

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncMObject.h, строка 72 · prototype

```
plcrash_error_t plcrash_async_mobject_init(plcrash_async_mobject_t * mobj,mach_port_t task,pl_vm_address_t task_addr,pl_vm_size_t length,bool require_full)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877844"></a>

## plcrash_async_mobject_base_address

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncMObject.h, строка 74 · prototype

```
pl_vm_address_t plcrash_async_mobject_base_address(plcrash_async_mobject_t * mobj)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877845"></a>

## plcrash_async_mobject_length

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncMObject.h, строка 75 · prototype

```
pl_vm_address_t plcrash_async_mobject_length(plcrash_async_mobject_t * mobj)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877846"></a>

## plcrash_async_mobject_task

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncMObject.h, строка 77 · prototype

```
task_t plcrash_async_mobject_task(plcrash_async_mobject_t * mobj)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877847"></a>

## plcrash_async_mobject_verify_local_pointer

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncMObject.h, строка 79 · prototype

```
bool plcrash_async_mobject_verify_local_pointer(plcrash_async_mobject_t * mobj,uintptr_t address,pl_vm_off_t offset,size_t length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877848"></a>

## plcrash_async_mobject_remap_address

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncMObject.h, строка 80 · prototype

```
void * plcrash_async_mobject_remap_address(plcrash_async_mobject_t * mobj,pl_vm_address_t address,pl_vm_off_t offset,size_t length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877849"></a>

## plcrash_async_mobject_read_uint8

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncMObject.h, строка 82 · prototype

```
plcrash_error_t plcrash_async_mobject_read_uint8(plcrash_async_mobject_t * mobj,pl_vm_address_t address,pl_vm_off_t offset,uint8_t * result)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877850"></a>

## plcrash_async_mobject_read_uint16

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncMObject.h, строка 83 · prototype

```
plcrash_error_t plcrash_async_mobject_read_uint16(plcrash_async_mobject_t * mobj,const plcrash_async_byteorder_t * byteorder,pl_vm_address_t address,pl_vm_off_t offset,uint16_t * result)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877851"></a>

## plcrash_async_mobject_read_uint32

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncMObject.h, строка 85 · prototype

```
plcrash_error_t plcrash_async_mobject_read_uint32(plcrash_async_mobject_t * mobj,const plcrash_async_byteorder_t * byteorder,pl_vm_address_t address,pl_vm_off_t offset,uint32_t * result)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877852"></a>

## plcrash_async_mobject_read_uint64

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncMObject.h, строка 87 · prototype

```
plcrash_error_t plcrash_async_mobject_read_uint64(plcrash_async_mobject_t * mobj,const plcrash_async_byteorder_t * byteorder,pl_vm_address_t address,pl_vm_off_t offset,uint64_t * result)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877853"></a>

## plcrash_async_mobject_free

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncMObject.h, строка 90 · prototype

```
void plcrash_async_mobject_free(plcrash_async_mobject_t * mobj)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877854"></a>

## plcrash_async_mach_exception_get_siginfo

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncMachExceptionInfo.h, строка 76 · prototype

```
PLCR_C_BEGIN_DECLS bool plcrash_async_mach_exception_get_siginfo(exception_type_t exception_type,mach_exception_data_t codes,mach_msg_type_number_t code_count,cpu_type_t cpu_type,siginfo_t * siginfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877855"></a>

## plcrash_nasync_macho_init

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncMachOImage.h, строка 192 · prototype

```
plcrash_error_t plcrash_nasync_macho_init(plcrash_async_macho_t * image,mach_port_t task,const char * name,pl_vm_address_t header)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877856"></a>

## plcrash_async_macho_byteorder

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncMachOImage.h, строка 194 · prototype

```
const plcrash_async_byteorder_t * plcrash_async_macho_byteorder(plcrash_async_macho_t * image)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877857"></a>

## plcrash_async_macho_header

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncMachOImage.h, строка 195 · prototype

```
const struct mach_header * plcrash_async_macho_header(plcrash_async_macho_t * image)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877858"></a>

## plcrash_async_macho_header_size

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncMachOImage.h, строка 196 · prototype

```
pl_vm_size_t plcrash_async_macho_header_size(plcrash_async_macho_t * image)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877859"></a>

## plcrash_async_macho_contains_address

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncMachOImage.h, строка 198 · prototype

```
bool plcrash_async_macho_contains_address(plcrash_async_macho_t * image,pl_vm_address_t address)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877860"></a>

## plcrash_async_macho_cpu_type

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncMachOImage.h, строка 200 · prototype

```
cpu_type_t plcrash_async_macho_cpu_type(plcrash_async_macho_t * image)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877861"></a>

## plcrash_async_macho_cpu_subtype

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncMachOImage.h, строка 201 · prototype

```
cpu_subtype_t plcrash_async_macho_cpu_subtype(plcrash_async_macho_t * image)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877862"></a>

## plcrash_async_macho_next_command

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncMachOImage.h, строка 203 · prototype

```
void * plcrash_async_macho_next_command(plcrash_async_macho_t * image,void * previous)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877863"></a>

## plcrash_async_macho_next_command_type

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncMachOImage.h, строка 204 · prototype

```
void * plcrash_async_macho_next_command_type(plcrash_async_macho_t * image,void * previous,uint32_t expectedCommand)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877864"></a>

## plcrash_async_macho_find_command

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncMachOImage.h, строка 205 · prototype

```
void * plcrash_async_macho_find_command(plcrash_async_macho_t * image,uint32_t cmd)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877865"></a>

## plcrash_async_macho_find_segment_cmd

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncMachOImage.h, строка 206 · prototype

```
void * plcrash_async_macho_find_segment_cmd(plcrash_async_macho_t * image,const char * segname)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877866"></a>

## plcrash_async_macho_map_segment

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncMachOImage.h, строка 208 · prototype

```
plcrash_error_t plcrash_async_macho_map_segment(plcrash_async_macho_t * image,const char * segname,pl_async_macho_mapped_segment_t * seg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877867"></a>

## plcrash_async_macho_map_section

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncMachOImage.h, строка 209 · prototype

```
plcrash_error_t plcrash_async_macho_map_section(plcrash_async_macho_t * image,const char * segname,const char * sectname,plcrash_async_mobject_t * mobj)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877868"></a>

## plcrash_async_macho_find_symbol_by_pc

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncMachOImage.h, строка 211 · prototype

```
plcrash_error_t plcrash_async_macho_find_symbol_by_pc(plcrash_async_macho_t * image,pl_vm_address_t pc,pl_async_macho_found_symbol_cb symbol_cb,void * context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877869"></a>

## plcrash_async_macho_find_symbol_by_name

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncMachOImage.h, строка 212 · prototype

```
plcrash_error_t plcrash_async_macho_find_symbol_by_name(plcrash_async_macho_t * image,const char * symbol,pl_vm_address_t * pc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877870"></a>

## plcrash_async_macho_symtab_reader_init

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncMachOImage.h, строка 214 · prototype

```
plcrash_error_t plcrash_async_macho_symtab_reader_init(plcrash_async_macho_symtab_reader_t * reader,plcrash_async_macho_t * image)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877871"></a>

## plcrash_async_macho_symtab_reader_read

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncMachOImage.h, строка 215 · prototype

```
plcrash_async_macho_symtab_entry_t plcrash_async_macho_symtab_reader_read(plcrash_async_macho_symtab_reader_t * reader,void * symtab,uint32_t index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877872"></a>

## plcrash_async_macho_symtab_reader_symbol_name

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncMachOImage.h, строка 216 · prototype

```
const char * plcrash_async_macho_symtab_reader_symbol_name(plcrash_async_macho_symtab_reader_t * reader,uint32_t n_strx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877873"></a>

## plcrash_async_macho_symtab_reader_free

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncMachOImage.h, строка 217 · prototype

```
void plcrash_async_macho_symtab_reader_free(plcrash_async_macho_symtab_reader_t * reader)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877874"></a>

## plcrash_async_macho_mapped_segment_free

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncMachOImage.h, строка 219 · prototype

```
void plcrash_async_macho_mapped_segment_free(pl_async_macho_mapped_segment_t * segment)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877875"></a>

## plcrash_nasync_macho_free

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncMachOImage.h, строка 221 · prototype

```
void plcrash_nasync_macho_free(plcrash_async_macho_t * image)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877876"></a>

## plcrash_async_macho_string_init

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncMachOString.h, строка 64 · prototype

```
plcrash_error_t plcrash_async_macho_string_init(plcrash_async_macho_string_t * string,plcrash_async_macho_t * image,pl_vm_address_t address)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877877"></a>

## plcrash_async_macho_string_get_length

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncMachOString.h, строка 66 · prototype

```
plcrash_error_t plcrash_async_macho_string_get_length(plcrash_async_macho_string_t * string,pl_vm_size_t * outLength)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877878"></a>

## plcrash_async_macho_string_get_pointer

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncMachOString.h, строка 68 · prototype

```
plcrash_error_t plcrash_async_macho_string_get_pointer(plcrash_async_macho_string_t * string,const char ** outPointer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877879"></a>

## plcrash_async_macho_string_free

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncMachOString.h, строка 70 · prototype

```
void plcrash_async_macho_string_free(plcrash_async_macho_string_t * string)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877880"></a>

## plcrash_async_objc_cache_init

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncObjCSection.h, строка 124 · prototype

```
plcrash_error_t plcrash_async_objc_cache_init(plcrash_async_objc_cache_t * context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877881"></a>

## plcrash_async_objc_cache_free

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncObjCSection.h, строка 125 · prototype

```
void plcrash_async_objc_cache_free(plcrash_async_objc_cache_t * context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877882"></a>

## plcrash_async_objc_find_method

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncObjCSection.h, строка 138 · prototype

```
plcrash_error_t plcrash_async_objc_find_method(plcrash_async_macho_t * image,plcrash_async_objc_cache_t * cache,pl_vm_address_t imp,plcrash_async_objc_found_method_cb callback,void * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877883"></a>

## plcrash_async_signal_signame

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncSignalInfo.h, строка 47 · prototype

```
const char * plcrash_async_signal_signame(int signal)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877884"></a>

## plcrash_async_signal_sigcode

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncSignalInfo.h, строка 48 · prototype

```
const char * plcrash_async_signal_sigcode(int signal,int si_code)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877885"></a>

## plcrash_async_symbol_cache_init

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncSymbolication.h, строка 95 · prototype

```
plcrash_error_t plcrash_async_symbol_cache_init(plcrash_async_symbol_cache_t * cache)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877886"></a>

## plcrash_async_symbol_cache_free

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncSymbolication.h, строка 96 · prototype

```
void plcrash_async_symbol_cache_free(plcrash_async_symbol_cache_t * cache)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877887"></a>

## plcrash_async_find_symbol

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncSymbolication.h, строка 109 · prototype

```
plcrash_error_t plcrash_async_find_symbol(plcrash_async_macho_t * image,plcrash_async_symbol_strategy_t strategy,plcrash_async_symbol_cache_t * cache,pl_vm_address_t pc,plcrash_async_found_symbol_cb callback,void * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877888"></a>

## plcrash_async_thread_state_init

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncThread.h, строка 166 · prototype

```
plcrash_error_t plcrash_async_thread_state_init(plcrash_async_thread_state_t * thread_state,cpu_type_t cpu_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877889"></a>

## plcrash_async_thread_state_mcontext_init

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncThread.h, строка 167 · prototype

```
void plcrash_async_thread_state_mcontext_init(plcrash_async_thread_state_t * thread_state,pl_mcontext_t * mctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877890"></a>

## plcrash_async_thread_state_mach_thread_init

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncThread.h, строка 168 · prototype

```
plcrash_error_t plcrash_async_thread_state_mach_thread_init(plcrash_async_thread_state_t * thread_state,thread_t thread)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877891"></a>

## plcrash_async_thread_state_current

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncThread.h, строка 187 · prototype

```
plcrash_error_t plcrash_async_thread_state_current(plcrash_async_thread_state_current_callback callback,void * context)
```

Комментарий исходника

```
Fetch the calling thread's state and pass it to the given @a callback.

@param callback Function to be called with the calling thread's state.
@param context Context value to be passed to @a callback.

@note This is implemented with an assembly trampoline that fetches the current thread state to be passed to the @a callback. Solutions such
as getcontext() are not viable here, as returning from getcontext() mutates the state of the stack.
```

<a id="sym-1877892"></a>

## plcrash_async_thread_state_copy

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncThread.h, строка 189 · prototype

```
void plcrash_async_thread_state_copy(plcrash_async_thread_state_t * dest,const plcrash_async_thread_state_t * src)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877893"></a>

## plcrash_async_thread_state_get_stack_direction

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncThread.h, строка 191 · prototype

```
plcrash_async_thread_stack_direction_t plcrash_async_thread_state_get_stack_direction(const plcrash_async_thread_state_t * thread_state)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877894"></a>

## plcrash_async_thread_state_get_greg_size

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncThread.h, строка 192 · prototype

```
size_t plcrash_async_thread_state_get_greg_size(const plcrash_async_thread_state_t * thread_state)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877895"></a>

## plcrash_async_thread_state_has_reg

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncThread.h, строка 194 · prototype

```
bool plcrash_async_thread_state_has_reg(const plcrash_async_thread_state_t * thread_state,plcrash_regnum_t regnum)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877896"></a>

## plcrash_async_thread_state_clear_reg

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncThread.h, строка 195 · prototype

```
void plcrash_async_thread_state_clear_reg(plcrash_async_thread_state_t * thread_state,plcrash_regnum_t regnum)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877897"></a>

## plcrash_async_thread_state_clear_all_regs

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncThread.h, строка 196 · prototype

```
void plcrash_async_thread_state_clear_all_regs(plcrash_async_thread_state_t * thread_state)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877898"></a>

## plcrash_async_thread_state_get_reg_name

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncThread.h, строка 203 · prototype

```
char const * plcrash_async_thread_state_get_reg_name(const plcrash_async_thread_state_t * thread_state,plcrash_regnum_t regnum)
```

Комментарий исходника

```
Get a register's name.
```

<a id="sym-1877899"></a>

## plcrash_async_thread_state_get_reg_count

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncThread.h, строка 210 · prototype

```
size_t plcrash_async_thread_state_get_reg_count(const plcrash_async_thread_state_t * thread_state)
```

Комментарий исходника

```
Get the total number of registers supported by @a thread_state.

@param thread_state The target thread state.
```

<a id="sym-1877900"></a>

## plcrash_async_thread_state_get_reg

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncThread.h, строка 215 · prototype

```
plcrash_greg_t plcrash_async_thread_state_get_reg(const plcrash_async_thread_state_t * thread_state,plcrash_regnum_t regnum)
```

Комментарий исходника

```
Get a register value.
```

<a id="sym-1877901"></a>

## plcrash_async_thread_state_set_reg

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncThread.h, строка 220 · prototype

```
void plcrash_async_thread_state_set_reg(plcrash_async_thread_state_t * thread_state,plcrash_regnum_t regnum,plcrash_greg_t reg)
```

Комментарий исходника

```
Set a register value.
```

<a id="sym-1877902"></a>

## plcrash_async_thread_state_clear_volatile_regs

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncThread.h, строка 227 · prototype

```
void plcrash_async_thread_state_clear_volatile_regs(plcrash_async_thread_state_t * thread_state)
```

Комментарий исходника

```
Clear all non-callee saved volatile registers in @a thread_state. The exact registers preserved depend on the target ABI.

@param thread_state The thread state to clear.
```

<a id="sym-1877903"></a>

## plcrash_async_thread_state_map_reg_to_dwarf

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncThread.h, строка 241 · prototype

```
bool plcrash_async_thread_state_map_reg_to_dwarf(plcrash_async_thread_state_t * thread_state,plcrash_regnum_t regnum,uint64_t * dwarf_reg)
```

Комментарий исходника

```
Map a plcrash_regnum_t to its corresponding DWARF register value. Returns true if a mapping is available
for @a regnum, or false if no DWARF register value is available for @a regnum.

@warning This API may require changes in the future to support specifying the register mapping type; eg, DWARF debug_frame
vs eh_frame, or similar.


@param thread_state The thread state to be used for performing the mapping.
@param regnum The register number to be mapped.
@param[out] dwarf_reg The mapped DWARF register value.
```

<a id="sym-1877904"></a>

## plcrash_async_thread_state_map_dwarf_to_reg

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncThread.h, строка 254 · prototype

```
bool plcrash_async_thread_state_map_dwarf_to_reg(const plcrash_async_thread_state_t * thread_state,uint64_t dwarf_reg,plcrash_regnum_t * regnum)
```

Комментарий исходника

```
Map a DWARF register number to its plcrash_regnum_t representation. Returns true if a mapping is available
for @a dwarf_reg, or false if the mapping for @a dwarf_reg is unknown.

@warning This API may require changes in the future to support specifying the register mapping type; eg, DWARF debug_frame
vs eh_frame, or similar.

@param thread_state The thread state to be used for performing the mapping.
@param dwarf_reg The DWARF register number to be mapped.
@param[out] regnum The mapped register number.
```

<a id="sym-1877905"></a>

## plcrash_async_thread_state_current_stub

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashAsyncThread_current_defs.h, строка 63 · prototype

```
plcrash_error_t plcrash_async_thread_state_current_stub(plcrash_async_thread_state_current_callback callback,void * context,pl_mcontext_t * mctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877906"></a>

## plframe_cursor_read_compact_unwind

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashFrameCompactUnwind.h, строка 40 · prototype

```
plframe_error_t plframe_cursor_read_compact_unwind(task_t task,plcrash_async_image_list_t * image_list,const plframe_stackframe_t * current_frame,const plframe_stackframe_t * previous_frame,plframe_stackframe_t * next_frame)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877907"></a>

## plframe_cursor_read_dwarf_unwind

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashFrameDWARFUnwind.h, строка 40 · prototype

```
plframe_error_t plframe_cursor_read_dwarf_unwind(task_t task,plcrash_async_image_list_t * image_list,const plframe_stackframe_t * current_frame,const plframe_stackframe_t * previous_frame,plframe_stackframe_t * next_frame)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877908"></a>

## plframe_cursor_read_frame_ptr

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashFrameStackUnwind.h, строка 38 · prototype

```
plframe_error_t plframe_cursor_read_frame_ptr(task_t task,plcrash_async_image_list_t * image_list,const plframe_stackframe_t * current_frame,const plframe_stackframe_t * previous_frame,plframe_stackframe_t * next_frame)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877909"></a>

## plframe_strerror

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashFrameWalker.h, строка 163 · prototype

```
const char * plframe_strerror(plframe_error_t error)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877910"></a>

## plframe_cursor_init

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashFrameWalker.h, строка 165 · prototype

```
plframe_error_t plframe_cursor_init(plframe_cursor_t * cursor,task_t task,plcrash_async_thread_state_t * thread_state,plcrash_async_image_list_t * image_list)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877911"></a>

## plframe_cursor_thread_init

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashFrameWalker.h, строка 166 · prototype

```
plframe_error_t plframe_cursor_thread_init(plframe_cursor_t * cursor,task_t task,thread_t thread,plcrash_async_image_list_t * image_list)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877912"></a>

## plframe_cursor_get_regname

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashFrameWalker.h, строка 168 · prototype

```
char const * plframe_cursor_get_regname(plframe_cursor_t * cursor,plcrash_regnum_t regnum)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877913"></a>

## plframe_cursor_get_regcount

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashFrameWalker.h, строка 169 · prototype

```
size_t plframe_cursor_get_regcount(plframe_cursor_t * cursor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877914"></a>

## plframe_cursor_get_reg

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashFrameWalker.h, строка 170 · prototype

```
plframe_error_t plframe_cursor_get_reg(plframe_cursor_t * cursor,plcrash_regnum_t regnum,plcrash_greg_t * reg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877915"></a>

## plframe_cursor_next

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashFrameWalker.h, строка 172 · prototype

```
plframe_error_t plframe_cursor_next(plframe_cursor_t * cursor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877916"></a>

## plframe_cursor_next_with_readers

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashFrameWalker.h, строка 173 · prototype

```
plframe_error_t plframe_cursor_next_with_readers(plframe_cursor_t * cursor,plframe_cursor_frame_reader_t * readers[],size_t reader_count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877917"></a>

## plframe_cursor_free

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashFrameWalker.h, строка 175 · prototype

```
void plframe_cursor_free(plframe_cursor_t * cursor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877918"></a>

## plcrash_log_writer_init

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashLogWriter.h, строка 220 · prototype

```
plcrash_error_t plcrash_log_writer_init(plcrash_log_writer_t * writer,NSString * app_identifier,NSString * app_version,NSString * app_marketing_version,plcrash_async_symbol_strategy_t symbol_strategy,BOOL user_requested)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877919"></a>

## plcrash_log_writer_set_exception

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashLogWriter.h, строка 226 · prototype

```
void plcrash_log_writer_set_exception(plcrash_log_writer_t * writer,NSException * exception)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877920"></a>

## plcrash_log_writer_set_custom_data

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashLogWriter.h, строка 228 · prototype

```
void plcrash_log_writer_set_custom_data(plcrash_log_writer_t * writer,NSData * custom_data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877921"></a>

## plcrash_log_writer_write

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashLogWriter.h, строка 230 · prototype

```
plcrash_error_t plcrash_log_writer_write(plcrash_log_writer_t * writer,thread_t crashed_thread,plcrash_async_image_list_t * image_list,plcrash_async_file_t * file,plcrash_log_signal_info_t * siginfo,plcrash_async_thread_state_t * current_state)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877922"></a>

## plcrash_log_writer_close

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashLogWriter.h, строка 237 · prototype

```
plcrash_error_t plcrash_log_writer_close(plcrash_log_writer_t * writer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877923"></a>

## plcrash_log_writer_free

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashLogWriter.h, строка 238 · prototype

```
void plcrash_log_writer_free(plcrash_log_writer_t * writer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877924"></a>

## plcrash_writer_pack

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashLogWriterEncoding.h, строка 52 · prototype

```
size_t plcrash_writer_pack(plcrash_async_file_t * file,uint32_t field_id,PLProtobufCType field_type,const void * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877925"></a>

## PLCrashMachExceptionForward

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashMachExceptionServer.h, строка 82 · prototype

```
kern_return_t PLCrashMachExceptionForward(task_t task,thread_t thread,exception_type_t exception_type,mach_exception_data_t code,mach_msg_type_number_t code_count,plcrash_mach_exception_port_set_t * port_state)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877926"></a>

## plcrash__crash_report__processor__init

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashReport.pb-c.h, строка 589 · prototype

```
void plcrash__crash_report__processor__init(Plcrash__CrashReport__Processor * message)
```

Комментарий исходника

```
Plcrash__CrashReport__Processor methods
```

<a id="sym-1877927"></a>

## plcrash__crash_report__system_info__init

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashReport.pb-c.h, строка 592 · prototype

```
void plcrash__crash_report__system_info__init(Plcrash__CrashReport__SystemInfo * message)
```

Комментарий исходника

```
Plcrash__CrashReport__SystemInfo methods
```

<a id="sym-1877928"></a>

## plcrash__crash_report__application_info__init

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashReport.pb-c.h, строка 595 · prototype

```
void plcrash__crash_report__application_info__init(Plcrash__CrashReport__ApplicationInfo * message)
```

Комментарий исходника

```
Plcrash__CrashReport__ApplicationInfo methods
```

<a id="sym-1877929"></a>

## plcrash__crash_report__symbol__init

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashReport.pb-c.h, строка 598 · prototype

```
void plcrash__crash_report__symbol__init(Plcrash__CrashReport__Symbol * message)
```

Комментарий исходника

```
Plcrash__CrashReport__Symbol methods
```

<a id="sym-1877930"></a>

## plcrash__crash_report__thread__stack_frame__init

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashReport.pb-c.h, строка 601 · prototype

```
void plcrash__crash_report__thread__stack_frame__init(Plcrash__CrashReport__Thread__StackFrame * message)
```

Комментарий исходника

```
Plcrash__CrashReport__Thread__StackFrame methods
```

<a id="sym-1877931"></a>

## plcrash__crash_report__thread__register_value__init

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashReport.pb-c.h, строка 604 · prototype

```
void plcrash__crash_report__thread__register_value__init(Plcrash__CrashReport__Thread__RegisterValue * message)
```

Комментарий исходника

```
Plcrash__CrashReport__Thread__RegisterValue methods
```

<a id="sym-1877932"></a>

## plcrash__crash_report__thread__init

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashReport.pb-c.h, строка 607 · prototype

```
void plcrash__crash_report__thread__init(Plcrash__CrashReport__Thread * message)
```

Комментарий исходника

```
Plcrash__CrashReport__Thread methods
```

<a id="sym-1877933"></a>

## plcrash__crash_report__binary_image__init

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashReport.pb-c.h, строка 610 · prototype

```
void plcrash__crash_report__binary_image__init(Plcrash__CrashReport__BinaryImage * message)
```

Комментарий исходника

```
Plcrash__CrashReport__BinaryImage methods
```

<a id="sym-1877934"></a>

## plcrash__crash_report__exception__init

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashReport.pb-c.h, строка 613 · prototype

```
void plcrash__crash_report__exception__init(Plcrash__CrashReport__Exception * message)
```

Комментарий исходника

```
Plcrash__CrashReport__Exception methods
```

<a id="sym-1877935"></a>

## plcrash__crash_report__signal__mach_exception__init

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashReport.pb-c.h, строка 616 · prototype

```
void plcrash__crash_report__signal__mach_exception__init(Plcrash__CrashReport__Signal__MachException * message)
```

Комментарий исходника

```
Plcrash__CrashReport__Signal__MachException methods
```

<a id="sym-1877936"></a>

## plcrash__crash_report__signal__init

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashReport.pb-c.h, строка 619 · prototype

```
void plcrash__crash_report__signal__init(Plcrash__CrashReport__Signal * message)
```

Комментарий исходника

```
Plcrash__CrashReport__Signal methods
```

<a id="sym-1877937"></a>

## plcrash__crash_report__process_info__init

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashReport.pb-c.h, строка 622 · prototype

```
void plcrash__crash_report__process_info__init(Plcrash__CrashReport__ProcessInfo * message)
```

Комментарий исходника

```
Plcrash__CrashReport__ProcessInfo methods
```

<a id="sym-1877938"></a>

## plcrash__crash_report__machine_info__init

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashReport.pb-c.h, строка 625 · prototype

```
void plcrash__crash_report__machine_info__init(Plcrash__CrashReport__MachineInfo * message)
```

Комментарий исходника

```
Plcrash__CrashReport__MachineInfo methods
```

<a id="sym-1877939"></a>

## plcrash__crash_report__report_info__init

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashReport.pb-c.h, строка 628 · prototype

```
void plcrash__crash_report__report_info__init(Plcrash__CrashReport__ReportInfo * message)
```

Комментарий исходника

```
Plcrash__CrashReport__ReportInfo methods
```

<a id="sym-1877940"></a>

## plcrash__crash_report__init

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashReport.pb-c.h, строка 631 · prototype

```
void plcrash__crash_report__init(Plcrash__CrashReport * message)
```

Комментарий исходника

```
Plcrash__CrashReport methods
```

<a id="sym-1877941"></a>

## plcrash__crash_report__get_packed_size

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashReport.pb-c.h, строка 633 · prototype

```
size_t plcrash__crash_report__get_packed_size(const Plcrash__CrashReport * message)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877942"></a>

## plcrash__crash_report__pack

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashReport.pb-c.h, строка 635 · prototype

```
size_t plcrash__crash_report__pack(const Plcrash__CrashReport * message,uint8_t * out)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877943"></a>

## plcrash__crash_report__pack_to_buffer

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashReport.pb-c.h, строка 638 · prototype

```
size_t plcrash__crash_report__pack_to_buffer(const Plcrash__CrashReport * message,ProtobufCBuffer * buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877944"></a>

## plcrash__crash_report__unpack

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashReport.pb-c.h, строка 642 · prototype

```
Plcrash__CrashReport * plcrash__crash_report__unpack(ProtobufCAllocator * allocator,size_t len,const uint8_t * data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877945"></a>

## plcrash__crash_report__free_unpacked

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashReport.pb-c.h, строка 646 · prototype

```
void plcrash__crash_report__free_unpacked(Plcrash__CrashReport * message,ProtobufCAllocator * allocator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877946"></a>

## PLCR_EXTERNAL_DEPRECATED_NOWARN_PUSH

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashReportSystemInfo.h, строка 111 · prototype

```
PLCR_EXTERNAL_DEPRECATED_NOWARN_PUSH()
```

[Одноимённые определения макроса](macros.md#macro-1642)

<a id="sym-1877947"></a>

## PLCR_EXTERNAL_DEPRECATED_NOWARN_PUSH

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashReportSystemInfo.h, строка 113 · prototype

```
PLCR_EXTERNAL_DEPRECATED_NOWARN_PUSH()
```

[Одноимённые определения макроса](macros.md#macro-1642)

<a id="sym-1877948"></a>

## plcrash_populate_error

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashReporterNSError.h, строка 40 · prototype

```
PLCR_EXPORT void plcrash_populate_error(NSError ** error,PLCrashReporterError code,NSString * description,NSError * cause)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877949"></a>

## plcrash_populate_mach_error

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashReporterNSError.h, строка 41 · prototype

```
PLCR_EXPORT void plcrash_populate_mach_error(NSError ** error,kern_return_t kr,NSString * description)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877950"></a>

## plcrash_populate_posix_error

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashReporterNSError.h, строка 42 · prototype

```
PLCR_EXPORT void plcrash_populate_posix_error(NSError ** error,int errnoVal,NSString * description)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877951"></a>

## plcrash_signal_handler

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashSignalHandler.h, строка 51 · prototype

```
void plcrash_signal_handler(int signo,siginfo_t * info,void * uapVoid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877952"></a>

## PLCrashSignalHandlerForward

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashSignalHandler.h, строка 53 · prototype

```
bool PLCrashSignalHandlerForward(PLCrashSignalHandlerCallback * next,int signal,siginfo_t * info,ucontext_t * uap)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877953"></a>

## plcrash_sysctl_string

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashSysctl.h, строка 49 · prototype

```
char * plcrash_sysctl_string(const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877954"></a>

## plcrash_sysctl_int

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashSysctl.h, строка 50 · prototype

```
bool plcrash_sysctl_int(const char * name,int * result)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877955"></a>

## plcrash_sysctl_valid_utf8_bytes_max

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashSysctl.h, строка 52 · prototype

```
size_t plcrash_sysctl_valid_utf8_bytes_max(const unsigned char * s,size_t maxlen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877956"></a>

## plcrash_sysctl_valid_utf8_bytes

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/PLCrashSysctl.h, строка 53 · prototype

```
size_t plcrash_sysctl_valid_utf8_bytes(const unsigned char * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877957"></a>

## async::dwarf_opstream::init

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/dwarf_opstream.hpp, строка 77 · prototype

```
plcrash_error_t async::dwarf_opstream::init(plcrash_async_mobject_t * mobj,const plcrash_async_byteorder_t * byteorder,pl_vm_address_t address,pl_vm_off_t offset,pl_vm_size_t length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877958"></a>

## async::dwarf_opstream::read_intU

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/dwarf_opstream.hpp, строка 83 · prototype

```
bool async::dwarf_opstream::read_intU(V * result)
```

[Разбор связанной реализации](symbols-1878.md#sym-1877965)

<a id="sym-1877959"></a>

## async::dwarf_opstream::read_uintmax64

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/dwarf_opstream.hpp, строка 84 · prototype

```
bool async::dwarf_opstream::read_uintmax64(uint8_t data_size,uint64_t * result)
```

[Разбор связанной реализации](symbols-1878.md#sym-1877966)

<a id="sym-1877960"></a>

## async::dwarf_opstream::read_uleb128

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/dwarf_opstream.hpp, строка 85 · prototype

```
bool async::dwarf_opstream::read_uleb128(uint64_t * result)
```

[Разбор связанной реализации](symbols-1878.md#sym-1877967)

<a id="sym-1877961"></a>

## async::dwarf_opstream::read_sleb128

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/dwarf_opstream.hpp, строка 86 · prototype

```
bool async::dwarf_opstream::read_sleb128(int64_t * result)
```

[Разбор связанной реализации](symbols-1878.md#sym-1877968)

<a id="sym-1877962"></a>

## async::dwarf_opstream::read_gnueh_ptr

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/dwarf_opstream.hpp, строка 87 · prototype

```
bool async::dwarf_opstream::read_gnueh_ptr(gnu_ehptr_reader<machine_ptr> * reader,DW_EH_PE_t encoding,machine_ptr * result)
```

[Разбор связанной реализации](symbols-1878.md#sym-1877969)

<a id="sym-1877963"></a>

## async::dwarf_opstream::skip

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/dwarf_opstream.hpp, строка 88 · prototype

```
bool async::dwarf_opstream::skip(pl_vm_off_t offset)
```

[Разбор связанной реализации](symbols-1878.md#sym-1877970)

<a id="sym-1877964"></a>

## async::dwarf_opstream::get_position

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/dwarf_opstream.hpp, строка 89 · prototype

```
uintptr_t async::dwarf_opstream::get_position(void)
```

[Разбор связанной реализации](symbols-1878.md#sym-1877971)

<a id="sym-1877965"></a>

## async::dwarf_opstream::read_intU

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/dwarf_opstream.hpp, строка 103 · function

```
bool async::dwarf_opstream::read_intU(V * result)
```

AST · строки 103–129

```
104 Если (_p < _instr)
105   Возвращает false
107 Если ((uint8_t *)_instr_max - (uint8_t *)_p < sizeof(V))
108   Возвращает false
111 Записывает в *result значение *((V *)_p)
113 Выбор ветви — switch (sizeof(V))
114   Ветка 2
115     Записывает в *result значение _byteorder->swap16(*result)
116     Выходит из ближайшего цикла или switch — break;
117   Ветка 4
118     Записывает в *result значение _byteorder->swap32(*result)
119     Выходит из ближайшего цикла или switch — break;
120   Ветка 8
121     Записывает в *result значение _byteorder->swap64(*result)
122     Выходит из ближайшего цикла или switch — break;
123   Ветка default
124     Выходит из ближайшего цикла или switch — break;
127 Записывает в _p значение ((uint8_t *)_p) + sizeof(V)
128 Возвращает true
```

<a id="sym-1877966"></a>

## async::dwarf_opstream::read_uintmax64

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/dwarf_opstream.hpp, строка 142 · function

```
bool async::dwarf_opstream::read_uintmax64(uint8_t data_size,uint64_t * result)
```

AST с фрагментами · строки 142–158

```
143 Объявляет — pl_vm_off_t offset = ((uint8_t *)_p - (uint8_t *)_instr);
144 Объявляет — PLCF_UNUSED_IN_RELEASE plcrash_error_t err;
146 Если ((err = plcrash_async_dwarf_read_uintmax64(_mobj, _byteorder, _start, offset, data_size, result)) != PLCRASH_ESUCCESS)
147   Вызывает PLCF_DEBUG("Read of integer value failed with %u", err)
148   Возвращает false
152 Если (!skip(data_size))
153   Вызывает PLCF_DEBUG("Integer value extends past end of opstream")
154   Возвращает false
157 Возвращает true
```

<a id="sym-1877967"></a>

## async::dwarf_opstream::read_uleb128

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/dwarf_opstream.hpp, строка 168 · function

```
bool async::dwarf_opstream::read_uleb128(uint64_t * result)
```

AST с фрагментами · строки 168–184

```
169 Объявляет — PLCF_UNUSED_IN_RELEASE plcrash_error_t err;
170 Объявляет — pl_vm_off_t offset = ((uint8_t *)_p - (uint8_t *)_instr);
171 Объявляет — pl_vm_size_t lebsize;
173 Если ((err = plcrash_async_dwarf_read_uleb128(_mobj, _start, offset, result, &lebsize)) != PLCRASH_ESUCCESS)
174   Вызывает PLCF_DEBUG("Read of ULEB128 value failed with %u", err)
175   Возвращает false
179 Если (!skip(lebsize))
180   Вызывает PLCF_DEBUG("ULEB128 value extends past end of opstream")
181   Возвращает false
183 Возвращает true
```

<a id="sym-1877968"></a>

## async::dwarf_opstream::read_sleb128

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/dwarf_opstream.hpp, строка 194 · function

```
bool async::dwarf_opstream::read_sleb128(int64_t * result)
```

AST с фрагментами · строки 194–210

```
195 Объявляет — PLCF_UNUSED_IN_RELEASE plcrash_error_t err;
196 Объявляет — pl_vm_off_t offset = ((uint8_t *)_p - (uint8_t *)_instr);
197 Объявляет — pl_vm_size_t lebsize;
199 Если ((err = plcrash_async_dwarf_read_sleb128(_mobj, _start, offset, result, &lebsize)) != PLCRASH_ESUCCESS)
200   Вызывает PLCF_DEBUG("Read of ULEB128 value failed with %u", err)
201   Возвращает false
205 Если (!skip(lebsize))
206   Вызывает PLCF_DEBUG("SLEB128 value extends past end of opstream")
207   Возвращает false
209 Возвращает true
```

<a id="sym-1877969"></a>

## async::dwarf_opstream::read_gnueh_ptr

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/dwarf_opstream.hpp, строка 223 · function

```
bool async::dwarf_opstream::read_gnueh_ptr(gnu_ehptr_reader<machine_ptr> * reader,DW_EH_PE_t encoding,machine_ptr * result)
```

AST · строки 223–257

```
225 Объявляет — pl_vm_off_t offset = ((uint8_t *)_p - (uint8_t *)_instr);
226 Объявляет — plcrash_error_t err;
227 Объявляет — size_t size;
231 Если ((err = reader->read(_mobj, _start, offset, encoding, result, &size)) != PLCRASH_ESUCCESS)
232   Вызывает PLCF_DEBUG("Read of GNU EH pointer value failed with %u", err)
233   Возвращает false
241 Вызывает PLCR_PRAGMA_CLANG("clang diagnostic push")
242 Вызывает PLCR_PRAGMA_CLANG("clang diagnostic ignored \"-Wunknown-pragmas\"")
243 Вызывает PLCR_PRAGMA_CLANG("clang diagnostic ignored \"-Wtautological-constant-out-of-range-compare\"")
244 Если (size > PL_VM_OFF_MAX)
245   Вызывает PLCF_DEBUG("GNU EH pointer size exceeds our maximum supported offset size")
246   Возвращает false
248 Вызывает PLCR_PRAGMA_CLANG("clang diagnostic pop")
251 Если (!skip(size))
252   Вызывает PLCF_DEBUG("GNU EH pointer value extends past end of opstream")
253   Возвращает false
256 Возвращает true
```

<a id="sym-1877970"></a>

## async::dwarf_opstream::skip

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/dwarf_opstream.hpp, строка 263 · function

```
bool async::dwarf_opstream::skip(pl_vm_off_t offset)
```

AST · строки 263–270

```
264 Объявляет — void *p = ((uint8_t *)_p) + offset;
265 Если (p < _instr || p > _instr_max)
266   Возвращает false
268 Записывает в _p значение p
269 Возвращает true
```

<a id="sym-1877971"></a>

## async::dwarf_opstream::get_position

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/dwarf_opstream.hpp, строка 276 · function

```
uintptr_t async::dwarf_opstream::get_position(void)
```

AST · строки 276–278

```
277 Возвращает ((uintptr_t)_p) - ((uintptr_t) _instr)
```

<a id="sym-1877972"></a>

## async::dwarf_stack::push

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/dwarf_stack.hpp, строка 56 · prototype

```
bool async::dwarf_stack::push(T value)
```

[Разбор связанной реализации](symbols-1878.md#sym-1877980)

<a id="sym-1877973"></a>

## async::dwarf_stack::peek

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/dwarf_stack.hpp, строка 57 · prototype

```
bool async::dwarf_stack::peek(T * value)
```

[Разбор связанной реализации](symbols-1878.md#sym-1877982)

<a id="sym-1877974"></a>

## async::dwarf_stack::pop

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/dwarf_stack.hpp, строка 58 · prototype

```
bool async::dwarf_stack::pop(T * value)
```

[Разбор связанной реализации](symbols-1878.md#sym-1877981)

<a id="sym-1877975"></a>

## async::dwarf_stack::pick

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/dwarf_stack.hpp, строка 59 · prototype

```
bool async::dwarf_stack::pick(size_t index)
```

[Разбор связанной реализации](symbols-1878.md#sym-1877985)

<a id="sym-1877976"></a>

## async::dwarf_stack::drop

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/dwarf_stack.hpp, строка 60 · prototype

```
bool async::dwarf_stack::drop(void)
```

[Разбор связанной реализации](symbols-1878.md#sym-1877983)

<a id="sym-1877977"></a>

## async::dwarf_stack::dup

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/dwarf_stack.hpp, строка 62 · prototype

```
bool async::dwarf_stack::dup(void)
```

[Разбор связанной реализации](symbols-1878.md#sym-1877984)

<a id="sym-1877978"></a>

## async::dwarf_stack::swap

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/dwarf_stack.hpp, строка 63 · prototype

```
bool async::dwarf_stack::swap(void)
```

[Разбор связанной реализации](symbols-1878.md#sym-1877986)

<a id="sym-1877979"></a>

## async::dwarf_stack::rotate

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/dwarf_stack.hpp, строка 64 · prototype

```
bool async::dwarf_stack::rotate(void)
```

[Разбор связанной реализации](symbols-1878.md#sym-1877987)

<a id="sym-1877980"></a>

## async::dwarf_stack::push

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/dwarf_stack.hpp, строка 73 · function

```
bool async::dwarf_stack::push(T value)
```

AST · строки 73–82

```
75 Если (sp == &mem[S])
76   Возвращает false
78 Записывает в *sp значение value
79 Операция — sp++
81 Возвращает true
```

<a id="sym-1877981"></a>

## async::dwarf_stack::pop

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/dwarf_stack.hpp, строка 90 · function

```
bool async::dwarf_stack::pop(T * value)
```

AST · строки 90–98

```
92 Если (sp == mem)
93   Возвращает false
95 Операция — sp--
96 Записывает в *value значение *sp
97 Возвращает true
```

<a id="sym-1877982"></a>

## async::dwarf_stack::peek

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/dwarf_stack.hpp, строка 106 · function

```
bool async::dwarf_stack::peek(T * value)
```

AST · строки 106–113

```
108 Если (sp == mem)
109   Возвращает false
111 Записывает в *value значение *(sp-1)
112 Возвращает true
```

<a id="sym-1877983"></a>

## async::dwarf_stack::drop

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/dwarf_stack.hpp, строка 120 · function

```
bool async::dwarf_stack::drop(void)
```

AST · строки 120–127

```
122 Если (sp == mem)
123   Возвращает false
125 Операция — sp--
126 Возвращает true
```

<a id="sym-1877984"></a>

## async::dwarf_stack::dup

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/dwarf_stack.hpp, строка 134 · function

```
bool async::dwarf_stack::dup(void)
```

AST · строки 134–145

```
136 Если (sp == &mem[S])
137   Возвращает false
140 Объявляет — T val;
141 Если (!peek(&val))
142   Возвращает false
144 Возвращает push(val)
```

<a id="sym-1877985"></a>

## async::dwarf_stack::pick

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/dwarf_stack.hpp, строка 154 · function

```
bool async::dwarf_stack::pick(size_t index)
```

AST · строки 154–161

```
156 Если (sp - mem <= index)
157   Возвращает false
159 Вызывает push(*(sp-1-index))
160 Возвращает true
```

<a id="sym-1877986"></a>

## async::dwarf_stack::swap

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/dwarf_stack.hpp, строка 169 · function

```
bool async::dwarf_stack::swap(void)
```

AST · строки 169–188

```
170 Объявляет — T v1;
171 Объявляет — T v2;
174 Если (!pop(&v1))
175   Возвращает false
177 Если (!pop(&v2))
178   Возвращает false
181 Если (!push(v1))
182   Возвращает false
184 Если (!push(v2))
185   Возвращает false
187 Возвращает true
```

<a id="sym-1877987"></a>

## async::dwarf_stack::rotate

Source/ThirdParty/PLCrashReporter/PLCrashReporter-1.12.0/Source/dwarf_stack.hpp, строка 198 · function

```
bool async::dwarf_stack::rotate(void)
```

AST · строки 198–224

```
199 Объявляет — T v1;
200 Объявляет — T v2;
201 Объявляет — T v3;
204 Если (!pop(&v1))
205   Возвращает false
207 Если (!pop(&v2))
208   Возвращает false
210 Если (!pop(&v3))
211   Возвращает false
214 Если (!push(v1))
215   Возвращает false
217 Если (!push(v3))
218   Возвращает false
220 Если (!push(v2))
221   Возвращает false
223 Возвращает true
```

<a id="sym-1877988"></a>

## Base64::Decode

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/base64.h, строка 16 · prototype

```
int Base64::Decode(StrPtr & in,StrBuf & out)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877989"></a>

## Base64::Encode

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/base64.h, строка 17 · prototype

```
void Base64::Encode(StrPtr & in,StrBuf & out)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877990"></a>

## CharSetCvt::FindCvt

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/charcvt.h, строка 24 · prototype

```
CharSetCvt * CharSetCvt::FindCvt(CharSet from,CharSet to)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877991"></a>

## CharSetCvt::FindCachedCvt

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/charcvt.h, строка 28 · prototype

```
CharSetCvt * CharSetCvt::FindCachedCvt(CharSetCvtCache * gCharSetCvtCache,CharSet from,CharSet to)
```

Комментарий исходника

```
do not delete  CharSetCvt* returned by FindCachedCvt.
They are kept in a cache
```

<a id="sym-1877992"></a>

## CharSetCvt::~CharSetCvt

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/charcvt.h, строка 31 · prototype

```
CharSetCvt::~CharSetCvt()
```

Реализация для этой записи пока не установлена.

<a id="sym-1877993"></a>

## CharSetCvt::Clone

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/charcvt.h, строка 34 · prototype

```
CharSetCvt * CharSetCvt::Clone()
```

Комментарий исходника

```
If you call reverse or clone you must delete the charset
```

<a id="sym-1877994"></a>

## CharSetCvt::ReverseCvt

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/charcvt.h, строка 36 · prototype

```
CharSetCvt * CharSetCvt::ReverseCvt()
```

Реализация для этой записи пока не установлена.

<a id="sym-1877995"></a>

## CharSetCvt::Cvt

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/charcvt.h, строка 38 · prototype

```
int CharSetCvt::Cvt(const char ** sourcestart,const char * sourceend,char ** targetstart,char * targetend)
```

Реализация для этой записи пока не установлена.

<a id="sym-1877996"></a>

## CharSetCvt::LastErr

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/charcvt.h, строка 41 · prototype

```
int CharSetCvt::LastErr()
```

Реализация для этой записи пока не установлена.

<a id="sym-1877997"></a>

## CharSetCvt::ResetErr

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/charcvt.h, строка 43 · prototype

```
void CharSetCvt::ResetErr()
```

Реализация для этой записи пока не установлена.

<a id="sym-1877998"></a>

## CharSetCvt::CvtBuffer

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/charcvt.h, строка 46 · prototype

```
char * CharSetCvt::CvtBuffer(const char *,int len,int * retlen=0)
```

Комментарий исходника

```
convert buffer into an allocated buffer, caller must free result
```

<a id="sym-1877999"></a>

## CharSetCvt::FastCvt

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/charcvt.h, строка 50 · prototype

```
const char * CharSetCvt::FastCvt(const char *,int len,int * retlen=0)
```

Комментарий исходника

```
convert buffer into an managed buffer, caller must copy result
out before calling this again
```

<a id="sym-1878000"></a>

## CharSetCvt::FastCvtQues

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/charcvt.h, строка 54 · prototype

```
const char * CharSetCvt::FastCvtQues(const char *,int len,int * retlen=0)
```

Комментарий исходника

```
convert buffer into an managed buffer, caller must copy result
out before calling this again - substitute '?' for bad mappings
```

