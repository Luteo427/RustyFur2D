# Записи 499001–500000

[По модулям](README.md) · [Предыдущий том](symbols-0499.md) · [Следующий том](symbols-0501.md)

<a id="sym-499001"></a>

## CatmullRom::CatmullRom

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/CatmullRom.h, строка 17 · prototype

```
CatmullRom::CatmullRom()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-499002"></a>

## CatmullRom::CatmullRom

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/CatmullRom.h, строка 18 · function

```
CatmullRom::CatmullRom(const Eigen::Matrix<T,D,-1> & controlPoints,int pointsPerSegment,bool closed)
```

Передаёт управление Set с аргументами controlPoints, pointsPerSegment, closed. Сам вызов записан как отдельная инструкция.

AST · строки 18–21

```
20 Вызывает Set(controlPoints, pointsPerSegment, closed)
```

<a id="sym-499003"></a>

## CatmullRom::Set

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/CatmullRom.h, строка 24 · prototype

```
void CatmullRom::Set(const Eigen::Matrix<T,D,-1> & controlPoints,int pointsPerSegment,bool closed)
```

[Разбор связанной реализации](symbols-0500.md#sym-499844)

Комментарий исходника

```
! Sets the control points of the catmull rom curve.
```

<a id="sym-499004"></a>

## CatmullRom::ControlPoints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/CatmullRom.h, строка 26 · function

```
const Polyline<T,D> & CatmullRom::ControlPoints() const
```

Границы Ctags · строки 26–26

```
26 Возвращает m_controlPoints
```

<a id="sym-499005"></a>

## CatmullRom::SampledPoints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/CatmullRom.h, строка 27 · function

```
const Polyline<T,D> & CatmullRom::SampledPoints() const
```

Границы Ctags · строки 27–27

```
27 Возвращает m_sampledPoints
```

<a id="sym-499006"></a>

## CatmullRom::LinearResampling

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/CatmullRom.h, строка 30 · prototype

```
Eigen::Vector<T,-1> CatmullRom::LinearResampling(const Eigen::Vector<T,-1> & values) const
```

[Разбор связанной реализации](symbols-0500.md#sym-499845)

Комментарий исходника

```
! Method to resample values at the sample points linearly based on the values at the control points.
```

<a id="sym-499007"></a>

## CatmullRom::IsClosed

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/CatmullRom.h, строка 32 · function

```
bool CatmullRom::IsClosed() const
```

AST · строки 32–32

```
32 Возвращает m_closed
```

<a id="sym-499008"></a>

## CatmullRom::PointsPerSegment

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/CatmullRom.h, строка 33 · function

```
int CatmullRom::PointsPerSegment() const
```

AST · строки 33–33

```
33 Возвращает m_pointsPerSegment
```

<a id="sym-499009"></a>

## ClosestPointData::ClosestPointData

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/ClosestPointData.h, строка 19 · function

```
ClosestPointData::ClosestPointData()
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-499010"></a>

## ClosestPointData::CalculateTransformedPoint

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/ClosestPointData.h, строка 27 · prototype

```
Eigen::Vector<T,3> ClosestPointData::CalculateTransformedPoint(const Eigen::Matrix<T,3,-1> & inTransformedMeshVertices,T normalOffset=0) const
```

Комментарий исходника

```
! calculate the transformed point in the local coordinate frame; also allows an offset along the normal if we want to offset the results
```

<a id="sym-499011"></a>

## ClosestPointData::ClosestPointData

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/ClosestPointData.h, строка 29 · prototype

```
ClosestPointData::ClosestPointData(const Eigen::Matrix<T,3,-1> & inMeshVertices,const Eigen::Vector<T,3> & inPoint,const BarycentricCoordinates<T> & inBcs,const T & inWeight)
```

[Разбор связанной реализации](symbols-0500.md#sym-499847)

<a id="sym-499012"></a>

## ClosestPointData::CalculateLocalCoordSystem

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/ClosestPointData.h, строка 33 · prototype

```
void ClosestPointData::CalculateLocalCoordSystem(const Eigen::Matrix<T,3,-1> & inMeshVertices,Eigen::Vector<T,3> & outTangent,Eigen::Vector<T,3> & outBitangent,Eigen::Vector<T,3> & outNormal) const
```

[Разбор связанной реализации](symbols-0500.md#sym-499848)

<a id="sym-499013"></a>

## ToBinaryFile

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/ClosestPointData.h, строка 38 · prototype

```
bool ToBinaryFile(FILE * pFile,const ClosestPointData<T> & closestPointData)
```

[Разбор связанной реализации](symbols-0500.md#sym-499849)

<a id="sym-499014"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/ClosestPointData.h, строка 41 · prototype

```
bool FromBinaryFile(FILE * pFile,ClosestPointData<T> & closestPointData)
```

[Разбор связанной реализации](symbols-0500.md#sym-499850)

<a id="sym-499015"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/ClosestPointData.h, строка 44 · prototype

```
bool FromBinaryFile(trio::BoundedIOStream * stream,ClosestPointData<T> & closestPointData)
```

[Разбор связанной реализации](symbols-0500.md#sym-499851)

<a id="sym-499016"></a>

## DepthmapData::Create

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/DepthmapData.h, строка 18 · prototype

```
void DepthmapData::Create(const Camera<T> & cam)
```

Реализация для этой записи пока не установлена.

<a id="sym-499017"></a>

## DepthmapData::Create

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/DepthmapData.h, строка 19 · prototype

```
void DepthmapData::Create(const Camera<T> & cam,const T * depthPtr,TaskThreadPool * taskThreadPool=nullptr)
```

[Разбор связанной реализации](symbols-0500.md#sym-499853)

<a id="sym-499018"></a>

## DepthmapData::ApplyScale

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/DepthmapData.h, строка 21 · prototype

```
void DepthmapData::ApplyScale(T scale,TaskThreadPool * taskThreadPool=nullptr)
```

[Разбор связанной реализации](symbols-0500.md#sym-499856)

<a id="sym-499019"></a>

## DiffDataAffine::DiffDataAffine

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/DiffDataAffine.h, строка 24 · function

```
DiffDataAffine::DiffDataAffine()
```

AST · строки 24–27

```
25 Инициализирует — : m_A(Eigen::Matrix<T, R, C>::Identity()) , m_b(Eigen::Vector<T, R>::Zero())
27 Пустое тело функции.
```

<a id="sym-499020"></a>

## DiffDataAffine::DiffDataAffine

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/DiffDataAffine.h, строка 29 · function

```
DiffDataAffine::DiffDataAffine(const Eigen::Matrix<T,R+1,C+1> & mat)
```

AST · строки 29–32

```
30 Инициализирует — : m_A(mat.template topLeftCorner<R, C>()) , m_b(mat.template topRightCorner<R, 1>())
32 Пустое тело функции.
```

<a id="sym-499021"></a>

## DiffDataAffine::DiffDataAffine

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/DiffDataAffine.h, строка 34 · function

```
DiffDataAffine::DiffDataAffine(const DiffDataMatrix<T,R,C> & A,const DiffDataMatrix<T,R,1> & b)
```

AST · строки 34–37

```
35 Инициализирует — : m_A(A) , m_b(b)
37 Пустое тело функции.
```

<a id="sym-499022"></a>

## DiffDataAffine::DiffDataAffine

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/DiffDataAffine.h, строка 39 · function

```
DiffDataAffine::DiffDataAffine(DiffDataMatrix<T,R,C> && A,DiffDataMatrix<T,R,1> && b)
```

AST · строки 39–42

```
40 Инициализирует — : m_A(std::move(A)) , m_b(std::move(b))
42 Пустое тело функции.
```

<a id="sym-499023"></a>

## DiffDataAffine::DiffDataAffine

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/DiffDataAffine.h, строка 44 · function

```
DiffDataAffine::DiffDataAffine(const Affine<T,R,C> & aff)
```

AST · строки 44–46

```
45 Инициализирует — : DiffDataAffine(aff.Matrix())
46 Пустое тело функции.
```

<a id="sym-499024"></a>

## DiffDataAffine::DiffDataAffine

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/DiffDataAffine.h, строка 48 · prototype

```
DiffDataAffine::DiffDataAffine(const DiffDataAffine & aff)
```

Явное объявление · строки 48–48

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-499025"></a>

## DiffDataAffine::DiffDataAffine

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/DiffDataAffine.h, строка 49 · prototype

```
DiffDataAffine::DiffDataAffine(DiffDataAffine && aff)
```

Явное объявление · строки 49–49

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-499026"></a>

## DiffDataAffine::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/DiffDataAffine.h, строка 50 · prototype

```
DiffDataAffine & DiffDataAffine::operator =(const DiffDataAffine & aff)
```

Явное объявление · строки 50–50

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-499027"></a>

## DiffDataAffine::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/DiffDataAffine.h, строка 51 · prototype

```
DiffDataAffine & DiffDataAffine::operator =(DiffDataAffine && aff)
```

Явное объявление · строки 51–51

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-499028"></a>

## DiffDataAffine::Clone

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/DiffDataAffine.h, строка 54 · function

```
DiffDataAffine DiffDataAffine::Clone() const
```

AST · строки 54–54

```
54 Возвращает DiffDataAffine(m_A.Clone(), m_b.Clone())
```

<a id="sym-499029"></a>

## DiffDataAffine::Multiply

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/DiffDataAffine.h, строка 58 · function

```
DiffDataAffine DiffDataAffine::Multiply(const DiffDataAffine & other) const
```

AST · строки 58–67

```
60 Объявляет — MatrixMultiplyFunction<T> multiplyFunction;
63 Объявляет — DiffDataMatrix<T, R, C> newA = multiplyFunction.DenseMatrixMatrixMultiply(m_A, other.m_A);
65 Объявляет — DiffDataMatrix<T, R, 1> newb = multiplyFunction.DenseMatrixMatrixMultiply(m_A, other.m_b) + m_b;
66 Возвращает DiffDataAffine(std::move(newA), std::move(newb))
```

<a id="sym-499030"></a>

## DiffDataAffine::operator *

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/DiffDataAffine.h, строка 69 · function

```
DiffDataAffine DiffDataAffine::operator *(const DiffDataAffine & aff) const
```

Возвращает результат Multiply с аргументами aff. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает Multiply(aff)
```

<a id="sym-499031"></a>

## DiffDataAffine::FromTranslation

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/DiffDataAffine.h, строка 74 · function

```
DiffDataAffine DiffDataAffine::FromTranslation(const DiffDataMatrix<T,R,1> & translation)
```

AST · строки 74–80

```
76 Объявляет — DiffDataMatrix<T, R, C> linear(Eigen::Matrix<T, R, C>::Identity());
77 Объявляет — DiffDataMatrix<T, R, 1> translationMatrix(R, 1, DiffData<T>(std::move(translation.Value()), translation.JacobianPtr()));
79 Возвращает DiffDataAffine(std::move(linear), std::move(translationMatrix))
```

<a id="sym-499032"></a>

## DiffDataAffine::Transform

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/DiffDataAffine.h, строка 83 · function

```
DiffDataMatrix<T,R,-1> DiffDataAffine::Transform(const DiffDataMatrix<T,C,-1> & matX) const
```

AST · строки 83–91

```
85 Объявляет — MatrixMultiplyFunction<T> multiplyFunction;
86 Объявляет — ColwiseAddFunction<T> colwiseAddFunction;
88 Объявляет — DiffDataMatrix<T, R, -1> matY = multiplyFunction.DenseMatrixMatrixMultiply(m_A, matX);
90 Возвращает colwiseAddFunction.colwiseAddFunction(matY, m_b)
```

<a id="sym-499033"></a>

## DiffDataAffine::Matrix

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/DiffDataAffine.h, строка 94 · function

```
Eigen::Matrix<T,R+1,C+1> DiffDataAffine::Matrix() const
```

AST · строки 94–102

```
96 Объявляет — Eigen::Matrix<T, R + 1, C + 1> mat;
97 Записывает в mat.template topLeftCorner<R, C>() значение m_A.Matrix()
98 Записывает в mat.template topRightCorner<R, 1>() значение m_b.Matrix()
99 Вызывает mat.bottomRows(1).setZero()
100 Записывает в mat(R, C) значение T(1.0)
101 Возвращает mat
```

<a id="sym-499034"></a>

## DiffDataAffine::Affine

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/DiffDataAffine.h, строка 104 · function

```
TITAN_NAMESPACE::Affine<T,R,C> DiffDataAffine::Affine() const
```

AST · строки 104–111

```
106 Объявляет — TITAN_NAMESPACE::Affine<T, R, C> aff;
107 Вызывает aff.SetLinear(m_A.Matrix())
108 Вызывает aff.SetTranslation(m_b.Matrix())
110 Возвращает aff
```

<a id="sym-499035"></a>

## DiffDataAffine::HasJacobian

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/DiffDataAffine.h, строка 113 · function

```
bool DiffDataAffine::HasJacobian() const
```

AST · строки 113–116

```
115 Возвращает m_A.HasJacobian() || m_b.HasJacobian()
```

<a id="sym-499036"></a>

## DiffDataAffine::Linear

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/DiffDataAffine.h, строка 118 · function

```
const DiffDataMatrix<T,R,C> & DiffDataAffine::Linear() const
```

Границы Ctags · строки 118–118

```
118 Возвращает m_A
```

<a id="sym-499037"></a>

## DiffDataAffine::Linear

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/DiffDataAffine.h, строка 119 · function

```
DiffDataMatrix<T,R,C> & DiffDataAffine::Linear()
```

Границы Ctags · строки 119–119

```
119 Возвращает m_A
```

<a id="sym-499038"></a>

## DiffDataAffine::Translation

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/DiffDataAffine.h, строка 120 · function

```
const DiffDataMatrix<T,R,1> & DiffDataAffine::Translation() const
```

Границы Ctags · строки 120–120

```
120 Возвращает m_b
```

<a id="sym-499039"></a>

## DiffDataAffine::Translation

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/DiffDataAffine.h, строка 121 · function

```
DiffDataMatrix<T,R,1> & DiffDataAffine::Translation()
```

Границы Ctags · строки 121–121

```
121 Возвращает m_b
```

<a id="sym-499040"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/DualQuaternion.h, строка 9 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 9–41

```
29 Вызывает CARBON_PRECONDITION(dq.rows() == 8, "dual quaternion must be a vector of size 8")
30 Объявляет — const std::vector<T> abses { std::abs(dq[0]), std::abs(dq[1]), std::abs(dq[2]), std::abs(dq[3]) };
31 Объявляет — const size_t max_i = std::max_element(abses.cbegin(), abses.cend()) - abses.cbegin();
32 Объявляет — const T max = dq[max_i];
33 Если (max > 0)
35   Возвращает dq
37 Иначе
39   Возвращает -dq
```

<a id="sym-499041"></a>

## IdentityDq

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/DualQuaternion.h, строка 44 · function

```
Vector<T> IdentityDq()
```

AST · строки 44–50

```
46 Объявляет — Vector<T> dq(8);
47 Вызывает dq.setZero()
48 Записывает в dq(3) значение T(1)
49 Возвращает dq
```

<a id="sym-499042"></a>

## MatrixOfQuaternionPreMultiplication

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/DualQuaternion.h, строка 53 · function

```
Eigen::Matrix4<T> MatrixOfQuaternionPreMultiplication(const Eigen::Vector4<T> & q)
```

AST · строки 53–61

```
55 Объявляет — Eigen::Matrix4<T> Q;
56 Операция — Q << q[3], -q[2], q[1], q[0], q[2], q[3], -q[0], q[1], -q[1], q[0], q[3], q[2], -q[0], -q[1], -q[2], q[3]
60 Возвращает Q
```

<a id="sym-499043"></a>

## MatrixOfQuaternionPostMultiplication

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/DualQuaternion.h, строка 64 · function

```
Eigen::Matrix4<T> MatrixOfQuaternionPostMultiplication(const Eigen::Vector4<T> & q)
```

AST · строки 64–72

```
66 Объявляет — Eigen::Matrix4<T> Q;
67 Операция — Q << q[3], q[2], -q[1], q[0], -q[2], q[3], q[0], q[1], q[1], -q[0], q[3], q[2], -q[0], -q[1], -q[2], q[3]
71 Возвращает Q
```

<a id="sym-499044"></a>

## MatrixOfDualQuaternionPreMultiplication

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/DualQuaternion.h, строка 75 · function

```
Eigen::Matrix<T,8,8> MatrixOfDualQuaternionPreMultiplication(const Vector<T> & dq)
```

AST · строки 75–88

```
77 Вызывает CARBON_ASSERT(dq.rows() == 8, "Size of dual quaternion must be 8")
78 Объявляет — const Eigen::Vector4<T> p = dq.block(0, 0, 4, 1);
79 Объявляет — const Eigen::Vector4<T> q = dq.block(4, 0, 4, 1);
80 Объявляет — const Eigen::Matrix4<T> Q_p = MatrixOfQuaternionPreMultiplication(p);
81 Объявляет — const Eigen::Matrix4<T> Q_q = MatrixOfQuaternionPreMultiplication(q);
82 Объявляет — Eigen::Matrix<T, 8, 8> S;
83 Записывает в S.block(0, 0, 4, 4) значение Q_p
84 Вызывает S.block(0, 4, 4, 4).setZero()
85 Записывает в S.block(4, 0, 4, 4) значение Q_q
86 Записывает в S.block(4, 4, 4, 4) значение Q_p
87 Возвращает S
```

<a id="sym-499045"></a>

## MatrixOfDualQuaternionPostMultiplication

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/DualQuaternion.h, строка 91 · function

```
Eigen::Matrix<T,8,8> MatrixOfDualQuaternionPostMultiplication(const Vector<T> & dq)
```

AST · строки 91–104

```
93 Вызывает CARBON_ASSERT(dq.rows() == 8, "Size of dual quaternion must be 8")
94 Объявляет — const Eigen::Vector4<T> p = dq.block(0, 0, 4, 1);
95 Объявляет — const Eigen::Vector4<T> q = dq.block(4, 0, 4, 1);
96 Объявляет — const Eigen::Matrix4<T> Q_p = MatrixOfQuaternionPostMultiplication(p);
97 Объявляет — const Eigen::Matrix4<T> Q_q = MatrixOfQuaternionPostMultiplication(q);
98 Объявляет — Eigen::Matrix<T, 8, 8> S;
99 Записывает в S.block(0, 0, 4, 4) значение Q_p
100 Вызывает S.block(0, 4, 4, 4).setZero()
101 Записывает в S.block(4, 0, 4, 4) значение Q_q
102 Записывает в S.block(4, 4, 4, 4) значение Q_p
103 Возвращает S
```

<a id="sym-499046"></a>

## DualQuaternionToRotationMatrix

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/DualQuaternion.h, строка 107 · function

```
Eigen::Matrix3<T> DualQuaternionToRotationMatrix(const Vector<T> & dq)
```

AST · строки 107–120

```
109 Вызывает CARBON_PRECONDITION(dq.rows() == 8, "dual quaternion must be a vector of size 8")
111 Если (NORMALIZE)
113   Объявляет — const Vector<T> dqN = DualQuaternionNormalize(dq);
114   Возвращает QuaternionToRotationMatrix<T, false>(Vector<T>(dqN.block(0, 0, 4, 1)))
116 Иначе
118   Возвращает QuaternionToRotationMatrix<T, false>(Vector<T>(dq.block(0, 0, 4, 1)))
```

<a id="sym-499047"></a>

## DualQuaternionToTranslationVector

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/DualQuaternion.h, строка 123 · function

```
Eigen::Vector3<T> DualQuaternionToTranslationVector(const Vector<T> & dq)
```

AST · строки 123–142

```
125 Вызывает CARBON_PRECONDITION(dq.rows() == 8, "dual quaternion must be a vector of size 8")
127 Если (NORMALIZE)
129   Объявляет — const Vector<T> dqN = DualQuaternionNormalize(dq);
130   Объявляет — const Eigen::Vector4<T> p = dqN.block(0, 0, 4, 1);
131   Объявляет — const Eigen::Vector4<T> q = dqN.block(4, 0, 4, 1);
132   Объявляет — const Eigen::Vector4<T> result = T(2) * QuaternionMultiplication<T, false>(q, QuaternionInverse<T, false>(p));
133   Возвращает Eigen::Vector3<T>(result[0], result[1], result[2])
135 Иначе
137   Объявляет — const Eigen::Vector4<T> p = dq.block(0, 0, 4, 1);
138   Объявляет — const Eigen::Vector4<T> q = dq.block(4, 0, 4, 1);
139   Объявляет — const Eigen::Vector4<T> result = T(2) * QuaternionMultiplication<T, false>(q, QuaternionInverse<T, false>(p));
140   Возвращает Eigen::Vector3<T>(result[0], result[1], result[2])
```

<a id="sym-499048"></a>

## RotationMatrixTranslationVectorToDualQuaternion

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/DualQuaternion.h, строка 145 · function

```
Vector<T> RotationMatrixTranslationVectorToDualQuaternion(const Eigen::Matrix3<T> & R,const Eigen::Vector3<T> & t)
```

AST · строки 145–154

```
147 Объявляет — const Eigen::Vector4<T> tExt(t[0], t[1], t[2], T(0));
148 Объявляет — Vector<T> result(8, 1);
149 Объявляет — const Eigen::Vector4<T> p = Eigen::Quaternion<T>(R).coeffs();
150 Объявляет — const Eigen::Vector4<T> q = T(0.5) * QuaternionMultiplication<T, false>(tExt, p);
151 Записывает в result.block(0, 0, 4, 1) значение p
152 Записывает в result.block(4, 0, 4, 1) значение q
153 Возвращает result
```

<a id="sym-499049"></a>

## TranslationVectorToDualQuaternion

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/DualQuaternion.h, строка 157 · function

```
Vector<T> TranslationVectorToDualQuaternion(const Eigen::Vector3<T> & t)
```

AST · строки 157–161

```
159 Объявляет — Eigen::Matrix3<T> R = Eigen::Matrix3<T>::Identity();
160 Возвращает RotationMatrixTranslationVectorToDualQuaternion<T>(R, t)
```

<a id="sym-499050"></a>

## DualQuaternionNorm

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/DualQuaternion.h, строка 164 · function

```
Eigen::Vector2<T> DualQuaternionNorm(const Vector<T> & dq)
```

AST · строки 164–181

```
166 Вызывает CARBON_PRECONDITION(dq.rows() == 8, "dual quaternion must be a vector of size 8")
168 Объявляет — const T px = dq(0);
169 Объявляет — const T py = dq(1);
170 Объявляет — const T pz = dq(2);
171 Объявляет — const T pw = dq(3);
172 Объявляет — const T qx = dq(4);
173 Объявляет — const T qy = dq(5);
174 Объявляет — const T qz = dq(6);
175 Объявляет — const T qw = dq(7);
177 Объявляет — const T pNorm = std::sqrt(px * px + py * py + pz * pz + pw * pw);
178 Объявляет — const T dual = (px * qx + py * qy + pz * qz + pw * qw) / pNorm;
180 Возвращает Eigen::Vector2<T>(pNorm, dual)
```

<a id="sym-499051"></a>

## DualQuaternionNormalize

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/DualQuaternion.h, строка 185 · function

```
Vector<T> DualQuaternionNormalize(const Vector<T> & dq)
```

AST · строки 185–214

```
187 Вызывает CARBON_PRECONDITION(dq.rows() == 8, "dual quaternion must be a vector of size 8")
189 Объявляет — const T px = dq(0);
190 Объявляет — const T py = dq(1);
191 Объявляет — const T pz = dq(2);
192 Объявляет — const T pw = dq(3);
193 Объявляет — const T qx = dq(4);
194 Объявляет — const T qy = dq(5);
195 Объявляет — const T qz = dq(6);
196 Объявляет — const T qw = dq(7);
198 Объявляет — const T oneOverNormP = T(1) / std::sqrt(px * px + py * py + pz * pz + pw * pw);
199 Объявляет — const T pDotQOverNormP3 = (px * qx + py * qy + pz * qz + pw * qw) * oneOverNormP * oneOverNormP * oneOverNormP;
201 Объявляет — Vector<T> normalized(8, 1);
203 Записывает в normalized.coeffRef(0) значение px * oneOverNormP
204 Записывает в normalized.coeffRef(1) значение py * oneOverNormP
205 Записывает в normalized.coeffRef(2) значение pz * oneOverNormP
206 Записывает в normalized.coeffRef(3) значение pw * oneOverNormP
208 Записывает в normalized.coeffRef(4) значение qx * oneOverNormP - px * pDotQOverNormP3
209 Записывает в normalized.coeffRef(5) значение qy * oneOverNormP - py * pDotQOverNormP3
210 Записывает в normalized.coeffRef(6) значение qz * oneOverNormP - pz * pDotQOverNormP3
211 Записывает в normalized.coeffRef(7) значение qw * oneOverNormP - pw * pDotQOverNormP3
213 Возвращает normalized
```

<a id="sym-499052"></a>

## DualQuaternionQuatConjugate

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/DualQuaternion.h, строка 217 · function

```
Vector<T> DualQuaternionQuatConjugate(const Vector<T> & dq)
```

AST · строки 217–230

```
219 Вызывает CARBON_PRECONDITION(dq.rows() == 8, "dual quaternion must be a vector of size 8")
221 Объявляет — Vector<T> result(8);
222 Операция — result << -dq[0], -dq[1], -dq[2], dq[3], -dq[4], -dq[5], -dq[6], dq[7]
224 Если (NORMALIZE)
226   Записывает в result значение DualQuaternionNormalize(result)
229 Возвращает result
```

<a id="sym-499053"></a>

## DualQuaternionDualQuatConjugate

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/DualQuaternion.h, строка 233 · function

```
Vector<T> DualQuaternionDualQuatConjugate(const Vector<T> & dq)
```

AST · строки 233–246

```
235 Вызывает CARBON_PRECONDITION(dq.rows() == 8, "dual quaternion must be a vector of size 8")
237 Объявляет — Vector<T> result(8);
238 Операция — result << -dq[0], -dq[1], -dq[2], dq[3], dq[4], dq[5], dq[6], -dq[7]
240 Если (NORMALIZE)
242   Возвращает DualQuaternionNormalize(Vector<T>(result))
245 Возвращает result
```

<a id="sym-499054"></a>

## DualQuaternionMultiplication

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/DualQuaternion.h, строка 249 · function

```
Vector<T> DualQuaternionMultiplication(const Vector<T> & dq1,const Vector<T> & dq2)
```

AST · строки 249–278

```
251 Вызывает CARBON_PRECONDITION(dq1.rows() == 8, "dual quaternion must be a vector of size 8")
252 Вызывает CARBON_PRECONDITION(dq2.rows() == 8, "dual quaternion must be a vector of size 8")
254 Объявляет — Eigen::Vector4<T> p1, p2, q1, q2;
256 Если (NORMALIZE)
258   Объявляет — const Vector<T> dq1N = DualQuaternionNormalize(dq1);
259   Объявляет — const Vector<T> dq2N = DualQuaternionNormalize(dq2);
261   Записывает в p1 значение dq1N.block(0, 0, 4, 1)
262   Записывает в p2 значение dq2N.block(0, 0, 4, 1)
263   Записывает в q1 значение dq1N.block(4, 0, 4, 1)
264   Записывает в q2 значение dq2N.block(4, 0, 4, 1)
266 Иначе
268   Записывает в p1 значение dq1.block(0, 0, 4, 1)
269   Записывает в p2 значение dq2.block(0, 0, 4, 1)
270   Записывает в q1 значение dq1.block(4, 0, 4, 1)
271   Записывает в q2 значение dq2.block(4, 0, 4, 1)
274 Объявляет — Vector<T> result(8, 1);
275 Записывает в result.block(0, 0, 4, 1) значение QuaternionMultiplication<T, false>(p1, p2)
276 Записывает в result.block(4, 0, 4, 1) значение QuaternionMultiplication<T, false>(p1, q2) + QuaternionMultiplication<T, false>(q1, p2)
277 Возвращает result
```

<a id="sym-499055"></a>

## DualQuaternionVectorTransform

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/DualQuaternion.h, строка 281 · function

```
Eigen::Vector3<T> DualQuaternionVectorTransform(const Eigen::Vector3<T> & p,const Vector<T> & dq)
```

AST · строки 281–302

```
283 Вызывает CARBON_PRECONDITION(dq.rows() == 8, "dual quaternion must be a vector of size 8")
285 Объявляет — const Vector<T> pExt = Eigen::Matrix<T, 8, 1>{ T(0), T(0), T(0), T(1), p[0], p[1], p[2], T(0) };
286 Объявляет — Vector<T> result(8, 1);
288 Если (NORMALIZE)
290   Объявляет — const Vector<T> dqN = DualQuaternionNormalize(dq);
291   Объявляет — const Vector<T> dqNConj = DualQuaternionDualQuatConjugate<T, false>(dqN);
292   Записывает в result значение DualQuaternionMultiplication<T, false>(dqN, DualQuaternionMultiplication<T, false>(pExt, dqNConj))
294 Иначе
296   Объявляет — const Vector<T> dqConj = DualQuaternionDualQuatConjugate<T, false>(dq);
297   Записывает в result значение DualQuaternionMultiplication<T, false>(dq, DualQuaternionMultiplication<T, false>(pExt, dqConj))
300 Вызывает ASSERT_VALID_DQ_RESULT(dq, result)
301 Возвращает Eigen::Vector3<T>(result[4], result[5], result[6])
```

<a id="sym-499056"></a>

## DualQuaternionShapeTransform

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/DualQuaternion.h, строка 305 · function

```
Eigen::Matrix<T,3,-1> DualQuaternionShapeTransform(const Eigen::Matrix<T,3,-1> & shape,const Vector<T> & dq)
```

AST · строки 305–316

```
307 Вызывает CARBON_PRECONDITION(dq.rows() == 8, "dual quaternion must be a vector of size 8")
309 Объявляет — const int nVertices = static_cast<int>(shape.cols());
310 Объявляет — Eigen::Matrix<T, 3, -1> result(3, nVertices);
311 Цикл — for (int i = 0; i < nVertices; ++i)
313   Записывает в result.col(i) значение DualQuaternionVectorTransform<T, false>(shape.col(i), dq)
315 Возвращает result
```

<a id="sym-499057"></a>

## DualQuaternionToAffineMatrix

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/DualQuaternion.h, строка 319 · function

```
Eigen::Matrix<T,4,4> DualQuaternionToAffineMatrix(const Vector<T> & dq)
```

AST · строки 319–329

```
321 Вызывает CARBON_PRECONDITION(dq.rows() == 8, "dual quaternion must be a vector of size 8")
323 Объявляет — Eigen::Matrix<T, 4, 4> m;
324 Вызывает m.setZero()
325 Записывает в m.block(0, 0, 3, 3) значение DualQuaternionToRotationMatrix<T, false>(dq)
326 Записывает в m.block(0, 3, 3, 1) значение DualQuaternionToTranslationVector<T, false>(dq)
327 Записывает в m(3, 3) значение T(1)
328 Возвращает m
```

<a id="sym-499058"></a>

## AffineMatrixToDualQuaternion

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/DualQuaternion.h, строка 332 · function

```
Vector<T> AffineMatrixToDualQuaternion(const Eigen::Matrix<T,4,4> & m)
```

AST · строки 332–337

```
334 Объявляет — const Eigen::Matrix<T, 3, 3> R = m.block(0, 0, 3, 3);
335 Объявляет — const Eigen::Vector3<T> t = m.block(0, 3, 3, 1);
336 Возвращает RotationMatrixTranslationVectorToDualQuaternion<T>(R, t)
```

<a id="sym-499059"></a>

## DualQuaternionVariable::DualQuaternionVariable

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/DualQuaternionVariable.h, строка 24 · function

```
DualQuaternionVariable::DualQuaternionVariable()
```

AST · строки 24–26

```
25 Инициализирует — : VectorVariable<T>(/*size=*/8)
26 Пустое тело функции.
```

<a id="sym-499060"></a>

## DualQuaternionVariable::DualQuaternionVariable

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/DualQuaternionVariable.h, строка 28 · function

```
DualQuaternionVariable::DualQuaternionVariable(const Vector<T> & value)
```

AST · строки 28–33

```
29 Инициализирует — : VectorVariable<T>(/*size=*/8)
31 Вызывает CARBON_ASSERT(value.rows() == 8, "Dual quaternion must have 8 elements")
32 Вызывает this->Set(value)
```

<a id="sym-499061"></a>

## DualQuaternionVariable::RealJacobian

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/DualQuaternionVariable.h, строка 35 · function

```
bool DualQuaternionVariable::RealJacobian()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 35–38

```
37 Возвращает true
```

<a id="sym-499062"></a>

## DualQuaternionVariable::SetIdentity

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/DualQuaternionVariable.h, строка 40 · function

```
void DualQuaternionVariable::SetIdentity()
```

AST · строки 40–45

```
42 Объявляет — Vector<T> value(8);
43 Операция — value << T(0), T(0), T(0), T(1), T(0), T(0), T(0), T(0)
44 Вызывает Set(value)
```

<a id="sym-499063"></a>

## DualQuaternionVariable::CalculateLocalJacobianMatrix

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/DualQuaternionVariable.h, строка 48 · function

```
SparseMatrixConstPtr<T> DualQuaternionVariable::CalculateLocalJacobianMatrix()
```

AST · строки 48–61

```
50 Если (this->ConstantIndices().size() > 0)
52   Вызывает CARBON_CRITICAL("DualQuaternionVariable does not support partial contant indices")
55 Объявляет — const int Rows = this->OutputDimension();
56 Объявляет — const int Cols = this->UpdateDimension();
57 Вызывает CARBON_ASSERT(Rows == 8, "invalid jacobian row size")
58 Вызывает CARBON_ASSERT(Cols == 8, "invalid jacobian column size")
60 Возвращает std::make_shared<SparseMatrix<T>>(DualQuaternionNormalizationJacobian<T>(this->Value()))
```

<a id="sym-499064"></a>

## DualQuaternionVariable::ProjectToManifold

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/DualQuaternionVariable.h, строка 63 · function

```
void DualQuaternionVariable::ProjectToManifold(Vector<T> & value)
```

AST · строки 63–66

```
65 Записывает в value значение DualQuaternionNormalize(value)
```

<a id="sym-499065"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/EulerAngles.h, строка 9 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 9–27

```
14 Объявляет — const T c = cos(angleInRadians);
15 Объявляет — const T s = sin(angleInRadians);
16 Объявляет — Eigen::Matrix<T, 3, 3> R;
17 Записывает в R.coeffRef(0, 0) значение 1
18 Записывает в R.coeffRef(1, 0) значение 0
19 Записывает в R.coeffRef(2, 0) значение 0
20 Записывает в R.coeffRef(0, 1) значение 0
21 Записывает в R.coeffRef(1, 1) значение c
22 Записывает в R.coeffRef(2, 1) значение s
23 Записывает в R.coeffRef(0, 2) значение 0
24 Записывает в R.coeffRef(1, 2) значение -s
25 Записывает в R.coeffRef(2, 2) значение c
26 Возвращает R
```

<a id="sym-499066"></a>

## EulerY

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/EulerAngles.h, строка 30 · function

```
Eigen::Matrix<T,3,3> EulerY(const T angleInRadians)
```

AST · строки 30–45

```
32 Объявляет — const T c = cos(angleInRadians);
33 Объявляет — const T s = sin(angleInRadians);
34 Объявляет — Eigen::Matrix<T, 3, 3> R;
35 Записывает в R.coeffRef(0, 0) значение c
36 Записывает в R.coeffRef(1, 0) значение 0
37 Записывает в R.coeffRef(2, 0) значение -s
38 Записывает в R.coeffRef(0, 1) значение 0
39 Записывает в R.coeffRef(1, 1) значение 1
40 Записывает в R.coeffRef(2, 1) значение 0
41 Записывает в R.coeffRef(0, 2) значение s
42 Записывает в R.coeffRef(1, 2) значение 0
43 Записывает в R.coeffRef(2, 2) значение c
44 Возвращает R
```

<a id="sym-499067"></a>

## EulerZ

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/EulerAngles.h, строка 48 · function

```
Eigen::Matrix<T,3,3> EulerZ(const T angleInRadians)
```

AST · строки 48–63

```
50 Объявляет — const T c = cos(angleInRadians);
51 Объявляет — const T s = sin(angleInRadians);
52 Объявляет — Eigen::Matrix<T, 3, 3> R;
53 Записывает в R.coeffRef(0, 0) значение c
54 Записывает в R.coeffRef(1, 0) значение s
55 Записывает в R.coeffRef(2, 0) значение 0
56 Записывает в R.coeffRef(0, 1) значение -s
57 Записывает в R.coeffRef(1, 1) значение c
58 Записывает в R.coeffRef(2, 1) значение 0
59 Записывает в R.coeffRef(0, 2) значение 0
60 Записывает в R.coeffRef(1, 2) значение 0
61 Записывает в R.coeffRef(2, 2) значение 1
62 Возвращает R
```

<a id="sym-499068"></a>

## RotationMatrixToEulerXYZ

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/EulerAngles.h, строка 67 · function

```
Eigen::Vector3<T> RotationMatrixToEulerXYZ(const Eigen::Matrix<T,3,3> & R)
```

AST · строки 67–89

```
69 Объявляет — Eigen::Vector3<T> angles = R.eulerAngles(2, 1, 0);
71 Объявляет — auto wrapToPi = [](T angle) { return std::remainder(angle, T(2 * CARBON_PI)); };
74 Если (angles[1] != T(0))
76   Объявляет — const T sign = angles[1] > T(0) ? T(1) : T(-1);
77   Объявляет — Eigen::Vector3<T> alt;
78   Записывает в alt[0] значение wrapToPi(angles[0] - T(CARBON_PI))
79   Записывает в alt[1] значение sign * T(CARBON_PI) - angles[1]
80   Записывает в alt[2] значение wrapToPi(angles[2] - T(CARBON_PI))
81   Если (alt.cwiseAbs().sum() < angles.cwiseAbs().sum())
83     Записывает в angles значение alt
88 Возвращает Eigen::Vector3<T>(angles[2], angles[1], angles[0])
```

<a id="sym-499069"></a>

## RotationMatrixToEulerXYZ::__anon62db12a80102

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/EulerAngles.h, строка 71 · function

```
RotationMatrixToEulerXYZ::__anon62db12a80102(T angle)
```

Лямбда AST · строки 71–71

```
71 Захват лямбды — []
71 Возвращает std::remainder(angle, T(2 * CARBON_PI))
```

<a id="sym-499070"></a>

## EulerXYZ

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/EulerAngles.h, строка 96 · function

```
Eigen::Matrix<T,3,3> EulerXYZ(const T rx,const T ry,const T rz)
```

AST · строки 96–120

```
98 Объявляет — Eigen::Matrix<T, 3, 3> m;
100 Объявляет — const T srx = sin(rx);
101 Объявляет — const T crx = cos(rx);
102 Объявляет — const T sry = sin(ry);
103 Объявляет — const T cry = cos(ry);
104 Объявляет — const T srz = sin(rz);
105 Объявляет — const T crz = cos(rz);
107 Записывает в m(0, 0) значение cry * crz
108 Записывает в m(1, 0) значение cry * srz
109 Записывает в m(2, 0) значение -sry
111 Записывает в m(0, 1) значение (srx * sry * crz - crx * srz)
112 Записывает в m(1, 1) значение (crx * crz + srx * sry * srz)
113 Записывает в m(2, 1) значение srx * cry
115 Записывает в m(0, 2) значение (srx * srz + crx * sry * crz)
116 Записывает в m(1, 2) значение (crx * sry * srz - srx * crz)
117 Записывает в m(2, 2) значение crx * cry
119 Возвращает m
```

<a id="sym-499071"></a>

## EulerXYZ

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/EulerAngles.h, строка 123 · function

```
Eigen::Matrix<T,3,3> EulerXYZ(const Eigen::Vector3<T> & angles)
```

AST · строки 123–126

```
125 Возвращает EulerXYZ<T>(angles[0], angles[1], angles[2])
```

<a id="sym-499072"></a>

## EulerXYZJacobian

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/EulerAngles.h, строка 131 · function

```
SparseMatrix<T> EulerXYZJacobian(const T rx,const T ry,const T rz)
```

AST · строки 131–181

```
133 Объявляет — SparseMatrix<T> J;
134 Вызывает J.resize(9, 3)
136 Объявляет — const int irx = 0;
137 Объявляет — const int iry = 1;
138 Объявляет — const int irz = 2;
140 Объявляет — const T srx = sin(rx);
141 Объявляет — const T crx = cos(rx);
142 Объявляет — const T sry = sin(ry);
143 Объявляет — const T cry = cos(ry);
144 Объявляет — const T srz = sin(rz);
145 Объявляет — const T crz = cos(rz);
148 Записывает в J.insert(0, iry) значение (-sry * crz)
149 Записывает в J.insert(0, irz) значение (-cry * srz)
151 Записывает в J.insert(1, iry) значение (-sry * srz)
152 Записывает в J.insert(1, irz) значение (cry * crz)
154 Записывает в J.insert(2, iry) значение (-cry)
156 Записывает в J.insert(3, irx) значение (crx * sry * crz + srx * srz)
157 Записывает в J.insert(3, iry) значение (srx * cry * crz)
158 Записывает в J.insert(3, irz) значение (-srx * sry * srz - crx * crz)
160 Записывает в J.insert(4, irx) значение (-srx * crz + crx * sry * srz)
161 Записывает в J.insert(4, iry) значение (srx * cry * srz)
162 Записывает в J.insert(4, irz) значение (-crx * srz + srx * sry * crz)
164 Записывает в J.insert(5, irx) значение (crx * cry)
165 Записывает в J.insert(5, iry) значение (-srx * sry)
167 Записывает в J.insert(6, irx) значение (crx * srz - srx * sry * crz)
168 Записывает в J.insert(6, iry) значение (crx * cry * crz)
169 Записывает в J.insert(6, irz) значение (srx * crz - crx * sry * srz)
171 Записывает в J.insert(7, irx) значение (-srx * sry * srz - crx * crz)
172 Записывает в J.insert(7, iry) значение (crx * cry * srz)
173 Записывает в J.insert(7, irz) значение (crx * sry * crz + srx * srz)
175 Записывает в J.insert(8, irx) значение (-srx * cry)
176 Записывает в J.insert(8, iry) значение (-crx * sry)
178 Вызывает J.makeCompressed()
180 Возвращает J
```

<a id="sym-499073"></a>

## EulerXYZJacobianDense

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/EulerAngles.h, строка 185 · function

```
Eigen::Matrix<T,9,3,Eigen::RowMajor> EulerXYZJacobianDense(const T rx,const T ry,const T rz)
```

AST · строки 185–232

```
187 Объявляет — Eigen::Matrix<T, 9, 3, Eigen::RowMajor> J = Eigen::Matrix<T, 9, 3, Eigen::RowMajor>::Zero();
189 Объявляет — const int irx = 0;
190 Объявляет — const int iry = 1;
191 Объявляет — const int irz = 2;
193 Объявляет — const T srx = sin(rx);
194 Объявляет — const T crx = cos(rx);
195 Объявляет — const T sry = sin(ry);
196 Объявляет — const T cry = cos(ry);
197 Объявляет — const T srz = sin(rz);
198 Объявляет — const T crz = cos(rz);
201 Записывает в J(0, iry) значение (-sry * crz)
202 Записывает в J(0, irz) значение (-cry * srz)
204 Записывает в J(1, iry) значение (-sry * srz)
205 Записывает в J(1, irz) значение (cry * crz)
207 Записывает в J(2, iry) значение (-cry)
209 Записывает в J(3, irx) значение (crx * sry * crz + srx * srz)
210 Записывает в J(3, iry) значение (srx * cry * crz)
211 Записывает в J(3, irz) значение (-srx * sry * srz - crx * crz)
213 Записывает в J(4, irx) значение (-srx * crz + crx * sry * srz)
214 Записывает в J(4, iry) значение (srx * cry * srz)
215 Записывает в J(4, irz) значение (-crx * srz + srx * sry * crz)
217 Записывает в J(5, irx) значение (crx * cry)
218 Записывает в J(5, iry) значение (-srx * sry)
220 Записывает в J(6, irx) значение (crx * srz - srx * sry * crz)
221 Записывает в J(6, iry) значение (crx * cry * crz)
222 Записывает в J(6, irz) значение (srx * crz - crx * sry * srz)
224 Записывает в J(7, irx) значение (-srx * sry * srz - crx * crz)
225 Записывает в J(7, iry) значение (crx * cry * srz)
226 Записывает в J(7, irz) значение (crx * sry * crz + srx * srz)
228 Записывает в J(8, irx) значение (-srx * cry)
229 Записывает в J(8, iry) значение (-crx * sry)
231 Возвращает J
```

<a id="sym-499074"></a>

## EulerXYZAndScale

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/EulerAngles.h, строка 241 · function

```
Eigen::Matrix<T,3,3> EulerXYZAndScale(const T rx,const T ry,const T rz,const T sx,const T sy,const T sz)
```

AST · строки 241–265

```
243 Объявляет — Eigen::Matrix<T, 3, 3> m;
245 Объявляет — const T srx = sin(rx);
246 Объявляет — const T crx = cos(rx);
247 Объявляет — const T sry = sin(ry);
248 Объявляет — const T cry = cos(ry);
249 Объявляет — const T srz = sin(rz);
250 Объявляет — const T crz = cos(rz);
252 Записывает в m(0, 0) значение (cry * crz) * sx
253 Записывает в m(1, 0) значение (cry * srz) * sx
254 Записывает в m(2, 0) значение (-sry) * sx
256 Записывает в m(0, 1) значение (srx * sry * crz - crx * srz) * sy
257 Записывает в m(1, 1) значение (crx * crz + srx * sry * srz) * sy
258 Записывает в m(2, 1) значение (srx * cry) * sy
260 Записывает в m(0, 2) значение (srx * srz + crx * sry * crz) * sz
261 Записывает в m(1, 2) значение (crx * sry * srz - srx * crz) * sz
262 Записывает в m(2, 2) значение (crx * cry) * sz
264 Возвращает m
```

<a id="sym-499075"></a>

## EulerXYZAndScaleJacobian

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/EulerAngles.h, строка 269 · function

```
SparseMatrix<T> EulerXYZAndScaleJacobian(const T rx,const T ry,const T rz,const T sx,const T sy,const T sz)
```

AST · строки 269–331

```
271 Объявляет — SparseMatrix<T> J;
272 Вызывает J.resize(9, 6)
274 Объявляет — const int irx = 0;
275 Объявляет — const int iry = 1;
276 Объявляет — const int irz = 2;
277 Объявляет — const int isx = 3;
278 Объявляет — const int isy = 4;
279 Объявляет — const int isz = 5;
281 Объявляет — const T srx = sin(rx);
282 Объявляет — const T crx = cos(rx);
283 Объявляет — const T sry = sin(ry);
284 Объявляет — const T cry = cos(ry);
285 Объявляет — const T srz = sin(rz);
286 Объявляет — const T crz = cos(rz);
289 Записывает в J.insert(0, iry) значение (-sry * crz) * sx
290 Записывает в J.insert(0, irz) значение (-cry * srz) * sx
291 Записывает в J.insert(0, isx) значение (cry * crz)
293 Записывает в J.insert(1, iry) значение (-sry * srz) * sx
294 Записывает в J.insert(1, irz) значение (cry * crz) * sx
295 Записывает в J.insert(1, isx) значение (cry * srz)
297 Записывает в J.insert(2, iry) значение (-cry) * sx
298 Записывает в J.insert(2, isx) значение (-sry)
300 Записывает в J.insert(3, irx) значение (crx * sry * crz + srx * srz) * sy
301 Записывает в J.insert(3, iry) значение (srx * cry * crz) * sy
302 Записывает в J.insert(3, irz) значение (-srx * sry * srz - crx * crz) * sy
303 Записывает в J.insert(3, isy) значение (srx * sry * crz - crx * srz)
305 Записывает в J.insert(4, irx) значение (-srx * crz + crx * sry * srz) * sy
306 Записывает в J.insert(4, iry) значение (srx * cry * srz) * sy
307 Записывает в J.insert(4, irz) значение (-crx * srz + srx * sry * crz) * sy
308 Записывает в J.insert(4, isy) значение (crx * crz + srx * sry * srz)
310 Записывает в J.insert(5, irx) значение (crx * cry) * sy
311 Записывает в J.insert(5, iry) значение (-srx * sry) * sy
312 Записывает в J.insert(5, isy) значение (srx * cry)
314 Записывает в J.insert(6, irx) значение (crx * srz - srx * sry * crz) * sz
315 Записывает в J.insert(6, iry) значение (crx * cry * crz) * sz
316 Записывает в J.insert(6, irz) значение (srx * crz - crx * sry * srz) * sz
317 Записывает в J.insert(6, isz) значение (srx * srz + crx * sry * crz)
319 Записывает в J.insert(7, irx) значение (-srx * sry * srz - crx * crz) * sz
320 Записывает в J.insert(7, iry) значение (crx * cry * srz) * sz
321 Записывает в J.insert(7, irz) значение (crx * sry * crz + srx * srz) * sz
322 Записывает в J.insert(7, isz) значение (crx * sry * srz - srx * crz)
324 Записывает в J.insert(8, irx) значение (-srx * cry) * sz
325 Записывает в J.insert(8, iry) значение (-crx * sry) * sz
326 Записывает в J.insert(8, isz) значение (crx * cry)
328 Вызывает J.makeCompressed()
330 Возвращает J
```

<a id="sym-499076"></a>

## EulerXYZAndScaleJacobianDense

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/EulerAngles.h, строка 335 · function

```
Eigen::Matrix<T,9,6,Eigen::RowMajor> EulerXYZAndScaleJacobianDense(const T rx,const T ry,const T rz,const T sx,const T sy,const T sz)
```

AST · строки 335–394

```
337 Объявляет — Eigen::Matrix<T, 9, 6, Eigen::RowMajor> J = Eigen::Matrix<T, 9, 6, Eigen::RowMajor>::Zero();
339 Объявляет — const int irx = 0;
340 Объявляет — const int iry = 1;
341 Объявляет — const int irz = 2;
342 Объявляет — const int isx = 3;
343 Объявляет — const int isy = 4;
344 Объявляет — const int isz = 5;
346 Объявляет — const T srx = sin(rx);
347 Объявляет — const T crx = cos(rx);
348 Объявляет — const T sry = sin(ry);
349 Объявляет — const T cry = cos(ry);
350 Объявляет — const T srz = sin(rz);
351 Объявляет — const T crz = cos(rz);
354 Записывает в J(0, iry) значение (-sry * crz) * sx
355 Записывает в J(0, irz) значение (-cry * srz) * sx
356 Записывает в J(0, isx) значение (cry * crz)
358 Записывает в J(1, iry) значение (-sry * srz) * sx
359 Записывает в J(1, irz) значение (cry * crz) * sx
360 Записывает в J(1, isx) значение (cry * srz)
362 Записывает в J(2, iry) значение (-cry) * sx
363 Записывает в J(2, isx) значение (-sry)
365 Записывает в J(3, irx) значение (crx * sry * crz + srx * srz) * sy
366 Записывает в J(3, iry) значение (srx * cry * crz) * sy
367 Записывает в J(3, irz) значение (-srx * sry * srz - crx * crz) * sy
368 Записывает в J(3, isy) значение (srx * sry * crz - crx * srz)
370 Записывает в J(4, irx) значение (-srx * crz + crx * sry * srz) * sy
371 Записывает в J(4, iry) значение (srx * cry * srz) * sy
372 Записывает в J(4, irz) значение (-crx * srz + srx * sry * crz) * sy
373 Записывает в J(4, isy) значение (crx * crz + srx * sry * srz)
375 Записывает в J(5, irx) значение (crx * cry) * sy
376 Записывает в J(5, iry) значение (-srx * sry) * sy
377 Записывает в J(5, isy) значение (srx * cry)
379 Записывает в J(6, irx) значение (crx * srz - srx * sry * crz) * sz
380 Записывает в J(6, iry) значение (crx * cry * crz) * sz
381 Записывает в J(6, irz) значение (srx * crz - crx * sry * srz) * sz
382 Записывает в J(6, isz) значение (srx * srz + crx * sry * crz)
384 Записывает в J(7, irx) значение (-srx * sry * srz - crx * crz) * sz
385 Записывает в J(7, iry) значение (crx * cry * srz) * sz
386 Записывает в J(7, irz) значение (crx * sry * crz + srx * srz) * sz
387 Записывает в J(7, isz) значение (crx * sry * srz - srx * crz)
389 Записывает в J(8, irx) значение (-srx * cry) * sz
390 Записывает в J(8, iry) значение (-crx * sry) * sz
391 Записывает в J(8, isz) значение (crx * cry)
393 Возвращает J
```

<a id="sym-499077"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/GeometryHelpers.h, строка 12 · prototype

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE::geoutils)
```

[Разбор связанной реализации](symbols-0500.md#sym-499858)

<a id="sym-499078"></a>

## TriangleAdjacency

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/GeometryHelpers.h, строка 30 · prototype

```
void TriangleAdjacency(const Eigen::Matrix<int,3,-1> & triangles,Eigen::Matrix<int,3,-1> & adjacency,Eigen::Matrix<int,3,-1> & outerTriangleEdges)
```

[Разбор связанной реализации](symbols-0500.md#sym-499859)

Комментарий исходника

```
Find the neighboring triangles of each mesh triangle.

@param triangles is the input topology
@param adjacency (result) contains the neighbors ordered ordered according to the i-th traingle edges.
Edge 0: {triangles(0, i), triangles(1, i)};
edge 1: {triangles(1, i), triangles(2, i)};
edge 2: {triangles(2, i), triangles(0, i)};
@param outerTriangleEdges (result) contains for each i-th triangle the id of the edge of the j-th triangle
that is shared by (i, j).
```

<a id="sym-499079"></a>

## QuadAdjacency

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/GeometryHelpers.h, строка 47 · prototype

```
void QuadAdjacency(const Eigen::Matrix<int,4,-1> & quads,Eigen::Matrix<int,4,-1> & adjacency,Eigen::Matrix<int,4,-1> & outerQuadEdges)
```

[Разбор связанной реализации](symbols-0500.md#sym-499860)

Комментарий исходника

```
Find the neighboring quads of each mesh triangle.

@param quads is the input topology
@param adjacency (result) contains the neighbors ordered ordered according to the i-th traingle edges.
Edge 0: {quads(0, i), quads(1, i)};
edge 1: {quads(1, i), quads(2, i)};
edge 2: {quads(2, i), quads(3, i)};
edge 3: {quads(3, i), quads(0, i)};
@param outerTriangleEdges (result) contains for each i-th quad the id of the edge of the j-th quad
that is shared by (i, j).
```

<a id="sym-499080"></a>

## VertexAdjacency

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/GeometryHelpers.h, строка 55 · prototype

```
std::vector<std::vector<int>> VertexAdjacency(const Eigen::Matrix<int,4,-1> & Tets)
```

[Разбор связанной реализации](symbols-0500.md#sym-499861)

Комментарий исходника

```
Calculate vertex adjacency for a given tet mesh
```

<a id="sym-499081"></a>

## CreatePyramid

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/GeometryHelpers.h, строка 61 · function

```
TITAN_NAMESPACE::Mesh<T> CreatePyramid(const Eigen::Matrix<T,3,1> & origin,const Eigen::Matrix<T,3,1> & node,T baseDistance)
```

AST · строки 61–98

```
63 Объявляет — const Eigen::Matrix<T, 3, 1> direction = node - origin;
64 Объявляет — const Eigen::Matrix<T, 3, 1> normal = direction.normalized();
66 Объявляет — const Eigen::Matrix<T, 3, 1> basisVector1 = Eigen::Matrix<T, 3, 1>(-normal[1], normal[0], T(0)).normalized();
68 Объявляет — const Eigen::Matrix<T, 3, 1> basisVector2 = Eigen::Matrix<T, 3, 1>(normal[1] * basisVector1[2] - normal[2] * basisVector1[1], normal[2] * basisVector1[0] - normal[0] * basisVector1[2], normal[0] * basisVector1[1] - normal[1] * basisVector1[0]).normalized();
74 Объявляет — const Eigen::Matrix<T, 3, 1> p1 = origin + baseDistance * basisVector1;
75 Объявляет — const Eigen::Matrix<T, 3, 1> p2 = origin - baseDistance * basisVector1;
76 Объявляет — const Eigen::Matrix<T, 3, 1> p3 = origin + baseDistance * basisVector2;
77 Объявляет — const Eigen::Matrix<T, 3, 1> p4 = origin - baseDistance * basisVector2;
79 Объявляет — Eigen::Matrix<T, 3, -1> vertices(3, 5);
80 Записывает в vertices.col(0) значение node
81 Записывает в vertices.col(1) значение p1
82 Записывает в vertices.col(2) значение p2
83 Записывает в vertices.col(3) значение p3
84 Записывает в vertices.col(4) значение p4
86 Объявляет — Eigen::Matrix<int, 3, -1> tris(3, 6);
87 Записывает в tris.col(0) значение Eigen::Vector3i(2, 4, 0)
88 Записывает в tris.col(1) значение Eigen::Vector3i(3, 2, 0)
89 Записывает в tris.col(2) значение Eigen::Vector3i(1, 3, 0)
90 Записывает в tris.col(3) значение Eigen::Vector3i(4, 1, 0)
91 Записывает в tris.col(4) значение Eigen::Vector3i(4, 3, 1)
92 Записывает в tris.col(5) значение Eigen::Vector3i(3, 4, 2)
94 Объявляет — TITAN_NAMESPACE::Mesh<T> mesh;
95 Вызывает mesh.SetTriangles(tris)
96 Вызывает mesh.SetVertices(vertices)
97 Возвращает mesh
```

<a id="sym-499082"></a>

## CreateCylinder

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/GeometryHelpers.h, строка 104 · function

```
TITAN_NAMESPACE::Mesh<T> CreateCylinder(const T radius,const T height,const int numSamplesCircle,const int numSamplesHeight)
```

AST · строки 104–186

```
111 Объявляет — Mesh<T> mesh;
112 Объявляет — const T dTheta = 2 * CARBON_PI / ( (T) numSamplesCircle );
113 Объявляет — const T dheight = height / ( (T) numSamplesHeight - 1);
114 Объявляет — Eigen::Matrix<T, 3, -1> vertices(3, numSamplesCircle * numSamplesHeight);
117 Объявляет — Eigen::Matrix<T, 3, -1> circleVertices(3, numSamplesCircle);
118 Объявляет — T theta = CARBON_PI * T(0.5);
119 Цикл — for (int i = 0; i < numSamplesCircle; ++i)
120   Записывает в circleVertices(0, i) значение radius * cos(theta)
121   Записывает в circleVertices(1, i) значение radius * sin(theta)
122   Записывает в circleVertices(2, i) значение T(0)
123   Обновляет theta операцией += с dTheta
127 Объявляет — const int NumCylinderVertices = numSamplesCircle * numSamplesHeight + 2;
128 Объявляет — Eigen::Matrix<T, 3, -1> cylinderVertices(3, NumCylinderVertices);
129 Объявляет — T h = T(0);
130 Цикл — for (int i = 0; i < numSamplesHeight; ++i)
132   Записывает в cylinderVertices.block(0, i * circleVertices.cols(), 3, circleVertices.cols()) значение circleVertices
134   Обновляет cylinderVertices.block(0, i * circleVertices.cols(), 3, circleVertices.cols()).row(2).array() операцией += с h
136   Обновляет h операцией += с dheight
140 Вызывает cylinderVertices.block(0, cylinderVertices.cols() - 2, 3, 2).setZero()
141 Записывает в cylinderVertices(2, cylinderVertices.cols() - 1) значение height
144 Объявляет — Eigen::Matrix<int, 3, -1> LStencil(3, numSamplesCircle * 2);
145 Цикл — for (int i = 0; i < numSamplesCircle; ++i)
147   Операция — LStencil.col(2 * i) << numSamplesCircle + i, i, (i + 1) % numSamplesCircle
151   Операция — LStencil.col(2 * i + 1) << numSamplesCircle + i, (i + 1) % numSamplesCircle, numSamplesCircle + (i + 1) % numSamplesCircle
157 Объявляет — const int NumCylinderTriangles = int(LStencil.cols()) * (numSamplesHeight - 1) + numSamplesCircle * 2;
158 Объявляет — Eigen::Matrix<int, 3, -1> cylinderTriangles(3, NumCylinderTriangles);
161 Цикл — for (int i = 0; i < numSamplesHeight - 1; ++i)
163   Записывает в cylinderTriangles.block(0, i * LStencil.cols(), 3, LStencil.cols()) значение LStencil.array() + i * numSamplesCircle
168 Объявляет — const int offsetTriangles1 = NumCylinderTriangles - numSamplesCircle * 2;
169 Объявляет — const int offsetTriangles2 = NumCylinderTriangles - numSamplesCircle;
170 Объявляет — const int verticesOffset = NumCylinderVertices - numSamplesCircle - 2;
171 Цикл — for (int i = 0; i < numSamplesCircle; ++i)
173   Операция — cylinderTriangles.col(offsetTriangles1 + i) << (i + 1) % numSamplesCircle, i, NumCylinderVertices - 2
177   Операция — cylinderTriangles.col(offsetTriangles2 + i) << verticesOffset + i, verticesOffset + (i + 1) % numSamplesCircle, NumCylinderVertices - 1
183 Вызывает mesh.SetVertices(cylinderVertices)
184 Вызывает mesh.SetTriangles(cylinderTriangles)
185 Возвращает mesh
```

<a id="sym-499083"></a>

## CreateTorus

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/GeometryHelpers.h, строка 192 · function

```
TITAN_NAMESPACE::Mesh<T> CreateTorus(const Eigen::Vector<T,2> & radiuses,const Eigen::Vector2i & numSamplesPhiTheta,bool triangulate=false)
```

AST · строки 192–326

```
198 Объявляет — TITAN_NAMESPACE::Mesh<T> mesh;
200 Объявляет — const T innerRadius = radiuses[0];
201 Объявляет — const T outerRadius = radiuses[1];
202 Объявляет — const T circleRadius = T(0.5) * (outerRadius - innerRadius);
204 Объявляет — const T dPhi = 2 * T(CARBON_PI) / T(numSamplesPhiTheta[0]);
205 Объявляет — const T dTheta = 2 * T(CARBON_PI) / T(numSamplesPhiTheta[1]);
207 Объявляет — Eigen::Matrix<T, 3, -1> vertices(3, numSamplesPhiTheta[0] * numSamplesPhiTheta[1]);
211 Объявляет — Eigen::Matrix<T, 3, -1> circleVertices(3, numSamplesPhiTheta[0]);
212 Объявляет — T phi = CARBON_PI * T(0.5);
213 Цикл — for(int i = 0; i < numSamplesPhiTheta[0]; ++i)
214   Записывает в circleVertices(0, i) значение circleRadius * cos(phi) + innerRadius + circleRadius
215   Записывает в circleVertices(1, i) значение circleRadius * sin(phi)
216   Записывает в circleVertices(2, i) значение T(0)
217   Обновляет phi операцией += с dPhi
221 Объявляет — Eigen::Matrix<T, 3, 3> rotation = Eigen::Matrix<T, 3, 3>::Zero();
222 Объявляет — T theta = T(0);
223 Цикл — for(int i = 0; i < numSamplesPhiTheta[1]; ++i)
224   Записывает в rotation(0, 0) значение cos(theta)
225   Записывает в rotation(0, 2) значение sin(theta)
226   Записывает в rotation(1, 1) значение T(1)
227   Записывает в rotation(2, 0) значение - sin(theta)
228   Записывает в rotation(2, 2) значение cos(theta)
230   Записывает в vertices.block(0, numSamplesPhiTheta[0] * i, 3, numSamplesPhiTheta[0]) значение rotation * circleVertices
231   Обновляет theta операцией += с dTheta
234 Вызывает mesh.SetVertices(vertices)
236 Если (triangulate)
239   Объявляет — Eigen::Matrix<int, 3, -1> triangles(3, 2 * numSamplesPhiTheta[0] * numSamplesPhiTheta[1]);
240   Объявляет — int offset = numSamplesPhiTheta[0] * numSamplesPhiTheta[1];
241   Объявляет — int i = 0;
242   Цикл — for(; i < numSamplesPhiTheta[1] - 1; ++i)
244     Объявляет — int j = 0;
245     Цикл — for(; j < numSamplesPhiTheta[0] - 1; ++j)
247       Записывает в triangles(0, i * numSamplesPhiTheta[0] + j) значение i * numSamplesPhiTheta[0] + j + 1
248       Записывает в triangles(1, i * numSamplesPhiTheta[0] + j) значение i * numSamplesPhiTheta[0] + j
249       Записывает в triangles(2, i * numSamplesPhiTheta[0] + j) значение (i + 1) * numSamplesPhiTheta[0] + j
251       Записывает в triangles(0, offset + i * numSamplesPhiTheta[0] + j) значение i * numSamplesPhiTheta[0] + j + 1
252       Записывает в triangles(1, offset + i * numSamplesPhiTheta[0] + j) значение (i + 1) * numSamplesPhiTheta[0] + j
253       Записывает в triangles(2, offset + i * numSamplesPhiTheta[0] + j) значение (i + 1) * numSamplesPhiTheta[0] + j + 1
256     Записывает в triangles(0, i * numSamplesPhiTheta[0] + j) значение i * numSamplesPhiTheta[0]
257     Записывает в triangles(1, i * numSamplesPhiTheta[0] + j) значение i * numSamplesPhiTheta[0] + j
258     Записывает в triangles(2, i * numSamplesPhiTheta[0] + j) значение (i + 1) * numSamplesPhiTheta[0] + j
260     Записывает в triangles(0, offset + i * numSamplesPhiTheta[0] + j) значение i * numSamplesPhiTheta[0]
261     Записывает в triangles(1, offset + i * numSamplesPhiTheta[0] + j) значение (i + 1) * numSamplesPhiTheta[0] + j
262     Записывает в triangles(2, offset + i * numSamplesPhiTheta[0] + j) значение (i + 1) * numSamplesPhiTheta[0]
265   Объявляет — int j = 0;
266   Цикл — for(; j < numSamplesPhiTheta[0] - 1; ++j)
268     Записывает в triangles(0, i * numSamplesPhiTheta[0] + j) значение i * numSamplesPhiTheta[0] + j + 1
269     Записывает в triangles(1, i * numSamplesPhiTheta[0] + j) значение i * numSamplesPhiTheta[0] + j
270     Записывает в triangles(2, i * numSamplesPhiTheta[0] + j) значение j
272     Записывает в triangles(0, offset + i * numSamplesPhiTheta[0] + j) значение i * numSamplesPhiTheta[0] + j + 1
273     Записывает в triangles(1, offset + i * numSamplesPhiTheta[0] + j) значение j
274     Записывает в triangles(2, offset + i * numSamplesPhiTheta[0] + j) значение j + 1
277   Записывает в triangles(0, i * numSamplesPhiTheta[0] + j) значение i * numSamplesPhiTheta[0]
278   Записывает в triangles(1, i * numSamplesPhiTheta[0] + j) значение i * numSamplesPhiTheta[0] + j
279   Записывает в triangles(2, i * numSamplesPhiTheta[0] + j) значение j
281   Записывает в triangles(0, offset + i * numSamplesPhiTheta[0] + j) значение i * numSamplesPhiTheta[0]
282   Записывает в triangles(1, offset + i * numSamplesPhiTheta[0] + j) значение j
283   Записывает в triangles(2, offset + i * numSamplesPhiTheta[0] + j) значение 0
285   Вызывает mesh.SetTriangles(triangles)
287 Иначе
289   Объявляет — Eigen::Matrix<int, 4, -1> quads(4, numSamplesPhiTheta[0] * numSamplesPhiTheta[1]);
290   Объявляет — int i = 0;
291   Цикл — for(; i < numSamplesPhiTheta[1] - 1; ++i)
293     Объявляет — int j = 0;
294     Цикл — for(; j < numSamplesPhiTheta[0] - 1; ++j)
296       Записывает в quads(0, i * numSamplesPhiTheta[0] + j) значение i * numSamplesPhiTheta[0] + j + 1
297       Записывает в quads(1, i * numSamplesPhiTheta[0] + j) значение i * numSamplesPhiTheta[0] + j
298       Записывает в quads(2, i * numSamplesPhiTheta[0] + j) значение (i + 1) * numSamplesPhiTheta[0] + j
299       Записывает в quads(3, i * numSamplesPhiTheta[0] + j) значение (i + 1) * numSamplesPhiTheta[0] + j + 1
302     Записывает в quads(0, i * numSamplesPhiTheta[0] + j) значение i * numSamplesPhiTheta[0]
303     Записывает в quads(1, i * numSamplesPhiTheta[0] + j) значение i * numSamplesPhiTheta[0] + j
304     Записывает в quads(2, i * numSamplesPhiTheta[0] + j) значение (i + 1) * numSamplesPhiTheta[0] + j
305     Записывает в quads(3, i * numSamplesPhiTheta[0] + j) значение (i + 1) * numSamplesPhiTheta[0]
308   Объявляет — int j = 0;
309   Цикл — for(; j < numSamplesPhiTheta[0] - 1; ++j)
311     Записывает в quads(0, i * numSamplesPhiTheta[0] + j) значение i * numSamplesPhiTheta[0] + j + 1
312     Записывает в quads(1, i * numSamplesPhiTheta[0] + j) значение i * numSamplesPhiTheta[0] + j
313     Записывает в quads(2, i * numSamplesPhiTheta[0] + j) значение j
314     Записывает в quads(3, i * numSamplesPhiTheta[0] + j) значение j + 1
317   Записывает в quads(0, i * numSamplesPhiTheta[0] + j) значение i * numSamplesPhiTheta[0]
318   Записывает в quads(1, i * numSamplesPhiTheta[0] + j) значение i * numSamplesPhiTheta[0] + j
319   Записывает в quads(2, i * numSamplesPhiTheta[0] + j) значение j
320   Записывает в quads(3, i * numSamplesPhiTheta[0] + j) значение 0
322   Вызывает mesh.SetQuads(quads)
325 Возвращает mesh
```

<a id="sym-499084"></a>

## CreateSphere

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/GeometryHelpers.h, строка 332 · function

```
TITAN_NAMESPACE::Mesh<T> CreateSphere(int subdivLevels)
```

AST · строки 332–403

```
334 Объявляет — Eigen::Matrix<int, 3, -1> tris(3, 8);
335 Записывает в tris.col(0) значение Eigen::Vector3i(0, 1, 4)
336 Записывает в tris.col(1) значение Eigen::Vector3i(1, 2, 4)
337 Записывает в tris.col(2) значение Eigen::Vector3i(2, 3, 4)
338 Записывает в tris.col(3) значение Eigen::Vector3i(3, 0, 4)
339 Записывает в tris.col(4) значение Eigen::Vector3i(0, 5, 1)
340 Записывает в tris.col(5) значение Eigen::Vector3i(1, 5, 2)
341 Записывает в tris.col(6) значение Eigen::Vector3i(2, 5, 3)
342 Записывает в tris.col(7) значение Eigen::Vector3i(3, 5, 0)
343 Объявляет — Eigen::Matrix<T, 3, -1> vertices(3, 6);
344 Записывает в vertices.col(0) значение Eigen::Matrix<T, 3, 1>(0, 0, 1)
345 Записывает в vertices.col(1) значение Eigen::Matrix<T, 3, 1>(1, 0, 0)
346 Записывает в vertices.col(2) значение Eigen::Matrix<T, 3, 1>(0, 0, -1)
347 Записывает в vertices.col(3) значение Eigen::Matrix<T, 3, 1>(-1, 0, 0)
348 Записывает в vertices.col(4) значение Eigen::Matrix<T, 3, 1>(0, 1, 0)
349 Записывает в vertices.col(5) значение Eigen::Matrix<T, 3, 1>(0, -1, 0)
351 Цикл — for (int i = 0; i < subdivLevels; i++)
353   Объявляет — std::set<std::pair<int, int>> edges;
354   Объявляет — auto makeEdge = [](int vID0, int vID1) { if (vID0 < vID1) { return std::pair<int, int>(vID0, vID1); } else { return std::pair<int, int>(vID1, vID0); } };
364   Цикл — for (int j = 0; j < int(tris.cols()); j++)
366     Вызывает edges.insert(makeEdge(tris(0, j), tris(1, j)))
367     Вызывает edges.insert(makeEdge(tris(1, j), tris(2, j)))
368     Вызывает edges.insert(makeEdge(tris(2, j), tris(0, j)))
370   Объявляет — std::map<std::pair<int, int>, int> edgesToNewVIDs;
371   Объявляет — int newVerticesSize = int(vertices.cols());
372   Перебор — for (const std::pair<int, int>& edge : edges)
374     Записывает в edgesToNewVIDs[edge] значение newVerticesSize++
376   Объявляет — Eigen::Matrix<T, 3, -1> newVertices(3, newVerticesSize);
377   Записывает в newVertices.leftCols(vertices.cols()) значение vertices
378   Перебор — for (const std::pair<int, int>& edge : edges)
380     Объявляет — int index = edgesToNewVIDs[edge];
381     Записывает в newVertices.col(index) значение (vertices.col(edge.first) + vertices.col(edge.second)).normalized()
383   Вызывает vertices.swap(newVertices)
385   Объявляет — Eigen::Matrix<int, 3, -1> newTris(3, tris.cols() * 4);
386   Цикл — for (int j = 0; j < int(tris.cols()); j++)
388     Объявляет — const std::pair<int, int> e0 = makeEdge(tris(0, j), tris(1, j));
389     Объявляет — const std::pair<int, int> e1 = makeEdge(tris(1, j), tris(2, j));
390     Объявляет — const std::pair<int, int> e2 = makeEdge(tris(2, j), tris(0, j));
391     Записывает в newTris.col(4 * j + 0) значение Eigen::Vector3i(tris(0, j), edgesToNewVIDs[e0], edgesToNewVIDs[e2])
392     Записывает в newTris.col(4 * j + 1) значение Eigen::Vector3i(edgesToNewVIDs[e0], tris(1, j), edgesToNewVIDs[e1])
393     Записывает в newTris.col(4 * j + 2) значение Eigen::Vector3i(edgesToNewVIDs[e2], edgesToNewVIDs[e0], edgesToNewVIDs[e1])
394     Записывает в newTris.col(4 * j + 3) значение Eigen::Vector3i(edgesToNewVIDs[e2], edgesToNewVIDs[e1], tris(2, j))
396   Вызывает tris.swap(newTris)
399 Объявляет — TITAN_NAMESPACE::Mesh<T> mesh;
400 Вызывает mesh.SetTriangles(tris)
401 Вызывает mesh.SetVertices(vertices)
402 Возвращает mesh
```

<a id="sym-499085"></a>

## CreateSphere::__anon04ade0500102

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/GeometryHelpers.h, строка 354 · function

```
CreateSphere::__anon04ade0500102(int vID0, int vID1)
```

Лямбда AST · строки 354–363

```
354 Захват лямбды — []
355 Если (vID0 < vID1)
357   Возвращает std::pair<int, int>(vID0, vID1)
359 Иначе
361   Возвращает std::pair<int, int>(vID1, vID0)
```

<a id="sym-499086"></a>

## CreateGrid

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/GeometryHelpers.h, строка 409 · function

```
TITAN_NAMESPACE::Mesh<T> CreateGrid(const T extentX,const T extentY,const int subdivX,const int subdivY)
```

AST · строки 409–450

```
416 Объявляет — Eigen::Matrix<int, 4, -1> quads(4, subdivX * subdivY);
417 Объявляет — int count = 0;
418 Цикл — for (int y = 0; y < subdivY; y++)
419   Цикл — for (int x = 0; x < subdivX; x++)
420     Записывает в quads.col(count++) значение Eigen::Vector4i( y * (subdivX + 1) + x, y * (subdivX + 1) + x + 1, (y + 1) * (subdivX + 1) + x + 1, (y + 1) * (subdivX + 1) + x)
428 Объявляет — const T centerX = extentX * 0.5f;
429 Объявляет — const T centerY = extentY * 0.5f;
430 Объявляет — const T sizeX = extentX / T(subdivX);
431 Объявляет — const T sizeY = extentY / T(subdivY);
432 Объявляет — Eigen::Matrix<T, 3, -1> vertices(3, (subdivX + 1) * (subdivY + 1));
433 Объявляет — Eigen::Matrix<T, 3, -1> normals(3, (subdivX + 1) * (subdivY + 1));
434 Записывает в count значение 0
435 Цикл — for (int y = 0; y < subdivY + 1; y++)
436   Цикл — for (int x = 0; x < subdivX + 1; x++)
437     Записывает в normals.col(count) значение Eigen::Vector3f::UnitZ()
438     Записывает в vertices.col(count++) значение Eigen::Vector3f( T(x) * sizeX - centerX, T(y) * sizeY - centerY, 0.0)
445 Объявляет — TITAN_NAMESPACE::Mesh<T> mesh;
446 Вызывает mesh.SetQuads(quads)
447 Вызывает mesh.SetVertices(vertices)
448 Вызывает mesh.SetVertexNormals(normals)
449 Возвращает mesh
```

<a id="sym-499087"></a>

## ConstructMeshFromDepthStream

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/GeometryHelpers.h, строка 453 · function

```
const Mesh<T> ConstructMeshFromDepthStream(const Camera<T> & camera,const T * depthPtr,T distThresh)
```

AST · строки 453–512

```
455 Объявляет — const auto width = camera.Width();
456 Объявляет — const auto height = camera.Height();
458 Объявляет — std::vector<Eigen::Matrix<T, 3, 1>> vertices;
459 Объявляет — Eigen::Matrix<int, -1, -1> vertexIndices = Eigen::Matrix<int, -1, -1>::Constant(width, height, -1);
460 Цикл — for (int y = 0; y < height; ++y)
462   Цикл — for (int x = 0; x < width; ++x)
464     Объявляет — const T depth = depthPtr[y * width + x];
465     Если ((depth > T(0)) && (depth < distThresh))
467       Записывает в vertexIndices(x, y) значение static_cast<int>(vertices.size())
468       Вызывает vertices.push_back(camera.Unproject(Eigen::Vector2<T>(x + T(0.5), y + T(0.5)), depth, /*withExtrinsics=*/true))
472 Объявляет — std::vector<Eigen::Vector4i> quads;
473 Объявляет — std::vector<Eigen::Vector3i> tris;
474 Цикл — for (int y = 0; y < height - 1; ++y)
476   Цикл — for (int x = 0; x < width - 1; ++x)
478     Объявляет — const int vID00 = vertexIndices(x + 0, y + 0);
479     Объявляет — const int vID10 = vertexIndices(x + 1, y + 0);
480     Объявляет — const int vID01 = vertexIndices(x + 0, y + 1);
481     Объявляет — const int vID11 = vertexIndices(x + 1, y + 1);
482     Если ((vID00 >= 0) && (vID10 >= 0) && (vID01 >= 0) && (vID11 >= 0))
484       Вызывает quads.push_back(Eigen::Vector4i(vID00, vID01, vID11, vID10))
486     Иначе
486       Если ((vID00 >= 0) && (vID10 >= 0) && (vID01 >= 0))
488         Вызывает tris.push_back(Eigen::Vector3i(vID00, vID01, vID10))
490       Иначе
490         Если ((vID00 >= 0) && (vID10 >= 0) && (vID11 >= 0))
492           Вызывает tris.push_back(Eigen::Vector3i(vID00, vID11, vID10))
494         Иначе
494           Если ((vID00 >= 0) && (vID01 >= 0) && (vID11 >= 0))
496             Вызывает tris.push_back(Eigen::Vector3i(vID00, vID01, vID11))
498           Иначе
498             Если ((vID10 >= 0) && (vID01 >= 0) && (vID11 >= 0))
500               Вызывает tris.push_back(Eigen::Vector3i(vID10, vID01, vID11))
504 Объявляет — Mesh<T> mesh;
505 Вызывает mesh.SetVertices(Eigen::Map<const Eigen::Matrix<T, 3, -1>>((const T*)vertices.data(), 3, vertices.size()))
506 Вызывает mesh.SetQuads(Eigen::Map<const Eigen::Matrix<int, 4, -1>>((const int*)quads.data(), 4, quads.size()))
507 Вызывает mesh.SetTriangles(Eigen::Map<const Eigen::Matrix<int, 3, -1>>((const int*)tris.data(), 3, tris.size()))
508 Вызывает mesh.Triangulate()
509 Вызывает mesh.CalculateVertexNormals()
511 Возвращает mesh
```

<a id="sym-499088"></a>

## ConstructMeshFromMeshStream

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/GeometryHelpers.h, строка 515 · function

```
const Mesh<T> ConstructMeshFromMeshStream(const int numTriangles,const int * trianglesPtr,const int numVertices,const T * verticesPtr)
```

AST · строки 515–561

```
517 Объявляет — Eigen::Matrix3Xf verticesMap = Eigen::Map<const Eigen::Matrix<float, 3, -1, Eigen::ColMajor>>( (const float*)verticesPtr, 3, numVertices);
522 Объявляет — Eigen::Matrix3Xi trianglesMap = Eigen::Map<const Eigen::Matrix<int, 3, -1, Eigen::ColMajor>>( (const int*)trianglesPtr, 3, numTriangles);
528 Объявляет — int numInvalidVertices = 0;
529 Цикл — for (int i = 0; i < 3 * numVertices; ++i)
531   Если (!std::isfinite(verticesPtr[i]))
533     Операция — numInvalidVertices++
536 Если (numInvalidVertices > 0)
538   Вызывает CARBON_CRITICAL("mesh contains {} vertices", numInvalidVertices)
542 Объявляет — int numInvalidTriangles = 0;
543 Цикл — for (int i = 0; i < 3 * numTriangles; ++i)
545   Если ((trianglesPtr[i] < 0) || (trianglesPtr[i] >= numVertices))
547     Операция — numInvalidTriangles++
550 Если (numInvalidTriangles > 0)
552   Вызывает CARBON_CRITICAL("mesh contains triangles with invalid vertex IDs (total {} invalid vertex IDs", numInvalidTriangles)
555 Объявляет — Mesh<float> mesh;
556 Вызывает mesh.SetVertices(verticesMap)
557 Вызывает mesh.SetTriangles(trianglesMap)
558 Вызывает mesh.CalculateVertexNormals()
560 Возвращает mesh
```

<a id="sym-499089"></a>

## CalculateMaskBasedOnMeshTopology

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/GeometryHelpers.h, строка 564 · function

```
const Eigen::VectorX<T> CalculateMaskBasedOnMeshTopology(const Mesh<T> & inputMesh,bool & bInvalidMeshTopology,T edgeRatioThreshold=T (10))
```

AST · строки 564–620

```
566 Записывает в bInvalidMeshTopology значение false
567 Объявляет — Eigen::VectorX<T> scanMask = Eigen::VectorX<T>::Ones(inputMesh.NumVertices());
568 Объявляет — const std::vector<int> borderVertices = inputMesh.CalculateBorderVertices();
569 Перебор — for (int vID : borderVertices)
571   Записывает в scanMask[vID] значение T(0.0)
575 Объявляет — int outlierCounter = 0;
576 Цикл — for (int i = 0; i < inputMesh.NumVertices(); ++i)
578   Если (inputMesh.VertexNormals().col(i).squaredNorm() < T(0.05))
580     Записывает в scanMask[i] значение T(0.0)
581     Операция — outlierCounter++
585 Цикл — for (int i = 0; i < inputMesh.NumTriangles(); ++i)
587   Объявляет — const int vID1 = inputMesh.Triangles().col(i)[0];
588   Объявляет — const int vID2 = inputMesh.Triangles().col(i)[1];
589   Объявляет — const int vID3 = inputMesh.Triangles().col(i)[2];
591   Объявляет — const Eigen::Matrix<T, 3, 1> v1 = inputMesh.Vertices().col(vID1);
592   Объявляет — const Eigen::Matrix<T, 3, 1> v2 = inputMesh.Vertices().col(vID2);
593   Объявляет — const Eigen::Matrix<T, 3, 1> v3 = inputMesh.Vertices().col(vID3);
595   Объявляет — const Eigen::Matrix<T, 3, 1> a = v1 - v2;
596   Объявляет — const Eigen::Matrix<T, 3, 1> b = v2 - v3;
597   Объявляет — const Eigen::Matrix<T, 3, 1> c = v3 - v1;
599   Объявляет — const T ratio1 = a.norm() / b.norm();
600   Объявляет — const T ratio2 = a.norm() / c.norm();
601   Объявляет — const T ratio3 = b.norm() / c.norm();
603   Если ((T(1) / edgeRatioThreshold > ratio1) || (ratio1 > edgeRatioThreshold) || (T(1) / edgeRatioThreshold > ratio2) || (ratio2 > edgeRatioThreshold) || (T(1) / edgeRatioThreshold > ratio3) || (ratio3 > edgeRatioThreshold))
606     Записывает в scanMask[vID1] значение T(0.0)
607     Записывает в scanMask[vID2] значение T(0.0)
608     Записывает в scanMask[vID3] значение T(0.0)
610     Обновляет outlierCounter операцией += с 3
614 Если ((int(borderVertices.size()) == inputMesh.NumVertices()) || (outlierCounter == inputMesh.NumVertices()))
616   Записывает в bInvalidMeshTopology значение true
619 Возвращает scanMask
```

<a id="sym-499090"></a>

## ComputeTemplateCoverageMask

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/GeometryHelpers.h, строка 623 · function

```
Eigen::VectorX<T> ComputeTemplateCoverageMask(const Mesh<T> & templateMesh,const Mesh<T> & scanMesh,const Eigen::VectorX<T> & scanQualityMask,T maxCoverageDistance)
```

AST · строки 623–663

```
629 Объявляет — const int numTemplateVerts = templateMesh.NumVertices();
630 Объявляет — const int numScanVerts = scanMesh.NumVertices();
632 Если (scanQualityMask.size() != numScanVerts)
634   Возвращает Eigen::VectorX<T>::Ones(numTemplateVerts)
637 Объявляет — Eigen::VectorX<T> coverageMask(numTemplateVerts);
638 Объявляет — const T maxDistSq = maxCoverageDistance * maxCoverageDistance;
640 Цикл — for (int ti = 0; ti < numTemplateVerts; ++ti)
642   Объявляет — const Eigen::Matrix<T, 3, 1> tv = templateMesh.Vertices().col(ti);
643   Объявляет — T bestDistSq = std::numeric_limits<T>::max();
644   Объявляет — int bestIdx = -1;
645   Цикл — for (int si = 0; si < numScanVerts; ++si)
647     Если (scanQualityMask[si] < T(0.5))
648       Переходит к следующей итерации — continue;
649     Объявляет — const T dSq = (tv - scanMesh.Vertices().col(si)).squaredNorm();
650     Если (dSq < bestDistSq)
652       Записывает в bestDistSq значение dSq
653       Записывает в bestIdx значение si
656   Если (bestIdx < 0 || bestDistSq > maxDistSq)
657     Записывает в coverageMask[ti] значение T(0)
658   Иначе
659     Записывает в coverageMask[ti] значение T(1)
662 Возвращает coverageMask
```

<a id="sym-499091"></a>

## FitEllipse

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/GeometryHelpers.h, строка 666 · function

```
Eigen::VectorX<T> FitEllipse(const Eigen::Matrix2X<T> & points2d)
```

AST · строки 666–692

```
668 Объявляет — const int numParams = 5;
669 Объявляет — const int numObs = static_cast<int>(points2d.cols());
671 Объявляет — Eigen::MatrixX<T> A = Eigen::MatrixX<T>(numObs, numParams);
672 Объявляет — Eigen::VectorX<T> b = Eigen::VectorX<T>::Ones(numObs);
674 Цикл — for (int i = 0; i < numObs; ++i)
676   Объявляет — const T x = points2d(0, i);
677   Объявляет — const T y = points2d(1, i);
678   Объявляет — const T xy = x * y;
679   Объявляет — const T xx = x * x;
680   Объявляет — const T yy = y * y;
682   Записывает в A(i, 0) значение x
683   Записывает в A(i, 1) значение y
684   Записывает в A(i, 2) значение xy
685   Записывает в A(i, 3) значение xx
686   Записывает в A(i, 4) значение yy
689 Объявляет — Eigen::VectorX<T> x = (A.transpose() * A).inverse() * (A.transpose() * b);
691 Возвращает x
```

<a id="sym-499092"></a>

## CombinePoints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/GeometryHelpers.h, строка 695 · function

```
Eigen::Matrix<T,D,-1> CombinePoints(const std::vector<Eigen::Matrix<T,D,-1>> & vertices)
```

AST · строки 695–712

```
697 Объявляет — int pointsSum = 0;
698 Цикл — for (size_t i = 0; i < vertices.size(); ++i)
700   Обновляет pointsSum операцией += с (int)vertices[i].cols()
703 Объявляет — Eigen::Matrix<T, D, -1> verticesCombined(vertices[0].rows(), pointsSum);
704 Объявляет — int currentCol = 0;
705 Цикл — for (size_t i = 0; i < vertices.size(); ++i)
707   Записывает в verticesCombined.block(0, currentCol, vertices[i].rows(), vertices[i].cols()) значение vertices[i]
708   Обновляет currentCol операцией += с (int)vertices[i].cols()
711 Возвращает verticesCombined
```

<a id="sym-499093"></a>

## CombineRows

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/GeometryHelpers.h, строка 715 · function

```
Eigen::Matrix<T,D,-1> CombineRows(const std::vector<Eigen::Matrix<T,D,-1>> & vertices)
```

AST · строки 715–732

```
717 Объявляет — int pointsSum = 0;
718 Цикл — for (size_t i = 0; i < vertices.size(); ++i)
720   Обновляет pointsSum операцией += с (int)vertices[i].rows()
723 Объявляет — Eigen::Matrix<T, D, -1> verticesCombined(pointsSum, vertices[0].cols());
724 Объявляет — int currentRow = 0;
725 Цикл — for (size_t i = 0; i < vertices.size(); ++i)
727   Записывает в verticesCombined.block(currentRow, 0, vertices[i].rows(), vertices[i].cols()) значение vertices[i]
728   Обновляет currentRow операцией += с (int)vertices[i].rows()
731 Возвращает verticesCombined
```

<a id="sym-499094"></a>

## CombinePoints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/GeometryHelpers.h, строка 735 · function

```
Eigen::VectorX<T> CombinePoints(const std::vector<Eigen::VectorX<T>> & input)
```

AST · строки 735–752

```
737 Объявляет — int pointsSum = 0;
738 Цикл — for (size_t i = 0; i < input.size(); ++i)
740   Обновляет pointsSum операцией += с (int)input[i].size()
743 Объявляет — Eigen::VectorX<T> combined(pointsSum);
744 Объявляет — int currentPos = 0;
745 Цикл — for (size_t i = 0; i < input.size(); ++i)
747   Записывает в combined.segment(currentPos, input[i].size()) значение input[i]
748   Обновляет currentPos операцией += с (int)input[i].size()
751 Возвращает combined
```

<a id="sym-499095"></a>

## CombineMeshes

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/GeometryHelpers.h, строка 755 · function

```
std::pair<std::vector<int>,Mesh<T>> CombineMeshes(const std::vector<Mesh<T>> & meshes)
```

AST · строки 755–779

```
757 Объявляет — std::vector<int> vertexOffsets { 0 };
758 Объявляет — Eigen::Matrix<int, 4, -1> quads = meshes.front().Quads();
759 Объявляет — Eigen::Matrix<int, 3, -1> tris = meshes.front().Triangles();
760 Объявляет — Eigen::Matrix<T, 3, -1> vertices = meshes.front().Vertices();
761 Объявляет — int vertexOffset = meshes.front().NumVertices();
762 Цикл — for (size_t i = 1; i < meshes.size(); ++i)
764   Вызывает vertexOffsets.push_back(vertexOffset)
765   Вызывает quads.conservativeResize(4, quads.cols() + meshes[i].NumQuads())
766   Записывает в quads.rightCols(meshes[i].NumQuads()) значение (meshes[i].Quads().array() + vertexOffset).matrix()
767   Вызывает tris.conservativeResize(3, tris.cols() + meshes[i].NumTriangles())
768   Записывает в tris.rightCols(meshes[i].NumTriangles()) значение (meshes[i].Triangles().array() + vertexOffset).matrix()
769   Вызывает vertices.conservativeResize(3, vertices.cols() + meshes[i].NumVertices())
770   Записывает в vertices.rightCols(meshes[i].NumVertices()) значение meshes[i].Vertices()
771   Обновляет vertexOffset операцией += с meshes[i].NumVertices()
773 Вызывает vertexOffsets.push_back(vertexOffset)
774 Объявляет — Mesh<T> combinedMesh;
775 Вызывает combinedMesh.SetQuads(quads)
776 Вызывает combinedMesh.SetTriangles(tris)
777 Вызывает combinedMesh.SetVertices(vertices)
778 Возвращает { vertexOffsets, combinedMesh }
```

<a id="sym-499096"></a>

## SplitVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/GeometryHelpers.h, строка 782 · function

```
std::vector<Eigen::Matrix<T,D,-1>> SplitVertices(const Eigen::Matrix<T,D,-1> & combined,const std::vector<int> & offsets)
```

AST · строки 782–792

```
784 Объявляет — std::vector<Eigen::Matrix<T, D, -1>> output;
785 Объявляет — int offsetsAcc = 0;
786 Цикл — for (size_t i = 0; i < offsets.size(); ++i)
788   Вызывает output.push_back(combined.block(0, offsetsAcc, combined.rows(), offsets[i]))
789   Обновляет offsetsAcc операцией += с offsets[i]
791 Возвращает output
```

<a id="sym-499097"></a>

## CreateTrapezoidalPrism

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/GeometryHelpers.h, строка 795 · function

```
TITAN_NAMESPACE::Mesh<T> CreateTrapezoidalPrism(T start,T end,T startSize,T endSize)
```

AST · строки 795–839

```
797 Объявляет — Eigen::Matrix<T, 3, -1> vertices(3, 6 * 4);
798 Объявляет — int count = 0;
799 Записывает в vertices.col(count++) значение Eigen::Matrix<T, 3, 1>(-startSize, startSize, start)
800 Записывает в vertices.col(count++) значение Eigen::Matrix<T, 3, 1>( startSize, startSize, start)
801 Записывает в vertices.col(count++) значение Eigen::Matrix<T, 3, 1>( startSize, -startSize, start)
802 Записывает в vertices.col(count++) значение Eigen::Matrix<T, 3, 1>(-startSize, -startSize, start)
804 Записывает в vertices.col(count++) значение Eigen::Matrix<T, 3, 1>(-endSize, -endSize, end)
805 Записывает в vertices.col(count++) значение Eigen::Matrix<T, 3, 1>( endSize, -endSize, end)
806 Записывает в vertices.col(count++) значение Eigen::Matrix<T, 3, 1>( endSize, endSize, end)
807 Записывает в vertices.col(count++) значение Eigen::Matrix<T, 3, 1>(-endSize, endSize, end)
809 Записывает в vertices.col(count++) значение Eigen::Matrix<T, 3, 1>(-startSize, -startSize, start)
810 Записывает в vertices.col(count++) значение Eigen::Matrix<T, 3, 1>(-endSize, -endSize, end)
811 Записывает в vertices.col(count++) значение Eigen::Matrix<T, 3, 1>(-endSize, endSize, end)
812 Записывает в vertices.col(count++) значение Eigen::Matrix<T, 3, 1>(-startSize, startSize, start)
814 Записывает в vertices.col(count++) значение Eigen::Matrix<T, 3, 1>(startSize, startSize, start)
815 Записывает в vertices.col(count++) значение Eigen::Matrix<T, 3, 1>(endSize, endSize, end)
816 Записывает в vertices.col(count++) значение Eigen::Matrix<T, 3, 1>(endSize, -endSize, end)
817 Записывает в vertices.col(count++) значение Eigen::Matrix<T, 3, 1>(startSize, -startSize, start)
819 Записывает в vertices.col(count++) значение Eigen::Matrix<T, 3, 1>(-startSize,-startSize, start)
820 Записывает в vertices.col(count++) значение Eigen::Matrix<T, 3, 1>( startSize,-startSize, start)
821 Записывает в vertices.col(count++) значение Eigen::Matrix<T, 3, 1>( endSize, -endSize, end)
822 Записывает в vertices.col(count++) значение Eigen::Matrix<T, 3, 1>(-endSize, -endSize, end)
824 Записывает в vertices.col(count++) значение Eigen::Matrix<T, 3, 1>( startSize, startSize, start)
825 Записывает в vertices.col(count++) значение Eigen::Matrix<T, 3, 1>(-startSize, startSize, start)
826 Записывает в vertices.col(count++) значение Eigen::Matrix<T, 3, 1>(-endSize, endSize, end)
827 Записывает в vertices.col(count++) значение Eigen::Matrix<T, 3, 1>(endSize, endSize, end)
829 Объявляет — Eigen::Matrix<int, 4, -1> quads(4, 6);
830 Цикл — for (int k = 0; k < 6; ++k)
832   Записывает в quads.col(k) значение Eigen::Vector4i(4 * k + 0, 4 * k + 1, 4 * k + 2, 4 * k + 3)
835 Объявляет — TITAN_NAMESPACE::Mesh<T> mesh;
836 Вызывает mesh.SetQuads(quads)
837 Вызывает mesh.SetVertices(vertices)
838 Возвращает mesh
```

<a id="sym-499098"></a>

## ExtractBoundaryLoops

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/GeometryHelpers.h, строка 851 · function

```
std::vector<std::vector<int>> ExtractBoundaryLoops(const Mesh<T> & mesh)
```

AST · строки 851–918

```
853 Объявляет — const std::vector<int> borderVerts = mesh.CalculateBorderVertices();
854 Если (borderVerts.empty())
854   Возвращает {}
856 Объявляет — const std::vector<std::pair<int, int>> borderEdges = mesh.GetEdges(borderVerts);
857 Если (borderEdges.empty())
857   Возвращает {}
860 Объявляет — std::unordered_map<int, std::vector<int>> adj;
861 Перебор — for (const auto& [a, b] : borderEdges)
863   Вызывает adj[a].push_back(b)
864   Вызывает adj[b].push_back(a)
868 Объявляет — std::unordered_set<int> visited;
869 Объявляет — std::vector<std::vector<int>> loops;
871 Перебор — for (int startVert : borderVerts)
873   Если (visited.count(startVert))
873     Переходит к следующей итерации — continue;
875   Объявляет — std::vector<int> loop;
876   Объявляет — int current = startVert;
877   Объявляет — int prev = -1;
879   Цикл с условием — while (true)
881     Вызывает visited.insert(current)
882     Вызывает loop.push_back(current)
884     Объявляет — const auto& neighbors = adj[current];
885     Объявляет — int next = -1;
886     Перебор — for (int n : neighbors)
888       Если (n != prev && !visited.count(n))
890         Записывает в next значение n
891         Выходит из ближайшего цикла или switch — break;
895     Если (next < 0)
898       Перебор — for (int n : neighbors)
900         Если (n == startVert && loop.size() > 2)
902           Записывает в next значение -2
903           Выходит из ближайшего цикла или switch — break;
906       Выходит из ближайшего цикла или switch — break;
909     Записывает в prev значение current
910     Записывает в current значение next
913   Если (loop.size() >= 3)
914     Вызывает loops.push_back(std::move(loop))
917 Возвращает loops
```

<a id="sym-499099"></a>

## FindAlignedBoundaryLoops

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/GeometryHelpers.h, строка 928 · function

```
std::vector<std::pair<int,int>> FindAlignedBoundaryLoops(const Mesh<T> & meshA,const Mesh<T> & meshB,T tolerance=T (0.01),bool allowDiffCount=false)
```

AST · строки 928–976

```
934 Объявляет — const auto loopsA = ExtractBoundaryLoops(meshA);
935 Объявляет — const auto loopsB = ExtractBoundaryLoops(meshB);
937 Объявляет — const T tolSq = tolerance * tolerance;
938 Объявляет — std::vector<std::pair<int, int>> aligned;
940 Цикл — for (int ia = 0; ia < (int)loopsA.size(); ++ia)
942   Цикл — for (int ib = 0; ib < (int)loopsB.size(); ++ib)
944     Объявляет — const auto& la = loopsA[ia];
945     Объявляет — const auto& lb = loopsB[ib];
947     Если (!allowDiffCount && la.size() != lb.size())
948       Переходит к следующей итерации — continue;
951     Объявляет — bool allWithinTol = true;
952     Объявляет — T maxDist = T(0);
953     Перебор — for (int vi : la)
955       Объявляет — const Eigen::Matrix<T, 3, 1> posA = meshA.Vertices().col(vi);
956       Объявляет — T bestDistSq = std::numeric_limits<T>::max();
957       Перебор — for (int vj : lb)
959         Объявляет — const T dSq = (posA - meshB.Vertices().col(vj)).squaredNorm();
960         Если (dSq < bestDistSq)
960           Записывает в bestDistSq значение dSq
962       Если (bestDistSq > tolSq)
964         Записывает в allWithinTol значение false
965         Выходит из ближайшего цикла или switch — break;
967       Записывает в maxDist значение std::max(maxDist, std::sqrt(bestDistSq))
970     Если (allWithinTol)
971       Вызывает aligned.emplace_back(ia, ib)
975 Возвращает aligned
```

<a id="sym-499100"></a>

## MergeMeshesAlongBoundary

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/GeometryHelpers.h, строка 986 · function

```
Mesh<T> MergeMeshesAlongBoundary(const Mesh<T> & meshA,const Mesh<T> & meshB,const std::vector<int> & loopA,const std::vector<int> & loopB)
```

AST · строки 986–1067

```
992 Объявляет — const int numVertsA = meshA.NumVertices();
993 Объявляет — const int numVertsB = meshB.NumVertices();
996 Объявляет — std::unordered_map<int, int> bToA;
997 Перебор — for (int vb : loopB)
999   Объявляет — const Eigen::Matrix<T, 3, 1> posB = meshB.Vertices().col(vb);
1000   Объявляет — T bestDistSq = std::numeric_limits<T>::max();
1001   Объявляет — int bestA = -1;
1002   Перебор — for (int va : loopA)
1004     Объявляет — const T dSq = (posB - meshA.Vertices().col(va)).squaredNorm();
1005     Если (dSq < bestDistSq)
1007       Записывает в bestDistSq значение dSq
1008       Записывает в bestA значение va
1011   Если (bestA >= 0)
1012     Записывает в bToA[vb] значение bestA
1018 Объявляет — std::vector<int> bRemap(numVertsB, -1);
1019 Объявляет — int nextIdx = numVertsA;
1020 Цикл — for (int i = 0; i < numVertsB; ++i)
1022   Объявляет — auto it = bToA.find(i);
1023   Если (it != bToA.end())
1024     Записывает в bRemap[i] значение it->second
1025   Иначе
1026     Записывает в bRemap[i] значение nextIdx++
1029 Объявляет — const int totalVerts = nextIdx;
1032 Объявляет — Eigen::Matrix<T, 3, -1> vertices(3, totalVerts);
1033 Записывает в vertices.leftCols(numVertsA) значение meshA.Vertices()
1034 Цикл — for (int i = 0; i < numVertsB; ++i)
1036   Если (bRemap[i] >= numVertsA)
1037     Записывает в vertices.col(bRemap[i]) значение meshB.Vertices().col(i)
1041 Объявляет — const int numTrisA = meshA.NumTriangles();
1042 Объявляет — const int numTrisB = meshB.NumTriangles();
1043 Объявляет — Eigen::Matrix<int, 3, -1> tris(3, numTrisA + numTrisB);
1044 Записывает в tris.leftCols(numTrisA) значение meshA.Triangles()
1045 Цикл — for (int t = 0; t < numTrisB; ++t)
1047   Цикл — for (int k = 0; k < 3; ++k)
1048     Записывает в tris(k, numTrisA + t) значение bRemap[meshB.Triangles()(k, t)]
1052 Объявляет — Eigen::Matrix<int, 4, -1> quads(4, meshA.NumQuads() + meshB.NumQuads());
1053 Если (meshA.NumQuads() > 0)
1054   Записывает в quads.leftCols(meshA.NumQuads()) значение meshA.Quads()
1055 Цикл — for (int q = 0; q < meshB.NumQuads(); ++q)
1057   Цикл — for (int k = 0; k < 4; ++k)
1058     Записывает в quads(k, meshA.NumQuads() + q) значение bRemap[meshB.Quads()(k, q)]
1061 Объявляет — Mesh<T> result;
1062 Вызывает result.SetVertices(vertices)
1063 Вызывает result.SetTriangles(tris)
1064 Если (quads.cols() > 0)
1065   Вызывает result.SetQuads(quads)
1066 Возвращает result
```

<a id="sym-499101"></a>

## HalfEdgeMesh::HalfEdgeMesh

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/HalfEdgeMesh.h, строка 43 · prototype

```
HalfEdgeMesh::HalfEdgeMesh()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-499102"></a>

## HalfEdgeMesh::HalfEdgeMesh

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/HalfEdgeMesh.h, строка 44 · prototype

```
HalfEdgeMesh::HalfEdgeMesh(const HalfEdgeMesh & o)
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-499103"></a>

## HalfEdgeMesh::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/HalfEdgeMesh.h, строка 45 · prototype

```
HalfEdgeMesh & HalfEdgeMesh::operator =(const HalfEdgeMesh & o)
```

Явное объявление · строки 45–45

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-499104"></a>

## HalfEdgeMesh::HalfEdgeMesh

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/HalfEdgeMesh.h, строка 47 · prototype

```
HalfEdgeMesh::HalfEdgeMesh(const Mesh<T> & m)
```

Реализация для этой записи пока не установлена.

<a id="sym-499105"></a>

## HalfEdgeMesh::GetTopologicalSymmetry

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/HalfEdgeMesh.h, строка 49 · prototype

```
std::vector<int> HalfEdgeMesh::GetTopologicalSymmetry(const int referenceEdge) const
```

[Разбор связанной реализации](symbols-0500.md#sym-499863)

<a id="sym-499106"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/ImageHelpers.h, строка 8 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 8–22

```
13 Объявляет — const T offset = T(0.055);
14 Если (srgb < T(0.04045))
16   Возвращает srgb / T(12.92)
18 Иначе
20   Возвращает T(std::pow((srgb + offset) / (1.0 + offset), 2.4))
```

<a id="sym-499107"></a>

## linear2srgb

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/ImageHelpers.h, строка 25 · function

```
T linear2srgb(T linear)
```

AST · строки 25–35

```
27 Если (linear < T(0.0031308))
29   Возвращает T(12.92) * linear
31 Иначе
33   Возвращает T(1.055) * std::pow(linear, T(1.0) / T(2.4)) - T(0.055)
```

<a id="sym-499108"></a>

## BytesForPixelDepth

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/ImageView.h, строка 17 · function

```
int BytesForPixelDepth(PixelDepth pixelDepth)
```

AST · строки 17–26

```
19 Выбор ветви — switch (pixelDepth)
21   Ветка PixelDepth::UINT8
21     Возвращает 1
22   Ветка PixelDepth::UINT16
22     Возвращает 2
23   Ветка PixelDepth::FLOAT
23     Возвращает 4
25 Возвращает 0
```

<a id="sym-499109"></a>

## ImageView::ImageView

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/ImageView.h, строка 31 · function

```
ImageView::ImageView(void * imageData,int width,int height,PixelFormat pixelFormat,PixelDepth pixelDepth)
```

AST · строки 31–37

```
32 Инициализирует — : m_imageData(imageData) , m_width(width) , m_height(height) , m_pixelFormat(pixelFormat) , m_pixelDepth(pixelDepth)
37 Пустое тело функции.
```

<a id="sym-499110"></a>

## ImageView::Data

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/ImageView.h, строка 39 · function

```
void * ImageView::Data()
```

AST · строки 39–39

```
39 Возвращает m_imageData
```

<a id="sym-499111"></a>

## ImageView::Data

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/ImageView.h, строка 40 · function

```
const void * ImageView::Data() const
```

AST · строки 40–40

```
40 Возвращает m_imageData
```

<a id="sym-499112"></a>

## ImageView::Width

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/ImageView.h, строка 41 · function

```
int ImageView::Width() const
```

AST · строки 41–41

```
41 Возвращает m_width
```

<a id="sym-499113"></a>

## ImageView::Height

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/ImageView.h, строка 42 · function

```
int ImageView::Height() const
```

AST · строки 42–42

```
42 Возвращает m_height
```

<a id="sym-499114"></a>

## ImageView::GetPixelFormat

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/ImageView.h, строка 43 · function

```
PixelFormat ImageView::GetPixelFormat() const
```

AST · строки 43–43

```
43 Возвращает m_pixelFormat
```

<a id="sym-499115"></a>

## ImageView::GetPixelDepth

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/ImageView.h, строка 44 · function

```
PixelDepth ImageView::GetPixelDepth() const
```

AST · строки 44–44

```
44 Возвращает m_pixelDepth
```

<a id="sym-499116"></a>

## ImageView::GetSizeInBytes

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/ImageView.h, строка 45 · function

```
int ImageView::GetSizeInBytes() const
```

AST · строки 45–45

```
45 Возвращает NumChannels(GetPixelFormat()) * BytesForPixelDepth(GetPixelDepth()) * Width() * Height()
```

<a id="sym-499117"></a>

## ConstImageView::ConstImageView

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/ImageView.h, строка 58 · function

```
ConstImageView::ConstImageView(const void * imageData,int width,int height,PixelFormat pixelFormat,PixelDepth pixelDepth)
```

AST · строки 58–64

```
59 Инициализирует — : m_imageData(imageData) , m_width(width) , m_height(height) , m_pixelFormat(pixelFormat) , m_pixelDepth(pixelDepth)
64 Пустое тело функции.
```

<a id="sym-499118"></a>

## ConstImageView::ConstImageView

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/ImageView.h, строка 66 · function

```
ConstImageView::ConstImageView(const ImageView & other)
```

AST · строки 66–72

```
67 Инициализирует — : m_imageData(other.Data()) , m_width(other.Width()) , m_height(other.Height()) , m_pixelFormat(other.GetPixelFormat()) , m_pixelDepth(other.GetPixelDepth())
72 Пустое тело функции.
```

<a id="sym-499119"></a>

## ConstImageView::Data

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/ImageView.h, строка 74 · function

```
const void * ConstImageView::Data() const
```

AST · строки 74–74

```
74 Возвращает m_imageData
```

<a id="sym-499120"></a>

## ConstImageView::Width

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/ImageView.h, строка 75 · function

```
int ConstImageView::Width() const
```

AST · строки 75–75

```
75 Возвращает m_width
```

<a id="sym-499121"></a>

## ConstImageView::Height

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/ImageView.h, строка 76 · function

```
int ConstImageView::Height() const
```

AST · строки 76–76

```
76 Возвращает m_height
```

<a id="sym-499122"></a>

## ConstImageView::GetPixelFormat

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/ImageView.h, строка 77 · function

```
PixelFormat ConstImageView::GetPixelFormat() const
```

AST · строки 77–77

```
77 Возвращает m_pixelFormat
```

<a id="sym-499123"></a>

## ConstImageView::GetPixelDepth

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/ImageView.h, строка 78 · function

```
PixelDepth ConstImageView::GetPixelDepth() const
```

AST · строки 78–78

```
78 Возвращает m_pixelDepth
```

<a id="sym-499124"></a>

## ConstImageView::GetSizeInBytes

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/ImageView.h, строка 79 · function

```
int ConstImageView::GetSizeInBytes() const
```

AST · строки 79–79

```
79 Возвращает NumChannels(GetPixelFormat()) * BytesForPixelDepth(GetPixelDepth()) * Width() * Height()
```

<a id="sym-499125"></a>

## IncrementalPCA::AddTrainingData

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/IncrementalPCA.h, строка 63 · function

```
void IncrementalPCA::AddTrainingData(const Eigen::Matrix<T,-1,-1> & dataMatrix,T forgetFactor,int maxModes,T maxVariance,DataOrder order)
```

AST · строки 63–81

```
65 Вызывает assert(dataMatrix.cols() > 0)
66 Вызывает assert(dataMatrix.rows() > 0)
67 Вызывает assert(forgetFactor >= 0)
68 Вызывает assert(forgetFactor <= 1)
69 Вызывает assert(!IsTrained() || (order == DataOrder::ColsAreExamples && dataMatrix.rows() == NumVariables()) || (order == DataOrder::RowsAreExamples && dataMatrix.cols() == NumVariables()))
73 Если (!IsTrained())
75   Вызывает Train(dataMatrix, maxModes, maxVariance, order)
77 Иначе
79   Вызывает Update(dataMatrix, forgetFactor, maxModes, maxVariance, order)
```

<a id="sym-499126"></a>

## IncrementalPCA::IsTrained

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/IncrementalPCA.h, строка 86 · function

```
bool IncrementalPCA::IsTrained()
```

AST · строки 86–86

```
86 Возвращает m_isTrained
```

<a id="sym-499127"></a>

## IncrementalPCA::Reset

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/IncrementalPCA.h, строка 92 · function

```
void IncrementalPCA::Reset()
```

AST · строки 92–96

```
94 Записывает в m_n значение 0
95 Записывает в m_isTrained значение false
```

<a id="sym-499128"></a>

## IncrementalPCA::Parameterize

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/IncrementalPCA.h, строка 108 · function

```
Eigen::Matrix<T,-1,-1> IncrementalPCA::Parameterize(const Eigen::Matrix<T,-1,-1> & dataMatrix,DataOrder order)
```

AST · строки 108–123

```
110 Вызывает assert(IsTrained() && ((order == DataOrder::ColsAreExamples && dataMatrix.rows() == NumVariables()) || (order == DataOrder::RowsAreExamples && dataMatrix.cols() == NumVariables())))
113 Если (DataOrder::ColsAreExamples == order)
115   Объявляет — Eigen::Matrix<T, -1, -1> meanSubtractedData = dataMatrix.colwise() - m_mean;
116   Возвращает m_U.transpose() * meanSubtractedData
118 Иначе
120   Объявляет — Eigen::Matrix<T, -1, -1> meanSubtractedData = dataMatrix.transpose().colwise() - m_mean;
121   Возвращает (m_U.transpose() * meanSubtractedData).transpose()
```

<a id="sym-499129"></a>

## IncrementalPCA::Reconstruct

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/IncrementalPCA.h, строка 135 · function

```
Eigen::Matrix<T,-1,-1> IncrementalPCA::Reconstruct(const Eigen::Matrix<T,-1,-1> & parameterMatrix,DataOrder order)
```

AST · строки 135–151

```
137 Вызывает assert(IsTrained() && ((order == DataOrder::ColsAreExamples && parameterMatrix.rows() == NumVariables()) || (order == DataOrder::RowsAreExamples && parameterMatrix.cols() == NumVariables())))
141 Если (DataOrder::ColsAreExamples == order)
143   Объявляет — Eigen::Matrix<T, -1, -1> temp = (m_U * parameterMatrix);
144   Возвращает temp.colwise() + m_mean
146 Иначе
148   Объявляет — Eigen::Matrix<T, -1, -1> temp = (m_U * parameterMatrix.transpose());
149   Возвращает (temp.colwise() + m_mean).transpose()
```

<a id="sym-499130"></a>

## IncrementalPCA::BestFit

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/IncrementalPCA.h, строка 163 · function

```
Eigen::Matrix<T,-1,-1> IncrementalPCA::BestFit(const Eigen::Matrix<T,-1,-1> & dataMatrix,DataOrder order)
```

AST · строки 163–170

```
165 Вызывает assert(IsTrained() && ((order == DataOrder::ColsAreExamples && dataMatrix.rows() == NumVariables()) || (order == DataOrder::RowsAreExamples && dataMatrix.cols() == NumVariables())))
169 Возвращает Reconstruct(Parameterize(dataMatrix, order), order)
```

<a id="sym-499131"></a>

## IncrementalPCA::NumModes

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/IncrementalPCA.h, строка 176 · function

```
int IncrementalPCA::NumModes()
```

AST · строки 176–176

```
176 Возвращает int(m_U.cols())
```

<a id="sym-499132"></a>

## IncrementalPCA::NumVariables

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/IncrementalPCA.h, строка 182 · function

```
int IncrementalPCA::NumVariables()
```

AST · строки 182–182

```
182 Возвращает int(m_U.rows())
```

<a id="sym-499133"></a>

## IncrementalPCA::StandardDeviations

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/IncrementalPCA.h, строка 188 · function

```
const Eigen::Vector<T,-1> & IncrementalPCA::StandardDeviations()
```

Границы Ctags · строки 188–188

```
188 Возвращает m_stds
```

<a id="sym-499134"></a>

## IncrementalPCA::U

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/IncrementalPCA.h, строка 194 · function

```
const Eigen::Matrix<T,-1,-1> & IncrementalPCA::U()
```

Границы Ctags · строки 194–194

```
194 Возвращает m_U
```

<a id="sym-499135"></a>

## IncrementalPCA::Mean

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/IncrementalPCA.h, строка 200 · function

```
const Eigen::VectorX<T> & IncrementalPCA::Mean()
```

Границы Ctags · строки 200–200

```
200 Возвращает m_mean
```

<a id="sym-499136"></a>

## IncrementalPCA::Train

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/IncrementalPCA.h, строка 211 · function

```
void IncrementalPCA::Train(const Eigen::Matrix<T,-1,-1> & dataMatrix,int maxModes,T maxVariance,DataOrder order)
```

AST · строки 211–278

```
213 Вызывает assert(dataMatrix.cols() > 0)
214 Вызывает assert(dataMatrix.rows() > 0)
215 Вызывает assert(maxModes > 0)
217 Объявляет — Eigen::Matrix<T, -1, -1> meanCenteredDataMatrix;
219 Если (DataOrder::ColsAreExamples == order)
221   Записывает в m_mean значение dataMatrix.rowwise().mean()
222   Записывает в meanCenteredDataMatrix значение dataMatrix.colwise() - m_mean
224 Иначе
226   Записывает в m_mean значение dataMatrix.transpose().rowwise().mean()
227   Записывает в meanCenteredDataMatrix значение dataMatrix.transpose().colwise() - m_mean
230 Объявляет — Eigen::JacobiSVD<Eigen::Matrix<T, -1, -1>> svd(meanCenteredDataMatrix, Eigen::ComputeThinU | Eigen::ComputeThinV);
231 Записывает в m_U значение svd.matrixU()
234 Объявляет — Eigen::Matrix<T, -1, -1> absU = m_U.array().abs();
235 Цикл — for (int c = 0; c < absU.cols(); c++)
237   Объявляет — int i = 0;
238   Вызывает absU.col(c).maxCoeff(&i)
239   Если (m_U.col(c)(i) < 0)
241     Обновляет m_U.col(c) операцией *= с -T(1.0f)
245 Записывает в m_singularValues значение svd.singularValues()
246 Записывает в m_n значение static_cast<T>(meanCenteredDataMatrix.cols())
247 Записывает в m_stds значение m_singularValues / sqrt(T(m_n - 1))
250 Объявляет — T actualMaxVariance = std::min(T(0.99999), maxVariance);
251 Объявляет — T totalVariance = 0;
252 Цикл — for (int i = 0; i < int(m_stds.size()); i++)
254   Объявляет — const T variance = m_stds[i] * m_stds[i];
255   Обновляет totalVariance операцией += с variance
257 Объявляет — T sumVariance = 0;
258 Объявляет — int finalIndex = 0;
259 Цикл — for (int i = 0; i < int(m_stds.size()); i++)
261   Объявляет — const T variance = m_stds[i] * m_stds[i];
262   Обновляет sumVariance операцией += с variance
263   Если (sumVariance / totalVariance <= actualMaxVariance)
265     Записывает в finalIndex значение i
269 Объявляет — int rows = static_cast<int>(meanCenteredDataMatrix.rows());
270 Объявляет — int cols = static_cast<int>(meanCenteredDataMatrix.cols());
271 Объявляет — int hardMax = std::min(std::min(maxModes, std::min(rows, cols) - 1), finalIndex + 1);
272 Если (m_U.cols() > hardMax)
274   Вызывает m_U.conservativeResize(m_U.rows(), hardMax)
275   Вызывает m_singularValues.conservativeResize(hardMax)
277 Записывает в m_isTrained значение true
```

<a id="sym-499137"></a>

## IncrementalPCA::Update

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/IncrementalPCA.h, строка 280 · function

```
void IncrementalPCA::Update(const Eigen::Matrix<T,-1,-1> & dataMatrix,T forgetFactor,int maxModes,T maxVariance,DataOrder order)
```

AST · строки 280–390

```
282 Вызывает assert(dataMatrix.cols() > 0)
283 Вызывает assert(forgetFactor >= 0)
284 Вызывает assert(forgetFactor <= 1)
287 Объявляет — Eigen::VectorX<T> meanOfNewData;
288 Объявляет — Eigen::Matrix<T, -1, -1> bHat;
289 Если (DataOrder::ColsAreExamples == order)
291   Записывает в meanOfNewData значение dataMatrix.rowwise().mean()
292   Записывает в bHat значение dataMatrix.colwise() - meanOfNewData
294 Иначе
296   Записывает в meanOfNewData значение dataMatrix.transpose().rowwise().mean()
297   Записывает в bHat значение dataMatrix.transpose().colwise() - meanOfNewData
299 Объявляет — T nNewExamples = static_cast<T>(bHat.cols());
302 Объявляет — T weight1 = static_cast<T>(forgetFactor * m_n) / static_cast<T>(forgetFactor * m_n + nNewExamples);
303 Объявляет — T weight2 = static_cast<T>(nNewExamples) / static_cast<T>(forgetFactor * m_n + nNewExamples);
304 Объявляет — Eigen::VectorX<T> newCombinedMean = weight1 * m_mean + weight2 * meanOfNewData;
306 Вызывает bHat.conservativeResize(bHat.rows(), bHat.cols() + 1)
307 Объявляет — T multiplier = std::sqrt((nNewExamples * m_n) / (nNewExamples + m_n));
308 Записывает в bHat.col(bHat.cols() - 1) значение multiplier * (m_mean - meanOfNewData)
310 Объявляет — Eigen::Matrix<T, -1, -1> projection = m_U.transpose() * bHat;
311 Объявляет — Eigen::Matrix<T, -1, -1> residual = bHat - m_U * projection;
313 Объявляет — Eigen::JacobiSVD<Eigen::Matrix<T, -1, -1>> svd_orth(residual, Eigen::ComputeThinU | Eigen::ComputeThinV);
315 Объявляет — Eigen::Matrix<T, -1, -1> orth = svd_orth.matrixU();
316 Объявляет — Eigen::Matrix<T, -1, -1> Q;
317 Вызывает Q.resize(m_U.rows(), m_U.cols() + orth.cols())
318 Операция — Q << m_U, orth
320 Объявляет — Eigen::Matrix<T, -1, -1> topRow;
321 Объявляет — Eigen::Matrix<T, -1, -1> diag(m_singularValues.rows(), m_singularValues.rows());
322 Вызывает diag.setZero()
323 Цикл — for (int r = 0; r < diag.rows(); ++r)
325   Записывает в diag(r, r) значение m_singularValues(r)
328 Вызывает topRow.resize(diag.rows(), diag.cols() + projection.cols())
329 Операция — topRow << diag * forgetFactor, projection
330 Объявляет — Eigen::Matrix<T, -1, -1> bottomRowL;
331 Объявляет — Eigen::Matrix<T, -1, -1> bottomRowR;
332 Объявляет — Eigen::Matrix<T, -1, -1> bottomRow;
334 Записывает в bottomRowR значение orth.transpose() * residual
335 Вызывает bottomRowL.resize(bottomRowR.rows(), topRow.cols() - bottomRowR.cols())
336 Вызывает bottomRowL.setZero()
337 Вызывает bottomRow.resize(bottomRowL.rows(), bottomRowL.cols() + bottomRowR.cols())
338 Операция — bottomRow << bottomRowL, bottomRowR
339 Объявляет — Eigen::Matrix<T, -1, -1> R;
340 Вызывает R.resize(topRow.rows() + bottomRow.rows(), topRow.cols())
341 Операция — R << topRow, bottomRow
343 Объявляет — Eigen::JacobiSVD<Eigen::Matrix<T, -1, -1>> svd(R, Eigen::ComputeThinU | Eigen::ComputeThinV);
344 Объявляет — Eigen::Matrix<T, -1, -1> newU = svd.matrixU();
347 Объявляет — Eigen::Matrix<T, -1, -1> absU = newU.array().abs();
348 Цикл — for (int c = 0; c < absU.cols(); c++)
350   Объявляет — int i = 0;
351   Вызывает absU.col(c).maxCoeff(&i)
352   Если (newU.col(c)(i) < 0)
354     Обновляет newU.col(c) операцией *= с -T(1.0f)
358 Записывает в m_U значение Q * newU
359 Записывает в m_mean значение newCombinedMean
360 Записывает в m_singularValues значение svd.singularValues()
361 Записывает в m_mean значение newCombinedMean
362 Записывает в m_n значение nNewExamples + forgetFactor * m_n
363 Записывает в m_stds значение m_singularValues / sqrt(T(m_n - 1))
365 Объявляет — T totalVariance = 0;
366 Цикл — for (int i = 0; i < int(m_stds.size()); i++)
368   Объявляет — const T variance = m_stds[i] * m_stds[i];
369   Обновляет totalVariance операцией += с variance
371 Объявляет — T sumVariance = 0;
372 Объявляет — int finalIndex = 0;
373 Объявляет — T actualMaxVariance = std::min(T(0.99999), maxVariance);
374 Цикл — for (int i = 0; i < int(m_stds.size()); i++)
376   Объявляет — const T variance = m_stds[i] * m_stds[i];
377   Обновляет sumVariance операцией += с variance
378   Если (sumVariance / totalVariance <= actualMaxVariance)
380     Записывает в finalIndex значение i
384 Объявляет — int hardMax = std::min(maxModes, finalIndex + 1);
385 Если (m_U.cols() > hardMax)
387   Вызывает m_U.conservativeResize(m_U.rows(), hardMax)
388   Вызывает m_singularValues.conservativeResize(hardMax)
```

<a id="sym-499138"></a>

## nearestInterpolate

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Interpolation.h, строка 21 · function

```
TYPE nearestInterpolate(const TYPE * texture,float x,float y,int maxX,int maxY)
```

AST · строки 21–28

```
23 Объявляет — int xi1 = int(std::round(x));
24 Объявляет — int yi1 = int(std::round(y));
25 Записывает в xi1 значение std::clamp(xi1, 0, maxX)
26 Записывает в yi1 значение std::clamp(yi1, 0, maxY)
27 Возвращает texture[yi1 * (maxX + 1) + xi1]
```

<a id="sym-499139"></a>

## bilinearInterpolate

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Interpolation.h, строка 32 · function

```
TYPE bilinearInterpolate(const TYPE * texture,float x,float y,int maxX,int maxY)
```

AST · строки 32–48

```
34 Объявляет — int xi1 = int(std::floor(x));
35 Объявляет — int yi1 = int(std::floor(y));
36 Объявляет — int xi2 = xi1 + 1;
37 Объявляет — int yi2 = yi1 + 1;
38 Объявляет — float wx2 = x - xi1;
39 Объявляет — float wy2 = y - yi1;
40 Записывает в xi1 значение std::clamp(xi1, 0, maxX)
41 Записывает в xi2 значение std::clamp(xi2, 0, maxX)
42 Записывает в yi1 значение std::clamp(yi1, 0, maxY)
43 Записывает в yi2 значение std::clamp(yi2, 0, maxY)
44 Возвращает (1.f - wx2) * (1.f - wy2) * texture[yi1 * (maxX + 1) + xi1] + (wx2) * (1.f - wy2) * texture[yi1 * (maxX + 1) + xi2] + (1.f - wx2) * (wy2) * texture[yi2 * (maxX + 1) + xi1] + (wx2) * (wy2) * texture[yi2 * (maxX + 1) + xi2]
```

<a id="sym-499140"></a>

## cubicValue

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Interpolation.h, строка 52 · function

```
TYPE cubicValue(float t,TYPE fm,TYPE f0,TYPE f1,TYPE f2)
```

AST · строки 52–60

```
54 Объявляет — const float A = -0.75f;
55 Объявляет — const float coeff0 = ((A * (t + 1) - 5 * A) * (t + 1) + 8 * A) * (t + 1) - 4 * A;
56 Объявляет — const float coeff1 = ((A + 2) * t - (A + 3)) * t * t + 1;
57 Объявляет — const float coeff2 = ((A + 2) * (1 - t) - (A + 3)) * (1 - t) * (1 - t) + 1;
58 Объявляет — const float coeff3 = 1.f - coeff0 - coeff1 - coeff2;
59 Возвращает coeff0 * fm + coeff1 * f0 + coeff2 * f1 + coeff3 * f2
```

<a id="sym-499141"></a>

## cubicInterpolate

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Interpolation.h, строка 64 · function

```
TYPE cubicInterpolate(const TYPE * texture,float x,float y,int maxX,int maxY)
```

AST · строки 64–90

```
66 Объявляет — int xi1 = int(std::floor(x));
67 Объявляет — int yi1 = int(std::floor(y));
68 Объявляет — int xi2 = xi1 + 1;
69 Объявляет — int yi2 = yi1 + 1;
70 Объявляет — const float tx1 = (x - xi1);
71 Объявляет — const float ty1 = (y - yi1);
72 Объявляет — const int xi0 = std::clamp(xi1 - 1, 0, maxX);
73 Объявляет — const int xi3 = std::clamp(xi2 + 1, 0, maxX);
74 Записывает в xi1 значение std::clamp(xi1, 0, maxX)
75 Записывает в xi2 значение std::clamp(xi2, 0, maxX)
77 Объявляет — const int yi0 = std::clamp(yi1 - 1, 0, maxY);
78 Объявляет — const int yi3 = std::clamp(yi2 + 1, 0, maxY);
79 Записывает в yi1 значение std::clamp(yi1, 0, maxY)
80 Записывает в yi2 значение std::clamp(yi2, 0, maxY)
81 Объявляет — const TYPE bm = cubicValue(tx1, texture[yi0 * (maxX + 1) + xi0], texture[yi0 * (maxX + 1) + xi1], texture[yi0 * (maxX + 1) + xi2], texture[yi0 * (maxX + 1) + xi3]);
83 Объявляет — const TYPE b0 = cubicValue(tx1, texture[yi1 * (maxX + 1) + xi0], texture[yi1 * (maxX + 1) + xi1], texture[yi1 * (maxX + 1) + xi2], texture[yi1 * (maxX + 1) + xi3]);
85 Объявляет — const TYPE b1 = cubicValue(tx1, texture[yi2 * (maxX + 1) + xi0], texture[yi2 * (maxX + 1) + xi1], texture[yi2 * (maxX + 1) + xi2], texture[yi2 * (maxX + 1) + xi3]);
87 Объявляет — const TYPE b2 = cubicValue(tx1, texture[yi3 * (maxX + 1) + xi0], texture[yi3 * (maxX + 1) + xi1], texture[yi3 * (maxX + 1) + xi2], texture[yi3 * (maxX + 1) + xi3]);
89 Возвращает cubicValue(ty1, bm, b0, b1, b2)
```

<a id="sym-499142"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Jacobians.h, строка 8 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 8–37

```
20 Объявляет — std::vector<Eigen::Triplet<T>> triplets;
21 Вызывает triplets.reserve(R * C * K)
22 Цикл — for (int c = 0; c < C; c++)
24   Цикл — for (int r = 0; r < R; r++)
26     Цикл — for (int k = 0; k < K; k++)
29       Вызывает triplets.push_back(Eigen::Triplet<T>(R * c + r, K * c + k, M.coeff(r, k)))
33 Объявляет — SparseMatrix<T> dAdX(R * C, K * C);
35 Вызывает dAdX.setFromTriplets(triplets.begin(), triplets.end())
36 Возвращает dAdX
```

<a id="sym-499143"></a>

## JacobianOfPremultipliedMatrixDense

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Jacobians.h, строка 40 · function

```
Eigen::Matrix<T,R * C,K * C,Eigen::RowMajor> JacobianOfPremultipliedMatrixDense(const Eigen::Matrix<T,R,K> & M)
```

AST · строки 40–55

```
42 Объявляет — Eigen::Matrix<T, R* C, K* C, Eigen::RowMajor> dAdX = Eigen::Matrix<T, R* C, K* C, Eigen::RowMajor>::Zero();
43 Цикл — for (int c = 0; c < C; c++)
45   Цикл — for (int r = 0; r < R; r++)
47     Цикл — for (int k = 0; k < K; k++)
50       Записывает в dAdX(R * c + r, K * c + k) значение M.coeff(r, k)
54 Возвращает dAdX
```

<a id="sym-499144"></a>

## JacobianOfPostmultipliedMatrix

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Jacobians.h, строка 65 · function

```
SparseMatrix<T> JacobianOfPostmultipliedMatrix(const Eigen::Matrix<T,K,C> & M)
```

AST · строки 65–84

```
67 Объявляет — std::vector<Eigen::Triplet<T>> triplets;
68 Вызывает triplets.reserve(R * C * K)
69 Цикл — for (int c = 0; c < C; c++)
71   Цикл — for (int r = 0; r < R; r++)
73     Цикл — for (int k = 0; k < K; k++)
76       Вызывает triplets.push_back(Eigen::Triplet<T>(R * c + r, R * k + r, M.coeff(k, c)))
80 Объявляет — SparseMatrix<T> dAdX(R * C, R * K);
82 Вызывает dAdX.setFromTriplets(triplets.begin(), triplets.end())
83 Возвращает dAdX
```

<a id="sym-499145"></a>

## JacobianOfCrossProductMatrix

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Jacobians.h, строка 108 · function

```
SparseMatrix<T> JacobianOfCrossProductMatrix(const T SCALE=T (1.0))
```

AST · строки 108–166

```
110 Объявляет — SparseMatrix<T> J(3 * 3, 3);
111 Вызывает J.resizeNonZeros(6)
122 Объявляет — int* outputRowIndices = J.outerIndexPtr();
123 Объявляет — int* outputColIndices = J.innerIndexPtr();
124 Объявляет — T* outputValues = J.valuePtr();
125 Объявляет — int outputCurrIndex = 0;
127 Записывает в outputRowIndices[0] значение outputCurrIndex
129 Записывает в outputRowIndices[1] значение outputCurrIndex
130 Записывает в outputColIndices[outputCurrIndex] значение 2
131 Записывает в outputValues[outputCurrIndex] значение SCALE
132 Операция — outputCurrIndex++
134 Записывает в outputRowIndices[2] значение outputCurrIndex
135 Записывает в outputColIndices[outputCurrIndex] значение 1
136 Записывает в outputValues[outputCurrIndex] значение -SCALE
137 Операция — outputCurrIndex++
139 Записывает в outputRowIndices[3] значение outputCurrIndex
140 Записывает в outputColIndices[outputCurrIndex] значение 2
141 Записывает в outputValues[outputCurrIndex] значение -SCALE
142 Операция — outputCurrIndex++
144 Записывает в outputRowIndices[4] значение outputCurrIndex
146 Записывает в outputRowIndices[5] значение outputCurrIndex
147 Записывает в outputColIndices[outputCurrIndex] значение 0
148 Записывает в outputValues[outputCurrIndex] значение SCALE
149 Операция — outputCurrIndex++
151 Записывает в outputRowIndices[6] значение outputCurrIndex
152 Записывает в outputColIndices[outputCurrIndex] значение 1
153 Записывает в outputValues[outputCurrIndex] значение SCALE
154 Операция — outputCurrIndex++
156 Записывает в outputRowIndices[7] значение outputCurrIndex
157 Записывает в outputColIndices[outputCurrIndex] значение 0
158 Записывает в outputValues[outputCurrIndex] значение -SCALE
159 Операция — outputCurrIndex++
161 Записывает в outputRowIndices[8] значение outputCurrIndex
163 Записывает в outputRowIndices[9] значение outputCurrIndex
165 Возвращает J
```

<a id="sym-499146"></a>

## JacobianOfCrossProductMatrixPostMultipliedByMatrix

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Jacobians.h, строка 206 · function

```
SparseMatrix<T> JacobianOfCrossProductMatrixPostMultipliedByMatrix(Eigen::Map<const Eigen::Matrix<T,3,C>> M,const T SCALE=T (1.0))
```

AST · строки 206–263

```
208 Объявляет — SparseMatrix<T> J(3 * C, 3);
209 Вызывает J.resizeNonZeros(6 * C)
222 Объявляет — int* outputRowIndices = J.outerIndexPtr();
223 Объявляет — int* outputColIndices = J.innerIndexPtr();
224 Объявляет — T* outputValues = J.valuePtr();
225 Объявляет — int outputCurrIndex = 0;
227 Цикл — for (int c = 0; c < C; c++)
229   Записывает в outputRowIndices[3 * c + 0] значение outputCurrIndex
231   Записывает в outputColIndices[outputCurrIndex] значение 1
232   Записывает в outputValues[outputCurrIndex] значение SCALE * M.coeff(2, c)
233   Операция — outputCurrIndex++
235   Записывает в outputColIndices[outputCurrIndex] значение 2
236   Записывает в outputValues[outputCurrIndex] значение -SCALE* M.coeff(1, c)
237   Операция — outputCurrIndex++
239   Записывает в outputRowIndices[3 * c + 1] значение outputCurrIndex
241   Записывает в outputColIndices[outputCurrIndex] значение 2
242   Записывает в outputValues[outputCurrIndex] значение SCALE * M.coeff(0, c)
243   Операция — outputCurrIndex++
245   Записывает в outputColIndices[outputCurrIndex] значение 0
246   Записывает в outputValues[outputCurrIndex] значение -SCALE* M.coeff(2, c)
247   Операция — outputCurrIndex++
249   Записывает в outputRowIndices[3 * c + 2] значение outputCurrIndex
251   Записывает в outputColIndices[outputCurrIndex] значение 0
252   Записывает в outputValues[outputCurrIndex] значение SCALE * M.coeff(1, c)
253   Операция — outputCurrIndex++
255   Записывает в outputColIndices[outputCurrIndex] значение 1
256   Записывает в outputValues[outputCurrIndex] значение -SCALE* M.coeff(0, c)
257   Операция — outputCurrIndex++
259 Записывает в outputRowIndices[3 * C] значение outputCurrIndex
260 Вызывает CARBON_ASSERT(outputCurrIndex == 6 * C, "total index increments do not match number of non-zeros")
262 Возвращает J
```

<a id="sym-499147"></a>

## JacobianOfCrossProductMatrixPreMultipliedByMatrix

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Jacobians.h, строка 296 · function

```
SparseMatrix<T> JacobianOfCrossProductMatrixPreMultipliedByMatrix(Eigen::Map<const Eigen::Matrix<T,R,3>> M,const T SCALE=T (1.0))
```

AST · строки 296–365

```
303 Объявляет — SparseMatrix<T> J(R * 3, 3);
304 Вызывает J.resizeNonZeros(R * 6)
320 Объявляет — int* outputRowIndices = J.outerIndexPtr();
321 Объявляет — int* outputColIndices = J.innerIndexPtr();
322 Объявляет — T* outputValues = J.valuePtr();
323 Объявляет — int outputCurrIndex = 0;
324 Цикл — for (int r = 0; r < R; r++)
326   Записывает в outputRowIndices[R * 0 + r] значение outputCurrIndex
328   Записывает в outputColIndices[outputCurrIndex] значение 1
329   Записывает в outputValues[outputCurrIndex] значение -SCALE* M.coeff(r, 2)
330   Операция — outputCurrIndex++
332   Записывает в outputColIndices[outputCurrIndex] значение 2
333   Записывает в outputValues[outputCurrIndex] значение SCALE * M.coeff(r, 1)
334   Операция — outputCurrIndex++
336 Цикл — for (int r = 0; r < R; r++)
338   Записывает в outputRowIndices[R * 1 + r] значение outputCurrIndex
340   Записывает в outputColIndices[outputCurrIndex] значение 0
341   Записывает в outputValues[outputCurrIndex] значение SCALE * M.coeff(r, 2)
342   Операция — outputCurrIndex++
344   Записывает в outputColIndices[outputCurrIndex] значение 2
345   Записывает в outputValues[outputCurrIndex] значение -SCALE* M.coeff(r, 0)
346   Операция — outputCurrIndex++
349 Цикл — for (int r = 0; r < R; r++)
351   Записывает в outputRowIndices[R * 2 + r] значение outputCurrIndex
353   Записывает в outputColIndices[outputCurrIndex] значение 0
354   Записывает в outputValues[outputCurrIndex] значение -SCALE* M.coeff(r, 1)
355   Операция — outputCurrIndex++
357   Записывает в outputColIndices[outputCurrIndex] значение 1
358   Записывает в outputValues[outputCurrIndex] значение SCALE * M.coeff(r, 0)
359   Операция — outputCurrIndex++
361 Записывает в outputRowIndices[R * 3] значение outputCurrIndex
362 Вызывает CARBON_ASSERT(outputCurrIndex == R * 6, "total index increments do not match number of non-zeros")
364 Возвращает J
```

<a id="sym-499148"></a>

## LodGenerationConfiguration::LodData::ReadJson

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/LodGeneration.h, строка 35 · prototype

```
bool LodGenerationConfiguration::LodData::ReadJson(const JsonElement & element,const std::string & baseDir,bool isFileBased=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-499149"></a>

## LodGenerationConfiguration::LodGenerationData::ReadJson

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/LodGeneration.h, строка 42 · prototype

```
bool LodGenerationConfiguration::LodGenerationData::ReadJson(const JsonElement & element,const std::string & baseDir,bool isFileBased=true)
```

[Разбор связанной реализации](symbols-0500.md#sym-499867)

<a id="sym-499150"></a>

## LodGenerationConfiguration::LodGenerationConfiguration

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/LodGeneration.h, строка 45 · prototype

```
LodGenerationConfiguration::LodGenerationConfiguration()
```

Явное объявление · строки 45–45

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-499151"></a>

## LodGenerationConfiguration::Load

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/LodGeneration.h, строка 48 · prototype

```
bool LodGenerationConfiguration::Load(const std::string & filenameOrData)
```

[Разбор связанной реализации](symbols-0500.md#sym-499868)

Комментарий исходника

```
! Load data from either file or the data directly.
```

<a id="sym-499152"></a>

## LodGenerationConfiguration::RigPartLodGenerationData

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/LodGeneration.h, строка 50 · function

```
const std::map<std::string,LodGenerationData> & LodGenerationConfiguration::RigPartLodGenerationData() const
```

Границы Ctags · строки 50–53

```
52 Возвращает m_rigPartLodGenerationData
```

<a id="sym-499153"></a>

## LodGenerationConfiguration::LoadJson

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/LodGeneration.h, строка 58 · prototype

```
bool LodGenerationConfiguration::LoadJson(const std::string & jsonString,const std::string & baseDir,bool isFileBased)
```

[Разбор связанной реализации](symbols-0500.md#sym-499869)

<a id="sym-499154"></a>

## LodGeneration::LodGeneration

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/LodGeneration.h, строка 71 · prototype

```
LodGeneration::LodGeneration()
```

[Разбор связанной реализации](symbols-0500.md#sym-499870)

<a id="sym-499155"></a>

## LodGeneration::SetThreadPool

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/LodGeneration.h, строка 74 · prototype

```
void LodGeneration::SetThreadPool(const std::shared_ptr<TITAN_NAMESPACE::TaskThreadPool> & taskThreadPool)
```

[Разбор связанной реализации](symbols-0500.md#sym-499871)

Комментарий исходника

```
! Set a threadpool for parallelization of lod generation tasks (if not set, the default global threadpool will be used)
```

<a id="sym-499156"></a>

## LodGeneration::Init

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/LodGeneration.h, строка 77 · prototype

```
bool LodGeneration::Init(const LodGenerationConfiguration<T> & config)
```

[Разбор связанной реализации](symbols-0500.md#sym-499872)

Комментарий исходника

```
! initialize the lod generation object from a config
```

<a id="sym-499157"></a>

## LodGeneration::Apply

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/LodGeneration.h, строка 80 · prototype

```
bool LodGeneration::Apply(std::map<std::string,Eigen::Matrix<T,3,-1>> & lod0MeshVertices,std::map<std::string,Eigen::Matrix<T,3,-1>> & higherLodMeshVertices,bool bAllowMissingMeshes=false) const
```

[Разбор связанной реализации](symbols-0500.md#sym-499875)

Комментарий исходника

```
! apply lod generation to a map of mesh name to vertices, once the object has been initialized, and return the results for the higher lods as a map of mesh name to vertices
```

<a id="sym-499158"></a>

## LodGeneration::GetDriverMeshClosestPointBarycentricCoordinates

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/LodGeneration.h, строка 83 · prototype

```
void LodGeneration::GetDriverMeshClosestPointBarycentricCoordinates(std::map<std::string,std::vector<BarycentricCoordinates<T>>> & driverMeshClosestPointBarycentricCoordinates) const
```

[Разбор связанной реализации](symbols-0500.md#sym-499874)

Комментарий исходника

```
! once the object has been initialized, for each higher lod mesh, get the barycentric coordinates for the closest vertices on the driver mesh, returning the results as a map of mesh names to vector of barycemtric coordinates
```

<a id="sym-499159"></a>

## LodGeneration::LoadModelBinary

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/LodGeneration.h, строка 86 · prototype

```
bool LodGeneration::LoadModelBinary(const std::string & lodGenerationModelFile)
```

[Разбор связанной реализации](symbols-0500.md#sym-499881)

Комментарий исходника

```
! load from a binary lod generation model filename
```

<a id="sym-499160"></a>

## LodGeneration::SaveModelBinary

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/LodGeneration.h, строка 89 · prototype

```
bool LodGeneration::SaveModelBinary(const std::string & lodGenerationModelFile) const
```

[Разбор связанной реализации](symbols-0500.md#sym-499880)

Комментарий исходника

```
! save to a binary lod generation model filename
```

<a id="sym-499161"></a>

## LodGeneration::Lod0MeshNames

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/LodGeneration.h, строка 91 · function

```
const std::vector<std::string> & LodGeneration::Lod0MeshNames() const
```

Границы Ctags · строки 91–91

```
91 Возвращает m_baseMeshes
```

<a id="sym-499162"></a>

## LodGeneration::HigherLodMeshNames

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/LodGeneration.h, строка 92 · prototype

```
std::vector<std::string> LodGeneration::HigherLodMeshNames() const
```

[Разбор связанной реализации](symbols-0500.md#sym-499878)

<a id="sym-499163"></a>

## LodGeneration::LodForMesh

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/LodGeneration.h, строка 93 · prototype

```
int LodGeneration::LodForMesh(const std::string & meshName) const
```

[Разбор связанной реализации](symbols-0500.md#sym-499879)

<a id="sym-499164"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Mesh.h, строка 20 · prototype

```
TITAN_NAMESPACE CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE::io)
```

[Одноимённые определения макроса](macros.md#macro-159)

<a id="sym-499165"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Mesh.h, строка 26 · prototype

```
bool FromBinaryFile(FILE * pFile,Mesh<T> & mesh)
```

Реализация для этой записи пока не установлена.

<a id="sym-499166"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Mesh.h, строка 29 · prototype

```
bool FromBinaryFile(trio::BoundedIOStream * stream,Mesh<U> & mesh)
```

Реализация для этой записи пока не установлена.

<a id="sym-499167"></a>

## Mesh::Mesh

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Mesh.h, строка 55 · prototype

```
Mesh::Mesh()
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-499168"></a>

## Mesh::Mesh

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Mesh.h, строка 56 · prototype

```
Mesh::Mesh(const Mesh & o)
```

Явное объявление · строки 56–56

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-499169"></a>

## Mesh::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Mesh.h, строка 57 · prototype

```
Mesh & Mesh::operator =(const Mesh & o)
```

Явное объявление · строки 57–57

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-499170"></a>

## Mesh::NumVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Mesh.h, строка 59 · function

```
int Mesh::NumVertices() const
```

AST · строки 59–59

```
59 Возвращает int(m_vertices.cols())
```

<a id="sym-499171"></a>

## Mesh::NumTriangles

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Mesh.h, строка 60 · function

```
int Mesh::NumTriangles() const
```

AST · строки 60–60

```
60 Возвращает int(m_tris.cols())
```

<a id="sym-499172"></a>

## Mesh::NumQuads

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Mesh.h, строка 61 · function

```
int Mesh::NumQuads() const
```

AST · строки 61–61

```
61 Возвращает int(m_quads.cols())
```

<a id="sym-499173"></a>

## Mesh::Vertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Mesh.h, строка 63 · function

```
const Eigen::Matrix<T,3,-1> & Mesh::Vertices() const
```

Границы Ctags · строки 63–63

```
63 Возвращает m_vertices
```

<a id="sym-499174"></a>

## Mesh::SetVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Mesh.h, строка 65 · function

```
void Mesh::SetVertices(Eigen::Matrix<T,3,-1> && vertices)
```

AST · строки 65–65

```
65 Записывает в m_vertices значение std::move(vertices)
65 Вызывает ClearVertexNormals()
```

<a id="sym-499175"></a>

## Mesh::SetVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Mesh.h, строка 66 · function

```
void Mesh::SetVertices(const Eigen::Matrix<T,3,-1> & vertices)
```

AST · строки 66–66

```
66 Записывает в m_vertices значение vertices
66 Вызывает ClearVertexNormals()
```

<a id="sym-499176"></a>

## Mesh::Triangles

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Mesh.h, строка 68 · function

```
const Eigen::Matrix<int,3,-1> & Mesh::Triangles() const
```

Границы Ctags · строки 68–68

```
68 Возвращает m_tris
```

<a id="sym-499177"></a>

## Mesh::SetTriangles

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Mesh.h, строка 70 · function

```
void Mesh::SetTriangles(Eigen::Matrix<int,3,-1> && tris)
```

AST · строки 70–70

```
70 Записывает в m_tris значение std::move(tris)
70 Вызывает ClearVertexNormals()
```

<a id="sym-499178"></a>

## Mesh::SetTriangles

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Mesh.h, строка 71 · function

```
void Mesh::SetTriangles(const Eigen::Matrix<int,3,-1> & tris)
```

AST · строки 71–71

```
71 Записывает в m_tris значение tris
71 Вызывает ClearVertexNormals()
```

<a id="sym-499179"></a>

## Mesh::Quads

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Mesh.h, строка 73 · function

```
const Eigen::Matrix<int,4,-1> & Mesh::Quads() const
```

Границы Ctags · строки 73–73

```
73 Возвращает m_quads
```

<a id="sym-499180"></a>

## Mesh::SetQuads

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Mesh.h, строка 75 · function

```
void Mesh::SetQuads(Eigen::Matrix<int,4,-1> && quads)
```

AST · строки 75–75

```
75 Записывает в m_quads значение std::move(quads)
75 Вызывает ClearVertexNormals()
```

<a id="sym-499181"></a>

## Mesh::SetQuads

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Mesh.h, строка 76 · function

```
void Mesh::SetQuads(const Eigen::Matrix<int,4,-1> & quads)
```

AST · строки 76–76

```
76 Записывает в m_quads значение quads
76 Вызывает ClearVertexNormals()
```

<a id="sym-499182"></a>

## Mesh::SetTopology

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Mesh.h, строка 84 · prototype

```
void Mesh::SetTopology(const Eigen::VectorXi & topology,const Eigen::VectorXi & vIDs)
```

[Разбор связанной реализации](symbols-0500.md#sym-499896)

Комментарий исходника

```
Set the topology using the polygon format (as used in Maya).
@pre There should not be any prior tris and quads assigned to the mesh.
@param polygons      The number of vertices per polygons (only 3 for tris and 4 for quads are supported)
@param vIDs          The vertex IDs for the \p polygons (concatenated)
```

<a id="sym-499183"></a>

## Mesh::Validate

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Mesh.h, строка 90 · prototype

```
bool Mesh::Validate(bool checkVertexUsage) const
```

Комментарий исходника

```
Validates that all indices are correct (in bound)
@checkVertexUsage  Checks whether all vertices are being used
```

<a id="sym-499184"></a>

## Mesh::Triangulate

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Mesh.h, строка 100 · prototype

```
std::vector<std::pair<int,bool>> Mesh::Triangulate(TriangulationMethod triangulationMethod=TriangulationMethod::Quality,TaskThreadPool * taskThreadPool=nullptr)
```

[Разбор связанной реализации](symbols-0500.md#sym-499897)

<a id="sym-499185"></a>

## Mesh::TriangleAreas

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Mesh.h, строка 103 · prototype

```
Eigen::Vector<T,-1> Mesh::TriangleAreas() const
```

[Разбор связанной реализации](symbols-0500.md#sym-499899)

Комментарий исходника

```
! Calculates the triangle areas. (only works for pure triangle meshes)
```

<a id="sym-499186"></a>

## Mesh::VertexAreas

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Mesh.h, строка 109 · prototype

```
Eigen::Vector<T,-1> Mesh::VertexAreas() const
```

[Разбор связанной реализации](symbols-0500.md#sym-499900)

Комментарий исходника

```
Calculates the vertex areas (only works for pure triangle meshes) using the mixed area term as described in Fig. 4
Meyer et al, "Discrete Differential-Geometry Operators for Triangulated 2-Manifolds")
```

<a id="sym-499187"></a>

## Mesh::VertexMeanCurvatureNormals

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Mesh.h, строка 116 · prototype

```
Eigen::Matrix<T,3,-1> Mesh::VertexMeanCurvatureNormals() const
```

[Разбор связанной реализации](symbols-0500.md#sym-499901)

Комментарий исходника

```
Calculates the vertex mean curvature normal based on
Meyer et al, "Discrete Differential-Geometry Operators for Triangulated 2-Manifolds").
The mean curvature value is half the magnitude.
```

<a id="sym-499188"></a>

## Mesh::HasVertexNormals

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Mesh.h, строка 119 · function

```
bool Mesh::HasVertexNormals() const
```

AST · строки 119–119

```
119 Возвращает m_normals.cols() == m_vertices.cols()
```

<a id="sym-499189"></a>

## Mesh::ClearVertexNormals

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Mesh.h, строка 122 · function

```
void Mesh::ClearVertexNormals()
```

Передаёт управление m_normals.resize с аргументами 3, 0. Сам вызов записан как отдельная инструкция.

AST · строки 122–122

```
122 Вызывает m_normals.resize(3, 0)
```

<a id="sym-499190"></a>

## Mesh::CalculateVertexNormals

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Mesh.h, строка 129 · prototype

```
const Eigen::Matrix<T,3,-1> & Mesh::CalculateVertexNormals(bool recompute=false,VertexNormalComputationType vertexNormalComputationType=VertexNormalComputationType::VoronoiAreaWeighted,bool stableNormalize=true,TaskThreadPool * taskThreadPool=nullptr)
```

[Разбор связанной реализации](symbols-0500.md#sym-499903)

Комментарий исходника

```
Calculates the vertex normals weighted by the mixed area term as described in Fig. 4
Meyer et al, "Discrete Differential-Geometry Operators for Triangulated 2-Manifolds")
@param recompute  If false then the normals are only calculated if they are not already there, if True then calculation is forced
```

<a id="sym-499191"></a>

## Mesh::CalculateVertexNormals

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Mesh.h, строка 139 · prototype

```
void Mesh::CalculateVertexNormals(const Eigen::Matrix<T,3,-1> & vertices,Eigen::Matrix<T,3,-1> & normals,VertexNormalComputationType vertexNormalComputationType,bool stableNormalize,TaskThreadPool * taskThreadPool=nullptr) const
```

[Разбор связанной реализации](symbols-0500.md#sym-499909)

Комментарий исходника

```
Calculates the vertex normals using the topology of this mesh and the vertices of @p vertices. Stores the result
in @p normals.
@param[in] accurate  If True, it uses the mixed area term (see above), otherwise it uses a faster version by weighing using the triangle area.
```

<a id="sym-499192"></a>

## Mesh::CalculateVertexNormalsRef

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Mesh.h, строка 150 · prototype

```
void Mesh::CalculateVertexNormalsRef(Eigen::Ref<const Eigen::Matrix<T,3,-1>> vertices,Eigen::Ref<Eigen::Matrix<T,3,-1>> normals,VertexNormalComputationType vertexNormalComputationType,bool stableNormalize,TaskThreadPool * taskThreadPool=nullptr) const
```

[Разбор связанной реализации](symbols-0500.md#sym-499907)

Комментарий исходника

```
Calculates the vertex normals using the topology of this mesh and the vertices of @p vertices. Stores the result
in @p normals.
@param[in] accurate  If True, it uses the mixed area term (see above), otherwise it uses a faster version by weighing using the triangle area.
```

<a id="sym-499193"></a>

## Mesh::VertexNormals

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Mesh.h, строка 157 · function

```
const Eigen::Matrix<T,3,-1> & Mesh::VertexNormals() const
```

Границы Ctags · строки 157–157

```
157 Возвращает m_normals
```

<a id="sym-499194"></a>

## Mesh::SetVertexNormals

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Mesh.h, строка 160 · function

```
void Mesh::SetVertexNormals(Eigen::Matrix<T,3,-1> && vertexNormals)
```

AST · строки 160–160

```
160 Записывает в m_normals значение std::move(vertexNormals)
```

<a id="sym-499195"></a>

## Mesh::SetVertexNormals

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Mesh.h, строка 161 · function

```
void Mesh::SetVertexNormals(const Eigen::Matrix<T,3,-1> & vertexNormals)
```

Выполняет присваивание m_normals из vertexNormals. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 161–161

```
161 Записывает в m_normals значение vertexNormals
```

<a id="sym-499196"></a>

## Mesh::CalculateBorderVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Mesh.h, строка 164 · prototype

```
std::vector<int> Mesh::CalculateBorderVertices() const
```

[Разбор связанной реализации](symbols-0500.md#sym-499917)

Комментарий исходника

```
! @returns the border vertices of the mesh
```

<a id="sym-499197"></a>

## Mesh::HasTexcoords

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Mesh.h, строка 167 · function

```
bool Mesh::HasTexcoords() const
```

AST · строки 167–167

```
167 Возвращает m_texcoords.size() > 0
```

<a id="sym-499198"></a>

## Mesh::NumTexcoords

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Mesh.h, строка 169 · function

```
int Mesh::NumTexcoords() const
```

AST · строки 169–169

```
169 Возвращает int(m_texcoords.cols())
```

<a id="sym-499199"></a>

## Mesh::NumTexTriangles

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Mesh.h, строка 170 · function

```
int Mesh::NumTexTriangles() const
```

AST · строки 170–170

```
170 Возвращает int(m_tex_tris.cols())
```

<a id="sym-499200"></a>

## Mesh::NumTexQuads

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Mesh.h, строка 171 · function

```
int Mesh::NumTexQuads() const
```

AST · строки 171–171

```
171 Возвращает int(m_tex_quads.cols())
```

<a id="sym-499201"></a>

## Mesh::SetTexcoords

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Mesh.h, строка 174 · function

```
void Mesh::SetTexcoords(Eigen::Matrix<T,2,-1> && texcoords)
```

AST · строки 174–174

```
174 Записывает в m_texcoords значение std::move(texcoords)
```

<a id="sym-499202"></a>

## Mesh::SetTexcoords

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Mesh.h, строка 175 · function

```
void Mesh::SetTexcoords(const Eigen::Matrix<T,2,-1> & texcoords)
```

Выполняет присваивание m_texcoords из texcoords. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 175–175

```
175 Записывает в m_texcoords значение texcoords
```

<a id="sym-499203"></a>

## Mesh::Texcoords

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Mesh.h, строка 177 · function

```
const Eigen::Matrix<T,2,-1> & Mesh::Texcoords() const
```

Границы Ctags · строки 177–177

```
177 Возвращает m_texcoords
```

<a id="sym-499204"></a>

## Mesh::TexTriangles

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Mesh.h, строка 179 · function

```
const Eigen::Matrix<int,3,-1> & Mesh::TexTriangles() const
```

Границы Ctags · строки 179–179

```
179 Возвращает m_tex_tris
```

<a id="sym-499205"></a>

## Mesh::SetTexTriangles

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Mesh.h, строка 180 · function

```
void Mesh::SetTexTriangles(Eigen::Matrix<int,3,-1> && tris)
```

AST · строки 180–180

```
180 Записывает в m_tex_tris значение std::move(tris)
```

<a id="sym-499206"></a>

## Mesh::SetTexTriangles

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Mesh.h, строка 181 · function

```
void Mesh::SetTexTriangles(const Eigen::Matrix<int,3,-1> & tris)
```

Выполняет присваивание m_tex_tris из tris. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 181–181

```
181 Записывает в m_tex_tris значение tris
```

<a id="sym-499207"></a>

## Mesh::TexQuads

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Mesh.h, строка 183 · function

```
const Eigen::Matrix<int,4,-1> & Mesh::TexQuads() const
```

Границы Ctags · строки 183–183

```
183 Возвращает m_tex_quads
```

<a id="sym-499208"></a>

## Mesh::SetTexQuads

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Mesh.h, строка 184 · function

```
void Mesh::SetTexQuads(Eigen::Matrix<int,4,-1> && quads)
```

AST · строки 184–184

```
184 Записывает в m_tex_quads значение std::move(quads)
```

<a id="sym-499209"></a>

## Mesh::SetTexQuads

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Mesh.h, строка 185 · function

```
void Mesh::SetTexQuads(const Eigen::Matrix<int,4,-1> & quads)
```

Выполняет присваивание m_tex_quads из quads. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 185–185

```
185 Записывает в m_tex_quads значение quads
```

<a id="sym-499210"></a>

## Mesh::GetEdges

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Mesh.h, строка 188 · prototype

```
std::vector<std::pair<int,int>> Mesh::GetEdges(const std::vector<int> & vIDs) const
```

[Разбор связанной реализации](symbols-0500.md#sym-499919)

Комментарий исходника

```
! @returns all the edges of the mesh. If vIDs.size() > 0 then only edges which are part of vIDs are returned.
```

<a id="sym-499211"></a>

## Mesh::Cast

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Mesh.h, строка 191 · function

```
Mesh<S> Mesh::Cast() const
```

AST · строки 191–202

```
193 Объявляет — Mesh<S> other;
194 Вызывает other.SetVertices(m_vertices.template cast<S>())
195 Вызывает other.SetTriangles(m_tris)
196 Вызывает other.SetQuads(m_quads)
197 Вызывает other.SetVertexNormals(m_normals.template cast<S>())
198 Вызывает other.SetTexcoords(m_texcoords.template cast<S>())
199 Вызывает other.SetTexTriangles(m_tex_tris)
200 Вызывает other.SetTexQuads(m_tex_quads)
201 Возвращает other
```

<a id="sym-499212"></a>

## Mesh::Resample

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Mesh.h, строка 209 · prototype

```
void Mesh::Resample(const std::vector<int> & newToOldMap)
```

[Разбор связанной реализации](symbols-0500.md#sym-499924)

Комментарий исходника

```
@brief Resample the mesh such that new vertex i will correspond to previous vertex newToOldMap[i]. In the current implementation texture coordinates and
texture faces are discarded.
@pre newToOldMap Each new vertex needs to point to an existing vertex, and it needs to be unique.
```

<a id="sym-499213"></a>

## Mesh::CalculateTriangleNormals

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Mesh.h, строка 212 · prototype

```
Eigen::Matrix<T,3,-1> Mesh::CalculateTriangleNormals() const
```

[Разбор связанной реализации](symbols-0500.md#sym-499902)

Комментарий исходника

```
! Calculate and return the triangle normals
```

<a id="sym-499214"></a>

## Mesh::Mask

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Mesh.h, строка 215 · prototype

```
void Mesh::Mask(const Eigen::VectorX<T> & mask)
```

[Разбор связанной реализации](symbols-0500.md#sym-499926)

Комментарий исходника

```
! Remove all triangles and quads where any vertex is mask[vID] = 0.
```

<a id="sym-499215"></a>

## Mesh::Mask

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Mesh.h, строка 218 · prototype

```
void Mesh::Mask(const std::vector<int> & vIDs)
```

[Разбор связанной реализации](symbols-0500.md#sym-499927)

Комментарий исходника

```
! Keep only triangles and quads that contain vIDs
```

<a id="sym-499216"></a>

## MeshCorrespondenceSearch::MeshCorrespondenceSearch

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/MeshCorrespondenceSearch.h, строка 26 · prototype

```
MeshCorrespondenceSearch::MeshCorrespondenceSearch()
```

[Разбор связанной реализации](symbols-0500.md#sym-499882)

<a id="sym-499217"></a>

## MeshCorrespondenceSearch::~MeshCorrespondenceSearch

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/MeshCorrespondenceSearch.h, строка 27 · prototype

```
MeshCorrespondenceSearch::~MeshCorrespondenceSearch()
```

[Разбор связанной реализации](symbols-0500.md#sym-499883)

<a id="sym-499218"></a>

## MeshCorrespondenceSearch::MeshCorrespondenceSearch

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/MeshCorrespondenceSearch.h, строка 28 · prototype

```
MeshCorrespondenceSearch::MeshCorrespondenceSearch(MeshCorrespondenceSearch && o)
```

[Разбор связанной реализации](symbols-0500.md#sym-499884)

<a id="sym-499219"></a>

## MeshCorrespondenceSearch::MeshCorrespondenceSearch

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/MeshCorrespondenceSearch.h, строка 29 · prototype

```
MeshCorrespondenceSearch::MeshCorrespondenceSearch(const MeshCorrespondenceSearch & o)
```

Явное объявление · строки 29–29

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-499220"></a>

## MeshCorrespondenceSearch::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/MeshCorrespondenceSearch.h, строка 30 · prototype

```
MeshCorrespondenceSearch & MeshCorrespondenceSearch::operator =(MeshCorrespondenceSearch && o)
```

Реализация для этой записи пока не установлена.

<a id="sym-499221"></a>

## MeshCorrespondenceSearch::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/MeshCorrespondenceSearch.h, строка 31 · prototype

```
MeshCorrespondenceSearch & MeshCorrespondenceSearch::operator =(const MeshCorrespondenceSearch & o)
```

Явное объявление · строки 31–31

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-499222"></a>

## MeshCorrespondenceSearch::Init

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/MeshCorrespondenceSearch.h, строка 33 · prototype

```
void MeshCorrespondenceSearch::Init(const Mesh<T> & targetMesh)
```

[Разбор связанной реализации](symbols-0500.md#sym-499886)

<a id="sym-499223"></a>

## MeshCorrespondenceSearch::TargetWeights

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/MeshCorrespondenceSearch.h, строка 36 · prototype

```
const Eigen::Vector<T,-1> & MeshCorrespondenceSearch::TargetWeights() const
```

[Разбор связанной реализации](symbols-0500.md#sym-499889)

Комментарий исходника

```
! @returns the target vertex weights, by default border vertices are zero, all others are one.
```

<a id="sym-499224"></a>

## MeshCorrespondenceSearch::SetTargetWeights

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/MeshCorrespondenceSearch.h, строка 42 · prototype

```
void MeshCorrespondenceSearch::SetTargetWeights(const Eigen::Vector<T,-1> & targetWeights)
```

[Разбор связанной реализации](symbols-0500.md#sym-499890)

Комментарий исходника

```
Set custom target vertex weights.
@pre @p targetWeights need to have the size of the number of vertices of the target mesh
```

<a id="sym-499225"></a>

## MeshCorrespondenceSearch::Search

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/MeshCorrespondenceSearch.h, строка 44 · prototype

```
void MeshCorrespondenceSearch::Search(const Mesh<T> & srcMesh,Result & result,const Eigen::VectorX<T> * weights=nullptr,T normalIncompatibilityThreshold=T (0.5)) const
```

[Разбор связанной реализации](symbols-0500.md#sym-499891)

<a id="sym-499226"></a>

## MeshCorrespondenceSearch::Search

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/MeshCorrespondenceSearch.h, строка 45 · prototype

```
void MeshCorrespondenceSearch::Search(const Eigen::Matrix<T,3,-1> & srcVertices,const Eigen::Matrix<T,3,-1> & srcNormals,Result & result,const Eigen::VectorX<T> * weights=nullptr,T normalIncompatibilityThreshold=T (0.5)) const
```

[Разбор связанной реализации](symbols-0500.md#sym-499892)

<a id="sym-499227"></a>

## MeshCorrespondenceSearch::Search

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/MeshCorrespondenceSearch.h, строка 54 · prototype

```
BarycentricCoordinates<T,3> MeshCorrespondenceSearch::Search(const Eigen::Vector3<T> & pt) const
```

[Разбор связанной реализации](symbols-0500.md#sym-499894)

Комментарий исходника

```
Search for the closest point on the target mesh and return them as barycentric coordinates.
```

<a id="sym-499228"></a>

## MeshSmoothing::SetTopology

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/MeshSmoothing.h, строка 15 · prototype

```
void MeshSmoothing::SetTopology(const Mesh<T> & mesh,T identityWeight=T (0.44),T step=T (0.5))
```

[Разбор связанной реализации](symbols-0500.md#sym-499231)

<a id="sym-499229"></a>

## MeshSmoothing::SetWeights

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/MeshSmoothing.h, строка 16 · function

```
void MeshSmoothing::SetWeights(const Eigen::VectorX<T> & weights)
```

Выполняет присваивание m_weights из weights. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 16–16

```
16 Записывает в m_weights значение weights
```

<a id="sym-499230"></a>

## MeshSmoothing::Apply

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/MeshSmoothing.h, строка 18 · prototype

```
void MeshSmoothing::Apply(Eigen::Matrix<T,3,-1> & vertices,int iterations)
```

[Разбор связанной реализации](symbols-0500.md#sym-499232)

<a id="sym-499231"></a>

## MeshSmoothing::SetTopology

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/MeshSmoothing.h, строка 26 · function

```
void MeshSmoothing::SetTopology(const Mesh<T> & mesh,T identityWeight,T step)
```

AST · строки 26–53

```
28 Объявляет — const std::vector<std::pair<int, int>> edges = mesh.GetEdges({});
29 Объявляет — const std::vector<int> borderVertices = mesh.CalculateBorderVertices();
30 Объявляет — std::vector<bool> isBorder(mesh.NumVertices(), false);
31 Перебор — for (int vID : borderVertices)
31   Записывает в isBorder[vID] значение true
32 Объявляет — std::vector<std::vector<int>> adjacency(mesh.NumVertices());
34 Перебор — for (const auto& [vID1, vID2] : edges)
36   Если (!isBorder[vID1])
36     Вызывает adjacency[vID1].push_back(vID2)
37   Если (!isBorder[vID2])
37     Вызывает adjacency[vID2].push_back(vID1)
40 Записывает в m_smoothingMatrix значение Eigen::SparseMatrix<T, Eigen::RowMajor>(mesh.NumVertices(), mesh.NumVertices())
41 Объявляет — std::vector<Eigen::Triplet<T>> triplets;
42 Цикл — for (int vID1 = 0; vID1 < mesh.NumVertices(); ++vID1)
44   Объявляет — float sum = (identityWeight + T(adjacency[vID1].size()));
45   Объявляет — float weight = T(1) / sum;
46   Вызывает triplets.push_back(Eigen::Triplet<T>(vID1, vID1, identityWeight / sum * step + (T(1) - step)))
47   Перебор — for (int vID2 : adjacency[vID1])
49     Вызывает triplets.push_back(Eigen::Triplet<float>(vID1, vID2, weight * step))
52 Вызывает m_smoothingMatrix.setFromTriplets(triplets.begin(), triplets.end())
```

<a id="sym-499232"></a>

## MeshSmoothing::Apply

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/MeshSmoothing.h, строка 56 · function

```
void MeshSmoothing::Apply(Eigen::Matrix<T,3,-1> & vertices,int iterations)
```

AST · строки 56–72

```
58 Объявляет — Eigen::Matrix<float, 3, -1> initVertices = vertices;
59 Объявляет — Eigen::Matrix<float, 3, -1> newVertices = vertices;
61 Цикл — for (int iter = 0; iter < iterations; ++iter)
64   Записывает в newVertices.noalias() значение vertices * m_smoothingMatrix.transpose()
65   Вызывает std::swap(newVertices, vertices)
68 Если (m_weights.size() == (int)vertices.cols())
70   Записывает в vertices.array() значение initVertices.array() + (vertices - initVertices).array().rowwise() * m_weights.array().transpose()
```

<a id="sym-499233"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/MeshTools.h, строка 14 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 14–31

```
20 Объявляет — T l = (b - a).squaredNorm();
21 Если (l > 0)
23   Объявляет — T t = std::clamp<T>((query - a).dot(b - a) / l, 0, T(1));
24   Объявляет — Eigen::Vector3f pos = (T(1) - t) * a + t * b;
25   Возвращает { t, (query - pos).norm() }
27 Иначе
29   Возвращает { T(0), (query - a).norm() }
```

<a id="sym-499234"></a>

## MeanValueCoordinates

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/MeshTools.h, строка 35 · function

```
Eigen::Vector<T,C> MeanValueCoordinates(const Eigen::Vector3f & query,const Eigen::Matrix<T,3,C> & vertices)
```

AST · строки 35–76

```
37 Объявляет — auto safeTanHalf = [] (T cosAngle) { if (cosAngle >= 1) { return T(0); } else if (cosAngle <= -1) { return T(1e6); // arbitrary high number } else { return T(sqrt((T(1) - cosAngle) / (T(1) + cosAngle))); } };
52 Объявляет — Eigen::Vector<T, C> weights(vertices.cols());
53 Объявляет — Eigen::Vector<T, C> tanHalfs(vertices.cols());
54 Цикл — for (int c = 0; c < C; ++c)
56   Объявляет — const Eigen::Vector3<T> v0 = vertices.col(c);
57   Объявляет — const Eigen::Vector3<T> v1 = vertices.col((c + 1) % vertices.cols());
58   Объявляет — T cosValue = (v0 - query).normalized().dot((v1 - query).normalized());
59   Записывает в tanHalfs[c] значение safeTanHalf(cosValue)
61 Цикл — for (int c = 0; c < C; ++c)
63   Объявляет — const Eigen::Vector3<T> v0 = vertices.col(c);
64   Объявляет — const T dist = (query - v0).norm();
65   Если (dist == 0)
68     Вызывает weights.setZero()
69     Записывает в weights[c] значение T(1)
70     Возвращает weights
72   Объявляет — const T weight = (tanHalfs[c] + tanHalfs[(c + vertices.cols() - 1) % vertices.cols()]) / dist;
73   Записывает в weights[c] значение weight
75 Возвращает weights / weights.sum()
```

<a id="sym-499235"></a>

## MeanValueCoordinates::__anon9e2018cf0102

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/MeshTools.h, строка 37 · function

```
MeanValueCoordinates::__anon9e2018cf0102(T cosAngle)
```

Лямбда AST · строки 37–50

```
37 Захват лямбды — []
38 Если (cosAngle >= 1)
40   Возвращает T(0)
42 Иначе
42   Если (cosAngle <= -1)
44     Возвращает T(1e6)
46   Иначе
48     Возвращает T(sqrt((T(1) - cosAngle) / (T(1) + cosAngle)))
```

<a id="sym-499236"></a>

## MeanValueCoordinates

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/MeshTools.h, строка 80 · function

```
std::vector<T> MeanValueCoordinates(const Eigen::Vector3f & query,const std::vector<int> & indices,const Eigen::Matrix<T,3,-1> & vertices)
```

AST · строки 80–128

```
82 Объявляет — auto safeTanHalf = [] (T cosAngle) { if (cosAngle >= 1) { return T(0); } else if (cosAngle <= -1) { return T(1e6); // arbitrary high number } else { return T(sqrt((T(1) - cosAngle) / (T(1) + cosAngle))); } };
97 Объявляет — const int C = (int)indices.size();
98 Объявляет — std::vector<T> weights(C);
99 Объявляет — std::vector<T> tanHalfs(C);
100 Цикл — for (int c = 0; c < C; ++c)
102   Объявляет — const Eigen::Vector3<T> v0 = vertices.col(indices[c]);
103   Объявляет — const Eigen::Vector3<T> v1 = vertices.col(indices[(c + 1) % C]);
104   Объявляет — T cosValue = (v0 - query).normalized().dot((v1 - query).normalized());
105   Записывает в tanHalfs[c] значение safeTanHalf(cosValue)
107 Объявляет — float sum = 0;
108 Цикл — for (int c = 0; c < C; ++c)
110   Объявляет — const Eigen::Vector3<T> v0 = vertices.col(indices[c]);
111   Объявляет — const T dist = (query - v0).norm();
112   Если (dist == 0)
114     Записывает в weights[c] значение T(1e9f)
116   Иначе
118     Объявляет — const T weight = (tanHalfs[c] + tanHalfs[(c + C - 1) % C]) / dist;
119     Записывает в weights[c] значение weight
121   Обновляет sum операцией += с weights[c]
123 Цикл — for (int c = 0; c < C; ++c)
125   Обновляет weights[c] операцией /= с sum
127 Возвращает weights
```

<a id="sym-499237"></a>

## MeanValueCoordinates::__anon9e2018cf0202

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/MeshTools.h, строка 82 · function

```
MeanValueCoordinates::__anon9e2018cf0202(T cosAngle)
```

Лямбда AST · строки 82–95

```
82 Захват лямбды — []
83 Если (cosAngle >= 1)
85   Возвращает T(0)
87 Иначе
87   Если (cosAngle <= -1)
89     Возвращает T(1e6)
91   Иначе
93     Возвращает T(sqrt((T(1) - cosAngle) / (T(1) + cosAngle)))
```

<a id="sym-499238"></a>

## FaceCoord::FaceCoord

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/MeshTools.h, строка 142 · prototype

```
FaceCoord::FaceCoord()
```

Явное объявление · строки 142–142

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-499239"></a>

## FaceCoord::FaceCoord

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/MeshTools.h, строка 143 · function

```
FaceCoord::FaceCoord(int vID)
```

AST · строки 143–143

```
143 Инициализирует — : indices(1, vID), weights(1, 1.0f), fixed(false)
143 Пустое тело функции.
```

<a id="sym-499240"></a>

## FaceCoord::operator !=

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/MeshTools.h, строка 145 · function

```
bool FaceCoord::operator !=(const FaceCoord & other) const
```

AST · строки 145–151

```
147 Возвращает (indices != other.indices) || (weights != other.weights) || (fixed != other.fixed)
```

<a id="sym-499241"></a>

## FaceCoord::operator ==

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/MeshTools.h, строка 152 · function

```
bool FaceCoord::operator ==(const FaceCoord & other) const
```

AST · строки 152–155

```
154 Возвращает !(*this != other)
```

<a id="sym-499242"></a>

## FaceCoord::IsSamePosition

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/MeshTools.h, строка 157 · function

```
bool FaceCoord::IsSamePosition(const FaceCoord & other) const
```

AST · строки 157–161

```
159 Возвращает (indices == other.indices) && (weights == other.weights)
```

<a id="sym-499243"></a>

## FaceCoord::IsValid

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/MeshTools.h, строка 163 · function

```
bool FaceCoord::IsValid() const
```

AST · строки 163–163

```
163 Возвращает (indices.size() > 0) && (indices.size() == weights.size())
```

<a id="sym-499244"></a>

## FaceCoord::IsVertex

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/MeshTools.h, строка 164 · function

```
bool FaceCoord::IsVertex() const
```

AST · строки 164–164

```
164 Возвращает indices.size() == 1
```

<a id="sym-499245"></a>

## FaceCoord::IsEdge

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/MeshTools.h, строка 165 · function

```
bool FaceCoord::IsEdge() const
```

AST · строки 165–165

```
165 Возвращает indices.size() == 2
```

<a id="sym-499246"></a>

## FaceCoord::IsTriangle

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/MeshTools.h, строка 166 · function

```
bool FaceCoord::IsTriangle() const
```

AST · строки 166–166

```
166 Возвращает indices.size() == 3
```

<a id="sym-499247"></a>

## FaceCoord::IsQuad

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/MeshTools.h, строка 167 · function

```
bool FaceCoord::IsQuad() const
```

AST · строки 167–167

```
167 Возвращает indices.size() == 4
```

<a id="sym-499248"></a>

## FaceCoord::Evaluate

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/MeshTools.h, строка 169 · function

```
Eigen::Vector3f FaceCoord::Evaluate(const Eigen::Matrix<float,3,-1> & vertices) const
```

AST · строки 169–178

```
171 Если (!IsValid())
171   Возвращает Eigen::Vector3f::Zero()
172 Объявляет — Eigen::Vector3f result = vertices.col(indices[0]) * weights[0];
173 Цикл — for (size_t i = 1; i < indices.size(); ++i)
175   Обновляет result операцией += с vertices.col(indices[i]) * weights[i]
177 Возвращает result
```

<a id="sym-499249"></a>

## FaceCoord::ClosestVertex

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/MeshTools.h, строка 180 · function

```
int FaceCoord::ClosestVertex(const Eigen::Matrix<float,3,-1> & vertices) const
```

AST · строки 180–195

```
182 Объявляет — const Eigen::Vector3f pos = Evaluate(vertices);
183 Объявляет — int best = 0;
184 Объявляет — float bestDist = (pos - vertices.col(indices[0])).norm();
185 Цикл — for (int k = 1; k < (int)indices.size(); ++k)
187   Объявляет — float dist = (pos - vertices.col(indices[k])).norm();
188   Если (dist < bestDist)
190     Записывает в bestDist значение dist
191     Записывает в best значение k
194 Возвращает indices[best]
```

<a id="sym-499250"></a>

## ContourCorrespondence::IsValid

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/MeshTools.h, строка 206 · function

```
bool ContourCorrespondence::IsValid() const
```

AST · строки 206–206

```
206 Возвращает (segment >= 0)
```

<a id="sym-499251"></a>

## MeshTools::MeshTools

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/MeshTools.h, строка 221 · prototype

```
MeshTools::MeshTools()
```

[Разбор связанной реализации](symbols-0500.md#sym-499932)

<a id="sym-499252"></a>

## MeshTools::~MeshTools

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/MeshTools.h, строка 222 · prototype

```
MeshTools::~MeshTools()
```

[Разбор связанной реализации](symbols-0500.md#sym-499933)

<a id="sym-499253"></a>

## MeshTools::Select

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/MeshTools.h, строка 225 · prototype

```
std::pair<int,FaceCoord> MeshTools::Select(const std::shared_ptr<const Mesh<float>> & topology,const std::shared_ptr<const Mesh<float>> & mesh,const Eigen::Vector3f & query,FaceCoord::Type type,float threshold=1e-1f)
```

[Разбор связанной реализации](symbols-0500.md#sym-499939)

Комментарий исходника

```
! Get the mesh selection (vertex, edge, face) based on a query point @p query
```

<a id="sym-499254"></a>

## MeshTools::ShortestPath

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/MeshTools.h, строка 232 · prototype

```
std::vector<FaceCoord> MeshTools::ShortestPath(const std::shared_ptr<const Mesh<float>> & topology,const std::shared_ptr<const Mesh<float>> & mesh,FaceCoord startCoord,FaceCoord endCoord)
```

[Разбор связанной реализации](symbols-0500.md#sym-499940)

Комментарий исходника

```
! Calculate the shortest path between @p startVertexID and @p endVertexID
```

<a id="sym-499255"></a>

## MeshTools::GeodesicDistance

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/MeshTools.h, строка 235 · prototype

```
std::vector<std::pair<float,int>> MeshTools::GeodesicDistance(const std::shared_ptr<const Mesh<float>> & topology,const std::shared_ptr<const Mesh<float>> & mesh,const FaceCoord & rootCoord,float radius)
```

[Разбор связанной реализации](symbols-0500.md#sym-499942)

Комментарий исходника

```
! Calculate the approximate geodesic distance for all mesh vertices from @p rootCoord up to @p radius
```

<a id="sym-499256"></a>

## MeshTools::EuclideanDistance

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/MeshTools.h, строка 238 · prototype

```
std::vector<std::pair<float,int>> MeshTools::EuclideanDistance(const std::shared_ptr<const Mesh<float>> & topology,const std::shared_ptr<const Mesh<float>> & mesh,const Eigen::Vector3f & query,float radius)
```

[Разбор связанной реализации](symbols-0500.md#sym-499941)

Комментарий исходника

```
! Calculate the approximate euclidean distance for all mesh vertices from @p rootCoord up to @p radius
```

<a id="sym-499257"></a>

## MeshTools::ClosestFaceCoord

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/MeshTools.h, строка 241 · prototype

```
FaceCoord MeshTools::ClosestFaceCoord(const std::shared_ptr<const Mesh<float>> & topology,const std::shared_ptr<const Mesh<float>> & mesh,const Eigen::Vector3f & query,const FaceCoord & initCoord,std::vector<FaceCoord> * path=nullptr)
```

[Разбор связанной реализации](symbols-0500.md#sym-499943)

Комментарий исходника

```
! Find closest facecoord on the mesh to a target position using a walk over the mesh faces
```

<a id="sym-499258"></a>

## MeshTools::CalculateLineLength

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/MeshTools.h, строка 244 · prototype

```
std::vector<float> MeshTools::CalculateLineLength(const std::shared_ptr<const Mesh<float>> & mesh,const std::vector<FaceCoord> & coords) const
```

[Разбор связанной реализации](symbols-0500.md#sym-499944)

Комментарий исходника

```
! Calculate the length of the line
```

<a id="sym-499259"></a>

## MeshTools::CalculateClosestCorrespondences

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/MeshTools.h, строка 247 · prototype

```
std::vector<ContourCorrespondence> MeshTools::CalculateClosestCorrespondences(const std::shared_ptr<const Mesh<float>> & topology,const std::shared_ptr<const Mesh<float>> & mesh,const std::vector<FaceCoord> & coords,float maxRadius)
```

[Разбор связанной реализации](symbols-0500.md#sym-499945)

Комментарий исходника

```
! calculate for every vertex of @p mesh the closest correspondence to the contour defined by @p coords
```

<a id="sym-499260"></a>

## MeshTools::RefineContour

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/MeshTools.h, строка 250 · prototype

```
Contour MeshTools::RefineContour(const std::shared_ptr<const Mesh<float>> & topology,const std::shared_ptr<const Mesh<float>> & mesh,const Contour & contour,const ContourRefinementOptions & options)
```

[Разбор связанной реализации](symbols-0500.md#sym-499947)

Комментарий исходника

```
! Refine contour
```

<a id="sym-499261"></a>

## MeshTools::TopologicalSymmetry

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/MeshTools.h, строка 253 · prototype

```
std::vector<int> MeshTools::TopologicalSymmetry(const std::shared_ptr<const Mesh<float>> & topology,const std::shared_ptr<const Mesh<float>> & mesh,const FaceCoord & coord)
```

[Разбор связанной реализации](symbols-0500.md#sym-499948)

Комментарий исходника

```
! Get topologyical symmetry based on a selected edge
```

<a id="sym-499262"></a>

## MeshTools::Prepare

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/MeshTools.h, строка 256 · prototype

```
void MeshTools::Prepare(const std::shared_ptr<const Mesh<float>> & topology,const std::shared_ptr<const Mesh<float>> & mesh)
```

[Разбор связанной реализации](symbols-0500.md#sym-499934)

<a id="sym-499263"></a>

## MeshTools::PrepareHalfEdgeTopology

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/MeshTools.h, строка 257 · prototype

```
void MeshTools::PrepareHalfEdgeTopology()
```

[Разбор связанной реализации](symbols-0500.md#sym-499935)

<a id="sym-499264"></a>

## MeshTools::PrepareKdTree

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/MeshTools.h, строка 258 · prototype

```
void MeshTools::PrepareKdTree()
```

[Разбор связанной реализации](symbols-0500.md#sym-499936)

<a id="sym-499265"></a>

## MeshTools::PrepareAabbTree

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/MeshTools.h, строка 259 · prototype

```
void MeshTools::PrepareAabbTree()
```

[Разбор связанной реализации](symbols-0500.md#sym-499937)

<a id="sym-499266"></a>

## MeshTools::PrepareEdgesMap

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/MeshTools.h, строка 260 · prototype

```
void MeshTools::PrepareEdgesMap(bool withDiagonals)
```

[Разбор связанной реализации](symbols-0500.md#sym-499938)

<a id="sym-499267"></a>

## MetaShapeCamera::MetaShapeCamera

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/MetaShapeCamera.h, строка 39 · function

```
MetaShapeCamera::MetaShapeCamera()
```

AST · строки 39–45

```
39 Инициализирует — : Camera<T>() , m_radialDistortion(0, 0, 0, 0) , m_tangentialDistortion(0, 0, 0, 0) , m_skew(0, 0) , m_sensorID(-1) , m_cameraID(-1)
45 Пустое тело функции.
```

<a id="sym-499268"></a>

## MetaShapeCamera::~MetaShapeCamera

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/MetaShapeCamera.h, строка 47 · prototype

```
MetaShapeCamera::~MetaShapeCamera()
```

Явное объявление · строки 47–47

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-499269"></a>

## MetaShapeCamera::RadialDistortion

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/MetaShapeCamera.h, строка 49 · function

```
const Eigen::Vector<T,4> & MetaShapeCamera::RadialDistortion() const
```

Границы Ctags · строки 49–49

```
49 Возвращает m_radialDistortion
```

<a id="sym-499270"></a>

## MetaShapeCamera::SetRadialDistortion

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/MetaShapeCamera.h, строка 50 · function

```
void MetaShapeCamera::SetRadialDistortion(const Eigen::Vector<T,4> & radialDistortion)
```

Выполняет присваивание m_radialDistortion из radialDistortion. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 50–50

```
50 Записывает в m_radialDistortion значение radialDistortion
```

<a id="sym-499271"></a>

## MetaShapeCamera::TangentialDistortion

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/MetaShapeCamera.h, строка 52 · function

```
const Eigen::Vector<T,4> & MetaShapeCamera::TangentialDistortion() const
```

Границы Ctags · строки 52–52

```
52 Возвращает m_tangentialDistortion
```

<a id="sym-499272"></a>

## MetaShapeCamera::SetTangentialDistortion

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/MetaShapeCamera.h, строка 53 · function

```
void MetaShapeCamera::SetTangentialDistortion(const Eigen::Vector<T,4> & tangentialDistortion)
```

Выполняет присваивание m_tangentialDistortion из tangentialDistortion. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 53–53

```
53 Записывает в m_tangentialDistortion значение tangentialDistortion
```

<a id="sym-499273"></a>

## MetaShapeCamera::Skew

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/MetaShapeCamera.h, строка 55 · function

```
const Eigen::Vector<T,2> & MetaShapeCamera::Skew() const
```

Границы Ctags · строки 55–55

```
55 Возвращает m_skew
```

<a id="sym-499274"></a>

## MetaShapeCamera::SetSkew

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/MetaShapeCamera.h, строка 56 · function

```
void MetaShapeCamera::SetSkew(const Eigen::Vector<T,2> & skew)
```

Выполняет присваивание m_skew из skew. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 56–56

```
56 Записывает в m_skew значение skew
```

<a id="sym-499275"></a>

## MetaShapeCamera::SensorID

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/MetaShapeCamera.h, строка 58 · function

```
int MetaShapeCamera::SensorID() const
```

AST · строки 58–58

```
58 Возвращает m_sensorID
```

<a id="sym-499276"></a>

## MetaShapeCamera::SetSensorID

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/MetaShapeCamera.h, строка 59 · function

```
void MetaShapeCamera::SetSensorID(int id)
```

Выполняет присваивание m_sensorID из id. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 59–59

```
59 Записывает в m_sensorID значение id
```

<a id="sym-499277"></a>

## MetaShapeCamera::CameraID

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/MetaShapeCamera.h, строка 61 · function

```
int MetaShapeCamera::CameraID() const
```

AST · строки 61–61

```
61 Возвращает m_cameraID
```

<a id="sym-499278"></a>

## MetaShapeCamera::SetCameraID

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/MetaShapeCamera.h, строка 62 · function

```
void MetaShapeCamera::SetCameraID(int id)
```

Выполняет присваивание m_cameraID из id. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 62–62

```
62 Записывает в m_cameraID значение id
```

<a id="sym-499279"></a>

## MetaShapeCamera::Distort

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/MetaShapeCamera.h, строка 65 · function

```
Eigen::Vector2<T> MetaShapeCamera::Distort(const Eigen::Vector2<T> & pix) const
```

AST · строки 65–90

```
67 Объявляет — const Eigen::Vector3<T> pt = Camera<T>::ToImagePlane(pix);
68 Объявляет — const T x = pt[0];
69 Объявляет — const T y = pt[1];
70 Объявляет — const T r2 = x * x + y * y;
71 Объявляет — const T r4 = r2 * r2;
72 Объявляет — const T r6 = r4 * r2;
73 Объявляет — const T r8 = r4 * r4;
74 Объявляет — const T K1 = m_radialDistortion[0];
75 Объявляет — const T K2 = m_radialDistortion[1];
76 Объявляет — const T K3 = m_radialDistortion[2];
77 Объявляет — const T K4 = m_radialDistortion[3];
78 Объявляет — const T P1 = m_tangentialDistortion[0];
79 Объявляет — const T P2 = m_tangentialDistortion[1];
80 Объявляет — const T P3 = m_tangentialDistortion[2];
81 Объявляет — const T P4 = m_tangentialDistortion[3];
82 Объявляет — const T radial = (T(1) + K1 * r2 + K2 * r4 + K3 * r6 + K4 * r8);
83 Объявляет — const T tangentialX = P1 * (r2 + 2 * x * x) + 2 * P2 * x * y;
84 Объявляет — const T tangentialY = P2 * (r2 + 2 * y * y) + 2 * P1 * x * y;
85 Объявляет — const T xdash = x * radial + tangentialX * (T(1) + P3 * r2 + P4 * r4);
86 Объявляет — const T ydash = y * radial + tangentialY * (T(1) + P3 * r2 + P4 * r4);
87 Объявляет — const T u = (Camera<T>::Intrinsics()(0, 0) + m_skew[0]) * xdash + m_skew[1] * ydash + Camera<T>::Intrinsics()(0, 2);
88 Объявляет — const T v = Camera<T>::Intrinsics()(1, 1) * ydash + Camera<T>::Intrinsics()(1, 2);
89 Возвращает Eigen::Vector2<T>(u, v)
```

<a id="sym-499280"></a>

## MetaShapeCamera::Undistort

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/MetaShapeCamera.h, строка 93 · function

```
Eigen::Vector2<T> MetaShapeCamera::Undistort(const Eigen::Vector2<T> & pix,T eps=T (1e-6),int maxIter=100) const
```

AST · строки 93–127

```
95 Объявляет — const T ydash = (pix[1] - Camera<T>::Intrinsics()(1, 2)) / Camera<T>::Intrinsics()(1, 1);
96 Объявляет — const T xdash = (pix[0] - Camera<T>::Intrinsics()(0, 2) - m_skew[1] * ydash) / (Camera<T>::Intrinsics()(0, 0) + m_skew[0]);
97 Объявляет — Eigen::Vector2<T> curr(xdash, ydash);
98 Объявляет — Eigen::Vector2<T> next = curr;
99 Объявляет — int iter = 0;
100 Тело цикла — do
102   Записывает в curr значение next
103   Объявляет — const T x = curr[0];
104   Объявляет — const T y = curr[1];
105   Объявляет — const T r2 = x * x + y * y;
106   Объявляет — const T r4 = r2 * r2;
107   Объявляет — const T r6 = r4 * r2;
108   Объявляет — const T r8 = r4 * r4;
109   Объявляет — const T K1 = m_radialDistortion[0];
110   Объявляет — const T K2 = m_radialDistortion[1];
111   Объявляет — const T K3 = m_radialDistortion[2];
112   Объявляет — const T K4 = m_radialDistortion[3];
113   Объявляет — const T P1 = m_tangentialDistortion[0];
114   Объявляет — const T P2 = m_tangentialDistortion[1];
115   Объявляет — const T P3 = m_tangentialDistortion[2];
116   Объявляет — const T P4 = m_tangentialDistortion[3];
117   Объявляет — const T radial = (T(1) + K1 * r2 + K2 * r4 + K3 * r6 + K4 * r8);
118   Объявляет — const T tangentialX = P1 * (r2 + T(2) * x * x) + T(2) * P2 * x * y;
119   Объявляет — const T tangentialY = P2 * (r2 + T(2) * y * y) + T(2) * P1 * x * y;
120   Записывает в next[0] значение (xdash - tangentialX * (T(1) + P3 * r2 + P4 * r4)) / radial
121   Записывает в next[1] значение (ydash - tangentialY * (T(1) + P3 * r2 + P4 * r4)) / radial
100 Условие продолжения — ((curr - next).norm() > eps && iter++ < maxIter)
124 Записывает в curr значение next
126 Возвращает Camera<T>::Project(Eigen::Vector3<T>(curr[0], curr[1], T(1)), /*withExtrinsics=*/false)
```

<a id="sym-499281"></a>

## MultiCameraSetup::MultiCameraSetup

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/MultiCameraSetup.h, строка 19 · prototype

```
MultiCameraSetup::MultiCameraSetup()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-499282"></a>

## MultiCameraSetup::Init

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/MultiCameraSetup.h, строка 21 · function

```
void MultiCameraSetup::Init(const std::vector<MetaShapeCamera<float>> & cameras)
```

AST · строки 21–30

```
23 Вызывает m_cameraMap.clear()
24 Вызывает m_cameraNames.clear()
25 Перебор — for (const MetaShapeCamera<float>& camera : cameras)
27   Вызывает m_cameraNames.push_back(camera.Label())
28   Записывает в m_cameraMap[camera.Label()] значение camera
```

<a id="sym-499283"></a>

## MultiCameraSetup::SetCameraRanges

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/MultiCameraSetup.h, строка 32 · function

```
void MultiCameraSetup::SetCameraRanges(const std::map<std::string,std::pair<T,T>> & cameraRanges)
```

AST · строки 32–38

```
34 Перебор — for (const auto& [cameraName, range] : cameraRanges)
36   Вызывает SetCameraRange(cameraName, range)
```

<a id="sym-499284"></a>

## MultiCameraSetup::SetCameraRange

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/MultiCameraSetup.h, строка 40 · function

```
void MultiCameraSetup::SetCameraRange(const std::string & cameraName,const std::pair<T,T> & cameraRange)
```

AST · строки 40–47

```
42 Если (!HasCamera(cameraName))
44   Вызывает CARBON_CRITICAL("cannot set camera range as there is no camera {}", cameraName)
46 Записывает в m_cameraRanges[cameraName] значение cameraRange
```

<a id="sym-499285"></a>

## MultiCameraSetup::GetCameraNames

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/MultiCameraSetup.h, строка 49 · function

```
const std::vector<std::string> & MultiCameraSetup::GetCameraNames() const
```

Границы Ctags · строки 49–52

```
51 Возвращает m_cameraNames
```

<a id="sym-499286"></a>

## MultiCameraSetup::GetCamerasAsVector

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/MultiCameraSetup.h, строка 54 · function

```
std::vector<MetaShapeCamera<T>> MultiCameraSetup::GetCamerasAsVector() const
```

AST · строки 54–62

```
56 Объявляет — std::vector<MetaShapeCamera<float>> cameras;
57 Перебор — for (const auto& [_, camera] : m_cameraMap)
59   Вызывает cameras.push_back(camera)
61 Возвращает cameras
```

<a id="sym-499287"></a>

## MultiCameraSetup::HasCamera

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/MultiCameraSetup.h, строка 64 · function

```
bool MultiCameraSetup::HasCamera(const std::string & name) const
```

AST · строки 64–64

```
64 Возвращает (m_cameraMap.find(name) != m_cameraMap.end())
```

<a id="sym-499288"></a>

## MultiCameraSetup::GetCamera

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/MultiCameraSetup.h, строка 66 · function

```
const MetaShapeCamera<T> & MultiCameraSetup::GetCamera(const std::string & name) const
```

Границы Ctags · строки 66–77

```
68 Объявляет — auto it = m_cameraMap.find(name);
69 Если (it != m_cameraMap.end())
71   Возвращает it->second
73 Иначе
75   Вызывает CARBON_CRITICAL("No camera {} in multi camera setup", name)
```

<a id="sym-499289"></a>

## MultiCameraSetup::GetCameras

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/MultiCameraSetup.h, строка 79 · function

```
const std::map<std::string,MetaShapeCamera<T>> & MultiCameraSetup::GetCameras() const
```

Границы Ctags · строки 79–79

```
79 Возвращает m_cameraMap
```

<a id="sym-499290"></a>

## MultiCameraSetup::HasCameraRange

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/MultiCameraSetup.h, строка 81 · function

```
bool MultiCameraSetup::HasCameraRange(const std::string & name) const
```

AST · строки 81–81

```
81 Возвращает (m_cameraRanges.find(name) != m_cameraRanges.end())
```

<a id="sym-499291"></a>

## MultiCameraSetup::GetCameraRange

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/MultiCameraSetup.h, строка 83 · function

```
const std::pair<T,T> & MultiCameraSetup::GetCameraRange(const std::string & name) const
```

Границы Ctags · строки 83–94

```
85 Объявляет — auto it = m_cameraRanges.find(name);
86 Если (it != m_cameraRanges.end())
88   Возвращает it->second
90 Иначе
92   Вызывает CARBON_CRITICAL("No range for camera {} in multi camera setup", name)
```

<a id="sym-499292"></a>

## MultiCameraSetup::GetCameraRanges

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/MultiCameraSetup.h, строка 96 · function

```
const std::map<std::string,std::pair<T,T>> & MultiCameraSetup::GetCameraRanges() const
```

Границы Ctags · строки 96–96

```
96 Возвращает m_cameraRanges
```

<a id="sym-499293"></a>

## MultiCameraSetup::ScaleCameras

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/MultiCameraSetup.h, строка 98 · function

```
void MultiCameraSetup::ScaleCameras(T scale)
```

AST · строки 98–116

```
100 Обновляет m_originalCamerasToCurrentCamerasScale операцией *= с scale
103 Перебор — for (auto&& [_, camera] : m_cameraMap)
105   Объявляет — Affine<float, 3, 3> extrinsics = camera.Extrinsics();
106   Вызывает extrinsics.SetTranslation(scale * extrinsics.Translation())
107   Вызывает camera.SetExtrinsics(extrinsics)
111 Перебор — for (auto&& [_, cameraRange] : m_cameraRanges)
113   Обновляет cameraRange.first операцией *= с scale
114   Обновляет cameraRange.second операцией *= с scale
```

<a id="sym-499294"></a>

## MultiCameraSetup::GetScale

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/MultiCameraSetup.h, строка 118 · function

```
T MultiCameraSetup::GetScale() const
```

AST · строки 118–118

```
118 Возвращает m_originalCamerasToCurrentCamerasScale
```

<a id="sym-499295"></a>

## MultiCameraTriangulation::SetCameras

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/MultiCameraTriangulation.h, строка 26 · function

```
void MultiCameraTriangulation::SetCameras(const std::vector<Camera<T>> & cameras)
```

AST · строки 26–38

```
28 Если (cameras.size() < 2)
30   Вызывает CARBON_CRITICAL("multi camera triangulation requires at least 2 cameras")
32 Записывает в m_cameras значение cameras
33 Вызывает m_Ps.clear()
34 Перебор — for (const Camera<T>& cam : cameras)
36   Вызывает m_Ps.push_back(cam.Intrinsics() * cam.Extrinsics().Matrix().block(0, 0, 3, 4))
```

<a id="sym-499296"></a>

## MultiCameraTriangulation::Triangulate

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/MultiCameraTriangulation.h, строка 40 · function

```
Eigen::Vector3<T> MultiCameraTriangulation::Triangulate(const std::vector<Eigen::Vector2<T>> & pixels) const
```

AST · строки 40–58

```
42 Если (pixels.size() != m_Ps.size())
44   Вызывает CARBON_CRITICAL("size of pixels/confidences need to match the number of cameras in multicamera triangulation")
48 Объявляет — Eigen::Matrix<T, -1, -1> A(2 * m_Ps.size(), 4);
49 Вызывает A.setZero()
50 Цикл — for (int i = 0; i < int(m_Ps.size()); i++)
52   Записывает в A.row(2 * i + 0) значение pixels[i][1] * m_Ps[i].row(2) - m_Ps[i].row(1)
53   Записывает в A.row(2 * i + 1) значение m_Ps[i].row(0) - pixels[i][0] * m_Ps[i].row(2)
55 Объявляет — const Eigen::JacobiSVD<Eigen::MatrixX<T>> svd(A, Eigen::ComputeThinU | Eigen::ComputeThinV);
56 Объявляет — Eigen::Vector4<T> result = svd.matrixV().col(3);
57 Возвращает result.template head<3>() / result[3]
```

<a id="sym-499297"></a>

## MultiCameraTriangulation::TriangulateNonlinear

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/MultiCameraTriangulation.h, строка 60 · function

```
Eigen::Vector3<T> MultiCameraTriangulation::TriangulateNonlinear(const Eigen::Vector3<T> & initial,const std::vector<Eigen::Vector2<T>> & pixels,const std::vector<T> & confidences) const
```

AST · строки 60–86

```
63 Если ((pixels.size() != confidences.size()) || (pixels.size() != m_cameras.size()))
65   Вызывает CARBON_CRITICAL("size of pixels/confidences need to match the number of cameras in multicamera triangulation")
67 Объявляет — MatrixVariable<T, 3, -1> var(3, 1);
68 Вызывает var.Set(initial)
70 Объявляет — std::function<DiffData<T>(Context<T>*)> evaluationFunction = [&](Context<T>* context) { Cost<T> cost; DiffDataMatrix<T, 3, -1> center = var.EvaluateMatrix(context); for (int i = 0; i < int(m_cameras.size()); i++) { DiffDataMatrix<T, 2, 1> projection = m_cameras[i].Project(center, /*withExtrinsics=*/true); DiffDataMatrix<T, 2, 1> diff = projection - DiffDataMatrix<T, 2, 1>(pixels[i]); cost.Add(std::move(diff), confidences[i]); } return cost.CostToDiffData(); };
83 Объявляет — GaussNewtonSolver<T> solver;
84 Вызывает solver.Solve(evaluationFunction, /*iterations=*/30)
85 Возвращает var.Matrix()
```

<a id="sym-499298"></a>

## MultiCameraTriangulation::TriangulateNonlinear::__anonc0290bc60102

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/MultiCameraTriangulation.h, строка 70 · function

```
MultiCameraTriangulation::TriangulateNonlinear::__anonc0290bc60102(Context<T>* context)
```

Лямбда AST · строки 70–81

```
70 Захват лямбды — [&]
71 Объявляет — Cost<T> cost;
72 Объявляет — DiffDataMatrix<T, 3, -1> center = var.EvaluateMatrix(context);
74 Цикл — for (int i = 0; i < int(m_cameras.size()); i++)
76   Объявляет — DiffDataMatrix<T, 2, 1> projection = m_cameras[i].Project(center, /*withExtrinsics=*/true);
77   Объявляет — DiffDataMatrix<T, 2, 1> diff = projection - DiffDataMatrix<T, 2, 1>(pixels[i]);
78   Вызывает cost.Add(std::move(diff), confidences[i])
80 Возвращает cost.CostToDiffData()
```

<a id="sym-499299"></a>

## PCAHelper::NumberOfModes

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/PCA.h, строка 27 · function

```
int PCAHelper::NumberOfModes(const Eigen::VectorX<T> & stds,const T maxVariance,const int maxModes,bool verbose=false)
```

AST · строки 27–67

```
29 Объявляет — Eigen::VectorX<T> accumulatedVariance = Eigen::VectorX<T>::Zero(stds.size());
30 Объявляет — T totalVariance = 0;
31 Цикл — for (int i = 0; i < int(stds.size()); i++)
33   Объявляет — const T variance = stds[i] * stds[i];
34   Обновляет totalVariance операцией += с variance
35   Записывает в accumulatedVariance[i] значение totalVariance
37 Объявляет — int numModes = 1;
38 Цикл — for (int i = 0; i < int(stds.size()); i++)
40   Объявляет — const T variance = stds[i] * stds[i];
41   Если ((accumulatedVariance[i] / totalVariance < maxVariance) && (numModes < int(stds.size())))
43     Операция — numModes++
45   Если (verbose)
47     Вызывает LOG_VERBOSE("std/variance {}: {}/{} => {} ({})", i, stds[i], variance, variance / totalVariance, accumulatedVariance[i] / totalVariance)
50 Если ((maxModes > 0) && (numModes > maxModes))
52   Если (verbose)
54     Вызывает LOG_VERBOSE("restricting pca to {} modes, and {} variance.", maxModes, accumulatedVariance[maxModes - 1] / totalVariance)
56   Записывает в numModes значение maxModes
58 Иначе
60   Если (verbose)
62     Вызывает LOG_VERBOSE("use {} out {} modes", numModes, int(stds.size()))
66 Возвращает numModes
```

<a id="sym-499300"></a>

## PCAHelper::NumSamples

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/PCA.h, строка 71 · function

```
int PCAHelper::NumSamples(const Eigen::Matrix<T,-1,-1,MatOrder> & dataMatrix,const DataOrder dataOrder)
```

AST · строки 71–81

```
73 Если (dataOrder == DataOrder::ColsAreExamples)
75   Возвращает (int)dataMatrix.cols()
77 Иначе
79   Возвращает (int)dataMatrix.rows()
```

<a id="sym-499301"></a>

## PCAHelper::MeanCenterData

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/PCA.h, строка 85 · function

```
std::pair<Eigen::VectorX<T>,Eigen::Matrix<T,-1,-1,MatOrder>> PCAHelper::MeanCenterData(const Eigen::Matrix<T,-1,-1,MatOrder> & dataMatrix,const DataOrder dataOrder)
```

AST · строки 85–100

```
87 Объявляет — Eigen::VectorX<T> mean;
88 Объявляет — Eigen::Matrix<T, -1, -1, MatOrder> meanCenteredDataMatrix;
89 Если (dataOrder == DataOrder::ColsAreExamples)
91   Записывает в mean значение dataMatrix.rowwise().mean()
92   Записывает в meanCenteredDataMatrix значение dataMatrix.colwise() - mean
94 Иначе
96   Записывает в mean значение dataMatrix.colwise().mean()
97   Записывает в meanCenteredDataMatrix значение dataMatrix.rowwise() - mean.transpose()
99 Возвращает { std::move(mean), std::move(meanCenteredDataMatrix) }
```

<a id="sym-499302"></a>

## PCAHelper::MakeModesDeterministic

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/PCA.h, строка 104 · function

```
void PCAHelper::MakeModesDeterministic(Eigen::Matrix<T,-1,-1,MatOrder> & modes)
```

AST · строки 104–116

```
106 Объявляет — Eigen::Matrix<T, -1, -1, MatOrder> absModes = modes.array().abs();
107 Цикл — for (int c = 0; c < absModes.cols(); c++)
109   Объявляет — int i = 0;
110   Вызывает absModes.col(c).maxCoeff(&i)
111   Если (modes.col(c)(i) < 0)
113     Обновляет modes.col(c) операцией *= с -T(1.0f)
```

<a id="sym-499303"></a>

## EigPCA::Create

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/PCA.h, строка 130 · function

```
void EigPCA::Create(const Eigen::Matrix<T,-1,-1,MatOrderInput> & dataMatrix,const DataOrder & dataOrder,const T varianceToKeep,const int maxModes=0,bool verbose=false)
```

AST · строки 130–185

```
136 Объявляет — Eigen::Matrix<T, -1, -1, MatOrderInput> meanCenteredDataMatrix;
137 Записывает в std::tie(mean, meanCenteredDataMatrix) значение PCAHelper::MeanCenterData<T, MatOrderInput>(dataMatrix, dataOrder)
138 Объявляет — const int numSamples = PCAHelper::NumSamples<T, MatOrderInput>(dataMatrix, dataOrder);
140 Обновляет meanCenteredDataMatrix операцией /= с sqrt(T(numSamples - 1))
143 Объявляет — const int minSize = std::min((int)dataMatrix.rows(), (int)dataMatrix.cols());
144 Объявляет — Eigen::Matrix<T, -1, -1> AtA = Eigen::Matrix<T, -1, -1, MatOrderInput>::Zero(minSize, minSize);
145 Если (meanCenteredDataMatrix.rows() > meanCenteredDataMatrix.cols())
147   Записывает в AtA.template triangularView<Eigen::Lower>() значение meanCenteredDataMatrix.transpose() * meanCenteredDataMatrix
149 Иначе
151   Записывает в AtA.template triangularView<Eigen::Lower>() значение meanCenteredDataMatrix * meanCenteredDataMatrix.transpose()
155 Объявляет — Eigen::SelfAdjointEigenSolver<Eigen::Matrix<T, -1, -1>> eig(AtA);
156 Объявляет — const Eigen::VectorX<T> stds = eig.eigenvalues().reverse().cwiseMax(Eigen::VectorX<T>::Zero(minSize)).cwiseSqrt();
157 Объявляет — const int numModes = PCAHelper::NumberOfModes<T>(stds, varianceToKeep, maxModes, verbose);
159 Если (dataOrder == DataOrder::ColsAreExamples)
161   Если (meanCenteredDataMatrix.rows() > meanCenteredDataMatrix.cols())
163     Записывает в modes значение (meanCenteredDataMatrix * eig.eigenvectors().rightCols(numModes)).rowwise().reverse()
165   Иначе
167     Записывает в modes значение eig.eigenvectors().rightCols(numModes).rowwise().reverse()
168     Записывает в modes значение modes * Eigen::DiagonalMatrix<T, -1>(stds.head(numModes))
171 Иначе
173   Если (meanCenteredDataMatrix.rows() > meanCenteredDataMatrix.cols())
175     Записывает в modes значение eig.eigenvectors().rightCols(numModes).rowwise().reverse()
176     Записывает в modes значение modes * Eigen::DiagonalMatrix<T, -1>(stds.head(numModes))
178   Иначе
180     Записывает в modes значение (meanCenteredDataMatrix.transpose() * eig.eigenvectors().rightCols(numModes)).rowwise().reverse()
184 Вызывает PCAHelper::MakeModesDeterministic<T, MatOrder>(modes)
```

<a id="sym-499304"></a>

## SvdPCA::Create

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/PCA.h, строка 199 · function

```
void SvdPCA::Create(const Eigen::Matrix<T,-1,-1,MatOrderInput> & dataMatrix,const DataOrder & dataOrder,const T varianceToKeep,const int maxModes=0,bool verbose=false)
```

AST · строки 199–226

```
205 Объявляет — Eigen::Matrix<T, -1, -1, MatOrderInput> meanCenteredDataMatrix;
206 Записывает в std::tie(mean, meanCenteredDataMatrix) значение PCAHelper::MeanCenterData<T, MatOrderInput>(dataMatrix, dataOrder)
207 Объявляет — const int numSamples = PCAHelper::NumSamples<T, MatOrderInput>(dataMatrix, dataOrder);
209 Объявляет — const Eigen::JacobiSVD<Eigen::Matrix<T, -1, -1>> svd(meanCenteredDataMatrix, Eigen::ComputeThinU | Eigen::ComputeThinV);
210 Объявляет — const Eigen::Vector<T, -1> stds = svd.singularValues() / sqrt(T(numSamples - 1));
211 Объявляет — const int numModes = PCAHelper::NumberOfModes<T>(stds, varianceToKeep, maxModes, verbose);
213 Если (dataOrder == DataOrder::ColsAreExamples)
215   Записывает в modes значение svd.matrixU().leftCols(numModes)
217 Иначе
219   Записывает в modes значение svd.matrixV().leftCols(numModes)
223 Записывает в modes значение modes * Eigen::DiagonalMatrix<T, -1>(stds.head(numModes))
225 Вызывает PCAHelper::MakeModesDeterministic<T, MatOrder>(modes)
```

<a id="sym-499305"></a>

## CreatePCAWithMeanCenteredData

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/PCA.h, строка 235 · function

```
Eigen::Matrix<T,-1,-1> CreatePCAWithMeanCenteredData(const Eigen::Matrix<T,-1,-1> & meanCenteredDataMatrix,const T varianceToKeep,const int maxModes=0)
```

AST · строки 235–247

```
237 Объявляет — const Eigen::JacobiSVD<Eigen::Matrix<T, -1, -1>> svd(meanCenteredDataMatrix, Eigen::ComputeThinU | Eigen::ComputeThinV);
238 Объявляет — const Eigen::Vector<T, -1> stds = svd.singularValues() / sqrt(T(meanCenteredDataMatrix.rows() - 1));
239 Объявляет — Eigen::Matrix<T, -1, -1> modes = svd.matrixV();
240 Цикл — for (int i = 0; i < stds.size(); i++)
242   Обновляет modes.col(i) операцией *= с stds[i]
245 Объявляет — const int numModes = PCAHelper::NumberOfModes<T>(stds, varianceToKeep, maxModes);
246 Возвращает modes.leftCols(numModes)
```

<a id="sym-499306"></a>

## CreatePCA

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/PCA.h, строка 255 · function

```
std::pair<Eigen::VectorX<T>,Eigen::Matrix<T,-1,-1>> CreatePCA(const Eigen::Matrix<T,-1,-1> & dataMatrix,const T varianceToKeep,const int maxModes=0)
```

AST · строки 255–260

```
257 Объявляет — const Eigen::VectorX<T> mean = dataMatrix.colwise().mean();
258 Объявляет — const Eigen::Matrix<T, -1, -1> meanCenteredDataMatrix = dataMatrix.rowwise() - mean.transpose();
259 Возвращает { mean, CreatePCAWithMeanCenteredData<T>(meanCenteredDataMatrix, varianceToKeep, maxModes) }
```

<a id="sym-499307"></a>

## PrepareRegionPCAData

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/PCA.h, строка 273 · function

```
std::pair<Eigen::VectorX<T>,Eigen::Matrix<T,-1,-1>> PrepareRegionPCAData(const std::vector<Eigen::Matrix<T,D,-1>> & meshes,const std::vector<std::pair<int,T>> & vertexWeights,const bool premultiplyWeight)
```

AST · строки 273–317

```
277 Объявляет — const int numVerticesInRegion = int(vertexWeights.size());
278 Объявляет — const int numShapes = int(meshes.size());
279 Объявляет — const int numDimensions = int(meshes[0].rows());
283 Объявляет — Eigen::Matrix<T, -1, -1> regionShapeMatrix = Eigen::Matrix<T, -1, -1>::Zero(numShapes, numDimensions * numVerticesInRegion);
284 Цикл — for (int j = 0; j < int(vertexWeights.size()); j++)
286   Объявляет — const int vertexIndex = vertexWeights[j].first;
287   Цикл — for (int i = 0; i < numShapes; i++)
289     Цикл — for (int k = 0; k < numDimensions; k++)
291       Записывает в regionShapeMatrix(i, numDimensions * j + k) значение (meshes[i](k, vertexIndex))
297 Объявляет — const Eigen::VectorX<T> mean = regionShapeMatrix.colwise().mean().transpose();
298 Обновляет regionShapeMatrix.rowwise() операцией -= с mean.transpose()
301 Если (premultiplyWeight)
303   Цикл — for (int j = 0; j < int(vertexWeights.size()); j++)
305     Объявляет — const T weight = vertexWeights[j].second;
306     Цикл — for (int i = 0; i < numShapes; i++)
308       Цикл — for (int k = 0; k < numDimensions; k++)
310         Обновляет regionShapeMatrix(i, numDimensions * j + k) операцией *= с weight
316 Возвращает { mean, regionShapeMatrix }
```

<a id="sym-499308"></a>

## PrepareRegionPCAData

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/PCA.h, строка 320 · function

```
Eigen::Matrix<T,-1,-1> PrepareRegionPCAData(const std::vector<Eigen::Matrix<T,D,-1>> & meshes,const Eigen::Matrix<T,D,-1> & mean,const std::vector<std::pair<int,T>> & vertexWeights,const bool premultiplyWeight)
```

AST · строки 320–365

```
325 Объявляет — const int numVerticesInRegion = int(vertexWeights.size());
326 Объявляет — const int numShapes = int(meshes.size());
327 Объявляет — const int numDimensions = int(meshes[0].rows());
329 Объявляет — Eigen::Matrix<T, D, -1> regionMean(mean.rows(), vertexWeights.size());
331 Объявляет — Eigen::Matrix<T, -1, -1> regionShapeMatrix = Eigen::Matrix<T, -1, -1>::Zero(numShapes, numDimensions * numVerticesInRegion);
332 Цикл — for (int j = 0; j < int(vertexWeights.size()); j++)
334   Объявляет — const int vertexIndex = vertexWeights[j].first;
335   Записывает в regionMean.col(j) значение mean.col(vertexIndex)
336   Цикл — for (int i = 0; i < numShapes; i++)
338     Цикл — for (int k = 0; k < numDimensions; k++)
340       Записывает в regionShapeMatrix(i, numDimensions * j + k) значение (meshes[i](k, vertexIndex))
345 Объявляет — const Eigen::VectorX<T> meanVec = Eigen::Map<const Eigen::Vector<float, -1>>(regionMean.data(), regionMean.cols() * regionMean.rows());
346 Обновляет regionShapeMatrix.rowwise() операцией -= с meanVec.transpose()
349 Если (premultiplyWeight)
351   Цикл — for (int j = 0; j < int(vertexWeights.size()); j++)
353     Объявляет — const T weight = vertexWeights[j].second;
354     Цикл — for (int i = 0; i < numShapes; i++)
356       Цикл — for (int k = 0; k < numDimensions; k++)
358         Обновляет regionShapeMatrix(i, numDimensions * j + k) операцией *= с weight
364 Возвращает regionShapeMatrix
```

<a id="sym-499309"></a>

## CreatePCA

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/PCA.h, строка 381 · function

```
std::pair<Eigen::VectorX<T>,Eigen::Matrix<T,-1,-1>> CreatePCA(const std::vector<Eigen::Matrix<T,D,-1>> & meshes,const std::vector<std::pair<int,T>> & vertexWeights,const T varianceToKeep,const bool premultiplyWeight,const int maxModes=0)
```

AST · строки 381–392

```
387 Объявляет — int numModes = maxModes;
388 Объявляет — auto [mean, data] = PrepareRegionPCAData(meshes, vertexWeights, premultiplyWeight);
389 Объявляет — Eigen::Matrix<T, -1, -1> modes = CreatePCAWithMeanCenteredData(data, varianceToKeep, numModes);
391 Возвращает { mean, modes }
```

<a id="sym-499310"></a>

## PixelFormatName

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/PixelFormat.h, строка 21 · function

```
std::string PixelFormatName(PixelFormat pixelFormat)
```

AST · строки 21–32

```
23 Выбор ветви — switch (pixelFormat)
25   Ветка PixelFormat::MONOCHROME
25     Возвращает "MONOCHROME"
26   Ветка PixelFormat::BGR
26     Возвращает "BGR"
27   Ветка PixelFormat::RGB
27     Возвращает "RGB"
28   Ветка PixelFormat::BGRA
28     Возвращает "BGRA"
29   Ветка PixelFormat::RGBA
29     Возвращает "RGBA"
30   Ветка default
30     Вызывает CARBON_CRITICAL("pixel format is not supported")
```

<a id="sym-499311"></a>

## NumChannels

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/PixelFormat.h, строка 34 · function

```
int NumChannels(PixelFormat pixelFormat)
```

AST · строки 34–45

```
36 Выбор ветви — switch (pixelFormat)
38   Ветка PixelFormat::MONOCHROME
38     Возвращает 1
39   Ветка PixelFormat::BGR
40   Ветка PixelFormat::RGB
40     Возвращает 3
41   Ветка PixelFormat::BGRA
42   Ветка PixelFormat::RGBA
42     Возвращает 4
43   Ветка default
43     Вызывает CARBON_CRITICAL("pixel format is not supported")
```

<a id="sym-499312"></a>

## SaturatedValue

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/PixelFormat.h, строка 51 · prototype

```
T SaturatedValue()
```

Реализация для этой записи пока не установлена.

<a id="sym-499313"></a>

## SaturatedValue

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/PixelFormat.h, строка 52 · function

```
float SaturatedValue()
```

AST · строки 52–52

```
52 Возвращает 1.0f
```

<a id="sym-499314"></a>

## SaturatedValue

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/PixelFormat.h, строка 53 · function

```
uint8_t SaturatedValue()
```

AST · строки 53–53

```
53 Возвращает 255
```

<a id="sym-499315"></a>

## SaturatedValue

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/PixelFormat.h, строка 54 · function

```
uint16_t SaturatedValue()
```

AST · строки 54–54

```
54 Возвращает 65535
```

<a id="sym-499316"></a>

## Convert

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/PixelFormat.h, строка 57 · function

```
void Convert(const T * src,T * target,int width,int height,PixelFormat srcPixelFormat,PixelFormat targetPixelFormat)
```

AST · строки 57–109

```
59 Если (srcPixelFormat == targetPixelFormat)
61   Вызывает memcpy(target, src, sizeof(T) * NumChannels(srcPixelFormat) * width * height)
62   Завершает вызов без значения
65 Если ((srcPixelFormat == PixelFormat::BGR) && (targetPixelFormat == PixelFormat::RGBA))
67   Цикл — for (int i = 0; i < width * height; ++i)
69     Записывает в target[4 * i + 0] значение src[3 * i + 2]
70     Записывает в target[4 * i + 1] значение src[3 * i + 1]
71     Записывает в target[4 * i + 2] значение src[3 * i + 0]
72     Записывает в target[4 * i + 3] значение SaturatedValue<T>()
75 Иначе
75   Если ((srcPixelFormat == PixelFormat::BGR) && (targetPixelFormat == PixelFormat::BGRA))
77     Цикл — for (int i = 0; i < width * height; ++i)
79       Записывает в target[4 * i + 0] значение src[3 * i + 0]
80       Записывает в target[4 * i + 1] значение src[3 * i + 1]
81       Записывает в target[4 * i + 2] значение src[3 * i + 2]
82       Записывает в target[4 * i + 3] значение SaturatedValue<T>()
85   Иначе
85     Если ((srcPixelFormat == PixelFormat::BGRA) && (targetPixelFormat == PixelFormat::RGBA))
87       Цикл — for (int i = 0; i < width * height; ++i)
89         Записывает в target[4 * i + 0] значение src[4 * i + 2]
90         Записывает в target[4 * i + 1] значение src[4 * i + 1]
91         Записывает в target[4 * i + 2] значение src[4 * i + 0]
92         Записывает в target[4 * i + 3] значение src[4 * i + 3]
95     Иначе
95       Если ((srcPixelFormat == PixelFormat::MONOCHROME) && (targetPixelFormat == PixelFormat::RGBA))
97         Цикл — for (int i = 0; i < width * height; ++i)
99           Записывает в target[4 * i + 0] значение src[i]
100           Записывает в target[4 * i + 1] значение src[i]
101           Записывает в target[4 * i + 2] значение src[i]
102           Записывает в target[4 * i + 3] значение SaturatedValue<T>()
105       Иначе
107         Вызывает CARBON_CRITICAL("unsupported conversion from {} to {}", PixelFormatName(srcPixelFormat), PixelFormatName(targetPixelFormat))
```

<a id="sym-499317"></a>

## Polyline::Polyline

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Polyline.h, строка 20 · prototype

```
Polyline::Polyline()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-499318"></a>

## Polyline::Polyline

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Polyline.h, строка 21 · function

```
Polyline::Polyline(Eigen::Matrix<T,D,-1> && controlPoints)
```

AST · строки 21–24

```
23 Вызывает Set(std::move(controlPoints))
```

<a id="sym-499319"></a>

## Polyline::Polyline

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Polyline.h, строка 26 · function

```
Polyline::Polyline(const Eigen::Matrix<T,D,-1> & controlPoints)
```

Передаёт управление Set с аргументами controlPoints. Сам вызов записан как отдельная инструкция.

AST · строки 26–29

```
28 Вызывает Set(controlPoints)
```

<a id="sym-499320"></a>

## Polyline::Set

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Polyline.h, строка 32 · function

```
void Polyline::Set(Eigen::Matrix<T,D,-1> && controlPoints)
```

AST · строки 32–36

```
34 Записывает в m_controlPoints значение std::move(controlPoints)
35 Вызывает RemoveEmptySegments()
```

<a id="sym-499321"></a>

## Polyline::Set

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Polyline.h, строка 38 · function

```
void Polyline::Set(const Eigen::Matrix<T,D,-1> & controlPoints)
```

AST · строки 38–42

```
40 Записывает в m_controlPoints значение controlPoints
41 Вызывает RemoveEmptySegments()
```

<a id="sym-499322"></a>

## Polyline::RemoveEmptySegments

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Polyline.h, строка 44 · function

```
void Polyline::RemoveEmptySegments()
```

AST · строки 44–60

```
46 Если (m_controlPoints.size() > 1)
48   Объявляет — int lastIndex = 0;
50   Цикл — for (int k = 1; k < int(m_controlPoints.cols()); k++)
52     Если ((m_controlPoints.col(k) - m_controlPoints.col(lastIndex)).squaredNorm() > 0)
54       Операция — lastIndex++
55       Записывает в m_controlPoints.col(lastIndex) значение m_controlPoints.col(k)
58   Вызывает m_controlPoints.conservativeResize(D, lastIndex + 1)
```

<a id="sym-499323"></a>

## Polyline::ControlPoints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Polyline.h, строка 62 · function

```
const Eigen::Matrix<T,D,-1> & Polyline::ControlPoints() const
```

Границы Ctags · строки 62–62

```
62 Возвращает m_controlPoints
```

<a id="sym-499324"></a>

## Polyline::NumControlPoints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Polyline.h, строка 64 · function

```
int Polyline::NumControlPoints() const
```

AST · строки 64–64

```
64 Возвращает int(m_controlPoints.cols())
```

<a id="sym-499325"></a>

## Polyline::Valid

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Polyline.h, строка 67 · function

```
bool Polyline::Valid() const
```

AST · строки 67–67

```
67 Возвращает NumControlPoints() > 1
```

<a id="sym-499326"></a>

## Polyline::EvaluatePoint

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Polyline.h, строка 69 · function

```
Eigen::Vector<T,D> Polyline::EvaluatePoint(int segment,T lambda) const
```

AST · строки 69–72

```
71 Возвращает (T(1) - lambda) * m_controlPoints.col(segment) + lambda * m_controlPoints.col(segment + 1)
```

<a id="sym-499327"></a>

## Polyline::ClosestPoint

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Polyline.h, строка 82 · function

```
T Polyline::ClosestPoint(const Eigen::Vector<T,D> & query,int & closestSegment,T & closestLambda) const
```

AST · строки 82–125

```
84 Записывает в closestSegment значение 0
85 Записывает в closestLambda значение 0
86 Если (Valid())
88   Объявляет — T bestDist = std::numeric_limits<T>::max();
89   Объявляет — const int numControlPoints = int(m_controlPoints.cols());
90   Цикл — for (int i = 0; i < numControlPoints - 1; ++i)
92     Объявляет — const Eigen::Vector<T, D> P = m_controlPoints.col(i);
93     Объявляет — const Eigen::Vector<T, D> Q = m_controlPoints.col(i + 1);
94     Объявляет — const T lengthSquared = (Q - P).dot(Q - P);
95     Объявляет — T lambda = (lengthSquared > 0) ? (query - P).dot(Q - P) / lengthSquared : 0;
96     Объявляет — Eigen::Vector<T, D> V;
97     Если (lambda < 0)
99       Записывает в V значение P
100       Записывает в lambda значение 0
102     Иначе
102       Если (lambda > 1)
104         Записывает в V значение Q
105         Записывает в lambda значение 1
107       Иначе
109         Записывает в V значение P + lambda * (Q - P)
111     Объявляет — T dist = (query - V).squaredNorm();
112     Если (dist < bestDist)
114       Записывает в bestDist значение dist
115       Записывает в closestSegment значение i
116       Записывает в closestLambda значение lambda
119   Возвращает sqrt(bestDist)
121 Иначе
123   Возвращает std::numeric_limits<T>::max()
```

<a id="sym-499328"></a>

## Polyline::ClosestPointAndDirection

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Polyline.h, строка 135 · function

```
T Polyline::ClosestPointAndDirection(const Eigen::Vector<T,D> & query,Eigen::Vector<T,D> & closest,Eigen::Vector<T,D> & direction,T & confidence,const Eigen::Vector<T,-1> * confidences=nullptr) const
```

AST · строки 135–165

```
141 Записывает в confidence значение 0
142 Если (Valid())
144   Объявляет — int segment = 0;
145   Объявляет — T lambda = 0;
146   Объявляет — const T dist = ClosestPoint(query, segment, lambda);
147   Объявляет — const int numControlPoints = int(m_controlPoints.cols());
148   Объявляет — const Eigen::Vector<T, D> dir = m_controlPoints.col(segment + 1) - m_controlPoints.col(segment);
149   Записывает в closest значение m_controlPoints.col(segment) + lambda * dir
150   Записывает в direction значение dir.normalized()
151   Объявляет — const bool correspondenceIsAtCurveEndPoints = (lambda <= 0 && segment == 0) || (lambda >= 1 && segment == (numControlPoints - 2));
152   Записывает в confidence значение correspondenceIsAtCurveEndPoints ? T(0) : T(1)
153   Если (confidences)
155     Обновляет confidence операцией *= с (T(1) - lambda) * (*confidences)[segment] + lambda * (*confidences)[segment + 1]
157   Возвращает dist
159 Иначе
161   Записывает в closest значение Eigen::Vector<T, D>::Zero()
162   Записывает в direction значение Eigen::Vector<T, D>::Zero()
163   Возвращает std::numeric_limits<T>::max()
```

<a id="sym-499329"></a>

## Polyline::ClosestPointAndNormal

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Polyline.h, строка 176 · function

```
T Polyline::ClosestPointAndNormal(const Eigen::Vector<T,2> & query,Eigen::Vector<T,2> & closest,Eigen::Vector<T,2> & normal,T & confidence,const Eigen::Vector<T,-1> * confidences=nullptr,typename std::enable_if<std::is_same<U,T>::value && D==2>::type * =0) const
```

AST · строки 176–188

```
184 Объявляет — Eigen::Vector<T, 2> direction;
185 Объявляет — T dist = ClosestPointAndDirection(query, closest, direction, confidence, confidences);
186 Записывает в normal значение Eigen::Vector<T, 2>(-direction[1], direction[0])
187 Возвращает dist
```

<a id="sym-499330"></a>

## Polyline::ClosestPointAndNormal

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Polyline.h, строка 200 · function

```
T Polyline::ClosestPointAndNormal(const Eigen::Vector<T,3> & query,Eigen::Vector<T,3> & closest,Eigen::Vector<T,3> & normal,Eigen::Vector<T,3> & direction,T & confidence,typename std::enable_if<std::is_same<U,T>::value && D==3>::type * =0) const
```

AST · строки 200–219

```
207 Объявляет — T dist = ClosestPointAndDirection(query, closest, direction, confidence);
208 Объявляет — Eigen::Vector<T, 3> rnd = Eigen::Vector<T, 3>(T(0), T(0), T(0));
209 Если (std::abs(direction[0]) < std::abs(direction[1]))
211   Записывает в rnd[0] значение T(1)
213 Иначе
215   Записывает в rnd[1] значение T(1)
217 Записывает в normal значение rnd.cross(direction).normalized()
218 Возвращает dist
```

<a id="sym-499331"></a>

## Polyline::FindIntersections

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Polyline.h, строка 227 · function

```
std::vector<std::pair<T,int>> Polyline::FindIntersections(const Eigen::Vector2<T> & A,const Eigen::Vector2<T> & B,typename std::enable_if<std::is_same<U,T>::value && D==2>::type * =0) const
```

AST · строки 227–252

```
231 Объявляет — std::vector<std::pair<T, int>> intersections;
232 Объявляет — const int numControlPoints = int(m_controlPoints.cols());
234 Цикл — for (int i = 0; i < numControlPoints - 1; ++i)
236   Объявляет — const Eigen::Vector2<T> P = m_controlPoints.col(i);
237   Объявляет — const Eigen::Vector2<T> Q = m_controlPoints.col(i + 1);
238   Объявляет — const T v1 = (A[0] - P[0]) * (P[1] - Q[1]) - (A[1] - P[1]) * (P[0] - Q[0]);
239   Объявляет — const T v2 = (A[0] - B[0]) * (P[1] - Q[1]) - (A[1] - B[1]) * (P[0] - Q[0]);
240   Объявляет — const T v3 = -(A[0] - B[0]) * (A[1] - P[1]) + (A[1] - B[1]) * (A[0] - P[0]);
241   Если (fabs(v2) > T(1e-9))
243     Объявляет — const T alpha = v1 / v2;
244     Объявляет — const T beta = v3 / v2;
245     Если ((alpha >= 0) && (alpha <= 1) && (beta >= 0) && ((beta < 1) || ((i == numControlPoints - 2) && (beta <= 1))))
247       Вызывает intersections.push_back(std::pair<T, int>{ alpha, i })
251 Возвращает intersections
```

<a id="sym-499332"></a>

## Procrustes::AlignRigid

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Procrustes.h, строка 22 · function

```
Affine<T,C,C> Procrustes::AlignRigid(const Eigen::Matrix<T,C,-1> & src,const Eigen::Matrix<T,C,-1> & target,bool withRotation=true)
```

AST · строки 22–51

```
24 Объявляет — Eigen::Vector<T, C> meanSrc = src.rowwise().mean();
25 Объявляет — Eigen::Vector<T, C> meanTarget = target.rowwise().mean();
26 Если (withRotation)
28   Объявляет — Eigen::Matrix<T, C, C> M = (target.colwise() - meanTarget) * (src.colwise() - meanSrc).transpose();
29   Объявляет — const Eigen::JacobiSVD<Eigen::Matrix<T, C, C>> svd(M, Eigen::ComputeFullU | Eigen::ComputeFullV);
30   Объявляет — Eigen::Matrix<T, C, C> R;
31   Если (svd.matrixU().determinant() * svd.matrixV().determinant() < 0)
33     Объявляет — Eigen::DiagonalMatrix<T, C> diag;
34     Вызывает diag.setIdentity()
35     Записывает в diag.diagonal()[C - 1] значение T(-1)
36     Записывает в R значение svd.matrixU() * diag * svd.matrixV().transpose()
38   Иначе
40     Записывает в R значение svd.matrixU() * svd.matrixV().transpose()
42   Объявляет — Affine<T, C, C> aff;
43   Вызывает aff.SetLinear(R)
44   Вызывает aff.SetTranslation(meanTarget - R * meanSrc)
45   Возвращает aff
47 Иначе
49   Возвращает Affine<T, C, C>::FromTranslation(meanTarget - meanSrc)
```

<a id="sym-499333"></a>

## Procrustes::AlignRigidWeighted

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Procrustes.h, строка 56 · function

```
Affine<T,C,C> Procrustes::AlignRigidWeighted(const Eigen::Matrix<T,C,-1> & src,const Eigen::Matrix<T,C,-1> & target,const Eigen::VectorX<T> & weights,bool withRotation=true)
```

AST · строки 56–87

```
60 Объявляет — Eigen::Matrix<T, C, -1> wSrc = src.array().rowwise() * weights.transpose().array();
61 Объявляет — Eigen::Matrix<T, C, -1> wTgt = target.array().rowwise() * weights.transpose().array();
62 Объявляет — Eigen::Vector<T, C> meanSrc = wSrc.rowwise().sum() / weights.sum();
63 Объявляет — Eigen::Vector<T, C> meanTarget = wTgt.rowwise().sum() / weights.sum();
64 Если (withRotation)
66   Объявляет — Eigen::Matrix<T, C, C> M = ((target.colwise() - meanTarget).array().rowwise() * weights.transpose().array()).matrix() * ((src.colwise() - meanSrc).array().rowwise() * weights.transpose().array()).matrix().transpose();
67   Объявляет — const Eigen::JacobiSVD<Eigen::Matrix<T, C, C>> svd(M, Eigen::ComputeFullU | Eigen::ComputeFullV);
68   Объявляет — Eigen::Matrix<T, C, C> R;
69   Если (svd.matrixU().determinant() * svd.matrixV().determinant() < 0)
70     Объявляет — Eigen::DiagonalMatrix<T, C> diag;
71     Вызывает diag.setIdentity()
72     Записывает в diag.diagonal()[C - 1] значение T(-1)
73     Записывает в R значение svd.matrixU() * diag * svd.matrixV().transpose()
75   Иначе
76     Записывает в R значение svd.matrixU() * svd.matrixV().transpose()
78   Объявляет — Affine<T, C, C> aff;
79   Вызывает aff.SetLinear(R)
80   Вызывает aff.SetTranslation(meanTarget - R * meanSrc)
81   Возвращает aff
83 Иначе
85   Возвращает Affine<T, C, C>::FromTranslation(meanTarget - meanSrc)
```

<a id="sym-499334"></a>

## Procrustes::AlignRigidAndScale

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Procrustes.h, строка 92 · function

```
std::pair<T,Affine<T,C,C>> Procrustes::AlignRigidAndScale(const Eigen::Matrix<T,C,-1> & src,const Eigen::Matrix<T,C,-1> & target,bool withRotation=true)
```

AST · строки 92–128

```
94 Объявляет — Eigen::Vector<T, C> meanSrc = src.rowwise().mean();
95 Объявляет — Eigen::Vector<T, C> meanTarget = target.rowwise().mean();
96 Объявляет — Eigen::Matrix<T, C, -1> movedSrc = (src.colwise() - meanSrc);
97 Объявляет — Eigen::Matrix<T, C, -1> movedTarget = (target.colwise() - meanTarget);
98 Объявляет — const T scaleSrc = sqrt(movedSrc.squaredNorm() / T(movedSrc.cols()));
99 Объявляет — const T scaleTarget = sqrt(movedTarget.squaredNorm() / T(movedTarget.cols()));
100 Объявляет — const T scale = scaleTarget / scaleSrc;
101 Если (withRotation)
103   Обновляет movedSrc операцией /= с scaleSrc
104   Обновляет movedTarget операцией /= с scaleTarget
105   Объявляет — Eigen::Matrix<T, C, C> M = movedTarget * movedSrc.transpose();
106   Объявляет — const Eigen::JacobiSVD<Eigen::Matrix<T, C, C>> svd(M, Eigen::ComputeFullU | Eigen::ComputeFullV);
107   Объявляет — Eigen::Matrix<T, C, C> R;
108   Если (svd.matrixU().determinant() * svd.matrixV().determinant() < 0)
110     Объявляет — Eigen::DiagonalMatrix<T, C> diag;
111     Вызывает diag.setIdentity()
112     Записывает в diag.diagonal()[C - 1] значение T(-1)
113     Записывает в R значение svd.matrixU() * diag * svd.matrixV().transpose()
115   Иначе
117     Записывает в R значение svd.matrixU() * svd.matrixV().transpose()
119   Объявляет — Affine<T, C, C> aff;
120   Вызывает aff.SetLinear(R)
121   Вызывает aff.SetTranslation(meanTarget - R * scale * meanSrc)
122   Возвращает std::pair<T, Affine<T, C, C>>(scale, aff)
124 Иначе
126   Возвращает std::pair<T, Affine<T, C, C>>(scale, Affine<T, C, C>::FromTranslation(meanTarget - scale * meanSrc))
```

<a id="sym-499335"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/QRigidMotion.h, строка 8 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 8–25

```
14 Объявляет — Eigen::Matrix<T, 3, 3> mat;
15 Записывает в mat(0, 0) значение 0
16 Записывает в mat(1, 0) значение -T(2) * pt[2]
17 Записывает в mat(2, 0) значение T(2) * pt[1]
18 Записывает в mat(0, 1) значение T(2) * pt[2]
19 Записывает в mat(1, 1) значение 0
20 Записывает в mat(2, 1) значение -T(2) * pt[0]
21 Записывает в mat(0, 2) значение -T(2) * pt[1]
22 Записывает в mat(1, 2) значение T(2) * pt[0]
23 Записывает в mat(2, 2) значение 0
24 Возвращает mat
```

<a id="sym-499336"></a>

## QRigidMotion::QRigidMotion

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/QRigidMotion.h, строка 35 · function

```
QRigidMotion::QRigidMotion()
```

AST · строки 35–35

```
35 Инициализирует — : q(Eigen::Quaternion<T>::Identity()), t(Eigen::Vector3<T>::Zero())
35 Пустое тело функции.
```

<a id="sym-499337"></a>

## QRigidMotion::QRigidMotion

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/QRigidMotion.h, строка 36 · function

```
QRigidMotion::QRigidMotion(const Eigen::Quaternion<T> & q,const Eigen::Vector3<T> & t)
```

AST · строки 36–36

```
36 Инициализирует — : q(q), t(t)
36 Пустое тело функции.
```

<a id="sym-499338"></a>

## QRigidMotion::QRigidMotion

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/QRigidMotion.h, строка 37 · function

```
QRigidMotion::QRigidMotion(const Eigen::Matrix<T,4,4> & mat)
```

AST · строки 37–37

```
37 Инициализирует — : q(mat.template block<3, 3>(0, 0)), t(mat.template block<3, 1>(0, 3))
37 Пустое тело функции.
```

<a id="sym-499339"></a>

## QRigidMotion::QRigidMotion

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/QRigidMotion.h, строка 38 · function

```
QRigidMotion::QRigidMotion(const Eigen::Matrix<T,3,3> & rot,const Eigen::Vector<T,3> & t)
```

AST · строки 38–38

```
38 Инициализирует — : q(rot), t(t)
38 Пустое тело функции.
```

<a id="sym-499340"></a>

## QRigidMotion::ToEigenTransform

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/QRigidMotion.h, строка 41 · function

```
Eigen::Transform<T,3,Eigen::Affine> QRigidMotion::ToEigenTransform() const
```

AST · строки 41–47

```
43 Объявляет — Eigen::Transform<T, 3, Eigen::Affine> transform;
44 Записывает в transform.linear() значение q.toRotationMatrix()
45 Записывает в transform.translation() значение t
46 Возвращает transform
```

<a id="sym-499341"></a>

## QRigidMotion::ToEigenTransform

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/QRigidMotion.h, строка 49 · function

```
void QRigidMotion::ToEigenTransform(Eigen::Transform<T,3,Eigen::Affine> & transform) const
```

AST · строки 49–53

```
51 Записывает в transform.linear() значение q.toRotationMatrix()
52 Записывает в transform.translation() значение t
```

<a id="sym-499342"></a>

## QRigidMotion::operator *

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/QRigidMotion.h, строка 55 · function

```
QRigidMotion QRigidMotion::operator *(const QRigidMotion & other) const
```

AST · строки 55–60

```
57 Объявляет — Eigen::Quaternion<T> qNew = q * other.q;
58 Объявляет — Eigen::Vector3<T> tNew = q._transformVector(other.t) + t;
59 Возвращает QRigidMotion{ qNew, tNew }
```

<a id="sym-499343"></a>

## QRigidMotion::Inverse

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/QRigidMotion.h, строка 62 · function

```
QRigidMotion QRigidMotion::Inverse() const
```

AST · строки 62–67

```
64 Объявляет — Eigen::Quaternion<T> qNew = q.inverse();
65 Объявляет — Eigen::Vector3<T> tNew = qNew._transformVector(-t);
66 Возвращает QRigidMotion{ qNew, tNew }
```

<a id="sym-499344"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Quaternion.h, строка 9 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 9–54

```
21 Объявляет — const T x = quaternion[0];
22 Объявляет — const T y = quaternion[1];
23 Объявляет — const T z = quaternion[2];
24 Объявляет — const T w = quaternion[3];
25 Объявляет — const T xx = x * x;
26 Объявляет — const T yy = y * y;
27 Объявляет — const T zz = z * z;
28 Объявляет — const T ww = w * w;
30 Объявляет — Eigen::Matrix<T, 3, 3> R;
32 Записывает в R.coeffRef(0, 0) значение (ww + xx - yy - zz)
33 Записывает в R.coeffRef(1, 0) значение T(2) * (x * y + z * w)
34 Записывает в R.coeffRef(2, 0) значение T(2) * (x * z - y * w)
36 Записывает в R.coeffRef(0, 1) значение T(2) * (x * y - z * w)
37 Записывает в R.coeffRef(1, 1) значение (ww - xx + yy - zz)
38 Записывает в R.coeffRef(2, 1) значение T(2) * (y * z + x * w)
40 Записывает в R.coeffRef(0, 2) значение T(2) * (x * z + y * w)
41 Записывает в R.coeffRef(1, 2) значение T(2) * (y * z - x * w)
42 Записывает в R.coeffRef(2, 2) значение (ww - xx - yy + zz)
44 Если (NORMALIZE)
46   Объявляет — const T normSquared = xx + yy + zz + ww;
47   Объявляет — const T oneOverNormSquared = T(1.0) / normSquared;
48   Возвращает R * oneOverNormSquared
50 Иначе
52   Возвращает R
```

<a id="sym-499345"></a>

## QuaternionInverse

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Quaternion.h, строка 58 · function

```
Eigen::Matrix<T,4,1> QuaternionInverse(const Eigen::Matrix<T,4,1> & q)
```

AST · строки 58–68

```
60 Если (NORMALIZE)
62   Возвращает Eigen::Matrix<T, 4, 1>(-q[0], -q[1], -q[2], q[3]).normalized()
64 Иначе
66   Возвращает Eigen::Matrix<T, 4, 1>(-q[0], -q[1], -q[2], q[3])
```

<a id="sym-499346"></a>

## QuaternionMultiplication

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Quaternion.h, строка 71 · function

```
Eigen::Matrix<T,4,1> QuaternionMultiplication(const Eigen::Matrix<T,4,1> & q1,const Eigen::Matrix<T,4,1> & q2)
```

AST · строки 71–88

```
73 Объявляет — Eigen::Matrix<T, 4, 1> q;
75 Записывает в q[0] значение q1[3] * q2[0] + q2[3] * q1[0] + (q1[1] * q2[2] - q1[2] * q2[1])
76 Записывает в q[1] значение q1[3] * q2[1] + q2[3] * q1[1] + (q1[2] * q2[0] - q1[0] * q2[2])
77 Записывает в q[2] значение q1[3] * q2[2] + q2[3] * q1[2] + (q1[0] * q2[1] - q1[1] * q2[0])
78 Записывает в q[3] значение q1[3] * q2[3] - (q1[0] * q2[0] + q1[1] * q2[1] + q1[2] * q2[2])
80 Если (NORMALIZE)
82   Возвращает q.normalized()
84 Иначе
86   Возвращает q
```

<a id="sym-499347"></a>

## QuaternionVectorMultiplication

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Quaternion.h, строка 95 · function

```
Eigen::Matrix<T,3,1> QuaternionVectorMultiplication(const Eigen::Matrix<T,4,1> & q,const Eigen::Matrix<T,3,1> & p)
```

AST · строки 95–110

```
97 Объявляет — const Eigen::Matrix<T, 4, 1> pext(p[0], p[1], p[2], 0);
98 Объявляет — const Eigen::Matrix<T, 4, 1> qinv = QuaternionInverse<T, false>(q);
99 Объявляет — const Eigen::Matrix<T, 4, 1> result = QuaternionMultiplication<T, false>(q, QuaternionMultiplication<T, false>(pext, qinv));
100 Вызывает CARBON_PRECONDITION(fabs(result[3]) < T(1e-6), "vector multiplication should keep w equal 0")
101 Если (NORMALIZE)
103   Объявляет — const T invNorm = T(1.0) / q.squaredNorm();
104   Возвращает Eigen::Matrix<T, 3, 1>(result[0], result[1], result[2]) * invNorm
106 Иначе
108   Возвращает Eigen::Matrix<T, 3, 1>(result[0], result[1], result[2])
```

<a id="sym-499348"></a>

## JacobianOfQuaternionToRotationMatrix

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Quaternion.h, строка 117 · function

```
Eigen::Matrix<T,9,4> JacobianOfQuaternionToRotationMatrix(const Eigen::Vector4<T> & quaternion)
```

AST · строки 117–208

```
119 Объявляет — const T x = quaternion[0];
120 Объявляет — const T y = quaternion[1];
121 Объявляет — const T z = quaternion[2];
122 Объявляет — const T w = quaternion[3];
137 Объявляет — Eigen::Matrix<T, 9, 4> J;
138 Вызывает J.setZero()
140 Записывает в J.coeffRef(0, 0) значение T(2) * x
141 Записывает в J.coeffRef(0, 1) значение T(-2) * y
142 Записывает в J.coeffRef(0, 2) значение T(-2) * z
143 Записывает в J.coeffRef(0, 3) значение T(2) * w
145 Записывает в J.coeffRef(1, 0) значение T(2) * y
146 Записывает в J.coeffRef(1, 1) значение T(2) * x
147 Записывает в J.coeffRef(1, 2) значение T(2) * w
148 Записывает в J.coeffRef(1, 3) значение T(2) * z
150 Записывает в J.coeffRef(2, 0) значение T(2) * z
151 Записывает в J.coeffRef(2, 1) значение T(-2) * w
152 Записывает в J.coeffRef(2, 2) значение T(2) * x
153 Записывает в J.coeffRef(2, 3) значение T(-2) * y
155 Записывает в J.coeffRef(3, 0) значение T(2) * y
156 Записывает в J.coeffRef(3, 1) значение T(2) * x
157 Записывает в J.coeffRef(3, 2) значение T(-2) * w
158 Записывает в J.coeffRef(3, 3) значение T(-2) * z
160 Записывает в J.coeffRef(4, 0) значение T(-2) * x
161 Записывает в J.coeffRef(4, 1) значение T(2) * y
162 Записывает в J.coeffRef(4, 2) значение T(-2) * z
163 Записывает в J.coeffRef(4, 3) значение T(2) * w
165 Записывает в J.coeffRef(5, 0) значение T(2) * w
166 Записывает в J.coeffRef(5, 1) значение T(2) * z
167 Записывает в J.coeffRef(5, 2) значение T(2) * y
168 Записывает в J.coeffRef(5, 3) значение T(2) * x
170 Записывает в J.coeffRef(6, 0) значение T(2) * z
171 Записывает в J.coeffRef(6, 1) значение T(2) * w
172 Записывает в J.coeffRef(6, 2) значение T(2) * x
173 Записывает в J.coeffRef(6, 3) значение T(2) * y
175 Записывает в J.coeffRef(7, 0) значение T(-2) * w
176 Записывает в J.coeffRef(7, 1) значение T(2) * z
177 Записывает в J.coeffRef(7, 2) значение T(2) * y
178 Записывает в J.coeffRef(7, 3) значение T(-2) * x
180 Записывает в J.coeffRef(8, 0) значение T(-2) * x
181 Записывает в J.coeffRef(8, 1) значение T(-2) * y
182 Записывает в J.coeffRef(8, 2) значение T(2) * z
183 Записывает в J.coeffRef(8, 3) значение T(2) * w
185 Если (NORMALIZE)
194   Объявляет — const T normSquared = x * x + y * y + z * z + w * w;
195   Объявляет — const T oneOverNormSquared = T(1.0) / normSquared;
196   Объявляет — const Eigen::Matrix<T, 3, 3> R = QuaternionToRotationMatrix<T, true>(quaternion);
198   Цикл — for (int k = 0; k < 4; k++)
200     Цикл — for (int j = 0; j < 9; j++)
202       Записывает в J.coeffRef(j, k) значение -T(2) * quaternion[k] * oneOverNormSquared* R.data()[j] + J.coeffRef(j, k) * oneOverNormSquared
207 Возвращает J
```

<a id="sym-499349"></a>

## JacobianOfIdentityQuaternionToRotationMatrix

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Quaternion.h, строка 219 · function

```
Eigen::Matrix<T,9,4> JacobianOfIdentityQuaternionToRotationMatrix()
```

AST · строки 219–269

```
226 Объявляет — Eigen::Matrix<T, 9, 4> J;
227 Вызывает J.setZero()
229 Если (NORMALIZE)
233 Иначе
235   Записывает в J.coeffRef(0, 3) значение T(2)
238 Записывает в J.coeffRef(1, 2) значение T(2)
240 Записывает в J.coeffRef(2, 1) значение T(-2)
242 Записывает в J.coeffRef(3, 2) значение T(-2)
244 Если (NORMALIZE)
248 Иначе
250   Записывает в J.coeffRef(4, 3) значение T(2)
253 Записывает в J.coeffRef(5, 0) значение T(2)
255 Записывает в J.coeffRef(6, 1) значение T(2)
257 Записывает в J.coeffRef(7, 0) значение T(-2)
259 Если (NORMALIZE)
263 Иначе
265   Записывает в J.coeffRef(8, 3) значение T(2)
268 Возвращает J
```

<a id="sym-499350"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/QuaternionAverage.h, строка 14 · function

```
CARBON_DISABLE_EIGEN_WARNINGS CARBON_RENABLE_WARNINGS CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 14–31

```
22 Объявляет — const T total = Eigen::Map<const Eigen::VectorX<T>>(weights.data(), (int)weights.size()).sum();
23 Объявляет — Eigen::Matrix<T, 4, 4> QQt = Eigen::Matrix<T, 4, 4>::Zero();
24 Цикл — for (int k = 0; k < (int)qs.size(); ++k)
26   Объявляет — Eigen::Vector4<T> q = qs[k].normalized().coeffs();
27   Обновляет QQt.noalias() операцией += с (weights[k] / total) * q * q.transpose()
29 Объявляет — Eigen::SelfAdjointEigenSolver<Eigen::Matrix<T, -1, -1>> eig(QQt);
30 Возвращает Eigen::Quaternion<T>(Eigen::Vector4<T>(eig.eigenvectors().rightCols(1))).normalized()
```

<a id="sym-499351"></a>

## QuaternionVariable::QuaternionVariable

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/QuaternionVariable.h, строка 32 · function

```
QuaternionVariable::QuaternionVariable()
```

AST · строки 32–32

```
32 Инициализирует — : MatrixVariable<T, 3, 3>(/*updateDimension=*/3)
32 Пустое тело функции.
```

<a id="sym-499352"></a>

## QuaternionVariable::Update

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/QuaternionVariable.h, строка 34 · function

```
void QuaternionVariable::Update(const Vector<T> & dx)
```

AST · строки 34–48

```
36 Вызывает CARBON_PRECONDITION(dx.size() == this->UpdateDimension(), "dx needs to match update dimension")
38 Объявляет — Eigen::Matrix<T, 4, 1> dQ(dx[0], dx[1], dx[2], T(1.0));
39 Если (PREMULTIPLY)
41   Записывает в m_quaternion.coeffs() значение QuaternionMultiplication<T, /*NORMALIZE=*/true>(m_quaternion.coeffs(), dQ)
43 Иначе
45   Записывает в m_quaternion.coeffs() значение QuaternionMultiplication<T, /*NORMALIZE=*/true>(dQ, m_quaternion.coeffs())
47 Вызывает this->SetMatrix(QuaternionToRotationMatrix<T, /*NORMALIZE=*/false>(m_quaternion.coeffs()), /*projectToManifold=*/false)
```

<a id="sym-499353"></a>

## QuaternionVariable::RealJacobian

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/QuaternionVariable.h, строка 50 · function

```
bool QuaternionVariable::RealJacobian()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 50–55

```
54 Возвращает true
```

<a id="sym-499354"></a>

## QuaternionVariable::CalculateLocalJacobianMatrix

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/QuaternionVariable.h, строка 59 · function

```
SparseMatrixConstPtr<T> QuaternionVariable::CalculateLocalJacobianMatrix()
```

AST · строки 59–88

```
61 Если (this->ConstantIndices().size() > 0)
63   Вызывает CARBON_CRITICAL("QuaternionVariable does not support partial contant indices")
66 Объявляет — const int Rows = this->OutputDimension();
67 Объявляет — const int Cols = this->UpdateDimension();
68 Вызывает CARBON_ASSERT(Rows == 9, "invalid jacobian row size")
69 Вызывает CARBON_ASSERT(Cols == 3, "invalid jacobian column size")
70 Объявляет — SparseMatrixConstPtr<T> J;
76 Если (PREMULTIPLY)
78   Записывает в J значение std::make_shared<SparseMatrix<T>>(JacobianOfCrossProductMatrixPreMultipliedByMatrix<T, 3>(this->Matrix(), T(2.0)))
80 Иначе
82   Записывает в J значение std::make_shared<SparseMatrix<T>>(JacobianOfCrossProductMatrixPostMultipliedByMatrix<T, 3>(this->Matrix(), T(2.0)))
84 Вызывает CARBON_POSTCONDITION(int(J->rows()) == Rows, "invalid jacobian row size")
85 Вызывает CARBON_POSTCONDITION(int(J->cols()) == Cols, "invalid jacobian column size")
87 Возвращает J
```

<a id="sym-499355"></a>

## QuaternionVariable::ProjectToManifold

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/QuaternionVariable.h, строка 90 · function

```
void QuaternionVariable::ProjectToManifold(Vector<T> & value)
```

AST · строки 90–99

```
93 Вызывает CARBON_PRECONDITION(value.size() == 9, "size of value needs to match the output dimension")
94 Объявляет — Eigen::Matrix3<T> rot = Eigen::Map<const Eigen::Matrix3<T>>(value.data());
95 Записывает в rot значение ProjectToClosestRotationMatrix<T, 3>(rot)
96 Записывает в m_quaternion значение Eigen::Quaternion<T>(rot)
97 Вызывает m_quaternion.normalize()
98 Записывает в Eigen::Map<Eigen::Matrix<T, 3, 3>>(value.data()) значение QuaternionToRotationMatrix<T, /*NORMALIZE=*/false>(m_quaternion.coeffs())
```

<a id="sym-499356"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/RayTriangleIntersection.h, строка 8 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 8–63

```
23 Объявляет — const T EPSILON = T(0.0000001);
24 Объявляет — const Eigen::Vector3<T> edge1 = vertex1 - vertex0;
25 Объявляет — const Eigen::Vector3<T> edge2 = vertex2 - vertex0;
26 Объявляет — const Eigen::Vector3<T> h = rayVector.cross(edge2);
27 Объявляет — const T a = edge1.dot(h);
28 Если ((a > -EPSILON) && (a < EPSILON))
30   Возвращает false
32 Объявляет — const T f = T(1.0) / a;
33 Объявляет — const Eigen::Vector3<T> s = rayOrigin - vertex0;
34 Объявляет — const T u = f * s.dot(h);
35 Если ((u < 0.0) || (u > 1.0))
37   Возвращает false
39 Объявляет — const Eigen::Vector3<T> q = s.cross(edge1);
40 Объявляет — const T v = f * rayVector.dot(q);
41 Если ((v < T(0.0)) || (u + v > T(1.0)))
43   Возвращает false
46 Объявляет — const T t = f * edge2.dot(q);
47 Если (outT)
49   Записывает в *outT значение t
51 Если (t > EPSILON)
53   Если (outIntersection)
55     Записывает в *outIntersection значение rayOrigin + rayVector * t
57   Возвращает true
59 Иначе
61   Возвращает false
```

<a id="sym-499357"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/RigidICP.h, строка 12 · prototype

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

[Разбор связанной реализации](symbols-0500.md#sym-499949)

<a id="sym-499358"></a>

## RigidICPFast

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/RigidICP.h, строка 22 · prototype

```
QRigidMotion<float> RigidICPFast(const Eigen::Matrix<float,3,-1> & srcPts,const Eigen::Matrix<float,3,-1> & srcNormals,const std::vector<int> & srcIndices,const Camera<float> & targetCamera,const Eigen::Matrix<float,4,-1> & targetDepthAndNormals,const QRigidMotion<float> & inputRigidMotion,const int numIterations)
```

[Разбор связанной реализации](symbols-0500.md#sym-499950)

<a id="sym-499359"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/RigidSolve.h, строка 10 · prototype

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

[Разбор связанной реализации](symbols-0500.md#sym-499951)

<a id="sym-499360"></a>

## SolveRigid

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/RigidSolve.h, строка 33 · prototype

```
QRigidMotion<T> SolveRigid(const Eigen::Matrix<T,3,-1> & srcPts,const Eigen::Matrix<T,3,-1> & targetPts,const Eigen::Matrix<T,3,-1> & targetNormals,const Eigen::Vector<T,-1> & weights,const Eigen::Vector<bool,6> & dimensionsToOptimize)
```

[Разбор связанной реализации](symbols-0500.md#sym-499954)

Комментарий исходника

```
Solves the rigid transformation minimizing the point to surface error i.e. sum(weight * targetNormal.dot(R * src + t - targetPt)) with
It only runs a single iteration of the linearization
@param[in] dimensionsToOptimize  Which dimensions of the rotation and translation to optimize [rx, ry, rz, tx, ty, tz]
```

<a id="sym-499361"></a>

## SolveRigid

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/RigidSolve.h, строка 48 · prototype

```
QRigidMotion<float> SolveRigid(const SimdType * srcPtsX,const SimdType * srcPtsY,const SimdType * srcPtsZ,const SimdType * targetPtsX,const SimdType * targetPtsY,const SimdType * targetPtsZ,const SimdType * targetNormalsX,const SimdType * targetNormalsY,const SimdType * targetNormalsZ,const SimdType * weights,const int numSimdElements,const QRigidMotion<float> & inputRigidMotion,bool outputDeltaTransform=false)
```

[Разбор связанной реализации](symbols-0500.md#sym-499957)

<a id="sym-499362"></a>

## Rotation2DVariable::Rotation2DVariable

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Rotation2DVariable.h, строка 26 · function

```
Rotation2DVariable::Rotation2DVariable()
```

AST · строки 26–27

```
26 Инициализирует — : MatrixVariable<T, 2, 2>(/*updateDimension=*/1)
27 Пустое тело функции.
```

<a id="sym-499363"></a>

## Rotation2DVariable::SetAngle

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Rotation2DVariable.h, строка 29 · function

```
void Rotation2DVariable::SetAngle(const T & angle)
```

AST · строки 29–33

```
31 Записывает в m_rotation значение Eigen::Rotation2D<T>(angle)
32 Вызывает this->SetMatrix(m_rotation.toRotationMatrix(), /*projectToManifold=*/false)
```

<a id="sym-499364"></a>

## Rotation2DVariable::Angle

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Rotation2DVariable.h, строка 35 · function

```
T Rotation2DVariable::Angle() const
```

Возвращает результат m_rotation.angle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает m_rotation.angle()
```

<a id="sym-499365"></a>

## Rotation2DVariable::Update

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Rotation2DVariable.h, строка 40 · function

```
void Rotation2DVariable::Update(const Vector<T> & dx)
```

AST · строки 40–45

```
42 Вызывает CARBON_PRECONDITION(dx.size() == this->UpdateDimension(), "dx needs to match update dimension")
43 Обновляет m_rotation операцией *= с Eigen::Rotation2D<T>(dx[0])
44 Вызывает this->SetMatrix(m_rotation.toRotationMatrix(), /*projectToManifold=*/false)
```

<a id="sym-499366"></a>

## Rotation2DVariable::RealJacobian

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Rotation2DVariable.h, строка 47 · function

```
bool Rotation2DVariable::RealJacobian()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 47–50

```
49 Возвращает true
```

<a id="sym-499367"></a>

## Rotation2DVariable::CalculateDenseJacobianMatrix

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Rotation2DVariable.h, строка 53 · function

```
Eigen::Matrix<T,4,1> Rotation2DVariable::CalculateDenseJacobianMatrix()
```

AST · строки 53–61

```
55 Объявляет — const T dSindAngle = cos(m_rotation.angle());
56 Объявляет — const T dCosdAngle = -sin(m_rotation.angle());
60 Возвращает Eigen::Matrix<T, 4, 1>(dCosdAngle, dSindAngle, -dSindAngle, dCosdAngle)
```

<a id="sym-499368"></a>

## Rotation2DVariable::CalculateLocalJacobianMatrix

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Rotation2DVariable.h, строка 64 · function

```
SparseMatrixConstPtr<T> Rotation2DVariable::CalculateLocalJacobianMatrix()
```

AST · строки 64–81

```
66 Если (this->ConstantIndices().size() > 0)
68   Вызывает CARBON_CRITICAL("Rotation2DVariable does not support partial contant indices")
72 Объявляет — const int Rows = this->OutputDimension();
73 Объявляет — const int Cols = this->UpdateDimension();
74 Вызывает CARBON_ASSERT(Rows == 4, "invalid jacobian row size")
75 Вызывает CARBON_ASSERT(Cols == 1, "invalid jacobian column size")
77 Объявляет — Eigen::Matrix<T, 4, 1> denseJacobianMatrix = CalculateDenseJacobianMatrix();
78 Объявляет — SparseMatrixPtr<T> jacobianMatrix = std::make_shared<SparseMatrix<T>>(Rows, Cols);
79 Записывает в *jacobianMatrix значение denseJacobianMatrix.sparseView()
80 Возвращает jacobianMatrix
```

<a id="sym-499369"></a>

## Rotation2DVariable::ProjectToManifold

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Rotation2DVariable.h, строка 83 · function

```
void Rotation2DVariable::ProjectToManifold(Vector<T> & value)
```

AST · строки 83–90

```
86 Вызывает CARBON_PRECONDITION(value.size() == 4, "size of value needs to match the output dimension")
87 Объявляет — Eigen::Matrix2<T> rot = Eigen::Map<const Eigen::Matrix2<T>>(value.data());
88 Вызывает m_rotation.fromRotationMatrix(ProjectToClosestRotationMatrix<T, 2>(rot))
89 Записывает в Eigen::Map<Eigen::Matrix<T, 2, 2>>(value.data()) значение m_rotation.toRotationMatrix()
```

<a id="sym-499370"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/RotationManifold.h, строка 7 · prototype

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

[Разбор связанной реализации](symbols-0500.md#sym-499958)

<a id="sym-499371"></a>

## SnapConfig::ReadJson

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/SnapConfig.h, строка 26 · prototype

```
bool SnapConfig::ReadJson(const JsonElement & element)
```

Комментарий исходника

```
! read the snap config from a json element and return true if successful, false otherwise
```

<a id="sym-499372"></a>

## SnapConfig::Apply

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/SnapConfig.h, строка 32 · prototype

```
void SnapConfig::Apply(const Eigen::Matrix<T,3,-1> & sourceVertices,Eigen::Matrix<T,3,-1> & targetVertices) const
```

[Разбор связанной реализации](symbols-0500.md#sym-499965)

Комментарий исходника

```
Apply the snap config to 'snap' the target vertices to the same positions as the source vertices
@pre indices in the SnapConfig must be in range for the source and target vertices
```

<a id="sym-499373"></a>

## SnapConfig::IsValid

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/SnapConfig.h, строка 35 · prototype

```
bool SnapConfig::IsValid(const Eigen::Matrix<T,3,-1> & sourceVertices,const Eigen::Matrix<T,3,-1> & targetVertices) const
```

[Разбор связанной реализации](symbols-0500.md#sym-499964)

Комментарий исходника

```
! is the SnapConfig valid to apply for the supplied source and target vertices ie source and target vertex indices in range
```

<a id="sym-499374"></a>

## SnapConfig::WriteJson

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/SnapConfig.h, строка 38 · prototype

```
void SnapConfig::WriteJson(JsonElement & json) const
```

[Разбор связанной реализации](symbols-0500.md#sym-499966)

Комментарий исходника

```
! Write the SnapConfig to Json
```

<a id="sym-499375"></a>

## ToBinaryFile

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/SnapConfig.h, строка 43 · function

```
bool ToBinaryFile(FILE * pFile,const SnapConfig<T> & snapConfig)
```

AST · строки 43–51

```
45 Объявляет — bool success = true;
46 Обновляет success операцией &= с io::ToBinaryFile(pFile, snapConfig.version)
47 Обновляет success операцией &= с io::ToBinaryFile(pFile, snapConfig.sourceMesh)
48 Обновляет success операцией &= с io::ToBinaryFile(pFile, snapConfig.sourceVertexIndices)
49 Обновляет success операцией &= с io::ToBinaryFile(pFile, snapConfig.targetVertexIndices)
50 Возвращает success
```

<a id="sym-499376"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/SnapConfig.h, строка 54 · function

```
bool FromBinaryFile(FILE * pFile,SnapConfig<T> & snapConfig)
```

AST · строки 54–70

```
56 Объявляет — bool success = true;
57 Объявляет — int32_t version;
58 Обновляет success операцией &= с io::FromBinaryFile(pFile, version)
59 Если (success && version == 1)
61   Обновляет success операцией &= с io::FromBinaryFile(pFile, snapConfig.sourceMesh)
62   Обновляет success операцией &= с io::FromBinaryFile(pFile, snapConfig.sourceVertexIndices)
63   Обновляет success операцией &= с io::FromBinaryFile(pFile, snapConfig.targetVertexIndices)
65 Иначе
67   Записывает в success значение false
69 Возвращает success
```

<a id="sym-499377"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/SnapConfig.h, строка 73 · function

```
bool FromBinaryFile(trio::BoundedIOStream * stream,SnapConfig<T> & snapConfig)
```

AST · строки 73–97

```
75 Если (!stream)
77   Возвращает false
80 Объявляет — bool success = true;
81 Объявляет — int32_t version;
83 Обновляет success операцией &= с io::FromBinaryFile(stream, version)
85 Если (success && version == 1)
87   Обновляет success операцией &= с io::FromBinaryFile(stream, snapConfig.sourceMesh)
88   Обновляет success операцией &= с io::FromBinaryFile(stream, snapConfig.sourceVertexIndices)
89   Обновляет success операцией &= с io::FromBinaryFile(stream, snapConfig.targetVertexIndices)
91 Иначе
93   Записывает в success значение false
96 Возвращает success
```

<a id="sym-499378"></a>

## SubdivisionMesh::Create

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/SubdivisionMesh.h, строка 20 · prototype

```
void SubdivisionMesh::Create(const Mesh<T> & subdivisionTopology,const std::vector<std::tuple<int,int,T>> & stencilWeights)
```

Реализация для этой записи пока не установлена.

<a id="sym-499379"></a>

## SubdivisionMesh::SetBaseMesh

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/SubdivisionMesh.h, строка 22 · prototype

```
void SubdivisionMesh::SetBaseMesh(const Mesh<T> & mesh)
```

[Разбор связанной реализации](symbols-0500.md#sym-499968)

<a id="sym-499380"></a>

## SubdivisionMesh::SetBaseVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/SubdivisionMesh.h, строка 23 · prototype

```
void SubdivisionMesh::SetBaseVertices(const Eigen::Matrix<T,3,-1> & vertices)
```

[Разбор связанной реализации](symbols-0500.md#sym-499969)

<a id="sym-499381"></a>

## SubdivisionMesh::EvaluateMesh

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/SubdivisionMesh.h, строка 25 · prototype

```
Mesh<T> SubdivisionMesh::EvaluateMesh(Eigen::VectorX<T> vertexDisplacements=Eigen::VectorX<T> ()) const
```

[Разбор связанной реализации](symbols-0500.md#sym-499970)

<a id="sym-499382"></a>

## SubdivisionMesh::EvaluateWeights

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/SubdivisionMesh.h, строка 27 · prototype

```
Eigen::VectorX<T> SubdivisionMesh::EvaluateWeights(const Eigen::VectorX<T> & baseWeights) const
```

[Разбор связанной реализации](symbols-0500.md#sym-499971)

<a id="sym-499383"></a>

## SubdivisionMesh::NumVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/SubdivisionMesh.h, строка 29 · function

```
int SubdivisionMesh::NumVertices() const
```

Возвращает результат m_subdivisionMesh.NumVertices без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает m_subdivisionMesh.NumVertices()
```

<a id="sym-499384"></a>

## SubdivisionMesh::GetSubdivisionMesh

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/SubdivisionMesh.h, строка 31 · function

```
const Mesh<T> & SubdivisionMesh::GetSubdivisionMesh() const
```

Границы Ctags · строки 31–31

```
31 Возвращает m_subdivisionMesh
```

<a id="sym-499385"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/TetConstraints.h, строка 13 · prototype

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

[Одноимённые определения макроса](macros.md#macro-159)

Определения для побайтово совпадающих копий заголовка · [копия 1](symbols-0488.md#sym-487217)

<a id="sym-499386"></a>

## TetConstraints::TetConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/TetConstraints.h, строка 31 · prototype

```
TetConstraints::TetConstraints()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-499387"></a>

## TetConstraints::TetConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/TetConstraints.h, строка 32 · prototype

```
TetConstraints::TetConstraints(const TetConstraints & o)
```

Явное объявление · строки 32–32

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-499388"></a>

## TetConstraints::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/TetConstraints.h, строка 33 · prototype

```
TetConstraints & TetConstraints::operator =(const TetConstraints & o)
```

Явное объявление · строки 33–33

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-499389"></a>

## TetConstraints::SetTopology

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/TetConstraints.h, строка 36 · function

```
void TetConstraints::SetTopology(const Eigen::Matrix<int,4,-1> & tets)
```

Выполняет присваивание m_tets из tets. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 36–36

```
36 Записывает в m_tets значение tets
```

<a id="sym-499390"></a>

## TetConstraints::SetRestPose

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/TetConstraints.h, строка 39 · prototype

```
void TetConstraints::SetRestPose(const Eigen::Matrix<T,3,-1> & vertices,bool allowInvertedTets=false)
```

[Разбор связанной реализации](symbols-0500.md#sym-499973)

Комментарий исходника

```
! Set the rest pose of the tetrahedral mesh.
```

<a id="sym-499391"></a>

## TetConstraints::SetTetsMask

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/TetConstraints.h, строка 47 · prototype

```
void TetConstraints::SetTetsMask(const Eigen::Vector<int,-1> & mask)
```

[Разбор связанной реализации](symbols-0500.md#sym-499974)

Комментарий исходника

```
! Set mask for the tets.
it is different from fixing vertices in a MatrixVariable as
boundary primitives would still be evaluated.

(mask > 0) -> the tet is not optimized
(mask <= 0) -> the tet is optimized
```

<a id="sym-499392"></a>

## TetConstraints::ClearTetsMask

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/TetConstraints.h, строка 50 · function

```
void TetConstraints::ClearTetsMask()
```

AST · строки 50–53

```
52 Записывает в m_mask значение Eigen::Vector<int, -1>(0)
```

<a id="sym-499393"></a>

## TetConstraints::NumTets

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/TetConstraints.h, строка 56 · function

```
int TetConstraints::NumTets() const
```

AST · строки 56–56

```
56 Возвращает int(m_tets.cols())
```

<a id="sym-499394"></a>

## TetConstraints::InvRestFrame

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/TetConstraints.h, строка 58 · function

```
const std::vector<Eigen::Matrix<T,3,3>> & TetConstraints::InvRestFrame() const
```

Границы Ctags · строки 58–58

```
58 Возвращает m_invRestFrame
```

<a id="sym-499395"></a>

## TetConstraints::SqrtRestVolume

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/TetConstraints.h, строка 59 · function

```
const std::vector<T> & TetConstraints::SqrtRestVolume() const
```

Границы Ctags · строки 59–59

```
59 Возвращает m_sqrtRestVolume
```

<a id="sym-499396"></a>

## TetConstraints::EvaluateStrain

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/TetConstraints.h, строка 67 · prototype

```
DiffData<T> TetConstraints::EvaluateStrain(const DiffDataMatrix<T,3,-1> & vertices,const T strainWeight,ElasticityModel elModel=Corotated) const
```

[Разбор связанной реализации](symbols-0500.md#sym-499981)

Комментарий исходника

```
Tetrahedral strain hyperelasticity.
Evaluates residual function r(x) and its Jacobian, e.g.
- corotated: r(x) = F(x) - R(F(x))
- Neo Hookean: r(x) = sqrt(trace(F^T * F)) - sqrt(3)
```

<a id="sym-499397"></a>

## TetConstraints::SetupStrain

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/TetConstraints.h, строка 71 · prototype

```
void TetConstraints::SetupStrain(const Eigen::Matrix<T,3,-1> & vertices,const T strainWeight,VertexConstraintsExt<T,9,4> & vertexConstraints) const
```

[Разбор связанной реализации](symbols-0500.md#sym-499976)

Комментарий исходника

```
! Setup strain constraints in @p vertexConstraints.
It is not compatible with pre-stretch
```

<a id="sym-499398"></a>

## TetConstraints::EvaluateStrainLinearProjective

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/TetConstraints.h, строка 79 · prototype

```
DiffData<T> TetConstraints::EvaluateStrainLinearProjective(const DiffDataMatrix<T,3,-1> & vertices,const T strainWeight,ElasticityModel elModel=Corotated,T minRange=T (1),T maxRange=T (1)) const
```

[Разбор связанной реализации](symbols-0500.md#sym-499977)

Комментарий исходника

```
Tetrahedral strain hyperelasticity.
Evaluates residual function r(x) and its Jacobian, e.g.
- linear elasticity: r(x) = F(x) - I
- corotated: r(x) = F(x) - R (where R is fixed to the rotation closest to F).
```

<a id="sym-499399"></a>

## TetConstraints::EvaluateVolumeLoss

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/TetConstraints.h, строка 90 · prototype

```
DiffData<T> TetConstraints::EvaluateVolumeLoss(const DiffDataMatrix<T,3,-1> & vertices,T volumeWeight) const
```

[Разбор связанной реализации](symbols-0500.md#sym-499978)

Комментарий исходника

```
Tetrahedral volume loss.
Evaluates residual function r(x) and its Jacobian, e.g. r(x) = det(F(x)) - 1
```

<a id="sym-499400"></a>

## TetConstraints::EvaluateVolumeLossProjective

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/TetConstraints.h, строка 98 · prototype

```
DiffData<T> TetConstraints::EvaluateVolumeLossProjective(const DiffDataMatrix<T,3,-1> & vertices,T volumeWeight,T minRange=T (1),T maxRange=T (1)) const
```

[Разбор связанной реализации](symbols-0500.md#sym-499979)

Комментарий исходника

```
Tetrahedral volume loss.
Evaluates residual function r(x) and its Jacobian, e.g. r(x) = F(x) - F' (where F' is fixed to the volume preserving deformation closest to F)
```

<a id="sym-499401"></a>

## TetConstraints::EvaluateDeformationGradient

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/TetConstraints.h, строка 105 · prototype

```
DiffDataMatrix<T,9,-1> TetConstraints::EvaluateDeformationGradient(const DiffDataMatrix<T,3,-1> & vertices,bool volumeWeighted=true,const std::vector<T> & perTetWeight=std::vector<T> ()) const
```

[Разбор связанной реализации](symbols-0500.md#sym-499980)

Комментарий исходника

```
! @returns F(x)
```

<a id="sym-499402"></a>

## TetConstraints::EvaluateStrainActivation

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/TetConstraints.h, строка 114 · prototype

```
DiffData<T> TetConstraints::EvaluateStrainActivation(const DiffDataMatrix<T,3,-1> & vertices,const Eigen::Matrix<T,9,-1> & activations,const T strainWeight) const
```

[Разбор связанной реализации](symbols-0500.md#sym-499983)

Комментарий исходника

```
Tetrahedral strain hyperelasticity evaluated in terms of activation.
Evaluates residual function r(x) and its Jacobian, e.g.
- r(x) = F(x) - R(x) * A
```

<a id="sym-499403"></a>

## TetConstraints::EvaluateDeformationGradientLossProjective

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/TetConstraints.h, строка 123 · prototype

```
DiffDataMatrix<T,9,-1> TetConstraints::EvaluateDeformationGradientLossProjective(const DiffDataMatrix<T,3,-1> & vertices,const Eigen::Matrix<T,9,-1> & targetGradients,bool volumeWeighted) const
```

[Разбор связанной реализации](symbols-0500.md#sym-499984)

Комментарий исходника

```
Evaluate residual and Jacobian between deformation gradient
and desired gradient value.
```

<a id="sym-499404"></a>

## TetConstraints::EvaluateGravityPotential

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/TetConstraints.h, строка 135 · prototype

```
DiffData<T> TetConstraints::EvaluateGravityPotential(const DiffDataMatrix<T,3,-1> & vertices,const T acceleration,const T density,const int hAxis=1) const
```

[Разбор связанной реализации](symbols-0500.md#sym-499985)

Комментарий исходника

```
Evaluate gravity potential per-vertex
R(x) = mass * acceleration * location[hAxis]

The constraint is undefined for points below the zero plane.
In the current implementation, points under the zero plane are given zero potential
```

<a id="sym-499405"></a>

## TetConstraints::EvaluateCauchyGreenStrainTensor

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/TetConstraints.h, строка 149 · prototype

```
Eigen::VectorX<T> TetConstraints::EvaluateCauchyGreenStrainTensor(const DiffDataMatrix<T,3,-1> & vertices) const
```

[Разбор связанной реализации](symbols-0500.md#sym-499986)

Комментарий исходника

```
Evaluates the Cauchy-Green tensor, e.g.
r(x) = 0.5 * (F^T * F - I)

It is useful for color coding the strain over a mesh.

The current implementation does not provide the Jacobian.
```

<a id="sym-499406"></a>

## TetConstraints::EvaluateStrainCorotated

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/TetConstraints.h, строка 159 · prototype

```
DiffData<T> TetConstraints::EvaluateStrainCorotated(const DiffDataMatrix<T,3,-1> & vertices,const T strainWeight) const
```

[Разбор связанной реализации](symbols-0500.md#sym-499975)

Комментарий исходника

```
Tetrahedral strain hyperelasticity.
Evaluates residual function r(x) and its Jacobian, e.g.
- corotated: r(x) = F(x) - R(F(x))
```

<a id="sym-499407"></a>

## TetConstraints::EvaluateStrainNH

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/TetConstraints.h, строка 166 · prototype

```
DiffData<T> TetConstraints::EvaluateStrainNH(const DiffDataMatrix<T,3,-1> & vertices,const T strainWeight) const
```

[Разбор связанной реализации](symbols-0500.md#sym-499982)

Комментарий исходника

```
Tetrahedral strain hyperelasticity.
Evaluates residual function r(x) and its Jacobian, e.g.
- Neo Hookean: r(x) = sqrt(trace(F^T * F)) - sqrt(3)
```

<a id="sym-499408"></a>

## TetConstraints::EvaluateDeformationGradient

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/TetConstraints.h, строка 173 · prototype

```
Eigen::Matrix<T,3,3> TetConstraints::EvaluateDeformationGradient(const DiffDataMatrix<T,3,-1> & vertices,const int * v,const int t) const
```

[Разбор связанной реализации](symbols-0500.md#sym-499987)

Комментарий исходника

```
Evaluate elastic deformation gradient for one tet.
F_elastic = F_geometry * F_rest^-1
The elastic deformation gradient is employed in the elastic strain evaluation
```

<a id="sym-499409"></a>

## TetMesh::TetMesh

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/TetMesh.h, строка 20 · prototype

```
TetMesh::TetMesh()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-499410"></a>

## TetMesh::TetMesh

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/TetMesh.h, строка 21 · prototype

```
TetMesh::TetMesh(const TetMesh & o)
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-499411"></a>

## TetMesh::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/TetMesh.h, строка 22 · prototype

```
TetMesh & TetMesh::operator =(const TetMesh & o)
```

Явное объявление · строки 22–22

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-499412"></a>

## TetMesh::NumVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/TetMesh.h, строка 24 · function

```
int TetMesh::NumVertices() const
```

AST · строки 24–24

```
24 Возвращает int(m_vertices.cols())
```

<a id="sym-499413"></a>

## TetMesh::NumTets

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/TetMesh.h, строка 25 · function

```
int TetMesh::NumTets() const
```

AST · строки 25–25

```
25 Возвращает int(m_tets.cols())
```

<a id="sym-499414"></a>

## TetMesh::Vertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/TetMesh.h, строка 27 · function

```
const Eigen::Matrix<T,3,-1> & TetMesh::Vertices() const
```

Границы Ctags · строки 27–27

```
27 Возвращает m_vertices
```

<a id="sym-499415"></a>

## TetMesh::SetVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/TetMesh.h, строка 28 · function

```
void TetMesh::SetVertices(const Eigen::Matrix<T,3,-1> & vertices)
```

Выполняет присваивание m_vertices из vertices. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 28–28

```
28 Записывает в m_vertices значение vertices
```

<a id="sym-499416"></a>

## TetMesh::Tets

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/TetMesh.h, строка 30 · function

```
const Eigen::Matrix<int,4,-1> & TetMesh::Tets() const
```

Границы Ctags · строки 30–30

```
30 Возвращает m_tets
```

<a id="sym-499417"></a>

## TetMesh::SetTets

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/TetMesh.h, строка 31 · function

```
void TetMesh::SetTets(const Eigen::Matrix<int,4,-1> & tets)
```

Выполняет присваивание m_tets из tets. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 31–31

```
31 Записывает в m_tets значение tets
```

<a id="sym-499418"></a>

## TetMesh::LoadFromNPY

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/TetMesh.h, строка 34 · prototype

```
void TetMesh::LoadFromNPY(std::string vertices_fname,std::string tets_fname)
```

Комментарий исходника

```
! Loads m_vertices and m_tets from NPY files
```

<a id="sym-499419"></a>

## TetMesh::SaveToNPY

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/TetMesh.h, строка 37 · prototype

```
void TetMesh::SaveToNPY(std::string vertices_fname,std::string tets_fname) const
```

[Разбор связанной реализации](symbols-0500.md#sym-499989)

Комментарий исходника

```
! Saves m_vertices and m_tets to NPY files
```

<a id="sym-499420"></a>

## TetMesh::BoundingBox

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/TetMesh.h, строка 39 · prototype

```
void TetMesh::BoundingBox(Eigen::Vector3<T> & bbmin,Eigen::Vector3<T> & bbmax) const
```

[Разбор связанной реализации](symbols-0500.md#sym-499990)

<a id="sym-499421"></a>

## TetMesh::CropByPlane

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/TetMesh.h, строка 42 · prototype

```
void TetMesh::CropByPlane(std::vector<bool> & tetMask,const Eigen::Vector<T,3> & normal,T offset) const
```

[Разбор связанной реализации](symbols-0500.md#sym-499991)

Комментарий исходника

```
! Sets to false the tetMask tets which have at least one vertex below a plane specified by normal and offset
```

<a id="sym-499422"></a>

## TetMesh::FullVisualizationMesh

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/TetMesh.h, строка 45 · prototype

```
void TetMesh::FullVisualizationMesh(Eigen::Matrix<T,3,-1> & visVertices,Eigen::Matrix<int,3,-1> & visTriangles) const
```

[Разбор связанной реализации](symbols-0500.md#sym-499992)

Комментарий исходника

```
! Sets a full visualization mesh: 12 triangles per tetrahedron
```

<a id="sym-499423"></a>

## TetMesh::BoundaryMesh

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/TetMesh.h, строка 48 · prototype

```
void TetMesh::BoundaryMesh(Eigen::Matrix<T,3,-1> & visVertices,Eigen::Matrix<int,3,-1> & visTriangles,std::vector<bool> * tetPresent=nullptr) const
```

[Разбор связанной реализации](symbols-0500.md#sym-499996)

Комментарий исходника

```
! Sets a boundary visualization mesh: one triangle per boundary face. tetPresent can flag tets to be ignored.
```

<a id="sym-499424"></a>

## TetMesh::BoundaryMesh

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/TetMesh.h, строка 51 · prototype

```
void TetMesh::BoundaryMesh(Eigen::Matrix<int,3,-1> & visTriangles,std::vector<bool> * tetPresent=nullptr) const
```

[Разбор связанной реализации](symbols-0500.md#sym-499998)

Комментарий исходника

```
! Sets the boundary visualization mesh: one triangle per boundary face. tetPresent can flag tets to be ignored. Vertex indices are the same as for tets.
```

<a id="sym-499425"></a>

## TetMesh::BoundaryTets

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/TetMesh.h, строка 54 · prototype

```
std::vector<int> TetMesh::BoundaryTets() const
```

[Разбор связанной реализации](symbols-0500.md#sym-499994)

Комментарий исходника

```
! @return all boundary tets
```

<a id="sym-499426"></a>

## TetMesh::TetVolumeStatistics

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/TetMesh.h, строка 56 · prototype

```
void TetMesh::TetVolumeStatistics(T & minVol,T & avgVol,T & maxVol,bool absValue=false) const
```

[Разбор связанной реализации](symbols-0501.md#sym-500001)

<a id="sym-499427"></a>

## TetMesh::TetVolumes

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/TetMesh.h, строка 58 · prototype

```
Eigen::VectorX<T> TetMesh::TetVolumes() const
```

[Разбор связанной реализации](symbols-0500.md#sym-500000)

<a id="sym-499428"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Triangle.h, строка 11 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 11–37

```
20 Объявляет — const Eigen::Vector3<T>& e12 = v2 - v1;
21 Объявляет — const Eigen::Vector3<T>& e23 = v3 - v2;
22 Объявляет — const Eigen::Vector3<T>& e31 = v1 - v3;
23 Объявляет — const T l12 = e12.norm();
24 Объявляет — const T l23 = e23.norm();
25 Объявляет — const T l31 = e31.norm();
26 Объявляет — const T area2 = e12.cross(e23).norm();
27 Если (area2 > 0)
29   Объявляет — const T minL = std::min<T>(l12, std::min<T>(l23, l31));
30   Объявляет — const T diameter = (l12 * l23 * l31) / area2;
31   Возвращает diameter / minL
33 Иначе
35   Возвращает std::numeric_limits<T>::max()
```

<a id="sym-499429"></a>

## ClosestPtPointTriangle

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/Triangle.h, строка 44 · function

```
Eigen::Vector3<T> ClosestPtPointTriangle(Eigen::Vector3<T> p,Eigen::Vector3<T> a,Eigen::Vector3<T> b,Eigen::Vector3<T> c)
```

AST · строки 44–97

```
46 Объявляет — Eigen::Vector3<T> ab = b - a;
47 Объявляет — Eigen::Vector3<T> ac = c - a;
48 Объявляет — Eigen::Vector3<T> bc = c - b;
51 Объявляет — const T snom = (p - a).dot(ab);
52 Объявляет — const T sdenom = -(p - b).dot(ab);
55 Объявляет — const T tnom = (p - a).dot(ac);
56 Объявляет — const T tdenom = -(p - c).dot(ac);
57 Если ((snom <= 0) && (tnom <= 0))
57   Возвращает Eigen::Vector3<T>(1, 0, 0)
60 Объявляет — const T unom = (p - b).dot(bc);
61 Объявляет — const T udenom = -(p - c).dot(bc);
62 Если ((sdenom <= 0) && (unom <= 0))
62   Возвращает Eigen::Vector3<T>(0, 1, 0)
63 Если ((tdenom <= 0) && (udenom <= 0))
63   Возвращает Eigen::Vector3<T>(0, 0, 1)
65 Объявляет — const Eigen::Vector3<T> n = ab.cross(ac);
66 Объявляет — const T vc = n.dot((a - p).cross(b - p));
69 Если ((vc <= 0) && (snom >= 0) && (sdenom >= 0))
71   Объявляет — const T v = snom / (snom + sdenom);
72   Возвращает Eigen::Vector3<T>(T(1) - v, v, 0)
75 Объявляет — const T va = n.dot((b - p).cross(c - p));
78 Если ((va <= 0) && (unom >= 0) && (udenom >= 0))
80   Объявляет — const T w = unom / (unom + udenom);
81   Возвращает Eigen::Vector3<T>(0, T(1) - w, w)
84 Объявляет — const T vb = n.dot((c - p).cross(a - p));
87 Если ((vb <= 0) && (tnom >= 0) && (tdenom >= 0))
89   Объявляет — const T w = tnom / (tnom + tdenom);
90   Возвращает Eigen::Vector3<T>(T(1) - w, 0, w)
93 Объявляет — const T u = va / (va + vb + vc);
94 Объявляет — const T v = vb / (va + vb + vc);
95 Объявляет — const T w = 1.0f - u - v;
96 Возвращает Eigen::Vector3<T>(u, v, w)
```

<a id="sym-499430"></a>

## TriangleBending::TriangleBending

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/TriangleBending.h, строка 36 · prototype

```
TriangleBending::TriangleBending()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-499431"></a>

## TriangleBending::TriangleBending

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/TriangleBending.h, строка 37 · prototype

```
TriangleBending::TriangleBending(const TriangleBending & o)
```

Явное объявление · строки 37–37

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-499432"></a>

## TriangleBending::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/TriangleBending.h, строка 38 · prototype

```
TriangleBending & TriangleBending::operator =(const TriangleBending & o)
```

Явное объявление · строки 38–38

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-499433"></a>

## TriangleBending::SetTopology

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/TriangleBending.h, строка 43 · prototype

```
void TriangleBending::SetTopology(const Eigen::Matrix<int,3,-1> & triangles)
```

Комментарий исходника

```
Sets the triangles/topology for which to calculate the bending terms.
```

<a id="sym-499434"></a>

## TriangleBending::NumBendingTerms

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/TriangleBending.h, строка 47 · function

```
int TriangleBending::NumBendingTerms() const
```

AST · строки 47–47

```
47 Возвращает int(m_trianglePairs.cols())
```

<a id="sym-499435"></a>

## TriangleBending::SetRestPose

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/TriangleBending.h, строка 53 · prototype

```
void TriangleBending::SetRestPose(const Eigen::Matrix<T,3,-1> & vertices)
```

[Разбор связанной реализации](symbols-0501.md#sym-500003)

Комментарий исходника

```
Initializes the rest position for the bending constraints. Sets up the base data for both Quadratic and Dihedral
bending constraints.
```

<a id="sym-499436"></a>

## TriangleBending::EvaluateQuadratic

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/TriangleBending.h, строка 70 · prototype

```
DiffData<T> TriangleBending::EvaluateQuadratic(const DiffDataMatrix<T,3,-1> & vertices,const T bendingWeight) const
```

[Разбор связанной реализации](symbols-0501.md#sym-500004)

Комментарий исходника

```
Quadratic bending energy (energy = ||K x||_2^2) as described in
Bergou et al, "A Quadratic Bending Model for Inextensible Surfaces", see Implementation Details
as well as  Wardetzky et al, "Discrete Quadratic Curvature Energies", where Equation (7) is equivalent to the cotan formulation.
The latter shows the relationship to the Dihedral error.

The main issue of the quadratic bending model is that it is only accurate for inextensible surface i.e. surfaces that cannot
strain which is why the model is not scale invariant for different rest and deformed scales.
Also the model cannot differentiate between convex and concave curvature.
The advantage of the implementation is that the Jacobian is constant, though the Jacobian is also not fully
correct as it does not take the normalization of the target vector into account. (see implementation for details)

@param vertices       The current deformed vertex configuration.
@param bendingWeight  A global weighting factor: energy = bendingWeight ||K x||_2^2
```

<a id="sym-499437"></a>

## TriangleBending::EvaluateDihedral

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/TriangleBending.h, строка 82 · prototype

```
DiffData<T> TriangleBending::EvaluateDihedral(const DiffDataMatrix<T,3,-1> & vertices,const T bendingWeight) const
```

[Разбор связанной реализации](symbols-0501.md#sym-500005)

Комментарий исходника

```
Dihedral bending energy (energy = (theta - theta_rest)^2 Le^2/Ae) as described in
Fröhlich and Botsch, "Example-Driven Deformations Based on Discrete Shells" and
Grinspun et al, "Discrete Shells", in each case Equation (2).
The advantage over the quadratic model is that it optimizes the dihedral angle of neighbouring triangles directly
and it is not influenced by any other in-plane deformation of the triangles. However, the cost is that

@param vertices       The current deformed vertex configuration.
@param bendingWeight  A global weighting factor.
```

<a id="sym-499438"></a>

## TriangleBending::EvaluateAngles

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/TriangleBending.h, строка 85 · prototype

```
Eigen::VectorX<T> TriangleBending::EvaluateAngles(const Eigen::Matrix<T,3,-1> & vertices) const
```

[Разбор связанной реализации](symbols-0501.md#sym-500006)

Комментарий исходника

```
! Calculates the dihedral angle for all neighbouring triangle pairs. Output size is NumBendingTerms().
```

<a id="sym-499439"></a>

## TriangleBending::RestBendingEnergy

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/TriangleBending.h, строка 88 · function

```
const Eigen::VectorX<T> & TriangleBending::RestBendingEnergy() const
```

Границы Ctags · строки 88–88

```
88 Возвращает m_restBendingEnergy
```

<a id="sym-499440"></a>

## TriangleBending::RestEdgeAreaSqrt

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/TriangleBending.h, строка 90 · function

```
const Eigen::VectorX<T> & TriangleBending::RestEdgeAreaSqrt() const
```

Границы Ctags · строки 90–90

```
90 Возвращает m_restEdgeAreaSqrt
```

<a id="sym-499441"></a>

## TriangleBending::RestAngle

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/TriangleBending.h, строка 91 · function

```
const Eigen::VectorX<T> & TriangleBending::RestAngle() const
```

Границы Ctags · строки 91–91

```
91 Возвращает m_restAngle
```

<a id="sym-499442"></a>

## TriangleBending::RestEdgeLength

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/TriangleBending.h, строка 92 · function

```
const Eigen::VectorX<T> & TriangleBending::RestEdgeLength() const
```

Границы Ctags · строки 92–92

```
92 Возвращает m_restEdgeLength
```

<a id="sym-499443"></a>

## TriangleBending::TrianglePairs

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/TriangleBending.h, строка 94 · function

```
const Eigen::Matrix<int,4,-1> TriangleBending::TrianglePairs() const
```

AST · строки 94–94

```
94 Возвращает m_trianglePairs
```

<a id="sym-499444"></a>

## TriangleBending::EvaluateQuadraticPerVertex

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/TriangleBending.h, строка 97 · prototype

```
Eigen::VectorX<T> TriangleBending::EvaluateQuadraticPerVertex(const DiffDataMatrix<T,3,-1> & vertices) const
```

[Разбор связанной реализации](symbols-0501.md#sym-500007)

Комментарий исходника

```
! Evaluate the quadratic bending per edgepair, and then assign for each vertex the maximum bending value
```

<a id="sym-499445"></a>

## TriangleBending::EvaluateDihedralPerVertex

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/TriangleBending.h, строка 100 · prototype

```
Eigen::VectorX<T> TriangleBending::EvaluateDihedralPerVertex(const DiffDataMatrix<T,3,-1> & vertices) const
```

[Разбор связанной реализации](symbols-0501.md#sym-500008)

Комментарий исходника

```
! Evaluate the diahedral bending per edgepair, and then assign for each vertex the maximum bending value
```

<a id="sym-499446"></a>

## TriangleDeformationGradient::TriangleDeformationGradient

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/TriangleDeformationGradient.h, строка 32 · prototype

```
TriangleDeformationGradient::TriangleDeformationGradient()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-499447"></a>

## TriangleDeformationGradient::TriangleDeformationGradient

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/TriangleDeformationGradient.h, строка 33 · prototype

```
TriangleDeformationGradient::TriangleDeformationGradient(const TriangleDeformationGradient & o)
```

Явное объявление · строки 33–33

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-499448"></a>

## TriangleDeformationGradient::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/TriangleDeformationGradient.h, строка 34 · prototype

```
TriangleDeformationGradient & TriangleDeformationGradient::operator =(const TriangleDeformationGradient & o)
```

Явное объявление · строки 34–34

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-499449"></a>

## TriangleDeformationGradient::SetTopology

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/TriangleDeformationGradient.h, строка 37 · prototype

```
void TriangleDeformationGradient::SetTopology(const Eigen::Matrix<int,3,-1> & triangles)
```

Комментарий исходника

```
! Set the mesh topology
```

<a id="sym-499450"></a>

## TriangleDeformationGradient::SetRestPose

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/TriangleDeformationGradient.h, строка 40 · prototype

```
void TriangleDeformationGradient::SetRestPose(const Eigen::Matrix<T,3,-1> & vertices)
```

[Разбор связанной реализации](symbols-0501.md#sym-500010)

Комментарий исходника

```
! Set the rest pose
```

<a id="sym-499451"></a>

## TriangleDeformationGradient::NumTriangles

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/TriangleDeformationGradient.h, строка 43 · function

```
int TriangleDeformationGradient::NumTriangles() const
```

AST · строки 43–43

```
43 Возвращает int(m_triangles.cols())
```

<a id="sym-499452"></a>

## TriangleDeformationGradient::DeformationGradient3D

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/TriangleDeformationGradient.h, строка 48 · prototype

```
Eigen::Matrix<T,9,-1> TriangleDeformationGradient::DeformationGradient3D(const Eigen::Matrix<T,3,-1> & vertices) const
```

[Разбор связанной реализации](symbols-0501.md#sym-500011)

Комментарий исходника

```
Calculate the 3D deformation gradient from the rest pose (@see SetRestPose()) to @p vertices
```

<a id="sym-499453"></a>

## TriangleDeformationGradient::DeformationGradient3D

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/TriangleDeformationGradient.h, строка 56 · prototype

```
DiffDataMatrix<T,9,-1> TriangleDeformationGradient::DeformationGradient3D(const DiffDataMatrix<T,3,-1> & vertices) const
```

[Разбор связанной реализации](symbols-0501.md#sym-500012)

Комментарий исходника

```
Calculate the 3D deformation gradient from the rest pose (@see SetRestPose()) to @p vertices.
As described in "Deformation Transfer for Detail-Preserving Surface Editing", by Botsch et al
the Gradient Matrix G does not need the normal, but instead is set to be zero. The Jacobian
output accordingly does not need the normal.
```

<a id="sym-499454"></a>

## TriangleStrain::TriangleStrain

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/TriangleStrain.h, строка 38 · prototype

```
TriangleStrain::TriangleStrain()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-499455"></a>

## TriangleStrain::TriangleStrain

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/TriangleStrain.h, строка 39 · prototype

```
TriangleStrain::TriangleStrain(const TriangleStrain & o)
```

Явное объявление · строки 39–39

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-499456"></a>

## TriangleStrain::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/TriangleStrain.h, строка 40 · prototype

```
TriangleStrain & TriangleStrain::operator =(const TriangleStrain & o)
```

Явное объявление · строки 40–40

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-499457"></a>

## TriangleStrain::SetTopology

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/TriangleStrain.h, строка 42 · prototype

```
void TriangleStrain::SetTopology(const Eigen::Matrix<int,3,-1> & triangles)
```

Реализация для этой записи пока не установлена.

<a id="sym-499458"></a>

## TriangleStrain::SetRestPose

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/TriangleStrain.h, строка 44 · prototype

```
void TriangleStrain::SetRestPose(const Eigen::Matrix<T,3,-1> & vertices,bool areaWeighs=false)
```

[Разбор связанной реализации](symbols-0501.md#sym-500014)

<a id="sym-499459"></a>

## TriangleStrain::SqrtRestArea

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/TriangleStrain.h, строка 46 · function

```
const std::vector<T> & TriangleStrain::SqrtRestArea() const
```

Границы Ctags · строки 46–53

```
48 Если (m_sqrtRestArea.size() != m_invRestFrame2D.size())
50   Вызывает CARBON_CRITICAL("Square root areas are available only if the rest pose is set with the flag areaWeighs = true.")
52 Возвращает m_sqrtRestArea
```

<a id="sym-499460"></a>

## TriangleStrain::EvaluateProjectiveStrain

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/TriangleStrain.h, строка 64 · prototype

```
DiffData<T> TriangleStrain::EvaluateProjectiveStrain(const DiffDataMatrix<T,3,-1> & vertices,const T strainWeight,const Eigen::Vector<T,-1> & inversionCheck,const T minLambda=T (1),const T maxLambda=T (1)) const
```

[Разбор связанной реализации](symbols-0501.md#sym-500015)

Комментарий исходника

```
Triangle projective strain
Evaluates residual function r(x) and its Jacobian, e.g. r(x) = F(x) - F' (where F' is the closest feasible deformation gradient)

Triangle inversions are handled according to inversionCheck.
(inversionCheckinversionCheck[i] < 0) -> the triangle is flipped and the eigenvalue of the deformation gradient is reflected

(maxLambda > 1) and (minLambda < 1) define the maximum allowed stretch and compression
```

<a id="sym-499461"></a>

## TriangleStrain::EvaluateProjectiveStrain

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/TriangleStrain.h, строка 72 · function

```
DiffData<T> TriangleStrain::EvaluateProjectiveStrain(const DiffDataMatrix<T,3,-1> & vertices,const T strainWeight,const T minLambda=T (1),const T maxLambda=T (1)) const
```

AST · строки 72–75

```
74 Возвращает EvaluateProjectiveStrain(vertices, strainWeight, Eigen::Vector<T, -1>(0), minLambda, maxLambda)
```

<a id="sym-499462"></a>

## TriangleStrain::EvaluateGreenStrain

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/TriangleStrain.h, строка 77 · prototype

```
DiffData<T> TriangleStrain::EvaluateGreenStrain(const DiffDataMatrix<T,3,-1> & vertices,const T strainWeight) const
```

[Разбор связанной реализации](symbols-0501.md#sym-500016)

<a id="sym-499463"></a>

## TriangleStrain::EvaluateNHStrain

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/TriangleStrain.h, строка 84 · prototype

```
DiffData<T> TriangleStrain::EvaluateNHStrain(const DiffDataMatrix<T,3,-1> & vertices,const T strainWeight) const
```

[Разбор связанной реализации](symbols-0501.md#sym-500017)

Комментарий исходника

```
Triangular strain hyperelasticity.
Evaluates residual function r(x) and its Jacobian, e.g.
- Neo Hookean: r(x) = sqrt(trace(F^T * F)) - sqrt(2)
```

<a id="sym-499464"></a>

## TriangleStrain::Triangles

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/TriangleStrain.h, строка 86 · function

```
const Eigen::Matrix<int,3,-1> & TriangleStrain::Triangles() const
```

Границы Ctags · строки 86–86

```
86 Возвращает m_triangles
```

<a id="sym-499465"></a>

## TriangleStrain::EvaluateProjectiveStrainPerVertex

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/TriangleStrain.h, строка 89 · prototype

```
Eigen::VectorX<T> TriangleStrain::EvaluateProjectiveStrainPerVertex(const DiffDataMatrix<T,3,-1> & vertices) const
```

[Разбор связанной реализации](symbols-0501.md#sym-500018)

Комментарий исходника

```
! Evaluate the projective strain per triangle, and then assign for each vertex the maximum strain value
```

<a id="sym-499466"></a>

## TriangleStrain::EvaluateGreenStrainPerVertex

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/TriangleStrain.h, строка 92 · prototype

```
Eigen::VectorX<T> TriangleStrain::EvaluateGreenStrainPerVertex(const DiffDataMatrix<T,3,-1> & vertices) const
```

[Разбор связанной реализации](symbols-0501.md#sym-500019)

Комментарий исходника

```
! Evaluate the green strain per triangle, and then assign for each vertex the maximum strain value
```

<a id="sym-499467"></a>

## TriangleStrain::EvaluateAreaLoss

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/TriangleStrain.h, строка 98 · prototype

```
DiffData<T> TriangleStrain::EvaluateAreaLoss(const DiffDataMatrix<T,3,-1> & vertices,T areaWeight) const
```

[Разбор связанной реализации](symbols-0501.md#sym-500020)

Комментарий исходника

```
Triangle area loss.
Evaluates residual function r(x) and its Jacobian, e.g. r(x) = sqrt(det(F(x).T * F)) - 1
```

<a id="sym-499468"></a>

## TriangleStrain::EvaluateAreaLossProjective

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/TriangleStrain.h, строка 109 · prototype

```
DiffData<T> TriangleStrain::EvaluateAreaLossProjective(const DiffDataMatrix<T,3,-1> & vertices,const T areaWeight,const Eigen::Vector<T,-1> & inversionCheck,const T minLambda=T (1),const T maxLambda=T (1)) const
```

[Разбор связанной реализации](symbols-0501.md#sym-500021)

Комментарий исходника

```
Triangle projective area loss
Evaluates residual function r(x) and its Jacobian, e.g. r(x) = F(x) - F' (where F' is fixed to the area preserving deformation closest to F)

Triangle inversions are handled according to inversionCheck.
(inversionCheckinversionCheck[i] < 0) -> the triangle is flipped and the eigenvalue of the deformation gradient is reflected

(maxLambda > 1) and (minLambda < 1) define the maximum allowed stretch and compression
```

<a id="sym-499469"></a>

## TriangleStrain::EvaluateAreaLossProjective

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/TriangleStrain.h, строка 117 · function

```
DiffData<T> TriangleStrain::EvaluateAreaLossProjective(const DiffDataMatrix<T,3,-1> & vertices,const T areaWeight,const T minLambda=T (1),const T maxLambda=T (1)) const
```

AST · строки 117–120

```
119 Возвращает EvaluateAreaLossProjective(vertices, areaWeight, Eigen::Vector<T, -1>(0), minLambda, maxLambda)
```

<a id="sym-499470"></a>

## VertexConstraints::NumberOfConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/VertexConstraints.h, строка 28 · function

```
int64_t VertexConstraints::NumberOfConstraints() const
```

AST · строки 28–28

```
28 Возвращает m_numConstraints
```

<a id="sym-499471"></a>

## VertexConstraints::NumberOfReservedConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/VertexConstraints.h, строка 30 · function

```
int64_t VertexConstraints::NumberOfReservedConstraints() const
```

AST · строки 30–30

```
30 Возвращает m_reservedConstraints
```

<a id="sym-499472"></a>

## VertexConstraints::Clear

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/VertexConstraints.h, строка 32 · function

```
void VertexConstraints::Clear(bool clearMemory=false)
```

AST · строки 32–43

```
34 Записывает в m_numConstraints значение 0
35 Если (clearMemory)
37   Вызывает m_vIDs.resize(0)
38   Вызывает m_weightsPerVertex.resize(0)
39   Вызывает m_residuals.resize(0)
40   Вызывает m_jacobians.resize(0)
41   Записывает в m_reservedConstraints значение 0
```

<a id="sym-499473"></a>

## VertexConstraints::ResizeToFitAdditionalConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/VertexConstraints.h, строка 45 · function

```
void VertexConstraints::ResizeToFitAdditionalConstraints(int64_t numAdditionalConstraints)
```

AST · строки 45–56

```
47 Объявляет — const int64_t requiredAdditionalConstraints = (NumberOfConstraints() + numAdditionalConstraints) - m_reservedConstraints;
48 Если (requiredAdditionalConstraints > 0)
50   Обновляет m_reservedConstraints операцией += с requiredAdditionalConstraints
51   Вызывает m_vIDs.resize(m_reservedConstraints)
52   Вызывает m_weightsPerVertex.resize(m_reservedConstraints)
53   Вызывает m_residuals.resize(m_reservedConstraints)
54   Вызывает m_jacobians.resize(m_reservedConstraints)
```

<a id="sym-499474"></a>

## VertexConstraints::AddConstraint

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/VertexConstraints.h, строка 58 · function

```
void VertexConstraints::AddConstraint(const Eigen::Vector<int,NumConstraintVertices> & vIDs,const Eigen::Vector<T,NumConstraintVertices> & weightsPerVertex,const Eigen::Vector<T,ResidualSize> & residual,const Eigen::Matrix<T,ResidualSize,3> & jacobian)
```

AST · строки 58–69

```
63 Вызывает CARBON_ASSERT(NumberOfConstraints() < m_reservedConstraints, "the number of constraints need to be reserved before adding them to VertexConstraints")
64 Записывает в m_vIDs[NumberOfConstraints()] значение vIDs
65 Записывает в m_weightsPerVertex[NumberOfConstraints()] значение weightsPerVertex
66 Записывает в m_residuals[NumberOfConstraints()] значение residual
67 Записывает в m_jacobians[NumberOfConstraints()] значение jacobian
68 Операция — m_numConstraints++
```

<a id="sym-499475"></a>

## VertexConstraints::AddConstraint

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/VertexConstraints.h, строка 71 · function

```
void VertexConstraints::AddConstraint(int vID,const T residual,const Eigen::Matrix<T,ResidualSize,3> & jacobian)
```

AST · строки 71–81

```
73 Операция — static_assert(NumConstraintVertices == 1);
74 Операция — static_assert(ResidualSize == 1);
75 Вызывает CARBON_ASSERT(NumberOfConstraints() < m_reservedConstraints, "the number of constraints need to be reserved before adding them to VertexConstraints")
76 Записывает в m_vIDs[NumberOfConstraints()][0] значение vID
77 Записывает в m_weightsPerVertex[NumberOfConstraints()][0] значение T(1)
78 Записывает в m_residuals[NumberOfConstraints()][0] значение residual
79 Записывает в m_jacobians[NumberOfConstraints()] значение jacobian
80 Операция — m_numConstraints++
```

<a id="sym-499476"></a>

## VertexConstraints::AddConstraint

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/VertexConstraints.h, строка 83 · function

```
void VertexConstraints::AddConstraint(int vID,const T residual,Eigen::Matrix<T,ResidualSize,3> && jacobian)
```

AST · строки 83–93

```
85 Операция — static_assert(NumConstraintVertices == 1);
86 Операция — static_assert(ResidualSize == 1);
87 Вызывает CARBON_ASSERT(NumberOfConstraints() < m_reservedConstraints, "the number of constraints need to be reserved before adding them to VertexConstraints")
88 Записывает в m_vIDs[NumberOfConstraints()][0] значение vID
89 Записывает в m_weightsPerVertex[NumberOfConstraints()][0] значение T(1)
90 Записывает в m_residuals[NumberOfConstraints()][0] значение residual
91 Записывает в m_jacobians[NumberOfConstraints()] значение std::move(jacobian)
92 Операция — m_numConstraints++
```

<a id="sym-499477"></a>

## VertexConstraints::AddConstraint

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/VertexConstraints.h, строка 95 · function

```
void VertexConstraints::AddConstraint(int vID,const Eigen::Vector<T,ResidualSize> & residual,const Eigen::Matrix<T,ResidualSize,3> & jacobian)
```

AST · строки 95–104

```
97 Операция — static_assert(NumConstraintVertices == 1);
98 Вызывает CARBON_ASSERT(NumberOfConstraints() < m_reservedConstraints, "the number of constraints need to be reserved before adding them to VertexConstraints")
99 Записывает в m_vIDs[NumberOfConstraints()][0] значение vID
100 Записывает в m_weightsPerVertex[NumberOfConstraints()][0] значение T(1)
101 Записывает в m_residuals[NumberOfConstraints()] значение residual
102 Записывает в m_jacobians[NumberOfConstraints()] значение jacobian
103 Операция — m_numConstraints++
```

<a id="sym-499478"></a>

## VertexConstraints::AddConstraint

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/VertexConstraints.h, строка 106 · function

```
void VertexConstraints::AddConstraint(int vID,const Eigen::Vector<T,ResidualSize> & residual,Eigen::Matrix<T,ResidualSize,3> && jacobian)
```

AST · строки 106–115

```
108 Операция — static_assert(NumConstraintVertices == 1);
109 Вызывает CARBON_ASSERT(NumberOfConstraints() < m_reservedConstraints, "the number of constraints need to be reserved before adding them to VertexConstraints")
110 Записывает в m_vIDs[NumberOfConstraints()][0] значение vID
111 Записывает в m_weightsPerVertex[NumberOfConstraints()][0] значение T(1)
112 Записывает в m_residuals[NumberOfConstraints()] значение residual
113 Записывает в m_jacobians[NumberOfConstraints()] значение std::move(jacobian)
114 Операция — m_numConstraints++
```

<a id="sym-499479"></a>

## VertexConstraints::Residual

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/VertexConstraints.h, строка 117 · function

```
Eigen::Ref<const Eigen::VectorX<T>> VertexConstraints::Residual() const
```

AST · строки 117–120

```
119 Возвращает Eigen::Map<const Eigen::VectorX<T>>(m_residuals.front().data(), NumberOfConstraints() * ResidualSize)
```

<a id="sym-499480"></a>

## VertexConstraints::EvaluateResidual

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/VertexConstraints.h, строка 122 · function

```
Eigen::VectorX<T> VertexConstraints::EvaluateResidual(const Eigen::Matrix<T,3,-1> & vertices,const Eigen::Matrix<T,3,-1> & baseVertices) const
```

AST · строки 122–137

```
124 Объявляет — Eigen::VectorX<T> residual = Residual();
126 Цикл — for (int i = 0; i < NumberOfConstraints(); ++i)
128   Цикл — for (int k = 0; k < NumConstraintVertices; ++k)
130     Обновляет residual.segment(i * ResidualSize, ResidualSize).noalias() операцией += с m_weightsPerVertex[i][k] * m_jacobians[i] * (vertices.col(m_vIDs[i][k]) - baseVertices.col(m_vIDs[i][k]))
136 Возвращает residual
```

<a id="sym-499481"></a>

## VertexConstraints::EvaluateJacobian

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/VertexConstraints.h, строка 139 · function

```
Eigen::Ref<const Eigen::Matrix<T,-1,-1,Eigen::RowMajor>> VertexConstraints::EvaluateJacobian(const Eigen::Ref<const Eigen::Matrix<T,-1,-1,Eigen::RowMajor>> & denseVertexJacobian,Eigen::Matrix<T,-1,-1,Eigen::RowMajor> & denseVertexConstraintJacobian,TITAN_NAMESPACE::TaskThreadPool * taskThreadPool=nullptr) const
```

AST · строки 139–184

```
144 Если ((denseVertexConstraintJacobian.rows() < NumberOfConstraints() * ResidualSize) || (denseVertexConstraintJacobian.cols() < denseVertexJacobian.cols()))
147   Вызывает denseVertexConstraintJacobian.resize(NumberOfConstraints() * ResidualSize, denseVertexJacobian.cols())
150 Объявляет — auto process = [&](int start, int end) { for (int i = start; i < end; ++i) { denseVertexConstraintJacobian.block(i * ResidualSize, 0, ResidualSize, denseVertexJacobian.cols()).noalias() = m_weightsPerVertex[i][0] * m_jacobians[i] * denseVertexJacobian.block(3 * m_vIDs[i][0], 0, 3, denseVertexJacobian.cols()); if constexpr (NumConstraintVertices > 1) { for (int k = 1; k < NumConstraintVertices; ++k) { denseVertexConstraintJacobian.block(i * ResidualSize, 0, ResidualSize, denseVertexJacobian.cols()).noalias() += m_weightsPerVertex[i][k] * m_jacobians[i] * denseVertexJacobian.block(3 * m_vIDs[i][k], 0, 3, denseVertexJacobian.cols()); } } } };
174 Если (taskThreadPool)
176   Вызывает taskThreadPool->AddTaskRangeAndWait(int(NumberOfConstraints()), process)
178 Иначе
180   Вызывает process(0, int(NumberOfConstraints()))
183 Возвращает denseVertexConstraintJacobian.block(0, 0, NumberOfConstraints() * ResidualSize, denseVertexJacobian.cols())
```

<a id="sym-499482"></a>

## VertexConstraints::EvaluateJacobian::__anonfb2429070102

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/VertexConstraints.h, строка 150 · function

```
VertexConstraints::EvaluateJacobian::__anonfb2429070102(int start, int end)
```

Лямбда AST · строки 150–172

```
150 Захват лямбды — [&]
151 Цикл — for (int i = start; i < end; ++i)
153   Записывает в denseVertexConstraintJacobian.block(i * ResidualSize, 0, ResidualSize, denseVertexJacobian.cols()).noalias() значение m_weightsPerVertex[i][0] * m_jacobians[i] * denseVertexJacobian.block(3 * m_vIDs[i][0], 0, 3, denseVertexJacobian.cols())
159   Если (NumConstraintVertices > 1)
161     Цикл — for (int k = 1; k < NumConstraintVertices; ++k)
163       Обновляет denseVertexConstraintJacobian.block(i * ResidualSize, 0, ResidualSize, denseVertexJacobian.cols()).noalias() операцией += с m_weightsPerVertex[i][k] * m_jacobians[i] * denseVertexJacobian.block(3 * m_vIDs[i][k], 0, 3, denseVertexJacobian.cols())
```

<a id="sym-499483"></a>

## VertexConstraints::EvaluateJacobian

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/VertexConstraints.h, строка 186 · function

```
Eigen::Matrix<T,-1,-1,Eigen::RowMajor> VertexConstraints::EvaluateJacobian(const Eigen::Ref<const Eigen::Matrix<T,-1,-1,Eigen::RowMajor>> & denseVertexJacobian) const
```

AST · строки 186–191

```
188 Объявляет — Eigen::Matrix<T, -1, -1, Eigen::RowMajor> denseVertexConstraintJacobian;
189 Вызывает EvaluateJacobian(denseVertexJacobian, denseVertexConstraintJacobian)
190 Возвращает denseVertexConstraintJacobian
```

<a id="sym-499484"></a>

## VertexConstraints::SparseJacobian

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/VertexConstraints.h, строка 193 · function

```
SparseMatrix<T> VertexConstraints::SparseJacobian(int numVertices) const
```

AST · строки 193–213

```
195 Объявляет — SparseMatrix<T> localJacobian(NumberOfConstraints() * ResidualSize, numVertices * 3);
196 Вызывает localJacobian.reserve(NumberOfConstraints() * ResidualSize * NumConstraintVertices * 3)
197 Цикл — for (int i = 0; i < NumberOfConstraints(); ++i)
199   Цикл — for (int j = 0; j < ResidualSize; ++j)
201     Вызывает localJacobian.startVec(i * ResidualSize + j)
202     Цикл — for (int k = 0; k < NumConstraintVertices; ++k)
204       Цикл — for (int l = 0; l < 3; ++l)
206         Записывает в localJacobian.insertBackByOuterInner(i * ResidualSize + j, 3 * m_vIDs[i][k] + l) значение m_weightsPerVertex[i][k] * m_jacobians[i](j, l)
211 Вызывает localJacobian.finalize()
212 Возвращает localJacobian
```

<a id="sym-499485"></a>

## VertexConstraints::Jacobians

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/VertexConstraints.h, строка 215 · function

```
const std::vector<Eigen::Matrix<T,ResidualSize,3>> & VertexConstraints::Jacobians() const
```

Границы Ctags · строки 215–215

```
215 Возвращает m_jacobians
```

<a id="sym-499486"></a>

## VertexConstraints::VertexIDs

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/VertexConstraints.h, строка 216 · function

```
const std::vector<Eigen::Vector<int,NumConstraintVertices>> & VertexConstraints::VertexIDs() const
```

Границы Ctags · строки 216–216

```
216 Возвращает m_vIDs
```

<a id="sym-499487"></a>

## VertexConstraints::WeightsPerVertex

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/VertexConstraints.h, строка 217 · function

```
const std::vector<Eigen::Vector<T,NumConstraintVertices>> & VertexConstraints::WeightsPerVertex() const
```

Границы Ctags · строки 217–217

```
217 Возвращает m_weightsPerVertex
```

<a id="sym-499488"></a>

## VertexConstraintsExt::NumberOfConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/VertexConstraints.h, строка 242 · function

```
int64_t VertexConstraintsExt::NumberOfConstraints() const
```

AST · строки 242–242

```
242 Возвращает m_numConstraints
```

<a id="sym-499489"></a>

## VertexConstraintsExt::NumberOfReservedConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/VertexConstraints.h, строка 244 · function

```
int64_t VertexConstraintsExt::NumberOfReservedConstraints() const
```

AST · строки 244–244

```
244 Возвращает m_reservedConstraints
```

<a id="sym-499490"></a>

## VertexConstraintsExt::Clear

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/VertexConstraints.h, строка 246 · function

```
void VertexConstraintsExt::Clear(bool clearMemory=false)
```

AST · строки 246–256

```
248 Записывает в m_numConstraints значение 0
249 Если (clearMemory)
251   Вызывает m_vIDs.resize(0)
252   Вызывает m_residuals.resize(0)
253   Вызывает m_jacobians.resize(0)
254   Записывает в m_reservedConstraints значение 0
```

<a id="sym-499491"></a>

## VertexConstraintsExt::ResizeToFitAdditionalConstraints

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/VertexConstraints.h, строка 258 · function

```
void VertexConstraintsExt::ResizeToFitAdditionalConstraints(int64_t numAdditionalConstraints)
```

AST · строки 258–268

```
260 Объявляет — const int64_t requiredAdditionalConstraints = (NumberOfConstraints() + numAdditionalConstraints) - m_reservedConstraints;
261 Если (requiredAdditionalConstraints > 0)
263   Обновляет m_reservedConstraints операцией += с requiredAdditionalConstraints
264   Вызывает m_vIDs.resize(m_reservedConstraints)
265   Вызывает m_residuals.resize(m_reservedConstraints)
266   Вызывает m_jacobians.resize(m_reservedConstraints)
```

<a id="sym-499492"></a>

## VertexConstraintsExt::AddConstraint

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/VertexConstraints.h, строка 270 · function

```
void VertexConstraintsExt::AddConstraint(const Eigen::Vector<int,NumConstraintVertices> & vIDs,const Eigen::Vector<T,ResidualSize> & residual,const Eigen::Matrix<T,ResidualSize,3* NumConstraintVertices> & jacobian)
```

AST · строки 270–281

```
276 Вызывает CARBON_ASSERT(NumberOfConstraints() < m_reservedConstraints, "the number of constraints need to be reserved before adding them to VertexConstraints")
277 Записывает в m_vIDs[NumberOfConstraints()] значение vIDs
278 Записывает в m_residuals[NumberOfConstraints()] значение residual
279 Записывает в m_jacobians[NumberOfConstraints()] значение jacobian
280 Операция — m_numConstraints++
```

<a id="sym-499493"></a>

## VertexConstraintsExt::AddConstraint

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/VertexConstraints.h, строка 283 · function

```
void VertexConstraintsExt::AddConstraint(int vID,const T residual,const Eigen::Matrix<T,ResidualSize,3* NumConstraintVertices> & jacobian)
```

AST · строки 283–292

```
285 Операция — static_assert(NumConstraintVertices == 1);
286 Операция — static_assert(ResidualSize == 1);
287 Вызывает CARBON_ASSERT(NumberOfConstraints() < m_reservedConstraints, "the number of constraints need to be reserved before adding them to VertexConstraints")
288 Записывает в m_vIDs[NumberOfConstraints()][0] значение vID
289 Записывает в m_residuals[NumberOfConstraints()][0] значение residual
290 Записывает в m_jacobians[NumberOfConstraints()] значение jacobian
291 Операция — m_numConstraints++
```

<a id="sym-499494"></a>

## VertexConstraintsExt::AddConstraint

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/VertexConstraints.h, строка 294 · function

```
void VertexConstraintsExt::AddConstraint(int vID,const T residual,Eigen::Matrix<T,ResidualSize,3* NumConstraintVertices> && jacobian)
```

AST · строки 294–303

```
296 Операция — static_assert(NumConstraintVertices == 1);
297 Операция — static_assert(ResidualSize == 1);
298 Вызывает CARBON_ASSERT(NumberOfConstraints() < m_reservedConstraints, "the number of constraints need to be reserved before adding them to VertexConstraints")
299 Записывает в m_vIDs[NumberOfConstraints()][0] значение vID
300 Записывает в m_residuals[NumberOfConstraints()][0] значение residual
301 Записывает в m_jacobians[NumberOfConstraints()] значение std::move(jacobian)
302 Операция — m_numConstraints++
```

<a id="sym-499495"></a>

## VertexConstraintsExt::AddConstraint

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/VertexConstraints.h, строка 305 · function

```
void VertexConstraintsExt::AddConstraint(int vID,const Eigen::Vector<T,ResidualSize> & residual,const Eigen::Matrix<T,ResidualSize,3* NumConstraintVertices> & jacobian)
```

AST · строки 305–313

```
307 Операция — static_assert(NumConstraintVertices == 1);
308 Вызывает CARBON_ASSERT(NumberOfConstraints() < m_reservedConstraints, "the number of constraints need to be reserved before adding them to VertexConstraints")
309 Записывает в m_vIDs[NumberOfConstraints()][0] значение vID
310 Записывает в m_residuals[NumberOfConstraints()] значение residual
311 Записывает в m_jacobians[NumberOfConstraints()] значение jacobian
312 Операция — m_numConstraints++
```

<a id="sym-499496"></a>

## VertexConstraintsExt::AddConstraint

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/VertexConstraints.h, строка 315 · function

```
void VertexConstraintsExt::AddConstraint(int vID,const Eigen::Vector<T,ResidualSize> & residual,Eigen::Matrix<T,ResidualSize,3* NumConstraintVertices> && jacobian)
```

AST · строки 315–323

```
317 Операция — static_assert(NumConstraintVertices == 1);
318 Вызывает CARBON_ASSERT(NumberOfConstraints() < m_reservedConstraints, "the number of constraints need to be reserved before adding them to VertexConstraints")
319 Записывает в m_vIDs[NumberOfConstraints()][0] значение vID
320 Записывает в m_residuals[NumberOfConstraints()] значение residual
321 Записывает в m_jacobians[NumberOfConstraints()] значение std::move(jacobian)
322 Операция — m_numConstraints++
```

<a id="sym-499497"></a>

## VertexConstraintsExt::Residual

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/VertexConstraints.h, строка 325 · function

```
Eigen::Ref<const Eigen::VectorX<T>> VertexConstraintsExt::Residual() const
```

AST · строки 325–328

```
327 Возвращает Eigen::Map<const Eigen::VectorX<T>>(m_residuals.front().data(), NumberOfConstraints() * ResidualSize)
```

<a id="sym-499498"></a>

## VertexConstraintsExt::EvaluateResidual

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/VertexConstraints.h, строка 330 · function

```
Eigen::VectorX<T> VertexConstraintsExt::EvaluateResidual(const Eigen::Matrix<T,3,-1> & vertices,const Eigen::Matrix<T,3,-1> & baseVertices) const
```

AST · строки 330–345

```
332 Объявляет — Eigen::VectorX<T> residual = Residual();
334 Цикл — for (int i = 0; i < NumberOfConstraints(); ++i)
336   Цикл — for (int k = 0; k < NumConstraintVertices; ++k)
338     Обновляет residual.segment(i * ResidualSize, ResidualSize).noalias() операцией += с m_jacobians[i].block(0, 3 * k, ResidualSize, 3) * (vertices.col(m_vIDs[i][k]) - baseVertices.col(m_vIDs[i][k]))
344 Возвращает residual
```

<a id="sym-499499"></a>

## VertexConstraintsExt::EvaluateJacobian

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/VertexConstraints.h, строка 347 · function

```
Eigen::Ref<const Eigen::Matrix<T,-1,-1,Eigen::RowMajor>> VertexConstraintsExt::EvaluateJacobian(const Eigen::Ref<const Eigen::Matrix<T,-1,-1,Eigen::RowMajor>> & denseVertexJacobian,Eigen::Matrix<T,-1,-1,Eigen::RowMajor> & denseVertexConstraintJacobian,TITAN_NAMESPACE::TaskThreadPool * taskThreadPool=nullptr) const
```

AST · строки 347–392

```
352 Если ((denseVertexConstraintJacobian.rows() < NumberOfConstraints() * ResidualSize) || (denseVertexConstraintJacobian.cols() < denseVertexJacobian.cols()))
355   Вызывает denseVertexConstraintJacobian.resize(NumberOfConstraints() * ResidualSize, denseVertexJacobian.cols())
358 Объявляет — auto process = [&](int start, int end) { for (int i = start; i < end; ++i) { denseVertexConstraintJacobian.block(i * ResidualSize, 0, ResidualSize, denseVertexJacobian.cols()).noalias() = m_jacobians[i].block(0, 0, ResidualSize, 3) * denseVertexJacobian.block(3 * m_vIDs[i][0], 0, 3, denseVertexJacobian.cols()); if constexpr (NumConstraintVertices > 1) { for (int k = 1; k < NumConstraintVertices; ++k) { denseVertexConstraintJacobian.block(i * ResidualSize, 0, ResidualSize, denseVertexJacobian.cols()).noalias() += m_jacobians[i].block(0, 3 * k, ResidualSize, 3) * denseVertexJacobian.block( 3 * m_vIDs[i][k], 0, 3, denseVertexJacobian.cols()); } } } };
382 Если (taskThreadPool)
384   Вызывает taskThreadPool->AddTaskRangeAndWait(int(NumberOfConstraints()), process)
386 Иначе
388   Вызывает process(0, int(NumberOfConstraints()))
391 Возвращает denseVertexConstraintJacobian.block(0, 0, NumberOfConstraints() * ResidualSize, denseVertexJacobian.cols())
```

<a id="sym-499500"></a>

## VertexConstraintsExt::EvaluateJacobian::__anonfb2429070202

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/VertexConstraints.h, строка 358 · function

```
VertexConstraintsExt::EvaluateJacobian::__anonfb2429070202(int start, int end)
```

Лямбда AST · строки 358–380

```
358 Захват лямбды — [&]
359 Цикл — for (int i = start; i < end; ++i)
361   Записывает в denseVertexConstraintJacobian.block(i * ResidualSize, 0, ResidualSize, denseVertexJacobian.cols()).noalias() значение m_jacobians[i].block(0, 0, ResidualSize, 3) * denseVertexJacobian.block(3 * m_vIDs[i][0], 0, 3, denseVertexJacobian.cols())
366   Если (NumConstraintVertices > 1)
368     Цикл — for (int k = 1; k < NumConstraintVertices; ++k)
370       Обновляет denseVertexConstraintJacobian.block(i * ResidualSize, 0, ResidualSize, denseVertexJacobian.cols()).noalias() операцией += с m_jacobians[i].block(0, 3 * k, ResidualSize, 3) * denseVertexJacobian.block( 3 * m_vIDs[i][k], 0, 3, denseVertexJacobian.cols())
```

<a id="sym-499501"></a>

## VertexConstraintsExt::EvaluateJacobian

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/VertexConstraints.h, строка 394 · function

```
Eigen::Matrix<T,-1,-1,Eigen::RowMajor> VertexConstraintsExt::EvaluateJacobian(const Eigen::Ref<const Eigen::Matrix<T,-1,-1,Eigen::RowMajor>> & denseVertexJacobian) const
```

AST · строки 394–399

```
396 Объявляет — Eigen::Matrix<T, -1, -1, Eigen::RowMajor> denseVertexConstraintJacobian;
397 Вызывает EvaluateJacobian(denseVertexJacobian, denseVertexConstraintJacobian)
398 Возвращает denseVertexConstraintJacobian
```

<a id="sym-499502"></a>

## VertexConstraintsExt::SparseJacobian

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/VertexConstraints.h, строка 401 · function

```
SparseMatrix<T> VertexConstraintsExt::SparseJacobian(int numVertices) const
```

AST · строки 401–421

```
403 Объявляет — SparseMatrix<T> localJacobian(NumberOfConstraints() * ResidualSize, numVertices * 3);
404 Вызывает localJacobian.reserve(NumberOfConstraints() * ResidualSize * NumConstraintVertices * 3)
405 Цикл — for (int i = 0; i < NumberOfConstraints(); ++i)
407   Цикл — for (int j = 0; j < ResidualSize; ++j)
409     Вызывает localJacobian.startVec(i * ResidualSize + j)
410     Цикл — for (int k = 0; k < NumConstraintVertices; ++k)
412       Цикл — for (int l = 0; l < 3; ++l)
414         Записывает в localJacobian.insertBackByOuterInnerUnordered(i * ResidualSize + j, 3 * m_vIDs[i][k] + l) значение m_jacobians[i](j, 3 * k + l)
419 Вызывает localJacobian.finalize()
420 Возвращает localJacobian
```

<a id="sym-499503"></a>

## VertexConstraintsExt::Residuals

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/VertexConstraints.h, строка 423 · function

```
const std::vector<Eigen::Vector<T,ResidualSize>> & VertexConstraintsExt::Residuals() const
```

Границы Ctags · строки 423–423

```
423 Возвращает m_residuals
```

<a id="sym-499504"></a>

## VertexConstraintsExt::Jacobians

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/VertexConstraints.h, строка 424 · function

```
const std::vector<Eigen::Matrix<T,ResidualSize,3* NumConstraintVertices>> & VertexConstraintsExt::Jacobians() const
```

Границы Ctags · строки 424–424

```
424 Возвращает m_jacobians
```

<a id="sym-499505"></a>

## VertexConstraintsExt::VertexIDs

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/VertexConstraints.h, строка 425 · function

```
const std::vector<Eigen::Vector<int,NumConstraintVertices>> & VertexConstraintsExt::VertexIDs() const
```

Границы Ctags · строки 425–425

```
425 Возвращает m_vIDs
```

<a id="sym-499506"></a>

## VertexLaplacian::VertexLaplacian

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/VertexLaplacian.h, строка 30 · prototype

```
VertexLaplacian::VertexLaplacian()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-499507"></a>

## VertexLaplacian::VertexLaplacian

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/VertexLaplacian.h, строка 31 · prototype

```
VertexLaplacian::VertexLaplacian(const VertexLaplacian & o)
```

Явное объявление · строки 31–31

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-499508"></a>

## VertexLaplacian::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/VertexLaplacian.h, строка 32 · prototype

```
VertexLaplacian & VertexLaplacian::operator =(const VertexLaplacian & o)
```

Явное объявление · строки 32–32

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-499509"></a>

## VertexLaplacian::SetRestPose

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/VertexLaplacian.h, строка 39 · prototype

```
void VertexLaplacian::SetRestPose(const Mesh<T> & mesh,Type type=Type::COTAN)
```

[Разбор связанной реализации](symbols-0501.md#sym-500024)

Комментарий исходника

```
Sets the rest pose i.e. defines the Laplacian matrix with weights depending on @p type
For all types, the resulting Laplacian weights are normalized and divided by the squared root of the vertex area.
This means that the resulting vertex laplacian is scale invariant.
```

<a id="sym-499510"></a>

## VertexLaplacian::EvaluateLaplacianOnOffsets

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/VertexLaplacian.h, строка 46 · prototype

```
DiffDataMatrix<T,3,-1> VertexLaplacian::EvaluateLaplacianOnOffsets(const DiffDataMatrix<T,3,-1> & vertexOffsets,const T laplacianWeight) const
```

[Разбор связанной реализации](symbols-0501.md#sym-500025)

Комментарий исходника

```
Evaluate Ldx (instead of Lx - Lx0)
@param vertexOffset   The current deformed vertex configuration.
@param laplacianWeight  A global weighting factor: energy = laplacianWeight ||L dx||_2^2
```

<a id="sym-499511"></a>

## VertexLaplacian::LaplacianMatrix

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/VertexLaplacian.h, строка 53 · prototype

```
SparseMatrix<T> VertexLaplacian::LaplacianMatrix(const Mesh<T> & mesh,Type type=Type::COTAN,int dim=1)
```

Комментарий исходника

```
@brief Calculates the laplacian matrix
@param dim Set the output dimension i.e. 3 if we use a laplacian per vertex
```

<a id="sym-499512"></a>

## WrapDeformerParams::ReadJson

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/WrapDeformer.h, строка 40 · prototype

```
bool WrapDeformerParams::ReadJson(const JsonElement & element)
```

Реализация для этой записи пока не установлена.

<a id="sym-499513"></a>

## WrapDeformer::WrapDeformer

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/WrapDeformer.h, строка 54 · function

```
WrapDeformer::WrapDeformer()
```

AST · строки 54–54

```
54 Пустое тело функции.
```

<a id="sym-499514"></a>

## WrapDeformer::SetMeshes

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/WrapDeformer.h, строка 60 · prototype

```
void WrapDeformer::SetMeshes(const std::shared_ptr<const Mesh<T>> & driverMesh,const std::shared_ptr<const Mesh<T>> & wrappedMesh)
```

[Разбор связанной реализации](symbols-0501.md#sym-500030)

Комментарий исходника

```
set the driver and wrapped meshes without initializing. Note that the driver mesh must contain triangles only. Note that this does NOT 
re-initialize the other internals of the class and can be used as a means to (re)set the meshes if they have been stored separately from the class
```

<a id="sym-499515"></a>

## WrapDeformer::Init

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/WrapDeformer.h, строка 63 · prototype

```
void WrapDeformer::Init(const WrapDeformerParams<T> & params)
```

[Разбор связанной реализации](symbols-0501.md#sym-500031)

Комментарий исходника

```
! initialize the deformer from parameters. The driver and wrapped meshes must have been set already.
```

<a id="sym-499516"></a>

## WrapDeformer::Init

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/WrapDeformer.h, строка 66 · prototype

```
void WrapDeformer::Init(const std::shared_ptr<const Mesh<T>> & driverMesh,const std::shared_ptr<const Mesh<T>> & wrappedMesh,const WrapDeformerParams<T> & params)
```

[Разбор связанной реализации](symbols-0501.md#sym-500029)

Комментарий исходника

```
! initialize the deformer from the driver mesh, the wrapped mesh, and parameters. Note that the driver mesh must contain triangles only, and if specified, wrappedMeshIndicesToApplyTo must be in range
```

<a id="sym-499517"></a>

## WrapDeformer::Deform

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/WrapDeformer.h, строка 73 · prototype

```
void WrapDeformer::Deform(const Eigen::Matrix<T,3,-1> & deformedDriverMeshVertices,Eigen::Matrix<T,3,-1> & deformedWrappedMeshVertices) const
```

[Разбор связанной реализации](symbols-0501.md#sym-500034)

Комментарий исходника

```
apply the deformer to the driver mesh vertices to give deformedWrappedMeshVertices as a result; deformedDriverMeshVertices must contain the correct number of vertices. 
Note that if you have specified wrappedMeshIndicesToApplyTo, if the input deformedWrappedMeshVertices contains vertices and is of the correct size, any vertices not specified in 
wrappedMeshIndicesToApplyTo will be set to the values of those in deformedWrappedMeshVertices
```

<a id="sym-499518"></a>

## WrapDeformer::GetDriverMeshClosestPointBarycentricCoordinates

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/WrapDeformer.h, строка 78 · prototype

```
void WrapDeformer::GetDriverMeshClosestPointBarycentricCoordinates(std::vector<BarycentricCoordinates<T>> & driverMeshClosestPointBarycentricCoordinates) const
```

[Разбор связанной реализации](symbols-0501.md#sym-500033)

Комментарий исходника

```
once initialized, get the barycentric coordinates of the closest point on the driver mesh to each point on the wrapped mesh ie the highest weighted in the wrap deformer
```

<a id="sym-499519"></a>

## WrapDeformer::Params

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/WrapDeformer.h, строка 80 · prototype

```
const WrapDeformerParams<T> & WrapDeformer::Params() const
```

[Разбор связанной реализации](symbols-0501.md#sym-500032)

<a id="sym-499520"></a>

## ToBinaryFile

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/WrapDeformer.h, строка 100 · prototype

```
bool ToBinaryFile(FILE * pFile,const WrapDeformerParams<T> & params)
```

[Разбор связанной реализации](symbols-0501.md#sym-500027)

<a id="sym-499521"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/WrapDeformer.h, строка 103 · prototype

```
bool FromBinaryFile(FILE * pFile,WrapDeformerParams<T> & params)
```

[Разбор связанной реализации](symbols-0501.md#sym-500028)

<a id="sym-499522"></a>

## ToBinaryFile

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/WrapDeformer.h, строка 106 · prototype

```
bool ToBinaryFile(FILE * pFile,const WrapDeformer<T> & wrapDeformer)
```

[Разбор связанной реализации](symbols-0501.md#sym-500035)

<a id="sym-499523"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/WrapDeformer.h, строка 109 · prototype

```
bool FromBinaryFile(FILE * pFile,WrapDeformer<T> & wrapDeformer)
```

[Разбор связанной реализации](symbols-0501.md#sym-500036)

<a id="sym-499524"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/WrapDeformer.h, строка 112 · prototype

```
bool FromBinaryFile(trio::BoundedIOStream * stream,WrapDeformerParams<T> & params)
```

[Разбор связанной реализации](symbols-0501.md#sym-500037)

<a id="sym-499525"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/geometry/WrapDeformer.h, строка 115 · prototype

```
bool FromBinaryFile(trio::BoundedIOStream * stream,WrapDeformer<T> & wrapDeformer)
```

[Разбор связанной реализации](symbols-0501.md#sym-500038)

<a id="sym-499526"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/math/MKLWrapper.h, строка 13 · prototype

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE::mkl)
```

[Одноимённые определения макроса](macros.md#macro-159)

<a id="sym-499527"></a>

## CreateEigenSparseMatrix

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/math/MKLWrapper.h, строка 23 · prototype

```
void CreateEigenSparseMatrix(sparse_matrix_t mklA,Eigen::SparseMatrix<T,Options> & A)
```

[Разбор связанной реализации](symbols-0501.md#sym-500051)

Комментарий исходника

```
! Creates an Eigen Sparse matrix from an MKL sparse matrix.
```

<a id="sym-499528"></a>

## ComputeAtA

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/math/MKLWrapper.h, строка 27 · prototype

```
void ComputeAtA(const Eigen::SparseMatrix<T,Options> & A,Eigen::SparseMatrix<T,Options> & AtA)
```

[Разбор связанной реализации](symbols-0501.md#sym-500052)

Комментарий исходника

```
! Calculates AAt = A * A.transpose().
```

<a id="sym-499529"></a>

## ComputeAAt

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/math/MKLWrapper.h, строка 32 · prototype

```
void ComputeAAt(const Eigen::SparseMatrix<T,Options> & A,Eigen::SparseMatrix<T,Options> & AAt)
```

[Разбор связанной реализации](symbols-0501.md#sym-500053)

Комментарий исходника

```
! Calculates AAt = A * A.transpose().
```

<a id="sym-499530"></a>

## ComputeAAt_UpperOnly

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/math/MKLWrapper.h, строка 39 · prototype

```
void ComputeAAt_UpperOnly(const Eigen::SparseMatrix<T,Eigen::RowMajor> & A,Eigen::SparseMatrix<T,Eigen::RowMajor> & AAt)
```

[Разбор связанной реализации](symbols-0501.md#sym-500054)

Комментарий исходника

```
Calculates AAt for the upper triangular matrix only. Note that this is currently
slower than ComputeAAt above, so for now this should be used.
```

<a id="sym-499531"></a>

## ComputeAtA_UpperOnly

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/math/MKLWrapper.h, строка 46 · prototype

```
void ComputeAtA_UpperOnly(const Eigen::SparseMatrix<T,Eigen::RowMajor> & A,Eigen::SparseMatrix<T,Eigen::RowMajor> & AtA)
```

Комментарий исходника

```
Calculates AtA for the upper triangular matrix only. Note that this is currently
slower than ComputeAAt above, so for now this should be used.
```

<a id="sym-499532"></a>

## SparseMatrixMultiply

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/math/MKLWrapper.h, строка 50 · function

```
void SparseMatrixMultiply(const Eigen::SparseMatrix<T,Options> & A,bool transposeA,const Eigen::SparseMatrix<T,Options> & B,bool transposeB,Eigen::SparseMatrix<T,Options> & C)
```

AST · строки 50–93

```
56 Если ((A.nonZeros() == 0) || (B.nonZeros() == 0))
59   Объявляет — const size_t C_rows = transposeA ? A.cols() : A.rows();
60   Объявляет — const size_t C_cols = transposeB ? B.rows() : B.cols();
61   Вызывает C.resize(C_rows, C_cols)
62   Вызывает C.resizeNonZeros(0)
63   Завершает вызов без значения
66 Объявляет — sparse_matrix_t mklA = CreateMKLSparseMatrix(A);
67 Объявляет — sparse_matrix_t mklB = CreateMKLSparseMatrix(B);
69 Объявляет — sparse_matrix_t mklC = nullptr;
70 Объявляет — matrix_descr descr { SPARSE_MATRIX_TYPE_GENERAL, {}, {} };
71 Объявляет — sparse_status_t status = mkl_sparse_sp2m(transposeA ? SPARSE_OPERATION_TRANSPOSE : SPARSE_OPERATION_NON_TRANSPOSE, descr, mklA, transposeB ? SPARSE_OPERATION_TRANSPOSE : SPARSE_OPERATION_NON_TRANSPOSE, descr, mklB, SPARSE_STAGE_FULL_MULT, &mklC);
78 Если (status != SPARSE_STATUS_SUCCESS)
80   Вызывает mkl_sparse_destroy(mklA)
81   Вызывает mkl_sparse_destroy(mklB)
82   Вызывает CARBON_CRITICAL(std::string("failure to perform sparse matrix product ") + std::to_string(status))
86 Вызывает mkl_sparse_order(mklC)
88 Вызывает CreateEigenSparseMatrix(mklC, C)
90 Вызывает mkl_sparse_destroy(mklA)
91 Вызывает mkl_sparse_destroy(mklB)
92 Вызывает mkl_sparse_destroy(mklC)
```

<a id="sym-499533"></a>

## SparseMatrixReorder

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/math/MKLWrapper.h, строка 97 · function

```
void SparseMatrixReorder(Eigen::SparseMatrix<T,Options> & A)
```

AST · строки 97–112

```
99 Если (A.nonZeros() == 0)
101   Завершает вызов без значения
104 Объявляет — sparse_matrix_t mklA = CreateMKLSparseMatrix(A);
105 Объявляет — sparse_status_t status = mkl_sparse_order(mklA);
106 Если (status != SPARSE_STATUS_SUCCESS)
108   Вызывает mkl_sparse_destroy(mklA)
109   Вызывает CARBON_CRITICAL(std::string("failure to reorder the matrix ") + std::to_string(status))
111 Вызывает mkl_sparse_destroy(mklA)
```

<a id="sym-499534"></a>

## random

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/math/Math.h, строка 32 · function

```
T random()
```

AST · строки 32–32

```
32 Возвращает T(std::rand()) / T(RAND_MAX)
```

<a id="sym-499535"></a>

## clamp

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/math/Math.h, строка 35 · function

```
T clamp(T value,T minValue,T maxValue)
```

AST · строки 35–40

```
37 Если (value < minValue)
37   Возвращает minValue
38 Иначе
38   Если (value < maxValue)
38     Возвращает value
39 Возвращает maxValue
```

<a id="sym-499536"></a>

## clamped_acos

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/math/Math.h, строка 43 · function

```
T clamped_acos(T value)
```

AST · строки 43–57

```
45 Если (value <= -1)
47   Возвращает T(CARBON_PI)
49 Иначе
49   Если (value >= 1)
51     Возвращает 0
53   Иначе
55     Возвращает acos(value)
```

<a id="sym-499537"></a>

## cotangent

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/math/Math.h, строка 61 · function

```
T cotangent(const Eigen::Vector3<T> & a,const Eigen::Vector3<T> & b)
```

AST · строки 61–66

```
63 Объявляет — const T cosAB = a.dot(b);
64 Объявляет — const T sinAB = std::sqrt(a.dot(a) * b.dot(b) - cosAB * cosAB);
65 Возвращает sinAB > 0 ? cosAB / sinAB : std::numeric_limits<T>::max()
```

<a id="sym-499538"></a>

## rad2degreeScale

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/math/Math.h, строка 69 · function

```
T rad2degreeScale()
```

Возвращает результат T с аргументами 180.0 / CARBON_PI. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–69

```
69 Возвращает T(180.0 / CARBON_PI)
```

<a id="sym-499539"></a>

## rad2degree

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/math/Math.h, строка 73 · function

```
T rad2degree(T deg)
```

AST · строки 73–73

```
73 Возвращает deg * rad2degreeScale<T>()
```

<a id="sym-499540"></a>

## degree2radScale

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/math/Math.h, строка 77 · function

```
T degree2radScale()
```

Возвращает результат T с аргументами CARBON_PI / 180.0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–77

```
77 Возвращает T(CARBON_PI / 180.0)
```

<a id="sym-499541"></a>

## degree2rad

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/math/Math.h, строка 80 · function

```
T degree2rad(T rad)
```

AST · строки 80–80

```
80 Возвращает rad * degree2radScale<T>()
```

<a id="sym-499542"></a>

## RoundUp

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/math/Math.h, строка 82 · function

```
int RoundUp(int value,int multiple)
```

AST · строки 82–86

```
84 Объявляет — const int offset = value % multiple;
85 Возвращает (offset > 0) ? (value - offset + multiple) : value
```

<a id="sym-499543"></a>

## RoundDown

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/math/Math.h, строка 88 · function

```
int RoundDown(int value,int multiple)
```

AST · строки 88–88

```
88 Возвращает value - (value % multiple)
```

<a id="sym-499544"></a>

## isIdentityMatrix

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/math/Math.h, строка 92 · function

```
bool isIdentityMatrix(const SparseMatrix<T> & mat)
```

AST · строки 92–100

```
94 Объявляет — bool isIdentity = (mat.rows() == mat.cols()) && (mat.rows() == mat.nonZeros());
95 Цикл — for (size_t i = 0; i < int(mat.rows()) && isIdentity; i++)
97   Записывает в isIdentity значение (mat.valuePtr()[i] == T(1) && mat.innerIndexPtr()[i] == i)
99 Возвращает isIdentity
```

<a id="sym-499545"></a>

## CrossProductMatrix

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/math/Math.h, строка 111 · function

```
Eigen::Matrix<T,3,3> CrossProductMatrix(const Eigen::Vector<T,3> & vec)
```

AST · строки 111–124

```
113 Объявляет — Eigen::Matrix<T, 3, 3> mat;
114 Записывает в mat.coeffRef(0, 0) значение 0
115 Записывает в mat.coeffRef(1, 0) значение vec[2]
116 Записывает в mat.coeffRef(2, 0) значение -vec[1]
117 Записывает в mat.coeffRef(0, 1) значение -vec[2]
118 Записывает в mat.coeffRef(1, 1) значение 0
119 Записывает в mat.coeffRef(2, 1) значение vec[0]
120 Записывает в mat.coeffRef(0, 2) значение vec[1]
121 Записывает в mat.coeffRef(1, 2) значение -vec[0]
122 Записывает в mat.coeffRef(2, 2) значение 0
123 Возвращает mat
```

<a id="sym-499546"></a>

## AddSparseMatricesAndPadColumns

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/math/Math.h, строка 135 · function

```
SparseMatrix<T> AddSparseMatricesAndPadColumns(const SparseMatrix<T> & A,const SparseMatrix<T> & B,bool squeeze)
```

AST · строки 135–239

```
137 Операция — static_assert(SparseMatrix<T>::IsRowMajor);
138 Вызывает CARBON_PRECONDITION(A.rows() == B.rows(), "number of rows of matrix A and B need to match, but {} != {}", A.rows(), B.rows())
139 Вызывает CARBON_PRECONDITION(A.isCompressed(), "A needs to be compressed")
140 Вызывает CARBON_PRECONDITION(B.isCompressed(), "B needs to be compressed")
142 Объявляет — const int rows = int(A.rows());
143 Объявляет — const int cols = std::max<int>(int(A.cols()), int(B.cols()));
146 Если (A.nonZeros() == 0)
148   Объявляет — SparseMatrix<T> output = B;
149   Вызывает output.conservativeResize(rows, cols)
150   Если (squeeze)
150     Вызывает output.data().squeeze()
151   Возвращает output
153 Если (B.nonZeros() == 0)
155   Объявляет — SparseMatrix<T> output = A;
156   Вызывает output.conservativeResize(rows, cols)
157   Если (squeeze)
157     Вызывает output.data().squeeze()
158   Возвращает output
162 Объявляет — const int maxNonZeros = int(std::min<uint64_t>(uint64_t(A.nonZeros() + B.nonZeros()), uint64_t(rows) * uint64_t(cols)));
164 Вызывает CARBON_PRECONDITION(rows > 0, "number of rows needs to be positive")
165 Вызывает CARBON_PRECONDITION(cols > 0, "number of columns needs to be positive")
166 Вызывает CARBON_PRECONDITION(maxNonZeros > 0, "number of maximum of nonzeros needs to be positive")
168 Объявляет — SparseMatrix<T> output(rows, cols);
169 Вызывает output.resizeNonZeros(maxNonZeros)
171 Объявляет — const int* aRowIndices = A.outerIndexPtr();
172 Объявляет — const int* bRowIndices = B.outerIndexPtr();
173 Объявляет — const int* aColIndices = A.innerIndexPtr();
174 Объявляет — const int* bColIndices = B.innerIndexPtr();
175 Объявляет — const T* aValues = A.valuePtr();
176 Объявляет — const T* bValues = B.valuePtr();
178 Объявляет — int* outputRowIndices = output.outerIndexPtr();
179 Объявляет — int* outputColIndices = output.innerIndexPtr();
180 Объявляет — T* outputValues = output.valuePtr();
181 Объявляет — int outputCurrIndex = 0;
183 Цикл — for (int r = 0; r < rows; r++)
185   Записывает в outputRowIndices[r] значение outputCurrIndex
186   Объявляет — const int startA = aRowIndices[r];
187   Объявляет — const int endA = aRowIndices[r + 1];
188   Объявляет — const int startB = bRowIndices[r];
189   Объявляет — const int endB = bRowIndices[r + 1];
190   Объявляет — int currA = startA;
191   Объявляет — int currB = startB;
192   Цикл с условием — while (currA < endA && currB < endB)
194     Объявляет — const int aColIndex = aColIndices[currA];
195     Объявляет — const int bColIndex = bColIndices[currB];
196     Если (aColIndex == bColIndex)
198       Записывает в outputColIndices[outputCurrIndex] значение aColIndex
199       Записывает в outputValues[outputCurrIndex] значение aValues[currA] + bValues[currB]
200       Операция — currA++
201       Операция — currB++
203     Иначе
203       Если (aColIndex < bColIndex)
205         Записывает в outputColIndices[outputCurrIndex] значение aColIndex
206         Записывает в outputValues[outputCurrIndex] значение aValues[currA]
207         Операция — currA++
209       Иначе
211         Записывает в outputColIndices[outputCurrIndex] значение bColIndex
212         Записывает в outputValues[outputCurrIndex] значение bValues[currB]
213         Операция — currB++
215     Операция — outputCurrIndex++
217   Если (currA < endA)
219     Объявляет — const int restOfA = endA - currA;
220     Вызывает memcpy(outputColIndices + outputCurrIndex, aColIndices + currA, restOfA * sizeof(int))
221     Вызывает memcpy(outputValues + outputCurrIndex, aValues + currA, restOfA * sizeof(T))
222     Обновляет outputCurrIndex операцией += с restOfA
223     Записывает в currA значение endA
225   Если (currB < endB)
227     Объявляет — const int restOfB = endB - currB;
228     Вызывает memcpy(outputColIndices + outputCurrIndex, bColIndices + currB, restOfB * sizeof(int))
229     Вызывает memcpy(outputValues + outputCurrIndex, bValues + currB, restOfB * sizeof(T))
230     Обновляет outputCurrIndex операцией += с restOfB
231     Записывает в currB значение endB
234 Записывает в outputRowIndices[rows] значение outputCurrIndex
236 Если (squeeze)
236   Вызывает output.data().squeeze()
238 Возвращает output
```

<a id="sym-499547"></a>

## RepeatRowsOfSparseMatrix

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/math/Math.h, строка 249 · function

```
void RepeatRowsOfSparseMatrix(const SparseMatrix<T> & A,SparseMatrix<T> & output,int n)
```

AST · строки 249–309

```
251 Операция — static_assert(SparseMatrix<T>::IsRowMajor);
252 Вызывает CARBON_PRECONDITION(A.isCompressed(), "A needs to be compressed")
254 Объявляет — const int rows = int(A.rows());
255 Объявляет — const int cols = int(A.cols());
256 Объявляет — const int nonZeros = int(A.nonZeros());
258 Вызывает output.resize(rows * n, cols)
259 Вызывает output.setZero()
260 Вызывает output.makeCompressed()
262 Если ((nonZeros == 0) || (n == 0))
264   Завершает вызов без значения
267 Вызывает output.resizeNonZeros(n * nonZeros)
269 Объявляет — const int* aRowIndices = A.outerIndexPtr();
270 Объявляет — const int* aColIndices = A.innerIndexPtr();
271 Объявляет — const T* aValues = A.valuePtr();
273 Объявляет — int* outputRowIndices = output.outerIndexPtr();
274 Объявляет — int* outputColIndices = output.innerIndexPtr();
275 Объявляет — T* outputValues = output.valuePtr();
278 Если (n > 0)
280   Вызывает memcpy(outputValues, aValues, sizeof(T) * nonZeros)
281   Вызывает memcpy(outputColIndices, aColIndices, sizeof(int) * nonZeros)
283   Объявляет — int copiedTiles = 1;
284   Цикл с условием — while (copiedTiles < n)
286     Объявляет — const int tilesToCopy = n - copiedTiles;
287     Объявляет — const int toCopy = std::min<int>(tilesToCopy, copiedTiles);
288     Вызывает memcpy(outputValues + copiedTiles * nonZeros, outputValues, sizeof(T) * nonZeros * toCopy)
289     Вызывает memcpy(outputColIndices + copiedTiles * nonZeros, outputColIndices, sizeof(int) * nonZeros * toCopy)
290     Обновляет copiedTiles операцией += с toCopy
300 Цикл — for (int i = 0; i < n; i++)
302   Цикл — for (int j = 0; j < rows; j++)
304     Записывает в outputRowIndices[i * rows + j] значение aRowIndices[j] + i * nonZeros
308 Записывает в outputRowIndices[n * rows] значение n * nonZeros
```

<a id="sym-499548"></a>

## ConcatenateSparseMatricesAlongRowDimension

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/math/Math.h, строка 317 · function

```
void ConcatenateSparseMatricesAlongRowDimension(const std::vector<std::reference_wrapper<const SparseMatrix<T>>> & inputs,SparseMatrix<T> & output)
```

AST · строки 317–396

```
319 Операция — static_assert(SparseMatrix<T>::IsRowMajor);
321 Если (inputs.size() == 0)
323   Записывает в output значение SparseMatrix<T>()
324   Завершает вызов без значения
326 Иначе
326   Если (inputs.size() == 1)
328     Записывает в output значение inputs[0]
330   Иначе
332     Объявляет — int totalRows = 0;
333     Объявляет — int totalNonZeros = 0;
334     Объявляет — const int cols = int(inputs.front().get().cols());
335     Цикл — for (int i = 0; i < int(inputs.size()); i++)
337       Вызывает CARBON_PRECONDITION(inputs[i].get().cols() == cols, "all inputs need to have the same number of columns")
338       Обновляет totalRows операцией += с int(inputs[i].get().rows())
339       Обновляет totalNonZeros операцией += с int(inputs[i].get().nonZeros())
343     Вызывает output.resize(totalRows, cols)
344     Вызывает output.resizeNonZeros(totalNonZeros)
345     Вызывает CARBON_POSTCONDITION(output.isCompressed(), "output needs to be compressed")
347     Объявляет — int* outputRowIndices = output.outerIndexPtr();
348     Объявляет — int* outputColIndices = output.innerIndexPtr();
349     Объявляет — T* outputValues = output.valuePtr();
350     Объявляет — int outputCurrIndex = 0;
351     Объявляет — int outputRowIndex = 0;
354     Цикл — for (int i = 0; i < int(inputs.size()); i++)
356       Объявляет — const SparseMatrix<T>& input = inputs[i].get();
358       Объявляет — const int* inputRowIndices = input.outerIndexPtr();
359       Объявляет — const int* inputRowNumNonZeros = input.innerNonZeroPtr();
360       Объявляет — const int* inputColIndices = input.innerIndexPtr();
361       Объявляет — const T* inputValues = input.valuePtr();
363       Если (input.isCompressed())
366         Объявляет — const int numElements = int(input.nonZeros());
367         Вызывает memcpy(outputColIndices + outputCurrIndex, inputColIndices, numElements * sizeof(int))
368         Вызывает memcpy(outputValues + outputCurrIndex, inputValues, numElements * sizeof(T))
371         Цикл — for (int r = 0; r < input.rows(); r++)
373           Записывает в outputRowIndices[outputRowIndex++] значение outputCurrIndex + inputRowIndices[r]
375         Обновляет outputCurrIndex операцией += с int(input.nonZeros())
377       Иначе
380         Цикл — for (int r = 0; r < input.rows(); r++)
382           Объявляет — const int numElements = inputRowNumNonZeros[r];
383           Вызывает memcpy(outputColIndices + outputCurrIndex, inputColIndices + inputRowIndices[r], numElements * sizeof(int))
384           Вызывает memcpy(outputValues + outputCurrIndex, inputValues + inputRowIndices[r], numElements * sizeof(T))
386           Записывает в outputRowIndices[outputRowIndex++] значение outputCurrIndex
387           Обновляет outputCurrIndex операцией += с numElements
392     Вызывает CARBON_ASSERT(outputRowIndex == totalRows, "row index increment needs to match total number of rows")
393     Записывает в outputRowIndices[outputRowIndex] значение outputCurrIndex
394     Вызывает CARBON_ASSERT(outputCurrIndex == totalNonZeros, "element index increment needs to match total number of nonzeros")
```

<a id="sym-499549"></a>

## RowGather

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/math/Math.h, строка 404 · function

```
SparseMatrix<T> RowGather(const SparseMatrix<T> & inSparse,const Eigen::VectorX<int> & blockIndices,int blockSize=1)
```

AST · строки 404–454

```
406 Операция — static_assert(SparseMatrix<T>::IsRowMajor);
407 Вызывает CARBON_PRECONDITION(inSparse.isCompressed(), "input matrix needs to be compressed")
409 Объявляет — const int numRows = int(blockIndices.size()) * blockSize;
410 Объявляет — SparseMatrix<T> outSparse(numRows, inSparse.cols());
411 Объявляет — int totalNonZeros = 0;
412 Если (inSparse.nonZeros() > 0)
415   Объявляет — const int* inputRowIndices = inSparse.outerIndexPtr();
416   Объявляет — const int* inputColIndices = inSparse.innerIndexPtr();
417   Объявляет — const int* inputRowNumNonZeros = inSparse.innerNonZeroPtr();
418   Объявляет — const T* inputValues = inSparse.valuePtr();
420   Цикл — for (int i = 0; i < int(blockIndices.size()); i++)
422     Объявляет — const int blockIdx = blockIndices[i];
423     Цикл — for (int k = 0; k < blockSize; k++)
425       Объявляет — const int inIdx = blockIdx * blockSize + k;
426       Объявляет — const int nonZerosInRow = (inSparse.isCompressed() ? (inputRowIndices[inIdx + 1] - inputRowIndices[inIdx]) : inputRowNumNonZeros[inIdx]);
427       Обновляет totalNonZeros операцией += с nonZerosInRow
430   Вызывает outSparse.resizeNonZeros(totalNonZeros)
431   Объявляет — int* outputRowIndices = outSparse.outerIndexPtr();
432   Объявляет — int* outputColIndices = outSparse.innerIndexPtr();
433   Объявляет — T* outputValues = outSparse.valuePtr();
434   Объявляет — int counter = 0;
435   Цикл — for (int i = 0; i < int(blockIndices.size()); i++)
437     Объявляет — const int blockIdx = blockIndices[i];
438     Цикл — for (int k = 0; k < blockSize; k++)
440       Объявляет — const int inIdx = blockIdx * blockSize + k;
441       Объявляет — const int outIdx = i * blockSize + k;
442       Записывает в outputRowIndices[outIdx] значение counter
443       Объявляет — const int nonZerosInRow = (inSparse.isCompressed() ? (inputRowIndices[inIdx + 1] - inputRowIndices[inIdx]) : inputRowNumNonZeros[inIdx]);
444       Вызывает memcpy(outputColIndices + counter, inputColIndices + inputRowIndices[inIdx], sizeof(int) * nonZerosInRow)
445       Вызывает memcpy(outputValues + counter, inputValues + inputRowIndices[inIdx], sizeof(T) * nonZerosInRow)
446       Обновляет counter операцией += с nonZerosInRow
449   Вызывает CARBON_ASSERT(counter == totalNonZeros, "counter increment needs to match total number of nonzeros")
450   Записывает в outputRowIndices[numRows] значение counter
453 Возвращает outSparse
```

<a id="sym-499550"></a>

## RowScatter

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/math/Math.h, строка 462 · function

```
SparseMatrix<T> RowScatter(const SparseMatrix<T> & inSparse,const int outputRows,const Eigen::VectorX<int> & blockIndices,int blockSize=1)
```

AST · строки 462–506

```
464 Объявляет — SparseMatrix<T> outSparse(outputRows, inSparse.cols());
465 Объявляет — const int totalNonZeros = int(inSparse.nonZeros());
466 Если (totalNonZeros > 0)
468   Вызывает outSparse.resizeNonZeros(totalNonZeros)
470   Объявляет — const int* inputRowIndices = inSparse.outerIndexPtr();
471   Объявляет — const int* inputColIndices = inSparse.innerIndexPtr();
472   Объявляет — const int* inputRowNumNonZeros = inSparse.innerNonZeroPtr();
473   Объявляет — const T* inputValues = inSparse.valuePtr();
475   Объявляет — int* outputRowIndices = outSparse.outerIndexPtr();
476   Объявляет — int* outputColIndices = outSparse.innerIndexPtr();
477   Объявляет — T* outputValues = outSparse.valuePtr();
479   Объявляет — int counter = 0;
480   Объявляет — int currentRowIndex = 0;
481   Цикл — for (int i = 0; i < int(blockIndices.size()); i++)
483     Объявляет — const int blockIdx = blockIndices[i];
484     Цикл — for (int k = 0; k < blockSize; k++)
486       Объявляет — const int inIdx = i * blockSize + k;
487       Объявляет — const int outIdx = blockIdx * blockSize + k;
488       Цикл с условием — while (currentRowIndex <= outIdx)
490         Записывает в outputRowIndices[currentRowIndex++] значение counter
492       Объявляет — const int nonZerosInRow = (inSparse.isCompressed() ? (inputRowIndices[inIdx + 1] - inputRowIndices[inIdx]) : inputRowNumNonZeros[inIdx]);
493       Вызывает memcpy(outputColIndices + counter, inputColIndices + inputRowIndices[inIdx], sizeof(int) * nonZerosInRow)
494       Вызывает memcpy(outputValues + counter, inputValues + inputRowIndices[inIdx], sizeof(T) * nonZerosInRow)
495       Обновляет counter операцией += с nonZerosInRow
498   Вызывает CARBON_ASSERT(counter == totalNonZeros, "counter increment needs to match total number of nonzeros")
499   Цикл с условием — while (currentRowIndex <= outputRows)
501     Записывает в outputRowIndices[currentRowIndex++] значение counter
505 Возвращает outSparse
```

<a id="sym-499551"></a>

## ColGather

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/math/Math.h, строка 514 · function

```
SparseMatrix<T> ColGather(const SparseMatrix<T> & inSparse,const Eigen::VectorX<int> & blockIndices,int blockSize=1)
```

AST · строки 514–523

```
516 Операция — static_assert(SparseMatrix<T>::IsRowMajor);
517 Вызывает CARBON_PRECONDITION(inSparse.isCompressed(), "input matrix needs to be compressed")
520 Объявляет — SparseMatrix<T> inSparseT = inSparse.transpose();
521 Объявляет — SparseMatrix<T> outSparse = RowGather(inSparseT, blockIndices, blockSize).transpose();
522 Возвращает outSparse
```

<a id="sym-499552"></a>

## ColScatter

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/math/Math.h, строка 531 · function

```
SparseMatrix<T> ColScatter(const SparseMatrix<T> & inSparse,const int outputCols,const Eigen::VectorX<int> & blockIndices,int blockSize=1)
```

AST · строки 531–540

```
533 Операция — static_assert(SparseMatrix<T>::IsRowMajor);
534 Вызывает CARBON_PRECONDITION(inSparse.isCompressed(), "input matrix needs to be compressed")
537 Объявляет — SparseMatrix<T> inSparseT = inSparse.transpose();
538 Объявляет — SparseMatrix<T> outSparse = RowScatter(inSparseT, outputCols, blockIndices, blockSize).transpose();
539 Возвращает outSparse
```

<a id="sym-499553"></a>

## DiscardEmptyInnerDimensions

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/math/Math.h, строка 547 · function

```
void DiscardEmptyInnerDimensions(Eigen::SparseMatrix<_Scalar,_Options,_StorageIndex> & sparse,Eigen::Matrix<int,-1,1> & indices)
```

AST · строки 547–598

```
550 Вызывает CARBON_PRECONDITION(sparse.isCompressed(), "input matrix needs to be compressed")
551 Объявляет — const int outerSize = int(sparse.outerSize());
552 Объявляет — const int innerSize = int(sparse.innerSize());
553 Вызывает indices.resize(outerSize)
555 Объявляет — int newOuterIndex = 0;
556 Цикл — for (int outerIndex = 0; outerIndex < outerSize; outerIndex++)
558   Объявляет — const int numInnerNonZeros = int(sparse.outerIndexPtr()[outerIndex + 1] - sparse.outerIndexPtr()[outerIndex]);
559   Если (numInnerNonZeros > 0)
561     Записывает в indices[outerIndex] значение newOuterIndex++
563   Иначе
565     Записывает в indices[outerIndex] значение -1
568 Объявляет — const int newOuterSize = newOuterIndex;
570 Если (newOuterSize < outerSize)
573   Объявляет — Eigen::SparseMatrix<_Scalar, _Options, _StorageIndex> newSparse;
574   Если (newSparse.IsRowMajor)
576     Вызывает newSparse.resize(newOuterSize, innerSize)
578   Иначе
580     Вызывает newSparse.resize(innerSize, newOuterSize)
582   Вызывает newSparse.resizeNonZeros(sparse.nonZeros())
584   Вызывает memcpy(newSparse.valuePtr(), sparse.valuePtr(), sizeof(_Scalar) * sparse.nonZeros())
585   Вызывает memcpy(newSparse.innerIndexPtr(), sparse.innerIndexPtr(), sizeof(_StorageIndex) * sparse.nonZeros())
586   Цикл — for (int outerIndex = 0; outerIndex < outerSize; outerIndex++)
588     Записывает в newOuterIndex значение indices[outerIndex]
589     Если (newOuterIndex >= 0)
591       Записывает в newSparse.outerIndexPtr()[newOuterIndex] значение sparse.outerIndexPtr()[outerIndex]
594   Записывает в newSparse.outerIndexPtr()[newOuterSize] значение sparse.outerIndexPtr()[outerSize]
596   Вызывает sparse.swap(newSparse)
```

<a id="sym-499554"></a>

## Dense2Sparse

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/math/Math.h, строка 605 · function

```
void Dense2Sparse(const Eigen::Matrix<T,-1,-1,Eigen::RowMajor> & dense,SparseMatrix<T> & sparse,int rowOffset,int colOffset)
```

AST · строки 605–623

```
607 Вызывает sparse.resize(dense.rows() + rowOffset, dense.cols() + colOffset)
608 Вызывает sparse.resizeNonZeros(dense.rows() * dense.cols())
609 Цикл — for (int i = 0; i < int(dense.rows()); ++i)
611   Записывает в sparse.outerIndexPtr()[i + rowOffset] значение i * int(dense.cols())
613 Записывает в sparse.outerIndexPtr()[dense.rows() + rowOffset] значение int(dense.rows() * dense.cols())
614 Цикл — for (int i = 0; i < int(dense.cols()); ++i)
616   Записывает в sparse.innerIndexPtr()[i] значение colOffset + i
618 Цикл — for (int i = 0; i < int(dense.rows()); ++i)
620   Вызывает memcpy(sparse.innerIndexPtr() + i * int(dense.cols()), sparse.innerIndexPtr(), sizeof(int) * int(dense.cols()))
622 Вызывает memcpy(sparse.valuePtr(), dense.data(), sizeof(T) * dense.rows() * dense.cols())
```

<a id="sym-499555"></a>

## NumNonzerosForRow

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/math/Math.h, строка 626 · function

```
int NumNonzerosForRow(const SparseMatrix<T> & smat,int row)
```

AST · строки 626–626

```
626 Возвращает (smat.outerIndexPtr()[row + 1] - smat.outerIndexPtr()[row])
```

<a id="sym-499556"></a>

## PCG::PCG

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/math/PCG.h, строка 20 · function

```
PCG::PCG(int size=0,const std::shared_ptr<TaskThreadPool> & threadPool=TaskThreadPool::GlobalInstance (false))
```

AST · строки 20–24

```
21 Инициализирует — : m_xrpqzc(size, 6) , m_threadPool(threadPool)
23 Пустое тело функции.
```

<a id="sym-499557"></a>

## PCG::Solve

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/math/PCG.h, строка 27 · function

```
Eigen::Ref<Eigen::VectorX<T>> PCG::Solve(int iterations,const MatrixType & A,const Eigen::VectorX<T> & rhs,const Eigen::VectorX<T> & xInit)
```

AST · строки 27–89

```
29 Объявляет — const int size = (int)A.cols();
30 Если ((int)m_xrpqzc.rows() != size)
31   Вызывает m_xrpqzc.resize(size, 6)
34 Записывает в c() значение Eigen::DiagonalPreconditioner<T>(A).solve(Eigen::VectorX<T>::Ones(A.cols()))
36 Если (xInit.size() > 0)
37   Если (xInit.size() != x().size())
38     Вызывает CARBON_CRITICAL("invalid size for initial x: {} instead of {}", xInit.size(), x().size())
40   Записывает в x() значение xInit
42   Вызывает ParallelNoAliasGEMV<T>(r(), A, x(), m_threadPool.get())
43   Записывает в r() значение rhs - r()
44 Иначе
45   Вызывает x().setZero()
46   Записывает в r() значение rhs
49 Объявляет — const T bNormSquared = rhs.squaredNorm();
50 Если (bNormSquared == 0)
52   Возвращает x()
54 Объявляет — T residualNormSquared = r().squaredNorm();
55 Записывает в z() значение c().array() * r().array()
56 Записывает в p() значение z()
57 Объявляет — T delta = r().dot(p());
59 Записывает в m_tolError значение T(1)
60 Записывает в m_resError значение sqrt(residualNormSquared)
61 Объявляет — const T threshold = std::max<T>(std::numeric_limits<T>::min(), bNormSquared * std::numeric_limits<T>::epsilon() * std::numeric_limits<T>::epsilon());
63 Если (residualNormSquared < threshold)
64   Возвращает x()
67 Цикл — for (int iter = 0; iter < iterations; ++iter)
69   Вызывает ParallelNoAliasGEMV<T>(q(), A, p(), m_threadPool.get())
70   Объявляет — T alpha = delta / p().dot(q());
71   Обновляет x() операцией += с alpha * p()
72   Обновляет r() операцией -= с alpha * q()
73   Записывает в residualNormSquared значение r().squaredNorm()
74   Если (residualNormSquared < threshold)
75     Записывает в m_tolError значение sqrt(residualNormSquared / bNormSquared)
76     Записывает в m_resError значение sqrt(residualNormSquared)
77     Выходит из ближайшего цикла или switch — break;
79   Записывает в z() значение c().array() * r().array()
80   Объявляет — T deltaOld = delta;
81   Записывает в delta значение r().dot(z())
82   Объявляет — T beta = delta / deltaOld;
83   Записывает в p() значение z() + beta * p()
84   Записывает в m_tolError значение sqrt(residualNormSquared / bNormSquared)
85   Записывает в m_resError значение sqrt(residualNormSquared)
88 Возвращает x()
```

<a id="sym-499558"></a>

## PCG::x

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/math/PCG.h, строка 91 · function

```
Eigen::Ref<Eigen::VectorX<T>> PCG::x()
```

Возвращает результат m_xrpqzc.col с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–91

```
91 Возвращает m_xrpqzc.col(0)
```

<a id="sym-499559"></a>

## PCG::r

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/math/PCG.h, строка 92 · function

```
Eigen::Ref<Eigen::VectorX<T>> PCG::r()
```

Возвращает результат m_xrpqzc.col с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–92

```
92 Возвращает m_xrpqzc.col(1)
```

<a id="sym-499560"></a>

## PCG::p

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/math/PCG.h, строка 93 · function

```
Eigen::Ref<Eigen::VectorX<T>> PCG::p()
```

Возвращает результат m_xrpqzc.col с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–93

```
93 Возвращает m_xrpqzc.col(2)
```

<a id="sym-499561"></a>

## PCG::q

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/math/PCG.h, строка 94 · function

```
Eigen::Ref<Eigen::VectorX<T>> PCG::q()
```

Возвращает результат m_xrpqzc.col с аргументами 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–94

```
94 Возвращает m_xrpqzc.col(3)
```

<a id="sym-499562"></a>

## PCG::z

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/math/PCG.h, строка 95 · function

```
Eigen::Ref<Eigen::VectorX<T>> PCG::z()
```

Возвращает результат m_xrpqzc.col с аргументами 4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–95

```
95 Возвращает m_xrpqzc.col(4)
```

<a id="sym-499563"></a>

## PCG::c

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/math/PCG.h, строка 96 · function

```
Eigen::Ref<Eigen::VectorX<T>> PCG::c()
```

Возвращает результат m_xrpqzc.col с аргументами 5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–96

```
96 Возвращает m_xrpqzc.col(5)
```

<a id="sym-499564"></a>

## PCG::x

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/math/PCG.h, строка 98 · function

```
Eigen::Ref<const Eigen::VectorX<T>> PCG::x() const
```

Возвращает результат m_xrpqzc.col с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–98

```
98 Возвращает m_xrpqzc.col(0)
```

<a id="sym-499565"></a>

## PCG::r

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/math/PCG.h, строка 99 · function

```
Eigen::Ref<const Eigen::VectorX<T>> PCG::r() const
```

Возвращает результат m_xrpqzc.col с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–99

```
99 Возвращает m_xrpqzc.col(1)
```

<a id="sym-499566"></a>

## PCG::p

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/math/PCG.h, строка 100 · function

```
Eigen::Ref<const Eigen::VectorX<T>> PCG::p() const
```

Возвращает результат m_xrpqzc.col с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–100

```
100 Возвращает m_xrpqzc.col(2)
```

<a id="sym-499567"></a>

## PCG::q

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/math/PCG.h, строка 101 · function

```
Eigen::Ref<const Eigen::VectorX<T>> PCG::q() const
```

Возвращает результат m_xrpqzc.col с аргументами 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–101

```
101 Возвращает m_xrpqzc.col(3)
```

<a id="sym-499568"></a>

## PCG::z

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/math/PCG.h, строка 102 · function

```
Eigen::Ref<const Eigen::VectorX<T>> PCG::z() const
```

Возвращает результат m_xrpqzc.col с аргументами 4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–102

```
102 Возвращает m_xrpqzc.col(4)
```

<a id="sym-499569"></a>

## PCG::c

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/math/PCG.h, строка 103 · function

```
Eigen::Ref<const Eigen::VectorX<T>> PCG::c() const
```

Возвращает результат m_xrpqzc.col с аргументами 5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–103

```
103 Возвращает m_xrpqzc.col(5)
```

<a id="sym-499570"></a>

## PCG::TolError

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/math/PCG.h, строка 105 · function

```
const T PCG::TolError() const
```

AST · строки 105–105

```
105 Возвращает m_tolError
```

<a id="sym-499571"></a>

## PCG::ResError

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/math/PCG.h, строка 106 · function

```
const T PCG::ResError() const
```

AST · строки 106–106

```
106 Возвращает m_resError
```

<a id="sym-499572"></a>

## PCG::Result

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/math/PCG.h, строка 107 · function

```
Eigen::Ref<const Eigen::VectorX<T>> PCG::Result() const
```

Возвращает результат x без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–107

```
107 Возвращает x()
```

<a id="sym-499573"></a>

## ParallelPCG::ParallelPCG

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/math/PCG.h, строка 134 · function

```
ParallelPCG::ParallelPCG(const std::shared_ptr<TaskThreadPool> & threadPool)
```

AST · строки 134–139

```
135 Инициализирует — : m_threadPool(threadPool)
136 Если (!m_threadPool)
137   Вызывает CARBON_CRITICAL("parallel pcg requires a thread pool")
```

<a id="sym-499574"></a>

## ParallelPCG::Solve

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/math/PCG.h, строка 142 · function

```
Eigen::Ref<Eigen::VectorX<T>> ParallelPCG::Solve(int iterations,const CGProblem & problem,const Eigen::VectorX<T> & xInit=Eigen::VectorX<T> ())
```

AST · строки 142–231

```
144 Объявляет — const int size = (int)problem.Rhs().size();
145 Если ((int)m_xrpzc.rows() != size)
146   Вызывает m_xrpzc.resize(size, 5)
148 Если ((int)m_qs.cols() != problem.NumSegments() || (int)m_qs.rows() != size)
149   Вызывает m_qs.resize(size, problem.NumSegments())
152 Записывает в c() значение problem.DiagonalPreconditioner()
154 Если (xInit.size() > 0)
155   Если (xInit.size() != x().size())
156     Вызывает CARBON_CRITICAL("invalid size for initial x: {} instead of {}", xInit.size(), x().size())
158   Записывает в x() значение xInit
160   Объявляет — TaskFutures taskFutures;
161   Цикл — for (int i = 0; i < problem.NumSegments(); ++i)
162     Вызывает taskFutures.Add(m_threadPool->AddTask(std::bind([&](int segmentId) { problem.MatrixMultiply(q(segmentId), segmentId, x()); }, i)))
166   Вызывает taskFutures.Wait()
167   Цикл — for (int segmentId = 1; segmentId < problem.NumSegments(); ++segmentId)
168     Обновляет q(0) операцией += с q(segmentId)
170   Записывает в r() значение problem.Rhs() - q(0)
171 Иначе
172   Вызывает x().setZero()
173   Записывает в r() значение problem.Rhs()
177 Объявляет — const T bNormSquared = problem.Rhs().squaredNorm();
178 Если (bNormSquared == 0)
180   Возвращает x()
183 Объявляет — T residualNormSquared = r().squaredNorm();
185 Записывает в m_tolError значение T(1)
186 Записывает в m_resError значение sqrt(residualNormSquared)
188 Объявляет — const T threshold = std::max<T>(std::numeric_limits<T>::min(), bNormSquared * std::numeric_limits<T>::epsilon() * std::numeric_limits<T>::epsilon());
190 Если (residualNormSquared < threshold)
191   Возвращает x()
194 Записывает в z() значение c().array() * r().array()
195 Записывает в p() значение z()
196 Объявляет — T delta = r().dot(p());
198 Цикл — for (int iter = 0; iter < iterations; ++iter)
201   Объявляет — TaskFutures taskFutures;
202   Цикл — for (int i = 0; i < problem.NumSegments(); ++i)
203     Вызывает taskFutures.Add(m_threadPool->AddTask(std::bind([&](int segmentId) { problem.MatrixMultiply(q(segmentId), segmentId, p()); }, i)))
207   Вызывает taskFutures.Wait()
208   Цикл — for (int segmentId = 1; segmentId < problem.NumSegments(); ++segmentId)
209     Обновляет q(0) операцией += с q(segmentId)
212   Объявляет — T alpha = delta / p().dot(q(0));
213   Обновляет x() операцией += с alpha * p()
214   Обновляет r() операцией -= с alpha * q(0)
215   Записывает в residualNormSquared значение r().squaredNorm()
216   Если (residualNormSquared < threshold)
217     Записывает в m_tolError значение sqrt(residualNormSquared / bNormSquared)
218     Записывает в m_resError значение sqrt(residualNormSquared)
219     Выходит из ближайшего цикла или switch — break;
221   Записывает в z() значение c().array() * r().array()
222   Объявляет — T deltaOld = delta;
223   Записывает в delta значение r().dot(z())
224   Объявляет — T beta = delta / deltaOld;
225   Записывает в p() значение z() + beta * p()
226   Записывает в m_tolError значение sqrt(residualNormSquared / bNormSquared)
227   Записывает в m_resError значение sqrt(residualNormSquared)
230 Возвращает x()
```

<a id="sym-499575"></a>

## ParallelPCG::Solve::__anon42969d290102

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/math/PCG.h, строка 162 · function

```
ParallelPCG::Solve::__anon42969d290102(int segmentId)
```

Лямбда AST · строки 162–164

```
162 Захват лямбды — [&]
163 Вызывает problem.MatrixMultiply(q(segmentId), segmentId, x())
```

<a id="sym-499576"></a>

## ParallelPCG::Solve::__anon42969d290202

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/math/PCG.h, строка 203 · function

```
ParallelPCG::Solve::__anon42969d290202(int segmentId)
```

Лямбда AST · строки 203–205

```
203 Захват лямбды — [&]
204 Вызывает problem.MatrixMultiply(q(segmentId), segmentId, p())
```

<a id="sym-499577"></a>

## ParallelPCG::x

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/math/PCG.h, строка 233 · function

```
Eigen::Ref<Eigen::VectorX<T>> ParallelPCG::x()
```

Возвращает результат m_xrpzc.col с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 233–233

```
233 Возвращает m_xrpzc.col(0)
```

<a id="sym-499578"></a>

## ParallelPCG::r

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/math/PCG.h, строка 234 · function

```
Eigen::Ref<Eigen::VectorX<T>> ParallelPCG::r()
```

Возвращает результат m_xrpzc.col с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 234–234

```
234 Возвращает m_xrpzc.col(1)
```

<a id="sym-499579"></a>

## ParallelPCG::p

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/math/PCG.h, строка 235 · function

```
Eigen::Ref<Eigen::VectorX<T>> ParallelPCG::p()
```

Возвращает результат m_xrpzc.col с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 235–235

```
235 Возвращает m_xrpzc.col(2)
```

<a id="sym-499580"></a>

## ParallelPCG::z

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/math/PCG.h, строка 236 · function

```
Eigen::Ref<Eigen::VectorX<T>> ParallelPCG::z()
```

Возвращает результат m_xrpzc.col с аргументами 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 236–236

```
236 Возвращает m_xrpzc.col(3)
```

<a id="sym-499581"></a>

## ParallelPCG::c

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/math/PCG.h, строка 237 · function

```
Eigen::Ref<Eigen::VectorX<T>> ParallelPCG::c()
```

Возвращает результат m_xrpzc.col с аргументами 4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 237–237

```
237 Возвращает m_xrpzc.col(4)
```

<a id="sym-499582"></a>

## ParallelPCG::x

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/math/PCG.h, строка 239 · function

```
Eigen::Ref<const Eigen::VectorX<T>> ParallelPCG::x() const
```

Возвращает результат m_xrpzc.col с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 239–239

```
239 Возвращает m_xrpzc.col(0)
```

<a id="sym-499583"></a>

## ParallelPCG::r

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/math/PCG.h, строка 240 · function

```
Eigen::Ref<const Eigen::VectorX<T>> ParallelPCG::r() const
```

Возвращает результат m_xrpzc.col с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 240–240

```
240 Возвращает m_xrpzc.col(1)
```

<a id="sym-499584"></a>

## ParallelPCG::p

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/math/PCG.h, строка 241 · function

```
Eigen::Ref<const Eigen::VectorX<T>> ParallelPCG::p() const
```

Возвращает результат m_xrpzc.col с аргументами 2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 241–241

```
241 Возвращает m_xrpzc.col(2)
```

<a id="sym-499585"></a>

## ParallelPCG::z

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/math/PCG.h, строка 242 · function

```
Eigen::Ref<const Eigen::VectorX<T>> ParallelPCG::z() const
```

Возвращает результат m_xrpzc.col с аргументами 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 242–242

```
242 Возвращает m_xrpzc.col(3)
```

<a id="sym-499586"></a>

## ParallelPCG::c

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/math/PCG.h, строка 243 · function

```
Eigen::Ref<const Eigen::VectorX<T>> ParallelPCG::c() const
```

Возвращает результат m_xrpzc.col с аргументами 4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 243–243

```
243 Возвращает m_xrpzc.col(4)
```

<a id="sym-499587"></a>

## ParallelPCG::q

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/math/PCG.h, строка 245 · function

```
Eigen::Ref<Eigen::VectorX<T>> ParallelPCG::q(int i)
```

Возвращает результат m_qs.col с аргументами i. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 245–245

```
245 Возвращает m_qs.col(i)
```

<a id="sym-499588"></a>

## ParallelPCG::q

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/math/PCG.h, строка 246 · function

```
Eigen::Ref<const Eigen::VectorX<T>> ParallelPCG::q(int i) const
```

Возвращает результат m_qs.col с аргументами i. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 246–246

```
246 Возвращает m_qs.col(i)
```

<a id="sym-499589"></a>

## ParallelPCG::TolError

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/math/PCG.h, строка 248 · function

```
T ParallelPCG::TolError() const
```

AST · строки 248–248

```
248 Возвращает m_tolError
```

<a id="sym-499590"></a>

## ParallelPCG::ResidualError

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/math/PCG.h, строка 249 · function

```
T ParallelPCG::ResidualError() const
```

AST · строки 249–249

```
249 Возвращает m_resError
```

<a id="sym-499591"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/math/ParallelBLAS.h, строка 8 · prototype

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

[Одноимённые определения макроса](macros.md#macro-159)

<a id="sym-499592"></a>

## ParallelNoAliasGEMV

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/math/ParallelBLAS.h, строка 19 · prototype

```
void ParallelNoAliasGEMV(Eigen::Ref<Eigen::Matrix<T,-1,1>,0,Eigen::InnerStride<1>> out,const Eigen::SparseMatrix<T,Eigen::RowMajor> & A,const Eigen::Ref<const Eigen::Matrix<T,-1,1>,0,Eigen::InnerStride<1>> & x,TaskThreadPool * taskThreadPool)
```

[Разбор связанной реализации](symbols-0501.md#sym-500059)

Комментарий исходника

```
! Method to calculate out = A * x for a sparse matrix with explicit multi-threading.
```

<a id="sym-499593"></a>

## ParallelNoAliasGEMV

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/math/ParallelBLAS.h, строка 29 · prototype

```
void ParallelNoAliasGEMV(Eigen::Ref<Eigen::Matrix<T,-1,1>,0,Eigen::InnerStride<1>> out,const Eigen::Ref<const Eigen::Matrix<T,-1,1>,0,Eigen::InnerStride<1>> & b,const Eigen::Ref<const Eigen::Matrix<T,-1,-1,Eigen::RowMajor>,0,Eigen::OuterStride<-1>> & A,const Eigen::Ref<const Eigen::Matrix<T,-1,1>,0,Eigen::InnerStride<1>> & x,TaskThreadPool * taskThreadPool)
```

[Разбор связанной реализации](symbols-0501.md#sym-500057)

Комментарий исходника

```
Method to calculate out = A * x + b with explicit multi-threading. It is only used in case MKL is not available, as MKL will
perform multi-threading for matrix multiplication.
```

<a id="sym-499594"></a>

## ParallelAtALowerAdd

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/math/ParallelBLAS.h, строка 41 · prototype

```
void ParallelAtALowerAdd(Eigen::Ref<Eigen::Matrix<T,-1,-1>> AtA,const Eigen::Ref<const Eigen::Matrix<T,-1,-1,Eigen::RowMajor>,0,Eigen::OuterStride<-1>> & A,TaskThreadPool * taskThreadPool)
```

[Разбор связанной реализации](symbols-0501.md#sym-500061)

Комментарий исходника

```
Method to calculate the lower triangular matrix of AtA with multi-threading. It is only used in case MKL is not available, as MKL will
perform multi-threading for matrix multiplication.
AtA.triangularView<Eigen::Lower>() += A.transpose() * A
```

<a id="sym-499595"></a>

## ParallelAtALowerAdd

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/math/ParallelBLAS.h, строка 51 · prototype

```
void ParallelAtALowerAdd(Eigen::Ref<Eigen::Matrix<T,-1,-1>> AtA,const Eigen::Ref<const Eigen::Matrix<T,-1,-1,Eigen::RowMajor>,0,Eigen::OuterStride<-1>> & A,T scale,TaskThreadPool * taskThreadPool)
```

[Разбор связанной реализации](symbols-0501.md#sym-500063)

Комментарий исходника

```
Method to calculate the lower triangular matrix of scaled AtA with multi-threading. It is only used in case MKL is not available, as MKL will
perform multi-threading for matrix multiplication.
AtA.triangularView<Eigen::Lower>() += scale * A.transpose() * A
```

<a id="sym-499596"></a>

## ParallelAtALower

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/math/ParallelBLAS.h, строка 62 · prototype

```
void ParallelAtALower(Eigen::Ref<Eigen::Matrix<T,-1,-1>> AtA,const Eigen::Ref<const Eigen::Matrix<T,-1,-1,Eigen::RowMajor>,0,Eigen::OuterStride<-1>> & A,TaskThreadPool * taskThreadPool)
```

[Разбор связанной реализации](symbols-0501.md#sym-500065)

Комментарий исходника

```
Method to calculate the lower triangular matrix of AtA with multi-threading. It is only used in case MKL is not available, as MKL will
perform multi-threading for matrix multiplication.
AtA.triangularView<Eigen::Lower>() = A.transpose() * A
```

<a id="sym-499597"></a>

## SparseMatrixInnerBuilder::SparseMatrixInnerBuilder

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/math/SparseMatrixBuilder.h, строка 20 · function

```
SparseMatrixInnerBuilder::SparseMatrixInnerBuilder()
```

AST · строки 20–21

```
21 Пустое тело функции.
```

<a id="sym-499598"></a>

## SparseMatrixInnerBuilder::Init

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/math/SparseMatrixBuilder.h, строка 24 · function

```
void SparseMatrixInnerBuilder::Init(int innerSize)
```

AST · строки 24–30

```
26 Записывает в m_currentCounter значение 0
27 Записывает в m_indexMapping значение Eigen::VectorXi::Constant(innerSize, -1)
28 Вызывает m_innerIndices.resize(innerSize)
29 Вызывает m_values.resize(innerSize)
```

<a id="sym-499599"></a>

## SparseMatrixInnerBuilder::Add

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/math/SparseMatrixBuilder.h, строка 33 · function

```
void SparseMatrixInnerBuilder::Add(int innerIndex,T value)
```

AST · строки 33–48

```
35 Если (m_indexMapping[innerIndex] < 0)
38   Объявляет — int newIndex = m_currentCounter++;
39   Записывает в m_indexMapping[innerIndex] значение newIndex
40   Записывает в m_innerIndices[newIndex] значение innerIndex
41   Записывает в m_values[newIndex] значение value
43 Иначе
46   Обновляет m_values[m_indexMapping[innerIndex]] операцией += с value
```

<a id="sym-499600"></a>

## SparseMatrixInnerBuilder::Size

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/math/SparseMatrixBuilder.h, строка 51 · function

```
int SparseMatrixInnerBuilder::Size() const
```

AST · строки 51–54

```
53 Возвращает m_currentCounter
```

<a id="sym-499601"></a>

## SparseMatrixInnerBuilder::Clear

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/math/SparseMatrixBuilder.h, строка 57 · function

```
void SparseMatrixInnerBuilder::Clear()
```

AST · строки 57–65

```
59 Цикл — for (int i = 0; i < m_currentCounter; i++)
62   Записывает в m_indexMapping[m_innerIndices[i]] значение -1
64 Записывает в m_currentCounter значение 0
```

<a id="sym-499602"></a>

## SparseMatrixInnerBuilder::InnerIndices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/math/SparseMatrixBuilder.h, строка 68 · function

```
Eigen::VectorXi::ConstSegmentReturnType SparseMatrixInnerBuilder::InnerIndices() const
```

AST · строки 68–68

```
68 Возвращает m_innerIndices.head(Size())
```

<a id="sym-499603"></a>

## SparseMatrixInnerBuilder::Values

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/math/SparseMatrixBuilder.h, строка 71 · function

```
Eigen::VectorX<T>::ConstSegmentReturnType SparseMatrixInnerBuilder::Values() const
```

AST · строки 71–71

```
71 Возвращает m_values.head(Size())
```

<a id="sym-499604"></a>

## SparseMatrixBuilder::SparseMatrixBuilder

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/math/SparseMatrixBuilder.h, строка 107 · function

```
SparseMatrixBuilder::SparseMatrixBuilder(int outerSize,int innerSize,T allocationRatio=T (0.1))
```

AST · строки 107–124

```
109 Цикл — for (int k = 0; k < BLOCK_SIZE; k++)
111   Вызывает m_innerBuilders[k].Init(innerSize)
114 Записывает в m_outerSize значение outerSize
115 Записывает в m_innerSize значение innerSize
116 Записывает в m_currentOuterIndexStart значение 0
118 Записывает в m_allocationIncrement значение std::max<int>(outerSize + 1, int(outerSize * innerSize * allocationRatio))
119 Записывает в m_allocatedSize значение m_allocationIncrement
120 Записывает в m_currentSize значение 0
121 Записывает в m_outerIndices значение Eigen::VectorXi::Zero(outerSize + 1)
122 Вызывает m_innerIndices.resize(m_allocatedSize)
123 Вызывает m_values.resize(m_allocatedSize)
```

<a id="sym-499605"></a>

## SparseMatrixBuilder::StartBlock

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/math/SparseMatrixBuilder.h, строка 127 · function

```
void SparseMatrixBuilder::StartBlock(int outerIndex)
```

AST · строки 127–134

```
129 Вызывает CARBON_PRECONDITION(outerIndex == m_currentOuterIndexStart, "outer index start needs to match block boundaries and start in sequential order")
130 Вызывает CARBON_PRECONDITION(!m_blockInProgress, "there is currently already a block in process")
132 Записывает в m_currentOuterIndexStart значение outerIndex
133 Записывает в m_blockInProgress значение true
```

<a id="sym-499606"></a>

## SparseMatrixBuilder::Add

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/math/SparseMatrixBuilder.h, строка 140 · function

```
void SparseMatrixBuilder::Add(int outerIndex,int innerIndex,T value)
```

AST · строки 140–152

```
142 Объявляет — const int builderIndex = outerIndex - m_currentOuterIndexStart;
143 Вызывает CARBON_PRECONDITION(builderIndex >= 0 && builderIndex < BLOCK_SIZE, "adding values needs to be within current block bounds")
144 Если ((builderIndex >= 0) && (builderIndex < BLOCK_SIZE))
146   Вызывает m_innerBuilders[builderIndex].Add(innerIndex, value)
148 Иначе
150   Вызывает CARBON_CRITICAL("outerIndex is out of range")
```

<a id="sym-499607"></a>

## SparseMatrixBuilder::FinalizeBlock

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/math/SparseMatrixBuilder.h, строка 157 · function

```
void SparseMatrixBuilder::FinalizeBlock()
```

AST · строки 157–186

```
159 Вызывает CARBON_PRECONDITION(m_blockInProgress, "there is currently no block being processed")
162 Цикл — for (int k = 0; k < BLOCK_SIZE; k++)
164   Объявляет — const int nonZeros = m_innerBuilders[k].Size();
165   Объявляет — const int requiredSize = nonZeros + m_currentSize;
166   Если (requiredSize >= m_allocatedSize)
168     Объявляет — const int additionalMemory = std::max<int>(requiredSize - m_allocatedSize, m_allocationIncrement);
169     Обновляет m_allocatedSize операцией += с additionalMemory
170     Вызывает m_innerIndices.conservativeResize(m_allocatedSize)
171     Вызывает m_values.conservativeResize(m_allocatedSize)
173   Записывает в m_innerIndices.segment(m_outerIndices[m_currentOuterIndexStart + k], nonZeros) значение m_innerBuilders[k].InnerIndices()
174   Записывает в m_values.segment(m_outerIndices[m_currentOuterIndexStart + k], nonZeros) значение m_innerBuilders[k].Values()
175   Записывает в m_currentSize значение m_outerIndices[m_currentOuterIndexStart + k] + nonZeros
176   Записывает в m_outerIndices[m_currentOuterIndexStart + k + 1] значение m_currentSize
179 Цикл — for (int k = 0; k < BLOCK_SIZE; k++)
181   Вызывает m_innerBuilders[k].Clear()
184 Обновляет m_currentOuterIndexStart операцией += с BLOCK_SIZE
185 Записывает в m_blockInProgress значение false
```

<a id="sym-499608"></a>

## SparseMatrixBuilder::Build

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/math/SparseMatrixBuilder.h, строка 190 · function

```
void SparseMatrixBuilder::Build(Eigen::SparseMatrix<T,Options> & m)
```

AST · строки 190–207

```
192 Если (m_currentOuterIndexStart != m_outerSize)
194   Вызывает CARBON_CRITICAL("all blocks of the matrix have to been processed before building the sparse matrix")
197 Объявляет — const int rows = (Options == Eigen::RowMajor) ? m_outerSize : m_innerSize;
198 Объявляет — const int cols = (Options == Eigen::RowMajor) ? m_innerSize : m_outerSize;
200 Вызывает m.resize(rows, cols)
201 Вызывает m.resizeNonZeros(m_currentSize)
202 Вызывает memcpy(m.outerIndexPtr(), m_outerIndices.data(), (m_outerSize + 1) * sizeof(int))
203 Вызывает memcpy(m.innerIndexPtr(), m_innerIndices.data(), m_currentSize * sizeof(int))
204 Вызывает memcpy(m.valuePtr(), m_values.data(), m_currentSize * sizeof(T))
206 Вызывает SparseMatrixReorder(m)
```

<a id="sym-499609"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/math/SparseMatrixMultiply.h, строка 11 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 11–46

```
20 Ветка препроцессора — #ifdef EIGEN_USE_MKL_ALL
21   Объявляет — static constexpr int minimumNonZerosForMKL = 30;
22   Если ((A.nonZeros() > minimumNonZerosForMKL) && (B.nonZeros() > minimumNonZerosForMKL))
25     Вызывает mkl::SparseMatrixMultiply(A, transposeA, B, transposeB, C)
26     Завершает вызов без значения
30 Если (transposeA && transposeB)
32   Записывает в C значение A.transpose() * B.transpose()
34 Иначе
34   Если (transposeA)
36     Записывает в C значение A.transpose() * B
38   Иначе
38     Если (transposeB)
40       Записывает в C значение A * B.transpose()
42     Иначе
44       Записывает в C значение A * B
```

<a id="sym-499610"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/math/SparseMatrixReorder.h, строка 11 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 11–23

```
16 Ветка препроцессора — #ifdef EIGEN_USE_MKL_ALL
17   Вызывает mkl::SparseMatrixReorder(A)
18   Ветка препроцессора — #else
20     Объявляет — SparseMatrix<T> other = A.transpose();
21     Записывает в A значение other.transpose()
```

<a id="sym-499611"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/rendering/Rasterizer.h, строка 10 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 10–19

```
18 Возвращает (c[0] - a[0]) * (b[1] - a[1]) - (c[1] - a[1]) * (b[0] - a[0])
```

<a id="sym-499612"></a>

## RasterizeTriangleInsideOut

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/rendering/Rasterizer.h, строка 28 · function

```
void RasterizeTriangleInsideOut(const Eigen::Matrix<T,3,3> & vertices,const Eigen::Matrix<T,4,3> & barycentricCoordinates,int width,int height,const std::function<void (int x,int y,T depth,const Eigen::Vector3<T> & bc)> & drawFunction)
```

AST · строки 28–92

```
34 Объявляет — int minx = std::max<int>(0, int(std::ceil(vertices.row(0).minCoeff())));
35 Объявляет — int maxx = std::min<int>(width - 1, int(std::floor(vertices.row(0).maxCoeff())));
36 Объявляет — int miny = std::max<int>(0, int(std::ceil(vertices.row(1).minCoeff())));
37 Объявляет — int maxy = std::min<int>(height - 1, int(std::floor(vertices.row(1).maxCoeff())));
39 Объявляет — const Eigen::Vector2<T> v0 = vertices.col(0).template head<2>();
40 Объявляет — const Eigen::Vector2<T> v1 = vertices.col(1).template head<2>();
41 Объявляет — const Eigen::Vector2<T> v2 = vertices.col(2).template head<2>();
43 Объявляет — const T area = OrientedArea2(v0, v1, v2);
44 Если (area <= 0)
46   Завершает вызов без значения
48 Объявляет — const T invArea = T(1) / area;
50 Объявляет — const Eigen::Vector2<T> edge0 = v2 - v1;
51 Объявляет — const Eigen::Vector2<T> edge1 = v0 - v2;
52 Объявляет — const Eigen::Vector2<T> edge2 = v1 - v0;
54 Цикл — for (int x = minx; x <= maxx; ++x)
56   Цикл — for (int y = miny; y <= maxy; ++y)
58     Объявляет — const Eigen::Vector2<T> p(x, y);
59     Объявляет — T w0 = OrientedArea2(v1, v2, p);
60     Объявляет — T w1 = OrientedArea2(v2, v0, p);
61     Объявляет — T w2 = OrientedArea2(v0, v1, p);
62     Если ((w0 >= 0) && (w1 >= 0) && (w2 >= 0))
65       Объявляет — bool topLeftRuleOk = true;
69       Обновляет topLeftRuleOk операцией &= с (w0 == 0 ? ((edge0[1] == 0 && edge0[0] > 0) || edge0[1] > 0) : true)
70       Обновляет topLeftRuleOk операцией &= с (w1 == 0 ? ((edge1[1] == 0 && edge1[0] < 0) || edge1[1] < 0) : true)
71       Обновляет topLeftRuleOk операцией &= с (w2 == 0 ? ((edge2[1] == 0 && edge2[0] < 0) || edge2[1] < 0) : true)
73       Если (topLeftRuleOk)
75         Обновляет w0 операцией *= с invArea
76         Обновляет w1 операцией *= с invArea
77         Обновляет w2 операцией *= с invArea
79         Объявляет — const T depth = w0 * vertices(2, 0) + w1 * vertices(2, 1) + w2 * vertices(2, 2);
80         Если ((depth > 0) && (depth <= 1))
83           Объявляет — const Eigen::Vector<T, 4> bc = w0 * barycentricCoordinates.col(0) + w1 * barycentricCoordinates.col(1) + w2 * barycentricCoordinates.col(2);
86           Вызывает drawFunction(x, y, depth, bc.template head<3>() / bc[3])
```

<a id="sym-499613"></a>

## cullAndRasterizeTriangle

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/rendering/Rasterizer.h, строка 108 · function

```
void cullAndRasterizeTriangle(const Eigen::Matrix<T,4,3> & vertices,const int width,const int height,const std::function<void (int x,int y,T depth,const Eigen::Vector3<T> & bc)> & drawFunction)
```

AST · строки 108–201

```
114 Объявляет — const T w0 = vertices(3, 0);
115 Объявляет — const T w1 = vertices(3, 1);
116 Объявляет — const T w2 = vertices(3, 2);
121 Если ((w0 <= 0) || (w1 <= 0) || (w2 <= 0))
123   Завершает вызов без значения
127 Объявляет — const T area = OrientedArea2(Eigen::Vector2<T>(vertices.col(0).template head<2>()), Eigen::Vector2<T>(vertices.col(1).template head<2>()), Eigen::Vector2<T>(vertices.col(2).template head<2>()));
130 Если (area <= 0)
132   Завершает вызов без значения
135 Объявляет — const T x0 = vertices(0, 0);
136 Объявляет — const T y0 = vertices(1, 0);
137 Объявляет — const T z0 = vertices(2, 0);
138 Объявляет — const T x1 = vertices(0, 1);
139 Объявляет — const T y1 = vertices(1, 1);
140 Объявляет — const T z1 = vertices(2, 1);
141 Объявляет — const T x2 = vertices(0, 2);
142 Объявляет — const T y2 = vertices(1, 2);
143 Объявляет — const T z2 = vertices(2, 2);
145 Объявляет — std::bitset<6> clipMask0, clipMask1, clipMask2;
146 Вызывает clipMask0.set(0, x0 < -w0)
147 Вызывает clipMask0.set(1, x0 > w0)
148 Вызывает clipMask0.set(2, y0 < -w0)
149 Вызывает clipMask0.set(3, y0 > w0)
150 Вызывает clipMask0.set(4, z0 < 0)
151 Вызывает clipMask0.set(5, z0 > w0)
153 Вызывает clipMask1.set(0, x1 < -w1)
154 Вызывает clipMask1.set(1, x1 > w1)
155 Вызывает clipMask1.set(2, y1 < -w1)
156 Вызывает clipMask1.set(3, y1 > w1)
157 Вызывает clipMask1.set(4, z1 < 0)
158 Вызывает clipMask1.set(5, z1 > w1)
160 Вызывает clipMask2.set(0, x2 < -w2)
161 Вызывает clipMask2.set(1, x2 > w2)
162 Вызывает clipMask2.set(2, y2 < -w2)
163 Вызывает clipMask2.set(3, y2 > w2)
164 Вызывает clipMask2.set(4, z2 < 0)
165 Вызывает clipMask2.set(5, z2 > w2)
167 Если ((clipMask0 & clipMask1 & clipMask2).any())
170   Завершает вызов без значения
172 Иначе
176   Объявляет — Eigen::Matrix<T, 4, 3> bcs = Eigen::Matrix<T, 4, 3>::Zero();
177   Записывает в bcs(0, 0) значение T(1) / w0
178   Записывает в bcs(3, 0) значение T(1) / w0
179   Записывает в bcs(1, 1) значение T(1) / w1
180   Записывает в bcs(3, 1) значение T(1) / w1
181   Записывает в bcs(2, 2) значение T(1) / w2
182   Записывает в bcs(3, 2) значение T(1) / w2
186   Объявляет — const T scale[3] = { T(width) / T(2), T(height) / T(2), T(1) };
187   Объявляет — const T offset[3] = { T(width) / T(2) - T(0.5), T(height) / T(2) - T(0.5), T(0) };
190   Объявляет — Eigen::Matrix<T, 3, 3> projectedVertices;
191   Цикл — for (int i = 0; i < 3; i++)
193     Цикл — for (int k = 0; k < 3; k++)
195       Записывает в projectedVertices(k, i) значение scale[k] * vertices(k, i) / vertices(3, i) + offset[k]
199   Вызывает RasterizeTriangleInsideOut<T>(projectedVertices, bcs, width, height, drawFunction)
```

<a id="sym-499614"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/serialization/AffineSerialization.h, строка 13 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 13–17

```
17 Возвращает io::ToJson(aff.Matrix())
```

<a id="sym-499615"></a>

## ToJson

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/serialization/AffineSerialization.h, строка 20 · function

```
JsonElement ToJson(const std::vector<Affine<T,R,C>> & aff)
```

AST · строки 20–28

```
21 Объявляет — JsonElement j(JsonElement::JsonType::Array);
22 Перебор — for (const auto& a : aff)
24   Вызывает j.Append(ToJson(a))
27 Возвращает j
```

<a id="sym-499616"></a>

## FromJson

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/serialization/AffineSerialization.h, строка 32 · function

```
void FromJson(const JsonElement & j,Affine<T,R,C> & aff)
```

AST · строки 32–35

```
34 Вызывает aff.SetMatrix(io::FromJson<Eigen::Matrix<T, R + 1, C + 1>>(j))
```

<a id="sym-499617"></a>

## FromJson

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/serialization/AffineSerialization.h, строка 38 · function

```
void FromJson(const JsonElement & j,std::vector<Affine<T,R,C>> & aff)
```

AST · строки 38–47

```
40 Вызывает aff.clear()
41 Перебор — for (auto &&affineJson : j.Array())
43   Объявляет — Affine<T, R, C> mat;
44   Вызывает mat.SetMatrix(io::FromJson<Eigen::Matrix<T, R + 1, C + 1>>(affineJson))
45   Вызывает aff.push_back(mat)
```

<a id="sym-499618"></a>

## ToBinaryFile

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/serialization/AffineSerialization.h, строка 51 · function

```
bool ToBinaryFile(FILE * pFile,const Affine<T,R,C> & mat)
```

AST · строки 51–59

```
53 Объявляет — bool success = true;
55 Обновляет success операцией &= с io::ToBinaryFile(pFile, mat.Translation())
56 Обновляет success операцией &= с io::ToBinaryFile(pFile, mat.Linear())
58 Возвращает success
```

<a id="sym-499619"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/serialization/AffineSerialization.h, строка 63 · function

```
bool FromBinaryFile(FILE * pFile,Affine<T,R,C> & mat)
```

AST · строки 63–79

```
65 Объявляет — bool success = true;
66 Объявляет — Eigen::Vector<T, R> trans;
67 Объявляет — Eigen::Matrix<T, R, C> linear;
69 Обновляет success операцией &= с io::FromBinaryFile(pFile, trans)
70 Обновляет success операцией &= с io::FromBinaryFile(pFile, linear)
72 Если (success == true)
74   Вызывает mat.SetTranslation(trans)
75   Вызывает mat.SetLinear(linear)
78 Возвращает success
```

<a id="sym-499620"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/serialization/AffineSerialization.h, строка 83 · function

```
bool FromBinaryFile(trio::BoundedIOStream * stream,Affine<T,R,C> & mat)
```

AST · строки 83–99

```
85 Объявляет — bool success = true;
86 Объявляет — Eigen::Vector<T, R> trans;
87 Объявляет — Eigen::Matrix<T, R, C> linear;
89 Обновляет success операцией &= с io::FromBinaryFile(stream, trans)
90 Обновляет success операцией &= с io::FromBinaryFile(stream, linear)
92 Если (success == true)
94   Вызывает mat.SetTranslation(trans)
95   Вызывает mat.SetLinear(linear)
98 Возвращает success
```

<a id="sym-499621"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/serialization/BinarySerialization.h, строка 16 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE::io)
```

Границы Ctags · строки 16–42

```
20 Объявляет — int rows = mat.rows();
21 Объявляет — int cols = mat.cols();
22 Объявляет — int nnz = mat.nonZeros();
24 Объявляет — bool success = true;
26 Обновляет success операцией &= с (fwrite(&rows, sizeof(int), 1, pFile) == 1)
27 Обновляет success операцией &= с (fwrite(&cols, sizeof(int), 1, pFile) == 1)
28 Обновляет success операцией &= с (fwrite(&nnz, sizeof(int), 1, pFile) == 1)
30 Цикл — for (int k = 0; k < mat.outerSize(); ++k)
31   Цикл — for (typename Eigen::SparseMatrix<T>::InnerIterator it(mat, k); it; ++it)
32     Объявляет — int row = it.row();
33     Объявляет — int col = it.col();
34     Объявляет — T value = it.value();
35     Обновляет success операцией &= с (fwrite(&row, sizeof(int), 1, pFile) == 1)
36     Обновляет success операцией &= с (fwrite(&col, sizeof(int), 1, pFile) == 1)
37     Обновляет success операцией &= с (fwrite(&value, sizeof(T), 1, pFile) == 1)
41 Возвращает success
```

<a id="sym-499622"></a>

## ToBinaryFile

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/serialization/BinarySerialization.h, строка 45 · function

```
bool ToBinaryFile(FILE * pFile,const T & value,typename std::enable_if<std::is_arithmetic<T>::value,int>::type=0)
```

AST · строки 45–48

```
47 Возвращает (fwrite(&value, sizeof(T), 1, pFile) == 1)
```

<a id="sym-499623"></a>

## ToBinaryFile

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/serialization/BinarySerialization.h, строка 51 · function

```
bool ToBinaryFile(FILE * pFile,const T & str,typename std::enable_if<std::is_same<T,std::string>::value,int>::type=0)
```

AST · строки 51–57

```
53 Объявляет — bool success = true;
54 Обновляет success операцией &= с ToBinaryFile<uint32_t>(pFile, (uint32_t)str.size())
55 Обновляет success операцией &= с (fwrite(str.data(), 1, str.size(), pFile) == str.size())
56 Возвращает success
```

<a id="sym-499624"></a>

## ToBinaryFile

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/serialization/BinarySerialization.h, строка 61 · function

```
bool ToBinaryFile(FILE * pFile,const Eigen::Matrix<T,R,C> & mat)
```

AST · строки 61–73

```
63 Объявляет — bool success = true;
64 Объявляет — int r = static_cast<int>(mat.rows());
65 Объявляет — int c = static_cast<int>(mat.cols());
66 Обновляет success операцией &= с (fwrite(&r, sizeof(r), 1, pFile) == 1)
67 Обновляет success операцией &= с (fwrite(&c, sizeof(c), 1, pFile) == 1)
68 Если (mat.size() > 0)
70   Обновляет success операцией &= с (fwrite(mat.data(), sizeof(T) * r * c, 1, pFile) == 1)
72 Возвращает success
```

<a id="sym-499625"></a>

## ToBinaryFile

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/serialization/BinarySerialization.h, строка 76 · prototype

```
bool ToBinaryFile(FILE * pFile,const std::map<S,T> & values)
```

[Разбор связанной реализации](symbols-0500.md#sym-499632)

<a id="sym-499626"></a>

## ToBinaryFile

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/serialization/BinarySerialization.h, строка 79 · prototype

```
bool ToBinaryFile(FILE * pFile,const Mesh<T> & mesh)
```

[Разбор связанной реализации](symbols-0500.md#sym-499644)

<a id="sym-499627"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/serialization/BinarySerialization.h, строка 82 · prototype

```
bool FromBinaryFile(FILE * pFile,Mesh<T> & mesh)
```

[Разбор связанной реализации](symbols-0500.md#sym-499645)

<a id="sym-499628"></a>

## ToBinaryFile

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/serialization/BinarySerialization.h, строка 85 · prototype

```
bool ToBinaryFile(FILE * pFile,const std::shared_ptr<const Mesh<T>> & mesh)
```

[Разбор связанной реализации](symbols-0500.md#sym-499646)

<a id="sym-499629"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/serialization/BinarySerialization.h, строка 88 · prototype

```
bool FromBinaryFile(FILE * pFile,std::shared_ptr<Mesh<T>> & mesh)
```

[Разбор связанной реализации](symbols-0500.md#sym-499647)

<a id="sym-499630"></a>

## ToBinaryFile

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/serialization/BinarySerialization.h, строка 91 · function

```
bool ToBinaryFile(FILE * pFile,const std::vector<T> & values,typename std::enable_if<std::is_arithmetic<T>::value,int>::type=0)
```

AST · строки 91–96

```
93 Если (!ToBinaryFile<uint64_t>(pFile, (uint64_t)values.size()))
93   Возвращает false
94 Объявляет — size_t itemsWritten= fwrite(values.data(), sizeof(T), values.size(), pFile);
95 Возвращает (itemsWritten == values.size())
```

<a id="sym-499631"></a>

## ToBinaryFile

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/serialization/BinarySerialization.h, строка 99 · function

```
bool ToBinaryFile(FILE * pFile,const std::vector<T> & values,typename std::enable_if<!std::is_arithmetic<T>::value,int>::type=0)
```

AST · строки 99–107

```
101 Если (!ToBinaryFile<uint64_t>(pFile, (uint64_t)values.size()))
101   Возвращает false
102 Цикл — for (size_t i = 0; i < values.size(); ++i)
104   Если (!ToBinaryFile(pFile, values[i]))
104     Возвращает false
106 Возвращает true
```

<a id="sym-499632"></a>

## ToBinaryFile

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/serialization/BinarySerialization.h, строка 110 · function

```
bool ToBinaryFile(FILE * pFile,const std::map<S,T> & values)
```

AST · строки 110–119

```
112 Если (!ToBinaryFile<uint32_t>(pFile, (uint32_t)values.size()))
112   Возвращает false
113 Перебор — for (const auto& [key, value] : values)
115   Если (!ToBinaryFile(pFile, key))
115     Возвращает false
116   Если (!ToBinaryFile(pFile, value))
116     Возвращает false
118 Возвращает true
```

<a id="sym-499633"></a>

## ToBinaryFile

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/serialization/BinarySerialization.h, строка 123 · function

```
bool ToBinaryFile(FILE * pFile,const std::pair<S,T> & pair)
```

AST · строки 123–131

```
125 Если (!ToBinaryFile(pFile, pair.first))
126   Возвращает false
127 Если (!ToBinaryFile(pFile, pair.second))
128   Возвращает false
130 Возвращает true
```

<a id="sym-499634"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/serialization/BinarySerialization.h, строка 135 · function

```
bool FromBinaryFile(FILE * pFile,T & value,typename std::enable_if<std::is_arithmetic<T>::value,int>::type=0)
```

AST · строки 135–138

```
137 Возвращает (fread(&value, sizeof(T), 1, pFile) == 1)
```

<a id="sym-499635"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/serialization/BinarySerialization.h, строка 141 · function

```
bool FromBinaryFile(FILE * pFile,T & str,typename std::enable_if<std::is_same<T,std::string>::value,int>::type=0)
```

AST · строки 141–147

```
143 Объявляет — uint32_t size = 0;
144 Если (!FromBinaryFile<uint32_t>(pFile, size))
144   Возвращает false
145 Вызывает str.resize(size)
146 Возвращает (fread(str.data(), 1, size, pFile) == (size_t)size)
```

<a id="sym-499636"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/serialization/BinarySerialization.h, строка 150 · function

```
bool FromBinaryFile(FILE * pFile,Eigen::SparseMatrix<T> & mat)
```

AST · строки 150–193

```
151 Объявляет — int rows, cols, nnz;
153 Если (fread(&rows, sizeof(int), 1, pFile) != 1)
155   Возвращает false
157 Если (fread(&cols, sizeof(int), 1, pFile) != 1)
159   Возвращает false
161 Если (fread(&nnz, sizeof(int), 1, pFile) != 1)
163   Возвращает false
166 Объявляет — std::vector<Eigen::Triplet<T>> triplets;
167 Вызывает triplets.reserve(nnz)
169 Цикл — for (int i = 0; i < nnz; ++i)
170   Объявляет — int row, col;
171   Объявляет — T value;
173   Если (fread(&row, sizeof(int), 1, pFile) != 1)
175     Возвращает false
177   Если (fread(&col, sizeof(int), 1, pFile) != 1)
179     Возвращает false
182   Если (fread(&value, sizeof(T), 1, pFile) != 1)
184     Возвращает false
187   Вызывает triplets.emplace_back(row, col, value)
190 Вызывает mat.resize(rows, cols)
191 Вызывает mat.setFromTriplets(triplets.begin(), triplets.end())
192 Возвращает true
```

<a id="sym-499637"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/serialization/BinarySerialization.h, строка 197 · function

```
bool FromBinaryFile(FILE * pFile,Eigen::Matrix<T,R,C> & mat)
```

AST · строки 197–228

```
199 Объявляет — int r = 0;
200 Объявляет — int c = 0;
202 Если (fread(&r, sizeof(r), 1, pFile) != 1)
204   Возвращает false
206 Если (fread(&c, sizeof(c), 1, pFile) != 1)
208   Возвращает false
211 Если (R >= 0)
213   Если (r != R)
213     Возвращает false
215 Если (C >= 0)
217   Если (c != C)
217     Возвращает false
219 Вызывает mat.resize(r, c)
220 Если (mat.size() > 0)
222   Если (fread(mat.data(), sizeof(T) * r * c, 1, pFile) != 1)
224     Возвращает false
227 Возвращает true
```

<a id="sym-499638"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/serialization/BinarySerialization.h, строка 231 · prototype

```
bool FromBinaryFile(FILE * pFile,std::map<S,T> & values)
```

[Разбор связанной реализации](symbols-0500.md#sym-499641)

<a id="sym-499639"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/serialization/BinarySerialization.h, строка 234 · function

```
bool FromBinaryFile(FILE * pFile,std::vector<T> & values,typename std::enable_if<std::is_arithmetic<T>::value,int>::type=0)
```

AST · строки 234–240

```
236 Объявляет — uint64_t size{};
237 Если (!FromBinaryFile<uint64_t>(pFile, size))
237   Возвращает false
238 Вызывает values.resize(size)
239 Возвращает (fread(values.data(), sizeof(T), values.size(), pFile) == values.size())
```

<a id="sym-499640"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/serialization/BinarySerialization.h, строка 243 · function

```
bool FromBinaryFile(FILE * pFile,std::vector<T> & values,typename std::enable_if<!std::is_arithmetic<T>::value,int>::type=0)
```

AST · строки 243–253

```
245 Объявляет — uint64_t size{};
246 Если (!FromBinaryFile<uint64_t>(pFile, size))
246   Возвращает false
247 Вызывает values.resize(size)
248 Цикл — for (size_t i = 0; i < values.size(); ++i)
250   Если (!FromBinaryFile(pFile, values[i]))
250     Возвращает false
252 Возвращает true
```

<a id="sym-499641"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/serialization/BinarySerialization.h, строка 256 · function

```
bool FromBinaryFile(FILE * pFile,std::map<S,T> & values)
```

AST · строки 256–270

```
258 Вызывает values.clear()
259 Объявляет — uint32_t size;
260 Если (!FromBinaryFile<uint32_t>(pFile, size))
260   Возвращает false
261 Цикл — for (uint32_t i = 0; i < size; ++i)
263   Объявляет — S key;
264   Объявляет — T value;
265   Если (!FromBinaryFile(pFile, key))
265     Возвращает false
266   Если (!FromBinaryFile(pFile, value))
266     Возвращает false
267   Вызывает values.emplace(std::make_pair(std::move(key), std::move(value)))
269 Возвращает true
```

<a id="sym-499642"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/serialization/BinarySerialization.h, строка 273 · function

```
bool FromBinaryFile(FILE * pFile,std::pair<S,T> & pair)
```

AST · строки 273–284

```
275 Объявляет — S key;
276 Объявляет — T value;
277 Если (!FromBinaryFile(pFile, key))
278   Возвращает false
279 Если (!FromBinaryFile(pFile, value))
280   Возвращает false
282 Записывает в pair значение std::make_pair(std::move(key), std::move(value))
283 Возвращает true
```

<a id="sym-499643"></a>

## ReadAndCheckOrRevertFromBinaryFile

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/serialization/BinarySerialization.h, строка 289 · function

```
bool ReadAndCheckOrRevertFromBinaryFile(FILE * pFile,const T & expected)
```

AST · строки 289–303

```
291 Объявляет — T value{};
292 Объявляет — size_t itemsRead = fread(&value, sizeof(T), 1, pFile);
293 Если (itemsRead != 1)
295   Возвращает false
297 Если (value != expected)
299   Вызывает fseek(pFile, -(int)sizeof(T), SEEK_CUR)
300   Возвращает false
302 Возвращает true
```

<a id="sym-499644"></a>

## ToBinaryFile

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/serialization/BinarySerialization.h, строка 307 · function

```
bool ToBinaryFile(FILE * pFile,const Mesh<T> & mesh)
```

AST · строки 307–319

```
309 Объявляет — bool success = true;
310 Обновляет success операцией &= с io::ToBinaryFile(pFile, mesh.m_version)
311 Обновляет success операцией &= с io::ToBinaryFile(pFile, mesh.m_vertices)
312 Обновляет success операцией &= с io::ToBinaryFile(pFile, mesh.m_tris)
313 Обновляет success операцией &= с io::ToBinaryFile(pFile, mesh.m_quads)
314 Обновляет success операцией &= с io::ToBinaryFile(pFile, mesh.m_normals)
315 Обновляет success операцией &= с io::ToBinaryFile(pFile, mesh.m_texcoords)
316 Обновляет success операцией &= с io::ToBinaryFile(pFile, mesh.m_tex_tris)
317 Обновляет success операцией &= с io::ToBinaryFile(pFile, mesh.m_tex_quads)
318 Возвращает success
```

<a id="sym-499645"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/serialization/BinarySerialization.h, строка 322 · function

```
bool FromBinaryFile(FILE * pFile,Mesh<T> & mesh)
```

AST · строки 322–342

```
324 Объявляет — bool success = true;
325 Объявляет — int32_t version;
326 Обновляет success операцией &= с io::FromBinaryFile(pFile, version)
327 Если (success && version == 1)
329   Обновляет success операцией &= с io::FromBinaryFile(pFile, mesh.m_vertices)
330   Обновляет success операцией &= с io::FromBinaryFile(pFile, mesh.m_tris)
331   Обновляет success операцией &= с io::FromBinaryFile(pFile, mesh.m_quads)
332   Обновляет success операцией &= с io::FromBinaryFile(pFile, mesh.m_normals)
333   Обновляет success операцией &= с io::FromBinaryFile(pFile, mesh.m_texcoords)
334   Обновляет success операцией &= с io::FromBinaryFile(pFile, mesh.m_tex_tris)
335   Обновляет success операцией &= с io::FromBinaryFile(pFile, mesh.m_tex_quads)
337 Иначе
339   Записывает в success значение false
341 Возвращает success
```

<a id="sym-499646"></a>

## ToBinaryFile

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/serialization/BinarySerialization.h, строка 347 · function

```
bool ToBinaryFile(FILE * pFile,const std::shared_ptr<const Mesh<T>> & mesh)
```

AST · строки 347–360

```
349 Объявляет — bool bInitialized = mesh.get() != nullptr;
350 Если (!io::ToBinaryFile(pFile, bInitialized))
351   Возвращает false
353 Если (bInitialized)
355   Если (!io::ToBinaryFile(pFile, *mesh))
356     Возвращает false
359 Возвращает true
```

<a id="sym-499647"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/serialization/BinarySerialization.h, строка 364 · function

```
bool FromBinaryFile(FILE * pFile,std::shared_ptr<Mesh<T>> & mesh)
```

AST · строки 364–386

```
366 Объявляет — bool bInitialized;
367 Если (!io::FromBinaryFile(pFile, bInitialized))
369   Возвращает false
372 Если (!bInitialized)
374   Записывает в mesh значение nullptr
376 Иначе
378   Записывает в mesh значение std::make_shared<Mesh<T>>()
379   Если (!io::FromBinaryFile(pFile, *mesh.get()))
381     Возвращает false
385 Возвращает true
```

<a id="sym-499648"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/serialization/BinarySerialization.h, строка 391 · prototype

```
bool FromBinaryFile(trio::BoundedIOStream * stream,T & value,typename std::enable_if<std::is_arithmetic<T>::value,int>::type=0)
```

[Разбор связанной реализации](symbols-0500.md#sym-499658)

<a id="sym-499649"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/serialization/BinarySerialization.h, строка 394 · prototype

```
bool FromBinaryFile(trio::BoundedIOStream * stream,T & str,typename std::enable_if<std::is_same<T,std::string>::value,int>::type=0)
```

[Разбор связанной реализации](symbols-0500.md#sym-499659)

<a id="sym-499650"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/serialization/BinarySerialization.h, строка 397 · prototype

```
bool FromBinaryFile(trio::BoundedIOStream * stream,Eigen::SparseMatrix<T> & mat)
```

[Разбор связанной реализации](symbols-0500.md#sym-499660)

<a id="sym-499651"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/serialization/BinarySerialization.h, строка 400 · prototype

```
bool FromBinaryFile(trio::BoundedIOStream * stream,Eigen::Matrix<T,R,C> & mat)
```

[Разбор связанной реализации](symbols-0500.md#sym-499661)

<a id="sym-499652"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/serialization/BinarySerialization.h, строка 403 · prototype

```
bool FromBinaryFile(trio::BoundedIOStream * stream,std::map<S,T> & values)
```

[Разбор связанной реализации](symbols-0500.md#sym-499664)

<a id="sym-499653"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/serialization/BinarySerialization.h, строка 406 · prototype

```
bool FromBinaryFile(trio::BoundedIOStream * stream,std::vector<T> & values,typename std::enable_if<std::is_arithmetic<T>::value,int>::type=0)
```

[Разбор связанной реализации](symbols-0500.md#sym-499662)

<a id="sym-499654"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/serialization/BinarySerialization.h, строка 409 · prototype

```
bool FromBinaryFile(trio::BoundedIOStream * stream,std::vector<T> & values,typename std::enable_if<!std::is_arithmetic<T>::value,int>::type=0)
```

[Разбор связанной реализации](symbols-0500.md#sym-499663)

<a id="sym-499655"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/serialization/BinarySerialization.h, строка 412 · prototype

```
bool FromBinaryFile(trio::BoundedIOStream * stream,std::pair<S,T> & pair)
```

[Разбор связанной реализации](symbols-0500.md#sym-499665)

<a id="sym-499656"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/serialization/BinarySerialization.h, строка 415 · prototype

```
bool FromBinaryFile(trio::BoundedIOStream * stream,Mesh<T> & mesh)
```

[Разбор связанной реализации](symbols-0500.md#sym-499666)

<a id="sym-499657"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/serialization/BinarySerialization.h, строка 418 · prototype

```
bool FromBinaryFile(trio::BoundedIOStream * stream,std::shared_ptr<Mesh<T>> & mesh)
```

[Разбор связанной реализации](symbols-0500.md#sym-499667)

<a id="sym-499658"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/serialization/BinarySerialization.h, строка 421 · function

```
bool FromBinaryFile(trio::BoundedIOStream * stream,T & value,typename std::enable_if<std::is_arithmetic<T>::value,int>::type)
```

AST · строки 421–425

```
423 Объявляет — std::size_t bytesRead = stream->read(reinterpret_cast<char*>(&value), sizeof(T));
424 Возвращает (bytesRead == sizeof(T))
```

<a id="sym-499659"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/serialization/BinarySerialization.h, строка 428 · function

```
bool FromBinaryFile(trio::BoundedIOStream * stream,T & str,typename std::enable_if<std::is_same<T,std::string>::value,int>::type)
```

AST · строки 428–452

```
430 Объявляет — uint32_t size = 0;
431 Объявляет — std::size_t bytesRead = stream->read(reinterpret_cast<char*>(&size), sizeof(uint32_t));
434 Объявляет — std::uint64_t currentPos = stream->tell();
435 Объявляет — std::uint64_t streamSize = stream->size();
436 Если (currentPos + size > streamSize)
438   Возвращает false
440 Вызывает str.resize(size)
441 Если (size > 0)
443   Записывает в bytesRead значение stream->read(const_cast<char*>(str.data()), size)
444   Если (bytesRead != size)
446     Возвращает false
450 Возвращает true
```

<a id="sym-499660"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/serialization/BinarySerialization.h, строка 455 · function

```
bool FromBinaryFile(trio::BoundedIOStream * stream,Eigen::SparseMatrix<T> & mat)
```

AST · строки 455–489

```
457 Если (!stream)
459   Возвращает false
462 Объявляет — int rows, cols, nnz;
463 Объявляет — std::size_t bytesRead = stream->read(reinterpret_cast<char*>(&rows), sizeof(int));
464 Если (bytesRead != sizeof(int))
464   Возвращает false
465 Записывает в bytesRead значение stream->read(reinterpret_cast<char*>(&cols), sizeof(int))
466 Если (bytesRead != sizeof(int))
466   Возвращает false
467 Записывает в bytesRead значение stream->read(reinterpret_cast<char*>(&nnz), sizeof(int))
468 Если (bytesRead != sizeof(int))
468   Возвращает false
470 Объявляет — std::vector<Eigen::Triplet<T>> triplets;
471 Вызывает triplets.reserve(nnz)
473 Цикл — for (int i = 0; i < nnz; ++i)
475   Объявляет — int row, col;
476   Объявляет — T value;
477   Записывает в bytesRead значение stream->read(reinterpret_cast<char*>(&row), sizeof(int))
478   Если (bytesRead != sizeof(int))
478     Возвращает false
479   Записывает в bytesRead значение stream->read(reinterpret_cast<char*>(&col), sizeof(int))
480   Если (bytesRead != sizeof(int))
480     Возвращает false
481   Записывает в bytesRead значение stream->read(reinterpret_cast<char*>(&value), sizeof(T))
482   Если (bytesRead != sizeof(T))
482     Возвращает false
483   Вызывает triplets.emplace_back(row, col, value)
486 Вызывает mat.resize(rows, cols)
487 Вызывает mat.setFromTriplets(triplets.begin(), triplets.end())
488 Возвращает true
```

<a id="sym-499661"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/serialization/BinarySerialization.h, строка 492 · function

```
bool FromBinaryFile(trio::BoundedIOStream * stream,Eigen::Matrix<T,R,C> & mat)
```

AST · строки 492–537

```
494 Если (!stream)
496   Возвращает false
499 Объявляет — int r = 0;
500 Объявляет — int c = 0;
501 Объявляет — std::size_t bytesRead = stream->read(reinterpret_cast<char*>(&r), sizeof(int));
502 Если (bytesRead != sizeof(int))
504   Возвращает false
507 Записывает в bytesRead значение stream->read(reinterpret_cast<char*>(&c), sizeof(int))
508 Если (bytesRead != sizeof(int))
510   Возвращает false
513 Если (R >= 0)
515   Если (r != R)
517     Возвращает false
520 Если (C >= 0)
522   Если (c != C)
524     Возвращает false
528 Вызывает mat.resize(r, c)
529 Если (mat.size() > 0)
531   Записывает в bytesRead значение stream->read(reinterpret_cast<char*>(mat.data()), sizeof(T) * r * c)
532   Если (bytesRead != sizeof(T) * r * c)
533     Возвращает false
535 Возвращает true
```

<a id="sym-499662"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/serialization/BinarySerialization.h, строка 540 · function

```
bool FromBinaryFile(trio::BoundedIOStream * stream,std::vector<T> & values,typename std::enable_if<std::is_arithmetic<T>::value,int>::type)
```

AST · строки 540–564

```
542 Если (!stream)
544   Возвращает false
547 Объявляет — uint64_t size {};
548 Объявляет — std::size_t bytesRead = stream->read(reinterpret_cast<char*>(&size), sizeof(uint64_t));
549 Если (bytesRead != sizeof(uint64_t))
551   Возвращает false
554 Вызывает values.resize(size)
555 Если (size > 0)
557   Записывает в bytesRead значение stream->read(reinterpret_cast<char*>(values.data()), sizeof(T) * size)
558   Если (bytesRead != sizeof(T) * size)
560     Возвращает false
563 Возвращает true
```

<a id="sym-499663"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/serialization/BinarySerialization.h, строка 567 · function

```
bool FromBinaryFile(trio::BoundedIOStream * stream,std::vector<T> & values,typename std::enable_if<!std::is_arithmetic<T>::value,int>::type)
```

AST · строки 567–590

```
569 Если (!stream)
571   Возвращает false
574 Объявляет — uint64_t size {};
575 Объявляет — std::size_t bytesRead = stream->read(reinterpret_cast<char*>(&size), sizeof(uint64_t));
576 Если (bytesRead != sizeof(uint64_t))
578   Возвращает false
581 Вызывает values.resize(size)
582 Цикл — for (size_t i = 0; i < values.size(); ++i)
584   Если (!FromBinaryFile(stream, values[i]))
586     Возвращает false
589 Возвращает true
```

<a id="sym-499664"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/serialization/BinarySerialization.h, строка 593 · function

```
bool FromBinaryFile(trio::BoundedIOStream * stream,std::map<S,T> & values)
```

AST · строки 593–624

```
595 Если (!stream)
597   Возвращает false
600 Вызывает values.clear()
601 Объявляет — uint32_t size;
602 Объявляет — std::size_t bytesRead = stream->read(reinterpret_cast<char*>(&size), sizeof(uint32_t));
603 Если (bytesRead != sizeof(uint32_t))
605   Возвращает false
608 Цикл — for (uint32_t i = 0; i < size; ++i)
610   Объявляет — S key;
611   Объявляет — T value;
612   Если (!FromBinaryFile(stream, key))
614     Возвращает false
616   Если (!FromBinaryFile(stream, value))
618     Возвращает false
620   Вызывает values.emplace(std::make_pair(std::move(key), std::move(value)))
622 Возвращает true
```

<a id="sym-499665"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/serialization/BinarySerialization.h, строка 627 · function

```
bool FromBinaryFile(trio::BoundedIOStream * stream,std::pair<S,T> & pair)
```

AST · строки 627–647

```
629 Если (!stream)
631   Возвращает false
634 Объявляет — S key;
635 Объявляет — T value;
636 Если (!FromBinaryFile(stream, key))
638   Возвращает false
640 Если (!FromBinaryFile(stream, value))
642   Возвращает false
645 Записывает в pair значение std::make_pair(std::move(key), std::move(value))
646 Возвращает true
```

<a id="sym-499666"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/serialization/BinarySerialization.h, строка 650 · function

```
bool FromBinaryFile(trio::BoundedIOStream * stream,Mesh<T> & mesh)
```

AST · строки 650–672

```
652 Если (!stream)
654   Возвращает false
657 Объявляет — bool success = true;
658 Объявляет — int32_t version;
660 Обновляет success операцией &= с io::FromBinaryFile(stream, version)
661 Если (version == 1)
663   Обновляет success операцией &= с FromBinaryFile(stream, mesh.m_vertices)
664   Обновляет success операцией &= с FromBinaryFile(stream, mesh.m_tris)
665   Обновляет success операцией &= с FromBinaryFile(stream, mesh.m_quads)
666   Обновляет success операцией &= с FromBinaryFile(stream, mesh.m_normals)
667   Обновляет success операцией &= с FromBinaryFile(stream, mesh.m_texcoords)
668   Обновляет success операцией &= с FromBinaryFile(stream, mesh.m_tex_tris)
669   Обновляет success операцией &= с FromBinaryFile(stream, mesh.m_tex_quads)
671 Возвращает success
```

<a id="sym-499667"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/serialization/BinarySerialization.h, строка 675 · function

```
bool FromBinaryFile(trio::BoundedIOStream * stream,std::shared_ptr<Mesh<T>> & mesh)
```

AST · строки 675–702

```
677 Если (!stream)
679   Возвращает false
682 Объявляет — bool bInitialized;
683 Если (!FromBinaryFile(stream, bInitialized))
685   Возвращает false
688 Если (!bInitialized)
690   Записывает в mesh значение nullptr
692 Иначе
694   Записывает в mesh значение std::make_shared<Mesh<T>>()
695   Если (!FromBinaryFile(stream, *mesh.get()))
697     Возвращает false
701 Возвращает true
```

<a id="sym-499668"></a>

## ReadAndCheckOrRevertFromBoundedIOStream

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/serialization/BinarySerialization.h, строка 705 · function

```
bool ReadAndCheckOrRevertFromBoundedIOStream(trio::BoundedIOStream * stream,const T & expected)
```

AST · строки 705–728

```
707 Если (!stream)
709   Возвращает false
712 Объявляет — std::size_t currentPos = stream->tell();
713 Объявляет — T value {};
715 Объявляет — std::size_t bytesRead = stream->read(reinterpret_cast<char*>(&value), sizeof(T));
716 Если (bytesRead != sizeof(T))
718   Вызывает stream->seek(currentPos)
719   Возвращает false
722 Если (value != expected)
724   Вызывает stream->seek(currentPos)
725   Возвращает false
727 Возвращает true
```

<a id="sym-499669"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/serialization/CSVReader.h, строка 14 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 14–58

```
19 Объявляет — std::vector<std::vector<std::string>> csvTokens(1);
21 Объявляет — std::string allData = TITAN_NAMESPACE::ReadFile(filename);
22 Объявляет — size_t pos = 0;
23 Объявляет — std::string arr;
24 Вызывает arr.resize(allData.size())
25 Объявляет — size_t idx = 0;
26 Цикл с условием — while (pos < allData.size())
28   Объявляет — char c = allData[pos];
29   Операция — pos++
30   Если (c == '\r')
30     Переходит к следующей итерации — continue;
31   Если (c == delim)
33     Вызывает csvTokens.back().push_back(std::string(arr.begin(), arr.begin() + idx))
34     Записывает в idx значение 0
36   Иначе
36     Если (c == '\n')
38       Вызывает csvTokens.back().push_back(std::string(arr.begin(), arr.begin() + idx))
39       Вызывает csvTokens.push_back({})
40       Записывает в idx значение 0
42     Иначе
44       Записывает в arr[idx] значение c
45       Операция — idx++
48 Если (idx > 0)
50   Вызывает csvTokens.back().push_back(std::string(arr.begin(), arr.begin() + idx))
52 Если (csvTokens.back().empty())
54   Вызывает csvTokens.pop_back()
57 Возвращает csvTokens
```

<a id="sym-499670"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/serialization/CameraSerialization.h, строка 8 · prototype

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

[Разбор связанной реализации](symbols-0501.md#sym-500067)

<a id="sym-499671"></a>

## WriteMetaShapeCamerasToJsonFile

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/serialization/CameraSerialization.h, строка 20 · prototype

```
bool WriteMetaShapeCamerasToJsonFile(const std::string & filename,const std::vector<MetaShapeCamera<T>> & cameras)
```

[Разбор связанной реализации](symbols-0501.md#sym-500069)

Комментарий исходника

```
Writes camera calibration information into our own camera json format.
```

<a id="sym-499672"></a>

## WriteMetaShapeCamerasToXmpFolder

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/serialization/CameraSerialization.h, строка 26 · prototype

```
bool WriteMetaShapeCamerasToXmpFolder(const std::string & folderPath,const std::vector<MetaShapeCamera<T>> & cameras,int type)
```

[Разбор связанной реализации](symbols-0501.md#sym-500071)

Комментарий исходника

```
Writes camera calibration information into xmp format.
```

<a id="sym-499673"></a>

## ParseRealityCaptureXmp

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/serialization/CameraSerialization.h, строка 47 · prototype

```
RealityCaptureCamera<T> ParseRealityCaptureXmp(const std::string & path)
```

[Разбор связанной реализации](symbols-0501.md#sym-500076)

Комментарий исходника

```
Parses a Reality Capture XMP sidecar file into a RealityCaptureCamera.
```

<a id="sym-499674"></a>

## RealityCaptureToMetashapeCamera

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/serialization/CameraSerialization.h, строка 53 · prototype

```
MetaShapeCamera<T> RealityCaptureToMetashapeCamera(T width,T height,const RealityCaptureCamera<T> & rc)
```

[Разбор связанной реализации](symbols-0501.md#sym-500079)

Комментарий исходника

```
Converts a RealityCaptureCamera to a MetaShapeCamera given the image dimensions.
```

<a id="sym-499675"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/serialization/EigenSerialization.h, строка 11 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE::io)
```

Границы Ctags · строки 11–51

```
25 Если ((R == 1) || (C == 1))
28   Объявляет — JsonElement j(JsonElement::JsonType::Array);
29   Цикл — for (int i = 0; i < int(mat.size()); i++)
31     Вызывает j.Append(JsonElement(*(mat.data() + i)))
33   Возвращает j
35 Иначе
37   Объявляет — JsonElement matObject(JsonElement::JsonType::Array);
38   Цикл — for (int c = 0; c < int(mat.cols()); c++)
40     Цикл — for (int r = 0; r < int(mat.rows()); r++)
42       Вызывает matObject.Append(JsonElement(mat(r, c)))
45   Объявляет — JsonElement j(JsonElement::JsonType::Object);
46   Вызывает j.Insert("rows", JsonElement(int(mat.rows())))
47   Вызывает j.Insert("cols", JsonElement(int(mat.cols())))
48   Вызывает j.Insert("data", std::move(matObject))
49   Возвращает j
```

<a id="sym-499676"></a>

## FromJson

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/serialization/EigenSerialization.h, строка 55 · function

```
void FromJson(const JsonElement & j,Eigen::Matrix<T,R,C> & mat)
```

AST · строки 55–106

```
57 Если (j.IsArray())
59   Объявляет — const int size = int(j.Size());
62   Объявляет — const bool isColumnVector = (C == 1 && (R < 0 || R == size));
63   Объявляет — const bool isRowVector = (R == 1 && (C < 0 || C == size));
64   Если (isColumnVector)
66     Вызывает mat.resize(size, 1)
68   Иначе
68     Если (isRowVector)
70       Вызывает mat.resize(1, size)
72     Иначе
74       Вызывает CARBON_CRITICAL("invalid size {} for matrix of size {}x{}", size, R, C)
76   Цикл — for (int i = 0; i < size; i++)
78     Записывает в *(mat.data() + i) значение j[i].template Get<T>()
81 Иначе
83   Объявляет — int rows = j["rows"].Get<int>();
84   Объявляет — int cols = j["cols"].Get<int>();
85   Если ((rows < 0) || (cols < 0))
87     Вызывает CARBON_CRITICAL("invalid number of rows and/or columns: {}x{}", rows, cols)
89   Если (R >= 0)
89     Вызывает assert(R == rows)
90   Если (C >= 0)
90     Вызывает assert(C == cols)
91   Вызывает mat.resize(rows, cols)
93   Объявляет — const JsonElement& jsonObject = j["data"];
94   Если (!jsonObject.IsArray() || (static_cast<int>(jsonObject.Size()) != rows * cols))
96     Вызывает CARBON_CRITICAL("object is not an array or not of the right size")
98   Цикл — for (int c = 0; c < cols; c++)
100     Цикл — for (int r = 0; r < rows; r++)
102       Записывает в mat(r, c) значение jsonObject[c * rows + r].template Get<T>()
```

<a id="sym-499677"></a>

## FromJson

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/serialization/EigenSerialization.h, строка 110 · function

```
MatrixType FromJson(const JsonElement & j)
```

AST · строки 110–115

```
112 Объявляет — MatrixType mat;
113 Вызывает FromJson(j, mat)
114 Возвращает mat
```

<a id="sym-499678"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/serialization/GeometrySerialization.h, строка 9 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 9–17

```
17 Вызывает j.Insert("vertices", ToJson(vertices))
```

<a id="sym-499679"></a>

## GeometryFromJson

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/serialization/GeometrySerialization.h, строка 25 · function

```
void GeometryFromJson(const JsonElement & j,Eigen::Matrix<T,3,Eigen::Dynamic> & vertices)
```

Передаёт управление io::FromJson с аргументами j["vertices"], vertices. Сам вызов записан как отдельная инструкция.

AST · строки 25–25

```
25 Вызывает io::FromJson(j["vertices"], vertices)
```

<a id="sym-499680"></a>

## MultiGeometryFromJson

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/serialization/GeometrySerialization.h, строка 39 · function

```
void MultiGeometryFromJson(const JsonElement & j,std::map<std::string,Eigen::Matrix<T,3,Eigen::Dynamic>> & geometryMap)
```

AST · строки 39–48

```
41 Вызывает geometryMap.clear()
42 Перебор — for (const auto& [geometryName, verticesDict] : j["geometry"].Map())
44   Объявляет — Eigen::Matrix<T, 3, Eigen::Dynamic> vertices;
45   Вызывает GeometryFromJson(verticesDict, vertices)
46   Записывает в geometryMap[geometryName] значение vertices
```

<a id="sym-499681"></a>

## MultiGeometryFromJson

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/serialization/GeometrySerialization.h, строка 51 · function

```
void MultiGeometryFromJson(const JsonElement & j,std::vector<Eigen::Matrix<T,3,Eigen::Dynamic>> & geometryMap)
```

AST · строки 51–60

```
53 Вызывает geometryMap.clear()
54 Перебор — for (const auto& verticesDict : j.Array())
56   Объявляет — Eigen::Matrix<T, 3, Eigen::Dynamic> vertices;
57   Вызывает GeometryFromJson(verticesDict, vertices)
58   Вызывает geometryMap.push_back(vertices)
```

<a id="sym-499682"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/serialization/MeshSerialization.h, строка 14 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 14–83

```
34 Если (mesh.NumVertices() > 0)
36   Вызывает j.Insert("vertices", io::ToJson(mesh.Vertices()))
37   Объявляет — JsonElement jTopology(JsonElement::JsonType::Object);
39   Если (exportAsPolygons)
41     Объявляет — const int totalPolygons = mesh.NumTriangles() + mesh.NumQuads();
42     Если (totalPolygons > 0)
44       Объявляет — Eigen::Matrix<int, -1, 1> polygons(totalPolygons);
45       Объявляет — Eigen::Matrix<int, -1, 1> vtxIDs(mesh.NumTriangles() * 3 + mesh.NumQuads() * 4);
46       Объявляет — int polygonCounter = 0;
47       Объявляет — int vtxIDcounter = 0;
48       Цикл — for (int i = 0; i < mesh.NumTriangles(); i++)
50         Записывает в polygons[polygonCounter++] значение 3
51         Цикл — for (int k = 0; k < 3; k++)
53           Записывает в vtxIDs[vtxIDcounter++] значение mesh.Triangles()(k, i)
56       Цикл — for (int i = 0; i < mesh.NumQuads(); i++)
58         Записывает в polygons[polygonCounter++] значение 4
59         Цикл — for (int k = 0; k < 4; k++)
61           Записывает в vtxIDs[vtxIDcounter++] значение mesh.Quads()(k, i)
64       Вызывает CARBON_ASSERT(polygonCounter == totalPolygons, "polycounter needs to have iterated through all polygons")
65       Вызывает CARBON_ASSERT(vtxIDcounter == mesh.NumTriangles() * 3 + mesh.NumQuads() * 4, "every polygon needs to have its own unique vertices")
66       Вызывает jTopology.Insert("polygons", io::ToJson(polygons))
67       Вызывает jTopology.Insert("vtxIDs", io::ToJson(vtxIDs))
70   Иначе
72     Если (mesh.NumTriangles() > 0)
74       Вызывает jTopology.Insert("tris", io::ToJson(mesh.Triangles()))
76     Если (mesh.NumQuads() > 0)
78       Вызывает jTopology.Insert("quads", io::ToJson(mesh.Quads()))
81   Вызывает j.Insert("topology", std::move(jTopology))
```

<a id="sym-499683"></a>

## MeshFromJson

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/serialization/MeshSerialization.h, строка 90 · function

```
void MeshFromJson(const JsonElement & j,Mesh<T> & mesh)
```

AST · строки 90–167

```
92 Если (j.Contains("vertices"))
94   Объявляет — Eigen::Matrix<T, 3, -1> vertices;
95   Вызывает io::FromJson(j["vertices"], vertices)
96   Вызывает mesh.SetVertices(vertices)
99 Если (j.Contains("topology"))
101   Если (j["topology"].Contains("polygons") && j["topology"].Contains("vtxIDs"))
103     Объявляет — Eigen::Matrix<int, -1, 1> polygons;
104     Объявляет — Eigen::Matrix<int, -1, 1> vtxIDs;
105     Вызывает io::FromJson(j["topology"]["polygons"], polygons)
106     Вызывает io::FromJson(j["topology"]["vtxIDs"], vtxIDs)
107     Объявляет — int numTris = 0;
108     Объявляет — int numQuads = 0;
109     Цикл — for (int i = 0; i < int(polygons.size()); i++)
111       Если (polygons[i] == 3)
113         Операция — numTris++
115       Иначе
115         Если (polygons[i] == 4)
117           Операция — numQuads++
119         Иначе
121           Вызывает CARBON_CRITICAL("Mesh only supports triangles and quads.")
124     Объявляет — Eigen::Matrix<int, 3, -1> tris(3, numTris);
125     Объявляет — Eigen::Matrix<int, 4, -1> quads(4, numQuads);
126     Объявляет — int vtxIDcounter = 0;
127     Объявляет — int triIndex = 0;
128     Объявляет — int quadIndex = 0;
129     Цикл — for (int i = 0; i < int(polygons.size()); i++)
131       Если (polygons[i] == 3)
133         Цикл — for (int k = 0; k < 3; k++)
135           Записывает в tris(k, triIndex) значение vtxIDs[vtxIDcounter++]
137         Операция — triIndex++
139       Иначе
139         Если (polygons[i] == 4)
141           Цикл — for (int k = 0; k < 4; k++)
143             Записывает в quads(k, quadIndex) значение vtxIDs[vtxIDcounter++]
145           Операция — quadIndex++
148     Вызывает mesh.SetTriangles(tris)
149     Вызывает mesh.SetQuads(quads)
151   Иначе
153     Если (j["topology"].Contains("tris"))
155       Объявляет — Eigen::Matrix<int, 3, -1> tris;
156       Вызывает io::FromJson(j["topology"]["tris"], tris)
157       Вызывает mesh.SetTriangles(tris)
159     Если (j["topology"].Contains("quads"))
161       Объявляет — Eigen::Matrix<int, 4, -1> quads;
162       Вызывает io::FromJson(j["topology"]["quads"], quads)
163       Вызывает mesh.SetQuads(quads)
```

<a id="sym-499684"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/serialization/MetaShapeSerialization.h, строка 8 · prototype

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

[Разбор связанной реализации](symbols-0501.md#sym-500082)

<a id="sym-499685"></a>

## WriteMetaShapeCameras

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/serialization/MetaShapeSerialization.h, строка 26 · prototype

```
bool WriteMetaShapeCameras(const std::string & filename,const std::vector<MetaShapeCamera<T>> & cameras)
```

[Разбор связанной реализации](symbols-0501.md#sym-500085)

Комментарий исходника

```
Writes the metashape cameras to a cameras.xml file in Agisoft Metashape format.
Writes out one sensor per camera even if two or more cameras have the same intrinsics and distortion parameters.
```

<a id="sym-499686"></a>

## ReadStabilizationFile

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/serialization/MetaShapeSerialization.h, строка 35 · prototype

```
bool ReadStabilizationFile(const std::string & filename,Affine<T,3,3> & transform,T & scale)
```

Комментарий исходника

```
Reads our custom formst stabilization file that describes the transformation from metashape to world coordinates.
The stabilisation file has the info as tx, ty, tz, rx, ry, rz, sx, sy, sz in Maya convention (rotations in degrees, xyz order, scale should be uniform).
The transformation from metashape to world is therefore:
P_world = EulerZ(rx) * EulerY(ry) * EulerX(rx) * sx * P_metashape + (tx, ty, tz)
```

<a id="sym-499687"></a>

## ObjFileReader::readObj

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/serialization/ObjFileFormat.h, строка 25 · prototype

```
bool ObjFileReader::readObj(const std::string & fileName,Mesh<T> & mesh,const std::shared_ptr<TITAN_NAMESPACE::TaskThreadPool> & taskThreadPool=TITAN_NAMESPACE::TaskThreadPool::GlobalInstance (false))
```

[Разбор связанной реализации](symbols-0501.md#sym-500134)

<a id="sym-499688"></a>

## ObjFileReader::readObjFromString

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/serialization/ObjFileFormat.h, строка 28 · prototype

```
bool ObjFileReader::readObjFromString(const std::string & data,Mesh<T> & mesh,const std::shared_ptr<TITAN_NAMESPACE::TaskThreadPool> & taskThreadPool=TITAN_NAMESPACE::TaskThreadPool::GlobalInstance (false))
```

[Разбор связанной реализации](symbols-0501.md#sym-500135)

<a id="sym-499689"></a>

## ObjFileReader::ErrorTypeToString

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/serialization/ObjFileFormat.h, строка 37 · prototype

```
const char * ObjFileReader::ErrorTypeToString(ErrorType errorType)
```

[Разбор связанной реализации](symbols-0501.md#sym-500137)

<a id="sym-499690"></a>

## ObjFileWriter::writeObj

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/serialization/ObjFileFormat.h, строка 45 · prototype

```
void ObjFileWriter::writeObj(const Mesh<T> & mesh,const std::string & filename,bool withTexture=true,bool withNormals=false)
```

[Разбор связанной реализации](symbols-0501.md#sym-500138)

<a id="sym-499691"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/serialization/QsaSerialization.h, строка 17 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 17–53

```
22 Объявляет — const std::vector<std::vector<std::string>> csvData = ReadCSVFile(filename);
24 Если (csvData.empty())
26   Вызывает LOG_ERROR("empty qsa file {}", filename)
27   Возвращает false
29 Объявляет — const std::vector<std::string> expectedTokens = { "control_name", "frame_number", "control_value" };
30 Если (csvData[0] != expectedTokens)
32   Вызывает LOG_ERROR("invalid header of qsa file {}", filename)
33   Возвращает false
36 Вызывает valuesPerFrameAndControl.clear()
38 Объявляет — const int numRows = int(csvData.size());
39 Цикл — for (int i = 1; i < numRows; ++i)
41   Объявляет — const int frameNumber = std::stoi(csvData[i][1]);
42   Объявляет — const std::string& controlName = csvData[i][0];
43   Объявляет — const T controlValue = T(std::stod(csvData[i][2]));
44   Объявляет — auto it = valuesPerFrameAndControl.find(frameNumber);
45   Если (it == valuesPerFrameAndControl.end())
47     Записывает в it значение valuesPerFrameAndControl.insert({ frameNumber, std::map<std::string, T>() }).first
49   Записывает в it->second[controlName] значение controlValue
52 Возвращает true
```

<a id="sym-499692"></a>

## WriteQsa

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/serialization/QsaSerialization.h, строка 56 · function

```
bool WriteQsa(const std::string & filename,const std::vector<std::string> & guiControlNames,const std::vector<Eigen::VectorX<T>> & guiControls,const std::vector<int> & frameNumbers,bool exportControlsThatAreAlwaysZero=true)
```

AST · строки 56–102

```
62 Объявляет — std::ostringstream out;
63 Если (!out)
65   Вызывает LOG_ERROR("failed to write csv file {}", filename)
66   Возвращает false
68 Если (frameNumbers.size() != guiControls.size())
70   Вызывает LOG_ERROR("number of frames and gui controls do not match")
71   Возвращает false
73 Цикл — for (size_t i = 0; i < guiControls.size(); ++i)
75   Если (int(guiControls[i].size()) != int(guiControlNames.size()))
77     Вызывает LOG_ERROR("gui controls for frame {} does not match size of gui control names: {} vs {}", i, guiControls[i].size(), guiControlNames.size())
78     Возвращает false
82 Операция — out << "control_name,frame_number,control_value" << std::endl
83 Цикл — for (size_t i = 0; i < guiControlNames.size(); ++i)
85   Объявляет — Eigen::VectorX<T> values(frameNumbers.size());
86   Цикл — for (int j = 0; j < int(frameNumbers.size()); ++j)
88     Записывает в values[j] значение guiControls[j][i]
90   Если (exportControlsThatAreAlwaysZero || (values.cwiseAbs().sum() > 0))
92     Цикл — for (int j = 0; j < int(frameNumbers.size()); ++j)
94       Операция — out << guiControlNames[i] << "," << frameNumbers[j] << "," << TITAN_NAMESPACE::fmt::to_string((double)values[j]) << std::endl
99 Вызывает TITAN_NAMESPACE::WriteFile(filename, out.str())
101 Возвращает true
```

<a id="sym-499693"></a>

## BoundedCoordinateDescentSolver::SolveCostFunction

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/solver/BoundedCoordinateDescentSolver.h, строка 44 · prototype

```
bool BoundedCoordinateDescentSolver::SolveCostFunction(const std::function<Cost<T> (Context<T> *)> & costFunction,Context<T> & context,const std::vector<BoundedVectorVariable<T> * > & boundedVectorVariables,const BoundedCoordinateDescentSolverSettings<T> & settings,TaskThreadPool * threadPool)
```

[Разбор связанной реализации](symbols-0501.md#sym-500150)

Комментарий исходника

```
Run the solve on the cost function with additional L1 regularization.
@param costFunction            The least squares evaluation function.
@param context                             The context that maps variables to the columns of the Jacobian of the evaluation function
@param boundedVectorVariables  A set of vector variable for which the bounds are applied. The costFunction needs to use these bounded variables.
@param settings				  The settings for the solver.
```

<a id="sym-499694"></a>

## BoundedCoordinateDescentSolver::EvaluateCostFunction

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/solver/BoundedCoordinateDescentSolver.h, строка 51 · prototype

```
T BoundedCoordinateDescentSolver::EvaluateCostFunction(const std::function<Cost<T> (Context<T> *)> & costFunction,const std::vector<BoundedVectorVariable<T> * > & boundedVectorVariables,const BoundedCoordinateDescentSolverSettings<T> & settings)
```

[Разбор связанной реализации](symbols-0501.md#sym-500153)

Комментарий исходника

```
! Evaluate the total energy for the function: 1/2 || costFunction() ||_2^2 + sum_i | l1Reg boundedVectorVariable_i |_1 (optionally using saturated L1)
```

<a id="sym-499695"></a>

## BoundedCoordinateDescentSolver::Solve

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/solver/BoundedCoordinateDescentSolver.h, строка 62 · prototype

```
bool BoundedCoordinateDescentSolver::Solve(const std::function<DiffData<T> (Context<T> *)> & evaluationFunction,Context<T> & context,const std::vector<BoundedVectorVariable<T> * > & boundedVectorVariables,const BoundedCoordinateDescentSolverSettings<T> & settings,TaskThreadPool * threadPool)
```

[Разбор связанной реализации](symbols-0501.md#sym-500151)

Комментарий исходника

```
Run the solve on the evaluation function with additional L1 regularization.
@param evaluationFunction      The least squares evaluation function.
@param context                             The context that maps variables to the columns of the Jacobian of the evaluation function
@param boundedVectorVariables  A set of vector variable for which the bounds are applied. The evaluationFunction needs to use these bounded variables.
@param settings				  The settings for the solver.
```

<a id="sym-499696"></a>

## BoundedCoordinateDescentSolver::Evaluate

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/solver/BoundedCoordinateDescentSolver.h, строка 70 · prototype

```
T BoundedCoordinateDescentSolver::Evaluate(const std::function<DiffData<T> (Context<T> *)> & evaluationFunction,const std::vector<BoundedVectorVariable<T> * > & boundedVectorVariables,const BoundedCoordinateDescentSolverSettings<T> & settings)
```

[Разбор связанной реализации](symbols-0501.md#sym-500154)

Комментарий исходника

```
! Evaluate the total energy for the function: 1/2 || evaluationFunction() ||_2^2 + sum_i | l1Reg boundedVectorVariable_i |_1 (optionally using saturated
! L1)
```

<a id="sym-499697"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/solver/GaussNewtonSolver.h, строка 10 · prototype

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

[Одноимённые определения макроса](macros.md#macro-159)

<a id="sym-499698"></a>

## ResidualErrorStoppingCriterion

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/solver/GaussNewtonSolver.h, строка 13 · prototype

```
T ResidualErrorStoppingCriterion()
```

Реализация для этой записи пока не установлена.

<a id="sym-499699"></a>

## PredictionReductionErrorStoppingCriterion

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/solver/GaussNewtonSolver.h, строка 14 · prototype

```
T PredictionReductionErrorStoppingCriterion()
```

Реализация для этой записи пока не установлена.

<a id="sym-499700"></a>

## GaussNewtonSolver::GaussNewtonSolver

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/solver/GaussNewtonSolver.h, строка 32 · prototype

```
GaussNewtonSolver::GaussNewtonSolver()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-499701"></a>

## GaussNewtonSolver::Solve

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/solver/GaussNewtonSolver.h, строка 34 · function

```
bool GaussNewtonSolver::Solve(const std::function<DiffData<T> (Context<T> *)> & evaluationFunction,int iterations=1,T reg=DiagonalRegularization<T> ()) const
```

AST · строки 34–38

```
36 Объявляет — Context<T> context;
37 Возвращает Solve(evaluationFunction, context, iterations, reg)
```

<a id="sym-499702"></a>

## GaussNewtonSolver::Solve

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/solver/GaussNewtonSolver.h, строка 40 · function

```
bool GaussNewtonSolver::Solve(const std::function<DiffData<T> (Context<T> *)> & evaluationFunction,const Settings & settings) const
```

AST · строки 40–44

```
42 Объявляет — Context<T> context;
43 Возвращает Solve(evaluationFunction, context, settings)
```

<a id="sym-499703"></a>

## GaussNewtonSolver::Solve

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/solver/GaussNewtonSolver.h, строка 46 · function

```
bool GaussNewtonSolver::Solve(const std::function<DiffData<T> (Context<T> *)> & evaluationFunction,Context<T> & context,int iterations=1,T reg=DiagonalRegularization<T> ()) const
```

AST · строки 46–53

```
49 Объявляет — Settings settings;
50 Записывает в settings.iterations значение iterations
51 Записывает в settings.reg значение reg
52 Возвращает Solve(evaluationFunction, context, settings)
```

<a id="sym-499704"></a>

## GaussNewtonSolver::Solve

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/solver/GaussNewtonSolver.h, строка 55 · prototype

```
bool GaussNewtonSolver::Solve(const std::function<DiffData<T> (Context<T> *)> & evaluationFunction,Context<T> & context,const Settings & settings) const
```

[Разбор связанной реализации](symbols-0501.md#sym-500161)

<a id="sym-499705"></a>

## GaussNewtonSolver::Solve

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/solver/GaussNewtonSolver.h, строка 57 · function

```
bool GaussNewtonSolver::Solve(const std::function<Cost<T> (Context<T> *)> & evaluationFunction,int iterations=1,T reg=DiagonalRegularization<T> ()) const
```

AST · строки 57–61

```
59 Объявляет — Context<T> context;
60 Возвращает Solve(evaluationFunction, context, iterations, reg)
```

<a id="sym-499706"></a>

## GaussNewtonSolver::Solve

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/solver/GaussNewtonSolver.h, строка 63 · function

```
bool GaussNewtonSolver::Solve(const std::function<Cost<T> (Context<T> *)> & evaluationFunction,const Settings & settings) const
```

AST · строки 63–67

```
65 Объявляет — Context<T> context;
66 Возвращает Solve(evaluationFunction, context, settings)
```

<a id="sym-499707"></a>

## GaussNewtonSolver::Solve

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/solver/GaussNewtonSolver.h, строка 69 · function

```
bool GaussNewtonSolver::Solve(const std::function<Cost<T> (Context<T> *)> & evaluationFunction,Context<T> & context,int iterations=1,T reg=DiagonalRegularization<T> ()) const
```

AST · строки 69–76

```
72 Объявляет — Settings settings;
73 Записывает в settings.iterations значение iterations
74 Записывает в settings.reg значение reg
75 Возвращает Solve(evaluationFunction, context, settings)
```

<a id="sym-499708"></a>

## GaussNewtonSolver::Solve

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/solver/GaussNewtonSolver.h, строка 78 · prototype

```
bool GaussNewtonSolver::Solve(const std::function<Cost<T> (Context<T> *)> & evaluationFunction,Context<T> & context,const Settings & settings) const
```

[Разбор связанной реализации](symbols-0501.md#sym-500162)

<a id="sym-499709"></a>

## LBFGSSolver::LBFGSSolver

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/solver/LBFGSSolver.h, строка 15 · function

```
LBFGSSolver::LBFGSSolver()
```

AST · строки 15–22

```
18 Вызывает s.resize(historySize)
19 Вызывает y.resize(historySize)
20 Записывает в p значение Vector<T>::Zero(historySize)
21 Записывает в a значение Vector<T>::Zero(historySize)
```

<a id="sym-499710"></a>

## LBFGSSolver::Solve

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/solver/LBFGSSolver.h, строка 24 · function

```
bool LBFGSSolver::Solve(const std::function<DiffData<T> (Context<T> *)> & evaluationFunction,int iterations=1) const
```

AST · строки 24–29

```
27 Объявляет — Context<T> context;
28 Возвращает Solve(evaluationFunction, context, iterations)
```

<a id="sym-499711"></a>

## LBFGSSolver::Solve

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/solver/LBFGSSolver.h, строка 31 · prototype

```
bool LBFGSSolver::Solve(const std::function<DiffData<T> (Context<T> *)> & evaluationFunction,Context<T> & context,int iterations=1) const
```

Реализация для этой записи пока не установлена.

<a id="sym-499712"></a>

## LBFGSSolver::SetResidualErrorStoppingCriterion

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/solver/LBFGSSolver.h, строка 36 · function

```
void LBFGSSolver::SetResidualErrorStoppingCriterion(T value)
```

Выполняет присваивание residualErrorStoppingCriterion из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 36–36

```
36 Записывает в residualErrorStoppingCriterion значение value
```

<a id="sym-499713"></a>

## LBFGSSolver::SetPredictionReductionStoppingCriterion

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/solver/LBFGSSolver.h, строка 37 · function

```
void LBFGSSolver::SetPredictionReductionStoppingCriterion(T value)
```

Выполняет присваивание predictionReductionStoppingCriterion из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 37–37

```
37 Записывает в predictionReductionStoppingCriterion значение value
```

<a id="sym-499714"></a>

## LBFGSSolver::SetAbsDeltaStoppingCriterion

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/solver/LBFGSSolver.h, строка 38 · function

```
void LBFGSSolver::SetAbsDeltaStoppingCriterion(T value)
```

Выполняет присваивание absDeltaStoppingCriterion из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 38–38

```
38 Записывает в absDeltaStoppingCriterion значение value
```

<a id="sym-499715"></a>

## LBFGSSolver::SetAbsDeltaStoppingWindow

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/solver/LBFGSSolver.h, строка 39 · function

```
void LBFGSSolver::SetAbsDeltaStoppingWindow(int value)
```

Выполняет присваивание absDeltaStoppingWindow из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 39–39

```
39 Записывает в absDeltaStoppingWindow значение value
```

<a id="sym-499716"></a>

## LBFGSSolver::GetResidualErrorStoppingCriterion

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/solver/LBFGSSolver.h, строка 42 · function

```
T LBFGSSolver::GetResidualErrorStoppingCriterion() const
```

AST · строки 42–42

```
42 Возвращает residualErrorStoppingCriterion
```

<a id="sym-499717"></a>

## LBFGSSolver::GetPredictionReductionStoppingCriterion

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/solver/LBFGSSolver.h, строка 43 · function

```
T LBFGSSolver::GetPredictionReductionStoppingCriterion() const
```

AST · строки 43–43

```
43 Возвращает predictionReductionStoppingCriterion
```

<a id="sym-499718"></a>

## LBFGSSolver::GetAbsDeltaStoppingCriterion

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/solver/LBFGSSolver.h, строка 44 · function

```
T LBFGSSolver::GetAbsDeltaStoppingCriterion() const
```

AST · строки 44–44

```
44 Возвращает absDeltaStoppingCriterion
```

<a id="sym-499719"></a>

## LBFGSSolver::GetAbsDeltaStoppingWindow

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/solver/LBFGSSolver.h, строка 45 · function

```
int LBFGSSolver::GetAbsDeltaStoppingWindow() const
```

AST · строки 45–45

```
45 Возвращает absDeltaStoppingWindow
```

<a id="sym-499720"></a>

## LMSolver::LMSolver

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/solver/LMSolver.h, строка 15 · prototype

```
LMSolver::LMSolver()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-499721"></a>

## LMSolver::Solve

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/solver/LMSolver.h, строка 19 · function

```
bool LMSolver::Solve(const std::function<DiffData<T> (Context<T> *)> & evaluationFunction,int iterations=1,const T epsilon1=T (1e-8),const T epsilon2=T (1e-8)) const
```

AST · строки 19–24

```
22 Объявляет — Context<T> context;
23 Возвращает Solve(evaluationFunction, context, iterations, epsilon1, epsilon2)
```

<a id="sym-499722"></a>

## LMSolver::Solve

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/solver/LMSolver.h, строка 28 · prototype

```
bool LMSolver::Solve(const std::function<DiffData<T> (Context<T> *)> & evaluationFunction,Context<T> & context,const int iterations=1,const T epsilon1=T (1e-8),const T epsilon2=T (1e-8)) const
```

Комментарий исходника

```
epsilon1: stopping criterion for gradient norm
epsilon2: stopping criterion for step size
```

<a id="sym-499723"></a>

## SimpleGaussNewtonSolver::SimpleGaussNewtonSolver

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/solver/SimpleGaussNewtonSolver.h, строка 16 · prototype

```
SimpleGaussNewtonSolver::SimpleGaussNewtonSolver()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-499724"></a>

## SimpleGaussNewtonSolver::Solve

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/solver/SimpleGaussNewtonSolver.h, строка 20 · function

```
bool SimpleGaussNewtonSolver::Solve(const std::function<Cost<T> (Context<T> *)> & costFunction,int iterations,const T regularization,const T epsilon1,const T epsilon2,TaskThreadPool * threadPool) const
```

AST · строки 20–29

```
27 Объявляет — Context<T> context;
28 Возвращает Solve(costFunction, context, iterations, regularization, epsilon1, epsilon2, threadPool)
```

<a id="sym-499725"></a>

## SimpleGaussNewtonSolver::Solve

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/solver/SimpleGaussNewtonSolver.h, строка 33 · prototype

```
bool SimpleGaussNewtonSolver::Solve(const std::function<Cost<T> (Context<T> *)> & costFunction,Context<T> & context,const int iterations,const T regularization,const T epsilon1,const T epsilon2,TaskThreadPool * threadPool) const
```

Комментарий исходника

```
epsilon1: stopping criterion for gradient norm
epsilon2: stopping criterion for step size
```

<a id="sym-499726"></a>

## BilateralFilter::BilateralFilter

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/utils/BilateralFilter.h, строка 12 · prototype

```
BilateralFilter::BilateralFilter()
```

Явное объявление · строки 12–12

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-499727"></a>

## BilateralFilter::CorrelatedFilter

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/utils/BilateralFilter.h, строка 13 · prototype

```
std::vector<Eigen::VectorXf> BilateralFilter::CorrelatedFilter(const std::vector<Eigen::VectorXf> & InUnfilteredControls,const float & InDomainStdDev,const float & InRangeStdDev)
```

[Разбор связанной реализации](symbols-0501.md#sym-500169)

<a id="sym-499728"></a>

## BilateralFilter::IndependentFilter

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/utils/BilateralFilter.h, строка 16 · prototype

```
std::vector<Eigen::VectorXf> BilateralFilter::IndependentFilter(const std::vector<Eigen::VectorXf> & InUnfilteredControls,const float & InDomainStdDev,const float & InRangeStdDev)
```

Реализация для этой записи пока не установлена.

<a id="sym-499729"></a>

## BilateralFilter::CreateGaussianFilter

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/utils/BilateralFilter.h, строка 21 · prototype

```
std::vector<float> BilateralFilter::CreateGaussianFilter(const long long & half_width,const float & InDomainStdDev)
```

[Разбор связанной реализации](symbols-0501.md#sym-500170)

<a id="sym-499730"></a>

## Configuration::Configuration

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/utils/Configuration.h, строка 18 · prototype

```
Configuration::Configuration(const std::string & configName,const std::vector<std::pair<std::string,ConfigurationParameter>> & configParameters)
```

Реализация для этой записи пока не установлена.

<a id="sym-499731"></a>

## Configuration::Set

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/utils/Configuration.h, строка 21 · prototype

```
void Configuration::Set(const Configuration & other,bool ignoreUnknownKeys=false)
```

[Разбор связанной реализации](symbols-0501.md#sym-500173)

<a id="sym-499732"></a>

## Configuration::StringConfiguration

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/utils/Configuration.h, строка 23 · prototype

```
std::map<std::string,std::string> Configuration::StringConfiguration() const
```

[Разбор связанной реализации](symbols-0501.md#sym-500174)

<a id="sym-499733"></a>

## Configuration::SetStringConfiguration

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/utils/Configuration.h, строка 24 · prototype

```
void Configuration::SetStringConfiguration(const std::map<std::string,std::string> & config,bool ignoreUnknownKeys=false)
```

[Разбор связанной реализации](symbols-0501.md#sym-500175)

<a id="sym-499734"></a>

## Configuration::HasParameter

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/utils/Configuration.h, строка 26 · prototype

```
bool Configuration::HasParameter(const std::string & name) const
```

[Разбор связанной реализации](symbols-0501.md#sym-500176)

<a id="sym-499735"></a>

## Configuration::operator []

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/utils/Configuration.h, строка 28 · prototype

```
const ConfigurationParameter & Configuration::operator [](const std::string & name) const
```

[Разбор связанной реализации](symbols-0501.md#sym-500177)

<a id="sym-499736"></a>

## Configuration::operator []

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/utils/Configuration.h, строка 29 · prototype

```
ConfigurationParameter & Configuration::operator [](const std::string & name)
```

[Разбор связанной реализации](symbols-0501.md#sym-500178)

<a id="sym-499737"></a>

## Configuration::Parameters

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/utils/Configuration.h, строка 31 · prototype

```
const std::map<std::string,ConfigurationParameter> & Configuration::Parameters() const
```

[Разбор связанной реализации](symbols-0501.md#sym-500179)

<a id="sym-499738"></a>

## Configuration::Parameters

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/utils/Configuration.h, строка 32 · prototype

```
std::map<std::string,ConfigurationParameter> & Configuration::Parameters()
```

[Разбор связанной реализации](symbols-0501.md#sym-500180)

<a id="sym-499739"></a>

## Configuration::Name

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/utils/Configuration.h, строка 34 · prototype

```
const std::string & Configuration::Name() const
```

[Разбор связанной реализации](symbols-0501.md#sym-500181)

<a id="sym-499740"></a>

## Configuration::AddParameter

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/utils/Configuration.h, строка 36 · prototype

```
void Configuration::AddParameter(const std::string & key,ConfigurationParameter && value)
```

[Разбор связанной реализации](symbols-0501.md#sym-500182)

<a id="sym-499741"></a>

## Configuration::AddConfiguration

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/utils/Configuration.h, строка 37 · prototype

```
void Configuration::AddConfiguration(const std::string & key,const Configuration & config)
```

[Разбор связанной реализации](symbols-0501.md#sym-500183)

<a id="sym-499742"></a>

## Configuration::AddConfiguration

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/utils/Configuration.h, строка 38 · prototype

```
void Configuration::AddConfiguration(const Configuration & config)
```

[Разбор связанной реализации](symbols-0501.md#sym-500184)

<a id="sym-499743"></a>

## Configuration::AddConfigurations

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/utils/Configuration.h, строка 39 · prototype

```
void Configuration::AddConfigurations(const std::vector<Configuration> & configs)
```

[Разбор связанной реализации](symbols-0501.md#sym-500185)

<a id="sym-499744"></a>

## Configuration::ToJson

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/utils/Configuration.h, строка 41 · prototype

```
JsonElement Configuration::ToJson() const
```

[Разбор связанной реализации](symbols-0501.md#sym-500186)

<a id="sym-499745"></a>

## Configuration::FromJson

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/utils/Configuration.h, строка 43 · prototype

```
void Configuration::FromJson(const JsonElement & json,std::vector<std::string> & unspecifiedKeys,std::vector<std::string> & unknownKeys)
```

[Разбор связанной реализации](symbols-0501.md#sym-500188)

<a id="sym-499746"></a>

## Configuration::ParameterOrder

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/utils/Configuration.h, строка 48 · function

```
const std::vector<std::string> & Configuration::ParameterOrder()
```

Границы Ctags · строки 48–50

```
49 Возвращает m_paramOrder
```

<a id="sym-499747"></a>

## Configuration::FromJson

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/utils/Configuration.h, строка 53 · prototype

```
void Configuration::FromJson(const JsonElement & json,std::vector<std::string> & unspecifiedKeys,std::vector<std::string> & unknownKeys,const std::string & prefix)
```

[Разбор связанной реализации](symbols-0501.md#sym-500189)

<a id="sym-499748"></a>

## detail::IsType

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/utils/ConfigurationParameter.h, строка 20 · function

```
bool detail::IsType(const ConfigurationParameterVariant & value)
```

AST · строки 20–20

```
20 Возвращает std::holds_alternative<T>(value)
```

<a id="sym-499749"></a>

## detail::Value

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/utils/ConfigurationParameter.h, строка 22 · function

```
T & detail::Value(ConfigurationParameterVariant & value)
```

Границы Ctags с фрагментами · строки 22–30

```
24 Если (std::holds_alternative<T>(value))
24   Возвращает std::get<T>(value)
25 Ветка препроцессора — #if defined(WITH_EDITOR)
26   Операция — else { CARBON_CRITICAL("Not a valid config parameter type"); }
27   Ветка препроцессора — #else
28     Операция — else { CARBON_CRITICAL("Not a config parameter of type {}", typeid(T).name()); }
```

<a id="sym-499750"></a>

## detail::Value

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/utils/ConfigurationParameter.h, строка 32 · function

```
const T & detail::Value(const ConfigurationParameterVariant & value)
```

Границы Ctags с фрагментами · строки 32–40

```
34 Если (std::holds_alternative<T>(value))
34   Возвращает std::get<T>(value)
35 Ветка препроцессора — #if defined(WITH_EDITOR)
36   Операция — else { CARBON_CRITICAL("Not a valid config parameter type"); }
37   Ветка препроцессора — #else
38     Операция — else { CARBON_CRITICAL("Not a config parameter of type {}", typeid(T).name()); }
```

<a id="sym-499751"></a>

## detail::AsString

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/utils/ConfigurationParameter.h, строка 42 · function

```
std::string detail::AsString(const ConfigurationParameterVariant & value)
```

AST · строки 42–77

```
44 Возвращает std::visit([](auto&& arg) { using T = std::decay_t<decltype(arg)>; if constexpr (std::is_same_v<T, int> ) { return std::to_string(arg); } else if constexpr (std::is_same_v<T, float> ) { return std::to_string(arg); } else if constexpr (std::is_same_v<T, double> ) { return std::to_string(arg); } else if constexpr (std::is_same_v<T, bool> ) { return std::string(arg ? "True" : "False"); } else if constexpr (std::is_same_v<T, std::string> ) { return arg; } else if constexpr (std::is_same_v<T, Configuration> ) { static_assert("cannot retrieve sub configuration as string"); return std::string(); } else { static_assert(TITAN_NAMESPACE::always_false<T>::value, "non-exhaustive visitor!"); return std::string(); } }, value)
```

<a id="sym-499752"></a>

## detail::AsString::__anoncd63a42f0102

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/utils/ConfigurationParameter.h, строка 44 · function

```
detail::AsString::__anoncd63a42f0102(auto&& arg)
```

Лямбда AST · строки 44–76

```
44 Захват лямбды — []
45 Операция — using T = std::decay_t<decltype(arg)>;
46 Если (std::is_same_v<T, int> )
48   Возвращает std::to_string(arg)
50 Иначе
50   Если (std::is_same_v<T, float> )
52     Возвращает std::to_string(arg)
54   Иначе
54     Если (std::is_same_v<T, double> )
56       Возвращает std::to_string(arg)
58     Иначе
58       Если (std::is_same_v<T, bool> )
60         Возвращает std::string(arg ? "True" : "False")
62       Иначе
62         Если (std::is_same_v<T, std::string> )
64           Возвращает arg
66         Иначе
66           Если (std::is_same_v<T, Configuration> )
68             Операция — static_assert("cannot retrieve sub configuration as string");
69             Возвращает std::string()
71           Иначе
73             Операция — static_assert(TITAN_NAMESPACE::always_false<T>::value, "non-exhaustive visitor!");
74             Возвращает std::string()
```

<a id="sym-499753"></a>

## ConfigurationParameter::ConfigurationParameter

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/utils/ConfigurationParameter.h, строка 88 · function

```
ConfigurationParameter::ConfigurationParameter()
```

AST · строки 88–91

```
88 Инициализирует — : m_value(int(0)), m_rangeStart(int(0)), m_rangeEnd(int(0))
90 Вызывает CARBON_CRITICAL("Creating config parameter of invalid type")
```

<a id="sym-499754"></a>

## ConfigurationParameter::ConfigurationParameter

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/utils/ConfigurationParameter.h, строка 96 · function

```
ConfigurationParameter::ConfigurationParameter(bool value)
```

AST · строки 96–97

```
96 Инициализирует — : m_value(value), m_rangeStart(int(0)), m_rangeEnd(int(0))
97 Пустое тело функции.
```

<a id="sym-499755"></a>

## ConfigurationParameter::ConfigurationParameter

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/utils/ConfigurationParameter.h, строка 99 · function

```
ConfigurationParameter::ConfigurationParameter(int value,int rangeStart=0,int rangeEnd=1)
```

AST · строки 99–100

```
99 Инициализирует — : m_value(value), m_rangeStart(rangeStart), m_rangeEnd(rangeEnd)
100 Пустое тело функции.
```

<a id="sym-499756"></a>

## ConfigurationParameter::ConfigurationParameter

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/utils/ConfigurationParameter.h, строка 102 · function

```
ConfigurationParameter::ConfigurationParameter(float value,float rangeStart=0.0f,float rangeEnd=1.0f)
```

AST · строки 102–104

```
102 Инициализирует — : m_value(value), m_rangeStart(rangeStart), m_rangeEnd(rangeEnd)
104 Пустое тело функции.
```

<a id="sym-499757"></a>

## ConfigurationParameter::ConfigurationParameter

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/utils/ConfigurationParameter.h, строка 106 · function

```
ConfigurationParameter::ConfigurationParameter(double value,double rangeStart=0.0,double rangeEnd=1.0)
```

AST · строки 106–108

```
106 Инициализирует — : m_value(value), m_rangeStart(rangeStart), m_rangeEnd( rangeEnd)
108 Пустое тело функции.
```

<a id="sym-499758"></a>

## ConfigurationParameter::ConfigurationParameter

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/utils/ConfigurationParameter.h, строка 110 · function

```
ConfigurationParameter::ConfigurationParameter(const std::string & value)
```

AST · строки 110–111

```
110 Инициализирует — : m_value(value), m_rangeStart(int(0)), m_rangeEnd(int(0))
111 Пустое тело функции.
```

<a id="sym-499759"></a>

## ConfigurationParameter::ConfigurationParameter

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/utils/ConfigurationParameter.h, строка 113 · function

```
ConfigurationParameter::ConfigurationParameter(const char * value)
```

AST · строки 113–114

```
113 Инициализирует — : ConfigurationParameter(std::string(value))
114 Пустое тело функции.
```

<a id="sym-499760"></a>

## ConfigurationParameter::ConfigurationParameter

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/utils/ConfigurationParameter.h, строка 116 · function

```
ConfigurationParameter::ConfigurationParameter(Configuration value)
```

AST · строки 116–117

```
116 Инициализирует — : m_value(value), m_rangeStart(int(0)), m_rangeEnd(int(0))
117 Пустое тело функции.
```

<a id="sym-499761"></a>

## ConfigurationParameter::Set

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/utils/ConfigurationParameter.h, строка 119 · function

```
void ConfigurationParameter::Set(const std::string & value)
```

AST · строки 119–159

```
121 Если (std::holds_alternative<bool>(m_value))
123   Если ((value == "True") || (value == "true") || (value == "Yes") || (value == "yes"))
125     Записывает в m_value значение true
127   Иначе
127     Если ((value == "False") || (value == "false") || (value == "No") || (value == "no"))
129       Записывает в m_value значение false
131     Иначе
133       Вызывает CARBON_CRITICAL("Value cannot be converted to bool")
136 Иначе
136   Если (std::holds_alternative<int>(m_value))
139     Записывает в m_value значение std::stoi(value)
141   Иначе
141     Если (std::holds_alternative<float>(m_value))
144       Записывает в m_value значение std::stof(value)
146     Иначе
146       Если (std::holds_alternative<double>(m_value))
149         Записывает в m_value значение std::stod(value)
151       Иначе
151         Если (std::holds_alternative<std::string>(m_value))
153           Записывает в m_value значение value
155         Иначе
157           Вызывает LOG_WARNING("cannot set a config parameter of type \"Configuration\"")
```

<a id="sym-499762"></a>

## ConfigurationParameter::Set

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/utils/ConfigurationParameter.h, строка 161 · function

```
void ConfigurationParameter::Set(float value)
```

AST · строки 161–166

```
163 Если (std::holds_alternative<float>(m_value))
163   Записывает в m_value значение float(value)
164 Иначе
164   Если (std::holds_alternative<double>(m_value))
164     Записывает в m_value значение (double)value
165   Иначе
165     Вызывает CARBON_CRITICAL("Not a config parameter of type float")
```

<a id="sym-499763"></a>

## ConfigurationParameter::Set

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/utils/ConfigurationParameter.h, строка 168 · function

```
void ConfigurationParameter::Set(double value)
```

AST · строки 168–173

```
170 Если (std::holds_alternative<double>(m_value))
170   Записывает в m_value значение value
171 Иначе
171   Если (std::holds_alternative<float>(m_value))
171     Записывает в m_value значение (float)value
172   Иначе
172     Вызывает CARBON_CRITICAL("Not a config parameter of type double")
```

<a id="sym-499764"></a>

## ConfigurationParameter::Set

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/utils/ConfigurationParameter.h, строка 175 · function

```
void ConfigurationParameter::Set(int value)
```

AST · строки 175–179

```
177 Если (std::holds_alternative<int>(m_value))
177   Записывает в m_value значение value
178 Иначе
178   Вызывает CARBON_CRITICAL("Not a config parameter of type integer")
```

<a id="sym-499765"></a>

## ConfigurationParameter::Set

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/utils/ConfigurationParameter.h, строка 181 · function

```
void ConfigurationParameter::Set(bool value)
```

AST · строки 181–185

```
183 Если (std::holds_alternative<bool>(m_value))
183   Записывает в m_value значение value
184 Иначе
184   Вызывает CARBON_CRITICAL("Not a config parameter of type bool")
```

<a id="sym-499766"></a>

## ConfigurationParameter::Value

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/utils/ConfigurationParameter.h, строка 188 · function

```
const T & ConfigurationParameter::Value() const
```

Границы Ctags · строки 188–192

```
190 Операция — using base_type = typename std::remove_cv<typename std::remove_reference<T>::type>::type;
191 Возвращает detail::Value<base_type>(m_value)
```

<a id="sym-499767"></a>

## ConfigurationParameter::Value

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/utils/ConfigurationParameter.h, строка 194 · function

```
T & ConfigurationParameter::Value()
```

Границы Ctags · строки 194–206

```
196 Операция — using base_type = typename std::remove_cv<typename std::remove_reference<T>::type>::type;
197 Если (!std::holds_alternative<T>(m_value))
199   Ветка препроцессора — #if defined(WITH_EDITOR)
200     Вызывает CARBON_CRITICAL("parameter \"{}\" does not hold value of correct type", m_name)
201     Ветка препроцессора — #else
202       Вызывает CARBON_CRITICAL("parameter \"{}\" does not hold value {} (instead it has {})", m_name, typeid(T).name(), AsString())
205 Возвращает detail::Value<base_type>(m_value)
```

<a id="sym-499768"></a>

## ConfigurationParameter::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/utils/ConfigurationParameter.h, строка 210 · function

```
ConfigurationParameter & ConfigurationParameter::operator =(const T & v)
```

Границы Ctags · строки 210–210

```
210 Вызывает Set(v)
210 Возвращает *this
```

<a id="sym-499769"></a>

## ConfigurationParameter::AsString

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/utils/ConfigurationParameter.h, строка 213 · function

```
std::string ConfigurationParameter::AsString() const
```

Возвращает результат detail::AsString с аргументами m_value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 213–213

```
213 Возвращает detail::AsString(m_value)
```

<a id="sym-499770"></a>

## ConfigurationParameter::Range

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/utils/ConfigurationParameter.h, строка 216 · function

```
std::pair<T,T> ConfigurationParameter::Range() const
```

AST · строки 216–216

```
216 Возвращает std::pair<T, T>(std::get<T>(m_rangeStart), std::get<T>(m_rangeEnd))
```

<a id="sym-499771"></a>

## ConfigurationParameter::IsType

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/utils/ConfigurationParameter.h, строка 219 · function

```
bool ConfigurationParameter::IsType() const
```

AST · строки 219–219

```
219 Возвращает detail::IsType<T>(m_value)
```

<a id="sym-499772"></a>

## ConfigurationParameter::operator []

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/utils/ConfigurationParameter.h, строка 221 · function

```
ConfigurationParameter & ConfigurationParameter::operator [](const std::string & name)
```

Границы Ctags · строки 221–225

```
223 Если (std::holds_alternative<Configuration>(m_value))
223   Возвращает std::get<Configuration>(m_value)[name]
224 Иначе
224   Вызывает CARBON_CRITICAL("Not a config parameter of type Configuration - cannot access an element with name \"{}\".", name)
```

<a id="sym-499773"></a>

## ConfigurationParameter::operator []

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/utils/ConfigurationParameter.h, строка 227 · function

```
const ConfigurationParameter & ConfigurationParameter::operator [](const std::string & name) const
```

Границы Ctags · строки 227–231

```
229 Если (std::holds_alternative<Configuration>(m_value))
229   Возвращает std::get<Configuration>(m_value)[name]
230 Иначе
230   Вызывает CARBON_CRITICAL("Not a config parameter of type Configuration - cannot access an element with name \"{}\".", name)
```

<a id="sym-499774"></a>

## ConfigurationParameter::operator []

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/utils/ConfigurationParameter.h, строка 233 · function

```
ConfigurationParameter & ConfigurationParameter::operator [](const char * name)
```

Границы Ctags · строки 233–237

```
235 Если (std::holds_alternative<Configuration>(m_value))
235   Возвращает std::get<Configuration>(m_value)[name]
236 Иначе
236   Вызывает CARBON_CRITICAL("Not a config parameter of type Configuration - cannot access an element with name \"{}\".", name)
```

<a id="sym-499775"></a>

## ConfigurationParameter::operator []

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/include/nls/utils/ConfigurationParameter.h, строка 239 · function

```
const ConfigurationParameter & ConfigurationParameter::operator [](const char * name) const
```

Границы Ctags · строки 239–243

```
241 Если (std::holds_alternative<Configuration>(m_value))
241   Возвращает std::get<Configuration>(m_value)[name]
242 Иначе
242   Вызывает CARBON_CRITICAL("Not a config parameter of type Configuration - cannot access an element with name \"{}\".", name)
```

<a id="sym-499776"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/BlockJacobian.cpp, строка 7 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 7–12

```
12 Пустое тело функции.
```

<a id="sym-499777"></a>

## BlockJacobian::BlockJacobian

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/BlockJacobian.cpp, строка 15 · function

```
BlockJacobian::BlockJacobian(const std::shared_ptr<const DenseMatrixType> & denseMatrix,int startCol)
```

AST · строки 15–17

```
16 Инициализирует — : m_blocks({ { std::shared_ptr<const SparseMatrixType>(), denseMatrix, startCol, int(denseMatrix->cols()) + startCol, T(1) } })
17 Пустое тело функции.
```

<a id="sym-499778"></a>

## BlockJacobian::Rows

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/BlockJacobian.cpp, строка 20 · function

```
int BlockJacobian::Rows() const
```

AST · строки 20–23

```
22 Возвращает int(m_blocks.front().sparseMatrix ? m_blocks.front().sparseMatrix->rows() : m_blocks.front().denseMatrix->rows())
```

<a id="sym-499779"></a>

## BlockJacobian::Cols

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/BlockJacobian.cpp, строка 26 · function

```
int BlockJacobian::Cols() const
```

AST · строки 26–29

```
28 Возвращает m_blocks.back().endCol
```

<a id="sym-499780"></a>

## BlockJacobian::StartCol

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/BlockJacobian.cpp, строка 32 · function

```
int BlockJacobian::StartCol() const
```

AST · строки 32–35

```
34 Возвращает m_blocks.front().startCol
```

<a id="sym-499781"></a>

## BlockJacobian::NonZeros

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/BlockJacobian.cpp, строка 38 · function

```
int BlockJacobian::NonZeros() const
```

AST · строки 38–53

```
40 Объявляет — Eigen::Index nonzeros = 0;
41 Перебор — for (const Block& block : m_blocks)
43   Если (block.sparseMatrix)
45     Обновляет nonzeros операцией += с block.sparseMatrix->nonZeros()
47   Иначе
49     Обновляет nonzeros операцией += с block.denseMatrix->rows() * block.denseMatrix->cols()
52 Возвращает int(nonzeros)
```

<a id="sym-499782"></a>

## BlockJacobian::NonZeros

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/BlockJacobian.cpp, строка 56 · function

```
int BlockJacobian::NonZeros(int r) const
```

AST · строки 56–71

```
58 Объявляет — Eigen::Index nonzeros = 0;
59 Перебор — for (const Block& block : m_blocks)
61   Если (block.sparseMatrix)
63     Обновляет nonzeros операцией += с block.sparseMatrix->outerIndexPtr()[r + 1] - block.sparseMatrix->outerIndexPtr()[r]
65   Иначе
67     Обновляет nonzeros операцией += с block.denseMatrix->cols()
70 Возвращает int(nonzeros)
```

<a id="sym-499783"></a>

## BlockJacobian::AsSparseMatrix

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/BlockJacobian.cpp, строка 74 · function

```
std::shared_ptr<const typename BlockJacobian<T>::SparseMatrixType> BlockJacobian::AsSparseMatrix() const
```

AST · строки 74–106

```
76 Если ((m_blocks.size() == 1) && m_blocks.front().sparseMatrix && (m_blocks.front().scale == T(1)))
78   Возвращает m_blocks.front().sparseMatrix
81 Объявляет — auto smat = std::make_shared<SparseMatrixType>(Rows(), Cols());
82 Вызывает smat->reserve(NonZeros())
83 Цикл — for (int r = 0; r < Rows(); ++r)
85   Вызывает smat->startVec(r)
86   Перебор — for (const Block& block : m_blocks)
88     Если (block.sparseMatrix)
90       Цикл — for (typename SparseMatrixType::InnerIterator it(*block.sparseMatrix, r); it; ++it)
92         Записывает в smat->insertBackByOuterInner(r, it.col()) значение block.scale * it.value()
95     Иначе
97       Цикл — for (int c = 0; c < int(block.denseMatrix->cols()); ++c)
99         Записывает в smat->insertBackByOuterInner(r, c + block.startCol) значение block.scale * (*block.denseMatrix)(r, c)
104 Вызывает smat->finalize()
105 Возвращает smat
```

<a id="sym-499784"></a>

## BlockJacobian::CopyToDenseMatrix

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/BlockJacobian.cpp, строка 109 · function

```
void BlockJacobian::CopyToDenseMatrix(Eigen::Ref<Eigen::Matrix<T,-1,-1,Eigen::RowMajor>> dense) const
```

AST · строки 109–142

```
111 Если (Cols() - StartCol() != int(dense.cols()))
113   Вызывает CARBON_CRITICAL("number of columns do not match: {} vs {}", Cols() - StartCol(), dense.cols())
115 Если (int(dense.rows()) != Rows())
117   Вызывает CARBON_CRITICAL("number of rows do not match")
119 Объявляет — const int startCol = StartCol();
120 Объявляет — const int rows = Rows();
121 Цикл — for (size_t i = 0; i < m_blocks.size(); ++i)
123   Если (i > 0)
125     Объявляет — const int zeroCols = m_blocks[i].startCol - m_blocks[i - 1].endCol;
126     Вызывает dense.block(0, m_blocks[i].startCol - startCol, Rows(), zeroCols).setZero()
128   Объявляет — const int dataCols = m_blocks[i].endCol - m_blocks[i].startCol;
129   Если (m_blocks[i].sparseMatrix)
131     Записывает в dense.block(0, m_blocks[i].startCol - startCol, rows, dataCols) значение m_blocks[i].scale * m_blocks[i].sparseMatrix->block(0, m_blocks[i].startCol, Rows(), m_blocks[i].endCol - m_blocks[i].startCol)
137   Иначе
139     Записывает в dense.block(0, m_blocks[i].startCol - startCol, rows, dataCols) значение m_blocks[i].scale * (*m_blocks[i].denseMatrix)
```

<a id="sym-499785"></a>

## BlockJacobian::Premultiply

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/BlockJacobian.cpp, строка 145 · function

```
std::shared_ptr<const BlockJacobian<T>> BlockJacobian::Premultiply(const SparseMatrixType & sparseMat) const
```

AST · строки 145–165

```
147 Объявляет — std::shared_ptr<BlockJacobian<T>> newBlockJacobian = std::make_shared<BlockJacobian<T>>();
148 Объявляет — auto& newBlocks = newBlockJacobian->m_blocks;
149 Вызывает newBlocks.reserve(m_blocks.size())
150 Перебор — for (const Block& block : m_blocks)
152   Если (block.sparseMatrix)
154     Объявляет — std::shared_ptr<SparseMatrixType> sparseMatrix = std::make_shared<SparseMatrixType>();
155     Вызывает SparseMatrixMultiply(sparseMat, false, *block.sparseMatrix, false, *sparseMatrix)
156     Вызывает newBlocks.emplace_back(Block{ sparseMatrix, std::shared_ptr<const DenseMatrixType>(), block.startCol, block.endCol, block.scale })
158   Иначе
160     Вызывает newBlocks.emplace_back(Block{ std::shared_ptr<const SparseMatrixType>(), std::make_shared<const DenseMatrixType>( sparseMat * *block.denseMatrix), block.startCol, block.endCol, block.scale })
164 Возвращает newBlockJacobian
```

<a id="sym-499786"></a>

## BlockJacobian::Add

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/BlockJacobian.cpp, строка 168 · function

```
std::shared_ptr<const BlockJacobian<T>> BlockJacobian::Add(const BlockJacobian<T> & other) const
```

AST · строки 168–251

```
170 Если (other.Rows() != Rows())
172   Вызывает CARBON_CRITICAL("number of rows are not matching: {} vs {}", Rows(), other.Rows())
174 Объявляет — std::shared_ptr<BlockJacobian<T>> newBlockJacobian = std::make_shared<BlockJacobian<T>>();
175 Объявляет — auto& newBlocks = newBlockJacobian->m_blocks;
176 Вызывает newBlocks.reserve(m_blocks.size() + other.m_blocks.size())
177 Объявляет — size_t i0 = 0;
178 Объявляет — size_t i1 = 0;
179 Цикл с условием — while (i0 < m_blocks.size() && i1 < other.m_blocks.size())
181   Объявляет — const auto& thisBlock = m_blocks[i0];
182   Объявляет — const auto& otherBlock = other.m_blocks[i1];
183   Если (thisBlock.endCol <= otherBlock.startCol)
185     Вызывает newBlocks.push_back(thisBlock)
186     Операция — ++i0
188   Иначе
188     Если (otherBlock.endCol <= thisBlock.startCol)
190       Вызывает newBlocks.push_back(otherBlock)
191       Операция — ++i1
193     Иначе
193       Если ((thisBlock.startCol == otherBlock.startCol) && (thisBlock.endCol == otherBlock.endCol))
195         Если (thisBlock.sparseMatrix && otherBlock.sparseMatrix)
198           Объявляет — SparseMatrixType sum = thisBlock.scale * (*thisBlock.sparseMatrix) + otherBlock.scale * (*otherBlock.sparseMatrix);
199           Вызывает newBlocks.push_back(Block{ std::make_shared<SparseMatrixType>(std::move(sum)), std::shared_ptr<const DenseMatrixType>(), thisBlock.startCol, thisBlock.endCol, T(1) })
202         Иначе
202           Если (thisBlock.denseMatrix && otherBlock.denseMatrix)
205             Объявляет — DenseMatrixType sum = thisBlock.scale * (*thisBlock.denseMatrix) + otherBlock.scale * (*otherBlock.denseMatrix);
206             Вызывает newBlocks.push_back(Block{ std::shared_ptr<const SparseMatrixType>(), std::make_shared<DenseMatrixType>(std::move( sum)), thisBlock.startCol, thisBlock.endCol, T( 1) })
210           Иначе
210             Если (thisBlock.sparseMatrix && otherBlock.denseMatrix)
213               Объявляет — DenseMatrixType sum = thisBlock.scale * (thisBlock.sparseMatrix->block(0, thisBlock.startCol, Rows(), thisBlock.endCol - thisBlock.startCol)) + otherBlock.scale * (*otherBlock.denseMatrix);
218               Вызывает newBlocks.push_back(Block{ std::shared_ptr<const SparseMatrixType>(), std::make_shared<DenseMatrixType>(std::move( sum)), thisBlock.startCol, thisBlock.endCol, T( 1) })
222             Иначе
222               Если (thisBlock.denseMatrix && otherBlock.sparseMatrix)
225                 Объявляет — DenseMatrixType sum = thisBlock.scale * (*thisBlock.denseMatrix) + otherBlock.scale * (otherBlock.sparseMatrix->block(0, otherBlock.startCol, Rows(), otherBlock.endCol - otherBlock.startCol));
230                 Вызывает newBlocks.push_back(Block{ std::shared_ptr<const SparseMatrixType>(), std::make_shared<DenseMatrixType>(std::move( sum)), thisBlock.startCol, thisBlock.endCol, T( 1) })
234         Операция — ++i0
235         Операция — ++i1
237       Иначе
239         Вызывает CARBON_CRITICAL("block jacobians do not support partially overlapping jacobian blocks")
242 Цикл с условием — while (i0 < m_blocks.size())
244   Вызывает newBlocks.push_back(m_blocks[i0++])
246 Цикл с условием — while (i1 < other.m_blocks.size())
248   Вызывает newBlocks.push_back(other.m_blocks[i1++])
250 Возвращает newBlockJacobian
```

<a id="sym-499787"></a>

## BlockJacobian::Subtract

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/BlockJacobian.cpp, строка 254 · function

```
std::shared_ptr<const BlockJacobian<T>> BlockJacobian::Subtract(const BlockJacobian<T> & other) const
```

AST · строки 254–257

```
256 Возвращает Add(*other.Scale(T(-1)))
```

<a id="sym-499788"></a>

## BlockJacobian::Scale

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/BlockJacobian.cpp, строка 260 · function

```
std::shared_ptr<const BlockJacobian<T>> BlockJacobian::Scale(T scale) const
```

AST · строки 260–268

```
262 Объявляет — std::shared_ptr<BlockJacobian<T>> newBlockJacobian = std::make_shared<BlockJacobian<T>>(*this);
263 Перебор — for (Block& block : newBlockJacobian->m_blocks)
265   Обновляет block.scale операцией *= с scale
267 Возвращает newBlockJacobian
```

<a id="sym-499789"></a>

## BlockJacobian::RowGather

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/BlockJacobian.cpp, строка 271 · function

```
std::shared_ptr<const BlockJacobian<T>> BlockJacobian::RowGather(const Eigen::VectorX<int> & blockIndices,int blockSize) const
```

AST · строки 271–298

```
273 Объявляет — std::shared_ptr<BlockJacobian<T>> newBlockJacobian = std::make_shared<BlockJacobian<T>>();
274 Объявляет — auto& newBlocks = newBlockJacobian->m_blocks;
275 Вызывает newBlocks.reserve(m_blocks.size())
276 Перебор — for (const Block& block : m_blocks)
278   Если (block.sparseMatrix)
280     Объявляет — std::shared_ptr<SparseMatrixType> jacobian = std::make_shared<SparseMatrixType>();
281     Записывает в *jacobian значение TITAN_NAMESPACE::RowGather(*block.sparseMatrix, blockIndices, blockSize)
282     Вызывает newBlocks.emplace_back(Block{ std::move(jacobian), std::shared_ptr<const DenseMatrixType>(), block.startCol, block.endCol, block.scale })
284   Иначе
286     Объявляет — std::shared_ptr<DenseMatrixType> jacobian = std::make_shared<DenseMatrixType>((int)blockIndices.size() * blockSize, block.endCol - block.startCol);
287     Цикл — for (int i = 0; i < (int)blockIndices.size(); ++i)
289       Цикл — for (int j = 0; j < blockSize; ++j)
291         Записывает в jacobian->row(i * blockSize + j) значение block.denseMatrix->row(blockIndices[i] * blockSize + j)
294     Вызывает newBlocks.emplace_back(Block{ std::shared_ptr<const SparseMatrixType>(), std::move(jacobian), block.startCol, block.endCol, block.scale })
297 Возвращает newBlockJacobian
```

<a id="sym-499790"></a>

## BlockJacobian::RowScatter

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/BlockJacobian.cpp, строка 301 · function

```
std::shared_ptr<const BlockJacobian<T>> BlockJacobian::RowScatter(int outputSize,const Eigen::VectorX<int> & blockIndices,int blockSize) const
```

AST · строки 301–329

```
303 Объявляет — std::shared_ptr<BlockJacobian<T>> newBlockJacobian = std::make_shared<BlockJacobian<T>>();
304 Объявляет — auto& newBlocks = newBlockJacobian->m_blocks;
305 Вызывает newBlocks.reserve(m_blocks.size())
306 Перебор — for (const Block& block : m_blocks)
308   Если (block.sparseMatrix)
310     Объявляет — std::shared_ptr<SparseMatrixType> jacobian = std::make_shared<SparseMatrixType>();
311     Записывает в *jacobian значение TITAN_NAMESPACE::RowScatter(*block.sparseMatrix, outputSize, blockIndices, blockSize)
312     Вызывает newBlocks.emplace_back(Block{ std::move(jacobian), std::shared_ptr<const DenseMatrixType>(), block.startCol, block.endCol, block.scale })
314   Иначе
316     Объявляет — std::shared_ptr<DenseMatrixType> jacobian = std::make_shared<DenseMatrixType>(outputSize, block.endCol - block.startCol);
317     Вызывает jacobian->setZero()
318     Цикл — for (int i = 0; i < (int)blockIndices.size(); ++i)
320       Цикл — for (int j = 0; j < blockSize; ++j)
322         Записывает в jacobian->row(blockIndices[i] * blockSize + j) значение block.denseMatrix->row(i * blockSize + j)
325     Вызывает newBlocks.emplace_back(Block{ std::shared_ptr<const SparseMatrixType>(), std::move(jacobian), block.startCol, block.endCol, block.scale })
328 Возвращает newBlockJacobian
```

<a id="sym-499791"></a>

## BlockJacobian::Repeat

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/BlockJacobian.cpp, строка 332 · function

```
std::shared_ptr<const BlockJacobian<T>> BlockJacobian::Repeat(int N) const
```

AST · строки 332–352

```
334 Объявляет — std::shared_ptr<BlockJacobian<T>> newBlockJacobian = std::make_shared<BlockJacobian<T>>();
335 Объявляет — auto& newBlocks = newBlockJacobian->m_blocks;
336 Вызывает newBlocks.reserve(m_blocks.size())
337 Перебор — for (const Block& block : m_blocks)
339   Если (block.sparseMatrix)
341     Объявляет — std::shared_ptr<SparseMatrixType> repeatedJacobian = std::make_shared<SparseMatrixType>();
342     Вызывает RepeatRowsOfSparseMatrix<T>(*block.sparseMatrix, *repeatedJacobian, N)
343     Вызывает newBlocks.emplace_back(Block{ std::move(repeatedJacobian), std::shared_ptr<const DenseMatrixType>(), block.startCol, block.endCol, block.scale })
345   Иначе
347     Объявляет — auto repeated = std::make_shared<DenseMatrixType>(block.denseMatrix->replicate(N, 1));
348     Вызывает newBlocks.emplace_back(Block{ std::shared_ptr<const SparseMatrixType>(), std::move(repeated), block.startCol, block.endCol, block.scale })
351 Возвращает newBlockJacobian
```

<a id="sym-499792"></a>

## BlockJacobian::Row

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/BlockJacobian.cpp, строка 355 · function

```
Eigen::SparseVector<T> BlockJacobian::Row(int row) const
```

AST · строки 355–379

```
357 Объявляет — Eigen::SparseVector<T> svec(this->Cols());
358 Вызывает svec.reserve(NonZeros(row))
359 Вызывает svec.startVec(0)
360 Перебор — for (const Block& block : m_blocks)
362   Если (block.sparseMatrix)
364     Цикл — for (int idx = block.sparseMatrix->outerIndexPtr()[row]; idx < block.sparseMatrix->outerIndexPtr()[row + 1]; ++idx)
366       Записывает в svec.insertBack(block.sparseMatrix->innerIndexPtr()[idx]) значение block.scale * block.sparseMatrix->valuePtr()[idx]
369   Иначе
371     Цикл — for (Eigen::Index i = 0; i < block.denseMatrix->cols(); ++i)
373       Записывает в svec.insertBack(block.startCol + i) значение block.scale * (*block.denseMatrix)(row, i)
377 Вызывает svec.finalize()
378 Возвращает svec
```

<a id="sym-499793"></a>

## BlockJacobian::AddJx

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/BlockJacobian.cpp, строка 382 · function

```
void BlockJacobian::AddJx(Eigen::Ref<Eigen::VectorX<T>> result,const Eigen::Ref<const Eigen::VectorX<T>> & x,const T scale) const
```

AST · строки 382–398

```
384 Вызывает CARBON_PRECONDITION(int(result.size()) == this->Rows(), "the output vector must match the number of rows")
385 Вызывает CARBON_PRECONDITION(int(x.size()) == this->Cols(), "the input vector must match the number of columns")
387 Перебор — for (const Block& block : m_blocks)
389   Если (block.sparseMatrix)
391     Обновляет result операцией += с (block.scale * scale) * ((*block.sparseMatrix) * x)
393   Иначе
395     Обновляет result операцией += с (block.scale * scale) * ((*block.denseMatrix) * x.segment(block.startCol, block.endCol - block.startCol))
```

<a id="sym-499794"></a>

## BlockJacobian::AddJtx

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/BlockJacobian.cpp, строка 401 · function

```
void BlockJacobian::AddJtx(Eigen::Ref<Eigen::VectorX<T>> result,const Eigen::Ref<const Eigen::VectorX<T>> & x,const T scale) const
```

AST · строки 401–417

```
403 Вызывает CARBON_PRECONDITION(int(result.size()) == this->Cols(), "the output vector must match the number of columns")
404 Вызывает CARBON_PRECONDITION(int(x.size()) == this->Rows(), "the input vector must match the number of rows")
406 Перебор — for (const Block& block : m_blocks)
408   Если (block.sparseMatrix)
410     Обновляет result.head(block.endCol) операцией += с (block.scale * scale) * (block.sparseMatrix->transpose() * x)
412   Иначе
414     Обновляет result.segment(block.startCol, block.endCol - block.startCol) операцией += с (block.scale * scale) * (block.denseMatrix->transpose() * x)
```

<a id="sym-499795"></a>

## BlockJacobian::AddSparseJtJLower

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/BlockJacobian.cpp, строка 420 · function

```
void BlockJacobian::AddSparseJtJLower(std::vector<Eigen::Triplet<T>> & JtJ,const T scale) const
```

AST · строки 420–528

```
422 Цикл — for (size_t i = 0; i < m_blocks.size(); ++i)
424   Цикл — for (size_t j = 0; j <= i; ++j)
426     Если (i == j)
428       Объявляет — const auto& block = m_blocks[i];
429       Объявляет — const T totScale = block.scale * block.scale * scale;
430       Если (block.sparseMatrix)
432         Цикл — for (int r = 0; r < (int)block.sparseMatrix->rows(); ++r)
434           Цикл — for (typename SparseMatrix<T>::InnerIterator it(*block.sparseMatrix, r); it; ++it)
436             Цикл — for (typename SparseMatrix<T>::InnerIterator it2(*block.sparseMatrix, r); it2; ++it2)
438               Если (it2.col() <= it.col())
440                 Вызывает JtJ.push_back(Eigen::Triplet<T>((int)it.col(), (int)it2.col(), totScale * it.value() * it2.value()))
442               Иначе
444                 Выходит из ближайшего цикла или switch — break;
450       Иначе
452         Объявляет — const Eigen::Matrix<T, -1, -1, Eigen::RowMajor> res = (block.denseMatrix->transpose() * (*block.denseMatrix)).template triangularView<Eigen::Lower>();
454         Цикл — for (int r = 0; r < (int)res.rows(); ++r)
456           Цикл — for (int c = 0; c <= r; ++c)
458             Вызывает JtJ.push_back(Eigen::Triplet<T>(block.startCol + r, block.startCol + c, totScale * res(r, c)))
463     Иначе
465       Объявляет — const auto& b1 = m_blocks[i];
466       Объявляет — const auto& b2 = m_blocks[j];
467       Объявляет — const T totScale = b1.scale * b2.scale * scale;
468       Если (b1.sparseMatrix)
470         Если (b2.sparseMatrix)
472           Цикл — for (int r = 0; r < (int)b1.sparseMatrix->rows(); ++r)
474             Цикл — for (typename SparseMatrix<T>::InnerIterator it(*b1.sparseMatrix, r); it; ++it)
476               Цикл — for (typename SparseMatrix<T>::InnerIterator it2(*b2.sparseMatrix, r); it2; ++it2)
478                 Вызывает JtJ.push_back(Eigen::Triplet<T>((int)it.col(), (int)it2.col(), totScale * it.value() * it2.value()))
483         Иначе
485           Объявляет — const Eigen::Matrix<T, -1, -1, Eigen::RowMajor> res = b1.sparseMatrix->block(0, b1.startCol, Rows(), b1.endCol - b1.startCol).transpose() * (*b2.denseMatrix);
488           Цикл — for (int r = 0; r < (int)res.rows(); ++r)
490             Цикл — for (int c = 0; c < (int)res.cols(); ++c)
492               Вызывает JtJ.push_back(Eigen::Triplet<T>(b1.startCol + r, b2.startCol + c, totScale * res(r, c)))
497       Иначе
499         Если (b2.sparseMatrix)
501           Объявляет — const Eigen::Matrix<T, -1, -1, Eigen::RowMajor> res = b1.denseMatrix->transpose() * b2.sparseMatrix->block(0, b2.startCol, Rows(), b2.endCol - b2.startCol);
505           Цикл — for (int r = 0; r < (int)res.rows(); ++r)
507             Цикл — for (int c = 0; c < (int)res.cols(); ++c)
509               Вызывает JtJ.push_back(Eigen::Triplet<T>(b1.startCol + r, b2.startCol + c, totScale * res(r, c)))
513         Иначе
515           Объявляет — const Eigen::Matrix<T, -1, -1, Eigen::RowMajor> res = b1.denseMatrix->transpose() * (*b2.denseMatrix);
516           Цикл — for (int r = 0; r < (int)res.rows(); ++r)
518             Цикл — for (int c = 0; c < (int)res.cols(); ++c)
520               Вызывает JtJ.push_back(Eigen::Triplet<T>(b1.startCol + r, b2.startCol + c, totScale * res(r, c)))
```

<a id="sym-499796"></a>

## BlockJacobian::AddDenseJtJLower

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/BlockJacobian.cpp, строка 531 · function

```
void BlockJacobian::AddDenseJtJLower(Eigen::Ref<Eigen::Matrix<T,-1,-1>> JtJ,const T scale,TaskThreadPool * threadPool) const
```

AST · строки 531–591

```
533 Если ((int(JtJ.cols()) != this->Cols()) || (int(JtJ.rows()) != this->Cols()))
535   Вызывает CARBON_CRITICAL("JtJ must match the number of columns")
538 Цикл — for (size_t i = 0; i < m_blocks.size(); ++i)
540   Цикл — for (size_t j = 0; j <= i; ++j)
542     Если (i == j)
544       Объявляет — const auto& block = m_blocks[i];
545       Если (block.sparseMatrix)
547         Обновляет JtJ.block(0, 0, block.endCol, block.endCol) операцией += с (block.scale * block.scale * scale) * (block.sparseMatrix->transpose() * (*block.sparseMatrix)).template triangularView<Eigen::Lower>()
551       Иначе
553         Объявляет — const int cols = block.endCol - block.startCol;
554         Вызывает ParallelAtALowerAdd<T>(JtJ.block(block.startCol, block.startCol, cols, cols), *block.denseMatrix, (block.scale * block.scale * scale), threadPool)
557     Иначе
559       Объявляет — const auto& b1 = m_blocks[i];
560       Объявляет — const auto& b2 = m_blocks[j];
561       Объявляет — const T totScale = b1.scale * b2.scale * scale;
562       Если (b1.sparseMatrix)
564         Если (b2.sparseMatrix)
566           Объявляет — auto JtJblock = JtJ.block(0, 0, b1.endCol, b2.endCol);
567           Обновляет JtJblock операцией += с totScale * (b1.sparseMatrix->transpose() * (*b2.sparseMatrix))
569         Иначе
571           Объявляет — auto JtJblock = JtJ.block(0, b2.startCol, b1.endCol, b2.endCol - b2.startCol);
572           Обновляет JtJblock операцией += с totScale * (b1.sparseMatrix->transpose() * (*b2.denseMatrix))
575       Иначе
577         Если (b2.sparseMatrix)
579           Объявляет — auto JtJblock = JtJ.block(b1.startCol, 0, b1.endCol - b1.startCol, b2.endCol);
580           Обновляет JtJblock операцией += с totScale * (b1.denseMatrix->transpose() * (*b2.sparseMatrix))
582         Иначе
584           Объявляет — auto JtJblock = JtJ.block(b1.startCol, b2.startCol, b1.endCol - b1.startCol, b2.endCol - b2.startCol);
585           Обновляет JtJblock операцией += с totScale * (b1.denseMatrix->transpose() * (*b2.denseMatrix))
```

<a id="sym-499797"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/Cost.cpp, строка 8 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 8–39

```
13 Если (m_costTerms.size() == 0)
15   Возвращает Vector<T>()
17 Иначе
17   Если (m_costTerms.size() == 1)
19     Если (m_costTerms[0].weight == T(1))
21       Возвращает m_costTerms[0].diffdata.Value()
23     Объявляет — const CostTerm& costTerm = m_costTerms[0];
24     Объявляет — const T sqrtWeight = std::sqrt(costTerm.weight);
25     Возвращает sqrtWeight * costTerm.diffdata.Value()
27   Иначе
29     Объявляет — int offset = 0;
30     Объявляет — Vector<T> values(Size());
31     Цикл — for (int i = 0; i < NumTerms(); ++i)
33       Объявляет — const int rows = int(m_costTerms[i].diffdata.Value().size());
34       Записывает в values.segment(offset, rows) значение std::sqrt(m_costTerms[i].weight) * m_costTerms[i].diffdata.Value()
35       Обновляет offset операцией += с rows
37     Возвращает values
```

<a id="sym-499798"></a>

## Cost::CostToDiffData

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/Cost.cpp, строка 42 · function

```
DiffData<T> Cost::CostToDiffData() const
```

AST · строки 42–156

```
44 Если (m_costTerms.size() == 0)
46   Возвращает DiffData<T>(Vector<T>())
49 Если (m_costTerms.size() == 1)
51   Если (m_costTerms[0].weight == T(1))
53     Возвращает m_costTerms[0].diffdata.Clone()
55   Объявляет — const CostTerm& costTerm = m_costTerms[0];
56   Объявляет — const T sqrtWeight = std::sqrt(costTerm.weight);
57   Если (costTerm.diffdata.HasJacobian())
59     Возвращает DiffData<T>(sqrtWeight * costTerm.diffdata.Value(), costTerm.diffdata.Jacobian().Scale(sqrtWeight))
61   Иначе
63     Возвращает DiffData<T>(sqrtWeight * costTerm.diffdata.Value())
70 Объявляет — int totalRows = 0;
71 Объявляет — int startCol = std::numeric_limits<int>::max();
72 Объявляет — int maxCols = 0;
73 Объявляет — std::vector<int> rowOffsets;
74 Объявляет — bool anyJacobian = false;
75 Перебор — for (const CostTerm& costTerm : m_costTerms)
77   Вызывает rowOffsets.push_back(totalRows)
78   Обновляет totalRows операцией += с costTerm.diffdata.Size()
79   Если (costTerm.diffdata.HasJacobian())
81     Записывает в maxCols значение std::max<int>(costTerm.diffdata.Jacobian().Cols(), maxCols)
82     Записывает в startCol значение std::min<int>(costTerm.diffdata.Jacobian().StartCol(), startCol)
83     Записывает в anyJacobian значение true
88 Объявляет — Vector<T> values(totalRows);
89 Цикл — for (int i = 0; i < NumTerms(); ++i)
91   Записывает в values.segment(rowOffsets[i], m_costTerms[i].diffdata.Value().size()) значение std::sqrt(m_costTerms[i].weight) * m_costTerms[i].diffdata.Value()
94 Объявляет — JacobianConstPtr<T> Jacobian;
96 Если (anyJacobian)
99   Объявляет — std::vector<SparseMatrixConstPtr<T>> jacobians;
100   Цикл — for (int i = 0; i < NumTerms(); ++i)
102     Объявляет — const CostTerm& costTerm = m_costTerms[i];
103     Объявляет — const int rows = costTerm.diffdata.Size();
104     Если (costTerm.diffdata.HasJacobian())
106       Объявляет — SparseMatrixConstPtr<T> resizedJacobian;
107       Если (costTerm.weight == T(1))
109         Если (costTerm.diffdata.Jacobian().Cols() != maxCols)
112           Объявляет — SparseMatrixPtr<T> jacobian = std::make_shared<SparseMatrix<T>>(*costTerm.diffdata.Jacobian().AsSparseMatrix());
114           Вызывает jacobian->conservativeResize(rows, maxCols)
115           Записывает в resizedJacobian значение jacobian
117         Иначе
119           Записывает в resizedJacobian значение costTerm.diffdata.Jacobian().AsSparseMatrix()
122       Иначе
125         Объявляет — SparseMatrixPtr<T> scaledJacobian = std::make_shared<SparseMatrix<T>>(*costTerm.diffdata.Jacobian().Scale(std::sqrt( costTerm.weight))->AsSparseMatrix());
127         Вызывает CARBON_ASSERT(scaledJacobian->cols() <= maxCols, "number of columns of resize jacobian need to be smaller or equal the total number of columns")
130         Вызывает scaledJacobian->conservativeResize(rows, maxCols)
131         Записывает в resizedJacobian значение scaledJacobian
133       Вызывает CARBON_ASSERT(resizedJacobian->rows() == rows, "rows of resized jacobian need to match value size")
134       Вызывает CARBON_ASSERT(resizedJacobian->cols() == maxCols, "number of columns of resized jacobian need to be equal the total number of columns")
135       Вызывает jacobians.push_back(resizedJacobian)
137     Иначе
139       Вызывает jacobians.push_back(std::make_shared<SparseMatrix<T>>(rows, maxCols))
144   Объявляет — std::vector<std::reference_wrapper<const SparseMatrix<T>>> jacobianRefs;
145   Цикл — for (int i = 0; i < int(jacobians.size()); i++)
147     Вызывает jacobianRefs.push_back(*jacobians[i])
149   Объявляет — SparseMatrixPtr<T> concatenatedJacobian = std::make_shared<SparseMatrix<T>>();
151   Вызывает ConcatenateSparseMatricesAlongRowDimension<T>(jacobianRefs, *concatenatedJacobian)
152   Записывает в Jacobian значение std::make_shared<SparseJacobian<T>>(concatenatedJacobian, startCol)
155 Возвращает DiffData<T>(values, Jacobian)
```

<a id="sym-499799"></a>

## Cost::HasJacobian

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/Cost.cpp, строка 159 · function

```
bool Cost::HasJacobian() const
```

AST · строки 159–169

```
161 Перебор — for (const auto& costTerm : m_costTerms)
163   Если (!costTerm.diffdata.HasJacobian())
165     Возвращает false
168 Возвращает true
```

<a id="sym-499800"></a>

## Cost::Cols

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/Cost.cpp, строка 172 · function

```
int Cost::Cols() const
```

AST · строки 172–184

```
174 Если (!HasJacobian())
176   Вызывает CARBON_CRITICAL("cost terms do not contain a Jacobian")
178 Объявляет — int cols = 0;
179 Перебор — for (const auto& costTerm : m_costTerms)
181   Записывает в cols значение std::max<int>(cols, costTerm.diffdata.Jacobian().Cols())
183 Возвращает cols
```

<a id="sym-499801"></a>

## Cost::AddJx

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/Cost.cpp, строка 187 · function

```
void Cost::AddJx(Eigen::Ref<Eigen::VectorX<T>> result,const Eigen::Ref<const Eigen::VectorX<T>> & x,const T scale) const
```

AST · строки 187–210

```
189 Если (!HasJacobian())
191   Вызывает CARBON_CRITICAL("cost terms do not contain a Jacobian")
193 Если (int(result.size()) != Rows())
195   Вызывает CARBON_CRITICAL("the result vector must match the size of the Cost terms")
197 Если (int(x.size()) != Cols())
199   Вызывает CARBON_CRITICAL("the input vector must match the number of variables of the cost terms")
202 Объявляет — int offset = 0;
203 Перебор — for (const auto& costTerm : m_costTerms)
205   Объявляет — const int rows = costTerm.diffdata.Jacobian().Rows();
206   Объявляет — const int cols = costTerm.diffdata.Jacobian().Cols();
207   Вызывает costTerm.diffdata.Jacobian().AddJx(result.segment(offset, rows), x.segment(0, cols), (scale * std::sqrt(costTerm.weight)))
208   Обновляет offset операцией += с rows
```

<a id="sym-499802"></a>

## Cost::AddJtx

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/Cost.cpp, строка 213 · function

```
void Cost::AddJtx(Eigen::Ref<Eigen::VectorX<T>> result,const Eigen::Ref<const Eigen::VectorX<T>> & x,const T scale) const
```

AST · строки 213–236

```
215 Если (!HasJacobian())
217   Вызывает CARBON_CRITICAL("cost terms do not contain a Jacobian")
219 Если (int(x.size()) != Rows())
221   Вызывает CARBON_CRITICAL("the result vector must match the number of variables of the cost terms")
223 Если (int(result.size()) != Cols())
225   Вызывает CARBON_CRITICAL("the input vector must match the size of the Cost terms: {} vs {}", int(result.size()), Cols())
228 Объявляет — int offset = 0;
229 Перебор — for (const auto& costTerm : m_costTerms)
231   Объявляет — const int rows = costTerm.diffdata.Jacobian().Rows();
232   Объявляет — const int cols = costTerm.diffdata.Jacobian().Cols();
233   Вызывает costTerm.diffdata.Jacobian().AddJtx(result.segment(0, cols), x.segment(offset, rows), scale * std::sqrt(costTerm.weight))
234   Обновляет offset операцией += с rows
```

<a id="sym-499803"></a>

## Cost::AddDenseJtJLower

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/Cost.cpp, строка 239 · function

```
void Cost::AddDenseJtJLower(Eigen::Ref<Eigen::Matrix<T,-1,-1>> JtJ,const T scale,TaskThreadPool * threadPool) const
```

AST · строки 239–251

```
241 Если (!HasJacobian())
243   Вызывает CARBON_CRITICAL("cost terms do not contain a Jacobian")
246 Перебор — for (const auto& costTerm : m_costTerms)
248   Объявляет — const int cols = costTerm.diffdata.Jacobian().Cols();
249   Вызывает costTerm.diffdata.Jacobian().AddDenseJtJLower(JtJ.block(0, 0, cols, cols), scale * costTerm.weight, threadPool)
```

<a id="sym-499804"></a>

## Cost::AddSparseJtJLower

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/Cost.cpp, строка 254 · function

```
void Cost::AddSparseJtJLower(std::vector<Eigen::Triplet<T>> & JtJ,const T scale) const
```

AST · строки 254–265

```
256 Если (!HasJacobian())
258   Вызывает CARBON_CRITICAL("cost terms do not contain a Jacobian")
261 Перебор — for (const auto& costTerm : m_costTerms)
263   Вызывает costTerm.diffdata.Jacobian().AddSparseJtJLower(JtJ, scale * costTerm.weight)
```

<a id="sym-499805"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/Jacobian.cpp, строка 7 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 7–17

```
14 Объявляет — SparseMatrixPtr<T> sparseMatrix = std::make_shared<SparseMatrix<T>>();
15 Вызывает SparseMatrixMultiply(sparseMat, false, *m_sparseMatrix, false, *sparseMatrix)
16 Возвращает std::make_shared<SparseJacobian<T>>(std::move(sparseMatrix), this->StartCol())
```

<a id="sym-499806"></a>

## SparseJacobian::CopyToDenseMatrix

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/Jacobian.cpp, строка 20 · function

```
void SparseJacobian::CopyToDenseMatrix(Eigen::Ref<Eigen::Matrix<T,-1,-1,Eigen::RowMajor>> dense) const
```

AST · строки 20–31

```
22 Если (this->Cols() - this->StartCol() != int(dense.cols()))
24   Вызывает CARBON_CRITICAL("number of columns do not match")
26 Если (int(dense.rows()) != this->Rows())
28   Вызывает CARBON_CRITICAL("number of rows do not match")
30 Записывает в dense значение m_sparseMatrix->block(0, this->StartCol(), dense.rows(), dense.cols())
```

<a id="sym-499807"></a>

## SparseJacobian::Add

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/Jacobian.cpp, строка 34 · function

```
JacobianConstPtr<T> SparseJacobian::Add(JacobianConstPtr<T> other) const
```

AST · строки 34–39

```
36 Объявляет — SparseMatrixPtr<T> J = std::make_shared<SparseMatrix<T>>();
37 Записывает в *J значение AddSparseMatricesAndPadColumns<T>(*m_sparseMatrix, *(other->AsSparseMatrix()), /*squeeze=*/false)
38 Возвращает std::make_shared<SparseJacobian<T>>(std::move(J), std::min<int>(this->StartCol(), other->StartCol()))
```

<a id="sym-499808"></a>

## SparseJacobian::Subtract

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/Jacobian.cpp, строка 42 · function

```
JacobianConstPtr<T> SparseJacobian::Subtract(JacobianConstPtr<T> other) const
```

AST · строки 42–47

```
44 Объявляет — SparseMatrixPtr<T> J = std::make_shared<SparseMatrix<T>>();
45 Записывает в *J значение AddSparseMatricesAndPadColumns<T>(*m_sparseMatrix, -*(other->AsSparseMatrix()), /*squeeze=*/false)
46 Возвращает std::make_shared<SparseJacobian<T>>(std::move(J), std::min<int>(this->StartCol(), other->StartCol()))
```

<a id="sym-499809"></a>

## SparseJacobian::Scale

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/Jacobian.cpp, строка 50 · function

```
JacobianConstPtr<T> SparseJacobian::Scale(T scale) const
```

AST · строки 50–53

```
52 Возвращает std::make_shared<SparseJacobian<T>>(std::make_shared<SparseMatrix<T>>(scale * *m_sparseMatrix), this->StartCol())
```

<a id="sym-499810"></a>

## SparseJacobian::RowGather

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/Jacobian.cpp, строка 56 · function

```
JacobianConstPtr<T> SparseJacobian::RowGather(const Eigen::VectorX<int> & blockIndices,int blockSize) const
```

AST · строки 56–61

```
58 Объявляет — SparseMatrixPtr<T> jacobian = std::make_shared<SparseMatrix<T>>();
59 Записывает в *jacobian значение TITAN_NAMESPACE::RowGather(*m_sparseMatrix, blockIndices, blockSize)
60 Возвращает std::make_shared<SparseJacobian<T>>(std::move(jacobian), this->StartCol())
```

<a id="sym-499811"></a>

## SparseJacobian::RowScatter

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/Jacobian.cpp, строка 64 · function

```
JacobianConstPtr<T> SparseJacobian::RowScatter(int outputSize,const Eigen::VectorX<int> & blockIndices,int blockSize) const
```

AST · строки 64–69

```
66 Объявляет — SparseMatrixPtr<T> jacobian = std::make_shared<SparseMatrix<T>>();
67 Записывает в *jacobian значение TITAN_NAMESPACE::RowScatter(*m_sparseMatrix, outputSize, blockIndices, blockSize)
68 Возвращает std::make_shared<SparseJacobian<T>>(std::move(jacobian), this->StartCol())
```

<a id="sym-499812"></a>

## SparseJacobian::Repeat

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/Jacobian.cpp, строка 72 · function

```
JacobianConstPtr<T> SparseJacobian::Repeat(int N) const
```

AST · строки 72–77

```
74 Объявляет — SparseMatrixPtr<T> repeatedJacobian = std::make_shared<SparseMatrix<T>>();
75 Вызывает RepeatRowsOfSparseMatrix<T>(*m_sparseMatrix, *repeatedJacobian, N)
76 Возвращает std::make_shared<SparseJacobian<T>>(std::move(repeatedJacobian), this->StartCol())
```

<a id="sym-499813"></a>

## SparseJacobian::Row

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/Jacobian.cpp, строка 80 · function

```
Eigen::SparseVector<T> SparseJacobian::Row(int row) const
```

Возвращает результат m_sparseMatrix->row с аргументами row. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–83

```
82 Возвращает m_sparseMatrix->row(row)
```

<a id="sym-499814"></a>

## SparseJacobian::AddJx

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/Jacobian.cpp, строка 86 · function

```
void SparseJacobian::AddJx(Eigen::Ref<Eigen::VectorX<T>> result,const Eigen::Ref<const Eigen::VectorX<T>> & x,const T scale) const
```

AST · строки 86–93

```
88 Если (int(x.size()) != this->Cols())
90   Вызывает CARBON_CRITICAL("the input vector must match the number of columns")
92 Обновляет result операцией += с scale * ((*m_sparseMatrix) * x)
```

<a id="sym-499815"></a>

## SparseJacobian::AddJtx

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/Jacobian.cpp, строка 96 · function

```
void SparseJacobian::AddJtx(Eigen::Ref<Eigen::VectorX<T>> result,const Eigen::Ref<const Eigen::VectorX<T>> & x,const T scale) const
```

AST · строки 96–103

```
98 Если (int(x.size()) != this->Rows())
100   Вызывает CARBON_CRITICAL("the input vector must match the number of rows")
102 Обновляет result операцией += с scale * (m_sparseMatrix->transpose() * x)
```

<a id="sym-499816"></a>

## SparseJacobian::AddSparseJtJLower

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/Jacobian.cpp, строка 106 · function

```
void SparseJacobian::AddSparseJtJLower(SparseMatrix<T> & JtJ,const T scale) const
```

AST · строки 106–124

```
108 Ветка препроцессора — #ifdef EIGEN_USE_MKL_ALL
109   Объявляет — Eigen::SparseMatrix<T, Eigen::RowMajor> tmpJtJ;
110   Вызывает mkl::ComputeAtA(*m_sparseMatrix, tmpJtJ)
111   Если (tmpJtJ.cols() < JtJ.cols())
113     Вызывает tmpJtJ.conservativeResize(JtJ.rows(), JtJ.cols())
115   Обновляет JtJ операцией += с scale * tmpJtJ.template triangularView<Eigen::Lower>()
116   Ветка препроцессора — #else
117     Объявляет — Eigen::SparseMatrix<T, Eigen::RowMajor> result = scale * (m_sparseMatrix->transpose() * (*m_sparseMatrix));
118     Если (result.cols() < JtJ.cols())
120       Вызывает result.conservativeResize(JtJ.rows(), JtJ.cols())
122     Обновляет JtJ операцией += с result.template triangularView<Eigen::Lower>()
```

<a id="sym-499817"></a>

## SparseJacobian::AddSparseJtJLower

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/Jacobian.cpp, строка 127 · function

```
void SparseJacobian::AddSparseJtJLower(std::vector<Eigen::Triplet<T>> & JtJ,const T scale) const
```

AST · строки 127–146

```
129 Цикл — for (int r = 0; r < (int)m_sparseMatrix->rows(); ++r)
131   Цикл — for (typename SparseMatrix<T>::InnerIterator it(*m_sparseMatrix, r); it; ++it)
133     Цикл — for (typename SparseMatrix<T>::InnerIterator it2(*m_sparseMatrix, r); it2; ++it2)
135       Если (it2.col() <= it.col())
137         Вызывает JtJ.push_back(Eigen::Triplet<T>((int)it.col(), (int)it2.col(), scale * it.value() * it2.value()))
139       Иначе
141         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-499818"></a>

## SparseJacobian::AddDenseJtJLower

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/Jacobian.cpp, строка 149 · function

```
void SparseJacobian::AddDenseJtJLower(Eigen::Ref<Eigen::Matrix<T,-1,-1>> JtJ,const T scale,TaskThreadPool * threadPool) const
```

AST · строки 149–167

```
151 Операция — (void)threadPool
152 Если ((int(JtJ.cols()) != this->Cols()) || (int(JtJ.rows()) != this->Cols()))
154   Вызывает CARBON_CRITICAL("JtJ must match the number of columns")
157 Если (m_sparseMatrix->nonZeros() == 0)
158   Завершает вызов без значения
160 Ветка препроцессора — #ifdef EIGEN_USE_MKL_ALL
161   Объявляет — Eigen::SparseMatrix<T, Eigen::RowMajor> tmpJtJ;
162   Вызывает mkl::ComputeAtA(*m_sparseMatrix, tmpJtJ)
163   Обновляет JtJ операцией += с scale * tmpJtJ.template triangularView<Eigen::Lower>()
164   Ветка препроцессора — #else
165     Обновляет JtJ операцией += с scale * (m_sparseMatrix->transpose() * (*m_sparseMatrix)).template triangularView<Eigen::Lower>()
```

<a id="sym-499819"></a>

## DenseJacobian::AsSparseMatrix

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/Jacobian.cpp, строка 174 · function

```
SparseMatrixConstPtr<T> DenseJacobian::AsSparseMatrix() const
```

AST · строки 174–181

```
176 Вызывает LOG_WARNING("this method is inefficient and should not be called")
177 Объявляет — auto smat = std::make_shared<SparseMatrix<T>>();
178 Вызывает Dense2Sparse(*m_denseMatrix, *smat, 0, this->StartCol())
180 Возвращает std::make_shared<SparseMatrix<T>>(std::move(smat->pruned()))
```

<a id="sym-499820"></a>

## DenseJacobian::CopyToDenseMatrix

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/Jacobian.cpp, строка 184 · function

```
void DenseJacobian::CopyToDenseMatrix(Eigen::Ref<Eigen::Matrix<T,-1,-1,Eigen::RowMajor>> dense) const
```

AST · строки 184–195

```
186 Если (this->Cols() - this->StartCol() != int(dense.cols()))
188   Вызывает CARBON_CRITICAL("number of columns do not match")
190 Если (int(dense.rows()) != this->Rows())
192   Вызывает CARBON_CRITICAL("number of rows do not match")
194 Записывает в dense значение *m_denseMatrix
```

<a id="sym-499821"></a>

## DenseJacobian::Premultiply

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/Jacobian.cpp, строка 198 · function

```
JacobianConstPtr<T> DenseJacobian::Premultiply(const SparseMatrix<T> & sparseMat) const
```

AST · строки 198–202

```
200 Объявляет — auto result = std::make_shared<DenseMatrixType>(sparseMat * (*m_denseMatrix));
201 Возвращает std::make_shared<DenseJacobian<T>>(std::move(result), this->StartCol())
```

<a id="sym-499822"></a>

## DenseJacobian::Add

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/Jacobian.cpp, строка 205 · function

```
JacobianConstPtr<T> DenseJacobian::Add(JacobianConstPtr<T>) const
```

Передаёт управление CARBON_CRITICAL с аргументами "not implemented". Сам вызов записан как отдельная инструкция.

AST · строки 205–208

```
207 Вызывает CARBON_CRITICAL("not implemented")
```

<a id="sym-499823"></a>

## DenseJacobian::Subtract

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/Jacobian.cpp, строка 211 · function

```
JacobianConstPtr<T> DenseJacobian::Subtract(JacobianConstPtr<T>) const
```

Передаёт управление CARBON_CRITICAL с аргументами "not implemented". Сам вызов записан как отдельная инструкция.

AST · строки 211–214

```
213 Вызывает CARBON_CRITICAL("not implemented")
```

<a id="sym-499824"></a>

## DenseJacobian::Scale

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/Jacobian.cpp, строка 217 · function

```
JacobianConstPtr<T> DenseJacobian::Scale(T scale) const
```

AST · строки 217–220

```
219 Возвращает std::make_shared<DenseJacobian<T>>(std::make_unique<DenseMatrixType>(scale * (*m_denseMatrix)), this->StartCol())
```

<a id="sym-499825"></a>

## DenseJacobian::RowGather

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/Jacobian.cpp, строка 223 · function

```
JacobianConstPtr<T> DenseJacobian::RowGather(const Eigen::VectorX<int> &,int) const
```

Передаёт управление CARBON_CRITICAL с аргументами "not implemented". Сам вызов записан как отдельная инструкция.

AST · строки 223–226

```
225 Вызывает CARBON_CRITICAL("not implemented")
```

<a id="sym-499826"></a>

## DenseJacobian::RowScatter

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/Jacobian.cpp, строка 229 · function

```
JacobianConstPtr<T> DenseJacobian::RowScatter(int,const Eigen::VectorX<int> &,int) const
```

Передаёт управление CARBON_CRITICAL с аргументами "not implemented". Сам вызов записан как отдельная инструкция.

AST · строки 229–232

```
231 Вызывает CARBON_CRITICAL("not implemented")
```

<a id="sym-499827"></a>

## DenseJacobian::Repeat

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/Jacobian.cpp, строка 235 · function

```
JacobianConstPtr<T> DenseJacobian::Repeat(int N) const
```

AST · строки 235–239

```
237 Объявляет — auto repeated = std::make_unique<DenseMatrixType>(m_denseMatrix->replicate(N, 1));
238 Возвращает std::make_shared<DenseJacobian<T>>(std::move(repeated), this->StartCol())
```

<a id="sym-499828"></a>

## DenseJacobian::Row

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/Jacobian.cpp, строка 242 · function

```
Eigen::SparseVector<T> DenseJacobian::Row(int row) const
```

AST · строки 242–253

```
244 Объявляет — Eigen::SparseVector<T> svec(this->Cols());
245 Вызывает svec.reserve(m_denseMatrix->cols())
246 Вызывает svec.startVec(0)
247 Цикл — for (Eigen::Index i = 0; i < m_denseMatrix->cols(); ++i)
249   Записывает в svec.insertBack(this->StartCol() + i) значение (*m_denseMatrix)(row, i)
251 Вызывает svec.finalize()
252 Возвращает svec
```

<a id="sym-499829"></a>

## DenseJacobian::AddJx

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/Jacobian.cpp, строка 256 · function

```
void DenseJacobian::AddJx(Eigen::Ref<Eigen::VectorX<T>> result,const Eigen::Ref<const Eigen::VectorX<T>> & x,const T scale) const
```

AST · строки 256–264

```
258 Вызывает CARBON_PRECONDITION(int(x.size()) == this->Cols(), "the input vector must match the number of columns")
259 Если (int(x.size()) != this->Cols())
261   Вызывает CARBON_CRITICAL("the input vector must match the number of columns")
263 Обновляет result операцией += с scale * ((*m_denseMatrix) * x.segment(this->StartCol(), m_denseMatrix->cols()))
```

<a id="sym-499830"></a>

## DenseJacobian::AddJtx

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/Jacobian.cpp, строка 267 · function

```
void DenseJacobian::AddJtx(Eigen::Ref<Eigen::VectorX<T>> result,const Eigen::Ref<const Eigen::VectorX<T>> & x,const T scale) const
```

AST · строки 267–275

```
269 Вызывает CARBON_PRECONDITION(int(x.size()) == this->Rows(), "the input vector must match the number of rows")
270 Если (int(x.size()) != this->Rows())
272   Вызывает CARBON_CRITICAL("the input vector must match the number of rows")
274 Обновляет result.segment(this->StartCol(), m_denseMatrix->cols()) операцией += с scale * (m_denseMatrix->transpose() * x)
```

<a id="sym-499831"></a>

## DenseJacobian::AddSparseJtJLower

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/Jacobian.cpp, строка 278 · function

```
void DenseJacobian::AddSparseJtJLower(SparseMatrix<T> & JtJ,const T scale) const
```

AST · строки 278–285

```
280 Вызывает LOG_WARNING("this method is inefficient and should not be called")
281 Объявляет — Eigen::Matrix<T, -1, -1, Eigen::RowMajor> dense = (scale * (m_denseMatrix->transpose() * (*m_denseMatrix))).template triangularView<Eigen::Lower>();
282 Объявляет — SparseMatrix<T> smat;
283 Вызывает Dense2Sparse(dense, smat, this->StartCol(), this->StartCol())
284 Обновляет JtJ операцией += с smat
```

<a id="sym-499832"></a>

## DenseJacobian::AddSparseJtJLower

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/Jacobian.cpp, строка 288 · function

```
void DenseJacobian::AddSparseJtJLower(std::vector<Eigen::Triplet<T>> & JtJ,const T scale) const
```

AST · строки 288–298

```
290 Объявляет — const Eigen::Matrix<T, -1, -1> block = scale * (m_denseMatrix->transpose() * (*m_denseMatrix));
291 Цикл — for (int r = 0; r < (int)block.rows(); ++r)
293   Цикл — for (int c = 0; c <= r; ++c)
295     Вызывает JtJ.push_back(Eigen::Triplet<T>(this->StartCol() + r, this->StartCol() + c, block(r, c)))
```

<a id="sym-499833"></a>

## DenseJacobian::AddDenseJtJLower

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/Jacobian.cpp, строка 301 · function

```
void DenseJacobian::AddDenseJtJLower(Eigen::Ref<Eigen::Matrix<T,-1,-1>> JtJ,const T scale,TaskThreadPool * threadPool) const
```

AST · строки 301–309

```
303 Вызывает CARBON_PRECONDITION(int(JtJ.cols()) == this->Cols() && int(JtJ.rows()) == this->Cols(), "JtJ must match the number of columns")
304 Если ((int(JtJ.cols()) != this->Cols()) || (int(JtJ.rows()) != this->Cols()))
306   Вызывает CARBON_CRITICAL("JtJ must match the number of columns")
308 Вызывает ParallelAtALowerAdd<T>(JtJ.block(this->StartCol(), this->StartCol(), m_denseMatrix->cols(), m_denseMatrix->cols()), *m_denseMatrix, scale, threadPool)
```

<a id="sym-499834"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/BarycentricCoordinates.cpp, строка 5 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 5–47

```
12 Операция — static_assert(C == 3 || C == 4);
13 Если (C == 3)
15   Объявляет — Eigen::Matrix<T, 3, 2> A;
16   Записывает в A.col(0) значение vertices.col(indices[1]) - vertices.col(indices[0])
17   Записывает в A.col(1) значение vertices.col(indices[2]) - vertices.col(indices[0])
18   Если (A.col(0).cross(A.col(1)).norm() < T(1e-10))
20     Вызывает CARBON_CRITICAL("Attempting to compute barycentric coordinates w.r.t. a degenerate triangle")
22   Объявляет — Eigen::Vector<T, 2> ab = (A.transpose() * A).inverse() * A.transpose() * (p - vertices.col(indices[0]));
23   Объявляет — Eigen::Vector<T, 3> weights;
24   Записывает в weights[0] значение T(1.0) - ab[0] - ab[1]
25   Записывает в weights[1] значение ab[0]
26   Записывает в weights[2] значение ab[1]
27   Возвращает weights
29 Иначе
31   Объявляет — Eigen::Matrix<T, 3, 3> A;
32   Записывает в A.col(0) значение vertices.col(indices[1]) - vertices.col(indices[0])
33   Записывает в A.col(1) значение vertices.col(indices[2]) - vertices.col(indices[0])
34   Записывает в A.col(2) значение vertices.col(indices[3]) - vertices.col(indices[0])
35   Если (A.determinant() < T(1e-10))
37     Вызывает CARBON_CRITICAL("Attempting to compute barycentric coordinates w.r.t. a degenerate tet")
39   Объявляет — Eigen::Vector<T, 3> abc = A.inverse() * (p - vertices.col(indices[0]));
40   Объявляет — Eigen::Vector<T, 4> weights;
41   Записывает в weights[0] значение T(1.0) - abc[0] - abc[1] - abc[2]
42   Записывает в weights[1] значение abc[0]
43   Записывает в weights[2] значение abc[1]
44   Записывает в weights[3] значение abc[2]
45   Возвращает weights
```

<a id="sym-499835"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/BarycentricEmbedding.cpp, строка 9 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 9–94

```
14 Объявляет — auto threadPool = TITAN_NAMESPACE::TaskThreadPool::GlobalInstance(/*createIfNotAvailable=*/true);
16 Объявляет — const int numPoints = int(points.cols());
17 Вызывает m_barycentricCoordinates.resize(size_t(numPoints))
19 Объявляет — const int numTets = tetMesh.NumTets();
20 Объявляет — Eigen::Matrix<T, 3, -1> bboxMin(3, numTets);
21 Объявляет — Eigen::Matrix<T, 3, -1> bboxMax(3, numTets);
22 Цикл — for (int i = 0; i < numTets; ++i)
24   Объявляет — const Eigen::Vector4i indices = tetMesh.Tets().col(i);
25   Объявляет — Eigen::Matrix<T, 3, 4> vertices;
26   Цикл — for (int k = 0; k < 4; ++k)
28     Записывает в vertices.col(k) значение tetMesh.Vertices().col(indices[k])
30   Записывает в bboxMin.col(i) значение vertices.rowwise().minCoeff()
31   Записывает в bboxMax.col(i) значение vertices.rowwise().maxCoeff()
34 Объявляет — const Eigen::Matrix<T, 3, -1> delta = bboxMax - bboxMin;
35 Обновляет bboxMax операцией += с delta / 2
36 Обновляет bboxMin операцией -= с delta / 2
38 Объявляет — std::vector<Eigen::Matrix<T, 3, 3>> toTetCoordinates;
39 Цикл — for (int i = 0; i < numTets; ++i)
41   Объявляет — Eigen::Matrix<T, 3, 3> A;
42   Объявляет — const Eigen::Vector4i indices = tetMesh.Tets().col(i);
43   Записывает в A.col(0) значение tetMesh.Vertices().col(indices[1]) - tetMesh.Vertices().col(indices[0])
44   Записывает в A.col(1) значение tetMesh.Vertices().col(indices[2]) - tetMesh.Vertices().col(indices[0])
45   Записывает в A.col(2) значение tetMesh.Vertices().col(indices[3]) - tetMesh.Vertices().col(indices[0])
46   Если (A.determinant() < T(1e-6))
48     Вызывает CARBON_CRITICAL("Attempting to compute barycentric coordinates w.r.t. a degenerate tet")
50   Вызывает toTetCoordinates.push_back(A.inverse())
53 Объявляет — auto calculateEmbedding = [&](int start, int end) { for (int i = start; i < end; i++) { int bestTet = -1; Eigen::Vector<T, 4> bestWeights; T maxMinWeight = std::numeric_limits<T>::lowest(); for (int j = 0; j < tetMesh.NumTets(); j++) { bool outOfBounds = false; for (int k = 0; k < 3; ++k) { if ((points(k, i) < bboxMin(k, j)) || (points(k, i) > bboxMax(k, j))) { outOfBounds = true; } } if (outOfBounds) { continue; } // Eigen::Vector<T, 4> weights = BarycentricCoordinates<T, 4>::ComputeBarycentricCoordinates(points.col(i), tetMesh.Tets().col(j), // tetMesh.Vertices()); const Eigen::Vector<T, 3> abc = toTetCoordinates[j] * (points.col(i) - tetMesh.Vertices().col(tetMesh.Tets()(0, j))); Eigen::Vector<T, 4> weights; weights[0] = T(1.0) - abc[0] - abc[1] - abc[2]; weights[1] = abc[0]; weights[2] = abc[1]; weights[3] = abc[2]; const T minWeight = weights.minCoeff(); if (minWeight > maxMinWeight) { maxMinWeight = minWeight; bestTet = j; bestWeights = weights; } } m_barycentricCoordinates[i] = BarycentricCoordinates<T, 4>(tetMesh.Tets().col(bestTet), bestWeights); } };
93 Вызывает threadPool->AddTaskRangeAndWait(numPoints, calculateEmbedding)
```

<a id="sym-499836"></a>

## CARBON_NAMESPACE_BEGIN::__anon13aab8e90102

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/BarycentricEmbedding.cpp, строка 53 · function

```
CARBON_NAMESPACE_BEGIN::__anon13aab8e90102(int start, int end)
```

Лямбда AST · строки 53–91

```
53 Захват лямбды — [&]
54 Цикл — for (int i = start; i < end; i++)
56   Объявляет — int bestTet = -1;
57   Объявляет — Eigen::Vector<T, 4> bestWeights;
58   Объявляет — T maxMinWeight = std::numeric_limits<T>::lowest();
60   Цикл — for (int j = 0; j < tetMesh.NumTets(); j++)
62     Объявляет — bool outOfBounds = false;
63     Цикл — for (int k = 0; k < 3; ++k)
65       Если ((points(k, i) < bboxMin(k, j)) || (points(k, i) > bboxMax(k, j)))
67         Записывает в outOfBounds значение true
70     Если (outOfBounds)
70       Переходит к следующей итерации — continue;
74     Объявляет — const Eigen::Vector<T, 3> abc = toTetCoordinates[j] * (points.col(i) - tetMesh.Vertices().col(tetMesh.Tets()(0, j)));
75     Объявляет — Eigen::Vector<T, 4> weights;
76     Записывает в weights[0] значение T(1.0) - abc[0] - abc[1] - abc[2]
77     Записывает в weights[1] значение abc[0]
78     Записывает в weights[2] значение abc[1]
79     Записывает в weights[3] значение abc[2]
81     Объявляет — const T minWeight = weights.minCoeff();
82     Если (minWeight > maxMinWeight)
84       Записывает в maxMinWeight значение minWeight
85       Записывает в bestTet значение j
86       Записывает в bestWeights значение weights
89   Записывает в m_barycentricCoordinates[i] значение BarycentricCoordinates<T, 4>(tetMesh.Tets().col(bestTet), bestWeights)
```

<a id="sym-499837"></a>

## BarycentricEmbedding::Serialize

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/BarycentricEmbedding.cpp, строка 97 · function

```
void BarycentricEmbedding::Serialize(std::string fname) const
```

AST · строки 97–102

```
99 Объявляет — JsonElement json(JsonElement::JsonType::Object);
100 Вызывает Serialize(json)
101 Вызывает TITAN_NAMESPACE::WriteFile(fname, WriteJson(json))
```

<a id="sym-499838"></a>

## BarycentricEmbedding::Serialize

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/BarycentricEmbedding.cpp, строка 105 · function

```
void BarycentricEmbedding::Serialize(JsonElement & json) const
```

AST · строки 105–124

```
107 Объявляет — JsonElement indices(JsonElement::JsonType::Array);
108 Объявляет — JsonElement weights(JsonElement::JsonType::Array);
110 Объявляет — const size_t numPoints = m_barycentricCoordinates.size();
111 Цикл — for (size_t i = 0; i < numPoints; i++)
113   Цикл — for (int c = 0; c < 4; c++)
115     Вызывает indices.Append(JsonElement(m_barycentricCoordinates[i].Index(c)))
116     Вызывает weights.Append(JsonElement(m_barycentricCoordinates[i].Weight(c)))
119 Объявляет — JsonElement jData(JsonElement::JsonType::Object);
120 Вызывает jData.Insert("numPoints", JsonElement(int(numPoints)))
121 Вызывает jData.Insert("indices", std::move(indices))
122 Вызывает jData.Insert("weights", std::move(weights))
123 Вызывает json.Insert("embedding", std::move(jData))
```

<a id="sym-499839"></a>

## BarycentricEmbedding::Deserialize

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/BarycentricEmbedding.cpp, строка 127 · function

```
void BarycentricEmbedding::Deserialize(std::string fname)
```

AST · строки 127–127

```
127 Вызывает Deserialize(ReadJson(TITAN_NAMESPACE::ReadFile(fname)))
```

<a id="sym-499840"></a>

## BarycentricEmbedding::Deserialize

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/BarycentricEmbedding.cpp, строка 130 · function

```
void BarycentricEmbedding::Deserialize(const JsonElement & json)
```

AST · строки 130–155

```
132 Если (!json.IsObject())
134   Вызывает CARBON_CRITICAL("BarycentricEmbedding expects a json dictionary")
136 Объявляет — const JsonElement& jData = json.Contains("embedding") ? json["embedding"] : json;
137 Объявляет — const size_t numPoints = jData["numPoints"].Get<size_t>();
138 Объявляет — const JsonElement& jIndices = jData["indices"];
139 Объявляет — const JsonElement& jWeights = jData["weights"];
141 Вызывает m_barycentricCoordinates.resize(numPoints)
142 Объявляет — Eigen::Vector<int, 4> indices;
143 Объявляет — Eigen::Vector<T, 4> weights;
144 Цикл — for (size_t i = 0; i < numPoints; i++)
146   Цикл — for (int c = 0; c < 4; c++)
148     Записывает в indices[c] значение jIndices[4 * i + c].Get<int>()
149     Записывает в weights[c] значение jWeights[4 * i + c].Get<T>()
151   Записывает в m_barycentricCoordinates[i] значение BarycentricCoordinates<T, 4>(indices, weights)
154 Если (!allAffine())
154   Вызывает CARBON_CRITICAL("Deserialized barycentrics are not affine")
```

<a id="sym-499841"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/CatmullRom.cpp, строка 5 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 5–20

```
14 Операция — static_assert(std::is_same<T, float>::value || std::is_same<T, double>::value, "T must be a float or double type");
16 Возвращает a * ((-t + T(2)) * t - T(1)) * t * T(0.5) + b * (((T(3) * t - T(5)) * t) * t + T(2)) * T(0.5) + c * ((-T(3) * t + T(4)) * t + T(1)) * t * T(0.5) + d * ((t - T(1)) * t * t) * T(0.5)
```

<a id="sym-499842"></a>

## GenerateCatmullRomSpline

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/CatmullRom.cpp, строка 23 · function

```
Eigen::Matrix<T,D,-1> GenerateCatmullRomSpline(const Eigen::Matrix<T,D,-1> & points,const std::vector<int> & n_points_per_section,bool closed)
```

AST · строки 23–147

```
25 Операция — static_assert(std::is_same<T, float>::value || std::is_same<T, double>::value, "T must be a float or double type");
27 Объявляет — int N_points = static_cast<int>(points.cols());
28 Вызывает CARBON_ASSERT(N_points >= 2, "catmull rom curve needs at least two points")
29 Вызывает CARBON_ASSERT(((static_cast<int>(n_points_per_section.size()) == (N_points - 1)) && (closed == false)) || ((static_cast<int>(n_points_per_section.size()) == N_points) && (closed == true)), "vector of number of points of sections does not match the requested number of control points")
33 Объявляет — std::vector<Eigen::Vector<T, D>> spline_points;
34 Объявляет — Eigen::Vector<T, D> a, b, c, d;
36 Если (points.cols() == 2)
38   Объявляет — Eigen::Vector<T, D> delta = points.col(1) - points.col(0);
39   Объявляет — Eigen::Vector<T, D> step = delta / T(n_points_per_section[0]);
40   Цикл — for (int i = 0; i <= n_points_per_section[0]; ++i)
42     Вызывает spline_points.emplace_back(points.col(0) + T(i) * step)
45 Иначе
47   Если (!closed)
49     Цикл — for (int i_point = 0; i_point < N_points - 1; i_point++)
51       Если (0 == i_point)
53         Записывает в a значение points.col(i_point)
54         Записывает в b значение points.col(i_point)
55         Записывает в c значение points.col(i_point + 1)
56         Записывает в d значение points.col(i_point + 2)
57         Вызывает spline_points.emplace_back(points.col(i_point))
58         Цикл — for (int j = 1; j <= n_points_per_section[i_point]; j++)
60           Объявляет — T t = (T(1) / T(n_points_per_section[i_point])) * j;
61           Вызывает spline_points.emplace_back(CatmullRomPointOnCurve<T>(a, b, c, d, t))
64       Иначе
64         Если (i_point == (N_points - 2))
66           Записывает в a значение points.col(i_point - 1)
67           Записывает в b значение points.col(i_point)
68           Записывает в c значение points.col(i_point + 1)
69           Записывает в d значение points.col(i_point + 1)
70           Цикл — for (int j = 1; j <= n_points_per_section[i_point]; j++)
72             Объявляет — T t = (T(1) / T(n_points_per_section[i_point])) * j;
73             Вызывает spline_points.emplace_back(CatmullRomPointOnCurve<T, D>(a, b, c, d, t))
76         Иначе
78           Записывает в a значение points.col(i_point - 1)
79           Записывает в b значение points.col(i_point)
80           Записывает в c значение points.col(i_point + 1)
81           Записывает в d значение points.col(i_point + 2)
82           Цикл — for (int j = 1; j <= n_points_per_section[i_point]; j++)
84             Объявляет — T t = (T(1) / n_points_per_section[i_point]) * j;
85             Вызывает spline_points.emplace_back(CatmullRomPointOnCurve<T, D>(a, b, c, d, t))
90   Иначе
92     Цикл — for (int i_point = 0; i_point < N_points; i_point++)
94       Если (0 == i_point)
96         Записывает в a значение points.col(N_points - 1)
97         Записывает в b значение points.col(i_point)
98         Записывает в c значение points.col(i_point + 1)
99         Записывает в d значение points.col(i_point + 2)
100         Вызывает spline_points.emplace_back(points.col(i_point))
101         Цикл — for (int j = 1; j <= n_points_per_section[i_point]; j++)
103           Объявляет — T t = (T(1) / n_points_per_section[i_point]) * j;
104           Вызывает spline_points.emplace_back(CatmullRomPointOnCurve<T, D>(a, b, c, d, t))
107       Иначе
107         Если (i_point == (N_points - 2))
109           Записывает в a значение points.col(i_point - 1)
110           Записывает в b значение points.col(i_point)
111           Записывает в c значение points.col(i_point + 1)
112           Записывает в d значение points.col(0)
113           Цикл — for (int j = 1; j <= n_points_per_section[i_point]; j++)
115             Объявляет — T t = (T(1) / n_points_per_section[i_point]) * j;
116             Вызывает spline_points.emplace_back(CatmullRomPointOnCurve<T, D>(a, b, c, d, t))
119         Иначе
119           Если (i_point == (N_points - 1))
121             Записывает в a значение points.col(i_point - 1)
122             Записывает в b значение points.col(i_point)
123             Записывает в c значение points.col(0)
124             Записывает в d значение points.col(1)
125             Цикл — for (int j = 1; j <= n_points_per_section[i_point]; j++)
127               Объявляет — T t = (T(1) / n_points_per_section[i_point]) * j;
128               Вызывает spline_points.emplace_back(CatmullRomPointOnCurve<T, D>(a, b, c, d, t))
131           Иначе
133             Записывает в a значение points.col(i_point - 1)
134             Записывает в b значение points.col(i_point)
135             Записывает в c значение points.col(i_point + 1)
136             Записывает в d значение points.col(i_point + 2)
137             Цикл — for (int j = 1; j <= n_points_per_section[i_point]; j++)
139               Объявляет — T t = (T(1) / n_points_per_section[i_point]) * j;
140               Вызывает spline_points.emplace_back(CatmullRomPointOnCurve<T, D>(a, b, c, d, t))
146 Возвращает Eigen::Map<const Eigen::Matrix<T, D, -1>>((const T*)spline_points.data(), D, spline_points.size())
```

<a id="sym-499843"></a>

## GenerateCatmullRomSpline

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/CatmullRom.cpp, строка 150 · function

```
Eigen::Matrix<T,D,-1> GenerateCatmullRomSpline(const Eigen::Matrix<T,D,-1> & points,int n_points_per_section,bool closed)
```

AST · строки 150–157

```
152 Операция — static_assert(std::is_same<T, float>::value || std::is_same<T, double>::value, "T must be a float or double type");
153 Вызывает CARBON_ASSERT(points.cols() >= 2, "catmull rom curve needs at least two points")
154 Возвращает closed ? GenerateCatmullRomSpline(points, std::vector<int>(points.cols(), n_points_per_section), true) : GenerateCatmullRomSpline(points, std::vector<int>(points.cols() - 1, n_points_per_section), false)
```

<a id="sym-499844"></a>

## CatmullRom::Set

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/CatmullRom.cpp, строка 160 · function

```
void CatmullRom::Set(const Eigen::Matrix<T,D,-1> & controlPoints,int pointsPerSegment,bool closed)
```

AST · строки 160–166

```
162 Вызывает m_controlPoints.Set(controlPoints)
163 Вызывает m_sampledPoints.Set(GenerateCatmullRomSpline(controlPoints, pointsPerSegment, closed))
164 Записывает в m_pointsPerSegment значение pointsPerSegment
165 Записывает в m_closed значение closed
```

<a id="sym-499845"></a>

## CatmullRom::LinearResampling

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/CatmullRom.cpp, строка 169 · function

```
Eigen::Vector<T,-1> CatmullRom::LinearResampling(const Eigen::Vector<T,-1> & values) const
```

AST · строки 169–195

```
171 Объявляет — const int newSize = (IsClosed() && m_controlPoints.NumControlPoints() > 2) ? int(values.size() * PointsPerSegment() + 1) : int((values.size() - 1) * PointsPerSegment() + 1);
174 Объявляет — Eigen::Vector<T, -1> newValues(newSize);
175 Объявляет — const T step = T(1) / T(PointsPerSegment());
176 Записывает в newValues[0] значение values[0]
177 Цикл — for (int i = 0; i < int(values.size()) - 1; ++i)
179   Объявляет — const T delta = values[i + 1] - values[i];
180   Цикл — for (int k = 0; k < PointsPerSegment(); ++k)
182     Записывает в newValues[1 + PointsPerSegment() * i + k] значение values[i] + step * T(1 + k) * delta
185 Если (IsClosed() && (m_controlPoints.NumControlPoints() > 2))
187   Объявляет — const int lastIndex = int(values.size()) - 1;
188   Объявляет — const T delta = values[0] - values[lastIndex];
189   Цикл — for (int k = 0; k < PointsPerSegment(); ++k)
191     Записывает в newValues[1 + PointsPerSegment() * lastIndex + k] значение values[lastIndex] + step * T(1 + k) * delta
194 Возвращает newValues
```

<a id="sym-499846"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/ClosestPointData.cpp, строка 7 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 7–17

```
12 Объявляет — Eigen::Vector<T, 3> tangent, bitangent, normal;
13 Вызывает CalculateLocalCoordSystem(inTransformedMeshVertices, tangent, bitangent, normal)
14 Объявляет — Eigen::Vector<T, 3> transformedPoint = bcs.template Evaluate<3>(inTransformedMeshVertices) + deltaInLocalCoordSystem.x() * tangent + deltaInLocalCoordSystem.y() * bitangent + (deltaInLocalCoordSystem.z() + normalOffset) * normal;
16 Возвращает transformedPoint
```

<a id="sym-499847"></a>

## ClosestPointData::ClosestPointData

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/ClosestPointData.cpp, строка 20 · function

```
ClosestPointData::ClosestPointData(const Eigen::Matrix<T,3,-1> & inMeshVertices,const Eigen::Vector<T,3> & inPoint,const BarycentricCoordinates<T> & inBcs,const T & inWeight)
```

AST · строки 20–36

```
22 Инициализирует — : bcs(inBcs) , weight(inWeight)
25 Цикл — for (int i = 0; i < 3; ++i)
27   Если (inBcs.Index(i) < 0 || inBcs.Index(i) >= inMeshVertices.cols())
29     Вызывает CARBON_CRITICAL("Barycentric coordinate {} is out of range for the supplied {} mesh vertices", inBcs.Index(i), inMeshVertices.cols())
32 Объявляет — Eigen::Vector<T, 3> tangent, bitangent, normal;
33 Вызывает CalculateLocalCoordSystem(inMeshVertices, tangent, bitangent, normal)
34 Объявляет — Eigen::Vector<T, 3> delta = inPoint - bcs.template Evaluate<3>(inMeshVertices);
35 Записывает в deltaInLocalCoordSystem значение { delta.dot(tangent), delta.dot(bitangent), delta.dot(normal) }
```

<a id="sym-499848"></a>

## ClosestPointData::CalculateLocalCoordSystem

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/ClosestPointData.cpp, строка 39 · function

```
void ClosestPointData::CalculateLocalCoordSystem(const Eigen::Matrix<T,3,-1> & inMeshVertices,Eigen::Vector<T,3> & outTangent,Eigen::Vector<T,3> & outBitangent,Eigen::Vector<T,3> & outNormal) const
```

AST · строки 39–48

```
43 Объявляет — Eigen::Vector<T, 3> edge1 = inMeshVertices.col(bcs.Index(1)) - inMeshVertices.col(bcs.Index(0));
44 Объявляет — Eigen::Vector<T, 3> edge2 = inMeshVertices.col(bcs.Index(2)) - inMeshVertices.col(bcs.Index(0));
45 Записывает в outTangent значение edge1.normalized()
46 Записывает в outBitangent значение (edge2 - edge2.dot(outTangent) * outTangent).normalized()
47 Записывает в outNormal значение (edge1.cross(edge2)).normalized()
```

<a id="sym-499849"></a>

## ToBinaryFile

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/ClosestPointData.cpp, строка 52 · function

```
bool ToBinaryFile(FILE * pFile,const ClosestPointData<T> & closestPointData)
```

AST · строки 52–60

```
54 Объявляет — bool success = true;
55 Обновляет success операцией &= с io::ToBinaryFile(pFile, closestPointData.version)
56 Обновляет success операцией &= с ToBinaryFile(pFile, closestPointData.bcs)
57 Обновляет success операцией &= с io::ToBinaryFile(pFile, closestPointData.weight)
58 Обновляет success операцией &= с io::ToBinaryFile(pFile, closestPointData.deltaInLocalCoordSystem)
59 Возвращает success
```

<a id="sym-499850"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/ClosestPointData.cpp, строка 63 · function

```
bool FromBinaryFile(FILE * pFile,ClosestPointData<T> & closestPointData)
```

AST · строки 63–79

```
65 Объявляет — bool success = true;
66 Объявляет — int32_t version;
67 Обновляет success операцией &= с io::FromBinaryFile(pFile, version)
68 Если (success && version == 1)
70   Обновляет success операцией &= с FromBinaryFile(pFile, closestPointData.bcs)
71   Обновляет success операцией &= с io::FromBinaryFile(pFile, closestPointData.weight)
72   Обновляет success операцией &= с io::FromBinaryFile(pFile, closestPointData.deltaInLocalCoordSystem)
74 Иначе
76   Записывает в success значение false
78 Возвращает success
```

<a id="sym-499851"></a>

## FromBinaryFile

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/ClosestPointData.cpp, строка 91 · function

```
bool FromBinaryFile(trio::BoundedIOStream * stream,ClosestPointData<T> & closestPointData)
```

AST · строки 91–115

```
93 Если (!stream)
95   Возвращает false
98 Объявляет — bool success = true;
99 Объявляет — int32_t version;
101 Обновляет success операцией &= с io::FromBinaryFile(stream, version)
103 Если (success && version == 1)
105   Обновляет success операцией &= с FromBinaryFile(stream, closestPointData.bcs)
106   Обновляет success операцией &= с io::FromBinaryFile(stream, closestPointData.weight)
107   Обновляет success операцией &= с io::FromBinaryFile(stream, closestPointData.deltaInLocalCoordSystem)
109 Иначе
111   Записывает в success значение false
114 Возвращает success
```

<a id="sym-499852"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/DepthmapData.cpp, строка 7 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 7–17

```
12 Записывает в camera значение cam
13 Если (depthAndNormals.cols() != camera.Width() * camera.Height())
15   Вызывает depthAndNormals.resize(4, camera.Width() * camera.Height())
```

<a id="sym-499853"></a>

## DepthmapData::Create

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/DepthmapData.cpp, строка 20 · function

```
void DepthmapData::Create(const Camera<T> & cam,const T * depthPtr,TaskThreadPool * taskThreadPool)
```

AST · строки 20–145

```
22 Вызывает Create(cam)
23 Цикл — for (int y = 0; y < camera.Height(); ++y)
25   Вызывает depthAndNormals.col(y * camera.Width() + 0).setZero()
26   Вызывает depthAndNormals.col(y * camera.Width() + camera.Width() - 1).setZero()
28 Цикл — for (int x = 0; x < camera.Width(); ++x)
30   Вызывает depthAndNormals.col(0 * camera.Width() + x).setZero()
31   Вызывает depthAndNormals.col((camera.Height() - 1) * camera.Width() + x).setZero()
34 Объявляет — Eigen::Matrix<T, 3, 3> invK = camera.Intrinsics();
35 Обновляет invK(0, 2) операцией -= с T(0.5)
36 Обновляет invK(1, 2) операцией -= с T(0.5)
37 Записывает в invK значение invK.inverse().eval()
38 Если (fabs(invK(0, 1)) > T(1e-6))
40   Вызывает CARBON_CRITICAL("skew not supported")
42 Объявляет — const T invFx = invK(0, 0);
43 Объявляет — const T invFy = invK(1, 1);
44 Объявляет — const T invCx = invK(0, 2);
45 Объявляет — const T invCy = invK(1, 2);
47 Объявляет — const auto pixToVertex = [](T x, T y, T invFx, T invFy, T invCx, T invCy) { return Eigen::Vector3<T>((invFx * x + invCx), (invFy * y + invCy), T(1)); };
51 Объявляет — const auto process = [&](const int start, const int end) { for (int y = start + 1; y < end + 1; ++y) { Eigen::Vector3<T> base = pixToVertex(T(1), T(y), invFx, invFy, invCx, invCy); const Eigen::Vector3<T> stepX(invFx, 0, 0); const Eigen::Vector3<T> stepY(0, invFy, 0); for (int x = 1; x < camera.Width() - 1; ++x) { const T depth = depthPtr[y * camera.Width() + x]; const T valid = depth > 0 ? T(1) : 0; const T depthXM = depthPtr[y * camera.Width() + x - 1]; const T validXM = depthXM > 0 ? valid : 0; const T depthXP = depthPtr[y * camera.Width() + x + 1]; const T validXP = depthXP > 0 ? valid : 0; const T depthYM = depthPtr[(y - 1) * camera.Width() + x]; const T validYM = depthYM > 0 ? valid : 0; const T depthYP = depthPtr[(y + 1) * camera.Width() + x]; const T validYP = depthYP > 0 ? valid : 0; // const Eigen::Vector3<T> pos = base * depth; // const Eigen::Vector3f dXM = ((base - stepX) * depthXM - pos) * validXM; // const Eigen::Vector3f dXP = ((base + stepX) * depthXP - pos) * validXP; // const Eigen::Vector3f dYM = ((base - stepY) * depthYM - pos) * validYM; // const Eigen::Vector3f dYP = ((base + stepY) * depthYP - pos) * validYP; const Eigen::Vector3<T> dXM = (base * (depthXM - depth) - stepX * depthXM) * validXM; const Eigen::Vector3<T> dXP = (base * (depthXP - depth) + stepX * depthXP) * validXP; const Eigen::Vector3<T> dYM = (base * (depthYM - depth) - stepY * depthYM) * validYM; const Eigen::Vector3<T> dYP = (base * (depthYP - depth) + stepY * depthYP) * validYP; const Eigen::Vector3<T> dXMP = dXM - dXP; const Eigen::Vector3<T> dYMP = dYM - dYP; Eigen::Vector3<T> normal = dYMP.cross(dXMP); normal.normalize(); depthAndNormals(0, y * camera.Width() + x) = depth; depthAndNormals(1, y * camera.Width() + x) = normal[0]; depthAndNormals(2, y * camera.Width() + x) = normal[1]; depthAndNormals(3, y * camera.Width() + x) = normal[2]; base += stepX; // if (depth > 0) { // const auto pixToPosition = [](float px, float py, float depth, float fx, float fy, float skew, float cx, float cy) // { // const float y = (py + 0.5f - cy) / fy; // const float x = (px + 0.5f - cx - y * skew) / fx; // return Eigen::Vector3f(x * depth, y * depth, depth); // }; // const float fx = camera.Intrinsics()(0,0); // const float fy = camera.Intrinsics()(1,1); // const float skew = camera.Intrinsics()(0,1); // const float cx = camera.Intrinsics()(0,2); // const float cy = camera.Intrinsics()(1,2); // const Eigen::Vector3f pos = pixToPosition(x, y, depthmap(y, x), fx, fy, skew, cx, cy); // const float depthXM = depthmap(y, x - 1); // const Eigen::Vector3f posXM = pixToPosition(x - 1, y, depthXM, fx, fy, skew, cx, cy); // const float depthXP = depthmap(y, x + 1); // const Eigen::Vector3f posXP = pixToPosition(x + 1, y, depthXP, fx, fy, skew, cx, cy); // const float depthYM = depthmap(y - 1, x); // const Eigen::Vector3f posYM = pixToPosition(x, y - 1, depthYM, fx, fy, skew, cx, cy); // const float depthYP = depthmap(y + 1, x); // const Eigen::Vector3f posYP = pixToPosition(x, y + 1, depthYP, fx, fy, skew, cx, cy); // Eigen::Vector3f normal2 = Eigen::Vector3f::Zero(); // if (depthXP > 0 && depthYM > 0) { // normal2 += (posXP - pos).cross(posYM - pos); // } // if (depthYM > 0 && depthXM > 0) { // normal2 += (posYM - pos).cross(posXM - pos); // } // if (depthXM > 0 && depthYP > 0) { // normal2 += (posXM - pos).cross(posYP - pos); // } // if (depthYP > 0 && depthXP > 0) { // normal2 += (posYP - pos).cross(posXP - pos); // } // normal2.normalize(); // if ((normal - normal2).norm() > 1e-4) { // LOG_ERROR("error on normal {} {}: {} - {} {} {} {} {} {}", x, y, (normal - normal2).norm(), normal[0], normal[1], normal[2], normal2[0], // normal2[1], normal2[2]); // } //// depthmapData->depthAndNormals(0, y * camera.Width() + x) = depth; //// depthmapData->depthAndNormals(1, y * camera.Width() + x) = normal2[0]; //// depthmapData->depthAndNormals(2, y * camera.Width() + x) = normal2[1]; //// depthmapData->depthAndNormals(3, y * camera.Width() + x) = normal2[2]; // } else { //// depthmapData->depthAndNormals.col(y * camera.Width() + x).setZero(); // } } } };
143 Если (taskThreadPool)
143   Вызывает taskThreadPool->AddTaskRangeAndWait(camera.Height() - 2, process)
144 Иначе
144   Вызывает process(0, camera.Height() - 2)
```

<a id="sym-499854"></a>

## DepthmapData::Create::__anon71d8dfc10102

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/DepthmapData.cpp, строка 47 · function

```
DepthmapData::Create::__anon71d8dfc10102(T x, T y, T invFx, T invFy, T invCx, T invCy)
```

Лямбда AST · строки 47–49

```
47 Захват лямбды — []
48 Возвращает Eigen::Vector3<T>((invFx * x + invCx), (invFy * y + invCy), T(1))
```

<a id="sym-499855"></a>

## DepthmapData::Create::__anon71d8dfc10202

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/DepthmapData.cpp, строка 51 · function

```
DepthmapData::Create::__anon71d8dfc10202(const int start, const int end)
```

Лямбда AST · строки 51–141

```
51 Захват лямбды — [&]
52 Цикл — for (int y = start + 1; y < end + 1; ++y)
54   Объявляет — Eigen::Vector3<T> base = pixToVertex(T(1), T(y), invFx, invFy, invCx, invCy);
55   Объявляет — const Eigen::Vector3<T> stepX(invFx, 0, 0);
56   Объявляет — const Eigen::Vector3<T> stepY(0, invFy, 0);
58   Цикл — for (int x = 1; x < camera.Width() - 1; ++x)
60     Объявляет — const T depth = depthPtr[y * camera.Width() + x];
61     Объявляет — const T valid = depth > 0 ? T(1) : 0;
62     Объявляет — const T depthXM = depthPtr[y * camera.Width() + x - 1];
63     Объявляет — const T validXM = depthXM > 0 ? valid : 0;
64     Объявляет — const T depthXP = depthPtr[y * camera.Width() + x + 1];
65     Объявляет — const T validXP = depthXP > 0 ? valid : 0;
66     Объявляет — const T depthYM = depthPtr[(y - 1) * camera.Width() + x];
67     Объявляет — const T validYM = depthYM > 0 ? valid : 0;
68     Объявляет — const T depthYP = depthPtr[(y + 1) * camera.Width() + x];
69     Объявляет — const T validYP = depthYP > 0 ? valid : 0;
76     Объявляет — const Eigen::Vector3<T> dXM = (base * (depthXM - depth) - stepX * depthXM) * validXM;
77     Объявляет — const Eigen::Vector3<T> dXP = (base * (depthXP - depth) + stepX * depthXP) * validXP;
78     Объявляет — const Eigen::Vector3<T> dYM = (base * (depthYM - depth) - stepY * depthYM) * validYM;
79     Объявляет — const Eigen::Vector3<T> dYP = (base * (depthYP - depth) + stepY * depthYP) * validYP;
80     Объявляет — const Eigen::Vector3<T> dXMP = dXM - dXP;
81     Объявляет — const Eigen::Vector3<T> dYMP = dYM - dYP;
82     Объявляет — Eigen::Vector3<T> normal = dYMP.cross(dXMP);
83     Вызывает normal.normalize()
85     Записывает в depthAndNormals(0, y * camera.Width() + x) значение depth
86     Записывает в depthAndNormals(1, y * camera.Width() + x) значение normal[0]
87     Записывает в depthAndNormals(2, y * camera.Width() + x) значение normal[1]
88     Записывает в depthAndNormals(3, y * camera.Width() + x) значение normal[2]
90     Обновляет base операцией += с stepX
```

<a id="sym-499856"></a>

## DepthmapData::ApplyScale

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/DepthmapData.cpp, строка 148 · function

```
void DepthmapData::ApplyScale(T scale,TaskThreadPool * taskThreadPool)
```

AST · строки 148–170

```
153 Объявляет — Affine<float, 3, 3> extrinsics = camera.Extrinsics();
154 Вызывает extrinsics.SetTranslation(scale * extrinsics.Translation())
155 Вызывает camera.SetExtrinsics(extrinsics)
158 Объявляет — const auto process = [&](const int start, const int end) { for (int y = start + 1; y < end + 1; ++y) { for (int x = 1; x < camera.Width() - 1; ++x) { depthAndNormals(0, y * camera.Width() + x) = depthAndNormals(0, y * camera.Width() + x) * scale; } } };
168 Если (taskThreadPool)
168   Вызывает taskThreadPool->AddTaskRangeAndWait(camera.Height() - 2, process)
169 Иначе
169   Вызывает process(0, camera.Height() - 2)
```

<a id="sym-499857"></a>

## DepthmapData::ApplyScale::__anon71d8dfc10302

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/DepthmapData.cpp, строка 158 · function

```
DepthmapData::ApplyScale::__anon71d8dfc10302(const int start, const int end)
```

Лямбда AST · строки 158–166

```
158 Захват лямбды — [&]
159 Цикл — for (int y = start + 1; y < end + 1; ++y)
161   Цикл — for (int x = 1; x < camera.Width() - 1; ++x)
163     Записывает в depthAndNormals(0, y * camera.Width() + x) значение depthAndNormals(0, y * camera.Width() + x) * scale
```

<a id="sym-499858"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/GeometryHelpers.cpp, строка 5 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE::geoutils)
```

Границы Ctags · строки 5–33

```
9 Объявляет — const int NumVertices = Triangles.maxCoeff() + 1;
10 Объявляет — const int NumTriangles = static_cast<int>(Triangles.cols());
11 Объявляет — std::vector<std::vector<int>> adjacency(NumVertices);
13 Цикл — for (int i = 0; i < NumTriangles; i++)
15   Объявляет — const int vID0 = Triangles(0, i);
16   Объявляет — const int vID1 = Triangles(1, i);
17   Объявляет — const int vID2 = Triangles(2, i);
19   Вызывает adjacency[vID0].push_back(vID1)
20   Вызывает adjacency[vID1].push_back(vID2)
21   Вызывает adjacency[vID2].push_back(vID0)
23   Вызывает adjacency[vID1].push_back(vID0)
24   Вызывает adjacency[vID2].push_back(vID1)
25   Вызывает adjacency[vID0].push_back(vID2)
28 Цикл — for(int i = 0; i < NumVertices; i++)
29   Вызывает std::sort(adjacency[i].begin(), adjacency[i].end())
30   Вызывает adjacency[i].erase(std::unique(adjacency[i].begin(), adjacency[i].end()), adjacency[i].end())
32 Возвращает adjacency
```

<a id="sym-499859"></a>

## TriangleAdjacency

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/GeometryHelpers.cpp, строка 36 · function

```
void TriangleAdjacency(const Eigen::Matrix<int,3,-1> & triangles,Eigen::Matrix<int,3,-1> & adjacency,Eigen::Matrix<int,3,-1> & outerTriangleEdges)
```

AST · строки 36–77

```
38 Вызывает adjacency.resize(3, triangles.cols())
39 Вызывает adjacency.setConstant(-1)
40 Вызывает outerTriangleEdges.resize(3, triangles.cols())
41 Вызывает outerTriangleEdges.setConstant(-1)
43 Операция — typedef std::pair<int, int> HalfEdge;
44 Операция — typedef std::pair<int, int> EdgeTriangle;
45 Объявляет — std::map<HalfEdge, EdgeTriangle> halfEdgeToTriangle;
46 Цикл — for (int i = 0; i < int(triangles.cols()); i++)
48   Объявляет — const int vID0 = triangles(0, i);
49   Объявляет — const int vID1 = triangles(1, i);
50   Объявляет — const int vID2 = triangles(2, i);
51   Записывает в halfEdgeToTriangle[HalfEdge(vID0, vID1)] значение EdgeTriangle(0, i)
52   Записывает в halfEdgeToTriangle[HalfEdge(vID1, vID2)] значение EdgeTriangle(1, i)
53   Записывает в halfEdgeToTriangle[HalfEdge(vID2, vID0)] значение EdgeTriangle(2, i)
56 Перебор — for (auto&& query : halfEdgeToTriangle)
57   Объявляет — const int vID0 = query.first.first;
58   Объявляет — const int vID1 = query.first.second;
60   Если (vID0 < vID1)
62     Объявляет — auto answer = halfEdgeToTriangle.find(HalfEdge(vID1, vID0));
63     Если (answer != halfEdgeToTriangle.end())
65       Записывает в adjacency(query.second.first, query.second.second) значение answer->second.second
66       Записывает в adjacency(answer->second.first, answer->second.second) значение query.second.second
67       Записывает в outerTriangleEdges(query.second.first, query.second.second) значение answer->second.first
68       Записывает в outerTriangleEdges(answer->second.first, answer->second.second) значение query.second.first
70     Иначе
72       Записывает в adjacency(query.second.first, query.second.second) значение -1
73       Записывает в outerTriangleEdges(query.second.first, query.second.second) значение -1
```

<a id="sym-499860"></a>

## QuadAdjacency

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/GeometryHelpers.cpp, строка 80 · function

```
void QuadAdjacency(const Eigen::Matrix<int,4,-1> & quads,Eigen::Matrix<int,4,-1> & adjacency,Eigen::Matrix<int,4,-1> & outerQuadEdges)
```

AST · строки 80–126

```
85 Вызывает adjacency.resize(4, quads.cols())
86 Вызывает adjacency.setConstant(-1)
87 Вызывает outerQuadEdges.resize(4, quads.cols())
88 Вызывает outerQuadEdges.setConstant(-1)
90 Операция — typedef std::pair<int, int> HalfEdge;
91 Операция — typedef std::pair<int, int> EdgeQuad;
92 Объявляет — std::map<HalfEdge, EdgeQuad> halfEdgeToQuad;
93 Цикл — for (int i = 0; i < int(quads.cols()); i++)
95   Объявляет — const int vID0 = quads(0, i);
96   Объявляет — const int vID1 = quads(1, i);
97   Объявляет — const int vID2 = quads(2, i);
98   Объявляет — const int vID3 = quads(3, i);
99   Записывает в halfEdgeToQuad[HalfEdge(vID0, vID1)] значение EdgeQuad(0, i)
100   Записывает в halfEdgeToQuad[HalfEdge(vID1, vID2)] значение EdgeQuad(1, i)
101   Записывает в halfEdgeToQuad[HalfEdge(vID2, vID3)] значение EdgeQuad(2, i)
102   Записывает в halfEdgeToQuad[HalfEdge(vID3, vID0)] значение EdgeQuad(3, i)
105 Перебор — for (auto&& query : halfEdgeToQuad)
106   Объявляет — const int vID0 = query.first.first;
107   Объявляет — const int vID1 = query.first.second;
109   Если (vID0 < vID1)
111     Объявляет — auto answer = halfEdgeToQuad.find(HalfEdge(vID1, vID0));
112     Если (answer != halfEdgeToQuad.end())
114       Записывает в adjacency(query.second.first, query.second.second) значение answer->second.second
115       Записывает в adjacency(answer->second.first, answer->second.second) значение query.second.second
116       Записывает в outerQuadEdges(query.second.first, query.second.second) значение answer->second.first
117       Записывает в outerQuadEdges(answer->second.first, answer->second.second) значение query.second.first
119     Иначе
121       Записывает в adjacency(query.second.first, query.second.second) значение -1
122       Записывает в outerQuadEdges(query.second.first, query.second.second) значение -1
```

<a id="sym-499861"></a>

## VertexAdjacency

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/GeometryHelpers.cpp, строка 128 · function

```
std::vector<std::vector<int>> VertexAdjacency(const Eigen::Matrix<int,4,-1> & Tets)
```

AST · строки 128–161

```
130 Объявляет — const int NumVertices = Tets.maxCoeff() + 1;
131 Объявляет — const int NumTets = static_cast<int>(Tets.cols());
132 Объявляет — std::vector<std::vector<int>> adjacency(NumVertices);
134 Цикл — for (int i = 0; i < NumTets; i++)
136   Объявляет — const int vID0 = Tets(0, i);
137   Объявляет — const int vID1 = Tets(1, i);
138   Объявляет — const int vID2 = Tets(2, i);
139   Объявляет — const int vID3 = Tets(3, i);
141   Вызывает adjacency[vID0].push_back(vID1)
142   Вызывает adjacency[vID1].push_back(vID2)
143   Вызывает adjacency[vID2].push_back(vID0)
144   Вызывает adjacency[vID0].push_back(vID3)
145   Вызывает adjacency[vID1].push_back(vID3)
146   Вызывает adjacency[vID2].push_back(vID3)
148   Вызывает adjacency[vID1].push_back(vID0)
149   Вызывает adjacency[vID2].push_back(vID1)
150   Вызывает adjacency[vID0].push_back(vID2)
151   Вызывает adjacency[vID3].push_back(vID0)
152   Вызывает adjacency[vID3].push_back(vID1)
153   Вызывает adjacency[vID3].push_back(vID2)
156 Цикл — for(int i = 0; i < NumVertices; i++)
157   Вызывает std::sort(adjacency[i].begin(), adjacency[i].end())
158   Вызывает adjacency[i].erase(std::unique(adjacency[i].begin(), adjacency[i].end()), adjacency[i].end())
160 Возвращает adjacency
```

<a id="sym-499862"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/HalfEdgeMesh.cpp, строка 8 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 8–108

```
13 Записывает в vertices значение m.Vertices()
16 Объявляет — const Eigen::Matrix3Xi& ft = m.Triangles();
17 Объявляет — const Eigen::Matrix4Xi& fq = m.Quads();
20 Объявляет — std::map<std::pair<int, int>, int> edgeMap;
23 Объявляет — const int numFaces = (int)ft.cols() + (int)fq.cols();
24 Объявляет — const int numHalfEdges = (int)ft.cols() * 3 + (int)fq.cols() * 4;
25 Вызывает halfEdges.resize(numHalfEdges, { -1, -1, -1, -1, -1, -1 })
26 Вызывает vertexEdge.resize(vertices.cols(), -1)
27 Вызывает faces.resize(numFaces, -1)
31 Объявляет — int count = 0;
32 Объявляет — int fcount = 0;
34 Цикл — for (int i = 0; i < ft.cols(); i++)
35   Объявляет — const Eigen::Vector3i& f = ft.col(i);
37   Объявляет — const int start = count;
38   Цикл — for (int d = 0; d < 3; d++)
40     Объявляет — auto& halfEdge = halfEdges[count];
41     Записывает в halfEdge.v0 значение f[d]
42     Записывает в halfEdge.v1 значение f[(d + 1) % 3]
43     Записывает в halfEdge.next значение start + (d + 1) % 3
44     Записывает в halfEdge.prev значение start + (d + 2) % 3
45     Записывает в halfEdge.face значение fcount
48     Если (auto it = edgeMap.find({ halfEdge.v1 , halfEdge.v0 }); it != edgeMap.end())
49       Записывает в halfEdges[it->second].dual значение count
50       Записывает в halfEdge.dual значение it->second
53     Записывает в edgeMap[{ halfEdge.v0, halfEdge.v1 }] значение count
56     Если (d == 0)
57       Записывает в faces[fcount] значение count
61     Если (vertexEdge[halfEdge.v0] == -1)
62       Записывает в vertexEdge[halfEdge.v0] значение count
65     Операция — count++
67   Операция — fcount++
71 Цикл — for (int i = 0; i < fq.cols(); i++)
72   Объявляет — const Eigen::Vector4i& f = fq.col(i);
74   Объявляет — const int start = count;
75   Цикл — for (int d = 0; d < 4; d++)
77     Объявляет — auto& halfEdge = halfEdges[count];
78     Записывает в halfEdge.v0 значение f[d]
79     Записывает в halfEdge.v1 значение f[(d + 1) % 4]
80     Записывает в halfEdge.next значение start + (d + 1) % 4
81     Записывает в halfEdge.prev значение start + (d + 3) % 4
82     Записывает в halfEdge.face значение fcount
85     Если (auto it = edgeMap.find({ halfEdge.v1 , halfEdge.v0 }); it != edgeMap.end())
86       Записывает в halfEdges[it->second].dual значение count
87       Записывает в halfEdge.dual значение it->second
90     Записывает в edgeMap[{ halfEdge.v0, halfEdge.v1 }] значение count
93     Если (d == 0)
94       Записывает в faces[fcount] значение count
98     Если (vertexEdge[halfEdge.v0] == -1)
99       Записывает в vertexEdge[halfEdge.v0] значение count
102     Операция — count++
104   Операция — fcount++
```

<a id="sym-499863"></a>

## HalfEdgeMesh::GetTopologicalSymmetry

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/HalfEdgeMesh.cpp, строка 111 · function

```
std::vector<int> HalfEdgeMesh::GetTopologicalSymmetry(const int referenceEdge) const
```

AST · строки 111–179

```
113 Объявляет — std::vector<int> symmetry(vertices.cols(), -1);
114 Объявляет — std::vector<int> processed(halfEdges.size(), -1);
115 Объявляет — std::vector<int> edgeSymmetry(halfEdges.size(), -1);
117 Объявляет — std::queue<int> queue;
118 Вызывает queue.push(referenceEdge)
119 Записывает в edgeSymmetry[referenceEdge] значение halfEdges[referenceEdge].dual
121 Цикл с условием — while (!queue.empty())
122   Объявляет — const int currentEdge = queue.front();
123   Вызывает queue.pop()
124   Если (processed[currentEdge] >= 0)
125     Переходит к следующей итерации — continue;
127   Объявляет — const int symEdge = edgeSymmetry[currentEdge];
131   Если (symEdge == -1 || processed[symEdge] >= 0)
132     Возвращает {}
135   Объявляет — const HalfEdge& edge = halfEdges[currentEdge];
136   Объявляет — const HalfEdge& edgeSym = halfEdges[symEdge];
139   Записывает в symmetry[edge.v0] значение edgeSym.v1
140   Записывает в symmetry[edge.v1] значение edgeSym.v0
141   Записывает в symmetry[edgeSym.v0] значение edge.v1
142   Записывает в symmetry[edgeSym.v1] значение edge.v0
144   Записывает в processed[currentEdge] значение 1
145   Записывает в processed[symEdge] значение 1
148   Записывает в edgeSymmetry[edge.next] значение edgeSym.prev
149   Записывает в edgeSymmetry[edgeSym.next] значение edge.prev
150   Записывает в edgeSymmetry[edge.prev] значение edgeSym.next
151   Записывает в edgeSymmetry[edgeSym.prev] значение edge.next
153   Вызывает queue.push(edge.next)
154   Вызывает queue.push(edgeSym.next)
155   Вызывает queue.push(edge.prev)
156   Вызывает queue.push(edgeSym.prev)
160   Если (edge.dual == -1 || edgeSym.dual == -1)
161     Если (edge.dual != edgeSym.dual)
163       Возвращает {}
165     Иначе
169   Иначе
171     Записывает в edgeSymmetry[edge.dual] значение edgeSym.dual
172     Записывает в edgeSymmetry[edgeSym.dual] значение edge.dual
173     Вызывает queue.push(edge.dual)
174     Вызывает queue.push(edgeSym.dual)
178 Возвращает symmetry
```

<a id="sym-499864"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/LodGeneration.cpp, строка 7 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 7–97

```
12 Объявляет — auto makeAbsolute = [&](const std::string& filename) { if (std::filesystem::path(filename).is_relative()) { return baseDir + "/" + filename; } else { return filename; } };
24 Объявляет — auto loadObj = [&](const std::string& str, Mesh<T>& mesh_) { if (isFileBased) { const std::string objFilename = makeAbsolute(str); if (std::filesystem::exists(objFilename)) { if (!ObjFileReader<T>::readObj(objFilename, mesh_)) { CARBON_CRITICAL("failed to load mesh from {}", objFilename); } return; } } std::vector<unsigned char> decodedData; if (!Base64Decode(str, decodedData)) { CARBON_CRITICAL("failed to decode mesh data"); } const std::string decodedStr(decodedData.begin(), decodedData.end()); if (!ObjFileReader<T>::readObjFromString(decodedStr, mesh_)) { CARBON_CRITICAL("failed to load mesh from string"); } };
50 Если (element.Contains("name") && element["name"].IsString())
52   Записывает в meshName значение element["name"].String()
54 Иначе
56   Вызывает LOG_ERROR("Failed to find load name for lod")
57   Возвращает false
60 Если (element.Contains("driver_mesh") && element["driver_mesh"].IsString())
62   Записывает в driverMesh значение element["driver_mesh"].String()
65 Если (element.Contains("mesh") && element["mesh"].IsString())
67   Объявляет — std::shared_ptr<Mesh<T>> curMesh = std::make_shared<Mesh<T>>();
68   Вызывает loadObj(element["mesh"].String(), *curMesh)
70   Если (curMesh->NumQuads() > 0)
72     Вызывает curMesh->Triangulate()
74   Записывает в mesh значение curMesh
76 Иначе
78   Вызывает LOG_ERROR("Failed to find load mesh for lod")
79   Возвращает false
82 Записывает в snapConfig значение {}
84 Если (element.Contains("snap_config") && element["snap_config"].IsObject())
86   Объявляет — const auto& snapConfigJson = element["snap_config"];
87   Объявляет — const bool bLoadedSnapConfig = snapConfig.ReadJson(snapConfigJson);
89   Если (!bLoadedSnapConfig)
91     Вызывает LOG_ERROR("failed to load snap config for lod")
92     Возвращает false
96 Возвращает true
```

<a id="sym-499865"></a>

## CARBON_NAMESPACE_BEGIN::__anon9dde641f0102

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/LodGeneration.cpp, строка 13 · function

```
CARBON_NAMESPACE_BEGIN::__anon9dde641f0102(const std::string& filename)
```

Лямбда AST · строки 13–22

```
12 Захват лямбды — [&]
14 Если (std::filesystem::path(filename).is_relative())
16   Возвращает baseDir + "/" + filename
18 Иначе
20   Возвращает filename
```

<a id="sym-499866"></a>

## CARBON_NAMESPACE_BEGIN::__anon9dde641f0202

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/LodGeneration.cpp, строка 25 · function

```
CARBON_NAMESPACE_BEGIN::__anon9dde641f0202(const std::string& str, Mesh<T>& mesh_)
```

Лямбда AST · строки 25–48

```
24 Захват лямбды — [&]
26 Если (isFileBased)
28   Объявляет — const std::string objFilename = makeAbsolute(str);
29   Если (std::filesystem::exists(objFilename))
31     Если (!ObjFileReader<T>::readObj(objFilename, mesh_))
33       Вызывает CARBON_CRITICAL("failed to load mesh from {}", objFilename)
35     Завершает вызов без значения
38 Объявляет — std::vector<unsigned char> decodedData;
39 Если (!Base64Decode(str, decodedData))
41   Вызывает CARBON_CRITICAL("failed to decode mesh data")
43 Объявляет — const std::string decodedStr(decodedData.begin(), decodedData.end());
44 Если (!ObjFileReader<T>::readObjFromString(decodedStr, mesh_))
46   Вызывает CARBON_CRITICAL("failed to load mesh from string")
```

<a id="sym-499867"></a>

## LodGenerationConfiguration::LodGenerationData::ReadJson

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/LodGeneration.cpp, строка 100 · function

```
bool LodGenerationConfiguration::LodGenerationData::ReadJson(const JsonElement & element,const std::string & baseDir,bool isFileBased)
```

Границы Ctags · строки 100–158

```
102 Если (element.Contains("lods") && element["lods"].IsArray())
104   Вызывает lodData.resize(element["lods"].Array().size())
105   Объявляет — size_t i = 0;
106   Перебор — for (const auto& lod : element["lods"].Array())
108     Объявляет — const bool bLoadedLod = lodData[i].ReadJson(lod, baseDir, isFileBased);
109     Если (!bLoadedLod)
111       Вызывает LOG_ERROR("failed to load lod {}", i)
112       Возвращает false
114     Операция — ++i
118   Цикл — for (i = 0; i < lodData.size(); ++i)
120     Если (!lodData[i].snapConfig.sourceMesh.empty())
123       Цикл — for (size_t v = 0; v < lodData[i].snapConfig.targetVertexIndices.size(); ++v)
125         Если (lodData[i].snapConfig.targetVertexIndices[v] >= lodData[i].mesh->NumVertices())
127           Вызывает LOG_ERROR("vertex {} specified in snap_config target_vertex_indices for mesh {} is out of range", lodData[i].snapConfig.targetVertexIndices[v], lodData[i].meshName)
128           Возвращает false
134 Иначе
136   Вызывает LOG_ERROR("array of lods missing from lod generation configuration or not an array")
137   Возвращает false
140 Если (element.Contains("params") && element["params"].IsObject())
142   Объявляет — const auto& paramsJson = element["params"];
143   Объявляет — const bool bLoadedParams = params.ReadJson(paramsJson);
145   Если (!bLoadedParams)
147     Вызывает LOG_ERROR("failed to load params from lod generation configuration")
148     Возвращает false
151 Иначе
153   Вызывает LOG_ERROR("params missing from lod generation configuration")
154   Возвращает false
157 Возвращает true
```

<a id="sym-499868"></a>

## LodGenerationConfiguration::Load

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/LodGeneration.cpp, строка 161 · function

```
bool LodGenerationConfiguration::Load(const std::string & filenameOrData)
```

AST · строки 161–176

```
163 Объявляет — const bool isValidFile = FileExists(filenameOrData);
164 Если (isValidFile)
167   Объявляет — const std::string filedata = ReadFile(filenameOrData);
168   Объявляет — const std::string baseDir = std::filesystem::absolute(std::filesystem::path(filenameOrData)).parent_path().string();
169   Возвращает LoadJson(filedata, baseDir, /*isFileBased=*/true)
171 Иначе
174   Возвращает LoadJson(filenameOrData, "", /*isFileBased=*/false)
```

<a id="sym-499869"></a>

## LodGenerationConfiguration::LoadJson

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/LodGeneration.cpp, строка 179 · function

```
bool LodGenerationConfiguration::LoadJson(const std::string & jsonString,const std::string & baseDir,bool isFileBased)
```

AST · строки 179–261

```
181 Защищённый блок — try
183   Вызывает m_rigPartLodGenerationData.clear()
184   Объявляет — const JsonElement j = ReadJson(jsonString);
186   Если (j.IsObject())
188     Перебор — for (const auto& [partName, partConfig] : j.Object())
190       Объявляет — LodGenerationData partLodGenerationData;
192       Объявляет — bool bLoadedLodGenerationData = partLodGenerationData.ReadJson(partConfig, baseDir, isFileBased);
193       Если (bLoadedLodGenerationData)
195         Записывает в m_rigPartLodGenerationData[partName] значение partLodGenerationData
197       Иначе
199         Вызывает LOG_ERROR("failed to load lod generation data for part {}", partName)
200         Возвращает false
205     Перебор — for (const auto& [partName, part] : m_rigPartLodGenerationData)
207       Цикл — for (size_t i = 0; i < part.lodData.size(); ++i)
209         Если (!part.lodData[i].snapConfig.sourceMesh.empty())
212           Объявляет — bool bFound = false;
213           Объявляет — size_t sourceMeshIndex = 0;
214           Объявляет — std::string sourcePartName;
215           Перебор — for (const auto& [partName2, part2] : m_rigPartLodGenerationData)
217             Цикл — for (size_t k = 0; k < part2.lodData.size(); ++k)
219               Если (part2.lodData[k].meshName == part.lodData[i].snapConfig.sourceMesh)
221                 Записывает в bFound значение true
222                 Записывает в sourceMeshIndex значение k
223                 Записывает в sourcePartName значение partName2
224                 Выходит из ближайшего цикла или switch — break;
229           Если (!bFound)
231             Вызывает LOG_ERROR("failed to find source_mesh {} for mesh {} snap_config", part.lodData[i].snapConfig.sourceMesh, part.lodData[i].meshName)
232             Возвращает false
235           Цикл — for (size_t v = 0; v < part.lodData[i].snapConfig.sourceVertexIndices.size(); ++v)
237             Если (part.lodData[i].snapConfig.sourceVertexIndices[v] >= m_rigPartLodGenerationData.at(sourcePartName).lodData[sourceMeshIndex].mesh->NumVertices())
239               Вызывает LOG_ERROR("vertex {} specified in snap_config source_vertex_indices for mesh {} is out of range", part.lodData[i].snapConfig.sourceVertexIndices[v], part.lodData[i].meshName)
241               Возвращает false
248   Иначе
250     Вызывает LOG_ERROR("failed to find any parts in the lod generation configuration")
251     Возвращает false
254   Обработчик исключения — catch (const std::exception& e)
256     Вызывает LOG_ERROR("failure to load lod generation configuration: {}", e.what())
257     Возвращает false
260 Возвращает true
```

<a id="sym-499870"></a>

## LodGeneration::LodGeneration

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/LodGeneration.cpp, строка 264 · function

```
LodGeneration::LodGeneration()
```

AST · строки 264–267

```
266 Записывает в m_taskThreadPool значение TITAN_NAMESPACE::TaskThreadPool::GlobalInstance(/*createIfNotAvailable=*/true)
```

<a id="sym-499871"></a>

## LodGeneration::SetThreadPool

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/LodGeneration.cpp, строка 270 · function

```
void LodGeneration::SetThreadPool(const std::shared_ptr<TITAN_NAMESPACE::TaskThreadPool> & taskThreadPool)
```

Выполняет присваивание m_taskThreadPool из taskThreadPool. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 270–273

```
272 Записывает в m_taskThreadPool значение taskThreadPool
```

<a id="sym-499872"></a>

## LodGeneration::Init

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/LodGeneration.cpp, строка 277 · function

```
bool LodGeneration::Init(const LodGenerationConfiguration<T> & config)
```

AST · строки 277–386

```
279 Вызывает m_wrapDeformers.clear()
280 Вызывает m_baseMeshes.clear()
281 Вызывает m_driverMeshNames.clear()
284 Перебор — for (const auto& partLodGenerationData : config.m_rigPartLodGenerationData)
287   Перебор — for (const auto& lodData : partLodGenerationData.second.lodData)
289     Записывает в m_allMeshes[lodData.meshName] значение lodData.mesh
293 Перебор — for (const auto& partLodGenerationData : config.m_rigPartLodGenerationData)
295   Цикл — for (size_t lod = 0; lod < partLodGenerationData.second.lodData.size(); ++lod)
297     Объявляет — const std::string curMeshName = partLodGenerationData.second.lodData[lod].meshName;
298     Записывает в m_meshLods[curMeshName] значение static_cast<int>(lod)
299     Если (partLodGenerationData.second.lodData[lod].driverMesh.empty())
301       Вызывает m_baseMeshes.emplace_back(curMeshName)
303     Иначе
305       Объявляет — WrapDeformer<T> curWrapDeformer;
306       Объявляет — std::shared_ptr<const Mesh<T>> driverMesh;
307       Объявляет — const std::string driverMeshName = partLodGenerationData.second.lodData[lod].driverMesh;
309       Объявляет — auto it = std::find_if(partLodGenerationData.second.lodData.begin(), partLodGenerationData.second.lodData.end(), [&driverMeshName](const typename LodGenerationConfiguration<T>::LodData& lodData) { return lodData.meshName == driverMeshName; });
315       Если (it != partLodGenerationData.second.lodData.end())
317         Записывает в driverMesh значение it->mesh
318         Записывает в m_driverMeshNames[curMeshName] значение driverMeshName
320       Иначе
322         Вызывает LOG_ERROR("failed to find matching driver mesh {}", driverMeshName)
323         Возвращает false
326       Вызывает curWrapDeformer.Init(driverMesh, partLodGenerationData.second.lodData[lod].mesh, partLodGenerationData.second.params)
327       Записывает в m_wrapDeformers[curMeshName] значение curWrapDeformer
329     Если (!partLodGenerationData.second.lodData[lod].snapConfig.sourceMesh.empty())
331       Объявляет — std::string snapConfigSourceMeshName = partLodGenerationData.second.lodData[lod].snapConfig.sourceMesh;
332       Объявляет — bool bFound = false;
333       Перебор — for (const auto& partLodGenerationDataInner : config.RigPartLodGenerationData())
335         Цикл — for (size_t lodInner = 0; lodInner < partLodGenerationDataInner.second.lodData.size(); ++lodInner)
337           Если (partLodGenerationDataInner.second.lodData[lodInner].meshName == snapConfigSourceMeshName)
339             Записывает в bFound значение true
340             Выходит из ближайшего цикла или switch — break;
342           Если (bFound)
344             Выходит из ближайшего цикла или switch — break;
349       Если (bFound)
351         Если (partLodGenerationData.second.lodData[lod].snapConfig.sourceVertexIndices.size() != partLodGenerationData.second.lodData[lod].snapConfig.targetVertexIndices.size())
353           Вызывает LOG_ERROR("source and target vertices for snap config for mesh {} contain different numbers of indices", m_allMeshes.at(partLodGenerationData.second.lodData[lod].meshName))
354           Возвращает false
358         Объявляет — const auto& srcMesh = m_allMeshes.at(snapConfigSourceMeshName);
359         Объявляет — const auto& targetMesh = m_allMeshes.at(partLodGenerationData.second.lodData[lod].meshName);
360         Цикл — for (size_t i = 0; i < partLodGenerationData.second.lodData[lod].snapConfig.sourceVertexIndices.size(); ++i)
362           Если (partLodGenerationData.second.lodData[lod].snapConfig.sourceVertexIndices[i] >= srcMesh->NumVertices())
364             Вызывает LOG_ERROR("snap config for mesh {} contains an index {} which is out of range for the {} src mesh", partLodGenerationData.second.lodData[lod].meshName, i, snapConfigSourceMeshName)
365             Возвращает false
367           Если (partLodGenerationData.second.lodData[lod].snapConfig.targetVertexIndices[i] >= targetMesh->NumVertices())
369             Вызывает LOG_ERROR("snap config for mesh {} contains an index {} which is out of range for the target mesh", snapConfigSourceMeshName, i)
370             Возвращает false
374         Записывает в m_snapConfigs[curMeshName] значение partLodGenerationData.second.lodData[lod].snapConfig
376       Иначе
378         Вызывает LOG_ERROR("failed to find matching snap config mesh {}", snapConfigSourceMeshName)
379         Возвращает false
382   Операция — ;
385 Возвращает true
```

<a id="sym-499873"></a>

## LodGeneration::Init::__anon9dde641f0302

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/LodGeneration.cpp, строка 311 · function

```
LodGeneration::Init::__anon9dde641f0302(const typename LodGenerationConfiguration<T>::LodData& lodData)
```

Лямбда AST · строки 311–313

```
310 Захват лямбды — [&driverMeshName]
312 Возвращает lodData.meshName == driverMeshName
```

<a id="sym-499874"></a>

## LodGeneration::GetDriverMeshClosestPointBarycentricCoordinates

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/LodGeneration.cpp, строка 389 · function

```
void LodGeneration::GetDriverMeshClosestPointBarycentricCoordinates(std::map<std::string,std::vector<BarycentricCoordinates<T>>> & driverMeshClosestPointBarycentricCoordinates) const
```

AST · строки 389–396

```
391 Вызывает driverMeshClosestPointBarycentricCoordinates.clear()
392 Перебор — for (const auto& deformer : m_wrapDeformers)
394   Вызывает deformer.second.GetDriverMeshClosestPointBarycentricCoordinates(driverMeshClosestPointBarycentricCoordinates[deformer.first])
```

<a id="sym-499875"></a>

## LodGeneration::Apply

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/LodGeneration.cpp, строка 401 · function

```
bool LodGeneration::Apply(std::map<std::string,Eigen::Matrix<T,3,-1>> & lod0MeshVertices,std::map<std::string,Eigen::Matrix<T,3,-1>> & higherLodMeshVertices,bool bAllowMissingMeshes) const
```

AST · строки 401–481

```
404 Если (!bAllowMissingMeshes)
406   Если (m_baseMeshes.size() != lod0MeshVertices.size())
408     Вызывает LOG_ERROR("lod0 meshes do not match lod generation config meshes")
409     Возвращает false
412   Цикл — for (size_t i = 0; i < m_baseMeshes.size(); ++i)
414     Если (lod0MeshVertices.find(m_baseMeshes[i]) == lod0MeshVertices.end())
416       Вызывает LOG_ERROR("input data to applying lods is missing mesh {}", m_baseMeshes[i])
417       Возвращает false
423 Объявляет — std::vector<const WrapDeformer<T>*> wrapDeformerPtrs;
424 Объявляет — std::vector<std::string> deformerNames;
425 Перебор — for (const auto& deformer : m_wrapDeformers)
427   Записывает в higherLodMeshVertices[deformer.first] значение {}
428   Вызывает wrapDeformerPtrs.push_back(&deformer.second)
429   Вызывает deformerNames.push_back(deformer.first)
432 Объявляет — auto runDeformers = [&](int start, int end) { for (int deformerIndex = start; deformerIndex < end; ++deformerIndex) { wrapDeformerPtrs[deformerIndex]->Deform(lod0MeshVertices.at(m_driverMeshNames.at(deformerNames[deformerIndex])), higherLodMeshVertices.at(deformerNames[deformerIndex])); } };
440 Вызывает m_taskThreadPool->AddTaskRangeAndWait((int)m_wrapDeformers.size(), runDeformers)
444 Объявляет — std::vector<const SnapConfig<T>*> snapConfigPtrs;
445 Объявляет — std::vector<std::string> snapConfigNames;
446 Перебор — for (const auto& snapConfig : m_snapConfigs)
448   Вызывает snapConfigPtrs.push_back(&snapConfig.second)
449   Вызывает snapConfigNames.push_back(snapConfig.first)
452 Объявляет — auto runSnapConfigs = [&](int start, int end) { for (int snapConfigIndex = start; snapConfigIndex < end; ++snapConfigIndex) { Eigen::Matrix<T, 3, -1> sourceVertices; if (std::find(m_baseMeshes.begin(), m_baseMeshes.end(), snapConfigPtrs[snapConfigIndex]->sourceMesh) != m_baseMeshes.end()) { sourceVertices = lod0MeshVertices.at(snapConfigPtrs[snapConfigIndex]->sourceMesh); } else { sourceVertices = higherLodMeshVertices.at(snapConfigPtrs[snapConfigIndex]->sourceMesh); } if (std::find(m_baseMeshes.begin(), m_baseMeshes.end(), snapConfigNames[snapConfigIndex]) != m_baseMeshes.end()) { snapConfigPtrs[snapConfigIndex]->Apply(sourceVertices, lod0MeshVertices.at(snapConfigNames[snapConfigIndex])); } else { snapConfigPtrs[snapConfigIndex]->Apply(sourceVertices, higherLodMeshVertices.at(snapConfigNames[snapConfigIndex])); } } };
477 Вызывает m_taskThreadPool->AddTaskRangeAndWait((int)m_snapConfigs.size(), runSnapConfigs)
480 Возвращает true
```

<a id="sym-499876"></a>

## LodGeneration::Apply::__anon9dde641f0402

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/LodGeneration.cpp, строка 433 · function

```
LodGeneration::Apply::__anon9dde641f0402(int start, int end)
```

Лямбда AST · строки 433–438

```
432 Захват лямбды — [&]
434 Цикл — for (int deformerIndex = start; deformerIndex < end; ++deformerIndex)
436   Вызывает wrapDeformerPtrs[deformerIndex]->Deform(lod0MeshVertices.at(m_driverMeshNames.at(deformerNames[deformerIndex])), higherLodMeshVertices.at(deformerNames[deformerIndex]))
```

<a id="sym-499877"></a>

## LodGeneration::Apply::__anon9dde641f0502

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/LodGeneration.cpp, строка 453 · function

```
LodGeneration::Apply::__anon9dde641f0502(int start, int end)
```

Лямбда AST · строки 453–475

```
452 Захват лямбды — [&]
454 Цикл — for (int snapConfigIndex = start; snapConfigIndex < end; ++snapConfigIndex)
456   Объявляет — Eigen::Matrix<T, 3, -1> sourceVertices;
457   Если (std::find(m_baseMeshes.begin(), m_baseMeshes.end(), snapConfigPtrs[snapConfigIndex]->sourceMesh) != m_baseMeshes.end())
459     Записывает в sourceVertices значение lod0MeshVertices.at(snapConfigPtrs[snapConfigIndex]->sourceMesh)
461   Иначе
463     Записывает в sourceVertices значение higherLodMeshVertices.at(snapConfigPtrs[snapConfigIndex]->sourceMesh)
466   Если (std::find(m_baseMeshes.begin(), m_baseMeshes.end(), snapConfigNames[snapConfigIndex]) != m_baseMeshes.end())
468     Вызывает snapConfigPtrs[snapConfigIndex]->Apply(sourceVertices, lod0MeshVertices.at(snapConfigNames[snapConfigIndex]))
470   Иначе
472     Вызывает snapConfigPtrs[snapConfigIndex]->Apply(sourceVertices, higherLodMeshVertices.at(snapConfigNames[snapConfigIndex]))
```

<a id="sym-499878"></a>

## LodGeneration::HigherLodMeshNames

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/LodGeneration.cpp, строка 484 · function

```
std::vector<std::string> LodGeneration::HigherLodMeshNames() const
```

AST · строки 484–493

```
486 Объявляет — std::vector<std::string> higherLodMeshNames;
487 Вызывает higherLodMeshNames.reserve(m_wrapDeformers.size())
488 Перебор — for (const auto& pair : m_wrapDeformers)
490   Вызывает higherLodMeshNames.push_back(pair.first)
492 Возвращает higherLodMeshNames
```

<a id="sym-499879"></a>

## LodGeneration::LodForMesh

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/LodGeneration.cpp, строка 496 · function

```
int LodGeneration::LodForMesh(const std::string & meshName) const
```

Возвращает результат m_meshLods.at с аргументами meshName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 496–499

```
498 Возвращает m_meshLods.at(meshName)
```

<a id="sym-499880"></a>

## LodGeneration::SaveModelBinary

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/LodGeneration.cpp, строка 504 · function

```
bool LodGeneration::SaveModelBinary(const std::string & lodGenerationModelFile) const
```

AST · строки 504–531

```
506 Объявляет — FILE* pFile = OpenUtf8File(lodGenerationModelFile, "wb");
507 Объявляет — bool bSuccess = true;
508 Если (pFile)
510   Обновляет bSuccess операцией &= с io::ToBinaryFile(pFile, m_version)
511   Обновляет bSuccess операцией &= с io::ToBinaryFile(pFile, m_baseMeshes)
512   Обновляет bSuccess операцией &= с io::ToBinaryFile(pFile, m_driverMeshNames)
514   Объявляет — auto wrapDeformers = m_wrapDeformers;
515   Перебор — for (auto& deformer : wrapDeformers)
517     Вызывает deformer.second.SetMeshes(nullptr, nullptr)
519   Обновляет bSuccess операцией &= с io::ToBinaryFile(pFile, wrapDeformers)
520   Обновляет bSuccess операцией &= с io::ToBinaryFile(pFile, m_snapConfigs)
521   Обновляет bSuccess операцией &= с io::ToBinaryFile(pFile, m_meshLods)
522   Обновляет bSuccess операцией &= с io::ToBinaryFile(pFile, m_allMeshes)
523   Вызывает fclose(pFile)
525 Иначе
527   Записывает в bSuccess значение false
530 Возвращает bSuccess
```

<a id="sym-499881"></a>

## LodGeneration::LoadModelBinary

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/LodGeneration.cpp, строка 534 · function

```
bool LodGeneration::LoadModelBinary(const std::string & lodGenerationModelFile)
```

AST · строки 534–584

```
536 Объявляет — auto ModelData = FMetaHumanFileResourceLoader::GetBoundedIOStreamFromFile(lodGenerationModelFile);
538 Если (!ModelData)
540   Возвращает false
543 Вызывает ModelData->open()
544 Объявляет — bool bSuccess = true;
545 Объявляет — int32_t version = -1;
546 Обновляет bSuccess операцией &= с io::FromBinaryFile(ModelData.get(), version)
548 Если (bSuccess && version == 2)
550   Обновляет bSuccess операцией &= с io::FromBinaryFile(ModelData.get(), m_baseMeshes)
551   Обновляет bSuccess операцией &= с io::FromBinaryFile(ModelData.get(), m_driverMeshNames)
552   Обновляет bSuccess операцией &= с io::FromBinaryFile(ModelData.get(), m_wrapDeformers)
553   Обновляет bSuccess операцией &= с io::FromBinaryFile(ModelData.get(), m_snapConfigs)
554   Обновляет bSuccess операцией &= с io::FromBinaryFile(ModelData.get(), m_meshLods)
555   Объявляет — std::map<std::string, std::shared_ptr<Mesh<T>>> allMeshes;
556   Обновляет bSuccess операцией &= с io::FromBinaryFile(ModelData.get(), allMeshes)
557   Вызывает m_allMeshes.clear()
558   Перебор — for (const auto& [key, value] : allMeshes)
560     Записывает в m_allMeshes[key] значение std::static_pointer_cast<const Mesh<T>>(value)
564   Перебор — for (auto& deformer : m_wrapDeformers)
566     Объявляет — std::shared_ptr<const Mesh<T>> driverMesh = m_allMeshes[m_driverMeshNames.at(deformer.first)];
567     Объявляет — std::shared_ptr<const Mesh<T>> wrappedMesh = m_allMeshes[deformer.first];
568     Вызывает deformer.second.SetMeshes(driverMesh, wrappedMesh)
571 Иначе
571   Если (version == 1)
573     Записывает в bSuccess значение false
574     Вызывает LOG_ERROR("not supporting back-compatible IO for version 1 of LodGeneration object as not released to end users")
576   Иначе
578     Записывает в bSuccess значение false
581 Вызывает ModelData.release()
583 Возвращает bSuccess
```

<a id="sym-499882"></a>

## MeshCorrespondenceSearch::MeshCorrespondenceSearch

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/MeshCorrespondenceSearch.cpp, строка 30 · function

```
MeshCorrespondenceSearch::MeshCorrespondenceSearch()
```

AST · строки 30–32

```
31 Инициализирует — : m(new Private)
32 Пустое тело функции.
```

<a id="sym-499883"></a>

## MeshCorrespondenceSearch::~MeshCorrespondenceSearch

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/MeshCorrespondenceSearch.cpp, строка 34 · prototype

```
MeshCorrespondenceSearch::~MeshCorrespondenceSearch()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-499884"></a>

## MeshCorrespondenceSearch::MeshCorrespondenceSearch

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/MeshCorrespondenceSearch.cpp, строка 35 · prototype

```
MeshCorrespondenceSearch::MeshCorrespondenceSearch(MeshCorrespondenceSearch && o)
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-499885"></a>

## MeshCorrespondenceSearch::operator =

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/MeshCorrespondenceSearch.cpp, строка 36 · prototype

```
MeshCorrespondenceSearch<T> & MeshCorrespondenceSearch::operator =(MeshCorrespondenceSearch && o)
```

Явное объявление · строки 36–36

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-499886"></a>

## MeshCorrespondenceSearch::Init

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/MeshCorrespondenceSearch.cpp, строка 39 · function

```
void MeshCorrespondenceSearch::Init(const Mesh<T> & mesh)
```

AST · строки 39–71

```
41 Объявляет — std::unique_lock<std::mutex> lock(m->mutex);
43 Записывает в m->mesh значение mesh
44 Вызывает m->mesh.CalculateVertexNormals()
46 Вызывает m->targetWeights.resize(m->mesh.NumVertices())
47 Цикл — for (int i = 0; i < m->mesh.NumVertices(); i++)
49   Объявляет — const Eigen::Vector3<T>& normal = m->mesh.VertexNormals().col(i);
50   Записывает в m->targetWeights[i] значение (normal.squaredNorm() > T(0.05)) ? T(1) : T(0)
53 Объявляет — TaskFutures taskFutures;
54 Вызывает taskFutures.Add(m->taskThreadPool->AddTask([&](){ // set border vertices to zero const std::vector<int> borderVertices = m->mesh.CalculateBorderVertices(); for (int vID : borderVertices) { m->targetWeights[vID] = T(0); } }))
63 Вызывает taskFutures.Add(m->taskThreadPool->AddTask([&](){ // calculate kd tree m->kdTree = std::make_unique<KdTree<T>>(m->mesh.Vertices().transpose()); }))
68 Вызывает taskFutures.Wait()
70 Вызывает m->perVertexTriangles.clear()
```

<a id="sym-499887"></a>

## MeshCorrespondenceSearch::Init::__anonb2c29af10102

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/MeshCorrespondenceSearch.cpp, строка 54 · function

```
MeshCorrespondenceSearch::Init::__anonb2c29af10102()
```

Лямбда AST · строки 54–61

```
54 Захват лямбды — [&]
56 Объявляет — const std::vector<int> borderVertices = m->mesh.CalculateBorderVertices();
57 Перебор — for (int vID : borderVertices)
59   Записывает в m->targetWeights[vID] значение T(0)
```

<a id="sym-499888"></a>

## MeshCorrespondenceSearch::Init::__anonb2c29af10202

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/MeshCorrespondenceSearch.cpp, строка 63 · function

```
MeshCorrespondenceSearch::Init::__anonb2c29af10202()
```

Лямбда AST · строки 63–66

```
63 Захват лямбды — [&]
65 Записывает в m->kdTree значение std::make_unique<KdTree<T>>(m->mesh.Vertices().transpose())
```

<a id="sym-499889"></a>

## MeshCorrespondenceSearch::TargetWeights

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/MeshCorrespondenceSearch.cpp, строка 74 · function

```
const Eigen::Vector<T,-1> & MeshCorrespondenceSearch::TargetWeights() const
```

Границы Ctags · строки 74–78

```
76 Объявляет — std::unique_lock<std::mutex> lock(m->mutex);
77 Возвращает m->targetWeights
```

<a id="sym-499890"></a>

## MeshCorrespondenceSearch::SetTargetWeights

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/MeshCorrespondenceSearch.cpp, строка 81 · function

```
void MeshCorrespondenceSearch::SetTargetWeights(const Eigen::Vector<T,-1> & targetWeights)
```

AST · строки 81–89

```
83 Объявляет — std::unique_lock<std::mutex> lock(m->mutex);
84 Если (targetWeights.size() != m->targetWeights.size())
86   Вызывает CARBON_CRITICAL("size of weights vector does not match the number of target vertices")
88 Записывает в m->targetWeights значение targetWeights
```

<a id="sym-499891"></a>

## MeshCorrespondenceSearch::Search

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/MeshCorrespondenceSearch.cpp, строка 92 · function

```
void MeshCorrespondenceSearch::Search(const Mesh<T> & srcMesh,Result & result,const Eigen::VectorX<T> * weights,T normalIncompatibilityThreshold) const
```

AST · строки 92–100

```
94 Если (!srcMesh.HasVertexNormals())
96   Вызывает CARBON_CRITICAL("mesh correspondence search: src mesh is missing vertex normals")
99 Вызывает Search(srcMesh.Vertices(), srcMesh.VertexNormals(), result, weights, normalIncompatibilityThreshold)
```

<a id="sym-499892"></a>

## MeshCorrespondenceSearch::Search

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/MeshCorrespondenceSearch.cpp, строка 103 · function

```
void MeshCorrespondenceSearch::Search(const Eigen::Matrix<T,3,-1> & srcVertices,const Eigen::Matrix<T,3,-1> & srcNormals,Result & result,const Eigen::VectorX<T> * weights,T normalIncompatibilityThreshold) const
```

AST · строки 103–152

```
109 Объявляет — std::unique_lock<std::mutex> lock(m->mutex);
111 Если (srcVertices.cols() != srcNormals.cols())
113   Вызывает CARBON_CRITICAL("mesh correspondence search: sizes of vertices and normals do not match")
115 Если (!m->kdTree)
117   Вызывает CARBON_CRITICAL("search structure is not set up")
124 Объявляет — const int numQueries = int(srcVertices.cols());
125 Объявляет — Eigen::VectorXi indices(numQueries);
126 Вызывает m->taskThreadPool->AddTaskRangeAndWait(numQueries, [&](int start, int end){ m->kdTree->Search(srcVertices.data() + 3 * start, end - start, indices.data() + start); })
130 Объявляет — const T normalIncompatibilityMultiplier = T(1.0) / std::max<T>(T(1e-6), (T(1) - normalIncompatibilityThreshold));
132 Вызывает result.srcIndices.resize(indices.size())
133 Вызывает result.targetVertices.resize(3, indices.size())
134 Вызывает result.targetNormals.resize(3, indices.size())
135 Вызывает result.weights.resize(indices.size())
136 Цикл — for (int i = 0; i < int(indices.size()); i++)
138   Объявляет — const Eigen::Vector3<T>& targetNormal = m->mesh.VertexNormals().col(indices[i]);
139   Объявляет — const T normalCompatibilityWeight = std::max<T>(0, (srcNormals.col(i).dot(targetNormal) - normalIncompatibilityThreshold) * normalIncompatibilityMultiplier);
143   Записывает в result.srcIndices[i] значение i
144   Записывает в result.targetVertices.col(i) значение m->mesh.Vertices().col(indices[i])
145   Записывает в result.targetNormals.col(i) значение m->mesh.VertexNormals().col(indices[i])
146   Записывает в result.weights[i] значение normalCompatibilityWeight * normalCompatibilityWeight * m->targetWeights[indices[i]]
147   Если (weights)
149     Обновляет result.weights[i] операцией *= с (*weights)[i]
```

<a id="sym-499893"></a>

## MeshCorrespondenceSearch::Search::__anonb2c29af10302

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/MeshCorrespondenceSearch.cpp, строка 126 · function

```
MeshCorrespondenceSearch::Search::__anonb2c29af10302(int start, int end)
```

Лямбда AST · строки 126–128

```
126 Захват лямбды — [&]
127 Вызывает m->kdTree->Search(srcVertices.data() + 3 * start, end - start, indices.data() + start)
```

<a id="sym-499894"></a>

## MeshCorrespondenceSearch::Search

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/MeshCorrespondenceSearch.cpp, строка 155 · function

```
BarycentricCoordinates<T,3> MeshCorrespondenceSearch::Search(const Eigen::Vector3<T> & pt) const
```

AST · строки 155–197

```
157 Объявляет — std::unique_lock<std::mutex> lock(m->mutex);
159 Если (!m->kdTree)
161   Вызывает CARBON_CRITICAL("search structure is not set up")
164 Если (m->perVertexTriangles.empty())
166   Вызывает m->perVertexTriangles.resize(m->mesh.NumVertices())
167   Цикл — for (int i = 0; i < m->mesh.NumTriangles(); ++i)
169     Цикл — for (int k = 0; k < 3; ++k)
171       Объявляет — const int vID = m->mesh.Triangles()(k, i);
172       Вызывает m->perVertexTriangles[vID].push_back(i)
177 Объявляет — auto [vID, bestSquaredDistance] = m->kdTree->getClosestPoint(pt.transpose(), std::numeric_limits<T>::max());
180 Объявляет — BarycentricCoordinates<T, 3> bcOut = BarycentricCoordinates<T, 3>::SingleVertex(int(vID));
181 Перебор — for (int tID : m->perVertexTriangles[vID])
183   Объявляет — const Eigen::Vector3i triangle = m->mesh.Triangles().col(tID);
184   Объявляет — const Eigen::Vector3<T> v0 = m->mesh.Vertices().col(triangle[0]);
185   Объявляет — const Eigen::Vector3<T> v1 = m->mesh.Vertices().col(triangle[1]);
186   Объявляет — const Eigen::Vector3<T> v2 = m->mesh.Vertices().col(triangle[2]);
187   Объявляет — const Eigen::Vector3<T> bc = ClosestPtPointTriangle(pt, v0, v1, v2);
188   Объявляет — const Eigen::Vector3<T> pt_projected = bc[0] * v0 + bc[1] * v1 + bc[2] * v2;
189   Объявляет — const T squaredDistance = (pt - pt_projected).squaredNorm();
190   Если (squaredDistance < bestSquaredDistance)
192     Записывает в bcOut значение BarycentricCoordinates<T, 3>(triangle, bc)
193     Записывает в bestSquaredDistance значение squaredDistance
196 Возвращает bcOut
```

<a id="sym-499895"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/MeshImpl.cpp, строка 10 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 10–68

```
15 Объявляет — Eigen::Matrix<int, -1, 1> usage = Eigen::Matrix<int, -1, 1>::Zero(NumVertices());
17 Цикл — for (int i = 0; i < NumTriangles(); i++)
19   Цикл — for (int k = 0; k < 3; k++)
21     Если ((Triangles()(k, i) < 0) || (Triangles()(k, i) >= NumVertices()))
23       Возвращает false
25     Если (checkVertexUsage)
27       Операция — usage[Triangles()(k, i)]++
31 Цикл — for (int i = 0; i < NumQuads(); i++)
33   Цикл — for (int k = 0; k < 4; k++)
35     Если ((Quads()(k, i) < 0) || (Quads()(k, i) >= NumVertices()))
37       Возвращает false
39     Если (checkVertexUsage)
41       Операция — usage[Quads()(k, i)]++
46 Если (checkVertexUsage)
48   Цикл — for (int i = 0; i < int(usage.size()); i++)
50     Если (usage[i] == 0)
52       Возвращает false
58 Если ((m_texcoords.size() > 0) && (m_tex_tris.cols() != m_tris.cols()))
60   Возвращает false
62 Если ((m_texcoords.size() > 0) && (m_tex_quads.cols() != m_quads.cols()))
64   Возвращает false
67 Возвращает true
```

<a id="sym-499896"></a>

## Mesh::SetTopology

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/MeshImpl.cpp, строка 71 · function

```
void Mesh::SetTopology(const Eigen::VectorXi & polygons,const Eigen::VectorXi & vIDs)
```

AST · строки 71–120

```
73 Если ((m_tris.size() > 0) || m_quads.size() || (m_tex_tris.size() > 0) || (m_tex_quads.size() > 0))
75   Вызывает CARBON_CRITICAL("Setting mesh topology only supported for empty meshes")
77 Объявляет — int numTris = 0;
78 Объявляет — int numQuads = 0;
79 Цикл — for (int i = 0; i < int(polygons.size()); i++)
81   Если (polygons[i] == 3)
83     Операция — numTris++
85   Иначе
85     Если (polygons[i] == 4)
87       Операция — numQuads++
89     Иначе
91       Вызывает CARBON_CRITICAL("Mesh only supports triangles and quads.")
94 Объявляет — Eigen::Matrix<int, 3, -1> tris(3, numTris);
95 Объявляет — Eigen::Matrix<int, 4, -1> quads(4, numQuads);
96 Объявляет — int vtxIDcounter = 0;
97 Объявляет — int triIndex = 0;
98 Объявляет — int quadIndex = 0;
99 Цикл — for (int i = 0; i < int(polygons.size()); i++)
101   Если (polygons[i] == 3)
103     Цикл — for (int k = 0; k < 3; k++)
105       Записывает в tris(k, triIndex) значение vIDs[vtxIDcounter++]
107     Операция — triIndex++
109   Иначе
109     Если (polygons[i] == 4)
111       Цикл — for (int k = 0; k < 4; k++)
113         Записывает в quads(k, quadIndex) значение vIDs[vtxIDcounter++]
115       Операция — quadIndex++
118 Записывает в m_tris значение tris
119 Записывает в m_quads значение quads
```

<a id="sym-499897"></a>

## Mesh::Triangulate

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/MeshImpl.cpp, строка 123 · function

```
std::vector<std::pair<int,bool>> Mesh::Triangulate(TriangulationMethod triangulationMethod,TaskThreadPool * taskThreadPool)
```

AST · строки 123–287

```
125 Объявляет — const int newNumTriangles = NumQuads() * 2 + NumTriangles();
127 Объявляет — std::vector<std::pair<int, bool>> quadMapping(newNumTriangles);
128 Цикл — for (int i = 0; i < NumTriangles(); ++i)
130   Записывает в quadMapping[i] значение {i, false}
133 Если (NumQuads() == 0)
133   Возвращает quadMapping
135 Объявляет — Eigen::Matrix<int, 3, -1> newTriangles(3, newNumTriangles);
136 Записывает в newTriangles.leftCols(NumTriangles()) значение m_tris
138 Объявляет — Eigen::Matrix<int, 3, -1> newTexTriangles;
139 Если (NumTexQuads() > 0)
141   Объявляет — const int newNumTexTriangles = NumQuads() * 2 + NumTexTriangles();
142   Вызывает newTexTriangles.resize(3, newNumTexTriangles)
143   Записывает в newTexTriangles.leftCols(NumTexTriangles()) значение m_tex_tris
146 Если (triangulationMethod == TriangulationMethod::Simple)
148   Объявляет — int offset = NumTriangles();
149   Цикл — for (int k = 0; k < NumQuads(); ++k)
151     Цикл — for (int j = 2; j < 4; ++j)
153       Записывает в newTriangles(0, offset) значение Quads()(0, k)
154       Записывает в newTriangles(1, offset) значение Quads()(j - 1, k)
155       Записывает в newTriangles(2, offset) значение Quads()(j, k)
156       Если (NumTexQuads() > 0)
158         Записывает в newTexTriangles(0, offset) значение TexQuads()(0, k)
159         Записывает в newTexTriangles(1, offset) значение TexQuads()(j - 1, k)
160         Записывает в newTexTriangles(2, offset) значение TexQuads()(j, k)
162       Записывает в quadMapping[offset] значение {k, true}
163       Операция — offset++
167 Иначе
169   Объявляет — auto process = [&](int start, int end) { for (int i = start; i < end; i++) { const int tIdx1 = NumTriangles() + 2 * i + 0; const int tIdx2 = NumTriangles() + 2 * i + 1; quadMapping[tIdx1] = {i, true}; quadMapping[tIdx2] = {i, true}; // options: // 1) 2) // v4 --- v3 v4 --- v3 // | / | | \ | // | / | or | \ | // v1 --- v2 v1 --- v2 // const Eigen::Vector3<T> v1 = m_vertices.col(m_quads(0, i)); const Eigen::Vector3<T> v2 = m_vertices.col(m_quads(1, i)); const Eigen::Vector3<T> v3 = m_vertices.col(m_quads(2, i)); const Eigen::Vector3<T> v4 = m_vertices.col(m_quads(3, i)); const Eigen::Vector3<T> n1_option1 = (v2 - v1).cross(v3 - v1); const Eigen::Vector3<T> n2_option1 = (v3 - v1).cross(v4 - v1); const bool option1_flip = n1_option1.dot(n2_option1) < 0; const Eigen::Vector3<T> n1_option2 = (v2 - v1).cross(v4 - v1); const Eigen::Vector3<T> n2_option2 = (v3 - v2).cross(v4 - v2); const bool option2_flip = n1_option2.dot(n2_option2) < 0; bool useOption1 = true; if (option1_flip == option2_flip) { // use better triangle quality if none flips or both const T triangleQuality1_option1 = TriangleQuality<T>(v1, v2, v3); const T triangleQuality2_option1 = TriangleQuality<T>(v1, v3, v4); const T triangleQuality1_option2 = TriangleQuality<T>(v1, v2, v4); const T triangleQuality2_option2 = TriangleQuality<T>(v2, v3, v4); if (std::max(triangleQuality1_option1, triangleQuality2_option1) > std::max(triangleQuality1_option2, triangleQuality2_option2)) { // option 2 has better quality as the maximum quality value (the higher the worse) useOption1 = false; } else { // use option 1 } } else if (option1_flip) { // use option 2 useOption1 = false; } else { // use option 1 as option2 is flipping } if (useOption1) { newTriangles(0, tIdx1) = m_quads(0, i); newTriangles(1, tIdx1) = m_quads(1, i); newTriangles(2, tIdx1) = m_quads(2, i); newTriangles(0, tIdx2) = m_quads(0, i); newTriangles(1, tIdx2) = m_quads(2, i); newTriangles(2, tIdx2) = m_quads(3, i); if (NumTexQuads() > 0) { newTexTriangles(0, tIdx1) = m_tex_quads(0, i); newTexTriangles(1, tIdx1) = m_tex_quads(1, i); newTexTriangles(2, tIdx1) = m_tex_quads(2, i); newTexTriangles(0, tIdx2) = m_tex_quads(0, i); newTexTriangles(1, tIdx2) = m_tex_quads(2, i); newTexTriangles(2, tIdx2) = m_tex_quads(3, i); } } else { newTriangles(0, tIdx1) = m_quads(0, i); newTriangles(1, tIdx1) = m_quads(1, i); newTriangles(2, tIdx1) = m_quads(3, i); newTriangles(0, tIdx2) = m_quads(1, i); newTriangles(1, tIdx2) = m_quads(2, i); newTriangles(2, tIdx2) = m_quads(3, i); if (NumTexQuads() > 0) { newTexTriangles(0, tIdx1) = m_tex_quads(0, i); newTexTriangles(1, tIdx1) = m_tex_quads(1, i); newTexTriangles(2, tIdx1) = m_tex_quads(3, i); newTexTriangles(0, tIdx2) = m_tex_quads(1, i); newTexTriangles(1, tIdx2) = m_tex_quads(2, i); newTexTriangles(2, tIdx2) = m_tex_quads(3, i); } } } };
266   Если (taskThreadPool)
268     Вызывает taskThreadPool->AddTaskRangeAndWait(NumQuads(), process)
270   Иначе
272     Вызывает process(0, NumQuads())
276 Записывает в m_tris значение newTriangles
277 Объявляет — Eigen::Matrix<int, 4, -1> newQuads(4, 0);
278 Вызывает m_quads.swap(newQuads)
280 Если (HasTexcoords())
282   Записывает в m_tex_tris значение newTexTriangles
283   Вызывает m_tex_quads.swap(newQuads)
286 Возвращает quadMapping
```

<a id="sym-499898"></a>

## Mesh::Triangulate::__anonae0a29f30102

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/MeshImpl.cpp, строка 169 · function

```
Mesh::Triangulate::__anonae0a29f30102(int start, int end)
```

Лямбда AST · строки 169–264

```
169 Захват лямбды — [&]
170 Цикл — for (int i = start; i < end; i++)
172   Объявляет — const int tIdx1 = NumTriangles() + 2 * i + 0;
173   Объявляет — const int tIdx2 = NumTriangles() + 2 * i + 1;
174   Записывает в quadMapping[tIdx1] значение {i, true}
175   Записывает в quadMapping[tIdx2] значение {i, true}
184   Объявляет — const Eigen::Vector3<T> v1 = m_vertices.col(m_quads(0, i));
185   Объявляет — const Eigen::Vector3<T> v2 = m_vertices.col(m_quads(1, i));
186   Объявляет — const Eigen::Vector3<T> v3 = m_vertices.col(m_quads(2, i));
187   Объявляет — const Eigen::Vector3<T> v4 = m_vertices.col(m_quads(3, i));
189   Объявляет — const Eigen::Vector3<T> n1_option1 = (v2 - v1).cross(v3 - v1);
190   Объявляет — const Eigen::Vector3<T> n2_option1 = (v3 - v1).cross(v4 - v1);
191   Объявляет — const bool option1_flip = n1_option1.dot(n2_option1) < 0;
193   Объявляет — const Eigen::Vector3<T> n1_option2 = (v2 - v1).cross(v4 - v1);
194   Объявляет — const Eigen::Vector3<T> n2_option2 = (v3 - v2).cross(v4 - v2);
195   Объявляет — const bool option2_flip = n1_option2.dot(n2_option2) < 0;
197   Объявляет — bool useOption1 = true;
198   Если (option1_flip == option2_flip)
201     Объявляет — const T triangleQuality1_option1 = TriangleQuality<T>(v1, v2, v3);
202     Объявляет — const T triangleQuality2_option1 = TriangleQuality<T>(v1, v3, v4);
203     Объявляет — const T triangleQuality1_option2 = TriangleQuality<T>(v1, v2, v4);
204     Объявляет — const T triangleQuality2_option2 = TriangleQuality<T>(v2, v3, v4);
206     Если (std::max(triangleQuality1_option1, triangleQuality2_option1) > std::max(triangleQuality1_option2, triangleQuality2_option2))
210       Записывает в useOption1 значение false
212     Иначе
217   Иначе
217     Если (option1_flip)
220       Записывает в useOption1 значение false
222     Иначе
227   Если (useOption1)
229     Записывает в newTriangles(0, tIdx1) значение m_quads(0, i)
230     Записывает в newTriangles(1, tIdx1) значение m_quads(1, i)
231     Записывает в newTriangles(2, tIdx1) значение m_quads(2, i)
232     Записывает в newTriangles(0, tIdx2) значение m_quads(0, i)
233     Записывает в newTriangles(1, tIdx2) значение m_quads(2, i)
234     Записывает в newTriangles(2, tIdx2) значение m_quads(3, i)
235     Если (NumTexQuads() > 0)
237       Записывает в newTexTriangles(0, tIdx1) значение m_tex_quads(0, i)
238       Записывает в newTexTriangles(1, tIdx1) значение m_tex_quads(1, i)
239       Записывает в newTexTriangles(2, tIdx1) значение m_tex_quads(2, i)
240       Записывает в newTexTriangles(0, tIdx2) значение m_tex_quads(0, i)
241       Записывает в newTexTriangles(1, tIdx2) значение m_tex_quads(2, i)
242       Записывает в newTexTriangles(2, tIdx2) значение m_tex_quads(3, i)
245   Иначе
247     Записывает в newTriangles(0, tIdx1) значение m_quads(0, i)
248     Записывает в newTriangles(1, tIdx1) значение m_quads(1, i)
249     Записывает в newTriangles(2, tIdx1) значение m_quads(3, i)
250     Записывает в newTriangles(0, tIdx2) значение m_quads(1, i)
251     Записывает в newTriangles(1, tIdx2) значение m_quads(2, i)
252     Записывает в newTriangles(2, tIdx2) значение m_quads(3, i)
253     Если (NumTexQuads() > 0)
255       Записывает в newTexTriangles(0, tIdx1) значение m_tex_quads(0, i)
256       Записывает в newTexTriangles(1, tIdx1) значение m_tex_quads(1, i)
257       Записывает в newTexTriangles(2, tIdx1) значение m_tex_quads(3, i)
258       Записывает в newTexTriangles(0, tIdx2) значение m_tex_quads(1, i)
259       Записывает в newTexTriangles(1, tIdx2) значение m_tex_quads(2, i)
260       Записывает в newTexTriangles(2, tIdx2) значение m_tex_quads(3, i)
```

<a id="sym-499899"></a>

## Mesh::TriangleAreas

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/MeshImpl.cpp, строка 290 · function

```
Eigen::Vector<T,-1> Mesh::TriangleAreas() const
```

AST · строки 290–312

```
292 Если (NumQuads() > 0)
294   Вызывает CARBON_CRITICAL("triangle area can only be calculated for pure triangle meshes")
297 Объявляет — Eigen::Vector<T, -1> triangleAreas = Eigen::Vector<T, -1>::Zero(NumTriangles());
298 Цикл — for (int i = 0; i < NumTriangles(); i++)
300   Объявляет — const int vID0 = m_tris(0, i);
301   Объявляет — const int vID1 = m_tris(1, i);
302   Объявляет — const int vID2 = m_tris(2, i);
303   Объявляет — const Eigen::Vector3<T> v0 = m_vertices.col(vID0);
304   Объявляет — const Eigen::Vector3<T> v1 = m_vertices.col(vID1);
305   Объявляет — const Eigen::Vector3<T> v2 = m_vertices.col(vID2);
306   Объявляет — const Eigen::Vector3<T> e01 = v1 - v0;
307   Объявляет — const Eigen::Vector3<T> e12 = v2 - v1;
308   Записывает в triangleAreas[i] значение e01.cross(e12).norm() * T(0.5)
311 Возвращает triangleAreas
```

<a id="sym-499900"></a>

## Mesh::VertexAreas

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/MeshImpl.cpp, строка 315 · function

```
Eigen::Vector<T,-1> Mesh::VertexAreas() const
```

AST · строки 315–373

```
317 Если (NumQuads() > 0)
319   Вызывает CARBON_CRITICAL("vertex area can only be calculated for pure triangle meshes")
322 Объявляет — Eigen::Vector<T, -1> vertexAreas = Eigen::Vector<T, -1>::Zero(NumVertices());
323 Цикл — for (int i = 0; i < NumTriangles(); i++)
325   Объявляет — const int vID0 = m_tris(0, i);
326   Объявляет — const int vID1 = m_tris(1, i);
327   Объявляет — const int vID2 = m_tris(2, i);
328   Объявляет — const Eigen::Vector3<T> v0 = m_vertices.col(vID0);
329   Объявляет — const Eigen::Vector3<T> v1 = m_vertices.col(vID1);
330   Объявляет — const Eigen::Vector3<T> v2 = m_vertices.col(vID2);
331   Объявляет — const Eigen::Vector3<T> e01 = v1 - v0;
332   Объявляет — const Eigen::Vector3<T> e12 = v2 - v1;
333   Объявляет — const Eigen::Vector3<T> e20 = v0 - v2;
334   Объявляет — const T cot0 = cotangent<T>(e01, -e20);
335   Объявляет — const T cot1 = cotangent<T>(e12, -e01);
336   Объявляет — const T cot2 = cotangent<T>(e20, -e12);
337   Если ((cot0 <= 0) || (cot1 <= 0) || (cot2 <= 0))
339     Объявляет — const T triangleArea = e01.cross(e12).norm() * T(0.5);
341     Если (cot0 <= 0)
343       Обновляет vertexAreas[vID0] операцией += с triangleArea / T(2)
344       Обновляет vertexAreas[vID1] операцией += с triangleArea / T(4)
345       Обновляет vertexAreas[vID2] операцией += с triangleArea / T(4)
347     Иначе
347       Если (cot1 <= 0)
349         Обновляет vertexAreas[vID0] операцией += с triangleArea / T(4)
350         Обновляет vertexAreas[vID1] операцией += с triangleArea / T(2)
351         Обновляет vertexAreas[vID2] операцией += с triangleArea / T(4)
353       Иначе
353         Если (cot2 <= 0)
355           Обновляет vertexAreas[vID0] операцией += с triangleArea / T(4)
356           Обновляет vertexAreas[vID1] операцией += с triangleArea / T(4)
357           Обновляет vertexAreas[vID2] операцией += с triangleArea / T(2)
360   Иначе
363     Обновляет vertexAreas[vID0] операцией += с T(0.125) * cot1 * e20.squaredNorm()
364     Обновляет vertexAreas[vID0] операцией += с T(0.125) * cot2 * e01.squaredNorm()
365     Обновляет vertexAreas[vID1] операцией += с T(0.125) * cot0 * e12.squaredNorm()
366     Обновляет vertexAreas[vID1] операцией += с T(0.125) * cot2 * e01.squaredNorm()
367     Обновляет vertexAreas[vID2] операцией += с T(0.125) * cot0 * e12.squaredNorm()
368     Обновляет vertexAreas[vID2] операцией += с T(0.125) * cot1 * e20.squaredNorm()
372 Возвращает vertexAreas
```

<a id="sym-499901"></a>

## Mesh::VertexMeanCurvatureNormals

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/MeshImpl.cpp, строка 376 · function

```
Eigen::Matrix<T,3,-1> Mesh::VertexMeanCurvatureNormals() const
```

AST · строки 376–423

```
378 Если (NumQuads() > 0)
380   Вызывает CARBON_CRITICAL("mean cuverature normals can only be calculated for pure triangle meshes")
383 Объявляет — Eigen::Matrix<T, 3, -1> meanCurvatureNormals = Eigen::Matrix<T, 3, -1>::Zero(3, NumVertices());
384 Цикл — for (int i = 0; i < NumTriangles(); i++)
386   Объявляет — const int vID0 = m_tris(0, i);
387   Объявляет — const int vID1 = m_tris(1, i);
388   Объявляет — const int vID2 = m_tris(2, i);
389   Объявляет — const Eigen::Vector3<T> v0 = m_vertices.col(vID0);
390   Объявляет — const Eigen::Vector3<T> v1 = m_vertices.col(vID1);
391   Объявляет — const Eigen::Vector3<T> v2 = m_vertices.col(vID2);
392   Объявляет — const Eigen::Vector3<T> e01 = v1 - v0;
393   Объявляет — const Eigen::Vector3<T> e12 = v2 - v1;
394   Объявляет — const Eigen::Vector3<T> e20 = v0 - v2;
395   Объявляет — const T cot0 = cotangent<T>(e01, -e20);
396   Объявляет — const T cot1 = cotangent<T>(e12, -e01);
397   Объявляет — const T cot2 = cotangent<T>(e20, -e12);
399   Обновляет meanCurvatureNormals.col(vID0) операцией += с cot1 * e20
400   Обновляет meanCurvatureNormals.col(vID0) операцией += с -cot2 * e01
402   Обновляет meanCurvatureNormals.col(vID1) операцией += с -cot0 * e12
403   Обновляет meanCurvatureNormals.col(vID1) операцией += с cot2 * e01
405   Обновляет meanCurvatureNormals.col(vID2) операцией += с cot0 * e12
406   Обновляет meanCurvatureNormals.col(vID2) операцией += с -cot1 * e20
409 Объявляет — Eigen::Vector<T, -1> vertexAreas = VertexAreas();
410 Цикл — for (int i = 0; i < int(meanCurvatureNormals.cols()); i++)
412   Если (vertexAreas[i] > 0)
414     Обновляет meanCurvatureNormals.col(i) операцией /= с (T(2) * vertexAreas[i])
416   Иначе
418     Вызывает meanCurvatureNormals.col(i).setZero()
422 Возвращает meanCurvatureNormals
```

<a id="sym-499902"></a>

## Mesh::CalculateTriangleNormals

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/MeshImpl.cpp, строка 426 · function

```
Eigen::Matrix<T,3,-1> Mesh::CalculateTriangleNormals() const
```

AST · строки 426–446

```
428 Если (NumQuads() > 0)
430   Вызывает CARBON_CRITICAL("triangle normals can only be calculated for pure triangle meshes")
433 Объявляет — Eigen::Matrix<T, 3, -1> triangleNormals(3, NumTriangles());
434 Цикл — for (int i = 0; i < NumTriangles(); ++i)
436   Объявляет — const auto vID0 = m_tris(0, i);
437   Объявляет — const auto vID1 = m_tris(1, i);
438   Объявляет — const auto vID2 = m_tris(2, i);
439   Объявляет — const auto v0 = m_vertices.col(vID0);
440   Объявляет — const auto v1 = m_vertices.col(vID1);
441   Объявляет — const auto v2 = m_vertices.col(vID2);
442   Записывает в triangleNormals.col(i) значение (v1 - v0).cross(v2 - v0).stableNormalized()
445 Возвращает triangleNormals
```

<a id="sym-499903"></a>

## Mesh::CalculateVertexNormals

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/MeshImpl.cpp, строка 449 · function

```
const Eigen::Matrix<T,3,-1> & Mesh::CalculateVertexNormals(bool recompute,VertexNormalComputationType vertexNormalComputationType,bool stableNormalize,TaskThreadPool * taskThreadPool)
```

Границы Ctags · строки 449–462

```
454 Если ((m_normals.cols() == m_vertices.cols()) && !recompute)
456   Возвращает m_normals
458 Вызывает m_normals.resize(3, NumVertices())
460 Вызывает CalculateVertexNormalsRef(m_vertices, m_normals, vertexNormalComputationType, stableNormalize, taskThreadPool)
461 Возвращает m_normals
```

<a id="sym-499904"></a>

## EpsilonForNormalization

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/MeshImpl.cpp, строка 464 · prototype

```
T EpsilonForNormalization()
```

Реализация для этой записи пока не установлена.

<a id="sym-499905"></a>

## EpsilonForNormalization

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/MeshImpl.cpp, строка 465 · function

```
float EpsilonForNormalization()
```

AST · строки 465–465

```
465 Возвращает 1e-9f
```

<a id="sym-499906"></a>

## EpsilonForNormalization

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/MeshImpl.cpp, строка 466 · function

```
double EpsilonForNormalization()
```

AST · строки 466–466

```
466 Возвращает 1e-12
```

<a id="sym-499907"></a>

## Mesh::CalculateVertexNormalsRef

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/MeshImpl.cpp, строка 469 · function

```
void Mesh::CalculateVertexNormalsRef(Eigen::Ref<const Eigen::Matrix<T,3,-1>> vertices,Eigen::Ref<Eigen::Matrix<T,3,-1>> normals,VertexNormalComputationType vertexNormalComputationType,bool stableNormalize,TaskThreadPool * taskThreadPool) const
```

AST · строки 469–675

```
475 Если (NumQuads() > 0)
477   Вызывает CARBON_CRITICAL("vertex normals can only be calculated for pure triangle meshes")
479 Если (vertices.cols() != m_vertices.cols())
481   Вызывает CARBON_CRITICAL("incorrect number of vertices")
483 Если (normals.cols() != m_vertices.cols())
485   Вызывает CARBON_CRITICAL("incorrect number of normals: {} vs {}", normals.cols(), m_vertices.cols())
488 Вызывает normals.setZero()
490 Выбор ветви — switch (vertexNormalComputationType)
492   Ветка VertexNormalComputationType::VoronoiAreaWeighted
494     Объявляет — const int numTriangles = NumTriangles();
495     Объявляет — std::vector<Eigen::Vector3<T>> n0(numTriangles);
496     Объявляет — std::vector<Eigen::Vector3<T>> n1(numTriangles);
497     Объявляет — std::vector<Eigen::Vector3<T>> n2(numTriangles);
500     Объявляет — auto process = [&](const int start, const int end) { for (int i = start; i < end; i++) { const int vID0 = m_tris(0, i); const int vID1 = m_tris(1, i); const int vID2 = m_tris(2, i); const Eigen::Vector3<T> v0 = vertices.col(vID0); const Eigen::Vector3<T> v1 = vertices.col(vID1); const Eigen::Vector3<T> v2 = vertices.col(vID2); const Eigen::Vector3<T> e01 = v1 - v0; const Eigen::Vector3<T> e12 = v2 - v1; const Eigen::Vector3<T> e20 = v0 - v2; const Eigen::Vector3<T> unnormalizedNormal = e01.cross(-e20); const T n_sqr = unnormalizedNormal.squaredNorm(); if (n_sqr > T(10) * std::numeric_limits<T>::min()) { // const T doubleTriangleArea = std::sqrt(n_sqr); // const Eigen::Vector3<T> normalizedNormal = normal / doubleTriangleArea; const T doubleTriangleAreaSquared = n_sqr; const T l0sq = e12.squaredNorm(); const T l1sq = e20.squaredNorm(); const T l2sq = e01.squaredNorm(); // numerically stable cotangent calculation using side length a, b, and c: // cot(alpha) = cos(alpha)/sin(alpha) // Area = 0.5 * b * c * sin(alpha) => sin(alpha) = 2 * Area / (b * c) // Law of cosines: cos(alpha) = (a^2 - b^2 - c^2) / (- 2 * b * c) // cot(alpha) = cos(alpha)/sin(alpha) = (a^2 - b^2 - c^2) * (b * c) / (2 * Area * (- 2 * b * c)) // = - (a^2 - b^2 - c^2) / (4 * Area) // = (b^2 + c^2 - a^2) / (4 * Area) // we do not divide by doubleTriangleArea as further below we delete again by doubleTriangleArea, and in // this case we can divide by the squared value and we do not need to calculate the sqrt const T cot0 = (l1sq + l2sq - l0sq) / (T(2)); // * doubleTriangleArea); const T cot1 = (l0sq + l2sq - l1sq) / (T(2)); // * doubleTriangleArea); const T cot2 = (l0sq + l1sq - l2sq) / (T(2)); // * doubleTriangleArea); T vertexArea0 = 0.0; T vertexArea1 = 0.0; T vertexArea2 = 0.0; if ((cot0 <= 0) || (cot1 <= 0) || (cot2 <= 0)) { // obtuse if (cot0 <= 0) { vertexArea0 = T(1) / T(4); vertexArea1 = T(1) / T(8); vertexArea2 = T(1) / T(8); } else if (cot1 <= 0) { vertexArea0 = T(1) / T(8); vertexArea1 = T(1) / T(4); vertexArea2 = T(1) / T(8); } else if (cot2 <= 0) { vertexArea0 = T(1) / T(8); vertexArea1 = T(1) / T(8); vertexArea2 = T(1) / T(4); } n0[i] = vertexArea0 * unnormalizedNormal; // note that the normal is already scaled by the area of the face n1[i] = vertexArea1 * unnormalizedNormal; n2[i] = vertexArea2 * unnormalizedNormal; } else { // non-obtuse vertexArea0 += T(0.125) * cot1 * e20.squaredNorm(); vertexArea0 += T(0.125) * cot2 * e01.squaredNorm(); vertexArea1 += T(0.125) * cot0 * e12.squaredNorm(); vertexArea1 += T(0.125) * cot2 * e01.squaredNorm(); vertexArea2 += T(0.125) * cot0 * e12.squaredNorm(); vertexArea2 += T(0.125) * cot1 * e20.squaredNorm(); n0[i] = vertexArea0 * unnormalizedNormal / doubleTriangleAreaSquared; n1[i] = vertexArea1 * unnormalizedNormal / doubleTriangleAreaSquared; n2[i] = vertexArea2 * unnormalizedNormal / doubleTriangleAreaSquared; } } } };
589     Если (taskThreadPool)
591       Вызывает taskThreadPool->AddTaskRangeAndWait(NumTriangles(), process, 8)
593     Иначе
595       Вызывает process(0, NumTriangles())
598     Цикл — for (int i = 0; i < numTriangles; ++i)
600       Объявляет — const int vID0 = m_tris(0, i);
601       Объявляет — const int vID1 = m_tris(1, i);
602       Объявляет — const int vID2 = m_tris(2, i);
604       Обновляет normals.col(vID0) операцией += с n0[i]
605       Обновляет normals.col(vID1) операцией += с n1[i]
606       Обновляет normals.col(vID2) операцией += с n2[i]
608     Выходит из ближайшего цикла или switch — break;
609   Ветка VertexNormalComputationType::AreaWeighted
611     Цикл — for (int i = 0; i < NumTriangles(); i++)
613       Объявляет — const auto vID0 = m_tris(0, i);
614       Объявляет — const auto vID1 = m_tris(1, i);
615       Объявляет — const auto vID2 = m_tris(2, i);
617       Объявляет — const auto v0 = vertices.col(vID0);
618       Объявляет — const auto v1 = vertices.col(vID1);
619       Объявляет — const auto v2 = vertices.col(vID2);
621       Объявляет — const Eigen::Vector3<T> fn = (v1 - v0).cross(v2 - v0);
623       Обновляет normals.col(vID0) операцией += с fn
624       Обновляет normals.col(vID1) операцией += с fn
625       Обновляет normals.col(vID2) операцией += с fn
627     Выходит из ближайшего цикла или switch — break;
628   Ветка VertexNormalComputationType::AngleWeighted
630     Цикл — for (int i = 0; i < NumTriangles(); i++)
632       Объявляет — const auto vID0 = m_tris(0, i);
633       Объявляет — const auto vID1 = m_tris(1, i);
634       Объявляет — const auto vID2 = m_tris(2, i);
636       Объявляет — const auto v0 = vertices.col(vID0);
637       Объявляет — const auto v1 = vertices.col(vID1);
638       Объявляет — const auto v2 = vertices.col(vID2);
640       Объявляет — const Eigen::Vector3<T> fn = (v1 - v0).cross(v2 - v0).normalized();
641       Цикл — for (int k = 0; k < 3; ++k)
643         Объявляет — const auto vID = m_tris(k, i);
644         Объявляет — const Eigen::Vector3<T> v = vertices.col(m_tris(k, i));
645         Объявляет — const Eigen::Vector3<T> vNext = vertices.col(m_tris(k < 2 ? k + 1 : 0, i));
646         Объявляет — const Eigen::Vector3<T> vPrev = vertices.col(m_tris(k > 0 ? k - 1 : 2, i));
647         Объявляет — const Eigen::Vector3<T> edge0 = (vNext - v).normalized();
648         Объявляет — const Eigen::Vector3<T> edge1 = (vPrev - v).normalized();
649         Объявляет — const T fCos = edge0.dot(edge1);
650         Объявляет — const T fAngle = std::acos(std::clamp<T>(fCos, T(-1), T(1)));
651         Обновляет normals.col(vID) операцией += с fAngle * fn
654     Выходит из ближайшего цикла или switch — break;
657 Если (stableNormalize)
659   Цикл — for (auto k = 0; k < normals.cols(); ++k)
661     Вызывает normals.col(k).stableNormalize()
664 Иначе
666   Цикл — for (auto k = 0; k < normals.cols(); ++k)
668     Объявляет — const T z = normals.col(k).norm();
669     Если (z > EpsilonForNormalization<T>())
671       Обновляет normals.col(k) операцией /= с z
```

<a id="sym-499908"></a>

## Mesh::CalculateVertexNormalsRef::__anonae0a29f30202

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/MeshImpl.cpp, строка 500 · function

```
Mesh::CalculateVertexNormalsRef::__anonae0a29f30202(const int start, const int end)
```

Лямбда AST · строки 500–587

```
500 Захват лямбды — [&]
501 Цикл — for (int i = start; i < end; i++)
503   Объявляет — const int vID0 = m_tris(0, i);
504   Объявляет — const int vID1 = m_tris(1, i);
505   Объявляет — const int vID2 = m_tris(2, i);
507   Объявляет — const Eigen::Vector3<T> v0 = vertices.col(vID0);
508   Объявляет — const Eigen::Vector3<T> v1 = vertices.col(vID1);
509   Объявляет — const Eigen::Vector3<T> v2 = vertices.col(vID2);
511   Объявляет — const Eigen::Vector3<T> e01 = v1 - v0;
512   Объявляет — const Eigen::Vector3<T> e12 = v2 - v1;
513   Объявляет — const Eigen::Vector3<T> e20 = v0 - v2;
515   Объявляет — const Eigen::Vector3<T> unnormalizedNormal = e01.cross(-e20);
516   Объявляет — const T n_sqr = unnormalizedNormal.squaredNorm();
518   Если (n_sqr > T(10) * std::numeric_limits<T>::min())
522     Объявляет — const T doubleTriangleAreaSquared = n_sqr;
524     Объявляет — const T l0sq = e12.squaredNorm();
525     Объявляет — const T l1sq = e20.squaredNorm();
526     Объявляет — const T l2sq = e01.squaredNorm();
538     Объявляет — const T cot0 = (l1sq + l2sq - l0sq) / (T(2));
539     Объявляет — const T cot1 = (l0sq + l2sq - l1sq) / (T(2));
540     Объявляет — const T cot2 = (l0sq + l1sq - l2sq) / (T(2));
542     Объявляет — T vertexArea0 = 0.0;
543     Объявляет — T vertexArea1 = 0.0;
544     Объявляет — T vertexArea2 = 0.0;
546     Если ((cot0 <= 0) || (cot1 <= 0) || (cot2 <= 0))
549       Если (cot0 <= 0)
551         Записывает в vertexArea0 значение T(1) / T(4)
552         Записывает в vertexArea1 значение T(1) / T(8)
553         Записывает в vertexArea2 значение T(1) / T(8)
555       Иначе
555         Если (cot1 <= 0)
557           Записывает в vertexArea0 значение T(1) / T(8)
558           Записывает в vertexArea1 значение T(1) / T(4)
559           Записывает в vertexArea2 значение T(1) / T(8)
561         Иначе
561           Если (cot2 <= 0)
563             Записывает в vertexArea0 значение T(1) / T(8)
564             Записывает в vertexArea1 значение T(1) / T(8)
565             Записывает в vertexArea2 значение T(1) / T(4)
567       Записывает в n0[i] значение vertexArea0 * unnormalizedNormal
568       Записывает в n1[i] значение vertexArea1 * unnormalizedNormal
569       Записывает в n2[i] значение vertexArea2 * unnormalizedNormal
571     Иначе
574       Обновляет vertexArea0 операцией += с T(0.125) * cot1 * e20.squaredNorm()
575       Обновляет vertexArea0 операцией += с T(0.125) * cot2 * e01.squaredNorm()
576       Обновляет vertexArea1 операцией += с T(0.125) * cot0 * e12.squaredNorm()
577       Обновляет vertexArea1 операцией += с T(0.125) * cot2 * e01.squaredNorm()
578       Обновляет vertexArea2 операцией += с T(0.125) * cot0 * e12.squaredNorm()
579       Обновляет vertexArea2 операцией += с T(0.125) * cot1 * e20.squaredNorm()
581       Записывает в n0[i] значение vertexArea0 * unnormalizedNormal / doubleTriangleAreaSquared
582       Записывает в n1[i] значение vertexArea1 * unnormalizedNormal / doubleTriangleAreaSquared
583       Записывает в n2[i] значение vertexArea2 * unnormalizedNormal / doubleTriangleAreaSquared
```

<a id="sym-499909"></a>

## Mesh::CalculateVertexNormals

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/MeshImpl.cpp, строка 678 · function

```
void Mesh::CalculateVertexNormals(const Eigen::Matrix<T,3,-1> & vertices,Eigen::Matrix<T,3,-1> & normals,VertexNormalComputationType vertexNormalComputationType,bool stableNormalize,TaskThreadPool * taskThreadPool) const
```

AST · строки 678–696

```
684 Если (NumQuads() > 0)
686   Вызывает CARBON_CRITICAL("vertex normals can only be calculated for pure triangle meshes")
689 Если (vertices.cols() != m_vertices.cols())
691   Вызывает CARBON_CRITICAL("incorrect number of vertices")
694 Вызывает normals.resize(3, NumVertices())
695 Вызывает CalculateVertexNormalsRef(vertices, normals, vertexNormalComputationType, stableNormalize, taskThreadPool)
```

<a id="sym-499910"></a>

## EdgeCounting::EdgeCounting

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/MeshImpl.cpp, строка 704 · prototype

```
EdgeCounting::EdgeCounting(const int numVertices,const Eigen::Matrix<int,3,Eigen::Dynamic> & tris,const Eigen::Matrix<int,4,Eigen::Dynamic> & quads)
```

[Разбор связанной реализации](symbols-0500.md#sym-499914)

<a id="sym-499911"></a>

## EdgeCounting::ProcessEdges

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/MeshImpl.cpp, строка 711 · prototype

```
void EdgeCounting::ProcessEdges(const F & edgeCall) const
```

[Разбор связанной реализации](symbols-0500.md#sym-499916)

Комментарий исходника

```
Calls @p edgeCall for each edge with signature void(int ID0, int vID1, int count).
Note that using a template parameter is more efficient than using std::function.
```

<a id="sym-499912"></a>

## EdgeCounting::NumEdges

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/MeshImpl.cpp, строка 713 · function

```
int EdgeCounting::NumEdges() const
```

AST · строки 713–713

```
713 Возвращает m_numEdges
```

<a id="sym-499913"></a>

## EdgeCounting::AddEdge

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/MeshImpl.cpp, строка 716 · prototype

```
void EdgeCounting::AddEdge(int vID0,int vID1)
```

[Разбор связанной реализации](symbols-0500.md#sym-499915)

<a id="sym-499914"></a>

## EdgeCounting::EdgeCounting

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/MeshImpl.cpp, строка 727 · function

```
EdgeCounting::EdgeCounting(const int numVertices,const Eigen::Matrix<int,3,Eigen::Dynamic> & tris,const Eigen::Matrix<int,4,Eigen::Dynamic> & quads)
```

AST · строки 727–764

```
728 Инициализирует — : m_numVertices(numVertices)
731 Объявляет — const int maxNumEdges = int(tris.cols()) * 3 + int(quads.cols()) * 4;
734 Записывает в m_numEdgesPerVertex значение std::max<int>(1, maxNumEdges / std::max<int>(numVertices, 1))
739 Записывает в m_lineSize значение (m_numEdgesPerVertex * 2 + 1)
740 Записывает в m_edgeCountingArray значение std::vector<int>(static_cast<int>(numVertices * 1.5) * m_lineSize, -1)
741 Записывает в m_nextFreeLine значение numVertices
742 Записывает в m_numEdges значение 0
744 Цикл — for (int i = 0; i < int(tris.cols()); ++i)
746   Объявляет — const int vID0 = tris.coeff(0, i);
747   Объявляет — const int vID1 = tris.coeff(1, i);
748   Объявляет — const int vID2 = tris.coeff(2, i);
749   Вызывает AddEdge(vID0, vID1)
750   Вызывает AddEdge(vID1, vID2)
751   Вызывает AddEdge(vID2, vID0)
753 Цикл — for (int i = 0; i < int(quads.cols()); ++i)
755   Объявляет — const int vID0 = quads.coeff(0, i);
756   Объявляет — const int vID1 = quads.coeff(1, i);
757   Объявляет — const int vID2 = quads.coeff(2, i);
758   Объявляет — const int vID3 = quads.coeff(3, i);
759   Вызывает AddEdge(vID0, vID1)
760   Вызывает AddEdge(vID1, vID2)
761   Вызывает AddEdge(vID2, vID3)
762   Вызывает AddEdge(vID3, vID0)
```

<a id="sym-499915"></a>

## EdgeCounting::AddEdge

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/MeshImpl.cpp, строка 766 · function

```
void EdgeCounting::AddEdge(int vID0,int vID1)
```

AST · строки 766–808

```
768 Если (vID0 > vID1)
768   Вызывает std::swap(vID0, vID1)
769 Объявляет — bool found = false;
770 Объявляет — int offset = vID0 * m_lineSize;
771 Цикл с условием — while (!found)
773   Цикл — for (int k = 0; k < m_numEdgesPerVertex; ++k)
775     Объявляет — const int savedvID = m_edgeCountingArray[offset + 2 * k + 0];
776     Если (savedvID < 0)
778       Записывает в m_edgeCountingArray[offset + 2 * k + 0] значение vID1
779       Записывает в m_edgeCountingArray[offset + 2 * k + 1] значение 1
780       Операция — m_numEdges++
781       Записывает в found значение true
782       Выходит из ближайшего цикла или switch — break;
784     Иначе
784       Если (savedvID == vID1)
786         Записывает в m_edgeCountingArray[offset + 2 * k + 1] значение 2
787         Записывает в found значение true
788         Выходит из ближайшего цикла или switch — break;
791   Если (!found)
793     Объявляет — int nextOffset = m_edgeCountingArray[offset + m_lineSize - 1];
794     Если (nextOffset < 0)
796       Записывает в nextOffset значение m_nextFreeLine * m_lineSize
797       Если (nextOffset == static_cast<int>(m_edgeCountingArray.size()))
800         Вызывает m_edgeCountingArray.resize(nextOffset + 100 * m_lineSize, -1)
802       Записывает в m_edgeCountingArray[offset + m_lineSize - 1] значение nextOffset
803       Операция — m_nextFreeLine++
805     Записывает в offset значение nextOffset
```

<a id="sym-499916"></a>

## EdgeCounting::ProcessEdges

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/MeshImpl.cpp, строка 811 · function

```
void EdgeCounting::ProcessEdges(const F & edgeCall) const
```

AST · строки 811–843

```
813 Цикл — for (int vID = 0; vID < m_numVertices; ++vID)
815   Объявляет — bool found = false;
816   Объявляет — int offset = vID * m_lineSize;
817   Цикл с условием — while (!found)
819     Цикл — for (int k = 0; k < m_numEdgesPerVertex; ++k)
821       Объявляет — const int savedvID = m_edgeCountingArray[offset + 2 * k + 0];
822       Если (savedvID < 0)
824         Записывает в found значение true
825         Выходит из ближайшего цикла или switch — break;
827       Иначе
829         Объявляет — const int count = m_edgeCountingArray[offset + 2 * k + 1];
830         Вызывает edgeCall(vID, savedvID, count)
833     Если (!found)
835       Записывает в offset значение m_edgeCountingArray[offset + m_lineSize - 1]
836       Если (offset < 0)
838         Записывает в found значение true
```

<a id="sym-499917"></a>

## Mesh::CalculateBorderVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/MeshImpl.cpp, строка 846 · function

```
std::vector<int> Mesh::CalculateBorderVertices() const
```

AST · строки 846–869

```
848 Объявляет — EdgeCounting edgeCounting(NumVertices(), m_tris, m_quads);
849 Объявляет — std::vector<bool> isBorder(NumVertices(), false);
851 Вызывает edgeCounting.ProcessEdges([&](int vID0, int vID1, int count){ if (count == 1) { isBorder[vID0] = true; isBorder[vID1] = true; } })
859 Объявляет — std::vector<int> borderIndices;
860 Цикл — for (size_t i = 0; i < isBorder.size(); ++i)
862   Если (isBorder[i])
864     Вызывает borderIndices.emplace_back(static_cast<int>(i))
868 Возвращает borderIndices
```

<a id="sym-499918"></a>

## Mesh::CalculateBorderVertices::__anonae0a29f30302

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/MeshImpl.cpp, строка 851 · function

```
Mesh::CalculateBorderVertices::__anonae0a29f30302(int vID0, int vID1, int count)
```

Лямбда AST · строки 851–857

```
851 Захват лямбды — [&]
852 Если (count == 1)
854   Записывает в isBorder[vID0] значение true
855   Записывает в isBorder[vID1] значение true
```

<a id="sym-499919"></a>

## Mesh::GetEdges

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/MeshImpl.cpp, строка 872 · function

```
std::vector<std::pair<int,int>> Mesh::GetEdges(const std::vector<int> & vIDs) const
```

AST · строки 872–902

```
874 Если ((NumQuads() == 0) && (NumTriangles() == 0))
874   Возвращает {}
876 Объявляет — EdgeCounting edgeCounting(NumVertices(), m_tris, m_quads);
877 Объявляет — std::vector<std::pair<int, int>> edges;
878 Вызывает edges.reserve(edgeCounting.NumEdges())
880 Если (vIDs.size() > 0)
882   Объявляет — std::vector<bool> isUsed(NumVertices(), false);
883   Перебор — for (int vID : vIDs)
885     Записывает в isUsed[vID] значение true
887   Вызывает edgeCounting.ProcessEdges([&](int vID0, int vID1, int){ if (isUsed[vID0] && isUsed[vID1]) { edges.push_back({ vID0, vID1 }); } })
894 Иначе
896   Вызывает edgeCounting.ProcessEdges([&](int vID0, int vID1, int){ edges.push_back({ vID0, vID1 }); })
901 Возвращает edges
```

<a id="sym-499920"></a>

## Mesh::GetEdges::__anonae0a29f30402

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/MeshImpl.cpp, строка 887 · function

```
Mesh::GetEdges::__anonae0a29f30402(int vID0, int vID1, int)
```

Лямбда AST · строки 887–892

```
887 Захват лямбды — [&]
888 Если (isUsed[vID0] && isUsed[vID1])
890   Вызывает edges.push_back({ vID0, vID1 })
```

<a id="sym-499921"></a>

## Mesh::GetEdges::__anonae0a29f30502

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/MeshImpl.cpp, строка 896 · function

```
Mesh::GetEdges::__anonae0a29f30502(int vID0, int vID1, int)
```

Лямбда AST · строки 896–898

```
896 Захват лямбды — [&]
897 Вызывает edges.push_back({ vID0, vID1 })
```

<a id="sym-499922"></a>

## RemapFaces

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/MeshImpl.cpp, строка 905 · function

```
Eigen::Matrix<T,R,-1> RemapFaces(const Eigen::Matrix<T,R,-1> & faces,const std::vector<int> & oldToNewMap)
```

AST · строки 905–925

```
907 Объявляет — Eigen::Matrix<T, R, -1> newFaces = faces;
909 Объявляет — int currFace = 0;
910 Цикл — for (int id = 0; id < int(faces.cols()); ++id)
912   Объявляет — Eigen::Vector<int, R> ids = faces.col(id);
913   Цикл — for (int k = 0; k < R; ++k)
915     Записывает в ids[k] значение oldToNewMap[ids[k]]
917   Если (ids.minCoeff() >= 0)
919     Записывает в newFaces.col(currFace++) значение ids
922 Вызывает newFaces.conservativeResize(R, currFace)
924 Возвращает newFaces
```

<a id="sym-499923"></a>

## SelectColumns

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/MeshImpl.cpp, строка 928 · function

```
Eigen::Matrix<T,3,-1> SelectColumns(const Eigen::Matrix<T,3,-1> & matrixIn,const std::vector<int> & newToOldMap)
```

AST · строки 928–936

```
930 Объявляет — Eigen::Matrix<T, 3, -1> matrixOut(3, newToOldMap.size());
931 Цикл — for (int i = 0; i < int(newToOldMap.size()); ++i)
933   Записывает в matrixOut.col(i) значение matrixIn.col(newToOldMap[i])
935 Возвращает matrixOut
```

<a id="sym-499924"></a>

## Mesh::Resample

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/MeshImpl.cpp, строка 939 · function

```
void Mesh::Resample(const std::vector<int> & newToOldMap)
```

AST · строки 939–965

```
941 Объявляет — std::vector<int> oldToNewMap(NumVertices(), -1);
942 Цикл — for (int i = 0; i < int(newToOldMap.size()); ++i)
944   Записывает в oldToNewMap[newToOldMap[i]] значение i
949 Записывает в m_vertices значение SelectColumns(m_vertices, newToOldMap)
952 Если (m_normals.size() > 0)
955   Записывает в m_normals значение SelectColumns(m_normals, newToOldMap)
958 Записывает в m_tris значение RemapFaces(m_tris, oldToNewMap)
959 Записывает в m_quads значение RemapFaces(m_quads, oldToNewMap)
962 Вызывает m_texcoords.resize(2, 0)
963 Вызывает m_tex_tris.resize(3, 0)
964 Вызывает m_tex_quads.resize(4, 0)
```

<a id="sym-499925"></a>

## MaskPolygons

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/MeshImpl.cpp, строка 968 · function

```
std::vector<int> MaskPolygons(const Eigen::Matrix<int,R,-1> & polys,const Eigen::VectorX<T> & mask)
```

AST · строки 968–984

```
970 Объявляет — std::vector<int> validPolys;
971 Цикл — for (int i = 0; i < (int)polys.cols(); ++i)
973   Объявляет — bool valid = true;
974   Цикл — for (int k = 0; k < R; ++k)
976     Записывает в valid значение valid && (mask[polys(k, i)] > 0)
978   Если (valid)
980     Вызывает validPolys.push_back(i)
983 Возвращает validPolys
```

<a id="sym-499926"></a>

## Mesh::Mask

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/MeshImpl.cpp, строка 987 · function

```
void Mesh::Mask(const Eigen::VectorX<T> & mask)
```

AST · строки 987–1005

```
989 Если (NumVertices() != (int)mask.size())
991   Вызывает LOG_WARNING("mask does not match size of the mesh: {} vs {}", mask.size(), NumVertices())
993 Объявляет — const std::vector<int> validQuads = MaskPolygons<T, 4>(Quads(), mask);
994 Объявляет — const std::vector<int> validTris = MaskPolygons<T, 3>(Triangles(), mask);
995 Если (NumTexQuads() == NumQuads())
997   Записывает в m_tex_quads значение m_tex_quads(Eigen::all, validQuads).eval()
999 Если (NumTexTriangles() == NumTriangles())
1001   Записывает в m_tex_tris значение m_tex_tris(Eigen::all, validTris).eval()
1003 Записывает в m_quads значение m_quads(Eigen::all, validQuads).eval()
1004 Записывает в m_tris значение m_tris(Eigen::all, validTris).eval()
```

<a id="sym-499927"></a>

## Mesh::Mask

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/MeshImpl.cpp, строка 1008 · function

```
void Mesh::Mask(const std::vector<int> & vIDs)
```

AST · строки 1008–1016

```
1010 Объявляет — Eigen::VectorX<T> mask = Eigen::VectorX<T>::Zero(NumVertices());
1011 Перебор — for (int vID : vIDs)
1013   Записывает в mask[vID] значение T(1)
1015 Вызывает Mask(mask)
```

<a id="sym-499928"></a>

## __anon00f504320111::UpdateEdgesMap

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/MeshTools.cpp, строка 15 · function

```
void __anon00f504320111::UpdateEdgesMap(std::vector<std::vector<std::pair<int,float>>> & edgesMap,const Eigen::Matrix<float,3,-1> & vertices)
```

AST · строки 15–27

```
17 Если (edgesMap.size() != (size_t)vertices.cols())
19   Вызывает CARBON_CRITICAL("edge map and vertices are not matching")
22 Цикл — for (int vID0 = 0; vID0 < (int)edgesMap.size(); ++vID0)
23   Перебор — for (auto& [vID1, dist] : edgesMap[vID0])
24     Записывает в dist значение (vertices.col(vID0) - vertices.col(vID1)).norm()
```

<a id="sym-499929"></a>

## __anon00f504320111::CalculateEdgeMap

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/MeshTools.cpp, строка 29 · function

```
std::vector<std::vector<std::pair<int,float>>> __anon00f504320111::CalculateEdgeMap(const Mesh<float> & topology,const Eigen::Matrix<float,3,-1> & vertices,bool allowDiagonalsInQuads)
```

AST · строки 29–83

```
31 Объявляет — std::vector<std::vector<std::pair<int, float>>> edgesMap;
34 Вызывает edgesMap.clear()
35 Вызывает edgesMap.resize(topology.NumVertices())
36 Объявляет — auto addEdge = [&](int vID0, int vID1) { if (vID0 > vID1) { edgesMap[vID0].push_back({vID1, 0.0f}); } else { edgesMap[vID1].push_back({vID0, 0.0f}); } };
47 Цикл — for (int i = 0; i < topology.NumQuads(); ++i)
48   Объявляет — const int vID0 = topology.Quads()(0, i);
49   Объявляет — const int vID1 = topology.Quads()(1, i);
50   Объявляет — const int vID2 = topology.Quads()(2, i);
51   Объявляет — const int vID3 = topology.Quads()(3, i);
52   Если (allowDiagonalsInQuads)
54     Вызывает edgesMap[vID0].push_back({vID2, 0.0f})
55     Вызывает edgesMap[vID1].push_back({vID3, 0.0f})
57   Вызывает addEdge(vID0, vID1)
58   Вызывает addEdge(vID1, vID2)
59   Вызывает addEdge(vID2, vID3)
60   Вызывает addEdge(vID3, vID0)
62 Цикл — for (int i = 0; i < topology.NumTriangles(); ++i)
63   Объявляет — const int vID0 = topology.Triangles()(0, i);
64   Объявляет — const int vID1 = topology.Triangles()(1, i);
65   Объявляет — const int vID2 = topology.Triangles()(2, i);
66   Вызывает addEdge(vID0, vID1)
67   Вызывает addEdge(vID1, vID2)
68   Вызывает addEdge(vID2, vID0)
71 Цикл — for (int vID0 = 0; vID0 < (int)edgesMap.size(); ++vID0)
73   Перебор — for (const auto& [vID1, _] : edgesMap[vID0])
76     Вызывает edgesMap[vID1].push_back({vID0, 0.0f})
80 Вызывает UpdateEdgesMap(edgesMap, vertices)
82 Возвращает edgesMap
```

<a id="sym-499930"></a>

## __anon00f504320111::CalculateEdgeMap::__anon00f504320202

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/MeshTools.cpp, строка 36 · function

```
__anon00f504320111::CalculateEdgeMap::__anon00f504320202(int vID0, int vID1)
```

Лямбда AST · строки 36–45

```
36 Захват лямбды — [&]
37 Если (vID0 > vID1)
39   Вызывает edgesMap[vID0].push_back({vID1, 0.0f})
41 Иначе
43   Вызывает edgesMap[vID1].push_back({vID0, 0.0f})
```

<a id="sym-499931"></a>

## __anon00f504320111::CalculateShortestPath

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/MeshTools.cpp, строка 85 · function

```
std::vector<FaceCoord> __anon00f504320111::CalculateShortestPath(const Eigen::Matrix<float,3,-1> & vertices,const FaceCoord & startCoord,const FaceCoord & endCoord,const std::vector<std::vector<std::pair<int,float>>> & edgesMap)
```

AST · строки 85–145

```
87 Вызывает CARBON_ASSERT(startCoord.IsValid(), "start coord needs to be valid")
88 Вызывает CARBON_ASSERT(endCoord.IsValid(), "end coord needs to be valid")
90 Объявляет — const int numVertices = (int)vertices.cols();
91 Объявляет — std::vector<float> distances(numVertices, 1e9f);
92 Объявляет — std::vector<int> prev(numVertices, -1);
94 Объявляет — std::priority_queue<std::pair<float, int>, std::vector<std::pair<float, int>>, std::greater<std::pair<float, int>>> queue;
96 Цикл — for (size_t i = 0; i < startCoord.indices.size(); ++i)
97   Объявляет — const int vID = startCoord.indices[i];
98   Записывает в prev[vID] значение vID
99   Записывает в distances[vID] значение (startCoord.Evaluate(vertices) - vertices.col(vID)).norm()
100   Вызывает queue.push({distances[vID], vID})
103 Объявляет — int end = endCoord.IsVertex() ? endCoord.indices[0] : endCoord.ClosestVertex(vertices);
105 Цикл с условием — while (queue.size() > 0)
106   Объявляет — auto [currDist, id] = queue.top();
107   Вызывает queue.pop()
108   Если (id == end)
110     Выходит из ближайшего цикла или switch — break;
113   Перебор — for (const auto& [oid, dist] : edgesMap[id])
114     Если (currDist + dist < distances[oid])
115       Записывает в distances[oid] значение currDist + dist
116       Записывает в prev[oid] значение id
117       Вызывает queue.push({distances[oid], oid})
122 Объявляет — std::vector<FaceCoord> path = {endCoord};
123 Если (!endCoord.IsVertex())
125   Вызывает path.push_back(FaceCoord(end))
127 Объявляет — int currId = path.back().indices[0];
129 Цикл с условием — while (true)
131   Объявляет — int prevId = prev[currId];
132   Если (prevId == currId)
132     Выходит из ближайшего цикла или switch — break;
133   Записывает в currId значение prevId
134   Вызывает path.push_back(FaceCoord(currId))
137 Если (!startCoord.IsVertex())
139   Вызывает path.push_back(startCoord)
142 Вызывает std::reverse(path.begin(), path.end())
144 Возвращает path
```

<a id="sym-499932"></a>

## MeshTools::MeshTools

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/MeshTools.cpp, строка 148 · prototype

```
MeshTools::MeshTools()
```

Явное объявление · строки 148–148

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-499933"></a>

## MeshTools::~MeshTools

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/MeshTools.cpp, строка 149 · prototype

```
MeshTools::~MeshTools()
```

Явное объявление · строки 149–149

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-499934"></a>

## MeshTools::Prepare

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/MeshTools.cpp, строка 151 · function

```
void MeshTools::Prepare(const std::shared_ptr<const Mesh<float>> & topology,const std::shared_ptr<const Mesh<float>> & mesh)
```

AST · строки 151–190

```
153 Если (m_topology != topology)
155   Записывает в m_topology значение topology
156   Вызывает m_triTopology.reset()
157   Вызывает m_halfEdgeTopology.reset()
158   Если (m_topology)
160     Если (m_topology->NumQuads() > 0)
162       Объявляет — auto triTopology = std::make_shared<Mesh<float>>(*m_topology);
163       Записывает в m_triToQuadMapping значение triTopology->Triangulate()
164       Записывает в m_triTopology значение triTopology
166     Иначе
168       Записывает в m_triTopology значение m_topology
169       Вызывает m_triToQuadMapping.resize(m_triTopology->NumTriangles())
170       Цикл — for (int i = 0; i < (int)m_triToQuadMapping.size(); ++i)
172         Записывает в m_triToQuadMapping[i] значение {i, false}
177   Вызывает m_aabbTree.reset()
178   Вызывает m_kdTree.reset()
179   Вызывает m_edgesMapNoDiagonals.clear()
180   Вызывает m_edgesMapIncludingDiagonals.clear()
182 Если (m_mesh != mesh)
184   Записывает в m_mesh значение mesh
185   Вызывает m_aabbTree.reset()
186   Вызывает m_kdTree.reset()
187   Записывает в m_requiresEdgesMapNoDiagonalsUpdate значение true
188   Записывает в m_requiresEdgesMapIncludingDiagonalsUpdate значение true
```

<a id="sym-499935"></a>

## MeshTools::PrepareHalfEdgeTopology

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/MeshTools.cpp, строка 192 · function

```
void MeshTools::PrepareHalfEdgeTopology()
```

AST · строки 192–198

```
194 Если (m_topology && !m_halfEdgeTopology)
196   Записывает в m_halfEdgeTopology значение std::make_shared<HalfEdgeMesh<float>>(*m_topology)
```

<a id="sym-499936"></a>

## MeshTools::PrepareKdTree

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/MeshTools.cpp, строка 200 · function

```
void MeshTools::PrepareKdTree()
```

AST · строки 200–213

```
202 Если (m_mesh)
204   Если (!m_kdTree)
206     Записывает в m_kdTree значение std::make_shared<KdTree<float>>(m_mesh->Vertices().transpose())
209 Иначе
211   Вызывает m_kdTree.reset()
```

<a id="sym-499937"></a>

## MeshTools::PrepareAabbTree

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/MeshTools.cpp, строка 215 · function

```
void MeshTools::PrepareAabbTree()
```

AST · строки 215–228

```
217 Если (m_mesh)
219   Если (!m_aabbTree)
221     Записывает в m_aabbTree значение std::make_shared<AABBTree<float>>(m_mesh->Vertices().transpose(), m_triTopology->Triangles().transpose())
224 Иначе
226   Вызывает m_aabbTree.reset()
```

<a id="sym-499938"></a>

## MeshTools::PrepareEdgesMap

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/MeshTools.cpp, строка 230 · function

```
void MeshTools::PrepareEdgesMap(bool withDiagonals)
```

AST · строки 230–257

```
232 Если (withDiagonals)
234   Если (m_edgesMapIncludingDiagonals.empty())
236     Записывает в m_edgesMapIncludingDiagonals значение CalculateEdgeMap(*m_topology, m_mesh->Vertices(), /*allowDiagonalsInQuads=*/true)
238   Иначе
240     Вызывает UpdateEdgesMap(m_edgesMapIncludingDiagonals, m_mesh->Vertices())
243   Записывает в m_requiresEdgesMapIncludingDiagonalsUpdate значение false
245 Иначе
247   Если (m_edgesMapNoDiagonals.empty())
249     Записывает в m_edgesMapNoDiagonals значение CalculateEdgeMap(*m_topology, m_mesh->Vertices(), /*allowDiagonalsInQuads=*/false)
251   Иначе
253     Вызывает UpdateEdgesMap(m_edgesMapNoDiagonals, m_mesh->Vertices())
255   Записывает в m_requiresEdgesMapNoDiagonalsUpdate значение false
```

<a id="sym-499939"></a>

## MeshTools::Select

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/MeshTools.cpp, строка 260 · function

```
std::pair<int,FaceCoord> MeshTools::Select(const std::shared_ptr<const Mesh<float>> & topology,const std::shared_ptr<const Mesh<float>> & mesh,const Eigen::Vector3f & query,FaceCoord::Type type,float threshold)
```

AST · строки 260–372

```
267 Объявляет — std::pair<int, FaceCoord> selection = { -1, FaceCoord() };
269 Вызывает Prepare(topology, mesh)
270 Вызывает PrepareAabbTree()
271 Если (m_aabbTree)
273   Объявляет — const auto [tID, bc, dist] = m_aabbTree->getClosestPoint(query.transpose(), 1.0f);
274   Если (tID >= 0 && std::sqrt(dist) < threshold)
276     Если (type == FaceCoord::Type::Vertex)
278       Объявляет — int idx;
279       Вызывает bc.maxCoeff(&idx)
280       Объявляет — const int vID = m_triTopology->Triangles().col(tID)[idx];
281       Записывает в selection значение { vID, FaceCoord(vID) }
283     Иначе
286       Объявляет — const std::pair<int, bool> mapping = m_triToQuadMapping[tID];
287       Если (mapping.second)
290         Объявляет — const int quadID = mapping.first;
291         Объявляет — const Eigen::Vector4i faceIndices = m_topology->Quads().col(quadID);
293         Объявляет — Eigen::Matrix<float, 3, 4> faceVertices;
294         Цикл — for (int c = 0; c < 4; ++c)
296           Записывает в faceVertices.col(c) значение mesh->Vertices().col(faceIndices[c])
299         Если (type == FaceCoord::Type::Edge)
302           Объявляет — float bestDist = std::numeric_limits<float>::max();
303           Цикл — for (int eID = 0; eID < 4; ++eID)
305             Объявляет — Eigen::Vector2i edge(faceIndices[eID], faceIndices[(eID + 1) % faceIndices.size()]);
306             Объявляет — auto [t, edgeDist] = PointToSegment<float>(query, mesh->Vertices().col(edge[0]), mesh->Vertices().col(edge[1]));
307             Если (edgeDist < bestDist)
309               Записывает в bestDist значение edgeDist
310               Вызывает selection.second.indices.resize(2)
311               Записывает в Eigen::Map<Eigen::Vector2i>(selection.second.indices.data()) значение edge
312               Записывает в selection.second.weights значение { 1.0f - t, t }
315           Возвращает selection
317         Иначе
319           Вызывает CARBON_ASSERT(type == FaceCoord::Type::Face, "logical error")
321           Вызывает selection.second.indices.resize(4)
322           Записывает в Eigen::Map<Eigen::Vector4i>(selection.second.indices.data()) значение faceIndices
323           Вызывает selection.second.weights.resize(4)
324           Записывает в Eigen::Map<Eigen::Vector4f>(selection.second.weights.data()) значение MeanValueCoordinates<float, 4>(query, faceVertices)
325           Записывает в selection.first значение quadID
326           Возвращает selection
330       Иначе
333         Объявляет — const int triID = mapping.first;
334         Объявляет — const Eigen::Vector3f triWeights = bc.transpose();
335         Объявляет — const Eigen::Vector3i faceIndices = m_topology->Triangles().col(triID);
337         Если (type == FaceCoord::Type::Edge)
340           Объявляет — float bestDist = std::numeric_limits<float>::max();
341           Цикл — for (int eID = 0; eID < 3; ++eID)
343             Объявляет — Eigen::Vector2i edge(faceIndices[eID], faceIndices[(eID + 1) % faceIndices.size()]);
344             Объявляет — auto [t, edgeDist] = PointToSegment<float>(query, mesh->Vertices().col(edge[0]), mesh->Vertices().col(edge[1]));
345             Если (edgeDist < bestDist)
347               Записывает в bestDist значение edgeDist
348               Вызывает selection.second.indices.resize(2)
349               Записывает в Eigen::Map<Eigen::Vector2i>(selection.second.indices.data()) значение edge
350               Записывает в selection.second.weights значение { 1.0f - t, t }
354         Иначе
356           Вызывает CARBON_ASSERT(type == FaceCoord::Type::Face, "logical error")
358           Вызывает selection.second.indices.resize(3)
359           Записывает в Eigen::Map<Eigen::Vector3i>(selection.second.indices.data()) значение faceIndices
360           Вызывает selection.second.weights.resize(3)
361           Записывает в Eigen::Map<Eigen::Vector3f>(selection.second.weights.data()) значение triWeights
362           Записывает в selection.first значение triID
363           Возвращает selection
371 Возвращает selection
```

<a id="sym-499940"></a>

## MeshTools::ShortestPath

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/MeshTools.cpp, строка 374 · function

```
std::vector<FaceCoord> MeshTools::ShortestPath(const std::shared_ptr<const Mesh<float>> & topology,const std::shared_ptr<const Mesh<float>> & mesh,FaceCoord startCoord,FaceCoord endCoord)
```

AST · строки 374–379

```
376 Вызывает Prepare(topology, mesh)
377 Вызывает PrepareEdgesMap(false)
378 Возвращает CalculateShortestPath(mesh->Vertices(), startCoord, endCoord, m_edgesMapNoDiagonals)
```

<a id="sym-499941"></a>

## MeshTools::EuclideanDistance

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/MeshTools.cpp, строка 381 · function

```
std::vector<std::pair<float,int>> MeshTools::EuclideanDistance(const std::shared_ptr<const Mesh<float>> & topology,const std::shared_ptr<const Mesh<float>> & mesh,const Eigen::Vector3f & query,float radius)
```

AST · строки 381–393

```
383 Вызывает Prepare(topology, mesh)
384 Вызывает PrepareKdTree()
385 Объявляет — const std::pair<std::vector<int64_t>, std::vector<float>> pointsInRadius = m_kdTree->getPointsInRadius(query.transpose(), radius);
386 Объявляет — std::vector<std::pair<float, int>> out;
387 Вызывает out.reserve(pointsInRadius.first.size())
388 Цикл — for (size_t i = 0; i < pointsInRadius.first.size(); ++i)
390   Вызывает out.push_back({std::sqrt(pointsInRadius.second[i]), (int)pointsInRadius.first[i]})
392 Возвращает out
```

<a id="sym-499942"></a>

## MeshTools::GeodesicDistance

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/MeshTools.cpp, строка 395 · function

```
std::vector<std::pair<float,int>> MeshTools::GeodesicDistance(const std::shared_ptr<const Mesh<float>> & topology,const std::shared_ptr<const Mesh<float>> & mesh,const FaceCoord & rootCoord,float radius)
```

AST · строки 395–446

```
397 Если (!topology || !mesh)
397   Возвращает {}
398 Вызывает Prepare(topology, mesh)
399 Вызывает PrepareHalfEdgeTopology()
400 Вызывает PrepareEdgesMap(true)
402 Объявляет — const int numVertices = mesh->NumVertices();
403 Объявляет — std::vector<float> distances(numVertices, -1.0f);
408 Операция — typedef std::tuple<float, int> QueueElement;
409 Объявляет — std::priority_queue<QueueElement, std::vector<QueueElement>, std::greater<QueueElement>> queue;
412 Цикл — for (size_t i = 0; i < rootCoord.indices.size(); ++i)
414   Объявляет — const Eigen::Vector3f& coordPt = rootCoord.Evaluate(mesh->Vertices());
417   Если (rootCoord.weights[i] > 0)
419     Объявляет — const int vID = rootCoord.indices[i];
420     Записывает в distances[vID] значение (coordPt - mesh->Vertices().col(vID)).norm()
421     Вызывает queue.push({distances[vID], vID})
425 Цикл с условием — while (queue.size() > 0)
426   Объявляет — auto [currDist, vID] = queue.top();
427   Вызывает queue.pop()
428   Перебор — for (const auto& [oid, dist] : m_edgesMapIncludingDiagonals[vID])
429     Объявляет — float newDist = currDist + dist;
430     Если (newDist < radius && (distances[oid] < 0 || newDist < distances[oid]))
431       Записывает в distances[oid] значение currDist + dist
432       Вызывает queue.push({distances[oid], oid})
437 Объявляет — std::vector<std::pair<float, int>> result;
438 Цикл — for (int vID = 0; vID < (int)distances.size(); ++vID)
440   Если (distances[vID] >= 0 && distances[vID] < radius)
442     Вызывает result.push_back({distances[vID], vID})
445 Возвращает result
```

<a id="sym-499943"></a>

## MeshTools::ClosestFaceCoord

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/MeshTools.cpp, строка 448 · function

```
FaceCoord MeshTools::ClosestFaceCoord(const std::shared_ptr<const Mesh<float>> & topology,const std::shared_ptr<const Mesh<float>> & mesh,const Eigen::Vector3f & query,const FaceCoord & initCoord,std::vector<FaceCoord> * path)
```

AST · строки 448–630

```
450 Вызывает Prepare(topology, mesh)
451 Вызывает PrepareHalfEdgeTopology()
454 Объявляет — int k = 0;
455 Вызывает Eigen::Map<const Eigen::VectorXf>(initCoord.weights.data(), (int)initCoord.weights.size()).maxCoeff(&k)
456 Объявляет — const int startVertexIndex = initCoord.indices[k];
458 Объявляет — const auto& heMesh = *m_halfEdgeTopology;
459 Объявляет — const Eigen::Matrix<float, 3, -1>& vertices = mesh->Vertices();
461 Объявляет — FaceCoord currCoord(startVertexIndex);
462 Объявляет — int currHalfEdge = heMesh.vertexEdge[startVertexIndex];
463 Объявляет — bool converged = false;
464 Объявляет — float bestDist = (currCoord.Evaluate(vertices) - query).norm();
466 Если (path)
466   Вызывает path->clear()
468 Цикл с условием — while (!converged)
470   Если (path)
470     Вызывает path->push_back(currCoord)
472   Записывает в converged значение true
473   Объявляет — FaceCoord nextCoord = currCoord;
474   Объявляет — int nextHalfEdge = currHalfEdge;
475   Если (currCoord.IsVertex())
477     Если (heMesh.halfEdges[currHalfEdge].v0 != currCoord.indices[0])
479       Вызывает CARBON_CRITICAL("half edge does not match vertex")
482     Объявляет — bool isBorderVertex = false;
483     Объявляет — int stepHalfEdge = currHalfEdge;
484     Тело цикла — do
486       Объявляет — const int vID0 = heMesh.halfEdges[stepHalfEdge].v0;
487       Если (vID0 != heMesh.halfEdges[currHalfEdge].v0)
489         Вызывает CARBON_CRITICAL("iteration over edge vertex edges failed")
491       Объявляет — const int vID1 = heMesh.halfEdges[stepHalfEdge].v1;
492       Объявляет — auto [t, dist] = PointToSegment<float>(query, vertices.col(vID0), vertices.col(vID1));
493       Если (dist < bestDist)
495         Если (t <= 0)
497           Вызывает CARBON_CRITICAL("this should not happen - vertex is already closest: {} {}", bestDist, dist)
500         Записывает в bestDist значение dist
501         Если (t <= 0)
503           Вызывает CARBON_CRITICAL("this should not happen - vertex is already closest")
505         Иначе
505           Если (t >= 1)
508             Записывает в nextCoord.indices значение { vID1 }
509             Записывает в nextCoord.weights значение { 1.0f }
510             Записывает в converged значение false
511             Записывает в nextHalfEdge значение heMesh.halfEdges[stepHalfEdge].next
513           Иначе
515             Записывает в nextCoord.indices значение { vID0, vID1 }
516             Записывает в nextCoord.weights значение { 1.0f - t, t }
517             Записывает в converged значение false
518             Записывает в nextHalfEdge значение stepHalfEdge
522       Записывает в stepHalfEdge значение heMesh.halfEdges[stepHalfEdge].dual
523       Если (stepHalfEdge < 0)
526         Если (isBorderVertex)
529           Записывает в stepHalfEdge значение currHalfEdge
531         Иначе
533           Записывает в isBorderVertex значение true
534           Записывает в stepHalfEdge значение currHalfEdge
536           Цикл с условием — while (heMesh.halfEdges[heMesh.halfEdges[stepHalfEdge].prev].dual >= 0)
538             Записывает в stepHalfEdge значение heMesh.halfEdges[heMesh.halfEdges[stepHalfEdge].prev].dual
542       Иначе
544         Записывает в stepHalfEdge значение heMesh.halfEdges[stepHalfEdge].next
484     Условие продолжения — (stepHalfEdge != currHalfEdge)
550   Иначе
550     Если (currCoord.IsEdge())
553       Объявляет — std::vector<int> faceHalfEdges = { currHalfEdge };
554       Если (heMesh.halfEdges[currHalfEdge].dual >= 0)
556         Вызывает faceHalfEdges.push_back(heMesh.halfEdges[currHalfEdge].dual)
558       Перебор — for (int faceHalfEdge : faceHalfEdges)
561         Объявляет — std::vector<int> indices;
562         Объявляет — int stepHalfEdge = faceHalfEdge;
563         Тело цикла — do
565           Вызывает indices.push_back(heMesh.halfEdges[stepHalfEdge].v0)
566           Записывает в stepHalfEdge значение heMesh.halfEdges[stepHalfEdge].next
563         Условие продолжения — (stepHalfEdge != faceHalfEdge)
570         Объявляет — FaceCoord faceCoord;
571         Записывает в faceCoord.indices значение indices
572         Записывает в faceCoord.weights значение MeanValueCoordinates(query, indices, vertices)
573         Объявляет — float dist = (faceCoord.Evaluate(vertices) - query).norm();
574         Если (dist < bestDist)
576           Записывает в bestDist значение dist
577           Записывает в nextCoord значение faceCoord
578           Записывает в converged значение false
579           Записывает в nextHalfEdge значение faceHalfEdge
584     Иначе
584       Если (currCoord.indices.size() > 2)
587         Объявляет — int stepHalfEdge = currHalfEdge;
588         Тело цикла — do
590           Объявляет — const int vID0 = heMesh.halfEdges[stepHalfEdge].v0;
591           Объявляет — const int vID1 = heMesh.halfEdges[stepHalfEdge].v1;
592           Объявляет — auto [t, dist] = PointToSegment<float>(query, vertices.col(vID0), vertices.col(vID1));
593           Если (dist < bestDist)
595             Записывает в bestDist значение dist
596             Если (t <= 0)
599               Записывает в nextCoord.indices значение { vID0 }
600               Записывает в nextCoord.weights значение { 1.0f }
601               Записывает в converged значение false
602               Записывает в nextHalfEdge значение stepHalfEdge
604             Иначе
604               Если (t >= 1)
607                 Записывает в nextCoord.indices значение { vID1 }
608                 Записывает в nextCoord.weights значение { 1.0f }
609                 Записывает в converged значение false
610                 Записывает в nextHalfEdge значение heMesh.halfEdges[stepHalfEdge].next
612               Иначе
614                 Записывает в nextCoord.indices значение { vID0, vID1 }
615                 Записывает в nextCoord.weights значение { 1.0f - t, t }
616                 Записывает в converged значение false
617                 Записывает в nextHalfEdge значение stepHalfEdge
620           Записывает в stepHalfEdge значение heMesh.halfEdges[stepHalfEdge].next
588         Условие продолжения — (stepHalfEdge != currHalfEdge)
625   Записывает в currCoord значение nextCoord
626   Записывает в currHalfEdge значение nextHalfEdge
629 Возвращает currCoord
```

<a id="sym-499944"></a>

## MeshTools::CalculateLineLength

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/MeshTools.cpp, строка 633 · function

```
std::vector<float> MeshTools::CalculateLineLength(const std::shared_ptr<const Mesh<float>> & mesh,const std::vector<FaceCoord> & coords) const
```

AST · строки 633–647

```
635 Объявляет — std::vector<float> out;
636 Если (coords.empty() || !mesh)
636   Возвращает {}
637 Вызывает out.push_back(0)
638 Объявляет — Eigen::Vector3f curr;
639 Объявляет — Eigen::Vector3f prev = coords.front().Evaluate(mesh->Vertices());
640 Цикл — for (size_t j = 1; j < coords.size(); ++j)
642   Записывает в curr значение coords[j].Evaluate(mesh->Vertices())
643   Вызывает out.push_back((curr - prev).norm() + out.back())
644   Вызывает std::swap(prev, curr)
646 Возвращает out
```

<a id="sym-499945"></a>

## MeshTools::CalculateClosestCorrespondences

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/MeshTools.cpp, строка 650 · function

```
std::vector<ContourCorrespondence> MeshTools::CalculateClosestCorrespondences(const std::shared_ptr<const Mesh<float>> & topology,const std::shared_ptr<const Mesh<float>> & mesh,const std::vector<FaceCoord> & coords,float maxRadius)
```

AST · строки 650–793

```
652 Если (coords.empty())
652   Возвращает {}
653 Если (!topology || !mesh)
653   Возвращает {}
655 Вызывает Prepare(topology, mesh)
656 Вызывает PrepareHalfEdgeTopology()
657 Вызывает PrepareEdgesMap(true)
659 Объявляет — const int numVertices = mesh->NumVertices();
660 Объявляет — std::vector<ContourCorrespondence> allCorrespondences(numVertices);
662 Цикл — for (int segment = 0; segment < (int)coords.size(); ++segment)
664   Объявляет — const auto& coord = coords[segment];
667   Цикл — for (size_t i = 0; i < coord.indices.size(); ++i)
669     Объявляет — const Eigen::Vector3f& coordPt = coord.Evaluate(mesh->Vertices());
672     Если (coord.weights[i] > 0)
674       Объявляет — const int vID = coord.indices[i];
675       Объявляет — const float distance = (coordPt - mesh->Vertices().col(vID)).norm();
676       Если (!allCorrespondences[vID].IsValid() || distance < allCorrespondences[vID].geodesicDistance)
678         Записывает в allCorrespondences[vID].euclideanDistance значение distance
679         Записывает в allCorrespondences[vID].geodesicDistance значение distance
680         Если (coords.size() > 1 && segment == (int)coords.size() - 1)
682           Записывает в allCorrespondences[vID].segment значение segment - 1
683           Записывает в allCorrespondences[vID].t значение 1.0f
685         Иначе
687           Записывает в allCorrespondences[vID].segment значение segment
688           Записывает в allCorrespondences[vID].t значение 0.0f
696 Цикл — for (int segment = 0; segment < (int)coords.size() - 1; ++segment)
698   Объявляет — std::vector<FaceCoord> shortestPath = CalculateShortestPath(mesh->Vertices(), coords[segment], coords[segment + 1], m_edgesMapIncludingDiagonals);
699   Объявляет — const Eigen::Vector3f pt1 = coords[segment].Evaluate(mesh->Vertices());
700   Объявляет — const Eigen::Vector3f pt2 = coords[segment + 1].Evaluate(mesh->Vertices());
702   Цикл — for (int j = 0; j < (int)shortestPath.size(); ++j)
705     Объявляет — auto getNextHalfEdge = [](const HalfEdgeMesh<float>& heMesh, int halfEdge) { if (heMesh.halfEdges[halfEdge].dual) { return heMesh.halfEdges[heMesh.halfEdges[halfEdge].dual].next; } else { // border vertex, so go backwards to find half edge that belongs to a border face while (heMesh.halfEdges[heMesh.halfEdges[halfEdge].prev].dual >= 0) { halfEdge = heMesh.halfEdges[heMesh.halfEdges[halfEdge].prev].dual; } return heMesh.halfEdges[halfEdge].prev; } };
721     Объявляет — std::vector<int> faces;
722     Объявляет — int halfEdge = m_halfEdgeTopology->vertexEdge[shortestPath[j].indices.front()];
723     Объявляет — int nextHalfEdge = halfEdge;
724     Тело цикла — do
725       Объявляет — int stepHalfEdge = nextHalfEdge;
726       Тело цикла — do
727         Объявляет — const int vID = m_halfEdgeTopology->halfEdges[stepHalfEdge].v0;
728         Объявляет — const Eigen::Vector3f query = mesh->Vertices().col(vID);
729         Объявляет — const auto [t, dist] = PointToSegment(query, pt1, pt2);
730         Если (allCorrespondences[vID].segment < 0 || dist < allCorrespondences[vID].euclideanDistance)
732           Записывает в allCorrespondences[vID].euclideanDistance значение dist
733           Записывает в allCorrespondences[vID].geodesicDistance значение dist
734           Записывает в allCorrespondences[vID].segment значение segment
735           Записывает в allCorrespondences[vID].t значение t
737         Записывает в stepHalfEdge значение m_halfEdgeTopology->halfEdges[stepHalfEdge].next
726       Условие продолжения — (stepHalfEdge != nextHalfEdge)
739       Записывает в nextHalfEdge значение getNextHalfEdge(*m_halfEdgeTopology, nextHalfEdge)
724     Условие продолжения — (nextHalfEdge != halfEdge)
748 Операция — typedef std::tuple<float, int, int> QueueElement;
749 Объявляет — std::priority_queue<QueueElement, std::vector<QueueElement>, std::greater<QueueElement>> queue;
751 Цикл — for (int vID = 0; vID < numVertices; ++vID)
753   Если (allCorrespondences[vID].IsValid())
755     Вызывает queue.push({allCorrespondences[vID].geodesicDistance, vID, vID})
759 Цикл с условием — while (queue.size() > 0)
760   Объявляет — auto [currDist, vID, origin] = queue.top();
761   Вызывает queue.pop()
762   Перебор — for (const auto& [oid, dist] : m_edgesMapIncludingDiagonals[vID])
763     Объявляет — float newDist = currDist + dist;
764     Если (newDist < maxRadius && (!allCorrespondences[oid].IsValid() || newDist < allCorrespondences[oid].geodesicDistance))
765       Записывает в allCorrespondences[oid].geodesicDistance значение currDist + dist
766       Записывает в allCorrespondences[oid].segment значение allCorrespondences[origin].segment
767       Записывает в allCorrespondences[oid].t значение allCorrespondences[origin].t
768       Вызывает queue.push({allCorrespondences[oid].geodesicDistance, oid, origin})
774 Цикл — for (int vID = 0; vID < numVertices; ++vID)
776   Объявляет — auto& correspondence = allCorrespondences[vID];
777   Если (correspondence.IsValid())
779     Если (correspondence.t > 0)
781       Объявляет — const Eigen::Vector3f pt1 = coords[correspondence.segment].Evaluate(mesh->Vertices());
782       Объявляет — const Eigen::Vector3f pt2 = coords[correspondence.segment + 1].Evaluate(mesh->Vertices());
783       Записывает в correspondence.euclideanDistance значение (((1.0f - correspondence.t) * pt1 + correspondence.t * pt2) - mesh->Vertices().col(vID)).norm()
785     Иначе
787       Записывает в correspondence.euclideanDistance значение (coords[correspondence.segment].Evaluate(mesh->Vertices()) - mesh->Vertices().col(vID)).norm()
792 Возвращает allCorrespondences
```

<a id="sym-499946"></a>

## MeshTools::CalculateClosestCorrespondences::__anon00f504320302

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/MeshTools.cpp, строка 705 · function

```
MeshTools::CalculateClosestCorrespondences::__anon00f504320302(const HalfEdgeMesh<float>& heMesh, int halfEdge)
```

Лямбда AST · строки 705–719

```
705 Захват лямбды — []
706 Если (heMesh.halfEdges[halfEdge].dual)
708   Возвращает heMesh.halfEdges[heMesh.halfEdges[halfEdge].dual].next
710 Иначе
713   Цикл с условием — while (heMesh.halfEdges[heMesh.halfEdges[halfEdge].prev].dual >= 0)
715     Записывает в halfEdge значение heMesh.halfEdges[heMesh.halfEdges[halfEdge].prev].dual
717   Возвращает heMesh.halfEdges[halfEdge].prev
```

<a id="sym-499947"></a>

## MeshTools::RefineContour

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/MeshTools.cpp, строка 796 · function

```
Contour MeshTools::RefineContour(const std::shared_ptr<const Mesh<float>> & topology,const std::shared_ptr<const Mesh<float>> & mesh,const Contour & contour,const ContourRefinementOptions & options)
```

AST · строки 796–883

```
802 Если (contour.size() < 2)
802   Возвращает contour
804 Объявляет — std::vector<Eigen::Vector3f> fixedPoints;
805 Объявляет — std::vector<int> fixedPointIndices;
806 Цикл — for (int i = 0; i < (int)contour.size(); ++i)
808   Если (contour[i].fixed || (i == 0) || (i == (int)contour.size() - 1))
810     Вызывает fixedPoints.push_back(contour[i].Evaluate(mesh->Vertices()))
811     Вызывает fixedPointIndices.push_back(i)
814 Объявляет — const bool isClosed = contour.front().IsSamePosition(contour.back()) && fixedPointIndices.size() > 3;
816 Объявляет — const Eigen::Map<const Eigen::Matrix<float, 3, -1>> fixedPointsEigen((const float*)fixedPoints.data(), 3, (int)fixedPoints.size() - (isClosed ? 1 : 0));
817 Объявляет — CatmullRom<float, 3> spline(fixedPointsEigen, options.segments, isClosed);
818 Объявляет — std::vector<float> splineLengths;
819 Вызывает splineLengths.push_back(0)
820 Цикл — for (int i = 1; i < spline.SampledPoints().NumControlPoints(); ++i)
822   Вызывает splineLengths.push_back(splineLengths.back() + (spline.SampledPoints().ControlPoints().col(i) - spline.SampledPoints().ControlPoints().col(i-1)).norm())
825 Объявляет — std::vector<FaceCoord> newContour;
826 Цикл — for (int a = 0; a < (int)fixedPointIndices.size() - 1; ++a)
828   Объявляет — const int idx1 = fixedPointIndices[a];
829   Объявляет — const int idx2 = fixedPointIndices[a + 1];
831   Вызывает newContour.push_back(contour[idx1])
832   Объявляет — auto path = ShortestPath(m_topology, mesh, contour[idx1], contour[idx2]);
834   Если (path.size() > 1 && !options.edgesOnly)
836     Объявляет — const std::vector<float> lineLengths = CalculateLineLength(mesh, path);
837     Объявляет — const Eigen::Vector3f startPosition = path.front().Evaluate(mesh->Vertices());
838     Объявляет — const Eigen::Vector3f endPosition = path.back().Evaluate(mesh->Vertices());
839     Цикл — for (int j = 1; j < (int)path.size() - 1; ++j)
842       Объявляет — const float t = lineLengths[j] / lineLengths.back();
843       Объявляет — Eigen::Vector3f pos = (1.0f - t) * startPosition + t * endPosition;
846       Если (options.useSpline)
848         Объявляет — const int segmentStartIdx = a * options.segments;
849         Объявляет — const float splineSegmentStart = splineLengths[segmentStartIdx];
850         Объявляет — const float splineSegmentEnd = splineLengths[segmentStartIdx + options.segments];
851         Цикл — for (int k = 0; k < options.segments; ++k)
853           Объявляет — float ratio1 = (splineLengths[segmentStartIdx + k] - splineSegmentStart) / (splineSegmentEnd - splineSegmentStart);
854           Объявляет — float ratio2 = (splineLengths[segmentStartIdx + k + 1] - splineSegmentStart) / (splineSegmentEnd - splineSegmentStart);
855           Если (t >= ratio1 && t <= ratio2)
857             Записывает в pos значение spline.SampledPoints().EvaluatePoint(segmentStartIdx + k, (t - ratio1)/(ratio2 - ratio1))
862       Записывает в path[j] значение ClosestFaceCoord(topology, mesh, pos, path[j])
863       Вызывает newContour.push_back(path[j])
864       Записывает в newContour.back().fixed значение false
867   Иначе
870     Цикл — for (size_t j = 1; j < path.size() - 1; ++j)
872       Вызывает newContour.push_back(path[j])
873       Записывает в newContour.back().fixed значение false
876   Если (a == (int)fixedPointIndices.size() - 2)
878     Вызывает newContour.push_back(contour[idx2])
882 Возвращает newContour
```

<a id="sym-499948"></a>

## MeshTools::TopologicalSymmetry

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/MeshTools.cpp, строка 885 · function

```
std::vector<int> MeshTools::TopologicalSymmetry(const std::shared_ptr<const Mesh<float>> & topology,const std::shared_ptr<const Mesh<float>> & mesh,const FaceCoord & coord)
```

AST · строки 885–930

```
887 Вызывает Prepare(topology, mesh)
888 Вызывает PrepareHalfEdgeTopology()
889 Если (m_halfEdgeTopology && coord.IsValid() && coord.IsEdge())
891   Объявляет — const int startEdge = m_halfEdgeTopology->vertexEdge[coord.indices[0]];
892   Объявляет — int nextEdge = startEdge;
893   Если (m_halfEdgeTopology->halfEdges[nextEdge].v1 == coord.indices[1])
895     Возвращает m_halfEdgeTopology->GetTopologicalSymmetry(nextEdge)
897   Тело цикла — do
898     Объявляет — int dual = m_halfEdgeTopology->halfEdges[nextEdge].dual;
899     Если (dual >= 0)
901       Записывает в nextEdge значение m_halfEdgeTopology->halfEdges[dual].next
903     Иначе
905       Записывает в nextEdge значение startEdge
907     Если (m_halfEdgeTopology->halfEdges[nextEdge].v1 == coord.indices[1])
909       Возвращает m_halfEdgeTopology->GetTopologicalSymmetry(nextEdge)
897   Условие продолжения — (nextEdge >= 0 && nextEdge != startEdge)
912   Тело цикла — do
913     Объявляет — int prev = m_halfEdgeTopology->halfEdges[nextEdge].prev;
914     Объявляет — int dual = m_halfEdgeTopology->halfEdges[prev].dual;
915     Если (dual >= 0)
917       Записывает в nextEdge значение dual
919     Иначе
921       Записывает в nextEdge значение startEdge
923     Если (m_halfEdgeTopology->halfEdges[nextEdge].v1 == coord.indices[1])
925       Возвращает m_halfEdgeTopology->GetTopologicalSymmetry(nextEdge)
912   Условие продолжения — (nextEdge >= 0 && nextEdge != startEdge)
929 Возвращает {}
```

<a id="sym-499949"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/RigidICP.cpp, строка 6 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 6–139

```
16 Объявляет — const float normalIncompatibilityThreshold = 0.5f;
17 Объявляет — const float normalIncompatibilityMultiplier = 1.0f / std::max<float>(1e-6f, (1.0f - normalIncompatibilityThreshold));
18 Объявляет — const float minimumDistanceThresholdSquared = 4.0f;
19 Объявляет — const float stoppingCriterionTranslationNorm = 1e-3f;
20 Объявляет — const float stoppingCriterionRotationAngle = 0.05f / 180.0f * float(CARBON_PI);
21 Объявляет — const float stoppingCriterionRotationW = cos(stoppingCriterionRotationAngle * 0.5f);
23 Объявляет — const std::ptrdiff_t numPts = srcIndices.size();
24 Если (numPts < 7)
26   Возвращает inputRigidMotion
30 Объявляет — Eigen::Matrix<float, 3, -1> sampledPts(3, numPts);
31 Объявляет — Eigen::Matrix<float, 3, -1> sampledNormals(3, numPts);
32 Объявляет — Eigen::Matrix<float, 3, -1> targetPts = Eigen::Matrix<float, 3, -1>::Zero(3, numPts);
33 Объявляет — Eigen::Matrix<float, 3, -1> targetNormals = Eigen::Matrix<float, 3, -1>::Zero(3, numPts);
34 Объявляет — Eigen::VectorX<float> weights(numPts);
36 Объявляет — Eigen::Vector3f gravity(0, 0, 0);
37 Цикл — for (std::ptrdiff_t i = 0; i < numPts; ++i)
39   Объявляет — Eigen::Vector3f pt = srcPts.col(srcIndices[i]);
40   Записывает в sampledPts.col(i) значение pt
41   Записывает в sampledNormals.col(i) значение srcNormals.col(srcIndices[i])
42   Обновляет gravity операцией += с pt
44 Обновляет gravity операцией /= с float(numPts)
45 Обновляет sampledPts.colwise() операцией -= с gravity
48 Объявляет — const QRigidMotion<float> cameraRigidMotion(targetCamera.Extrinsics().Matrix());
49 Объявляет — const Eigen::Matrix<float, 3, 3> K = targetCamera.Intrinsics();
50 Объявляет — Eigen::Matrix<float, 3, 3> modK = K;
52 Обновляет modK(0, 2) операцией -= с 0.5f
53 Обновляет modK(1, 2) операцией -= с 0.5f
54 Объявляет — const Eigen::Matrix<float, 3, 3> invK = modK.inverse();
56 Объявляет — QRigidMotion<float> rigidMotion = cameraRigidMotion * inputRigidMotion;
59 Записывает в rigidMotion.t значение rigidMotion.t + rigidMotion.q._transformVector(gravity)
61 Объявляет — float distanceThreshold = float(1e6);
62 Объявляет — float distanceMultiplier = 1.0f / distanceThreshold;
64 Цикл — for (int iter = 0; iter < numIterations; ++iter)
66   Объявляет — const Eigen::Transform<float, 3, Eigen::Affine> transform = rigidMotion.ToEigenTransform();
67   Объявляет — float totalWeight = 0;
68   Объявляет — float totalDistance = 0;
70   Цикл — for (std::ptrdiff_t vID = 0; vID < numPts; ++vID)
72     Объявляет — const Eigen::Vector3f vertex = transform * sampledPts.col(vID);
73     Объявляет — const Eigen::Vector3f normal = transform.linear() * sampledNormals.col(vID);
74     Объявляет — const Eigen::Vector3f pix = K * vertex;
77     Объявляет — const int x = int(pix[0] / pix[2]);
78     Объявляет — const int y = int(pix[1] / pix[2]);
79     Если ((x >= 0) && (x < targetCamera.Width()) && (y >= 0) && (y < targetCamera.Height()))
81       Объявляет — const int depthAndNormalIndex = y * targetCamera.Width() + x;
82       Объявляет — const Eigen::Vector4f depthAndNormal = targetDepthAndNormals.col(depthAndNormalIndex);
83       Если (depthAndNormal[0] > 0)
85         Объявляет — const Eigen::Vector3f targetVertex = invK * Eigen::Vector3f(float(x), float(y), 1.0f) * depthAndNormal[0];
86         Объявляет — const Eigen::Vector3f targetNormal = depthAndNormal.tail(3);
87         Объявляет — const float normalCompatibilityWeight = std::max<float>(0, (normal.dot( targetNormal) - normalIncompatibilityThreshold) * normalIncompatibilityMultiplier);
91         Объявляет — const float squaredDistance = (targetVertex - vertex).squaredNorm();
92         Объявляет — const float weight = normalCompatibilityWeight * std::max<float>(0, distanceMultiplier * (distanceThreshold - squaredDistance));
93         Обновляет totalDistance операцией += с weight * squaredDistance
94         Обновляет totalWeight операцией += с weight
95         Записывает в weights[vID] значение weight
96         Записывает в targetPts.col(vID) значение targetVertex
97         Записывает в targetNormals.col(vID) значение targetNormal
99       Иначе
101         Записывает в weights[vID] значение 0
104     Иначе
106       Записывает в weights[vID] значение 0
110   Записывает в distanceThreshold значение std::max<float>(minimumDistanceThresholdSquared, totalDistance / totalWeight)
111   Записывает в distanceMultiplier значение 1.0f / distanceThreshold
113   Если (iter > 0)
115     Объявляет — const QRigidMotion<float> deltaRigidMotion = SolveRigid<float>(sampledPts, targetPts, targetNormals, weights, rigidMotion, /*outputDeltaTransform=*/true);
122     Записывает в rigidMotion.q значение (deltaRigidMotion.q * rigidMotion.q).normalized()
123     Обновляет rigidMotion.t операцией += с deltaRigidMotion.t
125     Если ((deltaRigidMotion.q.w() >= stoppingCriterionRotationW) && (deltaRigidMotion.t.norm() < stoppingCriterionTranslationNorm))
127       Выходит из ближайшего цикла или switch — break;
133 Записывает в rigidMotion.t значение rigidMotion.t - rigidMotion.q._transformVector(gravity)
136 Записывает в rigidMotion значение cameraRigidMotion.Inverse() * rigidMotion
138 Возвращает rigidMotion
```

<a id="sym-499950"></a>

## RigidICPFast

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/RigidICP.cpp, строка 141 · function

```
QRigidMotion<float> RigidICPFast(const Eigen::Matrix<float,3,-1> & srcPts,const Eigen::Matrix<float,3,-1> & srcNormals,const std::vector<int> & srcIndices,const Camera<float> & targetCamera,const Eigen::Matrix<float,4,-1> & targetDepthAndNormals,const QRigidMotion<float> & inputRigidMotion,const int numIterations)
```

AST · строки 141–455

```
149 Объявляет — const float normalIncompatibilityThreshold = 0.5f;
150 Объявляет — const float normalIncompatibilityMultiplier = 1.0f / std::max<float>(1e-6f, (1.0f - normalIncompatibilityThreshold));
151 Объявляет — const float minimumDistanceThresholdSquared = 4.0f;
152 Объявляет — const float stoppingCriterionTranslationNorm = 1e-3f;
153 Объявляет — const float stoppingCriterionRotationAngle = 0.05f / 180.0f * float(CARBON_PI);
154 Объявляет — const float stoppingCriterionRotationW = cos(stoppingCriterionRotationAngle * 0.5f);
156 Объявляет — SimdType mNormalIncompatibilityThreshold;
157 Вызывает mNormalIncompatibilityThreshold.Set(normalIncompatibilityThreshold)
158 Объявляет — SimdType mNormalIncompatibilityMultiplier;
159 Вызывает mNormalIncompatibilityMultiplier.Set(normalIncompatibilityMultiplier)
161 Объявляет — const int numPts = static_cast<int>(srcIndices.size());
162 Если (numPts < 7)
164   Возвращает inputRigidMotion
168 Объявляет — const int numPaddedPts = SimdType::Pad(numPts);
169 Объявляет — const int numSimdElements = numPaddedPts / SimdType::Size();
172 Объявляет — std::vector<SimdType> sampledPtsX(numSimdElements);
173 Объявляет — std::vector<SimdType> sampledPtsY(numSimdElements);
174 Объявляет — std::vector<SimdType> sampledPtsZ(numSimdElements);
175 Объявляет — std::vector<SimdType> sampledNormalsX(numSimdElements);
176 Объявляет — std::vector<SimdType> sampledNormalsY(numSimdElements);
177 Объявляет — std::vector<SimdType> sampledNormalsZ(numSimdElements);
178 Объявляет — std::vector<SimdType> targetPtsX(numSimdElements);
179 Объявляет — std::vector<SimdType> targetPtsY(numSimdElements);
180 Объявляет — std::vector<SimdType> targetPtsZ(numSimdElements);
181 Объявляет — std::vector<SimdType> targetNormalsX(numSimdElements);
182 Объявляет — std::vector<SimdType> targetNormalsY(numSimdElements);
183 Объявляет — std::vector<SimdType> targetNormalsZ(numSimdElements);
184 Объявляет — std::vector<SimdType> weights(numSimdElements);
186 Объявляет — SimdType gravityX, gravityY, gravityZ;
187 Вызывает gravityX.SetZero()
188 Вызывает gravityY.SetZero()
189 Вызывает gravityZ.SetZero()
191 Объявляет — alignas(SimdType::Alignment()) float ptX[SimdType::Size()];
192 Объявляет — alignas(SimdType::Alignment()) float ptY[SimdType::Size()];
193 Объявляет — alignas(SimdType::Alignment()) float ptZ[SimdType::Size()];
194 Объявляет — alignas(SimdType::Alignment()) float nX[SimdType::Size()];
195 Объявляет — alignas(SimdType::Alignment()) float nY[SimdType::Size()];
196 Объявляет — alignas(SimdType::Alignment()) float nZ[SimdType::Size()];
197 Цикл — for (int simdIndex = 0; simdIndex < numSimdElements; ++simdIndex)
199   Цикл — for (int k = 0; k < SimdType::Size(); ++k)
201     Объявляет — const int vID = simdIndex * SimdType::Size() + k;
202     Если (vID < numPts)
204       Объявляет — const auto& pt = srcPts.col(srcIndices[vID]);
205       Объявляет — const auto& normal = srcNormals.col(srcIndices[vID]);
207       Записывает в ptX[k] значение pt[0]
208       Записывает в ptY[k] значение pt[1]
209       Записывает в ptZ[k] значение pt[2]
210       Записывает в nX[k] значение normal[0]
211       Записывает в nY[k] значение normal[1]
212       Записывает в nZ[k] значение normal[2]
214     Иначе
216       Записывает в ptX[k] значение 0
217       Записывает в ptY[k] значение 0
218       Записывает в ptZ[k] значение 0
219       Записывает в nX[k] значение 0
220       Записывает в nY[k] значение 0
221       Записывает в nZ[k] значение 0
224   Вызывает sampledPtsX[simdIndex].LoadAligned(ptX)
225   Вызывает sampledPtsY[simdIndex].LoadAligned(ptY)
226   Вызывает sampledPtsZ[simdIndex].LoadAligned(ptZ)
227   Вызывает sampledNormalsX[simdIndex].LoadAligned(nX)
228   Вызывает sampledNormalsY[simdIndex].LoadAligned(nY)
229   Вызывает sampledNormalsZ[simdIndex].LoadAligned(nZ)
230   Обновляет gravityX операцией += с sampledPtsX[simdIndex]
231   Обновляет gravityY операцией += с sampledPtsY[simdIndex]
232   Обновляет gravityZ операцией += с sampledPtsZ[simdIndex]
235 Объявляет — Eigen::Vector3f gravity(gravityX.HorizontalSum() / float(numPts), gravityY.HorizontalSum() / float(numPts), gravityZ.HorizontalSum() / float(numPts));
236 Вызывает gravityX.Set(gravity[0])
237 Вызывает gravityY.Set(gravity[1])
238 Вызывает gravityZ.Set(gravity[2])
241 Цикл — for (int i = 0; i < numPaddedPts / SimdType::Size(); ++i)
243   Обновляет sampledPtsX[i] операцией -= с gravityX
244   Обновляет sampledPtsY[i] операцией -= с gravityY
245   Обновляет sampledPtsZ[i] операцией -= с gravityZ
250 Объявляет — const QRigidMotion<float> cameraRigidMotion(targetCamera.Extrinsics().Matrix());
251 Объявляет — const Eigen::Matrix<float, 3, 3> K = targetCamera.Intrinsics();
252 Объявляет — Eigen::Matrix<float, 3, 3> modK = K;
254 Обновляет modK(0, 2) операцией -= с 0.5f
255 Обновляет modK(1, 2) операцией -= с 0.5f
256 Объявляет — const Eigen::Matrix<float, 3, 3> invK = modK.inverse();
258 Объявляет — QRigidMotion<float> rigidMotion = cameraRigidMotion * inputRigidMotion;
261 Записывает в rigidMotion.t значение rigidMotion.t + rigidMotion.q._transformVector(gravity)
263 Объявляет — float distanceThreshold = float(1e6);
264 Объявляет — SimdType mDistanceThreshold;
265 Вызывает mDistanceThreshold.Set(distanceThreshold)
266 Объявляет — SimdType mDistanceMultiplier;
267 Вызывает mDistanceMultiplier.Set(1.0f / distanceThreshold)
269 Объявляет — Eigen::Matrix<SimdType, 3, 3> mK;
270 Цикл — for (int k = 0; k < 3; ++k)
272   Цикл — for (int j = 0; j < 3; ++j)
274     Вызывает mK(j, k).Set(K(j, k))
277 Объявляет — Eigen::Matrix<SimdType, 3, 3> mInvK;
278 Цикл — for (int k = 0; k < 3; ++k)
280   Цикл — for (int j = 0; j < 3; ++j)
282     Вызывает mInvK(j, k).Set(invK(j, k))
287 Объявляет — const SimdTypei mCameraWidth(targetCamera.Width());
288 Объявляет — const SimdTypei mCameraHeight(targetCamera.Height());
290 Цикл — for (int iter = 0; iter < numIterations; ++iter)
293   Объявляет — const Eigen::Matrix<float, 3, 3> rot = rigidMotion.q.toRotationMatrix();
294   Объявляет — SimdType mRot[3][3];
295   Цикл — for (int k = 0; k < 3; ++k)
297     Цикл — for (int j = 0; j < 3; ++j)
299       Вызывает mRot[k][j].Set(rot(k, j))
302   Объявляет — SimdType mT[3]{};
303   Вызывает mT[0].Set(rigidMotion.t[0])
304   Вызывает mT[1].Set(rigidMotion.t[1])
305   Вызывает mT[2].Set(rigidMotion.t[2])
307   Объявляет — SimdType mTotalWeight;
308   Вызывает mTotalWeight.SetZero()
309   Объявляет — SimdType mTotalDistance;
310   Вызывает mTotalDistance.SetZero()
312   Цикл — for (int vID4 = 0; vID4 < numSimdElements; ++vID4)
315     Объявляет — SimdType vertexX = mRot[0][0] * sampledPtsX[vID4] + mRot[0][1] * sampledPtsY[vID4] + mRot[0][2] * sampledPtsZ[vID4] + mT[0];
316     Объявляет — SimdType vertexY = mRot[1][0] * sampledPtsX[vID4] + mRot[1][1] * sampledPtsY[vID4] + mRot[1][2] * sampledPtsZ[vID4] + mT[1];
317     Объявляет — SimdType vertexZ = mRot[2][0] * sampledPtsX[vID4] + mRot[2][1] * sampledPtsY[vID4] + mRot[2][2] * sampledPtsZ[vID4] + mT[2];
320     Объявляет — SimdType normalX = mRot[0][0] * sampledNormalsX[vID4] + mRot[0][1] * sampledNormalsY[vID4] + mRot[0][2] * sampledNormalsZ[vID4];
321     Объявляет — SimdType normalY = mRot[1][0] * sampledNormalsX[vID4] + mRot[1][1] * sampledNormalsY[vID4] + mRot[1][2] * sampledNormalsZ[vID4];
322     Объявляет — SimdType normalZ = mRot[2][0] * sampledNormalsX[vID4] + mRot[2][1] * sampledNormalsY[vID4] + mRot[2][2] * sampledNormalsZ[vID4];
325     Объявляет — SimdType pixX = mK(0, 0) * vertexX + mK(0, 1) * vertexY + mK(0, 2) * vertexZ;
326     Объявляет — SimdType pixY = mK(1, 0) * vertexX + mK(1, 1) * vertexY + mK(1, 2) * vertexZ;
327     Объявляет — const SimdType pixZ = mK(2, 0) * vertexX + mK(2, 1) * vertexY + mK(2, 2) * vertexZ;
332     Объявляет — const SimdType invPixZ = pixZ.Reciprocal();
333     Обновляет pixX операцией *= с invPixZ
334     Обновляет pixY операцией *= с invPixZ
338     Объявляет — const SimdTypei pixXInt = pixX.ValueCast<int>();
339     Объявляет — const SimdTypei pixYInt = pixY.ValueCast<int>();
342     Объявляет — SimdTypeb valid = (SimdTypei::Zero() <= pixXInt) && (SimdTypei::Zero() <= pixYInt) && (pixXInt < mCameraWidth) && (pixYInt < mCameraHeight);
343     Объявляет — const SimdTypei mDepthAndNormalIndex = pixXInt + pixYInt * mCameraWidth;
344     Объявляет — alignas(SimdTypei::Alignment()) int depthAndNormalIndex[SimdType::Size()];
345     Вызывает mDepthAndNormalIndex.StoreAligned(depthAndNormalIndex)
347     Объявляет — alignas(SimdType::Alignment()) float depthAndNormalD[SimdType::Size()];
348     Объявляет — alignas(SimdType::Alignment()) float depthAndNormalNx[SimdType::Size()];
349     Объявляет — alignas(SimdType::Alignment()) float depthAndNormalNy[SimdType::Size()];
350     Объявляет — alignas(SimdType::Alignment()) float depthAndNormalNz[SimdType::Size()];
352     Объявляет — alignas(SimdTypeb::Alignment()) int isValid[SimdTypeb::Size()];
353     Вызывает valid.StoreAligned(isValid)
355     Цикл — for (int k = 0; k < SimdType::Size(); ++k)
357       Если (isValid[k])
359         Объявляет — const Eigen::Vector4f depthAndNormal = targetDepthAndNormals.col(depthAndNormalIndex[k]);
360         Записывает в depthAndNormalD[k] значение depthAndNormal[0]
361         Записывает в depthAndNormalNx[k] значение depthAndNormal[1]
362         Записывает в depthAndNormalNy[k] значение depthAndNormal[2]
363         Записывает в depthAndNormalNz[k] значение depthAndNormal[3]
365       Иначе
367         Записывает в depthAndNormalD[k] значение 0
368         Записывает в depthAndNormalNx[k] значение 0
369         Записывает в depthAndNormalNy[k] значение 0
370         Записывает в depthAndNormalNz[k] значение 0
374     Объявляет — SimdType mDepthAndNormalD, mDepthAndNormalNx, mDepthAndNormalNy, mDepthAndNormalNz;
375     Вызывает mDepthAndNormalD.LoadAligned(depthAndNormalD)
376     Вызывает mDepthAndNormalNx.LoadAligned(depthAndNormalNx)
377     Вызывает mDepthAndNormalNy.LoadAligned(depthAndNormalNy)
378     Вызывает mDepthAndNormalNz.LoadAligned(depthAndNormalNz)
380     Записывает в valid значение valid && (mDepthAndNormalD > SimdType::Zero())
383     Записывает в pixX значение pixXInt.ValueCast<float>()
384     Записывает в pixY значение pixYInt.ValueCast<float>()
385     Объявляет — const SimdType targetPtX = (mInvK(0, 0) * pixX + mInvK(0, 1) * pixY + mInvK(0, 2)) * mDepthAndNormalD;
386     Объявляет — const SimdType targetPtY = (mInvK(1, 0) * pixX + mInvK(1, 1) * pixY + mInvK(1, 2)) * mDepthAndNormalD;
387     Объявляет — const SimdType targetPtZ = (mInvK(2, 0) * pixX + mInvK(2, 1) * pixY + mInvK(2, 2)) * mDepthAndNormalD;
389     Записывает в targetPtsX[vID4] значение targetPtX
390     Записывает в targetPtsY[vID4] значение targetPtY
391     Записывает в targetPtsZ[vID4] значение targetPtZ
392     Записывает в targetNormalsX[vID4] значение mDepthAndNormalNx
393     Записывает в targetNormalsY[vID4] значение mDepthAndNormalNy
394     Записывает в targetNormalsZ[vID4] значение mDepthAndNormalNz
398     Объявляет — const SimdType normalCompatibilityWeight = (normalX * mDepthAndNormalNx + normalY * mDepthAndNormalNy + normalZ * mDepthAndNormalNz - mNormalIncompatibilityThreshold) * mNormalIncompatibilityMultiplier;
403     Объявляет — const SimdType squaredDistance = (targetPtX - vertexX).Square() + (targetPtY - vertexY).Square() + (targetPtZ - vertexZ).Square();
404     Объявляет — const SimdType distanceWeight = mDistanceMultiplier * (mDistanceThreshold - squaredDistance);
407     Записывает в valid значение valid && (normalCompatibilityWeight > SimdType::Zero())
408     Записывает в valid значение valid && (distanceWeight > SimdType::Zero())
409     Объявляет — SimdType weight = (distanceWeight * normalCompatibilityWeight).ConditionalMove(valid);
410     Записывает в weights[vID4] значение weight
412     Обновляет mTotalDistance операцией += с squaredDistance * weight
413     Обновляет mTotalWeight операцией += с weight
416   Записывает в distanceThreshold значение std::max<float>(minimumDistanceThresholdSquared, mTotalDistance.HorizontalSum() / mTotalWeight.HorizontalSum())
418   Вызывает mDistanceThreshold.Set(distanceThreshold)
419   Вызывает mDistanceMultiplier.Set(1.0f / distanceThreshold)
421   Если (iter > 0)
423     Объявляет — const QRigidMotion<float> deltaRigidMotion = SolveRigid(sampledPtsX.data(), sampledPtsY.data(), sampledPtsZ.data(), targetPtsX.data(), targetPtsY.data(), targetPtsZ.data(), targetNormalsX.data(), targetNormalsY.data(), targetNormalsZ.data(), weights.data(), static_cast<int>(numPaddedPts / SimdType::Size()), rigidMotion, /*outputDeltaTransform=*/true);
437     Записывает в rigidMotion.q значение (deltaRigidMotion.q * rigidMotion.q).normalized()
438     Обновляет rigidMotion.t операцией += с deltaRigidMotion.t
441     Если ((deltaRigidMotion.q.w() >= stoppingCriterionRotationW) && (deltaRigidMotion.t.norm() < stoppingCriterionTranslationNorm))
443       Выходит из ближайшего цикла или switch — break;
449 Записывает в rigidMotion.t значение rigidMotion.t - rigidMotion.q._transformVector(gravity)
452 Записывает в rigidMotion значение cameraRigidMotion.Inverse() * rigidMotion
454 Возвращает rigidMotion
```

<a id="sym-499951"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/RigidSolve.cpp, строка 6 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 6–75

```
16 Объявляет — Eigen::Quaternion<T> q = inputRigidMotion.q;
17 Объявляет — Eigen::Vector<T, 3> t = inputRigidMotion.t;
19 Объявляет — const Eigen::Matrix<T, 3, 3> rot = q.toRotationMatrix();
20 Объявляет — Eigen::Matrix<T, 6, 6> AtA = Eigen::Matrix<T, 6, 6>::Zero();
21 Объявляет — Eigen::Vector<T, 6> Atb = Eigen::Vector<T, 6>::Zero();
22 Цикл — for (std::ptrdiff_t vID = 0; vID < srcPts.cols(); ++vID)
24   Объявляет — const T weight = weights(vID);
25   Объявляет — const Eigen::Vector<T, 3> transformedSrcPt = rot * srcPts.col(vID);
26   Объявляет — const Eigen::Vector<T, 3> targetPt = targetPts.col(vID);
27   Объявляет — const Eigen::Vector<T, 3> targetNormal = targetNormals.col(vID);
31   Объявляет — const T b = -targetNormal.dot(transformedSrcPt + t - targetPt) * weight;
32   Объявляет — Eigen::Vector<T, 6> At;
34   Записывает в At[0] значение weight * (-T(2) * transformedSrcPt[2] * targetNormal[1] + T(2) * transformedSrcPt[1] * targetNormal[2])
35   Записывает в At[1] значение weight * (T(2) * transformedSrcPt[2] * targetNormal[0] - T(2) * transformedSrcPt[0] * targetNormal[2])
36   Записывает в At[2] значение weight * (-T(2) * transformedSrcPt[1] * targetNormal[0] + T(2) * transformedSrcPt[0] * targetNormal[1])
37   Записывает в At[3] значение weight * targetNormal[0]
38   Записывает в At[4] значение weight * targetNormal[1]
39   Записывает в At[5] значение weight * targetNormal[2]
40   Обновляет Atb операцией += с At * b
42   Обновляет AtA(0, 0) операцией += с At[0] * At[0]
43   Обновляет AtA(1, 0) операцией += с At[1] * At[0]
44   Обновляет AtA(2, 0) операцией += с At[2] * At[0]
45   Обновляет AtA(3, 0) операцией += с At[3] * At[0]
46   Обновляет AtA(4, 0) операцией += с At[4] * At[0]
47   Обновляет AtA(5, 0) операцией += с At[5] * At[0]
48   Обновляет AtA(1, 1) операцией += с At[1] * At[1]
49   Обновляет AtA(2, 1) операцией += с At[2] * At[1]
50   Обновляет AtA(3, 1) операцией += с At[3] * At[1]
51   Обновляет AtA(4, 1) операцией += с At[4] * At[1]
52   Обновляет AtA(5, 1) операцией += с At[5] * At[1]
53   Обновляет AtA(2, 2) операцией += с At[2] * At[2]
54   Обновляет AtA(3, 2) операцией += с At[3] * At[2]
55   Обновляет AtA(4, 2) операцией += с At[4] * At[2]
56   Обновляет AtA(5, 2) операцией += с At[5] * At[2]
57   Обновляет AtA(3, 3) операцией += с At[3] * At[3]
58   Обновляет AtA(4, 3) операцией += с At[4] * At[3]
59   Обновляет AtA(5, 3) операцией += с At[5] * At[3]
60   Обновляет AtA(4, 4) операцией += с At[4] * At[4]
61   Обновляет AtA(5, 4) операцией += с At[5] * At[4]
62   Обновляет AtA(5, 5) операцией += с At[5] * At[5]
64 Объявляет — const Eigen::Vector<T, 6> delta = Eigen::LDLT<Eigen::Matrix<T, 6, 6>, Eigen::Lower>(AtA).solve(Atb);
65 Если (outputDeltaTransform)
67   Возвращает QRigidMotion<T>{ Eigen::Quaternion<T>(T(1), delta[0], delta[1], delta[2]).normalized(), delta.segment(3, 3) }
69 Иначе
71   Записывает в q значение (Eigen::Quaternion<T>(T(1), delta[0], delta[1], delta[2]) * q).normalized()
72   Обновляет t операцией += с delta.segment(3, 3)
73   Возвращает QRigidMotion<T>{ q, t }
```

<a id="sym-499952"></a>

## SolveRigid

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/RigidSolve.cpp, строка 77 · prototype

```
QRigidMotion SolveRigid(const Eigen::Matrix<float,3,-1> & srcPts,const Eigen::Matrix<float,3,-1> & targetPts,const Eigen::Matrix<float,3,-1> & targetNormals,const Eigen::Vector<float,-1> & weights,const QRigidMotion<float> & inputRigidMotion,bool outputDeltaTransform)
```

Реализация для этой записи пока не установлена.

<a id="sym-499953"></a>

## SolveRigid

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/RigidSolve.cpp, строка 85 · prototype

```
QRigidMotion SolveRigid(const Eigen::Matrix<double,3,-1> & srcPts,const Eigen::Matrix<double,3,-1> & targetPts,const Eigen::Matrix<double,3,-1> & targetNormals,const Eigen::Vector<double,-1> & weights,const QRigidMotion<double> & inputRigidMotion,bool outputDeltaTransform)
```

Реализация для этой записи пока не установлена.

<a id="sym-499954"></a>

## SolveRigid

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/RigidSolve.cpp, строка 95 · function

```
QRigidMotion<T> SolveRigid(const Eigen::Matrix<T,3,-1> & srcPts,const Eigen::Matrix<T,3,-1> & targetPts,const Eigen::Matrix<T,3,-1> & targetNormals,const Eigen::Vector<T,-1> & weights,const Eigen::Vector<bool,6> & dimensionsToOptimize)
```

AST · строки 95–157

```
101 Объявляет — Eigen::Matrix<T, 6, 6> AtA = Eigen::Matrix<T, 6, 6>::Zero();
102 Объявляет — Eigen::Vector<T, 6> Atb = Eigen::Vector<T, 6>::Zero();
103 Цикл — for (std::ptrdiff_t vID = 0; vID < srcPts.cols(); ++vID)
105   Объявляет — const T weight = weights(vID);
106   Объявляет — const Eigen::Vector<T, 3> transformedSrcPt = srcPts.col(vID);
107   Объявляет — const Eigen::Vector<T, 3> targetPt = targetPts.col(vID);
108   Объявляет — const Eigen::Vector<T, 3> targetNormal = targetNormals.col(vID);
112   Объявляет — const T b = -targetNormal.dot(transformedSrcPt - targetPt) * weight;
113   Объявляет — Eigen::Vector<T, 6> At;
115   Записывает в At[0] значение weight * (-T(2) * transformedSrcPt[2] * targetNormal[1] + T(2) * transformedSrcPt[1] * targetNormal[2])
116   Записывает в At[1] значение weight * (T(2) * transformedSrcPt[2] * targetNormal[0] - T(2) * transformedSrcPt[0] * targetNormal[2])
117   Записывает в At[2] значение weight * (-T(2) * transformedSrcPt[1] * targetNormal[0] + T(2) * transformedSrcPt[0] * targetNormal[1])
118   Записывает в At[3] значение weight * targetNormal[0]
119   Записывает в At[4] значение weight * targetNormal[1]
120   Записывает в At[5] значение weight * targetNormal[2]
121   Обновляет Atb операцией += с At * b
123   Обновляет AtA(0, 0) операцией += с At[0] * At[0]
124   Обновляет AtA(1, 0) операцией += с At[1] * At[0]
125   Обновляет AtA(2, 0) операцией += с At[2] * At[0]
126   Обновляет AtA(3, 0) операцией += с At[3] * At[0]
127   Обновляет AtA(4, 0) операцией += с At[4] * At[0]
128   Обновляет AtA(5, 0) операцией += с At[5] * At[0]
129   Обновляет AtA(1, 1) операцией += с At[1] * At[1]
130   Обновляет AtA(2, 1) операцией += с At[2] * At[1]
131   Обновляет AtA(3, 1) операцией += с At[3] * At[1]
132   Обновляет AtA(4, 1) операцией += с At[4] * At[1]
133   Обновляет AtA(5, 1) операцией += с At[5] * At[1]
134   Обновляет AtA(2, 2) операцией += с At[2] * At[2]
135   Обновляет AtA(3, 2) операцией += с At[3] * At[2]
136   Обновляет AtA(4, 2) операцией += с At[4] * At[2]
137   Обновляет AtA(5, 2) операцией += с At[5] * At[2]
138   Обновляет AtA(3, 3) операцией += с At[3] * At[3]
139   Обновляет AtA(4, 3) операцией += с At[4] * At[3]
140   Обновляет AtA(5, 3) операцией += с At[5] * At[3]
141   Обновляет AtA(4, 4) операцией += с At[4] * At[4]
142   Обновляет AtA(5, 4) операцией += с At[5] * At[4]
143   Обновляет AtA(5, 5) операцией += с At[5] * At[5]
145 Цикл — for (int i = 0; i < 6; ++i)
147   Если (!dimensionsToOptimize[i])
149     Вызывает AtA.row(i).setZero()
150     Вызывает AtA.col(i).setZero()
151     Записывает в Atb[i] значение 0
152     Записывает в AtA(i, i) значение 1
155 Объявляет — const Eigen::Vector<T, 6> delta = Eigen::LDLT<Eigen::Matrix<T, 6, 6>, Eigen::Lower>(AtA).solve(Atb);
156 Возвращает QRigidMotion<T>{ Eigen::Quaternion<T>(T(1), delta[0], delta[1], delta[2]).normalized(), delta.segment(3, 3) }
```

<a id="sym-499955"></a>

## SolveRigid

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/RigidSolve.cpp, строка 159 · prototype

```
QRigidMotion SolveRigid(const Eigen::Matrix<float,3,-1> & srcPts,const Eigen::Matrix<float,3,-1> & targetPts,const Eigen::Matrix<float,3,-1> & targetNormals,const Eigen::Vector<float,-1> & weights,const Eigen::Vector<bool,6> & dimensionsToOptimize)
```

Реализация для этой записи пока не установлена.

<a id="sym-499956"></a>

## SolveRigid

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/RigidSolve.cpp, строка 166 · prototype

```
QRigidMotion SolveRigid(const Eigen::Matrix<double,3,-1> & srcPts,const Eigen::Matrix<double,3,-1> & targetPts,const Eigen::Matrix<double,3,-1> & targetNormals,const Eigen::Vector<double,-1> & weights,const Eigen::Vector<bool,6> & dimensionsToOptimize)
```

Реализация для этой записи пока не установлена.

<a id="sym-499957"></a>

## SolveRigid

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/RigidSolve.cpp, строка 174 · function

```
QRigidMotion<float> SolveRigid(const SimdType * srcPtsX,const SimdType * srcPtsY,const SimdType * srcPtsZ,const SimdType * targetPtsX,const SimdType * targetPtsY,const SimdType * targetPtsZ,const SimdType * targetNormalsX,const SimdType * targetNormalsY,const SimdType * targetNormalsZ,const SimdType * weights,const int numSimdElements,const QRigidMotion<float> & inputRigidMotion,bool outputDeltaTransform)
```

AST · строки 174–344

```
188 Объявляет — Eigen::Quaternion<float> q = inputRigidMotion.q;
189 Объявляет — Eigen::Vector<float, 3> t = inputRigidMotion.t;
193 Объявляет — SimdType mAtA_vec[21]{};
194 Объявляет — SimdType mAtb[6]{};
195 Цикл — for (int k = 0; k < 21; ++k)
197   Вызывает mAtA_vec[k].SetZero()
199 Цикл — for (int k = 0; k < 6; ++k)
201   Вызывает mAtb[k].SetZero()
204 Объявляет — const Eigen::Matrix<float, 3, 3> rot = q.toRotationMatrix();
205 Объявляет — SimdType mRot[3][3]{};
206 Цикл — for (int k = 0; k < 3; ++k)
208   Цикл — for (int j = 0; j < 3; ++j)
210     Вызывает mRot[k][j].Set(rot(k, j))
213 Объявляет — SimdType mT[3]{};
214 Вызывает mT[0].Set(t[0])
215 Вызывает mT[1].Set(t[1])
216 Вызывает mT[2].Set(t[2])
219 Объявляет — SimdType mAt[6]{};
221 Объявляет — SimdType mTwo{};
222 Вызывает mTwo.Set(2.0f)
224 Цикл — for (int vID = 0; vID < numSimdElements; ++vID)
227   Объявляет — const SimdType srcX = srcPtsX[vID];
228   Объявляет — const SimdType srcY = srcPtsY[vID];
229   Объявляет — const SimdType srcZ = srcPtsZ[vID];
231   Объявляет — SimdType ptX = mRot[0][0] * srcX;
232   Записывает в ptX значение ptX + mRot[0][1] * srcY
233   Записывает в ptX значение ptX + mRot[0][2] * srcZ
235   Объявляет — SimdType ptY = mRot[1][0] * srcX;
236   Записывает в ptY значение ptY + mRot[1][1] * srcY
237   Записывает в ptY значение ptY + mRot[1][2] * srcZ
239   Объявляет — SimdType ptZ = mRot[2][0] * srcX;
240   Записывает в ptZ значение ptZ + mRot[2][1] * srcY
241   Записывает в ptZ значение ptZ + mRot[2][2] * srcZ
244   Объявляет — const SimdType targetX = targetPtsX[vID];
245   Объявляет — const SimdType targetY = targetPtsY[vID];
246   Объявляет — const SimdType targetZ = targetPtsZ[vID];
249   Объявляет — const SimdType targetNormalX = targetNormalsX[vID];
250   Объявляет — const SimdType targetNormalY = targetNormalsY[vID];
251   Объявляет — const SimdType targetNormalZ = targetNormalsZ[vID];
253   Объявляет — const SimdType weight = weights[vID];
260   Объявляет — SimdType b = targetNormalX * (targetX - ptX - mT[0]);
261   Записывает в b значение b + targetNormalY * (targetY - ptY - mT[1])
262   Записывает в b значение b + targetNormalZ * (targetZ - ptZ - mT[2])
263   Записывает в b значение b * weight
272   Записывает в mAt[0] значение weight * (ptY * mTwo * targetNormalZ - ptZ * mTwo * targetNormalY)
273   Записывает в mAt[1] значение weight * (ptZ * mTwo * targetNormalX - ptX * mTwo * targetNormalZ)
274   Записывает в mAt[2] значение weight * (ptX * mTwo * targetNormalY - ptY * mTwo * targetNormalX)
275   Записывает в mAt[3] значение weight * targetNormalX
276   Записывает в mAt[4] значение weight * targetNormalY
277   Записывает в mAt[5] значение weight * targetNormalZ
280   Записывает в mAtb[0] значение mAtb[0] + mAt[0] * b
281   Записывает в mAtb[1] значение mAtb[1] + mAt[1] * b
282   Записывает в mAtb[2] значение mAtb[2] + mAt[2] * b
283   Записывает в mAtb[3] значение mAtb[3] + mAt[3] * b
284   Записывает в mAtb[4] значение mAtb[4] + mAt[4] * b
285   Записывает в mAtb[5] значение mAtb[5] + mAt[5] * b
293   Записывает в mAtA_vec[0] значение mAtA_vec[0] + mAt[0] * mAt[0]
294   Записывает в mAtA_vec[1] значение mAtA_vec[1] + mAt[1] * mAt[0]
295   Записывает в mAtA_vec[2] значение mAtA_vec[2] + mAt[2] * mAt[0]
296   Записывает в mAtA_vec[3] значение mAtA_vec[3] + mAt[3] * mAt[0]
297   Записывает в mAtA_vec[4] значение mAtA_vec[4] + mAt[4] * mAt[0]
298   Записывает в mAtA_vec[5] значение mAtA_vec[5] + mAt[5] * mAt[0]
299   Записывает в mAtA_vec[6] значение mAtA_vec[6] + mAt[1] * mAt[1]
300   Записывает в mAtA_vec[7] значение mAtA_vec[7] + mAt[2] * mAt[1]
301   Записывает в mAtA_vec[8] значение mAtA_vec[8] + mAt[3] * mAt[1]
302   Записывает в mAtA_vec[9] значение mAtA_vec[9] + mAt[4] * mAt[1]
303   Записывает в mAtA_vec[10] значение mAtA_vec[10] + mAt[5] * mAt[1]
304   Записывает в mAtA_vec[11] значение mAtA_vec[11] + mAt[2] * mAt[2]
305   Записывает в mAtA_vec[12] значение mAtA_vec[12] + mAt[3] * mAt[2]
306   Записывает в mAtA_vec[13] значение mAtA_vec[13] + mAt[4] * mAt[2]
307   Записывает в mAtA_vec[14] значение mAtA_vec[14] + mAt[5] * mAt[2]
308   Записывает в mAtA_vec[15] значение mAtA_vec[15] + mAt[3] * mAt[3]
309   Записывает в mAtA_vec[16] значение mAtA_vec[16] + mAt[4] * mAt[3]
310   Записывает в mAtA_vec[17] значение mAtA_vec[17] + mAt[5] * mAt[3]
311   Записывает в mAtA_vec[18] значение mAtA_vec[18] + mAt[4] * mAt[4]
312   Записывает в mAtA_vec[19] значение mAtA_vec[19] + mAt[5] * mAt[4]
313   Записывает в mAtA_vec[20] значение mAtA_vec[20] + mAt[5] * mAt[5]
316 Объявляет — Eigen::Matrix<float, 6, 6> AtA = Eigen::Matrix<float, 6, 6>::Zero();
318 Объявляет — int count = 0;
319 Цикл — for (int k = 0; k < 6; ++k)
321   Цикл — for (int j = k; j < 6; ++j)
323     Записывает в AtA(j, k) значение mAtA_vec[count++].HorizontalSum()
327 Объявляет — Eigen::Vector<float, 6> Atb;
328 Цикл — for (int k = 0; k < 6; ++k)
330   Записывает в Atb[k] значение mAtb[k].HorizontalSum()
333 Объявляет — const Eigen::Vector<float, 6> delta = Eigen::LDLT<Eigen::Matrix<float, 6, 6>, Eigen::Lower>(AtA).solve(Atb);
334 Если (outputDeltaTransform)
336   Возвращает QRigidMotion<float>{ Eigen::Quaternion<float>(float(1), delta[0], delta[1], delta[2]).normalized(), delta.segment(3, 3) }
338 Иначе
340   Записывает в q значение (Eigen::Quaternion<float>(float(1), delta[0], delta[1], delta[2]) * q).normalized()
341   Обновляет t операцией += с delta.segment(3, 3)
342   Возвращает QRigidMotion<float>{ q, t }
```

<a id="sym-499958"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/RotationManifold.cpp, строка 6 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 6–29

```
16 Объявляет — const Eigen::JacobiSVD<Eigen::Matrix<T, SIZE, SIZE>> svd(M, Eigen::ComputeFullU | Eigen::ComputeFullV);
17 Если (svd.matrixU().determinant() * svd.matrixV().determinant() < 0)
20   Объявляет — Eigen::DiagonalMatrix<T, SIZE> diag;
21   Вызывает diag.setIdentity()
22   Записывает в diag.diagonal().coeffRef(SIZE - 1) значение T(-1)
23   Возвращает svd.matrixU() * diag * svd.matrixV().transpose()
25 Иначе
27   Возвращает svd.matrixU() * svd.matrixV().transpose()
```

<a id="sym-499959"></a>

## ProjectToClosestRotationMatrix

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/RotationManifold.cpp, строка 31 · prototype

```
Eigen::Matrix ProjectToClosestRotationMatrix(const Eigen::Matrix<float,2,2> & M)
```

Реализация для этой записи пока не установлена.

<a id="sym-499960"></a>

## ProjectToClosestRotationMatrix

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/RotationManifold.cpp, строка 32 · prototype

```
Eigen::Matrix ProjectToClosestRotationMatrix(const Eigen::Matrix<float,3,3> & M)
```

Реализация для этой записи пока не установлена.

<a id="sym-499961"></a>

## ProjectToClosestRotationMatrix

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/RotationManifold.cpp, строка 33 · prototype

```
Eigen::Matrix ProjectToClosestRotationMatrix(const Eigen::Matrix<double,2,2> & M)
```

Реализация для этой записи пока не установлена.

<a id="sym-499962"></a>

## ProjectToClosestRotationMatrix

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/RotationManifold.cpp, строка 34 · prototype

```
Eigen::Matrix ProjectToClosestRotationMatrix(const Eigen::Matrix<double,3,3> & M)
```

Реализация для этой записи пока не установлена.

<a id="sym-499963"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/SnapConfig.cpp, строка 5 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 5–55

```
10 Если (!element.IsObject())
12   Вызывает LOG_ERROR("snap_config json is not an object")
13   Возвращает false
16 Объявляет — const auto& snapConfigMap = element.Object();
18 Если (snapConfigMap.contains("source_mesh") && snapConfigMap.at("source_mesh").IsString())
20   Записывает в sourceMesh значение snapConfigMap.at("source_mesh").Get<std::string>()
22 Иначе
24   Вызывает LOG_ERROR("Failed to find snap config source_mesh parameter")
25   Возвращает false
28 Если (snapConfigMap.contains("source_verts") && snapConfigMap.at("source_verts").IsArray())
30   Записывает в sourceVertexIndices значение snapConfigMap.at("source_verts").Get<std::vector<int>>()
32 Иначе
34   Вызывает LOG_ERROR("Failed to find snap config source_verts parameter")
35   Возвращает false
38 Если (snapConfigMap.contains("target_verts") && snapConfigMap.at("target_verts").IsArray())
40   Записывает в targetVertexIndices значение snapConfigMap.at("target_verts").Get<std::vector<int>>()
42   Если (targetVertexIndices.size() != sourceVertexIndices.size())
44     Вызывает LOG_ERROR("source_verts and target_verts must contain the same number of indices")
45     Возвращает false
48 Иначе
50   Вызывает LOG_ERROR("Failed to find snap config target_verts parameter")
51   Возвращает false
54 Возвращает true
```

<a id="sym-499964"></a>

## SnapConfig::IsValid

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/SnapConfig.cpp, строка 59 · function

```
bool SnapConfig::IsValid(const Eigen::Matrix<T,3,-1> & sourceVertices,const Eigen::Matrix<T,3,-1> & targetVertices) const
```

AST · строки 59–78

```
61 Перебор — for (const auto& srcVertexInd : sourceVertexIndices)
63   Если (srcVertexInd < 0 || srcVertexInd >= sourceVertices.cols())
65     Возвращает false
69 Перебор — for (const auto& targetVertexInd : targetVertexIndices)
71   Если (targetVertexInd < 0 || targetVertexInd >= targetVertices.cols())
73     Возвращает false
77 Возвращает true
```

<a id="sym-499965"></a>

## SnapConfig::Apply

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/SnapConfig.cpp, строка 82 · function

```
void SnapConfig::Apply(const Eigen::Matrix<T,3,-1> & sourceVertices,Eigen::Matrix<T,3,-1> & targetVertices) const
```

AST · строки 82–93

```
84 Если (!IsValid(sourceVertices, targetVertices))
86   Вызывает CARBON_CRITICAL("SnapConfig is not compatible with the supplied sourceVertices and TargetVertices")
89 Цикл — for (size_t v = 0; v < sourceVertexIndices.size(); ++v)
91   Записывает в targetVertices.col(targetVertexIndices[v]) значение sourceVertices.col(sourceVertexIndices[v])
```

<a id="sym-499966"></a>

## SnapConfig::WriteJson

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/SnapConfig.cpp, строка 96 · function

```
void SnapConfig::WriteJson(JsonElement & json) const
```

AST · строки 96–116

```
98 Объявляет — JsonElement snapConfigJson(JsonElement::JsonType::Object);
99 Вызывает snapConfigJson.Insert("source_mesh", JsonElement(sourceMesh))
101 Объявляет — JsonElement sourceVertexIndicesJson(JsonElement::JsonType::Array);
102 Перебор — for (const auto& ind : sourceVertexIndices)
104   Вызывает sourceVertexIndicesJson.Append(JsonElement(ind))
106 Вызывает snapConfigJson.Insert("source_verts", std::move(sourceVertexIndicesJson))
108 Объявляет — JsonElement targetVertexIndicesJson(JsonElement::JsonType::Array);
109 Перебор — for (const auto& ind : targetVertexIndices)
111   Вызывает targetVertexIndicesJson.Append(JsonElement(ind))
113 Вызывает snapConfigJson.Insert("target_verts", std::move(targetVertexIndicesJson))
115 Вызывает json.Insert("snap_config", std::move(snapConfigJson))
```

<a id="sym-499967"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/SubdivisionMesh.cpp, строка 6 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 6–17

```
11 Записывает в m_stencilWeights значение stencilWeights
12 Записывает в m_subdivisionMesh значение subdivisionTopology
13 Записывает в m_triangulatedSubdivisionMesh значение m_subdivisionMesh
14 Вызывает m_triangulatedSubdivisionMesh.Triangulate()
15 Вызывает m_triangulatedSubdivisionMesh.CalculateVertexNormals()
16 Вызывает m_subdivisionMesh.SetVertexNormals(m_triangulatedSubdivisionMesh.VertexNormals())
```

<a id="sym-499968"></a>

## SubdivisionMesh::SetBaseMesh

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/SubdivisionMesh.cpp, строка 21 · function

```
void SubdivisionMesh::SetBaseMesh(const Mesh<T> & mesh)
```

AST · строки 21–24

```
23 Вызывает SetBaseVertices(mesh.Vertices())
```

<a id="sym-499969"></a>

## SubdivisionMesh::SetBaseVertices

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/SubdivisionMesh.cpp, строка 27 · function

```
void SubdivisionMesh::SetBaseVertices(const Eigen::Matrix<T,3,-1> & vertices)
```

AST · строки 27–37

```
29 Объявляет — Eigen::Matrix<T, 3, -1> newVertices = Eigen::Matrix<T, 3, -1>::Zero(3, m_subdivisionMesh.NumVertices());
30 Перебор — for (const auto& [subdiv_vID, base_vID, weight] : m_stencilWeights)
31   Обновляет newVertices.col(subdiv_vID) операцией += с weight * vertices.col(base_vID)
33 Вызывает m_triangulatedSubdivisionMesh.SetVertices(newVertices)
34 Вызывает m_triangulatedSubdivisionMesh.CalculateVertexNormals()
35 Вызывает m_subdivisionMesh.SetVertices(newVertices)
36 Вызывает m_subdivisionMesh.SetVertexNormals(m_triangulatedSubdivisionMesh.VertexNormals())
```

<a id="sym-499970"></a>

## SubdivisionMesh::EvaluateMesh

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/SubdivisionMesh.cpp, строка 40 · function

```
Mesh<T> SubdivisionMesh::EvaluateMesh(Eigen::VectorX<T> vertexDisplacements) const
```

AST · строки 40–57

```
42 Объявляет — Mesh<T> newMesh = m_subdivisionMesh;
43 Объявляет — const bool hasDisplacements = (vertexDisplacements.size() > 0);
44 Если (hasDisplacements)
45   Объявляет — Eigen::Matrix<T, 3, -1> newVertices = m_subdivisionMesh.Vertices();
46   Цикл — for (int vID = 0; vID < m_triangulatedSubdivisionMesh.NumVertices(); ++vID)
47     Обновляет newVertices.col(vID) операцией += с vertexDisplacements[vID] * m_subdivisionMesh.VertexNormals().col(vID)
49   Объявляет — Mesh<T> triangulatedNewMesh = m_triangulatedSubdivisionMesh;
50   Вызывает triangulatedNewMesh.SetVertices(newVertices)
51   Вызывает triangulatedNewMesh.CalculateVertexNormals()
52   Вызывает newMesh.SetVertices(newVertices)
53   Вызывает newMesh.SetVertexNormals(triangulatedNewMesh.VertexNormals())
56 Возвращает newMesh
```

<a id="sym-499971"></a>

## SubdivisionMesh::EvaluateWeights

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/SubdivisionMesh.cpp, строка 60 · function

```
Eigen::VectorX<T> SubdivisionMesh::EvaluateWeights(const Eigen::VectorX<T> & baseWeights) const
```

AST · строки 60–67

```
62 Объявляет — Eigen::VectorX<T> weights = Eigen::VectorX<T>::Zero(m_subdivisionMesh.NumVertices());
63 Перебор — for (const auto& [subdiv_vID, base_vID, weight] : m_stencilWeights)
64   Обновляет weights[subdiv_vID] операцией += с weight * baseWeights[base_vID]
66 Возвращает weights
```

<a id="sym-499972"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/TetConstraints.cpp, строка 8 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 8–171

```
13 Объявляет — Eigen::Matrix<T, 3, 3> S;
14 Объявляет — const Eigen::JacobiSVD<Eigen::Matrix<T, 3, 3>> svd(F, Eigen::ComputeFullU | Eigen::ComputeFullV);
15 Объявляет — const T det = F.determinant();
16 Если (det < 0)
18   Записывает в R значение svd.matrixU() * Eigen::Vector<T, 3>(1, 1, -1).asDiagonal() * svd.matrixV().transpose()
20 Иначе
22   Записывает в R значение svd.matrixU() * svd.matrixV().transpose()
25 Если (dRdF)
27   Если (det < 0)
29     Записывает в S значение svd.matrixV() * Eigen::Vector<T, 3>(1, 1, -1).asDiagonal() * svd.singularValues().asDiagonal() * svd.matrixV().transpose()
31   Иначе
33     Записывает в S значение svd.matrixV() * svd.singularValues().asDiagonal() * svd.matrixV().transpose()
36   Объявляет — const Eigen::Matrix<T, 3, 3> D = S.trace() * Eigen::Matrix<T, 3, 3>::Identity() - S;
37   Объявляет — Eigen::Matrix<T, 3, 3> Dinv;
38   Если (D.determinant() != 0)
40     Записывает в Dinv значение D.inverse()
42   Иначе
44     Записывает в Dinv значение Eigen::Matrix<T, 3, 3>::Zero()
89   Записывает в (*dRdF)(0, 0) значение +R(0, 2) * Dinv(1, 1) * R(0, 2) - R(0, 2) * Dinv(1, 2) * R(0, 1) - R(0, 1) * Dinv(2, 1) * R(0, 2) + R(0, 1) * Dinv(2, 2) * R(0, 1)
90   Записывает в (*dRdF)(0, 1) значение +R(0, 2) * Dinv(1, 1) * R(1, 2) - R(0, 2) * Dinv(1, 2) * R(1, 1) - R(0, 1) * Dinv(2, 1) * R(1, 2) + R(0, 1) * Dinv(2, 2) * R(1, 1)
91   Записывает в (*dRdF)(0, 2) значение +R(0, 2) * Dinv(1, 1) * R(2, 2) - R(0, 2) * Dinv(1, 2) * R(2, 1) - R(0, 1) * Dinv(2, 1) * R(2, 2) + R(0, 1) * Dinv(2, 2) * R(2, 1)
92   Записывает в (*dRdF)(0, 3) значение -R(0, 2) * Dinv(1, 0) * R(0, 2) + R(0, 2) * Dinv(1, 2) * R(0, 0) + R(0, 1) * Dinv(2, 0) * R(0, 2) - R(0, 1) * Dinv(2, 2) * R(0, 0)
93   Записывает в (*dRdF)(0, 4) значение -R(0, 2) * Dinv(1, 0) * R(1, 2) + R(0, 2) * Dinv(1, 2) * R(1, 0) + R(0, 1) * Dinv(2, 0) * R(1, 2) - R(0, 1) * Dinv(2, 2) * R(1, 0)
94   Записывает в (*dRdF)(0, 5) значение -R(0, 2) * Dinv(1, 0) * R(2, 2) + R(0, 2) * Dinv(1, 2) * R(2, 0) + R(0, 1) * Dinv(2, 0) * R(2, 2) - R(0, 1) * Dinv(2, 2) * R(2, 0)
95   Записывает в (*dRdF)(0, 6) значение +R(0, 2) * Dinv(1, 0) * R(0, 1) - R(0, 2) * Dinv(1, 1) * R(0, 0) - R(0, 1) * Dinv(2, 0) * R(0, 1) + R(0, 1) * Dinv(2, 1) * R(0, 0)
96   Записывает в (*dRdF)(0, 7) значение +R(0, 2) * Dinv(1, 0) * R(1, 1) - R(0, 2) * Dinv(1, 1) * R(1, 0) - R(0, 1) * Dinv(2, 0) * R(1, 1) + R(0, 1) * Dinv(2, 1) * R(1, 0)
97   Записывает в (*dRdF)(0, 8) значение +R(0, 2) * Dinv(1, 0) * R(2, 1) - R(0, 2) * Dinv(1, 1) * R(2, 0) - R(0, 1) * Dinv(2, 0) * R(2, 1) + R(0, 1) * Dinv(2, 1) * R(2, 0)
98   Записывает в (*dRdF)(1, 0) значение +R(1, 2) * Dinv(1, 1) * R(0, 2) - R(1, 2) * Dinv(1, 2) * R(0, 1) - R(1, 1) * Dinv(2, 1) * R(0, 2) + R(1, 1) * Dinv(2, 2) * R(0, 1)
99   Записывает в (*dRdF)(1, 1) значение +R(1, 2) * Dinv(1, 1) * R(1, 2) - R(1, 2) * Dinv(1, 2) * R(1, 1) - R(1, 1) * Dinv(2, 1) * R(1, 2) + R(1, 1) * Dinv(2, 2) * R(1, 1)
100   Записывает в (*dRdF)(1, 2) значение +R(1, 2) * Dinv(1, 1) * R(2, 2) - R(1, 2) * Dinv(1, 2) * R(2, 1) - R(1, 1) * Dinv(2, 1) * R(2, 2) + R(1, 1) * Dinv(2, 2) * R(2, 1)
101   Записывает в (*dRdF)(1, 3) значение -R(1, 2) * Dinv(1, 0) * R(0, 2) + R(1, 2) * Dinv(1, 2) * R(0, 0) + R(1, 1) * Dinv(2, 0) * R(0, 2) - R(1, 1) * Dinv(2, 2) * R(0, 0)
102   Записывает в (*dRdF)(1, 4) значение -R(1, 2) * Dinv(1, 0) * R(1, 2) + R(1, 2) * Dinv(1, 2) * R(1, 0) + R(1, 1) * Dinv(2, 0) * R(1, 2) - R(1, 1) * Dinv(2, 2) * R(1, 0)
103   Записывает в (*dRdF)(1, 5) значение -R(1, 2) * Dinv(1, 0) * R(2, 2) + R(1, 2) * Dinv(1, 2) * R(2, 0) + R(1, 1) * Dinv(2, 0) * R(2, 2) - R(1, 1) * Dinv(2, 2) * R(2, 0)
104   Записывает в (*dRdF)(1, 6) значение +R(1, 2) * Dinv(1, 0) * R(0, 1) - R(1, 2) * Dinv(1, 1) * R(0, 0) - R(1, 1) * Dinv(2, 0) * R(0, 1) + R(1, 1) * Dinv(2, 1) * R(0, 0)
105   Записывает в (*dRdF)(1, 7) значение +R(1, 2) * Dinv(1, 0) * R(1, 1) - R(1, 2) * Dinv(1, 1) * R(1, 0) - R(1, 1) * Dinv(2, 0) * R(1, 1) + R(1, 1) * Dinv(2, 1) * R(1, 0)
106   Записывает в (*dRdF)(1, 8) значение +R(1, 2) * Dinv(1, 0) * R(2, 1) - R(1, 2) * Dinv(1, 1) * R(2, 0) - R(1, 1) * Dinv(2, 0) * R(2, 1) + R(1, 1) * Dinv(2, 1) * R(2, 0)
107   Записывает в (*dRdF)(2, 0) значение +R(2, 2) * Dinv(1, 1) * R(0, 2) - R(2, 2) * Dinv(1, 2) * R(0, 1) - R(2, 1) * Dinv(2, 1) * R(0, 2) + R(2, 1) * Dinv(2, 2) * R(0, 1)
108   Записывает в (*dRdF)(2, 1) значение +R(2, 2) * Dinv(1, 1) * R(1, 2) - R(2, 2) * Dinv(1, 2) * R(1, 1) - R(2, 1) * Dinv(2, 1) * R(1, 2) + R(2, 1) * Dinv(2, 2) * R(1, 1)
109   Записывает в (*dRdF)(2, 2) значение +R(2, 2) * Dinv(1, 1) * R(2, 2) - R(2, 2) * Dinv(1, 2) * R(2, 1) - R(2, 1) * Dinv(2, 1) * R(2, 2) + R(2, 1) * Dinv(2, 2) * R(2, 1)
110   Записывает в (*dRdF)(2, 3) значение -R(2, 2) * Dinv(1, 0) * R(0, 2) + R(2, 2) * Dinv(1, 2) * R(0, 0) + R(2, 1) * Dinv(2, 0) * R(0, 2) - R(2, 1) * Dinv(2, 2) * R(0, 0)
111   Записывает в (*dRdF)(2, 4) значение -R(2, 2) * Dinv(1, 0) * R(1, 2) + R(2, 2) * Dinv(1, 2) * R(1, 0) + R(2, 1) * Dinv(2, 0) * R(1, 2) - R(2, 1) * Dinv(2, 2) * R(1, 0)
112   Записывает в (*dRdF)(2, 5) значение -R(2, 2) * Dinv(1, 0) * R(2, 2) + R(2, 2) * Dinv(1, 2) * R(2, 0) + R(2, 1) * Dinv(2, 0) * R(2, 2) - R(2, 1) * Dinv(2, 2) * R(2, 0)
113   Записывает в (*dRdF)(2, 6) значение +R(2, 2) * Dinv(1, 0) * R(0, 1) - R(2, 2) * Dinv(1, 1) * R(0, 0) - R(2, 1) * Dinv(2, 0) * R(0, 1) + R(2, 1) * Dinv(2, 1) * R(0, 0)
114   Записывает в (*dRdF)(2, 7) значение +R(2, 2) * Dinv(1, 0) * R(1, 1) - R(2, 2) * Dinv(1, 1) * R(1, 0) - R(2, 1) * Dinv(2, 0) * R(1, 1) + R(2, 1) * Dinv(2, 1) * R(1, 0)
115   Записывает в (*dRdF)(2, 8) значение +R(2, 2) * Dinv(1, 0) * R(2, 1) - R(2, 2) * Dinv(1, 1) * R(2, 0) - R(2, 1) * Dinv(2, 0) * R(2, 1) + R(2, 1) * Dinv(2, 1) * R(2, 0)
116   Записывает в (*dRdF)(3, 0) значение -R(0, 2) * Dinv(0, 1) * R(0, 2) + R(0, 2) * Dinv(0, 2) * R(0, 1) + R(0, 0) * Dinv(2, 1) * R(0, 2) - R(0, 0) * Dinv(2, 2) * R(0, 1)
117   Записывает в (*dRdF)(3, 1) значение -R(0, 2) * Dinv(0, 1) * R(1, 2) + R(0, 2) * Dinv(0, 2) * R(1, 1) + R(0, 0) * Dinv(2, 1) * R(1, 2) - R(0, 0) * Dinv(2, 2) * R(1, 1)
118   Записывает в (*dRdF)(3, 2) значение -R(0, 2) * Dinv(0, 1) * R(2, 2) + R(0, 2) * Dinv(0, 2) * R(2, 1) + R(0, 0) * Dinv(2, 1) * R(2, 2) - R(0, 0) * Dinv(2, 2) * R(2, 1)
119   Записывает в (*dRdF)(3, 3) значение +R(0, 2) * Dinv(0, 0) * R(0, 2) - R(0, 2) * Dinv(0, 2) * R(0, 0) - R(0, 0) * Dinv(2, 0) * R(0, 2) + R(0, 0) * Dinv(2, 2) * R(0, 0)
120   Записывает в (*dRdF)(3, 4) значение +R(0, 2) * Dinv(0, 0) * R(1, 2) - R(0, 2) * Dinv(0, 2) * R(1, 0) - R(0, 0) * Dinv(2, 0) * R(1, 2) + R(0, 0) * Dinv(2, 2) * R(1, 0)
121   Записывает в (*dRdF)(3, 5) значение +R(0, 2) * Dinv(0, 0) * R(2, 2) - R(0, 2) * Dinv(0, 2) * R(2, 0) - R(0, 0) * Dinv(2, 0) * R(2, 2) + R(0, 0) * Dinv(2, 2) * R(2, 0)
122   Записывает в (*dRdF)(3, 6) значение -R(0, 2) * Dinv(0, 0) * R(0, 1) + R(0, 2) * Dinv(0, 1) * R(0, 0) + R(0, 0) * Dinv(2, 0) * R(0, 1) - R(0, 0) * Dinv(2, 1) * R(0, 0)
123   Записывает в (*dRdF)(3, 7) значение -R(0, 2) * Dinv(0, 0) * R(1, 1) + R(0, 2) * Dinv(0, 1) * R(1, 0) + R(0, 0) * Dinv(2, 0) * R(1, 1) - R(0, 0) * Dinv(2, 1) * R(1, 0)
124   Записывает в (*dRdF)(3, 8) значение -R(0, 2) * Dinv(0, 0) * R(2, 1) + R(0, 2) * Dinv(0, 1) * R(2, 0) + R(0, 0) * Dinv(2, 0) * R(2, 1) - R(0, 0) * Dinv(2, 1) * R(2, 0)
125   Записывает в (*dRdF)(4, 0) значение -R(1, 2) * Dinv(0, 1) * R(0, 2) + R(1, 2) * Dinv(0, 2) * R(0, 1) + R(1, 0) * Dinv(2, 1) * R(0, 2) - R(1, 0) * Dinv(2, 2) * R(0, 1)
126   Записывает в (*dRdF)(4, 1) значение -R(1, 2) * Dinv(0, 1) * R(1, 2) + R(1, 2) * Dinv(0, 2) * R(1, 1) + R(1, 0) * Dinv(2, 1) * R(1, 2) - R(1, 0) * Dinv(2, 2) * R(1, 1)
127   Записывает в (*dRdF)(4, 2) значение -R(1, 2) * Dinv(0, 1) * R(2, 2) + R(1, 2) * Dinv(0, 2) * R(2, 1) + R(1, 0) * Dinv(2, 1) * R(2, 2) - R(1, 0) * Dinv(2, 2) * R(2, 1)
128   Записывает в (*dRdF)(4, 3) значение +R(1, 2) * Dinv(0, 0) * R(0, 2) - R(1, 2) * Dinv(0, 2) * R(0, 0) - R(1, 0) * Dinv(2, 0) * R(0, 2) + R(1, 0) * Dinv(2, 2) * R(0, 0)
129   Записывает в (*dRdF)(4, 4) значение +R(1, 2) * Dinv(0, 0) * R(1, 2) - R(1, 2) * Dinv(0, 2) * R(1, 0) - R(1, 0) * Dinv(2, 0) * R(1, 2) + R(1, 0) * Dinv(2, 2) * R(1, 0)
130   Записывает в (*dRdF)(4, 5) значение +R(1, 2) * Dinv(0, 0) * R(2, 2) - R(1, 2) * Dinv(0, 2) * R(2, 0) - R(1, 0) * Dinv(2, 0) * R(2, 2) + R(1, 0) * Dinv(2, 2) * R(2, 0)
131   Записывает в (*dRdF)(4, 6) значение -R(1, 2) * Dinv(0, 0) * R(0, 1) + R(1, 2) * Dinv(0, 1) * R(0, 0) + R(1, 0) * Dinv(2, 0) * R(0, 1) - R(1, 0) * Dinv(2, 1) * R(0, 0)
132   Записывает в (*dRdF)(4, 7) значение -R(1, 2) * Dinv(0, 0) * R(1, 1) + R(1, 2) * Dinv(0, 1) * R(1, 0) + R(1, 0) * Dinv(2, 0) * R(1, 1) - R(1, 0) * Dinv(2, 1) * R(1, 0)
133   Записывает в (*dRdF)(4, 8) значение -R(1, 2) * Dinv(0, 0) * R(2, 1) + R(1, 2) * Dinv(0, 1) * R(2, 0) + R(1, 0) * Dinv(2, 0) * R(2, 1) - R(1, 0) * Dinv(2, 1) * R(2, 0)
134   Записывает в (*dRdF)(5, 0) значение -R(2, 2) * Dinv(0, 1) * R(0, 2) + R(2, 2) * Dinv(0, 2) * R(0, 1) + R(2, 0) * Dinv(2, 1) * R(0, 2) - R(2, 0) * Dinv(2, 2) * R(0, 1)
135   Записывает в (*dRdF)(5, 1) значение -R(2, 2) * Dinv(0, 1) * R(1, 2) + R(2, 2) * Dinv(0, 2) * R(1, 1) + R(2, 0) * Dinv(2, 1) * R(1, 2) - R(2, 0) * Dinv(2, 2) * R(1, 1)
136   Записывает в (*dRdF)(5, 2) значение -R(2, 2) * Dinv(0, 1) * R(2, 2) + R(2, 2) * Dinv(0, 2) * R(2, 1) + R(2, 0) * Dinv(2, 1) * R(2, 2) - R(2, 0) * Dinv(2, 2) * R(2, 1)
137   Записывает в (*dRdF)(5, 3) значение +R(2, 2) * Dinv(0, 0) * R(0, 2) - R(2, 2) * Dinv(0, 2) * R(0, 0) - R(2, 0) * Dinv(2, 0) * R(0, 2) + R(2, 0) * Dinv(2, 2) * R(0, 0)
138   Записывает в (*dRdF)(5, 4) значение +R(2, 2) * Dinv(0, 0) * R(1, 2) - R(2, 2) * Dinv(0, 2) * R(1, 0) - R(2, 0) * Dinv(2, 0) * R(1, 2) + R(2, 0) * Dinv(2, 2) * R(1, 0)
139   Записывает в (*dRdF)(5, 5) значение +R(2, 2) * Dinv(0, 0) * R(2, 2) - R(2, 2) * Dinv(0, 2) * R(2, 0) - R(2, 0) * Dinv(2, 0) * R(2, 2) + R(2, 0) * Dinv(2, 2) * R(2, 0)
140   Записывает в (*dRdF)(5, 6) значение -R(2, 2) * Dinv(0, 0) * R(0, 1) + R(2, 2) * Dinv(0, 1) * R(0, 0) + R(2, 0) * Dinv(2, 0) * R(0, 1) - R(2, 0) * Dinv(2, 1) * R(0, 0)
141   Записывает в (*dRdF)(5, 7) значение -R(2, 2) * Dinv(0, 0) * R(1, 1) + R(2, 2) * Dinv(0, 1) * R(1, 0) + R(2, 0) * Dinv(2, 0) * R(1, 1) - R(2, 0) * Dinv(2, 1) * R(1, 0)
142   Записывает в (*dRdF)(5, 8) значение -R(2, 2) * Dinv(0, 0) * R(2, 1) + R(2, 2) * Dinv(0, 1) * R(2, 0) + R(2, 0) * Dinv(2, 0) * R(2, 1) - R(2, 0) * Dinv(2, 1) * R(2, 0)
143   Записывает в (*dRdF)(6, 0) значение +R(0, 1) * Dinv(0, 1) * R(0, 2) - R(0, 1) * Dinv(0, 2) * R(0, 1) - R(0, 0) * Dinv(1, 1) * R(0, 2) + R(0, 0) * Dinv(1, 2) * R(0, 1)
144   Записывает в (*dRdF)(6, 1) значение +R(0, 1) * Dinv(0, 1) * R(1, 2) - R(0, 1) * Dinv(0, 2) * R(1, 1) - R(0, 0) * Dinv(1, 1) * R(1, 2) + R(0, 0) * Dinv(1, 2) * R(1, 1)
145   Записывает в (*dRdF)(6, 2) значение +R(0, 1) * Dinv(0, 1) * R(2, 2) - R(0, 1) * Dinv(0, 2) * R(2, 1) - R(0, 0) * Dinv(1, 1) * R(2, 2) + R(0, 0) * Dinv(1, 2) * R(2, 1)
146   Записывает в (*dRdF)(6, 3) значение -R(0, 1) * Dinv(0, 0) * R(0, 2) + R(0, 1) * Dinv(0, 2) * R(0, 0) + R(0, 0) * Dinv(1, 0) * R(0, 2) - R(0, 0) * Dinv(1, 2) * R(0, 0)
147   Записывает в (*dRdF)(6, 4) значение -R(0, 1) * Dinv(0, 0) * R(1, 2) + R(0, 1) * Dinv(0, 2) * R(1, 0) + R(0, 0) * Dinv(1, 0) * R(1, 2) - R(0, 0) * Dinv(1, 2) * R(1, 0)
148   Записывает в (*dRdF)(6, 5) значение -R(0, 1) * Dinv(0, 0) * R(2, 2) + R(0, 1) * Dinv(0, 2) * R(2, 0) + R(0, 0) * Dinv(1, 0) * R(2, 2) - R(0, 0) * Dinv(1, 2) * R(2, 0)
149   Записывает в (*dRdF)(6, 6) значение +R(0, 1) * Dinv(0, 0) * R(0, 1) - R(0, 1) * Dinv(0, 1) * R(0, 0) - R(0, 0) * Dinv(1, 0) * R(0, 1) + R(0, 0) * Dinv(1, 1) * R(0, 0)
150   Записывает в (*dRdF)(6, 7) значение +R(0, 1) * Dinv(0, 0) * R(1, 1) - R(0, 1) * Dinv(0, 1) * R(1, 0) - R(0, 0) * Dinv(1, 0) * R(1, 1) + R(0, 0) * Dinv(1, 1) * R(1, 0)
151   Записывает в (*dRdF)(6, 8) значение +R(0, 1) * Dinv(0, 0) * R(2, 1) - R(0, 1) * Dinv(0, 1) * R(2, 0) - R(0, 0) * Dinv(1, 0) * R(2, 1) + R(0, 0) * Dinv(1, 1) * R(2, 0)
152   Записывает в (*dRdF)(7, 0) значение +R(1, 1) * Dinv(0, 1) * R(0, 2) - R(1, 1) * Dinv(0, 2) * R(0, 1) - R(1, 0) * Dinv(1, 1) * R(0, 2) + R(1, 0) * Dinv(1, 2) * R(0, 1)
153   Записывает в (*dRdF)(7, 1) значение +R(1, 1) * Dinv(0, 1) * R(1, 2) - R(1, 1) * Dinv(0, 2) * R(1, 1) - R(1, 0) * Dinv(1, 1) * R(1, 2) + R(1, 0) * Dinv(1, 2) * R(1, 1)
154   Записывает в (*dRdF)(7, 2) значение +R(1, 1) * Dinv(0, 1) * R(2, 2) - R(1, 1) * Dinv(0, 2) * R(2, 1) - R(1, 0) * Dinv(1, 1) * R(2, 2) + R(1, 0) * Dinv(1, 2) * R(2, 1)
155   Записывает в (*dRdF)(7, 3) значение -R(1, 1) * Dinv(0, 0) * R(0, 2) + R(1, 1) * Dinv(0, 2) * R(0, 0) + R(1, 0) * Dinv(1, 0) * R(0, 2) - R(1, 0) * Dinv(1, 2) * R(0, 0)
156   Записывает в (*dRdF)(7, 4) значение -R(1, 1) * Dinv(0, 0) * R(1, 2) + R(1, 1) * Dinv(0, 2) * R(1, 0) + R(1, 0) * Dinv(1, 0) * R(1, 2) - R(1, 0) * Dinv(1, 2) * R(1, 0)
157   Записывает в (*dRdF)(7, 5) значение -R(1, 1) * Dinv(0, 0) * R(2, 2) + R(1, 1) * Dinv(0, 2) * R(2, 0) + R(1, 0) * Dinv(1, 0) * R(2, 2) - R(1, 0) * Dinv(1, 2) * R(2, 0)
158   Записывает в (*dRdF)(7, 6) значение +R(1, 1) * Dinv(0, 0) * R(0, 1) - R(1, 1) * Dinv(0, 1) * R(0, 0) - R(1, 0) * Dinv(1, 0) * R(0, 1) + R(1, 0) * Dinv(1, 1) * R(0, 0)
159   Записывает в (*dRdF)(7, 7) значение +R(1, 1) * Dinv(0, 0) * R(1, 1) - R(1, 1) * Dinv(0, 1) * R(1, 0) - R(1, 0) * Dinv(1, 0) * R(1, 1) + R(1, 0) * Dinv(1, 1) * R(1, 0)
160   Записывает в (*dRdF)(7, 8) значение +R(1, 1) * Dinv(0, 0) * R(2, 1) - R(1, 1) * Dinv(0, 1) * R(2, 0) - R(1, 0) * Dinv(1, 0) * R(2, 1) + R(1, 0) * Dinv(1, 1) * R(2, 0)
161   Записывает в (*dRdF)(8, 0) значение +R(2, 1) * Dinv(0, 1) * R(0, 2) - R(2, 1) * Dinv(0, 2) * R(0, 1) - R(2, 0) * Dinv(1, 1) * R(0, 2) + R(2, 0) * Dinv(1, 2) * R(0, 1)
162   Записывает в (*dRdF)(8, 1) значение +R(2, 1) * Dinv(0, 1) * R(1, 2) - R(2, 1) * Dinv(0, 2) * R(1, 1) - R(2, 0) * Dinv(1, 1) * R(1, 2) + R(2, 0) * Dinv(1, 2) * R(1, 1)
163   Записывает в (*dRdF)(8, 2) значение +R(2, 1) * Dinv(0, 1) * R(2, 2) - R(2, 1) * Dinv(0, 2) * R(2, 1) - R(2, 0) * Dinv(1, 1) * R(2, 2) + R(2, 0) * Dinv(1, 2) * R(2, 1)
164   Записывает в (*dRdF)(8, 3) значение -R(2, 1) * Dinv(0, 0) * R(0, 2) + R(2, 1) * Dinv(0, 2) * R(0, 0) + R(2, 0) * Dinv(1, 0) * R(0, 2) - R(2, 0) * Dinv(1, 2) * R(0, 0)
165   Записывает в (*dRdF)(8, 4) значение -R(2, 1) * Dinv(0, 0) * R(1, 2) + R(2, 1) * Dinv(0, 2) * R(1, 0) + R(2, 0) * Dinv(1, 0) * R(1, 2) - R(2, 0) * Dinv(1, 2) * R(1, 0)
166   Записывает в (*dRdF)(8, 5) значение -R(2, 1) * Dinv(0, 0) * R(2, 2) + R(2, 1) * Dinv(0, 2) * R(2, 0) + R(2, 0) * Dinv(1, 0) * R(2, 2) - R(2, 0) * Dinv(1, 2) * R(2, 0)
167   Записывает в (*dRdF)(8, 6) значение +R(2, 1) * Dinv(0, 0) * R(0, 1) - R(2, 1) * Dinv(0, 1) * R(0, 0) - R(2, 0) * Dinv(1, 0) * R(0, 1) + R(2, 0) * Dinv(1, 1) * R(0, 0)
168   Записывает в (*dRdF)(8, 7) значение +R(2, 1) * Dinv(0, 0) * R(1, 1) - R(2, 1) * Dinv(0, 1) * R(1, 0) - R(2, 0) * Dinv(1, 0) * R(1, 1) + R(2, 0) * Dinv(1, 1) * R(1, 0)
169   Записывает в (*dRdF)(8, 8) значение +R(2, 1) * Dinv(0, 0) * R(2, 1) - R(2, 1) * Dinv(0, 1) * R(2, 0) - R(2, 0) * Dinv(1, 0) * R(2, 1) + R(2, 0) * Dinv(1, 1) * R(2, 0)
```

<a id="sym-499973"></a>

## TetConstraints::SetRestPose

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/TetConstraints.cpp, строка 177 · function

```
void TetConstraints::SetRestPose(const Eigen::Matrix<T,3,-1> & vertices,bool allowInvertedTets)
```

AST · строки 177–210

```
179 Объявляет — const int numTets = int(m_tets.cols());
180 Записывает в m_numVertices значение int(vertices.cols())
182 Вызывает m_invRestFrame.resize(size_t(numTets))
183 Вызывает m_sqrtRestVolume.resize(size_t(numTets))
185 Цикл — for (int t = 0; t < numTets; t++)
187   Объявляет — const int v[4] = { m_tets(0, t), m_tets(1, t), m_tets(2, t), m_tets(3, t) };
188   Объявляет — const Eigen::Vector3<T>& v0 = vertices.col(v[0]);
189   Объявляет — const Eigen::Vector3<T>& v1 = vertices.col(v[1]);
190   Объявляет — const Eigen::Vector3<T>& v2 = vertices.col(v[2]);
191   Объявляет — const Eigen::Vector3<T>& v3 = vertices.col(v[3]);
193   Объявляет — Eigen::Matrix<T, 3, 3> restFrame;
194   Записывает в restFrame.col(0) значение v1 - v0
195   Записывает в restFrame.col(1) значение v2 - v0
196   Записывает в restFrame.col(2) значение v3 - v0
198   Объявляет — const T restDet = restFrame.determinant();
199   Если (!allowInvertedTets && (restDet < T(1e-9)))
199     Вызывает CARBON_CRITICAL("Tet with tiny or even negative volume in the rest pose")
200   Записывает в m_sqrtRestVolume[t] значение sqrt(abs(restDet) / T(6.0))
201   Если (m_sqrtRestVolume[t] > 1e-12)
203     Записывает в m_invRestFrame[t] значение restFrame.inverse()
205   Иначе
207     Вызывает m_invRestFrame[t].setZero()
```

<a id="sym-499974"></a>

## TetConstraints::SetTetsMask

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/TetConstraints.cpp, строка 213 · function

```
void TetConstraints::SetTetsMask(const Eigen::Vector<int,-1> & mask)
```

AST · строки 213–221

```
215 Объявляет — const int numTets = int(m_tets.cols());
216 Если (static_cast<int>(mask.size()) != numTets)
218   Вызывает CARBON_CRITICAL("The mask should have one entry for each tet.")
220 Записывает в m_mask значение mask
```

<a id="sym-499975"></a>

## TetConstraints::EvaluateStrainCorotated

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/TetConstraints.cpp, строка 224 · function

```
DiffData<T> TetConstraints::EvaluateStrainCorotated(const DiffDataMatrix<T,3,-1> & vertices,const T strainWeight) const
```

AST · строки 224–305

```
226 Объявляет — const int numTets = int(m_tets.cols());
227 Если (vertices.Cols() != m_numVertices)
227   Вызывает CARBON_CRITICAL("Incorrect number of vertices")
228 Если (int(m_invRestFrame.size()) != numTets)
228   Вызывает CARBON_CRITICAL("Incorrect number of tets")
230 Объявляет — Vector<T> outputValue(numTets * 9);
231 Объявляет — std::vector<Eigen::Triplet<T>> triplets;
232 Если (vertices.HasJacobian())
232   Вызывает triplets.reserve(size_t(numTets) * 36)
234 Объявляет — const T strainWeightSqrt = sqrt(strainWeight);
236 Цикл — for (int t = 0; t < numTets; t++)
238   Если ((static_cast<int>(m_mask.size()) > 0) && (m_mask[t] == 0))
238     Переходит к следующей итерации — continue;
240   Объявляет — const int v[4] = { m_tets(0, t), m_tets(1, t), m_tets(2, t), m_tets(3, t) };
241   Объявляет — const Eigen::Matrix<T, 3, 3> F = EvaluateDeformationGradient(vertices, v, t);
242   Объявляет — Eigen::Matrix<T, 9, 9> dRdF;
243   Объявляет — Eigen::Matrix<T, 3, 3> R;
244   Вызывает FtoR(F, R, vertices.HasJacobian() ? &dRdF : nullptr)
246   Объявляет — const T coefficient = strainWeightSqrt * m_sqrtRestVolume[t];
247   Записывает в Eigen::Map<Eigen::Matrix<T, 3, 3>>(outputValue.segment(9 * t, 9).data()) значение coefficient * (F - R)
249   Если (vertices.HasJacobian())
251     Объявляет — Eigen::Matrix<T, 9, 9> dResdF = Eigen::Matrix<T, 9, 9>::Identity() - dRdF;
253     Цикл — for (int i = 0; i < 3; i++) // dv1, dv2, dv3
255       Объявляет — Eigen::Matrix<T, 9, 3> dFdx = Eigen::Matrix<T, 9, 3>::Zero();
256       Цикл — for (int j = 0; j < 3; j++) // x, y, z
258         Цикл — for (int c = 0; c < 3; c++)
260           Записывает в dFdx(3 * j + c, c) значение coefficient * m_invRestFrame[t](i, j)
263       Объявляет — const Eigen::Matrix<T, 9, 3> dResdx = dResdF * dFdx;
264       Цикл — for (int k = 0; k < 9; k++) // x, y, z
266         Цикл — for (int c = 0; c < 3; c++)
268           Вызывает triplets.push_back(Eigen::Triplet<T>(9 * t + k, 3 * v[i + 1] + c, dResdx(k, c)))
274     Объявляет — const Eigen::Vector<T, 3> sum = Eigen::Matrix<T, 1, 3>(T(-1.0), T(-1.0), T(-1.0)) * coefficient * m_invRestFrame[t];
275     Объявляет — Eigen::Matrix<T, 9, 3> dFdx = Eigen::Matrix<T, 9, 3>::Zero();
276     Цикл — for (int j = 0; j < 3; j++) // x, y, z
278       Цикл — for (int c = 0; c < 3; c++)
280         Записывает в dFdx(3 * j + c, c) значение sum[j]
283     Объявляет — const Eigen::Matrix<T, 9, 3> dResdx = dResdF * dFdx;
284     Цикл — for (int k = 0; k < 9; k++) // x, y, z
286       Цикл — for (int c = 0; c < 3; c++)
288         Вызывает triplets.push_back(Eigen::Triplet<T>(9 * t + k, 3 * v[0] + c, dResdx(k, c)))
295 Объявляет — JacobianConstPtr<T> Jacobian;
297 Если (vertices.HasJacobian())
299   Объявляет — SparseMatrix<T> localJacobian(int(outputValue.size()), vertices.Size());
300   Вызывает localJacobian.setFromTriplets(triplets.begin(), triplets.end())
301   Записывает в Jacobian значение vertices.Jacobian().Premultiply(localJacobian)
304 Возвращает DiffData<T>(std::move(outputValue), Jacobian)
```

<a id="sym-499976"></a>

## TetConstraints::SetupStrain

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/TetConstraints.cpp, строка 308 · function

```
void TetConstraints::SetupStrain(const Eigen::Matrix<T,3,-1> & vertices,const T strainWeight,VertexConstraintsExt<T,9,4> & vertexConstraints) const
```

AST · строки 308–368

```
310 Объявляет — const int numTets = (int)m_tets.cols();
311 Если ((int)vertices.cols() != m_numVertices)
311   Вызывает CARBON_CRITICAL("Incorrect number of vertices")
312 Если ((int)m_invRestFrame.size() != numTets)
312   Вызывает CARBON_CRITICAL("Incorrect number of tets")
314 Вызывает vertexConstraints.ResizeToFitAdditionalConstraints(numTets)
315 Объявляет — const T strainWeightSqrt = sqrt(strainWeight);
317 Объявляет — Eigen::Matrix<T, 9, 9> dRdF;
318 Объявляет — Eigen::Matrix<T, 3, 3> R;
319 Объявляет — Eigen::Matrix<T, 3, 3> currFrame;
320 Объявляет — Eigen::Vector<T, 9> residual;
321 Объявляет — Eigen::Matrix<T, 9, 3 * 4> jac;
322 Объявляет — Eigen::Matrix<T, 3, 3> F;
323 Объявляет — Eigen::Matrix<T, 9, 9> dResdF;
325 Цикл — for (int t = 0; t < numTets; t++)
327   Если ((static_cast<int>(m_mask.size()) > 0) && (m_mask[t] == 0))
327     Переходит к следующей итерации — continue;
329   Объявляет — const auto tet = m_tets.col(t);
330   Объявляет — const auto v0 = vertices.col(tet[0]);
331   Объявляет — const auto v1 = vertices.col(tet[1]);
332   Объявляет — const auto v2 = vertices.col(tet[2]);
333   Объявляет — const auto v3 = vertices.col(tet[3]);
335   Записывает в currFrame.col(0).noalias() значение v1 - v0
336   Записывает в currFrame.col(1).noalias() значение v2 - v0
337   Записывает в currFrame.col(2).noalias() значение v3 - v0
339   Записывает в F.noalias() значение currFrame * m_invRestFrame[t]
340   Вызывает FtoR(F, R, &dRdF)
342   Объявляет — const T coefficient = strainWeightSqrt * m_sqrtRestVolume[t];
343   Записывает в Eigen::Map<Eigen::Matrix<T, 3, 3>>(residual.data()).noalias() значение coefficient * (F - R)
344   Записывает в dResdF.noalias() значение Eigen::Matrix<T, 9, 9>::Identity() - dRdF
346   Вызывает jac.setZero()
348   Объявляет — const Eigen::RowVector3<T> sum = Eigen::RowVector3<T>(T(-1.0), T(-1.0), T(-1.0)) * coefficient * m_invRestFrame[t];
349   Цикл — for (int j = 0; j < 3; ++j)
351     Цикл — for (int k = 0; k < 3; ++k)
353       Обновляет jac.col(3 * 0 + k) операцией += с dResdF.col(3 * j + k) * sum[j]
356   Цикл — for (int i = 0; i < 3; ++i)
358     Цикл — for (int j = 0; j < 3; ++j)
360       Цикл — for (int k = 0; k < 3; ++k)
362         Обновляет jac.col(3 * (i + 1) + k).noalias() операцией += с dResdF.col(3 * j + k) * coefficient * m_invRestFrame[t](i, j)
366   Вызывает vertexConstraints.AddConstraint(tet, residual, jac)
```

<a id="sym-499977"></a>

## TetConstraints::EvaluateStrainLinearProjective

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/TetConstraints.cpp, строка 371 · function

```
DiffData<T> TetConstraints::EvaluateStrainLinearProjective(const DiffDataMatrix<T,3,-1> & vertices,const T strainWeight,ElasticityModel elModel,T minRange,T maxRange) const
```

AST · строки 371–468

```
378 Если (validElModels.find(elModel) == validElModels.end() )
379   Вызывает CARBON_CRITICAL("Incorrect elasticity model")
381 Объявляет — const int numTets = int(m_tets.cols());
382 Если (vertices.Cols() != m_numVertices)
382   Вызывает CARBON_CRITICAL("Incorrect number of vertices")
383 Если (int(m_invRestFrame.size()) != numTets)
383   Вызывает CARBON_CRITICAL("Incorrect number of tets")
385 Объявляет — Vector<T> outputValue(numTets * 9);
386 Объявляет — std::vector<Eigen::Triplet<T>> triplets;
387 Если (vertices.HasJacobian())
387   Вызывает triplets.reserve(size_t(numTets) * 36)
389 Объявляет — const T strainWeightSqrt = sqrt(strainWeight);
391 Цикл — for (int t = 0; t < numTets; t++)
393   Объявляет — const int v[4] = { m_tets(0, t), m_tets(1, t), m_tets(2, t), m_tets(3, t) };
394   Объявляет — const Eigen::Matrix<T, 3, 3> F = EvaluateDeformationGradient(vertices, v, t);
395   Объявляет — Eigen::Matrix<T, 3, 3> Fdash;
396   Если (elModel == Corotated)
398     Если ((static_cast<int>(m_mask.size()) > 0) && (m_mask[t] == 0))
398       Переходит к следующей итерации — continue;
400     Объявляет — const Eigen::JacobiSVD<Eigen::Matrix<T, 3, 3>> svd(F, Eigen::ComputeFullU | Eigen::ComputeFullV);
401     Объявляет — Eigen::Vector3<T> S;
402     Если ((minRange != T(1)) || (maxRange != T(1)))
404       Записывает в S значение svd.singularValues()
405       Записывает в S[0] значение std::clamp(S[0], minRange, maxRange)
406       Записывает в S[1] значение std::clamp(S[1], minRange, maxRange)
407       Записывает в S[2] значение std::clamp(S[2], minRange, maxRange)
409     Иначе
411       Записывает в S значение Eigen::Vector3<T>::Ones()
414     Если (F.determinant() < 0)
417       Записывает в S[2] значение -S[2]
420     Записывает в Fdash значение svd.matrixU() * S.asDiagonal() * svd.matrixV().transpose()
422   Иначе
422     Если (elModel == Linear)
424       Записывает в Fdash значение Eigen::Matrix<T, 3, 3>::Identity()
426     Иначе
428       Вызывает CARBON_CRITICAL("The provided material model is defined only for the projective strain")
431   Объявляет — const T coefficient = strainWeightSqrt * m_sqrtRestVolume[t];
432   Записывает в Eigen::Map<Eigen::Matrix<T, 3, 3>>(outputValue.segment(9 * t, 9).data()) значение coefficient * (F - Fdash)
434   Если (vertices.HasJacobian())
436     Цикл — for (int i = 0; i < 3; i++) // dv1, dv2, dv3
438       Цикл — for (int j = 0; j < 3; j++) // x, y, z
440         Цикл — for (int c = 0; c < 3; c++)
442           Вызывает triplets.push_back(Eigen::Triplet<T>(9 * t + 3 * j + c, 3 * v[i + 1] + c, coefficient * m_invRestFrame[t](i, j)))
447     Объявляет — const Eigen::Vector<T, 3> sum = Eigen::Matrix<T, 1, 3>(T(-1.0), T(-1.0), T(-1.0)) * coefficient * m_invRestFrame[t];
448     Цикл — for (int j = 0; j < 3; j++) // x, y, z
450       Цикл — for (int c = 0; c < 3; c++)
452         Вызывает triplets.push_back(Eigen::Triplet<T>(9 * t + 3 * j + c, 3 * v[0] + c, sum[j]))
458 Объявляет — JacobianConstPtr<T> Jacobian;
460 Если (vertices.HasJacobian())
462   Объявляет — SparseMatrix<T> localJacobian(int(outputValue.size()), vertices.Size());
463   Вызывает localJacobian.setFromTriplets(triplets.begin(), triplets.end())
464   Записывает в Jacobian значение vertices.Jacobian().Premultiply(localJacobian)
467 Возвращает DiffData<T>(std::move(outputValue), Jacobian)
```

<a id="sym-499978"></a>

## TetConstraints::EvaluateVolumeLoss

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/TetConstraints.cpp, строка 471 · function

```
DiffData<T> TetConstraints::EvaluateVolumeLoss(const DiffDataMatrix<T,3,-1> & vertices,T volumeWeight) const
```

AST · строки 471–539

```
473 Объявляет — const int numTets = int(m_tets.cols());
474 Если (vertices.Cols() != m_numVertices)
474   Вызывает CARBON_CRITICAL("Incorrect number of vertices")
475 Если (int(m_invRestFrame.size()) != numTets)
475   Вызывает CARBON_CRITICAL("Incorrect number of tets")
477 Объявляет — Vector<T> outputValue(numTets);
478 Объявляет — std::vector<Eigen::Triplet<T>> triplets;
479 Если (vertices.HasJacobian())
479   Вызывает triplets.reserve(size_t(numTets) * 36)
481 Объявляет — const T volumeWeightSqrt = sqrt(volumeWeight);
483 Цикл — for (int t = 0; t < numTets; t++)
485   Если ((static_cast<int>(m_mask.size()) > 0) && (m_mask[t] == 0))
485     Переходит к следующей итерации — continue;
487   Объявляет — const int v[4] = { m_tets(0, t), m_tets(1, t), m_tets(2, t), m_tets(3, t) };
488   Объявляет — const Eigen::Matrix<T, 3, 3> F = EvaluateDeformationGradient(vertices, v, t);
489   Объявляет — const T V = F.determinant();
491   Объявляет — const T coefficient = volumeWeightSqrt * m_sqrtRestVolume[t];
492   Записывает в outputValue[t] значение volumeWeightSqrt * m_sqrtRestVolume[t] * (V - T(1))
494   Если (vertices.HasJacobian())
496     Объявляет — Eigen::Matrix<T, 3, 3> dVdF;
497     Записывает в dVdF(0, 0) значение F(1, 1) * F(2, 2) - F(2, 1) * F(1, 2)
498     Записывает в dVdF(0, 1) значение F(2, 0) * F(1, 2) - F(1, 0) * F(2, 2)
499     Записывает в dVdF(0, 2) значение F(1, 0) * F(2, 1) - F(2, 0) * F(1, 1)
500     Записывает в dVdF(1, 0) значение F(2, 1) * F(0, 2) - F(0, 1) * F(2, 2)
501     Записывает в dVdF(1, 1) значение F(0, 0) * F(2, 2) - F(2, 0) * F(0, 2)
502     Записывает в dVdF(1, 2) значение F(2, 0) * F(0, 1) - F(0, 0) * F(2, 1)
503     Записывает в dVdF(2, 0) значение F(0, 1) * F(1, 2) - F(1, 1) * F(0, 2)
504     Записывает в dVdF(2, 1) значение F(1, 0) * F(0, 2) - F(0, 0) * F(1, 2)
505     Записывает в dVdF(2, 2) значение F(0, 0) * F(1, 1) - F(1, 0) * F(0, 1)
507     Цикл — for (int i = 0; i < 3; i++) // dv1, dv2, dv3
509       Цикл — for (int j = 0; j < 3; j++) // x, y, z
511         Цикл — for (int c = 0; c < 3; c++)
513           Вызывает triplets.push_back(Eigen::Triplet<T>(t, 3 * v[i + 1] + c, dVdF(c, j) * coefficient * m_invRestFrame[t](i, j)))
518     Объявляет — const Eigen::Vector<T, 3> sum = Eigen::Matrix<T, 1, 3>(T(-1.0), T(-1.0), T(-1.0)) * coefficient * m_invRestFrame[t];
519     Цикл — for (int j = 0; j < 3; j++) // x, y, z
521       Цикл — for (int c = 0; c < 3; c++)
523         Вызывает triplets.push_back(Eigen::Triplet<T>(t, 3 * v[0] + c, dVdF(c, j) * sum[j]))
529 Объявляет — JacobianConstPtr<T> Jacobian;
531 Если (vertices.HasJacobian())
533   Объявляет — SparseMatrix<T> localJacobian(int(outputValue.size()), vertices.Size());
534   Вызывает localJacobian.setFromTriplets(triplets.begin(), triplets.end())
535   Записывает в Jacobian значение vertices.Jacobian().Premultiply(localJacobian)
538 Возвращает DiffData<T>(std::move(outputValue), Jacobian)
```

<a id="sym-499979"></a>

## TetConstraints::EvaluateVolumeLossProjective

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/TetConstraints.cpp, строка 542 · function

```
DiffData<T> TetConstraints::EvaluateVolumeLossProjective(const DiffDataMatrix<T,3,-1> & vertices,T volumeWeight,T minRange,T maxRange) const
```

AST · строки 542–632

```
548 Объявляет — const int numTets = int(m_tets.cols());
549 Если (vertices.Cols() != m_numVertices)
549   Вызывает CARBON_CRITICAL("Incorrect number of vertices")
550 Если (int(m_invRestFrame.size()) != numTets)
550   Вызывает CARBON_CRITICAL("Incorrect number of tets")
552 Объявляет — Vector<T> outputValue(numTets * 9);
553 Объявляет — std::vector<Eigen::Triplet<T>> triplets;
554 Если (vertices.HasJacobian())
554   Вызывает triplets.reserve(size_t(numTets) * 36)
556 Объявляет — const T volumeWeightSqrt = sqrt(volumeWeight);
558 Цикл — for (int t = 0; t < numTets; t++)
560   Если ((static_cast<int>(m_mask.size()) > 0) && (m_mask[t] == 0))
560     Переходит к следующей итерации — continue;
562   Объявляет — const int v[4] = { m_tets(0, t), m_tets(1, t), m_tets(2, t), m_tets(3, t) };
563   Объявляет — const Eigen::Matrix<T, 3, 3> F = EvaluateDeformationGradient(vertices, v, t);
564   Объявляет — const Eigen::JacobiSVD<Eigen::Matrix<T, 3, 3>> svd(F, Eigen::ComputeFullU | Eigen::ComputeFullV);
565   Объявляет — Eigen::Vector3<T> S = svd.singularValues();
567   Объявляет — constexpr int innerIterations = 4;
568   Объявляет — Eigen::Vector3<T> d = Eigen::Vector3<T>::Zero();
569   Цикл — for (int i = 0; i < innerIterations; ++i)
571     Объявляет — const T currentVolume = S[0] * S[1] * S[2];
573     Объявляет — T f = T(0);
574     Если ((minRange != T(0)) || (maxRange != T(0)))
578       Записывает в f значение currentVolume - clamp(currentVolume, minRange, maxRange)
580     Иначе
582       Записывает в f значение currentVolume - T(1)
584     Объявляет — Eigen::Vector3<T> g(S[1] * S[2], S[0] * S[2], S[0] * S[1]);
585     Записывает в d значение -((f - g.dot(d)) / g.dot(g)) * g
586     Записывает в S значение svd.singularValues() + d
588   Если (F.determinant() < 0)
591     Записывает в S[2] значение -S[2]
593   Объявляет — const Eigen::Matrix<T, 3, 3> Fdash = svd.matrixU() * S.asDiagonal() * svd.matrixV().transpose();
595   Объявляет — const T coefficient = volumeWeightSqrt * m_sqrtRestVolume[t];
596   Записывает в Eigen::Map<Eigen::Matrix<T, 3, 3>>(outputValue.segment(9 * t, 9).data()) значение coefficient * (F - Fdash)
598   Если (vertices.HasJacobian())
600     Цикл — for (int i = 0; i < 3; i++) // dv1, dv2, dv3
602       Цикл — for (int j = 0; j < 3; j++) // x, y, z
604         Цикл — for (int c = 0; c < 3; c++)
606           Вызывает triplets.push_back(Eigen::Triplet<T>(9 * t + 3 * j + c, 3 * v[i + 1] + c, coefficient * m_invRestFrame[t](i, j)))
611     Объявляет — const Eigen::Vector<T, 3> sum = Eigen::Matrix<T, 1, 3>(T(-1.0), T(-1.0), T(-1.0)) * coefficient * m_invRestFrame[t];
612     Цикл — for (int j = 0; j < 3; j++) // x, y, z
614       Цикл — for (int c = 0; c < 3; c++)
616         Вызывает triplets.push_back(Eigen::Triplet<T>(9 * t + 3 * j + c, 3 * v[0] + c, sum[j]))
622 Объявляет — JacobianConstPtr<T> Jacobian;
624 Если (vertices.HasJacobian())
626   Объявляет — SparseMatrix<T> localJacobian(int(outputValue.size()), vertices.Size());
627   Вызывает localJacobian.setFromTriplets(triplets.begin(), triplets.end())
628   Записывает в Jacobian значение vertices.Jacobian().Premultiply(localJacobian)
631 Возвращает DiffData<T>(std::move(outputValue), Jacobian)
```

<a id="sym-499980"></a>

## TetConstraints::EvaluateDeformationGradient

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/TetConstraints.cpp, строка 635 · function

```
DiffDataMatrix<T,9,-1> TetConstraints::EvaluateDeformationGradient(const DiffDataMatrix<T,3,-1> & vertices,bool volumeWeighted,const std::vector<T> & perTetWeight) const
```

AST · строки 635–695

```
639 Объявляет — const int numTets = int(m_tets.cols());
640 Если (vertices.Cols() != m_numVertices)
640   Вызывает CARBON_CRITICAL("Incorrect number of vertices")
641 Если (int(m_invRestFrame.size()) != numTets)
641   Вызывает CARBON_CRITICAL("Incorrect number of tets")
643 Объявляет — Vector<T> outputValue(numTets * 9);
644 Объявляет — std::vector<Eigen::Triplet<T>> triplets;
645 Если (vertices.HasJacobian())
645   Вызывает triplets.reserve(size_t(numTets) * 36)
647 Цикл — for (int t = 0; t < numTets; t++)
649   Если ((static_cast<int>(m_mask.size()) > 0) && (m_mask[t] == 0))
649     Переходит к следующей итерации — continue;
651   Объявляет — const int v[4] = { m_tets(0, t), m_tets(1, t), m_tets(2, t), m_tets(3, t) };
652   Объявляет — const Eigen::Matrix<T, 3, 3> F = EvaluateDeformationGradient(vertices, v, t);
654   Объявляет — T coefficient = volumeWeighted ? m_sqrtRestVolume[t] : T(1);
655   Если (static_cast<int>(perTetWeight.size()) == numTets)
657     Обновляет coefficient операцией *= с perTetWeight[t]
659   Записывает в Eigen::Map<Eigen::Matrix<T, 3, 3>>(outputValue.segment(9 * t, 9).data()) значение coefficient * F
661   Если (vertices.HasJacobian())
663     Цикл — for (int i = 0; i < 3; i++) // dv1, dv2, dv3
665       Цикл — for (int j = 0; j < 3; j++) // x, y, z
667         Цикл — for (int c = 0; c < 3; c++)
669           Вызывает triplets.push_back(Eigen::Triplet<T>(9 * t + 3 * j + c, 3 * v[i + 1] + c, coefficient * m_invRestFrame[t](i, j)))
674     Объявляет — const Eigen::Vector<T, 3> sum = Eigen::Matrix<T, 1, 3>(T(-1.0), T(-1.0), T(-1.0)) * coefficient * m_invRestFrame[t];
675     Цикл — for (int j = 0; j < 3; j++) // x, y, z
677       Цикл — for (int c = 0; c < 3; c++)
679         Вызывает triplets.push_back(Eigen::Triplet<T>(9 * t + 3 * j + c, 3 * v[0] + c, sum[j]))
685 Объявляет — JacobianConstPtr<T> Jacobian;
687 Если (vertices.HasJacobian())
689   Объявляет — SparseMatrix<T> localJacobian(int(outputValue.size()), vertices.Size());
690   Вызывает localJacobian.setFromTriplets(triplets.begin(), triplets.end())
691   Записывает в Jacobian значение vertices.Jacobian().Premultiply(localJacobian)
694 Возвращает DiffDataMatrix<T, 9, -1>(9, numTets, DiffData<T>(std::move(outputValue), Jacobian))
```

<a id="sym-499981"></a>

## TetConstraints::EvaluateStrain

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/TetConstraints.cpp, строка 698 · function

```
DiffData<T> TetConstraints::EvaluateStrain(const DiffDataMatrix<T,3,-1> & vertices,const T strainWeight,ElasticityModel elModel) const
```

AST · строки 698–716

```
700 Если (validElModels.find(elModel) == validElModels.end())
701   Вызывает CARBON_CRITICAL("Incorrect elasticity model")
703 Если (elModel == NeoHookean)
705   Возвращает EvaluateStrainNH(vertices, strainWeight)
707 Иначе
707   Если (elModel == Corotated)
709     Возвращает EvaluateStrainCorotated(vertices, strainWeight)
711   Иначе
713     Вызывает CARBON_CRITICAL("The provided material model is defined only for the projective strain")
```

<a id="sym-499982"></a>

## TetConstraints::EvaluateStrainNH

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/TetConstraints.cpp, строка 719 · function

```
DiffData<T> TetConstraints::EvaluateStrainNH(const DiffDataMatrix<T,3,-1> & vertices,const T strainWeight) const
```

AST · строки 719–800

```
722 Объявляет — const int numTets = int(m_tets.cols());
723 Если (vertices.Cols() != m_numVertices)
723   Вызывает CARBON_CRITICAL("Incorrect number of vertices")
724 Если (int(m_invRestFrame.size()) != numTets)
724   Вызывает CARBON_CRITICAL("Incorrect number of tets")
726 Объявляет — Vector<T> outputValue(numTets);
727 Объявляет — std::vector<Eigen::Triplet<T>> triplets;
728 Если (vertices.HasJacobian())
728   Вызывает triplets.reserve(size_t(numTets) * 36)
730 Объявляет — const T strainWeightSqrt = sqrt(strainWeight);
732 Цикл — for (int t = 0; t < numTets; t++)
734   Если ((static_cast<int>(m_mask.size()) > 0) && (m_mask[t] == 0))
734     Переходит к следующей итерации — continue;
736   Объявляет — const int v[4] = { m_tets(0, t), m_tets(1, t), m_tets(2, t), m_tets(3, t) };
737   Объявляет — const Eigen::Matrix<T, 3, 3> F = EvaluateDeformationGradient(vertices, v, t);
738   Объявляет — T trC = F.array().square().sum();
739   Объявляет — T sqrtTrC = std::sqrt(trC);
740   Объявляет — T invSqrtTrC = T(1) / sqrtTrC;
742   Объявляет — const T coefficient = strainWeightSqrt * m_sqrtRestVolume[t];
743   Записывает в outputValue[t] значение coefficient * (sqrtTrC - std::sqrt(T(3)))
745   Если (vertices.HasJacobian())
747     Объявляет — Eigen::Vector<T, 9> dtrCdF;
748     Цикл — for(int i = 0; i < 3; i++)
749       Цикл — for(int j = 0; j < 3; j++)
750         Записывает в dtrCdF(i * 3 + j) значение invSqrtTrC * F(j, i)
754     Цикл — for (int i = 0; i < 3; i++) // dv1, dv2, dv3
756       Объявляет — Eigen::Matrix<T, 9, 3> dFdx = Eigen::Matrix<T, 9, 3>::Zero();
757       Цикл — for (int j = 0; j < 3; j++) // x, y, z
759         Цикл — for (int c = 0; c < 3; c++)
761           Записывает в dFdx(3 * j + c, c) значение coefficient * m_invRestFrame[t](i, j)
764       Объявляет — const Eigen::Vector<T, 3> dWdx = dFdx.transpose() * dtrCdF;
765       Цикл — for (int c = 0; c < 3; c++)
767         Вызывает triplets.push_back(Eigen::Triplet<T>(t, 3 * v[i + 1] + c, dWdx(c)))
772     Объявляет — const Eigen::Vector<T, 3> sum = Eigen::Matrix<T, 1, 3>(T(-1.0), T(-1.0), T(-1.0)) * coefficient * m_invRestFrame[t];
773     Объявляет — Eigen::Matrix<T, 9, 3> dFdx = Eigen::Matrix<T, 9, 3>::Zero();
774     Цикл — for (int j = 0; j < 3; j++) // x, y, z
776       Цикл — for (int c = 0; c < 3; c++)
778         Записывает в dFdx(3 * j + c, c) значение sum[j]
781     Объявляет — const Eigen::Vector<T, 3> dWdx = dFdx.transpose() * dtrCdF;
782     Цикл — for (int c = 0; c < 3; c++)
784       Вызывает triplets.push_back(Eigen::Triplet<T>(t, 3 * v[0] + c, dWdx(c)))
790 Объявляет — JacobianConstPtr<T> Jacobian;
792 Если (vertices.HasJacobian())
794   Объявляет — SparseMatrix<T> localJacobian(int(outputValue.size()), vertices.Size());
795   Вызывает localJacobian.setFromTriplets(triplets.begin(), triplets.end())
796   Записывает в Jacobian значение vertices.Jacobian().Premultiply(localJacobian)
799 Возвращает DiffData<T>(std::move(outputValue), Jacobian)
```

<a id="sym-499983"></a>

## TetConstraints::EvaluateStrainActivation

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/TetConstraints.cpp, строка 803 · function

```
DiffData<T> TetConstraints::EvaluateStrainActivation(const DiffDataMatrix<T,3,-1> & vertices,const Eigen::Matrix<T,9,-1> & activations,const T strainWeight) const
```

AST · строки 803–901

```
808 Объявляет — const int numTets = int(m_tets.cols());
809 Если (vertices.Cols() != m_numVertices)
809   Вызывает CARBON_CRITICAL("Incorrect number of vertices")
810 Если (int(m_invRestFrame.size()) != numTets)
810   Вызывает CARBON_CRITICAL("Incorrect number of tets")
811 Если (int(activations.cols()) != numTets)
811   Вызывает CARBON_CRITICAL("Incorrect number of activations")
813 Объявляет — Vector<T> outputValue(numTets * 9);
814 Объявляет — std::vector<Eigen::Triplet<T>> triplets;
815 Если (vertices.HasJacobian())
815   Вызывает triplets.reserve(size_t(numTets) * 36)
817 Объявляет — const T strainWeightSqrt = sqrt(strainWeight);
819 Цикл — for (int t = 0; t < numTets; t++)
821   Если ((static_cast<int>(m_mask.size()) > 0) && (m_mask[t] == 0))
821     Переходит к следующей итерации — continue;
823   Объявляет — const int v[4] = { m_tets(0, t), m_tets(1, t), m_tets(2, t), m_tets(3, t) };
824   Объявляет — const Eigen::Matrix<T, 3, 3> F = EvaluateDeformationGradient(vertices, v, t);
825   Объявляет — Eigen::Matrix<T, 9, 9> dRdF;
826   Объявляет — Eigen::Matrix<T, 3, 3> R;
827   Вызывает FtoR(F, R, vertices.HasJacobian() ? &dRdF : nullptr)
829   Объявляет — Eigen::Vector<T, 9> AVector = activations.col(t);
830   Объявляет — const Eigen::Matrix<T, 3, 3> A = Eigen::Map<Eigen::Matrix<T, 3, 3>>(AVector.data());
832   Объявляет — const T coefficient = strainWeightSqrt * m_sqrtRestVolume[t];
833   Записывает в Eigen::Map<Eigen::Matrix<T, 3, 3>>(outputValue.segment(9 * t, 9).data()) значение coefficient * (F - R * A)
835   Если (vertices.HasJacobian())
837     Цикл — for (int i = 0; i < 3; i++) // dv1, dv2, dv3
839       Объявляет — Eigen::Matrix<T, 9, 3> dFdx = Eigen::Matrix<T, 9, 3>::Zero();
840       Цикл — for (int j = 0; j < 3; j++) // x, y, z
842         Цикл — for (int c = 0; c < 3; c++)
844           Записывает в dFdx(3 * j + c, c) значение coefficient * m_invRestFrame[t](i, j)
847       Объявляет — Eigen::Matrix<T, 9, 3> dRdx = dRdF * dFdx;
848       Объявляет — Eigen::Matrix<T, 9, 3> dRdx_A;
849       Цикл — for(int m = 0; m < 3; m++)
850         Объявляет — const Eigen::Matrix<T, 3, 3>& dRdx_m = Eigen::Map<Eigen::Matrix<T, 3, 3>>(dRdx.col(m).data());
851         Записывает в Eigen::Map<Eigen::Matrix<T, 3, 3>>(dRdx_A.col(m).data()) значение dRdx_m * A
853       Объявляет — Eigen::Matrix<T, 9, 3> dResdx = dFdx - dRdx_A;
854       Цикл — for (int k = 0; k < 9; k++) // x, y, z
856         Цикл — for (int c = 0; c < 3; c++)
858           Вызывает triplets.push_back(Eigen::Triplet<T>(9 * t + k, 3 * v[i + 1] + c, dResdx(k, c)))
864     Объявляет — const Eigen::Vector<T, 3> sum = Eigen::Matrix<T, 1, 3>(T(-1.0), T(-1.0), T(-1.0)) * coefficient * m_invRestFrame[t];
865     Объявляет — Eigen::Matrix<T, 9, 3> dFdx = Eigen::Matrix<T, 9, 3>::Zero();
866     Цикл — for (int j = 0; j < 3; j++) // x, y, z
868       Цикл — for (int c = 0; c < 3; c++)
870         Записывает в dFdx(3 * j + c, c) значение sum[j]
873     Объявляет — Eigen::Matrix<T, 9, 3> dRdx = dRdF * dFdx;
874     Объявляет — Eigen::Matrix<T, 9, 3> dRdx_A;
875     Цикл — for(int m = 0; m < 3; m++)
876       Объявляет — const Eigen::Matrix<T, 3, 3>& dRdx_m = Eigen::Map<Eigen::Matrix<T, 3, 3>>(dRdx.col(m).data());
877       Записывает в Eigen::Map<Eigen::Matrix<T, 3, 3>>(dRdx_A.col(m).data()) значение dRdx_m * A
879     Объявляет — Eigen::Matrix<T, 9, 3> dResdx = dFdx - dRdx_A;
880     Цикл — for (int k = 0; k < 9; k++) // x, y, z
882       Цикл — for (int c = 0; c < 3; c++)
884         Вызывает triplets.push_back(Eigen::Triplet<T>(9 * t + k, 3 * v[0] + c, dResdx(k, c)))
891 Объявляет — JacobianConstPtr<T> Jacobian;
893 Если (vertices.HasJacobian())
895   Объявляет — SparseMatrix<T> localJacobian(int(outputValue.size()), vertices.Size());
896   Вызывает localJacobian.setFromTriplets(triplets.begin(), triplets.end())
897   Записывает в Jacobian значение vertices.Jacobian().Premultiply(localJacobian)
900 Возвращает DiffData<T>(std::move(outputValue), Jacobian)
```

<a id="sym-499984"></a>

## TetConstraints::EvaluateDeformationGradientLossProjective

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/TetConstraints.cpp, строка 904 · function

```
DiffDataMatrix<T,9,-1> TetConstraints::EvaluateDeformationGradientLossProjective(const DiffDataMatrix<T,3,-1> & vertices,const Eigen::Matrix<T,9,-1> & targetGradients,bool volumeWeighted) const
```

AST · строки 904–938

```
909 Объявляет — const int numTets = int(m_tets.cols());
910 Если (vertices.Cols() != m_numVertices)
910   Вызывает CARBON_CRITICAL("Incorrect number of vertices")
911 Если (int(m_invRestFrame.size()) != numTets)
911   Вызывает CARBON_CRITICAL("Incorrect number of tets")
912 Если (int(targetGradients.cols()) != numTets)
912   Вызывает CARBON_CRITICAL("Incorrect number of target deformation gradients")
914 Объявляет — const DiffDataMatrix<T, 9, -1> currentGradientsDiffData = EvaluateDeformationGradient(vertices, volumeWeighted);
915 Объявляет — const Eigen::Matrix<T, 9, -1> currentGradients = currentGradientsDiffData.Matrix();
916 Объявляет — Eigen::Matrix<T, 9, -1> modifiedTargetGradients = targetGradients;
918 Цикл — for (int t = 0; t < numTets; t++)
920   Если ((static_cast<int>(m_mask.size()) > 0) && (m_mask[t] == 0))
920     Переходит к следующей итерации — continue;
922   Объявляет — Eigen::Matrix<T, 3, 3> FTarget, FCurr;
923   Записывает в Eigen::Map<Eigen::Vector<T, 9>>(FTarget.data()) значение targetGradients.col(t)
924   Записывает в Eigen::Map<Eigen::Vector<T, 9>>(FCurr.data()) значение currentGradients.col(t)
926   Если ( (FCurr.determinant() < 0) )
928     Объявляет — const Eigen::JacobiSVD<Eigen::Matrix<T, 3, 3>> svd(FTarget, Eigen::ComputeFullU | Eigen::ComputeFullV);
929     Объявляет — Eigen::Vector3<T> S = svd.singularValues();
930     Записывает в S[2] значение -S[2]
932     Записывает в Eigen::Map<Eigen::Matrix<T, 3, 3>>(modifiedTargetGradients.col(t).data()) значение svd.matrixU() * S.asDiagonal() * svd.matrixV().transpose()
936 Объявляет — DiffDataMatrix<T, 9, -1> modifiedTargetGradientsDiffData(modifiedTargetGradients);
937 Возвращает currentGradientsDiffData - modifiedTargetGradientsDiffData
```

<a id="sym-499985"></a>

## TetConstraints::EvaluateGravityPotential

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/TetConstraints.cpp, строка 941 · function

```
DiffData<T> TetConstraints::EvaluateGravityPotential(const DiffDataMatrix<T,3,-1> & vertices,const T acceleration,const T density,const int hAxis) const
```

AST · строки 941–1001

```
948 Если (hAxis < 0 || hAxis >= 3)
950   Вызывает CARBON_CRITICAL("The height axis {} is out of bounds", hAxis)
953 Объявляет — const int NumPoints = static_cast<int>(vertices.Cols());
954 Объявляет — const int NumTets = static_cast<int>(m_tets.cols());
956 Объявляет — Eigen::Vector<T, -1> output = Eigen::Vector<T, -1>::Zero(NumPoints);
957 Объявляет — std::vector<Eigen::Triplet<T>> triplets;
958 Если (vertices.HasJacobian())
960   Вызывает triplets.reserve(4 * NumTets + NumPoints)
963 Объявляет — const T sqrtDensity = std::sqrt(density);
964 Объявляет — const T sqrtAcceleration = std::sqrt(std::abs(acceleration));
965 Цикл — for (int i = 0; i < NumTets; ++i)
967   Если ((static_cast<int>(m_mask.size()) > 0) && (m_mask[i] == 0))
967     Переходит к следующей итерации — continue;
969   Объявляет — const T sqrtTetForce = m_sqrtRestVolume[i] * sqrtDensity * sqrtAcceleration;
971   Цикл — for (int k = 0; k < 4; ++k)
973     Объявляет — const T signedHeight = vertices.Matrix()(hAxis, m_tets(k, i));
974     Если (signedHeight > 0)
976       Объявляет — const T sqrtHeight = std::sqrt(signedHeight);
977       Обновляет output[m_tets(k, i)] операцией += с T(0.25) * sqrtTetForce * sqrtHeight
979       Если (vertices.HasJacobian())
981         Объявляет — const T f = T(0.125) /*T(0.5) * T(0.25)*/ * sqrtTetForce * (T(1) / sqrtHeight);
982         Вызывает triplets.push_back(Eigen::Triplet<T>(m_tets(k, i), m_tets(k, i) * 3 + 1, f))
992 Объявляет — JacobianConstPtr<T> Jacobian;
993 Если (vertices.HasJacobian())
995   Объявляет — SparseMatrix<T> localJacobian(NumPoints, 3 * NumPoints);
996   Вызывает localJacobian.setFromTriplets(triplets.begin(), triplets.end())
997   Записывает в Jacobian значение vertices.Jacobian().Premultiply(localJacobian)
1000 Возвращает DiffData<T>(std::move(output), Jacobian)
```

<a id="sym-499986"></a>

## TetConstraints::EvaluateCauchyGreenStrainTensor

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/TetConstraints.cpp, строка 1004 · function

```
Eigen::VectorX<T> TetConstraints::EvaluateCauchyGreenStrainTensor(const DiffDataMatrix<T,3,-1> & vertices) const
```

AST · строки 1004–1027

```
1007 Объявляет — const int numTets = int(m_tets.cols());
1008 Если (vertices.Cols() != m_numVertices)
1008   Вызывает CARBON_CRITICAL("Incorrect number of vertices")
1009 Если (int(m_invRestFrame.size()) != numTets)
1009   Вызывает CARBON_CRITICAL("Incorrect number of tets")
1011 Объявляет — Vector<T> outputValue(numTets * 9);
1012 Объявляет — std::vector<Eigen::Triplet<T>> triplets;
1013 Если (vertices.HasJacobian())
1013   Вызывает triplets.reserve(size_t(numTets) * 36)
1015 Цикл — for (int t = 0; t < numTets; t++)
1017   Если ((static_cast<int>(m_mask.size()) > 0) && (m_mask[t] == 0))
1017     Переходит к следующей итерации — continue;
1019   Объявляет — const int v[4] = { m_tets(0, t), m_tets(1, t), m_tets(2, t), m_tets(3, t) };
1020   Объявляет — const Eigen::Matrix<T, 3, 3> F = EvaluateDeformationGradient(vertices, v, t);
1021   Объявляет — const T coefficient = m_sqrtRestVolume[t];
1022   Записывает в Eigen::Map<Eigen::Matrix<T, 3, 3>>(outputValue.segment(9 * t, 9).data()) значение coefficient * T(0.5) * (F.transpose() * F - Eigen::Matrix<T, 3, 3>::Identity(3, 3))
1026 Возвращает outputValue
```

<a id="sym-499987"></a>

## TetConstraints::EvaluateDeformationGradient

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/TetConstraints.cpp, строка 1030 · function

```
Eigen::Matrix<T,3,3> TetConstraints::EvaluateDeformationGradient(const DiffDataMatrix<T,3,-1> & vertices,const int * v,const int t) const
```

AST · строки 1030–1043

```
1032 Объявляет — const Eigen::Vector3<T>& v0 = vertices.Matrix().col(v[0]);
1033 Объявляет — const Eigen::Vector3<T>& v1 = vertices.Matrix().col(v[1]);
1034 Объявляет — const Eigen::Vector3<T>& v2 = vertices.Matrix().col(v[2]);
1035 Объявляет — const Eigen::Vector3<T>& v3 = vertices.Matrix().col(v[3]);
1037 Объявляет — Eigen::Matrix<T, 3, 3> currFrame;
1038 Записывает в currFrame.col(0) значение v1 - v0
1039 Записывает в currFrame.col(1) значение v2 - v0
1040 Записывает в currFrame.col(2) значение v3 - v0
1042 Возвращает currFrame * m_invRestFrame[t]
```

<a id="sym-499988"></a>

## CARBON_NAMESPACE_BEGIN

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/TetMesh.cpp, строка 7 · function

```
CARBON_NAMESPACE_BEGIN(TITAN_NAMESPACE)
```

Границы Ctags · строки 7–16

```
12 Объявляет — Eigen::Matrix<double, 3, -1> vertices;
13 Вызывает TITAN_NAMESPACE::npy::LoadMatrixFromNpy(vertices_fname, vertices)
14 Записывает в m_vertices значение vertices.template cast<T>()
15 Вызывает TITAN_NAMESPACE::npy::LoadMatrixFromNpy(tets_fname, m_tets)
```

<a id="sym-499989"></a>

## TetMesh::SaveToNPY

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/TetMesh.cpp, строка 19 · function

```
void TetMesh::SaveToNPY(std::string vertices_fname,std::string tets_fname) const
```

AST · строки 19–23

```
21 Вызывает TITAN_NAMESPACE::npy::SaveMatrixAsNpy(vertices_fname, m_vertices.template cast<double>().eval())
22 Вызывает TITAN_NAMESPACE::npy::SaveMatrixAsNpy(tets_fname, m_tets)
```

<a id="sym-499990"></a>

## TetMesh::BoundingBox

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/TetMesh.cpp, строка 26 · function

```
void TetMesh::BoundingBox(Eigen::Vector3<T> & bbmin,Eigen::Vector3<T> & bbmax) const
```

AST · строки 26–36

```
28 Объявляет — const int numVertices = NumVertices();
29 Если (!numVertices)
31   Вызывает CARBON_CRITICAL("Bounding box of empty mesh is undefined")
34 Записывает в bbmin значение m_vertices.rowwise().minCoeff()
35 Записывает в bbmax значение m_vertices.rowwise().maxCoeff()
```

<a id="sym-499991"></a>

## TetMesh::CropByPlane

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/TetMesh.cpp, строка 39 · function

```
void TetMesh::CropByPlane(std::vector<bool> & tetMask,const Eigen::Vector<T,3> & normal,T offset) const
```

AST · строки 39–54

```
41 Объявляет — const size_t numTets = NumTets();
42 Если (tetMask.size() != numTets)
42   Вызывает CARBON_CRITICAL("Wrong size of tetMask")
44 Цикл — for (size_t t = 0; t < numTets; t++)
46   Объявляет — const int v[4] = { m_tets(0, t), m_tets(1, t), m_tets(2, t), m_tets(3, t) };
48   Цикл — for (int c = 0; c < 4; c++)
50     Объявляет — const T dp = m_vertices.col(v[c]).dot(normal);
51     Если (dp < offset)
51       Записывает в tetMask[t] значение false
```

<a id="sym-499992"></a>

## TetMesh::FullVisualizationMesh

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/TetMesh.cpp, строка 57 · function

```
void TetMesh::FullVisualizationMesh(Eigen::Matrix<T,3,-1> & visVertices,Eigen::Matrix<int,3,-1> & visTriangles) const
```

AST · строки 57–97

```
59 Объявляет — const int numTets = NumTets();
61 Вызывает visVertices.resize(3, numTets * 12)
62 Вызывает visTriangles.resize(3, numTets * 4)
64 Цикл — for (int t = 0; t < numTets; t++)
66   Объявляет — const int vID0 = m_tets(0, t);
67   Объявляет — const int vID1 = m_tets(1, t);
68   Объявляет — const int vID2 = m_tets(2, t);
69   Объявляет — const int vID3 = m_tets(3, t);
72   Записывает в visVertices.col(12 * t + 0) значение m_vertices.col(vID0)
73   Записывает в visVertices.col(12 * t + 1) значение m_vertices.col(vID2)
74   Записывает в visVertices.col(12 * t + 2) значение m_vertices.col(vID1)
77   Записывает в visVertices.col(12 * t + 3) значение m_vertices.col(vID0)
78   Записывает в visVertices.col(12 * t + 4) значение m_vertices.col(vID1)
79   Записывает в visVertices.col(12 * t + 5) значение m_vertices.col(vID3)
82   Записывает в visVertices.col(12 * t + 6) значение m_vertices.col(vID0)
83   Записывает в visVertices.col(12 * t + 7) значение m_vertices.col(vID3)
84   Записывает в visVertices.col(12 * t + 8) значение m_vertices.col(vID2)
87   Записывает в visVertices.col(12 * t + 9) значение m_vertices.col(vID1)
88   Записывает в visVertices.col(12 * t + 10) значение m_vertices.col(vID2)
89   Записывает в visVertices.col(12 * t + 11) значение m_vertices.col(vID3)
92   Записывает в visTriangles.col(4 * t + 0) значение Eigen::Vector3i(12 * t + 0, 12 * t + 1, 12 * t + 2)
93   Записывает в visTriangles.col(4 * t + 1) значение Eigen::Vector3i(12 * t + 3, 12 * t + 4, 12 * t + 5)
94   Записывает в visTriangles.col(4 * t + 2) значение Eigen::Vector3i(12 * t + 6, 12 * t + 7, 12 * t + 8)
95   Записывает в visTriangles.col(4 * t + 3) значение Eigen::Vector3i(12 * t + 9, 12 * t + 10, 12 * t + 11)
```

<a id="sym-499993"></a>

## Tuple3iHash::operator ()

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/TetMesh.cpp, строка 103 · function

```
std::size_t Tuple3iHash::operator ()(const Tuple3i & p) const
```

AST · строки 103–109

```
105 Объявляет — auto h1 = std::hash<int>{}(std::get<0>(p));
106 Объявляет — auto h2 = std::hash<int>{}(std::get<1>(p));
107 Объявляет — auto h3 = std::hash<int>{}(std::get<2>(p));
108 Возвращает h1 ^ h2 ^ h3
```

<a id="sym-499994"></a>

## TetMesh::BoundaryTets

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/TetMesh.cpp, строка 115 · function

```
std::vector<int> TetMesh::BoundaryTets() const
```

AST · строки 115–162

```
117 Объявляет — const size_t numTets = NumTets();
118 Объявляет — TriMapType triangleCnt;
119 Вызывает triangleCnt.reserve(numTets * 4)
121 Объявляет — auto createSortedTuple = [](int a, int b, int c) { if (a > b) { std::swap(a, b); } if (a > c) { std::swap(a, c); } if (b > c) { std::swap(b, c); } return Tuple3i(a, b, c); };
129 Цикл — for (size_t t = 0; t < numTets; t++)
131   Объявляет — const int v0 = m_tets(0, t);
132   Объявляет — const int v1 = m_tets(1, t);
133   Объявляет — const int v2 = m_tets(2, t);
134   Объявляет — const int v3 = m_tets(3, t);
136   Операция — triangleCnt[createSortedTuple(v0, v2, v1)]++
137   Операция — triangleCnt[createSortedTuple(v0, v1, v3)]++
138   Операция — triangleCnt[createSortedTuple(v0, v3, v2)]++
139   Операция — triangleCnt[createSortedTuple(v1, v2, v3)]++
143 Объявляет — std::vector<int> boundaryTets;
144 Цикл — for (size_t t = 0; t < numTets; t++)
146   Объявляет — bool hasBoundaryTriangle = false;
147   Объявляет — const int v0 = m_tets(0, t);
148   Объявляет — const int v1 = m_tets(1, t);
149   Объявляет — const int v2 = m_tets(2, t);
150   Объявляет — const int v3 = m_tets(3, t);
152   Если (triangleCnt[createSortedTuple(v0, v2, v1)] == 1)
152     Записывает в hasBoundaryTriangle значение true
153   Если (triangleCnt[createSortedTuple(v0, v1, v3)] == 1)
153     Записывает в hasBoundaryTriangle значение true
154   Если (triangleCnt[createSortedTuple(v0, v3, v2)] == 1)
154     Записывает в hasBoundaryTriangle значение true
155   Если (triangleCnt[createSortedTuple(v1, v2, v3)] == 1)
155     Записывает в hasBoundaryTriangle значение true
156   Если (hasBoundaryTriangle)
158     Вызывает boundaryTets.push_back((int)t)
161 Возвращает boundaryTets
```

<a id="sym-499995"></a>

## TetMesh::BoundaryTets::__anonfa992fae0102

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/TetMesh.cpp, строка 121 · function

```
TetMesh::BoundaryTets::__anonfa992fae0102(int a, int b, int c)
```

Лямбда AST · строки 121–126

```
121 Захват лямбды — []
122 Если (a > b)
122   Вызывает std::swap(a, b)
123 Если (a > c)
123   Вызывает std::swap(a, c)
124 Если (b > c)
124   Вызывает std::swap(b, c)
125 Возвращает Tuple3i(a, b, c)
```

<a id="sym-499996"></a>

## TetMesh::BoundaryMesh

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/TetMesh.cpp, строка 165 · function

```
void TetMesh::BoundaryMesh(Eigen::Matrix<T,3,-1> & visVertices,Eigen::Matrix<int,3,-1> & visTriangles,std::vector<bool> * tetPresent) const
```

AST · строки 165–227

```
167 Объявляет — const size_t numTets = NumTets();
168 Если (tetPresent && (tetPresent->size() != numTets))
168   Вызывает CARBON_CRITICAL("Incorrect size of tetPresent")
169 Объявляет — TriMapType triangleCnt;
170 Вызывает triangleCnt.reserve(numTets * 4)
172 Объявляет — auto createSortedTuple = [](int a, int b, int c) { if (a > b) { std::swap(a, b); } if (a > c) { std::swap(a, c); } if (b > c) { std::swap(b, c); } return Tuple3i(a, b, c); };
180 Цикл — for (size_t t = 0; t < numTets; t++)
182   Если (tetPresent && !(*tetPresent)[t])
182     Переходит к следующей итерации — continue;
184   Объявляет — const int v0 = m_tets(0, t);
185   Объявляет — const int v1 = m_tets(1, t);
186   Объявляет — const int v2 = m_tets(2, t);
187   Объявляет — const int v3 = m_tets(3, t);
189   Операция — triangleCnt[createSortedTuple(v0, v2, v1)]++
190   Операция — triangleCnt[createSortedTuple(v0, v1, v3)]++
191   Операция — triangleCnt[createSortedTuple(v0, v3, v2)]++
192   Операция — triangleCnt[createSortedTuple(v1, v2, v3)]++
196 Объявляет — std::vector<Tuple3i> boundary_tri;
197 Цикл — for (size_t t = 0; t < numTets; t++)
199   Если (tetPresent && !(*tetPresent)[t])
199     Переходит к следующей итерации — continue;
201   Объявляет — const int v0 = m_tets(0, t);
202   Объявляет — const int v1 = m_tets(1, t);
203   Объявляет — const int v2 = m_tets(2, t);
204   Объявляет — const int v3 = m_tets(3, t);
206   Если (triangleCnt[createSortedTuple(v0, v2, v1)] == 1)
206     Вызывает boundary_tri.push_back(Tuple3i(v0, v2, v1))
207   Если (triangleCnt[createSortedTuple(v0, v1, v3)] == 1)
207     Вызывает boundary_tri.push_back(Tuple3i(v0, v1, v3))
208   Если (triangleCnt[createSortedTuple(v0, v3, v2)] == 1)
208     Вызывает boundary_tri.push_back(Tuple3i(v0, v3, v2))
209   Если (triangleCnt[createSortedTuple(v1, v2, v3)] == 1)
209     Вызывает boundary_tri.push_back(Tuple3i(v1, v2, v3))
211 Объявляет — const size_t numVisTriangles = boundary_tri.size();
213 Вызывает visVertices.resize(3, numVisTriangles * 3)
214 Вызывает visTriangles.resize(3, numVisTriangles)
215 Цикл — for (size_t t = 0; t < numVisTriangles; t++)
217   Объявляет — const int v0 = std::get<0>(boundary_tri[t]);
218   Объявляет — const int v1 = std::get<1>(boundary_tri[t]);
219   Объявляет — const int v2 = std::get<2>(boundary_tri[t]);
221   Записывает в visVertices.col(3 * t + 0) значение m_vertices.col(v0)
222   Записывает в visVertices.col(3 * t + 1) значение m_vertices.col(v1)
223   Записывает в visVertices.col(3 * t + 2) значение m_vertices.col(v2)
225   Записывает в visTriangles.col(t) значение Eigen::Vector3i(int(3 * t), int(3 * t + 1), int(3 * t + 2))
```

<a id="sym-499997"></a>

## TetMesh::BoundaryMesh::__anonfa992fae0202

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/TetMesh.cpp, строка 172 · function

```
TetMesh::BoundaryMesh::__anonfa992fae0202(int a, int b, int c)
```

Лямбда AST · строки 172–177

```
172 Захват лямбды — []
173 Если (a > b)
173   Вызывает std::swap(a, b)
174 Если (a > c)
174   Вызывает std::swap(a, c)
175 Если (b > c)
175   Вызывает std::swap(b, c)
176 Возвращает Tuple3i(a, b, c)
```

<a id="sym-499998"></a>

## TetMesh::BoundaryMesh

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/TetMesh.cpp, строка 230 · function

```
void TetMesh::BoundaryMesh(Eigen::Matrix<int,3,-1> & visTriangles,std::vector<bool> * tetPresent) const
```

AST · строки 230–286

```
232 Объявляет — const size_t numTets = NumTets();
233 Если (tetPresent && (tetPresent->size() != numTets))
233   Вызывает CARBON_CRITICAL("Incorrect size of tetPresent")
234 Объявляет — TriMapType triangleCnt;
235 Вызывает triangleCnt.reserve(numTets * 4)
237 Объявляет — auto createSortedTuple = [](int a, int b, int c) { if (a > b) { std::swap(a, b); } if (a > c) { std::swap(a, c); } if (b > c) { std::swap(b, c); } return Tuple3i(a, b, c); };
245 Цикл — for (size_t t = 0; t < numTets; t++)
247   Если (tetPresent && !(*tetPresent)[t])
247     Переходит к следующей итерации — continue;
249   Объявляет — const int v0 = m_tets(0, t);
250   Объявляет — const int v1 = m_tets(1, t);
251   Объявляет — const int v2 = m_tets(2, t);
252   Объявляет — const int v3 = m_tets(3, t);
254   Операция — triangleCnt[createSortedTuple(v0, v2, v1)]++
255   Операция — triangleCnt[createSortedTuple(v0, v1, v3)]++
256   Операция — triangleCnt[createSortedTuple(v0, v3, v2)]++
257   Операция — triangleCnt[createSortedTuple(v1, v2, v3)]++
261 Объявляет — std::vector<Tuple3i> boundary_tri;
262 Цикл — for (size_t t = 0; t < numTets; t++)
264   Если (tetPresent && !(*tetPresent)[t])
264     Переходит к следующей итерации — continue;
266   Объявляет — const int v0 = m_tets(0, t);
267   Объявляет — const int v1 = m_tets(1, t);
268   Объявляет — const int v2 = m_tets(2, t);
269   Объявляет — const int v3 = m_tets(3, t);
271   Если (triangleCnt[createSortedTuple(v0, v2, v1)] == 1)
271     Вызывает boundary_tri.push_back(Tuple3i(v0, v2, v1))
272   Если (triangleCnt[createSortedTuple(v0, v1, v3)] == 1)
272     Вызывает boundary_tri.push_back(Tuple3i(v0, v1, v3))
273   Если (triangleCnt[createSortedTuple(v0, v3, v2)] == 1)
273     Вызывает boundary_tri.push_back(Tuple3i(v0, v3, v2))
274   Если (triangleCnt[createSortedTuple(v1, v2, v3)] == 1)
274     Вызывает boundary_tri.push_back(Tuple3i(v1, v2, v3))
276 Объявляет — const size_t numVisTriangles = boundary_tri.size();
278 Вызывает visTriangles.resize(3, numVisTriangles)
279 Цикл — for (size_t t = 0; t < numVisTriangles; t++)
281   Объявляет — const int v0 = std::get<0>(boundary_tri[t]);
282   Объявляет — const int v1 = std::get<1>(boundary_tri[t]);
283   Объявляет — const int v2 = std::get<2>(boundary_tri[t]);
284   Записывает в visTriangles.col(t) значение Eigen::Vector3i(v0, v1, v2)
```

<a id="sym-499999"></a>

## TetMesh::BoundaryMesh::__anonfa992fae0302

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/TetMesh.cpp, строка 237 · function

```
TetMesh::BoundaryMesh::__anonfa992fae0302(int a, int b, int c)
```

Лямбда AST · строки 237–242

```
237 Захват лямбды — []
238 Если (a > b)
238   Вызывает std::swap(a, b)
239 Если (a > c)
239   Вызывает std::swap(a, c)
240 Если (b > c)
240   Вызывает std::swap(b, c)
241 Возвращает Tuple3i(a, b, c)
```

<a id="sym-500000"></a>

## TetMesh::TetVolumes

Plugins/MetaHuman/MetaHumanCoreTechLib/Source/MetaHumanCoreTechLib/Private/nls/src/geometry/TetMesh.cpp, строка 289 · function

```
Eigen::VectorX<T> TetMesh::TetVolumes() const
```

AST · строки 289–309

```
291 Объявляет — const size_t numTets = NumTets();
292 Объявляет — Eigen::VectorX<T> volumes(numTets);
293 Цикл — for (size_t t = 0; t < numTets; t++)
295   Объявляет — const Eigen::Vector3<T>& v0 = m_vertices.col(m_tets(0, t));
296   Объявляет — const Eigen::Vector3<T>& v1 = m_vertices.col(m_tets(1, t));
297   Объявляет — const Eigen::Vector3<T>& v2 = m_vertices.col(m_tets(2, t));
298   Объявляет — const Eigen::Vector3<T>& v3 = m_vertices.col(m_tets(3, t));
300   Объявляет — Eigen::Matrix<T, 3, 3> restFrame;
301   Записывает в restFrame.col(0) значение v1 - v0
302   Записывает в restFrame.col(1) значение v2 - v0
303   Записывает в restFrame.col(2) значение v3 - v0
305   Записывает в volumes[t] значение restFrame.determinant() / T(6.0)
308 Возвращает volumes
```

