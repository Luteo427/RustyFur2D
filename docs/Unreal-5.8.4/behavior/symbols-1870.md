# Записи 1869001–1870000

[По модулям](README.md) · [Предыдущий том](symbols-1869.md) · [Следующий том](symbols-1871.md)

<a id="sym-1869001"></a>

## openvdb::OPENVDB_VERSION_NAME::math::lInfinityNorm

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat.h, строка 920 · function

```
MatType::ValueType openvdb::OPENVDB_VERSION_NAME::math::lInfinityNorm(const MatType & matrix)
```

AST · строки 920–935

```
922 Объявляет — int n = MatType::size;
923 Объявляет — typename MatType::ValueType norm = 0;
925 Цикл — for( int j = 0; j<n; ++j)
926   Объявляет — typename MatType::ValueType column_sum = 0;
928   Цикл — for (int i = 0; i<n; ++i)
929     Обновляет column_sum операцией += с std::fabs(matrix(i,j))
931   Записывает в norm значение std::max(norm, column_sum)
934 Возвращает norm
```

<a id="sym-1869002"></a>

## openvdb::OPENVDB_VERSION_NAME::math::lOneNorm

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat.h, строка 941 · function

```
MatType::ValueType openvdb::OPENVDB_VERSION_NAME::math::lOneNorm(const MatType & matrix)
```

AST · строки 941–956

```
943 Объявляет — int n = MatType::size;
944 Объявляет — typename MatType::ValueType norm = 0;
946 Цикл — for( int i = 0; i<n; ++i)
947   Объявляет — typename MatType::ValueType row_sum = 0;
949   Цикл — for (int j = 0; j<n; ++j)
950     Обновляет row_sum операцией += с std::fabs(matrix(i,j))
952   Записывает в norm значение std::max(norm, row_sum)
955 Возвращает norm
```

<a id="sym-1869003"></a>

## openvdb::OPENVDB_VERSION_NAME::math::polarDecomposition

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat.h, строка 968 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::polarDecomposition(const MatType & input,MatType & unitary,MatType & positive_hermitian,unsigned int MAX_ITERATIONS=100)
```

AST · строки 968–1008

```
971 Записывает в unitary значение input
972 Объявляет — MatType new_unitary(input);
973 Объявляет — MatType unitary_inv;
975 Если (fabs(unitary.det()) < math::Tolerance<typename MatType::ValueType>::value())
975   Возвращает false
977 Объявляет — unsigned int iteration(0);
979 Объявляет — typename MatType::ValueType linf_of_u;
980 Объявляет — typename MatType::ValueType l1nm_of_u;
981 Объявляет — typename MatType::ValueType linf_of_u_inv;
982 Объявляет — typename MatType::ValueType l1nm_of_u_inv;
983 Объявляет — typename MatType::ValueType l1_error = 100;
984 Объявляет — double gamma;
986 Тело цикла — do
987   Записывает в unitary_inv значение unitary.inverse()
988   Записывает в linf_of_u значение lInfinityNorm(unitary)
989   Записывает в l1nm_of_u значение lOneNorm(unitary)
991   Записывает в linf_of_u_inv значение lInfinityNorm(unitary_inv)
992   Записывает в l1nm_of_u_inv значение lOneNorm(unitary_inv)
994   Записывает в gamma значение sqrt( sqrt( (l1nm_of_u_inv * linf_of_u_inv ) / (l1nm_of_u * linf_of_u) ))
996   Записывает в new_unitary значение 0.5*(gamma * unitary + (1./gamma) * unitary_inv.transpose() )
998   Записывает в l1_error значение lInfinityNorm(unitary - new_unitary)
999   Записывает в unitary значение new_unitary
1002   Если (iteration > MAX_ITERATIONS)
1002     Возвращает false
1003   Операция — iteration++
986 Условие продолжения — (l1_error > math::Tolerance<typename MatType::ValueType>::value())
1006 Записывает в positive_hermitian значение unitary.transpose() * input
1007 Возвращает true
```

<a id="sym-1869004"></a>

## openvdb::OPENVDB_VERSION_NAME::math::cwiseLessThan

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat.h, строка 1015 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::cwiseLessThan(const Mat<SIZE,T> & m0,const Mat<SIZE,T> & m1)
```

AST · строки 1015–1024

```
1017 Объявляет — const T* m0p = m0.asPointer();
1018 Объявляет — const T* m1p = m1.asPointer();
1019 Объявляет — constexpr unsigned size = SIZE*SIZE;
1020 Цикл — for (unsigned i = 0; i < size-1; ++i, ++m0p, ++m1p)
1021   Если (!math::isExactlyEqual(*m0p, *m1p))
1021     Возвращает *m0p < *m1p
1023 Возвращает *m0p < *m1p
```

<a id="sym-1869005"></a>

## openvdb::OPENVDB_VERSION_NAME::math::cwiseGreaterThan

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat.h, строка 1029 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::cwiseGreaterThan(const Mat<SIZE,T> & m0,const Mat<SIZE,T> & m1)
```

AST · строки 1029–1038

```
1031 Объявляет — const T* m0p = m0.asPointer();
1032 Объявляет — const T* m1p = m1.asPointer();
1033 Объявляет — constexpr unsigned size = SIZE*SIZE;
1034 Цикл — for (unsigned i = 0; i < size-1; ++i, ++m0p, ++m1p)
1035   Если (!math::isExactlyEqual(*m0p, *m1p))
1035     Возвращает *m0p > *m1p
1037 Возвращает *m0p > *m1p
```

<a id="sym-1869006"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat3::Mat3

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat3.h, строка 39 · prototype

```
openvdb::OPENVDB_VERSION_NAME::math::Mat3::Mat3()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1869007"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat3::Mat3

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat3.h, строка 43 · function

```
openvdb::OPENVDB_VERSION_NAME::math::Mat3::Mat3(const Quat<T> & q)
```

Передаёт управление setToRotation с аргументами q. Сам вызов записан как отдельная инструкция.

AST · строки 43–44

```
44 Вызывает setToRotation(q)
```

<a id="sym-1869008"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat3::Mat3

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat3.h, строка 54 · function

```
openvdb::OPENVDB_VERSION_NAME::math::Mat3::Mat3(Source a,Source b,Source c,Source d,Source e,Source f,Source g,Source h,Source i)
```

AST · строки 54–67

```
58 Записывает в MyBase::mm[0] значение static_cast<T>(a)
59 Записывает в MyBase::mm[1] значение static_cast<T>(b)
60 Записывает в MyBase::mm[2] значение static_cast<T>(c)
61 Записывает в MyBase::mm[3] значение static_cast<T>(d)
62 Записывает в MyBase::mm[4] значение static_cast<T>(e)
63 Записывает в MyBase::mm[5] значение static_cast<T>(f)
64 Записывает в MyBase::mm[6] значение static_cast<T>(g)
65 Записывает в MyBase::mm[7] значение static_cast<T>(h)
66 Записывает в MyBase::mm[8] значение static_cast<T>(i)
```

<a id="sym-1869009"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat3::Mat3

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat3.h, строка 72 · function

```
openvdb::OPENVDB_VERSION_NAME::math::Mat3::Mat3(const Vec3<Source> & v1,const Vec3<Source> & v2,const Vec3<Source> & v3,bool rows=true)
```

AST · строки 72–79

```
74 Если (rows)
75   Вызывает this->setRows(v1, v2, v3)
76 Иначе
77   Вызывает this->setColumns(v1, v2, v3)
```

<a id="sym-1869010"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat3::Mat3

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat3.h, строка 86 · function

```
openvdb::OPENVDB_VERSION_NAME::math::Mat3::Mat3(Source * a)
```

AST · строки 86–97

```
88 Записывает в MyBase::mm[0] значение static_cast<T>(a[0])
89 Записывает в MyBase::mm[1] значение static_cast<T>(a[1])
90 Записывает в MyBase::mm[2] значение static_cast<T>(a[2])
91 Записывает в MyBase::mm[3] значение static_cast<T>(a[3])
92 Записывает в MyBase::mm[4] значение static_cast<T>(a[4])
93 Записывает в MyBase::mm[5] значение static_cast<T>(a[5])
94 Записывает в MyBase::mm[6] значение static_cast<T>(a[6])
95 Записывает в MyBase::mm[7] значение static_cast<T>(a[7])
96 Записывает в MyBase::mm[8] значение static_cast<T>(a[8])
```

<a id="sym-1869011"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat3::Mat3

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat3.h, строка 101 · function

```
openvdb::OPENVDB_VERSION_NAME::math::Mat3::Mat3(const Mat3<Source> & m)
```

AST · строки 101–108

```
103 Цикл — for (int i=0; i<3; ++i)
104   Цикл — for (int j=0; j<3; ++j)
105     Записывает в MyBase::mm[i*3 + j] значение static_cast<T>(m[i][j])
```

<a id="sym-1869012"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat3::Mat3

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat3.h, строка 111 · function

```
openvdb::OPENVDB_VERSION_NAME::math::Mat3::Mat3(const Mat4<T> & m)
```

AST · строки 111–118

```
113 Цикл — for (int i=0; i<3; ++i)
114   Цикл — for (int j=0; j<3; ++j)
115     Записывает в MyBase::mm[i*3 + j] значение m[i][j]
```

<a id="sym-1869013"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat3::identity

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat3.h, строка 121 · function

```
const Mat3<T> & openvdb::OPENVDB_VERSION_NAME::math::Mat3::identity()
```

Границы Ctags · строки 121–128

```
122 Объявляет — static const Mat3<T> sIdentity = Mat3<T>( 1, 0, 0, 0, 1, 0, 0, 0, 1 );
127 Возвращает sIdentity
```

<a id="sym-1869014"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat3::zero

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat3.h, строка 131 · function

```
const Mat3<T> & openvdb::OPENVDB_VERSION_NAME::math::Mat3::zero()
```

Границы Ctags · строки 131–138

```
132 Объявляет — static const Mat3<T> sZero = Mat3<T>( 0, 0, 0, 0, 0, 0, 0, 0, 0 );
137 Возвращает sZero
```

<a id="sym-1869015"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat3::setRow

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat3.h, строка 141 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::Mat3::setRow(int i,const Vec3<T> & v)
```

AST · строки 141–149

```
143 Вызывает OPENVDB_ASSERT(i>=0 && i<3)
144 Объявляет — int i3 = i * 3;
146 Записывает в MyBase::mm[i3+0] значение v[0]
147 Записывает в MyBase::mm[i3+1] значение v[1]
148 Записывает в MyBase::mm[i3+2] значение v[2]
```

<a id="sym-1869016"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat3::row

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat3.h, строка 152 · function

```
Vec3<T> openvdb::OPENVDB_VERSION_NAME::math::Mat3::row(int i) const
```

AST · строки 152–156

```
154 Вызывает OPENVDB_ASSERT(i>=0 && i<3)
155 Возвращает Vec3<T>((*this)(i,0), (*this)(i,1), (*this)(i,2))
```

<a id="sym-1869017"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat3::setCol

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat3.h, строка 159 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::Mat3::setCol(int j,const Vec3<T> & v)
```

AST · строки 159–165

```
161 Вызывает OPENVDB_ASSERT(j>=0 && j<3)
162 Записывает в MyBase::mm[0+j] значение v[0]
163 Записывает в MyBase::mm[3+j] значение v[1]
164 Записывает в MyBase::mm[6+j] значение v[2]
```

<a id="sym-1869018"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat3::col

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat3.h, строка 168 · function

```
Vec3<T> openvdb::OPENVDB_VERSION_NAME::math::Mat3::col(int j) const
```

AST · строки 168–172

```
170 Вызывает OPENVDB_ASSERT(j>=0 && j<3)
171 Возвращает Vec3<T>((*this)(0,j), (*this)(1,j), (*this)(2,j))
```

<a id="sym-1869019"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat3::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat3.h, строка 177 · function

```
T & openvdb::OPENVDB_VERSION_NAME::math::Mat3::operator ()(int i,int j)
```

Границы Ctags · строки 177–182

```
179 Вызывает OPENVDB_ASSERT(i>=0 && i<3)
180 Вызывает OPENVDB_ASSERT(j>=0 && j<3)
181 Возвращает MyBase::mm[3*i+j]
```

<a id="sym-1869020"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat3::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat3.h, строка 187 · function

```
T openvdb::OPENVDB_VERSION_NAME::math::Mat3::operator ()(int i,int j) const
```

AST · строки 187–192

```
189 Вызывает OPENVDB_ASSERT(i>=0 && i<3)
190 Вызывает OPENVDB_ASSERT(j>=0 && j<3)
191 Возвращает MyBase::mm[3*i+j]
```

<a id="sym-1869021"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat3::setRows

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat3.h, строка 195 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::Mat3::setRows(const Vec3<T> & v1,const Vec3<T> & v2,const Vec3<T> & v3)
```

AST · строки 195–206

```
197 Записывает в MyBase::mm[0] значение v1[0]
198 Записывает в MyBase::mm[1] значение v1[1]
199 Записывает в MyBase::mm[2] значение v1[2]
200 Записывает в MyBase::mm[3] значение v2[0]
201 Записывает в MyBase::mm[4] значение v2[1]
202 Записывает в MyBase::mm[5] значение v2[2]
203 Записывает в MyBase::mm[6] значение v3[0]
204 Записывает в MyBase::mm[7] значение v3[1]
205 Записывает в MyBase::mm[8] значение v3[2]
```

<a id="sym-1869022"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat3::setColumns

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat3.h, строка 209 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::Mat3::setColumns(const Vec3<T> & v1,const Vec3<T> & v2,const Vec3<T> & v3)
```

AST · строки 209–220

```
211 Записывает в MyBase::mm[0] значение v1[0]
212 Записывает в MyBase::mm[1] значение v2[0]
213 Записывает в MyBase::mm[2] значение v3[0]
214 Записывает в MyBase::mm[3] значение v1[1]
215 Записывает в MyBase::mm[4] значение v2[1]
216 Записывает в MyBase::mm[5] значение v3[1]
217 Записывает в MyBase::mm[6] значение v1[2]
218 Записывает в MyBase::mm[7] значение v2[2]
219 Записывает в MyBase::mm[8] значение v3[2]
```

<a id="sym-1869023"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat3::setSymmetric

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat3.h, строка 223 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::Mat3::setSymmetric(const Vec3<T> & vdiag,const Vec3<T> & vtri)
```

AST · строки 223–234

```
225 Записывает в MyBase::mm[0] значение vdiag[0]
226 Записывает в MyBase::mm[1] значение vtri[0]
227 Записывает в MyBase::mm[2] значение vtri[1]
228 Записывает в MyBase::mm[3] значение vtri[0]
229 Записывает в MyBase::mm[4] значение vdiag[1]
230 Записывает в MyBase::mm[5] значение vtri[2]
231 Записывает в MyBase::mm[6] значение vtri[1]
232 Записывает в MyBase::mm[7] значение vtri[2]
233 Записывает в MyBase::mm[8] значение vdiag[2]
```

<a id="sym-1869024"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat3::symmetric

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat3.h, строка 237 · function

```
Mat3 openvdb::OPENVDB_VERSION_NAME::math::Mat3::symmetric(const Vec3<T> & vdiag,const Vec3<T> & vtri)
```

Возвращает результат Mat3 с аргументами  vdiag[0], vtri[0], vtri[1], vtri[0], vdiag[1], vtri[2], vtri[1], vtri[2], vdiag[2] . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 237–244

```
239 Возвращает Mat3( vdiag[0], vtri[0], vtri[1], vtri[0], vdiag[1], vtri[2], vtri[1], vtri[2], vdiag[2] )
```

<a id="sym-1869025"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat3::setSkew

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat3.h, строка 247 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::Mat3::setSkew(const Vec3<T> & v)
```

AST · строки 247–248

```
248 Записывает в *this значение skew(v)
```

<a id="sym-1869026"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat3::setToRotation

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat3.h, строка 253 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::Mat3::setToRotation(const Quat<T> & q)
```

AST · строки 253–254

```
254 Записывает в *this значение rotation<Mat3<T> >(q)
```

<a id="sym-1869027"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat3::setToRotation

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat3.h, строка 258 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::Mat3::setToRotation(const Vec3<T> & axis,T angle)
```

AST · строки 258–259

```
259 Записывает в *this значение rotation<Mat3<T> >(axis, angle)
```

<a id="sym-1869028"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat3::setZero

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat3.h, строка 262 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::Mat3::setZero()
```

AST · строки 262–273

```
264 Записывает в MyBase::mm[0] значение 0
265 Записывает в MyBase::mm[1] значение 0
266 Записывает в MyBase::mm[2] значение 0
267 Записывает в MyBase::mm[3] значение 0
268 Записывает в MyBase::mm[4] значение 0
269 Записывает в MyBase::mm[5] значение 0
270 Записывает в MyBase::mm[6] значение 0
271 Записывает в MyBase::mm[7] значение 0
272 Записывает в MyBase::mm[8] значение 0
```

<a id="sym-1869029"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat3::setIdentity

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat3.h, строка 276 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::Mat3::setIdentity()
```

AST · строки 276–287

```
278 Записывает в MyBase::mm[0] значение 1
279 Записывает в MyBase::mm[1] значение 0
280 Записывает в MyBase::mm[2] значение 0
281 Записывает в MyBase::mm[3] значение 0
282 Записывает в MyBase::mm[4] значение 1
283 Записывает в MyBase::mm[5] значение 0
284 Записывает в MyBase::mm[6] значение 0
285 Записывает в MyBase::mm[7] значение 0
286 Записывает в MyBase::mm[8] значение 1
```

<a id="sym-1869030"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat3::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat3.h, строка 291 · function

```
const Mat3 & openvdb::OPENVDB_VERSION_NAME::math::Mat3::operator =(const Mat3<Source> & m)
```

Границы Ctags · строки 291–298

```
293 Объявляет — const Source *src = m.asPointer();
296 Вызывает std::copy(src, (src + this->numElements()), MyBase::mm)
297 Возвращает *this
```

<a id="sym-1869031"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat3::eq

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat3.h, строка 301 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::Mat3::eq(const Mat3 & m,T eps=T (1.0e-8)) const
```

AST · строки 301–312

```
303 Возвращает (isApproxEqual(MyBase::mm[0],m.mm[0],eps) && isApproxEqual(MyBase::mm[1],m.mm[1],eps) && isApproxEqual(MyBase::mm[2],m.mm[2],eps) && isApproxEqual(MyBase::mm[3],m.mm[3],eps) && isApproxEqual(MyBase::mm[4],m.mm[4],eps) && isApproxEqual(MyBase::mm[5],m.mm[5],eps) && isApproxEqual(MyBase::mm[6],m.mm[6],eps) && isApproxEqual(MyBase::mm[7],m.mm[7],eps) && isApproxEqual(MyBase::mm[8],m.mm[8],eps))
```

<a id="sym-1869032"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat3::operator -

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat3.h, строка 315 · function

```
Mat3<T> openvdb::OPENVDB_VERSION_NAME::math::Mat3::operator -() const
```

AST · строки 315–322

```
317 Возвращает Mat3<T>( -MyBase::mm[0], -MyBase::mm[1], -MyBase::mm[2], -MyBase::mm[3], -MyBase::mm[4], -MyBase::mm[5], -MyBase::mm[6], -MyBase::mm[7], -MyBase::mm[8] )
```

<a id="sym-1869033"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat3::operator *=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat3.h, строка 331 · function

```
const Mat3<T> & openvdb::OPENVDB_VERSION_NAME::math::Mat3::operator *=(S scalar)
```

Границы Ctags · строки 331–343

```
333 Обновляет MyBase::mm[0] операцией *= с scalar
334 Обновляет MyBase::mm[1] операцией *= с scalar
335 Обновляет MyBase::mm[2] операцией *= с scalar
336 Обновляет MyBase::mm[3] операцией *= с scalar
337 Обновляет MyBase::mm[4] операцией *= с scalar
338 Обновляет MyBase::mm[5] операцией *= с scalar
339 Обновляет MyBase::mm[6] операцией *= с scalar
340 Обновляет MyBase::mm[7] операцией *= с scalar
341 Обновляет MyBase::mm[8] операцией *= с scalar
342 Возвращает *this
```

<a id="sym-1869034"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat3::operator +=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat3.h, строка 347 · function

```
const Mat3<T> & openvdb::OPENVDB_VERSION_NAME::math::Mat3::operator +=(const Mat3<S> & m1)
```

Границы Ctags · строки 347–361

```
349 Объявляет — const S *s = m1.asPointer();
351 Обновляет MyBase::mm[0] операцией += с s[0]
352 Обновляет MyBase::mm[1] операцией += с s[1]
353 Обновляет MyBase::mm[2] операцией += с s[2]
354 Обновляет MyBase::mm[3] операцией += с s[3]
355 Обновляет MyBase::mm[4] операцией += с s[4]
356 Обновляет MyBase::mm[5] операцией += с s[5]
357 Обновляет MyBase::mm[6] операцией += с s[6]
358 Обновляет MyBase::mm[7] операцией += с s[7]
359 Обновляет MyBase::mm[8] операцией += с s[8]
360 Возвращает *this
```

<a id="sym-1869035"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat3::operator -=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat3.h, строка 365 · function

```
const Mat3<T> & openvdb::OPENVDB_VERSION_NAME::math::Mat3::operator -=(const Mat3<S> & m1)
```

Границы Ctags · строки 365–379

```
367 Объявляет — const S *s = m1.asPointer();
369 Обновляет MyBase::mm[0] операцией -= с s[0]
370 Обновляет MyBase::mm[1] операцией -= с s[1]
371 Обновляет MyBase::mm[2] операцией -= с s[2]
372 Обновляет MyBase::mm[3] операцией -= с s[3]
373 Обновляет MyBase::mm[4] операцией -= с s[4]
374 Обновляет MyBase::mm[5] операцией -= с s[5]
375 Обновляет MyBase::mm[6] операцией -= с s[6]
376 Обновляет MyBase::mm[7] операцией -= с s[7]
377 Обновляет MyBase::mm[8] операцией -= с s[8]
378 Возвращает *this
```

<a id="sym-1869036"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat3::operator *=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat3.h, строка 383 · function

```
const Mat3<T> & openvdb::OPENVDB_VERSION_NAME::math::Mat3::operator *=(const Mat3<S> & m1)
```

Границы Ctags · строки 383–420

```
385 Объявляет — Mat3<T> m0(*this);
386 Объявляет — const T* s0 = m0.asPointer();
387 Объявляет — const S* s1 = m1.asPointer();
389 Записывает в MyBase::mm[0] значение static_cast<T>(s0[0] * s1[0] + s0[1] * s1[3] + s0[2] * s1[6])
392 Записывает в MyBase::mm[1] значение static_cast<T>(s0[0] * s1[1] + s0[1] * s1[4] + s0[2] * s1[7])
395 Записывает в MyBase::mm[2] значение static_cast<T>(s0[0] * s1[2] + s0[1] * s1[5] + s0[2] * s1[8])
399 Записывает в MyBase::mm[3] значение static_cast<T>(s0[3] * s1[0] + s0[4] * s1[3] + s0[5] * s1[6])
402 Записывает в MyBase::mm[4] значение static_cast<T>(s0[3] * s1[1] + s0[4] * s1[4] + s0[5] * s1[7])
405 Записывает в MyBase::mm[5] значение static_cast<T>(s0[3] * s1[2] + s0[4] * s1[5] + s0[5] * s1[8])
409 Записывает в MyBase::mm[6] значение static_cast<T>(s0[6] * s1[0] + s0[7] * s1[3] + s0[8] * s1[6])
412 Записывает в MyBase::mm[7] значение static_cast<T>(s0[6] * s1[1] + s0[7] * s1[4] + s0[8] * s1[7])
415 Записывает в MyBase::mm[8] значение static_cast<T>(s0[6] * s1[2] + s0[7] * s1[5] + s0[8] * s1[8])
419 Возвращает *this
```

<a id="sym-1869037"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat3::cofactor

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat3.h, строка 423 · function

```
Mat3 openvdb::OPENVDB_VERSION_NAME::math::Mat3::cofactor() const
```

AST · строки 423–435

```
425 Возвращает Mat3<T>( MyBase::mm[4] * MyBase::mm[8] - MyBase::mm[5] * MyBase::mm[7], MyBase::mm[5] * MyBase::mm[6] - MyBase::mm[3] * MyBase::mm[8], MyBase::mm[3] * MyBase::mm[7] - MyBase::mm[4] * MyBase::mm[6], MyBase::mm[2] * MyBase::mm[7] - MyBase::mm[1] * MyBase::mm[8], MyBase::mm[0] * MyBase::mm[8] - MyBase::mm[2] * MyBase::mm[6], MyBase::mm[1] * MyBase::mm[6] - MyBase::mm[0] * MyBase::mm[7], MyBase::mm[1] * MyBase::mm[5] - MyBase::mm[2] * MyBase::mm[4], MyBase::mm[2] * MyBase::mm[3] - MyBase::mm[0] * MyBase::mm[5], MyBase::mm[0] * MyBase::mm[4] - MyBase::mm[1] * MyBase::mm[3])
```

<a id="sym-1869038"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat3::adjoint

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat3.h, строка 438 · function

```
Mat3 openvdb::OPENVDB_VERSION_NAME::math::Mat3::adjoint() const
```

AST · строки 438–451

```
440 Возвращает Mat3<T>( MyBase::mm[4] * MyBase::mm[8] - MyBase::mm[5] * MyBase::mm[7], MyBase::mm[2] * MyBase::mm[7] - MyBase::mm[1] * MyBase::mm[8], MyBase::mm[1] * MyBase::mm[5] - MyBase::mm[2] * MyBase::mm[4], MyBase::mm[5] * MyBase::mm[6] - MyBase::mm[3] * MyBase::mm[8], MyBase::mm[0] * MyBase::mm[8] - MyBase::mm[2] * MyBase::mm[6], MyBase::mm[2] * MyBase::mm[3] - MyBase::mm[0] * MyBase::mm[5], MyBase::mm[3] * MyBase::mm[7] - MyBase::mm[4] * MyBase::mm[6], MyBase::mm[1] * MyBase::mm[6] - MyBase::mm[0] * MyBase::mm[7], MyBase::mm[0] * MyBase::mm[4] - MyBase::mm[1] * MyBase::mm[3])
```

<a id="sym-1869039"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat3::transpose

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat3.h, строка 454 · function

```
Mat3 openvdb::OPENVDB_VERSION_NAME::math::Mat3::transpose() const
```

AST · строки 454–461

```
456 Возвращает Mat3<T>( MyBase::mm[0], MyBase::mm[3], MyBase::mm[6], MyBase::mm[1], MyBase::mm[4], MyBase::mm[7], MyBase::mm[2], MyBase::mm[5], MyBase::mm[8])
```

<a id="sym-1869040"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat3::inverse

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat3.h, строка 465 · function

```
Mat3 openvdb::OPENVDB_VERSION_NAME::math::Mat3::inverse(T tolerance=0) const
```

AST · строки 465–476

```
467 Объявляет — Mat3<T> inv(this->adjoint());
469 Объявляет — const T det = inv.mm[0]*MyBase::mm[0] + inv.mm[1]*MyBase::mm[3] + inv.mm[2]*MyBase::mm[6];
472 Если (isApproxEqual(det,T(0.0),tolerance))
473   Вызывает OPENVDB_THROW(ArithmeticError, "Inversion of singular 3x3 matrix")
475 Возвращает inv * (T(1)/det)
```

<a id="sym-1869041"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat3::det

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat3.h, строка 479 · function

```
T openvdb::OPENVDB_VERSION_NAME::math::Mat3::det() const
```

AST · строки 479–485

```
481 Объявляет — const T co00 = MyBase::mm[4]*MyBase::mm[8] - MyBase::mm[5]*MyBase::mm[7];
482 Объявляет — const T co10 = MyBase::mm[5]*MyBase::mm[6] - MyBase::mm[3]*MyBase::mm[8];
483 Объявляет — const T co20 = MyBase::mm[3]*MyBase::mm[7] - MyBase::mm[4]*MyBase::mm[6];
484 Возвращает MyBase::mm[0]*co00 + MyBase::mm[1]*co10 + MyBase::mm[2]*co20
```

<a id="sym-1869042"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat3::trace

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat3.h, строка 488 · function

```
T openvdb::OPENVDB_VERSION_NAME::math::Mat3::trace() const
```

AST · строки 488–491

```
490 Возвращает MyBase::mm[0]+MyBase::mm[4]+MyBase::mm[8]
```

<a id="sym-1869043"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat3::snapBasis

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat3.h, строка 497 · function

```
Mat3 openvdb::OPENVDB_VERSION_NAME::math::Mat3::snapBasis(Axis axis,const Vec3<T> & direction)
```

Возвращает результат snapMatBasis с аргументами *this, axis, direction. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 497–500

```
499 Возвращает snapMatBasis(*this, axis, direction)
```

<a id="sym-1869044"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat3::transform

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat3.h, строка 505 · function

```
Vec3<T0> openvdb::OPENVDB_VERSION_NAME::math::Mat3::transform(const Vec3<T0> & v) const
```

AST · строки 505–508

```
507 Возвращает static_cast< Vec3<T0> >(v * *this)
```

<a id="sym-1869045"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat3::pretransform

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat3.h, строка 513 · function

```
Vec3<T0> openvdb::OPENVDB_VERSION_NAME::math::Mat3::pretransform(const Vec3<T0> & v) const
```

AST · строки 513–516

```
515 Возвращает static_cast< Vec3<T0> >(*this * v)
```

<a id="sym-1869046"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat3::timesDiagonal

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat3.h, строка 521 · function

```
Mat3 openvdb::OPENVDB_VERSION_NAME::math::Mat3::timesDiagonal(const Vec3<T> & diag) const
```

AST · строки 521–535

```
523 Объявляет — Mat3 ret(*this);
525 Обновляет ret.mm[0] операцией *= с diag(0)
526 Обновляет ret.mm[1] операцией *= с diag(1)
527 Обновляет ret.mm[2] операцией *= с diag(2)
528 Обновляет ret.mm[3] операцией *= с diag(0)
529 Обновляет ret.mm[4] операцией *= с diag(1)
530 Обновляет ret.mm[5] операцией *= с diag(2)
531 Обновляет ret.mm[6] операцией *= с diag(0)
532 Обновляет ret.mm[7] операцией *= с diag(1)
533 Обновляет ret.mm[8] операцией *= с diag(2)
534 Возвращает ret
```

<a id="sym-1869047"></a>

## openvdb::OPENVDB_VERSION_NAME::math::operator ==

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat3.h, строка 542 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::operator ==(const Mat3<T0> & m0,const Mat3<T1> & m1)
```

AST · строки 542–551

```
544 Объявляет — const T0 *t0 = m0.asPointer();
545 Объявляет — const T1 *t1 = m1.asPointer();
547 Цикл — for (int i=0; i<9; ++i)
548   Если (!isExactlyEqual(t0[i], t1[i]))
548     Возвращает false
550 Возвращает true
```

<a id="sym-1869048"></a>

## openvdb::OPENVDB_VERSION_NAME::math::operator !=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat3.h, строка 556 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::operator !=(const Mat3<T0> & m0,const Mat3<T1> & m1)
```

AST · строки 556–556

```
556 Возвращает !(m0 == m1)
```

<a id="sym-1869049"></a>

## openvdb::OPENVDB_VERSION_NAME::math::operator *

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat3.h, строка 561 · function

```
Mat3<typename promote<S,T>::type> openvdb::OPENVDB_VERSION_NAME::math::operator *(S scalar,const Mat3<T> & m)
```

AST · строки 561–562

```
562 Возвращает m*scalar
```

<a id="sym-1869050"></a>

## openvdb::OPENVDB_VERSION_NAME::math::operator *

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat3.h, строка 567 · function

```
Mat3<typename promote<S,T>::type> openvdb::OPENVDB_VERSION_NAME::math::operator *(const Mat3<T> & m,S scalar)
```

AST · строки 567–572

```
569 Объявляет — Mat3<typename promote<S, T>::type> result(m);
570 Обновляет result операцией *= с scalar
571 Возвращает result
```

<a id="sym-1869051"></a>

## openvdb::OPENVDB_VERSION_NAME::math::operator +

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat3.h, строка 577 · function

```
Mat3<typename promote<T0,T1>::type> openvdb::OPENVDB_VERSION_NAME::math::operator +(const Mat3<T0> & m0,const Mat3<T1> & m1)
```

AST · строки 577–582

```
579 Объявляет — Mat3<typename promote<T0, T1>::type> result(m0);
580 Обновляет result операцией += с m1
581 Возвращает result
```

<a id="sym-1869052"></a>

## openvdb::OPENVDB_VERSION_NAME::math::operator -

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat3.h, строка 587 · function

```
Mat3<typename promote<T0,T1>::type> openvdb::OPENVDB_VERSION_NAME::math::operator -(const Mat3<T0> & m0,const Mat3<T1> & m1)
```

AST · строки 587–592

```
589 Объявляет — Mat3<typename promote<T0, T1>::type> result(m0);
590 Обновляет result операцией -= с m1
591 Возвращает result
```

<a id="sym-1869053"></a>

## openvdb::OPENVDB_VERSION_NAME::math::operator *

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat3.h, строка 597 · function

```
Mat3<typename promote<T0,T1>::type> openvdb::OPENVDB_VERSION_NAME::math::operator *(const Mat3<T0> & m0,const Mat3<T1> & m1)
```

AST · строки 597–602

```
599 Объявляет — Mat3<typename promote<T0, T1>::type> result(m0);
600 Обновляет result операцией *= с m1
601 Возвращает result
```

<a id="sym-1869054"></a>

## openvdb::OPENVDB_VERSION_NAME::math::operator *

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat3.h, строка 608 · function

```
Vec3<typename promote<T,MT>::type> openvdb::OPENVDB_VERSION_NAME::math::operator *(const Mat3<MT> & _m,const Vec3<T> & _v)
```

AST · строки 608–615

```
610 Объявляет — MT const *m = _m.asPointer();
611 Возвращает Vec3<typename promote<T, MT>::type>( _v[0]*m[0] + _v[1]*m[1] + _v[2]*m[2], _v[0]*m[3] + _v[1]*m[4] + _v[2]*m[5], _v[0]*m[6] + _v[1]*m[7] + _v[2]*m[8])
```

<a id="sym-1869055"></a>

## openvdb::OPENVDB_VERSION_NAME::math::operator *

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat3.h, строка 621 · function

```
Vec3<typename promote<T,MT>::type> openvdb::OPENVDB_VERSION_NAME::math::operator *(const Vec3<T> & _v,const Mat3<MT> & _m)
```

AST · строки 621–628

```
623 Объявляет — MT const *m = _m.asPointer();
624 Возвращает Vec3<typename promote<T, MT>::type>( _v[0]*m[0] + _v[1]*m[3] + _v[2]*m[6], _v[0]*m[1] + _v[1]*m[4] + _v[2]*m[7], _v[0]*m[2] + _v[1]*m[5] + _v[2]*m[8])
```

<a id="sym-1869056"></a>

## openvdb::OPENVDB_VERSION_NAME::math::operator *=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat3.h, строка 633 · function

```
Vec3<T> & openvdb::OPENVDB_VERSION_NAME::math::operator *=(Vec3<T> & _v,const Mat3<MT> & _m)
```

Границы Ctags · строки 633–638

```
635 Объявляет — Vec3<T> mult = _v * _m;
636 Записывает в _v значение mult
637 Возвращает _v
```

<a id="sym-1869057"></a>

## openvdb::OPENVDB_VERSION_NAME::math::outerProduct

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat3.h, строка 643 · function

```
Mat3<T> openvdb::OPENVDB_VERSION_NAME::math::outerProduct(const Vec3<T> & v1,const Vec3<T> & v2)
```

AST · строки 643–648

```
645 Возвращает Mat3<T>(v1[0]*v2[0], v1[0]*v2[1], v1[0]*v2[2], v1[1]*v2[0], v1[1]*v2[1], v1[1]*v2[2], v1[2]*v2[0], v1[2]*v2[1], v1[2]*v2[2])
```

<a id="sym-1869058"></a>

## openvdb::OPENVDB_VERSION_NAME::math::powLerp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat3.h, строка 655 · function

```
Mat3<T> openvdb::OPENVDB_VERSION_NAME::math::powLerp(const Mat3<T0> & m1,const Mat3<T0> & m2,T t)
```

AST · строки 655–661

```
657 Объявляет — Mat3<T> x = m1.inverse() * m2;
658 Вызывает powSolve(x, x, t)
659 Объявляет — Mat3<T> m = m1 * x;
660 Возвращает m
```

<a id="sym-1869059"></a>

## openvdb::OPENVDB_VERSION_NAME::math::mat3_internal::pivot

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat3.h, строка 668 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::mat3_internal::pivot(int i,int j,Mat3<T> & S,Vec3<T> & D,Mat3<T> & Q)
```

AST · строки 668–724

```
670 Объявляет — const int& n = Mat3<T>::size;
671 Объявляет — T temp;
673 Объявляет — double cotan_of_2_theta;
674 Объявляет — double tan_of_theta;
675 Объявляет — double cosin_of_theta;
676 Объявляет — double sin_of_theta;
677 Объявляет — double z;
679 Объявляет — double Sij = S(i,j);
681 Объявляет — double Sjj_minus_Sii = D[j] - D[i];
683 Если (std::abs(Sjj_minus_Sii) * (10*math::Tolerance<T>::value()) > std::abs(Sij))
684   Записывает в tan_of_theta значение Sij / Sjj_minus_Sii
685 Иначе
687   Записывает в cotan_of_2_theta значение 0.5*Sjj_minus_Sii / Sij
689   Если (cotan_of_2_theta < 0.)
690     Записывает в tan_of_theta значение -1./(std::sqrt(1. + cotan_of_2_theta*cotan_of_2_theta) - cotan_of_2_theta)
692   Иначе
693     Записывает в tan_of_theta значение 1./(std::sqrt(1. + cotan_of_2_theta*cotan_of_2_theta) + cotan_of_2_theta)
698 Записывает в cosin_of_theta значение 1./std::sqrt( 1. + tan_of_theta * tan_of_theta)
699 Записывает в sin_of_theta значение cosin_of_theta * tan_of_theta
700 Записывает в z значение tan_of_theta * Sij
701 Вложенное определение — S(i,j) = 0;
702 Обновляет D[i] операцией -= с T(z)
703 Обновляет D[j] операцией += с T(z)
704 Цикл — for (int k = 0; k < i; ++k)
705   Записывает в temp значение S(k,i)
706   Записывает в S(k,i) значение T(cosin_of_theta * temp - sin_of_theta * S(k,j))
707   Записывает в S(k,j) значение T(sin_of_theta * temp + cosin_of_theta * S(k,j))
709 Цикл — for (int k = i+1; k < j; ++k)
710   Записывает в temp значение S(i,k)
711   Записывает в S(i,k) значение T(cosin_of_theta * temp - sin_of_theta * S(k,j))
712   Записывает в S(k,j) значение T(sin_of_theta * temp + cosin_of_theta * S(k,j))
714 Цикл — for (int k = j+1; k < n; ++k)
715   Записывает в temp значение S(i,k)
716   Записывает в S(i,k) значение T(cosin_of_theta * temp - sin_of_theta * S(j,k))
717   Записывает в S(j,k) значение T(sin_of_theta * temp + cosin_of_theta * S(j,k))
719 Цикл — for (int k = 0; k < n; ++k)
720   Записывает в temp значение Q(k,i)
721   Записывает в Q(k,i) значение T(cosin_of_theta * temp - sin_of_theta * Q(k,j))
722   Записывает в Q(k,j) значение T(sin_of_theta * temp + cosin_of_theta * Q(k,j))
```

<a id="sym-1869060"></a>

## openvdb::OPENVDB_VERSION_NAME::math::diagonalizeSymmetricMatrix

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat3.h, строка 736 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::diagonalizeSymmetricMatrix(const Mat3<T> & input,Mat3<T> & Q,Vec3<T> & D,unsigned int MAX_ITERATIONS=250)
```

AST · строки 736–790

```
741 Записывает в Q значение Mat3<T>::identity()
742 Объявляет — int n = Mat3<T>::size;
745 Объявляет — Mat3<T> S(input);
747 Цикл — for (int i = 0; i < n; ++i)
748   Записывает в D[i] значение S(i,i)
751 Объявляет — unsigned int iterations(0);
754 Тело цикла — do
757   Объявляет — double er = 0;
758   Цикл — for (int i = 0; i < n; ++i)
759     Цикл — for (int j = i+1; j < n; ++j)
760       Обновляет er операцией += с std::abs(S(i,j))
763   Если (std::abs(er) < math::Tolerance<T>::value())
764     Возвращает true
766   Операция — iterations++
768   Объявляет — T max_element = 0;
769   Объявляет — int ip = 0;
770   Объявляет — int jp = 0;
772   Цикл — for (int i = 0; i < n; ++i)
773     Цикл — for (int j = i+1; j < n; ++j)
775       Если ( std::abs(D[i]) * (10*math::Tolerance<T>::value()) > std::abs(S(i,j)))
777         Вложенное определение — S(i,j) = 0;
779       Если (std::abs(S(i,j)) > max_element)
780         Записывает в max_element значение std::abs(S(i,j))
781         Записывает в ip значение i
782         Записывает в jp значение j
786   Вызывает mat3_internal::pivot(ip, jp, S, D, Q)
754 Условие продолжения — (iterations < MAX_ITERATIONS)
789 Возвращает false
```

<a id="sym-1869061"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Abs

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat3.h, строка 794 · function

```
Mat3<T> openvdb::OPENVDB_VERSION_NAME::math::Abs(const Mat3<T> & m)
```

AST · строки 794–801

```
796 Объявляет — Mat3<T> out;
797 Объявляет — const T* ip = m.asPointer();
798 Объявляет — T* op = out.asPointer();
799 Цикл — for (unsigned i = 0; i < 9; ++i, ++op, ++ip)
799   Записывает в *op значение math::Abs(*ip)
800 Возвращает out
```

<a id="sym-1869062"></a>

## openvdb::OPENVDB_VERSION_NAME::math::cwiseAdd

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat3.h, строка 805 · function

```
Mat3<Type1> openvdb::OPENVDB_VERSION_NAME::math::cwiseAdd(const Mat3<Type1> & m,const Type2 s)
```

AST с фрагментами · строки 805–816

```
807 Объявляет — Mat3<Type1> out;
808 Объявляет — const Type1* ip = m.asPointer();
809 Объявляет — Type1* op = out.asPointer();
810 Цикл — for (unsigned i = 0; i < 9; ++i, ++op, ++ip)
811   Объявляет — OPENVDB_NO_TYPE_CONVERSION_WARNING_BEGIN *op = *ip + s;
813   Операция — OPENVDB_NO_TYPE_CONVERSION_WARNING_END
815 Возвращает out
```

<a id="sym-1869063"></a>

## openvdb::OPENVDB_VERSION_NAME::math::cwiseLessThan

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat3.h, строка 820 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::cwiseLessThan(const Mat3<T> & m0,const Mat3<T> & m1)
```

AST · строки 820–823

```
822 Возвращает cwiseLessThan<3, T>(m0, m1)
```

<a id="sym-1869064"></a>

## openvdb::OPENVDB_VERSION_NAME::math::cwiseGreaterThan

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat3.h, строка 827 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::cwiseGreaterThan(const Mat3<T> & m0,const Mat3<T> & m1)
```

AST · строки 827–830

```
829 Возвращает cwiseGreaterThan<3, T>(m0, m1)
```

<a id="sym-1869065"></a>

## openvdb::OPENVDB_VERSION_NAME::zeroVal

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat3.h, строка 842 · function

```
math::Mat3s openvdb::OPENVDB_VERSION_NAME::zeroVal()
```

Возвращает результат math::Mat3s::zero без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 842–842

```
842 Возвращает math::Mat3s::zero()
```

<a id="sym-1869066"></a>

## openvdb::OPENVDB_VERSION_NAME::zeroVal

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat3.h, строка 843 · function

```
math::Mat3d openvdb::OPENVDB_VERSION_NAME::zeroVal()
```

Возвращает результат math::Mat3d::zero без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 843–843

```
843 Возвращает math::Mat3d::zero()
```

<a id="sym-1869067"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat4::Mat4

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat4.h, строка 41 · prototype

```
openvdb::OPENVDB_VERSION_NAME::math::Mat4::Mat4()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1869068"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat4::Mat4

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat4.h, строка 51 · function

```
openvdb::OPENVDB_VERSION_NAME::math::Mat4::Mat4(Source * a)
```

AST · строки 51–56

```
53 Цикл — for (int i = 0; i < 16; i++)
54   Записывает в MyBase::mm[i] значение static_cast<T>(a[i])
```

<a id="sym-1869069"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat4::Mat4

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat4.h, строка 66 · function

```
openvdb::OPENVDB_VERSION_NAME::math::Mat4::Mat4(Source a,Source b,Source c,Source d,Source e,Source f,Source g,Source h,Source i,Source j,Source k,Source l,Source m,Source n,Source o,Source p)
```

AST · строки 66–90

```
71 Записывает в MyBase::mm[ 0] значение static_cast<T>(a)
72 Записывает в MyBase::mm[ 1] значение static_cast<T>(b)
73 Записывает в MyBase::mm[ 2] значение static_cast<T>(c)
74 Записывает в MyBase::mm[ 3] значение static_cast<T>(d)
76 Записывает в MyBase::mm[ 4] значение static_cast<T>(e)
77 Записывает в MyBase::mm[ 5] значение static_cast<T>(f)
78 Записывает в MyBase::mm[ 6] значение static_cast<T>(g)
79 Записывает в MyBase::mm[ 7] значение static_cast<T>(h)
81 Записывает в MyBase::mm[ 8] значение static_cast<T>(i)
82 Записывает в MyBase::mm[ 9] значение static_cast<T>(j)
83 Записывает в MyBase::mm[10] значение static_cast<T>(k)
84 Записывает в MyBase::mm[11] значение static_cast<T>(l)
86 Записывает в MyBase::mm[12] значение static_cast<T>(m)
87 Записывает в MyBase::mm[13] значение static_cast<T>(n)
88 Записывает в MyBase::mm[14] значение static_cast<T>(o)
89 Записывает в MyBase::mm[15] значение static_cast<T>(p)
```

<a id="sym-1869070"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat4::Mat4

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat4.h, строка 95 · function

```
openvdb::OPENVDB_VERSION_NAME::math::Mat4::Mat4(const Vec4<Source> & v1,const Vec4<Source> & v2,const Vec4<Source> & v3,const Vec4<Source> & v4,bool rows=true)
```

AST · строки 95–103

```
98 Если (rows)
99   Вызывает this->setRows(v1, v2, v3, v4)
100 Иначе
101   Вызывает this->setColumns(v1, v2, v3, v4)
```

<a id="sym-1869071"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat4::Mat4

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat4.h, строка 107 · function

```
openvdb::OPENVDB_VERSION_NAME::math::Mat4::Mat4(const Mat4<Source> & m)
```

AST · строки 107–114

```
109 Объявляет — const Source *src = m.asPointer();
111 Цикл — for (int i=0; i<16; ++i)
112   Записывает в MyBase::mm[i] значение static_cast<T>(src[i])
```

<a id="sym-1869072"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat4::identity

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat4.h, строка 117 · function

```
const Mat4<T> & openvdb::OPENVDB_VERSION_NAME::math::Mat4::identity()
```

Границы Ctags · строки 117–125

```
118 Объявляет — static const Mat4<T> sIdentity = Mat4<T>( 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1 );
124 Возвращает sIdentity
```

<a id="sym-1869073"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat4::zero

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat4.h, строка 128 · function

```
const Mat4<T> & openvdb::OPENVDB_VERSION_NAME::math::Mat4::zero()
```

Границы Ctags · строки 128–136

```
129 Объявляет — static const Mat4<T> sZero = Mat4<T>( 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0 );
135 Возвращает sZero
```

<a id="sym-1869074"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat4::setRow

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat4.h, строка 139 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::Mat4::setRow(int i,const Vec4<T> & v)
```

AST · строки 139–147

```
141 Вызывает OPENVDB_ASSERT(i>=0 && i<4)
142 Объявляет — int i4 = i * 4;
143 Записывает в MyBase::mm[i4+0] значение v[0]
144 Записывает в MyBase::mm[i4+1] значение v[1]
145 Записывает в MyBase::mm[i4+2] значение v[2]
146 Записывает в MyBase::mm[i4+3] значение v[3]
```

<a id="sym-1869075"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat4::row

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat4.h, строка 150 · function

```
Vec4<T> openvdb::OPENVDB_VERSION_NAME::math::Mat4::row(int i) const
```

AST · строки 150–154

```
152 Вызывает OPENVDB_ASSERT(i>=0 && i<4)
153 Возвращает Vec4<T>((*this)(i,0), (*this)(i,1), (*this)(i,2), (*this)(i,3))
```

<a id="sym-1869076"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat4::setCol

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat4.h, строка 157 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::Mat4::setCol(int j,const Vec4<T> & v)
```

AST · строки 157–164

```
159 Вызывает OPENVDB_ASSERT(j>=0 && j<4)
160 Записывает в MyBase::mm[ 0+j] значение v[0]
161 Записывает в MyBase::mm[ 4+j] значение v[1]
162 Записывает в MyBase::mm[ 8+j] значение v[2]
163 Записывает в MyBase::mm[12+j] значение v[3]
```

<a id="sym-1869077"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat4::col

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat4.h, строка 167 · function

```
Vec4<T> openvdb::OPENVDB_VERSION_NAME::math::Mat4::col(int j) const
```

AST · строки 167–171

```
169 Вызывает OPENVDB_ASSERT(j>=0 && j<4)
170 Возвращает Vec4<T>((*this)(0,j), (*this)(1,j), (*this)(2,j), (*this)(3,j))
```

<a id="sym-1869078"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat4::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat4.h, строка 176 · function

```
T & openvdb::OPENVDB_VERSION_NAME::math::Mat4::operator ()(int i,int j)
```

Границы Ctags · строки 176–181

```
178 Вызывает OPENVDB_ASSERT(i>=0 && i<4)
179 Вызывает OPENVDB_ASSERT(j>=0 && j<4)
180 Возвращает MyBase::mm[4*i+j]
```

<a id="sym-1869079"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat4::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat4.h, строка 186 · function

```
T openvdb::OPENVDB_VERSION_NAME::math::Mat4::operator ()(int i,int j) const
```

AST · строки 186–191

```
188 Вызывает OPENVDB_ASSERT(i>=0 && i<4)
189 Вызывает OPENVDB_ASSERT(j>=0 && j<4)
190 Возвращает MyBase::mm[4*i+j]
```

<a id="sym-1869080"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat4::setRows

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat4.h, строка 194 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::Mat4::setRows(const Vec4<T> & v1,const Vec4<T> & v2,const Vec4<T> & v3,const Vec4<T> & v4)
```

AST · строки 194–216

```
197 Записывает в MyBase::mm[ 0] значение v1[0]
198 Записывает в MyBase::mm[ 1] значение v1[1]
199 Записывает в MyBase::mm[ 2] значение v1[2]
200 Записывает в MyBase::mm[ 3] значение v1[3]
202 Записывает в MyBase::mm[ 4] значение v2[0]
203 Записывает в MyBase::mm[ 5] значение v2[1]
204 Записывает в MyBase::mm[ 6] значение v2[2]
205 Записывает в MyBase::mm[ 7] значение v2[3]
207 Записывает в MyBase::mm[ 8] значение v3[0]
208 Записывает в MyBase::mm[ 9] значение v3[1]
209 Записывает в MyBase::mm[10] значение v3[2]
210 Записывает в MyBase::mm[11] значение v3[3]
212 Записывает в MyBase::mm[12] значение v4[0]
213 Записывает в MyBase::mm[13] значение v4[1]
214 Записывает в MyBase::mm[14] значение v4[2]
215 Записывает в MyBase::mm[15] значение v4[3]
```

<a id="sym-1869081"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat4::setColumns

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat4.h, строка 219 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::Mat4::setColumns(const Vec4<T> & v1,const Vec4<T> & v2,const Vec4<T> & v3,const Vec4<T> & v4)
```

AST · строки 219–241

```
222 Записывает в MyBase::mm[ 0] значение v1[0]
223 Записывает в MyBase::mm[ 1] значение v2[0]
224 Записывает в MyBase::mm[ 2] значение v3[0]
225 Записывает в MyBase::mm[ 3] значение v4[0]
227 Записывает в MyBase::mm[ 4] значение v1[1]
228 Записывает в MyBase::mm[ 5] значение v2[1]
229 Записывает в MyBase::mm[ 6] значение v3[1]
230 Записывает в MyBase::mm[ 7] значение v4[1]
232 Записывает в MyBase::mm[ 8] значение v1[2]
233 Записывает в MyBase::mm[ 9] значение v2[2]
234 Записывает в MyBase::mm[10] значение v3[2]
235 Записывает в MyBase::mm[11] значение v4[2]
237 Записывает в MyBase::mm[12] значение v1[3]
238 Записывает в MyBase::mm[13] значение v2[3]
239 Записывает в MyBase::mm[14] значение v3[3]
240 Записывает в MyBase::mm[15] значение v4[3]
```

<a id="sym-1869082"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat4::setZero

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat4.h, строка 244 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::Mat4::setZero()
```

AST · строки 244–262

```
246 Записывает в MyBase::mm[ 0] значение 0
247 Записывает в MyBase::mm[ 1] значение 0
248 Записывает в MyBase::mm[ 2] значение 0
249 Записывает в MyBase::mm[ 3] значение 0
250 Записывает в MyBase::mm[ 4] значение 0
251 Записывает в MyBase::mm[ 5] значение 0
252 Записывает в MyBase::mm[ 6] значение 0
253 Записывает в MyBase::mm[ 7] значение 0
254 Записывает в MyBase::mm[ 8] значение 0
255 Записывает в MyBase::mm[ 9] значение 0
256 Записывает в MyBase::mm[10] значение 0
257 Записывает в MyBase::mm[11] значение 0
258 Записывает в MyBase::mm[12] значение 0
259 Записывает в MyBase::mm[13] значение 0
260 Записывает в MyBase::mm[14] значение 0
261 Записывает в MyBase::mm[15] значение 0
```

<a id="sym-1869083"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat4::setIdentity

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat4.h, строка 265 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::Mat4::setIdentity()
```

AST · строки 265–286

```
267 Записывает в MyBase::mm[ 0] значение 1
268 Записывает в MyBase::mm[ 1] значение 0
269 Записывает в MyBase::mm[ 2] значение 0
270 Записывает в MyBase::mm[ 3] значение 0
272 Записывает в MyBase::mm[ 4] значение 0
273 Записывает в MyBase::mm[ 5] значение 1
274 Записывает в MyBase::mm[ 6] значение 0
275 Записывает в MyBase::mm[ 7] значение 0
277 Записывает в MyBase::mm[ 8] значение 0
278 Записывает в MyBase::mm[ 9] значение 0
279 Записывает в MyBase::mm[10] значение 1
280 Записывает в MyBase::mm[11] значение 0
282 Записывает в MyBase::mm[12] значение 0
283 Записывает в MyBase::mm[13] значение 0
284 Записывает в MyBase::mm[14] значение 0
285 Записывает в MyBase::mm[15] значение 1
```

<a id="sym-1869084"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat4::setMat3

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat4.h, строка 290 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::Mat4::setMat3(const Mat3<T> & m)
```

AST · строки 290–295

```
292 Цикл — for (int i = 0; i < 3; i++)
293   Цикл — for (int j=0; j < 3; j++)
294     Записывает в MyBase::mm[i*4+j] значение m[i][j]
```

<a id="sym-1869085"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat4::getMat3

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat4.h, строка 297 · function

```
Mat3<T> openvdb::OPENVDB_VERSION_NAME::math::Mat4::getMat3() const
```

AST · строки 297–306

```
299 Объявляет — Mat3<T> m;
301 Цикл — for (int i = 0; i < 3; i++)
302   Цикл — for (int j = 0; j < 3; j++)
303     Записывает в m[i][j] значение MyBase::mm[i*4+j]
305 Возвращает m
```

<a id="sym-1869086"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat4::getTranslation

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat4.h, строка 309 · function

```
Vec3<T> openvdb::OPENVDB_VERSION_NAME::math::Mat4::getTranslation() const
```

AST · строки 309–312

```
311 Возвращает Vec3<T>(MyBase::mm[12], MyBase::mm[13], MyBase::mm[14])
```

<a id="sym-1869087"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat4::setTranslation

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat4.h, строка 314 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::Mat4::setTranslation(const Vec3<T> & t)
```

AST · строки 314–319

```
316 Записывает в MyBase::mm[12] значение t[0]
317 Записывает в MyBase::mm[13] значение t[1]
318 Записывает в MyBase::mm[14] значение t[2]
```

<a id="sym-1869088"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat4::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat4.h, строка 323 · function

```
const Mat4 & openvdb::OPENVDB_VERSION_NAME::math::Mat4::operator =(const Mat4<Source> & m)
```

Границы Ctags · строки 323–330

```
325 Объявляет — const Source *src = m.asPointer();
328 Вызывает std::copy(src, (src + this->numElements()), MyBase::mm)
329 Возвращает *this
```

<a id="sym-1869089"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat4::eq

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat4.h, строка 333 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::Mat4::eq(const Mat4 & m,T eps=1.0e-8) const
```

AST · строки 333–340

```
335 Цикл — for (int i = 0; i < 16; i++)
336   Если (!isApproxEqual(MyBase::mm[i], m.mm[i], eps))
337     Возвращает false
339 Возвращает true
```

<a id="sym-1869090"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat4::operator -

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat4.h, строка 343 · function

```
Mat4<T> openvdb::OPENVDB_VERSION_NAME::math::Mat4::operator -() const
```

AST · строки 343–351

```
345 Возвращает Mat4<T>( -MyBase::mm[ 0], -MyBase::mm[ 1], -MyBase::mm[ 2], -MyBase::mm[ 3], -MyBase::mm[ 4], -MyBase::mm[ 5], -MyBase::mm[ 6], -MyBase::mm[ 7], -MyBase::mm[ 8], -MyBase::mm[ 9], -MyBase::mm[10], -MyBase::mm[11], -MyBase::mm[12], -MyBase::mm[13], -MyBase::mm[14], -MyBase::mm[15] )
```

<a id="sym-1869091"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat4::operator *=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat4.h, строка 355 · function

```
const Mat4<T> & openvdb::OPENVDB_VERSION_NAME::math::Mat4::operator *=(S scalar)
```

Границы Ctags · строки 355–377

```
357 Обновляет MyBase::mm[ 0] операцией *= с scalar
358 Обновляет MyBase::mm[ 1] операцией *= с scalar
359 Обновляет MyBase::mm[ 2] операцией *= с scalar
360 Обновляет MyBase::mm[ 3] операцией *= с scalar
362 Обновляет MyBase::mm[ 4] операцией *= с scalar
363 Обновляет MyBase::mm[ 5] операцией *= с scalar
364 Обновляет MyBase::mm[ 6] операцией *= с scalar
365 Обновляет MyBase::mm[ 7] операцией *= с scalar
367 Обновляет MyBase::mm[ 8] операцией *= с scalar
368 Обновляет MyBase::mm[ 9] операцией *= с scalar
369 Обновляет MyBase::mm[10] операцией *= с scalar
370 Обновляет MyBase::mm[11] операцией *= с scalar
372 Обновляет MyBase::mm[12] операцией *= с scalar
373 Обновляет MyBase::mm[13] операцией *= с scalar
374 Обновляет MyBase::mm[14] операцией *= с scalar
375 Обновляет MyBase::mm[15] операцией *= с scalar
376 Возвращает *this
```

<a id="sym-1869092"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat4::operator +=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat4.h, строка 381 · function

```
const Mat4<T> & openvdb::OPENVDB_VERSION_NAME::math::Mat4::operator +=(const Mat4<S> & m1)
```

Границы Ctags · строки 381–406

```
383 Объявляет — const S* s = m1.asPointer();
385 Обновляет MyBase::mm[ 0] операцией += с s[ 0]
386 Обновляет MyBase::mm[ 1] операцией += с s[ 1]
387 Обновляет MyBase::mm[ 2] операцией += с s[ 2]
388 Обновляет MyBase::mm[ 3] операцией += с s[ 3]
390 Обновляет MyBase::mm[ 4] операцией += с s[ 4]
391 Обновляет MyBase::mm[ 5] операцией += с s[ 5]
392 Обновляет MyBase::mm[ 6] операцией += с s[ 6]
393 Обновляет MyBase::mm[ 7] операцией += с s[ 7]
395 Обновляет MyBase::mm[ 8] операцией += с s[ 8]
396 Обновляет MyBase::mm[ 9] операцией += с s[ 9]
397 Обновляет MyBase::mm[10] операцией += с s[10]
398 Обновляет MyBase::mm[11] операцией += с s[11]
400 Обновляет MyBase::mm[12] операцией += с s[12]
401 Обновляет MyBase::mm[13] операцией += с s[13]
402 Обновляет MyBase::mm[14] операцией += с s[14]
403 Обновляет MyBase::mm[15] операцией += с s[15]
405 Возвращает *this
```

<a id="sym-1869093"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat4::operator -=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat4.h, строка 410 · function

```
const Mat4<T> & openvdb::OPENVDB_VERSION_NAME::math::Mat4::operator -=(const Mat4<S> & m1)
```

Границы Ctags · строки 410–435

```
412 Объявляет — const S* s = m1.asPointer();
414 Обновляет MyBase::mm[ 0] операцией -= с s[ 0]
415 Обновляет MyBase::mm[ 1] операцией -= с s[ 1]
416 Обновляет MyBase::mm[ 2] операцией -= с s[ 2]
417 Обновляет MyBase::mm[ 3] операцией -= с s[ 3]
419 Обновляет MyBase::mm[ 4] операцией -= с s[ 4]
420 Обновляет MyBase::mm[ 5] операцией -= с s[ 5]
421 Обновляет MyBase::mm[ 6] операцией -= с s[ 6]
422 Обновляет MyBase::mm[ 7] операцией -= с s[ 7]
424 Обновляет MyBase::mm[ 8] операцией -= с s[ 8]
425 Обновляет MyBase::mm[ 9] операцией -= с s[ 9]
426 Обновляет MyBase::mm[10] операцией -= с s[10]
427 Обновляет MyBase::mm[11] операцией -= с s[11]
429 Обновляет MyBase::mm[12] операцией -= с s[12]
430 Обновляет MyBase::mm[13] операцией -= с s[13]
431 Обновляет MyBase::mm[14] операцией -= с s[14]
432 Обновляет MyBase::mm[15] операцией -= с s[15]
434 Возвращает *this
```

<a id="sym-1869094"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat4::operator *=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat4.h, строка 439 · function

```
const Mat4<T> & openvdb::OPENVDB_VERSION_NAME::math::Mat4::operator *=(const Mat4<S> & m1)
```

Границы Ctags · строки 439–469

```
441 Объявляет — Mat4<T> m0(*this);
443 Объявляет — const T* s0 = m0.asPointer();
444 Объявляет — const S* s1 = m1.asPointer();
446 Цикл — for (int i = 0; i < 4; i++)
447   Объявляет — int i4 = 4 * i;
448   Записывает в MyBase::mm[i4+0] значение static_cast<T>(s0[i4+0] * s1[ 0] + s0[i4+1] * s1[ 4] + s0[i4+2] * s1[ 8] + s0[i4+3] * s1[12])
453   Записывает в MyBase::mm[i4+1] значение static_cast<T>(s0[i4+0] * s1[ 1] + s0[i4+1] * s1[ 5] + s0[i4+2] * s1[ 9] + s0[i4+3] * s1[13])
458   Записывает в MyBase::mm[i4+2] значение static_cast<T>(s0[i4+0] * s1[ 2] + s0[i4+1] * s1[ 6] + s0[i4+2] * s1[10] + s0[i4+3] * s1[14])
463   Записывает в MyBase::mm[i4+3] значение static_cast<T>(s0[i4+0] * s1[ 3] + s0[i4+1] * s1[ 7] + s0[i4+2] * s1[11] + s0[i4+3] * s1[15])
468 Возвращает *this
```

<a id="sym-1869095"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat4::transpose

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat4.h, строка 472 · function

```
Mat4 openvdb::OPENVDB_VERSION_NAME::math::Mat4::transpose() const
```

AST · строки 472–480

```
474 Возвращает Mat4<T>( MyBase::mm[ 0], MyBase::mm[ 4], MyBase::mm[ 8], MyBase::mm[12], MyBase::mm[ 1], MyBase::mm[ 5], MyBase::mm[ 9], MyBase::mm[13], MyBase::mm[ 2], MyBase::mm[ 6], MyBase::mm[10], MyBase::mm[14], MyBase::mm[ 3], MyBase::mm[ 7], MyBase::mm[11], MyBase::mm[15] )
```

<a id="sym-1869096"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat4::inverse

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat4.h, строка 485 · function

```
Mat4 openvdb::OPENVDB_VERSION_NAME::math::Mat4::inverse(T tolerance=0) const
```

AST с фрагментами · строки 485–633

```
506 Объявляет — const Mat4<T>& m(*this);
508 Объявляет — T m0011 = m[0][0] * m[1][1];
509 Объявляет — T m0012 = m[0][0] * m[1][2];
510 Объявляет — T m0110 = m[0][1] * m[1][0];
511 Объявляет — T m0210 = m[0][2] * m[1][0];
512 Объявляет — T m0120 = m[0][1] * m[2][0];
513 Объявляет — T m0220 = m[0][2] * m[2][0];
515 Объявляет — T detA = m0011 * m[2][2] - m0012 * m[2][1] - m0110 * m[2][2] + m0210 * m[2][1] + m0120 * m[1][2] - m0220 * m[1][1];
518 Объявляет — bool hasPerspective = (!isExactlyEqual(m[0][3], T(0.0)) || !isExactlyEqual(m[1][3], T(0.0)) || !isExactlyEqual(m[2][3], T(0.0)) || !isExactlyEqual(m[3][3], T(1.0)));
524 Объявляет — T det;
525 Если (hasPerspective)
526   Записывает в det значение m[0][3] * det3(m, 1,2,3, 0,2,1) + m[1][3] * det3(m, 2,0,3, 0,2,1) + m[2][3] * det3(m, 3,0,1, 0,2,1) + m[3][3] * detA
530 Иначе
531   Записывает в det значение detA * m[3][3]
534 Объявляет — Mat4<T> inv;
535 Объявляет — bool invertible;
537 Если (isApproxEqual(det,T(0.0),tolerance))
538   Записывает в invertible значение false
540 Иначе
540   Если (isApproxEqual(detA,T(0.0),T(1e-8)))
542     Записывает в invertible значение m.invert(inv, tolerance)
544   Иначе
545     Записывает в invertible значение true
546     Записывает в detA значение 1.0 / detA
551     Записывает в inv[0][0] значение detA * ( m[1][1] * m[2][2] - m[1][2] * m[2][1])
552     Записывает в inv[0][1] значение detA * (-m[0][1] * m[2][2] + m[0][2] * m[2][1])
553     Записывает в inv[0][2] значение detA * ( m[0][1] * m[1][2] - m[0][2] * m[1][1])
555     Записывает в inv[1][0] значение detA * (-m[1][0] * m[2][2] + m[1][2] * m[2][0])
556     Записывает в inv[1][1] значение detA * ( m[0][0] * m[2][2] - m0220)
557     Записывает в inv[1][2] значение detA * ( m0210 - m0012)
559     Записывает в inv[2][0] значение detA * ( m[1][0] * m[2][1] - m[1][1] * m[2][0])
560     Записывает в inv[2][1] значение detA * ( m0120 - m[0][0] * m[2][1])
561     Записывает в inv[2][2] значение detA * ( m0011 - m0110)
563     Если (hasPerspective)
567       Объявляет — Vec3<T> r;
568       Записывает в r[0] значение m[3][0] * inv[0][0] + m[3][1] * inv[1][0] + m[3][2] * inv[2][0]
570       Записывает в r[1] значение m[3][0] * inv[0][1] + m[3][1] * inv[1][1] + m[3][2] * inv[2][1]
572       Записывает в r[2] значение m[3][0] * inv[0][2] + m[3][1] * inv[1][2] + m[3][2] * inv[2][2]
575       Объявляет — Vec3<T> p;
576       Записывает в p[0] значение inv[0][0] * m[0][3] + inv[0][1] * m[1][3] + inv[0][2] * m[2][3]
578       Записывает в p[1] значение inv[1][0] * m[0][3] + inv[1][1] * m[1][3] + inv[1][2] * m[2][3]
580       Записывает в p[2] значение inv[2][0] * m[0][3] + inv[2][1] * m[1][3] + inv[2][2] * m[2][3]
583       Объявляет — T h = m[3][3] - p.dot(Vec3<T>(m[3][0],m[3][1],m[3][2]));
584       Если (isApproxEqual(h,T(0.0),tolerance))
585         Записывает в invertible значение false
587       Иначе
588         Записывает в h значение 1.0 / h
593         Записывает в inv[3][3] значение h
594         Записывает в inv[3][0] значение -h * r[0]
595         Записывает в inv[3][1] значение -h * r[1]
596         Записывает в inv[3][2] значение -h * r[2]
598         Записывает в inv[0][3] значение -h * p[0]
599         Записывает в inv[1][3] значение -h * p[1]
600         Записывает в inv[2][3] значение -h * p[2]
605         Обновляет p операцией *= с h
606         Обновляет inv[0][0] операцией += с p[0] * r[0]
607         Обновляет inv[0][1] операцией += с p[0] * r[1]
608         Обновляет inv[0][2] операцией += с p[0] * r[2]
609         Обновляет inv[1][0] операцией += с p[1] * r[0]
610         Обновляет inv[1][1] операцией += с p[1] * r[1]
611         Обновляет inv[1][2] операцией += с p[1] * r[2]
612         Обновляет inv[2][0] операцией += с p[2] * r[0]
613         Обновляет inv[2][1] операцией += с p[2] * r[1]
614         Обновляет inv[2][2] операцией += с p[2] * r[2]
616     Иначе
618       Записывает в inv[3][0] значение - (m[3][0] * inv[0][0] + m[3][1] * inv[1][0] + m[3][2] * inv[2][0])
620       Записывает в inv[3][1] значение - (m[3][0] * inv[0][1] + m[3][1] * inv[1][1] + m[3][2] * inv[2][1])
622       Записывает в inv[3][2] значение - (m[3][0] * inv[0][2] + m[3][1] * inv[1][2] + m[3][2] * inv[2][2])
624       Записывает в inv[0][3] значение 0.0
625       Записывает в inv[1][3] значение 0.0
626       Записывает в inv[2][3] значение 0.0
627       Записывает в inv[3][3] значение 1.0
631 Если (!invertible)
631   Вызывает OPENVDB_THROW(ArithmeticError, "Inversion of singular 4x4 matrix")
632 Возвращает inv
```

<a id="sym-1869097"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat4::det

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat4.h, строка 637 · function

```
T openvdb::OPENVDB_VERSION_NAME::math::Mat4::det() const
```

AST · строки 637–664

```
639 Объявляет — const T *ap;
640 Объявляет — Mat3<T> submat;
641 Объявляет — T det;
642 Объявляет — T *sp;
643 Объявляет — int i, j, k, sign;
645 Записывает в det значение 0
646 Записывает в sign значение 1
647 Цикл — for (i = 0; i < 4; i++)
648   Записывает в ap значение &MyBase::mm[ 0]
649   Записывает в sp значение submat.asPointer()
650   Цикл — for (j = 0; j < 4; j++)
651     Цикл — for (k = 0; k < 4; k++)
652       Если ((k != i) && (j != 0))
653         Записывает в *sp++ значение *ap
655       Операция — ap++
659   Обновляет det операцией += с T(sign) * MyBase::mm[i] * submat.det()
660   Записывает в sign значение -sign
663 Возвращает det
```

<a id="sym-1869098"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat4::translation

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat4.h, строка 667 · function

```
Mat4 openvdb::OPENVDB_VERSION_NAME::math::Mat4::translation(const Vec3d & v)
```

AST · строки 667–674

```
669 Возвращает Mat4( T(1), T(0), T(0), T(0), T(0), T(1), T(0), T(0), T(0), T(0), T(1), T(0), T(v.x()), T(v.y()),T(v.z()), T(1))
```

<a id="sym-1869099"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat4::setToTranslation

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat4.h, строка 678 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::Mat4::setToTranslation(const Vec3<T0> & v)
```

AST · строки 678–699

```
680 Записывает в MyBase::mm[ 0] значение 1
681 Записывает в MyBase::mm[ 1] значение 0
682 Записывает в MyBase::mm[ 2] значение 0
683 Записывает в MyBase::mm[ 3] значение 0
685 Записывает в MyBase::mm[ 4] значение 0
686 Записывает в MyBase::mm[ 5] значение 1
687 Записывает в MyBase::mm[ 6] значение 0
688 Записывает в MyBase::mm[ 7] значение 0
690 Записывает в MyBase::mm[ 8] значение 0
691 Записывает в MyBase::mm[ 9] значение 0
692 Записывает в MyBase::mm[10] значение 1
693 Записывает в MyBase::mm[11] значение 0
695 Записывает в MyBase::mm[12] значение v.x()
696 Записывает в MyBase::mm[13] значение v.y()
697 Записывает в MyBase::mm[14] значение v.z()
698 Записывает в MyBase::mm[15] значение 1
```

<a id="sym-1869100"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat4::preTranslate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat4.h, строка 703 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::Mat4::preTranslate(const Vec3<T0> & tr)
```

AST · строки 703–710

```
705 Объявляет — Vec3<T> tmp(tr.x(), tr.y(), tr.z());
706 Объявляет — Mat4<T> Tr = Mat4<T>::translation(tmp);
708 Записывает в *this значение Tr * (*this)
```

<a id="sym-1869101"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat4::postTranslate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat4.h, строка 714 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::Mat4::postTranslate(const Vec3<T0> & tr)
```

AST · строки 714–721

```
716 Объявляет — Vec3<T> tmp(tr.x(), tr.y(), tr.z());
717 Объявляет — Mat4<T> Tr = Mat4<T>::translation(tmp);
719 Записывает в *this значение (*this) * Tr
```

<a id="sym-1869102"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat4::setToScale

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat4.h, строка 726 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::Mat4::setToScale(const Vec3<T0> & v)
```

AST · строки 726–732

```
728 Вызывает this->setIdentity()
729 Записывает в MyBase::mm[ 0] значение v.x()
730 Записывает в MyBase::mm[ 5] значение v.y()
731 Записывает в MyBase::mm[10] значение v.z()
```

<a id="sym-1869103"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat4::preScale

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat4.h, строка 736 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::Mat4::preScale(const Vec3<T0> & v)
```

AST · строки 736–752

```
738 Обновляет MyBase::mm[ 0] операцией *= с v.x()
739 Обновляет MyBase::mm[ 1] операцией *= с v.x()
740 Обновляет MyBase::mm[ 2] операцией *= с v.x()
741 Обновляет MyBase::mm[ 3] операцией *= с v.x()
743 Обновляет MyBase::mm[ 4] операцией *= с v.y()
744 Обновляет MyBase::mm[ 5] операцией *= с v.y()
745 Обновляет MyBase::mm[ 6] операцией *= с v.y()
746 Обновляет MyBase::mm[ 7] операцией *= с v.y()
748 Обновляет MyBase::mm[ 8] операцией *= с v.z()
749 Обновляет MyBase::mm[ 9] операцией *= с v.z()
750 Обновляет MyBase::mm[10] операцией *= с v.z()
751 Обновляет MyBase::mm[11] операцией *= с v.z()
```

<a id="sym-1869104"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat4::postScale

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat4.h, строка 758 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::Mat4::postScale(const Vec3<T0> & v)
```

AST · строки 758–777

```
761 Обновляет MyBase::mm[ 0] операцией *= с v.x()
762 Обновляет MyBase::mm[ 1] операцией *= с v.y()
763 Обновляет MyBase::mm[ 2] операцией *= с v.z()
765 Обновляет MyBase::mm[ 4] операцией *= с v.x()
766 Обновляет MyBase::mm[ 5] операцией *= с v.y()
767 Обновляет MyBase::mm[ 6] операцией *= с v.z()
769 Обновляет MyBase::mm[ 8] операцией *= с v.x()
770 Обновляет MyBase::mm[ 9] операцией *= с v.y()
771 Обновляет MyBase::mm[10] операцией *= с v.z()
773 Обновляет MyBase::mm[12] операцией *= с v.x()
774 Обновляет MyBase::mm[13] операцией *= с v.y()
775 Обновляет MyBase::mm[14] операцией *= с v.z()
```

<a id="sym-1869105"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat4::setToRotation

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat4.h, строка 783 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::Mat4::setToRotation(Axis axis,T angle)
```

AST · строки 783–783

```
783 Записывает в *this значение rotation<Mat4<T> >(axis, angle)
```

<a id="sym-1869106"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat4::setToRotation

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat4.h, строка 788 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::Mat4::setToRotation(const Vec3<T> & axis,T angle)
```

AST · строки 788–788

```
788 Записывает в *this значение rotation<Mat4<T> >(axis, angle)
```

<a id="sym-1869107"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat4::setToRotation

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat4.h, строка 792 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::Mat4::setToRotation(const Vec3<T> & v1,const Vec3<T> & v2)
```

AST · строки 792–792

```
792 Записывает в *this значение rotation<Mat4<T> >(v1, v2)
```

<a id="sym-1869108"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat4::preRotate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat4.h, строка 797 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::Mat4::preRotate(Axis axis,T angle)
```

AST · строки 797–874

```
799 Вызывает OPENVDB_ASSERT(axis==X_AXIS || axis==Y_AXIS || axis==Z_AXIS)
801 Объявляет — T c = static_cast<T>(cos(angle));
802 Объявляет — T s = -static_cast<T>(sin(angle));
804 Выбор ветви — switch (axis)
806   Ветка X_AXIS
808     Объявляет — T a4, a5, a6, a7;
810     Записывает в a4 значение c * MyBase::mm[ 4] - s * MyBase::mm[ 8]
811     Записывает в a5 значение c * MyBase::mm[ 5] - s * MyBase::mm[ 9]
812     Записывает в a6 значение c * MyBase::mm[ 6] - s * MyBase::mm[10]
813     Записывает в a7 значение c * MyBase::mm[ 7] - s * MyBase::mm[11]
816     Записывает в MyBase::mm[ 8] значение s * MyBase::mm[ 4] + c * MyBase::mm[ 8]
817     Записывает в MyBase::mm[ 9] значение s * MyBase::mm[ 5] + c * MyBase::mm[ 9]
818     Записывает в MyBase::mm[10] значение s * MyBase::mm[ 6] + c * MyBase::mm[10]
819     Записывает в MyBase::mm[11] значение s * MyBase::mm[ 7] + c * MyBase::mm[11]
821     Записывает в MyBase::mm[ 4] значение a4
822     Записывает в MyBase::mm[ 5] значение a5
823     Записывает в MyBase::mm[ 6] значение a6
824     Записывает в MyBase::mm[ 7] значение a7
826     Выходит из ближайшего цикла или switch — break;
828   Ветка Y_AXIS
830     Объявляет — T a0, a1, a2, a3;
832     Записывает в a0 значение c * MyBase::mm[ 0] + s * MyBase::mm[ 8]
833     Записывает в a1 значение c * MyBase::mm[ 1] + s * MyBase::mm[ 9]
834     Записывает в a2 значение c * MyBase::mm[ 2] + s * MyBase::mm[10]
835     Записывает в a3 значение c * MyBase::mm[ 3] + s * MyBase::mm[11]
837     Записывает в MyBase::mm[ 8] значение -s * MyBase::mm[ 0] + c * MyBase::mm[ 8]
838     Записывает в MyBase::mm[ 9] значение -s * MyBase::mm[ 1] + c * MyBase::mm[ 9]
839     Записывает в MyBase::mm[10] значение -s * MyBase::mm[ 2] + c * MyBase::mm[10]
840     Записывает в MyBase::mm[11] значение -s * MyBase::mm[ 3] + c * MyBase::mm[11]
843     Записывает в MyBase::mm[ 0] значение a0
844     Записывает в MyBase::mm[ 1] значение a1
845     Записывает в MyBase::mm[ 2] значение a2
846     Записывает в MyBase::mm[ 3] значение a3
848     Выходит из ближайшего цикла или switch — break;
850   Ветка Z_AXIS
852     Объявляет — T a0, a1, a2, a3;
854     Записывает в a0 значение c * MyBase::mm[ 0] - s * MyBase::mm[ 4]
855     Записывает в a1 значение c * MyBase::mm[ 1] - s * MyBase::mm[ 5]
856     Записывает в a2 значение c * MyBase::mm[ 2] - s * MyBase::mm[ 6]
857     Записывает в a3 значение c * MyBase::mm[ 3] - s * MyBase::mm[ 7]
859     Записывает в MyBase::mm[ 4] значение s * MyBase::mm[ 0] + c * MyBase::mm[ 4]
860     Записывает в MyBase::mm[ 5] значение s * MyBase::mm[ 1] + c * MyBase::mm[ 5]
861     Записывает в MyBase::mm[ 6] значение s * MyBase::mm[ 2] + c * MyBase::mm[ 6]
862     Записывает в MyBase::mm[ 7] значение s * MyBase::mm[ 3] + c * MyBase::mm[ 7]
864     Записывает в MyBase::mm[ 0] значение a0
865     Записывает в MyBase::mm[ 1] значение a1
866     Записывает в MyBase::mm[ 2] значение a2
867     Записывает в MyBase::mm[ 3] значение a3
869     Выходит из ближайшего цикла или switch — break;
871   Ветка default
872     Вызывает OPENVDB_ASSERT(axis==X_AXIS || axis==Y_AXIS || axis==Z_AXIS)
```

<a id="sym-1869109"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat4::postRotate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat4.h, строка 880 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::Mat4::postRotate(Axis axis,T angle)
```

AST · строки 880–955

```
882 Объявляет — T c = static_cast<T>(cos(angle));
883 Объявляет — T s = -static_cast<T>(sin(angle));
885 Выбор ветви — switch (axis)
887   Ветка X_AXIS
889     Объявляет — T a2, a6, a10, a14;
891     Записывает в a2 значение c * MyBase::mm[ 2] - s * MyBase::mm[ 1]
892     Записывает в a6 значение c * MyBase::mm[ 6] - s * MyBase::mm[ 5]
893     Записывает в a10 значение c * MyBase::mm[10] - s * MyBase::mm[ 9]
894     Записывает в a14 значение c * MyBase::mm[14] - s * MyBase::mm[13]
897     Записывает в MyBase::mm[ 1] значение c * MyBase::mm[ 1] + s * MyBase::mm[ 2]
898     Записывает в MyBase::mm[ 5] значение c * MyBase::mm[ 5] + s * MyBase::mm[ 6]
899     Записывает в MyBase::mm[ 9] значение c * MyBase::mm[ 9] + s * MyBase::mm[10]
900     Записывает в MyBase::mm[13] значение c * MyBase::mm[13] + s * MyBase::mm[14]
902     Записывает в MyBase::mm[ 2] значение a2
903     Записывает в MyBase::mm[ 6] значение a6
904     Записывает в MyBase::mm[10] значение a10
905     Записывает в MyBase::mm[14] значение a14
907     Выходит из ближайшего цикла или switch — break;
909   Ветка Y_AXIS
911     Объявляет — T a2, a6, a10, a14;
913     Записывает в a2 значение c * MyBase::mm[ 2] + s * MyBase::mm[ 0]
914     Записывает в a6 значение c * MyBase::mm[ 6] + s * MyBase::mm[ 4]
915     Записывает в a10 значение c * MyBase::mm[10] + s * MyBase::mm[ 8]
916     Записывает в a14 значение c * MyBase::mm[14] + s * MyBase::mm[12]
918     Записывает в MyBase::mm[ 0] значение c * MyBase::mm[ 0] - s * MyBase::mm[ 2]
919     Записывает в MyBase::mm[ 4] значение c * MyBase::mm[ 4] - s * MyBase::mm[ 6]
920     Записывает в MyBase::mm[ 8] значение c * MyBase::mm[ 8] - s * MyBase::mm[10]
921     Записывает в MyBase::mm[12] значение c * MyBase::mm[12] - s * MyBase::mm[14]
923     Записывает в MyBase::mm[ 2] значение a2
924     Записывает в MyBase::mm[ 6] значение a6
925     Записывает в MyBase::mm[10] значение a10
926     Записывает в MyBase::mm[14] значение a14
928     Выходит из ближайшего цикла или switch — break;
930   Ветка Z_AXIS
932     Объявляет — T a1, a5, a9, a13;
934     Записывает в a1 значение c * MyBase::mm[ 1] - s * MyBase::mm[ 0]
935     Записывает в a5 значение c * MyBase::mm[ 5] - s * MyBase::mm[ 4]
936     Записывает в a9 значение c * MyBase::mm[ 9] - s * MyBase::mm[ 8]
937     Записывает в a13 значение c * MyBase::mm[13] - s * MyBase::mm[12]
939     Записывает в MyBase::mm[ 0] значение c * MyBase::mm[ 0] + s * MyBase::mm[ 1]
940     Записывает в MyBase::mm[ 4] значение c * MyBase::mm[ 4] + s * MyBase::mm[ 5]
941     Записывает в MyBase::mm[ 8] значение c * MyBase::mm[ 8] + s * MyBase::mm[ 9]
942     Записывает в MyBase::mm[12] значение c * MyBase::mm[12] + s * MyBase::mm[13]
944     Записывает в MyBase::mm[ 1] значение a1
945     Записывает в MyBase::mm[ 5] значение a5
946     Записывает в MyBase::mm[ 9] значение a9
947     Записывает в MyBase::mm[13] значение a13
950     Выходит из ближайшего цикла или switch — break;
952   Ветка default
953     Вызывает OPENVDB_ASSERT(axis==X_AXIS || axis==Y_AXIS || axis==Z_AXIS)
```

<a id="sym-1869110"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat4::setToShear

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat4.h, строка 961 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::Mat4::setToShear(Axis axis0,Axis axis1,T shearby)
```

AST · строки 961–964

```
963 Записывает в *this значение shear<Mat4<T> >(axis0, axis1, shearby)
```

<a id="sym-1869111"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat4::preShear

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat4.h, строка 969 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::Mat4::preShear(Axis axis0,Axis axis1,T shear)
```

AST · строки 969–979

```
971 Объявляет — int index0 = static_cast<int>(axis0);
972 Объявляет — int index1 = static_cast<int>(axis1);
975 Обновляет MyBase::mm[index1 * 4 + 0] операцией += с shear * MyBase::mm[index0 * 4 + 0]
976 Обновляет MyBase::mm[index1 * 4 + 1] операцией += с shear * MyBase::mm[index0 * 4 + 1]
977 Обновляет MyBase::mm[index1 * 4 + 2] операцией += с shear * MyBase::mm[index0 * 4 + 2]
978 Обновляет MyBase::mm[index1 * 4 + 3] операцией += с shear * MyBase::mm[index0 * 4 + 3]
```

<a id="sym-1869112"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat4::postShear

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat4.h, строка 984 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::Mat4::postShear(Axis axis0,Axis axis1,T shear)
```

AST · строки 984–995

```
986 Объявляет — int index0 = static_cast<int>(axis0);
987 Объявляет — int index1 = static_cast<int>(axis1);
990 Обновляет MyBase::mm[index0 + 0] операцией += с shear * MyBase::mm[index1 + 0]
991 Обновляет MyBase::mm[index0 + 4] операцией += с shear * MyBase::mm[index1 + 4]
992 Обновляет MyBase::mm[index0 + 8] операцией += с shear * MyBase::mm[index1 + 8]
993 Обновляет MyBase::mm[index0 + 12] операцией += с shear * MyBase::mm[index1 + 12]
```

<a id="sym-1869113"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat4::transform

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat4.h, строка 999 · function

```
Vec4<T0> openvdb::OPENVDB_VERSION_NAME::math::Mat4::transform(const Vec4<T0> & v) const
```

AST · строки 999–1002

```
1001 Возвращает static_cast< Vec4<T0> >(v * *this)
```

<a id="sym-1869114"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat4::transform

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat4.h, строка 1006 · function

```
Vec3<T0> openvdb::OPENVDB_VERSION_NAME::math::Mat4::transform(const Vec3<T0> & v) const
```

AST · строки 1006–1009

```
1008 Возвращает static_cast< Vec3<T0> >(v * *this)
```

<a id="sym-1869115"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat4::pretransform

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat4.h, строка 1013 · function

```
Vec4<T0> openvdb::OPENVDB_VERSION_NAME::math::Mat4::pretransform(const Vec4<T0> & v) const
```

AST · строки 1013–1016

```
1015 Возвращает static_cast< Vec4<T0> >(*this * v)
```

<a id="sym-1869116"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat4::pretransform

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat4.h, строка 1020 · function

```
Vec3<T0> openvdb::OPENVDB_VERSION_NAME::math::Mat4::pretransform(const Vec3<T0> & v) const
```

AST · строки 1020–1023

```
1022 Возвращает static_cast< Vec3<T0> >(*this * v)
```

<a id="sym-1869117"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat4::transformH

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat4.h, строка 1027 · function

```
Vec3<T0> openvdb::OPENVDB_VERSION_NAME::math::Mat4::transformH(const Vec3<T0> & p) const
```

AST · строки 1027–1045

```
1029 Объявляет — T0 w;
1032 Записывает в w значение static_cast<T0>(p[0] * MyBase::mm[ 3] + p[1] * MyBase::mm[ 7] + p[2] * MyBase::mm[11] + MyBase::mm[15])
1035 Если ( !isExactlyEqual(w , 0.0) )
1036   Возвращает Vec3<T0>(static_cast<T0>((p[0] * MyBase::mm[ 0] + p[1] * MyBase::mm[ 4] + p[2] * MyBase::mm[ 8] + MyBase::mm[12]) / w), static_cast<T0>((p[0] * MyBase::mm[ 1] + p[1] * MyBase::mm[ 5] + p[2] * MyBase::mm[ 9] + MyBase::mm[13]) / w), static_cast<T0>((p[0] * MyBase::mm[ 2] + p[1] * MyBase::mm[ 6] + p[2] * MyBase::mm[10] + MyBase::mm[14]) / w))
1044 Возвращает Vec3<T0>(0, 0, 0)
```

<a id="sym-1869118"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat4::pretransformH

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat4.h, строка 1049 · function

```
Vec3<T0> openvdb::OPENVDB_VERSION_NAME::math::Mat4::pretransformH(const Vec3<T0> & p) const
```

AST · строки 1049–1066

```
1051 Объявляет — T0 w;
1054 Записывает в w значение p[0] * MyBase::mm[12] + p[1] * MyBase::mm[13] + p[2] * MyBase::mm[14] + MyBase::mm[15]
1056 Если ( !isExactlyEqual(w , 0.0) )
1057   Возвращает Vec3<T0>(static_cast<T0>((p[0] * MyBase::mm[ 0] + p[1] * MyBase::mm[ 1] + p[2] * MyBase::mm[ 2] + MyBase::mm[ 3]) / w), static_cast<T0>((p[0] * MyBase::mm[ 4] + p[1] * MyBase::mm[ 5] + p[2] * MyBase::mm[ 6] + MyBase::mm[ 7]) / w), static_cast<T0>((p[0] * MyBase::mm[ 8] + p[1] * MyBase::mm[ 9] + p[2] * MyBase::mm[10] + MyBase::mm[11]) / w))
1065 Возвращает Vec3<T0>(0, 0, 0)
```

<a id="sym-1869119"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat4::transform3x3

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat4.h, строка 1070 · function

```
Vec3<T0> openvdb::OPENVDB_VERSION_NAME::math::Mat4::transform3x3(const Vec3<T0> & v) const
```

AST · строки 1070–1076

```
1072 Возвращает Vec3<T0>( static_cast<T0>(v[0] * MyBase::mm[ 0] + v[1] * MyBase::mm[ 4] + v[2] * MyBase::mm[ 8]), static_cast<T0>(v[0] * MyBase::mm[ 1] + v[1] * MyBase::mm[ 5] + v[2] * MyBase::mm[ 9]), static_cast<T0>(v[0] * MyBase::mm[ 2] + v[1] * MyBase::mm[ 6] + v[2] * MyBase::mm[10]))
```

<a id="sym-1869120"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat4::invert

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat4.h, строка 1080 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::math::Mat4::invert(Mat4<T> & inverse,T tolerance) const
```

[Разбор связанной реализации](symbols-1870.md#sym-1869135)

<a id="sym-1869121"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat4::det2

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat4.h, строка 1082 · function

```
T openvdb::OPENVDB_VERSION_NAME::math::Mat4::det2(const Mat4<T> & a,int i0,int i1,int j0,int j1) const
```

AST · строки 1082–1086

```
1083 Объявляет — int i0row = i0 * 4;
1084 Объявляет — int i1row = i1 * 4;
1085 Возвращает a.mm[i0row+j0]*a.mm[i1row+j1] - a.mm[i0row+j1]*a.mm[i1row+j0]
```

<a id="sym-1869122"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat4::det3

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat4.h, строка 1088 · function

```
T openvdb::OPENVDB_VERSION_NAME::math::Mat4::det3(const Mat4<T> & a,int i0,int i1,int i2,int j0,int j1,int j2) const
```

AST · строки 1088–1094

```
1090 Объявляет — int i0row = i0 * 4;
1091 Возвращает a.mm[i0row+j0]*det2(a, i1,i2, j1,j2) + a.mm[i0row+j1]*det2(a, i1,i2, j2,j0) + a.mm[i0row+j2]*det2(a, i1,i2, j0,j1)
```

<a id="sym-1869123"></a>

## openvdb::OPENVDB_VERSION_NAME::math::operator ==

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat4.h, строка 1101 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::operator ==(const Mat4<T0> & m0,const Mat4<T1> & m1)
```

AST · строки 1101–1108

```
1103 Объявляет — const T0 *t0 = m0.asPointer();
1104 Объявляет — const T1 *t1 = m1.asPointer();
1106 Цикл — for (int i=0; i<16; ++i)
1106   Если (!isExactlyEqual(t0[i], t1[i]))
1106     Возвращает false
1107 Возвращает true
```

<a id="sym-1869124"></a>

## openvdb::OPENVDB_VERSION_NAME::math::operator !=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat4.h, строка 1113 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::operator !=(const Mat4<T0> & m0,const Mat4<T1> & m1)
```

AST · строки 1113–1113

```
1113 Возвращает !(m0 == m1)
```

<a id="sym-1869125"></a>

## openvdb::OPENVDB_VERSION_NAME::math::operator *

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat4.h, строка 1118 · function

```
Mat4<typename promote<S,T>::type> openvdb::OPENVDB_VERSION_NAME::math::operator *(S scalar,const Mat4<T> & m)
```

AST · строки 1118–1121

```
1120 Возвращает m*scalar
```

<a id="sym-1869126"></a>

## openvdb::OPENVDB_VERSION_NAME::math::operator *

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat4.h, строка 1126 · function

```
Mat4<typename promote<S,T>::type> openvdb::OPENVDB_VERSION_NAME::math::operator *(const Mat4<T> & m,S scalar)
```

AST · строки 1126–1131

```
1128 Объявляет — Mat4<typename promote<S, T>::type> result(m);
1129 Обновляет result операцией *= с scalar
1130 Возвращает result
```

<a id="sym-1869127"></a>

## openvdb::OPENVDB_VERSION_NAME::math::operator *

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat4.h, строка 1137 · function

```
Vec4<typename promote<T,MT>::type> openvdb::OPENVDB_VERSION_NAME::math::operator *(const Mat4<MT> & _m,const Vec4<T> & _v)
```

AST · строки 1137–1146

```
1140 Объявляет — MT const *m = _m.asPointer();
1141 Возвращает Vec4<typename promote<T, MT>::type>( _v[0]*m[0] + _v[1]*m[1] + _v[2]*m[2] + _v[3]*m[3], _v[0]*m[4] + _v[1]*m[5] + _v[2]*m[6] + _v[3]*m[7], _v[0]*m[8] + _v[1]*m[9] + _v[2]*m[10] + _v[3]*m[11], _v[0]*m[12] + _v[1]*m[13] + _v[2]*m[14] + _v[3]*m[15])
```

<a id="sym-1869128"></a>

## openvdb::OPENVDB_VERSION_NAME::math::operator *

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat4.h, строка 1152 · function

```
Vec4<typename promote<T,MT>::type> openvdb::OPENVDB_VERSION_NAME::math::operator *(const Vec4<T> & _v,const Mat4<MT> & _m)
```

AST · строки 1152–1161

```
1155 Объявляет — MT const *m = _m.asPointer();
1156 Возвращает Vec4<typename promote<T, MT>::type>( _v[0]*m[0] + _v[1]*m[4] + _v[2]*m[8] + _v[3]*m[12], _v[0]*m[1] + _v[1]*m[5] + _v[2]*m[9] + _v[3]*m[13], _v[0]*m[2] + _v[1]*m[6] + _v[2]*m[10] + _v[3]*m[14], _v[0]*m[3] + _v[1]*m[7] + _v[2]*m[11] + _v[3]*m[15])
```

<a id="sym-1869129"></a>

## openvdb::OPENVDB_VERSION_NAME::math::operator *

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat4.h, строка 1167 · function

```
Vec3<typename promote<T,MT>::type> openvdb::OPENVDB_VERSION_NAME::math::operator *(const Mat4<MT> & _m,const Vec3<T> & _v)
```

AST · строки 1167–1174

```
1169 Объявляет — MT const *m = _m.asPointer();
1170 Возвращает Vec3<typename promote<T, MT>::type>( _v[0]*m[0] + _v[1]*m[1] + _v[2]*m[2] + m[3], _v[0]*m[4] + _v[1]*m[5] + _v[2]*m[6] + m[7], _v[0]*m[8] + _v[1]*m[9] + _v[2]*m[10] + m[11])
```

<a id="sym-1869130"></a>

## openvdb::OPENVDB_VERSION_NAME::math::operator *

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat4.h, строка 1180 · function

```
Vec3<typename promote<T,MT>::type> openvdb::OPENVDB_VERSION_NAME::math::operator *(const Vec3<T> & _v,const Mat4<MT> & _m)
```

AST · строки 1180–1187

```
1182 Объявляет — MT const *m = _m.asPointer();
1183 Возвращает Vec3<typename promote<T, MT>::type>( _v[0]*m[0] + _v[1]*m[4] + _v[2]*m[8] + m[12], _v[0]*m[1] + _v[1]*m[5] + _v[2]*m[9] + m[13], _v[0]*m[2] + _v[1]*m[6] + _v[2]*m[10] + m[14])
```

<a id="sym-1869131"></a>

## openvdb::OPENVDB_VERSION_NAME::math::operator +

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat4.h, строка 1193 · function

```
Mat4<typename promote<T0,T1>::type> openvdb::OPENVDB_VERSION_NAME::math::operator +(const Mat4<T0> & m0,const Mat4<T1> & m1)
```

AST · строки 1193–1198

```
1195 Объявляет — Mat4<typename promote<T0, T1>::type> result(m0);
1196 Обновляет result операцией += с m1
1197 Возвращает result
```

<a id="sym-1869132"></a>

## openvdb::OPENVDB_VERSION_NAME::math::operator -

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat4.h, строка 1204 · function

```
Mat4<typename promote<T0,T1>::type> openvdb::OPENVDB_VERSION_NAME::math::operator -(const Mat4<T0> & m0,const Mat4<T1> & m1)
```

AST · строки 1204–1209

```
1206 Объявляет — Mat4<typename promote<T0, T1>::type> result(m0);
1207 Обновляет result операцией -= с m1
1208 Возвращает result
```

<a id="sym-1869133"></a>

## openvdb::OPENVDB_VERSION_NAME::math::operator *

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat4.h, строка 1215 · function

```
Mat4<typename promote<T0,T1>::type> openvdb::OPENVDB_VERSION_NAME::math::operator *(const Mat4<T0> & m0,const Mat4<T1> & m1)
```

AST · строки 1215–1220

```
1217 Объявляет — Mat4<typename promote<T0, T1>::type> result(m0);
1218 Обновляет result операцией *= с m1
1219 Возвращает result
```

<a id="sym-1869134"></a>

## openvdb::OPENVDB_VERSION_NAME::math::transformNormal

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat4.h, строка 1227 · function

```
Vec3<T1> openvdb::OPENVDB_VERSION_NAME::math::transformNormal(const Mat4<T0> & m,const Vec3<T1> & n)
```

AST · строки 1227–1233

```
1229 Возвращает Vec3<T1>( static_cast<T1>(m[0][0]*n[0] + m[0][1]*n[1] + m[0][2]*n[2]), static_cast<T1>(m[1][0]*n[0] + m[1][1]*n[1] + m[1][2]*n[2]), static_cast<T1>(m[2][0]*n[0] + m[2][1]*n[1] + m[2][2]*n[2]))
```

<a id="sym-1869135"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mat4::invert

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat4.h, строка 1238 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::Mat4::invert(Mat4<T> & inverse,T tolerance) const
```

AST · строки 1238–1302

```
1240 Объявляет — Mat4<T> temp(*this);
1241 Вызывает inverse.setIdentity()
1244 Объявляет — double det = 1.0;
1245 Цикл — for (int i = 0; i < 4; ++i)
1246   Объявляет — int row = i;
1247   Объявляет — double max = fabs(temp[i][i]);
1249   Цикл — for (int k = i+1; k < 4; ++k)
1250     Если (fabs(temp[k][i]) > max)
1251       Записывает в row значение k
1252       Записывает в max значение fabs(temp[k][i])
1256   Если (isExactlyEqual(max, 0.0))
1256     Возвращает false
1259   Если (row != i)
1260     Записывает в det значение -det
1261     Цикл — for (int k = 0; k < 4; ++k)
1262       Вызывает std::swap(temp[row][k], temp[i][k])
1263       Вызывает std::swap(inverse[row][k], inverse[i][k])
1267   Объявляет — double pivot = temp[i][i];
1268   Обновляет det операцией *= с pivot
1271   Цикл — for (int k = 0; k < 4; ++k)
1272     Обновляет temp[i][k] операцией /= с pivot
1273     Обновляет inverse[i][k] операцией /= с pivot
1277   Цикл — for (int j = i+1; j < 4; ++j)
1278     Объявляет — double t = temp[j][i];
1279     Если (!isExactlyEqual(t, 0.0))
1281       Цикл — for (int k = 0; k < 4; ++k)
1282         Обновляет temp[j][k] операцией -= с temp[i][k] * t
1283         Обновляет inverse[j][k] операцией -= с inverse[i][k] * t
1290 Цикл — for (int i = 3; i > 0; --i)
1291   Цикл — for (int j = 0; j < i; ++j)
1292     Объявляет — double t = temp[j][i];
1294     Если (!isExactlyEqual(t, 0.0))
1295       Цикл — for (int k = 0; k < 4; ++k)
1296         Обновляет inverse[j][k] операцией -= с inverse[i][k]*t
1301 Возвращает det*det >= tolerance*tolerance
```

<a id="sym-1869136"></a>

## openvdb::OPENVDB_VERSION_NAME::math::isAffine

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat4.h, строка 1305 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::isAffine(const Mat4<T> & m)
```

AST · строки 1305–1307

```
1306 Возвращает (m.col(3) == Vec4<T>(0, 0, 0, 1))
```

<a id="sym-1869137"></a>

## openvdb::OPENVDB_VERSION_NAME::math::hasTranslation

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat4.h, строка 1310 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::hasTranslation(const Mat4<T> & m)
```

AST · строки 1310–1312

```
1311 Возвращает (m.row(3) != Vec4<T>(0, 0, 0, 1))
```

<a id="sym-1869138"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Abs

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat4.h, строка 1316 · function

```
Mat4<T> openvdb::OPENVDB_VERSION_NAME::math::Abs(const Mat4<T> & m)
```

AST · строки 1316–1323

```
1318 Объявляет — Mat4<T> out;
1319 Объявляет — const T* ip = m.asPointer();
1320 Объявляет — T* op = out.asPointer();
1321 Цикл — for (unsigned i = 0; i < 16; ++i, ++op, ++ip)
1321   Записывает в *op значение math::Abs(*ip)
1322 Возвращает out
```

<a id="sym-1869139"></a>

## openvdb::OPENVDB_VERSION_NAME::math::cwiseAdd

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat4.h, строка 1327 · function

```
Mat4<Type1> openvdb::OPENVDB_VERSION_NAME::math::cwiseAdd(const Mat4<Type1> & m,const Type2 s)
```

AST с фрагментами · строки 1327–1338

```
1329 Объявляет — Mat4<Type1> out;
1330 Объявляет — const Type1* ip = m.asPointer();
1331 Объявляет — Type1* op = out.asPointer();
1332 Цикл — for (unsigned i = 0; i < 16; ++i, ++op, ++ip)
1333   Объявляет — OPENVDB_NO_TYPE_CONVERSION_WARNING_BEGIN *op = *ip + s;
1335   Операция — OPENVDB_NO_TYPE_CONVERSION_WARNING_END
1337 Возвращает out
```

<a id="sym-1869140"></a>

## openvdb::OPENVDB_VERSION_NAME::math::cwiseLessThan

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat4.h, строка 1342 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::cwiseLessThan(const Mat4<T> & m0,const Mat4<T> & m1)
```

AST · строки 1342–1345

```
1344 Возвращает cwiseLessThan<4, T>(m0, m1)
```

<a id="sym-1869141"></a>

## openvdb::OPENVDB_VERSION_NAME::math::cwiseGreaterThan

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat4.h, строка 1349 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::cwiseGreaterThan(const Mat4<T> & m0,const Mat4<T> & m1)
```

AST · строки 1349–1352

```
1351 Возвращает cwiseGreaterThan<4, T>(m0, m1)
```

<a id="sym-1869142"></a>

## openvdb::OPENVDB_VERSION_NAME::zeroVal

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat4.h, строка 1364 · function

```
math::Mat4s openvdb::OPENVDB_VERSION_NAME::zeroVal()
```

Возвращает результат math::Mat4s::zero без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1364–1364

```
1364 Возвращает math::Mat4s::zero()
```

<a id="sym-1869143"></a>

## openvdb::OPENVDB_VERSION_NAME::zeroVal

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Mat4.h, строка 1365 · function

```
math::Mat4d openvdb::OPENVDB_VERSION_NAME::zeroVal()
```

Возвращает результат math::Mat4d::zero без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1365–1365

```
1365 Возвращает math::Mat4d::zero()
```

<a id="sym-1869144"></a>

## openvdb::OPENVDB_VERSION_NAME::zeroVal

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 71 · function

```
T openvdb::OPENVDB_VERSION_NAME::zeroVal()
```

Возвращает результат T с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–71

```
71 Возвращает T(0)
```

<a id="sym-1869145"></a>

## openvdb::OPENVDB_VERSION_NAME::zeroVal

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 73 · function

```
std::string openvdb::OPENVDB_VERSION_NAME::zeroVal()
```

AST · строки 73–73

```
73 Возвращает ""
```

<a id="sym-1869146"></a>

## openvdb::OPENVDB_VERSION_NAME::zeroVal

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 75 · function

```
bool openvdb::OPENVDB_VERSION_NAME::zeroVal()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 75–75

```
75 Возвращает false
```

<a id="sym-1869147"></a>

## openvdb::OPENVDB_VERSION_NAME::math::operator +

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 93 · function

```
std::string openvdb::OPENVDB_VERSION_NAME::math::operator +(const std::string & s,bool)
```

AST · строки 93–93

```
93 Возвращает s
```

<a id="sym-1869148"></a>

## openvdb::OPENVDB_VERSION_NAME::math::operator +

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 94 · function

```
std::string openvdb::OPENVDB_VERSION_NAME::math::operator +(const std::string & s,int)
```

AST · строки 94–94

```
94 Возвращает s
```

<a id="sym-1869149"></a>

## openvdb::OPENVDB_VERSION_NAME::math::operator +

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 95 · function

```
std::string openvdb::OPENVDB_VERSION_NAME::math::operator +(const std::string & s,float)
```

AST · строки 95–95

```
95 Возвращает s
```

<a id="sym-1869150"></a>

## openvdb::OPENVDB_VERSION_NAME::math::operator +

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 96 · function

```
std::string openvdb::OPENVDB_VERSION_NAME::math::operator +(const std::string & s,double)
```

AST · строки 96–96

```
96 Возвращает s
```

<a id="sym-1869151"></a>

## openvdb::OPENVDB_VERSION_NAME::math::cwiseAdd

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 101 · function

```
auto openvdb::OPENVDB_VERSION_NAME::math::cwiseAdd(const Type1 & v,const Type2 s)
```

AST с фрагментами · строки 101–106

```
103 Объявляет — OPENVDB_NO_TYPE_CONVERSION_WARNING_BEGIN return v + s;
105 Операция — OPENVDB_NO_TYPE_CONVERSION_WARNING_END
```

<a id="sym-1869152"></a>

## openvdb::OPENVDB_VERSION_NAME::math::cwiseLessThan

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 110 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::cwiseLessThan(const Type1 & a,const Type2 & b)
```

AST с фрагментами · строки 110–115

```
112 Объявляет — OPENVDB_NO_TYPE_CONVERSION_WARNING_BEGIN return a < b;
114 Операция — OPENVDB_NO_TYPE_CONVERSION_WARNING_END
```

<a id="sym-1869153"></a>

## openvdb::OPENVDB_VERSION_NAME::math::cwiseGreaterThan

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 119 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::cwiseGreaterThan(const Type1 & a,const Type2 & b)
```

AST с фрагментами · строки 119–124

```
121 Объявляет — OPENVDB_NO_TYPE_CONVERSION_WARNING_BEGIN return a > b;
123 Операция — OPENVDB_NO_TYPE_CONVERSION_WARNING_END
```

<a id="sym-1869154"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pi

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 130 · function

```
T openvdb::OPENVDB_VERSION_NAME::math::pi()
```

AST · строки 130–130

```
130 Возвращает 3.141592653589793238462643383279502884e+00
```

<a id="sym-1869155"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pi

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 131 · function

```
float openvdb::OPENVDB_VERSION_NAME::math::pi()
```

AST · строки 131–131

```
131 Возвращает 3.141592653589793238462643383279502884e+00F
```

<a id="sym-1869156"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pi

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 132 · function

```
double openvdb::OPENVDB_VERSION_NAME::math::pi()
```

AST · строки 132–132

```
132 Возвращает 3.141592653589793238462643383279502884e+00
```

<a id="sym-1869157"></a>

## openvdb::OPENVDB_VERSION_NAME::math::pi

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 133 · function

```
long double openvdb::OPENVDB_VERSION_NAME::math::pi()
```

AST · строки 133–133

```
133 Возвращает 3.141592653589793238462643383279502884e+00L
```

<a id="sym-1869158"></a>

## openvdb::OPENVDB_VERSION_NAME::math::negative

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 139 · function

```
T openvdb::OPENVDB_VERSION_NAME::math::negative(const T & val)
```

AST · строки 139–150

```
142 Ветка препроцессора — #if defined(_MSC_VER)
143   Операция — #pragma warning(push)
144   Операция — #pragma warning(disable:4146)
146 Возвращает T(-val)
147 Ветка препроцессора — #if defined(_MSC_VER)
148   Операция — #pragma warning(pop)
```

<a id="sym-1869159"></a>

## openvdb::OPENVDB_VERSION_NAME::math::negative

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 152 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::negative(const bool & val)
```

Возвращает результат применения оператора ! к val.

AST · строки 152–152

```
152 Возвращает !val
```

<a id="sym-1869160"></a>

## openvdb::OPENVDB_VERSION_NAME::math::negative

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 154 · function

```
std::string openvdb::OPENVDB_VERSION_NAME::math::negative(const std::string & val)
```

AST · строки 154–154

```
154 Возвращает val
```

<a id="sym-1869161"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Tolerance::value

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 159 · function

```
T openvdb::OPENVDB_VERSION_NAME::math::Tolerance::value()
```

AST · строки 159–159

```
159 Возвращает zeroVal<T>()
```

<a id="sym-1869162"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Tolerance::value

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 160 · function

```
math::half openvdb::OPENVDB_VERSION_NAME::math::Tolerance::value()
```

Возвращает результат math::half с аргументами 0.00097656f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–160

```
160 Возвращает math::half(0.00097656f)
```

<a id="sym-1869163"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Tolerance::value

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 161 · function

```
float openvdb::OPENVDB_VERSION_NAME::math::Tolerance::value()
```

AST · строки 161–161

```
161 Возвращает 1e-8f
```

<a id="sym-1869164"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Tolerance::value

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 162 · function

```
double openvdb::OPENVDB_VERSION_NAME::math::Tolerance::value()
```

AST · строки 162–162

```
162 Возвращает 1e-15
```

<a id="sym-1869165"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Delta::value

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 167 · function

```
T openvdb::OPENVDB_VERSION_NAME::math::Delta::value()
```

AST · строки 167–167

```
167 Возвращает zeroVal<T>()
```

<a id="sym-1869166"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Delta::value

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 168 · function

```
math::half openvdb::OPENVDB_VERSION_NAME::math::Delta::value()
```

Возвращает результат math::half с аргументами 0.00390625f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 168–168

```
168 Возвращает math::half(0.00390625f)
```

<a id="sym-1869167"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Delta::value

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 169 · function

```
float openvdb::OPENVDB_VERSION_NAME::math::Delta::value()
```

AST · строки 169–169

```
169 Возвращает 1e-5f
```

<a id="sym-1869168"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Delta::value

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 170 · function

```
double openvdb::OPENVDB_VERSION_NAME::math::Delta::value()
```

AST · строки 170–170

```
170 Возвращает 1e-9
```

<a id="sym-1869169"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Rand01::Rand01

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 190 · function

```
openvdb::OPENVDB_VERSION_NAME::math::Rand01::Rand01(const EngineType & engine)
```

AST · строки 190–190

```
190 Инициализирует — : mEngine(engine)
190 Пустое тело функции.
```

<a id="sym-1869170"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Rand01::Rand01

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 194 · function

```
openvdb::OPENVDB_VERSION_NAME::math::Rand01::Rand01(unsigned int seed)
```

AST · строки 194–194

```
194 Инициализирует — : mEngine(static_cast<typename EngineType::result_type>(seed))
194 Пустое тело функции.
```

<a id="sym-1869171"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Rand01::setSeed

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 197 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::Rand01::setSeed(unsigned int seed)
```

AST · строки 197–200

```
199 Вызывает mEngine.seed(static_cast<typename EngineType::result_type>(seed))
```

<a id="sym-1869172"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Rand01::engine

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 203 · function

```
const EngineType & openvdb::OPENVDB_VERSION_NAME::math::Rand01::engine() const
```

Границы Ctags · строки 203–203

```
203 Возвращает mEngine
```

<a id="sym-1869173"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Rand01::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 206 · function

```
FloatType openvdb::OPENVDB_VERSION_NAME::math::Rand01::operator ()()
```

Возвращает результат mRand с аргументами mEngine. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 206–206

```
206 Возвращает mRand(mEngine)
```

<a id="sym-1869174"></a>

## openvdb::OPENVDB_VERSION_NAME::math::RandInt::RandInt

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 226 · function

```
openvdb::OPENVDB_VERSION_NAME::math::RandInt::RandInt(const EngineType & engine,IntType imin,IntType imax)
```

AST · строки 226–229

```
226 Инициализирует — : mEngine(engine), mRand(std::min(imin, imax), std::max(imin, imax))
229 Пустое тело функции.
```

<a id="sym-1869175"></a>

## openvdb::OPENVDB_VERSION_NAME::math::RandInt::RandInt

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 234 · function

```
openvdb::OPENVDB_VERSION_NAME::math::RandInt::RandInt(unsigned int seed,IntType imin,IntType imax)
```

AST · строки 234–237

```
234 Инициализирует — : mEngine(static_cast<typename EngineType::result_type>(seed)), mRand(std::min(imin, imax), std::max(imin, imax))
237 Пустое тело функции.
```

<a id="sym-1869176"></a>

## openvdb::OPENVDB_VERSION_NAME::math::RandInt::setRange

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 240 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::RandInt::setRange(IntType imin,IntType imax)
```

AST · строки 240–243

```
242 Записывает в mRand значение Distr(std::min(imin, imax), std::max(imin, imax))
```

<a id="sym-1869177"></a>

## openvdb::OPENVDB_VERSION_NAME::math::RandInt::setSeed

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 246 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::RandInt::setSeed(unsigned int seed)
```

AST · строки 246–249

```
248 Вызывает mEngine.seed(static_cast<typename EngineType::result_type>(seed))
```

<a id="sym-1869178"></a>

## openvdb::OPENVDB_VERSION_NAME::math::RandInt::engine

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 252 · function

```
const EngineType & openvdb::OPENVDB_VERSION_NAME::math::RandInt::engine() const
```

Границы Ctags · строки 252–252

```
252 Возвращает mEngine
```

<a id="sym-1869179"></a>

## openvdb::OPENVDB_VERSION_NAME::math::RandInt::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 255 · function

```
IntType openvdb::OPENVDB_VERSION_NAME::math::RandInt::operator ()()
```

Возвращает результат mRand с аргументами mEngine. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 255–255

```
255 Возвращает mRand(mEngine)
```

<a id="sym-1869180"></a>

## openvdb::OPENVDB_VERSION_NAME::math::RandInt::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 259 · function

```
IntType openvdb::OPENVDB_VERSION_NAME::math::RandInt::operator ()(IntType imin,IntType imax)
```

AST с фрагментами · строки 259–263

```
261 Объявляет — const IntType lo = std::min(imin, imax), hi = std::max(imin, imax);
262 Возвращает mRand(mEngine, typename Distr::param_type(lo, hi))
```

<a id="sym-1869181"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Clamp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 274 · function

```
Type openvdb::OPENVDB_VERSION_NAME::math::Clamp(Type x,Type min,Type max)
```

AST · строки 274–278

```
276 Вызывает OPENVDB_ASSERT( !(min>max) )
277 Возвращает x > min ? x < max ? x : max : min
```

<a id="sym-1869182"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Clamp01

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 284 · function

```
Type openvdb::OPENVDB_VERSION_NAME::math::Clamp01(Type x)
```

AST · строки 284–284

```
284 Возвращает x > Type(0) ? x < Type(1) ? x : Type(1) : Type(0)
```

<a id="sym-1869183"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ClampTest01

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 290 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::ClampTest01(Type & x)
```

AST · строки 290–295

```
292 Если (x >= Type(0) && x <= Type(1))
292   Возвращает false
293 Записывает в x значение x < Type(0) ? Type(0) : Type(1)
294 Возвращает true
```

<a id="sym-1869184"></a>

## openvdb::OPENVDB_VERSION_NAME::math::SmoothUnitStep

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 300 · function

```
Type openvdb::OPENVDB_VERSION_NAME::math::SmoothUnitStep(Type x)
```

AST · строки 300–303

```
302 Возвращает x > 0 ? x < 1 ? (3-2*x)*x*x : Type(1) : Type(0)
```

<a id="sym-1869185"></a>

## openvdb::OPENVDB_VERSION_NAME::math::SmoothUnitStep

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 309 · function

```
Type openvdb::OPENVDB_VERSION_NAME::math::SmoothUnitStep(Type x,Type min,Type max)
```

AST · строки 309–313

```
311 Вызывает OPENVDB_ASSERT(min < max)
312 Возвращает SmoothUnitStep((x-min)/(max-min))
```

<a id="sym-1869186"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Abs

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 321 · function

```
int32_t openvdb::OPENVDB_VERSION_NAME::math::Abs(int32_t i)
```

Возвращает результат std::abs с аргументами i. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 321–321

```
321 Возвращает std::abs(i)
```

<a id="sym-1869187"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Abs

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 322 · function

```
int64_t openvdb::OPENVDB_VERSION_NAME::math::Abs(int64_t i)
```

AST · строки 322–327

```
324 Операция — static_assert(sizeof(decltype(std::abs(i))) == sizeof(int64_t), "std::abs(int64) broken");
326 Возвращает std::abs(i)
```

<a id="sym-1869188"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Abs

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 328 · function

```
float openvdb::OPENVDB_VERSION_NAME::math::Abs(float x)
```

Возвращает результат std::fabs с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 328–328

```
328 Возвращает std::fabs(x)
```

<a id="sym-1869189"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Abs

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 329 · function

```
double openvdb::OPENVDB_VERSION_NAME::math::Abs(double x)
```

Возвращает результат std::fabs с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 329–329

```
329 Возвращает std::fabs(x)
```

<a id="sym-1869190"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Abs

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 330 · function

```
long double openvdb::OPENVDB_VERSION_NAME::math::Abs(long double x)
```

Возвращает результат std::fabs с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 330–330

```
330 Возвращает std::fabs(x)
```

<a id="sym-1869191"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Abs

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 331 · function

```
uint32_t openvdb::OPENVDB_VERSION_NAME::math::Abs(uint32_t i)
```

AST · строки 331–331

```
331 Возвращает i
```

<a id="sym-1869192"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Abs

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 332 · function

```
uint64_t openvdb::OPENVDB_VERSION_NAME::math::Abs(uint64_t i)
```

AST · строки 332–332

```
332 Возвращает i
```

<a id="sym-1869193"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Abs

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 333 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::Abs(bool b)
```

AST · строки 333–333

```
333 Возвращает b
```

<a id="sym-1869194"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Abs

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 337 · function

```
std::enable_if<std::is_same<T,size_t>::value,T>::type openvdb::OPENVDB_VERSION_NAME::math::Abs(T i)
```

AST · строки 337–337

```
337 Возвращает i
```

<a id="sym-1869195"></a>

## openvdb::OPENVDB_VERSION_NAME::math::isZero

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 350 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::isZero(const Type & x)
```

AST с фрагментами · строки 350–355

```
352 Объявляет — OPENVDB_NO_FP_EQUALITY_WARNING_BEGIN return x == zeroVal<Type>();
354 Операция — OPENVDB_NO_FP_EQUALITY_WARNING_END
```

<a id="sym-1869196"></a>

## openvdb::OPENVDB_VERSION_NAME::math::isApproxZero

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 362 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::isApproxZero(const Type & x)
```

AST · строки 362–366

```
364 Объявляет — const Type tolerance = Type(zeroVal<Type>() + Tolerance<Type>::value());
365 Возвращает !(x > tolerance) && !(x < -tolerance)
```

<a id="sym-1869197"></a>

## openvdb::OPENVDB_VERSION_NAME::math::isApproxZero

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 371 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::isApproxZero(const Type & x,const Type & tolerance)
```

AST · строки 371–374

```
373 Возвращает !(x > tolerance) && !(x < -tolerance)
```

<a id="sym-1869198"></a>

## openvdb::OPENVDB_VERSION_NAME::math::isNegative

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 380 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::isNegative(const Type & x)
```

AST · строки 380–380

```
380 Возвращает x < zeroVal<Type>()
```

<a id="sym-1869199"></a>

## openvdb::OPENVDB_VERSION_NAME::math::isNegative

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 383 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::isNegative(const bool &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 383–383

```
383 Возвращает false
```

<a id="sym-1869200"></a>

## openvdb::OPENVDB_VERSION_NAME::math::isFinite

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 388 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::isFinite(const float x)
```

Возвращает результат std::isfinite с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 388–388

```
388 Возвращает std::isfinite(x)
```

<a id="sym-1869201"></a>

## openvdb::OPENVDB_VERSION_NAME::math::isFinite

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 392 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::isFinite(const math::half x)
```

Возвращает результат x.isFinite без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 392–392

```
392 Возвращает x.isFinite()
```

<a id="sym-1869202"></a>

## openvdb::OPENVDB_VERSION_NAME::math::isFinite

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 397 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::isFinite(const Type & x)
```

AST · строки 397–397

```
397 Возвращает std::isfinite(static_cast<double>(x))
```

<a id="sym-1869203"></a>

## openvdb::OPENVDB_VERSION_NAME::math::isInfinite

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 402 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::isInfinite(const float x)
```

Возвращает результат std::isinf с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 402–402

```
402 Возвращает std::isinf(x)
```

<a id="sym-1869204"></a>

## openvdb::OPENVDB_VERSION_NAME::math::isInfinite

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 406 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::isInfinite(const math::half x)
```

Возвращает результат x.isInfinity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 406–406

```
406 Возвращает x.isInfinity()
```

<a id="sym-1869205"></a>

## openvdb::OPENVDB_VERSION_NAME::math::isInfinite

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 411 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::isInfinite(const Type & x)
```

AST · строки 411–411

```
411 Возвращает std::isinf(static_cast<double>(x))
```

<a id="sym-1869206"></a>

## openvdb::OPENVDB_VERSION_NAME::math::isNan

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 416 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::isNan(const float x)
```

Возвращает результат std::isnan с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 416–416

```
416 Возвращает std::isnan(x)
```

<a id="sym-1869207"></a>

## openvdb::OPENVDB_VERSION_NAME::math::isNan

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 420 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::isNan(const math::half x)
```

Возвращает результат x.isNan без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 420–420

```
420 Возвращает x.isNan()
```

<a id="sym-1869208"></a>

## openvdb::OPENVDB_VERSION_NAME::math::isNan

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 425 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::isNan(const Type & x)
```

AST · строки 425–425

```
425 Возвращает std::isnan(static_cast<double>(x))
```

<a id="sym-1869209"></a>

## openvdb::OPENVDB_VERSION_NAME::math::isApproxEqual

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 431 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::isApproxEqual(const Type & a,const Type & b,const Type & tolerance)
```

AST · строки 431–434

```
433 Возвращает !cwiseGreaterThan(Abs(a - b), tolerance)
```

<a id="sym-1869210"></a>

## openvdb::OPENVDB_VERSION_NAME::math::isApproxEqual

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 440 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::isApproxEqual(const Type & a,const Type & b)
```

AST · строки 440–444

```
442 Объявляет — const Type tolerance = Type(zeroVal<Type>() + Tolerance<Type>::value());
443 Возвращает isApproxEqual(a, b, tolerance)
```

<a id="sym-1869211"></a>

## openvdb::OPENVDB_VERSION_NAME::math::OPENVDB_EXACT_IS_APPROX_EQUAL

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 452 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::OPENVDB_EXACT_IS_APPROX_EQUAL(std::string)
```

Границы Ctags · строки 452–462

```
461 Возвращает (b - a < tolerance)
```

<a id="sym-1869212"></a>

## openvdb::OPENVDB_VERSION_NAME::math::isExactlyEqual

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 468 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::isExactlyEqual(const T0 & a,const T1 & b)
```

AST с фрагментами · строки 468–473

```
470 Объявляет — OPENVDB_NO_FP_EQUALITY_WARNING_BEGIN return a == b;
472 Операция — OPENVDB_NO_FP_EQUALITY_WARNING_END
```

<a id="sym-1869213"></a>

## openvdb::OPENVDB_VERSION_NAME::math::isRelOrApproxEqual

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 478 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::isRelOrApproxEqual(const Type & a,const Type & b,const Type & absTol,const Type & relTol)
```

AST · строки 478–494

```
482 Если (!(Abs(a - b) > absTol))
482   Возвращает true
487 Объявляет — double relError;
488 Если (Abs(b) > Abs(a))
489   Записывает в relError значение Abs((a - b) / b)
490 Иначе
491   Записывает в relError значение Abs((a - b) / a)
493 Возвращает (relError <= relTol)
```

<a id="sym-1869214"></a>

## openvdb::OPENVDB_VERSION_NAME::math::isRelOrApproxEqual

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 498 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::isRelOrApproxEqual(const bool & a,const bool & b,const bool &,const bool &)
```

AST · строки 498–501

```
500 Возвращает (a == b)
```

<a id="sym-1869215"></a>

## openvdb::OPENVDB_VERSION_NAME::math::floatToInt32

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 504 · function

```
int32_t openvdb::OPENVDB_VERSION_NAME::math::floatToInt32(const float f)
```

AST · строки 504–511

```
507 Операция — static_assert(sizeof(int32_t) == sizeof f, "`float` has an unexpected size.");
508 Объявляет — int32_t ret;
509 Вызывает std::memcpy(&ret, &f, sizeof(int32_t))
510 Возвращает ret
```

<a id="sym-1869216"></a>

## openvdb::OPENVDB_VERSION_NAME::math::doubleToInt64

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 514 · function

```
int64_t openvdb::OPENVDB_VERSION_NAME::math::doubleToInt64(const double d)
```

AST · строки 514–521

```
517 Операция — static_assert(sizeof(int64_t) == sizeof d, "`double` has an unexpected size.");
518 Объявляет — int64_t ret;
519 Вызывает std::memcpy(&ret, &d, sizeof(int64_t))
520 Возвращает ret
```

<a id="sym-1869217"></a>

## openvdb::OPENVDB_VERSION_NAME::math::isUlpsEqual

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 528 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::isUlpsEqual(const double aLeft,const double aRight,const int64_t aUnitsInLastPlace)
```

AST · строки 528–544

```
530 Объявляет — int64_t longLeft = doubleToInt64(aLeft);
532 Если (longLeft < 0)
533   Записывает в longLeft значение INT64_C(0x8000000000000000) - longLeft
536 Объявляет — int64_t longRight = doubleToInt64(aRight);
538 Если (longRight < 0)
539   Записывает в longRight значение INT64_C(0x8000000000000000) - longRight
542 Объявляет — int64_t difference = Abs(longLeft - longRight);
543 Возвращает (difference <= aUnitsInLastPlace)
```

<a id="sym-1869218"></a>

## openvdb::OPENVDB_VERSION_NAME::math::isUlpsEqual

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 547 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::isUlpsEqual(const float aLeft,const float aRight,const int32_t aUnitsInLastPlace)
```

AST · строки 547–563

```
549 Объявляет — int32_t intLeft = floatToInt32(aLeft);
551 Если (intLeft < 0)
552   Записывает в intLeft значение 0x80000000 - intLeft
555 Объявляет — int32_t intRight = floatToInt32(aRight);
557 Если (intRight < 0)
558   Записывает в intRight значение 0x80000000 - intRight
561 Объявляет — int32_t difference = Abs(intLeft - intRight);
562 Возвращает (difference <= aUnitsInLastPlace)
```

<a id="sym-1869219"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Pow2

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 573 · function

```
Type openvdb::OPENVDB_VERSION_NAME::math::Pow2(Type x)
```

AST · строки 573–573

```
573 Возвращает x*x
```

<a id="sym-1869220"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Pow3

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 577 · function

```
Type openvdb::OPENVDB_VERSION_NAME::math::Pow3(Type x)
```

AST · строки 577–577

```
577 Возвращает x*x*x
```

<a id="sym-1869221"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Pow4

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 581 · function

```
Type openvdb::OPENVDB_VERSION_NAME::math::Pow4(Type x)
```

AST · строки 581–581

```
581 Возвращает Pow2(Pow2(x))
```

<a id="sym-1869222"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Pow

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 586 · function

```
Type openvdb::OPENVDB_VERSION_NAME::math::Pow(Type x,int n)
```

AST · строки 586–595

```
588 Объявляет — Type ans = 1;
589 Если (n < 0)
590   Записывает в n значение -n
591   Записывает в x значение Type(1)/x
593 Цикл с условием — while (n--)
593   Обновляет ans операцией *= с x
594 Возвращает ans
```

<a id="sym-1869223"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Pow

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 600 · function

```
math::half openvdb::OPENVDB_VERSION_NAME::math::Pow(math::half b,math::half e)
```

AST · строки 600–604

```
602 Вызывает OPENVDB_ASSERT( b >= 0.0f && "Pow(half,half): base is negative" )
603 Возвращает math::half(powf(float(b),float(e)))
```

<a id="sym-1869224"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Pow

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 609 · function

```
float openvdb::OPENVDB_VERSION_NAME::math::Pow(float b,float e)
```

AST · строки 609–613

```
611 Вызывает OPENVDB_ASSERT( b >= 0.0f && "Pow(float,float): base is negative" )
612 Возвращает powf(b,e)
```

<a id="sym-1869225"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Pow

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 616 · function

```
double openvdb::OPENVDB_VERSION_NAME::math::Pow(double b,double e)
```

AST · строки 616–620

```
618 Вызывает OPENVDB_ASSERT( b >= 0.0 && "Pow(double,double): base is negative" )
619 Возвращает std::pow(b,e)
```

<a id="sym-1869226"></a>

## openvdb::OPENVDB_VERSION_NAME::math::internal::max_impl

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 629 · function

```
const math::half & openvdb::OPENVDB_VERSION_NAME::math::internal::max_impl(const math::half & a,const math::half & b)
```

AST · строки 629–632

```
631 Возвращает a < b ? b : a
```

<a id="sym-1869227"></a>

## openvdb::OPENVDB_VERSION_NAME::math::internal::max_impl

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 636 · function

```
const Type & openvdb::OPENVDB_VERSION_NAME::math::internal::max_impl(const Type & a,const Type & b)
```

Возвращает результат std::max с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 636–639

```
638 Возвращает std::max(a,b)
```

<a id="sym-1869228"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Max

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 646 · function

```
const Type & openvdb::OPENVDB_VERSION_NAME::math::Max(const Type & a,const Type & b)
```

Возвращает результат internal::max_impl с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 646–649

```
648 Возвращает internal::max_impl(a,b)
```

<a id="sym-1869229"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Max

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 654 · function

```
const Type & openvdb::OPENVDB_VERSION_NAME::math::Max(const Type & a,const Type & b,const Type & c)
```

AST · строки 654–657

```
656 Возвращает internal::max_impl(internal::max_impl(a,b), c)
```

<a id="sym-1869230"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Max

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 662 · function

```
const Type & openvdb::OPENVDB_VERSION_NAME::math::Max(const Type & a,const Type & b,const Type & c,const Type & d)
```

AST · строки 662–665

```
664 Возвращает internal::max_impl(internal::max_impl(a,b), internal::max_impl(c,d))
```

<a id="sym-1869231"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Max

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 670 · function

```
const Type & openvdb::OPENVDB_VERSION_NAME::math::Max(const Type & a,const Type & b,const Type & c,const Type & d,const Type & e)
```

AST · строки 670–673

```
672 Возвращает internal::max_impl(internal::max_impl(a,b), Max(c,d,e))
```

<a id="sym-1869232"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Max

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 678 · function

```
const Type & openvdb::OPENVDB_VERSION_NAME::math::Max(const Type & a,const Type & b,const Type & c,const Type & d,const Type & e,const Type & f)
```

AST · строки 678–681

```
680 Возвращает internal::max_impl(Max(a,b,c), Max(d,e,f))
```

<a id="sym-1869233"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Max

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 686 · function

```
const Type & openvdb::OPENVDB_VERSION_NAME::math::Max(const Type & a,const Type & b,const Type & c,const Type & d,const Type & e,const Type & f,const Type & g)
```

AST · строки 686–690

```
689 Возвращает internal::max_impl(Max(a,b,c,d), Max(e,f,g))
```

<a id="sym-1869234"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Max

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 695 · function

```
const Type & openvdb::OPENVDB_VERSION_NAME::math::Max(const Type & a,const Type & b,const Type & c,const Type & d,const Type & e,const Type & f,const Type & g,const Type & h)
```

AST · строки 695–699

```
698 Возвращает internal::max_impl(Max(a,b,c,d), Max(e,f,g,h))
```

<a id="sym-1869235"></a>

## openvdb::OPENVDB_VERSION_NAME::math::internal::min_impl

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 707 · function

```
const math::half & openvdb::OPENVDB_VERSION_NAME::math::internal::min_impl(const math::half & a,const math::half & b)
```

AST · строки 707–710

```
709 Возвращает b < a ? b : a
```

<a id="sym-1869236"></a>

## openvdb::OPENVDB_VERSION_NAME::math::internal::min_impl

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 714 · function

```
const Type & openvdb::OPENVDB_VERSION_NAME::math::internal::min_impl(const Type & a,const Type & b)
```

Возвращает результат std::min с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 714–717

```
716 Возвращает std::min(a,b)
```

<a id="sym-1869237"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Min

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 724 · function

```
const Type & openvdb::OPENVDB_VERSION_NAME::math::Min(const Type & a,const Type & b)
```

Возвращает результат internal::min_impl с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 724–724

```
724 Возвращает internal::min_impl(a, b)
```

<a id="sym-1869238"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Min

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 729 · function

```
const Type & openvdb::OPENVDB_VERSION_NAME::math::Min(const Type & a,const Type & b,const Type & c)
```

AST · строки 729–732

```
731 Возвращает internal::min_impl(internal::min_impl(a, b), c)
```

<a id="sym-1869239"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Min

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 737 · function

```
const Type & openvdb::OPENVDB_VERSION_NAME::math::Min(const Type & a,const Type & b,const Type & c,const Type & d)
```

AST · строки 737–740

```
739 Возвращает internal::min_impl(internal::min_impl(a, b), internal::min_impl(c, d))
```

<a id="sym-1869240"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Min

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 745 · function

```
const Type & openvdb::OPENVDB_VERSION_NAME::math::Min(const Type & a,const Type & b,const Type & c,const Type & d,const Type & e)
```

AST · строки 745–748

```
747 Возвращает internal::min_impl(internal::min_impl(a,b), Min(c,d,e))
```

<a id="sym-1869241"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Min

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 753 · function

```
const Type & openvdb::OPENVDB_VERSION_NAME::math::Min(const Type & a,const Type & b,const Type & c,const Type & d,const Type & e,const Type & f)
```

AST · строки 753–756

```
755 Возвращает internal::min_impl(Min(a,b,c), Min(d,e,f))
```

<a id="sym-1869242"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Min

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 761 · function

```
const Type & openvdb::OPENVDB_VERSION_NAME::math::Min(const Type & a,const Type & b,const Type & c,const Type & d,const Type & e,const Type & f,const Type & g)
```

AST · строки 761–765

```
764 Возвращает internal::min_impl(Min(a,b,c,d), Min(e,f,g))
```

<a id="sym-1869243"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Min

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 770 · function

```
const Type & openvdb::OPENVDB_VERSION_NAME::math::Min(const Type & a,const Type & b,const Type & c,const Type & d,const Type & e,const Type & f,const Type & g,const Type & h)
```

AST · строки 770–774

```
773 Возвращает internal::min_impl(Min(a,b,c,d), Min(e,f,g,h))
```

<a id="sym-1869244"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Exp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 781 · function

```
Type openvdb::OPENVDB_VERSION_NAME::math::Exp(const Type & x)
```

Возвращает результат std::exp с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 781–781

```
781 Возвращает std::exp(x)
```

<a id="sym-1869245"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Sin

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 787 · function

```
float openvdb::OPENVDB_VERSION_NAME::math::Sin(const float & x)
```

Возвращает результат std::sin с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 787–787

```
787 Возвращает std::sin(x)
```

<a id="sym-1869246"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Sin

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 789 · function

```
double openvdb::OPENVDB_VERSION_NAME::math::Sin(const double & x)
```

Возвращает результат std::sin с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 789–789

```
789 Возвращает std::sin(x)
```

<a id="sym-1869247"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Cos

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 796 · function

```
float openvdb::OPENVDB_VERSION_NAME::math::Cos(const float & x)
```

Возвращает результат std::cos с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 796–796

```
796 Возвращает std::cos(x)
```

<a id="sym-1869248"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Cos

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 798 · function

```
double openvdb::OPENVDB_VERSION_NAME::math::Cos(const double & x)
```

Возвращает результат std::cos с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 798–798

```
798 Возвращает std::cos(x)
```

<a id="sym-1869249"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Sign

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 807 · function

```
int openvdb::OPENVDB_VERSION_NAME::math::Sign(const Type & x)
```

AST · строки 807–807

```
807 Возвращает (zeroVal<Type>() < x) - (x < zeroVal<Type>())
```

<a id="sym-1869250"></a>

## openvdb::OPENVDB_VERSION_NAME::math::SignChange

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 814 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::SignChange(const Type & a,const Type & b)
```

AST · строки 814–817

```
816 Возвращает ( (a<zeroVal<Type>()) ^ (b<zeroVal<Type>()) )
```

<a id="sym-1869251"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ZeroCrossing

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 824 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::ZeroCrossing(const Type & a,const Type & b)
```

AST · строки 824–827

```
826 Возвращает a * b <= zeroVal<Type>()
```

<a id="sym-1869252"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Sqrt

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 832 · function

```
float openvdb::OPENVDB_VERSION_NAME::math::Sqrt(float x)
```

Возвращает результат std::sqrt с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 832–832

```
832 Возвращает std::sqrt(x)
```

<a id="sym-1869253"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Sqrt

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 833 · function

```
double openvdb::OPENVDB_VERSION_NAME::math::Sqrt(double x)
```

Возвращает результат std::sqrt с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 833–833

```
833 Возвращает std::sqrt(x)
```

<a id="sym-1869254"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Sqrt

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 834 · function

```
long double openvdb::OPENVDB_VERSION_NAME::math::Sqrt(long double x)
```

Возвращает результат std::sqrt с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 834–834

```
834 Возвращает std::sqrt(x)
```

<a id="sym-1869255"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Cbrt

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 840 · function

```
float openvdb::OPENVDB_VERSION_NAME::math::Cbrt(float x)
```

Возвращает результат std::cbrt с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 840–840

```
840 Возвращает std::cbrt(x)
```

<a id="sym-1869256"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Cbrt

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 841 · function

```
double openvdb::OPENVDB_VERSION_NAME::math::Cbrt(double x)
```

Возвращает результат std::cbrt с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 841–841

```
841 Возвращает std::cbrt(x)
```

<a id="sym-1869257"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Cbrt

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 842 · function

```
long double openvdb::OPENVDB_VERSION_NAME::math::Cbrt(long double x)
```

Возвращает результат std::cbrt с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 842–842

```
842 Возвращает std::cbrt(x)
```

<a id="sym-1869258"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mod

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 848 · function

```
int openvdb::OPENVDB_VERSION_NAME::math::Mod(int x,int y)
```

AST · строки 848–848

```
848 Возвращает (x % y)
```

<a id="sym-1869259"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mod

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 849 · function

```
float openvdb::OPENVDB_VERSION_NAME::math::Mod(float x,float y)
```

Возвращает результат std::fmod с аргументами x, y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 849–849

```
849 Возвращает std::fmod(x, y)
```

<a id="sym-1869260"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mod

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 850 · function

```
double openvdb::OPENVDB_VERSION_NAME::math::Mod(double x,double y)
```

Возвращает результат std::fmod с аргументами x, y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 850–850

```
850 Возвращает std::fmod(x, y)
```

<a id="sym-1869261"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Mod

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 851 · function

```
long double openvdb::OPENVDB_VERSION_NAME::math::Mod(long double x,long double y)
```

Возвращает результат std::fmod с аргументами x, y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 851–851

```
851 Возвращает std::fmod(x, y)
```

<a id="sym-1869262"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Remainder

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 852 · function

```
Type openvdb::OPENVDB_VERSION_NAME::math::Remainder(Type x,Type y)
```

Возвращает результат Mod с аргументами x, y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 852–852

```
852 Возвращает Mod(x, y)
```

<a id="sym-1869263"></a>

## openvdb::OPENVDB_VERSION_NAME::math::RoundUp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 858 · function

```
float openvdb::OPENVDB_VERSION_NAME::math::RoundUp(float x)
```

Возвращает результат std::ceil с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 858–858

```
858 Возвращает std::ceil(x)
```

<a id="sym-1869264"></a>

## openvdb::OPENVDB_VERSION_NAME::math::RoundUp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 859 · function

```
double openvdb::OPENVDB_VERSION_NAME::math::RoundUp(double x)
```

Возвращает результат std::ceil с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 859–859

```
859 Возвращает std::ceil(x)
```

<a id="sym-1869265"></a>

## openvdb::OPENVDB_VERSION_NAME::math::RoundUp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 860 · function

```
long double openvdb::OPENVDB_VERSION_NAME::math::RoundUp(long double x)
```

Возвращает результат std::ceil с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 860–860

```
860 Возвращает std::ceil(x)
```

<a id="sym-1869266"></a>

## openvdb::OPENVDB_VERSION_NAME::math::RoundUp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 865 · function

```
Type openvdb::OPENVDB_VERSION_NAME::math::RoundUp(Type x,Type base)
```

AST · строки 865–869

```
867 Объявляет — Type remainder = Remainder(x, base);
868 Возвращает remainder ? x-remainder+base : x
```

<a id="sym-1869267"></a>

## openvdb::OPENVDB_VERSION_NAME::math::RoundDown

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 874 · function

```
float openvdb::OPENVDB_VERSION_NAME::math::RoundDown(float x)
```

Возвращает результат std::floor с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 874–874

```
874 Возвращает std::floor(x)
```

<a id="sym-1869268"></a>

## openvdb::OPENVDB_VERSION_NAME::math::RoundDown

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 875 · function

```
double openvdb::OPENVDB_VERSION_NAME::math::RoundDown(double x)
```

Возвращает результат std::floor с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 875–875

```
875 Возвращает std::floor(x)
```

<a id="sym-1869269"></a>

## openvdb::OPENVDB_VERSION_NAME::math::RoundDown

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 876 · function

```
long double openvdb::OPENVDB_VERSION_NAME::math::RoundDown(long double x)
```

Возвращает результат std::floor с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 876–876

```
876 Возвращает std::floor(x)
```

<a id="sym-1869270"></a>

## openvdb::OPENVDB_VERSION_NAME::math::RoundDown

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 881 · function

```
Type openvdb::OPENVDB_VERSION_NAME::math::RoundDown(Type x,Type base)
```

AST · строки 881–885

```
883 Объявляет — Type remainder = Remainder(x, base);
884 Возвращает remainder ? x-remainder : x
```

<a id="sym-1869271"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Round

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 890 · function

```
float openvdb::OPENVDB_VERSION_NAME::math::Round(float x)
```

Возвращает результат RoundDown с аргументами x + 0.5f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 890–890

```
890 Возвращает RoundDown(x + 0.5f)
```

<a id="sym-1869272"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Round

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 891 · function

```
double openvdb::OPENVDB_VERSION_NAME::math::Round(double x)
```

Возвращает результат RoundDown с аргументами x + 0.5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 891–891

```
891 Возвращает RoundDown(x + 0.5)
```

<a id="sym-1869273"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Round

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 892 · function

```
long double openvdb::OPENVDB_VERSION_NAME::math::Round(long double x)
```

Возвращает результат RoundDown с аргументами x + 0.5l. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 892–892

```
892 Возвращает RoundDown(x + 0.5l)
```

<a id="sym-1869274"></a>

## openvdb::OPENVDB_VERSION_NAME::math::EuclideanRemainder

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 900 · function

```
Type openvdb::OPENVDB_VERSION_NAME::math::EuclideanRemainder(Type x)
```

AST · строки 900–900

```
900 Возвращает x - RoundDown(x)
```

<a id="sym-1869275"></a>

## openvdb::OPENVDB_VERSION_NAME::math::IntegerPart

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 906 · function

```
Type openvdb::OPENVDB_VERSION_NAME::math::IntegerPart(Type x)
```

AST · строки 906–909

```
908 Возвращает (x > 0 ? RoundDown(x) : RoundUp(x))
```

<a id="sym-1869276"></a>

## openvdb::OPENVDB_VERSION_NAME::math::FractionalPart

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 914 · function

```
Type openvdb::OPENVDB_VERSION_NAME::math::FractionalPart(Type x)
```

AST · строки 914–914

```
914 Возвращает Mod(x,Type(1))
```

<a id="sym-1869277"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Floor

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 919 · function

```
int openvdb::OPENVDB_VERSION_NAME::math::Floor(float x)
```

AST · строки 919–919

```
919 Возвращает int(RoundDown(x))
```

<a id="sym-1869278"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Floor

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 920 · function

```
int openvdb::OPENVDB_VERSION_NAME::math::Floor(double x)
```

AST · строки 920–920

```
920 Возвращает int(RoundDown(x))
```

<a id="sym-1869279"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Floor

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 921 · function

```
int openvdb::OPENVDB_VERSION_NAME::math::Floor(long double x)
```

AST · строки 921–921

```
921 Возвращает int(RoundDown(x))
```

<a id="sym-1869280"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Ceil

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 927 · function

```
int openvdb::OPENVDB_VERSION_NAME::math::Ceil(float x)
```

AST · строки 927–927

```
927 Возвращает int(RoundUp(x))
```

<a id="sym-1869281"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Ceil

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 928 · function

```
int openvdb::OPENVDB_VERSION_NAME::math::Ceil(double x)
```

AST · строки 928–928

```
928 Возвращает int(RoundUp(x))
```

<a id="sym-1869282"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Ceil

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 929 · function

```
int openvdb::OPENVDB_VERSION_NAME::math::Ceil(long double x)
```

AST · строки 929–929

```
929 Возвращает int(RoundUp(x))
```

<a id="sym-1869283"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Chop

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 935 · function

```
Type openvdb::OPENVDB_VERSION_NAME::math::Chop(Type x,Type delta)
```

AST · строки 935–935

```
935 Возвращает (Abs(x) < delta ? zeroVal<Type>() : x)
```

<a id="sym-1869284"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Truncate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 941 · function

```
Type openvdb::OPENVDB_VERSION_NAME::math::Truncate(Type x,unsigned int digits)
```

AST · строки 941–945

```
943 Объявляет — Type tenth = static_cast<Type>(Pow(size_t(10), digits));
944 Возвращает RoundDown(x*tenth+0.5)/tenth
```

<a id="sym-1869285"></a>

## openvdb::OPENVDB_VERSION_NAME::math::PrintCast

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 953 · function

```
openvdb::OPENVDB_VERSION_NAME::math::PrintCast(const T & val)
```

AST · строки 953–954

```
954 Возвращает val
```

<a id="sym-1869286"></a>

## openvdb::OPENVDB_VERSION_NAME::math::PrintCast

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 955 · function

```
int32_t openvdb::OPENVDB_VERSION_NAME::math::PrintCast(int8_t val)
```

Возвращает результат int32_t с аргументами val. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 955–955

```
955 Возвращает int32_t(val)
```

<a id="sym-1869287"></a>

## openvdb::OPENVDB_VERSION_NAME::math::PrintCast

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 956 · function

```
uint32_t openvdb::OPENVDB_VERSION_NAME::math::PrintCast(uint8_t val)
```

Возвращает результат uint32_t с аргументами val. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 956–956

```
956 Возвращает uint32_t(val)
```

<a id="sym-1869288"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Inv

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 965 · function

```
Type openvdb::OPENVDB_VERSION_NAME::math::Inv(Type x)
```

AST · строки 965–969

```
967 Вызывает OPENVDB_ASSERT(x)
968 Возвращает Type(1)/x
```

<a id="sym-1869289"></a>

## openvdb::OPENVDB_VERSION_NAME::math::MinIndex

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 1002 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::math::MinIndex(const Vec3T & v)
```

AST · строки 1002–1010

```
1004 Объявляет — size_t r = 0;
1005 Цикл — for (size_t i = 1; i < 3; ++i)
1007   Если (v[i] <= v[r])
1007     Записывает в r значение i
1009 Возвращает r
```

<a id="sym-1869290"></a>

## openvdb::OPENVDB_VERSION_NAME::math::MaxIndex

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Math.h, строка 1018 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::math::MaxIndex(const Vec3T & v)
```

AST · строки 1018–1026

```
1020 Объявляет — size_t r = 0;
1021 Цикл — for (size_t i = 1; i < 3; ++i)
1023   Если (v[i] >= v[r])
1023     Записывает в r значение i
1025 Возвращает r
```

<a id="sym-1869291"></a>

## openvdb::OPENVDB_VERSION_NAME::math::MapAdapter::MapAdapter

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 36 · function

```
openvdb::OPENVDB_VERSION_NAME::math::MapAdapter::MapAdapter(const MapType & m)
```

AST · строки 36–36

```
36 Инициализирует — : map(m)
36 Пустое тело функции.
```

<a id="sym-1869292"></a>

## openvdb::OPENVDB_VERSION_NAME::math::MapAdapter::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 40 · function

```
ResultType openvdb::OPENVDB_VERSION_NAME::math::MapAdapter::result(const AccessorType & grid,const Coord & ijk)
```

Возвращает результат OpType::result с аргументами map, grid, ijk. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–40

```
40 Возвращает OpType::result(map, grid, ijk)
```

<a id="sym-1869293"></a>

## openvdb::OPENVDB_VERSION_NAME::math::MapAdapter::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 44 · function

```
ResultType openvdb::OPENVDB_VERSION_NAME::math::MapAdapter::result(const StencilType & stencil)
```

Возвращает результат OpType::result с аргументами map, stencil. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–44

```
44 Возвращает OpType::result(map, stencil)
```

<a id="sym-1869294"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ISOpMagnitude::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 54 · function

```
double openvdb::OPENVDB_VERSION_NAME::math::ISOpMagnitude::result(const AccessorType & grid,const Coord & ijk)
```

AST · строки 54–56

```
55 Возвращает double(OpType::result(grid, ijk).length())
```

<a id="sym-1869295"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ISOpMagnitude::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 59 · function

```
double openvdb::OPENVDB_VERSION_NAME::math::ISOpMagnitude::result(const StencilType & stencil)
```

AST · строки 59–61

```
60 Возвращает double(OpType::result(stencil).length())
```

<a id="sym-1869296"></a>

## openvdb::OPENVDB_VERSION_NAME::math::OpMagnitude::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 68 · function

```
double openvdb::OPENVDB_VERSION_NAME::math::OpMagnitude::result(const MapT & map,const AccessorType & grid,const Coord & ijk)
```

AST · строки 68–70

```
69 Возвращает double(OpType::result(map, grid, ijk).length())
```

<a id="sym-1869297"></a>

## openvdb::OPENVDB_VERSION_NAME::math::OpMagnitude::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 73 · function

```
double openvdb::OPENVDB_VERSION_NAME::math::OpMagnitude::result(const MapT & map,const StencilType & stencil)
```

AST · строки 73–75

```
74 Возвращает double(OpType::result(map, stencil).length())
```

<a id="sym-1869298"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ISGradient::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 103 · function

```
Vec3<typename Accessor::ValueType> openvdb::OPENVDB_VERSION_NAME::math::ISGradient::result(const Accessor & grid,const Coord & ijk)
```

AST · строки 103–110

```
105 Операция — using ValueType = typename Accessor::ValueType;
106 Операция — using Vec3Type = Vec3<ValueType>;
107 Возвращает Vec3Type( D1<DiffScheme>::inX(grid, ijk), D1<DiffScheme>::inY(grid, ijk), D1<DiffScheme>::inZ(grid, ijk) )
```

<a id="sym-1869299"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ISGradient::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 114 · function

```
Vec3<typename StencilT::ValueType> openvdb::OPENVDB_VERSION_NAME::math::ISGradient::result(const StencilT & stencil)
```

AST · строки 114–121

```
116 Операция — using ValueType = typename StencilT::ValueType;
117 Операция — using Vec3Type = Vec3<ValueType>;
118 Возвращает Vec3Type( D1<DiffScheme>::inX(stencil), D1<DiffScheme>::inY(stencil), D1<DiffScheme>::inZ(stencil) )
```

<a id="sym-1869300"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ISGradientBiased::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 204 · function

```
Vec3<typename Accessor::ValueType> openvdb::OPENVDB_VERSION_NAME::math::ISGradientBiased::result(const Accessor & grid,const Coord & ijk,const Vec3Bias & V)
```

AST · строки 204–212

```
206 Операция — using ValueType = typename Accessor::ValueType;
207 Операция — using Vec3Type = Vec3<ValueType>;
209 Возвращает Vec3Type(V[0]<0 ? D1<FD>::inX(grid,ijk) : D1<BD>::inX(grid,ijk), V[1]<0 ? D1<FD>::inY(grid,ijk) : D1<BD>::inY(grid,ijk), V[2]<0 ? D1<FD>::inZ(grid,ijk) : D1<BD>::inZ(grid,ijk) )
```

<a id="sym-1869301"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ISGradientBiased::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 217 · function

```
Vec3<typename StencilT::ValueType> openvdb::OPENVDB_VERSION_NAME::math::ISGradientBiased::result(const StencilT & stencil,const Vec3Bias & V)
```

AST · строки 217–225

```
219 Операция — using ValueType = typename StencilT::ValueType;
220 Операция — using Vec3Type = Vec3<ValueType>;
222 Возвращает Vec3Type(V[0]<0 ? D1<FD>::inX(stencil) : D1<BD>::inX(stencil), V[1]<0 ? D1<FD>::inY(stencil) : D1<BD>::inY(stencil), V[2]<0 ? D1<FD>::inZ(stencil) : D1<BD>::inZ(stencil) )
```

<a id="sym-1869302"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ISGradientNormSqrd::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 239 · function

```
Accessor::ValueType openvdb::OPENVDB_VERSION_NAME::math::ISGradientNormSqrd::result(const Accessor & grid,const Coord & ijk)
```

AST · строки 239–247

```
241 Операция — using ValueType = typename Accessor::ValueType;
242 Операция — using Vec3Type = math::Vec3<ValueType>;
244 Объявляет — Vec3Type up = ISGradient<FD>::result(grid, ijk);
245 Объявляет — Vec3Type down = ISGradient<BD>::result(grid, ijk);
246 Возвращает math::GodunovsNormSqrd(grid.getValue(ijk)>0, down, up)
```

<a id="sym-1869303"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ISGradientNormSqrd::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 252 · function

```
StencilT::ValueType openvdb::OPENVDB_VERSION_NAME::math::ISGradientNormSqrd::result(const StencilT & stencil)
```

AST · строки 252–260

```
254 Операция — using ValueType = typename StencilT::ValueType;
255 Операция — using Vec3Type = math::Vec3<ValueType>;
257 Объявляет — Vec3Type up = ISGradient<FD>::result(stencil);
258 Объявляет — Vec3Type down = ISGradient<BD>::result(stencil);
259 Возвращает math::GodunovsNormSqrd(stencil.template getValue<0, 0, 0>()>0, down, up)
```

<a id="sym-1869304"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ISGradientNormSqrd::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 269 · function

```
Accessor::ValueType openvdb::OPENVDB_VERSION_NAME::math::ISGradientNormSqrd::result(const Accessor & grid,const Coord & ijk)
```

AST · строки 269–306

```
271 Объявляет — struct GetValue { const Accessor& acc; GetValue(const Accessor& acc_): acc(acc_) {} // Return the grid value at ijk converted to simd::Float4::value_type (= float). inline simd::Float4::value_type operator()(const Coord& ijk_) { return static_cast<simd::Float4::value_type>(acc.getValue(ijk_)); } } valueAt(grid);
283 Объявляет — const simd::Float4 v1(valueAt(ijk.offsetBy(-2, 0, 0)) - valueAt(ijk.offsetBy(-3, 0, 0)), valueAt(ijk.offsetBy( 0,-2, 0)) - valueAt(ijk.offsetBy( 0,-3, 0)), valueAt(ijk.offsetBy( 0, 0,-2)) - valueAt(ijk.offsetBy( 0, 0,-3)), 0), v2(valueAt(ijk.offsetBy(-1, 0, 0)) - valueAt(ijk.offsetBy(-2, 0, 0)), valueAt(ijk.offsetBy( 0,-1, 0)) - valueAt(ijk.offsetBy( 0,-2, 0)), valueAt(ijk.offsetBy( 0, 0,-1)) - valueAt(ijk.offsetBy( 0, 0,-2)), 0), v3(valueAt(ijk ) - valueAt(ijk.offsetBy(-1, 0, 0)), valueAt(ijk ) - valueAt(ijk.offsetBy( 0,-1, 0)), valueAt(ijk ) - valueAt(ijk.offsetBy( 0, 0,-1)), 0), v4(valueAt(ijk.offsetBy( 1, 0, 0)) - valueAt(ijk ), valueAt(ijk.offsetBy( 0, 1, 0)) - valueAt(ijk ), valueAt(ijk.offsetBy( 0, 0, 1)) - valueAt(ijk ), 0), v5(valueAt(ijk.offsetBy( 2, 0, 0)) - valueAt(ijk.offsetBy( 1, 0, 0)), valueAt(ijk.offsetBy( 0, 2, 0)) - valueAt(ijk.offsetBy( 0, 1, 0)), valueAt(ijk.offsetBy( 0, 0, 2)) - valueAt(ijk.offsetBy( 0, 0, 1)), 0), v6(valueAt(ijk.offsetBy( 3, 0, 0)) - valueAt(ijk.offsetBy( 2, 0, 0)), valueAt(ijk.offsetBy( 0, 3, 0)) - valueAt(ijk.offsetBy( 0, 2, 0)), valueAt(ijk.offsetBy( 0, 0, 3)) - valueAt(ijk.offsetBy( 0, 0, 2)), 0), down = math::WENO5(v1, v2, v3, v4, v5), up = math::WENO5(v6, v5, v4, v3, v2);
305 Возвращает math::GodunovsNormSqrd(grid.getValue(ijk)>0, down, up)
```

<a id="sym-1869305"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ISGradientNormSqrd::result::GetValue::GetValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 274 · function

```
openvdb::OPENVDB_VERSION_NAME::math::ISGradientNormSqrd::result::GetValue::GetValue(const Accessor & acc_)
```

AST · строки 274–274

```
274 Инициализирует — : acc(acc_)
274 Пустое тело функции.
```

<a id="sym-1869306"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ISGradientNormSqrd::result::GetValue::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 276 · function

```
simd::Float4::value_type openvdb::OPENVDB_VERSION_NAME::math::ISGradientNormSqrd::result::GetValue::operator ()(const Coord & ijk_)
```

AST · строки 276–278

```
277 Возвращает static_cast<simd::Float4::value_type>(acc.getValue(ijk_))
```

<a id="sym-1869307"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ISGradientNormSqrd::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 310 · function

```
StencilT::ValueType openvdb::OPENVDB_VERSION_NAME::math::ISGradientNormSqrd::result(const StencilT & s)
```

AST · строки 310–338

```
312 Операция — using F4Val = simd::Float4::value_type;
315 Объявляет — const simd::Float4 v1(F4Val(s.template getValue<-2, 0, 0>()) - F4Val(s.template getValue<-3, 0, 0>()), F4Val(s.template getValue< 0,-2, 0>()) - F4Val(s.template getValue< 0,-3, 0>()), F4Val(s.template getValue< 0, 0,-2>()) - F4Val(s.template getValue< 0, 0,-3>()), 0), v2(F4Val(s.template getValue<-1, 0, 0>()) - F4Val(s.template getValue<-2, 0, 0>()), F4Val(s.template getValue< 0,-1, 0>()) - F4Val(s.template getValue< 0,-2, 0>()), F4Val(s.template getValue< 0, 0,-1>()) - F4Val(s.template getValue< 0, 0,-2>()), 0), v3(F4Val(s.template getValue< 0, 0, 0>()) - F4Val(s.template getValue<-1, 0, 0>()), F4Val(s.template getValue< 0, 0, 0>()) - F4Val(s.template getValue< 0,-1, 0>()), F4Val(s.template getValue< 0, 0, 0>()) - F4Val(s.template getValue< 0, 0,-1>()), 0), v4(F4Val(s.template getValue< 1, 0, 0>()) - F4Val(s.template getValue< 0, 0, 0>()), F4Val(s.template getValue< 0, 1, 0>()) - F4Val(s.template getValue< 0, 0, 0>()), F4Val(s.template getValue< 0, 0, 1>()) - F4Val(s.template getValue< 0, 0, 0>()), 0), v5(F4Val(s.template getValue< 2, 0, 0>()) - F4Val(s.template getValue< 1, 0, 0>()), F4Val(s.template getValue< 0, 2, 0>()) - F4Val(s.template getValue< 0, 1, 0>()), F4Val(s.template getValue< 0, 0, 2>()) - F4Val(s.template getValue< 0, 0, 1>()), 0), v6(F4Val(s.template getValue< 3, 0, 0>()) - F4Val(s.template getValue< 2, 0, 0>()), F4Val(s.template getValue< 0, 3, 0>()) - F4Val(s.template getValue< 0, 2, 0>()), F4Val(s.template getValue< 0, 0, 3>()) - F4Val(s.template getValue< 0, 0, 2>()), 0), down = math::WENO5(v1, v2, v3, v4, v5), up = math::WENO5(v6, v5, v4, v3, v2);
337 Возвращает math::GodunovsNormSqrd(s.template getValue<0, 0, 0>()>0, down, up)
```

<a id="sym-1869308"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ISLaplacian::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 351 · prototype

```
Accessor::ValueType openvdb::OPENVDB_VERSION_NAME::math::ISLaplacian::result(const Accessor & grid,const Coord & ijk)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1870.md#sym-1869310) · [вариант 2](symbols-1870.md#sym-1869312) · [вариант 3](symbols-1870.md#sym-1869314)

Комментарий исходника

```
random access version
```

<a id="sym-1869309"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ISLaplacian::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 355 · prototype

```
StencilT::ValueType openvdb::OPENVDB_VERSION_NAME::math::ISLaplacian::result(const StencilT & stencil)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1870.md#sym-1869311) · [вариант 2](symbols-1870.md#sym-1869313) · [вариант 3](symbols-1870.md#sym-1869315)

Комментарий исходника

```
stencil access version
```

<a id="sym-1869310"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ISLaplacian::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 364 · function

```
Accessor::ValueType openvdb::OPENVDB_VERSION_NAME::math::ISLaplacian::result(const Accessor & grid,const Coord & ijk)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_OPERATORS_HAS_BEEN_INCLUDED
```

AST · строки 364–370

```
366 Возвращает grid.getValue(ijk.offsetBy(1,0,0)) + grid.getValue(ijk.offsetBy(-1, 0, 0)) + grid.getValue(ijk.offsetBy(0,1,0)) + grid.getValue(ijk.offsetBy(0, -1, 0)) + grid.getValue(ijk.offsetBy(0,0,1)) + grid.getValue(ijk.offsetBy(0, 0,-1)) - 6*grid.getValue(ijk)
```

<a id="sym-1869311"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ISLaplacian::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 374 · function

```
StencilT::ValueType openvdb::OPENVDB_VERSION_NAME::math::ISLaplacian::result(const StencilT & stencil)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_OPERATORS_HAS_BEEN_INCLUDED
```

AST · строки 374–380

```
376 Возвращает stencil.template getValue< 1, 0, 0>() + stencil.template getValue<-1, 0, 0>() + stencil.template getValue< 0, 1, 0>() + stencil.template getValue< 0,-1, 0>() + stencil.template getValue< 0, 0, 1>() + stencil.template getValue< 0, 0,-1>() - 6*stencil.template getValue< 0, 0, 0>()
```

<a id="sym-1869312"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ISLaplacian::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 388 · function

```
Accessor::ValueType openvdb::OPENVDB_VERSION_NAME::math::ISLaplacian::result(const Accessor & grid,const Coord & ijk)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_OPERATORS_HAS_BEEN_INCLUDED
```

AST · строки 388–401

```
390 Операция — using ValueT = typename Accessor::ValueType;
391 Возвращает static_cast<ValueT>( (-1./12.)*( grid.getValue(ijk.offsetBy(2,0,0)) + grid.getValue(ijk.offsetBy(-2, 0, 0)) + grid.getValue(ijk.offsetBy(0,2,0)) + grid.getValue(ijk.offsetBy( 0,-2, 0)) + grid.getValue(ijk.offsetBy(0,0,2)) + grid.getValue(ijk.offsetBy( 0, 0,-2)) ) + (4./3.)*( grid.getValue(ijk.offsetBy(1,0,0)) + grid.getValue(ijk.offsetBy(-1, 0, 0)) + grid.getValue(ijk.offsetBy(0,1,0)) + grid.getValue(ijk.offsetBy( 0,-1, 0)) + grid.getValue(ijk.offsetBy(0,0,1)) + grid.getValue(ijk.offsetBy( 0, 0,-1)) ) - 7.5*grid.getValue(ijk))
```

<a id="sym-1869313"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ISLaplacian::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 405 · function

```
StencilT::ValueType openvdb::OPENVDB_VERSION_NAME::math::ISLaplacian::result(const StencilT & stencil)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_OPERATORS_HAS_BEEN_INCLUDED
```

AST · строки 405–418

```
407 Операция — using ValueT = typename StencilT::ValueType;
408 Возвращает static_cast<ValueT>( (-1./12.)*( stencil.template getValue< 2, 0, 0>() + stencil.template getValue<-2, 0, 0>() + stencil.template getValue< 0, 2, 0>() + stencil.template getValue< 0,-2, 0>() + stencil.template getValue< 0, 0, 2>() + stencil.template getValue< 0, 0,-2>() ) + (4./3.)*( stencil.template getValue< 1, 0, 0>() + stencil.template getValue<-1, 0, 0>() + stencil.template getValue< 0, 1, 0>() + stencil.template getValue< 0,-1, 0>() + stencil.template getValue< 0, 0, 1>() + stencil.template getValue< 0, 0,-1>() ) - 7.5*stencil.template getValue< 0, 0, 0>())
```

<a id="sym-1869314"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ISLaplacian::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 426 · function

```
Accessor::ValueType openvdb::OPENVDB_VERSION_NAME::math::ISLaplacian::result(const Accessor & grid,const Coord & ijk)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_OPERATORS_HAS_BEEN_INCLUDED
```

AST · строки 426–443

```
428 Операция — using ValueT = typename Accessor::ValueType;
429 Возвращает static_cast<ValueT>( (1./90.)*( grid.getValue(ijk.offsetBy(3,0,0)) + grid.getValue(ijk.offsetBy(-3, 0, 0)) + grid.getValue(ijk.offsetBy(0,3,0)) + grid.getValue(ijk.offsetBy( 0,-3, 0)) + grid.getValue(ijk.offsetBy(0,0,3)) + grid.getValue(ijk.offsetBy( 0, 0,-3)) ) - (3./20.)*( grid.getValue(ijk.offsetBy(2,0,0)) + grid.getValue(ijk.offsetBy(-2, 0, 0)) + grid.getValue(ijk.offsetBy(0,2,0)) + grid.getValue(ijk.offsetBy( 0,-2, 0)) + grid.getValue(ijk.offsetBy(0,0,2)) + grid.getValue(ijk.offsetBy( 0, 0,-2)) ) + 1.5 *( grid.getValue(ijk.offsetBy(1,0,0)) + grid.getValue(ijk.offsetBy(-1, 0, 0)) + grid.getValue(ijk.offsetBy(0,1,0)) + grid.getValue(ijk.offsetBy( 0,-1, 0)) + grid.getValue(ijk.offsetBy(0,0,1)) + grid.getValue(ijk.offsetBy( 0, 0,-1)) ) - (3*49/18.)*grid.getValue(ijk))
```

<a id="sym-1869315"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ISLaplacian::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 447 · function

```
StencilT::ValueType openvdb::OPENVDB_VERSION_NAME::math::ISLaplacian::result(const StencilT & stencil)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef OPENVDB_MATH_OPERATORS_HAS_BEEN_INCLUDED
```

AST · строки 447–464

```
449 Операция — using ValueT = typename StencilT::ValueType;
450 Возвращает static_cast<ValueT>( (1./90.)*( stencil.template getValue< 3, 0, 0>() + stencil.template getValue<-3, 0, 0>() + stencil.template getValue< 0, 3, 0>() + stencil.template getValue< 0,-3, 0>() + stencil.template getValue< 0, 0, 3>() + stencil.template getValue< 0, 0,-3>() ) - (3./20.)*( stencil.template getValue< 2, 0, 0>() + stencil.template getValue<-2, 0, 0>() + stencil.template getValue< 0, 2, 0>() + stencil.template getValue< 0,-2, 0>() + stencil.template getValue< 0, 0, 2>() + stencil.template getValue< 0, 0,-2>() ) + 1.5 *( stencil.template getValue< 1, 0, 0>() + stencil.template getValue<-1, 0, 0>() + stencil.template getValue< 0, 1, 0>() + stencil.template getValue< 0,-1, 0>() + stencil.template getValue< 0, 0, 1>() + stencil.template getValue< 0, 0,-1>() ) - (3*49/18.)*stencil.template getValue< 0, 0, 0>())
```

<a id="sym-1869316"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ISDivergence::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 476 · function

```
Accessor::ValueType::value_type openvdb::OPENVDB_VERSION_NAME::math::ISDivergence::result(const Accessor & grid,const Coord & ijk)
```

AST · строки 476–481

```
478 Возвращает D1Vec<DiffScheme>::inX(grid, ijk, 0) + D1Vec<DiffScheme>::inY(grid, ijk, 1) + D1Vec<DiffScheme>::inZ(grid, ijk, 2)
```

<a id="sym-1869317"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ISDivergence::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 485 · function

```
StencilT::ValueType::value_type openvdb::OPENVDB_VERSION_NAME::math::ISDivergence::result(const StencilT & stencil)
```

AST · строки 485–490

```
487 Возвращает D1Vec<DiffScheme>::inX(stencil, 0) + D1Vec<DiffScheme>::inY(stencil, 1) + D1Vec<DiffScheme>::inZ(stencil, 2)
```

<a id="sym-1869318"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ISCurl::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 502 · function

```
Accessor::ValueType openvdb::OPENVDB_VERSION_NAME::math::ISCurl::result(const Accessor & grid,const Coord & ijk)
```

AST · строки 502–511

```
504 Операция — using Vec3Type = typename Accessor::ValueType;
505 Возвращает Vec3Type( D1Vec<DiffScheme>::inY(grid, ijk, 2) - //dw/dy - dv/dz D1Vec<DiffScheme>::inZ(grid, ijk, 1), D1Vec<DiffScheme>::inZ(grid, ijk, 0) - //du/dz - dw/dx D1Vec<DiffScheme>::inX(grid, ijk, 2), D1Vec<DiffScheme>::inX(grid, ijk, 1) - //dv/dx - du/dy D1Vec<DiffScheme>::inY(grid, ijk, 0) )
```

<a id="sym-1869319"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ISCurl::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 515 · function

```
StencilT::ValueType openvdb::OPENVDB_VERSION_NAME::math::ISCurl::result(const StencilT & stencil)
```

AST · строки 515–524

```
517 Операция — using Vec3Type = typename StencilT::ValueType;
518 Возвращает Vec3Type( D1Vec<DiffScheme>::inY(stencil, 2) - //dw/dy - dv/dz D1Vec<DiffScheme>::inZ(stencil, 1), D1Vec<DiffScheme>::inZ(stencil, 0) - //du/dz - dw/dx D1Vec<DiffScheme>::inX(stencil, 2), D1Vec<DiffScheme>::inX(stencil, 1) - //dv/dx - du/dy D1Vec<DiffScheme>::inY(stencil, 0) )
```

<a id="sym-1869320"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ISMeanCurvature::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 539 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::ISMeanCurvature::result(const Accessor & grid,const Coord & ijk,typename Accessor::ValueType & alpha,typename Accessor::ValueType & beta)
```

AST · строки 539–570

```
543 Операция — using ValueType = typename Accessor::ValueType;
545 Объявляет — const ValueType Dx = D1<DiffScheme1>::inX(grid, ijk);
546 Объявляет — const ValueType Dy = D1<DiffScheme1>::inY(grid, ijk);
547 Объявляет — const ValueType Dz = D1<DiffScheme1>::inZ(grid, ijk);
549 Объявляет — const ValueType Dx2 = Dx*Dx;
550 Объявляет — const ValueType Dy2 = Dy*Dy;
551 Объявляет — const ValueType Dz2 = Dz*Dz;
552 Объявляет — const ValueType normGrad = Dx2 + Dy2 + Dz2;
553 Если (normGrad <= math::Tolerance<ValueType>::value())
554   Записывает в alpha значение beta = 0
555   Возвращает false
558 Объявляет — const ValueType Dxx = D2<DiffScheme2>::inX(grid, ijk);
559 Объявляет — const ValueType Dyy = D2<DiffScheme2>::inY(grid, ijk);
560 Объявляет — const ValueType Dzz = D2<DiffScheme2>::inZ(grid, ijk);
562 Объявляет — const ValueType Dxy = D2<DiffScheme2>::inXandY(grid, ijk);
563 Объявляет — const ValueType Dyz = D2<DiffScheme2>::inYandZ(grid, ijk);
564 Объявляет — const ValueType Dxz = D2<DiffScheme2>::inXandZ(grid, ijk);
567 Записывает в alpha значение (Dx2*(Dyy+Dzz)+Dy2*(Dxx+Dzz)+Dz2*(Dxx+Dyy)-2*(Dx*(Dy*Dxy+Dz*Dxz)+Dy*Dz*Dyz))
568 Записывает в beta значение ValueType(std::sqrt(double(normGrad)))
569 Возвращает true
```

<a id="sym-1869321"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ISMeanCurvature::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 577 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::ISMeanCurvature::result(const StencilT & stencil,typename StencilT::ValueType & alpha,typename StencilT::ValueType & beta)
```

AST · строки 577–607

```
581 Операция — using ValueType = typename StencilT::ValueType;
582 Объявляет — const ValueType Dx = D1<DiffScheme1>::inX(stencil);
583 Объявляет — const ValueType Dy = D1<DiffScheme1>::inY(stencil);
584 Объявляет — const ValueType Dz = D1<DiffScheme1>::inZ(stencil);
586 Объявляет — const ValueType Dx2 = Dx*Dx;
587 Объявляет — const ValueType Dy2 = Dy*Dy;
588 Объявляет — const ValueType Dz2 = Dz*Dz;
589 Объявляет — const ValueType normGrad = Dx2 + Dy2 + Dz2;
590 Если (normGrad <= math::Tolerance<ValueType>::value())
591   Записывает в alpha значение beta = 0
592   Возвращает false
595 Объявляет — const ValueType Dxx = D2<DiffScheme2>::inX(stencil);
596 Объявляет — const ValueType Dyy = D2<DiffScheme2>::inY(stencil);
597 Объявляет — const ValueType Dzz = D2<DiffScheme2>::inZ(stencil);
599 Объявляет — const ValueType Dxy = D2<DiffScheme2>::inXandY(stencil);
600 Объявляет — const ValueType Dyz = D2<DiffScheme2>::inYandZ(stencil);
601 Объявляет — const ValueType Dxz = D2<DiffScheme2>::inXandZ(stencil);
604 Записывает в alpha значение (Dx2*(Dyy+Dzz)+Dy2*(Dxx+Dzz)+Dz2*(Dxx+Dyy)-2*(Dx*(Dy*Dxy+Dz*Dxz)+Dy*Dz*Dyz))
605 Записывает в beta значение ValueType(std::sqrt(double(normGrad)))
606 Возвращает true
```

<a id="sym-1869322"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Gradient::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 624 · function

```
internal::ReturnValue<Accessor>::Vec3Type openvdb::OPENVDB_VERSION_NAME::math::Gradient::result(const MapType & map,const Accessor & grid,const Coord & ijk)
```

AST · строки 624–630

```
626 Операция — using Vec3Type = typename internal::ReturnValue<Accessor>::Vec3Type;
628 Объявляет — Vec3d iGradient( ISGradient<DiffScheme>::result(grid, ijk) );
629 Возвращает Vec3Type(map.applyIJT(iGradient, ijk.asVec3d()))
```

<a id="sym-1869323"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Gradient::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 635 · function

```
internal::ReturnValue<StencilT>::Vec3Type openvdb::OPENVDB_VERSION_NAME::math::Gradient::result(const MapType & map,const StencilT & stencil)
```

AST · строки 635–641

```
637 Операция — using Vec3Type = typename internal::ReturnValue<StencilT>::Vec3Type;
639 Объявляет — Vec3d iGradient( ISGradient<DiffScheme>::result(stencil) );
640 Возвращает Vec3Type(map.applyIJT(iGradient, stencil.getCenterCoord().asVec3d()))
```

<a id="sym-1869324"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Gradient::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 652 · function

```
internal::ReturnValue<Accessor>::Vec3Type openvdb::OPENVDB_VERSION_NAME::math::Gradient::result(const TranslationMap &,const Accessor & grid,const Coord & ijk)
```

AST · строки 652–655

```
654 Возвращает ISGradient<DiffScheme>::result(grid, ijk)
```

<a id="sym-1869325"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Gradient::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 660 · function

```
internal::ReturnValue<StencilT>::Vec3Type openvdb::OPENVDB_VERSION_NAME::math::Gradient::result(const TranslationMap &,const StencilT & stencil)
```

AST · строки 660–663

```
662 Возвращает ISGradient<DiffScheme>::result(stencil)
```

<a id="sym-1869326"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Gradient::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 674 · function

```
internal::ReturnValue<Accessor>::Vec3Type openvdb::OPENVDB_VERSION_NAME::math::Gradient::result(const UniformScaleMap & map,const Accessor & grid,const Coord & ijk)
```

AST · строки 674–682

```
676 Операция — using ValueType = typename internal::ReturnValue<Accessor>::ValueType;
677 Операция — using Vec3Type = typename internal::ReturnValue<Accessor>::Vec3Type;
679 Объявляет — Vec3Type iGradient( ISGradient<CD_2NDT>::result(grid, ijk) );
680 Объявляет — ValueType inv2dx = ValueType(map.getInvTwiceScale()[0]);
681 Возвращает iGradient * inv2dx
```

<a id="sym-1869327"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Gradient::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 687 · function

```
internal::ReturnValue<StencilT>::Vec3Type openvdb::OPENVDB_VERSION_NAME::math::Gradient::result(const UniformScaleMap & map,const StencilT & stencil)
```

AST · строки 687–695

```
689 Операция — using ValueType = typename internal::ReturnValue<StencilT>::ValueType;
690 Операция — using Vec3Type = typename internal::ReturnValue<StencilT>::Vec3Type;
692 Объявляет — Vec3Type iGradient( ISGradient<CD_2NDT>::result(stencil) );
693 Объявляет — ValueType inv2dx = ValueType(map.getInvTwiceScale()[0]);
694 Возвращает iGradient * inv2dx
```

<a id="sym-1869328"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Gradient::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 706 · function

```
internal::ReturnValue<Accessor>::Vec3Type openvdb::OPENVDB_VERSION_NAME::math::Gradient::result(const UniformScaleTranslateMap & map,const Accessor & grid,const Coord & ijk)
```

AST · строки 706–714

```
708 Операция — using ValueType = typename internal::ReturnValue<Accessor>::ValueType;
709 Операция — using Vec3Type = typename internal::ReturnValue<Accessor>::Vec3Type;
711 Объявляет — Vec3Type iGradient( ISGradient<CD_2NDT>::result(grid, ijk) );
712 Объявляет — ValueType inv2dx = ValueType(map.getInvTwiceScale()[0]);
713 Возвращает iGradient * inv2dx
```

<a id="sym-1869329"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Gradient::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 719 · function

```
internal::ReturnValue<StencilT>::Vec3Type openvdb::OPENVDB_VERSION_NAME::math::Gradient::result(const UniformScaleTranslateMap & map,const StencilT & stencil)
```

AST · строки 719–727

```
721 Операция — using ValueType = typename internal::ReturnValue<StencilT>::ValueType;
722 Операция — using Vec3Type = typename internal::ReturnValue<StencilT>::Vec3Type;
724 Объявляет — Vec3Type iGradient( ISGradient<CD_2NDT>::result(stencil) );
725 Объявляет — ValueType inv2dx = ValueType(map.getInvTwiceScale()[0]);
726 Возвращает iGradient * inv2dx
```

<a id="sym-1869330"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Gradient::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 738 · function

```
internal::ReturnValue<Accessor>::Vec3Type openvdb::OPENVDB_VERSION_NAME::math::Gradient::result(const ScaleMap & map,const Accessor & grid,const Coord & ijk)
```

AST с фрагментами · строки 738–752

```
740 Операция — using ValueType = typename internal::ReturnValue<Accessor>::ValueType;
741 Операция — using Vec3Type = typename internal::ReturnValue<Accessor>::Vec3Type;
743 Объявляет — Vec3Type iGradient( ISGradient<CD_2NDT>::result(grid, ijk) );
744 Объявляет — OPENVDB_NO_TYPE_CONVERSION_WARNING_BEGIN const auto gradient0 = iGradient[0] * map.getInvTwiceScale()[0];
746 Объявляет — const auto gradient1 = iGradient[1] * map.getInvTwiceScale()[1];
747 Объявляет — const auto gradient2 = iGradient[2] * map.getInvTwiceScale()[2];
748 Объявляет — OPENVDB_NO_TYPE_CONVERSION_WARNING_END return Vec3Type(ValueType(gradient0), ValueType(gradient1), ValueType(gradient2));
```

<a id="sym-1869331"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Gradient::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 757 · function

```
internal::ReturnValue<StencilT>::Vec3Type openvdb::OPENVDB_VERSION_NAME::math::Gradient::result(const ScaleMap & map,const StencilT & stencil)
```

AST с фрагментами · строки 757–771

```
759 Операция — using ValueType = typename internal::ReturnValue<StencilT>::ValueType;
760 Операция — using Vec3Type = typename internal::ReturnValue<StencilT>::Vec3Type;
762 Объявляет — Vec3Type iGradient( ISGradient<CD_2NDT>::result(stencil) );
763 Объявляет — OPENVDB_NO_TYPE_CONVERSION_WARNING_BEGIN const auto gradient0 = iGradient[0] * map.getInvTwiceScale()[0];
765 Объявляет — const auto gradient1 = iGradient[1] * map.getInvTwiceScale()[1];
766 Объявляет — const auto gradient2 = iGradient[2] * map.getInvTwiceScale()[2];
767 Объявляет — OPENVDB_NO_TYPE_CONVERSION_WARNING_END return Vec3Type(ValueType(gradient0), ValueType(gradient1), ValueType(gradient2));
```

<a id="sym-1869332"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Gradient::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 782 · function

```
internal::ReturnValue<Accessor>::Vec3Type openvdb::OPENVDB_VERSION_NAME::math::Gradient::result(const ScaleTranslateMap & map,const Accessor & grid,const Coord & ijk)
```

AST с фрагментами · строки 782–796

```
784 Операция — using ValueType = typename internal::ReturnValue<Accessor>::ValueType;
785 Операция — using Vec3Type = typename internal::ReturnValue<Accessor>::Vec3Type;
787 Объявляет — Vec3Type iGradient( ISGradient<CD_2NDT>::result(grid, ijk) );
788 Объявляет — OPENVDB_NO_TYPE_CONVERSION_WARNING_BEGIN const auto gradient0 = iGradient[0] * map.getInvTwiceScale()[0];
790 Объявляет — const auto gradient1 = iGradient[1] * map.getInvTwiceScale()[1];
791 Объявляет — const auto gradient2 = iGradient[2] * map.getInvTwiceScale()[2];
792 Объявляет — OPENVDB_NO_TYPE_CONVERSION_WARNING_END return Vec3Type(ValueType(gradient0), ValueType(gradient1), ValueType(gradient2));
```

<a id="sym-1869333"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Gradient::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 801 · function

```
internal::ReturnValue<StencilT>::Vec3Type openvdb::OPENVDB_VERSION_NAME::math::Gradient::result(const ScaleTranslateMap & map,const StencilT & stencil)
```

AST с фрагментами · строки 801–815

```
803 Операция — using ValueType = typename internal::ReturnValue<StencilT>::ValueType;
804 Операция — using Vec3Type = typename internal::ReturnValue<StencilT>::Vec3Type;
806 Объявляет — Vec3Type iGradient( ISGradient<CD_2NDT>::result(stencil) );
807 Объявляет — OPENVDB_NO_TYPE_CONVERSION_WARNING_BEGIN const auto gradient0 = iGradient[0] * map.getInvTwiceScale()[0];
809 Объявляет — const auto gradient1 = iGradient[1] * map.getInvTwiceScale()[1];
810 Объявляет — const auto gradient2 = iGradient[2] * map.getInvTwiceScale()[2];
811 Объявляет — OPENVDB_NO_TYPE_CONVERSION_WARNING_END return Vec3Type(ValueType(gradient0), ValueType(gradient1), ValueType(gradient2));
```

<a id="sym-1869334"></a>

## openvdb::OPENVDB_VERSION_NAME::math::GradientBiased::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 828 · function

```
math::Vec3<typename Accessor::ValueType> openvdb::OPENVDB_VERSION_NAME::math::GradientBiased::result(const MapType & map,const Accessor & grid,const Coord & ijk,const Vec3<typename Accessor::ValueType> & V)
```

AST · строки 828–836

```
831 Операция — using ValueType = typename Accessor::ValueType;
832 Операция — using Vec3Type = math::Vec3<ValueType>;
834 Объявляет — Vec3d iGradient( ISGradientBiased<GradScheme, Vec3Type>::result(grid, ijk, V) );
835 Возвращает Vec3Type(map.applyIJT(iGradient, ijk.asVec3d()))
```

<a id="sym-1869335"></a>

## openvdb::OPENVDB_VERSION_NAME::math::GradientBiased::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 840 · function

```
math::Vec3<typename StencilT::ValueType> openvdb::OPENVDB_VERSION_NAME::math::GradientBiased::result(const MapType & map,const StencilT & stencil,const Vec3<typename StencilT::ValueType> & V)
```

AST · строки 840–848

```
843 Операция — using ValueType = typename StencilT::ValueType;
844 Операция — using Vec3Type = math::Vec3<ValueType>;
846 Объявляет — Vec3d iGradient( ISGradientBiased<GradScheme, Vec3Type>::result(stencil, V) );
847 Возвращает Vec3Type(map.applyIJT(iGradient, stencil.getCenterCoord().asVec3d()))
```

<a id="sym-1869336"></a>

## openvdb::OPENVDB_VERSION_NAME::math::GradientNormSqrd::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 866 · function

```
Accessor::ValueType openvdb::OPENVDB_VERSION_NAME::math::GradientNormSqrd::result(const MapType & map,const Accessor & grid,const Coord & ijk)
```

AST · строки 866–874

```
868 Операция — using ValueType = typename Accessor::ValueType;
869 Операция — using Vec3Type = math::Vec3<ValueType>;
871 Объявляет — Vec3Type up = Gradient<MapType, FD>::result(map, grid, ijk);
872 Объявляет — Vec3Type down = Gradient<MapType, BD>::result(map, grid, ijk);
873 Возвращает math::GodunovsNormSqrd(grid.getValue(ijk)>0, down, up)
```

<a id="sym-1869337"></a>

## openvdb::OPENVDB_VERSION_NAME::math::GradientNormSqrd::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 879 · function

```
StencilT::ValueType openvdb::OPENVDB_VERSION_NAME::math::GradientNormSqrd::result(const MapType & map,const StencilT & stencil)
```

AST · строки 879–887

```
881 Операция — using ValueType = typename StencilT::ValueType;
882 Операция — using Vec3Type = math::Vec3<ValueType>;
884 Объявляет — Vec3Type up = Gradient<MapType, FD>::result(map, stencil);
885 Объявляет — Vec3Type down = Gradient<MapType, BD>::result(map, stencil);
886 Возвращает math::GodunovsNormSqrd(stencil.template getValue<0, 0, 0>()>0, down, up)
```

<a id="sym-1869338"></a>

## openvdb::OPENVDB_VERSION_NAME::math::GradientNormSqrd::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 897 · function

```
Accessor::ValueType openvdb::OPENVDB_VERSION_NAME::math::GradientNormSqrd::result(const UniformScaleMap & map,const Accessor & grid,const Coord & ijk)
```

AST · строки 897–903

```
899 Операция — using ValueType = typename Accessor::ValueType;
901 Объявляет — ValueType invdxdx = ValueType(map.getInvScaleSqr()[0]);
902 Возвращает invdxdx * ISGradientNormSqrd<GradScheme>::result(grid, ijk)
```

<a id="sym-1869339"></a>

## openvdb::OPENVDB_VERSION_NAME::math::GradientNormSqrd::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 908 · function

```
StencilT::ValueType openvdb::OPENVDB_VERSION_NAME::math::GradientNormSqrd::result(const UniformScaleMap & map,const StencilT & stencil)
```

AST · строки 908–914

```
910 Операция — using ValueType = typename StencilT::ValueType;
912 Объявляет — ValueType invdxdx = ValueType(map.getInvScaleSqr()[0]);
913 Возвращает invdxdx * ISGradientNormSqrd<GradScheme>::result(stencil)
```

<a id="sym-1869340"></a>

## openvdb::OPENVDB_VERSION_NAME::math::GradientNormSqrd::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 924 · function

```
Accessor::ValueType openvdb::OPENVDB_VERSION_NAME::math::GradientNormSqrd::result(const UniformScaleTranslateMap & map,const Accessor & grid,const Coord & ijk)
```

AST · строки 924–930

```
926 Операция — using ValueType = typename Accessor::ValueType;
928 Объявляет — ValueType invdxdx = ValueType(map.getInvScaleSqr()[0]);
929 Возвращает invdxdx * ISGradientNormSqrd<GradScheme>::result(grid, ijk)
```

<a id="sym-1869341"></a>

## openvdb::OPENVDB_VERSION_NAME::math::GradientNormSqrd::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 935 · function

```
StencilT::ValueType openvdb::OPENVDB_VERSION_NAME::math::GradientNormSqrd::result(const UniformScaleTranslateMap & map,const StencilT & stencil)
```

AST · строки 935–941

```
937 Операция — using ValueType = typename StencilT::ValueType;
939 Объявляет — ValueType invdxdx = ValueType(map.getInvScaleSqr()[0]);
940 Возвращает invdxdx * ISGradientNormSqrd<GradScheme>::result(stencil)
```

<a id="sym-1869342"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Divergence::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 953 · function

```
Accessor::ValueType::value_type openvdb::OPENVDB_VERSION_NAME::math::Divergence::result(const MapType & map,const Accessor & grid,const Coord & ijk)
```

AST · строки 953–965

```
955 Операция — using ValueType = typename Accessor::ValueType::value_type;
957 Объявляет — ValueType div(0);
958 Цикл — for (int i=0; i < 3; i++)
959   Объявляет — Vec3d vec( D1Vec<DiffScheme>::inX(grid, ijk, i), D1Vec<DiffScheme>::inY(grid, ijk, i), D1Vec<DiffScheme>::inZ(grid, ijk, i) );
962   Обновляет div операцией += с ValueType(map.applyIJT(vec, ijk.asVec3d())[i])
964 Возвращает div
```

<a id="sym-1869343"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Divergence::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 969 · function

```
StencilT::ValueType::value_type openvdb::OPENVDB_VERSION_NAME::math::Divergence::result(const MapType & map,const StencilT & stencil)
```

AST · строки 969–981

```
971 Операция — using ValueType = typename StencilT::ValueType::value_type;
973 Объявляет — ValueType div(0);
974 Цикл — for (int i=0; i < 3; i++)
975   Объявляет — Vec3d vec( D1Vec<DiffScheme>::inX(stencil, i), D1Vec<DiffScheme>::inY(stencil, i), D1Vec<DiffScheme>::inZ(stencil, i) );
978   Обновляет div операцией += с ValueType(map.applyIJT(vec, stencil.getCenterCoord().asVec3d())[i])
980 Возвращает div
```

<a id="sym-1869344"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Divergence::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 991 · function

```
Accessor::ValueType::value_type openvdb::OPENVDB_VERSION_NAME::math::Divergence::result(const TranslationMap &,const Accessor & grid,const Coord & ijk)
```

AST · строки 991–998

```
993 Операция — using ValueType = typename Accessor::ValueType::value_type;
995 Объявляет — ValueType div(0);
996 Записывает в div значение ISDivergence<DiffScheme>::result(grid, ijk)
997 Возвращает div
```

<a id="sym-1869345"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Divergence::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 1002 · function

```
StencilT::ValueType::value_type openvdb::OPENVDB_VERSION_NAME::math::Divergence::result(const TranslationMap &,const StencilT & stencil)
```

AST · строки 1002–1009

```
1004 Операция — using ValueType = typename StencilT::ValueType::value_type;
1006 Объявляет — ValueType div(0);
1007 Записывает в div значение ISDivergence<DiffScheme>::result(stencil)
1008 Возвращает div
```

<a id="sym-1869346"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Divergence::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 1019 · function

```
Accessor::ValueType::value_type openvdb::OPENVDB_VERSION_NAME::math::Divergence::result(const UniformScaleMap & map,const Accessor & grid,const Coord & ijk)
```

AST · строки 1019–1028

```
1021 Операция — using ValueType = typename Accessor::ValueType::value_type;
1023 Объявляет — ValueType div(0);
1025 Записывает в div значение ISDivergence<DiffScheme>::result(grid, ijk)
1026 Объявляет — ValueType invdx = ValueType(map.getInvScale()[0]);
1027 Возвращает div * invdx
```

<a id="sym-1869347"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Divergence::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 1032 · function

```
StencilT::ValueType::value_type openvdb::OPENVDB_VERSION_NAME::math::Divergence::result(const UniformScaleMap & map,const StencilT & stencil)
```

AST · строки 1032–1041

```
1034 Операция — using ValueType = typename StencilT::ValueType::value_type;
1036 Объявляет — ValueType div(0);
1038 Записывает в div значение ISDivergence<DiffScheme>::result(stencil)
1039 Объявляет — ValueType invdx = ValueType(map.getInvScale()[0]);
1040 Возвращает div * invdx
```

<a id="sym-1869348"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Divergence::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 1051 · function

```
Accessor::ValueType::value_type openvdb::OPENVDB_VERSION_NAME::math::Divergence::result(const UniformScaleTranslateMap & map,const Accessor & grid,const Coord & ijk)
```

AST · строки 1051–1060

```
1053 Операция — using ValueType = typename Accessor::ValueType::value_type;
1055 Объявляет — ValueType div(0);
1057 Записывает в div значение ISDivergence<DiffScheme>::result(grid, ijk)
1058 Объявляет — ValueType invdx = ValueType(map.getInvScale()[0]);
1059 Возвращает div * invdx
```

<a id="sym-1869349"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Divergence::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 1064 · function

```
StencilT::ValueType::value_type openvdb::OPENVDB_VERSION_NAME::math::Divergence::result(const UniformScaleTranslateMap & map,const StencilT & stencil)
```

AST · строки 1064–1073

```
1066 Операция — using ValueType = typename StencilT::ValueType::value_type;
1068 Объявляет — ValueType div(0);
1070 Записывает в div значение ISDivergence<DiffScheme>::result(stencil)
1071 Объявляет — ValueType invdx = ValueType(map.getInvScale()[0]);
1072 Возвращает div * invdx
```

<a id="sym-1869350"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Divergence::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 1083 · function

```
Accessor::ValueType::value_type openvdb::OPENVDB_VERSION_NAME::math::Divergence::result(const UniformScaleMap & map,const Accessor & grid,const Coord & ijk)
```

AST · строки 1083–1091

```
1085 Операция — using ValueType = typename Accessor::ValueType::value_type;
1087 Объявляет — ValueType div(0);
1088 Записывает в div значение ISDivergence<CD_2NDT>::result(grid, ijk)
1089 Объявляет — ValueType inv2dx = ValueType(map.getInvTwiceScale()[0]);
1090 Возвращает div * inv2dx
```

<a id="sym-1869351"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Divergence::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 1095 · function

```
StencilT::ValueType::value_type openvdb::OPENVDB_VERSION_NAME::math::Divergence::result(const UniformScaleMap & map,const StencilT & stencil)
```

AST · строки 1095–1103

```
1097 Операция — using ValueType = typename StencilT::ValueType::value_type;
1099 Объявляет — ValueType div(0);
1100 Записывает в div значение ISDivergence<CD_2NDT>::result(stencil)
1101 Объявляет — ValueType inv2dx = ValueType(map.getInvTwiceScale()[0]);
1102 Возвращает div * inv2dx
```

<a id="sym-1869352"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Divergence::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 1113 · function

```
Accessor::ValueType::value_type openvdb::OPENVDB_VERSION_NAME::math::Divergence::result(const UniformScaleTranslateMap & map,const Accessor & grid,const Coord & ijk)
```

AST · строки 1113–1122

```
1115 Операция — using ValueType = typename Accessor::ValueType::value_type;
1117 Объявляет — ValueType div(0);
1119 Записывает в div значение ISDivergence<CD_2NDT>::result(grid, ijk)
1120 Объявляет — ValueType inv2dx = ValueType(map.getInvTwiceScale()[0]);
1121 Возвращает div * inv2dx
```

<a id="sym-1869353"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Divergence::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 1126 · function

```
StencilT::ValueType::value_type openvdb::OPENVDB_VERSION_NAME::math::Divergence::result(const UniformScaleTranslateMap & map,const StencilT & stencil)
```

AST · строки 1126–1135

```
1128 Операция — using ValueType = typename StencilT::ValueType::value_type;
1130 Объявляет — ValueType div(0);
1132 Записывает в div значение ISDivergence<CD_2NDT>::result(stencil)
1133 Объявляет — ValueType inv2dx = ValueType(map.getInvTwiceScale()[0]);
1134 Возвращает div * inv2dx
```

<a id="sym-1869354"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Divergence::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 1145 · function

```
Accessor::ValueType::value_type openvdb::OPENVDB_VERSION_NAME::math::Divergence::result(const ScaleMap & map,const Accessor & grid,const Coord & ijk)
```

AST · строки 1145–1154

```
1147 Операция — using ValueType = typename Accessor::ValueType::value_type;
1149 Объявляет — ValueType div = ValueType( D1Vec<DiffScheme>::inX(grid, ijk, 0) * (map.getInvScale()[0]) + D1Vec<DiffScheme>::inY(grid, ijk, 1) * (map.getInvScale()[1]) + D1Vec<DiffScheme>::inZ(grid, ijk, 2) * (map.getInvScale()[2]));
1153 Возвращает div
```

<a id="sym-1869355"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Divergence::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 1158 · function

```
StencilT::ValueType::value_type openvdb::OPENVDB_VERSION_NAME::math::Divergence::result(const ScaleMap & map,const StencilT & stencil)
```

AST · строки 1158–1168

```
1160 Операция — using ValueType = typename StencilT::ValueType::value_type;
1162 Объявляет — ValueType div(0);
1163 Записывает в div значение ValueType( D1Vec<DiffScheme>::inX(stencil, 0) * (map.getInvScale()[0]) + D1Vec<DiffScheme>::inY(stencil, 1) * (map.getInvScale()[1]) + D1Vec<DiffScheme>::inZ(stencil, 2) * (map.getInvScale()[2]) )
1167 Возвращает div
```

<a id="sym-1869356"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Divergence::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 1178 · function

```
Accessor::ValueType::value_type openvdb::OPENVDB_VERSION_NAME::math::Divergence::result(const ScaleTranslateMap & map,const Accessor & grid,const Coord & ijk)
```

AST · строки 1178–1187

```
1180 Операция — using ValueType = typename Accessor::ValueType::value_type;
1182 Объявляет — ValueType div = ValueType( D1Vec<DiffScheme>::inX(grid, ijk, 0) * (map.getInvScale()[0]) + D1Vec<DiffScheme>::inY(grid, ijk, 1) * (map.getInvScale()[1]) + D1Vec<DiffScheme>::inZ(grid, ijk, 2) * (map.getInvScale()[2]));
1186 Возвращает div
```

<a id="sym-1869357"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Divergence::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 1191 · function

```
StencilT::ValueType::value_type openvdb::OPENVDB_VERSION_NAME::math::Divergence::result(const ScaleTranslateMap & map,const StencilT & stencil)
```

AST · строки 1191–1201

```
1193 Операция — using ValueType = typename StencilT::ValueType::value_type;
1195 Объявляет — ValueType div(0);
1196 Записывает в div значение ValueType( D1Vec<DiffScheme>::inX(stencil, 0) * (map.getInvScale()[0]) + D1Vec<DiffScheme>::inY(stencil, 1) * (map.getInvScale()[1]) + D1Vec<DiffScheme>::inZ(stencil, 2) * (map.getInvScale()[2]) )
1200 Возвращает div
```

<a id="sym-1869358"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Divergence::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 1211 · function

```
Accessor::ValueType::value_type openvdb::OPENVDB_VERSION_NAME::math::Divergence::result(const ScaleMap & map,const Accessor & grid,const Coord & ijk)
```

AST · строки 1211–1220

```
1213 Операция — using ValueType = typename Accessor::ValueType::value_type;
1215 Объявляет — ValueType div = ValueType( D1Vec<CD_2NDT>::inX(grid, ijk, 0) * (map.getInvTwiceScale()[0]) + D1Vec<CD_2NDT>::inY(grid, ijk, 1) * (map.getInvTwiceScale()[1]) + D1Vec<CD_2NDT>::inZ(grid, ijk, 2) * (map.getInvTwiceScale()[2]) );
1219 Возвращает div
```

<a id="sym-1869359"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Divergence::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 1224 · function

```
StencilT::ValueType::value_type openvdb::OPENVDB_VERSION_NAME::math::Divergence::result(const ScaleMap & map,const StencilT & stencil)
```

AST · строки 1224–1233

```
1226 Операция — using ValueType = typename StencilT::ValueType::value_type;
1228 Объявляет — ValueType div = ValueType( D1Vec<CD_2NDT>::inX(stencil, 0) * (map.getInvTwiceScale()[0]) + D1Vec<CD_2NDT>::inY(stencil, 1) * (map.getInvTwiceScale()[1]) + D1Vec<CD_2NDT>::inZ(stencil, 2) * (map.getInvTwiceScale()[2]) );
1232 Возвращает div
```

<a id="sym-1869360"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Divergence::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 1243 · function

```
Accessor::ValueType::value_type openvdb::OPENVDB_VERSION_NAME::math::Divergence::result(const ScaleTranslateMap & map,const Accessor & grid,const Coord & ijk)
```

AST · строки 1243–1252

```
1245 Операция — using ValueType = typename Accessor::ValueType::value_type;
1247 Объявляет — ValueType div = ValueType( D1Vec<CD_2NDT>::inX(grid, ijk, 0) * (map.getInvTwiceScale()[0]) + D1Vec<CD_2NDT>::inY(grid, ijk, 1) * (map.getInvTwiceScale()[1]) + D1Vec<CD_2NDT>::inZ(grid, ijk, 2) * (map.getInvTwiceScale()[2]) );
1251 Возвращает div
```

<a id="sym-1869361"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Divergence::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 1256 · function

```
StencilT::ValueType::value_type openvdb::OPENVDB_VERSION_NAME::math::Divergence::result(const ScaleTranslateMap & map,const StencilT & stencil)
```

AST · строки 1256–1265

```
1258 Операция — using ValueType = typename StencilT::ValueType::value_type;
1260 Объявляет — ValueType div = ValueType( D1Vec<CD_2NDT>::inX(stencil, 0) * (map.getInvTwiceScale()[0]) + D1Vec<CD_2NDT>::inY(stencil, 1) * (map.getInvTwiceScale()[1]) + D1Vec<CD_2NDT>::inZ(stencil, 2) * (map.getInvTwiceScale()[2]) );
1264 Возвращает div
```

<a id="sym-1869362"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Curl::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 1278 · function

```
Accessor::ValueType openvdb::OPENVDB_VERSION_NAME::math::Curl::result(const MapType & map,const Accessor & grid,const Coord & ijk)
```

AST · строки 1278–1293

```
1280 Операция — using Vec3Type = typename Accessor::ValueType;
1281 Объявляет — Vec3Type mat[3];
1282 Цикл — for (int i = 0; i < 3; i++)
1283   Объявляет — Vec3d vec( D1Vec<DiffScheme>::inX(grid, ijk, i), D1Vec<DiffScheme>::inY(grid, ijk, i), D1Vec<DiffScheme>::inZ(grid, ijk, i));
1288   Записывает в mat[i] значение Vec3Type(map.applyIJT(vec, ijk.asVec3d()))
1290 Возвращает Vec3Type(mat[2][1] - mat[1][2], // dF_3/dx_2 - dF_2/dx_3 mat[0][2] - mat[2][0], // dF_1/dx_3 - dF_3/dx_1 mat[1][0] - mat[0][1])
```

<a id="sym-1869363"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Curl::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 1297 · function

```
StencilT::ValueType openvdb::OPENVDB_VERSION_NAME::math::Curl::result(const MapType & map,const StencilT & stencil)
```

AST · строки 1297–1312

```
1299 Операция — using Vec3Type = typename StencilT::ValueType;
1300 Объявляет — Vec3Type mat[3];
1301 Цикл — for (int i = 0; i < 3; i++)
1302   Объявляет — Vec3d vec( D1Vec<DiffScheme>::inX(stencil, i), D1Vec<DiffScheme>::inY(stencil, i), D1Vec<DiffScheme>::inZ(stencil, i));
1307   Записывает в mat[i] значение Vec3Type(map.applyIJT(vec, stencil.getCenterCoord().asVec3d()))
1309 Возвращает Vec3Type(mat[2][1] - mat[1][2], // dF_3/dx_2 - dF_2/dx_3 mat[0][2] - mat[2][0], // dF_1/dx_3 - dF_3/dx_1 mat[1][0] - mat[0][1])
```

<a id="sym-1869364"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Curl::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 1321 · function

```
Accessor::ValueType openvdb::OPENVDB_VERSION_NAME::math::Curl::result(const UniformScaleMap & map,const Accessor & grid,const Coord & ijk)
```

AST · строки 1321–1326

```
1323 Операция — using Vec3Type = typename Accessor::ValueType;
1324 Операция — using ValueType = typename Vec3Type::value_type;
1325 Возвращает ISCurl<DiffScheme>::result(grid, ijk) * ValueType(map.getInvScale()[0])
```

<a id="sym-1869365"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Curl::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 1330 · function

```
StencilT::ValueType openvdb::OPENVDB_VERSION_NAME::math::Curl::result(const UniformScaleMap & map,const StencilT & stencil)
```

AST · строки 1330–1335

```
1332 Операция — using Vec3Type = typename StencilT::ValueType;
1333 Операция — using ValueType = typename Vec3Type::value_type;
1334 Возвращает ISCurl<DiffScheme>::result(stencil) * ValueType(map.getInvScale()[0])
```

<a id="sym-1869366"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Curl::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 1344 · function

```
Accessor::ValueType openvdb::OPENVDB_VERSION_NAME::math::Curl::result(const UniformScaleTranslateMap & map,const Accessor & grid,const Coord & ijk)
```

AST · строки 1344–1350

```
1346 Операция — using Vec3Type = typename Accessor::ValueType;
1347 Операция — using ValueType = typename Vec3Type::value_type;
1349 Возвращает ISCurl<DiffScheme>::result(grid, ijk) * ValueType(map.getInvScale()[0])
```

<a id="sym-1869367"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Curl::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 1354 · function

```
StencilT::ValueType openvdb::OPENVDB_VERSION_NAME::math::Curl::result(const UniformScaleTranslateMap & map,const StencilT & stencil)
```

AST · строки 1354–1360

```
1356 Операция — using Vec3Type = typename StencilT::ValueType;
1357 Операция — using ValueType = typename Vec3Type::value_type;
1359 Возвращает ISCurl<DiffScheme>::result(stencil) * ValueType(map.getInvScale()[0])
```

<a id="sym-1869368"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Curl::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 1369 · function

```
Accessor::ValueType openvdb::OPENVDB_VERSION_NAME::math::Curl::result(const UniformScaleMap & map,const Accessor & grid,const Coord & ijk)
```

AST · строки 1369–1375

```
1371 Операция — using Vec3Type = typename Accessor::ValueType;
1372 Операция — using ValueType = typename Vec3Type::value_type;
1374 Возвращает ISCurl<CD_2NDT>::result(grid, ijk) * ValueType(map.getInvTwiceScale()[0])
```

<a id="sym-1869369"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Curl::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 1379 · function

```
StencilT::ValueType openvdb::OPENVDB_VERSION_NAME::math::Curl::result(const UniformScaleMap & map,const StencilT & stencil)
```

AST · строки 1379–1385

```
1381 Операция — using Vec3Type = typename StencilT::ValueType;
1382 Операция — using ValueType = typename Vec3Type::value_type;
1384 Возвращает ISCurl<CD_2NDT>::result(stencil) * ValueType(map.getInvTwiceScale()[0])
```

<a id="sym-1869370"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Curl::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 1394 · function

```
Accessor::ValueType openvdb::OPENVDB_VERSION_NAME::math::Curl::result(const UniformScaleTranslateMap & map,const Accessor & grid,const Coord & ijk)
```

AST · строки 1394–1400

```
1396 Операция — using Vec3Type = typename Accessor::ValueType;
1397 Операция — using ValueType = typename Vec3Type::value_type;
1399 Возвращает ISCurl<CD_2NDT>::result(grid, ijk) * ValueType(map.getInvTwiceScale()[0])
```

<a id="sym-1869371"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Curl::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 1404 · function

```
StencilT::ValueType openvdb::OPENVDB_VERSION_NAME::math::Curl::result(const UniformScaleTranslateMap & map,const StencilT & stencil)
```

AST · строки 1404–1410

```
1406 Операция — using Vec3Type = typename StencilT::ValueType;
1407 Операция — using ValueType = typename Vec3Type::value_type;
1409 Возвращает ISCurl<CD_2NDT>::result(stencil) * ValueType(map.getInvTwiceScale()[0])
```

<a id="sym-1869372"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Laplacian::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 1423 · function

```
Accessor::ValueType openvdb::OPENVDB_VERSION_NAME::math::Laplacian::result(const MapType & map,const Accessor & grid,const Coord & ijk)
```

AST · строки 1423–1455

```
1426 Операция — using ValueType = typename Accessor::ValueType;
1428 Объявляет — ValueType iddx = D2<DiffScheme>::inX(grid, ijk);
1429 Объявляет — ValueType iddy = D2<DiffScheme>::inY(grid, ijk);
1430 Объявляет — ValueType iddz = D2<DiffScheme>::inZ(grid, ijk);
1432 Объявляет — ValueType iddxy = D2<DiffScheme>::inXandY(grid, ijk);
1433 Объявляет — ValueType iddyz = D2<DiffScheme>::inYandZ(grid, ijk);
1434 Объявляет — ValueType iddxz = D2<DiffScheme>::inXandZ(grid, ijk);
1437 Объявляет — Mat3d d2_is(iddx, iddxy, iddxz, iddxy, iddy, iddyz, iddxz, iddyz, iddz);
1441 Объявляет — Mat3d d2_rs;
1442 Если (is_linear<MapType>::value)
1443   Записывает в d2_rs значение map.applyIJC(d2_is)
1444 Иначе
1446   Объявляет — Vec3d d1_is(static_cast<double>(D1<CD_2ND>::inX(grid, ijk)), static_cast<double>(D1<CD_2ND>::inY(grid, ijk)), static_cast<double>(D1<CD_2ND>::inZ(grid, ijk)));
1450   Записывает в d2_rs значение map.applyIJC(d2_is, d1_is, ijk.asVec3d())
1454 Возвращает ValueType(d2_rs(0,0) + d2_rs(1,1) + d2_rs(2,2))
```

<a id="sym-1869373"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Laplacian::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 1459 · function

```
StencilT::ValueType openvdb::OPENVDB_VERSION_NAME::math::Laplacian::result(const MapType & map,const StencilT & stencil)
```

AST · строки 1459–1490

```
1461 Операция — using ValueType = typename StencilT::ValueType;
1463 Объявляет — ValueType iddx = D2<DiffScheme>::inX(stencil);
1464 Объявляет — ValueType iddy = D2<DiffScheme>::inY(stencil);
1465 Объявляет — ValueType iddz = D2<DiffScheme>::inZ(stencil);
1467 Объявляет — ValueType iddxy = D2<DiffScheme>::inXandY(stencil);
1468 Объявляет — ValueType iddyz = D2<DiffScheme>::inYandZ(stencil);
1469 Объявляет — ValueType iddxz = D2<DiffScheme>::inXandZ(stencil);
1472 Объявляет — Mat3d d2_is(iddx, iddxy, iddxz, iddxy, iddy, iddyz, iddxz, iddyz, iddz);
1476 Объявляет — Mat3d d2_rs;
1477 Если (is_linear<MapType>::value)
1478   Записывает в d2_rs значение map.applyIJC(d2_is)
1479 Иначе
1481   Объявляет — Vec3d d1_is(D1<CD_2ND>::inX(stencil), D1<CD_2ND>::inY(stencil), D1<CD_2ND>::inZ(stencil) );
1485   Записывает в d2_rs значение map.applyIJC(d2_is, d1_is, stencil.getCenterCoord().asVec3d())
1489 Возвращает ValueType(d2_rs(0,0) + d2_rs(1,1) + d2_rs(2,2))
```

<a id="sym-1869374"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Laplacian::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 1499 · function

```
Accessor::ValueType openvdb::OPENVDB_VERSION_NAME::math::Laplacian::result(const TranslationMap &,const Accessor & grid,const Coord & ijk)
```

AST · строки 1499–1503

```
1502 Возвращает ISLaplacian<DiffScheme>::result(grid, ijk)
```

<a id="sym-1869375"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Laplacian::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 1507 · function

```
StencilT::ValueType openvdb::OPENVDB_VERSION_NAME::math::Laplacian::result(const TranslationMap &,const StencilT & stencil)
```

AST · строки 1507–1510

```
1509 Возвращает ISLaplacian<DiffScheme>::result(stencil)
```

<a id="sym-1869376"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Laplacian::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 1520 · function

```
Accessor::ValueType openvdb::OPENVDB_VERSION_NAME::math::Laplacian::result(const UnitaryMap &,const Accessor & grid,const Coord & ijk)
```

AST · строки 1520–1524

```
1523 Возвращает ISLaplacian<DiffScheme>::result(grid, ijk)
```

<a id="sym-1869377"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Laplacian::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 1528 · function

```
StencilT::ValueType openvdb::OPENVDB_VERSION_NAME::math::Laplacian::result(const UnitaryMap &,const StencilT & stencil)
```

AST · строки 1528–1531

```
1530 Возвращает ISLaplacian<DiffScheme>::result(stencil)
```

<a id="sym-1869378"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Laplacian::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 1540 · function

```
Accessor::ValueType openvdb::OPENVDB_VERSION_NAME::math::Laplacian::result(const UniformScaleMap & map,const Accessor & grid,const Coord & ijk)
```

AST · строки 1540–1545

```
1542 Операция — using ValueType = typename Accessor::ValueType;
1543 Объявляет — ValueType invdxdx = ValueType(map.getInvScaleSqr()[0]);
1544 Возвращает ISLaplacian<DiffScheme>::result(grid, ijk) * invdxdx
```

<a id="sym-1869379"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Laplacian::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 1549 · function

```
StencilT::ValueType openvdb::OPENVDB_VERSION_NAME::math::Laplacian::result(const UniformScaleMap & map,const StencilT & stencil)
```

AST · строки 1549–1554

```
1551 Операция — using ValueType = typename StencilT::ValueType;
1552 Объявляет — ValueType invdxdx = ValueType(map.getInvScaleSqr()[0]);
1553 Возвращает ISLaplacian<DiffScheme>::result(stencil) * invdxdx
```

<a id="sym-1869380"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Laplacian::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 1563 · function

```
Accessor::ValueType openvdb::OPENVDB_VERSION_NAME::math::Laplacian::result(const UniformScaleTranslateMap & map,const Accessor & grid,const Coord & ijk)
```

AST · строки 1563–1568

```
1565 Операция — using ValueType = typename Accessor::ValueType;
1566 Объявляет — ValueType invdxdx = ValueType(map.getInvScaleSqr()[0]);
1567 Возвращает ISLaplacian<DiffScheme>::result(grid, ijk) * invdxdx
```

<a id="sym-1869381"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Laplacian::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 1572 · function

```
StencilT::ValueType openvdb::OPENVDB_VERSION_NAME::math::Laplacian::result(const UniformScaleTranslateMap & map,const StencilT & stencil)
```

AST · строки 1572–1577

```
1574 Операция — using ValueType = typename StencilT::ValueType;
1575 Объявляет — ValueType invdxdx = ValueType(map.getInvScaleSqr()[0]);
1576 Возвращает ISLaplacian<DiffScheme>::result(stencil) * invdxdx
```

<a id="sym-1869382"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Laplacian::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 1586 · function

```
Accessor::ValueType openvdb::OPENVDB_VERSION_NAME::math::Laplacian::result(const ScaleMap & map,const Accessor & grid,const Coord & ijk)
```

AST с фрагментами · строки 1586–1600

```
1588 Операция — using ValueType = typename Accessor::ValueType;
1591 Объявляет — ValueType iddx = D2<DiffScheme>::inX(grid, ijk);
1592 Объявляет — ValueType iddy = D2<DiffScheme>::inY(grid, ijk);
1593 Объявляет — ValueType iddz = D2<DiffScheme>::inZ(grid, ijk);
1594 Объявляет — const Vec3d& invScaleSqr = map.getInvScaleSqr();
1595 Объявляет — OPENVDB_NO_TYPE_CONVERSION_WARNING_BEGIN // scale them by the appropriate 1/dx^2, 1/dy^2, 1/dz^2 and sum const ValueType value = iddx * invScaleSqr[0] + iddy * invScaleSqr[1] + iddz * invScaleSqr[2];
1598 Объявляет — OPENVDB_NO_TYPE_CONVERSION_WARNING_END return value;
```

<a id="sym-1869383"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Laplacian::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 1604 · function

```
StencilT::ValueType openvdb::OPENVDB_VERSION_NAME::math::Laplacian::result(const ScaleMap & map,const StencilT & stencil)
```

AST с фрагментами · строки 1604–1618

```
1606 Операция — using ValueType = typename StencilT::ValueType;
1609 Объявляет — ValueType iddx = D2<DiffScheme>::inX(stencil);
1610 Объявляет — ValueType iddy = D2<DiffScheme>::inY(stencil);
1611 Объявляет — ValueType iddz = D2<DiffScheme>::inZ(stencil);
1612 Объявляет — const Vec3d& invScaleSqr = map.getInvScaleSqr();
1613 Объявляет — OPENVDB_NO_TYPE_CONVERSION_WARNING_BEGIN // scale them by the appropriate 1/dx^2, 1/dy^2, 1/dz^2 and sum const ValueType value = iddx * invScaleSqr[0] + iddy * invScaleSqr[1] + iddz * invScaleSqr[2];
1616 Объявляет — OPENVDB_NO_TYPE_CONVERSION_WARNING_END return value;
```

<a id="sym-1869384"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Laplacian::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 1627 · function

```
Accessor::ValueType openvdb::OPENVDB_VERSION_NAME::math::Laplacian::result(const ScaleTranslateMap & map,const Accessor & grid,const Coord & ijk)
```

AST с фрагментами · строки 1627–1640

```
1629 Операция — using ValueType = typename Accessor::ValueType;
1631 Объявляет — ValueType iddx = D2<DiffScheme>::inX(grid, ijk);
1632 Объявляет — ValueType iddy = D2<DiffScheme>::inY(grid, ijk);
1633 Объявляет — ValueType iddz = D2<DiffScheme>::inZ(grid, ijk);
1634 Объявляет — const Vec3d& invScaleSqr = map.getInvScaleSqr();
1635 Объявляет — OPENVDB_NO_TYPE_CONVERSION_WARNING_BEGIN // scale them by the appropriate 1/dx^2, 1/dy^2, 1/dz^2 and sum const ValueType value = iddx * invScaleSqr[0] + iddy * invScaleSqr[1] + iddz * invScaleSqr[2];
1638 Объявляет — OPENVDB_NO_TYPE_CONVERSION_WARNING_END return value;
```

<a id="sym-1869385"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Laplacian::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 1644 · function

```
StencilT::ValueType openvdb::OPENVDB_VERSION_NAME::math::Laplacian::result(const ScaleTranslateMap & map,const StencilT & stencil)
```

AST с фрагментами · строки 1644–1657

```
1646 Операция — using ValueType = typename StencilT::ValueType;
1648 Объявляет — ValueType iddx = D2<DiffScheme>::inX(stencil);
1649 Объявляет — ValueType iddy = D2<DiffScheme>::inY(stencil);
1650 Объявляет — ValueType iddz = D2<DiffScheme>::inZ(stencil);
1651 Объявляет — const Vec3d& invScaleSqr = map.getInvScaleSqr();
1652 Объявляет — OPENVDB_NO_TYPE_CONVERSION_WARNING_BEGIN // scale them by the appropriate 1/dx^2, 1/dy^2, 1/dz^2 and sum const ValueType value = iddx * invScaleSqr[0] + iddy * invScaleSqr[1] + iddz * invScaleSqr[2];
1655 Объявляет — OPENVDB_NO_TYPE_CONVERSION_WARNING_END return value;
```

<a id="sym-1869386"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CPT::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 1669 · function

```
math::Vec3<typename Accessor::ValueType> openvdb::OPENVDB_VERSION_NAME::math::CPT::result(const MapType & map,const Accessor & grid,const Coord & ijk)
```

AST · строки 1669–1687

```
1671 Операция — using ValueType = typename Accessor::ValueType;
1672 Операция — using Vec3Type = Vec3<ValueType>;
1675 Объявляет — ValueType d = grid.getValue(ijk);
1678 Объявляет — Vec3d vectorFromSurface(d*Gradient<MapType,DiffScheme>::result(map, grid, ijk));
1679 Если (is_linear<MapType>::value)
1680   Объявляет — Vec3d result = ijk.asVec3d() - map.applyInverseMap(vectorFromSurface);
1681   Возвращает Vec3Type(result)
1682 Иначе
1683   Объявляет — Vec3d location = map.applyMap(ijk.asVec3d());
1684   Объявляет — Vec3d result = map.applyInverseMap(location - vectorFromSurface);
1685   Возвращает Vec3Type(result)
```

<a id="sym-1869387"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CPT::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 1691 · function

```
math::Vec3<typename StencilT::ValueType> openvdb::OPENVDB_VERSION_NAME::math::CPT::result(const MapType & map,const StencilT & stencil)
```

AST · строки 1691–1710

```
1693 Операция — using ValueType = typename StencilT::ValueType;
1694 Операция — using Vec3Type = Vec3<ValueType>;
1697 Объявляет — ValueType d = stencil.template getValue<0, 0, 0>();
1700 Объявляет — Vec3d vectorFromSurface(d*Gradient<MapType, DiffScheme>::result(map, stencil));
1701 Если (is_linear<MapType>::value)
1702   Объявляет — Vec3d result = stencil.getCenterCoord().asVec3d() - map.applyInverseMap(vectorFromSurface);
1704   Возвращает Vec3Type(result)
1705 Иначе
1706   Объявляет — Vec3d location = map.applyMap(stencil.getCenterCoord().asVec3d());
1707   Объявляет — Vec3d result = map.applyInverseMap(location - vectorFromSurface);
1708   Возвращает Vec3Type(result)
```

<a id="sym-1869388"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CPT_RANGE::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 1722 · function

```
Vec3<typename Accessor::ValueType> openvdb::OPENVDB_VERSION_NAME::math::CPT_RANGE::result(const MapType & map,const Accessor & grid,const Coord & ijk)
```

AST · строки 1722–1735

```
1724 Операция — using ValueType = typename Accessor::ValueType;
1725 Операция — using Vec3Type = Vec3<ValueType>;
1727 Объявляет — ValueType d = grid.getValue(ijk);
1730 Объявляет — Vec3Type vectorFromSurface = d*Gradient<MapType,DiffScheme>::result(map, grid, ijk);
1732 Объявляет — Vec3d result = map.applyMap(ijk.asVec3d()) - vectorFromSurface;
1734 Возвращает Vec3Type(result)
```

<a id="sym-1869389"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CPT_RANGE::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 1739 · function

```
Vec3<typename StencilT::ValueType> openvdb::OPENVDB_VERSION_NAME::math::CPT_RANGE::result(const MapType & map,const StencilT & stencil)
```

AST · строки 1739–1752

```
1741 Операция — using ValueType = typename StencilT::ValueType;
1742 Операция — using Vec3Type = Vec3<ValueType>;
1744 Объявляет — ValueType d = stencil.template getValue<0, 0, 0>();
1747 Объявляет — Vec3Type vectorFromSurface = d*Gradient<MapType, DiffScheme>::result(map, stencil);
1749 Объявляет — Vec3d result = map.applyMap(stencil.getCenterCoord().asVec3d()) - vectorFromSurface;
1751 Возвращает Vec3Type(result)
```

<a id="sym-1869390"></a>

## openvdb::OPENVDB_VERSION_NAME::math::MeanCurvature::compute

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 1768 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::MeanCurvature::compute(const MapType & map,const Accessor & grid,const Coord & ijk,double & alpha,double & beta)
```

AST · строки 1768–1820

```
1771 Операция — using ValueType = typename Accessor::ValueType;
1774 Объявляет — Vec3d d1_is(static_cast<double>(D1<DiffScheme1>::inX(grid, ijk)), static_cast<double>(D1<DiffScheme1>::inY(grid, ijk)), static_cast<double>(D1<DiffScheme1>::inZ(grid, ijk))), d1_ws;
1777 Если (is_linear<MapType>::value)
1778   Записывает в d1_ws значение map.applyIJT(d1_is)
1779 Иначе
1780   Записывает в d1_ws значение map.applyIJT(d1_is, ijk.asVec3d())
1782 Объявляет — const double Dx2 = d1_ws(0)*d1_ws(0);
1783 Объявляет — const double Dy2 = d1_ws(1)*d1_ws(1);
1784 Объявляет — const double Dz2 = d1_ws(2)*d1_ws(2);
1785 Объявляет — const double normGrad = Dx2 + Dy2 + Dz2;
1786 Если (normGrad <= math::Tolerance<double>::value())
1787   Записывает в alpha значение beta = 0
1788   Возвращает false
1792 Объявляет — ValueType iddx = D2<DiffScheme2>::inX(grid, ijk);
1793 Объявляет — ValueType iddy = D2<DiffScheme2>::inY(grid, ijk);
1794 Объявляет — ValueType iddz = D2<DiffScheme2>::inZ(grid, ijk);
1796 Объявляет — ValueType iddxy = D2<DiffScheme2>::inXandY(grid, ijk);
1797 Объявляет — ValueType iddyz = D2<DiffScheme2>::inYandZ(grid, ijk);
1798 Объявляет — ValueType iddxz = D2<DiffScheme2>::inXandZ(grid, ijk);
1801 Объявляет — Mat3d d2_is(iddx, iddxy, iddxz, iddxy, iddy, iddyz, iddxz, iddyz, iddz);
1806 Объявляет — Mat3d d2_ws;
1807 Если (is_linear<MapType>::value)
1808   Записывает в d2_ws значение map.applyIJC(d2_is)
1809 Иначе
1810   Записывает в d2_ws значение map.applyIJC(d2_is, d1_is, ijk.asVec3d())
1814 Записывает в alpha значение (Dx2*(d2_ws(1,1)+d2_ws(2,2))+Dy2*(d2_ws(0,0)+d2_ws(2,2)) +Dz2*(d2_ws(0,0)+d2_ws(1,1)) -2*(d1_ws(0)*(d1_ws(1)*d2_ws(0,1)+d1_ws(2)*d2_ws(0,2)) +d1_ws(1)*d1_ws(2)*d2_ws(1,2)))
1818 Записывает в beta значение std::sqrt(normGrad)
1819 Возвращает true
```

<a id="sym-1869391"></a>

## openvdb::OPENVDB_VERSION_NAME::math::MeanCurvature::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 1823 · function

```
Accessor::ValueType openvdb::OPENVDB_VERSION_NAME::math::MeanCurvature::result(const MapType & map,const Accessor & grid,const Coord & ijk)
```

AST · строки 1823–1830

```
1826 Операция — using ValueType = typename Accessor::ValueType;
1827 Объявляет — double alpha, beta;
1828 Возвращает compute(map, grid, ijk, alpha, beta) ? ValueType(alpha/(2. *math::Pow3(beta))) : 0
```

<a id="sym-1869392"></a>

## openvdb::OPENVDB_VERSION_NAME::math::MeanCurvature::normGrad

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 1833 · function

```
Accessor::ValueType openvdb::OPENVDB_VERSION_NAME::math::MeanCurvature::normGrad(const MapType & map,const Accessor & grid,const Coord & ijk)
```

AST · строки 1833–1840

```
1836 Операция — using ValueType = typename Accessor::ValueType;
1837 Объявляет — double alpha, beta;
1838 Возвращает compute(map, grid, ijk, alpha, beta) ? ValueType(alpha/(2. *math::Pow2(beta))) : 0
```

<a id="sym-1869393"></a>

## openvdb::OPENVDB_VERSION_NAME::math::MeanCurvature::compute

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 1847 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::MeanCurvature::compute(const MapType & map,const StencilT & stencil,double & alpha,double & beta)
```

AST · строки 1847–1899

```
1850 Операция — using ValueType = typename StencilT::ValueType;
1853 Объявляет — Vec3d d1_is(D1<DiffScheme1>::inX(stencil), D1<DiffScheme1>::inY(stencil), D1<DiffScheme1>::inZ(stencil) ), d1_ws;
1856 Если (is_linear<MapType>::value)
1857   Записывает в d1_ws значение map.applyIJT(d1_is)
1858 Иначе
1859   Записывает в d1_ws значение map.applyIJT(d1_is, stencil.getCenterCoord().asVec3d())
1861 Объявляет — const double Dx2 = d1_ws(0)*d1_ws(0);
1862 Объявляет — const double Dy2 = d1_ws(1)*d1_ws(1);
1863 Объявляет — const double Dz2 = d1_ws(2)*d1_ws(2);
1864 Объявляет — const double normGrad = Dx2 + Dy2 + Dz2;
1865 Если (normGrad <= math::Tolerance<double>::value())
1866   Записывает в alpha значение beta = 0
1867   Возвращает false
1871 Объявляет — ValueType iddx = D2<DiffScheme2>::inX(stencil);
1872 Объявляет — ValueType iddy = D2<DiffScheme2>::inY(stencil);
1873 Объявляет — ValueType iddz = D2<DiffScheme2>::inZ(stencil);
1875 Объявляет — ValueType iddxy = D2<DiffScheme2>::inXandY(stencil);
1876 Объявляет — ValueType iddyz = D2<DiffScheme2>::inYandZ(stencil);
1877 Объявляет — ValueType iddxz = D2<DiffScheme2>::inXandZ(stencil);
1880 Объявляет — Mat3d d2_is(iddx, iddxy, iddxz, iddxy, iddy, iddyz, iddxz, iddyz, iddz);
1885 Объявляет — Mat3d d2_ws;
1886 Если (is_linear<MapType>::value)
1887   Записывает в d2_ws значение map.applyIJC(d2_is)
1888 Иначе
1889   Записывает в d2_ws значение map.applyIJC(d2_is, d1_is, stencil.getCenterCoord().asVec3d())
1893 Записывает в alpha значение (Dx2*(d2_ws(1,1)+d2_ws(2,2))+Dy2*(d2_ws(0,0)+d2_ws(2,2)) +Dz2*(d2_ws(0,0)+d2_ws(1,1)) -2*(d1_ws(0)*(d1_ws(1)*d2_ws(0,1)+d1_ws(2)*d2_ws(0,2)) +d1_ws(1)*d1_ws(2)*d2_ws(1,2)))
1897 Записывает в beta значение std::sqrt(normGrad)
1898 Возвращает true
```

<a id="sym-1869394"></a>

## openvdb::OPENVDB_VERSION_NAME::math::MeanCurvature::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 1903 · function

```
StencilT::ValueType openvdb::OPENVDB_VERSION_NAME::math::MeanCurvature::result(const MapType & map,const StencilT stencil)
```

AST · строки 1903–1909

```
1905 Операция — using ValueType = typename StencilT::ValueType;
1906 Объявляет — double alpha, beta;
1907 Возвращает compute(map, stencil, alpha, beta) ? ValueType(alpha/(2*math::Pow3(beta))) : 0
```

<a id="sym-1869395"></a>

## openvdb::OPENVDB_VERSION_NAME::math::MeanCurvature::normGrad

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 1912 · function

```
StencilT::ValueType openvdb::OPENVDB_VERSION_NAME::math::MeanCurvature::normGrad(const MapType & map,const StencilT stencil)
```

AST · строки 1912–1918

```
1914 Операция — using ValueType = typename StencilT::ValueType;
1915 Объявляет — double alpha, beta;
1916 Возвращает compute(map, stencil, alpha, beta) ? ValueType(alpha/(2*math::Pow2(beta))) : 0
```

<a id="sym-1869396"></a>

## openvdb::OPENVDB_VERSION_NAME::math::MeanCurvature::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 1927 · function

```
Accessor::ValueType openvdb::OPENVDB_VERSION_NAME::math::MeanCurvature::result(const TranslationMap &,const Accessor & grid,const Coord & ijk)
```

AST · строки 1927–1935

```
1930 Операция — using ValueType = typename Accessor::ValueType;
1932 Объявляет — ValueType alpha, beta;
1933 Возвращает ISMeanCurvature<DiffScheme2, DiffScheme1>::result(grid, ijk, alpha, beta) ? ValueType(alpha /(2*math::Pow3(beta))) : 0
```

<a id="sym-1869397"></a>

## openvdb::OPENVDB_VERSION_NAME::math::MeanCurvature::normGrad

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 1938 · function

```
Accessor::ValueType openvdb::OPENVDB_VERSION_NAME::math::MeanCurvature::normGrad(const TranslationMap &,const Accessor & grid,const Coord & ijk)
```

AST · строки 1938–1946

```
1941 Операция — using ValueType = typename Accessor::ValueType;
1943 Объявляет — ValueType alpha, beta;
1944 Возвращает ISMeanCurvature<DiffScheme2, DiffScheme1>::result(grid, ijk, alpha, beta) ? ValueType(alpha/(2*math::Pow2(beta))) : 0
```

<a id="sym-1869398"></a>

## openvdb::OPENVDB_VERSION_NAME::math::MeanCurvature::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 1950 · function

```
StencilT::ValueType openvdb::OPENVDB_VERSION_NAME::math::MeanCurvature::result(const TranslationMap &,const StencilT & stencil)
```

AST · строки 1950–1957

```
1952 Операция — using ValueType = typename StencilT::ValueType;
1954 Объявляет — ValueType alpha, beta;
1955 Возвращает ISMeanCurvature<DiffScheme2, DiffScheme1>::result(stencil, alpha, beta) ? ValueType(alpha /(2*math::Pow3(beta))) : 0
```

<a id="sym-1869399"></a>

## openvdb::OPENVDB_VERSION_NAME::math::MeanCurvature::normGrad

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 1960 · function

```
StencilT::ValueType openvdb::OPENVDB_VERSION_NAME::math::MeanCurvature::normGrad(const TranslationMap &,const StencilT & stencil)
```

AST · строки 1960–1967

```
1962 Операция — using ValueType = typename StencilT::ValueType;
1964 Объявляет — ValueType alpha, beta;
1965 Возвращает ISMeanCurvature<DiffScheme2, DiffScheme1>::result(stencil, alpha, beta) ? ValueType(alpha/(2*math::Pow2(beta))) : 0
```

<a id="sym-1869400"></a>

## openvdb::OPENVDB_VERSION_NAME::math::MeanCurvature::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 1976 · function

```
Accessor::ValueType openvdb::OPENVDB_VERSION_NAME::math::MeanCurvature::result(const UniformScaleMap & map,const Accessor & grid,const Coord & ijk)
```

AST · строки 1976–1987

```
1979 Операция — using ValueType = typename Accessor::ValueType;
1981 Объявляет — ValueType alpha, beta;
1982 Если (ISMeanCurvature<DiffScheme2, DiffScheme1>::result(grid, ijk, alpha, beta))
1983   Объявляет — ValueType inv2dx = ValueType(map.getInvTwiceScale()[0]);
1984   Возвращает ValueType(alpha*inv2dx/math::Pow3(beta))
1986 Возвращает 0
```

<a id="sym-1869401"></a>

## openvdb::OPENVDB_VERSION_NAME::math::MeanCurvature::normGrad

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 1990 · function

```
Accessor::ValueType openvdb::OPENVDB_VERSION_NAME::math::MeanCurvature::normGrad(const UniformScaleMap & map,const Accessor & grid,const Coord & ijk)
```

AST · строки 1990–2001

```
1993 Операция — using ValueType = typename Accessor::ValueType;
1995 Объявляет — ValueType alpha, beta;
1996 Если (ISMeanCurvature<DiffScheme2, DiffScheme1>::result(grid, ijk, alpha, beta))
1997   Объявляет — ValueType invdxdx = ValueType(map.getInvScaleSqr()[0]);
1998   Возвращает ValueType(alpha*invdxdx/(2*math::Pow2(beta)))
2000 Возвращает 0
```

<a id="sym-1869402"></a>

## openvdb::OPENVDB_VERSION_NAME::math::MeanCurvature::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 2005 · function

```
StencilT::ValueType openvdb::OPENVDB_VERSION_NAME::math::MeanCurvature::result(const UniformScaleMap & map,const StencilT & stencil)
```

AST · строки 2005–2015

```
2007 Операция — using ValueType = typename StencilT::ValueType;
2009 Объявляет — ValueType alpha, beta;
2010 Если (ISMeanCurvature<DiffScheme2, DiffScheme1>::result(stencil, alpha, beta))
2011   Объявляет — ValueType inv2dx = ValueType(map.getInvTwiceScale()[0]);
2012   Возвращает ValueType(alpha*inv2dx/math::Pow3(beta))
2014 Возвращает 0
```

<a id="sym-1869403"></a>

## openvdb::OPENVDB_VERSION_NAME::math::MeanCurvature::normGrad

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 2018 · function

```
StencilT::ValueType openvdb::OPENVDB_VERSION_NAME::math::MeanCurvature::normGrad(const UniformScaleMap & map,const StencilT & stencil)
```

AST · строки 2018–2028

```
2020 Операция — using ValueType = typename StencilT::ValueType;
2022 Объявляет — ValueType alpha, beta;
2023 Если (ISMeanCurvature<DiffScheme2, DiffScheme1>::result(stencil, alpha, beta))
2024   Объявляет — ValueType invdxdx = ValueType(map.getInvScaleSqr()[0]);
2025   Возвращает ValueType(alpha*invdxdx/(2*math::Pow2(beta)))
2027 Возвращает 0
```

<a id="sym-1869404"></a>

## openvdb::OPENVDB_VERSION_NAME::math::MeanCurvature::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 2037 · function

```
Accessor::ValueType openvdb::OPENVDB_VERSION_NAME::math::MeanCurvature::result(const UniformScaleTranslateMap & map,const Accessor & grid,const Coord & ijk)
```

AST · строки 2037–2047

```
2039 Операция — using ValueType = typename Accessor::ValueType;
2041 Объявляет — ValueType alpha, beta;
2042 Если (ISMeanCurvature<DiffScheme2, DiffScheme1>::result(grid, ijk, alpha, beta))
2043   Объявляет — ValueType inv2dx = ValueType(map.getInvTwiceScale()[0]);
2044   Возвращает ValueType(alpha*inv2dx/math::Pow3(beta))
2046 Возвращает 0
```

<a id="sym-1869405"></a>

## openvdb::OPENVDB_VERSION_NAME::math::MeanCurvature::normGrad

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 2050 · function

```
Accessor::ValueType openvdb::OPENVDB_VERSION_NAME::math::MeanCurvature::normGrad(const UniformScaleTranslateMap & map,const Accessor & grid,const Coord & ijk)
```

AST · строки 2050–2060

```
2052 Операция — using ValueType = typename Accessor::ValueType;
2054 Объявляет — ValueType alpha, beta;
2055 Если (ISMeanCurvature<DiffScheme2, DiffScheme1>::result(grid, ijk, alpha, beta))
2056   Объявляет — ValueType invdxdx = ValueType(map.getInvScaleSqr()[0]);
2057   Возвращает ValueType(alpha*invdxdx/(2*math::Pow2(beta)))
2059 Возвращает 0
```

<a id="sym-1869406"></a>

## openvdb::OPENVDB_VERSION_NAME::math::MeanCurvature::result

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 2064 · function

```
StencilT::ValueType openvdb::OPENVDB_VERSION_NAME::math::MeanCurvature::result(const UniformScaleTranslateMap & map,const StencilT & stencil)
```

AST · строки 2064–2074

```
2066 Операция — using ValueType = typename StencilT::ValueType;
2068 Объявляет — ValueType alpha, beta;
2069 Если (ISMeanCurvature<DiffScheme2, DiffScheme1>::result(stencil, alpha, beta))
2070   Объявляет — ValueType inv2dx = ValueType(map.getInvTwiceScale()[0]);
2071   Возвращает ValueType(alpha*inv2dx/math::Pow3(beta))
2073 Возвращает 0
```

<a id="sym-1869407"></a>

## openvdb::OPENVDB_VERSION_NAME::math::MeanCurvature::normGrad

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 2077 · function

```
StencilT::ValueType openvdb::OPENVDB_VERSION_NAME::math::MeanCurvature::normGrad(const UniformScaleTranslateMap & map,const StencilT & stencil)
```

AST · строки 2077–2087

```
2079 Операция — using ValueType = typename StencilT::ValueType;
2081 Объявляет — ValueType alpha, beta;
2082 Если (ISMeanCurvature<DiffScheme2, DiffScheme1>::result(stencil, alpha, beta))
2083   Объявляет — ValueType invdxdx = ValueType(map.getInvScaleSqr()[0]);
2084   Возвращает ValueType(alpha*invdxdx/(2*math::Pow2(beta)))
2086 Возвращает 0
```

<a id="sym-1869408"></a>

## openvdb::OPENVDB_VERSION_NAME::math::GenericMap::GenericMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 2099 · function

```
openvdb::OPENVDB_VERSION_NAME::math::GenericMap::GenericMap(const GridType & g)
```

AST · строки 2099–2099

```
2099 Инициализирует — : mMap(g.transform().baseMap())
2099 Пустое тело функции.
```

<a id="sym-1869409"></a>

## openvdb::OPENVDB_VERSION_NAME::math::GenericMap::GenericMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 2101 · function

```
openvdb::OPENVDB_VERSION_NAME::math::GenericMap::GenericMap(const Transform & t)
```

AST · строки 2101–2101

```
2101 Инициализирует — : mMap(t.baseMap())
2101 Пустое тело функции.
```

<a id="sym-1869410"></a>

## openvdb::OPENVDB_VERSION_NAME::math::GenericMap::GenericMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 2102 · function

```
openvdb::OPENVDB_VERSION_NAME::math::GenericMap::GenericMap(MapBase::Ptr map)
```

AST · строки 2102–2102

```
2102 Инициализирует — : mMap(ConstPtrCast<const MapBase>(map))
2102 Пустое тело функции.
```

<a id="sym-1869411"></a>

## openvdb::OPENVDB_VERSION_NAME::math::GenericMap::GenericMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 2103 · function

```
openvdb::OPENVDB_VERSION_NAME::math::GenericMap::GenericMap(MapBase::ConstPtr map)
```

AST · строки 2103–2103

```
2103 Инициализирует — : mMap(map)
2103 Пустое тело функции.
```

<a id="sym-1869412"></a>

## openvdb::OPENVDB_VERSION_NAME::math::GenericMap::~GenericMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 2104 · function

```
openvdb::OPENVDB_VERSION_NAME::math::GenericMap::~GenericMap()
```

AST · строки 2104–2104

```
2104 Пустое тело функции.
```

<a id="sym-1869413"></a>

## openvdb::OPENVDB_VERSION_NAME::math::GenericMap::applyMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 2106 · function

```
Vec3d openvdb::OPENVDB_VERSION_NAME::math::GenericMap::applyMap(const Vec3d & in) const
```

Возвращает результат mMap->applyMap с аргументами in. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2106–2106

```
2106 Возвращает mMap->applyMap(in)
```

<a id="sym-1869414"></a>

## openvdb::OPENVDB_VERSION_NAME::math::GenericMap::applyInverseMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 2107 · function

```
Vec3d openvdb::OPENVDB_VERSION_NAME::math::GenericMap::applyInverseMap(const Vec3d & in) const
```

Возвращает результат mMap->applyInverseMap с аргументами in. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2107–2107

```
2107 Возвращает mMap->applyInverseMap(in)
```

<a id="sym-1869415"></a>

## openvdb::OPENVDB_VERSION_NAME::math::GenericMap::applyIJT

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 2109 · function

```
Vec3d openvdb::OPENVDB_VERSION_NAME::math::GenericMap::applyIJT(const Vec3d & in) const
```

Возвращает результат mMap->applyIJT с аргументами in. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2109–2109

```
2109 Возвращает mMap->applyIJT(in)
```

<a id="sym-1869416"></a>

## openvdb::OPENVDB_VERSION_NAME::math::GenericMap::applyIJT

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 2110 · function

```
Vec3d openvdb::OPENVDB_VERSION_NAME::math::GenericMap::applyIJT(const Vec3d & in,const Vec3d & pos) const
```

Возвращает результат mMap->applyIJT с аргументами in, pos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2110–2110

```
2110 Возвращает mMap->applyIJT(in, pos)
```

<a id="sym-1869417"></a>

## openvdb::OPENVDB_VERSION_NAME::math::GenericMap::applyIJC

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 2111 · function

```
Mat3d openvdb::OPENVDB_VERSION_NAME::math::GenericMap::applyIJC(const Mat3d & m) const
```

Возвращает результат mMap->applyIJC с аргументами m. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2111–2111

```
2111 Возвращает mMap->applyIJC(m)
```

<a id="sym-1869418"></a>

## openvdb::OPENVDB_VERSION_NAME::math::GenericMap::applyIJC

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 2112 · function

```
Mat3d openvdb::OPENVDB_VERSION_NAME::math::GenericMap::applyIJC(const Mat3d & m,const Vec3d & v,const Vec3d & pos) const
```

Возвращает результат mMap->applyIJC с аргументами m,v,pos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2112–2113

```
2113 Возвращает mMap->applyIJC(m,v,pos)
```

<a id="sym-1869419"></a>

## openvdb::OPENVDB_VERSION_NAME::math::GenericMap::determinant

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 2115 · function

```
double openvdb::OPENVDB_VERSION_NAME::math::GenericMap::determinant() const
```

Возвращает результат mMap->determinant без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2115–2115

```
2115 Возвращает mMap->determinant()
```

<a id="sym-1869420"></a>

## openvdb::OPENVDB_VERSION_NAME::math::GenericMap::determinant

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 2116 · function

```
double openvdb::OPENVDB_VERSION_NAME::math::GenericMap::determinant(const Vec3d & in) const
```

Возвращает результат mMap->determinant с аргументами in. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2116–2116

```
2116 Возвращает mMap->determinant(in)
```

<a id="sym-1869421"></a>

## openvdb::OPENVDB_VERSION_NAME::math::GenericMap::voxelSize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 2118 · function

```
Vec3d openvdb::OPENVDB_VERSION_NAME::math::GenericMap::voxelSize() const
```

Возвращает результат mMap->voxelSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2118–2118

```
2118 Возвращает mMap->voxelSize()
```

<a id="sym-1869422"></a>

## openvdb::OPENVDB_VERSION_NAME::math::GenericMap::voxelSize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Operators.h, строка 2119 · function

```
Vec3d openvdb::OPENVDB_VERSION_NAME::math::GenericMap::voxelSize(const Vec3d & v) const
```

Возвращает результат mMap->voxelSize с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2119–2119

```
2119 Возвращает mMap->voxelSize(v)
```

<a id="sym-1869423"></a>

## openvdb::OPENVDB_VERSION_NAME::math::closestPointOnTriangleToPoint

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Proximity.h, строка 29 · prototype

```
Vec3d openvdb::OPENVDB_VERSION_NAME::math::closestPointOnTriangleToPoint(const Vec3d & a,const Vec3d & b,const Vec3d & c,const Vec3d & p,Vec3d & uvw)
```

Реализация для этой записи пока не установлена.

<a id="sym-1869424"></a>

## openvdb::OPENVDB_VERSION_NAME::math::closestPointOnSegmentToPoint

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Proximity.h, строка 41 · prototype

```
Vec3d openvdb::OPENVDB_VERSION_NAME::math::closestPointOnSegmentToPoint(const Vec3d & a,const Vec3d & b,const Vec3d & p,double & t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1869425"></a>

## openvdb::OPENVDB_VERSION_NAME::math::QuantizedUnitVec::pack

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/QuantizedUnitVec.h, строка 22 · prototype

```
uint16_t openvdb::OPENVDB_VERSION_NAME::math::QuantizedUnitVec::pack(const Vec3<T> & vec)
```

[Разбор связанной реализации](symbols-1870.md#sym-1869429)

<a id="sym-1869426"></a>

## openvdb::OPENVDB_VERSION_NAME::math::QuantizedUnitVec::unpack

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/QuantizedUnitVec.h, строка 23 · prototype

```
Vec3s openvdb::OPENVDB_VERSION_NAME::math::QuantizedUnitVec::unpack(const uint16_t data)
```

[Разбор связанной реализации](symbols-1870.md#sym-1869430)

<a id="sym-1869427"></a>

## openvdb::OPENVDB_VERSION_NAME::math::QuantizedUnitVec::flipSignBits

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/QuantizedUnitVec.h, строка 25 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::math::QuantizedUnitVec::flipSignBits(uint16_t &)
```

[Разбор связанной реализации](symbols-1870.md#sym-1869431)

<a id="sym-1869428"></a>

## openvdb::OPENVDB_VERSION_NAME::math::QuantizedUnitVec::QuantizedUnitVec

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/QuantizedUnitVec.h, строка 28 · function

```
openvdb::OPENVDB_VERSION_NAME::math::QuantizedUnitVec::QuantizedUnitVec()
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-1869429"></a>

## openvdb::OPENVDB_VERSION_NAME::math::QuantizedUnitVec::pack

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/QuantizedUnitVec.h, строка 48 · function

```
uint16_t openvdb::OPENVDB_VERSION_NAME::math::QuantizedUnitVec::pack(const Vec3<T> & vec)
```

AST · строки 48–82

```
50 Если (math::isZero(vec))
50   Возвращает 0
52 Объявляет — uint16_t data = 0;
53 Объявляет — T x(vec[0]), y(vec[1]), z(vec[2]);
57 Если (x < T(0.0))
57   Обновляет data операцией |= с MASK_XSIGN
57   Записывает в x значение -x
58 Если (y < T(0.0))
58   Обновляет data операцией |= с MASK_YSIGN
58   Записывает в y значение -y
59 Если (z < T(0.0))
59   Обновляет data операцией |= с MASK_ZSIGN
59   Записывает в z значение -z
63 Объявляет — T w = T(126.0) / (x + y + z);
64 Объявляет — uint16_t xbits = static_cast<uint16_t>((x * w));
65 Объявляет — uint16_t ybits = static_cast<uint16_t>((y * w));
73 Если (xbits > 63)
74   Записывает в xbits значение static_cast<uint16_t>(127 - xbits)
75   Записывает в ybits значение static_cast<uint16_t>(127 - ybits)
79 Записывает в data значение static_cast<uint16_t>(data | (xbits << 7))
80 Записывает в data значение static_cast<uint16_t>(data | ybits)
81 Возвращает data
```

<a id="sym-1869430"></a>

## openvdb::OPENVDB_VERSION_NAME::math::QuantizedUnitVec::unpack

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/QuantizedUnitVec.h, строка 86 · function

```
Vec3s openvdb::OPENVDB_VERSION_NAME::math::QuantizedUnitVec::unpack(const uint16_t data)
```

AST · строки 86–105

```
88 Объявляет — const float w = sNormalizationWeights[data & MASK_SLOTS];
90 Объявляет — uint16_t xbits = static_cast<uint16_t>((data & MASK_XSLOT) >> 7);
91 Объявляет — uint16_t ybits = static_cast<uint16_t>(data & MASK_YSLOT);
94 Если ((xbits + ybits) > 126)
95   Записывает в xbits значение static_cast<uint16_t>(127 - xbits)
96   Записывает в ybits значение static_cast<uint16_t>(127 - ybits)
99 Объявляет — Vec3s vec(float(xbits) * w, float(ybits) * w, float(126 - xbits - ybits) * w);
101 Если (data & MASK_XSIGN)
101   Записывает в vec[0] значение -vec[0]
102 Если (data & MASK_YSIGN)
102   Записывает в vec[1] значение -vec[1]
103 Если (data & MASK_ZSIGN)
103   Записывает в vec[2] значение -vec[2]
104 Возвращает vec
```

<a id="sym-1869431"></a>

## openvdb::OPENVDB_VERSION_NAME::math::QuantizedUnitVec::flipSignBits

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/QuantizedUnitVec.h, строка 112 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::QuantizedUnitVec::flipSignBits(uint16_t & v)
```

AST · строки 112–115

```
114 Записывает в v значение static_cast<uint16_t>((v & MASK_SLOTS) | (~v & ~MASK_SLOTS))
```

<a id="sym-1869432"></a>

## openvdb::OPENVDB_VERSION_NAME::math::slerp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Quat.h, строка 28 · function

```
Quat<T> openvdb::OPENVDB_VERSION_NAME::math::slerp(const Quat<T> & q1,const Quat<T> & q2,T t,T tolerance=0.00001)
```

AST · строки 28–76

```
30 Объявляет — T qdot, angle, sineAngle;
32 Записывает в qdot значение q1.dot(q2)
34 Если (fabs(qdot) >= 1.0)
35   Записывает в angle значение 0
36   Записывает в sineAngle значение 0
37 Иначе
38   Записывает в angle значение acos(qdot)
39   Записывает в sineAngle значение sin(angle)
48 Если (sineAngle <= tolerance)
49   Объявляет — T s = 1.0 - t;
51   Объявляет — Quat<T> qtemp(s * q1[0] + t * q2[0], s * q1[1] + t * q2[1], s * q1[2] + t * q2[2], s * q1[3] + t * q2[3]);
59   Объявляет — double lengthSquared = qtemp.dot(qtemp);
61   Если (lengthSquared <= tolerance * tolerance)
62     Записывает в qtemp значение (t < 0.5) ? q1 : q2
63   Иначе
64     Обновляет qtemp операцией *= с 1.0 / sqrt(lengthSquared)
66   Возвращает qtemp
67 Иначе
69   Объявляет — T sine = 1.0 / sineAngle;
70   Объявляет — T a = sin((1.0 - t) * angle) * sine;
71   Объявляет — T b = sin(t * angle) * sine;
72   Возвращает Quat<T>(a * q1[0] + b * q2[0], a * q1[1] + b * q2[1], a * q1[2] + b * q2[2], a * q1[3] + b * q2[3])
```

<a id="sym-1869433"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Quat::Quat

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Quat.h, строка 89 · prototype

```
openvdb::OPENVDB_VERSION_NAME::math::Quat::Quat()
```

Явное объявление · строки 89–89

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1869434"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Quat::Quat

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Quat.h, строка 92 · function

```
openvdb::OPENVDB_VERSION_NAME::math::Quat::Quat(T x,T y,T z,T w)
```

AST · строки 92–99

```
94 Записывает в mm[0] значение x
95 Записывает в mm[1] значение y
96 Записывает в mm[2] значение z
97 Записывает в mm[3] значение w
```

<a id="sym-1869435"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Quat::Quat

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Quat.h, строка 102 · function

```
openvdb::OPENVDB_VERSION_NAME::math::Quat::Quat(T * a)
```

AST · строки 102–109

```
104 Записывает в mm[0] значение a[0]
105 Записывает в mm[1] значение a[1]
106 Записывает в mm[2] значение a[2]
107 Записывает в mm[3] значение a[3]
```

<a id="sym-1869436"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Quat::Quat

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Quat.h, строка 113 · function

```
openvdb::OPENVDB_VERSION_NAME::math::Quat::Quat(const Vec3<T> & axis,T angle)
```

AST · строки 113–125

```
115 Вызывает OPENVDB_ASSERT(isApproxEqual(axis.length(), T(1), T(1.0e-7)))
117 Объявляет — T s = T(sin(angle*T(0.5)));
119 Записывает в mm[0] значение axis.x() * s
120 Записывает в mm[1] значение axis.y() * s
121 Записывает в mm[2] значение axis.z() * s
123 Записывает в mm[3] значение T(cos(angle*T(0.5)))
```

<a id="sym-1869437"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Quat::Quat

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Quat.h, строка 128 · function

```
openvdb::OPENVDB_VERSION_NAME::math::Quat::Quat(math::Axis axis,T angle)
```

AST · строки 128–137

```
130 Объявляет — T s = T(sin(angle*T(0.5)));
132 Записывает в mm[0] значение (axis==math::X_AXIS) * s
133 Записывает в mm[1] значение (axis==math::Y_AXIS) * s
134 Записывает в mm[2] значение (axis==math::Z_AXIS) * s
136 Записывает в mm[3] значение T(cos(angle*T(0.5)))
```

<a id="sym-1869438"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Quat::Quat

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Quat.h, строка 143 · function

```
openvdb::OPENVDB_VERSION_NAME::math::Quat::Quat(const Mat3<T1> & rot,UnsafeConstruct)
```

AST · строки 143–183

```
145 Объявляет — T trace(rot.trace());
146 Если (trace > 0)
148   Объявляет — T q_w = T(0.5) * std::sqrt(trace+1);
149   Объявляет — T factor = T(0.25) / q_w;
151   Записывает в mm[0] значение factor * (rot(1,2) - rot(2,1))
152   Записывает в mm[1] значение factor * (rot(2,0) - rot(0,2))
153   Записывает в mm[2] значение factor * (rot(0,1) - rot(1,0))
154   Записывает в mm[3] значение q_w
155 Иначе
155   Если (rot(0,0) > rot(1,1) && rot(0,0) > rot(2,2))
157     Объявляет — T q_x = T(0.5) * std::sqrt(rot(0,0)- rot(1,1)-rot(2,2)+1);
158     Объявляет — T factor = T(0.25) / q_x;
160     Записывает в mm[0] значение q_x
161     Записывает в mm[1] значение factor * (rot(0,1) + rot(1,0))
162     Записывает в mm[2] значение factor * (rot(2,0) + rot(0,2))
163     Записывает в mm[3] значение factor * (rot(1,2) - rot(2,1))
164   Иначе
164     Если (rot(1,1) > rot(2,2))
166       Объявляет — T q_y = T(0.5) * std::sqrt(rot(1,1)-rot(0,0)-rot(2,2)+1);
167       Объявляет — T factor = T(0.25) / q_y;
169       Записывает в mm[0] значение factor * (rot(0,1) + rot(1,0))
170       Записывает в mm[1] значение q_y
171       Записывает в mm[2] значение factor * (rot(1,2) + rot(2,1))
172       Записывает в mm[3] значение factor * (rot(2,0) - rot(0,2))
173     Иначе
175       Объявляет — T q_z = T(0.5) * std::sqrt(rot(2,2)-rot(0,0)-rot(1,1)+1);
176       Объявляет — T factor = T(0.25) / q_z;
178       Записывает в mm[0] значение factor * (rot(2,0) + rot(0,2))
179       Записывает в mm[1] значение factor * (rot(1,2) + rot(2,1))
180       Записывает в mm[2] значение q_z
181       Записывает в mm[3] значение factor * (rot(0,1) - rot(1,0))
```

<a id="sym-1869439"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Quat::__anon97570abc0102

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Quat.h, строка 188 · function

```
openvdb::OPENVDB_VERSION_NAME::math::Quat::__anon97570abc0102()
```

Лямбда AST · строки 188–199

```
188 Захват лямбды — [&]
190 Если (!isUnitary(rot))
191   Вызывает OPENVDB_THROW(ArithmeticError, "A non-rotation matrix can not be used to construct a quaternion")
194 Если (!isApproxEqual(rot.det(), T1(1)))
195   Вызывает OPENVDB_THROW(ArithmeticError, "A reflection matrix can not be used to construct a quaternion")
198 Возвращает rot
```

<a id="sym-1869440"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Quat::__anon97570abc0202

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Quat.h, строка 199 · function

```
openvdb::OPENVDB_VERSION_NAME::math::Quat::__anon97570abc0202()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1869440)

<a id="sym-1869441"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Quat::Quat

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Quat.h, строка 187 · function

```
openvdb::OPENVDB_VERSION_NAME::math::Quat::Quat(const Mat3<T1> & rot)
```

AST · строки 187–201

```
188 Инициализирует — : Quat([&](){ // verify that the matrix is really a rotation if(!isUnitary(rot)) { // unitary is reflection or rotation OPENVDB_THROW(ArithmeticError, "A non-rotation matrix can not be used to construct a quaternion"); } if (!isApproxEqual(rot.det(), T1(1))) { // rule out reflection OPENVDB_THROW(ArithmeticError, "A reflection matrix can not be used to construct a quaternion"); } return rot; }(), UnsafeConstruct{})
200 Пустое тело функции.
```

<a id="sym-1869442"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Quat::x

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Quat.h, строка 204 · function

```
T & openvdb::OPENVDB_VERSION_NAME::math::Quat::x()
```

Возвращает результат индексирования mm значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа mm.

Границы Ctags · строки 204–204

```
204 Возвращает mm[0]
```

<a id="sym-1869443"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Quat::y

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Quat.h, строка 205 · function

```
T & openvdb::OPENVDB_VERSION_NAME::math::Quat::y()
```

Возвращает результат индексирования mm значением 1. Проверка допустимости индекса внутри оператора [] зависит от типа mm.

Границы Ctags · строки 205–205

```
205 Возвращает mm[1]
```

<a id="sym-1869444"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Quat::z

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Quat.h, строка 206 · function

```
T & openvdb::OPENVDB_VERSION_NAME::math::Quat::z()
```

Возвращает результат индексирования mm значением 2. Проверка допустимости индекса внутри оператора [] зависит от типа mm.

Границы Ctags · строки 206–206

```
206 Возвращает mm[2]
```

<a id="sym-1869445"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Quat::w

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Quat.h, строка 207 · function

```
T & openvdb::OPENVDB_VERSION_NAME::math::Quat::w()
```

Возвращает результат индексирования mm значением 3. Проверка допустимости индекса внутри оператора [] зависит от типа mm.

Границы Ctags · строки 207–207

```
207 Возвращает mm[3]
```

<a id="sym-1869446"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Quat::x

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Quat.h, строка 210 · function

```
T openvdb::OPENVDB_VERSION_NAME::math::Quat::x() const
```

Возвращает результат индексирования mm значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа mm.

AST · строки 210–210

```
210 Возвращает mm[0]
```

<a id="sym-1869447"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Quat::y

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Quat.h, строка 211 · function

```
T openvdb::OPENVDB_VERSION_NAME::math::Quat::y() const
```

Возвращает результат индексирования mm значением 1. Проверка допустимости индекса внутри оператора [] зависит от типа mm.

AST · строки 211–211

```
211 Возвращает mm[1]
```

<a id="sym-1869448"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Quat::z

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Quat.h, строка 212 · function

```
T openvdb::OPENVDB_VERSION_NAME::math::Quat::z() const
```

Возвращает результат индексирования mm значением 2. Проверка допустимости индекса внутри оператора [] зависит от типа mm.

AST · строки 212–212

```
212 Возвращает mm[2]
```

<a id="sym-1869449"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Quat::w

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Quat.h, строка 213 · function

```
T openvdb::OPENVDB_VERSION_NAME::math::Quat::w() const
```

Возвращает результат индексирования mm значением 3. Проверка допустимости индекса внутри оператора [] зависит от типа mm.

AST · строки 213–213

```
213 Возвращает mm[3]
```

<a id="sym-1869450"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Quat::numElements

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Quat.h, строка 216 · function

```
unsigned openvdb::OPENVDB_VERSION_NAME::math::Quat::numElements()
```

AST · строки 216–216

```
216 Возвращает 4
```

<a id="sym-1869451"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Quat::operator []

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Quat.h, строка 219 · function

```
T & openvdb::OPENVDB_VERSION_NAME::math::Quat::operator [](int i)
```

Возвращает результат индексирования mm значением i. Проверка допустимости индекса внутри оператора [] зависит от типа mm.

Границы Ctags · строки 219–219

```
219 Возвращает mm[i]
```

<a id="sym-1869452"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Quat::operator []

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Quat.h, строка 222 · function

```
T openvdb::OPENVDB_VERSION_NAME::math::Quat::operator [](int i) const
```

Возвращает результат индексирования mm значением i. Проверка допустимости индекса внутри оператора [] зависит от типа mm.

AST · строки 222–222

```
222 Возвращает mm[i]
```

<a id="sym-1869453"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Quat::operator T*

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Quat.h, строка 225 · function

```
openvdb::OPENVDB_VERSION_NAME::math::Quat::operator T*()
```

Границы Ctags · строки 225–225

```
225 Возвращает mm
```

<a id="sym-1869454"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Quat::operator const T*

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Quat.h, строка 226 · function

```
openvdb::OPENVDB_VERSION_NAME::math::Quat::operator const T*() const
```

Границы Ctags · строки 226–226

```
226 Возвращает mm
```

<a id="sym-1869455"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Quat::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Quat.h, строка 229 · function

```
T & openvdb::OPENVDB_VERSION_NAME::math::Quat::operator ()(int i)
```

Возвращает результат индексирования mm значением i. Проверка допустимости индекса внутри оператора [] зависит от типа mm.

Границы Ctags · строки 229–229

```
229 Возвращает mm[i]
```

<a id="sym-1869456"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Quat::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Quat.h, строка 232 · function

```
T openvdb::OPENVDB_VERSION_NAME::math::Quat::operator ()(int i) const
```

Возвращает результат индексирования mm значением i. Проверка допустимости индекса внутри оператора [] зависит от типа mm.

AST · строки 232–232

```
232 Возвращает mm[i]
```

<a id="sym-1869457"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Quat::angle

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Quat.h, строка 235 · function

```
T openvdb::OPENVDB_VERSION_NAME::math::Quat::angle() const
```

AST · строки 235–247

```
237 Объявляет — T sqrLength = mm[0]*mm[0] + mm[1]*mm[1] + mm[2]*mm[2];
239 Если ( sqrLength > 1.0e-8 )
241   Возвращает T(T(2.0) * acos(mm[3]))
243 Иначе
245   Возвращает T(0.0)
```

<a id="sym-1869458"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Quat::axis

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Quat.h, строка 250 · function

```
Vec3<T> openvdb::OPENVDB_VERSION_NAME::math::Quat::axis() const
```

AST · строки 250–263

```
252 Объявляет — T sqrLength = mm[0]*mm[0] + mm[1]*mm[1] + mm[2]*mm[2];
254 Если ( sqrLength > 1.0e-8 )
256   Объявляет — T invLength = T(T(1)/sqrt(sqrLength));
258   Возвращает Vec3<T>( mm[0]*invLength, mm[1]*invLength, mm[2]*invLength )
259 Иначе
261   Возвращает Vec3<T>(1,0,0)
```

<a id="sym-1869459"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Quat::init

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Quat.h, строка 267 · function

```
Quat & openvdb::OPENVDB_VERSION_NAME::math::Quat::init(T x,T y,T z,T w)
```

Границы Ctags · строки 267–271

```
269 Записывает в mm[0] значение x
269 Записывает в mm[1] значение y
269 Записывает в mm[2] значение z
269 Записывает в mm[3] значение w
270 Возвращает *this
```

<a id="sym-1869460"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Quat::init

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Quat.h, строка 274 · function

```
Quat & openvdb::OPENVDB_VERSION_NAME::math::Quat::init()
```

Возвращает результат setIdentity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 274–274

```
274 Возвращает setIdentity()
```

<a id="sym-1869461"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Quat::setAxisAngle

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Quat.h, строка 278 · function

```
Quat & openvdb::OPENVDB_VERSION_NAME::math::Quat::setAxisAngle(const Vec3<T> & axis,T angle)
```

Границы Ctags · строки 278–290

```
281 Объявляет — T s = T(sin(angle*T(0.5)));
283 Записывает в mm[0] значение axis.x() * s
284 Записывает в mm[1] значение axis.y() * s
285 Записывает в mm[2] значение axis.z() * s
287 Записывает в mm[3] значение T(cos(angle*T(0.5)))
289 Возвращает *this
```

<a id="sym-1869462"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Quat::setZero

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Quat.h, строка 293 · function

```
Quat & openvdb::OPENVDB_VERSION_NAME::math::Quat::setZero()
```

Границы Ctags · строки 293–297

```
295 Записывает в mm[0] значение mm[1] = mm[2] = mm[3] = 0
296 Возвращает *this
```

<a id="sym-1869463"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Quat::setIdentity

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Quat.h, строка 300 · function

```
Quat & openvdb::OPENVDB_VERSION_NAME::math::Quat::setIdentity()
```

Границы Ctags · строки 300–305

```
302 Записывает в mm[0] значение mm[1] = mm[2] = 0
303 Записывает в mm[3] значение 1
304 Возвращает *this
```

<a id="sym-1869464"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Quat::eulerAngles

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Quat.h, строка 308 · function

```
Vec3<T> openvdb::OPENVDB_VERSION_NAME::math::Quat::eulerAngles(RotationOrder rotationOrder) const
```

AST · строки 308–309

```
309 Возвращает math::eulerAngles(Mat3<T>(*this), rotationOrder)
```

<a id="sym-1869465"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Quat::operator ==

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Quat.h, строка 312 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::Quat::operator ==(const Quat & q) const
```

AST · строки 312–318

```
314 Возвращает (isExactlyEqual(mm[0],q.mm[0]) && isExactlyEqual(mm[1],q.mm[1]) && isExactlyEqual(mm[2],q.mm[2]) && isExactlyEqual(mm[3],q.mm[3]) )
```

<a id="sym-1869466"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Quat::eq

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Quat.h, строка 321 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::Quat::eq(const Quat & q,T eps=1.0e-7) const
```

AST · строки 321–325

```
323 Возвращает isApproxEqual(mm[0],q.mm[0],eps) && isApproxEqual(mm[1],q.mm[1],eps) && isApproxEqual(mm[2],q.mm[2],eps) && isApproxEqual(mm[3],q.mm[3],eps)
```

<a id="sym-1869467"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Quat::operator +=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Quat.h, строка 328 · function

```
Quat & openvdb::OPENVDB_VERSION_NAME::math::Quat::operator +=(const Quat & q)
```

Границы Ctags · строки 328–336

```
330 Обновляет mm[0] операцией += с q.mm[0]
331 Обновляет mm[1] операцией += с q.mm[1]
332 Обновляет mm[2] операцией += с q.mm[2]
333 Обновляет mm[3] операцией += с q.mm[3]
335 Возвращает *this
```

<a id="sym-1869468"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Quat::operator -=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Quat.h, строка 339 · function

```
Quat & openvdb::OPENVDB_VERSION_NAME::math::Quat::operator -=(const Quat & q)
```

Границы Ctags · строки 339–347

```
341 Обновляет mm[0] операцией -= с q.mm[0]
342 Обновляет mm[1] операцией -= с q.mm[1]
343 Обновляет mm[2] операцией -= с q.mm[2]
344 Обновляет mm[3] операцией -= с q.mm[3]
346 Возвращает *this
```

<a id="sym-1869469"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Quat::operator *=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Quat.h, строка 350 · function

```
Quat & openvdb::OPENVDB_VERSION_NAME::math::Quat::operator *=(T scalar)
```

Границы Ctags · строки 350–358

```
352 Обновляет mm[0] операцией *= с scalar
353 Обновляет mm[1] операцией *= с scalar
354 Обновляет mm[2] операцией *= с scalar
355 Обновляет mm[3] операцией *= с scalar
357 Возвращает *this
```

<a id="sym-1869470"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Quat::operator +

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Quat.h, строка 361 · function

```
Quat openvdb::OPENVDB_VERSION_NAME::math::Quat::operator +(const Quat & q) const
```

AST · строки 361–364

```
363 Возвращает Quat<T>(mm[0]+q.mm[0], mm[1]+q.mm[1], mm[2]+q.mm[2], mm[3]+q.mm[3])
```

<a id="sym-1869471"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Quat::operator -

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Quat.h, строка 367 · function

```
Quat openvdb::OPENVDB_VERSION_NAME::math::Quat::operator -(const Quat & q) const
```

AST · строки 367–370

```
369 Возвращает Quat<T>(mm[0]-q.mm[0], mm[1]-q.mm[1], mm[2]-q.mm[2], mm[3]-q.mm[3])
```

<a id="sym-1869472"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Quat::operator *

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Quat.h, строка 373 · function

```
Quat openvdb::OPENVDB_VERSION_NAME::math::Quat::operator *(const Quat & q) const
```

AST · строки 373–384

```
375 Объявляет — Quat<T> prod;
377 Записывает в prod.mm[0] значение mm[3]*q.mm[0] + mm[0]*q.mm[3] + mm[1]*q.mm[2] - mm[2]*q.mm[1]
378 Записывает в prod.mm[1] значение mm[3]*q.mm[1] + mm[1]*q.mm[3] + mm[2]*q.mm[0] - mm[0]*q.mm[2]
379 Записывает в prod.mm[2] значение mm[3]*q.mm[2] + mm[2]*q.mm[3] + mm[0]*q.mm[1] - mm[1]*q.mm[0]
380 Записывает в prod.mm[3] значение mm[3]*q.mm[3] - mm[0]*q.mm[0] - mm[1]*q.mm[1] - mm[2]*q.mm[2]
382 Возвращает prod
```

<a id="sym-1869473"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Quat::operator *=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Quat.h, строка 387 · function

```
Quat openvdb::OPENVDB_VERSION_NAME::math::Quat::operator *=(const Quat & q)
```

AST · строки 387–391

```
389 Записывает в *this значение *this * q
390 Возвращает *this
```

<a id="sym-1869474"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Quat::operator *

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Quat.h, строка 394 · function

```
Quat openvdb::OPENVDB_VERSION_NAME::math::Quat::operator *(T scalar) const
```

AST · строки 394–397

```
396 Возвращает Quat<T>(mm[0]*scalar, mm[1]*scalar, mm[2]*scalar, mm[3]*scalar)
```

<a id="sym-1869475"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Quat::operator /

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Quat.h, строка 400 · function

```
Quat openvdb::OPENVDB_VERSION_NAME::math::Quat::operator /(T scalar) const
```

AST · строки 400–403

```
402 Возвращает Quat<T>(mm[0]/scalar, mm[1]/scalar, mm[2]/scalar, mm[3]/scalar)
```

<a id="sym-1869476"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Quat::operator -

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Quat.h, строка 406 · function

```
Quat openvdb::OPENVDB_VERSION_NAME::math::Quat::operator -() const
```

AST · строки 406–407

```
407 Возвращает Quat<T>(-mm[0], -mm[1], -mm[2], -mm[3])
```

<a id="sym-1869477"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Quat::add

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Quat.h, строка 411 · function

```
Quat & openvdb::OPENVDB_VERSION_NAME::math::Quat::add(const Quat & q1,const Quat & q2)
```

Границы Ctags · строки 411–419

```
413 Записывает в mm[0] значение q1.mm[0] + q2.mm[0]
414 Записывает в mm[1] значение q1.mm[1] + q2.mm[1]
415 Записывает в mm[2] значение q1.mm[2] + q2.mm[2]
416 Записывает в mm[3] значение q1.mm[3] + q2.mm[3]
418 Возвращает *this
```

<a id="sym-1869478"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Quat::sub

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Quat.h, строка 423 · function

```
Quat & openvdb::OPENVDB_VERSION_NAME::math::Quat::sub(const Quat & q1,const Quat & q2)
```

Границы Ctags · строки 423–431

```
425 Записывает в mm[0] значение q1.mm[0] - q2.mm[0]
426 Записывает в mm[1] значение q1.mm[1] - q2.mm[1]
427 Записывает в mm[2] значение q1.mm[2] - q2.mm[2]
428 Записывает в mm[3] значение q1.mm[3] - q2.mm[3]
430 Возвращает *this
```

<a id="sym-1869479"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Quat::mult

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Quat.h, строка 435 · function

```
Quat & openvdb::OPENVDB_VERSION_NAME::math::Quat::mult(const Quat & q1,const Quat & q2)
```

Границы Ctags · строки 435–447

```
437 Записывает в mm[0] значение q1.mm[3]*q2.mm[0] + q1.mm[0]*q2.mm[3] + q1.mm[1]*q2.mm[2] - q1.mm[2]*q2.mm[1]
439 Записывает в mm[1] значение q1.mm[3]*q2.mm[1] + q1.mm[1]*q2.mm[3] + q1.mm[2]*q2.mm[0] - q1.mm[0]*q2.mm[2]
441 Записывает в mm[2] значение q1.mm[3]*q2.mm[2] + q1.mm[2]*q2.mm[3] + q1.mm[0]*q2.mm[1] - q1.mm[1]*q2.mm[0]
443 Записывает в mm[3] значение q1.mm[3]*q2.mm[3] - q1.mm[0]*q2.mm[0] - q1.mm[1]*q2.mm[1] - q1.mm[2]*q2.mm[2]
446 Возвращает *this
```

<a id="sym-1869480"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Quat::scale

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Quat.h, строка 451 · function

```
Quat & openvdb::OPENVDB_VERSION_NAME::math::Quat::scale(T scale,const Quat & q)
```

Границы Ctags · строки 451–459

```
453 Записывает в mm[0] значение scale * q.mm[0]
454 Записывает в mm[1] значение scale * q.mm[1]
455 Записывает в mm[2] значение scale * q.mm[2]
456 Записывает в mm[3] значение scale * q.mm[3]
458 Возвращает *this
```

<a id="sym-1869481"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Quat::dot

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Quat.h, строка 462 · function

```
T openvdb::OPENVDB_VERSION_NAME::math::Quat::dot(const Quat & q) const
```

AST · строки 462–465

```
464 Возвращает (mm[0]*q.mm[0] + mm[1]*q.mm[1] + mm[2]*q.mm[2] + mm[3]*q.mm[3])
```

<a id="sym-1869482"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Quat::derivative

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Quat.h, строка 469 · function

```
Quat openvdb::OPENVDB_VERSION_NAME::math::Quat::derivative(const Vec3<T> & omega) const
```

AST · строки 469–475

```
471 Возвращает Quat<T>( +w()*omega.x() -z()*omega.y() +y()*omega.z() , +z()*omega.x() +w()*omega.y() -x()*omega.z() , -y()*omega.x() +x()*omega.y() +w()*omega.z() , -x()*omega.x() -y()*omega.y() -z()*omega.z() )
```

<a id="sym-1869483"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Quat::normalize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Quat.h, строка 478 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::Quat::normalize(T eps=T (1.0e-8))
```

AST · строки 478–484

```
480 Объявляет — T d = T(sqrt(mm[0]*mm[0] + mm[1]*mm[1] + mm[2]*mm[2] + mm[3]*mm[3]));
481 Если ( isApproxEqual(d, T(0.0), eps) )
481   Возвращает false
482 Обновляет *this операцией *= с ( T(1)/d )
483 Возвращает true
```

<a id="sym-1869484"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Quat::unit

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Quat.h, строка 487 · function

```
Quat openvdb::OPENVDB_VERSION_NAME::math::Quat::unit() const
```

AST · строки 487–494

```
489 Объявляет — T d = sqrt(mm[0]*mm[0] + mm[1]*mm[1] + mm[2]*mm[2] + mm[3]*mm[3]);
490 Если ( isExactlyEqual(d , T(0.0) ) )
491   Вызывает OPENVDB_THROW(ArithmeticError, "Normalizing degenerate quaternion")
493 Возвращает *this / d
```

<a id="sym-1869485"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Quat::inverse

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Quat.h, строка 497 · function

```
Quat openvdb::OPENVDB_VERSION_NAME::math::Quat::inverse(T tolerance=T (0)) const
```

AST · строки 497–506

```
499 Объявляет — T d = mm[0]*mm[0] + mm[1]*mm[1] + mm[2]*mm[2] + mm[3]*mm[3];
500 Если ( isApproxEqual(d, T(0.0), tolerance) )
501   Вызывает OPENVDB_THROW(ArithmeticError, "Cannot invert degenerate quaternion")
503 Объявляет — Quat result = *this/-d;
504 Записывает в result.mm[3] значение -result.mm[3]
505 Возвращает result
```

<a id="sym-1869486"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Quat::conjugate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Quat.h, строка 511 · function

```
Quat openvdb::OPENVDB_VERSION_NAME::math::Quat::conjugate() const
```

AST · строки 511–514

```
513 Возвращает Quat<T>(-mm[0], -mm[1], -mm[2], mm[3])
```

<a id="sym-1869487"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Quat::rotateVector

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Quat.h, строка 517 · function

```
Vec3<T> openvdb::OPENVDB_VERSION_NAME::math::Quat::rotateVector(const Vec3<T> & v) const
```

AST · строки 517–521

```
519 Объявляет — Mat3<T> m(*this);
520 Возвращает m.transform(v)
```

<a id="sym-1869488"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Quat::zero

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Quat.h, строка 524 · function

```
Quat openvdb::OPENVDB_VERSION_NAME::math::Quat::zero()
```

AST · строки 524–524

```
524 Возвращает Quat<T>(0,0,0,0)
```

<a id="sym-1869489"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Quat::identity

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Quat.h, строка 525 · function

```
Quat openvdb::OPENVDB_VERSION_NAME::math::Quat::identity()
```

AST · строки 525–525

```
525 Возвращает Quat<T>(0,0,0,1)
```

<a id="sym-1869490"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Quat::str

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Quat.h, строка 528 · function

```
std::string openvdb::OPENVDB_VERSION_NAME::math::Quat::str() const
```

AST · строки 528–543

```
530 Объявляет — std::ostringstream buffer;
532 Операция — buffer << "["
535 Цикл — for (unsigned j(0); j < 4; j++)
536   Если (j)
536     Операция — buffer << ", "
537   Операция — buffer << mm[j]
540 Операция — buffer << "]"
542 Возвращает buffer.str()
```

<a id="sym-1869491"></a>

## openvdb::OPENVDB_VERSION_NAME::math::operator <<

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Quat.h, строка 546 · function

```
std::ostream & openvdb::OPENVDB_VERSION_NAME::math::operator <<(std::ostream & stream,const Quat & q)
```

Границы Ctags · строки 546–550

```
548 Операция — stream << q.str()
549 Возвращает stream
```

<a id="sym-1869492"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Quat::write

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Quat.h, строка 554 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::Quat::write(std::ostream & os) const
```

AST · строки 554–554

```
554 Вызывает os.write(static_cast<char*>(&mm), sizeof(T) * 4)
```

<a id="sym-1869493"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Quat::read

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Quat.h, строка 555 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::Quat::read(std::istream & is)
```

AST · строки 555–555

```
555 Вызывает is.read(static_cast<char*>(&mm), sizeof(T) * 4)
```

<a id="sym-1869494"></a>

## openvdb::OPENVDB_VERSION_NAME::math::operator *

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Quat.h, строка 563 · function

```
Quat<T> openvdb::OPENVDB_VERSION_NAME::math::operator *(S scalar,const Quat<T> & q)
```

AST · строки 563–563

```
563 Возвращает q*scalar
```

<a id="sym-1869495"></a>

## openvdb::OPENVDB_VERSION_NAME::math::slerp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Quat.h, строка 570 · function

```
Mat3<T> openvdb::OPENVDB_VERSION_NAME::math::slerp(const Mat3<T0> & m1,const Mat3<T0> & m2,T t)
```

AST · строки 570–582

```
572 Операция — using MatType = Mat3<T>;
574 Объявляет — Quat<T> q1(m1);
575 Объявляет — Quat<T> q2(m2);
577 Если (q1.dot(q2) < 0)
577   Обновляет q2 операцией *= с -1
579 Объявляет — Quat<T> qslerp = slerp<T>(q1, q2, static_cast<T>(t));
580 Объявляет — MatType m = rotation<MatType>(qslerp);
581 Возвращает m
```

<a id="sym-1869496"></a>

## openvdb::OPENVDB_VERSION_NAME::math::bezLerp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Quat.h, строка 595 · function

```
Mat3<T> openvdb::OPENVDB_VERSION_NAME::math::bezLerp(const Mat3<T0> & m1,const Mat3<T0> & m2,const Mat3<T0> & m3,const Mat3<T0> & m4,T t)
```

AST · строки 595–609

```
599 Объявляет — Mat3<T> m00, m01, m02, m10, m11;
601 Записывает в m00 значение slerp(m1, m2, t)
602 Записывает в m01 значение slerp(m2, m3, t)
603 Записывает в m02 значение slerp(m3, m4, t)
605 Записывает в m10 значение slerp(m00, m01, t)
606 Записывает в m11 значение slerp(m01, m02, t)
608 Возвращает slerp(m10, m11, t)
```

<a id="sym-1869497"></a>

## openvdb::OPENVDB_VERSION_NAME::zeroVal

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Quat.h, строка 620 · function

```
math::Quats openvdb::OPENVDB_VERSION_NAME::zeroVal()
```

Возвращает результат math::Quats::zero без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 620–620

```
620 Возвращает math::Quats::zero()
```

<a id="sym-1869498"></a>

## openvdb::OPENVDB_VERSION_NAME::zeroVal

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Quat.h, строка 621 · function

```
math::Quatd openvdb::OPENVDB_VERSION_NAME::zeroVal()
```

Возвращает результат math::Quatd::zero без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 621–621

```
621 Возвращает math::Quatd::zero()
```

<a id="sym-1869499"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Ray::TimeSpan::TimeSpan

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Ray.h, строка 40 · function

```
openvdb::OPENVDB_VERSION_NAME::math::Ray::TimeSpan::TimeSpan()
```

AST · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-1869500"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Ray::TimeSpan::TimeSpan

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Ray.h, строка 42 · function

```
openvdb::OPENVDB_VERSION_NAME::math::Ray::TimeSpan::TimeSpan(RealT _t0,RealT _t1)
```

AST · строки 42–42

```
42 Инициализирует — : t0(_t0), t1(_t1)
42 Пустое тело функции.
```

<a id="sym-1869501"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Ray::TimeSpan::set

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Ray.h, строка 44 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::Ray::TimeSpan::set(RealT _t0,RealT _t1)
```

AST · строки 44–44

```
44 Записывает в t0 значение _t0
44 Записывает в t1 значение _t1
```

<a id="sym-1869502"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Ray::TimeSpan::get

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Ray.h, строка 46 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::Ray::TimeSpan::get(RealT & _t0,RealT & _t1) const
```

AST · строки 46–46

```
46 Записывает в _t0 значение t0
46 Записывает в _t1 значение t1
```

<a id="sym-1869503"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Ray::TimeSpan::valid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Ray.h, строка 48 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::Ray::TimeSpan::valid(RealT eps=math::Delta<RealT>::value ()) const
```

AST · строки 48–48

```
48 Возвращает (t1-t0)>eps
```

<a id="sym-1869504"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Ray::TimeSpan::mid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Ray.h, строка 50 · function

```
RealT openvdb::OPENVDB_VERSION_NAME::math::Ray::TimeSpan::mid() const
```

AST · строки 50–50

```
50 Возвращает 0.5*(t0 + t1)
```

<a id="sym-1869505"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Ray::TimeSpan::scale

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Ray.h, строка 52 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::Ray::TimeSpan::scale(RealT s)
```

AST · строки 52–52

```
52 Вызывает OPENVDB_ASSERT(s>0)
52 Обновляет t0 операцией *= с s
52 Обновляет t1 операцией *= с s
```

<a id="sym-1869506"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Ray::TimeSpan::test

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Ray.h, строка 54 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::Ray::TimeSpan::test(RealT t) const
```

AST · строки 54–54

```
54 Возвращает (t>=t0 && t<=t1)
```

<a id="sym-1869507"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Ray::Ray

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Ray.h, строка 57 · function

```
openvdb::OPENVDB_VERSION_NAME::math::Ray::Ray(const Vec3Type & eye=Vec3Type (0,0,0),const Vec3Type & direction=Vec3Type (1,0,0),RealT t0=math::Delta<RealT>::value (),RealT t1=std::numeric_limits<RealT>::max ())
```

AST · строки 57–63

```
61 Инициализирует — : mEye(eye), mDir(direction), mInvDir(1/mDir), mTimeSpan(t0, t1)
62 Пустое тело функции.
```

<a id="sym-1869508"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Ray::setEye

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Ray.h, строка 65 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::Ray::setEye(const Vec3Type & eye)
```

Выполняет присваивание mEye из eye. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 65–65

```
65 Записывает в mEye значение eye
```

<a id="sym-1869509"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Ray::setDir

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Ray.h, строка 67 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::Ray::setDir(const Vec3Type & dir)
```

AST · строки 67–71

```
69 Записывает в mDir значение dir
70 Записывает в mInvDir значение 1/mDir
```

<a id="sym-1869510"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Ray::setMinTime

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Ray.h, строка 73 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::Ray::setMinTime(RealT t0)
```

AST · строки 73–73

```
73 Вызывает OPENVDB_ASSERT(t0>0)
73 Записывает в mTimeSpan.t0 значение t0
```

<a id="sym-1869511"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Ray::setMaxTime

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Ray.h, строка 75 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::Ray::setMaxTime(RealT t1)
```

AST · строки 75–75

```
75 Вызывает OPENVDB_ASSERT(t1>0)
75 Записывает в mTimeSpan.t1 значение t1
```

<a id="sym-1869512"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Ray::setTimes

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Ray.h, строка 77 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::Ray::setTimes(RealT t0=math::Delta<RealT>::value (),RealT t1=std::numeric_limits<RealT>::max ())
```

AST · строки 77–83

```
81 Вызывает OPENVDB_ASSERT(t0>0 && t1>0)
82 Вызывает mTimeSpan.set(t0, t1)
```

<a id="sym-1869513"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Ray::scaleTimes

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Ray.h, строка 85 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::Ray::scaleTimes(RealT scale)
```

Передаёт управление mTimeSpan.scale с аргументами scale. Сам вызов записан как отдельная инструкция.

AST · строки 85–85

```
85 Вызывает mTimeSpan.scale(scale)
```

<a id="sym-1869514"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Ray::reset

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Ray.h, строка 87 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::Ray::reset(const Vec3Type & eye,const Vec3Type & direction,RealT t0=math::Delta<RealT>::value (),RealT t1=std::numeric_limits<RealT>::max ())
```

AST · строки 87–96

```
93 Вызывает this->setEye(eye)
94 Вызывает this->setDir(direction)
95 Вызывает this->setTimes(t0, t1)
```

<a id="sym-1869515"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Ray::eye

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Ray.h, строка 98 · function

```
const Vec3T & openvdb::OPENVDB_VERSION_NAME::math::Ray::eye() const
```

Границы Ctags · строки 98–98

```
98 Возвращает mEye
```

<a id="sym-1869516"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Ray::dir

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Ray.h, строка 100 · function

```
const Vec3T & openvdb::OPENVDB_VERSION_NAME::math::Ray::dir() const
```

Границы Ctags · строки 100–100

```
100 Возвращает mDir
```

<a id="sym-1869517"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Ray::invDir

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Ray.h, строка 102 · function

```
const Vec3T & openvdb::OPENVDB_VERSION_NAME::math::Ray::invDir() const
```

Границы Ctags · строки 102–102

```
102 Возвращает mInvDir
```

<a id="sym-1869518"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Ray::t0

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Ray.h, строка 104 · function

```
RealT openvdb::OPENVDB_VERSION_NAME::math::Ray::t0() const
```

AST · строки 104–104

```
104 Возвращает mTimeSpan.t0
```

<a id="sym-1869519"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Ray::t1

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Ray.h, строка 106 · function

```
RealT openvdb::OPENVDB_VERSION_NAME::math::Ray::t1() const
```

AST · строки 106–106

```
106 Возвращает mTimeSpan.t1
```

<a id="sym-1869520"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Ray::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Ray.h, строка 109 · function

```
Vec3R openvdb::OPENVDB_VERSION_NAME::math::Ray::operator ()(RealT time) const
```

AST · строки 109–109

```
109 Возвращает mEye + mDir * time
```

<a id="sym-1869521"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Ray::start

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Ray.h, строка 112 · function

```
Vec3R openvdb::OPENVDB_VERSION_NAME::math::Ray::start() const
```

AST · строки 112–112

```
112 Возвращает (*this)(mTimeSpan.t0)
```

<a id="sym-1869522"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Ray::end

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Ray.h, строка 115 · function

```
Vec3R openvdb::OPENVDB_VERSION_NAME::math::Ray::end() const
```

AST · строки 115–115

```
115 Возвращает (*this)(mTimeSpan.t1)
```

<a id="sym-1869523"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Ray::mid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Ray.h, строка 118 · function

```
Vec3R openvdb::OPENVDB_VERSION_NAME::math::Ray::mid() const
```

AST · строки 118–118

```
118 Возвращает (*this)(mTimeSpan.mid())
```

<a id="sym-1869524"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Ray::valid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Ray.h, строка 121 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::Ray::valid(RealT eps=math::Delta<float>::value ()) const
```

Возвращает результат mTimeSpan.valid с аргументами eps. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–121

```
121 Возвращает mTimeSpan.valid(eps)
```

<a id="sym-1869525"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Ray::test

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Ray.h, строка 124 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::Ray::test(RealT time) const
```

Возвращает результат mTimeSpan.test с аргументами time. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–124

```
124 Возвращает mTimeSpan.test(time)
```

<a id="sym-1869526"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Ray::applyMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Ray.h, строка 133 · function

```
Ray openvdb::OPENVDB_VERSION_NAME::math::Ray::applyMap(const MapType & map) const
```

AST · строки 133–142

```
135 Вызывает OPENVDB_ASSERT(map.isLinear())
136 Вызывает OPENVDB_ASSERT(math::isRelOrApproxEqual(mDir.length(), RealT(1), Tolerance<RealT>::value(), Delta<RealT>::value()))
138 Объявляет — const Vec3T eye = map.applyMap(mEye);
139 Объявляет — const Vec3T dir = map.applyJacobian(mDir);
140 Объявляет — const RealT length = dir.length();
141 Возвращает Ray(eye, dir/length, length*mTimeSpan.t0, length*mTimeSpan.t1)
```

<a id="sym-1869527"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Ray::applyInverseMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Ray.h, строка 151 · function

```
Ray openvdb::OPENVDB_VERSION_NAME::math::Ray::applyInverseMap(const MapType & map) const
```

AST · строки 151–159

```
153 Вызывает OPENVDB_ASSERT(map.isLinear())
154 Вызывает OPENVDB_ASSERT(math::isRelOrApproxEqual(mDir.length(), RealT(1), Tolerance<RealT>::value(), Delta<RealT>::value()))
155 Объявляет — const Vec3T eye = map.applyInverseMap(mEye);
156 Объявляет — const Vec3T dir = map.applyInverseJacobian(mDir);
157 Объявляет — const RealT length = dir.length();
158 Возвращает Ray(eye, dir/length, length*mTimeSpan.t0, length*mTimeSpan.t1)
```

<a id="sym-1869528"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Ray::indexToWorld

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Ray.h, строка 164 · function

```
Ray openvdb::OPENVDB_VERSION_NAME::math::Ray::indexToWorld(const GridType & grid) const
```

AST · строки 164–167

```
166 Возвращает this->applyMap(*(grid.transform().baseMap()))
```

<a id="sym-1869529"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Ray::worldToIndex

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Ray.h, строка 172 · function

```
Ray openvdb::OPENVDB_VERSION_NAME::math::Ray::worldToIndex(const GridType & grid) const
```

AST · строки 172–175

```
174 Возвращает this->applyInverseMap(*(grid.transform().baseMap()))
```

<a id="sym-1869530"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Ray::intersects

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Ray.h, строка 184 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::Ray::intersects(const Vec3T & center,RealT radius,RealT & t0,RealT & t1) const
```

AST · строки 184–203

```
186 Объявляет — const Vec3T origin = mEye - center;
187 Объявляет — const RealT A = mDir.lengthSqr();
188 Объявляет — const RealT B = 2 * mDir.dot(origin);
189 Объявляет — const RealT C = origin.lengthSqr() - radius * radius;
190 Объявляет — const RealT D = B * B - 4 * A * C;
192 Если (D < 0)
192   Возвращает false
194 Объявляет — const RealT Q = RealT(-0.5)*(B<0 ? (B + Sqrt(D)) : (B - Sqrt(D)));
196 Записывает в t0 значение Q / A
197 Записывает в t1 значение C / Q
199 Если (t0 > t1)
199   Вызывает std::swap(t0, t1)
200 Если (t0 < mTimeSpan.t0)
200   Записывает в t0 значение mTimeSpan.t0
201 Если (t1 > mTimeSpan.t1)
201   Записывает в t1 значение mTimeSpan.t1
202 Возвращает t0 <= t1
```

<a id="sym-1869531"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Ray::intersects

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Ray.h, строка 208 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::Ray::intersects(const Vec3T & center,RealT radius) const
```

AST · строки 208–212

```
210 Объявляет — RealT t0, t1;
211 Возвращает this->intersects(center, radius, t0, t1)>0
```

<a id="sym-1869532"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Ray::clip

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Ray.h, строка 218 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::Ray::clip(const Vec3T & center,RealT radius)
```

AST · строки 218–224

```
220 Объявляет — RealT t0, t1;
221 Объявляет — const bool hit = this->intersects(center, radius, t0, t1);
222 Если (hit)
222   Вызывает mTimeSpan.set(t0, t1)
223 Возвращает hit
```

<a id="sym-1869533"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Ray::intersects

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Ray.h, строка 234 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::Ray::intersects(const BBoxT & bbox,RealT & t0,RealT & t1) const
```

AST · строки 234–246

```
236 Вызывает mTimeSpan.get(t0, t1)
237 Цикл — for (int i = 0; i < 3; ++i)
238   Объявляет — RealT a = (bbox.min()[i] - mEye[i]) * mInvDir[i];
239   Объявляет — RealT b = (bbox.max()[i] - mEye[i]) * mInvDir[i];
240   Если (a > b)
240     Вызывает std::swap(a, b)
241   Если (a > t0)
241     Записывает в t0 значение a
242   Если (b < t1)
242     Записывает в t1 значение b
243   Если (t0 > t1)
243     Возвращает false
245 Возвращает true
```

<a id="sym-1869534"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Ray::intersects

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Ray.h, строка 251 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::Ray::intersects(const BBoxT & bbox) const
```

AST · строки 251–255

```
253 Объявляет — RealT t0, t1;
254 Возвращает this->intersects(bbox, t0, t1)
```

<a id="sym-1869535"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Ray::clip

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Ray.h, строка 261 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::Ray::clip(const BBoxT & bbox)
```

AST · строки 261–267

```
263 Объявляет — RealT t0, t1;
264 Объявляет — const bool hit = this->intersects(bbox, t0, t1);
265 Если (hit)
265   Вызывает mTimeSpan.set(t0, t1)
266 Возвращает hit
```

<a id="sym-1869536"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Ray::intersects

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Ray.h, строка 274 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::Ray::intersects(const Vec3T & normal,RealT distance,RealT & t) const
```

AST · строки 274–280

```
276 Объявляет — const RealT cosAngle = mDir.dot(normal);
277 Если (math::isApproxZero(cosAngle))
277   Возвращает false
278 Записывает в t значение (distance - mEye.dot(normal))/cosAngle
279 Возвращает this->test(t)
```

<a id="sym-1869537"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Ray::intersects

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Ray.h, строка 287 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::Ray::intersects(const Vec3T & normal,const Vec3T & point,RealT & t) const
```

AST · строки 287–290

```
289 Возвращает this->intersects(normal, point.dot(normal), t)
```

<a id="sym-1869538"></a>

## openvdb::OPENVDB_VERSION_NAME::math::operator <<

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Ray.h, строка 301 · function

```
std::ostream & openvdb::OPENVDB_VERSION_NAME::math::operator <<(std::ostream & os,const Ray<RealT> & r)
```

Границы Ctags · строки 301–306

```
303 Операция — os << "eye=" << r.eye() << " dir=" << r.dir() << " 1/dir="<<r.invDir() << " t0=" << r.t0() << " t1=" << r.t1()
305 Возвращает os
```

<a id="sym-1869539"></a>

## openvdb::OPENVDB_VERSION_NAME::math::MinMax::MinMax

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stats.h, строка 39 · function

```
openvdb::OPENVDB_VERSION_NAME::math::MinMax::MinMax()
```

AST · строки 39–43

```
39 Инициализирует — : mMin(Limits::max()), mMax(Limits::lowest())
41 Операция — static_assert(std::numeric_limits<ValueType>::is_specialized, "openvdb::math::MinMax default constructor requires a std::numeric_limits specialization");
```

<a id="sym-1869540"></a>

## openvdb::OPENVDB_VERSION_NAME::math::MinMax::MinMax

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stats.h, строка 46 · function

```
openvdb::OPENVDB_VERSION_NAME::math::MinMax::MinMax(const ValueType & min,const ValueType & max)
```

AST · строки 46–47

```
47 Инициализирует — : mMin(min), mMax(max)
47 Пустое тело функции.
```

<a id="sym-1869541"></a>

## openvdb::OPENVDB_VERSION_NAME::math::MinMax::add

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stats.h, строка 50 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::MinMax::add(const ValueType & val,const Less & less=Less ())
```

AST · строки 50–54

```
52 Если (less(val, mMin))
52   Записывает в mMin значение val
53 Если (less(mMax, val))
53   Записывает в mMax значение val
```

<a id="sym-1869542"></a>

## openvdb::OPENVDB_VERSION_NAME::math::MinMax::min

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stats.h, строка 57 · function

```
const ValueType & openvdb::OPENVDB_VERSION_NAME::math::MinMax::min() const
```

Границы Ctags · строки 57–57

```
57 Возвращает mMin
```

<a id="sym-1869543"></a>

## openvdb::OPENVDB_VERSION_NAME::math::MinMax::max

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stats.h, строка 60 · function

```
const ValueType & openvdb::OPENVDB_VERSION_NAME::math::MinMax::max() const
```

Границы Ctags · строки 60–60

```
60 Возвращает mMax
```

<a id="sym-1869544"></a>

## openvdb::OPENVDB_VERSION_NAME::math::MinMax::add

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stats.h, строка 63 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::MinMax::add(const MinMax & other,const Less & less=Less ())
```

AST · строки 63–67

```
65 Если (less(other.mMin, mMin))
65   Записывает в mMin значение other.mMin
66 Если (less(mMax, other.mMax))
66   Записывает в mMax значение other.mMax
```

<a id="sym-1869545"></a>

## openvdb::OPENVDB_VERSION_NAME::math::MinMax::print

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stats.h, строка 70 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::MinMax::print(const std::string & name="",std::ostream & strm=std::cout,int precision=3) const
```

AST · строки 70–80

```
74 Объявляет — std::ostringstream os;
75 Операция — os << std::setprecision(precision) << std::setiosflags(std::ios::fixed)
76 Операция — os << "MinMax "
77 Если (!name.empty())
77   Операция — os << "for \"" << name << "\" "
78 Операция — os << "  Min=" << mMin << ", Max=" << mMax << std::endl
79 Операция — strm << os.str()
```

<a id="sym-1869546"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Extrema::Extrema

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stats.h, строка 95 · function

```
openvdb::OPENVDB_VERSION_NAME::math::Extrema::Extrema()
```

AST · строки 95–100

```
96 Инициализирует — : mSize(0) , mMin(std::numeric_limits<double>::max()) , mMax(-mMin)
99 Пустое тело функции.
```

<a id="sym-1869547"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Extrema::add

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stats.h, строка 103 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::Extrema::add(double val)
```

AST · строки 103–108

```
105 Операция — ++mSize
106 Записывает в mMin значение std::min<double>(val, mMin)
107 Записывает в mMax значение std::max<double>(val, mMax)
```

<a id="sym-1869548"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Extrema::add

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stats.h, строка 111 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::Extrema::add(double val,uint64_t n)
```

AST · строки 111–116

```
113 Обновляет mSize операцией += с n
114 Записывает в mMin значение std::min<double>(val, mMin)
115 Записывает в mMax значение std::max<double>(val, mMax)
```

<a id="sym-1869549"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Extrema::size

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stats.h, строка 119 · function

```
uint64_t openvdb::OPENVDB_VERSION_NAME::math::Extrema::size() const
```

AST · строки 119–119

```
119 Возвращает mSize
```

<a id="sym-1869550"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Extrema::min

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stats.h, строка 122 · function

```
double openvdb::OPENVDB_VERSION_NAME::math::Extrema::min() const
```

AST · строки 122–122

```
122 Возвращает mMin
```

<a id="sym-1869551"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Extrema::max

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stats.h, строка 125 · function

```
double openvdb::OPENVDB_VERSION_NAME::math::Extrema::max() const
```

AST · строки 125–125

```
125 Возвращает mMax
```

<a id="sym-1869552"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Extrema::range

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stats.h, строка 128 · function

```
double openvdb::OPENVDB_VERSION_NAME::math::Extrema::range() const
```

AST · строки 128–128

```
128 Возвращает mMax - mMin
```

<a id="sym-1869553"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Extrema::add

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stats.h, строка 131 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::Extrema::add(const Extrema & other)
```

AST · строки 131–134

```
133 Если (other.mSize > 0)
133   Вызывает this->join(other)
```

<a id="sym-1869554"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Extrema::print

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stats.h, строка 137 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::Extrema::print(const std::string & name="",std::ostream & strm=std::cout,int precision=3) const
```

AST · строки 137–154

```
141 Объявляет — std::ostringstream os;
142 Операция — os << std::setprecision(precision) << std::setiosflags(std::ios::fixed)
143 Операция — os << "Extrema "
144 Если (!name.empty())
144   Операция — os << "for \"" << name << "\" "
145 Если (mSize>0)
146   Операция — os << "with " << mSize << " samples:\n" << "  Min=" << mMin << ", Max=" << mMax << ", Range="<< this->range() << std::endl
150 Иначе
151   Операция — os << ": no samples were added." << std::endl
153 Операция — strm << os.str()
```

<a id="sym-1869555"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Extrema::join

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stats.h, строка 158 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::Extrema::join(const Extrema & other)
```

AST · строки 158–164

```
160 Вызывает OPENVDB_ASSERT(other.mSize > 0)
161 Обновляет mSize операцией += с other.mSize
162 Записывает в mMin значение std::min<double>(mMin, other.mMin)
163 Записывает в mMax значение std::max<double>(mMax, other.mMax)
```

<a id="sym-1869556"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Stats::Stats

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stats.h, строка 182 · function

```
openvdb::OPENVDB_VERSION_NAME::math::Stats::Stats()
```

AST · строки 182–187

```
183 Инициализирует — : Extrema() , mAvg(0.0) , mAux(0.0)
186 Пустое тело функции.
```

<a id="sym-1869557"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Stats::add

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stats.h, строка 190 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::Stats::add(double val)
```

AST · строки 190–196

```
192 Вызывает Extrema::add(val)
193 Объявляет — const double delta = val - mAvg;
194 Обновляет mAvg операцией += с delta/double(mSize)
195 Обновляет mAux операцией += с delta*(val - mAvg)
```

<a id="sym-1869558"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Stats::add

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stats.h, строка 199 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::Stats::add(double val,uint64_t n)
```

AST · строки 199–206

```
201 Объявляет — const double denom = 1.0/double(mSize + n);
202 Объявляет — const double delta = val - mAvg;
203 Обновляет mAvg операцией += с denom * delta * double(n)
204 Обновляет mAux операцией += с denom * delta * delta * double(mSize) * double(n)
205 Вызывает Extrema::add(val, n)
```

<a id="sym-1869559"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Stats::add

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stats.h, строка 209 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::Stats::add(const Stats & other)
```

AST · строки 209–218

```
211 Если (other.mSize > 0)
212   Объявляет — const double denom = 1.0/double(mSize + other.mSize);
213   Объявляет — const double delta = other.mAvg - mAvg;
214   Обновляет mAvg операцией += с denom * delta * double(other.mSize)
215   Обновляет mAux операцией += с other.mAux + denom * delta * delta * double(mSize) * double(other.mSize)
216   Вызывает Extrema::join(other)
```

<a id="sym-1869560"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Stats::avg

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stats.h, строка 222 · function

```
double openvdb::OPENVDB_VERSION_NAME::math::Stats::avg() const
```

AST · строки 222–222

```
222 Возвращает mAvg
```

<a id="sym-1869561"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Stats::mean

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stats.h, строка 223 · function

```
double openvdb::OPENVDB_VERSION_NAME::math::Stats::mean() const
```

AST · строки 223–223

```
223 Возвращает mAvg
```

<a id="sym-1869562"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Stats::var

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stats.h, строка 230 · function

```
double openvdb::OPENVDB_VERSION_NAME::math::Stats::var() const
```

AST · строки 230–230

```
230 Возвращает mSize<2 ? 0.0 : mAux/double(mSize)
```

<a id="sym-1869563"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Stats::variance

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stats.h, строка 231 · function

```
double openvdb::OPENVDB_VERSION_NAME::math::Stats::variance() const
```

Возвращает результат this->var без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 231–231

```
231 Возвращает this->var()
```

<a id="sym-1869564"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Stats::std

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stats.h, строка 237 · function

```
double openvdb::OPENVDB_VERSION_NAME::math::Stats::std() const
```

AST · строки 237–237

```
237 Возвращает sqrt(this->var())
```

<a id="sym-1869565"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Stats::stdDev

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stats.h, строка 238 · function

```
double openvdb::OPENVDB_VERSION_NAME::math::Stats::stdDev() const
```

Возвращает результат this->std без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 238–238

```
238 Возвращает this->std()
```

<a id="sym-1869566"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Stats::print

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stats.h, строка 242 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::Stats::print(const std::string & name="",std::ostream & strm=std::cout,int precision=3) const
```

AST · строки 242–261

```
246 Объявляет — std::ostringstream os;
247 Операция — os << std::setprecision(precision) << std::setiosflags(std::ios::fixed)
248 Операция — os << "Statistics "
249 Если (!name.empty())
249   Операция — os << "for \"" << name << "\" "
250 Если (mSize>0)
251   Операция — os << "with " << mSize << " samples:\n" << "  Min=" << mMin << ", Max=" << mMax << ", Ave=" << mAvg << ", Std=" << this->stdDev() << ", Var=" << this->variance() << std::endl
257 Иначе
258   Операция — os << ": no samples were added." << std::endl
260 Операция — strm << os.str()
```

<a id="sym-1869567"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Histogram::Histogram

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stats.h, строка 280 · function

```
openvdb::OPENVDB_VERSION_NAME::math::Histogram::Histogram(double min,double max,size_t numBins=10)
```

AST · строки 280–290

```
281 Инициализирует — : mSize(0), mMin(min), mMax(max + 1e-10), mDelta(double(numBins)/(max-min)), mBins(numBins)
284 Если ( mMax <= mMin )
285   Вызывает OPENVDB_THROW(ValueError, "Histogram: expected min < max")
286 Иначе
286   Если ( numBins == 0 )
287     Вызывает OPENVDB_THROW(ValueError, "Histogram: expected at least one bin")
289 Цикл — for (size_t i=0; i<numBins; ++i)
289   Записывает в mBins[i] значение 0
```

<a id="sym-1869568"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Histogram::Histogram

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stats.h, строка 294 · function

```
openvdb::OPENVDB_VERSION_NAME::math::Histogram::Histogram(const Stats & s,size_t numBins=10)
```

AST · строки 294–304

```
294 Инициализирует — : mSize(0), mMin(s.min()), mMax(s.max()+1e-10), mDelta(double(numBins)/(mMax-mMin)), mBins(numBins)
298 Если ( mMax <= mMin )
299   Вызывает OPENVDB_THROW(ValueError, "Histogram: expected min < max")
300 Иначе
300   Если ( numBins == 0 )
301     Вызывает OPENVDB_THROW(ValueError, "Histogram: expected at least one bin")
303 Цикл — for (size_t i=0; i<numBins; ++i)
303   Записывает в mBins[i] значение 0
```

<a id="sym-1869569"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Histogram::add

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stats.h, строка 309 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::Histogram::add(double val,uint64_t n=1)
```

AST · строки 309–315

```
311 Если (val<mMin || val>mMax)
311   Возвращает false
312 Обновляет mBins[size_t(mDelta*(val-mMin))] операцией += с n
313 Обновляет mSize операцией += с n
314 Возвращает true
```

<a id="sym-1869570"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Histogram::add

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stats.h, строка 319 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::Histogram::add(const Histogram & other)
```

AST · строки 319–326

```
321 Если (!isApproxEqual(mMin, other.mMin) || !isApproxEqual(mMax, other.mMax) || mBins.size() != other.mBins.size())
322   Возвращает false
323 Цикл — for (size_t i=0, e=mBins.size(); i!=e; ++i)
323   Обновляет mBins[i] операцией += с other.mBins[i]
324 Обновляет mSize операцией += с other.mSize
325 Возвращает true
```

<a id="sym-1869571"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Histogram::numBins

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stats.h, строка 329 · function

```
size_t openvdb::OPENVDB_VERSION_NAME::math::Histogram::numBins() const
```

Возвращает результат mBins.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 329–329

```
329 Возвращает mBins.size()
```

<a id="sym-1869572"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Histogram::min

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stats.h, строка 331 · function

```
double openvdb::OPENVDB_VERSION_NAME::math::Histogram::min() const
```

AST · строки 331–331

```
331 Возвращает mMin
```

<a id="sym-1869573"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Histogram::max

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stats.h, строка 333 · function

```
double openvdb::OPENVDB_VERSION_NAME::math::Histogram::max() const
```

AST · строки 333–333

```
333 Возвращает mMax
```

<a id="sym-1869574"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Histogram::min

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stats.h, строка 335 · function

```
double openvdb::OPENVDB_VERSION_NAME::math::Histogram::min(int n) const
```

AST · строки 335–335

```
335 Возвращает mMin+n/mDelta
```

<a id="sym-1869575"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Histogram::max

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stats.h, строка 337 · function

```
double openvdb::OPENVDB_VERSION_NAME::math::Histogram::max(int n) const
```

AST · строки 337–337

```
337 Возвращает mMin+(n+1)/mDelta
```

<a id="sym-1869576"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Histogram::count

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stats.h, строка 339 · function

```
uint64_t openvdb::OPENVDB_VERSION_NAME::math::Histogram::count(int n) const
```

Возвращает результат индексирования mBins значением n. Проверка допустимости индекса внутри оператора [] зависит от типа mBins.

AST · строки 339–339

```
339 Возвращает mBins[n]
```

<a id="sym-1869577"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Histogram::size

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stats.h, строка 341 · function

```
uint64_t openvdb::OPENVDB_VERSION_NAME::math::Histogram::size() const
```

AST · строки 341–341

```
341 Возвращает mSize
```

<a id="sym-1869578"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Histogram::print

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stats.h, строка 344 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::Histogram::print(const std::string & name="",std::ostream & strm=std::cout) const
```

AST · строки 344–367

```
348 Объявляет — std::ostringstream os;
349 Операция — os << std::setprecision(6) << std::setiosflags(std::ios::fixed) << std::endl
350 Операция — os << "Histogram "
351 Если (!name.empty())
351   Операция — os << "for \"" << name << "\" "
352 Если (mSize > 0)
353   Операция — os << "with " << mSize << " samples:\n"
354   Операция — os << "==============================================================\n"
355   Операция — os << "||  #   |       Min      |       Max      | Frequency |  %  ||\n"
356   Операция — os << "==============================================================\n"
357   Цикл — for (int i = 0, e = int(mBins.size()); i != e; ++i)
358     Операция — os << "|| " << std::setw(4) << i << " | " << std::setw(14) << this->min(i) << " | " << std::setw(14) << this->max(i) << " | " << std::setw(9) << mBins[i] << " | " << std::setw(3) << (100*mBins[i]/mSize) << " ||\n"
362   Операция — os << "==============================================================\n"
363 Иначе
364   Операция — os << ": no samples were added." << std::endl
366 Операция — strm << os.str()
```

<a id="sym-1869579"></a>

## openvdb::OPENVDB_VERSION_NAME::math::BaseStencil::moveTo

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stencils.h, строка 47 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::BaseStencil::moveTo(const Coord & ijk)
```

AST · строки 47–52

```
49 Записывает в mCenter значение ijk
50 Записывает в mValues[0] значение mAcc.getValue(ijk)
51 Вызывает static_cast<DerivedType&>(*this).init(mCenter)
```

<a id="sym-1869580"></a>

## openvdb::OPENVDB_VERSION_NAME::math::BaseStencil::moveTo

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stencils.h, строка 59 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::BaseStencil::moveTo(const Coord & ijk,const ValueType & centerValue)
```

AST · строки 59–64

```
61 Записывает в mCenter значение ijk
62 Записывает в mValues[0] значение centerValue
63 Вызывает static_cast<DerivedType&>(*this).init(mCenter)
```

<a id="sym-1869581"></a>

## openvdb::OPENVDB_VERSION_NAME::math::BaseStencil::moveTo

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stencils.h, строка 72 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::BaseStencil::moveTo(const IterType & iter)
```

AST · строки 72–77

```
74 Записывает в mCenter значение iter.getCoord()
75 Записывает в mValues[0] значение *iter
76 Вызывает static_cast<DerivedType&>(*this).init(mCenter)
```

<a id="sym-1869582"></a>

## openvdb::OPENVDB_VERSION_NAME::math::BaseStencil::moveTo

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stencils.h, строка 86 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::BaseStencil::moveTo(const Vec3<RealType> & xyz)
```

AST · строки 86–90

```
88 Объявляет — Coord ijk = Coord::floor(xyz);
89 Если (ijk != mCenter)
89   Вызывает this->moveTo(ijk)
```

<a id="sym-1869583"></a>

## openvdb::OPENVDB_VERSION_NAME::math::BaseStencil::getValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stencils.h, строка 97 · function

```
const ValueType & openvdb::OPENVDB_VERSION_NAME::math::BaseStencil::getValue(unsigned int pos=0) const
```

Границы Ctags · строки 97–101

```
99 Вызывает OPENVDB_ASSERT(pos < mValues.size())
100 Возвращает mValues[pos]
```

<a id="sym-1869584"></a>

## openvdb::OPENVDB_VERSION_NAME::math::BaseStencil::getValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stencils.h, строка 105 · function

```
const ValueType & openvdb::OPENVDB_VERSION_NAME::math::BaseStencil::getValue() const
```

Границы Ctags · строки 105–108

```
107 Возвращает mValues[static_cast<const DerivedType&>(*this).template pos<i,j,k>()]
```

<a id="sym-1869585"></a>

## openvdb::OPENVDB_VERSION_NAME::math::BaseStencil::setValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stencils.h, строка 112 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::BaseStencil::setValue(const ValueType & value)
```

AST · строки 112–115

```
114 Записывает в mValues[static_cast<const DerivedType&>(*this).template pos<i,j,k>()] значение value
```

<a id="sym-1869586"></a>

## openvdb::OPENVDB_VERSION_NAME::math::BaseStencil::size

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stencils.h, строка 118 · function

```
int openvdb::OPENVDB_VERSION_NAME::math::BaseStencil::size()
```

Возвращает результат mValues.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–118

```
118 Возвращает mValues.size()
```

<a id="sym-1869587"></a>

## openvdb::OPENVDB_VERSION_NAME::math::BaseStencil::median

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stencils.h, строка 121 · function

```
ValueType openvdb::OPENVDB_VERSION_NAME::math::BaseStencil::median() const
```

AST · строки 121–135

```
123 Объявляет — BufferType tmp(mValues);
124 Вызывает OPENVDB_ASSERT(!tmp.empty())
125 Объявляет — size_t midpoint = (tmp.size() - 1) >> 1;
127 Ветка препроцессора — #if !defined(_MSC_VER) || _MSC_VER < 1924
128   Вызывает std::nth_element(tmp.begin(), tmp.begin() + midpoint, tmp.end())
129   Ветка препроцессора — #else
131     Вызывает std::nth_element(tmp.begin(), tmp.begin() + midpoint, tmp.end(), std::less<ValueType>())
134 Возвращает tmp[midpoint]
```

<a id="sym-1869588"></a>

## openvdb::OPENVDB_VERSION_NAME::math::BaseStencil::mean

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stencils.h, строка 138 · function

```
ValueType openvdb::OPENVDB_VERSION_NAME::math::BaseStencil::mean() const
```

AST · строки 138–143

```
140 Объявляет — ValueType sum = 0.0;
141 Цикл — for (int n = 0, s = int(mValues.size()); n < s; ++n)
141   Обновляет sum операцией += с mValues[n]
142 Возвращает sum / ValueType(mValues.size())
```

<a id="sym-1869589"></a>

## openvdb::OPENVDB_VERSION_NAME::math::BaseStencil::min

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stencils.h, строка 146 · function

```
ValueType openvdb::OPENVDB_VERSION_NAME::math::BaseStencil::min() const
```

AST · строки 146–150

```
148 Объявляет — const auto iter = std::min_element(mValues.begin(), mValues.end());
149 Возвращает *iter
```

<a id="sym-1869590"></a>

## openvdb::OPENVDB_VERSION_NAME::math::BaseStencil::max

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stencils.h, строка 153 · function

```
ValueType openvdb::OPENVDB_VERSION_NAME::math::BaseStencil::max() const
```

AST · строки 153–157

```
155 Объявляет — const auto iter = std::max_element(mValues.begin(), mValues.end());
156 Возвращает *iter
```

<a id="sym-1869591"></a>

## openvdb::OPENVDB_VERSION_NAME::math::BaseStencil::getCenterCoord

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stencils.h, строка 160 · function

```
const Coord & openvdb::OPENVDB_VERSION_NAME::math::BaseStencil::getCenterCoord() const
```

Границы Ctags · строки 160–160

```
160 Возвращает mCenter
```

<a id="sym-1869592"></a>

## openvdb::OPENVDB_VERSION_NAME::math::BaseStencil::getCenterValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stencils.h, строка 163 · function

```
const ValueType & openvdb::OPENVDB_VERSION_NAME::math::BaseStencil::getCenterValue() const
```

Возвращает результат индексирования mValues значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа mValues.

Границы Ctags · строки 163–163

```
163 Возвращает mValues[0]
```

<a id="sym-1869593"></a>

## openvdb::OPENVDB_VERSION_NAME::math::BaseStencil::intersects

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stencils.h, строка 167 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::BaseStencil::intersects(const ValueType & isoValue=zeroVal<ValueType> ()) const
```

AST · строки 167–176

```
169 Объявляет — const bool less = this->getValue< 0, 0, 0>() < isoValue;
170 Возвращает (less ^ (this->getValue<-1, 0, 0>() < isoValue)) || (less ^ (this->getValue< 1, 0, 0>() < isoValue)) || (less ^ (this->getValue< 0,-1, 0>() < isoValue)) || (less ^ (this->getValue< 0, 1, 0>() < isoValue)) || (less ^ (this->getValue< 0, 0,-1>() < isoValue)) || (less ^ (this->getValue< 0, 0, 1>() < isoValue))
```

<a id="sym-1869594"></a>

## openvdb::OPENVDB_VERSION_NAME::math::BaseStencil::intersectionMask

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stencils.h, строка 188 · function

```
std::bitset<6> openvdb::OPENVDB_VERSION_NAME::math::BaseStencil::intersectionMask(const ValueType & isoValue=zeroVal<ValueType> ()) const
```

AST · строки 188–199

```
190 Объявляет — std::bitset<6> mask;
191 Объявляет — const bool less = this->getValue< 0, 0, 0>() < isoValue;
192 Записывает в mask[0] значение less ^ (this->getValue<-1, 0, 0>() < isoValue)
193 Записывает в mask[1] значение less ^ (this->getValue< 1, 0, 0>() < isoValue)
194 Записывает в mask[2] значение less ^ (this->getValue< 0,-1, 0>() < isoValue)
195 Записывает в mask[3] значение less ^ (this->getValue< 0, 1, 0>() < isoValue)
196 Записывает в mask[4] значение less ^ (this->getValue< 0, 0,-1>() < isoValue)
197 Записывает в mask[5] значение less ^ (this->getValue< 0, 0, 1>() < isoValue)
198 Возвращает mask
```

<a id="sym-1869595"></a>

## openvdb::OPENVDB_VERSION_NAME::math::BaseStencil::grid

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stencils.h, строка 203 · function

```
const GridType & openvdb::OPENVDB_VERSION_NAME::math::BaseStencil::grid() const
```

Границы Ctags · строки 203–203

```
203 Возвращает *mGrid
```

<a id="sym-1869596"></a>

## openvdb::OPENVDB_VERSION_NAME::math::BaseStencil::accessor

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stencils.h, строка 207 · function

```
const AccessorType & openvdb::OPENVDB_VERSION_NAME::math::BaseStencil::accessor() const
```

Границы Ctags · строки 207–207

```
207 Возвращает mAcc
```

<a id="sym-1869597"></a>

## openvdb::OPENVDB_VERSION_NAME::math::BaseStencil::BaseStencil

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stencils.h, строка 211 · function

```
openvdb::OPENVDB_VERSION_NAME::math::BaseStencil::BaseStencil(const GridType & grid,int size)
```

AST · строки 211–217

```
212 Инициализирует — : mGrid(&grid) , mAcc(grid.tree()) , mValues(size) , mCenter(Coord::max())
216 Пустое тело функции.
```

<a id="sym-1869598"></a>

## openvdb::OPENVDB_VERSION_NAME::math::SevenPointStencil::SevenPointStencil

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stencils.h, строка 257 · function

```
openvdb::OPENVDB_VERSION_NAME::math::SevenPointStencil::SevenPointStencil(const GridT & grid)
```

AST · строки 257–257

```
257 Инициализирует — : BaseType(grid, SIZE)
257 Пустое тело функции.
```

<a id="sym-1869599"></a>

## openvdb::OPENVDB_VERSION_NAME::math::SevenPointStencil::pos

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stencils.h, строка 261 · function

```
unsigned int openvdb::OPENVDB_VERSION_NAME::math::SevenPointStencil::pos() const
```

AST · строки 261–261

```
261 Возвращает SevenPt<i,j,k>::idx
```

<a id="sym-1869600"></a>

## openvdb::OPENVDB_VERSION_NAME::math::SevenPointStencil::init

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stencils.h, строка 264 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::SevenPointStencil::init(const Coord & ijk)
```

AST · строки 264–274

```
266 Вызывает BaseType::template setValue<-1, 0, 0>(mAcc.getValue(ijk.offsetBy(-1, 0, 0)))
267 Вызывает BaseType::template setValue< 1, 0, 0>(mAcc.getValue(ijk.offsetBy( 1, 0, 0)))
269 Вызывает BaseType::template setValue< 0,-1, 0>(mAcc.getValue(ijk.offsetBy( 0,-1, 0)))
270 Вызывает BaseType::template setValue< 0, 1, 0>(mAcc.getValue(ijk.offsetBy( 0, 1, 0)))
272 Вызывает BaseType::template setValue< 0, 0,-1>(mAcc.getValue(ijk.offsetBy( 0, 0,-1)))
273 Вызывает BaseType::template setValue< 0, 0, 1>(mAcc.getValue(ijk.offsetBy( 0, 0, 1)))
```

<a id="sym-1869601"></a>

## openvdb::OPENVDB_VERSION_NAME::math::BoxStencil::BoxStencil

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stencils.h, строка 311 · function

```
openvdb::OPENVDB_VERSION_NAME::math::BoxStencil::BoxStencil(const GridType & grid)
```

AST · строки 311–311

```
311 Инициализирует — : BaseType(grid, SIZE)
311 Пустое тело функции.
```

<a id="sym-1869602"></a>

## openvdb::OPENVDB_VERSION_NAME::math::BoxStencil::pos

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stencils.h, строка 315 · function

```
unsigned int openvdb::OPENVDB_VERSION_NAME::math::BoxStencil::pos() const
```

AST · строки 315–315

```
315 Возвращает BoxPt<i,j,k>::idx
```

<a id="sym-1869603"></a>

## openvdb::OPENVDB_VERSION_NAME::math::BoxStencil::intersects

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stencils.h, строка 319 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::BoxStencil::intersects(const ValueType & isoValue=zeroVal<ValueType> ()) const
```

AST · строки 319–329

```
321 Объявляет — const bool less = mValues[0] < isoValue;
322 Возвращает (less ^ (mValues[1] < isoValue)) || (less ^ (mValues[2] < isoValue)) || (less ^ (mValues[3] < isoValue)) || (less ^ (mValues[4] < isoValue)) || (less ^ (mValues[5] < isoValue)) || (less ^ (mValues[6] < isoValue)) || (less ^ (mValues[7] < isoValue))
```

<a id="sym-1869604"></a>

## openvdb::OPENVDB_VERSION_NAME::math::BoxStencil::interpolation

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stencils.h, строка 338 · function

```
ValueType openvdb::OPENVDB_VERSION_NAME::math::BoxStencil::interpolation(const math::Vec3<ValueType> & xyz) const
```

AST с фрагментами · строки 338–363

```
340 Объявляет — OPENVDB_NO_TYPE_CONVERSION_WARNING_BEGIN const ValueType u = xyz[0] - BaseType::mCenter[0];
342 Объявляет — const ValueType v = xyz[1] - BaseType::mCenter[1];
343 Объявляет — const ValueType w = xyz[2] - BaseType::mCenter[2];
344 Объявляет — OPENVDB_NO_TYPE_CONVERSION_WARNING_END OPENVDB_ASSERT(u>=0 && u<=1);
347 Вызывает OPENVDB_ASSERT(v>=0 && v<=1)
348 Вызывает OPENVDB_ASSERT(w>=0 && w<=1)
350 Объявляет — ValueType V = BaseType::template getValue<0,0,0>();
351 Объявляет — ValueType A = static_cast<ValueType>(V + (BaseType::template getValue<0,0,1>() - V) * w);
352 Записывает в V значение BaseType::template getValue< 0, 1, 0>()
353 Объявляет — ValueType B = static_cast<ValueType>(V + (BaseType::template getValue<0,1,1>() - V) * w);
354 Объявляет — ValueType C = static_cast<ValueType>(A + (B - A) * v);
356 Записывает в V значение BaseType::template getValue<1,0,0>()
357 Записывает в A значение static_cast<ValueType>(V + (BaseType::template getValue<1,0,1>() - V) * w)
358 Записывает в V значение BaseType::template getValue<1,1,0>()
359 Записывает в B значение static_cast<ValueType>(V + (BaseType::template getValue<1,1,1>() - V) * w)
360 Объявляет — ValueType D = static_cast<ValueType>(A + (B - A) * v);
362 Возвращает static_cast<ValueType>(C + (D - C) * u)
```

<a id="sym-1869605"></a>

## openvdb::OPENVDB_VERSION_NAME::math::BoxStencil::gradient

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stencils.h, строка 372 · function

```
math::Vec3<ValueType> openvdb::OPENVDB_VERSION_NAME::math::BoxStencil::gradient(const math::Vec3<ValueType> & xyz) const
```

AST с фрагментами · строки 372–414

```
374 Объявляет — OPENVDB_NO_TYPE_CONVERSION_WARNING_BEGIN const ValueType u = xyz[0] - BaseType::mCenter[0];
376 Объявляет — const ValueType v = xyz[1] - BaseType::mCenter[1];
377 Объявляет — const ValueType w = xyz[2] - BaseType::mCenter[2];
378 Объявляет — OPENVDB_NO_TYPE_CONVERSION_WARNING_END OPENVDB_ASSERT(u>=0 && u<=1);
381 Вызывает OPENVDB_ASSERT(v>=0 && v<=1)
382 Вызывает OPENVDB_ASSERT(w>=0 && w<=1)
384 Объявляет — ValueType D[4]={BaseType::template getValue<0,0,1>()-BaseType::template getValue<0,0,0>(), BaseType::template getValue<0,1,1>()-BaseType::template getValue<0,1,0>(), BaseType::template getValue<1,0,1>()-BaseType::template getValue<1,0,0>(), BaseType::template getValue<1,1,1>()-BaseType::template getValue<1,1,0>()};
390 Объявляет — ValueType A = static_cast<ValueType>(D[0] + (D[1]- D[0]) * v);
391 Объявляет — ValueType B = static_cast<ValueType>(D[2] + (D[3]- D[2]) * v);
392 Объявляет — math::Vec3<ValueType> grad(zeroVal<ValueType>(), zeroVal<ValueType>(), static_cast<ValueType>(A + (B - A) * u));
396 Записывает в D[0] значение static_cast<ValueType>(BaseType::template getValue<0,0,0>() + D[0] * w)
397 Записывает в D[1] значение static_cast<ValueType>(BaseType::template getValue<0,1,0>() + D[1] * w)
398 Записывает в D[2] значение static_cast<ValueType>(BaseType::template getValue<1,0,0>() + D[2] * w)
399 Записывает в D[3] значение static_cast<ValueType>(BaseType::template getValue<1,1,0>() + D[3] * w)
402 Записывает в A значение static_cast<ValueType>(D[0] + (D[1] - D[0]) * v)
403 Записывает в B значение static_cast<ValueType>(D[2] + (D[3] - D[2]) * v)
405 Записывает в grad[0] значение B - A
408 Записывает в A значение D[1] - D[0]
409 Записывает в B значение D[3] - D[2]
411 Записывает в grad[1] значение static_cast<ValueType>(A + (B - A) * u)
413 Возвращает BaseType::mGrid->transform().baseMap()->applyIJT(grad, xyz)
```

<a id="sym-1869606"></a>

## openvdb::OPENVDB_VERSION_NAME::math::BoxStencil::init

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stencils.h, строка 417 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::BoxStencil::init(const Coord & ijk)
```

AST · строки 417–426

```
419 Вызывает BaseType::template setValue< 0, 0, 1>(mAcc.getValue(ijk.offsetBy( 0, 0, 1)))
420 Вызывает BaseType::template setValue< 0, 1, 1>(mAcc.getValue(ijk.offsetBy( 0, 1, 1)))
421 Вызывает BaseType::template setValue< 0, 1, 0>(mAcc.getValue(ijk.offsetBy( 0, 1, 0)))
422 Вызывает BaseType::template setValue< 1, 0, 0>(mAcc.getValue(ijk.offsetBy( 1, 0, 0)))
423 Вызывает BaseType::template setValue< 1, 0, 1>(mAcc.getValue(ijk.offsetBy( 1, 0, 1)))
424 Вызывает BaseType::template setValue< 1, 1, 1>(mAcc.getValue(ijk.offsetBy( 1, 1, 1)))
425 Вызывает BaseType::template setValue< 1, 1, 0>(mAcc.getValue(ijk.offsetBy( 1, 1, 0)))
```

<a id="sym-1869607"></a>

## openvdb::OPENVDB_VERSION_NAME::math::SecondOrderDenseStencil::SecondOrderDenseStencil

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stencils.h, строка 482 · function

```
openvdb::OPENVDB_VERSION_NAME::math::SecondOrderDenseStencil::SecondOrderDenseStencil(const GridType & grid)
```

AST · строки 482–482

```
482 Инициализирует — : BaseType(grid, SIZE)
482 Пустое тело функции.
```

<a id="sym-1869608"></a>

## openvdb::OPENVDB_VERSION_NAME::math::SecondOrderDenseStencil::pos

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stencils.h, строка 486 · function

```
unsigned int openvdb::OPENVDB_VERSION_NAME::math::SecondOrderDenseStencil::pos() const
```

AST · строки 486–486

```
486 Возвращает DensePt<i,j,k>::idx
```

<a id="sym-1869609"></a>

## openvdb::OPENVDB_VERSION_NAME::math::SecondOrderDenseStencil::init

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stencils.h, строка 489 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::SecondOrderDenseStencil::init(const Coord & ijk)
```

AST · строки 489–513

```
491 Записывает в mValues[DensePt< 1, 0, 0>::idx] значение mAcc.getValue(ijk.offsetBy( 1, 0, 0))
492 Записывает в mValues[DensePt< 0, 1, 0>::idx] значение mAcc.getValue(ijk.offsetBy( 0, 1, 0))
493 Записывает в mValues[DensePt< 0, 0, 1>::idx] значение mAcc.getValue(ijk.offsetBy( 0, 0, 1))
495 Записывает в mValues[DensePt<-1, 0, 0>::idx] значение mAcc.getValue(ijk.offsetBy(-1, 0, 0))
496 Записывает в mValues[DensePt< 0,-1, 0>::idx] значение mAcc.getValue(ijk.offsetBy( 0, -1, 0))
497 Записывает в mValues[DensePt< 0, 0,-1>::idx] значение mAcc.getValue(ijk.offsetBy( 0, 0, -1))
499 Записывает в mValues[DensePt<-1,-1, 0>::idx] значение mAcc.getValue(ijk.offsetBy(-1, -1, 0))
500 Записывает в mValues[DensePt< 1,-1, 0>::idx] значение mAcc.getValue(ijk.offsetBy( 1, -1, 0))
501 Записывает в mValues[DensePt<-1, 1, 0>::idx] значение mAcc.getValue(ijk.offsetBy(-1, 1, 0))
502 Записывает в mValues[DensePt< 1, 1, 0>::idx] значение mAcc.getValue(ijk.offsetBy( 1, 1, 0))
504 Записывает в mValues[DensePt<-1, 0,-1>::idx] значение mAcc.getValue(ijk.offsetBy(-1, 0, -1))
505 Записывает в mValues[DensePt< 1, 0,-1>::idx] значение mAcc.getValue(ijk.offsetBy( 1, 0, -1))
506 Записывает в mValues[DensePt<-1, 0, 1>::idx] значение mAcc.getValue(ijk.offsetBy(-1, 0, 1))
507 Записывает в mValues[DensePt< 1, 0, 1>::idx] значение mAcc.getValue(ijk.offsetBy( 1, 0, 1))
509 Записывает в mValues[DensePt< 0,-1,-1>::idx] значение mAcc.getValue(ijk.offsetBy( 0, -1, -1))
510 Записывает в mValues[DensePt< 0, 1,-1>::idx] значение mAcc.getValue(ijk.offsetBy( 0, 1, -1))
511 Записывает в mValues[DensePt< 0,-1, 1>::idx] значение mAcc.getValue(ijk.offsetBy( 0, -1, 1))
512 Записывает в mValues[DensePt< 0, 1, 1>::idx] значение mAcc.getValue(ijk.offsetBy( 0, 1, 1))
```

<a id="sym-1869610"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ThirteenPointStencil::ThirteenPointStencil

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stencils.h, строка 562 · function

```
openvdb::OPENVDB_VERSION_NAME::math::ThirteenPointStencil::ThirteenPointStencil(const GridType & grid)
```

AST · строки 562–562

```
562 Инициализирует — : BaseType(grid, SIZE)
562 Пустое тело функции.
```

<a id="sym-1869611"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ThirteenPointStencil::pos

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stencils.h, строка 566 · function

```
unsigned int openvdb::OPENVDB_VERSION_NAME::math::ThirteenPointStencil::pos() const
```

AST · строки 566–566

```
566 Возвращает ThirteenPt<i,j,k>::idx
```

<a id="sym-1869612"></a>

## openvdb::OPENVDB_VERSION_NAME::math::ThirteenPointStencil::init

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stencils.h, строка 569 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::ThirteenPointStencil::init(const Coord & ijk)
```

AST · строки 569–585

```
571 Записывает в mValues[ThirteenPt< 2, 0, 0>::idx] значение mAcc.getValue(ijk.offsetBy( 2, 0, 0))
572 Записывает в mValues[ThirteenPt< 1, 0, 0>::idx] значение mAcc.getValue(ijk.offsetBy( 1, 0, 0))
573 Записывает в mValues[ThirteenPt<-1, 0, 0>::idx] значение mAcc.getValue(ijk.offsetBy(-1, 0, 0))
574 Записывает в mValues[ThirteenPt<-2, 0, 0>::idx] значение mAcc.getValue(ijk.offsetBy(-2, 0, 0))
576 Записывает в mValues[ThirteenPt< 0, 2, 0>::idx] значение mAcc.getValue(ijk.offsetBy( 0, 2, 0))
577 Записывает в mValues[ThirteenPt< 0, 1, 0>::idx] значение mAcc.getValue(ijk.offsetBy( 0, 1, 0))
578 Записывает в mValues[ThirteenPt< 0,-1, 0>::idx] значение mAcc.getValue(ijk.offsetBy( 0, -1, 0))
579 Записывает в mValues[ThirteenPt< 0,-2, 0>::idx] значение mAcc.getValue(ijk.offsetBy( 0, -2, 0))
581 Записывает в mValues[ThirteenPt< 0, 0, 2>::idx] значение mAcc.getValue(ijk.offsetBy( 0, 0, 2))
582 Записывает в mValues[ThirteenPt< 0, 0, 1>::idx] значение mAcc.getValue(ijk.offsetBy( 0, 0, 1))
583 Записывает в mValues[ThirteenPt< 0, 0,-1>::idx] значение mAcc.getValue(ijk.offsetBy( 0, 0, -1))
584 Записывает в mValues[ThirteenPt< 0, 0,-2>::idx] значение mAcc.getValue(ijk.offsetBy( 0, 0, -2))
```

<a id="sym-1869613"></a>

## openvdb::OPENVDB_VERSION_NAME::math::FourthOrderDenseStencil::FourthOrderDenseStencil

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stencils.h, строка 693 · function

```
openvdb::OPENVDB_VERSION_NAME::math::FourthOrderDenseStencil::FourthOrderDenseStencil(const GridType & grid)
```

AST · строки 693–693

```
693 Инициализирует — : BaseType(grid, SIZE)
693 Пустое тело функции.
```

<a id="sym-1869614"></a>

## openvdb::OPENVDB_VERSION_NAME::math::FourthOrderDenseStencil::pos

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stencils.h, строка 697 · function

```
unsigned int openvdb::OPENVDB_VERSION_NAME::math::FourthOrderDenseStencil::pos() const
```

AST · строки 697–697

```
697 Возвращает FourthDensePt<i,j,k>::idx
```

<a id="sym-1869615"></a>

## openvdb::OPENVDB_VERSION_NAME::math::FourthOrderDenseStencil::init

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stencils.h, строка 700 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::FourthOrderDenseStencil::init(const Coord & ijk)
```

AST · строки 700–775

```
702 Записывает в mValues[FourthDensePt<-2, 2, 0>::idx] значение mAcc.getValue(ijk.offsetBy(-2, 2, 0))
703 Записывает в mValues[FourthDensePt<-1, 2, 0>::idx] значение mAcc.getValue(ijk.offsetBy(-1, 2, 0))
704 Записывает в mValues[FourthDensePt< 0, 2, 0>::idx] значение mAcc.getValue(ijk.offsetBy( 0, 2, 0))
705 Записывает в mValues[FourthDensePt< 1, 2, 0>::idx] значение mAcc.getValue(ijk.offsetBy( 1, 2, 0))
706 Записывает в mValues[FourthDensePt< 2, 2, 0>::idx] значение mAcc.getValue(ijk.offsetBy( 2, 2, 0))
708 Записывает в mValues[FourthDensePt<-2, 1, 0>::idx] значение mAcc.getValue(ijk.offsetBy(-2, 1, 0))
709 Записывает в mValues[FourthDensePt<-1, 1, 0>::idx] значение mAcc.getValue(ijk.offsetBy(-1, 1, 0))
710 Записывает в mValues[FourthDensePt< 0, 1, 0>::idx] значение mAcc.getValue(ijk.offsetBy( 0, 1, 0))
711 Записывает в mValues[FourthDensePt< 1, 1, 0>::idx] значение mAcc.getValue(ijk.offsetBy( 1, 1, 0))
712 Записывает в mValues[FourthDensePt< 2, 1, 0>::idx] значение mAcc.getValue(ijk.offsetBy( 2, 1, 0))
714 Записывает в mValues[FourthDensePt<-2, 0, 0>::idx] значение mAcc.getValue(ijk.offsetBy(-2, 0, 0))
715 Записывает в mValues[FourthDensePt<-1, 0, 0>::idx] значение mAcc.getValue(ijk.offsetBy(-1, 0, 0))
716 Записывает в mValues[FourthDensePt< 1, 0, 0>::idx] значение mAcc.getValue(ijk.offsetBy( 1, 0, 0))
717 Записывает в mValues[FourthDensePt< 2, 0, 0>::idx] значение mAcc.getValue(ijk.offsetBy( 2, 0, 0))
719 Записывает в mValues[FourthDensePt<-2,-1, 0>::idx] значение mAcc.getValue(ijk.offsetBy(-2,-1, 0))
720 Записывает в mValues[FourthDensePt<-1,-1, 0>::idx] значение mAcc.getValue(ijk.offsetBy(-1,-1, 0))
721 Записывает в mValues[FourthDensePt< 0,-1, 0>::idx] значение mAcc.getValue(ijk.offsetBy( 0,-1, 0))
722 Записывает в mValues[FourthDensePt< 1,-1, 0>::idx] значение mAcc.getValue(ijk.offsetBy( 1,-1, 0))
723 Записывает в mValues[FourthDensePt< 2,-1, 0>::idx] значение mAcc.getValue(ijk.offsetBy( 2,-1, 0))
725 Записывает в mValues[FourthDensePt<-2,-2, 0>::idx] значение mAcc.getValue(ijk.offsetBy(-2,-2, 0))
726 Записывает в mValues[FourthDensePt<-1,-2, 0>::idx] значение mAcc.getValue(ijk.offsetBy(-1,-2, 0))
727 Записывает в mValues[FourthDensePt< 0,-2, 0>::idx] значение mAcc.getValue(ijk.offsetBy( 0,-2, 0))
728 Записывает в mValues[FourthDensePt< 1,-2, 0>::idx] значение mAcc.getValue(ijk.offsetBy( 1,-2, 0))
729 Записывает в mValues[FourthDensePt< 2,-2, 0>::idx] значение mAcc.getValue(ijk.offsetBy( 2,-2, 0))
731 Записывает в mValues[FourthDensePt<-2, 0, 2>::idx] значение mAcc.getValue(ijk.offsetBy(-2, 0, 2))
732 Записывает в mValues[FourthDensePt<-1, 0, 2>::idx] значение mAcc.getValue(ijk.offsetBy(-1, 0, 2))
733 Записывает в mValues[FourthDensePt< 0, 0, 2>::idx] значение mAcc.getValue(ijk.offsetBy( 0, 0, 2))
734 Записывает в mValues[FourthDensePt< 1, 0, 2>::idx] значение mAcc.getValue(ijk.offsetBy( 1, 0, 2))
735 Записывает в mValues[FourthDensePt< 2, 0, 2>::idx] значение mAcc.getValue(ijk.offsetBy( 2, 0, 2))
737 Записывает в mValues[FourthDensePt<-2, 0, 1>::idx] значение mAcc.getValue(ijk.offsetBy(-2, 0, 1))
738 Записывает в mValues[FourthDensePt<-1, 0, 1>::idx] значение mAcc.getValue(ijk.offsetBy(-1, 0, 1))
739 Записывает в mValues[FourthDensePt< 0, 0, 1>::idx] значение mAcc.getValue(ijk.offsetBy( 0, 0, 1))
740 Записывает в mValues[FourthDensePt< 1, 0, 1>::idx] значение mAcc.getValue(ijk.offsetBy( 1, 0, 1))
741 Записывает в mValues[FourthDensePt< 2, 0, 1>::idx] значение mAcc.getValue(ijk.offsetBy( 2, 0, 1))
743 Записывает в mValues[FourthDensePt<-2, 0,-1>::idx] значение mAcc.getValue(ijk.offsetBy(-2, 0,-1))
744 Записывает в mValues[FourthDensePt<-1, 0,-1>::idx] значение mAcc.getValue(ijk.offsetBy(-1, 0,-1))
745 Записывает в mValues[FourthDensePt< 0, 0,-1>::idx] значение mAcc.getValue(ijk.offsetBy( 0, 0,-1))
746 Записывает в mValues[FourthDensePt< 1, 0,-1>::idx] значение mAcc.getValue(ijk.offsetBy( 1, 0,-1))
747 Записывает в mValues[FourthDensePt< 2, 0,-1>::idx] значение mAcc.getValue(ijk.offsetBy( 2, 0,-1))
749 Записывает в mValues[FourthDensePt<-2, 0,-2>::idx] значение mAcc.getValue(ijk.offsetBy(-2, 0,-2))
750 Записывает в mValues[FourthDensePt<-1, 0,-2>::idx] значение mAcc.getValue(ijk.offsetBy(-1, 0,-2))
751 Записывает в mValues[FourthDensePt< 0, 0,-2>::idx] значение mAcc.getValue(ijk.offsetBy( 0, 0,-2))
752 Записывает в mValues[FourthDensePt< 1, 0,-2>::idx] значение mAcc.getValue(ijk.offsetBy( 1, 0,-2))
753 Записывает в mValues[FourthDensePt< 2, 0,-2>::idx] значение mAcc.getValue(ijk.offsetBy( 2, 0,-2))
756 Записывает в mValues[FourthDensePt< 0,-2, 2>::idx] значение mAcc.getValue(ijk.offsetBy( 0,-2, 2))
757 Записывает в mValues[FourthDensePt< 0,-1, 2>::idx] значение mAcc.getValue(ijk.offsetBy( 0,-1, 2))
758 Записывает в mValues[FourthDensePt< 0, 1, 2>::idx] значение mAcc.getValue(ijk.offsetBy( 0, 1, 2))
759 Записывает в mValues[FourthDensePt< 0, 2, 2>::idx] значение mAcc.getValue(ijk.offsetBy( 0, 2, 2))
761 Записывает в mValues[FourthDensePt< 0,-2, 1>::idx] значение mAcc.getValue(ijk.offsetBy( 0,-2, 1))
762 Записывает в mValues[FourthDensePt< 0,-1, 1>::idx] значение mAcc.getValue(ijk.offsetBy( 0,-1, 1))
763 Записывает в mValues[FourthDensePt< 0, 1, 1>::idx] значение mAcc.getValue(ijk.offsetBy( 0, 1, 1))
764 Записывает в mValues[FourthDensePt< 0, 2, 1>::idx] значение mAcc.getValue(ijk.offsetBy( 0, 2, 1))
766 Записывает в mValues[FourthDensePt< 0,-2,-1>::idx] значение mAcc.getValue(ijk.offsetBy( 0,-2,-1))
767 Записывает в mValues[FourthDensePt< 0,-1,-1>::idx] значение mAcc.getValue(ijk.offsetBy( 0,-1,-1))
768 Записывает в mValues[FourthDensePt< 0, 1,-1>::idx] значение mAcc.getValue(ijk.offsetBy( 0, 1,-1))
769 Записывает в mValues[FourthDensePt< 0, 2,-1>::idx] значение mAcc.getValue(ijk.offsetBy( 0, 2,-1))
771 Записывает в mValues[FourthDensePt< 0,-2,-2>::idx] значение mAcc.getValue(ijk.offsetBy( 0,-2,-2))
772 Записывает в mValues[FourthDensePt< 0,-1,-2>::idx] значение mAcc.getValue(ijk.offsetBy( 0,-1,-2))
773 Записывает в mValues[FourthDensePt< 0, 1,-2>::idx] значение mAcc.getValue(ijk.offsetBy( 0, 1,-2))
774 Записывает в mValues[FourthDensePt< 0, 2,-2>::idx] значение mAcc.getValue(ijk.offsetBy( 0, 2,-2))
```

<a id="sym-1869616"></a>

## openvdb::OPENVDB_VERSION_NAME::math::NineteenPointStencil::NineteenPointStencil

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stencils.h, строка 832 · function

```
openvdb::OPENVDB_VERSION_NAME::math::NineteenPointStencil::NineteenPointStencil(const GridType & grid)
```

AST · строки 832–832

```
832 Инициализирует — : BaseType(grid, SIZE)
832 Пустое тело функции.
```

<a id="sym-1869617"></a>

## openvdb::OPENVDB_VERSION_NAME::math::NineteenPointStencil::pos

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stencils.h, строка 836 · function

```
unsigned int openvdb::OPENVDB_VERSION_NAME::math::NineteenPointStencil::pos() const
```

AST · строки 836–836

```
836 Возвращает NineteenPt<i,j,k>::idx
```

<a id="sym-1869618"></a>

## openvdb::OPENVDB_VERSION_NAME::math::NineteenPointStencil::init

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stencils.h, строка 839 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::NineteenPointStencil::init(const Coord & ijk)
```

AST · строки 839–861

```
841 Записывает в mValues[NineteenPt< 3, 0, 0>::idx] значение mAcc.getValue(ijk.offsetBy( 3, 0, 0))
842 Записывает в mValues[NineteenPt< 2, 0, 0>::idx] значение mAcc.getValue(ijk.offsetBy( 2, 0, 0))
843 Записывает в mValues[NineteenPt< 1, 0, 0>::idx] значение mAcc.getValue(ijk.offsetBy( 1, 0, 0))
844 Записывает в mValues[NineteenPt<-1, 0, 0>::idx] значение mAcc.getValue(ijk.offsetBy(-1, 0, 0))
845 Записывает в mValues[NineteenPt<-2, 0, 0>::idx] значение mAcc.getValue(ijk.offsetBy(-2, 0, 0))
846 Записывает в mValues[NineteenPt<-3, 0, 0>::idx] значение mAcc.getValue(ijk.offsetBy(-3, 0, 0))
848 Записывает в mValues[NineteenPt< 0, 3, 0>::idx] значение mAcc.getValue(ijk.offsetBy( 0, 3, 0))
849 Записывает в mValues[NineteenPt< 0, 2, 0>::idx] значение mAcc.getValue(ijk.offsetBy( 0, 2, 0))
850 Записывает в mValues[NineteenPt< 0, 1, 0>::idx] значение mAcc.getValue(ijk.offsetBy( 0, 1, 0))
851 Записывает в mValues[NineteenPt< 0,-1, 0>::idx] значение mAcc.getValue(ijk.offsetBy( 0, -1, 0))
852 Записывает в mValues[NineteenPt< 0,-2, 0>::idx] значение mAcc.getValue(ijk.offsetBy( 0, -2, 0))
853 Записывает в mValues[NineteenPt< 0,-3, 0>::idx] значение mAcc.getValue(ijk.offsetBy( 0, -3, 0))
855 Записывает в mValues[NineteenPt< 0, 0, 3>::idx] значение mAcc.getValue(ijk.offsetBy( 0, 0, 3))
856 Записывает в mValues[NineteenPt< 0, 0, 2>::idx] значение mAcc.getValue(ijk.offsetBy( 0, 0, 2))
857 Записывает в mValues[NineteenPt< 0, 0, 1>::idx] значение mAcc.getValue(ijk.offsetBy( 0, 0, 1))
858 Записывает в mValues[NineteenPt< 0, 0,-1>::idx] значение mAcc.getValue(ijk.offsetBy( 0, 0, -1))
859 Записывает в mValues[NineteenPt< 0, 0,-2>::idx] значение mAcc.getValue(ijk.offsetBy( 0, 0, -2))
860 Записывает в mValues[NineteenPt< 0, 0,-3>::idx] значение mAcc.getValue(ijk.offsetBy( 0, 0, -3))
```

<a id="sym-1869619"></a>

## openvdb::OPENVDB_VERSION_NAME::math::SixthOrderDenseStencil::SixthOrderDenseStencil

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stencils.h, строка 1048 · function

```
openvdb::OPENVDB_VERSION_NAME::math::SixthOrderDenseStencil::SixthOrderDenseStencil(const GridType & grid)
```

AST · строки 1048–1048

```
1048 Инициализирует — : BaseType(grid, SIZE)
1048 Пустое тело функции.
```

<a id="sym-1869620"></a>

## openvdb::OPENVDB_VERSION_NAME::math::SixthOrderDenseStencil::pos

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stencils.h, строка 1052 · function

```
unsigned int openvdb::OPENVDB_VERSION_NAME::math::SixthOrderDenseStencil::pos() const
```

AST · строки 1052–1052

```
1052 Возвращает SixthDensePt<i,j,k>::idx
```

<a id="sym-1869621"></a>

## openvdb::OPENVDB_VERSION_NAME::math::SixthOrderDenseStencil::init

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stencils.h, строка 1055 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::SixthOrderDenseStencil::init(const Coord & ijk)
```

AST · строки 1055–1201

```
1057 Записывает в mValues[SixthDensePt<-3, 3, 0>::idx] значение mAcc.getValue(ijk.offsetBy(-3, 3, 0))
1058 Записывает в mValues[SixthDensePt<-2, 3, 0>::idx] значение mAcc.getValue(ijk.offsetBy(-2, 3, 0))
1059 Записывает в mValues[SixthDensePt<-1, 3, 0>::idx] значение mAcc.getValue(ijk.offsetBy(-1, 3, 0))
1060 Записывает в mValues[SixthDensePt< 0, 3, 0>::idx] значение mAcc.getValue(ijk.offsetBy( 0, 3, 0))
1061 Записывает в mValues[SixthDensePt< 1, 3, 0>::idx] значение mAcc.getValue(ijk.offsetBy( 1, 3, 0))
1062 Записывает в mValues[SixthDensePt< 2, 3, 0>::idx] значение mAcc.getValue(ijk.offsetBy( 2, 3, 0))
1063 Записывает в mValues[SixthDensePt< 3, 3, 0>::idx] значение mAcc.getValue(ijk.offsetBy( 3, 3, 0))
1065 Записывает в mValues[SixthDensePt<-3, 2, 0>::idx] значение mAcc.getValue(ijk.offsetBy(-3, 2, 0))
1066 Записывает в mValues[SixthDensePt<-2, 2, 0>::idx] значение mAcc.getValue(ijk.offsetBy(-2, 2, 0))
1067 Записывает в mValues[SixthDensePt<-1, 2, 0>::idx] значение mAcc.getValue(ijk.offsetBy(-1, 2, 0))
1068 Записывает в mValues[SixthDensePt< 0, 2, 0>::idx] значение mAcc.getValue(ijk.offsetBy( 0, 2, 0))
1069 Записывает в mValues[SixthDensePt< 1, 2, 0>::idx] значение mAcc.getValue(ijk.offsetBy( 1, 2, 0))
1070 Записывает в mValues[SixthDensePt< 2, 2, 0>::idx] значение mAcc.getValue(ijk.offsetBy( 2, 2, 0))
1071 Записывает в mValues[SixthDensePt< 3, 2, 0>::idx] значение mAcc.getValue(ijk.offsetBy( 3, 2, 0))
1073 Записывает в mValues[SixthDensePt<-3, 1, 0>::idx] значение mAcc.getValue(ijk.offsetBy(-3, 1, 0))
1074 Записывает в mValues[SixthDensePt<-2, 1, 0>::idx] значение mAcc.getValue(ijk.offsetBy(-2, 1, 0))
1075 Записывает в mValues[SixthDensePt<-1, 1, 0>::idx] значение mAcc.getValue(ijk.offsetBy(-1, 1, 0))
1076 Записывает в mValues[SixthDensePt< 0, 1, 0>::idx] значение mAcc.getValue(ijk.offsetBy( 0, 1, 0))
1077 Записывает в mValues[SixthDensePt< 1, 1, 0>::idx] значение mAcc.getValue(ijk.offsetBy( 1, 1, 0))
1078 Записывает в mValues[SixthDensePt< 2, 1, 0>::idx] значение mAcc.getValue(ijk.offsetBy( 2, 1, 0))
1079 Записывает в mValues[SixthDensePt< 3, 1, 0>::idx] значение mAcc.getValue(ijk.offsetBy( 3, 1, 0))
1081 Записывает в mValues[SixthDensePt<-3, 0, 0>::idx] значение mAcc.getValue(ijk.offsetBy(-3, 0, 0))
1082 Записывает в mValues[SixthDensePt<-2, 0, 0>::idx] значение mAcc.getValue(ijk.offsetBy(-2, 0, 0))
1083 Записывает в mValues[SixthDensePt<-1, 0, 0>::idx] значение mAcc.getValue(ijk.offsetBy(-1, 0, 0))
1084 Записывает в mValues[SixthDensePt< 1, 0, 0>::idx] значение mAcc.getValue(ijk.offsetBy( 1, 0, 0))
1085 Записывает в mValues[SixthDensePt< 2, 0, 0>::idx] значение mAcc.getValue(ijk.offsetBy( 2, 0, 0))
1086 Записывает в mValues[SixthDensePt< 3, 0, 0>::idx] значение mAcc.getValue(ijk.offsetBy( 3, 0, 0))
1088 Записывает в mValues[SixthDensePt<-3,-1, 0>::idx] значение mAcc.getValue(ijk.offsetBy(-3,-1, 0))
1089 Записывает в mValues[SixthDensePt<-2,-1, 0>::idx] значение mAcc.getValue(ijk.offsetBy(-2,-1, 0))
1090 Записывает в mValues[SixthDensePt<-1,-1, 0>::idx] значение mAcc.getValue(ijk.offsetBy(-1,-1, 0))
1091 Записывает в mValues[SixthDensePt< 0,-1, 0>::idx] значение mAcc.getValue(ijk.offsetBy( 0,-1, 0))
1092 Записывает в mValues[SixthDensePt< 1,-1, 0>::idx] значение mAcc.getValue(ijk.offsetBy( 1,-1, 0))
1093 Записывает в mValues[SixthDensePt< 2,-1, 0>::idx] значение mAcc.getValue(ijk.offsetBy( 2,-1, 0))
1094 Записывает в mValues[SixthDensePt< 3,-1, 0>::idx] значение mAcc.getValue(ijk.offsetBy( 3,-1, 0))
1096 Записывает в mValues[SixthDensePt<-3,-2, 0>::idx] значение mAcc.getValue(ijk.offsetBy(-3,-2, 0))
1097 Записывает в mValues[SixthDensePt<-2,-2, 0>::idx] значение mAcc.getValue(ijk.offsetBy(-2,-2, 0))
1098 Записывает в mValues[SixthDensePt<-1,-2, 0>::idx] значение mAcc.getValue(ijk.offsetBy(-1,-2, 0))
1099 Записывает в mValues[SixthDensePt< 0,-2, 0>::idx] значение mAcc.getValue(ijk.offsetBy( 0,-2, 0))
1100 Записывает в mValues[SixthDensePt< 1,-2, 0>::idx] значение mAcc.getValue(ijk.offsetBy( 1,-2, 0))
1101 Записывает в mValues[SixthDensePt< 2,-2, 0>::idx] значение mAcc.getValue(ijk.offsetBy( 2,-2, 0))
1102 Записывает в mValues[SixthDensePt< 3,-2, 0>::idx] значение mAcc.getValue(ijk.offsetBy( 3,-2, 0))
1104 Записывает в mValues[SixthDensePt<-3,-3, 0>::idx] значение mAcc.getValue(ijk.offsetBy(-3,-3, 0))
1105 Записывает в mValues[SixthDensePt<-2,-3, 0>::idx] значение mAcc.getValue(ijk.offsetBy(-2,-3, 0))
1106 Записывает в mValues[SixthDensePt<-1,-3, 0>::idx] значение mAcc.getValue(ijk.offsetBy(-1,-3, 0))
1107 Записывает в mValues[SixthDensePt< 0,-3, 0>::idx] значение mAcc.getValue(ijk.offsetBy( 0,-3, 0))
1108 Записывает в mValues[SixthDensePt< 1,-3, 0>::idx] значение mAcc.getValue(ijk.offsetBy( 1,-3, 0))
1109 Записывает в mValues[SixthDensePt< 2,-3, 0>::idx] значение mAcc.getValue(ijk.offsetBy( 2,-3, 0))
1110 Записывает в mValues[SixthDensePt< 3,-3, 0>::idx] значение mAcc.getValue(ijk.offsetBy( 3,-3, 0))
1112 Записывает в mValues[SixthDensePt<-3, 0, 3>::idx] значение mAcc.getValue(ijk.offsetBy(-3, 0, 3))
1113 Записывает в mValues[SixthDensePt<-2, 0, 3>::idx] значение mAcc.getValue(ijk.offsetBy(-2, 0, 3))
1114 Записывает в mValues[SixthDensePt<-1, 0, 3>::idx] значение mAcc.getValue(ijk.offsetBy(-1, 0, 3))
1115 Записывает в mValues[SixthDensePt< 0, 0, 3>::idx] значение mAcc.getValue(ijk.offsetBy( 0, 0, 3))
1116 Записывает в mValues[SixthDensePt< 1, 0, 3>::idx] значение mAcc.getValue(ijk.offsetBy( 1, 0, 3))
1117 Записывает в mValues[SixthDensePt< 2, 0, 3>::idx] значение mAcc.getValue(ijk.offsetBy( 2, 0, 3))
1118 Записывает в mValues[SixthDensePt< 3, 0, 3>::idx] значение mAcc.getValue(ijk.offsetBy( 3, 0, 3))
1120 Записывает в mValues[SixthDensePt<-3, 0, 2>::idx] значение mAcc.getValue(ijk.offsetBy(-3, 0, 2))
1121 Записывает в mValues[SixthDensePt<-2, 0, 2>::idx] значение mAcc.getValue(ijk.offsetBy(-2, 0, 2))
1122 Записывает в mValues[SixthDensePt<-1, 0, 2>::idx] значение mAcc.getValue(ijk.offsetBy(-1, 0, 2))
1123 Записывает в mValues[SixthDensePt< 0, 0, 2>::idx] значение mAcc.getValue(ijk.offsetBy( 0, 0, 2))
1124 Записывает в mValues[SixthDensePt< 1, 0, 2>::idx] значение mAcc.getValue(ijk.offsetBy( 1, 0, 2))
1125 Записывает в mValues[SixthDensePt< 2, 0, 2>::idx] значение mAcc.getValue(ijk.offsetBy( 2, 0, 2))
1126 Записывает в mValues[SixthDensePt< 3, 0, 2>::idx] значение mAcc.getValue(ijk.offsetBy( 3, 0, 2))
1128 Записывает в mValues[SixthDensePt<-3, 0, 1>::idx] значение mAcc.getValue(ijk.offsetBy(-3, 0, 1))
1129 Записывает в mValues[SixthDensePt<-2, 0, 1>::idx] значение mAcc.getValue(ijk.offsetBy(-2, 0, 1))
1130 Записывает в mValues[SixthDensePt<-1, 0, 1>::idx] значение mAcc.getValue(ijk.offsetBy(-1, 0, 1))
1131 Записывает в mValues[SixthDensePt< 0, 0, 1>::idx] значение mAcc.getValue(ijk.offsetBy( 0, 0, 1))
1132 Записывает в mValues[SixthDensePt< 1, 0, 1>::idx] значение mAcc.getValue(ijk.offsetBy( 1, 0, 1))
1133 Записывает в mValues[SixthDensePt< 2, 0, 1>::idx] значение mAcc.getValue(ijk.offsetBy( 2, 0, 1))
1134 Записывает в mValues[SixthDensePt< 3, 0, 1>::idx] значение mAcc.getValue(ijk.offsetBy( 3, 0, 1))
1136 Записывает в mValues[SixthDensePt<-3, 0,-1>::idx] значение mAcc.getValue(ijk.offsetBy(-3, 0,-1))
1137 Записывает в mValues[SixthDensePt<-2, 0,-1>::idx] значение mAcc.getValue(ijk.offsetBy(-2, 0,-1))
1138 Записывает в mValues[SixthDensePt<-1, 0,-1>::idx] значение mAcc.getValue(ijk.offsetBy(-1, 0,-1))
1139 Записывает в mValues[SixthDensePt< 0, 0,-1>::idx] значение mAcc.getValue(ijk.offsetBy( 0, 0,-1))
1140 Записывает в mValues[SixthDensePt< 1, 0,-1>::idx] значение mAcc.getValue(ijk.offsetBy( 1, 0,-1))
1141 Записывает в mValues[SixthDensePt< 2, 0,-1>::idx] значение mAcc.getValue(ijk.offsetBy( 2, 0,-1))
1142 Записывает в mValues[SixthDensePt< 3, 0,-1>::idx] значение mAcc.getValue(ijk.offsetBy( 3, 0,-1))
1144 Записывает в mValues[SixthDensePt<-3, 0,-2>::idx] значение mAcc.getValue(ijk.offsetBy(-3, 0,-2))
1145 Записывает в mValues[SixthDensePt<-2, 0,-2>::idx] значение mAcc.getValue(ijk.offsetBy(-2, 0,-2))
1146 Записывает в mValues[SixthDensePt<-1, 0,-2>::idx] значение mAcc.getValue(ijk.offsetBy(-1, 0,-2))
1147 Записывает в mValues[SixthDensePt< 0, 0,-2>::idx] значение mAcc.getValue(ijk.offsetBy( 0, 0,-2))
1148 Записывает в mValues[SixthDensePt< 1, 0,-2>::idx] значение mAcc.getValue(ijk.offsetBy( 1, 0,-2))
1149 Записывает в mValues[SixthDensePt< 2, 0,-2>::idx] значение mAcc.getValue(ijk.offsetBy( 2, 0,-2))
1150 Записывает в mValues[SixthDensePt< 3, 0,-2>::idx] значение mAcc.getValue(ijk.offsetBy( 3, 0,-2))
1152 Записывает в mValues[SixthDensePt<-3, 0,-3>::idx] значение mAcc.getValue(ijk.offsetBy(-3, 0,-3))
1153 Записывает в mValues[SixthDensePt<-2, 0,-3>::idx] значение mAcc.getValue(ijk.offsetBy(-2, 0,-3))
1154 Записывает в mValues[SixthDensePt<-1, 0,-3>::idx] значение mAcc.getValue(ijk.offsetBy(-1, 0,-3))
1155 Записывает в mValues[SixthDensePt< 0, 0,-3>::idx] значение mAcc.getValue(ijk.offsetBy( 0, 0,-3))
1156 Записывает в mValues[SixthDensePt< 1, 0,-3>::idx] значение mAcc.getValue(ijk.offsetBy( 1, 0,-3))
1157 Записывает в mValues[SixthDensePt< 2, 0,-3>::idx] значение mAcc.getValue(ijk.offsetBy( 2, 0,-3))
1158 Записывает в mValues[SixthDensePt< 3, 0,-3>::idx] значение mAcc.getValue(ijk.offsetBy( 3, 0,-3))
1160 Записывает в mValues[SixthDensePt< 0,-3, 3>::idx] значение mAcc.getValue(ijk.offsetBy( 0,-3, 3))
1161 Записывает в mValues[SixthDensePt< 0,-2, 3>::idx] значение mAcc.getValue(ijk.offsetBy( 0,-2, 3))
1162 Записывает в mValues[SixthDensePt< 0,-1, 3>::idx] значение mAcc.getValue(ijk.offsetBy( 0,-1, 3))
1163 Записывает в mValues[SixthDensePt< 0, 1, 3>::idx] значение mAcc.getValue(ijk.offsetBy( 0, 1, 3))
1164 Записывает в mValues[SixthDensePt< 0, 2, 3>::idx] значение mAcc.getValue(ijk.offsetBy( 0, 2, 3))
1165 Записывает в mValues[SixthDensePt< 0, 3, 3>::idx] значение mAcc.getValue(ijk.offsetBy( 0, 3, 3))
1167 Записывает в mValues[SixthDensePt< 0,-3, 2>::idx] значение mAcc.getValue(ijk.offsetBy( 0,-3, 2))
1168 Записывает в mValues[SixthDensePt< 0,-2, 2>::idx] значение mAcc.getValue(ijk.offsetBy( 0,-2, 2))
1169 Записывает в mValues[SixthDensePt< 0,-1, 2>::idx] значение mAcc.getValue(ijk.offsetBy( 0,-1, 2))
1170 Записывает в mValues[SixthDensePt< 0, 1, 2>::idx] значение mAcc.getValue(ijk.offsetBy( 0, 1, 2))
1171 Записывает в mValues[SixthDensePt< 0, 2, 2>::idx] значение mAcc.getValue(ijk.offsetBy( 0, 2, 2))
1172 Записывает в mValues[SixthDensePt< 0, 3, 2>::idx] значение mAcc.getValue(ijk.offsetBy( 0, 3, 2))
1174 Записывает в mValues[SixthDensePt< 0,-3, 1>::idx] значение mAcc.getValue(ijk.offsetBy( 0,-3, 1))
1175 Записывает в mValues[SixthDensePt< 0,-2, 1>::idx] значение mAcc.getValue(ijk.offsetBy( 0,-2, 1))
1176 Записывает в mValues[SixthDensePt< 0,-1, 1>::idx] значение mAcc.getValue(ijk.offsetBy( 0,-1, 1))
1177 Записывает в mValues[SixthDensePt< 0, 1, 1>::idx] значение mAcc.getValue(ijk.offsetBy( 0, 1, 1))
1178 Записывает в mValues[SixthDensePt< 0, 2, 1>::idx] значение mAcc.getValue(ijk.offsetBy( 0, 2, 1))
1179 Записывает в mValues[SixthDensePt< 0, 3, 1>::idx] значение mAcc.getValue(ijk.offsetBy( 0, 3, 1))
1181 Записывает в mValues[SixthDensePt< 0,-3,-1>::idx] значение mAcc.getValue(ijk.offsetBy( 0,-3,-1))
1182 Записывает в mValues[SixthDensePt< 0,-2,-1>::idx] значение mAcc.getValue(ijk.offsetBy( 0,-2,-1))
1183 Записывает в mValues[SixthDensePt< 0,-1,-1>::idx] значение mAcc.getValue(ijk.offsetBy( 0,-1,-1))
1184 Записывает в mValues[SixthDensePt< 0, 1,-1>::idx] значение mAcc.getValue(ijk.offsetBy( 0, 1,-1))
1185 Записывает в mValues[SixthDensePt< 0, 2,-1>::idx] значение mAcc.getValue(ijk.offsetBy( 0, 2,-1))
1186 Записывает в mValues[SixthDensePt< 0, 3,-1>::idx] значение mAcc.getValue(ijk.offsetBy( 0, 3,-1))
1188 Записывает в mValues[SixthDensePt< 0,-3,-2>::idx] значение mAcc.getValue(ijk.offsetBy( 0,-3,-2))
1189 Записывает в mValues[SixthDensePt< 0,-2,-2>::idx] значение mAcc.getValue(ijk.offsetBy( 0,-2,-2))
1190 Записывает в mValues[SixthDensePt< 0,-1,-2>::idx] значение mAcc.getValue(ijk.offsetBy( 0,-1,-2))
1191 Записывает в mValues[SixthDensePt< 0, 1,-2>::idx] значение mAcc.getValue(ijk.offsetBy( 0, 1,-2))
1192 Записывает в mValues[SixthDensePt< 0, 2,-2>::idx] значение mAcc.getValue(ijk.offsetBy( 0, 2,-2))
1193 Записывает в mValues[SixthDensePt< 0, 3,-2>::idx] значение mAcc.getValue(ijk.offsetBy( 0, 3,-2))
1195 Записывает в mValues[SixthDensePt< 0,-3,-3>::idx] значение mAcc.getValue(ijk.offsetBy( 0,-3,-3))
1196 Записывает в mValues[SixthDensePt< 0,-2,-3>::idx] значение mAcc.getValue(ijk.offsetBy( 0,-2,-3))
1197 Записывает в mValues[SixthDensePt< 0,-1,-3>::idx] значение mAcc.getValue(ijk.offsetBy( 0,-1,-3))
1198 Записывает в mValues[SixthDensePt< 0, 1,-3>::idx] значение mAcc.getValue(ijk.offsetBy( 0, 1,-3))
1199 Записывает в mValues[SixthDensePt< 0, 2,-3>::idx] значение mAcc.getValue(ijk.offsetBy( 0, 2,-3))
1200 Записывает в mValues[SixthDensePt< 0, 3,-3>::idx] значение mAcc.getValue(ijk.offsetBy( 0, 3,-3))
```

<a id="sym-1869622"></a>

## openvdb::OPENVDB_VERSION_NAME::math::GradStencil::GradStencil

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stencils.h, строка 1242 · function

```
openvdb::OPENVDB_VERSION_NAME::math::GradStencil::GradStencil(const GridType & grid)
```

AST · строки 1242–1247

```
1243 Инициализирует — : BaseType(grid, SIZE) , mInv2Dx(ValueType(0.5 / grid.voxelSize()[0])) , mInvDx2(ValueType(4.0 * mInv2Dx * mInv2Dx))
1246 Пустое тело функции.
```

<a id="sym-1869623"></a>

## openvdb::OPENVDB_VERSION_NAME::math::GradStencil::GradStencil

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stencils.h, строка 1249 · function

```
openvdb::OPENVDB_VERSION_NAME::math::GradStencil::GradStencil(const GridType & grid,Real dx)
```

AST · строки 1249–1254

```
1250 Инициализирует — : BaseType(grid, SIZE) , mInv2Dx(ValueType(0.5 / dx)) , mInvDx2(ValueType(4.0 * mInv2Dx * mInv2Dx))
1253 Пустое тело функции.
```

<a id="sym-1869624"></a>

## openvdb::OPENVDB_VERSION_NAME::math::GradStencil::normSqGrad

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stencils.h, строка 1261 · function

```
ValueType openvdb::OPENVDB_VERSION_NAME::math::GradStencil::normSqGrad() const
```

AST · строки 1261–1270

```
1263 Возвращает mInvDx2 * math::GodunovsNormSqrd(mValues[0] > zeroVal<ValueType>(), mValues[0] - mValues[1], mValues[2] - mValues[0], mValues[0] - mValues[3], mValues[4] - mValues[0], mValues[0] - mValues[5], mValues[6] - mValues[0])
```

<a id="sym-1869625"></a>

## openvdb::OPENVDB_VERSION_NAME::math::GradStencil::gradient

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stencils.h, строка 1277 · function

```
math::Vec3<ValueType> openvdb::OPENVDB_VERSION_NAME::math::GradStencil::gradient() const
```

AST · строки 1277–1282

```
1279 Возвращает math::Vec3<ValueType>(mValues[2] - mValues[1], mValues[4] - mValues[3], mValues[6] - mValues[5])*mInv2Dx
```

<a id="sym-1869626"></a>

## openvdb::OPENVDB_VERSION_NAME::math::GradStencil::gradient

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stencils.h, строка 1287 · function

```
math::Vec3<ValueType> openvdb::OPENVDB_VERSION_NAME::math::GradStencil::gradient(const math::Vec3<ValueType> & V) const
```

AST · строки 1287–1293

```
1289 Возвращает math::Vec3<ValueType>( V[0]>0 ? mValues[0] - mValues[1] : mValues[2] - mValues[0], V[1]>0 ? mValues[0] - mValues[3] : mValues[4] - mValues[0], V[2]>0 ? mValues[0] - mValues[5] : mValues[6] - mValues[0])*2*mInv2Dx
```

<a id="sym-1869627"></a>

## openvdb::OPENVDB_VERSION_NAME::math::GradStencil::laplacian

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stencils.h, строка 1297 · function

```
ValueType openvdb::OPENVDB_VERSION_NAME::math::GradStencil::laplacian() const
```

AST · строки 1297–1302

```
1299 Возвращает mInvDx2 * (mValues[1] + mValues[2] + mValues[3] + mValues[4] + mValues[5] + mValues[6] - 6*mValues[0])
```

<a id="sym-1869628"></a>

## openvdb::OPENVDB_VERSION_NAME::math::GradStencil::zeroCrossing

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stencils.h, строка 1306 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::GradStencil::zeroCrossing() const
```

AST · строки 1306–1311

```
1308 Объявляет — const typename BaseType::BufferType& v = mValues;
1309 Возвращает (v[0]>0 ? (v[1]<0 || v[2]<0 || v[3]<0 || v[4]<0 || v[5]<0 || v[6]<0) : (v[1]>0 || v[2]>0 || v[3]>0 || v[4]>0 || v[5]>0 || v[6]>0))
```

<a id="sym-1869629"></a>

## openvdb::OPENVDB_VERSION_NAME::math::GradStencil::cpt

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stencils.h, строка 1320 · function

```
math::Vec3<ValueType> openvdb::OPENVDB_VERSION_NAME::math::GradStencil::cpt()
```

AST с фрагментами · строки 1320–1330

```
1322 Объявляет — const Coord& ijk = BaseType::getCenterCoord();
1323 Объявляет — const ValueType d = ValueType(mValues[0] * 0.5 * mInvDx2);
1324 Объявляет — OPENVDB_NO_TYPE_CONVERSION_WARNING_BEGIN const auto value = math::Vec3<ValueType>( ijk[0] - d*(mValues[2] - mValues[1]), ijk[1] - d*(mValues[4] - mValues[3]), ijk[2] - d*(mValues[6] - mValues[5]));
1328 Объявляет — OPENVDB_NO_TYPE_CONVERSION_WARNING_END return value;
```

<a id="sym-1869630"></a>

## openvdb::OPENVDB_VERSION_NAME::math::GradStencil::pos

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stencils.h, строка 1334 · function

```
unsigned int openvdb::OPENVDB_VERSION_NAME::math::GradStencil::pos() const
```

AST · строки 1334–1334

```
1334 Возвращает GradPt<i,j,k>::idx
```

<a id="sym-1869631"></a>

## openvdb::OPENVDB_VERSION_NAME::math::GradStencil::init

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stencils.h, строка 1338 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::GradStencil::init(const Coord & ijk)
```

AST · строки 1338–1348

```
1340 Вызывает BaseType::template setValue<-1, 0, 0>(mAcc.getValue(ijk.offsetBy(-1, 0, 0)))
1341 Вызывает BaseType::template setValue< 1, 0, 0>(mAcc.getValue(ijk.offsetBy( 1, 0, 0)))
1343 Вызывает BaseType::template setValue< 0,-1, 0>(mAcc.getValue(ijk.offsetBy( 0,-1, 0)))
1344 Вызывает BaseType::template setValue< 0, 1, 0>(mAcc.getValue(ijk.offsetBy( 0, 1, 0)))
1346 Вызывает BaseType::template setValue< 0, 0,-1>(mAcc.getValue(ijk.offsetBy( 0, 0,-1)))
1347 Вызывает BaseType::template setValue< 0, 0, 1>(mAcc.getValue(ijk.offsetBy( 0, 0, 1)))
```

<a id="sym-1869632"></a>

## openvdb::OPENVDB_VERSION_NAME::math::WenoStencil::WenoStencil

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stencils.h, строка 1376 · function

```
openvdb::OPENVDB_VERSION_NAME::math::WenoStencil::WenoStencil(const GridType & grid)
```

AST · строки 1376–1383

```
1377 Инициализирует — : BaseType(grid, SIZE) , _mDx2(ValueType(math::Pow2(grid.voxelSize()[0]))) , mInv2Dx(ValueType(0.5 / grid.voxelSize()[0])) , mInvDx2(ValueType(1.0 / _mDx2)) , mDx2(static_cast<float>(_mDx2))
1382 Пустое тело функции.
```

<a id="sym-1869633"></a>

## openvdb::OPENVDB_VERSION_NAME::math::WenoStencil::WenoStencil

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stencils.h, строка 1385 · function

```
openvdb::OPENVDB_VERSION_NAME::math::WenoStencil::WenoStencil(const GridType & grid,Real dx)
```

AST · строки 1385–1392

```
1386 Инициализирует — : BaseType(grid, SIZE) , _mDx2(ValueType(dx * dx)) , mInv2Dx(ValueType(0.5 / dx)) , mInvDx2(ValueType(1.0 / _mDx2)) , mDx2(static_cast<float>(_mDx2))
1391 Пустое тело функции.
```

<a id="sym-1869634"></a>

## openvdb::OPENVDB_VERSION_NAME::math::WenoStencil::normSqGrad

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stencils.h, строка 1399 · function

```
ValueType openvdb::OPENVDB_VERSION_NAME::math::WenoStencil::normSqGrad(const ValueType & isoValue=zeroVal<ValueType> ()) const
```

AST · строки 1399–1426

```
1401 Объявляет — const typename BaseType::BufferType& v = mValues;
1402 Ветка препроцессора — #ifdef DWA_OPENVDB
1404   Объявляет — const simd::Float4 v1(v[2]-v[1], v[ 8]-v[ 7], v[14]-v[13], 0), v2(v[3]-v[2], v[ 9]-v[ 8], v[15]-v[14], 0), v3(v[0]-v[3], v[ 0]-v[ 9], v[ 0]-v[15], 0), v4(v[4]-v[0], v[10]-v[ 0], v[16]-v[ 0], 0), v5(v[5]-v[4], v[11]-v[10], v[17]-v[16], 0), v6(v[6]-v[5], v[12]-v[11], v[18]-v[17], 0), dP_m = math::WENO5(v1, v2, v3, v4, v5, mDx2), dP_p = math::WENO5(v6, v5, v4, v3, v2, mDx2);
1414   Возвращает mInvDx2 * math::GodunovsNormSqrd(mValues[0] > isoValue, dP_m, dP_p)
1415   Ветка препроцессора — #else
1416     Объявляет — const Real dP_xm = math::WENO5(v[ 2]-v[ 1],v[ 3]-v[ 2],v[ 0]-v[ 3],v[ 4]-v[ 0],v[ 5]-v[ 4],mDx2), dP_xp = math::WENO5(v[ 6]-v[ 5],v[ 5]-v[ 4],v[ 4]-v[ 0],v[ 0]-v[ 3],v[ 3]-v[ 2],mDx2), dP_ym = math::WENO5(v[ 8]-v[ 7],v[ 9]-v[ 8],v[ 0]-v[ 9],v[10]-v[ 0],v[11]-v[10],mDx2), dP_yp = math::WENO5(v[12]-v[11],v[11]-v[10],v[10]-v[ 0],v[ 0]-v[ 9],v[ 9]-v[ 8],mDx2), dP_zm = math::WENO5(v[14]-v[13],v[15]-v[14],v[ 0]-v[15],v[16]-v[ 0],v[17]-v[16],mDx2), dP_zp = math::WENO5(v[18]-v[17],v[17]-v[16],v[16]-v[ 0],v[ 0]-v[15],v[15]-v[14],mDx2);
1423     Возвращает static_cast<ValueType>( mInvDx2*math::GodunovsNormSqrd(v[0]>isoValue, dP_xm, dP_xp, dP_ym, dP_yp, dP_zm, dP_zp))
```

<a id="sym-1869635"></a>

## openvdb::OPENVDB_VERSION_NAME::math::WenoStencil::gradient

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stencils.h, строка 1433 · function

```
math::Vec3<ValueType> openvdb::OPENVDB_VERSION_NAME::math::WenoStencil::gradient(const math::Vec3<ValueType> & V) const
```

AST · строки 1433–1443

```
1435 Объявляет — const typename BaseType::BufferType& v = mValues;
1436 Возвращает 2*mInv2Dx * math::Vec3<ValueType>( V[0]>0 ? math::WENO5(v[ 2]-v[ 1],v[ 3]-v[ 2],v[ 0]-v[ 3], v[ 4]-v[ 0],v[ 5]-v[ 4],mDx2) : math::WENO5(v[ 6]-v[ 5],v[ 5]-v[ 4],v[ 4]-v[ 0], v[ 0]-v[ 3],v[ 3]-v[ 2],mDx2), V[1]>0 ? math::WENO5(v[ 8]-v[ 7],v[ 9]-v[ 8],v[ 0]-v[ 9], v[10]-v[ 0],v[11]-v[10],mDx2) : math::WENO5(v[12]-v[11],v[11]-v[10],v[10]-v[ 0], v[ 0]-v[ 9],v[ 9]-v[ 8],mDx2), V[2]>0 ? math::WENO5(v[14]-v[13],v[15]-v[14],v[ 0]-v[15], v[16]-v[ 0],v[17]-v[16],mDx2) : math::WENO5(v[18]-v[17],v[17]-v[16],v[16]-v[ 0], v[ 0]-v[15],v[15]-v[14],mDx2))
```

<a id="sym-1869636"></a>

## openvdb::OPENVDB_VERSION_NAME::math::WenoStencil::gradient

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stencils.h, строка 1449 · function

```
math::Vec3<ValueType> openvdb::OPENVDB_VERSION_NAME::math::WenoStencil::gradient() const
```

AST · строки 1449–1454

```
1451 Возвращает mInv2Dx * math::Vec3<ValueType>(mValues[ 4] - mValues[ 3], mValues[10] - mValues[ 9], mValues[16] - mValues[15])
```

<a id="sym-1869637"></a>

## openvdb::OPENVDB_VERSION_NAME::math::WenoStencil::laplacian

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stencils.h, строка 1461 · function

```
ValueType openvdb::OPENVDB_VERSION_NAME::math::WenoStencil::laplacian() const
```

AST · строки 1461–1467

```
1463 Возвращает mInvDx2 * ( mValues[ 3] + mValues[ 4] + mValues[ 9] + mValues[10] + mValues[15] + mValues[16] - 6*mValues[0])
```

<a id="sym-1869638"></a>

## openvdb::OPENVDB_VERSION_NAME::math::WenoStencil::zeroCrossing

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stencils.h, строка 1471 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::WenoStencil::zeroCrossing() const
```

AST · строки 1471–1476

```
1473 Объявляет — const typename BaseType::BufferType& v = mValues;
1474 Возвращает (v[ 0]>0 ? (v[ 3]<0 || v[ 4]<0 || v[ 9]<0 || v[10]<0 || v[15]<0 || v[16]<0) : (v[ 3]>0 || v[ 4]>0 || v[ 9]>0 || v[10]>0 || v[15]>0 || v[16]>0))
```

<a id="sym-1869639"></a>

## openvdb::OPENVDB_VERSION_NAME::math::WenoStencil::init

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stencils.h, строка 1479 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::WenoStencil::init(const Coord & ijk)
```

AST · строки 1479–1501

```
1481 Записывает в mValues[ 1] значение mAcc.getValue(ijk.offsetBy(-3, 0, 0))
1482 Записывает в mValues[ 2] значение mAcc.getValue(ijk.offsetBy(-2, 0, 0))
1483 Записывает в mValues[ 3] значение mAcc.getValue(ijk.offsetBy(-1, 0, 0))
1484 Записывает в mValues[ 4] значение mAcc.getValue(ijk.offsetBy( 1, 0, 0))
1485 Записывает в mValues[ 5] значение mAcc.getValue(ijk.offsetBy( 2, 0, 0))
1486 Записывает в mValues[ 6] значение mAcc.getValue(ijk.offsetBy( 3, 0, 0))
1488 Записывает в mValues[ 7] значение mAcc.getValue(ijk.offsetBy( 0, -3, 0))
1489 Записывает в mValues[ 8] значение mAcc.getValue(ijk.offsetBy( 0, -2, 0))
1490 Записывает в mValues[ 9] значение mAcc.getValue(ijk.offsetBy( 0, -1, 0))
1491 Записывает в mValues[10] значение mAcc.getValue(ijk.offsetBy( 0, 1, 0))
1492 Записывает в mValues[11] значение mAcc.getValue(ijk.offsetBy( 0, 2, 0))
1493 Записывает в mValues[12] значение mAcc.getValue(ijk.offsetBy( 0, 3, 0))
1495 Записывает в mValues[13] значение mAcc.getValue(ijk.offsetBy( 0, 0, -3))
1496 Записывает в mValues[14] значение mAcc.getValue(ijk.offsetBy( 0, 0, -2))
1497 Записывает в mValues[15] значение mAcc.getValue(ijk.offsetBy( 0, 0, -1))
1498 Записывает в mValues[16] значение mAcc.getValue(ijk.offsetBy( 0, 0, 1))
1499 Записывает в mValues[17] значение mAcc.getValue(ijk.offsetBy( 0, 0, 2))
1500 Записывает в mValues[18] значение mAcc.getValue(ijk.offsetBy( 0, 0, 3))
```

<a id="sym-1869640"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CurvatureStencil::CurvatureStencil

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stencils.h, строка 1526 · function

```
openvdb::OPENVDB_VERSION_NAME::math::CurvatureStencil::CurvatureStencil(const GridType & grid)
```

AST · строки 1526–1531

```
1527 Инициализирует — : BaseType(grid, SIZE) , mInv2Dx(ValueType(0.5 / grid.voxelSize()[0])) , mInvDx2(ValueType(4.0 * mInv2Dx * mInv2Dx))
1530 Пустое тело функции.
```

<a id="sym-1869641"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CurvatureStencil::CurvatureStencil

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stencils.h, строка 1533 · function

```
openvdb::OPENVDB_VERSION_NAME::math::CurvatureStencil::CurvatureStencil(const GridType & grid,Real dx)
```

AST · строки 1533–1538

```
1534 Инициализирует — : BaseType(grid, SIZE) , mInv2Dx(ValueType(0.5 / dx)) , mInvDx2(ValueType(4.0 * mInv2Dx * mInv2Dx))
1537 Пустое тело функции.
```

<a id="sym-1869642"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CurvatureStencil::meanCurvature

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stencils.h, строка 1544 · function

```
ValueType openvdb::OPENVDB_VERSION_NAME::math::CurvatureStencil::meanCurvature() const
```

AST · строки 1544–1549

```
1546 Объявляет — Real alpha, normGrad;
1547 Возвращает this->meanCurvature(alpha, normGrad) ? ValueType(alpha*mInv2Dx/math::Pow3(normGrad)) : 0
```

<a id="sym-1869643"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CurvatureStencil::gaussianCurvature

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stencils.h, строка 1555 · function

```
ValueType openvdb::OPENVDB_VERSION_NAME::math::CurvatureStencil::gaussianCurvature() const
```

AST · строки 1555–1560

```
1557 Объявляет — Real alpha, normGrad;
1558 Возвращает this->gaussianCurvature(alpha, normGrad) ? ValueType(alpha*mInvDx2/math::Pow4(normGrad)) : 0
```

<a id="sym-1869644"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CurvatureStencil::curvatures

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stencils.h, строка 1567 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::CurvatureStencil::curvatures(ValueType & mean,ValueType & gauss) const
```

AST · строки 1567–1576

```
1569 Объявляет — Real alphaM, alphaG, normGrad;
1570 Если (this->curvatures(alphaM, alphaG, normGrad))
1571   Записывает в mean значение ValueType(alphaM*mInv2Dx/math::Pow3(normGrad))
1572   Записывает в gauss значение ValueType(alphaG*mInvDx2/math::Pow4(normGrad))
1573 Иначе
1574   Записывает в mean значение gauss = 0
```

<a id="sym-1869645"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CurvatureStencil::meanCurvatureNormGrad

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stencils.h, строка 1584 · function

```
ValueType openvdb::OPENVDB_VERSION_NAME::math::CurvatureStencil::meanCurvatureNormGrad() const
```

AST · строки 1584–1589

```
1586 Объявляет — Real alpha, normGrad;
1587 Возвращает this->meanCurvature(alpha, normGrad) ? ValueType(alpha*mInvDx2/(2*math::Pow2(normGrad))) : 0
```

<a id="sym-1869646"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CurvatureStencil::gaussianCurvatureNormGrad

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stencils.h, строка 1596 · function

```
ValueType openvdb::OPENVDB_VERSION_NAME::math::CurvatureStencil::gaussianCurvatureNormGrad() const
```

AST · строки 1596–1601

```
1598 Объявляет — Real alpha, normGrad;
1599 Возвращает this->gaussianCurvature(alpha, normGrad) ? ValueType(2*alpha*mInv2Dx*mInvDx2/math::Pow3(normGrad)) : 0
```

<a id="sym-1869647"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CurvatureStencil::curvaturesNormGrad

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stencils.h, строка 1608 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::CurvatureStencil::curvaturesNormGrad(ValueType & mean,ValueType & gauss) const
```

AST · строки 1608–1617

```
1610 Объявляет — Real alphaM, alphaG, normGrad;
1611 Если (this->curvatures(alphaM, alphaG, normGrad))
1612   Записывает в mean значение ValueType(alphaM*mInvDx2/(2*math::Pow2(normGrad)))
1613   Записывает в gauss значение ValueType(2*alphaG*mInv2Dx*mInvDx2/math::Pow3(normGrad))
1614 Иначе
1615   Записывает в mean значение gauss = 0
```

<a id="sym-1869648"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CurvatureStencil::principalCurvatures

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stencils.h, строка 1624 · function

```
std::pair<ValueType,ValueType> openvdb::OPENVDB_VERSION_NAME::math::CurvatureStencil::principalCurvatures() const
```

AST · строки 1624–1635

```
1626 Объявляет — std::pair<ValueType, ValueType> pair(0, 0);
1627 Объявляет — Real alphaM, alphaG, normGrad;
1628 Если (this->curvatures(alphaM, alphaG, normGrad))
1629   Объявляет — const Real mean = alphaM*mInv2Dx/math::Pow3(normGrad);
1630   Объявляет — const Real tmp = std::sqrt(mean*mean - alphaG*mInvDx2/math::Pow4(normGrad));
1631   Записывает в pair.first значение ValueType(mean - tmp)
1632   Записывает в pair.second значение ValueType(mean + tmp)
1634 Возвращает pair
```

<a id="sym-1869649"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CurvatureStencil::laplacian

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stencils.h, строка 1642 · function

```
ValueType openvdb::OPENVDB_VERSION_NAME::math::CurvatureStencil::laplacian() const
```

AST · строки 1642–1648

```
1644 Возвращает mInvDx2 * ( mValues[1] + mValues[2] + mValues[3] + mValues[4] + mValues[5] + mValues[6] - 6*mValues[0])
```

<a id="sym-1869650"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CurvatureStencil::gradient

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stencils.h, строка 1655 · function

```
math::Vec3<ValueType> openvdb::OPENVDB_VERSION_NAME::math::CurvatureStencil::gradient() const
```

AST · строки 1655–1661

```
1657 Возвращает math::Vec3<ValueType>( mValues[2] - mValues[1], mValues[4] - mValues[3], mValues[6] - mValues[5])*mInv2Dx
```

<a id="sym-1869651"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CurvatureStencil::init

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stencils.h, строка 1664 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::CurvatureStencil::init(const Coord & ijk)
```

AST · строки 1664–1689

```
1666 Записывает в mValues[ 1] значение mAcc.getValue(ijk.offsetBy(-1, 0, 0))
1667 Записывает в mValues[ 2] значение mAcc.getValue(ijk.offsetBy( 1, 0, 0))
1669 Записывает в mValues[ 3] значение mAcc.getValue(ijk.offsetBy( 0, -1, 0))
1670 Записывает в mValues[ 4] значение mAcc.getValue(ijk.offsetBy( 0, 1, 0))
1672 Записывает в mValues[ 5] значение mAcc.getValue(ijk.offsetBy( 0, 0, -1))
1673 Записывает в mValues[ 6] значение mAcc.getValue(ijk.offsetBy( 0, 0, 1))
1675 Записывает в mValues[ 7] значение mAcc.getValue(ijk.offsetBy(-1, -1, 0))
1676 Записывает в mValues[ 8] значение mAcc.getValue(ijk.offsetBy( 1, -1, 0))
1677 Записывает в mValues[ 9] значение mAcc.getValue(ijk.offsetBy(-1, 1, 0))
1678 Записывает в mValues[10] значение mAcc.getValue(ijk.offsetBy( 1, 1, 0))
1680 Записывает в mValues[11] значение mAcc.getValue(ijk.offsetBy(-1, 0, -1))
1681 Записывает в mValues[12] значение mAcc.getValue(ijk.offsetBy( 1, 0, -1))
1682 Записывает в mValues[13] значение mAcc.getValue(ijk.offsetBy(-1, 0, 1))
1683 Записывает в mValues[14] значение mAcc.getValue(ijk.offsetBy( 1, 0, 1))
1685 Записывает в mValues[15] значение mAcc.getValue(ijk.offsetBy( 0, -1, -1))
1686 Записывает в mValues[16] значение mAcc.getValue(ijk.offsetBy( 0, 1, -1))
1687 Записывает в mValues[17] значение mAcc.getValue(ijk.offsetBy( 0, -1, 1))
1688 Записывает в mValues[18] значение mAcc.getValue(ijk.offsetBy( 0, 1, 1))
```

<a id="sym-1869652"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CurvatureStencil::Dx

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stencils.h, строка 1691 · function

```
Real openvdb::OPENVDB_VERSION_NAME::math::CurvatureStencil::Dx() const
```

AST · строки 1691–1691

```
1691 Возвращает 0.5*(mValues[2] - mValues[1])
```

<a id="sym-1869653"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CurvatureStencil::Dy

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stencils.h, строка 1692 · function

```
Real openvdb::OPENVDB_VERSION_NAME::math::CurvatureStencil::Dy() const
```

AST · строки 1692–1692

```
1692 Возвращает 0.5*(mValues[4] - mValues[3])
```

<a id="sym-1869654"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CurvatureStencil::Dz

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stencils.h, строка 1693 · function

```
Real openvdb::OPENVDB_VERSION_NAME::math::CurvatureStencil::Dz() const
```

AST · строки 1693–1693

```
1693 Возвращает 0.5*(mValues[6] - mValues[5])
```

<a id="sym-1869655"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CurvatureStencil::Dxx

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stencils.h, строка 1694 · function

```
Real openvdb::OPENVDB_VERSION_NAME::math::CurvatureStencil::Dxx() const
```

AST · строки 1694–1694

```
1694 Возвращает mValues[2] - 2 * mValues[0] + mValues[1]
```

<a id="sym-1869656"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CurvatureStencil::Dyy

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stencils.h, строка 1695 · function

```
Real openvdb::OPENVDB_VERSION_NAME::math::CurvatureStencil::Dyy() const
```

AST · строки 1695–1695

```
1695 Возвращает mValues[4] - 2 * mValues[0] + mValues[3]
```

<a id="sym-1869657"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CurvatureStencil::Dzz

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stencils.h, строка 1696 · function

```
Real openvdb::OPENVDB_VERSION_NAME::math::CurvatureStencil::Dzz() const
```

AST · строки 1696–1696

```
1696 Возвращает mValues[6] - 2 * mValues[0] + mValues[5]
```

<a id="sym-1869658"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CurvatureStencil::Dxy

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stencils.h, строка 1697 · function

```
Real openvdb::OPENVDB_VERSION_NAME::math::CurvatureStencil::Dxy() const
```

AST · строки 1697–1697

```
1697 Возвращает 0.25 * (mValues[10] - mValues[ 8] + mValues[ 7] - mValues[ 9])
```

<a id="sym-1869659"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CurvatureStencil::Dxz

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stencils.h, строка 1698 · function

```
Real openvdb::OPENVDB_VERSION_NAME::math::CurvatureStencil::Dxz() const
```

AST · строки 1698–1698

```
1698 Возвращает 0.25 * (mValues[14] - mValues[12] + mValues[11] - mValues[13])
```

<a id="sym-1869660"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CurvatureStencil::Dyz

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stencils.h, строка 1699 · function

```
Real openvdb::OPENVDB_VERSION_NAME::math::CurvatureStencil::Dyz() const
```

AST · строки 1699–1699

```
1699 Возвращает 0.25 * (mValues[18] - mValues[16] + mValues[15] - mValues[17])
```

<a id="sym-1869661"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CurvatureStencil::meanCurvature

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stencils.h, строка 1701 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::CurvatureStencil::meanCurvature(Real & alpha,Real & normGrad) const
```

AST · строки 1701–1715

```
1704 Объявляет — const Real Dx = this->Dx(), Dy = this->Dy(), Dz = this->Dz(), Dx2 = Dx*Dx, Dy2 = Dy*Dy, Dz2 = Dz*Dz, normGrad2 = Dx2 + Dy2 + Dz2;
1706 Если (normGrad2 <= math::Tolerance<Real>::value())
1707   Записывает в alpha значение normGrad = 0
1708   Возвращает false
1710 Объявляет — const Real Dxx = this->Dxx(), Dyy = this->Dyy(), Dzz = this->Dzz();
1711 Записывает в alpha значение Dx2*(Dyy + Dzz) + Dy2*(Dxx + Dzz) + Dz2*(Dxx + Dyy) - 2*(Dx*(Dy*this->Dxy() + Dz*this->Dxz()) + Dy*Dz*this->Dyz())
1713 Записывает в normGrad значение std::sqrt(normGrad2)
1714 Возвращает true
```

<a id="sym-1869662"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CurvatureStencil::gaussianCurvature

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stencils.h, строка 1717 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::CurvatureStencil::gaussianCurvature(Real & alpha,Real & normGrad) const
```

AST · строки 1717–1732

```
1720 Объявляет — const Real Dx = this->Dx(), Dy = this->Dy(), Dz = this->Dz(), Dx2 = Dx*Dx, Dy2 = Dy*Dy, Dz2 = Dz*Dz, normGrad2 = Dx2 + Dy2 + Dz2;
1722 Если (normGrad2 <= math::Tolerance<Real>::value())
1723   Записывает в alpha значение normGrad = 0
1724   Возвращает false
1726 Объявляет — const Real Dxx = this->Dxx(), Dyy = this->Dyy(), Dzz = this->Dzz(), Dxy = this->Dxy(), Dxz = this->Dxz(), Dyz = this->Dyz();
1728 Записывает в alpha значение Dx2*(Dyy*Dzz - Dyz*Dyz) + Dy2*(Dxx*Dzz - Dxz*Dxz) + Dz2*(Dxx*Dyy - Dxy*Dxy) + 2*( Dy*Dz*(Dxy*Dxz - Dyz*Dxx) + Dx*Dz*(Dxy*Dyz - Dxz*Dyy) + Dx*Dy*(Dxz*Dyz - Dxy*Dzz) )
1730 Записывает в normGrad значение std::sqrt(normGrad2)
1731 Возвращает true
```

<a id="sym-1869663"></a>

## openvdb::OPENVDB_VERSION_NAME::math::CurvatureStencil::curvatures

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stencils.h, строка 1733 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::CurvatureStencil::curvatures(Real & alphaM,Real & alphaG,Real & normGrad) const
```

AST · строки 1733–1750

```
1736 Объявляет — const Real Dx = this->Dx(), Dy = this->Dy(), Dz = this->Dz(), Dx2 = Dx*Dx, Dy2 = Dy*Dy, Dz2 = Dz*Dz, normGrad2 = Dx2 + Dy2 + Dz2;
1738 Если (normGrad2 <= math::Tolerance<Real>::value())
1739   Записывает в alphaM значение alphaG =normGrad = 0
1740   Возвращает false
1742 Объявляет — const Real Dxx = this->Dxx(), Dyy = this->Dyy(), Dzz = this->Dzz(), Dxy = this->Dxy(), Dxz = this->Dxz(), Dyz = this->Dyz();
1744 Записывает в alphaM значение Dx2*(Dyy + Dzz) + Dy2*(Dxx + Dzz) + Dz2*(Dxx + Dyy) - 2*(Dx*(Dy*Dxy + Dz*Dxz) + Dy*Dz*Dyz)
1746 Записывает в alphaG значение Dx2*(Dyy*Dzz - Dyz*Dyz) + Dy2*(Dxx*Dzz - Dxz*Dxz) + Dz2*(Dxx*Dyy - Dxy*Dxy) + 2*( Dy*Dz*(Dxy*Dxz - Dyz*Dxx) + Dx*Dz*(Dxy*Dyz - Dxz*Dyy) + Dx*Dy*(Dxz*Dyz - Dxy*Dzz) )
1748 Записывает в normGrad значение std::sqrt(normGrad2)
1749 Возвращает true
```

<a id="sym-1869664"></a>

## openvdb::OPENVDB_VERSION_NAME::math::DenseStencil::DenseStencil

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stencils.h, строка 1773 · function

```
openvdb::OPENVDB_VERSION_NAME::math::DenseStencil::DenseStencil(const GridType & grid,int halfWidth)
```

AST · строки 1773–1778

```
1774 Инициализирует — : BaseType(grid, /*size=*/math::Pow3(2 * halfWidth + 1)) , mHalfWidth(halfWidth)
1777 Вызывает OPENVDB_ASSERT(halfWidth>0)
```

<a id="sym-1869665"></a>

## openvdb::OPENVDB_VERSION_NAME::math::DenseStencil::getCenterValue

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stencils.h, строка 1780 · function

```
const ValueType & openvdb::OPENVDB_VERSION_NAME::math::DenseStencil::getCenterValue() const
```

Границы Ctags · строки 1780–1780

```
1780 Возвращает mValues[(mValues.size()-1)>>1]
```

<a id="sym-1869666"></a>

## openvdb::OPENVDB_VERSION_NAME::math::DenseStencil::moveTo

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stencils.h, строка 1784 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::DenseStencil::moveTo(const Coord & ijk)
```

AST · строки 1784–1788

```
1786 Записывает в BaseType::mCenter значение ijk
1787 Вызывает this->init(ijk)
```

<a id="sym-1869667"></a>

## openvdb::OPENVDB_VERSION_NAME::math::DenseStencil::moveTo

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stencils.h, строка 1792 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::DenseStencil::moveTo(const IterType & iter)
```

AST · строки 1792–1796

```
1794 Записывает в BaseType::mCenter значение iter.getCoord()
1795 Вызывает this->init(BaseType::mCenter)
```

<a id="sym-1869668"></a>

## openvdb::OPENVDB_VERSION_NAME::math::DenseStencil::init

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Stencils.h, строка 1801 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::DenseStencil::init(const Coord & ijk)
```

AST · строки 1801–1811

```
1803 Объявляет — int n = 0;
1804 Цикл — for (Coord p=ijk.offsetBy(-mHalfWidth), q=ijk.offsetBy(mHalfWidth); p[0] <= q[0]; ++p[0])
1805   Цикл — for (p[1] = ijk[1]-mHalfWidth; p[1] <= q[1]; ++p[1])
1806     Цикл — for (p[2] = ijk[2]-mHalfWidth; p[2] <= q[2]; ++p[2])
1807       Записывает в mValues[n++] значение mAcc.getValue(p)
```

<a id="sym-1869669"></a>

## openvdb::OPENVDB_VERSION_NAME::math::calculateBounds

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Transform.h, строка 26 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::math::calculateBounds(const Transform & t,const Vec3d & minWS,const Vec3d & maxWS,Vec3d & minIS,Vec3d & maxIS)
```

Реализация для этой записи пока не установлена.

<a id="sym-1869670"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Transform::Transform

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Transform.h, строка 45 · function

```
openvdb::OPENVDB_VERSION_NAME::math::Transform::Transform()
```

AST · строки 45–45

```
45 Инициализирует — : mMap(MapBase::Ptr(new ScaleMap()))
45 Пустое тело функции.
```

<a id="sym-1869671"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Transform::Transform

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Transform.h, строка 46 · prototype

```
openvdb::OPENVDB_VERSION_NAME::math::Transform::Transform(const MapBase::Ptr &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1869672"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Transform::Transform

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Transform.h, строка 47 · prototype

```
openvdb::OPENVDB_VERSION_NAME::math::Transform::Transform(const Transform &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1869673"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Transform::~Transform

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Transform.h, строка 48 · function

```
openvdb::OPENVDB_VERSION_NAME::math::Transform::~Transform()
```

AST · строки 48–48

```
48 Пустое тело функции.
```

<a id="sym-1869674"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Transform::copy

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Transform.h, строка 50 · function

```
Ptr openvdb::OPENVDB_VERSION_NAME::math::Transform::copy() const
```

AST · строки 50–50

```
50 Возвращает Ptr(new Transform(mMap->copy()))
```

<a id="sym-1869675"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Transform::createLinearTransform

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Transform.h, строка 54 · prototype

```
Transform::Ptr openvdb::OPENVDB_VERSION_NAME::math::Transform::createLinearTransform(double voxelSize=1.0)
```

Комментарий исходника

```
@{
@brief Create and return a shared pointer to a new transform.
```

<a id="sym-1869676"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Transform::createLinearTransform

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Transform.h, строка 55 · prototype

```
Transform::Ptr openvdb::OPENVDB_VERSION_NAME::math::Transform::createLinearTransform(const Mat4R &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1869677"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Transform::createFrustumTransform

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Transform.h, строка 56 · prototype

```
Transform::Ptr openvdb::OPENVDB_VERSION_NAME::math::Transform::createFrustumTransform(const BBoxd &,double taper,double depth,double voxelSize=1.0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1869678"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Transform::isLinear

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Transform.h, строка 61 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::Transform::isLinear() const
```

Возвращает результат mMap->isLinear без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–61

```
61 Возвращает mMap->isLinear()
```

<a id="sym-1869679"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Transform::isIdentity

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Transform.h, строка 64 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::math::Transform::isIdentity() const
```

Комментарий исходника

```
Return @c true if the transform is equivalent to an idenity.
```

<a id="sym-1869680"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Transform::mapType

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Transform.h, строка 66 · function

```
Name openvdb::OPENVDB_VERSION_NAME::math::Transform::mapType() const
```

Возвращает результат mMap->type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–66

```
66 Возвращает mMap->type()
```

<a id="sym-1869681"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Transform::preRotate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Transform.h, строка 75 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::math::Transform::preRotate(double radians,const Axis axis=X_AXIS)
```

Комментарий исходника

```
@{
@brief Update the linear (affine) map by prepending or
postfixing the appropriate operation.  In the case of
a frustum, the pre-operations apply to the linear part
of the transform and not the entire transform, while the
post-operations are allways applied last.
```

<a id="sym-1869682"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Transform::preTranslate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Transform.h, строка 76 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::math::Transform::preTranslate(const Vec3d &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1869683"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Transform::preScale

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Transform.h, строка 77 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::math::Transform::preScale(const Vec3d &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1869684"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Transform::preScale

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Transform.h, строка 78 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::math::Transform::preScale(double)
```

Реализация для этой записи пока не установлена.

<a id="sym-1869685"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Transform::preShear

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Transform.h, строка 79 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::math::Transform::preShear(double shear,Axis axis0,Axis axis1)
```

Реализация для этой записи пока не установлена.

<a id="sym-1869686"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Transform::preMult

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Transform.h, строка 80 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::math::Transform::preMult(const Mat4d &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1869687"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Transform::preMult

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Transform.h, строка 81 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::math::Transform::preMult(const Mat3d &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1869688"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Transform::postRotate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Transform.h, строка 83 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::math::Transform::postRotate(double radians,const Axis axis=X_AXIS)
```

Реализация для этой записи пока не установлена.

<a id="sym-1869689"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Transform::postTranslate

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Transform.h, строка 84 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::math::Transform::postTranslate(const Vec3d &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1869690"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Transform::postScale

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Transform.h, строка 85 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::math::Transform::postScale(const Vec3d &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1869691"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Transform::postScale

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Transform.h, строка 86 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::math::Transform::postScale(double)
```

Реализация для этой записи пока не установлена.

<a id="sym-1869692"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Transform::postShear

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Transform.h, строка 87 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::math::Transform::postShear(double shear,Axis axis0,Axis axis1)
```

Реализация для этой записи пока не установлена.

<a id="sym-1869693"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Transform::postMult

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Transform.h, строка 88 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::math::Transform::postMult(const Mat4d &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1869694"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Transform::postMult

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Transform.h, строка 89 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::math::Transform::postMult(const Mat3d &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1869695"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Transform::voxelSize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Transform.h, строка 93 · function

```
Vec3d openvdb::OPENVDB_VERSION_NAME::math::Transform::voxelSize() const
```

Возвращает результат mMap->voxelSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–93

```
93 Возвращает mMap->voxelSize()
```

<a id="sym-1869696"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Transform::voxelSize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Transform.h, строка 97 · function

```
Vec3d openvdb::OPENVDB_VERSION_NAME::math::Transform::voxelSize(const Vec3d & xyz) const
```

Возвращает результат mMap->voxelSize с аргументами xyz. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–97

```
97 Возвращает mMap->voxelSize(xyz)
```

<a id="sym-1869697"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Transform::voxelVolume

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Transform.h, строка 100 · function

```
double openvdb::OPENVDB_VERSION_NAME::math::Transform::voxelVolume() const
```

Возвращает результат mMap->determinant без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–100

```
100 Возвращает mMap->determinant()
```

<a id="sym-1869698"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Transform::voxelVolume

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Transform.h, строка 102 · function

```
double openvdb::OPENVDB_VERSION_NAME::math::Transform::voxelVolume(const Vec3d & xyz) const
```

Возвращает результат mMap->determinant с аргументами xyz. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–102

```
102 Возвращает mMap->determinant(xyz)
```

<a id="sym-1869699"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Transform::hasUniformScale

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Transform.h, строка 104 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::Transform::hasUniformScale() const
```

Возвращает результат mMap->hasUniformScale без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–104

```
104 Возвращает mMap->hasUniformScale()
```

<a id="sym-1869700"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Transform::indexToWorld

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Transform.h, строка 108 · function

```
Vec3d openvdb::OPENVDB_VERSION_NAME::math::Transform::indexToWorld(const Vec3d & xyz) const
```

Возвращает результат mMap->applyMap с аргументами xyz. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–108

```
108 Возвращает mMap->applyMap(xyz)
```

<a id="sym-1869701"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Transform::indexToWorld

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Transform.h, строка 109 · function

```
Vec3d openvdb::OPENVDB_VERSION_NAME::math::Transform::indexToWorld(const Coord & ijk) const
```

AST · строки 109–109

```
109 Возвращает mMap->applyMap(ijk.asVec3d())
```

<a id="sym-1869702"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Transform::worldToIndex

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Transform.h, строка 110 · function

```
Vec3d openvdb::OPENVDB_VERSION_NAME::math::Transform::worldToIndex(const Vec3d & xyz) const
```

Возвращает результат mMap->applyInverseMap с аргументами xyz. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–110

```
110 Возвращает mMap->applyInverseMap(xyz)
```

<a id="sym-1869703"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Transform::worldToIndexCellCentered

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Transform.h, строка 111 · function

```
Coord openvdb::OPENVDB_VERSION_NAME::math::Transform::worldToIndexCellCentered(const Vec3d & xyz) const
```

AST · строки 111–111

```
111 Возвращает Coord::round(worldToIndex(xyz))
```

<a id="sym-1869704"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Transform::worldToIndexNodeCentered

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Transform.h, строка 112 · function

```
Coord openvdb::OPENVDB_VERSION_NAME::math::Transform::worldToIndexNodeCentered(const Vec3d & xyz) const
```

AST · строки 112–112

```
112 Возвращает Coord::floor(worldToIndex(xyz))
```

<a id="sym-1869705"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Transform::indexToWorld

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Transform.h, строка 118 · prototype

```
BBoxd openvdb::OPENVDB_VERSION_NAME::math::Transform::indexToWorld(const CoordBBox &) const
```

Комментарий исходника

```
@{
@brief Apply this transformation to the given index-space bounding box.
@return an axis-aligned world-space bounding box
```

<a id="sym-1869706"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Transform::indexToWorld

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Transform.h, строка 119 · prototype

```
BBoxd openvdb::OPENVDB_VERSION_NAME::math::Transform::indexToWorld(const BBoxd &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1869707"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Transform::worldToIndex

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Transform.h, строка 124 · prototype

```
BBoxd openvdb::OPENVDB_VERSION_NAME::math::Transform::worldToIndex(const BBoxd &) const
```

Комментарий исходника

```
@}
@{
@brief Apply the inverse of this transformation to the given world-space bounding box.
@return an axis-aligned index-space bounding box
```

<a id="sym-1869708"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Transform::worldToIndexCellCentered

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Transform.h, строка 125 · prototype

```
CoordBBox openvdb::OPENVDB_VERSION_NAME::math::Transform::worldToIndexCellCentered(const BBoxd &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1869709"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Transform::worldToIndexNodeCentered

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Transform.h, строка 126 · prototype

```
CoordBBox openvdb::OPENVDB_VERSION_NAME::math::Transform::worldToIndexNodeCentered(const BBoxd &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1869710"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Transform::baseMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Transform.h, строка 131 · function

```
MapBase::ConstPtr openvdb::OPENVDB_VERSION_NAME::math::Transform::baseMap() const
```

AST · строки 131–131

```
131 Возвращает mMap
```

<a id="sym-1869711"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Transform::baseMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Transform.h, строка 132 · function

```
MapBase::Ptr openvdb::OPENVDB_VERSION_NAME::math::Transform::baseMap()
```

AST · строки 132–132

```
132 Возвращает mMap
```

<a id="sym-1869712"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Transform::map

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Transform.h, строка 138 · prototype

```
MapType::Ptr openvdb::OPENVDB_VERSION_NAME::math::Transform::map()
```

[Разбор связанной реализации](symbols-1870.md#sym-1869721)

Комментарий исходника

```
@{
@brief Return the result of downcasting the base map pointer to a
@c MapType pointer, or return a null pointer if the types are incompatible.
```

<a id="sym-1869713"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Transform::map

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Transform.h, строка 139 · prototype

```
MapType::ConstPtr openvdb::OPENVDB_VERSION_NAME::math::Transform::map() const
```

[Разбор связанной реализации](symbols-1870.md#sym-1869722)

Комментарий исходника

```
@{
@brief Return the result of downcasting the base map pointer to a
@c MapType pointer, or return a null pointer if the types are incompatible.
```

<a id="sym-1869714"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Transform::constMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Transform.h, строка 140 · prototype

```
MapType::ConstPtr openvdb::OPENVDB_VERSION_NAME::math::Transform::constMap() const
```

[Разбор связанной реализации](symbols-1870.md#sym-1869723)

Комментарий исходника

```
@{
@brief Return the result of downcasting the base map pointer to a
@c MapType pointer, or return a null pointer if the types are incompatible.
```

<a id="sym-1869715"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Transform::read

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Transform.h, строка 144 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::math::Transform::read(std::istream &)
```

Комментарий исходника

```
Unserialize this transform from the given stream.
```

<a id="sym-1869716"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Transform::write

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Transform.h, строка 146 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::math::Transform::write(std::ostream &) const
```

Комментарий исходника

```
Serialize this transform to the given stream.
```

<a id="sym-1869717"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Transform::print

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Transform.h, строка 151 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::math::Transform::print(std::ostream & os=std::cout,const std::string & indent="") const
```

Комментарий исходника

```
@brief Print a description of this transform.
@param os      a stream to which to write textual information
@param indent  a string with which to prefix each line of text
```

<a id="sym-1869718"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Transform::operator ==

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Transform.h, строка 153 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::math::Transform::operator ==(const Transform & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1869719"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Transform::operator !=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Transform.h, строка 154 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::Transform::operator !=(const Transform & other) const
```

AST · строки 154–154

```
154 Возвращает !(*this == other)
```

<a id="sym-1869720"></a>

## openvdb::OPENVDB_VERSION_NAME::math::operator <<

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Transform.h, строка 161 · prototype

```
std::ostream & openvdb::OPENVDB_VERSION_NAME::math::operator <<(std::ostream &,const Transform &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1869721"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Transform::map

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Transform.h, строка 169 · function

```
MapType::Ptr openvdb::OPENVDB_VERSION_NAME::math::Transform::map()
```

AST с фрагментами · строки 169–175

```
171 Если (mMap->type() == MapType::mapType())
172   Возвращает StaticPtrCast<MapType>(mMap)
174 Возвращает typename MapType::Ptr()
```

<a id="sym-1869722"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Transform::map

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Transform.h, строка 180 · function

```
MapType::ConstPtr openvdb::OPENVDB_VERSION_NAME::math::Transform::map() const
```

AST · строки 180–184

```
182 Возвращает ConstPtrCast<const MapType>( const_cast<Transform*>(this)->map<MapType>())
```

<a id="sym-1869723"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Transform::constMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Transform.h, строка 189 · function

```
MapType::ConstPtr openvdb::OPENVDB_VERSION_NAME::math::Transform::constMap() const
```

AST · строки 189–192

```
191 Возвращает map<MapType>()
```

<a id="sym-1869724"></a>

## openvdb::OPENVDB_VERSION_NAME::math::doProcessTypedMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Transform.h, строка 201 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::doProcessTypedMap(Transform & transform,OpType & op)
```

AST · строки 201–205

```
203 Объявляет — ResolvedMapType& resolvedMap = *transform.map<ResolvedMapType>();
204 Вызывает op.template operator()<ResolvedMapType>(resolvedMap)
```

<a id="sym-1869725"></a>

## openvdb::OPENVDB_VERSION_NAME::math::doProcessTypedMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Transform.h, строка 210 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::doProcessTypedMap(const Transform & transform,OpType & op)
```

AST · строки 210–214

```
212 Объявляет — const ResolvedMapType& resolvedMap = *transform.map<ResolvedMapType>();
213 Вызывает op.template operator()<ResolvedMapType>(resolvedMap)
```

<a id="sym-1869726"></a>

## openvdb::OPENVDB_VERSION_NAME::math::processTypedMap

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Transform.h, строка 233 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::processTypedMap(TransformType & transform,OpType & op)
```

AST · строки 233–265

```
235 Объявляет — using namespace openvdb;
237 Объявляет — const Name mapType = transform.mapType();
238 Если (mapType == UniformScaleMap::mapType())
239   Вызывает doProcessTypedMap<UniformScaleMap, OpType>(transform, op)
241 Иначе
241   Если (mapType == UniformScaleTranslateMap::mapType())
242     Вызывает doProcessTypedMap<UniformScaleTranslateMap, OpType>(transform, op)
244   Иначе
244     Если (mapType == ScaleMap::mapType())
245       Вызывает doProcessTypedMap<ScaleMap, OpType>(transform, op)
247     Иначе
247       Если (mapType == ScaleTranslateMap::mapType())
248         Вызывает doProcessTypedMap<ScaleTranslateMap, OpType>(transform, op)
250       Иначе
250         Если (mapType == UnitaryMap::mapType())
251           Вызывает doProcessTypedMap<UnitaryMap, OpType>(transform, op)
253         Иначе
253           Если (mapType == AffineMap::mapType())
254             Вызывает doProcessTypedMap<AffineMap, OpType>(transform, op)
256           Иначе
256             Если (mapType == TranslationMap::mapType())
257               Вызывает doProcessTypedMap<TranslationMap, OpType>(transform, op)
259             Иначе
259               Если (mapType == NonlinearFrustumMap::mapType())
260                 Вызывает doProcessTypedMap<NonlinearFrustumMap, OpType>(transform, op)
261               Иначе
262                 Возвращает false
264 Возвращает true
```

<a id="sym-1869727"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Tuple::Tuple

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Tuple.h, строка 41 · prototype

```
openvdb::OPENVDB_VERSION_NAME::math::Tuple::Tuple()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1869728"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Tuple::Tuple

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Tuple.h, строка 50 · function

```
openvdb::OPENVDB_VERSION_NAME::math::Tuple::Tuple(Tuple<src_size,src_valtype> const & src)
```

AST · строки 50–59

```
51 Операция — enum { COPY_END = (SIZE < src_size ? SIZE : src_size) }
53 Цикл — for (int i = 0; i < COPY_END; ++i)
54   Записывает в mm[i] значение src[i]
56 Цикл — for (int i = COPY_END; i < SIZE; ++i)
57   Записывает в mm[i] значение 0
```

<a id="sym-1869729"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Tuple::operator []

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Tuple.h, строка 65 · function

```
T openvdb::OPENVDB_VERSION_NAME::math::Tuple::operator [](IdxT i) const
```

AST · строки 65–68

```
66 Вызывает OPENVDB_ASSERT(i >= IdxT(0) && i < IdxT(SIZE))
67 Возвращает mm[i]
```

<a id="sym-1869730"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Tuple::operator []

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Tuple.h, строка 74 · function

```
T & openvdb::OPENVDB_VERSION_NAME::math::Tuple::operator [](IdxT i)
```

Границы Ctags · строки 74–77

```
75 Вызывает OPENVDB_ASSERT(i >= IdxT(0) && i < IdxT(SIZE))
76 Возвращает mm[i]
```

<a id="sym-1869731"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Tuple::operator []

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Tuple.h, строка 83 · function

```
T openvdb::OPENVDB_VERSION_NAME::math::Tuple::operator [](int i) const
```

AST · строки 83–83

```
83 Возвращает this->template operator[]<int>(i)
```

<a id="sym-1869732"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Tuple::operator []

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Tuple.h, строка 84 · function

```
T & openvdb::OPENVDB_VERSION_NAME::math::Tuple::operator [](int i)
```

Границы Ctags · строки 84–84

```
84 Возвращает this->template operator[]<int>(i)
```

<a id="sym-1869733"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Tuple::toV

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Tuple.h, строка 92 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::Tuple::toV(S * v) const
```

AST · строки 92–96

```
93 Цикл — for (int i = 0; i < SIZE; ++i)
94   Записывает в v[i] значение mm[i]
```

<a id="sym-1869734"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Tuple::asV

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Tuple.h, строка 99 · function

```
value_type * openvdb::OPENVDB_VERSION_NAME::math::Tuple::asV()
```

AST · строки 99–101

```
100 Возвращает mm
```

<a id="sym-1869735"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Tuple::asV

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Tuple.h, строка 103 · function

```
value_type const * openvdb::OPENVDB_VERSION_NAME::math::Tuple::asV() const
```

AST · строки 103–105

```
104 Возвращает mm
```

<a id="sym-1869736"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Tuple::str

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Tuple.h, строка 109 · function

```
std::string openvdb::OPENVDB_VERSION_NAME::math::Tuple::str() const
```

AST · строки 109–123

```
110 Объявляет — std::ostringstream buffer;
112 Операция — buffer << "["
115 Цикл — for (unsigned j(0); j < SIZE; j++)
116   Если (j)
116     Операция — buffer << ", "
117   Операция — buffer << PrintCast(mm[j])
120 Операция — buffer << "]"
122 Возвращает buffer.str()
```

<a id="sym-1869737"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Tuple::write

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Tuple.h, строка 125 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::Tuple::write(std::ostream & os) const
```

AST · строки 125–127

```
126 Вызывает os.write(reinterpret_cast<const char*>(&mm), sizeof(T)*SIZE)
```

<a id="sym-1869738"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Tuple::read

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Tuple.h, строка 128 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::Tuple::read(std::istream & is)
```

AST · строки 128–130

```
129 Вызывает is.read(reinterpret_cast<char*>(&mm), sizeof(T)*SIZE)
```

<a id="sym-1869739"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Tuple::isNan

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Tuple.h, строка 133 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::Tuple::isNan() const
```

AST · строки 133–138

```
134 Цикл — for (int i = 0; i < SIZE; ++i)
135   Если (math::isNan(mm[i]))
135     Возвращает true
137 Возвращает false
```

<a id="sym-1869740"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Tuple::isInfinite

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Tuple.h, строка 141 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::Tuple::isInfinite() const
```

AST · строки 141–146

```
142 Цикл — for (int i = 0; i < SIZE; ++i)
143   Если (math::isInfinite(mm[i]))
143     Возвращает true
145 Возвращает false
```

<a id="sym-1869741"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Tuple::isFinite

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Tuple.h, строка 149 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::Tuple::isFinite() const
```

AST · строки 149–154

```
150 Цикл — for (int i = 0; i < SIZE; ++i)
151   Если (!math::isFinite(mm[i]))
151     Возвращает false
153 Возвращает true
```

<a id="sym-1869742"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Tuple::isZero

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Tuple.h, строка 157 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::Tuple::isZero() const
```

AST · строки 157–162

```
158 Цикл — for (int i = 0; i < SIZE; ++i)
159   Если (!math::isZero(mm[i]))
159     Возвращает false
161 Возвращает true
```

<a id="sym-1869743"></a>

## openvdb::OPENVDB_VERSION_NAME::math::operator <

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Tuple.h, строка 175 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::operator <(const Tuple<SIZE,T0> & t0,const Tuple<SIZE,T1> & t1)
```

AST · строки 175–181

```
177 Цикл — for (int i = 0; i < SIZE-1; ++i)
178   Если (!isExactlyEqual(t0[i], t1[i]))
178     Возвращает t0[i] < t1[i]
180 Возвращает t0[SIZE-1] < t1[SIZE-1]
```

<a id="sym-1869744"></a>

## openvdb::OPENVDB_VERSION_NAME::math::operator >

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Tuple.h, строка 187 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::operator >(const Tuple<SIZE,T0> & t0,const Tuple<SIZE,T1> & t1)
```

AST · строки 187–193

```
189 Цикл — for (int i = 0; i < SIZE-1; ++i)
190   Если (!isExactlyEqual(t0[i], t1[i]))
190     Возвращает t0[i] > t1[i]
192 Возвращает t0[SIZE-1] > t1[SIZE-1]
```

<a id="sym-1869745"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Abs

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Tuple.h, строка 202 · function

```
Tuple<SIZE,T> openvdb::OPENVDB_VERSION_NAME::math::Abs(const Tuple<SIZE,T> & t)
```

AST · строки 202–207

```
204 Объявляет — Tuple<SIZE, T> result;
205 Цикл — for (int i = 0; i < SIZE; ++i)
205   Записывает в result[i] значение math::Abs(t[i])
206 Возвращает result
```

<a id="sym-1869746"></a>

## openvdb::OPENVDB_VERSION_NAME::math::isNan

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Tuple.h, строка 211 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::isNan(const Tuple<SIZE,T> & t)
```

Возвращает результат t.isNan без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 211–211

```
211 Возвращает t.isNan()
```

<a id="sym-1869747"></a>

## openvdb::OPENVDB_VERSION_NAME::math::isInfinite

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Tuple.h, строка 215 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::isInfinite(const Tuple<SIZE,T> & t)
```

Возвращает результат t.isInfinite без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 215–215

```
215 Возвращает t.isInfinite()
```

<a id="sym-1869748"></a>

## openvdb::OPENVDB_VERSION_NAME::math::isFinite

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Tuple.h, строка 219 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::isFinite(const Tuple<SIZE,T> & t)
```

Возвращает результат t.isFinite без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 219–219

```
219 Возвращает t.isFinite()
```

<a id="sym-1869749"></a>

## openvdb::OPENVDB_VERSION_NAME::math::isZero

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Tuple.h, строка 223 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::isZero(const Tuple<SIZE,T> & t)
```

Возвращает результат t.isZero без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 223–223

```
223 Возвращает t.isZero()
```

<a id="sym-1869750"></a>

## openvdb::OPENVDB_VERSION_NAME::math::operator <<

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Tuple.h, строка 230 · function

```
std::ostream & openvdb::OPENVDB_VERSION_NAME::math::operator <<(std::ostream & ostr,const Tuple<SIZE,T> & classname)
```

Границы Ctags · строки 230–234

```
232 Операция — ostr << classname.str()
233 Возвращает ostr
```

<a id="sym-1869751"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec2::Vec2

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec2.h, строка 32 · prototype

```
openvdb::OPENVDB_VERSION_NAME::math::Vec2::Vec2()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1869752"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec2::Vec2

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec2.h, строка 35 · function

```
openvdb::OPENVDB_VERSION_NAME::math::Vec2::Vec2(T val)
```

AST · строки 35–35

```
35 Записывает в this->mm[0] значение this->mm[1] = val
```

<a id="sym-1869753"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec2::Vec2

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec2.h, строка 38 · function

```
openvdb::OPENVDB_VERSION_NAME::math::Vec2::Vec2(T x,T y)
```

AST · строки 38–42

```
40 Записывает в this->mm[0] значение x
41 Записывает в this->mm[1] значение y
```

<a id="sym-1869754"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec2::Vec2

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec2.h, строка 46 · function

```
openvdb::OPENVDB_VERSION_NAME::math::Vec2::Vec2(Source * a)
```

AST · строки 46–50

```
48 Записывает в this->mm[0] значение static_cast<T>(a[0])
49 Записывает в this->mm[1] значение static_cast<T>(a[1])
```

<a id="sym-1869755"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec2::Vec2

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec2.h, строка 54 · function

```
openvdb::OPENVDB_VERSION_NAME::math::Vec2::Vec2(const Tuple<2,Source> & t)
```

AST · строки 54–58

```
56 Записывает в this->mm[0] значение static_cast<T>(t[0])
57 Записывает в this->mm[1] значение static_cast<T>(t[1])
```

<a id="sym-1869756"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec2::Vec2

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec2.h, строка 64 · function

```
openvdb::OPENVDB_VERSION_NAME::math::Vec2::Vec2(Other val,typename std::enable_if<std::is_arithmetic<Other>::value,Conversion>::type=Conversion{})
```

AST · строки 64–68

```
67 Записывает в this->mm[0] значение this->mm[1] = static_cast<T>(val)
```

<a id="sym-1869757"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec2::x

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec2.h, строка 71 · function

```
T & openvdb::OPENVDB_VERSION_NAME::math::Vec2::x()
```

Возвращает результат индексирования this->mm значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа this->mm.

Границы Ctags · строки 71–71

```
71 Возвращает this->mm[0]
```

<a id="sym-1869758"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec2::y

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec2.h, строка 72 · function

```
T & openvdb::OPENVDB_VERSION_NAME::math::Vec2::y()
```

Возвращает результат индексирования this->mm значением 1. Проверка допустимости индекса внутри оператора [] зависит от типа this->mm.

Границы Ctags · строки 72–72

```
72 Возвращает this->mm[1]
```

<a id="sym-1869759"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec2::x

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec2.h, строка 75 · function

```
T openvdb::OPENVDB_VERSION_NAME::math::Vec2::x() const
```

Возвращает результат индексирования this->mm значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа this->mm.

AST · строки 75–75

```
75 Возвращает this->mm[0]
```

<a id="sym-1869760"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec2::y

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec2.h, строка 76 · function

```
T openvdb::OPENVDB_VERSION_NAME::math::Vec2::y() const
```

Возвращает результат индексирования this->mm значением 1. Проверка допустимости индекса внутри оператора [] зависит от типа this->mm.

AST · строки 76–76

```
76 Возвращает this->mm[1]
```

<a id="sym-1869761"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec2::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec2.h, строка 79 · function

```
T & openvdb::OPENVDB_VERSION_NAME::math::Vec2::operator ()(int i)
```

Возвращает результат индексирования this->mm значением i. Проверка допустимости индекса внутри оператора [] зависит от типа this->mm.

Границы Ctags · строки 79–79

```
79 Возвращает this->mm[i]
```

<a id="sym-1869762"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec2::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec2.h, строка 82 · function

```
T openvdb::OPENVDB_VERSION_NAME::math::Vec2::operator ()(int i) const
```

Возвращает результат индексирования this->mm значением i. Проверка допустимости индекса внутри оператора [] зависит от типа this->mm.

AST · строки 82–82

```
82 Возвращает this->mm[i]
```

<a id="sym-1869763"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec2::asPointer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec2.h, строка 84 · function

```
T * openvdb::OPENVDB_VERSION_NAME::math::Vec2::asPointer()
```

AST · строки 84–84

```
84 Возвращает this->mm
```

<a id="sym-1869764"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec2::asPointer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec2.h, строка 85 · function

```
const T * openvdb::OPENVDB_VERSION_NAME::math::Vec2::asPointer() const
```

AST · строки 85–85

```
85 Возвращает this->mm
```

<a id="sym-1869765"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec2::init

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec2.h, строка 89 · function

```
const Vec2<T> & openvdb::OPENVDB_VERSION_NAME::math::Vec2::init(T x=0,T y=0)
```

Границы Ctags · строки 89–93

```
91 Записывает в this->mm[0] значение x
91 Записывает в this->mm[1] значение y
92 Возвращает *this
```

<a id="sym-1869766"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec2::setZero

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec2.h, строка 96 · function

```
const Vec2<T> & openvdb::OPENVDB_VERSION_NAME::math::Vec2::setZero()
```

Границы Ctags · строки 96–100

```
98 Записывает в this->mm[0] значение 0
98 Записывает в this->mm[1] значение 0
99 Возвращает *this
```

<a id="sym-1869767"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec2::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec2.h, строка 104 · function

```
const Vec2<T> & openvdb::OPENVDB_VERSION_NAME::math::Vec2::operator =(const Vec2<Source> & v)
```

Границы Ctags · строки 104–111

```
107 Записывает в this->mm[0] значение v[0]
108 Записывает в this->mm[1] значение v[1]
110 Возвращает *this
```

<a id="sym-1869768"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec2::operator ==

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec2.h, строка 114 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::Vec2::operator ==(const Vec2<T> & v) const
```

AST · строки 114–117

```
116 Возвращает (isExactlyEqual(this->mm[0], v.mm[0]) && isExactlyEqual(this->mm[1], v.mm[1]))
```

<a id="sym-1869769"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec2::operator !=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec2.h, строка 120 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::Vec2::operator !=(const Vec2<T> & v) const
```

AST · строки 120–120

```
120 Возвращает !(*this==v)
```

<a id="sym-1869770"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec2::eq

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec2.h, строка 123 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::Vec2::eq(const Vec2<T> & v,T eps=static_cast<T> (1.0e-7)) const
```

AST · строки 123–127

```
125 Возвращает isApproxEqual(this->mm[0], v.mm[0], eps) && isApproxEqual(this->mm[1], v.mm[1], eps)
```

<a id="sym-1869771"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec2::operator -

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec2.h, строка 130 · function

```
Vec2<T> openvdb::OPENVDB_VERSION_NAME::math::Vec2::operator -() const
```

AST · строки 130–130

```
130 Возвращает Vec2<T>(-this->mm[0], -this->mm[1])
```

<a id="sym-1869772"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec2::add

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec2.h, строка 135 · function

```
const Vec2<T> & openvdb::OPENVDB_VERSION_NAME::math::Vec2::add(const Vec2<T0> & v1,const Vec2<T1> & v2)
```

Границы Ctags · строки 135–141

```
137 Записывает в this->mm[0] значение v1[0] + v2[0]
138 Записывает в this->mm[1] значение v1[1] + v2[1]
140 Возвращает *this
```

<a id="sym-1869773"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec2::sub

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec2.h, строка 146 · function

```
const Vec2<T> & openvdb::OPENVDB_VERSION_NAME::math::Vec2::sub(const Vec2<T0> & v1,const Vec2<T1> & v2)
```

Границы Ctags · строки 146–152

```
148 Записывает в this->mm[0] значение v1[0] - v2[0]
149 Записывает в this->mm[1] значение v1[1] - v2[1]
151 Возвращает *this
```

<a id="sym-1869774"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec2::scale

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec2.h, строка 157 · function

```
const Vec2<T> & openvdb::OPENVDB_VERSION_NAME::math::Vec2::scale(T0 scalar,const Vec2<T1> & v)
```

Границы Ctags · строки 157–163

```
159 Записывает в this->mm[0] значение scalar * v[0]
160 Записывает в this->mm[1] значение scalar * v[1]
162 Возвращает *this
```

<a id="sym-1869775"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec2::div

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec2.h, строка 166 · function

```
const Vec2<T> & openvdb::OPENVDB_VERSION_NAME::math::Vec2::div(T0 scalar,const Vec2<T1> & v)
```

Границы Ctags · строки 166–172

```
168 Записывает в this->mm[0] значение v[0] / scalar
169 Записывает в this->mm[1] значение v[1] / scalar
171 Возвращает *this
```

<a id="sym-1869776"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec2::dot

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec2.h, строка 175 · function

```
T openvdb::OPENVDB_VERSION_NAME::math::Vec2::dot(const Vec2<T> & v) const
```

AST · строки 175–175

```
175 Возвращает this->mm[0]*v[0] + this->mm[1]*v[1]
```

<a id="sym-1869777"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec2::length

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec2.h, строка 178 · function

```
T openvdb::OPENVDB_VERSION_NAME::math::Vec2::length() const
```

AST · строки 178–181

```
180 Возвращает static_cast<T>(sqrt(double(this->mm[0]*this->mm[0] + this->mm[1]*this->mm[1])))
```

<a id="sym-1869778"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec2::lengthSqr

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec2.h, строка 185 · function

```
T openvdb::OPENVDB_VERSION_NAME::math::Vec2::lengthSqr() const
```

AST · строки 185–185

```
185 Возвращает (this->mm[0]*this->mm[0] + this->mm[1]*this->mm[1])
```

<a id="sym-1869779"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec2::exp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec2.h, строка 189 · function

```
const Vec2<T> & openvdb::OPENVDB_VERSION_NAME::math::Vec2::exp()
```

Границы Ctags · строки 189–194

```
191 Записывает в this->mm[0] значение std::exp(this->mm[0])
192 Записывает в this->mm[1] значение std::exp(this->mm[1])
193 Возвращает *this
```

<a id="sym-1869780"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec2::log

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec2.h, строка 198 · function

```
const Vec2<T> & openvdb::OPENVDB_VERSION_NAME::math::Vec2::log()
```

Границы Ctags · строки 198–203

```
200 Записывает в this->mm[0] значение std::log(this->mm[0])
201 Записывает в this->mm[1] значение std::log(this->mm[1])
202 Возвращает *this
```

<a id="sym-1869781"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec2::sum

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec2.h, строка 206 · function

```
T openvdb::OPENVDB_VERSION_NAME::math::Vec2::sum() const
```

AST · строки 206–209

```
208 Возвращает this->mm[0] + this->mm[1]
```

<a id="sym-1869782"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec2::product

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec2.h, строка 212 · function

```
T openvdb::OPENVDB_VERSION_NAME::math::Vec2::product() const
```

AST · строки 212–215

```
214 Возвращает this->mm[0] * this->mm[1]
```

<a id="sym-1869783"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec2::normalize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec2.h, строка 218 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::Vec2::normalize(T eps=static_cast<T> (1.0e-8))
```

AST · строки 218–226

```
220 Объявляет — T d = length();
221 Если (isApproxEqual(d, T(0), eps))
222   Возвращает false
224 Обновляет *this операцией *= с (T(1) / d)
225 Возвращает true
```

<a id="sym-1869784"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec2::unit

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec2.h, строка 229 · function

```
Vec2<T> openvdb::OPENVDB_VERSION_NAME::math::Vec2::unit(T eps=0) const
```

AST · строки 229–233

```
231 Объявляет — T d;
232 Возвращает unit(eps, d)
```

<a id="sym-1869785"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec2::unit

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec2.h, строка 236 · function

```
Vec2<T> openvdb::OPENVDB_VERSION_NAME::math::Vec2::unit(T eps,T & len) const
```

AST · строки 236–243

```
238 Записывает в len значение length()
239 Если (isApproxEqual(len, T(0), eps))
240   Вызывает OPENVDB_THROW(ArithmeticError, "Normalizing null 2-vector")
242 Возвращает *this / len
```

<a id="sym-1869786"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec2::unitSafe

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec2.h, строка 246 · function

```
Vec2<T> openvdb::OPENVDB_VERSION_NAME::math::Vec2::unitSafe() const
```

AST · строки 246–250

```
248 Объявляет — const T l2 = lengthSqr();
249 Возвращает !isApproxZero(l2) ? *this / static_cast<T>(sqrt(l2)) : Vec2<T>(1,0)
```

<a id="sym-1869787"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec2::operator *=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec2.h, строка 254 · function

```
const Vec2<T> & openvdb::OPENVDB_VERSION_NAME::math::Vec2::operator *=(S scalar)
```

Границы Ctags · строки 254–259

```
256 Обновляет this->mm[0] операцией *= с scalar
257 Обновляет this->mm[1] операцией *= с scalar
258 Возвращает *this
```

<a id="sym-1869788"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec2::operator *=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec2.h, строка 263 · function

```
const Vec2<T> & openvdb::OPENVDB_VERSION_NAME::math::Vec2::operator *=(const Vec2<S> & v1)
```

Границы Ctags · строки 263–268

```
265 Обновляет this->mm[0] операцией *= с v1[0]
266 Обновляет this->mm[1] операцией *= с v1[1]
267 Возвращает *this
```

<a id="sym-1869789"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec2::operator /=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec2.h, строка 272 · function

```
const Vec2<T> & openvdb::OPENVDB_VERSION_NAME::math::Vec2::operator /=(S scalar)
```

Границы Ctags · строки 272–277

```
274 Обновляет this->mm[0] операцией /= с scalar
275 Обновляет this->mm[1] операцией /= с scalar
276 Возвращает *this
```

<a id="sym-1869790"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec2::operator /=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec2.h, строка 281 · function

```
const Vec2<T> & openvdb::OPENVDB_VERSION_NAME::math::Vec2::operator /=(const Vec2<S> & v1)
```

Границы Ctags · строки 281–286

```
283 Обновляет this->mm[0] операцией /= с v1[0]
284 Обновляет this->mm[1] операцией /= с v1[1]
285 Возвращает *this
```

<a id="sym-1869791"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec2::operator +=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec2.h, строка 290 · function

```
const Vec2<T> & openvdb::OPENVDB_VERSION_NAME::math::Vec2::operator +=(S scalar)
```

Границы Ctags · строки 290–295

```
292 Обновляет this->mm[0] операцией += с scalar
293 Обновляет this->mm[1] операцией += с scalar
294 Возвращает *this
```

<a id="sym-1869792"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec2::operator +=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec2.h, строка 299 · function

```
const Vec2<T> & openvdb::OPENVDB_VERSION_NAME::math::Vec2::operator +=(const Vec2<S> & v1)
```

Границы Ctags · строки 299–304

```
301 Обновляет this->mm[0] операцией += с v1[0]
302 Обновляет this->mm[1] операцией += с v1[1]
303 Возвращает *this
```

<a id="sym-1869793"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec2::operator -=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec2.h, строка 308 · function

```
const Vec2<T> & openvdb::OPENVDB_VERSION_NAME::math::Vec2::operator -=(S scalar)
```

Границы Ctags · строки 308–313

```
310 Обновляет this->mm[0] операцией -= с scalar
311 Обновляет this->mm[1] операцией -= с scalar
312 Возвращает *this
```

<a id="sym-1869794"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec2::operator -=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec2.h, строка 317 · function

```
const Vec2<T> & openvdb::OPENVDB_VERSION_NAME::math::Vec2::operator -=(const Vec2<S> & v1)
```

Границы Ctags · строки 317–322

```
319 Обновляет this->mm[0] операцией -= с v1[0]
320 Обновляет this->mm[1] операцией -= с v1[1]
321 Возвращает *this
```

<a id="sym-1869795"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec2::numRows

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec2.h, строка 325 · function

```
unsigned openvdb::OPENVDB_VERSION_NAME::math::Vec2::numRows()
```

AST · строки 325–325

```
325 Возвращает 1
```

<a id="sym-1869796"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec2::numColumns

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec2.h, строка 326 · function

```
unsigned openvdb::OPENVDB_VERSION_NAME::math::Vec2::numColumns()
```

AST · строки 326–326

```
326 Возвращает 2
```

<a id="sym-1869797"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec2::numElements

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec2.h, строка 327 · function

```
unsigned openvdb::OPENVDB_VERSION_NAME::math::Vec2::numElements()
```

AST · строки 327–327

```
327 Возвращает 2
```

<a id="sym-1869798"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec2::component

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec2.h, строка 331 · function

```
T openvdb::OPENVDB_VERSION_NAME::math::Vec2::component(const Vec2<T> & onto,T eps=static_cast<T> (1.0e-8)) const
```

AST · строки 331–337

```
333 Объявляет — T l = onto.length();
334 Если (isApproxEqual(l, T(0), eps))
334   Возвращает 0
336 Возвращает dot(onto)*(T(1)/l)
```

<a id="sym-1869799"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec2::projection

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec2.h, строка 341 · function

```
Vec2<T> openvdb::OPENVDB_VERSION_NAME::math::Vec2::projection(const Vec2<T> & onto,T eps=static_cast<T> (1.0e-8)) const
```

AST · строки 341–347

```
343 Объявляет — T l = onto.lengthSqr();
344 Если (isApproxEqual(l, T(0), eps))
344   Возвращает Vec2::zero()
346 Возвращает onto*(dot(onto)*(T(1)/l))
```

<a id="sym-1869800"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec2::getArbPerpendicular

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec2.h, строка 352 · function

```
Vec2<T> openvdb::OPENVDB_VERSION_NAME::math::Vec2::getArbPerpendicular() const
```

AST · строки 352–352

```
352 Возвращает Vec2<T>(-this->mm[1], this->mm[0])
```

<a id="sym-1869801"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec2::zero

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec2.h, строка 355 · function

```
Vec2<T> openvdb::OPENVDB_VERSION_NAME::math::Vec2::zero()
```

AST · строки 355–355

```
355 Возвращает Vec2<T>(0, 0)
```

<a id="sym-1869802"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec2::ones

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec2.h, строка 356 · function

```
Vec2<T> openvdb::OPENVDB_VERSION_NAME::math::Vec2::ones()
```

AST · строки 356–356

```
356 Возвращает Vec2<T>(1, 1)
```

<a id="sym-1869803"></a>

## openvdb::OPENVDB_VERSION_NAME::math::operator *

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec2.h, строка 361 · function

```
Vec2<typename promote<S,T>::type> openvdb::OPENVDB_VERSION_NAME::math::operator *(S scalar,const Vec2<T> & v)
```

AST · строки 361–364

```
363 Возвращает v * scalar
```

<a id="sym-1869804"></a>

## openvdb::OPENVDB_VERSION_NAME::math::operator *

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec2.h, строка 368 · function

```
Vec2<typename promote<S,T>::type> openvdb::OPENVDB_VERSION_NAME::math::operator *(const Vec2<T> & v,S scalar)
```

AST · строки 368–373

```
370 Объявляет — Vec2<typename promote<S, T>::type> result(v);
371 Обновляет result операцией *= с scalar
372 Возвращает result
```

<a id="sym-1869805"></a>

## openvdb::OPENVDB_VERSION_NAME::math::operator *

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec2.h, строка 377 · function

```
Vec2<typename promote<T0,T1>::type> openvdb::OPENVDB_VERSION_NAME::math::operator *(const Vec2<T0> & v0,const Vec2<T1> & v1)
```

AST · строки 377–381

```
379 Объявляет — Vec2<typename promote<T0, T1>::type> result(v0[0] * v1[0], v0[1] * v1[1]);
380 Возвращает result
```

<a id="sym-1869806"></a>

## openvdb::OPENVDB_VERSION_NAME::math::operator /

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec2.h, строка 385 · function

```
Vec2<typename promote<S,T>::type> openvdb::OPENVDB_VERSION_NAME::math::operator /(S scalar,const Vec2<T> & v)
```

AST · строки 385–388

```
387 Возвращает Vec2<typename promote<S, T>::type>(scalar/v[0], scalar/v[1])
```

<a id="sym-1869807"></a>

## openvdb::OPENVDB_VERSION_NAME::math::operator /

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec2.h, строка 392 · function

```
Vec2<typename promote<S,T>::type> openvdb::OPENVDB_VERSION_NAME::math::operator /(const Vec2<T> & v,S scalar)
```

AST · строки 392–397

```
394 Объявляет — Vec2<typename promote<S, T>::type> result(v);
395 Обновляет result операцией /= с scalar
396 Возвращает result
```

<a id="sym-1869808"></a>

## openvdb::OPENVDB_VERSION_NAME::math::operator /

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec2.h, строка 401 · function

```
Vec2<typename promote<T0,T1>::type> openvdb::OPENVDB_VERSION_NAME::math::operator /(const Vec2<T0> & v0,const Vec2<T1> & v1)
```

AST · строки 401–405

```
403 Объявляет — Vec2<typename promote<T0, T1>::type> result(v0[0] / v1[0], v0[1] / v1[1]);
404 Возвращает result
```

<a id="sym-1869809"></a>

## openvdb::OPENVDB_VERSION_NAME::math::operator +

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec2.h, строка 409 · function

```
Vec2<typename promote<T0,T1>::type> openvdb::OPENVDB_VERSION_NAME::math::operator +(const Vec2<T0> & v0,const Vec2<T1> & v1)
```

AST · строки 409–414

```
411 Объявляет — Vec2<typename promote<T0, T1>::type> result(v0);
412 Обновляет result операцией += с v1
413 Возвращает result
```

<a id="sym-1869810"></a>

## openvdb::OPENVDB_VERSION_NAME::math::operator +

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec2.h, строка 418 · function

```
Vec2<typename promote<S,T>::type> openvdb::OPENVDB_VERSION_NAME::math::operator +(const Vec2<T> & v,S scalar)
```

AST · строки 418–423

```
420 Объявляет — Vec2<typename promote<S, T>::type> result(v);
421 Обновляет result операцией += с scalar
422 Возвращает result
```

<a id="sym-1869811"></a>

## openvdb::OPENVDB_VERSION_NAME::math::operator -

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec2.h, строка 427 · function

```
Vec2<typename promote<T0,T1>::type> openvdb::OPENVDB_VERSION_NAME::math::operator -(const Vec2<T0> & v0,const Vec2<T1> & v1)
```

AST · строки 427–432

```
429 Объявляет — Vec2<typename promote<T0, T1>::type> result(v0);
430 Обновляет result операцией -= с v1
431 Возвращает result
```

<a id="sym-1869812"></a>

## openvdb::OPENVDB_VERSION_NAME::math::operator -

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec2.h, строка 436 · function

```
Vec2<typename promote<S,T>::type> openvdb::OPENVDB_VERSION_NAME::math::operator -(const Vec2<T> & v,S scalar)
```

AST · строки 436–441

```
438 Объявляет — Vec2<typename promote<S, T>::type> result(v);
439 Обновляет result операцией -= с scalar
440 Возвращает result
```

<a id="sym-1869813"></a>

## openvdb::OPENVDB_VERSION_NAME::math::angle

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec2.h, строка 446 · function

```
T openvdb::OPENVDB_VERSION_NAME::math::angle(const Vec2<T> & v1,const Vec2<T> & v2)
```

AST · строки 446–450

```
448 Объявляет — T c = v1.dot(v2);
449 Возвращает acos(c)
```

<a id="sym-1869814"></a>

## openvdb::OPENVDB_VERSION_NAME::math::isApproxEqual

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec2.h, строка 454 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::isApproxEqual(const Vec2<T> & a,const Vec2<T> & b)
```

Возвращает результат a.eq с аргументами b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 454–457

```
456 Возвращает a.eq(b)
```

<a id="sym-1869815"></a>

## openvdb::OPENVDB_VERSION_NAME::math::isApproxEqual

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec2.h, строка 460 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::isApproxEqual(const Vec2<T> & a,const Vec2<T> & b,const Vec2<T> & eps)
```

AST · строки 460–464

```
462 Возвращает isApproxEqual(a.x(), b.x(), eps.x()) && isApproxEqual(a.y(), b.y(), eps.y())
```

<a id="sym-1869816"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Abs

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec2.h, строка 468 · function

```
Vec2<T> openvdb::OPENVDB_VERSION_NAME::math::Abs(const Vec2<T> & v)
```

AST · строки 468–471

```
470 Возвращает Vec2<T>(Abs(v[0]), Abs(v[1]))
```

<a id="sym-1869817"></a>

## openvdb::OPENVDB_VERSION_NAME::math::orthonormalize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec2.h, строка 476 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::orthonormalize(Vec2<T> & v1,Vec2<T> & v2)
```

AST · строки 476–494

```
488 Вызывает v1.normalize()
491 Объявляет — T d0 = v1.dot(v2);
492 Обновляет v2 операцией -= с v1*d0
493 Вызывает v2.normalize()
```

<a id="sym-1869818"></a>

## openvdb::OPENVDB_VERSION_NAME::math::minComponent

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec2.h, строка 504 · function

```
Vec2<T> openvdb::OPENVDB_VERSION_NAME::math::minComponent(const Vec2<T> & v1,const Vec2<T> & v2)
```

AST · строки 504–509

```
506 Возвращает Vec2<T>( std::min(v1.x(), v2.x()), std::min(v1.y(), v2.y()))
```

<a id="sym-1869819"></a>

## openvdb::OPENVDB_VERSION_NAME::math::maxComponent

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec2.h, строка 513 · function

```
Vec2<T> openvdb::OPENVDB_VERSION_NAME::math::maxComponent(const Vec2<T> & v1,const Vec2<T> & v2)
```

AST · строки 513–518

```
515 Возвращает Vec2<T>( std::max(v1.x(), v2.x()), std::max(v1.y(), v2.y()))
```

<a id="sym-1869820"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Exp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec2.h, строка 523 · function

```
Vec2<T> openvdb::OPENVDB_VERSION_NAME::math::Exp(Vec2<T> v)
```

Возвращает результат v.exp без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 523–523

```
523 Возвращает v.exp()
```

<a id="sym-1869821"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Log

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec2.h, строка 528 · function

```
Vec2<T> openvdb::OPENVDB_VERSION_NAME::math::Log(Vec2<T> v)
```

Возвращает результат v.log без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 528–528

```
528 Возвращает v.log()
```

<a id="sym-1869822"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec3::Vec3

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec3.h, строка 33 · prototype

```
openvdb::OPENVDB_VERSION_NAME::math::Vec3::Vec3()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1869823"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec3::Vec3

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec3.h, строка 36 · function

```
openvdb::OPENVDB_VERSION_NAME::math::Vec3::Vec3(T val)
```

AST · строки 36–36

```
36 Записывает в this->mm[0] значение this->mm[1] = this->mm[2] = val
```

<a id="sym-1869824"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec3::Vec3

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec3.h, строка 39 · function

```
openvdb::OPENVDB_VERSION_NAME::math::Vec3::Vec3(T x,T y,T z)
```

AST · строки 39–44

```
41 Записывает в this->mm[0] значение x
42 Записывает в this->mm[1] значение y
43 Записывает в this->mm[2] значение z
```

<a id="sym-1869825"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec3::Vec3

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec3.h, строка 48 · function

```
openvdb::OPENVDB_VERSION_NAME::math::Vec3::Vec3(Source * a)
```

AST · строки 48–53

```
50 Записывает в this->mm[0] значение static_cast<T>(a[0])
51 Записывает в this->mm[1] значение static_cast<T>(a[1])
52 Записывает в this->mm[2] значение static_cast<T>(a[2])
```

<a id="sym-1869826"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec3::Vec3

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec3.h, строка 58 · function

```
openvdb::OPENVDB_VERSION_NAME::math::Vec3::Vec3(const Tuple<3,Source> & v)
```

AST · строки 58–63

```
60 Записывает в this->mm[0] значение static_cast<T>(v[0])
61 Записывает в this->mm[1] значение static_cast<T>(v[1])
62 Записывает в this->mm[2] значение static_cast<T>(v[2])
```

<a id="sym-1869827"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec3::Vec3

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec3.h, строка 69 · function

```
openvdb::OPENVDB_VERSION_NAME::math::Vec3::Vec3(Other val,typename std::enable_if<std::is_arithmetic<Other>::value,Conversion>::type=Conversion{})
```

AST · строки 69–73

```
72 Записывает в this->mm[0] значение this->mm[1] = this->mm[2] = static_cast<T>(val)
```

<a id="sym-1869828"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec3::Vec3

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec3.h, строка 78 · function

```
openvdb::OPENVDB_VERSION_NAME::math::Vec3::Vec3(const Vec3<Other> & v)
```

AST · строки 78–83

```
80 Записывает в this->mm[0] значение static_cast<T>(v[0])
81 Записывает в this->mm[1] значение static_cast<T>(v[1])
82 Записывает в this->mm[2] значение static_cast<T>(v[2])
```

<a id="sym-1869829"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec3::x

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec3.h, строка 86 · function

```
T & openvdb::OPENVDB_VERSION_NAME::math::Vec3::x()
```

Возвращает результат индексирования this->mm значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа this->mm.

Границы Ctags · строки 86–86

```
86 Возвращает this->mm[0]
```

<a id="sym-1869830"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec3::y

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec3.h, строка 87 · function

```
T & openvdb::OPENVDB_VERSION_NAME::math::Vec3::y()
```

Возвращает результат индексирования this->mm значением 1. Проверка допустимости индекса внутри оператора [] зависит от типа this->mm.

Границы Ctags · строки 87–87

```
87 Возвращает this->mm[1]
```

<a id="sym-1869831"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec3::z

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec3.h, строка 88 · function

```
T & openvdb::OPENVDB_VERSION_NAME::math::Vec3::z()
```

Возвращает результат индексирования this->mm значением 2. Проверка допустимости индекса внутри оператора [] зависит от типа this->mm.

Границы Ctags · строки 88–88

```
88 Возвращает this->mm[2]
```

<a id="sym-1869832"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec3::x

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec3.h, строка 91 · function

```
T openvdb::OPENVDB_VERSION_NAME::math::Vec3::x() const
```

Возвращает результат индексирования this->mm значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа this->mm.

AST · строки 91–91

```
91 Возвращает this->mm[0]
```

<a id="sym-1869833"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec3::y

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec3.h, строка 92 · function

```
T openvdb::OPENVDB_VERSION_NAME::math::Vec3::y() const
```

Возвращает результат индексирования this->mm значением 1. Проверка допустимости индекса внутри оператора [] зависит от типа this->mm.

AST · строки 92–92

```
92 Возвращает this->mm[1]
```

<a id="sym-1869834"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec3::z

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec3.h, строка 93 · function

```
T openvdb::OPENVDB_VERSION_NAME::math::Vec3::z() const
```

Возвращает результат индексирования this->mm значением 2. Проверка допустимости индекса внутри оператора [] зависит от типа this->mm.

AST · строки 93–93

```
93 Возвращает this->mm[2]
```

<a id="sym-1869835"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec3::asPointer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec3.h, строка 95 · function

```
T * openvdb::OPENVDB_VERSION_NAME::math::Vec3::asPointer()
```

AST · строки 95–95

```
95 Возвращает this->mm
```

<a id="sym-1869836"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec3::asPointer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec3.h, строка 96 · function

```
const T * openvdb::OPENVDB_VERSION_NAME::math::Vec3::asPointer() const
```

AST · строки 96–96

```
96 Возвращает this->mm
```

<a id="sym-1869837"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec3::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec3.h, строка 99 · function

```
T & openvdb::OPENVDB_VERSION_NAME::math::Vec3::operator ()(int i)
```

Возвращает результат индексирования this->mm значением i. Проверка допустимости индекса внутри оператора [] зависит от типа this->mm.

Границы Ctags · строки 99–99

```
99 Возвращает this->mm[i]
```

<a id="sym-1869838"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec3::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec3.h, строка 102 · function

```
T openvdb::OPENVDB_VERSION_NAME::math::Vec3::operator ()(int i) const
```

Возвращает результат индексирования this->mm значением i. Проверка допустимости индекса внутри оператора [] зависит от типа this->mm.

AST · строки 102–102

```
102 Возвращает this->mm[i]
```

<a id="sym-1869839"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec3::init

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec3.h, строка 106 · function

```
const Vec3<T> & openvdb::OPENVDB_VERSION_NAME::math::Vec3::init(T x=0,T y=0,T z=0)
```

Границы Ctags · строки 106–110

```
108 Записывает в this->mm[0] значение x
108 Записывает в this->mm[1] значение y
108 Записывает в this->mm[2] значение z
109 Возвращает *this
```

<a id="sym-1869840"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec3::setZero

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec3.h, строка 114 · function

```
const Vec3<T> & openvdb::OPENVDB_VERSION_NAME::math::Vec3::setZero()
```

Границы Ctags · строки 114–118

```
116 Записывает в this->mm[0] значение 0
116 Записывает в this->mm[1] значение 0
116 Записывает в this->mm[2] значение 0
117 Возвращает *this
```

<a id="sym-1869841"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec3::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec3.h, строка 123 · function

```
const Vec3<T> & openvdb::OPENVDB_VERSION_NAME::math::Vec3::operator =(const Vec3<Source> & v)
```

Границы Ctags · строки 123–131

```
126 Записывает в this->mm[0] значение v[0]
127 Записывает в this->mm[1] значение v[1]
128 Записывает в this->mm[2] значение v[2]
130 Возвращает *this
```

<a id="sym-1869842"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec3::eq

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec3.h, строка 134 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::Vec3::eq(const Vec3<T> & v,T eps=static_cast<T> (1.0e-7)) const
```

AST · строки 134–139

```
136 Возвращает isRelOrApproxEqual(this->mm[0], v.mm[0], eps, eps) && isRelOrApproxEqual(this->mm[1], v.mm[1], eps, eps) && isRelOrApproxEqual(this->mm[2], v.mm[2], eps, eps)
```

<a id="sym-1869843"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec3::operator -

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec3.h, строка 143 · function

```
Vec3<T> openvdb::OPENVDB_VERSION_NAME::math::Vec3::operator -() const
```

AST · строки 143–143

```
143 Возвращает Vec3<T>(-this->mm[0], -this->mm[1], -this->mm[2])
```

<a id="sym-1869844"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec3::add

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec3.h, строка 148 · function

```
const Vec3<T> & openvdb::OPENVDB_VERSION_NAME::math::Vec3::add(const Vec3<T0> & v1,const Vec3<T1> & v2)
```

Границы Ctags · строки 148–155

```
150 Записывает в this->mm[0] значение v1[0] + v2[0]
151 Записывает в this->mm[1] значение v1[1] + v2[1]
152 Записывает в this->mm[2] значение v1[2] + v2[2]
154 Возвращает *this
```

<a id="sym-1869845"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec3::sub

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec3.h, строка 160 · function

```
const Vec3<T> & openvdb::OPENVDB_VERSION_NAME::math::Vec3::sub(const Vec3<T0> & v1,const Vec3<T1> & v2)
```

Границы Ctags · строки 160–167

```
162 Записывает в this->mm[0] значение v1[0] - v2[0]
163 Записывает в this->mm[1] значение v1[1] - v2[1]
164 Записывает в this->mm[2] значение v1[2] - v2[2]
166 Возвращает *this
```

<a id="sym-1869846"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec3::scale

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec3.h, строка 172 · function

```
const Vec3<T> & openvdb::OPENVDB_VERSION_NAME::math::Vec3::scale(T0 scale,const Vec3<T1> & v)
```

Границы Ctags · строки 172–179

```
174 Записывает в this->mm[0] значение scale * v[0]
175 Записывает в this->mm[1] значение scale * v[1]
176 Записывает в this->mm[2] значение scale * v[2]
178 Возвращает *this
```

<a id="sym-1869847"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec3::div

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec3.h, строка 182 · function

```
const Vec3<T> & openvdb::OPENVDB_VERSION_NAME::math::Vec3::div(T0 scale,const Vec3<T1> & v)
```

Границы Ctags · строки 182–189

```
184 Записывает в this->mm[0] значение v[0] / scale
185 Записывает в this->mm[1] значение v[1] / scale
186 Записывает в this->mm[2] значение v[2] / scale
188 Возвращает *this
```

<a id="sym-1869848"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec3::dot

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec3.h, строка 192 · function

```
T openvdb::OPENVDB_VERSION_NAME::math::Vec3::dot(const Vec3<T> & v) const
```

AST · строки 192–198

```
194 Возвращает this->mm[0]*v.mm[0] + this->mm[1]*v.mm[1] + this->mm[2]*v.mm[2]
```

<a id="sym-1869849"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec3::length

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec3.h, строка 201 · function

```
T openvdb::OPENVDB_VERSION_NAME::math::Vec3::length() const
```

AST · строки 201–207

```
203 Возвращает static_cast<T>(sqrt(double( this->mm[0]*this->mm[0] + this->mm[1]*this->mm[1] + this->mm[2]*this->mm[2])))
```

<a id="sym-1869850"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec3::lengthSqr

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec3.h, строка 212 · function

```
T openvdb::OPENVDB_VERSION_NAME::math::Vec3::lengthSqr() const
```

AST · строки 212–218

```
214 Возвращает this->mm[0]*this->mm[0] + this->mm[1]*this->mm[1] + this->mm[2]*this->mm[2]
```

<a id="sym-1869851"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec3::cross

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec3.h, строка 221 · function

```
Vec3<T> openvdb::OPENVDB_VERSION_NAME::math::Vec3::cross(const Vec3<T> & v) const
```

AST · строки 221–226

```
223 Возвращает Vec3<T>(this->mm[1]*v.mm[2] - this->mm[2]*v.mm[1], this->mm[2]*v.mm[0] - this->mm[0]*v.mm[2], this->mm[0]*v.mm[1] - this->mm[1]*v.mm[0])
```

<a id="sym-1869852"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec3::cross

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec3.h, строка 230 · function

```
const Vec3<T> & openvdb::OPENVDB_VERSION_NAME::math::Vec3::cross(const Vec3<T> & v1,const Vec3<T> & v2)
```

Границы Ctags · строки 230–238

```
232 Вызывает OPENVDB_ASSERT(this!=&v1)
233 Вызывает OPENVDB_ASSERT(this!=&v2)
234 Записывает в this->mm[0] значение v1.mm[1]*v2.mm[2] - v1.mm[2]*v2.mm[1]
235 Записывает в this->mm[1] значение v1.mm[2]*v2.mm[0] - v1.mm[0]*v2.mm[2]
236 Записывает в this->mm[2] значение v1.mm[0]*v2.mm[1] - v1.mm[1]*v2.mm[0]
237 Возвращает *this
```

<a id="sym-1869853"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec3::operator *=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec3.h, строка 242 · function

```
const Vec3<T> & openvdb::OPENVDB_VERSION_NAME::math::Vec3::operator *=(S scalar)
```

Границы Ctags с фрагментами · строки 242–253

```
244 Объявляет — OPENVDB_NO_TYPE_CONVERSION_WARNING_BEGIN const auto value0 = this->mm[0] * scalar;
246 Объявляет — const auto value1 = this->mm[1] * scalar;
247 Объявляет — const auto value2 = this->mm[2] * scalar;
248 Объявляет — OPENVDB_NO_TYPE_CONVERSION_WARNING_END this->mm[0] = static_cast<T>(value0);
250 Записывает в this->mm[1] значение static_cast<T>(value1)
251 Записывает в this->mm[2] значение static_cast<T>(value2)
252 Возвращает *this
```

<a id="sym-1869854"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec3::operator *=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec3.h, строка 257 · function

```
const Vec3<T> & openvdb::OPENVDB_VERSION_NAME::math::Vec3::operator *=(const Vec3<S> & v1)
```

Границы Ctags · строки 257–263

```
259 Обновляет this->mm[0] операцией *= с v1[0]
260 Обновляет this->mm[1] операцией *= с v1[1]
261 Обновляет this->mm[2] операцией *= с v1[2]
262 Возвращает *this
```

<a id="sym-1869855"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec3::operator /=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec3.h, строка 267 · function

```
const Vec3<T> & openvdb::OPENVDB_VERSION_NAME::math::Vec3::operator /=(S scalar)
```

Границы Ctags · строки 267–273

```
269 Обновляет this->mm[0] операцией /= с scalar
270 Обновляет this->mm[1] операцией /= с scalar
271 Обновляет this->mm[2] операцией /= с scalar
272 Возвращает *this
```

<a id="sym-1869856"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec3::operator /=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec3.h, строка 277 · function

```
const Vec3<T> & openvdb::OPENVDB_VERSION_NAME::math::Vec3::operator /=(const Vec3<S> & v1)
```

Границы Ctags · строки 277–283

```
279 Обновляет this->mm[0] операцией /= с v1[0]
280 Обновляет this->mm[1] операцией /= с v1[1]
281 Обновляет this->mm[2] операцией /= с v1[2]
282 Возвращает *this
```

<a id="sym-1869857"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec3::operator +=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec3.h, строка 287 · function

```
const Vec3<T> & openvdb::OPENVDB_VERSION_NAME::math::Vec3::operator +=(S scalar)
```

Границы Ctags с фрагментами · строки 287–298

```
289 Объявляет — OPENVDB_NO_TYPE_CONVERSION_WARNING_BEGIN const auto value0 = this->mm[0] + scalar;
291 Объявляет — const auto value1 = this->mm[1] + scalar;
292 Объявляет — const auto value2 = this->mm[2] + scalar;
293 Объявляет — OPENVDB_NO_TYPE_CONVERSION_WARNING_END this->mm[0] = static_cast<T>(value0);
295 Записывает в this->mm[1] значение static_cast<T>(value1)
296 Записывает в this->mm[2] значение static_cast<T>(value2)
297 Возвращает *this
```

<a id="sym-1869858"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec3::operator +=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec3.h, строка 302 · function

```
const Vec3<T> & openvdb::OPENVDB_VERSION_NAME::math::Vec3::operator +=(const Vec3<S> & v1)
```

Границы Ctags · строки 302–308

```
304 Обновляет this->mm[0] операцией += с v1[0]
305 Обновляет this->mm[1] операцией += с v1[1]
306 Обновляет this->mm[2] операцией += с v1[2]
307 Возвращает *this
```

<a id="sym-1869859"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec3::operator -=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec3.h, строка 312 · function

```
const Vec3<T> & openvdb::OPENVDB_VERSION_NAME::math::Vec3::operator -=(S scalar)
```

Границы Ctags · строки 312–318

```
314 Обновляет this->mm[0] операцией -= с scalar
315 Обновляет this->mm[1] операцией -= с scalar
316 Обновляет this->mm[2] операцией -= с scalar
317 Возвращает *this
```

<a id="sym-1869860"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec3::operator -=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec3.h, строка 322 · function

```
const Vec3<T> & openvdb::OPENVDB_VERSION_NAME::math::Vec3::operator -=(const Vec3<S> & v1)
```

Границы Ctags · строки 322–328

```
324 Обновляет this->mm[0] операцией -= с v1[0]
325 Обновляет this->mm[1] операцией -= с v1[1]
326 Обновляет this->mm[2] операцией -= с v1[2]
327 Возвращает *this
```

<a id="sym-1869861"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec3::exp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec3.h, строка 332 · function

```
const Vec3<T> & openvdb::OPENVDB_VERSION_NAME::math::Vec3::exp()
```

Границы Ctags · строки 332–338

```
334 Записывает в this->mm[0] значение std::exp(this->mm[0])
335 Записывает в this->mm[1] значение std::exp(this->mm[1])
336 Записывает в this->mm[2] значение std::exp(this->mm[2])
337 Возвращает *this
```

<a id="sym-1869862"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec3::log

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec3.h, строка 342 · function

```
const Vec3<T> & openvdb::OPENVDB_VERSION_NAME::math::Vec3::log()
```

Границы Ctags · строки 342–348

```
344 Записывает в this->mm[0] значение std::log(this->mm[0])
345 Записывает в this->mm[1] значение std::log(this->mm[1])
346 Записывает в this->mm[2] значение std::log(this->mm[2])
347 Возвращает *this
```

<a id="sym-1869863"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec3::sum

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec3.h, строка 351 · function

```
T openvdb::OPENVDB_VERSION_NAME::math::Vec3::sum() const
```

AST · строки 351–354

```
353 Возвращает this->mm[0] + this->mm[1] + this->mm[2]
```

<a id="sym-1869864"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec3::product

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec3.h, строка 357 · function

```
T openvdb::OPENVDB_VERSION_NAME::math::Vec3::product() const
```

AST · строки 357–360

```
359 Возвращает this->mm[0] * this->mm[1] * this->mm[2]
```

<a id="sym-1869865"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec3::normalize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec3.h, строка 363 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::Vec3::normalize(T eps=T (1.0e-7))
```

AST · строки 363–371

```
365 Объявляет — T d = length();
366 Если (isApproxEqual(d, T(0), eps))
367   Возвращает false
369 Обновляет *this операцией *= с (T(1) / d)
370 Возвращает true
```

<a id="sym-1869866"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec3::unit

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec3.h, строка 375 · function

```
Vec3<T> openvdb::OPENVDB_VERSION_NAME::math::Vec3::unit(T eps=0) const
```

AST · строки 375–379

```
377 Объявляет — T d;
378 Возвращает unit(eps, d)
```

<a id="sym-1869867"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec3::unit

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec3.h, строка 382 · function

```
Vec3<T> openvdb::OPENVDB_VERSION_NAME::math::Vec3::unit(T eps,T & len) const
```

AST · строки 382–389

```
384 Записывает в len значение length()
385 Если (isApproxEqual(len, T(0), eps))
386   Вызывает OPENVDB_THROW(ArithmeticError, "Normalizing null 3-vector")
388 Возвращает *this / len
```

<a id="sym-1869868"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec3::unitSafe

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec3.h, строка 392 · function

```
Vec3<T> openvdb::OPENVDB_VERSION_NAME::math::Vec3::unitSafe() const
```

AST · строки 392–396

```
394 Объявляет — const T l2 = lengthSqr();
395 Возвращает !isApproxZero(l2) ? *this / static_cast<T>(sqrt(l2)) : Vec3<T>(1, 0 ,0)
```

<a id="sym-1869869"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec3::numRows

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec3.h, строка 399 · function

```
unsigned openvdb::OPENVDB_VERSION_NAME::math::Vec3::numRows()
```

AST · строки 399–399

```
399 Возвращает 1
```

<a id="sym-1869870"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec3::numColumns

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec3.h, строка 400 · function

```
unsigned openvdb::OPENVDB_VERSION_NAME::math::Vec3::numColumns()
```

AST · строки 400–400

```
400 Возвращает 3
```

<a id="sym-1869871"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec3::numElements

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec3.h, строка 401 · function

```
unsigned openvdb::OPENVDB_VERSION_NAME::math::Vec3::numElements()
```

AST · строки 401–401

```
401 Возвращает 3
```

<a id="sym-1869872"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec3::component

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec3.h, строка 405 · function

```
T openvdb::OPENVDB_VERSION_NAME::math::Vec3::component(const Vec3<T> & onto,T eps=static_cast<T> (1.0e-7)) const
```

AST · строки 405–411

```
407 Объявляет — T l = onto.length();
408 Если (isApproxEqual(l, T(0), eps))
408   Возвращает 0
410 Возвращает dot(onto)*(T(1)/l)
```

<a id="sym-1869873"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec3::projection

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec3.h, строка 415 · function

```
Vec3<T> openvdb::OPENVDB_VERSION_NAME::math::Vec3::projection(const Vec3<T> & onto,T eps=static_cast<T> (1.0e-7)) const
```

AST · строки 415–421

```
417 Объявляет — T l = onto.lengthSqr();
418 Если (isApproxEqual(l, T(0), eps))
418   Возвращает Vec3::zero()
420 Возвращает onto*(dot(onto)*(T(1)/l))
```

<a id="sym-1869874"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec3::getArbPerpendicular

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec3.h, строка 426 · function

```
Vec3<T> openvdb::OPENVDB_VERSION_NAME::math::Vec3::getArbPerpendicular() const
```

AST · строки 426–448

```
428 Объявляет — Vec3<T> u;
429 Объявляет — T l;
431 Если ( fabs(this->mm[0]) >= fabs(this->mm[1]) )
433   Записывает в l значение this->mm[0]*this->mm[0] + this->mm[2]*this->mm[2]
434   Записывает в l значение static_cast<T>(T(1)/sqrt(double(l)))
435   Записывает в u.mm[0] значение -this->mm[2]*l
436   Записывает в u.mm[1] значение T(0)
437   Записывает в u.mm[2] значение +this->mm[0]*l
438 Иначе
440   Записывает в l значение this->mm[1]*this->mm[1] + this->mm[2]*this->mm[2]
441   Записывает в l значение static_cast<T>(T(1)/sqrt(double(l)))
442   Записывает в u.mm[0] значение T(0)
443   Записывает в u.mm[1] значение +this->mm[2]*l
444   Записывает в u.mm[2] значение -this->mm[1]*l
447 Возвращает u
```

<a id="sym-1869875"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec3::sorted

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec3.h, строка 451 · function

```
Vec3<T> openvdb::OPENVDB_VERSION_NAME::math::Vec3::sorted() const
```

AST · строки 451–458

```
453 Объявляет — Vec3<T> r(*this);
454 Если ( r.mm[0] > r.mm[1] )
454   Вызывает std::swap(r.mm[0], r.mm[1])
455 Если ( r.mm[1] > r.mm[2] )
455   Вызывает std::swap(r.mm[1], r.mm[2])
456 Если ( r.mm[0] > r.mm[1] )
456   Вызывает std::swap(r.mm[0], r.mm[1])
457 Возвращает r
```

<a id="sym-1869876"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec3::reversed

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec3.h, строка 461 · function

```
Vec3<T> openvdb::OPENVDB_VERSION_NAME::math::Vec3::reversed() const
```

AST · строки 461–464

```
463 Возвращает Vec3<T>(this->mm[2], this->mm[1], this->mm[0])
```

<a id="sym-1869877"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec3::zero

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec3.h, строка 467 · function

```
Vec3<T> openvdb::OPENVDB_VERSION_NAME::math::Vec3::zero()
```

AST · строки 467–467

```
467 Возвращает Vec3<T>(0, 0, 0)
```

<a id="sym-1869878"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec3::ones

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec3.h, строка 468 · function

```
Vec3<T> openvdb::OPENVDB_VERSION_NAME::math::Vec3::ones()
```

AST · строки 468–468

```
468 Возвращает Vec3<T>(1, 1, 1)
```

<a id="sym-1869879"></a>

## openvdb::OPENVDB_VERSION_NAME::math::operator ==

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec3.h, строка 474 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::operator ==(const Vec3<T0> & v0,const Vec3<T1> & v1)
```

AST · строки 474–478

```
476 Возвращает isExactlyEqual(v0[0], v1[0]) && isExactlyEqual(v0[1], v1[1]) && isExactlyEqual(v0[2], v1[2])
```

<a id="sym-1869880"></a>

## openvdb::OPENVDB_VERSION_NAME::math::operator !=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec3.h, строка 482 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::operator !=(const Vec3<T0> & v0,const Vec3<T1> & v1)
```

AST · строки 482–482

```
482 Возвращает !(v0==v1)
```

<a id="sym-1869881"></a>

## openvdb::OPENVDB_VERSION_NAME::math::operator *

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec3.h, строка 486 · function

```
Vec3<typename promote<S,T>::type> openvdb::OPENVDB_VERSION_NAME::math::operator *(S scalar,const Vec3<T> & v)
```

AST · строки 486–486

```
486 Возвращает v*scalar
```

<a id="sym-1869882"></a>

## openvdb::OPENVDB_VERSION_NAME::math::operator *

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec3.h, строка 490 · function

```
Vec3<typename promote<S,T>::type> openvdb::OPENVDB_VERSION_NAME::math::operator *(const Vec3<T> & v,S scalar)
```

AST · строки 490–495

```
492 Объявляет — Vec3<typename promote<S, T>::type> result(v);
493 Обновляет result операцией *= с scalar
494 Возвращает result
```

<a id="sym-1869883"></a>

## openvdb::OPENVDB_VERSION_NAME::math::operator *

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec3.h, строка 499 · function

```
Vec3<typename promote<T0,T1>::type> openvdb::OPENVDB_VERSION_NAME::math::operator *(const Vec3<T0> & v0,const Vec3<T1> & v1)
```

AST · строки 499–503

```
501 Объявляет — Vec3<typename promote<T0, T1>::type> result(v0[0] * v1[0], v0[1] * v1[1], v0[2] * v1[2]);
502 Возвращает result
```

<a id="sym-1869884"></a>

## openvdb::OPENVDB_VERSION_NAME::math::operator /

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec3.h, строка 508 · function

```
Vec3<typename promote<S,T>::type> openvdb::OPENVDB_VERSION_NAME::math::operator /(S scalar,const Vec3<T> & v)
```

AST · строки 508–511

```
510 Возвращает Vec3<typename promote<S, T>::type>(scalar/v[0], scalar/v[1], scalar/v[2])
```

<a id="sym-1869885"></a>

## openvdb::OPENVDB_VERSION_NAME::math::operator /

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec3.h, строка 515 · function

```
Vec3<typename promote<S,T>::type> openvdb::OPENVDB_VERSION_NAME::math::operator /(const Vec3<T> & v,S scalar)
```

AST · строки 515–520

```
517 Объявляет — Vec3<typename promote<S, T>::type> result(v);
518 Обновляет result операцией /= с scalar
519 Возвращает result
```

<a id="sym-1869886"></a>

## openvdb::OPENVDB_VERSION_NAME::math::operator /

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec3.h, строка 524 · function

```
Vec3<typename promote<T0,T1>::type> openvdb::OPENVDB_VERSION_NAME::math::operator /(const Vec3<T0> & v0,const Vec3<T1> & v1)
```

AST · строки 524–528

```
526 Объявляет — Vec3<typename promote<T0, T1>::type> result(v0[0] / v1[0], v0[1] / v1[1], v0[2] / v1[2]);
527 Возвращает result
```

<a id="sym-1869887"></a>

## openvdb::OPENVDB_VERSION_NAME::math::operator +

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec3.h, строка 532 · function

```
Vec3<typename promote<T0,T1>::type> openvdb::OPENVDB_VERSION_NAME::math::operator +(const Vec3<T0> & v0,const Vec3<T1> & v1)
```

AST · строки 532–537

```
534 Объявляет — Vec3<typename promote<T0, T1>::type> result(v0);
535 Обновляет result операцией += с v1
536 Возвращает result
```

<a id="sym-1869888"></a>

## openvdb::OPENVDB_VERSION_NAME::math::operator +

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec3.h, строка 541 · function

```
Vec3<typename promote<S,T>::type> openvdb::OPENVDB_VERSION_NAME::math::operator +(const Vec3<T> & v,S scalar)
```

AST · строки 541–546

```
543 Объявляет — Vec3<typename promote<S, T>::type> result(v);
544 Обновляет result операцией += с scalar
545 Возвращает result
```

<a id="sym-1869889"></a>

## openvdb::OPENVDB_VERSION_NAME::math::operator -

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec3.h, строка 550 · function

```
Vec3<typename promote<T0,T1>::type> openvdb::OPENVDB_VERSION_NAME::math::operator -(const Vec3<T0> & v0,const Vec3<T1> & v1)
```

AST · строки 550–555

```
552 Объявляет — Vec3<typename promote<T0, T1>::type> result(v0);
553 Обновляет result операцией -= с v1
554 Возвращает result
```

<a id="sym-1869890"></a>

## openvdb::OPENVDB_VERSION_NAME::math::operator -

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec3.h, строка 559 · function

```
Vec3<typename promote<S,T>::type> openvdb::OPENVDB_VERSION_NAME::math::operator -(const Vec3<T> & v,S scalar)
```

AST · строки 559–564

```
561 Объявляет — Vec3<typename promote<S, T>::type> result(v);
562 Обновляет result операцией -= с scalar
563 Возвращает result
```

<a id="sym-1869891"></a>

## openvdb::OPENVDB_VERSION_NAME::math::angle

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec3.h, строка 569 · function

```
T openvdb::OPENVDB_VERSION_NAME::math::angle(const Vec3<T> & v1,const Vec3<T> & v2)
```

AST · строки 569–573

```
571 Объявляет — Vec3<T> c = v1.cross(v2);
572 Возвращает static_cast<T>(atan2(c.length(), v1.dot(v2)))
```

<a id="sym-1869892"></a>

## openvdb::OPENVDB_VERSION_NAME::math::isApproxEqual

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec3.h, строка 577 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::isApproxEqual(const Vec3<T> & a,const Vec3<T> & b)
```

Возвращает результат a.eq с аргументами b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 577–580

```
579 Возвращает a.eq(b)
```

<a id="sym-1869893"></a>

## openvdb::OPENVDB_VERSION_NAME::math::isApproxEqual

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec3.h, строка 583 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::isApproxEqual(const Vec3<T> & a,const Vec3<T> & b,const Vec3<T> & eps)
```

AST · строки 583–588

```
585 Возвращает isApproxEqual(a.x(), b.x(), eps.x()) && isApproxEqual(a.y(), b.y(), eps.y()) && isApproxEqual(a.z(), b.z(), eps.z())
```

<a id="sym-1869894"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Abs

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec3.h, строка 592 · function

```
Vec3<T> openvdb::OPENVDB_VERSION_NAME::math::Abs(const Vec3<T> & v)
```

AST · строки 592–595

```
594 Возвращает Vec3<T>(Abs(v[0]), Abs(v[1]), Abs(v[2]))
```

<a id="sym-1869895"></a>

## openvdb::OPENVDB_VERSION_NAME::math::orthonormalize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec3.h, строка 600 · function

```
void openvdb::OPENVDB_VERSION_NAME::math::orthonormalize(Vec3<T> & v1,Vec3<T> & v2,Vec3<T> & v3)
```

AST · строки 600–625

```
613 Вызывает v1.normalize()
616 Объявляет — T d0 = v1.dot(v2);
617 Обновляет v2 операцией -= с v1*d0
618 Вызывает v2.normalize()
621 Объявляет — T d1 = v2.dot(v3);
622 Записывает в d0 значение v1.dot(v3)
623 Обновляет v3 операцией -= с v1*d0 + v2*d1
624 Вызывает v3.normalize()
```

<a id="sym-1869896"></a>

## openvdb::OPENVDB_VERSION_NAME::math::minComponent

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec3.h, строка 634 · function

```
Vec3<T> openvdb::OPENVDB_VERSION_NAME::math::minComponent(const Vec3<T> & v1,const Vec3<T> & v2)
```

AST · строки 634–640

```
636 Возвращает Vec3<T>( std::min(v1.x(), v2.x()), std::min(v1.y(), v2.y()), std::min(v1.z(), v2.z()))
```

<a id="sym-1869897"></a>

## openvdb::OPENVDB_VERSION_NAME::math::maxComponent

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec3.h, строка 644 · function

```
Vec3<T> openvdb::OPENVDB_VERSION_NAME::math::maxComponent(const Vec3<T> & v1,const Vec3<T> & v2)
```

AST · строки 644–650

```
646 Возвращает Vec3<T>( std::max(v1.x(), v2.x()), std::max(v1.y(), v2.y()), std::max(v1.z(), v2.z()))
```

<a id="sym-1869898"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Exp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec3.h, строка 655 · function

```
Vec3<T> openvdb::OPENVDB_VERSION_NAME::math::Exp(Vec3<T> v)
```

Возвращает результат v.exp без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 655–655

```
655 Возвращает v.exp()
```

<a id="sym-1869899"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Log

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec3.h, строка 660 · function

```
Vec3<T> openvdb::OPENVDB_VERSION_NAME::math::Log(Vec3<T> v)
```

Возвращает результат v.log без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 660–660

```
660 Возвращает v.log()
```

<a id="sym-1869900"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec4::Vec4

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec4.h, строка 33 · prototype

```
openvdb::OPENVDB_VERSION_NAME::math::Vec4::Vec4()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1869901"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec4::Vec4

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec4.h, строка 36 · function

```
openvdb::OPENVDB_VERSION_NAME::math::Vec4::Vec4(T val)
```

AST · строки 36–36

```
36 Записывает в this->mm[0] значение this->mm[1] = this->mm[2] = this->mm[3] = val
```

<a id="sym-1869902"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec4::Vec4

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec4.h, строка 39 · function

```
openvdb::OPENVDB_VERSION_NAME::math::Vec4::Vec4(T x,T y,T z,T w)
```

AST · строки 39–45

```
41 Записывает в this->mm[0] значение x
42 Записывает в this->mm[1] значение y
43 Записывает в this->mm[2] значение z
44 Записывает в this->mm[3] значение w
```

<a id="sym-1869903"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec4::Vec4

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec4.h, строка 49 · function

```
openvdb::OPENVDB_VERSION_NAME::math::Vec4::Vec4(Source * a)
```

AST · строки 49–55

```
51 Записывает в this->mm[0] значение static_cast<T>(a[0])
52 Записывает в this->mm[1] значение static_cast<T>(a[1])
53 Записывает в this->mm[2] значение static_cast<T>(a[2])
54 Записывает в this->mm[3] значение static_cast<T>(a[3])
```

<a id="sym-1869904"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec4::Vec4

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec4.h, строка 59 · function

```
openvdb::OPENVDB_VERSION_NAME::math::Vec4::Vec4(const Tuple<4,Source> & v)
```

AST · строки 59–65

```
61 Записывает в this->mm[0] значение static_cast<T>(v[0])
62 Записывает в this->mm[1] значение static_cast<T>(v[1])
63 Записывает в this->mm[2] значение static_cast<T>(v[2])
64 Записывает в this->mm[3] значение static_cast<T>(v[3])
```

<a id="sym-1869905"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec4::Vec4

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec4.h, строка 71 · function

```
openvdb::OPENVDB_VERSION_NAME::math::Vec4::Vec4(Other val,typename std::enable_if<std::is_arithmetic<Other>::value,Conversion>::type=Conversion{})
```

AST · строки 71–75

```
74 Записывает в this->mm[0] значение this->mm[1] = this->mm[2] = this->mm[3] = static_cast<T>(val)
```

<a id="sym-1869906"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec4::x

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec4.h, строка 78 · function

```
T & openvdb::OPENVDB_VERSION_NAME::math::Vec4::x()
```

Возвращает результат индексирования this->mm значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа this->mm.

Границы Ctags · строки 78–78

```
78 Возвращает this->mm[0]
```

<a id="sym-1869907"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec4::y

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec4.h, строка 79 · function

```
T & openvdb::OPENVDB_VERSION_NAME::math::Vec4::y()
```

Возвращает результат индексирования this->mm значением 1. Проверка допустимости индекса внутри оператора [] зависит от типа this->mm.

Границы Ctags · строки 79–79

```
79 Возвращает this->mm[1]
```

<a id="sym-1869908"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec4::z

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec4.h, строка 80 · function

```
T & openvdb::OPENVDB_VERSION_NAME::math::Vec4::z()
```

Возвращает результат индексирования this->mm значением 2. Проверка допустимости индекса внутри оператора [] зависит от типа this->mm.

Границы Ctags · строки 80–80

```
80 Возвращает this->mm[2]
```

<a id="sym-1869909"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec4::w

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec4.h, строка 81 · function

```
T & openvdb::OPENVDB_VERSION_NAME::math::Vec4::w()
```

Возвращает результат индексирования this->mm значением 3. Проверка допустимости индекса внутри оператора [] зависит от типа this->mm.

Границы Ctags · строки 81–81

```
81 Возвращает this->mm[3]
```

<a id="sym-1869910"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec4::x

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec4.h, строка 84 · function

```
T openvdb::OPENVDB_VERSION_NAME::math::Vec4::x() const
```

Возвращает результат индексирования this->mm значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа this->mm.

AST · строки 84–84

```
84 Возвращает this->mm[0]
```

<a id="sym-1869911"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec4::y

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec4.h, строка 85 · function

```
T openvdb::OPENVDB_VERSION_NAME::math::Vec4::y() const
```

Возвращает результат индексирования this->mm значением 1. Проверка допустимости индекса внутри оператора [] зависит от типа this->mm.

AST · строки 85–85

```
85 Возвращает this->mm[1]
```

<a id="sym-1869912"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec4::z

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec4.h, строка 86 · function

```
T openvdb::OPENVDB_VERSION_NAME::math::Vec4::z() const
```

Возвращает результат индексирования this->mm значением 2. Проверка допустимости индекса внутри оператора [] зависит от типа this->mm.

AST · строки 86–86

```
86 Возвращает this->mm[2]
```

<a id="sym-1869913"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec4::w

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec4.h, строка 87 · function

```
T openvdb::OPENVDB_VERSION_NAME::math::Vec4::w() const
```

Возвращает результат индексирования this->mm значением 3. Проверка допустимости индекса внутри оператора [] зависит от типа this->mm.

AST · строки 87–87

```
87 Возвращает this->mm[3]
```

<a id="sym-1869914"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec4::asPointer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec4.h, строка 89 · function

```
T * openvdb::OPENVDB_VERSION_NAME::math::Vec4::asPointer()
```

AST · строки 89–89

```
89 Возвращает this->mm
```

<a id="sym-1869915"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec4::asPointer

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec4.h, строка 90 · function

```
const T * openvdb::OPENVDB_VERSION_NAME::math::Vec4::asPointer() const
```

AST · строки 90–90

```
90 Возвращает this->mm
```

<a id="sym-1869916"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec4::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec4.h, строка 93 · function

```
T & openvdb::OPENVDB_VERSION_NAME::math::Vec4::operator ()(int i)
```

Возвращает результат индексирования this->mm значением i. Проверка допустимости индекса внутри оператора [] зависит от типа this->mm.

Границы Ctags · строки 93–93

```
93 Возвращает this->mm[i]
```

<a id="sym-1869917"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec4::operator ()

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec4.h, строка 96 · function

```
T openvdb::OPENVDB_VERSION_NAME::math::Vec4::operator ()(int i) const
```

Возвращает результат индексирования this->mm значением i. Проверка допустимости индекса внутри оператора [] зависит от типа this->mm.

AST · строки 96–96

```
96 Возвращает this->mm[i]
```

<a id="sym-1869918"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec4::getVec3

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec4.h, строка 99 · function

```
Vec3<T> openvdb::OPENVDB_VERSION_NAME::math::Vec4::getVec3() const
```

AST · строки 99–99

```
99 Возвращает Vec3<T>(this->mm[0], this->mm[1], this->mm[2])
```

<a id="sym-1869919"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec4::init

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec4.h, строка 103 · function

```
const Vec4<T> & openvdb::OPENVDB_VERSION_NAME::math::Vec4::init(T x=0,T y=0,T z=0,T w=0)
```

Границы Ctags · строки 103–107

```
105 Записывает в this->mm[0] значение x
105 Записывает в this->mm[1] значение y
105 Записывает в this->mm[2] значение z
105 Записывает в this->mm[3] значение w
106 Возвращает *this
```

<a id="sym-1869920"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec4::setZero

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec4.h, строка 110 · function

```
const Vec4<T> & openvdb::OPENVDB_VERSION_NAME::math::Vec4::setZero()
```

Границы Ctags · строки 110–114

```
112 Записывает в this->mm[0] значение 0
112 Записывает в this->mm[1] значение 0
112 Записывает в this->mm[2] значение 0
112 Записывает в this->mm[3] значение 0
113 Возвращает *this
```

<a id="sym-1869921"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec4::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec4.h, строка 118 · function

```
const Vec4<T> & openvdb::OPENVDB_VERSION_NAME::math::Vec4::operator =(const Vec4<Source> & v)
```

Границы Ctags · строки 118–127

```
121 Записывает в this->mm[0] значение v[0]
122 Записывает в this->mm[1] значение v[1]
123 Записывает в this->mm[2] значение v[2]
124 Записывает в this->mm[3] значение v[3]
126 Возвращает *this
```

<a id="sym-1869922"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec4::eq

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec4.h, строка 131 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::Vec4::eq(const Vec4<T> & v,T eps=static_cast<T> (1.0e-8)) const
```

AST · строки 131–137

```
133 Возвращает isApproxEqual(this->mm[0], v.mm[0], eps) && isApproxEqual(this->mm[1], v.mm[1], eps) && isApproxEqual(this->mm[2], v.mm[2], eps) && isApproxEqual(this->mm[3], v.mm[3], eps)
```

<a id="sym-1869923"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec4::operator -

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec4.h, строка 140 · function

```
Vec4<T> openvdb::OPENVDB_VERSION_NAME::math::Vec4::operator -() const
```

AST · строки 140–147

```
142 Возвращает Vec4<T>( -this->mm[0], -this->mm[1], -this->mm[2], -this->mm[3])
```

<a id="sym-1869924"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec4::add

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec4.h, строка 152 · function

```
const Vec4<T> & openvdb::OPENVDB_VERSION_NAME::math::Vec4::add(const Vec4<T0> & v1,const Vec4<T1> & v2)
```

Границы Ctags · строки 152–160

```
154 Записывает в this->mm[0] значение v1[0] + v2[0]
155 Записывает в this->mm[1] значение v1[1] + v2[1]
156 Записывает в this->mm[2] значение v1[2] + v2[2]
157 Записывает в this->mm[3] значение v1[3] + v2[3]
159 Возвращает *this
```

<a id="sym-1869925"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec4::sub

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec4.h, строка 166 · function

```
const Vec4<T> & openvdb::OPENVDB_VERSION_NAME::math::Vec4::sub(const Vec4<T0> & v1,const Vec4<T1> & v2)
```

Границы Ctags · строки 166–174

```
168 Записывает в this->mm[0] значение v1[0] - v2[0]
169 Записывает в this->mm[1] значение v1[1] - v2[1]
170 Записывает в this->mm[2] значение v1[2] - v2[2]
171 Записывает в this->mm[3] значение v1[3] - v2[3]
173 Возвращает *this
```

<a id="sym-1869926"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec4::scale

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec4.h, строка 179 · function

```
const Vec4<T> & openvdb::OPENVDB_VERSION_NAME::math::Vec4::scale(T0 scale,const Vec4<T1> & v)
```

Границы Ctags · строки 179–187

```
181 Записывает в this->mm[0] значение scale * v[0]
182 Записывает в this->mm[1] значение scale * v[1]
183 Записывает в this->mm[2] значение scale * v[2]
184 Записывает в this->mm[3] значение scale * v[3]
186 Возвращает *this
```

<a id="sym-1869927"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec4::div

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec4.h, строка 190 · function

```
const Vec4<T> & openvdb::OPENVDB_VERSION_NAME::math::Vec4::div(T0 scalar,const Vec4<T1> & v)
```

Границы Ctags · строки 190–198

```
192 Записывает в this->mm[0] значение v[0] / scalar
193 Записывает в this->mm[1] значение v[1] / scalar
194 Записывает в this->mm[2] значение v[2] / scalar
195 Записывает в this->mm[3] значение v[3] / scalar
197 Возвращает *this
```

<a id="sym-1869928"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec4::dot

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec4.h, строка 201 · function

```
T openvdb::OPENVDB_VERSION_NAME::math::Vec4::dot(const Vec4<T> & v) const
```

AST · строки 201–205

```
203 Возвращает (this->mm[0]*v.mm[0] + this->mm[1]*v.mm[1] + this->mm[2]*v.mm[2] + this->mm[3]*v.mm[3])
```

<a id="sym-1869929"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec4::length

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec4.h, строка 208 · function

```
T openvdb::OPENVDB_VERSION_NAME::math::Vec4::length() const
```

Возвращает результат std::sqrt с аргументами  this->mm[0]*this->mm[0] + this->mm[1]*this->mm[1] + this->mm[2]*this->mm[2] + this->mm[3]*this->mm[3]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 208–215

```
210 Возвращает std::sqrt( this->mm[0]*this->mm[0] + this->mm[1]*this->mm[1] + this->mm[2]*this->mm[2] + this->mm[3]*this->mm[3])
```

<a id="sym-1869930"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec4::lengthSqr

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec4.h, строка 220 · function

```
T openvdb::OPENVDB_VERSION_NAME::math::Vec4::lengthSqr() const
```

AST · строки 220–224

```
222 Возвращает (this->mm[0]*this->mm[0] + this->mm[1]*this->mm[1] + this->mm[2]*this->mm[2] + this->mm[3]*this->mm[3])
```

<a id="sym-1869931"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec4::exp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec4.h, строка 228 · function

```
const Vec4<T> & openvdb::OPENVDB_VERSION_NAME::math::Vec4::exp()
```

Границы Ctags · строки 228–235

```
230 Записывает в this->mm[0] значение std::exp(this->mm[0])
231 Записывает в this->mm[1] значение std::exp(this->mm[1])
232 Записывает в this->mm[2] значение std::exp(this->mm[2])
233 Записывает в this->mm[3] значение std::exp(this->mm[3])
234 Возвращает *this
```

<a id="sym-1869932"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec4::log

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec4.h, строка 239 · function

```
const Vec4<T> & openvdb::OPENVDB_VERSION_NAME::math::Vec4::log()
```

Границы Ctags · строки 239–246

```
241 Записывает в this->mm[0] значение std::log(this->mm[0])
242 Записывает в this->mm[1] значение std::log(this->mm[1])
243 Записывает в this->mm[2] значение std::log(this->mm[2])
244 Записывает в this->mm[3] значение std::log(this->mm[3])
245 Возвращает *this
```

<a id="sym-1869933"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec4::sum

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec4.h, строка 249 · function

```
T openvdb::OPENVDB_VERSION_NAME::math::Vec4::sum() const
```

AST · строки 249–252

```
251 Возвращает this->mm[0] + this->mm[1] + this->mm[2] + this->mm[3]
```

<a id="sym-1869934"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec4::product

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec4.h, строка 255 · function

```
T openvdb::OPENVDB_VERSION_NAME::math::Vec4::product() const
```

AST · строки 255–258

```
257 Возвращает this->mm[0] * this->mm[1] * this->mm[2] * this->mm[3]
```

<a id="sym-1869935"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec4::normalize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec4.h, строка 261 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::Vec4::normalize(T eps=static_cast<T> (1.0e-8))
```

AST · строки 261–269

```
263 Объявляет — T d = length();
264 Если (isApproxEqual(d, T(0), eps))
265   Возвращает false
267 Обновляет *this операцией *= с (T(1) / d)
268 Возвращает true
```

<a id="sym-1869936"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec4::unit

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec4.h, строка 272 · function

```
Vec4<T> openvdb::OPENVDB_VERSION_NAME::math::Vec4::unit(T eps=0) const
```

AST · строки 272–276

```
274 Объявляет — T d;
275 Возвращает unit(eps, d)
```

<a id="sym-1869937"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec4::unit

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec4.h, строка 279 · function

```
Vec4<T> openvdb::OPENVDB_VERSION_NAME::math::Vec4::unit(T eps,T & len) const
```

AST · строки 279–286

```
281 Записывает в len значение length()
282 Если (isApproxEqual(len, T(0), eps))
283   Выбрасывает исключение — throw ArithmeticError("Normalizing null 4-vector");
285 Возвращает *this / len
```

<a id="sym-1869938"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec4::unitSafe

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec4.h, строка 289 · function

```
Vec4<T> openvdb::OPENVDB_VERSION_NAME::math::Vec4::unitSafe() const
```

AST · строки 289–293

```
291 Объявляет — const T l2 = lengthSqr();
292 Возвращает !isApproxZero(l2) ? *this / static_cast<T>(sqrt(l2)) : Vec4<T>(1, 0, 0, 0)
```

<a id="sym-1869939"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec4::operator *=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec4.h, строка 297 · function

```
const Vec4<T> & openvdb::OPENVDB_VERSION_NAME::math::Vec4::operator *=(S scalar)
```

Границы Ctags · строки 297–304

```
299 Обновляет this->mm[0] операцией *= с scalar
300 Обновляет this->mm[1] операцией *= с scalar
301 Обновляет this->mm[2] операцией *= с scalar
302 Обновляет this->mm[3] операцией *= с scalar
303 Возвращает *this
```

<a id="sym-1869940"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec4::operator *=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec4.h, строка 308 · function

```
const Vec4<T> & openvdb::OPENVDB_VERSION_NAME::math::Vec4::operator *=(const Vec4<S> & v1)
```

Границы Ctags · строки 308–316

```
310 Обновляет this->mm[0] операцией *= с v1[0]
311 Обновляет this->mm[1] операцией *= с v1[1]
312 Обновляет this->mm[2] операцией *= с v1[2]
313 Обновляет this->mm[3] операцией *= с v1[3]
315 Возвращает *this
```

<a id="sym-1869941"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec4::operator /=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec4.h, строка 320 · function

```
const Vec4<T> & openvdb::OPENVDB_VERSION_NAME::math::Vec4::operator /=(S scalar)
```

Границы Ctags · строки 320–327

```
322 Обновляет this->mm[0] операцией /= с scalar
323 Обновляет this->mm[1] операцией /= с scalar
324 Обновляет this->mm[2] операцией /= с scalar
325 Обновляет this->mm[3] операцией /= с scalar
326 Возвращает *this
```

<a id="sym-1869942"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec4::operator /=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec4.h, строка 331 · function

```
const Vec4<T> & openvdb::OPENVDB_VERSION_NAME::math::Vec4::operator /=(const Vec4<S> & v1)
```

Границы Ctags · строки 331–338

```
333 Обновляет this->mm[0] операцией /= с v1[0]
334 Обновляет this->mm[1] операцией /= с v1[1]
335 Обновляет this->mm[2] операцией /= с v1[2]
336 Обновляет this->mm[3] операцией /= с v1[3]
337 Возвращает *this
```

<a id="sym-1869943"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec4::operator +=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec4.h, строка 342 · function

```
const Vec4<T> & openvdb::OPENVDB_VERSION_NAME::math::Vec4::operator +=(S scalar)
```

Границы Ctags · строки 342–349

```
344 Обновляет this->mm[0] операцией += с scalar
345 Обновляет this->mm[1] операцией += с scalar
346 Обновляет this->mm[2] операцией += с scalar
347 Обновляет this->mm[3] операцией += с scalar
348 Возвращает *this
```

<a id="sym-1869944"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec4::operator +=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec4.h, строка 353 · function

```
const Vec4<T> & openvdb::OPENVDB_VERSION_NAME::math::Vec4::operator +=(const Vec4<S> & v1)
```

Границы Ctags · строки 353–360

```
355 Обновляет this->mm[0] операцией += с v1[0]
356 Обновляет this->mm[1] операцией += с v1[1]
357 Обновляет this->mm[2] операцией += с v1[2]
358 Обновляет this->mm[3] операцией += с v1[3]
359 Возвращает *this
```

<a id="sym-1869945"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec4::operator -=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec4.h, строка 364 · function

```
const Vec4<T> & openvdb::OPENVDB_VERSION_NAME::math::Vec4::operator -=(S scalar)
```

Границы Ctags · строки 364–371

```
366 Обновляет this->mm[0] операцией -= с scalar
367 Обновляет this->mm[1] операцией -= с scalar
368 Обновляет this->mm[2] операцией -= с scalar
369 Обновляет this->mm[3] операцией -= с scalar
370 Возвращает *this
```

<a id="sym-1869946"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec4::operator -=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec4.h, строка 375 · function

```
const Vec4<T> & openvdb::OPENVDB_VERSION_NAME::math::Vec4::operator -=(const Vec4<S> & v1)
```

Границы Ctags · строки 375–382

```
377 Обновляет this->mm[0] операцией -= с v1[0]
378 Обновляет this->mm[1] операцией -= с v1[1]
379 Обновляет this->mm[2] операцией -= с v1[2]
380 Обновляет this->mm[3] операцией -= с v1[3]
381 Возвращает *this
```

<a id="sym-1869947"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec4::numRows

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec4.h, строка 385 · function

```
unsigned openvdb::OPENVDB_VERSION_NAME::math::Vec4::numRows()
```

AST · строки 385–385

```
385 Возвращает 1
```

<a id="sym-1869948"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec4::numColumns

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec4.h, строка 386 · function

```
unsigned openvdb::OPENVDB_VERSION_NAME::math::Vec4::numColumns()
```

AST · строки 386–386

```
386 Возвращает 4
```

<a id="sym-1869949"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec4::numElements

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec4.h, строка 387 · function

```
unsigned openvdb::OPENVDB_VERSION_NAME::math::Vec4::numElements()
```

AST · строки 387–387

```
387 Возвращает 4
```

<a id="sym-1869950"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec4::zero

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec4.h, строка 390 · function

```
Vec4<T> openvdb::OPENVDB_VERSION_NAME::math::Vec4::zero()
```

AST · строки 390–390

```
390 Возвращает Vec4<T>(0, 0, 0, 0)
```

<a id="sym-1869951"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec4::origin

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec4.h, строка 391 · function

```
Vec4<T> openvdb::OPENVDB_VERSION_NAME::math::Vec4::origin()
```

AST · строки 391–391

```
391 Возвращает Vec4<T>(0, 0, 0, 1)
```

<a id="sym-1869952"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Vec4::ones

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec4.h, строка 392 · function

```
Vec4<T> openvdb::OPENVDB_VERSION_NAME::math::Vec4::ones()
```

AST · строки 392–392

```
392 Возвращает Vec4<T>(1, 1, 1, 1)
```

<a id="sym-1869953"></a>

## openvdb::OPENVDB_VERSION_NAME::math::operator ==

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec4.h, строка 397 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::operator ==(const Vec4<T0> & v0,const Vec4<T1> & v1)
```

AST · строки 397–404

```
399 Возвращает isExactlyEqual(v0[0], v1[0]) && isExactlyEqual(v0[1], v1[1]) && isExactlyEqual(v0[2], v1[2]) && isExactlyEqual(v0[3], v1[3])
```

<a id="sym-1869954"></a>

## openvdb::OPENVDB_VERSION_NAME::math::operator !=

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec4.h, строка 408 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::operator !=(const Vec4<T0> & v0,const Vec4<T1> & v1)
```

AST · строки 408–408

```
408 Возвращает !(v0==v1)
```

<a id="sym-1869955"></a>

## openvdb::OPENVDB_VERSION_NAME::math::operator *

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec4.h, строка 412 · function

```
Vec4<typename promote<S,T>::type> openvdb::OPENVDB_VERSION_NAME::math::operator *(S scalar,const Vec4<T> & v)
```

AST · строки 412–413

```
413 Возвращает v*scalar
```

<a id="sym-1869956"></a>

## openvdb::OPENVDB_VERSION_NAME::math::operator *

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec4.h, строка 417 · function

```
Vec4<typename promote<S,T>::type> openvdb::OPENVDB_VERSION_NAME::math::operator *(const Vec4<T> & v,S scalar)
```

AST · строки 417–422

```
419 Объявляет — Vec4<typename promote<S, T>::type> result(v);
420 Обновляет result операцией *= с scalar
421 Возвращает result
```

<a id="sym-1869957"></a>

## openvdb::OPENVDB_VERSION_NAME::math::operator *

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec4.h, строка 426 · function

```
Vec4<typename promote<T0,T1>::type> openvdb::OPENVDB_VERSION_NAME::math::operator *(const Vec4<T0> & v0,const Vec4<T1> & v1)
```

AST · строки 426–433

```
428 Объявляет — Vec4<typename promote<T0, T1>::type> result(v0[0]*v1[0], v0[1]*v1[1], v0[2]*v1[2], v0[3]*v1[3]);
432 Возвращает result
```

<a id="sym-1869958"></a>

## openvdb::OPENVDB_VERSION_NAME::math::operator /

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec4.h, строка 437 · function

```
Vec4<typename promote<S,T>::type> openvdb::OPENVDB_VERSION_NAME::math::operator /(S scalar,const Vec4<T> & v)
```

AST · строки 437–443

```
439 Возвращает Vec4<typename promote<S, T>::type>(scalar/v[0], scalar/v[1], scalar/v[2], scalar/v[3])
```

<a id="sym-1869959"></a>

## openvdb::OPENVDB_VERSION_NAME::math::operator /

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec4.h, строка 447 · function

```
Vec4<typename promote<S,T>::type> openvdb::OPENVDB_VERSION_NAME::math::operator /(const Vec4<T> & v,S scalar)
```

AST · строки 447–452

```
449 Объявляет — Vec4<typename promote<S, T>::type> result(v);
450 Обновляет result операцией /= с scalar
451 Возвращает result
```

<a id="sym-1869960"></a>

## openvdb::OPENVDB_VERSION_NAME::math::operator /

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec4.h, строка 456 · function

```
Vec4<typename promote<T0,T1>::type> openvdb::OPENVDB_VERSION_NAME::math::operator /(const Vec4<T0> & v0,const Vec4<T1> & v1)
```

AST · строки 456–461

```
458 Объявляет — Vec4<typename promote<T0, T1>::type> result(v0[0]/v1[0], v0[1]/v1[1], v0[2]/v1[2], v0[3]/v1[3]);
460 Возвращает result
```

<a id="sym-1869961"></a>

## openvdb::OPENVDB_VERSION_NAME::math::operator +

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec4.h, строка 465 · function

```
Vec4<typename promote<T0,T1>::type> openvdb::OPENVDB_VERSION_NAME::math::operator +(const Vec4<T0> & v0,const Vec4<T1> & v1)
```

AST · строки 465–470

```
467 Объявляет — Vec4<typename promote<T0, T1>::type> result(v0);
468 Обновляет result операцией += с v1
469 Возвращает result
```

<a id="sym-1869962"></a>

## openvdb::OPENVDB_VERSION_NAME::math::operator +

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec4.h, строка 474 · function

```
Vec4<typename promote<S,T>::type> openvdb::OPENVDB_VERSION_NAME::math::operator +(const Vec4<T> & v,S scalar)
```

AST · строки 474–479

```
476 Объявляет — Vec4<typename promote<S, T>::type> result(v);
477 Обновляет result операцией += с scalar
478 Возвращает result
```

<a id="sym-1869963"></a>

## openvdb::OPENVDB_VERSION_NAME::math::operator -

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec4.h, строка 483 · function

```
Vec4<typename promote<T0,T1>::type> openvdb::OPENVDB_VERSION_NAME::math::operator -(const Vec4<T0> & v0,const Vec4<T1> & v1)
```

AST · строки 483–488

```
485 Объявляет — Vec4<typename promote<T0, T1>::type> result(v0);
486 Обновляет result операцией -= с v1
487 Возвращает result
```

<a id="sym-1869964"></a>

## openvdb::OPENVDB_VERSION_NAME::math::operator -

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec4.h, строка 492 · function

```
Vec4<typename promote<S,T>::type> openvdb::OPENVDB_VERSION_NAME::math::operator -(const Vec4<T> & v,S scalar)
```

AST · строки 492–497

```
494 Объявляет — Vec4<typename promote<S, T>::type> result(v);
495 Обновляет result операцией -= с scalar
496 Возвращает result
```

<a id="sym-1869965"></a>

## openvdb::OPENVDB_VERSION_NAME::math::isApproxEqual

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec4.h, строка 501 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::isApproxEqual(const Vec4<T> & a,const Vec4<T> & b)
```

Возвращает результат a.eq с аргументами b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 501–504

```
503 Возвращает a.eq(b)
```

<a id="sym-1869966"></a>

## openvdb::OPENVDB_VERSION_NAME::math::isApproxEqual

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec4.h, строка 507 · function

```
bool openvdb::OPENVDB_VERSION_NAME::math::isApproxEqual(const Vec4<T> & a,const Vec4<T> & b,const Vec4<T> & eps)
```

AST · строки 507–513

```
509 Возвращает isApproxEqual(a[0], b[0], eps[0]) && isApproxEqual(a[1], b[1], eps[1]) && isApproxEqual(a[2], b[2], eps[2]) && isApproxEqual(a[3], b[3], eps[3])
```

<a id="sym-1869967"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Abs

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec4.h, строка 517 · function

```
Vec4<T> openvdb::OPENVDB_VERSION_NAME::math::Abs(const Vec4<T> & v)
```

AST · строки 517–520

```
519 Возвращает Vec4<T>(Abs(v[0]), Abs(v[1]), Abs(v[2]), Abs(v[3]))
```

<a id="sym-1869968"></a>

## openvdb::OPENVDB_VERSION_NAME::math::minComponent

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec4.h, строка 529 · function

```
Vec4<T> openvdb::OPENVDB_VERSION_NAME::math::minComponent(const Vec4<T> & v1,const Vec4<T> & v2)
```

AST · строки 529–536

```
531 Возвращает Vec4<T>( std::min(v1.x(), v2.x()), std::min(v1.y(), v2.y()), std::min(v1.z(), v2.z()), std::min(v1.w(), v2.w()))
```

<a id="sym-1869969"></a>

## openvdb::OPENVDB_VERSION_NAME::math::maxComponent

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec4.h, строка 540 · function

```
Vec4<T> openvdb::OPENVDB_VERSION_NAME::math::maxComponent(const Vec4<T> & v1,const Vec4<T> & v2)
```

AST · строки 540–547

```
542 Возвращает Vec4<T>( std::max(v1.x(), v2.x()), std::max(v1.y(), v2.y()), std::max(v1.z(), v2.z()), std::max(v1.w(), v2.w()))
```

<a id="sym-1869970"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Exp

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec4.h, строка 552 · function

```
Vec4<T> openvdb::OPENVDB_VERSION_NAME::math::Exp(Vec4<T> v)
```

Возвращает результат v.exp без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 552–552

```
552 Возвращает v.exp()
```

<a id="sym-1869971"></a>

## openvdb::OPENVDB_VERSION_NAME::math::Log

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/math/Vec4.h, строка 557 · function

```
Vec4<T> openvdb::OPENVDB_VERSION_NAME::math::Log(Vec4<T> v)
```

Возвращает результат v.log без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 557–557

```
557 Возвращает v.log()
```

<a id="sym-1869972"></a>

## openvdb::OPENVDB_VERSION_NAME::initialize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/openvdb.h, строка 34 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::initialize()
```

Комментарий исходника

```
@brief  Global registration of native Grid, Transform, Metadata and Point
attribute types. Also initializes blosc (if enabled).
@details  Calling this methods registers factory callbacks for the set of
native grid, transform, metadata and point attribute types that OpenVDB
supports by default. For most types, calling openvdb::initialize is only
required for serialization support. However, openvdb::initialize must be
called for PointDataGrid attribute usage as these callbacks are used in
various tools.
@note  This method is thread safe - it can be concurrently called multiple
times, early exiting if it has already been called so long as
openvdb::uninitialize() has not been called.
```

<a id="sym-1869973"></a>

## openvdb::OPENVDB_VERSION_NAME::uninitialize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/openvdb.h, строка 46 · prototype

```
void openvdb::OPENVDB_VERSION_NAME::uninitialize()
```

Комментарий исходника

```
@brief  Global deregistration of native Grid, Transform, Metadata and Point
attribute types.
@details  Clears all registered factory callbacks. This includes everything
registered by openvdb::initialize() but will also include any manually
registered types.
@note  This method is thread safe - it can be concurrently called multiple
times.
@warning  This method does *not* uninitialize blosc. This is to avoid
changing program states should another library also be using blosc. If
blosc is enabled, consider calling blosc_destroy() in your application.
```

<a id="sym-1869974"></a>

## openvdb::OPENVDB_VERSION_NAME::points::floatingPointToFixedPoint

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 51 · function

```
IntegerT openvdb::OPENVDB_VERSION_NAME::points::floatingPointToFixedPoint(const FloatT s)
```

AST · строки 51–57

```
53 Операция — static_assert(std::is_unsigned<IntegerT>::value, "IntegerT must be unsigned");
54 Если (FloatT(0.0) > s)
54   Возвращает std::numeric_limits<IntegerT>::min()
55 Иначе
55   Если (FloatT(1.0) <= s)
55     Возвращает std::numeric_limits<IntegerT>::max()
56 Возвращает IntegerT(s * FloatT(std::numeric_limits<IntegerT>::max()))
```

<a id="sym-1869975"></a>

## openvdb::OPENVDB_VERSION_NAME::points::fixedPointToFloatingPoint

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 62 · function

```
FloatT openvdb::OPENVDB_VERSION_NAME::points::fixedPointToFloatingPoint(const IntegerT s)
```

AST · строки 62–66

```
64 Операция — static_assert(std::is_unsigned<IntegerT>::value, "IntegerT must be unsigned");
65 Возвращает FloatT(s) / FloatT((std::numeric_limits<IntegerT>::max()))
```

<a id="sym-1869976"></a>

## openvdb::OPENVDB_VERSION_NAME::points::floatingPointToFixedPoint

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 70 · function

```
IntegerVectorT openvdb::OPENVDB_VERSION_NAME::points::floatingPointToFixedPoint(const math::Vec3<FloatT> & v)
```

AST · строки 70–76

```
72 Возвращает IntegerVectorT( floatingPointToFixedPoint<typename IntegerVectorT::ValueType>(v.x()), floatingPointToFixedPoint<typename IntegerVectorT::ValueType>(v.y()), floatingPointToFixedPoint<typename IntegerVectorT::ValueType>(v.z()))
```

<a id="sym-1869977"></a>

## openvdb::OPENVDB_VERSION_NAME::points::fixedPointToFloatingPoint

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 80 · function

```
FloatVectorT openvdb::OPENVDB_VERSION_NAME::points::fixedPointToFloatingPoint(const math::Vec3<IntegerT> & v)
```

AST · строки 80–86

```
82 Возвращает FloatVectorT( fixedPointToFloatingPoint<typename FloatVectorT::ValueType>(v.x()), fixedPointToFloatingPoint<typename FloatVectorT::ValueType>(v.y()), fixedPointToFloatingPoint<typename FloatVectorT::ValueType>(v.z()))
```

<a id="sym-1869978"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::ScopedRegistryLock::ScopedRegistryLock

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 123 · prototype

```
openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::ScopedRegistryLock::ScopedRegistryLock()
```

Вхождение вызова · строки 123–123

```
123 В теле другой функции вызывается ScopedRegistryLock(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1869979"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::AttributeArray

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 133 · function

```
openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::AttributeArray()
```

AST · строки 133–133

```
133 Инициализирует — : mPageHandle()
133 Записывает в mOutOfCore значение 0
```

<a id="sym-1869980"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::~AttributeArray

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 134 · function

```
openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::~AttributeArray()
```

AST · строки 134–139

```
138 Если (mFlags & PARTIALREAD)
138   Записывает в mCompressedBytes значение 0
```

<a id="sym-1869981"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::AttributeArray

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 140 · prototype

```
openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::AttributeArray(const AttributeArray & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1869982"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 141 · prototype

```
AttributeArray & openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::operator =(const AttributeArray & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1869983"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::AttributeArray

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 142 · prototype

```
openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::AttributeArray(AttributeArray &&)
```

Явное объявление · строки 142–142

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1869984"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::operator =

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 143 · prototype

```
AttributeArray & openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::operator =(AttributeArray &&)
```

Явное объявление · строки 143–143

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1869985"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::copy

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 146 · prototype

```
AttributeArray::Ptr openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::copy() const
```

Явное объявление · строки 146–146

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1869986"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::size

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 150 · prototype

```
Index openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::size() const
```

Явное объявление · строки 150–150

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1869987"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::stride

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 154 · prototype

```
Index openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::stride() const
```

Явное объявление · строки 154–154

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1869988"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::dataSize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 158 · prototype

```
Index openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::dataSize() const
```

Явное объявление · строки 158–158

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1869989"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::valueType

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 161 · prototype

```
Name openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::valueType() const
```

Явное объявление · строки 161–161

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1869990"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::codecType

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 164 · prototype

```
Name openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::codecType() const
```

Явное объявление · строки 164–164

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1869991"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::valueTypeSize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 168 · prototype

```
Index openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::valueTypeSize() const
```

Явное объявление · строки 168–168

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1869992"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::storageTypeSize

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 172 · prototype

```
Index openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::storageTypeSize() const
```

Явное объявление · строки 172–172

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1869993"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::valueTypeIsFloatingPoint

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 175 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::valueTypeIsFloatingPoint() const
```

Явное объявление · строки 175–175

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1869994"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::valueTypeIsClass

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 178 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::valueTypeIsClass() const
```

Явное объявление · строки 178–178

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1869995"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::valueTypeIsVector

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 181 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::valueTypeIsVector() const
```

Явное объявление · строки 181–181

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1869996"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::valueTypeIsQuaternion

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 184 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::valueTypeIsQuaternion() const
```

Явное объявление · строки 184–184

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1869997"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::valueTypeIsMatrix

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 187 · prototype

```
bool openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::valueTypeIsMatrix() const
```

Явное объявление · строки 187–187

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1869998"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::memUsage

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 190 · prototype

```
size_t openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::memUsage() const
```

Явное объявление · строки 190–190

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1869999"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::memUsageIfLoaded

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 196 · prototype

```
size_t openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::memUsageIfLoaded() const
```

Явное объявление · строки 196–196

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1870000"></a>

## openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::create

Source/ThirdParty/OpenVDB/Deploy/openvdb-13.0.0/include/openvdb/points/AttributeArray.h, строка 201 · prototype

```
Ptr openvdb::OPENVDB_VERSION_NAME::points::AttributeArray::create(const NamePair & type,Index length,Index stride=1,bool constantStride=true,const Metadata * metadata=nullptr,const ScopedRegistryLock * lock=nullptr)
```

Комментарий исходника

```
Create a new attribute array of the given (registered) type, length and stride.
@details If @a lock is non-null, the AttributeArray registry mutex
has already been locked
```

