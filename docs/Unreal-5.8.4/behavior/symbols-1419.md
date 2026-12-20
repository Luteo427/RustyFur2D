# Записи 1418001–1419000

[По модулям](README.md) · [Предыдущий том](symbols-1418.md) · [Следующий том](symbols-1420.md)

<a id="sym-1418001"></a>

## Chaos::Private::TSimdInt32::Zero

Source/Runtime/Experimental/ChaosCore/Public/Chaos/SimdTypes.h, строка 160 · prototype

```
TSimdInt32<TNumLanes> Chaos::Private::TSimdInt32::Zero()
```

Реализация для этой записи пока не установлена.

<a id="sym-1418002"></a>

## Chaos::Private::TSimdRealf::TSimdRealf

Source/Runtime/Experimental/ChaosCore/Public/Chaos/SimdTypes.h, строка 171 · function

```
Chaos::Private::TSimdRealf::TSimdRealf()
```

AST · строки 171–173

```
172 Пустое тело функции.
```

<a id="sym-1418003"></a>

## Chaos::Private::TSimdRealf::SetValue

Source/Runtime/Experimental/ChaosCore/Public/Chaos/SimdTypes.h, строка 175 · function

```
void Chaos::Private::TSimdRealf::SetValue(const int32 LaneIndex,const float F)
```

AST · строки 175–178

```
177 Записывает в V[LaneIndex] значение F
```

<a id="sym-1418004"></a>

## Chaos::Private::TSimdRealf::GetValue

Source/Runtime/Experimental/ChaosCore/Public/Chaos/SimdTypes.h, строка 180 · function

```
float Chaos::Private::TSimdRealf::GetValue(const int32 LaneIndex) const
```

Возвращает результат индексирования V значением LaneIndex. Проверка допустимости индекса внутри оператора [] зависит от типа V.

AST · строки 180–183

```
182 Возвращает V[LaneIndex]
```

<a id="sym-1418005"></a>

## Chaos::Private::TSimdRealf::SetValues

Source/Runtime/Experimental/ChaosCore/Public/Chaos/SimdTypes.h, строка 185 · function

```
void Chaos::Private::TSimdRealf::SetValues(const float F)
```

AST · строки 185–188

```
187 Записывает в *this значение Make(F)
```

<a id="sym-1418006"></a>

## Chaos::Private::TSimdRealf::Make

Source/Runtime/Experimental/ChaosCore/Public/Chaos/SimdTypes.h, строка 190 · prototype

```
TSimdRealf Chaos::Private::TSimdRealf::Make(const float F)
```

Реализация для этой записи пока не установлена.

<a id="sym-1418007"></a>

## Chaos::Private::TSimdRealf::Zero

Source/Runtime/Experimental/ChaosCore/Public/Chaos/SimdTypes.h, строка 191 · prototype

```
TSimdRealf Chaos::Private::TSimdRealf::Zero()
```

Реализация для этой записи пока не установлена.

<a id="sym-1418008"></a>

## Chaos::Private::TSimdRealf::One

Source/Runtime/Experimental/ChaosCore/Public/Chaos/SimdTypes.h, строка 192 · prototype

```
TSimdRealf Chaos::Private::TSimdRealf::One()
```

Реализация для этой записи пока не установлена.

<a id="sym-1418009"></a>

## Chaos::Private::TSimdVec3f::TSimdVec3f

Source/Runtime/Experimental/ChaosCore/Public/Chaos/SimdTypes.h, строка 211 · function

```
Chaos::Private::TSimdVec3f::TSimdVec3f()
```

AST · строки 211–213

```
212 Пустое тело функции.
```

<a id="sym-1418010"></a>

## Chaos::Private::TSimdVec3f::TSimdVec3f

Source/Runtime/Experimental/ChaosCore/Public/Chaos/SimdTypes.h, строка 215 · function

```
Chaos::Private::TSimdVec3f::TSimdVec3f(const FVec3f & V)
```

Передаёт управление SetValues с аргументами V. Сам вызов записан как отдельная инструкция.

AST · строки 215–218

```
217 Вызывает SetValues(V)
```

<a id="sym-1418011"></a>

## Chaos::Private::TSimdVec3f::SetValue

Source/Runtime/Experimental/ChaosCore/Public/Chaos/SimdTypes.h, строка 220 · function

```
void Chaos::Private::TSimdVec3f::SetValue(const int32 LaneIndex,const FVec3f & V)
```

AST · строки 220–225

```
222 Записывает в VX[LaneIndex] значение V.X
223 Записывает в VY[LaneIndex] значение V.Y
224 Записывает в VZ[LaneIndex] значение V.Z
```

<a id="sym-1418012"></a>

## Chaos::Private::TSimdVec3f::GetValue

Source/Runtime/Experimental/ChaosCore/Public/Chaos/SimdTypes.h, строка 227 · function

```
FVec3f Chaos::Private::TSimdVec3f::GetValue(const int32 LaneIndex) const
```

Возвращает результат FVec3f с аргументами VX[LaneIndex], VY[LaneIndex], VZ[LaneIndex]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 227–230

```
229 Возвращает FVec3f(VX[LaneIndex], VY[LaneIndex], VZ[LaneIndex])
```

<a id="sym-1418013"></a>

## Chaos::Private::TSimdVec3f::SetValues

Source/Runtime/Experimental/ChaosCore/Public/Chaos/SimdTypes.h, строка 232 · function

```
void Chaos::Private::TSimdVec3f::SetValues(const FVec3f & V)
```

AST · строки 232–235

```
234 Записывает в *this значение Make(V)
```

<a id="sym-1418014"></a>

## Chaos::Private::TSimdVec3f::Make

Source/Runtime/Experimental/ChaosCore/Public/Chaos/SimdTypes.h, строка 237 · function

```
TSimdVec3f Chaos::Private::TSimdVec3f::Make(const FVec3f & V)
```

AST · строки 237–245

```
239 Объявляет — TSimdVec3f Out;
240 Цикл — for (int32 LaneIndex = 0; LaneIndex < TNumLanes; ++LaneIndex)
242   Вызывает Out.SetValue(LaneIndex, V)
244 Возвращает Out
```

<a id="sym-1418015"></a>

## Chaos::Private::TSimdVec3f::Make

Source/Runtime/Experimental/ChaosCore/Public/Chaos/SimdTypes.h, строка 247 · function

```
TSimdVec3f Chaos::Private::TSimdVec3f::Make(const FVec3f & V0,const FVec3f & V1,const FVec3f & V2,const FVec3f & V3)
```

AST · строки 247–259

```
249 Объявляет — TSimdVec3f Out;
250 Если (TNumLanes == 4)
252   Вызывает Out.SetValue(0, V0)
253   Вызывает Out.SetValue(1, V1)
254   Вызывает Out.SetValue(2, V2)
255   Вызывает Out.SetValue(3, V3)
258 Возвращает Out
```

<a id="sym-1418016"></a>

## Chaos::Sweeps::ENUM_CLASS_FLAGS

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Sweeps.h, строка 13 · prototype

```
Chaos::Sweeps::ENUM_CLASS_FLAGS(ESweepFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1418017"></a>

## Chaos::Sweeps::SweepSphereVsSphere

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Sweeps.h, строка 15 · prototype

```
bool Chaos::Sweeps::SweepSphereVsSphere(const FVec3 & SweepStart,const FVec3 & SweepDir,const FReal SweepLength,const FReal Sphere0Radius,const FVec3 & Sphere1Center,const FReal Sphere1Radius,const ESweepFlags Flags,FReal & OutTime,FVec3 & OutPosition,FVec3 & OutNormal)
```

[Разбор связанной реализации](symbols-1418.md#sym-1417309)

<a id="sym-1418018"></a>

## Chaos::Sweeps::SweepSphereVsAabb

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Sweeps.h, строка 17 · prototype

```
bool Chaos::Sweeps::SweepSphereVsAabb(const FVec3 & SweepStart,const FVec3 & SweepDir,const FReal SweepLength,const FReal SphereRadius,const FVec3 & AabbMin,const FVec3 & AabbMax,const ESweepFlags Flags,FReal & OutTime,FVec3 & OutPosition,FVec3 & OutNormal,int32 & OutFaceIndex)
```

[Разбор связанной реализации](symbols-1418.md#sym-1417310)

<a id="sym-1418019"></a>

## Chaos::Sweeps::SweepSphereVsCapsule

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Sweeps.h, строка 19 · prototype

```
bool Chaos::Sweeps::SweepSphereVsCapsule(const FVec3 & SweepStart,const FVec3 & SweepDir,const FReal SweepLength,const FReal SphereRadius,const FReal CapsuleRadius,const FReal CapsuleHeight,const FVec3 & CapsuleAxis,const FVec3 & CapsuleX1,const FVec3 & CapsuleX2,const ESweepFlags Flags,FReal & OutTime,FVec3 & OutPosition,FVec3 & OutNormal)
```

[Разбор связанной реализации](symbols-1418.md#sym-1417311)

<a id="sym-1418020"></a>

## Chaos::Sweeps::SphereSphereMTD

Source/Runtime/Experimental/ChaosCore/Public/Chaos/SweepsMTD.h, строка 8 · prototype

```
void Chaos::Sweeps::SphereSphereMTD(const FVec3 & Sphere0Center,const FReal Sphere0Radius,const FVec3 & Sphere1Center,const FReal Sphere1Radius,FReal & OutTime,FVec3 & OutPosition,FVec3 & OutNormal)
```

[Разбор связанной реализации](symbols-1418.md#sym-1417312)

<a id="sym-1418021"></a>

## Chaos::Sweeps::AabbSphereMTD

Source/Runtime/Experimental/ChaosCore/Public/Chaos/SweepsMTD.h, строка 10 · prototype

```
void Chaos::Sweeps::AabbSphereMTD(const FVec3 & AabbMin,const FVec3 & AabbMax,const FVec3 & SphereCenter,const FReal SphereRadius,FReal & OutTime,FVec3 & OutPosition,FVec3 & OutNormal)
```

[Разбор связанной реализации](symbols-1418.md#sym-1417313)

<a id="sym-1418022"></a>

## Chaos::Sweeps::CapsuleSphereMTD

Source/Runtime/Experimental/ChaosCore/Public/Chaos/SweepsMTD.h, строка 12 · prototype

```
void Chaos::Sweeps::CapsuleSphereMTD(const FVec3 & CapsuleX1,const FVec3 & CapsuleX2,const FReal CapsuleRadius,const FVec3 & SphereCenter,const FReal SphereRadius,FReal & OutTime,FVec3 & OutPosition,FVec3 & OutNormal)
```

[Разбор связанной реализации](symbols-1418.md#sym-1417314)

<a id="sym-1418023"></a>

## _FTransform::_FTransform

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Transform.h, строка 16 · function

```
_FTransform::_FTransform()
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-1418024"></a>

## _FTransform::_FTransform

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Transform.h, строка 17 · function

```
_FTransform::_FTransform(const Chaos::TRotation<Chaos::FReal,3> & Rotation,const Chaos::TVector<Chaos::FReal,3> & Translation)
```

AST · строки 17–20

```
18 Инициализирует — : MRotation(Rotation), MTranslation(Translation)
19 Пустое тело функции.
```

<a id="sym-1418025"></a>

## _FTransform::_FTransform

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Transform.h, строка 21 · function

```
_FTransform::_FTransform(const FMatrix & Matrix)
```

AST · строки 21–40

```
23 Записывает в MTranslation[0] значение Matrix.M[0][3]
24 Записывает в MTranslation[1] значение Matrix.M[1][3]
25 Записывает в MTranslation[2] значение Matrix.M[2][3]
27 Объявляет — Chaos::FReal angle = sqrt(Matrix.M[0][0] * Matrix.M[0][0] + Matrix.M[1][0] * Matrix.M[1][0]);
28 Если (angle > 1e-6)
30   Записывает в MRotation[0] значение atan2(Matrix.M[2][1], Matrix.M[2][2])
31   Записывает в MRotation[1] значение atan2(-Matrix.M[2][0], angle)
32   Записывает в MRotation[2] значение atan2(Matrix.M[1][0], Matrix.M[0][0])
34 Иначе
36   Записывает в MRotation[0] значение atan2(-Matrix.M[1][2], Matrix.M[1][1])
37   Записывает в MRotation[1] значение atan2(-Matrix.M[2][0], angle)
38   Записывает в MRotation[2] значение 0
```

<a id="sym-1418026"></a>

## _FTransform::_FTransform

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Transform.h, строка 41 · function

```
_FTransform::_FTransform(const _FTransform & Transform)
```

AST · строки 41–44

```
42 Инициализирует — : MRotation(Transform.MRotation), MTranslation(Transform.MTranslation)
43 Пустое тело функции.
```

<a id="sym-1418027"></a>

## _FTransform::InverseTransformPosition

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Transform.h, строка 45 · function

```
Chaos::TVector<Chaos::FReal,3> _FTransform::InverseTransformPosition(const Chaos::TVector<Chaos::FReal,3> & Position)
```

AST · строки 45–50

```
47 Объявляет — Chaos::TVector<Chaos::FReal, 4> Position4(Position[0], Position[1], Position[2], 1);
48 Объявляет — Chaos::TVector<Chaos::FReal, 4> NewPosition = ToInverseMatrix() * Position4;
49 Возвращает Chaos::TVector<Chaos::FReal, 3>(NewPosition[0], NewPosition[1], NewPosition[2])
```

<a id="sym-1418028"></a>

## _FTransform::TransformVector

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Transform.h, строка 51 · function

```
Chaos::TVector<Chaos::FReal,3> _FTransform::TransformVector(const Chaos::TVector<Chaos::FReal,3> & Vector)
```

AST · строки 51–56

```
53 Объявляет — Chaos::TVector<Chaos::FReal, 4> Vector4(Vector[0], Vector[1], Vector[2], 0);
54 Объявляет — Chaos::TVector<Chaos::FReal, 4> NewVector = ToMatrix() * Vector4;
55 Возвращает Chaos::TVector<Chaos::FReal, 3>(NewVector[0], NewVector[1], NewVector[2])
```

<a id="sym-1418029"></a>

## _FTransform::InverseTransformVector

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Transform.h, строка 57 · function

```
Chaos::TVector<Chaos::FReal,3> _FTransform::InverseTransformVector(const Chaos::TVector<Chaos::FReal,3> & Vector)
```

AST · строки 57–62

```
59 Объявляет — Chaos::TVector<Chaos::FReal, 4> Vector4(Vector[0], Vector[1], Vector[2], 0);
60 Объявляет — Chaos::TVector<Chaos::FReal, 4> NewVector = ToInverseMatrix() * Vector4;
61 Возвращает Chaos::TVector<Chaos::FReal, 3>(NewVector[0], NewVector[1], NewVector[2])
```

<a id="sym-1418030"></a>

## _FTransform::InverseTransformVector

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Transform.h, строка 63 · function

```
Chaos::TVector<float,3> _FTransform::InverseTransformVector(const Chaos::TVector<float,3> & Vector)
```

AST · строки 63–68

```
65 Объявляет — Chaos::TVector<float, 4> Vector4(Vector[0], Vector[1], Vector[2], 0);
66 Объявляет — Chaos::TVector<float, 4> NewVector = ToInverseMatrix() * Vector4;
67 Возвращает Chaos::TVector<float, 3>(NewVector[0], NewVector[1], NewVector[2])
```

<a id="sym-1418031"></a>

## _FTransform::ToRotationMatrix

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Transform.h, строка 69 · function

```
Chaos::PMatrix<Chaos::FReal,3,3> _FTransform::ToRotationMatrix()
```

AST · строки 69–83

```
71 Возвращает Chaos::PMatrix<Chaos::FReal, 3, 3>( cos(MRotation[0]), sin(MRotation[0]), 0, -sin(MRotation[0]), cos(MRotation[0]), 0, 0, 0, 1) * Chaos::PMatrix<Chaos::FReal, 3, 3>( cos(MRotation[1]), 0, -sin(MRotation[1]), 0, 1, 0, sin(MRotation[1]), 0, cos(MRotation[1])) * Chaos::PMatrix<Chaos::FReal, 3, 3>( 1, 0, 0, 0, cos(MRotation[2]), sin(MRotation[2]), 0, -sin(MRotation[2]), cos(MRotation[2]))
```

<a id="sym-1418032"></a>

## _FTransform::ToMatrix

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Transform.h, строка 84 · function

```
Chaos::PMatrix<Chaos::FReal,4,4> _FTransform::ToMatrix()
```

AST · строки 84–92

```
86 Объявляет — auto RotationMatrix = ToRotationMatrix();
87 Возвращает Chaos::PMatrix<Chaos::FReal, 4, 4>( RotationMatrix.M[0][0], RotationMatrix.M[1][0], RotationMatrix.M[2][0], 0, RotationMatrix.M[0][1], RotationMatrix.M[1][1], RotationMatrix.M[2][1], 0, RotationMatrix.M[0][2], RotationMatrix.M[1][2], RotationMatrix.M[2][2], 0, MTranslation[0], MTranslation[1], MTranslation[2], 1)
```

<a id="sym-1418033"></a>

## _FTransform::ToInverseMatrix

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Transform.h, строка 93 · function

```
Chaos::PMatrix<Chaos::FReal,4,4> _FTransform::ToInverseMatrix()
```

AST · строки 93–102

```
95 Объявляет — auto RotationMatrix = ToRotationMatrix().GetTransposed();
96 Объявляет — auto Vector = (RotationMatrix * MTranslation) * -1;
97 Возвращает Chaos::PMatrix<Chaos::FReal, 4, 4>( RotationMatrix.M[0][0], RotationMatrix.M[1][0], RotationMatrix.M[2][0], 0, RotationMatrix.M[0][1], RotationMatrix.M[1][1], RotationMatrix.M[2][1], 0, RotationMatrix.M[0][2], RotationMatrix.M[1][2], RotationMatrix.M[2][2], 0, Vector[0], Vector[1], Vector[2], 1)
```

<a id="sym-1418034"></a>

## Chaos::TRigidTransform::TRigidTransform

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Transform.h, строка 117 · function

```
Chaos::TRigidTransform::TRigidTransform()
```

AST · строки 117–117

```
117 Пустое тело функции.
```

<a id="sym-1418035"></a>

## Chaos::TRigidTransform::~TRigidTransform

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Transform.h, строка 118 · prototype

```
Chaos::TRigidTransform::~TRigidTransform()
```

Явное объявление · строки 118–118

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1418036"></a>

## Chaos::TRigidTransform::TRigidTransform

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Transform.h, строка 126 · function

```
Chaos::TRigidTransform::TRigidTransform()
```

AST · строки 126–127

```
127 Инициализирует — : BaseTransform()
127 Пустое тело функции.
```

<a id="sym-1418037"></a>

## Chaos::TRigidTransform::TRigidTransform

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Transform.h, строка 128 · function

```
Chaos::TRigidTransform::TRigidTransform(const TVector<FReal,3> & Translation,const TRotation<FReal,3> & Rotation)
```

AST · строки 128–129

```
129 Инициализирует — : BaseTransform(Rotation, Translation)
129 Пустое тело функции.
```

<a id="sym-1418038"></a>

## Chaos::TRigidTransform::TRigidTransform

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Transform.h, строка 130 · function

```
Chaos::TRigidTransform::TRigidTransform(const FMatrix44d & Matrix)
```

AST · строки 130–131

```
131 Инициализирует — : BaseTransform(Matrix)
131 Пустое тело функции.
```

<a id="sym-1418039"></a>

## Chaos::TRigidTransform::TRigidTransform

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Transform.h, строка 132 · function

```
Chaos::TRigidTransform::TRigidTransform(const FMatrix44f & Matrix)
```

AST · строки 132–133

```
133 Инициализирует — : BaseTransform(FMatrix(Matrix))
133 Пустое тело функции.
```

<a id="sym-1418040"></a>

## Chaos::TRigidTransform::TRigidTransform

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Transform.h, строка 134 · function

```
Chaos::TRigidTransform::TRigidTransform(const BaseTransform & Transform)
```

AST · строки 134–135

```
135 Инициализирует — : BaseTransform(Transform)
135 Пустое тело функции.
```

<a id="sym-1418041"></a>

## Chaos::TRigidTransform::Inverse

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Transform.h, строка 136 · function

```
TRigidTransform<FReal,2> Chaos::TRigidTransform::Inverse() const
```

Возвращает результат BaseTransform::Inverse без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 136–139

```
138 Возвращает BaseTransform::Inverse()
```

<a id="sym-1418042"></a>

## Chaos::TRigidTransform::operator *

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Transform.h, строка 141 · function

```
TRigidTransform<FReal,2> Chaos::TRigidTransform::operator *(const TRigidTransform<FReal,2> & Other) const
```

AST · строки 141–144

```
143 Возвращает BaseTransform::operator*(Other)
```

<a id="sym-1418043"></a>

## Chaos::TRigidTransform::TRigidTransform

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Transform.h, строка 152 · function

```
Chaos::TRigidTransform::TRigidTransform()
```

AST · строки 152–153

```
153 Инициализирует — : BaseTransform()
153 Пустое тело функции.
```

<a id="sym-1418044"></a>

## Chaos::TRigidTransform::TRigidTransform

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Transform.h, строка 154 · function

```
Chaos::TRigidTransform::TRigidTransform(const TVector<FRealSingle,3> & Translation,const TRotation<FRealSingle,3> & Rotation)
```

AST · строки 154–155

```
155 Инициализирует — : BaseTransform(Rotation, Translation)
155 Пустое тело функции.
```

<a id="sym-1418045"></a>

## Chaos::TRigidTransform::TRigidTransform

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Transform.h, строка 156 · function

```
Chaos::TRigidTransform::TRigidTransform(const TVector<FRealSingle,3> & Translation,const TRotation<FRealSingle,3> & Rotation,const TVector<FRealSingle,3> & Scale)
```

AST · строки 156–157

```
157 Инициализирует — : BaseTransform(Rotation, Translation, Scale)
157 Пустое тело функции.
```

<a id="sym-1418046"></a>

## Chaos::TRigidTransform::TRigidTransform

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Transform.h, строка 158 · function

```
Chaos::TRigidTransform::TRigidTransform(const FMatrix44f & Matrix)
```

AST · строки 158–159

```
159 Инициализирует — : BaseTransform(Matrix)
159 Пустое тело функции.
```

<a id="sym-1418047"></a>

## Chaos::TRigidTransform::TRigidTransform

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Transform.h, строка 160 · function

```
Chaos::TRigidTransform::TRigidTransform(const FMatrix44d & Matrix)
```

AST · строки 160–161

```
161 Инициализирует — : BaseTransform(FMatrix44f(Matrix))
161 Пустое тело функции.
```

<a id="sym-1418048"></a>

## Chaos::TRigidTransform::TRigidTransform

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Transform.h, строка 162 · function

```
Chaos::TRigidTransform::TRigidTransform(TransformVectorRegister InRotation,TransformVectorRegister InTranslation)
```

AST · строки 162–163

```
163 Инициализирует — : BaseTransform(InRotation, InTranslation, GlobalVectorConstants::Float1110)
163 Пустое тело функции.
```

<a id="sym-1418049"></a>

## Chaos::TRigidTransform::TRigidTransform

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Transform.h, строка 164 · function

```
Chaos::TRigidTransform::TRigidTransform(const BaseTransform & Transform)
```

AST · строки 164–165

```
165 Инициализирует — : BaseTransform(Transform)
165 Пустое тело функции.
```

<a id="sym-1418050"></a>

## Chaos::TRigidTransform::TRigidTransform

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Transform.h, строка 167 · function

```
Chaos::TRigidTransform::TRigidTransform(const OtherType & Other)
```

AST · строки 167–168

```
168 Инициализирует — : BaseTransform(TRotation<FRealSingle, 3>(Other.GetRotation()), TVector<FRealSingle, 3>(Other.GetTranslation()))
168 Пустое тело функции.
```

<a id="sym-1418051"></a>

## Chaos::TRigidTransform::Inverse

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Transform.h, строка 170 · function

```
TRigidTransform<FRealSingle,3> Chaos::TRigidTransform::Inverse() const
```

Возвращает результат BaseTransform::Inverse без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–173

```
172 Возвращает BaseTransform::Inverse()
```

<a id="sym-1418052"></a>

## Chaos::TRigidTransform::ToMatrixWithScale

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Transform.h, строка 175 · function

```
PMatrix<FRealSingle,4,4> Chaos::TRigidTransform::ToMatrixWithScale() const
```

Возвращает результат BaseTransform::ToMatrixWithScale без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 175–178

```
177 Возвращает BaseTransform::ToMatrixWithScale()
```

<a id="sym-1418053"></a>

## Chaos::TRigidTransform::ToMatrixNoScale

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Transform.h, строка 180 · function

```
PMatrix<FRealSingle,4,4> Chaos::TRigidTransform::ToMatrixNoScale() const
```

Возвращает результат BaseTransform::ToMatrixNoScale без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 180–183

```
182 Возвращает BaseTransform::ToMatrixNoScale()
```

<a id="sym-1418054"></a>

## Chaos::TRigidTransform::operator *

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Transform.h, строка 185 · prototype

```
PMatrix<FRealSingle,4,4> Chaos::TRigidTransform::operator *(const PMatrix<FRealSingle,4,4> & Matrix) const
```

[Разбор связанной реализации](symbols-1418.md#sym-1417326)

<a id="sym-1418055"></a>

## Chaos::TRigidTransform::operator *

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Transform.h, строка 187 · function

```
TRigidTransform<FRealSingle,3> Chaos::TRigidTransform::operator *(const TRigidTransform<FRealSingle,3> & Other) const
```

AST · строки 187–190

```
189 Возвращает BaseTransform::operator*(Other)
```

<a id="sym-1418056"></a>

## Chaos::TRigidTransform::GetRelativeTransformNoScale

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Transform.h, строка 193 · function

```
TRigidTransform<FRealSingle,3> Chaos::TRigidTransform::GetRelativeTransformNoScale(const TRigidTransform<FRealSingle,3> & Other) const
```

AST · строки 193–220

```
195 Ветка препроцессора — #if ENABLE_VECTORIZED_TRANSFORM
203   Объявляет — TransformVectorRegister VQTranslation = VectorSet_W0(VectorSubtract(Translation, Other.Translation));
206   Объявляет — TransformVectorRegister VInverseRot = VectorQuaternionInverse(Other.Rotation);
207   Объявляет — TransformVectorRegister VTranslation = VectorQuaternionRotateVector(VInverseRot, VQTranslation);
210   Объявляет — TransformVectorRegister VRotation = VectorQuaternionMultiply2(VInverseRot, Rotation);
212   Возвращает TRigidTransform<FRealSingle, 3>(VRotation, VTranslation)
213   Ветка препроцессора — #else
215     Объявляет — TRotation<FRealSingle, 3> OtherInverse = Other.GetRotation().Inverse();
216     Возвращает TRigidTransform<FRealSingle, 3>( (OtherInverse * (GetTranslation() - Other.GetTranslation())), OtherInverse * GetRotation())
```

<a id="sym-1418057"></a>

## Chaos::TRigidTransform::TransformNormalNoScale

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Transform.h, строка 222 · function

```
TVector<FRealSingle,3> Chaos::TRigidTransform::TransformNormalNoScale(const TVector<FRealSingle,3> & Normal) const
```

Возвращает результат TransformVectorNoScale с аргументами Normal. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 222–225

```
224 Возвращает TransformVectorNoScale(Normal)
```

<a id="sym-1418058"></a>

## Chaos::TRigidTransform::TransformNormalUnsafe

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Transform.h, строка 228 · function

```
TVector<FRealSingle,3> Chaos::TRigidTransform::TransformNormalUnsafe(const TVector<FRealSingle,3> & Normal) const
```

AST · строки 228–240

```
230 Объявляет — const TVector<FRealSingle, 3> ScaledNormal = Normal / GetScale3D();
231 Объявляет — const FRealSingle ScaledNormal2 = ScaledNormal.SizeSquared();
232 Если (ScaledNormal2 > UE_SMALL_NUMBER)
234   Возвращает TransformNormalNoScale(ScaledNormal * FMath::InvSqrt(ScaledNormal2))
236 Иначе
238   Возвращает TransformNormalNoScale(Normal)
```

<a id="sym-1418059"></a>

## Chaos::TRigidTransform::TransformNormal

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Transform.h, строка 243 · function

```
TVector<FRealSingle,3> Chaos::TRigidTransform::TransformNormal(const TVector<FRealSingle,3> & Normal) const
```

AST · строки 243–261

```
246 Объявляет — const TVector<FRealSingle, 3>& S = GetScale3D();
247 Объявляет — FRealSingle DetSign = (S.X * S.Y * S.Z) < 0 ? (FRealSingle)-1 : (FRealSingle)1;
248 Объявляет — const TVector<FRealSingle, 3> SafeInvS(S.Y * S.Z * DetSign, S.X * S.Z * DetSign, S.X * S.Y * DetSign);
249 Объявляет — const TVector<FRealSingle, 3> ScaledNormal = SafeInvS * Normal;
250 Объявляет — const FRealSingle ScaledNormalLengthSq = ScaledNormal.SizeSquared();
252 Если (ScaledNormalLengthSq > UE_SMALL_NUMBER)
254   Возвращает TransformVectorNoScale(ScaledNormal * FMath::InvSqrt(ScaledNormalLengthSq))
257 Иначе
259   Возвращает TransformVectorNoScale(Normal)
```

<a id="sym-1418060"></a>

## Chaos::TRigidTransform::MultiplyNoScale

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Transform.h, строка 266 · function

```
TRigidTransform<FRealSingle,3> Chaos::TRigidTransform::MultiplyNoScale(const TRigidTransform<FRealSingle,3> & A,const TRigidTransform<FRealSingle,3> & B)
```

AST · строки 266–290

```
268 Объявляет — TRigidTransform<FRealSingle, 3> Result;
270 Ветка препроцессора — #if ENABLE_VECTORIZED_TRANSFORM
271   Объявляет — const TransformVectorRegister QuatA = A.Rotation;
272   Объявляет — const TransformVectorRegister QuatB = B.Rotation;
273   Объявляет — const TransformVectorRegister TranslateA = A.Translation;
274   Объявляет — const TransformVectorRegister TranslateB = B.Translation;
276   Объявляет — const TransformVectorRegister Rotation = VectorQuaternionMultiply2(QuatB, QuatA);
277   Объявляет — const TransformVectorRegister RotatedTranslate = VectorQuaternionRotateVector(QuatB, TranslateA);
278   Объявляет — const TransformVectorRegister Translation = VectorAdd(RotatedTranslate, TranslateB);
280   Записывает в Result.Rotation значение Rotation
281   Записывает в Result.Translation значение Translation
282   Записывает в Result.Scale3D значение VectorOne()
283   Ветка препроцессора — #else
284     Записывает в Result.Rotation значение B.Rotation * A.Rotation
285     Записывает в Result.Translation значение B.Rotation * A.Translation + B.Translation
286     Записывает в Result.Scale3D значение FVector3f::OneVector
289 Возвращает Result
```

<a id="sym-1418061"></a>

## Chaos::GetTypeHash

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Transform.h, строка 292 · function

```
uint32 Chaos::GetTypeHash(const TRigidTransform<FRealSingle,3> & InTransform)
```

AST · строки 292–295

```
294 Возвращает HashCombine(GetTypeHash(InTransform.GetTranslation()), HashCombine(GetTypeHash(InTransform.GetRotation().Euler()), GetTypeHash(InTransform.GetScale3D())))
```

<a id="sym-1418062"></a>

## Chaos::TRigidTransform::TRigidTransform

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Transform.h, строка 303 · function

```
Chaos::TRigidTransform::TRigidTransform()
```

AST · строки 303–304

```
304 Инициализирует — : BaseTransform()
304 Пустое тело функции.
```

<a id="sym-1418063"></a>

## Chaos::TRigidTransform::TRigidTransform

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Transform.h, строка 305 · function

```
Chaos::TRigidTransform::TRigidTransform(const TVector<FRealDouble,3> & Translation,const TRotation<FRealDouble,3> & Rotation)
```

AST · строки 305–306

```
306 Инициализирует — : BaseTransform(Rotation, Translation)
306 Пустое тело функции.
```

<a id="sym-1418064"></a>

## Chaos::TRigidTransform::TRigidTransform

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Transform.h, строка 307 · function

```
Chaos::TRigidTransform::TRigidTransform(const TVector<FRealDouble,3> & Translation,const TRotation<FRealDouble,3> & Rotation,const TVector<FRealDouble,3> & Scale)
```

AST · строки 307–308

```
308 Инициализирует — : BaseTransform(Rotation, Translation, Scale)
308 Пустое тело функции.
```

<a id="sym-1418065"></a>

## Chaos::TRigidTransform::TRigidTransform

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Transform.h, строка 309 · function

```
Chaos::TRigidTransform::TRigidTransform(const FMatrix44d & Matrix)
```

AST · строки 309–310

```
310 Инициализирует — : BaseTransform(Matrix)
310 Пустое тело функции.
```

<a id="sym-1418066"></a>

## Chaos::TRigidTransform::TRigidTransform

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Transform.h, строка 311 · function

```
Chaos::TRigidTransform::TRigidTransform(const FMatrix44f & Matrix)
```

AST · строки 311–312

```
312 Инициализирует — : BaseTransform(FMatrix44d(Matrix))
312 Пустое тело функции.
```

<a id="sym-1418067"></a>

## Chaos::TRigidTransform::TRigidTransform

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Transform.h, строка 313 · function

```
Chaos::TRigidTransform::TRigidTransform(TransformVectorRegister InRotation,TransformVectorRegister InTranslation)
```

AST · строки 313–314

```
314 Инициализирует — : BaseTransform(InRotation, InTranslation, GlobalVectorConstants::Double1110)
314 Пустое тело функции.
```

<a id="sym-1418068"></a>

## Chaos::TRigidTransform::TRigidTransform

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Transform.h, строка 315 · function

```
Chaos::TRigidTransform::TRigidTransform(const BaseTransform & Transform)
```

AST · строки 315–316

```
316 Инициализирует — : BaseTransform(Transform)
316 Пустое тело функции.
```

<a id="sym-1418069"></a>

## Chaos::TRigidTransform::TRigidTransform

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Transform.h, строка 318 · function

```
Chaos::TRigidTransform::TRigidTransform(const OtherType & Other)
```

AST · строки 318–319

```
319 Инициализирует — : BaseTransform(TRotation<FRealDouble, 3>(Other.GetRotation()), TVector<FRealDouble, 3>(Other.GetTranslation()))
319 Пустое тело функции.
```

<a id="sym-1418070"></a>

## Chaos::TRigidTransform::Inverse

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Transform.h, строка 321 · function

```
TRigidTransform<FRealDouble,3> Chaos::TRigidTransform::Inverse() const
```

Возвращает результат BaseTransform::Inverse без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 321–324

```
323 Возвращает BaseTransform::Inverse()
```

<a id="sym-1418071"></a>

## Chaos::TRigidTransform::ToMatrixWithScale

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Transform.h, строка 326 · function

```
PMatrix<FRealDouble,4,4> Chaos::TRigidTransform::ToMatrixWithScale() const
```

Возвращает результат BaseTransform::ToMatrixWithScale без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 326–329

```
328 Возвращает BaseTransform::ToMatrixWithScale()
```

<a id="sym-1418072"></a>

## Chaos::TRigidTransform::ToMatrixNoScale

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Transform.h, строка 331 · function

```
PMatrix<FRealDouble,4,4> Chaos::TRigidTransform::ToMatrixNoScale() const
```

Возвращает результат BaseTransform::ToMatrixNoScale без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 331–334

```
333 Возвращает BaseTransform::ToMatrixNoScale()
```

<a id="sym-1418073"></a>

## Chaos::TRigidTransform::operator *

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Transform.h, строка 336 · prototype

```
PMatrix<FRealDouble,4,4> Chaos::TRigidTransform::operator *(const Chaos::PMatrix<FRealDouble,4,4> & Matrix) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1418074"></a>

## Chaos::TRigidTransform::operator *

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Transform.h, строка 338 · function

```
TRigidTransform<FRealDouble,3> Chaos::TRigidTransform::operator *(const TRigidTransform<FRealDouble,3> & Other) const
```

AST · строки 338–341

```
340 Возвращает BaseTransform::operator*(Other)
```

<a id="sym-1418075"></a>

## Chaos::TRigidTransform::GetRelativeTransformNoScale

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Transform.h, строка 344 · function

```
TRigidTransform<FRealDouble,3> Chaos::TRigidTransform::GetRelativeTransformNoScale(const TRigidTransform<FRealDouble,3> & Other) const
```

AST · строки 344–371

```
346 Ветка препроцессора — #if ENABLE_VECTORIZED_TRANSFORM
354   Объявляет — TransformVectorRegister VQTranslation = VectorSet_W0(VectorSubtract(Translation, Other.Translation));
357   Объявляет — TransformVectorRegister VInverseRot = VectorQuaternionInverse(Other.Rotation);
358   Объявляет — TransformVectorRegister VTranslation = VectorQuaternionRotateVector(VInverseRot, VQTranslation);
361   Объявляет — TransformVectorRegister VRotation = VectorQuaternionMultiply2(VInverseRot, Rotation);
363   Возвращает TRigidTransform<FRealDouble, 3>(VRotation, VTranslation)
364   Ветка препроцессора — #else
366     Объявляет — TRotation<FRealDouble, 3> OtherInverse = Other.GetRotation().Inverse();
367     Возвращает TRigidTransform<FRealDouble, 3>( (OtherInverse * (GetTranslation() - Other.GetTranslation())), OtherInverse * GetRotation())
```

<a id="sym-1418076"></a>

## Chaos::TRigidTransform::TransformNormalNoScale

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Transform.h, строка 373 · function

```
TVector<FRealDouble,3> Chaos::TRigidTransform::TransformNormalNoScale(const TVector<FRealDouble,3> & Normal) const
```

Возвращает результат TransformVectorNoScale с аргументами Normal. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 373–376

```
375 Возвращает TransformVectorNoScale(Normal)
```

<a id="sym-1418077"></a>

## Chaos::TRigidTransform::TransformNormalUnsafe

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Transform.h, строка 379 · function

```
TVector<FRealDouble,3> Chaos::TRigidTransform::TransformNormalUnsafe(const TVector<FRealDouble,3> & Normal) const
```

AST · строки 379–391

```
381 Объявляет — const TVector<FRealDouble, 3> ScaledNormal = Normal / GetScale3D();
382 Объявляет — const FRealDouble ScaledNormal2 = ScaledNormal.SizeSquared();
383 Если (ScaledNormal2 > UE_SMALL_NUMBER)
385   Возвращает TransformNormalNoScale(ScaledNormal * FMath::InvSqrt(ScaledNormal2))
387 Иначе
389   Возвращает TransformNormalNoScale(Normal)
```

<a id="sym-1418078"></a>

## Chaos::TRigidTransform::TransformNormal

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Transform.h, строка 394 · function

```
TVector<FRealDouble,3> Chaos::TRigidTransform::TransformNormal(const TVector<FRealDouble,3> & Normal) const
```

AST · строки 394–412

```
397 Объявляет — const TVector<FRealDouble, 3>& S = GetScale3D();
398 Объявляет — FRealDouble DetSign = (S.X * S.Y * S.Z) < 0 ? (FRealDouble)-1 : (FRealDouble)1;
399 Объявляет — const TVector<FRealDouble, 3> SafeInvS(S.Y * S.Z * DetSign, S.X * S.Z * DetSign, S.X * S.Y * DetSign);
400 Объявляет — const TVector<FRealDouble, 3> ScaledNormal = SafeInvS * Normal;
401 Объявляет — const FRealDouble ScaledNormalLengthSq = ScaledNormal.SizeSquared();
403 Если (ScaledNormalLengthSq > UE_SMALL_NUMBER)
405   Возвращает TransformVectorNoScale(ScaledNormal * FMath::InvSqrt(ScaledNormalLengthSq))
408 Иначе
410   Возвращает TransformVectorNoScale(Normal)
```

<a id="sym-1418079"></a>

## Chaos::TRigidTransform::MultiplyNoScale

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Transform.h, строка 417 · function

```
TRigidTransform<FRealDouble,3> Chaos::TRigidTransform::MultiplyNoScale(const TRigidTransform<FRealDouble,3> & A,const TRigidTransform<FRealDouble,3> & B)
```

AST · строки 417–441

```
419 Объявляет — TRigidTransform<FRealDouble, 3> Result;
421 Ветка препроцессора — #if ENABLE_VECTORIZED_TRANSFORM
422   Объявляет — const TransformVectorRegister QuatA = A.Rotation;
423   Объявляет — const TransformVectorRegister QuatB = B.Rotation;
424   Объявляет — const TransformVectorRegister TranslateA = A.Translation;
425   Объявляет — const TransformVectorRegister TranslateB = B.Translation;
427   Объявляет — const TransformVectorRegister Rotation = VectorQuaternionMultiply2(QuatB, QuatA);
428   Объявляет — const TransformVectorRegister RotatedTranslate = VectorQuaternionRotateVector(QuatB, TranslateA);
429   Объявляет — const TransformVectorRegister Translation = VectorAdd(RotatedTranslate, TranslateB);
431   Записывает в Result.Rotation значение Rotation
432   Записывает в Result.Translation значение Translation
433   Записывает в Result.Scale3D значение VectorOne()
434   Ветка препроцессора — #else
435     Записывает в Result.Rotation значение B.Rotation * A.Rotation
436     Записывает в Result.Translation значение B.Rotation * A.Translation + B.Translation
437     Записывает в Result.Scale3D значение FVector3d::OneVector
440 Возвращает Result
```

<a id="sym-1418080"></a>

## Chaos::GetTypeHash

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Transform.h, строка 443 · function

```
uint32 Chaos::GetTypeHash(const TRigidTransform<FRealDouble,3> & InTransform)
```

AST · строки 443–446

```
445 Возвращает HashCombine(GetTypeHash(InTransform.GetTranslation()), HashCombine(GetTypeHash(InTransform.GetRotation().Euler()), GetTypeHash(InTransform.GetScale3D())))
```

<a id="sym-1418081"></a>

## FMath::Sqrt

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 23 · function

```
float FMath::Sqrt(float v)
```

Возвращает результат sqrt с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–23

```
23 Возвращает sqrt(v)
```

<a id="sym-1418082"></a>

## FMath::Sqrt

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 24 · function

```
double FMath::Sqrt(double v)
```

Возвращает результат sqrt с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–24

```
24 Возвращает sqrt(v)
```

<a id="sym-1418083"></a>

## FMath::Atan2

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 25 · function

```
float FMath::Atan2(float x,float y)
```

Возвращает результат atan2 с аргументами x, y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–25

```
25 Возвращает atan2(x, y)
```

<a id="sym-1418084"></a>

## FMath::Atan2

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 26 · function

```
double FMath::Atan2(double x,double y)
```

Возвращает результат atan2 с аргументами x, y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–26

```
26 Возвращает atan2(x, y)
```

<a id="sym-1418085"></a>

## Chaos::TVector::TVector

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 48 · prototype

```
Chaos::TVector::TVector(const TVector &)
```

Явное объявление · строки 48–48

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1418086"></a>

## Chaos::TVector::operator =

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 49 · prototype

```
TVector & Chaos::TVector::operator =(const TVector &)
```

Явное объявление · строки 49–49

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1418087"></a>

## Chaos::TVector::TVector

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 51 · prototype

```
Chaos::TVector::TVector()
```

Явное объявление · строки 51–51

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1418088"></a>

## Chaos::TVector::TVector

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 53 · function

```
Chaos::TVector::TVector(const FElement & Element)
```

AST · строки 53–59

```
55 Цикл — for (int32 i = 0; i < NumElements; ++i)
57   Записывает в V[i] значение Element
```

<a id="sym-1418089"></a>

## Chaos::TVector::TVector

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 61 · function

```
Chaos::TVector::TVector(std::initializer_list<T> InElements)
```

AST · строки 61–69

```
63 Вызывает check(InElements.size() == NumElements)
64 Объявляет — FElement* Element = &V[0];
65 Цикл — for (auto InIt = InElements.begin(); InIt != InElements.end(); ++InIt)
67   Записывает в *Element++ значение *InIt
```

<a id="sym-1418090"></a>

## Chaos::TVector::TVector

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 72 · function

```
Chaos::TVector::TVector(const T & V0,const T & V1)
```

AST · строки 72–76

```
74 Записывает в V[0] значение V0
75 Записывает в V[1] значение V1
```

<a id="sym-1418091"></a>

## Chaos::TVector::TVector

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 79 · function

```
Chaos::TVector::TVector(const T & V0,const T & V1,const T & V2)
```

AST · строки 79–84

```
81 Записывает в V[0] значение V0
82 Записывает в V[1] значение V1
83 Записывает в V[2] значение V2
```

<a id="sym-1418092"></a>

## Chaos::TVector::TVector

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 87 · function

```
Chaos::TVector::TVector(const T & V0,const T & V1,const T & V2,const T & V3)
```

AST · строки 87–93

```
89 Записывает в V[0] значение V0
90 Записывает в V[1] значение V1
91 Записывает в V[2] значение V2
92 Записывает в V[3] значение V3
```

<a id="sym-1418093"></a>

## Chaos::TVector::TVector

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 97 · function

```
Chaos::TVector::TVector(const FVector3f & Other)
```

AST · строки 97–102

```
99 Записывает в V[0] значение static_cast<FElement>(Other.X)
100 Записывает в V[1] значение static_cast<FElement>(Other.Y)
101 Записывает в V[2] значение static_cast<FElement>(Other.Z)
```

<a id="sym-1418094"></a>

## Chaos::TVector::TVector

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 104 · function

```
Chaos::TVector::TVector(const FVector3d & Other)
```

AST · строки 104–109

```
106 Записывает в V[0] значение static_cast<FElement>(Other.X)
107 Записывает в V[1] значение static_cast<FElement>(Other.Y)
108 Записывает в V[2] значение static_cast<FElement>(Other.Z)
```

<a id="sym-1418095"></a>

## Chaos::TVector::TVector

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 113 · function

```
Chaos::TVector::TVector(const TVector<T2,d> & Other)
```

AST · строки 113–119

```
115 Цикл — for (int32 i = 0; i < NumElements; ++i)
117   Записывает в V[i] значение static_cast<T>(Other[i])
```

<a id="sym-1418096"></a>

## Chaos::TVector::operator =

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 122 · function

```
TVector<T,d> & Chaos::TVector::operator =(const TVector<T2,d> & Other)
```

Границы Ctags · строки 122–129

```
124 Цикл — for (int32 i = 0; i < NumElements; ++i)
126   Записывает в (*this)[i] значение Other[i]
128 Возвращает *this
```

<a id="sym-1418097"></a>

## Chaos::TVector::operator []

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 131 · function

```
FElement & Chaos::TVector::operator [](int Index)
```

Границы Ctags · строки 131–139

```
133 Если (FTraits::RequireRangeCheck)
135   Вызывает check(Index >= 0)
136   Вызывает check(Index < NumElements)
138 Возвращает V[Index]
```

<a id="sym-1418098"></a>

## Chaos::TVector::operator []

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 141 · function

```
const FElement & Chaos::TVector::operator [](int Index) const
```

Границы Ctags · строки 141–149

```
143 Если (FTraits::RequireRangeCheck)
145   Вызывает check(Index >= 0)
146   Вызывает check(Index < NumElements)
148 Возвращает V[Index]
```

<a id="sym-1418099"></a>

## Chaos::TVector::Num

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 151 · function

```
int32 Chaos::TVector::Num() const
```

AST · строки 151–154

```
153 Возвращает NumElements
```

<a id="sym-1418100"></a>

## Chaos::TVector::TVector

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 157 · function

```
Chaos::TVector::TVector(std::istream & Stream)
```

AST · строки 157–163

```
159 Цикл — for (int32 i = 0; i < NumElements; ++i)
161   Вызывает Stream.read(reinterpret_cast<char*>(&V[i]), sizeof(FElement))
```

<a id="sym-1418101"></a>

## Chaos::TVector::Write

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 164 · function

```
void Chaos::TVector::Write(std::ostream & Stream) const
```

AST · строки 164–170

```
166 Цикл — for (int32 i = 0; i < NumElements; ++i)
168   Вызывает Stream.write(reinterpret_cast<const char*>(&V[i]), sizeof(FElement))
```

<a id="sym-1418102"></a>

## Chaos::operator ==

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 172 · function

```
bool Chaos::operator ==(const TVector<T,d> & L,const TVector<T,d> & R)
```

AST · строки 172–182

```
174 Цикл — for (int32 i = 0; i < NumElements; ++i)
176   Если (L.V[i] != R.V[i])
178     Возвращает false
181 Возвращает true
```

<a id="sym-1418103"></a>

## Chaos::operator !=

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 184 · function

```
bool Chaos::operator !=(const TVector<T,d> & L,const TVector<T,d> & R)
```

AST · строки 184–187

```
186 Возвращает !(L == R)
```

<a id="sym-1418104"></a>

## Chaos::TVector::ContainsNaN

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 189 · function

```
bool Chaos::TVector::ContainsNaN() const
```

AST · строки 189–200

```
191 Цикл — for (int32 i = 0; i < NumElements; ++i)
193   Если (!FMath::IsFinite(V[i]))
195     Возвращает true
199 Возвращает false
```

<a id="sym-1418105"></a>

## Chaos::TVector::TVector

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 396 · prototype

```
Chaos::TVector::TVector()
```

Явное объявление · строки 396–396

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1418106"></a>

## Chaos::TVector::TVector

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 398 · function

```
Chaos::TVector::TVector(const FReal x)
```

AST · строки 398–399

```
399 Инициализирует — : BaseType(x, x, x, x)
399 Пустое тело функции.
```

<a id="sym-1418107"></a>

## Chaos::TVector::TVector

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 400 · function

```
Chaos::TVector::TVector(const FReal x,const FReal y,const FReal z,const FReal w)
```

AST · строки 400–401

```
401 Инициализирует — : BaseType(x, y, z, w)
401 Пустое тело функции.
```

<a id="sym-1418108"></a>

## Chaos::TVector::TVector

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 402 · function

```
Chaos::TVector::TVector(const BaseType & vec)
```

AST · строки 402–403

```
403 Инициализирует — : BaseType(vec)
403 Пустое тело функции.
```

<a id="sym-1418109"></a>

## Chaos::TVector::TVector

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 415 · prototype

```
Chaos::TVector::TVector()
```

Явное объявление · строки 415–415

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1418110"></a>

## Chaos::TVector::TVector

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 417 · function

```
Chaos::TVector::TVector(const FRealSingle x)
```

AST · строки 417–418

```
418 Инициализирует — : UE::Math::TVector<FRealSingle>(x, x, x)
418 Пустое тело функции.
```

<a id="sym-1418111"></a>

## Chaos::TVector::TVector

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 419 · function

```
Chaos::TVector::TVector(const FRealSingle x,const FRealSingle y,const FRealSingle z)
```

AST · строки 419–420

```
420 Инициализирует — : UE::Math::TVector<FRealSingle>(x, y, z)
420 Пустое тело функции.
```

<a id="sym-1418112"></a>

## Chaos::TVector::TVector

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 421 · function

```
Chaos::TVector::TVector(const UE::Math::TVector<FRealSingle> & vec)
```

AST · строки 421–422

```
422 Инициализирует — : UE::Math::TVector<FRealSingle>((UE::Math::TVector<FRealSingle>)vec)
422 Пустое тело функции.
```

<a id="sym-1418113"></a>

## Chaos::TVector::TVector

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 423 · function

```
Chaos::TVector::TVector(const UE::Math::TVector<FRealDouble> & vec)
```

AST · строки 423–424

```
424 Инициализирует — : UE::Math::TVector<FRealSingle>((UE::Math::TVector<FRealSingle>)vec)
424 Пустое тело функции.
```

<a id="sym-1418114"></a>

## Chaos::TVector::TVector

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 425 · function

```
Chaos::TVector::TVector(const UE::Math::TVector4<FRealSingle> & vec)
```

AST · строки 425–426

```
426 Инициализирует — : UE::Math::TVector<FRealSingle>(vec.X, vec.Y, vec.Z)
426 Пустое тело функции.
```

<a id="sym-1418115"></a>

## Chaos::TVector::TVector

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 427 · function

```
Chaos::TVector::TVector(const UE::Math::TVector4<FRealDouble> & vec)
```

AST · строки 427–428

```
428 Инициализирует — : UE::Math::TVector<FRealSingle>((UE::Math::TVector4<FRealSingle>)vec)
428 Пустое тело функции.
```

<a id="sym-1418116"></a>

## Chaos::TVector::TVector

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 431 · function

```
Chaos::TVector::TVector(std::istream & Stream)
```

AST · строки 431–436

```
433 Вызывает Stream.read(reinterpret_cast<char*>(&X), sizeof(X))
434 Вызывает Stream.read(reinterpret_cast<char*>(&Y), sizeof(Y))
435 Вызывает Stream.read(reinterpret_cast<char*>(&Z), sizeof(Z))
```

<a id="sym-1418117"></a>

## Chaos::TVector::Write

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 438 · function

```
void Chaos::TVector::Write(std::ostream & Stream) const
```

AST · строки 438–443

```
440 Вызывает Stream.write(reinterpret_cast<const char*>(&X), sizeof(X))
441 Вызывает Stream.write(reinterpret_cast<const char*>(&Y), sizeof(Y))
442 Вызывает Stream.write(reinterpret_cast<const char*>(&Z), sizeof(Z))
```

<a id="sym-1418118"></a>

## Chaos::TVector::Lerp

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 445 · function

```
TVector<FRealSingle,3> Chaos::TVector::Lerp(const TVector<FRealSingle,3> & V1,const TVector<FRealSingle,3> & V2,const FRealSingle F)
```

AST · строки 445–445

```
445 Возвращает FMath::Lerp<UE::Math::TVector<FRealSingle>, FRealSingle>(V1, V2, F)
```

<a id="sym-1418119"></a>

## Chaos::TVector::CrossProduct

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 446 · function

```
TVector<FRealSingle,3> Chaos::TVector::CrossProduct(const TVector<FRealSingle,3> & V1,const TVector<FRealSingle,3> & V2)
```

AST · строки 446–446

```
446 Возвращает UE::Math::TVector<FRealSingle>::CrossProduct(V1, V2)
```

<a id="sym-1418120"></a>

## Chaos::TVector::DotProduct

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 447 · function

```
FRealSingle Chaos::TVector::DotProduct(const TVector<FRealSingle,3> & V1,const TVector<FRealSingle,3> & V2)
```

AST · строки 447–447

```
447 Возвращает UE::Math::TVector<FRealSingle>::DotProduct(V1, V2)
```

<a id="sym-1418121"></a>

## Chaos::TVector::operator <=

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 448 · function

```
bool Chaos::TVector::operator <=(const TVector<FRealSingle,3> & V) const
```

AST · строки 448–451

```
450 Возвращает X <= V.X && Y <= V.Y && Z <= V.Z
```

<a id="sym-1418122"></a>

## Chaos::TVector::operator >=

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 452 · function

```
bool Chaos::TVector::operator >=(const TVector<FRealSingle,3> & V) const
```

AST · строки 452–455

```
454 Возвращает X >= V.X && Y >= V.Y && Z >= V.Z
```

<a id="sym-1418123"></a>

## Chaos::TVector::operator -

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 456 · function

```
TVector<FRealSingle,3> Chaos::TVector::operator -() const
```

AST · строки 456–459

```
458 Возвращает TVector<FRealSingle, 3>(-X, -Y, -Z)
```

<a id="sym-1418124"></a>

## Chaos::TVector::operator +

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 460 · function

```
TVector<FRealSingle,3> Chaos::TVector::operator +(const FRealSingle Other) const
```

AST · строки 460–463

```
462 Возвращает TVector<FRealSingle, 3>(X + Other, Y + Other, Z + Other)
```

<a id="sym-1418125"></a>

## Chaos::TVector::operator -

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 464 · function

```
TVector<FRealSingle,3> Chaos::TVector::operator -(const FRealSingle Other) const
```

AST · строки 464–467

```
466 Возвращает TVector<FRealSingle, 3>(X - Other, Y - Other, Z - Other)
```

<a id="sym-1418126"></a>

## Chaos::TVector::operator *

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 468 · function

```
TVector<FRealSingle,3> Chaos::TVector::operator *(const FRealSingle Other) const
```

AST · строки 468–471

```
470 Возвращает TVector<FRealSingle, 3>(X * Other, Y * Other, Z * Other)
```

<a id="sym-1418127"></a>

## Chaos::TVector::operator /

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 472 · function

```
TVector<FRealSingle,3> Chaos::TVector::operator /(const FRealSingle Other) const
```

AST · строки 472–475

```
474 Возвращает TVector<FRealSingle, 3>(X / Other, Y / Other, Z / Other)
```

<a id="sym-1418128"></a>

## Chaos::operator /

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 476 · function

```
TVector<FRealSingle,3> Chaos::operator /(const FRealSingle S,const TVector<FRealSingle,3> & V)
```

AST · строки 476–479

```
478 Возвращает TVector<FRealSingle, 3>(S / V.X, S / V.Y, S / V.Z)
```

<a id="sym-1418129"></a>

## Chaos::TVector::operator +

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 480 · function

```
TVector<FRealSingle,3> Chaos::TVector::operator +(const TVector<FRealSingle,3> & Other) const
```

AST · строки 480–483

```
482 Возвращает TVector<FRealSingle, 3>(X + Other[0], Y + Other[1], Z + Other[2])
```

<a id="sym-1418130"></a>

## Chaos::TVector::operator -

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 484 · function

```
TVector<FRealSingle,3> Chaos::TVector::operator -(const TVector<FRealSingle,3> & Other) const
```

AST · строки 484–487

```
486 Возвращает TVector<FRealSingle, 3>(X - Other[0], Y - Other[1], Z - Other[2])
```

<a id="sym-1418131"></a>

## Chaos::TVector::operator *

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 488 · function

```
TVector<FRealSingle,3> Chaos::TVector::operator *(const TVector<FRealSingle,3> & Other) const
```

AST · строки 488–491

```
490 Возвращает TVector<FRealSingle, 3>(X * Other[0], Y * Other[1], Z * Other[2])
```

<a id="sym-1418132"></a>

## Chaos::TVector::operator /

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 492 · function

```
TVector<FRealSingle,3> Chaos::TVector::operator /(const TVector<FRealSingle,3> & Other) const
```

AST · строки 492–495

```
494 Возвращает TVector<FRealSingle, 3>(X / Other[0], Y / Other[1], Z / Other[2])
```

<a id="sym-1418133"></a>

## Chaos::TVector::operator +

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 497 · function

```
TVector<FRealSingle,3> Chaos::TVector::operator +(const TVector<T2,3> & Other) const
```

AST · строки 497–500

```
499 Возвращает TVector<FRealSingle, 3>(X + static_cast<FRealSingle>(Other[0]), Y + static_cast<FRealSingle>(Other[1]), Z + static_cast<FRealSingle>(Other[2]))
```

<a id="sym-1418134"></a>

## Chaos::TVector::operator -

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 502 · function

```
TVector<FRealSingle,3> Chaos::TVector::operator -(const TVector<T2,3> & Other) const
```

AST · строки 502–505

```
504 Возвращает TVector<FRealSingle, 3>(X - static_cast<FRealSingle>(Other[0]), Y - static_cast<FRealSingle>(Other[1]), Z - static_cast<FRealSingle>(Other[2]))
```

<a id="sym-1418135"></a>

## Chaos::TVector::operator *

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 507 · function

```
TVector<FRealSingle,3> Chaos::TVector::operator *(const TVector<T2,3> & Other) const
```

AST · строки 507–510

```
509 Возвращает TVector<FRealSingle, 3>(X * static_cast<FRealSingle>(Other[0]), Y * static_cast<FRealSingle>(Other[1]), Z * static_cast<FRealSingle>(Other[2]))
```

<a id="sym-1418136"></a>

## Chaos::TVector::operator /

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 512 · function

```
TVector<FRealSingle,3> Chaos::TVector::operator /(const TVector<T2,3> & Other) const
```

AST · строки 512–515

```
514 Возвращает TVector<FRealSingle, 3>(X / static_cast<FRealSingle>(Other[0]), Y / static_cast<FRealSingle>(Other[1]), Z / static_cast<FRealSingle>(Other[2]))
```

<a id="sym-1418137"></a>

## Chaos::TVector::Product

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 516 · function

```
FRealSingle Chaos::TVector::Product() const
```

AST · строки 516–519

```
518 Возвращает X * Y * Z
```

<a id="sym-1418138"></a>

## Chaos::TVector::Max

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 520 · function

```
FRealSingle Chaos::TVector::Max() const
```

AST · строки 520–523

```
522 Возвращает (X > Y && X > Z) ? X : (Y > Z ? Y : Z)
```

<a id="sym-1418139"></a>

## Chaos::TVector::Min

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 524 · function

```
FRealSingle Chaos::TVector::Min() const
```

AST · строки 524–527

```
526 Возвращает (X < Y && X < Z) ? X : (Y < Z ? Y : Z)
```

<a id="sym-1418140"></a>

## Chaos::TVector::MaxAxis

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 528 · function

```
int32 Chaos::TVector::MaxAxis() const
```

AST · строки 528–531

```
530 Возвращает (X > Y && X > Z) ? 0 : (Y > Z ? 1 : 2)
```

<a id="sym-1418141"></a>

## Chaos::TVector::Mid

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 532 · function

```
FRealSingle Chaos::TVector::Mid() const
```

AST · строки 532–535

```
534 Возвращает (X == Y || !((Y < X) ^ (X < Z))) ? X : !((X < Y) ^ (Y < Z)) ? Y : Z
```

<a id="sym-1418142"></a>

## Chaos::TVector::ComponentwiseMin

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 536 · function

```
TVector<FRealSingle,3> Chaos::TVector::ComponentwiseMin(const TVector<FRealSingle,3> & Other) const
```

AST · строки 536–536

```
536 Возвращает {FMath::Min(X,Other.X), FMath::Min(Y,Other.Y), FMath::Min(Z,Other.Z)}
```

<a id="sym-1418143"></a>

## Chaos::TVector::ComponentwiseMax

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 537 · function

```
TVector<FRealSingle,3> Chaos::TVector::ComponentwiseMax(const TVector<FRealSingle,3> & Other) const
```

AST · строки 537–537

```
537 Возвращает {FMath::Max(X,Other.X), FMath::Max(Y,Other.Y), FMath::Max(Z,Other.Z)}
```

<a id="sym-1418144"></a>

## Chaos::TVector::Max

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 538 · function

```
TVector<FRealSingle,3> Chaos::TVector::Max(const TVector<FRealSingle,3> & V1,const TVector<FRealSingle,3> & V2)
```

AST · строки 538–541

```
540 Возвращает TVector<FRealSingle, 3>(V1.X > V2.X ? V1.X : V2.X, V1.Y > V2.Y ? V1.Y : V2.Y, V1.Z > V2.Z ? V1.Z : V2.Z)
```

<a id="sym-1418145"></a>

## Chaos::TVector::FlushToZero

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 542 · function

```
void Chaos::TVector::FlushToZero(FRealSingle Epsilon)
```

AST · строки 542–547

```
544 Если ((X >= -Epsilon) && (X <= Epsilon))
544   Записывает в X значение 0.0f
545 Если ((Y >= -Epsilon) && (Y <= Epsilon))
545   Записывает в Y значение 0.0f
546 Если ((Z >= -Epsilon) && (Z <= Epsilon))
546   Записывает в Z значение 0.0f
```

<a id="sym-1418146"></a>

## Chaos::TVector::AxisVector

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 548 · function

```
TVector<FRealSingle,3> Chaos::TVector::AxisVector(const int32 Axis)
```

AST · строки 548–549

```
549 Возвращает Axis == 0 ? TVector<FRealSingle, 3>(1.f, 0.f, 0.f) : (Axis == 1 ? TVector<FRealSingle, 3>(0.f, 1.f, 0.f) : TVector<FRealSingle, 3>(0.f, 0.f, 1.f))
```

<a id="sym-1418147"></a>

## Chaos::TVector::MaxAndAxis

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 550 · function

```
Pair<FRealSingle,int32> Chaos::TVector::MaxAndAxis(const TVector<FRealSingle,3> & V1,const TVector<FRealSingle,3> & V2)
```

AST · строки 550–567

```
552 Объявляет — const TVector<FRealSingle, 3> max = Max(V1, V2);
553 Если (max.X > max.Y)
555   Если (max.X > max.Z)
556     Возвращает MakePair(max.X, 0)
557   Иначе
558     Возвращает MakePair(max.Z, 2)
560 Иначе
562   Если (max.Y > max.Z)
563     Возвращает MakePair(max.Y, 1)
564   Иначе
565     Возвращает MakePair(max.Z, 2)
```

<a id="sym-1418148"></a>

## Chaos::TVector::SafeNormalize

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 568 · function

```
FRealSingle Chaos::TVector::SafeNormalize(FRealSingle Epsilon=1e-4f)
```

AST · строки 568–579

```
570 Объявляет — FRealSingle Size = SizeSquared();
571 Если (Size < Epsilon)
573   Записывает в *this значение AxisVector(0)
574   Возвращает 0.f
576 Записывает в Size значение FMath::Sqrt(Size)
577 Записывает в *this значение (*this) / Size
578 Возвращает Size
```

<a id="sym-1418149"></a>

## Chaos::TVector::GetOrthogonalVector

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 580 · function

```
TVector<FRealSingle,3> Chaos::TVector::GetOrthogonalVector() const
```

AST · строки 580–595

```
582 Объявляет — TVector<FRealSingle, 3> AbsVector(FMath::Abs(X), FMath::Abs(Y), FMath::Abs(Z));
583 Если ((AbsVector.X <= AbsVector.Y) && (AbsVector.X <= AbsVector.Z))
586   Возвращает TVector<FRealSingle, 3>(0, Z, -Y)
588 Если ((AbsVector.Z <= AbsVector.X) && (AbsVector.Z <= AbsVector.Y))
591   Возвращает TVector<FRealSingle, 3>(Y, -X, 0)
594 Возвращает TVector<FRealSingle, 3>(-Z, 0, X)
```

<a id="sym-1418150"></a>

## Chaos::TVector::AngleBetween

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 596 · function

```
FRealSingle Chaos::TVector::AngleBetween(const TVector<FRealSingle,3> & V1,const TVector<FRealSingle,3> & V2)
```

AST · строки 596–601

```
598 Объявляет — FRealSingle s = CrossProduct(V1, V2).Size();
599 Объявляет — FRealSingle c = DotProduct(V1, V2);
600 Возвращает FMath::Atan2(s, c)
```

<a id="sym-1418151"></a>

## Chaos::TVector::CalculateVelocity

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 603 · function

```
TVector<FRealSingle,3> Chaos::TVector::CalculateVelocity(const TVector<FRealSingle,3> & P0,const TVector<FRealSingle,3> & P1,const FRealSingle Dt)
```

AST · строки 603–606

```
605 Возвращает (P1 - P0) / Dt
```

<a id="sym-1418152"></a>

## Chaos::TVector::IsNearlyEqual

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 608 · function

```
bool Chaos::TVector::IsNearlyEqual(const TVector<FRealSingle,3> & A,const TVector<FRealSingle,3> & B,const FRealSingle Epsilon)
```

AST · строки 608–611

```
610 Возвращает (B - A).IsNearlyZero(Epsilon)
```

<a id="sym-1418153"></a>

## Chaos::TVector::TVector

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 624 · prototype

```
Chaos::TVector::TVector()
```

Явное объявление · строки 624–624

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1418154"></a>

## Chaos::TVector::TVector

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 626 · function

```
Chaos::TVector::TVector(const FRealDouble x)
```

AST · строки 626–627

```
627 Инициализирует — : UE::Math::TVector<FRealDouble>(x, x, x)
627 Пустое тело функции.
```

<a id="sym-1418155"></a>

## Chaos::TVector::TVector

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 628 · function

```
Chaos::TVector::TVector(const FRealDouble x,const FRealDouble y,const FRealDouble z)
```

AST · строки 628–629

```
629 Инициализирует — : UE::Math::TVector<FRealDouble>(x, y, z)
629 Пустое тело функции.
```

<a id="sym-1418156"></a>

## Chaos::TVector::TVector

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 630 · function

```
Chaos::TVector::TVector(const UE::Math::TVector<FRealSingle> & vec)
```

AST · строки 630–631

```
631 Инициализирует — : UE::Math::TVector<FRealDouble>((UE::Math::TVector<FRealDouble>)vec)
631 Пустое тело функции.
```

<a id="sym-1418157"></a>

## Chaos::TVector::TVector

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 632 · function

```
Chaos::TVector::TVector(const UE::Math::TVector<FRealDouble> & vec)
```

AST · строки 632–633

```
633 Инициализирует — : UE::Math::TVector<FRealDouble>((UE::Math::TVector<FRealDouble>)vec)
633 Пустое тело функции.
```

<a id="sym-1418158"></a>

## Chaos::TVector::TVector

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 634 · function

```
Chaos::TVector::TVector(const FVector4 & vec)
```

AST · строки 634–635

```
635 Инициализирует — : UE::Math::TVector<FRealDouble>(vec.X, vec.Y, vec.Z)
635 Пустое тело функции.
```

<a id="sym-1418159"></a>

## Chaos::TVector::TVector

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 637 · function

```
Chaos::TVector::TVector(std::istream & Stream)
```

AST · строки 637–642

```
639 Вызывает Stream.read(reinterpret_cast<char*>(&X), sizeof(X))
640 Вызывает Stream.read(reinterpret_cast<char*>(&Y), sizeof(Y))
641 Вызывает Stream.read(reinterpret_cast<char*>(&Z), sizeof(Z))
```

<a id="sym-1418160"></a>

## Chaos::TVector::Write

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 644 · function

```
void Chaos::TVector::Write(std::ostream & Stream) const
```

AST · строки 644–649

```
646 Вызывает Stream.write(reinterpret_cast<const char*>(&X), sizeof(X))
647 Вызывает Stream.write(reinterpret_cast<const char*>(&Y), sizeof(Y))
648 Вызывает Stream.write(reinterpret_cast<const char*>(&Z), sizeof(Z))
```

<a id="sym-1418161"></a>

## Chaos::TVector::Lerp

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 651 · function

```
TVector<FRealDouble,3> Chaos::TVector::Lerp(const TVector<FRealDouble,3> & V1,const TVector<FRealDouble,3> & V2,const FRealDouble F)
```

AST · строки 651–651

```
651 Возвращает FMath::Lerp<UE::Math::TVector<FRealDouble>, FRealDouble>(V1, V2, F)
```

<a id="sym-1418162"></a>

## Chaos::TVector::CrossProduct

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 652 · function

```
TVector<FRealDouble,3> Chaos::TVector::CrossProduct(const TVector<FRealDouble,3> & V1,const TVector<FRealDouble,3> & V2)
```

AST · строки 652–652

```
652 Возвращает UE::Math::TVector<FRealDouble>::CrossProduct(V1, V2)
```

<a id="sym-1418163"></a>

## Chaos::TVector::DotProduct

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 653 · function

```
FRealDouble Chaos::TVector::DotProduct(const TVector<FRealDouble,3> & V1,const TVector<FRealDouble,3> & V2)
```

AST · строки 653–653

```
653 Возвращает UE::Math::TVector<FRealDouble>::DotProduct(V1, V2)
```

<a id="sym-1418164"></a>

## Chaos::TVector::operator <=

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 654 · function

```
bool Chaos::TVector::operator <=(const TVector<FRealDouble,3> & V) const
```

AST · строки 654–657

```
656 Возвращает X <= V.X && Y <= V.Y && Z <= V.Z
```

<a id="sym-1418165"></a>

## Chaos::TVector::operator >=

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 658 · function

```
bool Chaos::TVector::operator >=(const TVector<FRealDouble,3> & V) const
```

AST · строки 658–661

```
660 Возвращает X >= V.X && Y >= V.Y && Z >= V.Z
```

<a id="sym-1418166"></a>

## Chaos::TVector::operator -

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 662 · function

```
TVector<FRealDouble,3> Chaos::TVector::operator -() const
```

AST · строки 662–665

```
664 Возвращает TVector<FRealDouble, 3>(-X, -Y, -Z)
```

<a id="sym-1418167"></a>

## Chaos::TVector::operator +

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 666 · function

```
TVector<FRealDouble,3> Chaos::TVector::operator +(const FRealDouble Other) const
```

AST · строки 666–669

```
668 Возвращает TVector<FRealDouble, 3>(X + Other, Y + Other, Z + Other)
```

<a id="sym-1418168"></a>

## Chaos::TVector::operator -

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 670 · function

```
TVector<FRealDouble,3> Chaos::TVector::operator -(const FRealDouble Other) const
```

AST · строки 670–673

```
672 Возвращает TVector<FRealDouble, 3>(X - Other, Y - Other, Z - Other)
```

<a id="sym-1418169"></a>

## Chaos::TVector::operator *

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 674 · function

```
TVector<FRealDouble,3> Chaos::TVector::operator *(const FRealDouble Other) const
```

AST · строки 674–677

```
676 Возвращает TVector<FRealDouble, 3>(X * Other, Y * Other, Z * Other)
```

<a id="sym-1418170"></a>

## Chaos::TVector::operator /

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 678 · function

```
TVector<FRealDouble,3> Chaos::TVector::operator /(const FRealDouble Other) const
```

AST · строки 678–681

```
680 Возвращает TVector<FRealDouble, 3>(X / Other, Y / Other, Z / Other)
```

<a id="sym-1418171"></a>

## Chaos::operator /

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 682 · function

```
TVector<FRealDouble,3> Chaos::operator /(const FRealDouble S,const TVector<FRealDouble,3> & V)
```

AST · строки 682–685

```
684 Возвращает TVector<FRealDouble, 3>(S / V.X, S / V.Y, S / V.Z)
```

<a id="sym-1418172"></a>

## Chaos::TVector::operator +

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 686 · function

```
TVector<FRealDouble,3> Chaos::TVector::operator +(const TVector<FRealDouble,3> & Other) const
```

AST · строки 686–689

```
688 Возвращает TVector<FRealDouble, 3>(X + Other[0], Y + Other[1], Z + Other[2])
```

<a id="sym-1418173"></a>

## Chaos::TVector::operator -

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 690 · function

```
TVector<FRealDouble,3> Chaos::TVector::operator -(const TVector<FRealDouble,3> & Other) const
```

AST · строки 690–693

```
692 Возвращает TVector<FRealDouble, 3>(X - Other[0], Y - Other[1], Z - Other[2])
```

<a id="sym-1418174"></a>

## Chaos::TVector::operator *

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 694 · function

```
TVector<FRealDouble,3> Chaos::TVector::operator *(const TVector<FRealDouble,3> & Other) const
```

AST · строки 694–697

```
696 Возвращает TVector<FRealDouble, 3>(X * Other[0], Y * Other[1], Z * Other[2])
```

<a id="sym-1418175"></a>

## Chaos::TVector::operator /

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 698 · function

```
TVector<FRealDouble,3> Chaos::TVector::operator /(const TVector<FRealDouble,3> & Other) const
```

AST · строки 698–701

```
700 Возвращает TVector<FRealDouble, 3>(X / Other[0], Y / Other[1], Z / Other[2])
```

<a id="sym-1418176"></a>

## Chaos::TVector::operator +

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 703 · function

```
TVector<FRealDouble,3> Chaos::TVector::operator +(const TVector<T2,3> & Other) const
```

AST · строки 703–706

```
705 Возвращает TVector<FRealDouble, 3>(X + static_cast<FRealDouble>(Other[0]), Y + static_cast<FRealDouble>(Other[1]), Z + static_cast<FRealDouble>(Other[2]))
```

<a id="sym-1418177"></a>

## Chaos::TVector::operator -

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 708 · function

```
TVector<FRealDouble,3> Chaos::TVector::operator -(const TVector<T2,3> & Other) const
```

AST · строки 708–711

```
710 Возвращает TVector<FRealDouble, 3>(X - static_cast<FRealDouble>(Other[0]), Y - static_cast<FRealDouble>(Other[1]), Z - static_cast<FRealDouble>(Other[2]))
```

<a id="sym-1418178"></a>

## Chaos::TVector::operator *

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 713 · function

```
TVector<FRealDouble,3> Chaos::TVector::operator *(const TVector<T2,3> & Other) const
```

AST · строки 713–716

```
715 Возвращает TVector<FRealDouble, 3>(X * static_cast<FRealDouble>(Other[0]), Y * static_cast<FRealDouble>(Other[1]), Z * static_cast<FRealDouble>(Other[2]))
```

<a id="sym-1418179"></a>

## Chaos::TVector::operator /

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 718 · function

```
TVector<FRealDouble,3> Chaos::TVector::operator /(const TVector<T2,3> & Other) const
```

AST · строки 718–721

```
720 Возвращает TVector<FRealDouble, 3>(X / static_cast<FRealDouble>(Other[0]), Y / static_cast<FRealDouble>(Other[1]), Z / static_cast<FRealDouble>(Other[2]))
```

<a id="sym-1418180"></a>

## Chaos::TVector::Product

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 722 · function

```
FRealDouble Chaos::TVector::Product() const
```

AST · строки 722–725

```
724 Возвращает X * Y * Z
```

<a id="sym-1418181"></a>

## Chaos::TVector::Max

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 726 · function

```
FRealDouble Chaos::TVector::Max() const
```

AST · строки 726–729

```
728 Возвращает (X > Y && X > Z) ? X : (Y > Z ? Y : Z)
```

<a id="sym-1418182"></a>

## Chaos::TVector::Min

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 730 · function

```
FRealDouble Chaos::TVector::Min() const
```

AST · строки 730–733

```
732 Возвращает (X < Y&& X < Z) ? X : (Y < Z ? Y : Z)
```

<a id="sym-1418183"></a>

## Chaos::TVector::MaxAxis

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 734 · function

```
int32 Chaos::TVector::MaxAxis() const
```

AST · строки 734–737

```
736 Возвращает (X > Y && X > Z) ? 0 : (Y > Z ? 1 : 2)
```

<a id="sym-1418184"></a>

## Chaos::TVector::Mid

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 738 · function

```
FRealDouble Chaos::TVector::Mid() const
```

AST · строки 738–741

```
740 Возвращает (X == Y || !((Y < X) ^ (X < Z))) ? X : !((X < Y) ^ (Y < Z)) ? Y : Z
```

<a id="sym-1418185"></a>

## Chaos::TVector::ComponentwiseMin

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 742 · function

```
TVector<FRealDouble,3> Chaos::TVector::ComponentwiseMin(const TVector<FRealDouble,3> & Other) const
```

AST · строки 742–742

```
742 Возвращает { FMath::Min(X,Other.X), FMath::Min(Y,Other.Y), FMath::Min(Z,Other.Z) }
```

<a id="sym-1418186"></a>

## Chaos::TVector::ComponentwiseMax

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 743 · function

```
TVector<FRealDouble,3> Chaos::TVector::ComponentwiseMax(const TVector<FRealDouble,3> & Other) const
```

AST · строки 743–743

```
743 Возвращает { FMath::Max(X,Other.X), FMath::Max(Y,Other.Y), FMath::Max(Z,Other.Z) }
```

<a id="sym-1418187"></a>

## Chaos::TVector::Max

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 744 · function

```
TVector<FRealDouble,3> Chaos::TVector::Max(const TVector<FRealDouble,3> & V1,const TVector<FRealDouble,3> & V2)
```

AST · строки 744–747

```
746 Возвращает TVector<FRealDouble, 3>(V1.X > V2.X ? V1.X : V2.X, V1.Y > V2.Y ? V1.Y : V2.Y, V1.Z > V2.Z ? V1.Z : V2.Z)
```

<a id="sym-1418188"></a>

## Chaos::TVector::FlushToZero

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 748 · function

```
void Chaos::TVector::FlushToZero(FRealDouble Epsilon)
```

AST · строки 748–753

```
750 Если ((X >= -Epsilon) && (X <= Epsilon))
750   Записывает в X значение 0.0
751 Если ((Y >= -Epsilon) && (Y <= Epsilon))
751   Записывает в Y значение 0.0
752 Если ((Z >= -Epsilon) && (Z <= Epsilon))
752   Записывает в Z значение 0.0
```

<a id="sym-1418189"></a>

## Chaos::TVector::AxisVector

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 754 · function

```
TVector<FRealDouble,3> Chaos::TVector::AxisVector(const int32 Axis)
```

AST · строки 754–757

```
756 Возвращает Axis == 0 ? TVector<FRealDouble, 3>(1.f, 0.f, 0.f) : (Axis == 1 ? TVector<FRealDouble, 3>(0.f, 1.f, 0.f) : TVector<FRealDouble, 3>(0.f, 0.f, 1.f))
```

<a id="sym-1418190"></a>

## Chaos::TVector::MaxAndAxis

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 758 · function

```
Pair<FRealDouble,int32> Chaos::TVector::MaxAndAxis(const TVector<FRealDouble,3> & V1,const TVector<FRealDouble,3> & V2)
```

AST · строки 758–775

```
760 Объявляет — const TVector<FRealDouble, 3> max = Max(V1, V2);
761 Если (max.X > max.Y)
763   Если (max.X > max.Z)
764     Возвращает MakePair(max.X, 0)
765   Иначе
766     Возвращает MakePair(max.Z, 2)
768 Иначе
770   Если (max.Y > max.Z)
771     Возвращает MakePair(max.Y, 1)
772   Иначе
773     Возвращает MakePair(max.Z, 2)
```

<a id="sym-1418191"></a>

## Chaos::TVector::SafeNormalize

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 776 · function

```
FRealDouble Chaos::TVector::SafeNormalize(FRealDouble Epsilon=1e-4f)
```

AST · строки 776–787

```
778 Объявляет — FRealDouble Size = SizeSquared();
779 Если (Size < Epsilon)
781   Записывает в *this значение AxisVector(0)
782   Возвращает 0.f
784 Записывает в Size значение FMath::Sqrt(Size)
785 Записывает в *this значение (*this) / Size
786 Возвращает Size
```

<a id="sym-1418192"></a>

## Chaos::TVector::GetOrthogonalVector

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 788 · function

```
TVector<FRealDouble,3> Chaos::TVector::GetOrthogonalVector() const
```

AST · строки 788–803

```
790 Объявляет — TVector<FRealDouble, 3> AbsVector(FMath::Abs(X), FMath::Abs(Y), FMath::Abs(Z));
791 Если ((AbsVector.X <= AbsVector.Y) && (AbsVector.X <= AbsVector.Z))
794   Возвращает TVector<FRealDouble, 3>(0, Z, -Y)
796 Если ((AbsVector.Z <= AbsVector.X) && (AbsVector.Z <= AbsVector.Y))
799   Возвращает TVector<FRealDouble, 3>(Y, -X, 0)
802 Возвращает TVector<FRealDouble, 3>(-Z, 0, X)
```

<a id="sym-1418193"></a>

## Chaos::TVector::AngleBetween

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 804 · function

```
FRealDouble Chaos::TVector::AngleBetween(const TVector<FRealDouble,3> & V1,const TVector<FRealDouble,3> & V2)
```

AST · строки 804–809

```
806 Объявляет — FRealDouble s = CrossProduct(V1, V2).Size();
807 Объявляет — FRealDouble c = DotProduct(V1, V2);
808 Возвращает FMath::Atan2(s, c)
```

<a id="sym-1418194"></a>

## Chaos::TVector::CalculateVelocity

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 811 · function

```
TVector<FRealDouble,3> Chaos::TVector::CalculateVelocity(const TVector<FRealDouble,3> & P0,const TVector<FRealDouble,3> & P1,const FRealDouble Dt)
```

AST · строки 811–814

```
813 Возвращает (P1 - P0) / Dt
```

<a id="sym-1418195"></a>

## Chaos::TVector::IsNearlyEqual

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 816 · function

```
bool Chaos::TVector::IsNearlyEqual(const TVector<FRealDouble,3> & A,const TVector<FRealDouble,3> & B,const FRealDouble Epsilon)
```

AST · строки 816–819

```
818 Возвращает (B - A).IsNearlyZero(Epsilon)
```

<a id="sym-1418196"></a>

## Chaos::TVector::TVector

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 830 · prototype

```
Chaos::TVector::TVector()
```

Явное объявление · строки 830–830

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1418197"></a>

## Chaos::TVector::TVector

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 832 · function

```
Chaos::TVector::TVector(const FRealSingle x)
```

AST · строки 832–833

```
833 Инициализирует — : FVector2f((decltype(FVector2f::X))x, (decltype(FVector2f::X))x)
833 Пустое тело функции.
```

<a id="sym-1418198"></a>

## Chaos::TVector::TVector

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 834 · function

```
Chaos::TVector::TVector(const FRealSingle x,const FRealSingle y)
```

AST · строки 834–835

```
835 Инициализирует — : FVector2f((decltype(FVector2f::X))x, (decltype(FVector2f::X))y)
835 Пустое тело функции.
```

<a id="sym-1418199"></a>

## Chaos::TVector::TVector

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 836 · function

```
Chaos::TVector::TVector(const FVector2f & vec)
```

AST · строки 836–837

```
837 Инициализирует — : FVector2f(vec)
837 Пустое тело функции.
```

<a id="sym-1418200"></a>

## Chaos::TVector::TVector

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 839 · function

```
Chaos::TVector::TVector(std::istream & Stream)
```

AST · строки 839–843

```
841 Вызывает Stream.read(reinterpret_cast<char*>(&X), sizeof(X))
842 Вызывает Stream.read(reinterpret_cast<char*>(&Y), sizeof(Y))
```

<a id="sym-1418201"></a>

## Chaos::TVector::TVector

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 846 · function

```
Chaos::TVector::TVector(const TVector<OtherT,2> & InVector)
```

AST · строки 846–850

```
848 Записывает в X значение ((decltype(X))InVector[0])
849 Записывает в Y значение ((decltype(Y))InVector[1])
```

<a id="sym-1418202"></a>

## Chaos::TVector::Write

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 852 · function

```
void Chaos::TVector::Write(std::ostream & Stream) const
```

AST · строки 852–856

```
854 Вызывает Stream.write(reinterpret_cast<const char*>(&X), sizeof(X))
855 Вызывает Stream.write(reinterpret_cast<const char*>(&Y), sizeof(Y))
```

<a id="sym-1418203"></a>

## Chaos::TVector::AxisVector

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 858 · function

```
TVector<FRealSingle,2> Chaos::TVector::AxisVector(const int32 Axis)
```

AST · строки 858–862

```
860 Вызывает check(Axis >= 0 && Axis <= 1)
861 Возвращает Axis == 0 ? TVector<FRealSingle, 2>(1.f, 0.f) : TVector<FRealSingle, 2>(0.f, 1.f)
```

<a id="sym-1418204"></a>

## Chaos::TVector::Product

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 863 · function

```
FRealSingle Chaos::TVector::Product() const
```

AST · строки 863–866

```
865 Возвращает X * Y
```

<a id="sym-1418205"></a>

## Chaos::TVector::Max

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 867 · function

```
FRealSingle Chaos::TVector::Max() const
```

AST · строки 867–870

```
869 Возвращает X > Y ? X : Y
```

<a id="sym-1418206"></a>

## Chaos::TVector::Min

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 871 · function

```
FRealSingle Chaos::TVector::Min() const
```

AST · строки 871–874

```
873 Возвращает X < Y ? X : Y
```

<a id="sym-1418207"></a>

## Chaos::TVector::Max

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 875 · function

```
TVector<FRealSingle,2> Chaos::TVector::Max(const TVector<FRealSingle,2> & V1,const TVector<FRealSingle,2> & V2)
```

AST · строки 875–878

```
877 Возвращает TVector<FRealSingle, 2>(V1.X > V2.X ? V1.X : V2.X, V1.Y > V2.Y ? V1.Y : V2.Y)
```

<a id="sym-1418208"></a>

## Chaos::TVector::MaxAndAxis

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 879 · function

```
Pair<FRealSingle,int32> Chaos::TVector::MaxAndAxis(const TVector<FRealSingle,2> & V1,const TVector<FRealSingle,2> & V2)
```

AST · строки 879–890

```
881 Объявляет — const TVector<FRealSingle, 2> max = Max(V1, V2);
882 Если (max.X > max.Y)
884   Возвращает MakePair((FRealSingle)max.X, 0)
886 Иначе
888   Возвращает MakePair((FRealSingle)max.Y, 1)
```

<a id="sym-1418209"></a>

## Chaos::TVector::operator /

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 892 · function

```
TVector<FRealSingle,2> Chaos::TVector::operator /(const TVector<T2,2> & Other) const
```

AST · строки 892–895

```
894 Возвращает TVector<FRealSingle, 2>(X / static_cast<FRealSingle>(Other[0]), Y / static_cast<FRealSingle>(Other[1]))
```

<a id="sym-1418210"></a>

## Chaos::TVector::operator /

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 896 · function

```
TVector<FRealSingle,2> Chaos::TVector::operator /(const FRealSingle Other) const
```

AST · строки 896–899

```
898 Возвращает TVector<FRealSingle, 2>(X / Other, Y / Other)
```

<a id="sym-1418211"></a>

## Chaos::TVector::operator *

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 900 · function

```
TVector<FRealSingle,2> Chaos::TVector::operator *(const FRealSingle Other) const
```

AST · строки 900–903

```
902 Возвращает TVector<FRealSingle, 2>(X * Other, Y * Other)
```

<a id="sym-1418212"></a>

## Chaos::TVector::operator *

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 904 · function

```
TVector<FRealSingle,2> Chaos::TVector::operator *(const TVector<FRealSingle,2> & Other) const
```

AST · строки 904–907

```
906 Возвращает TVector<FRealSingle, 2>(X * Other[0], Y * Other[1])
```

<a id="sym-1418213"></a>

## Chaos::TVector::TVector

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 918 · prototype

```
Chaos::TVector::TVector()
```

Явное объявление · строки 918–918

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1418214"></a>

## Chaos::TVector::TVector

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 920 · function

```
Chaos::TVector::TVector(const FRealDouble x)
```

AST · строки 920–921

```
921 Инициализирует — : FVector2d((decltype(FVector2d::X))x, (decltype(FVector2d::X))x)
921 Пустое тело функции.
```

<a id="sym-1418215"></a>

## Chaos::TVector::TVector

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 922 · function

```
Chaos::TVector::TVector(const FRealDouble x,const FRealDouble y)
```

AST · строки 922–923

```
923 Инициализирует — : FVector2d((decltype(FVector2d::X))x, (decltype(FVector2d::X))y)
923 Пустое тело функции.
```

<a id="sym-1418216"></a>

## Chaos::TVector::TVector

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 924 · function

```
Chaos::TVector::TVector(const FVector2d & vec)
```

AST · строки 924–925

```
925 Инициализирует — : FVector2d(vec)
925 Пустое тело функции.
```

<a id="sym-1418217"></a>

## Chaos::TVector::TVector

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 927 · function

```
Chaos::TVector::TVector(std::istream & Stream)
```

AST · строки 927–931

```
929 Вызывает Stream.read(reinterpret_cast<char*>(&X), sizeof(X))
930 Вызывает Stream.read(reinterpret_cast<char*>(&Y), sizeof(Y))
```

<a id="sym-1418218"></a>

## Chaos::TVector::TVector

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 934 · function

```
Chaos::TVector::TVector(const TVector<OtherT,2> & InVector)
```

AST · строки 934–938

```
936 Записывает в X значение ((decltype(X))InVector[0])
937 Записывает в Y значение ((decltype(Y))InVector[1])
```

<a id="sym-1418219"></a>

## Chaos::TVector::Write

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 940 · function

```
void Chaos::TVector::Write(std::ostream & Stream) const
```

AST · строки 940–944

```
942 Вызывает Stream.write(reinterpret_cast<const char*>(&X), sizeof(X))
943 Вызывает Stream.write(reinterpret_cast<const char*>(&Y), sizeof(Y))
```

<a id="sym-1418220"></a>

## Chaos::TVector::AxisVector

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 946 · function

```
TVector<FRealDouble,2> Chaos::TVector::AxisVector(const int32 Axis)
```

AST · строки 946–950

```
948 Вызывает check(Axis >= 0 && Axis <= 1)
949 Возвращает Axis == 0 ? TVector<FRealDouble, 2>(1.f, 0.f) : TVector<FRealDouble, 2>(0.f, 1.f)
```

<a id="sym-1418221"></a>

## Chaos::TVector::Product

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 951 · function

```
FRealDouble Chaos::TVector::Product() const
```

AST · строки 951–954

```
953 Возвращает X * Y
```

<a id="sym-1418222"></a>

## Chaos::TVector::Max

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 955 · function

```
FRealDouble Chaos::TVector::Max() const
```

AST · строки 955–958

```
957 Возвращает X > Y ? X : Y
```

<a id="sym-1418223"></a>

## Chaos::TVector::Min

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 959 · function

```
FRealDouble Chaos::TVector::Min() const
```

AST · строки 959–962

```
961 Возвращает X < Y ? X : Y
```

<a id="sym-1418224"></a>

## Chaos::TVector::Max

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 963 · function

```
TVector<FRealDouble,2> Chaos::TVector::Max(const TVector<FRealDouble,2> & V1,const TVector<FRealDouble,2> & V2)
```

AST · строки 963–966

```
965 Возвращает TVector<FRealDouble, 2>(V1.X > V2.X ? V1.X : V2.X, V1.Y > V2.Y ? V1.Y : V2.Y)
```

<a id="sym-1418225"></a>

## Chaos::TVector::MaxAndAxis

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 967 · function

```
Pair<FRealDouble,int32> Chaos::TVector::MaxAndAxis(const TVector<FRealDouble,2> & V1,const TVector<FRealDouble,2> & V2)
```

AST · строки 967–978

```
969 Объявляет — const TVector<FRealDouble, 2> max = Max(V1, V2);
970 Если (max.X > max.Y)
972   Возвращает MakePair((FRealDouble)max.X, 0)
974 Иначе
976   Возвращает MakePair((FRealDouble)max.Y, 1)
```

<a id="sym-1418226"></a>

## Chaos::TVector::operator /

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 980 · function

```
TVector<FRealDouble,2> Chaos::TVector::operator /(const TVector<T2,2> & Other) const
```

AST · строки 980–983

```
982 Возвращает TVector<FRealDouble, 2>(X / static_cast<FRealDouble>(Other[0]), Y / static_cast<FRealDouble>(Other[1]))
```

<a id="sym-1418227"></a>

## Chaos::TVector::operator /

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 984 · function

```
TVector<FRealDouble,2> Chaos::TVector::operator /(const FRealDouble Other) const
```

AST · строки 984–987

```
986 Возвращает TVector<FRealDouble, 2>(X / Other, Y / Other)
```

<a id="sym-1418228"></a>

## Chaos::TVector::operator *

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 988 · function

```
TVector<FRealDouble,2> Chaos::TVector::operator *(const FRealDouble Other) const
```

AST · строки 988–991

```
990 Возвращает TVector<FRealDouble, 2>(X * Other, Y * Other)
```

<a id="sym-1418229"></a>

## Chaos::TVector::operator *

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 992 · function

```
TVector<FRealDouble,2> Chaos::TVector::operator *(const TVector<FRealDouble,2> & Other) const
```

AST · строки 992–995

```
994 Возвращает TVector<FRealDouble, 2>(X * Other[0], Y * Other[1])
```

<a id="sym-1418230"></a>

## Chaos::TVector::TVector

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 1006 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS Chaos::TVector::TVector(const TVector &)
```

Явное объявление · строки 1006–1006

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1418231"></a>

## Chaos::TVector::operator =

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 1007 · prototype

```
TVector & Chaos::TVector::operator =(const TVector &)
```

Явное объявление · строки 1007–1007

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1418232"></a>

## Chaos::TVector::TVector

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 1010 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS Chaos::TVector::TVector()
```

Явное объявление · строки 1010–1010

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1418233"></a>

## Chaos::TVector::TVector

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 1012 · function

```
Chaos::TVector::TVector(T InX)
```

Границы Ctags · строки 1012–1013

```
1013 Пустое тело функции.
```

<a id="sym-1418234"></a>

## Chaos::TVector::TVector

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 1014 · function

```
Chaos::TVector::TVector(T InX,T InY,T InZ)
```

Границы Ctags · строки 1014–1015

```
1015 Пустое тело функции.
```

<a id="sym-1418235"></a>

## Chaos::TVector::Num

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 1017 · function

```
int32 Chaos::TVector::Num() const
```

AST · строки 1017–1017

```
1017 Возвращает 3
```

<a id="sym-1418236"></a>

## Chaos::TVector::operator ==

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 1018 · function

```
bool Chaos::TVector::operator ==(const TVector<T,3> & Other) const
```

AST · строки 1018–1018

```
1018 Возвращает X == Other.X && Y == Other.Y && Z == Other.Z
```

<a id="sym-1418237"></a>

## Chaos::TVector::TVector

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 1020 · function

```
Chaos::TVector::TVector(const UE::Math::TVector<FReal> & Other)
```

AST · строки 1020–1025

```
1022 Записывает в X значение static_cast<T>(Other.X)
1023 Записывает в Y значение static_cast<T>(Other.Y)
1024 Записывает в Z значение static_cast<T>(Other.Z)
```

<a id="sym-1418238"></a>

## Chaos::TVector::TVector

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 1028 · function

```
Chaos::TVector::TVector(const TVector<T2,3> & Other)
```

Границы Ctags · строки 1028–1032

```
1032 Пустое тело функции.
```

<a id="sym-1418239"></a>

## Chaos::TVector::TVector

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 1035 · function

```
Chaos::TVector::TVector(std::istream & Stream)
```

AST · строки 1035–1040

```
1037 Вызывает Stream.read(reinterpret_cast<char*>(&X), sizeof(T))
1038 Вызывает Stream.read(reinterpret_cast<char*>(&Y), sizeof(T))
1039 Вызывает Stream.read(reinterpret_cast<char*>(&Z), sizeof(T))
```

<a id="sym-1418240"></a>

## Chaos::TVector::Write

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 1041 · function

```
void Chaos::TVector::Write(std::ostream & Stream) const
```

AST · строки 1041–1046

```
1043 Вызывает Stream.write(reinterpret_cast<const char*>(&X), sizeof(T))
1044 Вызывает Stream.write(reinterpret_cast<const char*>(&Y), sizeof(T))
1045 Вызывает Stream.write(reinterpret_cast<const char*>(&Z), sizeof(T))
```

<a id="sym-1418241"></a>

## Chaos::TVector::operator =

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 1049 · function

```
TVector<T,3> & Chaos::TVector::operator =(const TVector<T2,3> & Other)
```

Границы Ctags · строки 1049–1055

```
1051 Записывает в X значение Other.X
1052 Записывает в Y значение Other.Y
1053 Записывает в Z значение Other.Z
1054 Возвращает *this
```

<a id="sym-1418242"></a>

## Chaos::TVector::Size

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 1056 · function

```
T Chaos::TVector::Size() const
```

AST · строки 1056–1060

```
1058 Объявляет — const T SquaredSum = X * X + Y * Y + Z * Z;
1059 Возвращает FMath::Sqrt(SquaredSum)
```

<a id="sym-1418243"></a>

## Chaos::TVector::Product

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 1061 · function

```
T Chaos::TVector::Product() const
```

AST · строки 1061–1061

```
1061 Возвращает X * Y * Z
```

<a id="sym-1418244"></a>

## Chaos::TVector::AxisVector

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 1062 · function

```
TVector<T,3> Chaos::TVector::AxisVector(const int32 Axis)
```

AST · строки 1062–1067

```
1064 Объявляет — TVector<T, 3> Result(0);
1065 Записывает в Result[Axis] значение (T)1
1066 Возвращает Result
```

<a id="sym-1418245"></a>

## Chaos::TVector::SizeSquared

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 1068 · function

```
T Chaos::TVector::SizeSquared() const
```

AST · строки 1068–1068

```
1068 Возвращает X * X + Y * Y + Z * Z
```

<a id="sym-1418246"></a>

## Chaos::TVector::Min

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 1070 · function

```
T Chaos::TVector::Min() const
```

Возвращает результат FMath::Min3 с аргументами X, Y, Z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1070–1070

```
1070 Возвращает FMath::Min3(X, Y, Z)
```

<a id="sym-1418247"></a>

## Chaos::TVector::Max

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 1071 · function

```
T Chaos::TVector::Max() const
```

Возвращает результат FMath::Max3 с аргументами X, Y, Z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1071–1071

```
1071 Возвращает FMath::Max3(X, Y, Z)
```

<a id="sym-1418248"></a>

## Chaos::TVector::Mid

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 1072 · function

```
T Chaos::TVector::Mid() const
```

AST · строки 1072–1075

```
1074 Возвращает (X == Y || !((Y < X) ^ (X < Z))) ? X : !((X < Y) ^ (Y < Z)) ? Y : Z
```

<a id="sym-1418249"></a>

## Chaos::TVector::ComponentwiseMin

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 1077 · function

```
TVector<T,3> Chaos::TVector::ComponentwiseMin(const TVector<T,3> & Other) const
```

AST · строки 1077–1077

```
1077 Возвращает {FMath::Min(X,Other.X), FMath::Min(Y,Other.Y), FMath::Min(Z,Other.Z)}
```

<a id="sym-1418250"></a>

## Chaos::TVector::ComponentwiseMax

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 1078 · function

```
TVector<T,3> Chaos::TVector::ComponentwiseMax(const TVector<T,3> & Other) const
```

AST · строки 1078–1078

```
1078 Возвращает {FMath::Max(X,Other.X), FMath::Max(Y,Other.Y), FMath::Max(Z,Other.Z)}
```

<a id="sym-1418251"></a>

## Chaos::TVector::GetSafeNormal

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 1080 · function

```
TVector<T,3> Chaos::TVector::GetSafeNormal() const
```

AST · строки 1080–1088

```
1084 Объявляет — T SizeSqr = SizeSquared();
1085 Если (SizeSqr <= TNumericLimits<T>::Min())
1086   Возвращает AxisVector(0)
1087 Возвращает (*this) / FMath::Sqrt(SizeSqr)
```

<a id="sym-1418252"></a>

## Chaos::TVector::SafeNormalize

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 1089 · function

```
T Chaos::TVector::SafeNormalize()
```

AST · строки 1089–1100

```
1091 Объявляет — T Size = SizeSquared();
1092 Если (Size < (T)1e-4)
1094   Записывает в *this значение AxisVector(0)
1095   Возвращает (T)0.
1097 Записывает в Size значение FMath::Sqrt(Size)
1098 Записывает в *this значение (*this) / Size
1099 Возвращает Size
```

<a id="sym-1418253"></a>

## Chaos::TVector::ContainsNaN

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 1102 · function

```
bool Chaos::TVector::ContainsNaN() const
```

AST · строки 1102–1105

```
1104 Возвращает !FMath::IsFinite(X) || !FMath::IsFinite(Y) || !FMath::IsFinite(Z)
```

<a id="sym-1418254"></a>

## Chaos::TVector::operator []

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 1108 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS T Chaos::TVector::operator [](int32 Idx) const
```

Возвращает результат индексирования XYZ значением Idx. Проверка допустимости индекса внутри оператора [] зависит от типа XYZ.

AST · строки 1108–1108

```
1108 Возвращает XYZ[Idx]
```

<a id="sym-1418255"></a>

## Chaos::TVector::operator []

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 1109 · function

```
T & Chaos::TVector::operator [](int32 Idx)
```

Возвращает результат индексирования XYZ значением Idx. Проверка допустимости индекса внутри оператора [] зависит от типа XYZ.

Границы Ctags · строки 1109–1109

```
1109 Возвращает XYZ[Idx]
```

<a id="sym-1418256"></a>

## Chaos::TVector::operator -

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 1112 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS TVector<T,3> Chaos::TVector::operator -() const
```

AST · строки 1112–1112

```
1112 Возвращает {-X, -Y, -Z}
```

<a id="sym-1418257"></a>

## Chaos::TVector::operator *

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 1113 · function

```
TVector<T,3> Chaos::TVector::operator *(const TVector<T,3> & Other) const
```

AST · строки 1113–1113

```
1113 Возвращает {X * Other.X, Y * Other.Y, Z * Other.Z}
```

<a id="sym-1418258"></a>

## Chaos::TVector::operator /

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 1114 · function

```
TVector<T,3> Chaos::TVector::operator /(const TVector<T,3> & Other) const
```

AST · строки 1114–1114

```
1114 Возвращает {X / Other.X, Y / Other.Y, Z / Other.Z}
```

<a id="sym-1418259"></a>

## Chaos::TVector::operator /

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 1115 · function

```
TVector<T,3> Chaos::TVector::operator /(const T Scalar) const
```

AST · строки 1115–1115

```
1115 Возвращает {X / Scalar, Y / Scalar, Z / Scalar}
```

<a id="sym-1418260"></a>

## Chaos::TVector::operator +

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 1116 · function

```
TVector<T,3> Chaos::TVector::operator +(const TVector<T,3> & Other) const
```

AST · строки 1116–1116

```
1116 Возвращает {X + Other.X, Y + Other.Y, Z + Other.Z}
```

<a id="sym-1418261"></a>

## Chaos::TVector::operator +

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 1117 · function

```
TVector<T,3> Chaos::TVector::operator +(const T Scalar) const
```

AST · строки 1117–1117

```
1117 Возвращает {X + Scalar, Y + Scalar, Z + Scalar}
```

<a id="sym-1418262"></a>

## Chaos::TVector::operator -

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 1118 · function

```
TVector<T,3> Chaos::TVector::operator -(const TVector<T,3> & Other) const
```

AST · строки 1118–1118

```
1118 Возвращает {X - Other.X, Y - Other.Y, Z - Other.Z}
```

<a id="sym-1418263"></a>

## Chaos::TVector::operator -

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 1119 · function

```
TVector<T,3> Chaos::TVector::operator -(const T Scalar) const
```

AST · строки 1119–1119

```
1119 Возвращает {X - Scalar, Y - Scalar, Z - Scalar}
```

<a id="sym-1418264"></a>

## Chaos::TVector::operator +=

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 1121 · function

```
TVector<T,3> & Chaos::TVector::operator +=(const TVector<T,3> & Other)
```

Границы Ctags · строки 1121–1127

```
1123 Обновляет X операцией += с Other.X
1124 Обновляет Y операцией += с Other.Y
1125 Обновляет Z операцией += с Other.Z
1126 Возвращает *this
```

<a id="sym-1418265"></a>

## Chaos::TVector::operator -=

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 1128 · function

```
TVector<T,3> & Chaos::TVector::operator -=(const TVector<T,3> & Other)
```

Границы Ctags · строки 1128–1134

```
1130 Обновляет X операцией -= с Other.X
1131 Обновляет Y операцией -= с Other.Y
1132 Обновляет Z операцией -= с Other.Z
1133 Возвращает *this
```

<a id="sym-1418266"></a>

## Chaos::TVector::operator /=

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 1135 · function

```
TVector<T,3> & Chaos::TVector::operator /=(const TVector<T,3> & Other)
```

Границы Ctags · строки 1135–1141

```
1137 Обновляет X операцией /= с Other.X
1138 Обновляет Y операцией /= с Other.Y
1139 Обновляет Z операцией /= с Other.Z
1140 Возвращает *this
```

<a id="sym-1418267"></a>

## Chaos::TVector::operator *

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 1142 · function

```
TVector<T,3> Chaos::TVector::operator *(const T S) const
```

AST · строки 1142–1142

```
1142 Возвращает {X * S, Y * S, Z * S}
```

<a id="sym-1418268"></a>

## Chaos::TVector::operator *=

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 1143 · function

```
TVector<T,3> & Chaos::TVector::operator *=(const T S)
```

Границы Ctags · строки 1143–1149

```
1145 Обновляет X операцией *= с S
1146 Обновляет Y операцией *= с S
1147 Обновляет Z операцией *= с S
1148 Возвращает *this
```

<a id="sym-1418269"></a>

## Chaos::TVector::DotProduct

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 1151 · function

```
FReal Chaos::TVector::DotProduct(const Vector<FReal,3> & V1,const Vector<FReal,3> & V2)
```

AST · строки 1151–1154

```
1153 Возвращает V1[0] * V2[0] + V1[1] * V2[1] + V1[2] * V2[2]
```

<a id="sym-1418270"></a>

## Chaos::TVector::CrossProduct

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 1155 · function

```
Vector<FReal,3> Chaos::TVector::CrossProduct(const Vector<FReal,3> & V1,const Vector<FReal,3> & V2)
```

AST · строки 1155–1162

```
1157 Объявляет — Vector<FReal, 3> Result;
1158 Записывает в Result[0] значение V1[1] * V2[2] - V1[2] * V2[1]
1159 Записывает в Result[1] значение V1[2] * V2[0] - V1[0] * V2[2]
1160 Записывает в Result[2] значение V1[0] * V2[1] - V1[1] * V2[0]
1161 Возвращает Result
```

<a id="sym-1418271"></a>

## Chaos::operator *

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 1179 · function

```
TVector<T,3> Chaos::operator *(const T S,const TVector<T,3> & V)
```

AST · строки 1179–1182

```
1181 Возвращает TVector<T, 3>{V.X * S, V.Y * S, V.Z * S}
```

<a id="sym-1418272"></a>

## Chaos::operator /

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 1184 · function

```
TVector<T,3> Chaos::operator /(const T S,const TVector<T,3> & V)
```

AST · строки 1184–1187

```
1186 Возвращает TVector<T, 3>{V.X / S, V.Y / S, V.Z / S}
```

<a id="sym-1418273"></a>

## Chaos::TVector::TVector

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 1196 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS Chaos::TVector::TVector(const TVector &)
```

Явное объявление · строки 1196–1196

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1418274"></a>

## Chaos::TVector::operator =

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 1197 · prototype

```
TVector & Chaos::TVector::operator =(const TVector &)
```

Явное объявление · строки 1197–1197

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1418275"></a>

## Chaos::TVector::TVector

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 1200 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS Chaos::TVector::TVector()
```

Явное объявление · строки 1200–1200

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1418276"></a>

## Chaos::TVector::TVector

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 1202 · function

```
Chaos::TVector::TVector(const FElement InX)
```

Границы Ctags · строки 1202–1204

```
1204 Пустое тело функции.
```

<a id="sym-1418277"></a>

## Chaos::TVector::TVector

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 1205 · function

```
Chaos::TVector::TVector(const FElement InX,const FElement InY)
```

Границы Ctags · строки 1205–1207

```
1207 Пустое тело функции.
```

<a id="sym-1418278"></a>

## Chaos::TVector::TVector

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 1209 · function

```
Chaos::TVector::TVector(const TVector<OtherT,2> & InVector)
```

Границы Ctags · строки 1209–1212

```
1212 Пустое тело функции.
```

<a id="sym-1418279"></a>

## Chaos::TVector::TVector

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 1214 · function

```
Chaos::TVector::TVector(std::istream & Stream)
```

AST · строки 1214–1218

```
1216 Вызывает Stream.read(reinterpret_cast<char*>(&X), sizeof(int32))
1217 Вызывает Stream.read(reinterpret_cast<char*>(&Y), sizeof(int32))
```

<a id="sym-1418280"></a>

## Chaos::TVector::Num

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 1220 · function

```
int32 Chaos::TVector::Num() const
```

AST · строки 1220–1220

```
1220 Возвращает 2
```

<a id="sym-1418281"></a>

## Chaos::TVector::Product

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 1222 · function

```
FElement Chaos::TVector::Product() const
```

AST · строки 1222–1225

```
1224 Возвращает X * Y
```

<a id="sym-1418282"></a>

## Chaos::TVector::AxisVector

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 1227 · function

```
TVector<FElement,2> Chaos::TVector::AxisVector(const int32 Axis)
```

AST · строки 1227–1232

```
1229 Объявляет — TVector<FElement, 2> Result(0);
1230 Записывает в Result[Axis] значение 1
1231 Возвращает Result
```

<a id="sym-1418283"></a>

## Chaos::TVector::Write

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 1235 · function

```
void Chaos::TVector::Write(std::ostream & Stream) const
```

AST · строки 1235–1239

```
1237 Вызывает Stream.write(reinterpret_cast<const char*>(&X), sizeof(FElement))
1238 Вызывает Stream.write(reinterpret_cast<const char*>(&Y), sizeof(FElement))
```

<a id="sym-1418284"></a>

## Chaos::TVector::operator =

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 1243 · function

```
TVector<int32,2> & Chaos::TVector::operator =(const TVector<OtherT,2> & Other)
```

Границы Ctags · строки 1243–1248

```
1245 Записывает в X значение Other.X
1246 Записывает в Y значение Other.Y
1247 Возвращает *this
```

<a id="sym-1418285"></a>

## Chaos::TVector::operator []

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 1251 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FElement Chaos::TVector::operator [](const int32 Idx) const
```

Возвращает результат индексирования XY значением Idx. Проверка допустимости индекса внутри оператора [] зависит от типа XY.

AST · строки 1251–1251

```
1251 Возвращает XY[Idx]
```

<a id="sym-1418286"></a>

## Chaos::TVector::operator []

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 1252 · function

```
FElement & Chaos::TVector::operator [](const int32 Idx)
```

Возвращает результат индексирования XY значением Idx. Проверка допустимости индекса внутри оператора [] зависит от типа XY.

Границы Ctags · строки 1252–1252

```
1252 Возвращает XY[Idx]
```

<a id="sym-1418287"></a>

## Chaos::TVector::operator -

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 1255 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS TVector<FElement,2> Chaos::TVector::operator -() const
```

AST · строки 1255–1255

```
1255 Возвращает {-X, -Y}
```

<a id="sym-1418288"></a>

## Chaos::TVector::operator *

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 1256 · function

```
TVector<FElement,2> Chaos::TVector::operator *(const TVector<FElement,2> & Other) const
```

AST · строки 1256–1256

```
1256 Возвращает {X * Other.X, Y * Other.Y}
```

<a id="sym-1418289"></a>

## Chaos::TVector::operator /

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 1257 · function

```
TVector<FElement,2> Chaos::TVector::operator /(const TVector<FElement,2> & Other) const
```

AST · строки 1257–1257

```
1257 Возвращает {X / Other.X, Y / Other.Y}
```

<a id="sym-1418290"></a>

## Chaos::TVector::operator +

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 1258 · function

```
TVector<FElement,2> Chaos::TVector::operator +(const TVector<FElement,2> & Other) const
```

AST · строки 1258–1258

```
1258 Возвращает {X + Other.X, Y + Other.Y}
```

<a id="sym-1418291"></a>

## Chaos::TVector::operator -

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 1259 · function

```
TVector<FElement,2> Chaos::TVector::operator -(const TVector<FElement,2> & Other) const
```

AST · строки 1259–1259

```
1259 Возвращает {X - Other.X, Y - Other.Y}
```

<a id="sym-1418292"></a>

## Chaos::TVector::operator +=

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 1261 · function

```
TVector<FElement,2> & Chaos::TVector::operator +=(const TVector<FElement,2> & Other)
```

Границы Ctags · строки 1261–1266

```
1263 Обновляет X операцией += с Other.X
1264 Обновляет Y операцией += с Other.Y
1265 Возвращает *this
```

<a id="sym-1418293"></a>

## Chaos::TVector::operator -=

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 1267 · function

```
TVector<FElement,2> & Chaos::TVector::operator -=(const TVector<FElement,2> & Other)
```

Границы Ctags · строки 1267–1272

```
1269 Обновляет X операцией -= с Other.X
1270 Обновляет Y операцией -= с Other.Y
1271 Возвращает *this
```

<a id="sym-1418294"></a>

## Chaos::TVector::operator /=

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 1273 · function

```
TVector<FElement,2> & Chaos::TVector::operator /=(const TVector<FElement,2> & Other)
```

Границы Ctags · строки 1273–1278

```
1275 Обновляет X операцией /= с Other.X
1276 Обновляет Y операцией /= с Other.Y
1277 Возвращает *this
```

<a id="sym-1418295"></a>

## Chaos::TVector::operator *

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 1279 · function

```
TVector<FElement,2> Chaos::TVector::operator *(const FElement & S) const
```

AST · строки 1279–1282

```
1281 Возвращает {X * S, Y * S}
```

<a id="sym-1418296"></a>

## Chaos::TVector::operator *=

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 1283 · function

```
TVector<FElement,2> & Chaos::TVector::operator *=(const FElement & S)
```

Границы Ctags · строки 1283–1288

```
1285 Обновляет X операцией *= с S
1286 Обновляет Y операцией *= с S
1287 Возвращает *this
```

<a id="sym-1418297"></a>

## Chaos::operator ==

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 1290 · function

```
bool Chaos::operator ==(const TVector<FElement,2> & L,const TVector<FElement,2> & R)
```

AST · строки 1290–1293

```
1292 Возвращает (L.X == R.X) && (L.Y == R.Y)
```

<a id="sym-1418298"></a>

## Chaos::operator !=

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 1295 · function

```
bool Chaos::operator !=(const TVector<FElement,2> & L,const TVector<FElement,2> & R)
```

AST · строки 1295–1298

```
1297 Возвращает !(L == R)
```

<a id="sym-1418299"></a>

## Chaos::GetTypeHash

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 1316 · function

```
uint32 Chaos::GetTypeHash(const Chaos::TVector<T,2> & V)
```

AST · строки 1316–1321

```
1318 Объявляет — uint32 Seed = ::GetTypeHash(V[0]);
1319 Обновляет Seed операцией ^= с ::GetTypeHash(V[1]) + 0x9e3779b9 + (Seed << 6) + (Seed >> 2)
1320 Возвращает Seed
```

<a id="sym-1418300"></a>

## Chaos::GetTypeHash

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 1324 · function

```
uint32 Chaos::GetTypeHash(const Chaos::TVector<T,3> & V)
```

AST · строки 1324–1330

```
1326 Объявляет — uint32 Seed = ::GetTypeHash(V[0]);
1327 Обновляет Seed операцией ^= с ::GetTypeHash(V[1]) + 0x9e3779b9 + (Seed << 6) + (Seed >> 2)
1328 Обновляет Seed операцией ^= с ::GetTypeHash(V[2]) + 0x9e3779b9 + (Seed << 6) + (Seed >> 2)
1329 Возвращает Seed
```

<a id="sym-1418301"></a>

## Chaos::SerializeReal

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 1334 · function

```
FArchive & Chaos::SerializeReal(FArchive & Ar,TVector<T,d> & ValueIn)
```

Границы Ctags · строки 1334–1344

```
1336 Операция — static_assert(std::is_same_v<T, float> || std::is_same_v<T, double>, "only float or double are supported by this function");
1337 Цикл — for (int32 Idx = 0; Idx < d; ++Idx)
1339   Объявляет — FRealSingle RealSingle = (FRealSingle)ValueIn[Idx];
1340   Операция — Ar << RealSingle
1341   Записывает в ValueIn[Idx] значение (typename TVector<T, d>::FElement)RealSingle
1343 Возвращает Ar
```

<a id="sym-1418302"></a>

## Chaos::operator <<

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 1347 · function

```
FArchive & Chaos::operator <<(FArchive & Ar,TVector<FRealSingle,d> & ValueIn)
```

Возвращает результат SerializeReal с аргументами Ar, ValueIn. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1347–1350

```
1349 Возвращает SerializeReal(Ar, ValueIn)
```

<a id="sym-1418303"></a>

## Chaos::operator <<

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 1353 · function

```
FArchive & Chaos::operator <<(FArchive & Ar,TVector<FRealDouble,d> & ValueIn)
```

Возвращает результат SerializeReal с аргументами Ar, ValueIn. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1353–1356

```
1355 Возвращает SerializeReal(Ar, ValueIn)
```

<a id="sym-1418304"></a>

## Chaos::operator <<

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector.h, строка 1360 · function

```
FArchive & Chaos::operator <<(FArchive & Ar,TVector<T,d> & ValueIn)
```

Границы Ctags · строки 1360–1368

```
1363 Цикл — for (int32 Idx = 0; Idx < d; ++Idx)
1365   Операция — Ar << ValueIn[Idx]
1367 Возвращает Ar
```

<a id="sym-1418305"></a>

## Vector16Int8Set1

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector16Int8FPU.h, строка 13 · function

```
UE_INTERNAL VectorRegister16Int8 Vector16Int8Set1(int8 Value)
```

AST · строки 13–21

```
15 Объявляет — VectorRegister16Int8 Result;
16 Цикл — for (uint32 I = 0; I < 16; ++I)
18   Записывает в Result.Value[I] значение Value
20 Возвращает Result
```

<a id="sym-1418306"></a>

## VectorLoad16Int8

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector16Int8FPU.h, строка 23 · function

```
UE_INTERNAL VectorRegister16Int8 VectorLoad16Int8(const int8 * Ptr)
```

AST · строки 23–31

```
25 Объявляет — VectorRegister16Int8 Result;
26 Цикл — for (uint32 I = 0; I < 16; ++I)
28   Записывает в Result.Value[I] значение Ptr[I]
30 Возвращает Result
```

<a id="sym-1418307"></a>

## VectorStore

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector16Int8FPU.h, строка 33 · function

```
UE_INTERNAL void VectorStore(VectorRegister16Int8 Vec,int8 * Ptr)
```

AST · строки 33–39

```
35 Цикл — for (uint32 I = 0; I < 16; ++I)
37   Записывает в Ptr[I] значение Vec.Value[I]
```

<a id="sym-1418308"></a>

## VectorCompareEQ

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector16Int8FPU.h, строка 41 · function

```
UE_INTERNAL VectorRegister16Int8 VectorCompareEQ(VectorRegister16Int8 Vec1,VectorRegister16Int8 Vec2)
```

AST · строки 41–49

```
43 Объявляет — VectorRegister16Int8 Result;
44 Цикл — for (uint32 I = 0; I < 16; ++I)
46   Записывает в Result.Value[I] значение (Vec1.Value[I] == Vec2.Value[I]) ? 0xFF : 0
48 Возвращает Result
```

<a id="sym-1418309"></a>

## VectorMaskBits

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector16Int8FPU.h, строка 51 · function

```
UE_INTERNAL uint16 VectorMaskBits(VectorRegister16Int8 VecMask)
```

AST · строки 51–64

```
53 Объявляет — constexpr uint8 SignMask = (uint16)(1 << 7);
54 Объявляет — uint16 Result = 0;
55 Цикл — for (uint16 I = 0; I < 16; ++I)
57   Объявляет — const uint8 Sign = VecMask.Value[I] & SignMask;
58   Если (Sign != 0)
60     Обновляет Result операцией |= с 1 << I
63 Возвращает Result
```

<a id="sym-1418310"></a>

## Vector16Int8Set1

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector16Int8Neon.h, строка 15 · function

```
UE_INTERNAL VectorRegister16Int8 Vector16Int8Set1(int8 Value)
```

AST · строки 15–20

```
17 Объявляет — VectorRegister16Int8 Result;
18 Записывает в Result.Value значение vdupq_n_s8(Value)
19 Возвращает Result
```

<a id="sym-1418311"></a>

## VectorLoad16Int8

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector16Int8Neon.h, строка 22 · function

```
UE_INTERNAL VectorRegister16Int8 VectorLoad16Int8(const int8 * Ptr)
```

AST · строки 22–27

```
24 Объявляет — VectorRegister16Int8 Result;
25 Записывает в Result.Value значение vld1q_s8(Ptr)
26 Возвращает Result
```

<a id="sym-1418312"></a>

## VectorStore

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector16Int8Neon.h, строка 29 · function

```
UE_INTERNAL void VectorStore(VectorRegister16Int8 Vec,int8 * Ptr)
```

Передаёт управление vst1q_s8 с аргументами Ptr, Vec.Value. Сам вызов записан как отдельная инструкция.

AST · строки 29–32

```
31 Вызывает vst1q_s8(Ptr, Vec.Value)
```

<a id="sym-1418313"></a>

## VectorCompareEQ

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector16Int8Neon.h, строка 34 · function

```
UE_INTERNAL VectorRegister16Int8 VectorCompareEQ(VectorRegister16Int8 Vec1,VectorRegister16Int8 Vec2)
```

AST · строки 34–39

```
36 Объявляет — VectorRegister16Int8 Result;
37 Записывает в Result.Value значение vceqq_s8(Vec1.Value, Vec2.Value)
38 Возвращает Result
```

<a id="sym-1418314"></a>

## VectorMaskBits

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector16Int8Neon.h, строка 41 · function

```
UE_INTERNAL uint16 VectorMaskBits(VectorRegister16Int8 VecMask)
```

AST · строки 41–53

```
43 Объявляет — const uint8 Weights[16]{ 1, 2, 4, 8, 16, 32, 64, 128, 1, 2, 4, 8, 16, 32, 64, 128 };
45 Объявляет — int32x4_t Signs = vshrq_n_s8(VecMask.Value, 7);
46 Объявляет — uint8x16_t Weighted = vandq_u8(Signs, vld1q_u8(Weights));
49 Объявляет — const uint16 Low = vaddv_u8(vget_low_u8(Weighted));
50 Объявляет — const uint16 High = vaddv_u8(vget_high_u8(Weighted));
51 Объявляет — const uint16 Result = static_cast<uint16>(High << 8u) | Low;
52 Возвращает Result
```

<a id="sym-1418315"></a>

## Vector16Int8Set1

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector16Int8SSE.h, строка 15 · function

```
UE_INTERNAL VectorRegister16Int8 Vector16Int8Set1(int8 Value)
```

AST · строки 15–20

```
17 Объявляет — VectorRegister16Int8 Result;
18 Записывает в Result.Value значение _mm_set1_epi8(Value)
19 Возвращает Result
```

<a id="sym-1418316"></a>

## VectorLoad16Int8

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector16Int8SSE.h, строка 22 · function

```
UE_INTERNAL VectorRegister16Int8 VectorLoad16Int8(const int8 * Ptr)
```

AST · строки 22–27

```
24 Объявляет — VectorRegister16Int8 Result;
25 Записывает в Result.Value значение _mm_loadu_si128((const __m128i*)(Ptr))
26 Возвращает Result
```

<a id="sym-1418317"></a>

## VectorStore

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector16Int8SSE.h, строка 29 · function

```
UE_INTERNAL void VectorStore(VectorRegister16Int8 Vec,int8 * Ptr)
```

AST · строки 29–32

```
31 Вызывает _mm_storeu_si128((__m128i*)(Ptr), Vec.Value)
```

<a id="sym-1418318"></a>

## VectorCompareEQ

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector16Int8SSE.h, строка 34 · function

```
UE_INTERNAL VectorRegister16Int8 VectorCompareEQ(VectorRegister16Int8 Vec1,VectorRegister16Int8 Vec2)
```

AST · строки 34–39

```
36 Объявляет — VectorRegister16Int8 Result;
37 Записывает в Result.Value значение _mm_cmpeq_epi8(Vec1.Value, Vec2.Value)
38 Возвращает Result
```

<a id="sym-1418319"></a>

## VectorMaskBits

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector16Int8SSE.h, строка 41 · function

```
UE_INTERNAL uint16 VectorMaskBits(VectorRegister16Int8 VecMask)
```

AST · строки 41–45

```
43 Объявляет — uint16 Result = (uint16)_mm_movemask_epi8(VecMask.Value);
44 Возвращает Result
```

<a id="sym-1418320"></a>

## Vector32Int8Set1

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector32Int8AVX.h, строка 15 · function

```
UE_INTERNAL VectorRegister32Int8 Vector32Int8Set1(int8 Value)
```

AST · строки 15–20

```
17 Объявляет — VectorRegister32Int8 Result;
18 Записывает в Result.V значение _mm256_set1_epi8(Value)
19 Возвращает Result
```

<a id="sym-1418321"></a>

## VectorLoad32Int8

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector32Int8AVX.h, строка 22 · function

```
UE_INTERNAL VectorRegister32Int8 VectorLoad32Int8(const int8 * Ptr)
```

AST · строки 22–27

```
24 Объявляет — VectorRegister32Int8 Result;
25 Записывает в Result.V значение _mm256_loadu_si256((const __m256i*)Ptr)
26 Возвращает Result
```

<a id="sym-1418322"></a>

## VectorStore

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector32Int8AVX.h, строка 29 · function

```
UE_INTERNAL void VectorStore(VectorRegister32Int8 Vec,int8 * Ptr)
```

AST · строки 29–32

```
31 Вызывает _mm256_storeu_si256((__m256i*)Ptr, Vec.V)
```

<a id="sym-1418323"></a>

## VectorCompareEQ

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector32Int8AVX.h, строка 34 · function

```
UE_INTERNAL VectorRegister32Int8 VectorCompareEQ(VectorRegister32Int8 Vec1,VectorRegister32Int8 Vec2)
```

AST · строки 34–52

```
36 Объявляет — VectorRegister32Int8 Result;
37 Ветка препроцессора — #if UE_PLATFORM_MATH_USE_AVX_2
38   Записывает в Result.V значение _mm256_cmpeq_epi8(Vec1.V, Vec2.V)
39   Ветка препроцессора — #else
40     Объявляет — VectorRegister16Int8 V1Low = { _mm256_extractf128_si256(Vec1.V, 0) };
41     Объявляет — VectorRegister16Int8 V1High = { _mm256_extractf128_si256(Vec1.V, 1) };
42     Объявляет — VectorRegister16Int8 V2Low = { _mm256_extractf128_si256(Vec2.V, 0) };
43     Объявляет — VectorRegister16Int8 V2High = { _mm256_extractf128_si256(Vec2.V, 1) };
45     Объявляет — VectorRegister16Int8 CmpLow = VectorCompareEQ(V1Low, V2Low);
46     Объявляет — VectorRegister16Int8 CmpHigh = VectorCompareEQ(V1High, V2High);
48     Записывает в Result.V значение _mm256_castsi128_si256(CmpLow.Value)
49     Записывает в Result.V значение _mm256_insertf128_si256(Result.V, CmpHigh.Value, 1)
51 Возвращает Result
```

<a id="sym-1418324"></a>

## VectorMaskBits

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector32Int8AVX.h, строка 54 · function

```
UE_INTERNAL uint32 VectorMaskBits(VectorRegister32Int8 VecMask)
```

AST · строки 54–67

```
56 Объявляет — uint32 Result = 0;
57 Ветка препроцессора — #if UE_PLATFORM_MATH_USE_AVX_2
58   Записывает в Result значение _mm256_movemask_epi8(VecMask.V)
59   Ветка препроцессора — #else
60     Объявляет — VectorRegister16Int8 VecMaskLow = { _mm256_extractf128_si256(VecMask.V, 0) };
61     Объявляет — VectorRegister16Int8 VecMaskHigh = { _mm256_extractf128_si256(VecMask.V, 1) };
62     Объявляет — uint32 Low = (uint32)VectorMaskBits(VecMaskLow);
63     Объявляет — uint32 High = (uint32)VectorMaskBits(VecMaskHigh);
64     Записывает в Result значение (High << 16) | Low
66 Возвращает Result
```

<a id="sym-1418325"></a>

## Vector32Int8Set1

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector32Int8Common.h, строка 13 · function

```
UE_INTERNAL VectorRegister32Int8 Vector32Int8Set1(int8 Value)
```

AST · строки 13–18

```
15 Объявляет — VectorRegister32Int8 Result;
16 Записывает в Result.V[1] значение Result.V[0] = Vector16Int8Set1(Value)
17 Возвращает Result
```

<a id="sym-1418326"></a>

## VectorLoad32Int8

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector32Int8Common.h, строка 20 · function

```
UE_INTERNAL VectorRegister32Int8 VectorLoad32Int8(const int8 * Ptr)
```

AST · строки 20–26

```
22 Объявляет — VectorRegister32Int8 Result;
23 Записывает в Result.V[0] значение VectorLoad16Int8(Ptr)
24 Записывает в Result.V[1] значение VectorLoad16Int8(Ptr + 16)
25 Возвращает Result
```

<a id="sym-1418327"></a>

## VectorStore

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector32Int8Common.h, строка 28 · function

```
UE_INTERNAL void VectorStore(VectorRegister32Int8 Vec,int8 * Ptr)
```

AST · строки 28–32

```
30 Вызывает VectorStore(Vec.V[0], Ptr)
31 Вызывает VectorStore(Vec.V[1], Ptr + 16)
```

<a id="sym-1418328"></a>

## VectorCompareEQ

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector32Int8Common.h, строка 34 · function

```
UE_INTERNAL VectorRegister32Int8 VectorCompareEQ(VectorRegister32Int8 Vec1,VectorRegister32Int8 Vec2)
```

AST · строки 34–40

```
36 Объявляет — VectorRegister32Int8 Result;
37 Записывает в Result.V[0] значение VectorCompareEQ(Vec1.V[0], Vec2.V[0])
38 Записывает в Result.V[1] значение VectorCompareEQ(Vec1.V[1], Vec2.V[1])
39 Возвращает Result
```

<a id="sym-1418329"></a>

## VectorMaskBits

Source/Runtime/Experimental/ChaosCore/Public/Chaos/Vector32Int8Common.h, строка 42 · function

```
UE_INTERNAL uint32 VectorMaskBits(VectorRegister32Int8 VecMask)
```

AST · строки 42–49

```
44 Объявляет — uint32 Result = 0;
45 Объявляет — uint32 Low = (uint32)VectorMaskBits(VecMask.V[0]);
46 Объявляет — uint32 High = (uint32)VectorMaskBits(VecMask.V[1]);
47 Записывает в Result значение (High << 16) | Low
48 Возвращает Result
```

<a id="sym-1418330"></a>

## Chaos::VectorND::VectorND

Source/Runtime/Experimental/ChaosCore/Public/Chaos/VectorND.h, строка 14 · function

```
Chaos::VectorND::VectorND(const int32 Size)
```

Передаёт управление SetNum с аргументами Size. Сам вызов записан как отдельная инструкция.

AST · строки 14–17

```
16 Вызывает SetNum(Size)
```

<a id="sym-1418331"></a>

## TVectorZero

Source/Runtime/Experimental/ChaosCore/Public/Chaos/VectorUtility.h, строка 9 · prototype

```
T TVectorZero()
```

Реализация для этой записи пока не установлена.

<a id="sym-1418332"></a>

## TVectorZero

Source/Runtime/Experimental/ChaosCore/Public/Chaos/VectorUtility.h, строка 12 · function

```
VectorRegister4Float TVectorZero()
```

Возвращает результат VectorZeroFloat без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–15

```
14 Возвращает VectorZeroFloat()
```

<a id="sym-1418333"></a>

## TVectorZero

Source/Runtime/Experimental/ChaosCore/Public/Chaos/VectorUtility.h, строка 18 · function

```
VectorRegister4Double TVectorZero()
```

Возвращает результат VectorZeroDouble без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает VectorZeroDouble()
```

<a id="sym-1418334"></a>

## TMakeVectorRegister

Source/Runtime/Experimental/ChaosCore/Public/Chaos/VectorUtility.h, строка 24 · prototype

```
T TMakeVectorRegister(float X,float Y,float Z,float W)
```

Реализация для этой записи пока не установлена.

<a id="sym-1418335"></a>

## TMakeVectorRegister

Source/Runtime/Experimental/ChaosCore/Public/Chaos/VectorUtility.h, строка 27 · function

```
VectorRegister4Float TMakeVectorRegister(float X,float Y,float Z,float W)
```

Возвращает результат MakeVectorRegisterFloat с аргументами X, Y, Z, W. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает MakeVectorRegisterFloat(X, Y, Z, W)
```

<a id="sym-1418336"></a>

## TMakeVectorRegister

Source/Runtime/Experimental/ChaosCore/Public/Chaos/VectorUtility.h, строка 33 · function

```
VectorRegister4Double TMakeVectorRegister(float X,float Y,float Z,float W)
```

Возвращает результат MakeVectorRegisterDouble с аргументами X, Y, Z, W. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает MakeVectorRegisterDouble(X, Y, Z, W)
```

<a id="sym-1418337"></a>

## TMakeVectorRegisterConstant

Source/Runtime/Experimental/ChaosCore/Public/Chaos/VectorUtility.h, строка 39 · prototype

```
T TMakeVectorRegisterConstant(float X,float Y,float Z,float W)
```

Реализация для этой записи пока не установлена.

<a id="sym-1418338"></a>

## TMakeVectorRegisterConstant

Source/Runtime/Experimental/ChaosCore/Public/Chaos/VectorUtility.h, строка 42 · function

```
VectorRegister4Float TMakeVectorRegisterConstant(float X,float Y,float Z,float W)
```

Возвращает результат MakeVectorRegisterFloatConstant с аргументами X, Y, Z, W. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает MakeVectorRegisterFloatConstant(X, Y, Z, W)
```

<a id="sym-1418339"></a>

## TMakeVectorRegisterConstant

Source/Runtime/Experimental/ChaosCore/Public/Chaos/VectorUtility.h, строка 48 · function

```
VectorRegister4Double TMakeVectorRegisterConstant(float X,float Y,float Z,float W)
```

Возвращает результат MakeVectorRegisterDoubleConstant с аргументами X, Y, Z, W. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает MakeVectorRegisterDoubleConstant(X, Y, Z, W)
```

<a id="sym-1418340"></a>

## TMakeVectorRegisterFloatFromDouble

Source/Runtime/Experimental/ChaosCore/Public/Chaos/VectorUtility.h, строка 54 · prototype

```
VectorRegister4Float TMakeVectorRegisterFloatFromDouble(const T & V)
```

Реализация для этой записи пока не установлена.

<a id="sym-1418341"></a>

## TMakeVectorRegisterFloatFromDouble

Source/Runtime/Experimental/ChaosCore/Public/Chaos/VectorUtility.h, строка 57 · function

```
VectorRegister4Float TMakeVectorRegisterFloatFromDouble(const VectorRegister4Double & V)
```

Возвращает результат MakeVectorRegisterFloatFromDouble с аргументами V. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает MakeVectorRegisterFloatFromDouble(V)
```

<a id="sym-1418342"></a>

## TMakeVectorRegisterFloatFromDouble

Source/Runtime/Experimental/ChaosCore/Public/Chaos/VectorUtility.h, строка 64 · function

```
VectorRegister4Float TMakeVectorRegisterFloatFromDouble(const VectorRegister4Float & V)
```

AST · строки 64–67

```
66 Возвращает V
```

<a id="sym-1418343"></a>

## VectorCast4IntTo4Float

Source/Runtime/Experimental/ChaosCore/Public/Chaos/VectorUtility.h, строка 75 · function

```
VectorRegister4Float VectorCast4IntTo4Float(const VectorRegister4Int & V)
```

AST · строки 75–84

```
77 Ветка препроцессора — #if (!defined(_MSC_VER) || PLATFORM_ENABLE_VECTORINTRINSICS_NEON) && PLATFORM_ENABLE_VECTORINTRINSICS
78   Возвращает VectorRegister4Float(V)
79   Ветка препроцессора — #elif PLATFORM_ENABLE_VECTORINTRINSICS
80     Возвращает _mm_castsi128_ps(V)
81     Ветка препроцессора — #else
82       Возвращает VectorCastIntToFloat(Vec)
```

<a id="sym-1418344"></a>

## VectorCast4FloatTo4Int

Source/Runtime/Experimental/ChaosCore/Public/Chaos/VectorUtility.h, строка 93 · function

```
VectorRegister4Int VectorCast4FloatTo4Int(const VectorRegister4Float & V)
```

AST · строки 93–103

```
95 Ветка препроцессора — #if (!defined(_MSC_VER) || PLATFORM_ENABLE_VECTORINTRINSICS_NEON) && PLATFORM_ENABLE_VECTORINTRINSICS
96   Возвращает VectorRegister4Int(V)
97   Ветка препроцессора — #elif PLATFORM_ENABLE_VECTORINTRINSICS
98     Возвращает _mm_castps_si128(V)
99     Ветка препроцессора — #else
100       Возвращает VectorCastFloatToInt(Vec)
```

<a id="sym-1418345"></a>

## VectorUnpackLo

Source/Runtime/Experimental/ChaosCore/Public/Chaos/VectorUtility.h, строка 112 · function

```
VectorRegister4Float VectorUnpackLo(const VectorRegister4Float & A,const VectorRegister4Float & B)
```

AST · строки 112–121

```
114 Ветка препроцессора — #if PLATFORM_ENABLE_VECTORINTRINSICS_NEON
115   Возвращает vzip1q_f32(A, B)
116   Ветка препроцессора — #elif PLATFORM_ENABLE_VECTORINTRINSICS
117     Возвращает _mm_unpacklo_ps(A, B)
118     Ветка препроцессора — #else
119       Возвращает MakeVectorRegisterFloat(A.V[0], B.V[0], A.V[1], B.V[1])
```

<a id="sym-1418346"></a>

## VectorUnpackLo

Source/Runtime/Experimental/ChaosCore/Public/Chaos/VectorUtility.h, строка 130 · function

```
VectorRegister4Double VectorUnpackLo(const VectorRegister4Double & A,const VectorRegister4Double & B)
```

AST · строки 130–149

```
132 Ветка препроцессора — #if PLATFORM_ENABLE_VECTORINTRINSICS_NEON
133   Объявляет — VectorRegister4Double Result;
134   Записывает в Result.XY значение vzip1q_f64(A.XY, B.XY)
135   Записывает в Result.ZW значение vzip2q_f64(A.XY, B.XY)
136   Возвращает Result
137   Ветка препроцессора — #elif PLATFORM_ENABLE_VECTORINTRINSICS
138     Ветка препроцессора — #if UE_PLATFORM_MATH_USE_AVX
139       Возвращает _mm256_permute2f128_pd(_mm256_unpackhi_pd(A, B), _mm256_unpacklo_pd(A, B), 0x02)
140       Ветка препроцессора — #else
141         Объявляет — VectorRegister4Double Result;
142         Записывает в Result.XY значение _mm_unpacklo_pd(A.XY, B.XY)
143         Записывает в Result.ZW значение _mm_unpackhi_pd(A.XY, B.XY)
144         Возвращает Result
146     Ветка препроцессора — #else
147       Возвращает MakeVectorRegisterFloat(A.V[0], B.V[0], A.V[1], B.V[1])
```

<a id="sym-1418347"></a>

## VectorUnpackHi

Source/Runtime/Experimental/ChaosCore/Public/Chaos/VectorUtility.h, строка 159 · function

```
VectorRegister4Float VectorUnpackHi(const VectorRegister4Float & A,const VectorRegister4Float & B)
```

AST · строки 159–168

```
161 Ветка препроцессора — #if PLATFORM_ENABLE_VECTORINTRINSICS_NEON
162   Возвращает vzip2q_f32(A, B)
163   Ветка препроцессора — #elif PLATFORM_ENABLE_VECTORINTRINSICS
164     Возвращает _mm_unpackhi_ps(A, B)
165     Ветка препроцессора — #else
166       Возвращает MakeVectorRegisterFloat(A.V[2], B.V[2], A.V[3], B.V[3])
```

<a id="sym-1418348"></a>

## VectorMoveLh

Source/Runtime/Experimental/ChaosCore/Public/Chaos/VectorUtility.h, строка 177 · function

```
VectorRegister4Float VectorMoveLh(const VectorRegister4Float & A,const VectorRegister4Float & B)
```

AST · строки 177–184

```
179 Ветка препроцессора — #if PLATFORM_ENABLE_VECTORINTRINSICS_NEON
180   Возвращает vzip1q_f64(A, B)
181   Ветка препроцессора — #else
182     Возвращает VectorCombineLow(A, B)
```

<a id="sym-1418349"></a>

## Chaos::Private::VectorDot3FastX

Source/Runtime/Experimental/ChaosCore/Public/Chaos/VectorUtility.h, строка 197 · function

```
VectorRegister4Float Chaos::Private::VectorDot3FastX(const VectorRegister4Float & Vec1,const VectorRegister4Float & Vec2)
```

AST · строки 197–209

```
199 Ветка препроцессора — #if PLATFORM_ENABLE_VECTORINTRINSICS_NEON
200   Объявляет — VectorRegister4Float Temp = VectorMultiply(Vec1, Vec2);
201   Объявляет — float32x2_t sum = vpadd_f32(vget_low_f32(Temp), vget_high_f32(Temp));
202   Записывает в sum значение vpadd_f32(sum, sum)
203   Возвращает vcombine_f32(sum, sum)
204   Ветка препроцессора — #elif PLATFORM_ENABLE_VECTORINTRINSICS
205     Возвращает _mm_dp_ps(Vec1, Vec2, 0xFF)
206     Ветка препроцессора — #else
207       Возвращает VectorDot3(Vec1, Vec2)
```

<a id="sym-1418350"></a>

## Chaos::Private::VectorMatrixMultiply

Source/Runtime/Experimental/ChaosCore/Public/Chaos/VectorUtility.h, строка 211 · function

```
VectorRegister4Float Chaos::Private::VectorMatrixMultiply(const VectorRegister4Float & Vec,const FMatrix33 & M)
```

AST · строки 211–221

```
213 Объявляет — const VectorRegister4Float VecX = VectorReplicate(Vec, 0);
214 Объявляет — const VectorRegister4Float VecY = VectorReplicate(Vec, 1);
215 Объявляет — const VectorRegister4Float VecZ = VectorReplicate(Vec, 2);
217 Объявляет — const VectorRegister4Float R0 = MakeVectorRegisterFloatFromDouble(MakeVectorRegister(M.M[0][0], M.M[0][1], M.M[0][2], 0.0));
218 Объявляет — const VectorRegister4Float R1 = MakeVectorRegisterFloatFromDouble(MakeVectorRegister(M.M[1][0], M.M[1][1], M.M[1][2], 0.0));
219 Объявляет — const VectorRegister4Float R2 = MakeVectorRegisterFloatFromDouble(MakeVectorRegister(M.M[2][0], M.M[2][1], M.M[2][2], 0.0));
220 Возвращает VectorMultiplyAdd(R0, VecX, VectorMultiplyAdd(R1, VecY, VectorMultiply(R2, VecZ)))
```

<a id="sym-1418351"></a>

## Chaos::Private::VectorCrossNoFMA

Source/Runtime/Experimental/ChaosCore/Public/Chaos/VectorUtility.h, строка 231 · function

```
VectorRegister4Float Chaos::Private::VectorCrossNoFMA(const VectorRegister4Float & Vec1,const VectorRegister4Float & Vec2)
```

AST · строки 231–250

```
233 Ветка препроцессора — #if PLATFORM_ENABLE_VECTORINTRINSICS
235   Объявляет — VectorRegister4Float A = VectorSwizzle(Vec2, 1, 2, 0, 3);
236   Объявляет — VectorRegister4Float B = VectorSwizzle(Vec1, 1, 2, 0, 3);
241   Записывает в A значение VectorMultiplyAdd(A, Vec1, VectorZero())
242   Записывает в B значение VectorMultiplyAdd(B, Vec2, VectorZero())
244   Записывает в A значение VectorSubtract(A, B)
246   Возвращает VectorSwizzle(A, 1, 2, 0, 3)
247   Ветка препроцессора — #else
248     Возвращает VectorCross(Vec1, Vec2)
```

<a id="sym-1418352"></a>

## Chaos::Private::VectorCrossNoFMA

Source/Runtime/Experimental/ChaosCore/Public/Chaos/VectorUtility.h, строка 260 · function

```
VectorRegister4Double Chaos::Private::VectorCrossNoFMA(const VectorRegister4Double & Vec1,const VectorRegister4Double & Vec2)
```

AST · строки 260–279

```
262 Ветка препроцессора — #if PLATFORM_ENABLE_VECTORINTRINSICS_NEON
263   Объявляет — VectorRegister4Double C = VectorMultiply(Vec1, VectorSwizzle(Vec2, 1, 2, 0, 3));
264   Записывает в C значение VectorSubtract(C, VectorMultiply(VectorSwizzle(Vec1, 1, 2, 0, 3), Vec2))
265   Возвращает VectorSwizzle(C, 1, 2, 0, 3)
266   Ветка препроцессора — #elif PLATFORM_ENABLE_VECTORINTRINSICS
268     Объявляет — VectorRegister4Double A = VectorSwizzle(Vec2, 1, 2, 0, 3);
269     Объявляет — VectorRegister4Double B = VectorSwizzle(Vec1, 1, 2, 0, 3);
271     Записывает в A значение VectorMultiply(A, Vec1)
273     Записывает в A значение VectorSubtract(A, VectorMultiply(B, Vec2))
275     Возвращает VectorSwizzle(A, 1, 2, 0, 3)
276     Ветка препроцессора — #else
277       Возвращает VectorCross(Vec1, Vec2)
```

<a id="sym-1418353"></a>

## VectorBitwiseNotAnd

Source/Runtime/Experimental/ChaosCore/Public/Chaos/VectorUtility.h, строка 289 · function

```
VectorRegister4Float VectorBitwiseNotAnd(const VectorRegister4Float & A,const VectorRegister4Float & B)
```

AST · строки 289–302

```
291 Ветка препроцессора — #if PLATFORM_ENABLE_VECTORINTRINSICS_NEON
292   Возвращает (VectorRegister4Float)vandq_u32(vmvnq_u32((VectorRegister4Int)A), (VectorRegister4Int)B)
293   Ветка препроцессора — #elif PLATFORM_ENABLE_VECTORINTRINSICS
294     Возвращает _mm_andnot_ps(A, B)
295     Ветка препроцессора — #else
296       Возвращает MakeVectorRegisterFloat( uint32(~((uint32*)(A.V))[0] & ((uint32*)(B.V))[0]), uint32(~((uint32*)(A.V))[1] & ((uint32*)(B.V))[1]), uint32(~((uint32*)(A.V))[2] & ((uint32*)(B.V))[2]), uint32(~((uint32*)(A.V))[3] & ((uint32*)(B.V))[3]))
```

<a id="sym-1418354"></a>

## VectorBitwiseNotAnd

Source/Runtime/Experimental/ChaosCore/Public/Chaos/VectorUtility.h, строка 304 · function

```
VectorRegister4Double VectorBitwiseNotAnd(const VectorRegister4Double & A,const VectorRegister4Double & B)
```

AST · строки 304–325

```
306 Объявляет — VectorRegister4Double Result;
307 Ветка препроцессора — #if PLATFORM_ENABLE_VECTORINTRINSICS_NEON
308   Записывает в Result.XY значение (VectorRegister2Double)vandq_u32(vmvnq_u32((VectorRegister2Double)A.XY), (VectorRegister2Double)B.XY)
309   Записывает в Result.ZW значение (VectorRegister2Double)vandq_u32(vmvnq_u32((VectorRegister2Double)A.ZW), (VectorRegister2Double)B.ZW)
310   Ветка препроцессора — #elif PLATFORM_ENABLE_VECTORINTRINSICS
311     Ветка препроцессора — #if !UE_PLATFORM_MATH_USE_AVX
312       Записывает в Result.XY значение _mm_cvtps_pd(_mm_andnot_ps(_mm_cvtpd_ps(A.XY), _mm_cvtpd_ps(B.XY)))
313       Записывает в Result.ZW значение _mm_cvtps_pd(_mm_andnot_ps(_mm_cvtpd_ps(A.ZW), _mm_cvtpd_ps(B.ZW)))
314       Ветка препроцессора — #else
315         Записывает в Result значение _mm256_andnot_pd(A, B)
317     Ветка препроцессора — #else
318       Записывает в Result значение MakeVectorRegisterDouble( uint64(~((uint64*)(A.V))[0] & ((uint64*)(B.V))[0]), uint64(~((uint64*)(A.V))[1] & ((uint64*)(B.V))[1]), uint64(~((uint64*)(A.V))[2] & ((uint64*)(B.V))[2]), uint64(~((uint64*)(A.V))[3] & ((uint64*)(B.V))[3]))
324 Возвращает Result
```

<a id="sym-1418355"></a>

## FChaosCoreEngineModule::StartupModule

Source/Runtime/Experimental/ChaosCore/Public/ChaosCoreModule.h, строка 11 · function

```
void FChaosCoreEngineModule::StartupModule()
```

Границы Ctags · строки 11–11

```
11 Пустое тело функции.
```

<a id="sym-1418356"></a>

## FChaosCoreEngineModule::ShutdownModule

Source/Runtime/Experimental/ChaosCore/Public/ChaosCoreModule.h, строка 12 · function

```
void FChaosCoreEngineModule::ShutdownModule()
```

Границы Ctags · строки 12–12

```
12 Пустое тело функции.
```

<a id="sym-1418357"></a>

## Chaos::VectorStore

Source/Runtime/Experimental/ChaosCore/Tests/Chaos/Vector16Int8Tests.cpp, строка 19 · prototype

```
Chaos::VectorStore(Register,Output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1418358"></a>

## Chaos::CAPTURE

Source/Runtime/Experimental/ChaosCore/Tests/Chaos/Vector16Int8Tests.cpp, строка 23 · prototype

```
Chaos::CAPTURE(I)
```

[Одноимённые определения макроса](macros.md#macro-158)

<a id="sym-1418359"></a>

## Chaos::VectorStore

Source/Runtime/Experimental/ChaosCore/Tests/Chaos/Vector16Int8Tests.cpp, строка 34 · prototype

```
Chaos::VectorStore(Register,Output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1418360"></a>

## Chaos::CAPTURE

Source/Runtime/Experimental/ChaosCore/Tests/Chaos/Vector16Int8Tests.cpp, строка 38 · prototype

```
Chaos::CAPTURE(I)
```

[Одноимённые определения макроса](macros.md#macro-158)

<a id="sym-1418361"></a>

## Chaos::VectorStore

Source/Runtime/Experimental/ChaosCore/Tests/Chaos/Vector16Int8Tests.cpp, строка 53 · prototype

```
Chaos::VectorStore(Result,Output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1418362"></a>

## Chaos::CAPTURE

Source/Runtime/Experimental/ChaosCore/Tests/Chaos/Vector16Int8Tests.cpp, строка 57 · prototype

```
Chaos::CAPTURE(I)
```

[Одноимённые определения макроса](macros.md#macro-158)

<a id="sym-1418363"></a>

## Chaos::VectorStore

Source/Runtime/Experimental/ChaosCore/Tests/Chaos/Vector16Int8Tests.cpp, строка 69 · prototype

```
Chaos::VectorStore(Result,Output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1418364"></a>

## Chaos::CAPTURE

Source/Runtime/Experimental/ChaosCore/Tests/Chaos/Vector16Int8Tests.cpp, строка 73 · prototype

```
Chaos::CAPTURE(I)
```

[Одноимённые определения макроса](macros.md#macro-158)

<a id="sym-1418365"></a>

## Chaos::VectorStore

Source/Runtime/Experimental/ChaosCore/Tests/Chaos/Vector16Int8Tests.cpp, строка 86 · prototype

```
Chaos::VectorStore(Result,Output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1418366"></a>

## Chaos::CAPTURE

Source/Runtime/Experimental/ChaosCore/Tests/Chaos/Vector16Int8Tests.cpp, строка 90 · prototype

```
Chaos::CAPTURE(I)
```

[Одноимённые определения макроса](macros.md#macro-158)

<a id="sym-1418367"></a>

## Chaos::CAPTURE

Source/Runtime/Experimental/ChaosCore/Tests/Chaos/Vector16Int8Tests.cpp, строка 104 · prototype

```
Chaos::CAPTURE(I)
```

[Одноимённые определения макроса](macros.md#macro-158)

<a id="sym-1418368"></a>

## Chaos::VectorStore

Source/Runtime/Experimental/ChaosCore/Tests/Chaos/Vector32Int8Tests.cpp, строка 19 · prototype

```
Chaos::VectorStore(Register,Output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1418369"></a>

## Chaos::CAPTURE

Source/Runtime/Experimental/ChaosCore/Tests/Chaos/Vector32Int8Tests.cpp, строка 23 · prototype

```
Chaos::CAPTURE(I)
```

[Одноимённые определения макроса](macros.md#macro-158)

<a id="sym-1418370"></a>

## Chaos::VectorStore

Source/Runtime/Experimental/ChaosCore/Tests/Chaos/Vector32Int8Tests.cpp, строка 34 · prototype

```
Chaos::VectorStore(Register,Output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1418371"></a>

## Chaos::CAPTURE

Source/Runtime/Experimental/ChaosCore/Tests/Chaos/Vector32Int8Tests.cpp, строка 38 · prototype

```
Chaos::CAPTURE(I)
```

[Одноимённые определения макроса](macros.md#macro-158)

<a id="sym-1418372"></a>

## Chaos::VectorStore

Source/Runtime/Experimental/ChaosCore/Tests/Chaos/Vector32Int8Tests.cpp, строка 53 · prototype

```
Chaos::VectorStore(Result,Output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1418373"></a>

## Chaos::CAPTURE

Source/Runtime/Experimental/ChaosCore/Tests/Chaos/Vector32Int8Tests.cpp, строка 57 · prototype

```
Chaos::CAPTURE(I)
```

[Одноимённые определения макроса](macros.md#macro-158)

<a id="sym-1418374"></a>

## Chaos::VectorStore

Source/Runtime/Experimental/ChaosCore/Tests/Chaos/Vector32Int8Tests.cpp, строка 69 · prototype

```
Chaos::VectorStore(Result,Output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1418375"></a>

## Chaos::CAPTURE

Source/Runtime/Experimental/ChaosCore/Tests/Chaos/Vector32Int8Tests.cpp, строка 73 · prototype

```
Chaos::CAPTURE(I)
```

[Одноимённые определения макроса](macros.md#macro-158)

<a id="sym-1418376"></a>

## Chaos::VectorStore

Source/Runtime/Experimental/ChaosCore/Tests/Chaos/Vector32Int8Tests.cpp, строка 86 · prototype

```
Chaos::VectorStore(Result,Output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1418377"></a>

## Chaos::CAPTURE

Source/Runtime/Experimental/ChaosCore/Tests/Chaos/Vector32Int8Tests.cpp, строка 90 · prototype

```
Chaos::CAPTURE(I)
```

[Одноимённые определения макроса](macros.md#macro-158)

<a id="sym-1418378"></a>

## Chaos::CAPTURE

Source/Runtime/Experimental/ChaosCore/Tests/Chaos/Vector32Int8Tests.cpp, строка 104 · prototype

```
Chaos::CAPTURE(I)
```

[Одноимённые определения макроса](macros.md#macro-158)

<a id="sym-1418379"></a>

## ChaosDebugDraw_Enabled_Changed

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosDebugDrawComponent.cpp, строка 23 · function

```
void ChaosDebugDraw_Enabled_Changed(IConsoleVariable * CVar)
```

AST · строки 23–26

```
25 Вызывает Chaos::FDebugDrawQueue::GetInstance().SetEnabled(CVar->GetBool())
```

<a id="sym-1418380"></a>

## CommandLifeTime

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosDebugDrawComponent.cpp, строка 59 · function

```
float CommandLifeTime(const float LifeTime)
```

AST · строки 59–76

```
68 Если (LifeTime <= 0)
72   Возвращает UE_SMALL_NUMBER
75 Возвращает LifeTime
```

<a id="sym-1418381"></a>

## DebugDrawChaosCommand

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosDebugDrawComponent.cpp, строка 78 · function

```
void DebugDrawChaosCommand(const UWorld * World,const Chaos::FLatentDrawCommand & Command)
```

AST · строки 78–115

```
80 Объявляет — using namespace Chaos;
82 Объявляет — const uint8 DepthPriority = ChaosDebugDraw_SeeThrough ? Command.DepthPriority : 0;
83 Выбор ветви — switch (Command.Type)
85   Ветка FLatentDrawCommand::EDrawType::Point
86     Вызывает DrawDebugPoint(World, Command.LineStart, Command.Thickness, Command.Color, Command.bPersistentLines, CommandLifeTime(Command.LifeTime), DepthPriority)
87     Выходит из ближайшего цикла или switch — break;
88   Ветка FLatentDrawCommand::EDrawType::Line
89     Вызывает DrawDebugLine(World, Command.LineStart, Command.LineEnd, Command.Color, Command.bPersistentLines, CommandLifeTime(Command.LifeTime), DepthPriority, Command.Thickness)
90     Выходит из ближайшего цикла или switch — break;
91   Ветка FLatentDrawCommand::EDrawType::DirectionalArrow
92     Вызывает DrawDebugDirectionalArrow(World, Command.LineStart, Command.LineEnd, Command.ArrowSize, Command.Color, Command.bPersistentLines, CommandLifeTime(Command.LifeTime), DepthPriority, Command.Thickness)
93     Выходит из ближайшего цикла или switch — break;
94   Ветка FLatentDrawCommand::EDrawType::Sphere
95     Вызывает DrawDebugSphere(World, Command.LineStart, Command.Radius, Command.Segments, Command.Color, Command.bPersistentLines, CommandLifeTime(Command.LifeTime), DepthPriority, Command.Thickness)
96     Выходит из ближайшего цикла или switch — break;
97   Ветка FLatentDrawCommand::EDrawType::Box
98     Вызывает DrawDebugBox(World, Command.Center, Command.Extent, Command.Rotation, Command.Color, Command.bPersistentLines, CommandLifeTime(Command.LifeTime), DepthPriority, Command.Thickness)
99     Выходит из ближайшего цикла или switch — break;
100   Ветка FLatentDrawCommand::EDrawType::String
101     Вызывает DrawDebugString(World, Command.TextLocation, Command.Text, Command.TestBaseActor, Command.Color, CommandLifeTime(Command.LifeTime), Command.bDrawShadow, Command.FontScale)
102     Выходит из ближайшего цикла или switch — break;
103   Ветка FLatentDrawCommand::EDrawType::Circle
105     Объявляет — FMatrix M = FRotationMatrix::MakeFromYZ(Command.YAxis, Command.ZAxis);
106     Вызывает M.SetOrigin(Command.Center)
107     Вызывает DrawDebugCircle(World, M, Command.Radius, Command.Segments, Command.Color, Command.bPersistentLines, CommandLifeTime(Command.LifeTime), DepthPriority, Command.Thickness, Command.bDrawAxis)
108     Выходит из ближайшего цикла или switch — break;
110   Ветка FLatentDrawCommand::EDrawType::Capsule
111     Вызывает DrawDebugCapsule(World, Command.Center, Command.HalfHeight, Command.Radius, Command.Rotation, Command.Color, Command.bPersistentLines, CommandLifeTime(Command.LifeTime), DepthPriority, Command.Thickness)
112   Ветка default
113     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1418382"></a>

## VisLogChaosCommand

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosDebugDrawComponent.cpp, строка 117 · function

```
void VisLogChaosCommand(const AActor * Actor,const Chaos::FLatentDrawCommand & Command)
```

AST · строки 117–161

```
119 Объявляет — using namespace Chaos;
121 Выбор ветви — switch (Command.Type)
123   Ветка FLatentDrawCommand::EDrawType::Point
124     Вызывает UE_VLOG_SEGMENT_THICK(Actor, LogChaos, Log, Command.LineStart, Command.LineStart, Command.Color, Command.Thickness, TEXT_EMPTY)
125     Выходит из ближайшего цикла или switch — break;
126   Ветка FLatentDrawCommand::EDrawType::Line
127     Вызывает UE_VLOG_SEGMENT(Actor, LogChaos, Log, Command.LineStart, Command.LineEnd, Command.Color, TEXT_EMPTY)
128     Выходит из ближайшего цикла или switch — break;
129   Ветка FLatentDrawCommand::EDrawType::DirectionalArrow
130     Вызывает UE_VLOG_SEGMENT(Actor, LogChaos, Log, Command.LineStart, Command.LineEnd, Command.Color, TEXT_EMPTY)
131     Выходит из ближайшего цикла или switch — break;
132   Ветка FLatentDrawCommand::EDrawType::Sphere
135     Объявляет — FVector Base = Command.LineStart - Command.Radius * FVector::UpVector;
136     Вызывает UE_VLOG_CAPSULE(Actor, LogChaos, Log, Base, Command.Radius + KINDA_SMALL_NUMBER, Command.Radius, FQuat::Identity, Command.Color, TEXT_EMPTY)
137     Выходит из ближайшего цикла или switch — break;
139   Ветка FLatentDrawCommand::EDrawType::Box
140     Вызывает UE_VLOG_OBOX(Actor, LogChaos, Log, FBox(-Command.Extent, Command.Extent), FQuatRotationTranslationMatrix::Make(Command.Rotation, Command.Center), Command.Color, TEXT_EMPTY)
141     Выходит из ближайшего цикла или switch — break;
142   Ветка FLatentDrawCommand::EDrawType::String
143     Вызывает UE_VLOG(Command.TestBaseActor, LogChaos, Log, TEXT("%s"), *Command.Text)
144     Выходит из ближайшего цикла или switch — break;
145   Ветка FLatentDrawCommand::EDrawType::Circle
147     Объявляет — const FMatrix M = FRotationMatrix::MakeFromYZ(Command.YAxis, Command.ZAxis);
148     Вызывает UE_VLOG_CIRCLE(Actor, LogChaos, Log, Command.Center, M.GetUnitAxis(EAxis::X), Command.Radius, Command.Color, TEXT_EMPTY)
149     Выходит из ближайшего цикла или switch — break;
151   Ветка FLatentDrawCommand::EDrawType::Capsule
154     Объявляет — FVector Base = Command.Center - Command.HalfHeight * (Command.Rotation * FVector::UpVector);
155     Вызывает UE_VLOG_CAPSULE(Actor, LogChaos, Log, Base, Command.HalfHeight, Command.Radius, Command.Rotation, Command.Color, TEXT_EMPTY)
156     Выходит из ближайшего цикла или switch — break;
158   Ветка default
159     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1418383"></a>

## DebugDrawChaos

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosDebugDrawComponent.cpp, строка 163 · function

```
void DebugDrawChaos(const AActor * DebugDrawActor,const TArray<Chaos::FLatentDrawCommand> & DrawCommands,const bool bIsPaused)
```

AST · строки 163–213

```
165 Объявляет — using namespace Chaos;
167 Если (DebugDrawActor == nullptr)
169   Завершает вызов без значения
172 Объявляет — const UWorld* World = DebugDrawActor->GetWorld();
173 Если (World == nullptr)
175   Завершает вызов без значения
178 Если (World->IsPreviewWorld())
180   Завершает вызов без значения
183 Если ((World->GetNetMode() == NM_DedicatedServer) && !ChaosDebugDraw_ShowPIEServer)
185   Завершает вызов без значения
188 Если ((World->GetNetMode() != NM_DedicatedServer) && !ChaosDebugDraw_ShowPIEClient)
190   Завершает вызов без значения
194 Объявляет — const bool bDrawUe = bChaosDebugDraw_DrawMode != 1;
195 Если (bDrawUe)
197   Перебор — for (const FLatentDrawCommand& Command : DrawCommands)
199     Вызывает DebugDrawChaosCommand(World, Command)
204 Объявляет — const bool bDrawVisLog = bChaosDebugDraw_DrawMode != 0;
205 Если (bDrawVisLog)
207   Перебор — for (const FLatentDrawCommand& Command : DrawCommands)
209     Объявляет — const AActor* Actor = (Command.TestBaseActor) ? Command.TestBaseActor : DebugDrawActor;
210     Вызывает VisLogChaosCommand(Actor, Command)
```

<a id="sym-1418384"></a>

## UChaosDebugDrawComponent::UChaosDebugDrawComponent

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosDebugDrawComponent.cpp, строка 218 · function

```
UChaosDebugDrawComponent::UChaosDebugDrawComponent()
```

AST · строки 218–230

```
219 Инициализирует — : bInPlay(false)
221 Ветка препроцессора — #if CHAOS_DEBUG_DRAW
223   Записывает в PrimaryComponentTick.bAllowTickOnDedicatedServer значение false
224   Записывает в PrimaryComponentTick.bCanEverTick значение true
225   Вызывает PrimaryComponentTick.SetTickFunctionEnable(true)
226   Записывает в PrimaryComponentTick.TickGroup значение TG_PostUpdateWork
228   Записывает в bTickInEditor значение true
```

<a id="sym-1418385"></a>

## UChaosDebugDrawComponent::BeginDestroy

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosDebugDrawComponent.cpp, строка 232 · function

```
void UChaosDebugDrawComponent::BeginDestroy()
```

AST · строки 232–240

```
234 Вызывает Super::BeginDestroy()
236 Ветка препроцессора — #if CHAOS_DEBUG_DRAW
238   Вызывает Chaos::FDebugDrawQueue::GetInstance().SetConsumerActive(this, false)
```

<a id="sym-1418386"></a>

## UChaosDebugDrawComponent::BeginPlay

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosDebugDrawComponent.cpp, строка 242 · function

```
void UChaosDebugDrawComponent::BeginPlay()
```

AST · строки 242–257

```
244 Вызывает Super::BeginPlay()
246 Ветка препроцессора — #if CHAOS_DEBUG_DRAW
247   Вызывает SetTickableWhenPaused(true)
250 Записывает в bInPlay значение true
252 Ветка препроцессора — #if CHAOS_DEBUG_DRAW
253   Вызывает Chaos::FDebugDrawQueue::GetInstance().SetConsumerActive(this, bInPlay)
255   Вызывает ChaosDebugDraw_Enabled_Changed(&(*CVarChaos_DebugDraw_Enabled))
```

<a id="sym-1418387"></a>

## UChaosDebugDrawComponent::EndPlay

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosDebugDrawComponent.cpp, строка 259 · function

```
void UChaosDebugDrawComponent::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

AST · строки 259–272

```
261 Вызывает Super::EndPlay(EndPlayReason)
263 Ветка препроцессора — #if CHAOS_DEBUG_DRAW
264   Вызывает SetTickableWhenPaused(false)
267 Записывает в bInPlay значение false
269 Ветка препроцессора — #if CHAOS_DEBUG_DRAW
270   Вызывает Chaos::FDebugDrawQueue::GetInstance().SetConsumerActive(this, bInPlay)
```

<a id="sym-1418388"></a>

## UChaosDebugDrawComponent::OnRegister

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosDebugDrawComponent.cpp, строка 275 · function

```
void UChaosDebugDrawComponent::OnRegister()
```

AST · строки 275–285

```
277 Вызывает Super::OnRegister()
278 Объявляет — const UWorld* World = GetWorld();
279 Вызывает check(World)
281 Если (!World->IsGameWorld() && !World->IsPreviewWorld())
283   Вызывает Chaos::FDebugDrawQueue::GetInstance().SetConsumerActive(this, /*bConsumerActive*/true)
```

<a id="sym-1418389"></a>

## UChaosDebugDrawComponent::OnUnregister

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosDebugDrawComponent.cpp, строка 286 · function

```
void UChaosDebugDrawComponent::OnUnregister()
```

AST · строки 286–296

```
288 Объявляет — const UWorld* World = GetWorld();
289 Вызывает check(World)
291 Если (!World->IsGameWorld() && !World->IsPreviewWorld())
293   Вызывает Chaos::FDebugDrawQueue::GetInstance().SetConsumerActive(this, /*bConsumerActive*/false)
295 Вызывает Super::OnUnregister()
```

<a id="sym-1418390"></a>

## UChaosDebugDrawComponent::TickComponent

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosDebugDrawComponent.cpp, строка 299 · function

```
void UChaosDebugDrawComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST · строки 299–362

```
301 Объявляет — using namespace Chaos;
303 Вызывает Super::TickComponent(DeltaTime, TickType, ThisTickFunction)
305 Ветка препроцессора — #if CHAOS_DEBUG_DRAW
309   Объявляет — UWorld* World = GetWorld();
310   Если (World != nullptr)
312     Объявляет — FVector RegionOfInterestOrigin = FVec3(0);
313     Объявляет — float RegionOfInterestRadius = ChaosDebugDraw_Radius;
315     Если (World->ViewLocationsRenderedLastFrame.Num() > 0)
317       Записывает в RegionOfInterestOrigin значение World->ViewLocationsRenderedLastFrame[0]
319       Если (bChaosDebugDraw_SingleActor)
321         Если (const APlayerController* Controller = GEngine->GetFirstLocalPlayerController(World))
323           Объявляет — FVector CamLoc;
324           Объявляет — FRotator CamRot;
325           Вызывает Controller->GetPlayerViewPoint(CamLoc, CamRot)
326           Объявляет — FVector CamForward = CamRot.Vector();
327           Обновляет CamForward операцией *= с ChaosDebugDraw_SingleActorTraceLength
329           Объявляет — FVector TraceStart = CamLoc;
330           Объявляет — FVector TraceEnd = TraceStart + CamForward;
332           Объявляет — FHitResult HitResult(ForceInit);
333           Объявляет — FCollisionQueryParams TraceParams(SCENE_QUERY_STAT(ChaosDebugVisibilityTrace), true, Controller->GetPawn());
334           Объявляет — bool bHit = World->LineTraceSingleByChannel(HitResult, TraceStart, TraceEnd, ECC_Visibility, TraceParams);
335           Если (bHit && HitResult.GetActor() != nullptr)
337             Объявляет — FVector Origin, BoxExtent;
338             Вызывает HitResult.GetActor()->GetActorBounds(true, Origin, BoxExtent)
339             Объявляет — const float Radius = FMath::Min(BoxExtent.Size(), ChaosDebugDraw_SingleActorMaxRadius);
340             Записывает в RegionOfInterestOrigin значение Origin
341             Записывает в RegionOfInterestRadius значение Radius
348     Вызывает FDebugDrawQueue::GetInstance().SetRegionOfInterest(RegionOfInterestOrigin, RegionOfInterestRadius)
349     Вызывает FDebugDrawQueue::GetInstance().SetMaxCost(ChaosDebugDraw_MaxElements)
353     Объявляет — const bool bIsPaused = World->IsPaused();
354     Если (!bIsPaused)
356       Вызывает FDebugDrawQueue::GetInstance().ExtractAllElements(DrawCommands)
358       Вызывает DebugDrawChaos(GetOwner(), DrawCommands, World->IsPaused())
```

<a id="sym-1418391"></a>

## UChaosDebugDrawComponent::BindWorldDelegates

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosDebugDrawComponent.cpp, строка 364 · function

```
void UChaosDebugDrawComponent::BindWorldDelegates()
```

AST · строки 364–369

```
366 Ветка препроцессора — #if CHAOS_DEBUG_DRAW
367   Вызывает FWorldDelegates::OnPostWorldInitialization.AddStatic(&HandlePostWorldInitialization)
```

<a id="sym-1418392"></a>

## UChaosDebugDrawComponent::HandlePostWorldInitialization

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosDebugDrawComponent.cpp, строка 371 · function

```
void UChaosDebugDrawComponent::HandlePostWorldInitialization(UWorld * World,const UWorld::InitializationValues)
```

AST · строки 371–379

```
373 Ветка препроцессора — #if CHAOS_DEBUG_DRAW
374   Если ((World != nullptr) && !IsRunningCommandlet() && !World->IsPreviewWorld())
376     Вызывает CreateDebugDrawActor(World)
```

<a id="sym-1418393"></a>

## UChaosDebugDrawComponent::CreateDebugDrawActor

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosDebugDrawComponent.cpp, строка 381 · function

```
void UChaosDebugDrawComponent::CreateDebugDrawActor(UWorld * World)
```

AST · строки 381–422

```
383 Ветка препроцессора — #if CHAOS_DEBUG_DRAW
384   Если ((World->GetNetMode() != ENetMode::NM_Client) && (World->GetNetMode() != ENetMode::NM_Standalone))
385     Завершает вызов без значения
387   Объявляет — static FName NAME_ChaosDebugDrawActor = "ChaosDebugDrawActor";
389   Объявляет — FActorSpawnParameters Params;
390   Записывает в Params.Name значение NAME_ChaosDebugDrawActor
391   Записывает в Params.ObjectFlags значение Params.ObjectFlags | RF_Transient
393   Ветка препроцессора — #if WITH_EDITOR
394     Записывает в Params.bHideFromSceneOutliner значение true
398     Если (!World->IsGameWorld())
400       Цикл — for (TObjectIterator<UChaosDebugDrawComponent> It; It; ++It)
402         Объявляет — const AActor* Actor = It->GetOwner();
403         Если (Actor != nullptr && Actor->GetFName()== NAME_ChaosDebugDrawActor && Actor->GetWorld() == World)
405           Завершает вызов без значения
411   Объявляет — AActor* Actor = World->SpawnActor<AActor>(FVector::ZeroVector, FRotator::ZeroRotator, Params);
413   Объявляет — UChaosDebugDrawComponent* Comp = NewObject<UChaosDebugDrawComponent>(Actor);
414   Вызывает Actor->AddInstanceComponent(Comp)
415   Вызывает Comp->RegisterComponent()
419   Вызывает Chaos::FDebugDrawQueue::GetInstance().SetMaxCost(ChaosDebugDraw_MaxElements)
420   Вызывает Chaos::FDebugDrawQueue::GetInstance().SetRegionOfInterest(FVector::ZeroVector, ChaosDebugDraw_Radius)
```

<a id="sym-1418394"></a>

## CommandLifeTime

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosDebugDrawSubsystem.cpp, строка 36 · prototype

```
float CommandLifeTime(const float LifeTime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1418395"></a>

## DebugDrawChaosCommand

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosDebugDrawSubsystem.cpp, строка 37 · prototype

```
void DebugDrawChaosCommand(const UWorld * World,const Chaos::FLatentDrawCommand & Command)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 199](symbols-1419.md#sym-1418383)

<a id="sym-1418396"></a>

## VisLogChaosCommand

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosDebugDrawSubsystem.cpp, строка 38 · prototype

```
void VisLogChaosCommand(const AActor * Actor,const Chaos::FLatentDrawCommand & Command)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 210](symbols-1419.md#sym-1418383)

<a id="sym-1418397"></a>

## FChaosDDRenderer::FChaosDDRenderer

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosDebugDrawSubsystem.cpp, строка 53 · function

```
FChaosDDRenderer::FChaosDDRenderer(UWorld * InWorld,const FSphere3d & InDrawRegion,const int32 InRenderBudget)
```

AST · строки 53–62

```
54 Инициализирует — : World(InWorld) , DrawRegion(InDrawRegion) , RenderBudget(InRenderBudget) , RenderCost(0) , SphereSegments(8) , DepthPriority(10) , bIsServer(false)
61 Пустое тело функции.
```

<a id="sym-1418398"></a>

## FChaosDDRenderer::IsServer

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosDebugDrawSubsystem.cpp, строка 64 · function

```
bool FChaosDDRenderer::IsServer() const
```

AST · строки 64–67

```
66 Возвращает bIsServer
```

<a id="sym-1418399"></a>

## FChaosDDRenderer::SetIsServer

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosDebugDrawSubsystem.cpp, строка 69 · function

```
void FChaosDDRenderer::SetIsServer(const bool bInIsServer)
```

Выполняет присваивание bIsServer из bInIsServer. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 69–72

```
71 Записывает в bIsServer значение bInIsServer
```

<a id="sym-1418400"></a>

## FChaosDDRenderer::GetDrawRegion

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosDebugDrawSubsystem.cpp, строка 74 · function

```
FSphere3d FChaosDDRenderer::GetDrawRegion() const
```

AST · строки 74–77

```
76 Возвращает DrawRegion
```

<a id="sym-1418401"></a>

## FChaosDDRenderer::GetRenderCost

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosDebugDrawSubsystem.cpp, строка 79 · function

```
int32 FChaosDDRenderer::GetRenderCost() const
```

AST · строки 79–82

```
81 Возвращает RenderCost
```

<a id="sym-1418402"></a>

## FChaosDDRenderer::GetRenderBudget

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosDebugDrawSubsystem.cpp, строка 84 · function

```
int32 FChaosDDRenderer::GetRenderBudget() const
```

AST · строки 84–87

```
86 Возвращает RenderBudget
```

<a id="sym-1418403"></a>

## FChaosDDRenderer::WasRenderBudgetExceeded

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosDebugDrawSubsystem.cpp, строка 89 · function

```
bool FChaosDDRenderer::WasRenderBudgetExceeded() const
```

AST · строки 89–92

```
91 Возвращает (RenderCost > RenderBudget) && (RenderBudget > 0)
```

<a id="sym-1418404"></a>

## FChaosDDRenderer::IsInDrawRegion

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosDebugDrawSubsystem.cpp, строка 94 · function

```
bool FChaosDDRenderer::IsInDrawRegion(const FBox3d & Bounds) const
```

AST · строки 94–98

```
96 Объявляет — const double DistanceSq = Bounds.ComputeSquaredDistanceToPoint(DrawRegion.Center);
97 Возвращает DistanceSq <= FMath::Square(DrawRegion.W)
```

<a id="sym-1418405"></a>

## FChaosDDRenderer::RenderPoint

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosDebugDrawSubsystem.cpp, строка 100 · function

```
void FChaosDDRenderer::RenderPoint(const FVector3d & Position,const FColor & Color,float PointSize,float Lifetime)
```

AST · строки 100–109

```
102 Объявляет — constexpr int32 Cost = 1;
103 Объявляет — const FBox3d Bounds = FBox3d(Position, Position);
105 Если (IsInDrawRegion(Bounds) && TryAddToCost(Cost))
107   Вызывает DrawDebugPoint(World, Position, PointSize, Color, false, CommandLifeTime(Lifetime), DepthPriority)
```

<a id="sym-1418406"></a>

## FChaosDDRenderer::RenderLine

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosDebugDrawSubsystem.cpp, строка 111 · function

```
void FChaosDDRenderer::RenderLine(const FVector3d & A,const FVector3d & B,const FColor & Color,float LineThickness,float Lifetime)
```

AST · строки 111–120

```
113 Объявляет — constexpr int32 Cost = 1;
114 Объявляет — const FBox3d Bounds = FBox3d(FVector3d::Min(A, B), FVector3d::Max(A, B));
116 Если (IsInDrawRegion(Bounds) && TryAddToCost(Cost))
118   Вызывает DrawDebugLine(World, A, B, Color, false, CommandLifeTime(Lifetime), DepthPriority, LineThickness)
```

<a id="sym-1418407"></a>

## FChaosDDRenderer::RenderArrow

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosDebugDrawSubsystem.cpp, строка 122 · function

```
void FChaosDDRenderer::RenderArrow(const FVector3d & A,const FVector3d & B,float ArrowSize,const FColor & Color,float LineThickness,float Lifetime)
```

AST · строки 122–131

```
124 Объявляет — constexpr int32 Cost = 3;
125 Объявляет — const FBox3d Bounds = FBox3d(FVector3d::Min(A, B), FVector3d::Max(A, B));
127 Если (IsInDrawRegion(Bounds) && TryAddToCost(Cost))
129   Вызывает DrawDebugDirectionalArrow(World, A, B, ArrowSize, Color, false, CommandLifeTime(Lifetime), DepthPriority, LineThickness)
```

<a id="sym-1418408"></a>

## FChaosDDRenderer::RenderCircle

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosDebugDrawSubsystem.cpp, строка 133 · function

```
void FChaosDDRenderer::RenderCircle(const FVector3d & Center,const FMatrix & Axes,float Radius,const FColor & Color,float LineThickness,float Lifetime)
```

AST · строки 133–144

```
135 Объявляет — constexpr int32 Cost = 8;
136 Объявляет — const FBox3d Bounds = FBox3d(Center - FVector3d(Radius), Center + FVector3d(Radius));
138 Если (IsInDrawRegion(Bounds) && TryAddToCost(Cost))
140   Объявляет — FMatrix M = Axes;
141   Вызывает M.SetOrigin(Center)
142   Вызывает DrawDebugCircle(World, M, Radius, SphereSegments, Color, false, CommandLifeTime(Lifetime), DepthPriority, LineThickness, false)
```

<a id="sym-1418409"></a>

## FChaosDDRenderer::RenderSphere

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosDebugDrawSubsystem.cpp, строка 146 · function

```
void FChaosDDRenderer::RenderSphere(const FVector3d & Center,float Radius,const FColor & Color,float LineThickness,float Lifetime)
```

AST · строки 146–155

```
148 Объявляет — constexpr int32 Cost = 16;
149 Объявляет — const FBox3d Bounds = FBox3d(Center - FVector3d(Radius), Center + FVector3d(Radius));
151 Если (IsInDrawRegion(Bounds) && TryAddToCost(Cost))
153   Вызывает DrawDebugSphere(World, Center, Radius, SphereSegments, Color, false, CommandLifeTime(Lifetime), DepthPriority, LineThickness)
```

<a id="sym-1418410"></a>

## FChaosDDRenderer::RenderCapsule

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosDebugDrawSubsystem.cpp, строка 157 · function

```
void FChaosDDRenderer::RenderCapsule(const FVector3d & Center,const FQuat4d & Rotation,float HalfHeight,float Radius,const FColor & Color,float LineThickness,float Lifetime)
```

AST · строки 157–169

```
159 Объявляет — constexpr int32 Cost = 16;
160 Объявляет — const FVector3d EndOffset = HalfHeight * (Rotation * FVector3d::UnitZ());
161 Объявляет — const FVector3d A = Center - EndOffset;
162 Объявляет — const FVector3d B = Center + EndOffset;
163 Объявляет — const FBox3d Bounds = FBox3d(FVector3d::Min(A, B), FVector3d::Max(A, B));
165 Если (IsInDrawRegion(Bounds) && TryAddToCost(Cost))
167   Вызывает DrawDebugCapsule(World, Center, HalfHeight, Radius, Rotation, Color, false, CommandLifeTime(Lifetime), DepthPriority, LineThickness)
```

<a id="sym-1418411"></a>

## FChaosDDRenderer::RenderBox

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosDebugDrawSubsystem.cpp, строка 171 · function

```
void FChaosDDRenderer::RenderBox(const FVector3d & Position,const FQuat4d & Rotation,const FVector3d & Size,const FColor & Color,float LineThickness,float Lifetime)
```

AST · строки 171–180

```
173 Объявляет — constexpr int32 Cost = 12;
174 Объявляет — const FBox3d Bounds = FBox3d(-0.5 * Size, 0.5 * Size).TransformBy(FTransform(Rotation, Position));
176 Если (IsInDrawRegion(Bounds) && TryAddToCost(Cost))
178   Вызывает DrawDebugBox(World, Position, Size, Rotation, Color, false, CommandLifeTime(Lifetime), DepthPriority, LineThickness)
```

<a id="sym-1418412"></a>

## FChaosDDRenderer::RenderTriangle

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosDebugDrawSubsystem.cpp, строка 182 · function

```
void FChaosDDRenderer::RenderTriangle(const FVector3d & A,const FVector3d & B,const FVector3d & C,const FColor & Color,float LineThickness,float Lifetime)
```

AST · строки 182–193

```
184 Объявляет — constexpr int32 Cost = 3;
185 Объявляет — const FBox3d Bounds = FBox3d(FVector3d::Min3(A, B, C), FVector3d::Max3(A, B, C));
187 Если (IsInDrawRegion(Bounds) && TryAddToCost(Cost))
189   Вызывает DrawDebugLine(World, A, B, Color, false, CommandLifeTime(Lifetime), DepthPriority, LineThickness)
190   Вызывает DrawDebugLine(World, B, C, Color, false, CommandLifeTime(Lifetime), DepthPriority, LineThickness)
191   Вызывает DrawDebugLine(World, C, A, Color, false, CommandLifeTime(Lifetime), DepthPriority, LineThickness)
```

<a id="sym-1418413"></a>

## FChaosDDRenderer::RenderString

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosDebugDrawSubsystem.cpp, строка 195 · function

```
void FChaosDDRenderer::RenderString(const FVector3d & TextLocation,const FString & Text,const FColor & Color,float FontScale,bool bDrawShadow,float Lifetime)
```

AST · строки 195–204

```
197 Объявляет — constexpr int32 Cost = 10;
198 Объявляет — const FBox3d Bounds = FBox3d(TextLocation, TextLocation);
200 Если (IsInDrawRegion(Bounds) && TryAddToCost(Cost))
202   Вызывает DrawDebugString(World, TextLocation, Text, nullptr, Color, CommandLifeTime(Lifetime), bDrawShadow, FontScale)
```

<a id="sym-1418414"></a>

## FChaosDDRenderer::RenderLatentCommand

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosDebugDrawSubsystem.cpp, строка 206 · function

```
void FChaosDDRenderer::RenderLatentCommand(const Chaos::FLatentDrawCommand & Command)
```

AST · строки 206–220

```
209 Объявляет — const bool bDrawUe = bChaosDebugDraw_DrawMode != 1;
210 Если (bDrawUe)
212   Вызывает DebugDrawChaosCommand(World, Command)
215 Объявляет — const bool bDrawVisLog = bChaosDebugDraw_DrawMode != 0;
216 Если (bDrawVisLog)
218   Вызывает VisLogChaosCommand(Command.TestBaseActor, Command)
```

<a id="sym-1418415"></a>

## FChaosDDRenderer::TryAddToCost

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosDebugDrawSubsystem.cpp, строка 223 · function

```
bool FChaosDDRenderer::TryAddToCost(int32 InCost)
```

AST · строки 223–235

```
225 Обновляет RenderCost операцией += с InCost
228 Если ((RenderCost <= RenderBudget) || (RenderBudget == 0))
230   Обновляет RenderCost операцией += с InCost
231   Возвращает true
234 Возвращает false
```

<a id="sym-1418416"></a>

## FChaosDDWorldManager::Get

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosDebugDrawSubsystem.cpp, строка 251 · function

```
FChaosDDWorldManager & FChaosDDWorldManager::Get()
```

Границы Ctags · строки 251–255

```
253 Объявляет — static FChaosDDWorldManager SManager;
254 Возвращает SManager
```

<a id="sym-1418417"></a>

## FChaosDDWorldManager::SetServerDebugDrawScene

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosDebugDrawSubsystem.cpp, строка 257 · function

```
void FChaosDDWorldManager::SetServerDebugDrawScene(const ChaosDD::Private::FChaosDDScenePtr & InServerScene)
```

AST · строки 257–261

```
259 Объявляет — FScopeLock Lock(&SceneCS);
260 Записывает в CDDServerScene значение InServerScene
```

<a id="sym-1418418"></a>

## FChaosDDWorldManager::GetServerDebugDrawScene

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosDebugDrawSubsystem.cpp, строка 263 · function

```
const ChaosDD::Private::FChaosDDScenePtr & FChaosDDWorldManager::GetServerDebugDrawScene() const
```

Границы Ctags · строки 263–267

```
265 Объявляет — FScopeLock Lock(&SceneCS);
266 Возвращает CDDServerScene
```

<a id="sym-1418419"></a>

## UChaosDebugDrawSubsystem::ShouldCreateSubsystem

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosDebugDrawSubsystem.cpp, строка 279 · function

```
bool UChaosDebugDrawSubsystem::ShouldCreateSubsystem(UObject * Outer) const
```

AST · строки 279–302

```
281 Ветка препроцессора — #if CHAOS_DEBUG_DRAW
282   Если (UWorld* World = Cast<UWorld>(Outer))
284     Объявляет — const bool bIsWorldTypeSupported = World->IsPreviewWorld() ? Chaos::CVars::bChaosDebugDraw_PreviewWorldsEnabled : true;
285     Объявляет — const bool bCreateDebugDraw = !IsRunningCommandlet() && bIsWorldTypeSupported;
287     Если (bCreateDebugDraw)
289       Вызывает UE_LOGFMT(LogChaosDD, Log, "Creating Chaos Debug Draw Scene for world {0}",World->GetName())
291     Иначе
293       Вызывает UE_LOGFMT(LogChaosDD, Verbose, "Not creating Chaos Debug Draw Scene for world {0}", World->GetName())
296     Возвращает bCreateDebugDraw
298   Возвращает Super::ShouldCreateSubsystem(Outer)
299   Ветка препроцессора — #else
300     Возвращает false
```

<a id="sym-1418420"></a>

## UChaosDebugDrawSubsystem::PostInitialize

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosDebugDrawSubsystem.cpp, строка 304 · function

```
void UChaosDebugDrawSubsystem::PostInitialize()
```

AST · строки 304–333

```
306 Вызывает Super::PostInitialize()
308 Ветка препроцессора — #if CHAOS_DEBUG_DRAW
309   Если (UWorld* World = GetWorld())
311     Объявляет — const bool bIsServer = World->IsNetMode(NM_DedicatedServer);
314     Объявляет — const FString DDSceneName = FString::Format(TEXT("{0} {1}"), { World->GetName(), bIsServer ? TEXT("Server") : TEXT("Client") });
315     Записывает в CDDScene значение MakeShared<ChaosDD::Private::FChaosDDScene>(DDSceneName, bIsServer)
318     Объявляет — const FString DDTimelineName = FString::Format(TEXT("{0} {1} {2}"), { World->GetName(), bIsServer ? TEXT("Server") : TEXT("Client"), TEXT("Game Frame") });
319     Записывает в CDDWorldTimeline значение CDDScene->CreateTimeline(DDTimelineName)
322     Если (World->GetPhysicsScene() != nullptr)
324       Вызывает World->GetPhysicsScene()->SetDebugDrawScene(CDDScene)
327     Если (bIsServer)
329       Вызывает FChaosDDWorldManager::Get().SetServerDebugDrawScene(CDDScene)
```

<a id="sym-1418421"></a>

## UChaosDebugDrawSubsystem::Deinitialize

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosDebugDrawSubsystem.cpp, строка 335 · function

```
void UChaosDebugDrawSubsystem::Deinitialize()
```

AST · строки 335–348

```
337 Ветка препроцессора — #if CHAOS_DEBUG_DRAW
338   Если (UWorld* World = GetWorld())
340     Если (CDDScene.IsValid() && CDDScene->IsServer())
342       Вызывает FChaosDDWorldManager::Get().SetServerDebugDrawScene({})
347 Вызывает Super::Deinitialize()
```

<a id="sym-1418422"></a>

## UChaosDebugDrawSubsystem::Startup

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosDebugDrawSubsystem.cpp, строка 350 · function

```
void UChaosDebugDrawSubsystem::Startup()
```

AST · строки 350–358

```
352 Ветка препроцессора — #if CHAOS_DEBUG_DRAW
353   Вызывает UE_LOGFMT(LogChaosDD, Log, "Chaos Debug Draw Startup")
355   Записывает в OnTickWorldStartDelegate значение FWorldDelegates::OnWorldPreActorTick.AddStatic(&StaticOnWorldTickStart)
356   Записывает в OnTickWorldEndDelegate значение FWorldDelegates::OnWorldPostActorTick.AddStatic(&StaticOnWorldTickEnd)
```

<a id="sym-1418423"></a>

## UChaosDebugDrawSubsystem::Shutdown

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosDebugDrawSubsystem.cpp, строка 360 · function

```
void UChaosDebugDrawSubsystem::Shutdown()
```

AST · строки 360–368

```
362 Ветка препроцессора — #if CHAOS_DEBUG_DRAW
363   Вызывает UE_LOGFMT(LogChaosDD, Log, "Chaos Debug Draw Shutdown")
365   Вызывает FWorldDelegates::OnWorldPreActorTick.Remove(OnTickWorldStartDelegate)
366   Вызывает FWorldDelegates::OnWorldPostActorTick.Remove(OnTickWorldEndDelegate)
```

<a id="sym-1418424"></a>

## UChaosDebugDrawSubsystem::OnWorldTickStart

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosDebugDrawSubsystem.cpp, строка 373 · function

```
void UChaosDebugDrawSubsystem::OnWorldTickStart(ELevelTick TickType,float Dt)
```

AST · строки 373–382

```
375 Если (UWorld* World = GetWorld())
378   Вызывает ChaosDD::Private::FChaosDDContext::SetIsDebugDrawEnabled(bChaosDebugDraw_Enabled)
380   Вызывает CDDWorldTimelineContext.BeginFrame(CDDWorldTimeline, World->GetTimeSeconds(), Dt)
```

<a id="sym-1418425"></a>

## UChaosDebugDrawSubsystem::OnWorldTickEnd

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosDebugDrawSubsystem.cpp, строка 384 · function

```
void UChaosDebugDrawSubsystem::OnWorldTickEnd(ELevelTick TickType,float Dt)
```

AST · строки 384–399

```
386 Если (UWorld* World = GetWorld())
388   Вызывает CDDWorldTimelineContext.EndFrame()
390   Если (CDDScene.IsValid())
392     Вызывает CDDScene->SetCommandBudget(ChaosDebugDraw_MaxElements)
395   Вызывает UpdateDrawRegion()
397   Вызывает RenderScene()
```

<a id="sym-1418426"></a>

## UChaosDebugDrawSubsystem::UpdateDrawRegion

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosDebugDrawSubsystem.cpp, строка 401 · function

```
void UChaosDebugDrawSubsystem::UpdateDrawRegion()
```

AST · строки 401–481

```
403 Если (UWorld* World = GetWorld())
405   Вызывает CDDWorldTimelineContext.EndFrame()
407   Если (CDDScene.IsValid())
409     Объявляет — FSphere3d DrawRegion = CDDScene->GetDrawRegion();
413     Если (!bChaosDebugDraw_SingleActor)
415       Записывает в DrawRegion.W значение ChaosDebugDraw_Radius
416       Если (World->ViewLocationsRenderedLastFrame.Num() > 0)
418         Записывает в DrawRegion.Center значение World->ViewLocationsRenderedLastFrame[0]
421     Иначе
423       Объявляет — FVector CamLoc = FVector::ZeroVector;
424       Объявляет — FVector CamLook = FVector::XAxisVector;
425       Объявляет — AActor* PlayerPawnActor = nullptr;
426       Объявляет — bool bHaveCamera = false;
430       Если (const APlayerController* Controller = GEngine->GetFirstLocalPlayerController(World))
432         Объявляет — FRotator CamRot;
433         Вызывает Controller->GetPlayerViewPoint(CamLoc, CamRot)
434         Записывает в CamLook значение CamRot.Vector()
435         Записывает в PlayerPawnActor значение Controller->GetPawn<AActor>()
436         Записывает в bHaveCamera значение true
440       Если (World->CachedViewInfoRenderedLastFrame.Num() > 0)
443         Объявляет — FMatrix ViewToWorld = World->CachedViewInfoRenderedLastFrame[0].ViewToWorld;
444         Объявляет — FMatrix ViewRot = FRotationMatrix::MakeFromX(ViewToWorld.GetUnitAxis(EAxis::Z));
445         Записывает в CamLoc значение ViewToWorld.GetOrigin()
446         Записывает в CamLook значение ViewToWorld.GetUnitAxis(EAxis::Z)
447         Записывает в bHaveCamera значение true
450       Если (bHaveCamera)
452         Объявляет — FVector TraceStart = CamLoc;
453         Объявляет — FVector TraceEnd = CamLoc + CamLook * ChaosDebugDraw_SingleActorTraceLength;
455         Объявляет — FHitResult HitResult(ForceInit);
456         Объявляет — FCollisionQueryParams TraceParams(SCENE_QUERY_STAT(ChaosDebugVisibilityTrace), true, PlayerPawnActor);
457         Объявляет — bool bHit = World->LineTraceSingleByChannel(HitResult, TraceStart, TraceEnd, ECC_Visibility, TraceParams);
458         Если (bHit && HitResult.GetActor() != nullptr)
460           Объявляет — FVector Origin, BoxExtent;
461           Вызывает HitResult.GetActor()->GetActorBounds(true, Origin, BoxExtent)
462           Объявляет — const float Radius = FMath::Min(BoxExtent.Size(), ChaosDebugDraw_SingleActorMaxRadius);
463           Записывает в DrawRegion.Center значение Origin
464           Записывает в DrawRegion.W значение Radius
469     Вызывает CDDScene->SetDrawRegion(DrawRegion)
473     Объявляет — ChaosDD::Private::FChaosDDScenePtr ServerScene = FChaosDDWorldManager::Get().GetServerDebugDrawScene();
474     Если (ServerScene.IsValid())
476       Вызывает ServerScene->SetDrawRegion(DrawRegion)
477       Вызывает ServerScene->SetCommandBudget(ChaosDebugDraw_MaxElements)
```

<a id="sym-1418427"></a>

## UChaosDebugDrawSubsystem::RenderScene

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosDebugDrawSubsystem.cpp, строка 483 · function

```
void UChaosDebugDrawSubsystem::RenderScene()
```

AST · строки 483–517

```
485 Если (UWorld* World = GetWorld())
487   Если (CDDScene.IsValid() && !CDDScene->IsServer())
489     Если (!World->IsPaused())
492       Объявляет — FChaosDDRenderer Renderer = FChaosDDRenderer(World, CDDScene->GetDrawRegion(), CDDScene->GetCommandBudget());
497       Вызывает RenderFrame(Renderer, ChaosDD::Private::FChaosDDContext::ExtractGlobalFrame())
500       Вызывает RenderScene(Renderer, CDDScene)
504       Вызывает Renderer.SetIsServer(true)
505       Вызывает RenderScene(Renderer, FChaosDDWorldManager::Get().GetServerDebugDrawScene())
506       Вызывает Renderer.SetIsServer(false)
508       Если (Renderer.WasRenderBudgetExceeded())
510         Объявляет — constexpr int32 MsgId = 86421358;
511         Объявляет — const FString Msg = FString::Format(TEXT("Debug Draw Render Budget Exceeded for {0} [{1} / {2}]"), { CDDScene->GetName(), Renderer.GetRenderCost(), Renderer.GetRenderBudget()});
512         Вызывает GEngine->AddOnScreenDebugMessage(MsgId, 1.0f, FColor::Red, *Msg)
```

<a id="sym-1418428"></a>

## UChaosDebugDrawSubsystem::RenderScene

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosDebugDrawSubsystem.cpp, строка 519 · function

```
void UChaosDebugDrawSubsystem::RenderScene(FChaosDDRenderer & Renderer,const ChaosDD::Private::FChaosDDScenePtr & Scene)
```

AST · строки 519–536

```
521 Если (Scene.IsValid() && Scene->IsRenderEnabled())
523   Объявляет — TArray<ChaosDD::Private::FChaosDDFramePtr> Frames = Scene->GetLatestFrames();
524   Перебор — for (const ChaosDD::Private::FChaosDDFramePtr& Frame : Frames)
526     Вызывает RenderFrame(Renderer, Frame)
528     Если (Frame->WasCommandBudgetExceeded())
530       Объявляет — constexpr int32 MsgId = 86421357;
531       Объявляет — const FString Msg = FString::Format(TEXT("Debug Draw Capture Budget Exceeded for {0} [{1} / {2}]"), { Frame->GetTimeline()->GetName(), Frame->GetCommandCost(), Frame->GetCommandBudget() });
532       Вызывает GEngine->AddOnScreenDebugMessage(MsgId, 1.0f, FColor::Red, *Msg)
```

<a id="sym-1418429"></a>

## UChaosDebugDrawSubsystem::RenderFrame

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosDebugDrawSubsystem.cpp, строка 539 · function

```
void UChaosDebugDrawSubsystem::RenderFrame(FChaosDDRenderer & Renderer,const ChaosDD::Private::FChaosDDFramePtr & Frame)
```

AST · строки 539–561

```
541 Объявляет — const bool bDebugDrawEnabled = ChaosDD::Private::FChaosDDContext::IsDebugDrawEnabled();
543 Если (bDebugDrawEnabled && Frame.IsValid() && (Frame->GetNumCommands() + Frame->GetNumLatentCommands() > 0))
545   Вызывает UE_LOGFMT(LogChaosDD, VeryVerbose, "Render {0} {1}+{2} Commands", Frame->GetName(), Frame->GetNumCommands(), Frame->GetNumLatentCommands())
548   Вызывает Frame->VisitLatentCommands( [&Renderer](const Chaos::FLatentDrawCommand& Command) { Renderer.RenderLatentCommand(Command); })
555   Вызывает Frame->VisitCommands( [&Renderer](const ChaosDD::Private::FChaosDDCommand& Command) { Command(Renderer); })
```

<a id="sym-1418430"></a>

## UChaosDebugDrawSubsystem::RenderFrame::__anon212b5ded0102

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosDebugDrawSubsystem.cpp, строка 550 · function

```
UChaosDebugDrawSubsystem::RenderFrame::__anon212b5ded0102(const Chaos::FLatentDrawCommand& Command)
```

Лямбда AST · строки 550–552

```
549 Захват лямбды — [&Renderer]
551 Вызывает Renderer.RenderLatentCommand(Command)
```

<a id="sym-1418431"></a>

## UChaosDebugDrawSubsystem::RenderFrame::__anon212b5ded0202

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosDebugDrawSubsystem.cpp, строка 557 · function

```
UChaosDebugDrawSubsystem::RenderFrame::__anon212b5ded0202(const ChaosDD::Private::FChaosDDCommand& Command)
```

Лямбда AST · строки 557–559

```
556 Захват лямбды — [&Renderer]
558 Вызывает Command(Renderer)
```

<a id="sym-1418432"></a>

## UChaosDebugDrawSubsystem::StaticOnWorldTickStart

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosDebugDrawSubsystem.cpp, строка 564 · function

```
void UChaosDebugDrawSubsystem::StaticOnWorldTickStart(UWorld * World,ELevelTick TickType,float Dt)
```

AST · строки 564–570

```
566 Если (UChaosDebugDrawSubsystem* CDDSystem = World->GetSubsystem<UChaosDebugDrawSubsystem>())
568   Вызывает CDDSystem->OnWorldTickStart(TickType, Dt)
```

<a id="sym-1418433"></a>

## UChaosDebugDrawSubsystem::StaticOnWorldTickEnd

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosDebugDrawSubsystem.cpp, строка 572 · function

```
void UChaosDebugDrawSubsystem::StaticOnWorldTickEnd(UWorld * World,ELevelTick TickType,float Dt)
```

AST с фрагментами · строки 572–580

```
574 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UChaosDebugDrawSubsystem::StaticOnWorldTickEnd)
576 Если (UChaosDebugDrawSubsystem* CDDSystem = World->GetSubsystem<UChaosDebugDrawSubsystem>())
578   Вызывает CDDSystem->OnWorldTickEnd(TickType, Dt)
```

<a id="sym-1418434"></a>

## UChaosEventListenerComponent::UChaosEventListenerComponent

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosEventListenerComponent.cpp, строка 9 · function

```
UChaosEventListenerComponent::UChaosEventListenerComponent()
```

AST · строки 9–14

```
11 Записывает в PrimaryComponentTick.bCanEverTick значение true
12 Вызывает PrimaryComponentTick.SetTickFunctionEnable(true)
13 Записывает в PrimaryComponentTick.TickGroup значение TG_PostPhysics
```

<a id="sym-1418435"></a>

## UChaosEventListenerComponent::TickComponent

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosEventListenerComponent.cpp, строка 16 · function

```
void UChaosEventListenerComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

Передаёт управление Super::TickComponent с аргументами DeltaTime, TickType, ThisTickFunction. Сам вызов записан как отдельная инструкция.

AST · строки 16–19

```
18 Вызывает Super::TickComponent(DeltaTime, TickType, ThisTickFunction)
```

<a id="sym-1418436"></a>

## UChaosGameplayEventDispatcher::UChaosGameplayEventDispatcher

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosGameplayEventDispatcher.cpp, строка 23 · function

```
UChaosGameplayEventDispatcher::UChaosGameplayEventDispatcher()
```

AST · строки 23–29

```
25 Записывает в PrimaryComponentTick.bCanEverTick значение false
26 Записывает в PrimaryComponentTick.bStartWithTickEnabled значение false
27 Записывает в PrimaryComponentTick.bAllowTickOnDedicatedServer значение false
28 Вызывает PrimaryComponentTick.SetTickFunctionEnable(false)
```

<a id="sym-1418437"></a>

## UChaosGameplayEventDispatcher::OnRegister

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosGameplayEventDispatcher.cpp, строка 31 · function

```
void UChaosGameplayEventDispatcher::OnRegister()
```

AST · строки 31–37

```
33 Вызывает Super::OnRegister()
35 Вызывает UnregisterChaosEvents()
36 Вызывает RegisterChaosEvents()
```

<a id="sym-1418438"></a>

## UChaosGameplayEventDispatcher::OnUnregister

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosGameplayEventDispatcher.cpp, строка 40 · function

```
void UChaosGameplayEventDispatcher::OnUnregister()
```

AST · строки 40–44

```
42 Вызывает UnregisterChaosEvents()
43 Вызывает Super::OnUnregister()
```

<a id="sym-1418439"></a>

## DispatchPendingBreakEvents

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosGameplayEventDispatcher.cpp, строка 47 · function

```
void DispatchPendingBreakEvents(TArray<FChaosBreakEvent> const & Events,TMap<TObjectPtr<UPrimitiveComponent>,FBreakEventCallbackWrapper> const & Registrations)
```

AST · строки 47–60

```
49 Перебор — for (FChaosBreakEvent const& E : Events)
51   Если (E.Component)
53     Объявляет — const FBreakEventCallbackWrapper* const Callback = Registrations.Find(E.Component);
54     Если (Callback)
56       Вызывает Callback->BreakEventCallback(E)
```

<a id="sym-1418440"></a>

## DispatchPendingRemovalEvents

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosGameplayEventDispatcher.cpp, строка 62 · function

```
void DispatchPendingRemovalEvents(TArray<FChaosRemovalEvent> const & Events,TMap<TObjectPtr<UPrimitiveComponent>,FRemovalEventCallbackWrapper> const & Registrations)
```

AST · строки 62–75

```
64 Перебор — for (FChaosRemovalEvent const& E : Events)
66   Если (E.Component)
68     Объявляет — const FRemovalEventCallbackWrapper* const Callback = Registrations.Find(E.Component);
69     Если (Callback)
71       Вызывает Callback->RemovalEventCallback(E)
```

<a id="sym-1418441"></a>

## DispatchPendingCrumblingEvents

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosGameplayEventDispatcher.cpp, строка 77 · function

```
void DispatchPendingCrumblingEvents(TArray<FChaosCrumblingEvent> const & Events,TMap<TObjectPtr<UPrimitiveComponent>,FCrumblingEventCallbackWrapper> const & Registrations)
```

AST · строки 77–89

```
79 Перебор — for (FChaosCrumblingEvent const& E : Events)
81   Если (E.Component)
83     Если (const FCrumblingEventCallbackWrapper* const Callback = Registrations.Find(E.Component))
85       Вызывает Callback->CrumblingEventCallback(E)
```

<a id="sym-1418442"></a>

## SetCollisionInfoFromComp

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosGameplayEventDispatcher.cpp, строка 91 · function

```
void SetCollisionInfoFromComp(FRigidBodyCollisionInfo & Info,UPrimitiveComponent * Comp)
```

AST · строки 91–109

```
93 Если (Comp)
95   Записывает в Info.Component значение Comp
96   Записывает в Info.Actor значение Comp->GetOwner()
98   Объявляет — const FBodyInstance* const BodyInst = Comp->GetBodyInstance();
99   Записывает в Info.BodyIndex значение BodyInst ? BodyInst->InstanceBodyIndex : INDEX_NONE
100   Записывает в Info.BoneName значение BodyInst && BodyInst->BodySetup.IsValid() ? BodyInst->BodySetup->BoneName : NAME_None
102 Иначе
104   Записывает в Info.Component значение nullptr
105   Записывает в Info.Actor значение nullptr
106   Записывает в Info.BodyIndex значение INDEX_NONE
107   Записывает в Info.BoneName значение NAME_None
```

<a id="sym-1418443"></a>

## UChaosGameplayEventDispatcher::GetPendingCollisionForContactPair

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosGameplayEventDispatcher.cpp, строка 111 · function

```
FCollisionNotifyInfo & UChaosGameplayEventDispatcher::GetPendingCollisionForContactPair(const void * P0,const void * P1,bool & bNewEntry)
```

Границы Ctags · строки 111–126

```
113 Объявляет — const FUniqueContactPairKey Key = { P0, P1 };
114 Объявляет — const int32* PendingNotifyIdx = ContactPairToPendingNotifyMap.Find(Key);
115 Если (PendingNotifyIdx)
118   Записывает в bNewEntry значение false
119   Возвращает PendingCollisionNotifies[*PendingNotifyIdx]
123 Записывает в bNewEntry значение true
124 Объявляет — int32 NewIdx = PendingCollisionNotifies.AddZeroed();
125 Возвращает PendingCollisionNotifies[NewIdx]
```

<a id="sym-1418444"></a>

## UChaosGameplayEventDispatcher::GetPendingChaosCollisionForContactPair

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosGameplayEventDispatcher.cpp, строка 128 · function

```
FChaosPendingCollisionNotify & UChaosGameplayEventDispatcher::GetPendingChaosCollisionForContactPair(const void * P0,const void * P1,bool & bNewEntry)
```

Границы Ctags · строки 128–143

```
130 Объявляет — const FUniqueContactPairKey Key = { P0, P1 };
131 Объявляет — const int32* PendingNotifyIdx = ContactPairToPendingChaosNotifyMap.Find(Key);
132 Если (PendingNotifyIdx)
135   Записывает в bNewEntry значение false
136   Возвращает PendingChaosCollisionNotifies[*PendingNotifyIdx]
140 Записывает в bNewEntry значение true
141 Объявляет — int32 NewIdx = PendingChaosCollisionNotifies.AddZeroed();
142 Возвращает PendingChaosCollisionNotifies[NewIdx]
```

<a id="sym-1418445"></a>

## UChaosGameplayEventDispatcher::DispatchPendingCollisionNotifies

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosGameplayEventDispatcher.cpp, строка 145 · function

```
void UChaosGameplayEventDispatcher::DispatchPendingCollisionNotifies()
```

AST · строки 145–183

```
147 Объявляет — UWorld const* const OwningWorld = GetWorld();
150 Если (OwningWorld != nullptr && OwningWorld->PhysicsCollisionHandler != nullptr)
152   Вызывает OwningWorld->PhysicsCollisionHandler->HandlePhysicsCollisions_AssumesLocked(PendingCollisionNotifies)
156 Перебор — for (FCollisionNotifyInfo& NotifyInfo : PendingCollisionNotifies)
160   Если (NotifyInfo.bCallEvent0 && /*NotifyInfo.IsValidForNotify() && */ NotifyInfo.Info0.Actor.IsValid())
162     Вызывает NotifyInfo.Info0.Actor->DispatchPhysicsCollisionHit(NotifyInfo.Info0, NotifyInfo.Info1, NotifyInfo.RigidCollisionData)
168 Перебор — for (FChaosPendingCollisionNotify& NotifyInfo : PendingChaosCollisionNotifies)
170   Перебор — for (UObject* Obj : NotifyInfo.NotifyRecipients)
172     Объявляет — IChaosNotifyHandlerInterface* const Handler = Cast< IChaosNotifyHandlerInterface>(Obj);
173     Вызывает ensure(Handler)
174     Если (Handler)
176       Вызывает Handler->HandlePhysicsCollision(NotifyInfo.CollisionInfo)
181 Вызывает PendingCollisionNotifies.Reset()
182 Вызывает PendingChaosCollisionNotifies.Reset()
```

<a id="sym-1418446"></a>

## UChaosGameplayEventDispatcher::RegisterForCollisionEvents

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosGameplayEventDispatcher.cpp, строка 185 · function

```
void UChaosGameplayEventDispatcher::RegisterForCollisionEvents(UPrimitiveComponent * ComponentToListenTo,UObject * ObjectToNotify)
```

AST · строки 185–201

```
187 Объявляет — FChaosHandlerSet& HandlerSet = CollisionEventRegistrations.FindOrAdd(ComponentToListenTo);
189 Если (IChaosNotifyHandlerInterface* ChaosHandler = Cast<IChaosNotifyHandlerInterface>(ObjectToNotify))
191   Вызывает HandlerSet.ChaosHandlers.Add(ObjectToNotify)
195 Если (ObjectToNotify == ComponentToListenTo)
197   Записывает в HandlerSet.bLegacyComponentNotify значение true
```

<a id="sym-1418447"></a>

## UChaosGameplayEventDispatcher::UnRegisterForCollisionEvents

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosGameplayEventDispatcher.cpp, строка 203 · function

```
void UChaosGameplayEventDispatcher::UnRegisterForCollisionEvents(UPrimitiveComponent * ComponentToListenTo,UObject * ObjectToNotify)
```

AST · строки 203–221

```
205 Объявляет — FChaosHandlerSet* HandlerSet = CollisionEventRegistrations.Find(ComponentToListenTo);
206 Если (HandlerSet)
208   Вызывает HandlerSet->ChaosHandlers.Remove(ObjectToNotify)
210   Если (ObjectToNotify == ComponentToListenTo)
212     Записывает в HandlerSet->bLegacyComponentNotify значение false
215   Если ((HandlerSet->ChaosHandlers.Num() == 0) && (HandlerSet->bLegacyComponentNotify == false))
218     Вызывает CollisionEventRegistrations.Remove(ComponentToListenTo)
```

<a id="sym-1418448"></a>

## UChaosGameplayEventDispatcher::RegisterForBreakEvents

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosGameplayEventDispatcher.cpp, строка 223 · function

```
void UChaosGameplayEventDispatcher::RegisterForBreakEvents(UPrimitiveComponent * Component,FOnBreakEventCallback InFunc)
```

AST · строки 223–230

```
225 Если (Component)
227   Объявляет — FBreakEventCallbackWrapper F = { InFunc };
228   Вызывает BreakEventRegistrations.Add(Component, F)
```

<a id="sym-1418449"></a>

## UChaosGameplayEventDispatcher::UnRegisterForBreakEvents

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosGameplayEventDispatcher.cpp, строка 232 · function

```
void UChaosGameplayEventDispatcher::UnRegisterForBreakEvents(UPrimitiveComponent * Component)
```

AST · строки 232–238

```
234 Если (Component)
236   Вызывает BreakEventRegistrations.Remove(Component)
```

<a id="sym-1418450"></a>

## UChaosGameplayEventDispatcher::RegisterForRemovalEvents

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosGameplayEventDispatcher.cpp, строка 240 · function

```
void UChaosGameplayEventDispatcher::RegisterForRemovalEvents(UPrimitiveComponent * Component,FOnRemovalEventCallback InFunc)
```

AST · строки 240–247

```
242 Если (Component)
244   Объявляет — FRemovalEventCallbackWrapper F = { InFunc };
245   Вызывает RemovalEventRegistrations.Add(Component, F)
```

<a id="sym-1418451"></a>

## UChaosGameplayEventDispatcher::UnRegisterForRemovalEvents

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosGameplayEventDispatcher.cpp, строка 249 · function

```
void UChaosGameplayEventDispatcher::UnRegisterForRemovalEvents(UPrimitiveComponent * Component)
```

AST · строки 249–255

```
251 Если (Component)
253   Вызывает RemovalEventRegistrations.Remove(Component)
```

<a id="sym-1418452"></a>

## UChaosGameplayEventDispatcher::RegisterForCrumblingEvents

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosGameplayEventDispatcher.cpp, строка 257 · function

```
void UChaosGameplayEventDispatcher::RegisterForCrumblingEvents(UPrimitiveComponent * Component,FOnCrumblingEventCallback InFunc)
```

AST · строки 257–264

```
259 Если (Component)
261   Объявляет — FCrumblingEventCallbackWrapper F = { InFunc };
262   Вызывает CrumblingEventRegistrations.Add(Component, F)
```

<a id="sym-1418453"></a>

## UChaosGameplayEventDispatcher::UnRegisterForCrumblingEvents

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosGameplayEventDispatcher.cpp, строка 266 · function

```
void UChaosGameplayEventDispatcher::UnRegisterForCrumblingEvents(UPrimitiveComponent * Component)
```

AST · строки 266–272

```
268 Если (Component)
270   Вызывает CrumblingEventRegistrations.Remove(Component)
```

<a id="sym-1418454"></a>

## UChaosGameplayEventDispatcher::RegisterChaosEvents

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosGameplayEventDispatcher.cpp, строка 274 · function

```
void UChaosGameplayEventDispatcher::RegisterChaosEvents()
```

AST · строки 274–287

```
276 Если (FPhysScene* Scene = GetWorld()->GetPhysicsScene())
278   Если (Chaos::FPhysicsSolver* Solver = Scene->GetSolver())
280     Объявляет — Chaos::FEventManager* EventManager = Solver->GetEventManager();
281     Вызывает EventManager->RegisterHandler<Chaos::FCollisionEventData>(Chaos::EEventType::Collision, this, &UChaosGameplayEventDispatcher::HandleCollisionEvents, &UChaosGameplayEventDispatcher::GetInterestedProxyOwnersForCollisionEvents)
282     Вызывает EventManager->RegisterHandler<Chaos::FBreakingEventData>(Chaos::EEventType::Breaking, this, &UChaosGameplayEventDispatcher::HandleBreakingEvents, &UChaosGameplayEventDispatcher::GetInterestedProxyOwnersForBreakingEvents)
283     Вызывает EventManager->RegisterHandler<Chaos::FRemovalEventData>(Chaos::EEventType::Removal, this, &UChaosGameplayEventDispatcher::HandleRemovalEvents, &UChaosGameplayEventDispatcher::GetInterestedProxyOwnersForRemovalEvents)
284     Вызывает EventManager->RegisterHandler<Chaos::FCrumblingEventData>(Chaos::EEventType::Crumbling, this, &UChaosGameplayEventDispatcher::HandleCrumblingEvents, &UChaosGameplayEventDispatcher::GetInterestedProxyOwnersForCrumblingEvents)
```

<a id="sym-1418455"></a>

## UChaosGameplayEventDispatcher::UnregisterChaosEvents

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosGameplayEventDispatcher.cpp, строка 289 · function

```
void UChaosGameplayEventDispatcher::UnregisterChaosEvents()
```

AST · строки 289–306

```
291 Если (GetWorld())
293   Если (FPhysScene* Scene = GetWorld()->GetPhysicsScene())
295     Если (Chaos::FPhysicsSolver* Solver = Scene->GetSolver())
297       Объявляет — Chaos::FEventManager* EventManager = Solver->GetEventManager();
298       Вызывает EventManager->UnregisterHandler(Chaos::EEventType::Collision, this)
299       Вызывает EventManager->UnregisterHandler(Chaos::EEventType::Breaking, this)
300       Вызывает EventManager->UnregisterHandler(Chaos::EEventType::Sleeping, this)
301       Вызывает EventManager->UnregisterHandler(Chaos::EEventType::Removal, this)
302       Вызывает EventManager->UnregisterHandler(Chaos::EEventType::Crumbling, this)
```

<a id="sym-1418456"></a>

## UChaosGameplayEventDispatcher::FillPhysicsProxy

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosGameplayEventDispatcher.cpp, строка 309 · function

```
void UChaosGameplayEventDispatcher::FillPhysicsProxy(FPhysScene_Chaos & Scene,TArray<UObject * > & Result,EventIterator & It)
```

AST · строки 309–321

```
311 Объявляет — UPrimitiveComponent* const Comp0 = Cast<UPrimitiveComponent>(It.Key());
312 Объявляет — const TArray<IPhysicsProxyBase*>* PhysicsProxyArray = Scene.GetOwnedPhysicsProxies(Comp0);
314 Если (PhysicsProxyArray)
316   Перебор — for (IPhysicsProxyBase* PhysicsProxy0 : *PhysicsProxyArray)
318     Вызывает Result.AddUnique(PhysicsProxy0->GetOwner())
```

<a id="sym-1418457"></a>

## UChaosGameplayEventDispatcher::GetInterestedProxyOwnersForCollisionEvents

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosGameplayEventDispatcher.cpp, строка 324 · function

```
TArray<UObject * > UChaosGameplayEventDispatcher::GetInterestedProxyOwnersForCollisionEvents()
```

AST · строки 324–341

```
326 Если ((GetWorld() == nullptr) || (GetWorld()->GetPhysicsScene() == nullptr))
328   Возвращает {}
331 Объявляет — TArray<UObject*> Result;
332 Объявляет — FPhysScene_Chaos& Scene = *(GetWorld()->GetPhysicsScene());
335 Цикл — for (decltype(CollisionEventRegistrations)::TIterator It(CollisionEventRegistrations); It; ++It)
337   Вызывает FillPhysicsProxy(Scene, Result, It)
340 Возвращает Result
```

<a id="sym-1418458"></a>

## UChaosGameplayEventDispatcher::GetInterestedProxyOwnersForBreakingEvents

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosGameplayEventDispatcher.cpp, строка 343 · function

```
TArray<UObject * > UChaosGameplayEventDispatcher::GetInterestedProxyOwnersForBreakingEvents()
```

AST · строки 343–361

```
345 Если ((GetWorld() == nullptr) || (GetWorld()->GetPhysicsScene() == nullptr))
347   Возвращает {}
350 Объявляет — TArray<UObject*> Result;
352 Объявляет — FPhysScene_Chaos& Scene = *(GetWorld()->GetPhysicsScene());
355 Цикл — for (decltype(BreakEventRegistrations)::TIterator It(BreakEventRegistrations); It; ++It)
357   Вызывает FillPhysicsProxy(Scene, Result, It)
360 Возвращает Result
```

<a id="sym-1418459"></a>

## UChaosGameplayEventDispatcher::GetInterestedProxyOwnersForRemovalEvents

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosGameplayEventDispatcher.cpp, строка 363 · function

```
TArray<UObject * > UChaosGameplayEventDispatcher::GetInterestedProxyOwnersForRemovalEvents()
```

AST · строки 363–380

```
365 Если ((GetWorld() == nullptr) || (GetWorld()->GetPhysicsScene() == nullptr))
367   Возвращает {}
370 Объявляет — TArray<UObject*> Result;
371 Объявляет — FPhysScene_Chaos& Scene = *(GetWorld()->GetPhysicsScene());
374 Цикл — for (decltype(RemovalEventRegistrations)::TIterator It(RemovalEventRegistrations); It; ++It)
376   Вызывает FillPhysicsProxy(Scene, Result, It)
379 Возвращает Result
```

<a id="sym-1418460"></a>

## UChaosGameplayEventDispatcher::GetInterestedProxyOwnersForCrumblingEvents

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosGameplayEventDispatcher.cpp, строка 382 · function

```
TArray<UObject * > UChaosGameplayEventDispatcher::GetInterestedProxyOwnersForCrumblingEvents()
```

AST · строки 382–399

```
384 Если ((GetWorld() == nullptr) || (GetWorld()->GetPhysicsScene() == nullptr))
386   Возвращает {}
389 Объявляет — TArray<UObject*> Result;
390 Объявляет — FPhysScene_Chaos& Scene = *(GetWorld()->GetPhysicsScene());
393 Цикл — for (decltype(CrumblingEventRegistrations)::TIterator It(CrumblingEventRegistrations); It; ++It)
395   Вызывает FillPhysicsProxy(Scene, Result, It)
398 Возвращает Result
```

<a id="sym-1418461"></a>

## UChaosGameplayEventDispatcher::HandleCollisionEvents

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosGameplayEventDispatcher.cpp, строка 401 · function

```
void UChaosGameplayEventDispatcher::HandleCollisionEvents(const Chaos::FCollisionEventData & Event)
```

AST · строки 401–567

```
404 Вызывает SCOPE_CYCLE_COUNTER(STAT_DispatchCollisionEvents)
406 Если ((GetWorld() == nullptr) || (GetWorld()->GetPhysicsScene() == nullptr))
408   Завершает вызов без значения
411 Объявляет — FPhysScene_Chaos& Scene = *(GetWorld()->GetPhysicsScene());
413 Вызывает PendingChaosCollisionNotifies.Reset()
414 Вызывает ContactPairToPendingNotifyMap.Reset()
417 Объявляет — TMap<IPhysicsProxyBase*, TArray<int32>> const& PhysicsProxyToCollisionIndicesMap = Event.PhysicsProxyToCollisionIndices.PhysicsProxyToIndicesMap;
418 Объявляет — Chaos::FCollisionDataArray const& CollisionData = Event.CollisionData.AllCollisionsArray;
420 Объявляет — int32 NumCollisions = CollisionData.Num();
421 Если (NumCollisions > 0)
426   Цикл — for (decltype(CollisionEventRegistrations)::TIterator It(CollisionEventRegistrations); It; ++It)
428     Объявляет — const FChaosHandlerSet& HandlerSet = It.Value();
430     Объявляет — UPrimitiveComponent* Comp0 = Cast<UPrimitiveComponent>(It.Key());
431     Объявляет — const TArray<IPhysicsProxyBase*>* PhysicsProxyArray = Scene.GetOwnedPhysicsProxies(Comp0);
433     Если (PhysicsProxyArray)
435       Перебор — for (IPhysicsProxyBase* PhysicsProxy0 : *PhysicsProxyArray)
437         Объявляет — TArray<int32> const* const CollisionIndices = PhysicsProxyToCollisionIndicesMap.Find(PhysicsProxy0);
438         Если (CollisionIndices)
440           Объявляет — const int32 NumCollisionIndices = CollisionIndices->Num();
442           Если (NumCollisionIndices == 0)
444             Переходит к следующей итерации — continue;
447           Цикл — for(int32 Index = 0; Index < NumCollisionIndices; ++Index)
449             Объявляет — int32 EncodedCollisionIdx = (*CollisionIndices)[Index];
451             Объявляет — bool bSwapOrder;
452             Объявляет — int32 CollisionIdx = Chaos::FEventManager::DecodeCollisionIndex(EncodedCollisionIdx, bSwapOrder);
454             Объявляет — Chaos::FCollidingData const& CollisionDataItem = CollisionData[CollisionIdx];
456             Объявляет — IPhysicsProxyBase* PhysicsProxy1 = CollisionDataItem.Proxy2 ? CollisionDataItem.Proxy2: PhysicsProxy0;
458             Если (bSwapOrder)
460               Записывает в PhysicsProxy1 значение CollisionDataItem.Proxy1
461               Записывает в PhysicsProxy0 значение CollisionDataItem.Proxy2
465             Если (Scene.GetOwningComponent<UPrimitiveComponent>(PhysicsProxy0) == nullptr || Scene.GetOwningComponent<UPrimitiveComponent>(PhysicsProxy1) == nullptr)
467               Переходит к следующей итерации — continue;
471             Объявляет — bool bNewEntry = false;
472             Объявляет — FCollisionNotifyInfo& NotifyInfo = GetPendingCollisionForContactPair(PhysicsProxy0, PhysicsProxy1, bNewEntry);
475             Объявляет — const FVector NormalImpulse = FVector::DotProduct(CollisionDataItem.AccumulatedImpulse, CollisionDataItem.Normal) * CollisionDataItem.Normal;
476             Объявляет — const FVector FrictionImpulse = FVector(CollisionDataItem.AccumulatedImpulse) - NormalImpulse;
477             Обновляет NotifyInfo.RigidCollisionData.TotalNormalImpulse операцией += с NormalImpulse
478             Обновляет NotifyInfo.RigidCollisionData.TotalFrictionImpulse операцией += с FrictionImpulse
480             Если (bNewEntry)
482               Объявляет — UPrimitiveComponent* const Comp1 = Scene.GetOwningComponent<UPrimitiveComponent>(PhysicsProxy1);
483               Если (bSwapOrder)
485                 Записывает в Comp0 значение Scene.GetOwningComponent<UPrimitiveComponent>(PhysicsProxy0)
489               Записывает в NotifyInfo.bCallEvent0 значение true
493               Вызывает SetCollisionInfoFromComp(NotifyInfo.Info0, Comp0)
494               Вызывает SetCollisionInfoFromComp(NotifyInfo.Info1, Comp1)
496               Объявляет — FRigidBodyContactInfo& NewContact = NotifyInfo.RigidCollisionData.ContactInfos.AddZeroed_GetRef();
497               Записывает в NewContact.ContactNormal значение CollisionDataItem.Normal
498               Записывает в NewContact.ContactPosition значение CollisionDataItem.Location
499               Записывает в NewContact.ContactPenetration значение CollisionDataItem.PenetrationDepth
502               Если (bSwapOrder)
504                 Вызывает NotifyInfo.RigidCollisionData.SwapContactOrders()
509             Если (HandlerSet.ChaosHandlers.Num() > 0)
511               Объявляет — bool bNewEntry = false;
512               Объявляет — FChaosPendingCollisionNotify& ChaosNotifyInfo = GetPendingChaosCollisionForContactPair(PhysicsProxy0, PhysicsProxy1, bNewEntry);
515               Обновляет ChaosNotifyInfo.CollisionInfo.AccumulatedImpulse операцией += с CollisionDataItem.AccumulatedImpulse
517               Если (bNewEntry)
519                 Объявляет — UPrimitiveComponent* const Comp1 = Scene.GetOwningComponent<UPrimitiveComponent>(PhysicsProxy1);
520                 Если (bSwapOrder)
522                   Записывает в Comp0 значение Scene.GetOwningComponent<UPrimitiveComponent>(PhysicsProxy0)
526                 Записывает в ChaosNotifyInfo.CollisionInfo.Component значение Comp0
527                 Записывает в ChaosNotifyInfo.CollisionInfo.OtherComponent значение Comp1
528                 Записывает в ChaosNotifyInfo.CollisionInfo.Location значение CollisionDataItem.Location
529                 Записывает в ChaosNotifyInfo.NotifyRecipients значение HandlerSet.ChaosHandlers
531                 Если (bSwapOrder)
533                   Записывает в ChaosNotifyInfo.CollisionInfo.AccumulatedImpulse значение -CollisionDataItem.AccumulatedImpulse
534                   Записывает в ChaosNotifyInfo.CollisionInfo.Normal значение -CollisionDataItem.Normal
536                   Записывает в ChaosNotifyInfo.CollisionInfo.Velocity значение CollisionDataItem.Velocity2
537                   Записывает в ChaosNotifyInfo.CollisionInfo.OtherVelocity значение CollisionDataItem.Velocity1
538                   Записывает в ChaosNotifyInfo.CollisionInfo.AngularVelocity значение CollisionDataItem.AngularVelocity2
539                   Записывает в ChaosNotifyInfo.CollisionInfo.OtherAngularVelocity значение CollisionDataItem.AngularVelocity1
540                   Записывает в ChaosNotifyInfo.CollisionInfo.Mass значение CollisionDataItem.Mass2
541                   Записывает в ChaosNotifyInfo.CollisionInfo.OtherMass значение CollisionDataItem.Mass1
543                 Иначе
545                   Записывает в ChaosNotifyInfo.CollisionInfo.AccumulatedImpulse значение CollisionDataItem.AccumulatedImpulse
546                   Записывает в ChaosNotifyInfo.CollisionInfo.Normal значение CollisionDataItem.Normal
548                   Записывает в ChaosNotifyInfo.CollisionInfo.Velocity значение CollisionDataItem.Velocity1
549                   Записывает в ChaosNotifyInfo.CollisionInfo.OtherVelocity значение CollisionDataItem.Velocity2
550                   Записывает в ChaosNotifyInfo.CollisionInfo.AngularVelocity значение CollisionDataItem.AngularVelocity1
551                   Записывает в ChaosNotifyInfo.CollisionInfo.OtherAngularVelocity значение CollisionDataItem.AngularVelocity2
552                   Записывает в ChaosNotifyInfo.CollisionInfo.Mass значение CollisionDataItem.Mass1
553                   Записывает в ChaosNotifyInfo.CollisionInfo.OtherMass значение CollisionDataItem.Mass2
566 Вызывает DispatchPendingCollisionNotifies()
```

<a id="sym-1418462"></a>

## UChaosGameplayEventDispatcher::HandleBreakingEvents

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosGameplayEventDispatcher.cpp, строка 569 · function

```
void UChaosGameplayEventDispatcher::HandleBreakingEvents(const Chaos::FBreakingEventData & Event)
```

AST · строки 569–608

```
571 Вызывает SCOPE_CYCLE_COUNTER(STAT_DispatchBreakEvents)
575 Объявляет — TArray<FChaosBreakEvent> PendingBreakEvents;
577 Объявляет — const float BreakingDataTimestamp = Event.BreakingData.TimeCreated;
578 Если (BreakingDataTimestamp > LastBreakingDataTime)
580   Записывает в LastBreakingDataTime значение BreakingDataTimestamp
582   Объявляет — const Chaos::FBreakingDataArray& BreakingDataArray = Event.BreakingData.AllBreakingsArray;
585   Объявляет — const int32 NumBreaks = BreakingDataArray.Num();
586   Если (NumBreaks > 0)
588     Объявляет — const FPhysScene& Scene = *(GetWorld()->GetPhysicsScene());
590     Перебор — for (const Chaos::FBreakingData& BreakingData : BreakingDataArray)
592       Если ((BreakingData.EmitterFlag & Chaos::EventEmitterFlag::OwnDispatcher) && BreakingData.Proxy)
594         Объявляет — UPrimitiveComponent* const PrimComp = Scene.GetOwningComponent<UPrimitiveComponent>(BreakingData.Proxy);
595         Если (PrimComp)
598           Объявляет — FChaosBreakEvent& BreakEvent = PendingBreakEvents.Emplace_GetRef(BreakingData);
599           Записывает в BreakEvent.Component значение PrimComp
604     Вызывает DispatchPendingBreakEvents(PendingBreakEvents, BreakEventRegistrations)
```

<a id="sym-1418463"></a>

## UChaosGameplayEventDispatcher::HandleSleepingEvents

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosGameplayEventDispatcher.cpp, строка 610 · function

```
void UChaosGameplayEventDispatcher::HandleSleepingEvents(const Chaos::FSleepingEventData & SleepingData)
```

AST · строки 610–633

```
612 Объявляет — const FPhysScene& Scene = *(GetWorld()->GetPhysicsScene());
614 Объявляет — const Chaos::FSleepingDataArray& SleepingArray = SleepingData.SleepingData;
616 Перебор — for (const Chaos::FSleepingData& SleepData : SleepingArray)
618   Объявляет — ESleepEvent WakeSleepEvent = SleepData.Sleeping ? ESleepEvent::SET_Sleep : ESleepEvent::SET_Wakeup;
619   Если (UPrimitiveComponent* PrimitiveComponent = Scene.GetOwningComponent<UPrimitiveComponent>(SleepData.Proxy))
621     Объявляет — FName BoneName = NAME_None;
622     Если (FBodyInstance* BodyInstance = Scene.GetBodyInstanceFromProxy(SleepData.Proxy))
624       Записывает в BoneName значение BodyInstance->BodySetup->BoneName
627     Если (PrimitiveComponent->ShouldDispatchWakeEvents(BoneName))
629       Вызывает PrimitiveComponent->DispatchWakeEvents(WakeSleepEvent, BoneName)
```

<a id="sym-1418464"></a>

## UChaosGameplayEventDispatcher::HandleRemovalEvents

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosGameplayEventDispatcher.cpp, строка 635 · function

```
void UChaosGameplayEventDispatcher::HandleRemovalEvents(const Chaos::FRemovalEventData & Event)
```

AST · строки 635–673

```
639 Объявляет — TArray<FChaosRemovalEvent> PendingRemovalEvents;
641 Объявляет — const float RemovalDataTimestamp = Event.RemovalData.TimeCreated;
642 Если (RemovalDataTimestamp > LastRemovalDataTime)
644   Записывает в LastRemovalDataTime значение RemovalDataTimestamp
646   Объявляет — Chaos::FRemovalDataArray const& RemovalData = Event.RemovalData.AllRemovalArray;
648   Объявляет — const int32 NumRemovals = RemovalData.Num();
649   Если (NumRemovals > 0)
651     Объявляет — const FPhysScene& Scene = *(GetWorld()->GetPhysicsScene());
653     Перебор — for (Chaos::FRemovalData const& RemovalDataItem : RemovalData)
655       Если (RemovalDataItem.Proxy)
657         Объявляет — UPrimitiveComponent* const PrimComp = Scene.GetOwningComponent<UPrimitiveComponent>(RemovalDataItem.Proxy);
658         Если (PrimComp && RemovalEventRegistrations.Contains(PrimComp))
661           Объявляет — FChaosRemovalEvent& RemovalEvent = PendingRemovalEvents.AddZeroed_GetRef();
662           Записывает в RemovalEvent.Component значение PrimComp
663           Записывает в RemovalEvent.Location значение RemovalDataItem.Location
664           Записывает в RemovalEvent.Mass значение RemovalDataItem.Mass
669     Вызывает DispatchPendingRemovalEvents(PendingRemovalEvents, RemovalEventRegistrations)
```

<a id="sym-1418465"></a>

## UChaosGameplayEventDispatcher::HandleCrumblingEvents

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosGameplayEventDispatcher.cpp, строка 675 · function

```
void UChaosGameplayEventDispatcher::HandleCrumblingEvents(const Chaos::FCrumblingEventData & Event)
```

AST · строки 675–717

```
677 Вызывает SCOPE_CYCLE_COUNTER(STAT_DispatchCrumblingEvents)
681 Объявляет — const float CrumblingDataTimestamp = Event.CrumblingData.TimeCreated;
682 Если (CrumblingDataTimestamp > LastCrumblingDataTime)
684   Записывает в LastCrumblingDataTime значение CrumblingDataTimestamp
686   Объявляет — Chaos::FCrumblingDataArray const& BreakingData = Event.CrumblingData.AllCrumblingsArray;
688   Объявляет — const FPhysScene& Scene = *(GetWorld()->GetPhysicsScene());
691   Объявляет — TArray<FChaosCrumblingEvent> PendingCrumblingEvent;
692   Перебор — for (const Chaos::FCrumblingData& CrumblingDataItem : Event.CrumblingData.AllCrumblingsArray)
694     Если ((CrumblingDataItem.EmitterFlag & Chaos::EventEmitterFlag::OwnDispatcher) && CrumblingDataItem.Proxy)
696       Если (UPrimitiveComponent* const PrimComp = Scene.GetOwningComponent<UPrimitiveComponent>(CrumblingDataItem.Proxy))
699         Объявляет — FChaosCrumblingEvent& CrumblingEvent = PendingCrumblingEvent.AddZeroed_GetRef();
700         Записывает в CrumblingEvent.Component значение PrimComp
701         Записывает в CrumblingEvent.Location значение CrumblingDataItem.Location
702         Записывает в CrumblingEvent.Orientation значение CrumblingDataItem.Orientation
703         Записывает в CrumblingEvent.LinearVelocity значение CrumblingDataItem.LinearVelocity
704         Записывает в CrumblingEvent.AngularVelocity значение CrumblingDataItem.AngularVelocity
705         Записывает в CrumblingEvent.Mass значение static_cast<float>(CrumblingDataItem.Mass)
706         Записывает в CrumblingEvent.LocalBounds значение FBox(CrumblingDataItem.LocalBounds.Min(), CrumblingDataItem.LocalBounds.Max())
707         Записывает в CrumblingEvent.Children значение CrumblingDataItem.Children
711   Если (PendingCrumblingEvent.Num() > 0)
713     Вызывает DispatchPendingCrumblingEvents(PendingCrumblingEvent, CrumblingEventRegistrations)
```

<a id="sym-1418466"></a>

## UChaosNotifyHandlerInterface::UChaosNotifyHandlerInterface

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosNotifyHandlerInterface.cpp, строка 8 · function

```
UChaosNotifyHandlerInterface::UChaosNotifyHandlerInterface(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–11

```
9 Инициализирует — : Super(ObjectInitializer)
10 Пустое тело функции.
```

<a id="sym-1418467"></a>

## IChaosNotifyHandlerInterface::HandlePhysicsCollision

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosNotifyHandlerInterface.cpp, строка 13 · function

```
void IChaosNotifyHandlerInterface::HandlePhysicsCollision(const FChaosPhysicsCollisionInfo & CollisionInfo)
```

AST · строки 13–20

```
16 Вызывает NotifyPhysicsCollision(CollisionInfo)
19 Вызывает DispatchChaosPhysicsCollisionBlueprintEvents(CollisionInfo)
```

<a id="sym-1418468"></a>

## UChaosSolverEngineBlueprintLibrary::ConvertPhysicsCollisionToHitResult

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosNotifyHandlerInterface.cpp, строка 22 · function

```
FHitResult UChaosSolverEngineBlueprintLibrary::ConvertPhysicsCollisionToHitResult(const FChaosPhysicsCollisionInfo & PhysicsCollision)
```

AST · строки 22–36

```
24 Объявляет — FHitResult Hit(0.f);
26 Записывает в Hit.Component значение PhysicsCollision.OtherComponent
27 Записывает в Hit.HitObjectHandle значение FActorInstanceHandle(Hit.Component.IsValid() ? Hit.Component->GetOwner() : nullptr)
28 Записывает в Hit.bBlockingHit значение true
29 Записывает в Hit.Normal значение PhysicsCollision.Normal
30 Записывает в Hit.ImpactNormal значение PhysicsCollision.Normal
31 Записывает в Hit.Location значение PhysicsCollision.Location
32 Записывает в Hit.ImpactPoint значение PhysicsCollision.Location
35 Возвращает Hit
```

<a id="sym-1418469"></a>

## FChaosPhysicsCollisionInfo::FChaosPhysicsCollisionInfo

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosNotifyHandlerInterface.cpp, строка 38 · function

```
FChaosPhysicsCollisionInfo::FChaosPhysicsCollisionInfo()
```

AST · строки 38–52

```
39 Инициализирует — : Component(nullptr) , OtherComponent(nullptr) , Location(FVector::ZeroVector) , Normal(FVector::ZeroVector) , AccumulatedImpulse(FVector::ZeroVector) , Velocity(FVector::ZeroVector) , OtherVelocity(FVector::ZeroVector) , AngularVelocity(FVector::ZeroVector) , OtherAngularVelocity(FVector::ZeroVector) , Mass(0.0f) , OtherMass(0.0f)
50 Пустое тело функции.
```

<a id="sym-1418470"></a>

## UChaosSolver::UChaosSolver

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosSolver.cpp, строка 7 · function

```
UChaosSolver::UChaosSolver(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–11

```
8 Инициализирует — : UObject(ObjectInitializer)
10 Вызывает check(ObjectInitializer.GetClass() == GetClass())
```

<a id="sym-1418471"></a>

## FChaosSolverActorConsoleObjects::FChaosSolverActorConsoleObjects

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosSolverActor.cpp, строка 34 · function

```
FChaosSolverActorConsoleObjects::FChaosSolverActorConsoleObjects()
```

AST · строки 34–56

```
35 Инициализирует — : ConsoleCommands()
39 Вызывает ConsoleCommands.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("p.Chaos.Solver.Pause"), TEXT("Debug pause the specified solver."), FConsoleCommandWithArgsDelegate::CreateRaw(this, &FChaosSolverActorConsoleObjects::Pause), ECVF_Cheat))
45 Вызывает ConsoleCommands.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("p.Chaos.Solver.Step"), TEXT("Debug step the specified solver."), FConsoleCommandWithArgsDelegate::CreateRaw(this, &FChaosSolverActorConsoleObjects::Step), ECVF_Cheat))
51 Вызывает ConsoleCommands.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("p.Chaos.Solver.Substep"), TEXT("Debug substep the specified solver."), FConsoleCommandWithArgsDelegate::CreateRaw(this, &FChaosSolverActorConsoleObjects::Substep), ECVF_Cheat))
```

<a id="sym-1418472"></a>

## FChaosSolverActorConsoleObjects::~FChaosSolverActorConsoleObjects

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosSolverActor.cpp, строка 58 · function

```
FChaosSolverActorConsoleObjects::~FChaosSolverActorConsoleObjects()
```

AST · строки 58–64

```
60 Перебор — for (IConsoleObject* ConsoleCommand: ConsoleCommands)
62   Вызывает IConsoleManager::Get().UnregisterConsoleObject(ConsoleCommand)
```

<a id="sym-1418473"></a>

## FChaosSolverActorConsoleObjects::AddSolver

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosSolverActor.cpp, строка 66 · function

```
void FChaosSolverActorConsoleObjects::AddSolver(const FString & Name,AChaosSolverActor * SolverActor)
```

Передаёт управление SolverActors.Add с аргументами Name, SolverActor. Сам вызов записан как отдельная инструкция.

AST · строки 66–66

```
66 Вызывает SolverActors.Add(Name, SolverActor)
```

<a id="sym-1418474"></a>

## FChaosSolverActorConsoleObjects::RemoveSolver

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosSolverActor.cpp, строка 67 · function

```
void FChaosSolverActorConsoleObjects::RemoveSolver(const FString & Name)
```

Передаёт управление SolverActors.Remove с аргументами Name. Сам вызов записан как отдельная инструкция.

AST · строки 67–67

```
67 Вызывает SolverActors.Remove(Name)
```

<a id="sym-1418475"></a>

## FChaosSolverActorConsoleObjects::Pause

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosSolverActor.cpp, строка 71 · function

```
void FChaosSolverActorConsoleObjects::Pause(const TArray<FString> & Args)
```

AST · строки 71–120

```
73 Объявляет — AChaosSolverActor* const* SolverActor;
74 Объявляет — Chaos::FPhysicsSolver* Solver;
75 Выбор ветви — switch (Args.Num())
77   Ветка default
78     Выходит из ближайшего цикла или switch — break;
79   Ветка 1
80     Если ((SolverActor = SolverActors.Find(Args[0])) != nullptr && (Solver = (*SolverActor)->GetSolver()) != nullptr)
83       Вызывает UE_LOGF(LogChaosDebug, Display, "%d", (*SolverActor)->ChaosDebugSubstepControl.bPause)
84       Завершает вызов без значения
86     Выходит из ближайшего цикла или switch — break;
87   Ветка 2
88     Если ((SolverActor = SolverActors.Find(Args[0])) != nullptr && (Solver = (*SolverActor)->GetSolver()) != nullptr)
91       Ветка препроцессора — #if TODO_REIMPLEMENT_DEBUG_SUBSTEP
92         Если (Args[1] == TEXT("0"))
94           Вызывает Solver->GetDebugSubstep().Enable(false)
95           Записывает в (*SolverActor)->ChaosDebugSubstepControl.bPause значение false
96           Ветка препроцессора — #if WITH_EDITOR
97             Вызывает (*SolverActor)->ChaosDebugSubstepControl.OnPauseChanged.ExecuteIfBound()
99           Завершает вызов без значения
101         Иначе
101           Если (Args[1] == TEXT("1"))
103             Вызывает Solver->GetDebugSubstep().Enable(true)
104             Записывает в (*SolverActor)->ChaosDebugSubstepControl.bPause значение true
105             Ветка препроцессора — #if WITH_EDITOR
106               Вызывает (*SolverActor)->ChaosDebugSubstepControl.OnPauseChanged.ExecuteIfBound()
108             Завершает вызов без значения
112     Выходит из ближайшего цикла или switch — break;
114 Вызывает UE_LOGF(LogChaosDebug, Display, "Invalid arguments.")
115 Вызывает UE_LOGF(LogChaosDebug, Display, "Usage:")
116 Вызывает UE_LOGF(LogChaosDebug, Display, "  p.Chaos.Solver.Pause [SolverName] [0|1|]")
117 Вызывает UE_LOGF(LogChaosDebug, Display, "  SolverName  The Id name of the solver as shown by p.Chaos.Solver.List")
118 Вызывает UE_LOGF(LogChaosDebug, Display, "  0|1|        Use either 0 to unpause, 1 to pause, or nothing to query")
119 Вызывает UE_LOGF(LogChaosDebug, Display, "Example: p.Chaos.Solver.Pause ChaosSolverActor_3 1")
```

<a id="sym-1418476"></a>

## FChaosSolverActorConsoleObjects::Step

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosSolverActor.cpp, строка 122 · function

```
void FChaosSolverActorConsoleObjects::Step(const TArray<FString> & Args)
```

AST · строки 122–146

```
124 Ветка препроцессора — #if TODO_REIMPLEMENT_DEBUG_SUBSTEP
125   Объявляет — AChaosSolverActor* const* SolverActor;
126   Объявляет — Chaos::FPhysicsSolver* Solver;
127   Выбор ветви — switch (Args.Num())
129     Ветка default
130       Выходит из ближайшего цикла или switch — break;
131     Ветка 1
132       Если ((SolverActor = SolverActors.Find(Args[0])) != nullptr && (Solver = (*SolverActor)->GetSolver()) != nullptr)
135         Вызывает Solver->GetDebugSubstep().ProgressToStep()
136         Завершает вызов без значения
138       Выходит из ближайшего цикла или switch — break;
140   Вызывает UE_LOGF(LogChaosDebug, Display, "Invalid arguments.")
141   Вызывает UE_LOGF(LogChaosDebug, Display, "Usage:")
142   Вызывает UE_LOGF(LogChaosDebug, Display, "  p.Chaos.Solver.Step [SolverName]")
143   Вызывает UE_LOGF(LogChaosDebug, Display, "  SolverName  The Id name of the solver as shown by p.Chaos.Solver.List")
144   Вызывает UE_LOGF(LogChaosDebug, Display, "Example: p.Chaos.Solver.Step ChaosSolverActor_3")
```

<a id="sym-1418477"></a>

## FChaosSolverActorConsoleObjects::Substep

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosSolverActor.cpp, строка 148 · function

```
void FChaosSolverActorConsoleObjects::Substep(const TArray<FString> & Args)
```

AST · строки 148–172

```
150 Ветка препроцессора — #if TODO_REIMPLEMENT_DEBUG_SUBSTEP
151   Объявляет — AChaosSolverActor* const* SolverActor;
152   Объявляет — Chaos::FPhysicsSolver* Solver;
153   Выбор ветви — switch (Args.Num())
155     Ветка default
156       Выходит из ближайшего цикла или switch — break;
157     Ветка 1
158       Если ((SolverActor = SolverActors.Find(Args[0])) != nullptr && (Solver = (*SolverActor)->GetSolver()) != nullptr)
161         Вызывает Solver->GetDebugSubstep().ProgressToSubstep()
162         Завершает вызов без значения
164       Выходит из ближайшего цикла или switch — break;
166   Вызывает UE_LOGF(LogChaosDebug, Display, "Invalid arguments.")
167   Вызывает UE_LOGF(LogChaosDebug, Display, "Usage:")
168   Вызывает UE_LOGF(LogChaosDebug, Display, "  p.Chaos.Solver.Substep [SolverName]")
169   Вызывает UE_LOGF(LogChaosDebug, Display, "  SolverName  The Id name of the solver as shown by p.Chaos.Solver.List")
170   Вызывает UE_LOGF(LogChaosDebug, Display, "Example: p.Chaos.Solver.Substep ChaosSolverActor_3")
```

<a id="sym-1418478"></a>

## FDataflowRigidSolverProxy::AdvanceSolverDatas

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosSolverActor.cpp, строка 181 · function

```
void FDataflowRigidSolverProxy::AdvanceSolverDatas(const float DeltaTime)
```

AST · строки 181–191

```
183 Если (Solver != nullptr)
185   Перебор — for(auto* PushData : PushDatas)
187     Объявляет — Chaos::FSolverTasksPTOnly SolverTask(*Solver, PushData);
188     Вызывает SolverTask.AdvanceSolver()
```

<a id="sym-1418479"></a>

## AChaosSolverActor::AChaosSolverActor

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosSolverActor.cpp, строка 193 · function

```
AChaosSolverActor::AChaosSolverActor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 193–264

```
194 Инициализирует — : Super(ObjectInitializer) , TimeStepMultiplier_DEPRECATED(1.f) , CollisionIterations_DEPRECATED(1) , PushOutIterations_DEPRECATED(3) , PushOutPairIterations_DEPRECATED(2) , ClusterConnectionFactor_DEPRECATED(1.0) , ClusterUnionConnectionType_DEPRECATED(EClusterConnectionTypeEnum::Chaos_DelaunayTriangulation) , DoGenerateCollisionData_DEPRECATED(true) , DoGenerateBreakingData_DEPRECATED(true) , DoGenerateTrailingData_DEPRECATED(true) , MassScale_DEPRECATED(1.f) , bHasFloor(true) , FloorHeight(0.f) , ChaosDebugSubstepControl() , PhysScene(nullptr) , RigidSolverProxy() , Proxy(nullptr)
212 Если (!HasAnyFlags(RF_ClassDefaultObject))
215   Записывает в PrimaryActorTick.TickGroup значение TG_PostPhysics
216   Записывает в PrimaryActorTick.bCanEverTick значение true
217   Записывает в PrimaryActorTick.bStartWithTickEnabled значение true
224 Операция — struct FConstructorStatics { // A helper class object we use to find target UTexture2D object in resource package ConstructorHelpers::FObjectFinderOptional<UTexture2D> SolverTextureObject; // Icon sprite category name FName ID_Solver; // Icon sprite display name FText NAME_Solver; FConstructorStatics() // Use helper class object to find the texture // "/Engine/EditorResources/S_Solver" is resource path : SolverTextureObject(TEXT("/Engine/EditorResources/S_Solver.S_Solver")) , ID_Solver(TEXT("Solver")) , NAME_Solver(NSLOCTEXT("SpriteCategory", "Solver", "Solver")) { } }
244 Объявляет — static FConstructorStatics ConstructorStatics;
247 Объявляет — USceneComponent* SceneComponent = ObjectInitializer.CreateDefaultSubobject<USceneComponent>(this, TEXT("SceneComp"));
248 Записывает в RootComponent значение SceneComponent
249 Записывает в RootComponent->Mobility значение EComponentMobility::Static
251 Ветка препроцессора — #if WITH_EDITORONLY_DATA
252   Записывает в SpriteComponent значение ObjectInitializer.CreateEditorOnlyDefaultSubobject<UBillboardComponent>(this, TEXT("Sprite"))
253   Если (SpriteComponent)
255     Записывает в SpriteComponent->Sprite значение ConstructorStatics.SolverTextureObject.Get()
256     Записывает в SpriteComponent->SpriteInfo.Category значение ConstructorStatics.ID_Solver
257     Записывает в SpriteComponent->SpriteInfo.DisplayName значение ConstructorStatics.NAME_Solver
258     Вызывает SpriteComponent->AttachToComponent(RootComponent, FAttachmentTransformRules::KeepRelativeTransform)
259     Записывает в SpriteComponent->Mobility значение EComponentMobility::Static
263 Записывает в GameplayEventDispatcherComponent значение ObjectInitializer.CreateDefaultSubobject<UChaosGameplayEventDispatcher>(this, TEXT("GameplayEventDispatcher"))
```

<a id="sym-1418480"></a>

## AChaosSolverActor::AChaosSolverActor::FConstructorStatics::FConstructorStatics

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosSolverActor.cpp, строка 235 · function

```
AChaosSolverActor::AChaosSolverActor::FConstructorStatics::FConstructorStatics()
```

AST · строки 235–242

```
238 Инициализирует — : SolverTextureObject(TEXT("/Engine/EditorResources/S_Solver.S_Solver")) , ID_Solver(TEXT("Solver")) , NAME_Solver(NSLOCTEXT("SpriteCategory", "Solver", "Solver"))
241 Пустое тело функции.
```

<a id="sym-1418481"></a>

## AChaosSolverActor::PreInitializeComponents

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosSolverActor.cpp, строка 266 · function

```
void AChaosSolverActor::PreInitializeComponents()
```

Передаёт управление Super::PreInitializeComponents без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 266–269

```
268 Вызывает Super::PreInitializeComponents()
```

<a id="sym-1418482"></a>

## AChaosSolverActor::ConditionalCreateSolver

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosSolverActor.cpp, строка 271 · function

```
void AChaosSolverActor::ConditionalCreateSolver()
```

AST с фрагментами · строки 271–287

```
273 Если (PhysScene)
275   Завершает вызов без значения
278 Если (!HasAnyFlags(RF_DefaultSubObject | RF_ArchetypeObject | RF_ClassDefaultObject))
280   Записывает в PhysScene значение MakeShareable(new FPhysScene_Chaos(this #if CHAOS_DEBUG_NAME , TEXT("Solver Actor Physics") #endif ))
285   Записывает в RigidSolverProxy.Solver значение PhysScene->GetSolver()
```

<a id="sym-1418483"></a>

## AChaosSolverActor::MigrateSolver

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosSolverActor.cpp, строка 289 · function

```
void AChaosSolverActor::MigrateSolver() const
```

AST · строки 289–309

```
291 Если (GetSolver())
293   Если (FChaosSolversModule* Module = FChaosSolversModule::GetModule())
295     Если (SimulationAsset.DataflowAsset)
297       Вызывает Module->MigrateSolver(GetSolver(), this)
298       Вызывает GetSolver()->SetStandaloneSolver(true)
300     Иначе
302       Вызывает Module->MigrateSolver(GetSolver(), GetWorld())
303       Вызывает GetSolver()->SetStandaloneSolver(false)
308 Вызывает PhysScene->SetOwningWorld(GetWorld())
```

<a id="sym-1418484"></a>

## AChaosSolverActor::BeginPlay

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosSolverActor.cpp, строка 311 · function

```
void AChaosSolverActor::BeginPlay()
```

AST · строки 311–345

```
313 Вызывает Super::BeginPlay()
315 Если (!RigidSolverProxy.Solver)
317   Завершает вызов без значения
320 Вызывает MigrateSolver()
322 Вызывает RigidSolverProxy.Solver->EnqueueCommandImmediate( [InSolver = RigidSolverProxy.Solver, InProps = Properties]() { InSolver->ApplyConfig(InProps); })
328 Вызывает MakeFloor()
330 Ветка препроцессора — #if TODO_REIMPLEMENT_DEBUG_SUBSTEP
331   Ветка препроцессора — #if CHAOS_DEBUG_SUBSTEP
332     Если (!ChaosSolverActorConsoleObjects)
334       Записывает в ChaosSolverActorConsoleObjects значение MakeUnique<FChaosSolverActorConsoleObjects>()
336     Вызывает ChaosSolverActorConsoleObjects->AddSolver(GetName(), this)
337     Ветка препроцессора — #if WITH_EDITOR
338       Если (ChaosDebugSubstepControl.bPause)
340         Вызывает Solver->GetDebugSubstep().Enable(true)
```

<a id="sym-1418485"></a>

## AChaosSolverActor::BeginPlay::__anonb969953d0102

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosSolverActor.cpp, строка 324 · function

```
AChaosSolverActor::BeginPlay::__anonb969953d0102()
```

Лямбда AST · строки 324–326

```
323 Захват лямбды — [InSolver = RigidSolverProxy.Solver, InProps = Properties]
325 Вызывает InSolver->ApplyConfig(InProps)
```

<a id="sym-1418486"></a>

## AChaosSolverActor::EndPlay

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosSolverActor.cpp, строка 347 · function

```
void AChaosSolverActor::EndPlay(const EEndPlayReason::Type ReasonEnd)
```

AST · строки 347–374

```
349 Вызывает Super::EndPlay(ReasonEnd)
351 Если (!RigidSolverProxy.Solver)
353   Завершает вызов без значения
356 Если (Proxy)
358   Вызывает RigidSolverProxy.Solver->UnregisterObject(Proxy)
359   Записывает в Proxy значение nullptr
362 Вызывает RigidSolverProxy.Solver->EnqueueCommandImmediate([InSolver=RigidSolverProxy.Solver]() { // #TODO BG - We should really reset the solver here but the current reset function // is really heavy handed and clears out absolutely everything. Ideally we want to keep // all of the solver physics proxies and revert to a state before the very first tick //InSolver->SetEnabled(false); })
369 Ветка препроцессора — #if TODO_REIMPLEMENT_DEBUG_SUBSTEP
370   Ветка препроцессора — #if CHAOS_DEBUG_SUBSTEP
371     Вызывает ChaosSolverActorConsoleObjects->RemoveSolver(GetName())
```

<a id="sym-1418487"></a>

## AChaosSolverActor::EndPlay::__anonb969953d0202

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosSolverActor.cpp, строка 363 · function

```
AChaosSolverActor::EndPlay::__anonb969953d0202()
```

Лямбда AST · строки 363–368

```
362 Захват лямбды — [InSolver=RigidSolverProxy.Solver]
363 Пустое тело функции.
```

<a id="sym-1418488"></a>

## AChaosSolverActor::PostLoad

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosSolverActor.cpp, строка 376 · function

```
void AChaosSolverActor::PostLoad()
```

AST · строки 376–414

```
378 Вызывает Super::PostLoad()
380 Если (GetLinkerCustomVersion(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::ChaosSolverPropertiesMoved)
382   Объявляет — auto ConvertDeprecatedConnectionType = [](EClusterConnectionTypeEnum LegacyType) -> EClusterUnionMethod { switch(LegacyType) { case EClusterConnectionTypeEnum::Chaos_PointImplicit: return EClusterUnionMethod::PointImplicit; case EClusterConnectionTypeEnum::Chaos_DelaunayTriangulation: return EClusterUnionMethod::DelaunayTriangulation; case EClusterConnectionTypeEnum::Chaos_MinimalSpanningSubsetDelaunayTriangulation: return EClusterUnionMethod::MinimalSpanningSubsetDelaunayTriangulation; case EClusterConnectionTypeEnum::Chaos_PointImplicitAugmentedWithMinimalDelaunay: return EClusterUnionMethod::PointImplicitAugmentedWithMinimalDelaunay; case EClusterConnectionTypeEnum::Chaos_BoundsOverlapFilteredDelaunayTriangulation: return EClusterUnionMethod::BoundsOverlapFilteredDelaunayTriangulation; default: break; } return EClusterUnionMethod::None; };
403   Записывает в Properties.PositionIterations значение CollisionIterations_DEPRECATED
404   Записывает в Properties.VelocityIterations значение PushOutIterations_DEPRECATED
405   Записывает в Properties.ClusterConnectionFactor значение ClusterConnectionFactor_DEPRECATED
406   Записывает в Properties.ClusterUnionConnectionType значение ConvertDeprecatedConnectionType(ClusterUnionConnectionType_DEPRECATED)
407   Записывает в Properties.bGenerateBreakData значение DoGenerateBreakingData_DEPRECATED
408   Записывает в Properties.bGenerateCollisionData значение DoGenerateCollisionData_DEPRECATED
409   Записывает в Properties.bGenerateTrailingData значение DoGenerateTrailingData_DEPRECATED
410   Записывает в Properties.BreakingFilterSettings значение BreakingFilterSettings_DEPRECATED
411   Записывает в Properties.CollisionFilterSettings значение CollisionFilterSettings_DEPRECATED
412   Записывает в Properties.TrailingFilterSettings значение TrailingFilterSettings_DEPRECATED
```

<a id="sym-1418489"></a>

## AChaosSolverActor::PostLoad::__anonb969953d0302

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosSolverActor.cpp, строка 383 · function

```
EClusterUnionMethod AChaosSolverActor::PostLoad::__anonb969953d0302(EClusterConnectionTypeEnum LegacyType)
```

Лямбда AST · строки 383–401

```
382 Захват лямбды — []
384 Выбор ветви — switch(LegacyType)
386   Ветка EClusterConnectionTypeEnum::Chaos_PointImplicit
387     Возвращает EClusterUnionMethod::PointImplicit
388   Ветка EClusterConnectionTypeEnum::Chaos_DelaunayTriangulation
389     Возвращает EClusterUnionMethod::DelaunayTriangulation
390   Ветка EClusterConnectionTypeEnum::Chaos_MinimalSpanningSubsetDelaunayTriangulation
391     Возвращает EClusterUnionMethod::MinimalSpanningSubsetDelaunayTriangulation
392   Ветка EClusterConnectionTypeEnum::Chaos_PointImplicitAugmentedWithMinimalDelaunay
393     Возвращает EClusterUnionMethod::PointImplicitAugmentedWithMinimalDelaunay
394   Ветка EClusterConnectionTypeEnum::Chaos_BoundsOverlapFilteredDelaunayTriangulation
395     Возвращает EClusterUnionMethod::BoundsOverlapFilteredDelaunayTriangulation
396   Ветка default
397     Выходит из ближайшего цикла или switch — break;
400 Возвращает EClusterUnionMethod::None
```

<a id="sym-1418490"></a>

## AChaosSolverActor::Serialize

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosSolverActor.cpp, строка 416 · function

```
void AChaosSolverActor::Serialize(FArchive & Ar)
```

AST · строки 416–422

```
418 Вызывает Super::Serialize(Ar)
421 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
```

<a id="sym-1418491"></a>

## AChaosSolverActor::PreRegisterAllComponents

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosSolverActor.cpp, строка 424 · function

```
void AChaosSolverActor::PreRegisterAllComponents()
```

AST · строки 424–429

```
426 Вызывает Super::PreRegisterAllComponents()
428 Вызывает ConditionalCreateSolver()
```

<a id="sym-1418492"></a>

## AChaosSolverActor::PostRegisterAllComponents

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosSolverActor.cpp, строка 431 · function

```
void AChaosSolverActor::PostRegisterAllComponents()
```

AST · строки 431–445

```
433 Вызывает Super::PostRegisterAllComponents()
435 Вызывает MigrateSolver()
437 Объявляет — UWorld* const W = GetWorld();
438 Если (W && !W->PhysicsScene_Chaos)
440   Вызывает SetAsCurrentWorldSolver()
444 Вызывает UE::Dataflow::RegisterSimulationInterface(this)
```

<a id="sym-1418493"></a>

## AChaosSolverActor::PostUnregisterAllComponents

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosSolverActor.cpp, строка 447 · function

```
void AChaosSolverActor::PostUnregisterAllComponents()
```

AST · строки 447–458

```
449 Вызывает Super::PostUnregisterAllComponents()
452 Вызывает UE::Dataflow::UnregisterSimulationInterface(this)
456 Записывает в PhysScene значение nullptr
457 Записывает в RigidSolverProxy.Solver значение nullptr
```

<a id="sym-1418494"></a>

## AChaosSolverActor::PostDuplicate

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosSolverActor.cpp, строка 460 · function

```
void AChaosSolverActor::PostDuplicate(EDuplicateMode::Type DuplicateMode)
```

AST · строки 460–466

```
462 Вызывает Super::PostDuplicate(DuplicateMode)
464 Вызывает ConditionalCreateSolver()
465 Вызывает MigrateSolver()
```

<a id="sym-1418495"></a>

## AChaosSolverActor::MakeFloor

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosSolverActor.cpp, строка 468 · function

```
void AChaosSolverActor::MakeFloor()
```

AST · строки 468–488

```
470 Если (bHasFloor)
472   Объявляет — TUniquePtr<Chaos::FGeometryParticle> FloorParticle = Chaos::FGeometryParticle::CreateParticle();
476   Объявляет — const FVector SolverLocation = GetActorLocation();
477   Объявляет — const FVector BoxMin(-100000, -100000, -1000);
478   Объявляет — const FVector BoxMax(100000, 100000, 0);
479   Вызывает FloorParticle->SetGeometry(MakeImplicitObjectPtr<Chaos::TBox<Chaos::FReal, 3>>(BoxMin, BoxMax))
480   Вызывает FloorParticle->SetX(Chaos::FVec3(SolverLocation.X, SolverLocation.Y, FloorHeight))
482   Объявляет — const Chaos::Filter::FShapeFilterData ShapeFilterData = Chaos::Filter::FShapeFilterBuilder::BuildBlockAll(Chaos::EFilterFlags::All);
483   Вызывает FloorParticle->SetShapeFilterData(0, ShapeFilterData)
484   Вызывает FloorParticle->SetShapeQueryCollisionEnabled(0, false)
485   Записывает в Proxy значение Chaos::FSingleParticlePhysicsProxy::Create(MoveTemp(FloorParticle))
486   Вызывает RigidSolverProxy.Solver->RegisterObject(Proxy)
```

<a id="sym-1418496"></a>

## AChaosSolverActor::SetAsCurrentWorldSolver

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosSolverActor.cpp, строка 490 · function

```
void AChaosSolverActor::SetAsCurrentWorldSolver()
```

AST · строки 490–497

```
492 Объявляет — UWorld* const W = GetWorld();
493 Если (W && (GetSolver() && !GetSolver()->IsStandaloneSolver()))
495   Записывает в W->PhysicsScene_Chaos значение PhysScene
```

<a id="sym-1418497"></a>

## AChaosSolverActor::SetSolverActive

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosSolverActor.cpp, строка 499 · function

```
void AChaosSolverActor::SetSolverActive(bool bActive)
```

AST · строки 499–505

```
501 Если (RigidSolverProxy.Solver && PhysScene)
503   Вызывает RigidSolverProxy.Solver->SetIsPaused_External(!bActive)
```

<a id="sym-1418498"></a>

## AChaosSolverActor::BuildSimulationProxy

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosSolverActor.cpp, строка 507 · function

```
void AChaosSolverActor::BuildSimulationProxy()
```

AST · строки 507–515

```
509 Записывает в RigidSolverProxy.Solver значение PhysScene->GetSolver()
512 Записывает в PrimaryActorTick.TickGroup значение TG_PostPhysics
513 Записывает в PrimaryActorTick.bCanEverTick значение true
514 Записывает в PrimaryActorTick.bStartWithTickEnabled значение true
```

<a id="sym-1418499"></a>

## AChaosSolverActor::ResetSimulationProxy

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosSolverActor.cpp, строка 517 · function

```
void AChaosSolverActor::ResetSimulationProxy()
```

Выполняет присваивание RigidSolverProxy.Solver из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 517–520

```
519 Записывает в RigidSolverProxy.Solver значение nullptr
```

<a id="sym-1418500"></a>

## AChaosSolverActor::WriteToSimulation

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosSolverActor.cpp, строка 522 · function

```
void AChaosSolverActor::WriteToSimulation(const float DeltaTime,const bool bAsyncTask)
```

AST · строки 522–552

```
524 Если (RigidSolverProxy.IsValid())
526   Если (!bAsyncTask)
528     Если (!Proxy && bHasFloor)
530       Вызывает MakeFloor()
534     Объявляет — const FVector DefaultGravity( 0.f, 0.f, GetWorld()->GetGravityZ() );
536     Вызывает PhysScene->SetUpForFrame(&DefaultGravity, DeltaTime, UPhysicsSettings::Get()->MinPhysicsDeltaTime, UPhysicsSettings::Get()->MaxPhysicsDeltaTime, UPhysicsSettings::Get()->MaxSubstepDeltaTime, UPhysicsSettings::Get()->MaxSubsteps, UPhysicsSettings::Get()->bSubstepping)
539     Вызывает PhysScene->StartFrame()
541   Иначе
543     Вызывает GetSolver()->AdvanceAndDispatch_External(DeltaTime)
546   Вызывает RigidSolverProxy.PushDatas.Reset()
547   Цикл с условием — while(Chaos::FPushPhysicsData* PushData = RigidSolverProxy.Solver->GetMarshallingManager().StepInternalTime_External())
549     Вызывает RigidSolverProxy.PushDatas.Add(PushData)
```

<a id="sym-1418501"></a>

## AChaosSolverActor::ReadFromSimulation

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosSolverActor.cpp, строка 554 · function

```
void AChaosSolverActor::ReadFromSimulation(const float DeltaTime,const bool bAsyncTask)
```

AST · строки 554–563

```
556 Если (!bAsyncTask)
558   Если (RigidSolverProxy.IsValid())
560     Вызывает PhysScene->EndFrame()
```

<a id="sym-1418502"></a>

## AChaosSolverActor::PostEditChangeProperty

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosSolverActor.cpp, строка 566 · function

```
void AChaosSolverActor::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 566–601

```
568 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
570 Если (RigidSolverProxy.Solver && PropertyChangedEvent.Property)
572   Если (PropertyChangedEvent.MemberProperty->GetFName() == GET_MEMBER_NAME_CHECKED(AChaosSolverActor, Properties))
574     Вызывает RigidSolverProxy.Solver->EnqueueCommandImmediate([InSolver = RigidSolverProxy.Solver, InConfig = Properties]() { InSolver->ApplyConfig(InConfig); })
579   Иначе
579     Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(AChaosSolverActor, bHasFloor))
581       Если (Proxy)
583         Вызывает RigidSolverProxy.Solver->UnregisterObject(Proxy)
584         Записывает в Proxy значение nullptr
587       Вызывает MakeFloor()
589     Иначе
589       Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(AChaosSolverActor, FloorHeight))
591         Если (Proxy)
593           Вызывает Proxy->GetGameThreadAPI().SetX(FVector(0.0f, 0.0f, FloorHeight))
596       Иначе
596         Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(AChaosSolverActor, SimulationAsset))
598           Вызывает MigrateSolver()
```

<a id="sym-1418503"></a>

## AChaosSolverActor::PostEditChangeProperty::__anonb969953d0402

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosSolverActor.cpp, строка 575 · function

```
AChaosSolverActor::PostEditChangeProperty::__anonb969953d0402()
```

Лямбда AST · строки 575–577

```
574 Захват лямбды — [InSolver = RigidSolverProxy.Solver, InConfig = Properties]
576 Вызывает InSolver->ApplyConfig(InConfig)
```

<a id="sym-1418504"></a>

## AChaosSolverActor::CanEditChange

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosSolverActor.cpp, строка 603 · function

```
bool AChaosSolverActor::CanEditChange(const FProperty * InProperty) const
```

AST · строки 603–619

```
605 Если (!Super::CanEditChange(InProperty))
607   Возвращает false
610 Объявляет — const FName& Name = InProperty->GetFName();
612 Если (Name == GET_MEMBER_NAME_CHECKED(ThisClass, SimulationAsset))
614   Объявляет — static const auto CVarEnableSimulationDataflow = IConsoleManager::Get().FindConsoleVariable(TEXT("p.Dataflow.EnableSimulation"));
615   Возвращает CVarEnableSimulationDataflow->GetBool()
618 Возвращает true
```

<a id="sym-1418505"></a>

## SerializeForPerfTest

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosSolverActor.cpp, строка 623 · function

```
void SerializeForPerfTest(const TArray<FString> &,UWorld * World,FOutputDevice &)
```

AST · строки 623–634

```
625 Вызывает UE_LOGF(LogChaos, Log, "Serializing for perf test:")
627 Объявляет — const FString FileName("ChaosPerf");
629 Цикл — for (TActorIterator<AChaosSolverActor> Itr(World); Itr; ++Itr)
631   Объявляет — Chaos::FPhysicsSolver* Solver = Itr->GetSolver();
632   Вызывает Solver->EnqueueCommandImmediate([FileName, InSolver=Solver]() { InSolver->SerializeForPerfTest(FileName); })
```

<a id="sym-1418506"></a>

## SerializeForPerfTest::__anonb969953d0502

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosSolverActor.cpp, строка 632 · function

```
SerializeForPerfTest::__anonb969953d0502()
```

Лямбда AST · строки 632–632

```
632 Захват лямбды — [FileName, InSolver=Solver]
632 Вызывает InSolver->SerializeForPerfTest(FileName)
```

<a id="sym-1418507"></a>

## FChaosSolverEnginePlugin::StartupModule

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosSolverEnginePlugin.cpp, строка 18 · prototype

```
void FChaosSolverEnginePlugin::StartupModule()
```

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-1418508"></a>

## FChaosSolverEnginePlugin::ShutdownModule

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosSolverEnginePlugin.cpp, строка 19 · prototype

```
void FChaosSolverEnginePlugin::ShutdownModule()
```

[Разбор связанной реализации](symbols-1419.md#sym-1418511)

<a id="sym-1418509"></a>

## IMPLEMENT_MODULE

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosSolverEnginePlugin.cpp, строка 22 · function

```
IMPLEMENT_MODULE(FChaosSolverEnginePlugin,ChaosSolverEngine)
```

Границы Ctags · строки 22–43

```
26 Объявляет — FChaosSolversModule* const ChaosModule = FChaosSolversModule::GetModule();
27 Вызывает check(ChaosModule)
28 Вызывает ChaosModule->SetSolverActorClass(AChaosSolverActor::StaticClass(), AChaosSolverActor::StaticClass())
30 Вызывает UChaosDebugDrawComponent::BindWorldDelegates()
32 Ветка препроцессора — #if CHAOS_DEBUG_DRAW
33   Вызывает UChaosDebugDrawSubsystem::Startup()
36 Ветка препроцессора — #if WITH_CHAOS_VISUAL_DEBUGGER
37   Вызывает FCoreDelegates::OnFEngineLoopInitComplete.AddLambda([]() { FChaosVDEngineEditorBridge::Get().Initialize(); })
```

<a id="sym-1418510"></a>

## IMPLEMENT_MODULE::__anon337282290102

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosSolverEnginePlugin.cpp, строка 38 · function

```
IMPLEMENT_MODULE::__anon337282290102()
```

Лямбда AST · строки 38–40

```
37 Захват лямбды — []
39 Вызывает FChaosVDEngineEditorBridge::Get().Initialize()
```

<a id="sym-1418511"></a>

## FChaosSolverEnginePlugin::ShutdownModule

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosSolverEnginePlugin.cpp, строка 45 · function

```
void FChaosSolverEnginePlugin::ShutdownModule()
```

AST · строки 45–59

```
47 Ветка препроцессора — #if CHAOS_DEBUG_DRAW
48   Вызывает UChaosDebugDrawSubsystem::Shutdown()
51 Ветка препроцессора — #if WITH_CHAOS_VISUAL_DEBUGGER
54   Если (FChaosVDEngineEditorBridge::IsInstantiated())
56     Вызывает FChaosVDEngineEditorBridge::Get().TearDown()
```

<a id="sym-1418512"></a>

## UChaosSolverSettings::UChaosSolverSettings

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosSolverSettings.cpp, строка 9 · function

```
UChaosSolverSettings::UChaosSolverSettings()
```

AST · строки 9–11

```
10 Пустое тело функции.
```

<a id="sym-1418513"></a>

## UChaosSolverSettings::GetSolverActorClass

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosSolverSettings.cpp, строка 13 · function

```
UClass * UChaosSolverSettings::GetSolverActorClass() const
```

AST · строки 13–17

```
15 Объявляет — UClass* const SolverActorClass = DefaultChaosSolverActorClass.IsValid() ? LoadObject<UClass>(NULL, *DefaultChaosSolverActorClass.ToString()) : nullptr;
16 Возвращает (SolverActorClass != nullptr) ? SolverActorClass : AChaosSolverActor::StaticClass()
```

<a id="sym-1418514"></a>

## UChaosSolverSettings::UpdateProperty

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosSolverSettings.cpp, строка 19 · function

```
void UChaosSolverSettings::UpdateProperty(FProperty * InProperty)
```

Передаёт управление UpdateAllProperties без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 19–22

```
21 Вызывает UpdateAllProperties()
```

<a id="sym-1418515"></a>

## UChaosSolverSettings::UpdateAllProperties

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosSolverSettings.cpp, строка 24 · function

```
void UChaosSolverSettings::UpdateAllProperties()
```

AST · строки 24–26

```
25 Пустое тело функции.
```

<a id="sym-1418516"></a>

## UChaosSolverSettings::RegisterSolverActorProvider

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosSolverSettings.cpp, строка 29 · function

```
void UChaosSolverSettings::RegisterSolverActorProvider()
```

AST · строки 29–34

```
31 Объявляет — FChaosSolversModule* const ChaosModule = FChaosSolversModule::GetModule();
32 Вызывает check(ChaosModule)
33 Вызывает ChaosModule->RegisterSolverActorClassProvider(this)
```

<a id="sym-1418517"></a>

## UChaosSolverSettings::PostEditChangeProperty

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosSolverSettings.cpp, строка 38 · function

```
void UChaosSolverSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 38–42

```
40 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
41 Вызывает UpdateProperty(PropertyChangedEvent.Property)
```

<a id="sym-1418518"></a>

## UChaosSolverSettings::PostInitProperties

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosSolverSettings.cpp, строка 45 · function

```
void UChaosSolverSettings::PostInitProperties()
```

AST · строки 45–52

```
47 Вызывает Super::PostInitProperties()
49 Вызывает RegisterSolverActorProvider()
51 Вызывает UpdateAllProperties()
```

<a id="sym-1418519"></a>

## UChaosSolverSettings::PostReloadConfig

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosSolverSettings.cpp, строка 54 · function

```
void UChaosSolverSettings::PostReloadConfig(class FProperty * PropertyThatWasLoaded)
```

AST · строки 54–59

```
56 Вызывает Super::PostReloadConfig(PropertyThatWasLoaded)
58 Вызывает UpdateProperty(PropertyThatWasLoaded)
```

<a id="sym-1418520"></a>

## FChaosVDEngineEditorBridge::AddOnScreenRecordingMessage

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosVDEngineEditorBridge.cpp, строка 27 · function

```
bool FChaosVDEngineEditorBridge::AddOnScreenRecordingMessage(float DummyDeltaTime)
```

AST · строки 27–59

```
29 Объявляет — constexpr bool bContinueLooping = false;
30 Если (!GEngine)
32   Возвращает bContinueLooping
35 Если (!IsInGameThread())
37   Если (!DeferredShowMessageOnScreenHandle.IsValid())
39     Записывает в DeferredShowMessageOnScreenHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateRaw(this, &FChaosVDEngineEditorBridge::AddOnScreenRecordingMessage))
42   Возвращает bContinueLooping
45 Вызывает DeferredShowMessageOnScreenHandle.Reset()
47 Объявляет — static FText ChaosVDRecordingStartedMessage = NSLOCTEXT("ChaosVisualDebugger", "OnScreenChaosVDRecordingStartedMessage", "Chaos Visual Debugger recording in progress...");
49 Если (CVDRecordingMessageKey == 0)
51   Записывает в CVDRecordingMessageKey значение GetTypeHash(ChaosVDRecordingStartedMessage.ToString())
55 Объявляет — constexpr float MessageDurationSeconds = 3600.0f;
56 Вызывает GEngine->AddOnScreenDebugMessage(CVDRecordingMessageKey, MessageDurationSeconds, FColor::Red, ChaosVDRecordingStartedMessage.ToString())
58 Возвращает bContinueLooping
```

<a id="sym-1418521"></a>

## FChaosVDEngineEditorBridge::RemoveOnScreenRecordingMessage

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosVDEngineEditorBridge.cpp, строка 61 · function

```
void FChaosVDEngineEditorBridge::RemoveOnScreenRecordingMessage()
```

AST · строки 61–79

```
63 Вызывает ensure(IsInGameThread())
65 Если (!GEngine)
67   Завершает вызов без значения
70 Если (DeferredShowMessageOnScreenHandle.IsValid())
72   Вызывает FTSTicker::RemoveTicker(DeferredShowMessageOnScreenHandle)
73   Вызывает DeferredShowMessageOnScreenHandle.Reset()
75 Иначе
75   Если (CVDRecordingMessageKey != 0)
77     Вызывает GEngine->RemoveOnScreenDebugMessage(CVDRecordingMessageKey)
```

<a id="sym-1418522"></a>

## FChaosVDEngineEditorBridge::HandleCVDRecordingStarted

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosVDEngineEditorBridge.cpp, строка 81 · function

```
void FChaosVDEngineEditorBridge::HandleCVDRecordingStarted()
```

Передаёт управление HandleRecordingStarted без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 81–86

```
85 Вызывает HandleRecordingStarted()
```

<a id="sym-1418523"></a>

## FChaosVDEngineEditorBridge::OnRecordingStartedInternal

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosVDEngineEditorBridge.cpp, строка 88 · function

```
void FChaosVDEngineEditorBridge::OnRecordingStartedInternal()
```

Передаёт управление AddOnScreenRecordingMessage без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 88–91

```
90 Вызывает AddOnScreenRecordingMessage()
```

<a id="sym-1418524"></a>

## FChaosVDEngineEditorBridge::HandleCVDPostRecordingStarted

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosVDEngineEditorBridge.cpp, строка 93 · function

```
void FChaosVDEngineEditorBridge::HandleCVDPostRecordingStarted()
```

Передаёт управление SerializeCollisionChannelsNames без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 93–96

```
95 Вызывает SerializeCollisionChannelsNames()
```

<a id="sym-1418525"></a>

## FChaosVDEngineEditorBridge::HandleCVDRecordingStopped

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosVDEngineEditorBridge.cpp, строка 98 · function

```
void FChaosVDEngineEditorBridge::HandleCVDRecordingStopped()
```

Передаёт управление HandleRecordingStopped без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 98–103

```
102 Вызывает HandleRecordingStopped()
```

<a id="sym-1418526"></a>

## FChaosVDEngineEditorBridge::OnRecordingStoppedInternal

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosVDEngineEditorBridge.cpp, строка 105 · function

```
void FChaosVDEngineEditorBridge::OnRecordingStoppedInternal()
```

Передаёт управление RemoveOnScreenRecordingMessage без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 105–108

```
107 Вызывает RemoveOnScreenRecordingMessage()
```

<a id="sym-1418527"></a>

## FChaosVDEngineEditorBridge::HandleTraceConnectionDetailsUpdated

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosVDEngineEditorBridge.cpp, строка 110 · function

```
void FChaosVDEngineEditorBridge::HandleTraceConnectionDetailsUpdated() const
```

AST · строки 110–117

```
112 Объявляет — UE::TraceBasedDebuggers::FTraceConnectionDetailsMessage ConnectionDetailsMessage;
113 Записывает в ConnectionDetailsMessage.InstanceId значение FApp::GetInstanceId()
114 Записывает в ConnectionDetailsMessage.TraceDetails значение FChaosVDRuntimeModule::Get().GetCurrentTraceConnectionDetails()
116 Вызывает GetSessionsManager()->PublishMessage(ConnectionDetailsMessage)
```

<a id="sym-1418528"></a>

## FChaosVDEngineEditorBridge::HandleCVDRecordingStartFailed

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosVDEngineEditorBridge.cpp, строка 119 · function

```
void FChaosVDEngineEditorBridge::HandleCVDRecordingStartFailed(const FText & InFailureReason) const
```

AST · строки 119–131

```
121 Ветка препроцессора — #if !WITH_EDITOR
122   Если (GEngine)
125     Объявляет — FText ErrorMessage = FText::FormatOrdered(NSLOCTEXT("ChaosVisualDebugger", "StartRecordingFailedOnScreenMessage", "Failed to start CVD recording. {0}"), InFailureReason);
127     Объявляет — constexpr float MessageDurationSeconds = 4.0f;
128     Вызывает GEngine->AddOnScreenDebugMessage(CVDRecordingMessageKey, MessageDurationSeconds, FColor::Red, ErrorMessage.ToString())
```

<a id="sym-1418529"></a>

## FChaosVDEngineEditorBridge::HandlePIEStarted

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosVDEngineEditorBridge.cpp, строка 133 · function

```
void FChaosVDEngineEditorBridge::HandlePIEStarted(UGameInstance * GameInstance)
```

AST · строки 133–140

```
136 Если (FChaosVDRuntimeModule::Get().IsRecording())
138   Вызывает AddOnScreenRecordingMessage()
```

<a id="sym-1418530"></a>

## FChaosVDEngineEditorBridge::HandleDataChannelChanged

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosVDEngineEditorBridge.cpp, строка 142 · function

```
void FChaosVDEngineEditorBridge::HandleDataChannelChanged(TWeakPtr<FChaosVDDataDataChannel> ChannelWeakPtr)
```

AST · строки 142–154

```
144 Если (const TSharedPtr<FChaosVDDataDataChannel> DataChannelPtr = ChannelWeakPtr.Pin())
146   Объявляет — FChaosVDChannelStateChangeResponseMessage NewChannelState;
147   Записывает в NewChannelState.InstanceID значение FApp::GetInstanceId()
148   Записывает в NewChannelState.NewState.bIsEnabled значение DataChannelPtr->IsChannelEnabled()
149   Записывает в NewChannelState.NewState.ChannelName значение DataChannelPtr->GetId().ToString()
150   Записывает в NewChannelState.NewState.bCanChangeChannelState значение DataChannelPtr->CanChangeEnabledState()
152   Вызывает GetSessionsManager()->PublishMessage(NewChannelState)
```

<a id="sym-1418531"></a>

## FChaosVDEngineEditorBridge::SerializeCollisionChannelsNames

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosVDEngineEditorBridge.cpp, строка 156 · function

```
void FChaosVDEngineEditorBridge::SerializeCollisionChannelsNames()
```

AST · строки 156–178

```
158 Объявляет — TArray<uint8> CollisionChannelsDataBuffer;
159 Объявляет — FMemoryWriter MemWriterAr(CollisionChannelsDataBuffer);
161 Объявляет — FChaosVDCollisionChannelsInfoContainer CollisionChannelInfoContainer;
163 Если (UCollisionProfile* CollisionProfileData = UCollisionProfile::Get())
165   Цикл — for (int32 ChannelIndex = 0; ChannelIndex < FChaosVDCollisionChannelsInfoContainer::MaxSupportedChannels; ++ChannelIndex)
167     Объявляет — FChaosVDCollisionChannelInfo Info;
168     Записывает в Info.DisplayName значение CollisionProfileData->ReturnChannelNameFromContainerIndex(ChannelIndex).ToString()
169     Записывает в Info.CollisionChannel значение ChannelIndex
170     Записывает в Info.bIsTraceType значение CollisionProfileData->ConvertToTraceType(static_cast<ECollisionChannel>(ChannelIndex)) != TraceTypeQuery_MAX
171     Вызывает CollisionChannelInfoContainer.CollisionChannelInfos.Add(Info)
175 Вызывает Chaos::VisualDebugger::WriteDataToBuffer(CollisionChannelsDataBuffer, CollisionChannelInfoContainer)
177 Вызывает CVD_TRACE_BINARY_DATA(CollisionChannelsDataBuffer, FChaosVDCollisionChannelsInfoContainer::WrapperTypeName)
```

<a id="sym-1418532"></a>

## FChaosVDEngineEditorBridge::FChaosVDEngineEditorBridge

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosVDEngineEditorBridge.cpp, строка 180 · function

```
FChaosVDEngineEditorBridge::FChaosVDEngineEditorBridge()
```

AST · строки 180–183

```
180 Инициализирует — : FEngineEditorBridge(LogChaos)
182 Вызывает RegisterRemoteSessionsHandler(MakeShared<FChaosVDRemoteSessionsHandler>())
```

<a id="sym-1418533"></a>

## FChaosVDEngineEditorBridge::Get

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosVDEngineEditorBridge.cpp, строка 185 · function

```
FChaosVDEngineEditorBridge & FChaosVDEngineEditorBridge::Get()
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_CHAOS_VISUAL_DEBUGGER
```

Границы Ctags · строки 185–190

```
187 Объявляет — static FChaosVDEngineEditorBridge CVDEngineEditorBridge;
188 Записывает в bIsInstantiated значение true
189 Возвращает CVDEngineEditorBridge
```

<a id="sym-1418534"></a>

## FChaosVDEngineEditorBridge::IsInstantiated

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosVDEngineEditorBridge.cpp, строка 192 · function

```
bool FChaosVDEngineEditorBridge::IsInstantiated()
```

AST · строки 192–195

```
194 Возвращает bIsInstantiated
```

<a id="sym-1418535"></a>

## FChaosVDEngineEditorBridge::BuildRecordingStatusInternal

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosVDEngineEditorBridge.cpp, строка 197 · function

```
void FChaosVDEngineEditorBridge::BuildRecordingStatusInternal(UE::TraceBasedDebuggers::FRecordingStatusMessage & OutStatusMessage) const
```

AST · строки 197–205

```
199 Объявляет — const FChaosVDRuntimeModule& RuntimeModule = FChaosVDRuntimeModule::Get();
201 Записывает в OutStatusMessage.DebuggerId значение RuntimeModule.GetDebuggerId()
202 Записывает в OutStatusMessage.RequesterId значение RuntimeModule.GetRecordingRequesterId()
203 Записывает в OutStatusMessage.ElapsedTime значение RuntimeModule.GetAccumulatedRecordingTime()
204 Записывает в OutStatusMessage.BufferedDataBytesSize значение RuntimeModule.GetBufferedDataBytesSize()
```

<a id="sym-1418536"></a>

## FChaosVDEngineEditorBridge::GenerateParticleMetadata

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosVDEngineEditorBridge.cpp, строка 207 · function

```
FChaosVDParticleMetadata FChaosVDEngineEditorBridge::GenerateParticleMetadata(const IPhysicsProxyBase * ParticleProxy,const Chaos::FGeometryParticleHandle * ParticleHandle)
```

AST · строки 207–284

```
209 Объявляет — FChaosVDParticleMetadata Metadata;
211 Если (!ParticleProxy)
213   Возвращает Metadata
218 Объявляет — FGCScopeGuard GCLock;
220 Объявляет — UObject* ProxyOwner = ParticleProxy->GetOwner();
221 Если (IsValid(ProxyOwner))
223   Если (UPrimitiveComponent* OwnerAsPrimitiveComponent = Cast<UPrimitiveComponent>(ProxyOwner))
225     Записывает в Metadata.ComponentName значение ProxyOwner->GetFName()
226     Записывает в Metadata.MapAssetPath значение FTopLevelAssetPath(ProxyOwner->GetWorld())
227     Записывает в Metadata.OwnerName значение GetFNameSafe(OwnerAsPrimitiveComponent->GetOwner())
229     Если (AActor* OwningActor = OwnerAsPrimitiveComponent->GetOwner())
231       Записывает в Metadata.OwnerName значение OwningActor->GetFName()
232       Объявляет — FSoftObjectPath ObjectPath = FSoftObjectPath(OwningActor->GetClass());
233       Записывает в Metadata.OwnerAssetPath значение ObjectPath.GetAssetPath()
236   Иначе
238     Записывает в Metadata.OwnerName значение ProxyOwner->GetFName()
241   Если (!Metadata.OwnerAssetPath.IsValid())
243     Объявляет — FSoftObjectPath ObjectPath = FSoftObjectPath(ProxyOwner);
244     Записывает в Metadata.OwnerAssetPath значение ObjectPath.GetAssetPath()
248 Выбор ветви — switch (ParticleProxy->GetType())
250   Ветка EPhysicsProxyType::SingleParticleProxy
252     Объявляет — const Chaos::FSingleParticlePhysicsProxy* AsSingleParticleProxy = static_cast<const Chaos::FSingleParticlePhysicsProxy*>(ParticleProxy);
253     Если (Chaos::FPhysicsObjectHandle PhysicsObjectHandle = AsSingleParticleProxy->GetPhysicsObject())
256       Записывает в Metadata.BoneName значение PhysicsObjectHandle->GetBodyName()
259     Выходит из ближайшего цикла или switch — break;
261   Ветка EPhysicsProxyType::GeometryCollectionType
263     Если (ParticleHandle)
265       Объявляет — const FGeometryCollectionPhysicsProxy* AsGeometryCollectionProxy = static_cast<const FGeometryCollectionPhysicsProxy*>(ParticleProxy);
266       Записывает в Metadata.Index значение AsGeometryCollectionProxy->GetTransformGroupIndexFromHandle(ParticleHandle->CastToRigidParticle())
268     Выходит из ближайшего цикла или switch — break;
270   Ветка EPhysicsProxyType::ClusterUnionProxy
271   Ветка EPhysicsProxyType::NoneType
272   Ветка EPhysicsProxyType::StaticMeshType
273   Ветка EPhysicsProxyType::FieldType
274   Ветка EPhysicsProxyType::JointConstraintType
275   Ветка EPhysicsProxyType::SuspensionConstraintType
276   Ветка EPhysicsProxyType::CharacterGroundConstraintType
277   Ветка EPhysicsProxyType::Count
278   Ветка default
279     Вызывает ensureMsgf(false, TEXT("Unsupported Proxy type"))
280     Выходит из ближайшего цикла или switch — break;
283 Возвращает Metadata
```

<a id="sym-1418537"></a>

## FChaosVDEngineEditorBridge::OnInitializeInternal

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosVDEngineEditorBridge.cpp, строка 286 · function

```
void FChaosVDEngineEditorBridge::OnInitializeInternal()
```

AST · строки 286–313

```
288 Объявляет — using namespace UE::TraceBasedDebuggers;
289 Объявляет — FChaosVDRuntimeModule& CVDRuntimeModule = FChaosVDRuntimeModule::Get();
291 Записывает в RecordingStartedHandle значение CVDRuntimeModule.RegisterRecordingStartedCallback(FRecordingStateChangedDelegate::FDelegate::CreateRaw(this, &FChaosVDEngineEditorBridge::HandleCVDRecordingStarted))
292 Записывает в PostRecordingStartedHandle значение CVDRuntimeModule.RegisterPostRecordingStartedCallback(FRecordingStateChangedDelegate::FDelegate::CreateRaw(this, &FChaosVDEngineEditorBridge::HandleCVDPostRecordingStarted))
293 Записывает в RecordingStoppedHandle значение CVDRuntimeModule.RegisterRecordingStopCallback(FRecordingStateChangedDelegate::FDelegate::CreateRaw(this, &FChaosVDEngineEditorBridge::HandleCVDRecordingStopped))
294 Записывает в RecordingStartFailedHandle значение CVDRuntimeModule.RegisterRecordingStartFailedCallback(FRecordingStartFailedDelegate::FDelegate::CreateRaw(this, &FChaosVDEngineEditorBridge::HandleCVDRecordingStartFailed))
296 Вызывает CVDRuntimeModule.OnTraceConnectionDetailsUpdated().AddRaw(this, &FChaosVDEngineEditorBridge::HandleTraceConnectionDetailsUpdated)
298 Вызывает FChaosVisualDebuggerTrace::RegisterExternalParticleDebugNameGenerator(Chaos::VD::FRecordingSessionState::FParticleMetaDataGeneratorDelegate::CreateStatic(&FChaosVDEngineEditorBridge::GenerateParticleMetadata))
300 Вызывает Chaos::VisualDebugger::FChaosVDDataChannelsManager::Get().OnChannelStateChanged().AddRaw(this, &FChaosVDEngineEditorBridge::HandleDataChannelChanged)
302 Ветка препроцессора — #if WITH_EDITOR
303   Записывает в PIEStartedHandle значение FWorldDelegates::OnPIEStarted.AddRaw(this, &FChaosVDEngineEditorBridge::HandlePIEStarted)
308 Если (CVDRuntimeModule.IsRecording())
310   Вызывает HandleCVDRecordingStarted()
311   Вызывает HandleCVDPostRecordingStarted()
```

<a id="sym-1418538"></a>

## FChaosVDEngineEditorBridge::OnTearDownInternal

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosVDEngineEditorBridge.cpp, строка 315 · function

```
void FChaosVDEngineEditorBridge::OnTearDownInternal()
```

AST · строки 315–344

```
317 Ветка препроцессора — #if WITH_EDITOR
318   Вызывает FWorldDelegates::OnPIEStarted.Remove(PIEStartedHandle)
319   Вызывает PIEStartedHandle.Reset()
321 Вызывает FTSTicker::RemoveTicker(DeferredShowMessageOnScreenHandle)
322 Вызывает DeferredShowMessageOnScreenHandle.Reset()
324 Если (FModuleManager::Get().IsModuleLoaded(TEXT("ChaosVDRuntime")))
326   Объявляет — FChaosVDRuntimeModule& CVDRuntimeModule = FChaosVDRuntimeModule::Get();
327   Вызывает CVDRuntimeModule.RemoveRecordingStartedCallback(RecordingStartedHandle)
328   Вызывает RecordingStartedHandle.Reset()
329   Вызывает CVDRuntimeModule.RemovePostRecordingStartedCallback(PostRecordingStartedHandle)
330   Вызывает PostRecordingStartedHandle.Reset()
331   Вызывает CVDRuntimeModule.RemoveRecordingStopCallback(RecordingStoppedHandle)
332   Вызывает RecordingStoppedHandle.Reset()
333   Вызывает CVDRuntimeModule.RemoveRecordingStartFailedCallback(RecordingStartFailedHandle)
334   Вызывает RecordingStartFailedHandle.Reset()
336   Вызывает CVDRuntimeModule.OnTraceConnectionDetailsUpdated().RemoveAll(this)
339   Если (CVDRuntimeModule.IsRecording())
341     Вызывает HandleCVDRecordingStopped()
```

<a id="sym-1418539"></a>

## FChaosVDEngineEditorBridge::Get

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosVDEngineEditorBridge.cpp, строка 347 · function

```
FChaosVDEngineEditorBridge & FChaosVDEngineEditorBridge::Get()
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_CHAOS_VISUAL_DEBUGGER → #else
```

Границы Ctags · строки 347–351

```
349 Объявляет — static FChaosVDEngineEditorBridge CVDEngineEditorBridge;
350 Возвращает CVDEngineEditorBridge
```

<a id="sym-1418540"></a>

## FChaosVDRemoteSessionsHandler::OnCreatingMessageEndpoint

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosVDRemoteSessionsManager.cpp, строка 12 · function

```
void FChaosVDRemoteSessionsHandler::OnCreatingMessageEndpoint(const TSharedPtr<UE::TraceBasedDebuggers::FRemoteSessionsManager> & SessionsManager,FMessageEndpointBuilder & InEndPointBuilder)
```

AST · строки 12–70

```
16 Вызывает InEndPointBuilder .Handling<FChaosVDChannelStateChangeCommandMessage>( [](const FChaosVDChannelStateChangeCommandMessage& InMessage, const TSharedRef<IMessageContext>&) { UE_AUTORTFM_ONCOMMIT(InMessage) { using namespace Chaos::VisualDebugger; TWeakPtr<FChaosVDOptionalDataChannel> ChannelInstance = FChaosVDDataChannelsManager::Get().GetChannelById(FName(InMessage.NewState.ChannelName)); if (TSharedPtr<FChaosVDOptionalDataChannel> LockedChannelInstance = ChannelInstance.Pin()) { LockedChannelInstance->SetChannelEnabled(InMessage.NewState.bIsEnabled); } }; }) .Handling<FChaosVDStartRecordingCommandMessage>( [](const FChaosVDStartRecordingCommandMessage& InMessage, const TSharedRef<IMessageContext>& InContext) { UE_AUTORTFM_ONCOMMIT(InMessage, InContext) { FChaosVisualDebuggerTrace::OverrideDefaultEnabledDataChannels(InMessage.DataChannelsEnabledOverrideList); FChaosVDRuntimeModule::Get().StartRecording(InMessage); }; }) .Handling<FChaosVDStopRecordingCommandMessage>( [](const FChaosVDStopRecordingCommandMessage&, const TSharedRef<IMessageContext>&) { UE_AUTORTFM_ONCOMMIT() { FChaosVDRuntimeModule::Get().StopRecording(); }; })
48 Объявляет — using namespace UE::TraceBasedDebuggers;
49 Если (SessionsManager && SessionsManager->IsController())
51   Вызывает InEndPointBuilder .Handling<FChaosVDChannelStateChangeResponseMessage>( [WeakSessionsManager = SessionsManager.ToWeakPtr()](const FChaosVDChannelStateChangeResponseMessage& InMessage, const TSharedRef<IMessageContext>&) { if (const TSharedPtr<FRemoteSessionsManager> SessionManager = WeakSessionsManager.Pin()) { if (const TSharedPtr<FSessionInfo> SessionInfoPtr = SessionManager->GetSessionInfo(InMessage.InstanceID).Pin()) { if (FChaosVDSessionData* ChaosData = SessionInfoPtr->GetDebuggerData<FChaosVDSessionData>()) { if (FChaosVDDataChannelState* FoundChannelState = ChaosData->DataChannelsStatesByName.Find(InMessage.NewState.ChannelName)) { *FoundChannelState = InMessage.NewState; } } } } })
```

<a id="sym-1418541"></a>

## FChaosVDRemoteSessionsHandler::OnCreatingMessageEndpoint::__anonf72965c10102

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosVDRemoteSessionsManager.cpp, строка 19 · function

```
FChaosVDRemoteSessionsHandler::OnCreatingMessageEndpoint::__anonf72965c10102(const FChaosVDChannelStateChangeCommandMessage& InMessage, const TSharedRef<IMessageContext>&)
```

Лямбда AST · строки 19–29

```
18 Захват лямбды — []
20 Вложенное определение — UE_AUTORTFM_ONCOMMIT(InMessage)
28 Операция — ;
```

<a id="sym-1418542"></a>

## FChaosVDRemoteSessionsHandler::OnCreatingMessageEndpoint::__anonf72965c10202

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosVDRemoteSessionsManager.cpp, строка 32 · function

```
FChaosVDRemoteSessionsHandler::OnCreatingMessageEndpoint::__anonf72965c10202(const FChaosVDStartRecordingCommandMessage& InMessage, const TSharedRef<IMessageContext>& InContext)
```

Лямбда AST · строки 32–38

```
31 Захват лямбды — []
33 Вложенное определение — UE_AUTORTFM_ONCOMMIT(InMessage, InContext)
37 Операция — ;
```

<a id="sym-1418543"></a>

## FChaosVDRemoteSessionsHandler::OnCreatingMessageEndpoint::__anonf72965c10302

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosVDRemoteSessionsManager.cpp, строка 41 · function

```
FChaosVDRemoteSessionsHandler::OnCreatingMessageEndpoint::__anonf72965c10302(const FChaosVDStopRecordingCommandMessage&, const TSharedRef<IMessageContext>&)
```

Лямбда AST · строки 41–46

```
40 Захват лямбды — []
42 Вложенное определение — UE_AUTORTFM_ONCOMMIT()
45 Операция — ;
```

<a id="sym-1418544"></a>

## FChaosVDRemoteSessionsHandler::OnCreatingMessageEndpoint::__anonf72965c10402

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosVDRemoteSessionsManager.cpp, строка 54 · function

```
FChaosVDRemoteSessionsHandler::OnCreatingMessageEndpoint::__anonf72965c10402(const FChaosVDChannelStateChangeResponseMessage& InMessage, const TSharedRef<IMessageContext>&)
```

Лямбда AST · строки 54–68

```
53 Захват лямбды — [WeakSessionsManager = SessionsManager.ToWeakPtr()]
55 Если (const TSharedPtr<FRemoteSessionsManager> SessionManager = WeakSessionsManager.Pin())
57   Если (const TSharedPtr<FSessionInfo> SessionInfoPtr = SessionManager->GetSessionInfo(InMessage.InstanceID).Pin())
59     Если (FChaosVDSessionData* ChaosData = SessionInfoPtr->GetDebuggerData<FChaosVDSessionData>())
61       Если (FChaosVDDataChannelState* FoundChannelState = ChaosData->DataChannelsStatesByName.Find(InMessage.NewState.ChannelName))
63         Записывает в *FoundChannelState значение InMessage.NewState
```

<a id="sym-1418545"></a>

## FChaosVDRemoteSessionsHandler::OnSubscribingMessageTypes

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosVDRemoteSessionsManager.cpp, строка 72 · function

```
void FChaosVDRemoteSessionsHandler::OnSubscribingMessageTypes(const TSharedPtr<UE::TraceBasedDebuggers::FRemoteSessionsManager> & InSessionsManager,FMessageEndpoint & InMessageEndpoint)
```

AST · строки 72–92

```
76 Если (InSessionsManager)
78   Вызывает InSessionsManager->RegisterExternalSupportedMessageType<FChaosVDStartRecordingCommandMessage>()
79   Вызывает InSessionsManager->RegisterExternalSupportedMessageType<FChaosVDStopRecordingCommandMessage>()
80   Вызывает InSessionsManager->RegisterExternalSupportedMessageType<FChaosVDChannelStateChangeCommandMessage>()
81   Вызывает InSessionsManager->RegisterExternalSupportedMessageType<FChaosVDChannelStateChangeResponseMessage>()
83   Если (InSessionsManager->IsController())
85     Вызывает InMessageEndpoint.Subscribe<FChaosVDChannelStateChangeResponseMessage>()
89 Вызывает InMessageEndpoint.Subscribe<FChaosVDStartRecordingCommandMessage>()
90 Вызывает InMessageEndpoint.Subscribe<FChaosVDStopRecordingCommandMessage>()
91 Вызывает InMessageEndpoint.Subscribe<FChaosVDChannelStateChangeCommandMessage>()
```

<a id="sym-1418546"></a>

## FChaosVDRemoteSessionsHandler::OnBuildingFullSessionInfoResponseMessage

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosVDRemoteSessionsManager.cpp, строка 94 · function

```
void FChaosVDRemoteSessionsHandler::OnBuildingFullSessionInfoResponseMessage(UE::TraceBasedDebuggers::FFullSessionInfoResponseMessage & InMessage)
```

AST · строки 94–119

```
97 Объявляет — using namespace Chaos::VisualDebugger;
99 Записывает в InMessage.RecordingRequesterId значение FChaosVDRuntimeModule::Get().GetRecordingRequesterId()
100 Записывает в InMessage.DebuggerId значение Chaos::VD::DebuggerGuid
102 Объявляет — FChaosVDFullSessionInfoResponseData MessageData;
103 Вызывает FChaosVDDataChannelsManager::Get().EnumerateDataChannels([&MessageData](const TWeakPtr<FChaosVDOptionalDataChannel>& Channel) { if (const TSharedPtr<FChaosVDOptionalDataChannel> LockedChannel = Channel.Pin()) { MessageData.DataChannelsStates.Emplace( FChaosVDDataChannelState { LockedChannel->GetId().ToString() , LockedChannel->IsChannelEnabled() , LockedChannel->CanChangeEnabledState() }); } return true; })
118 Вызывает InMessage.DebuggerSpecificData.Emplace(FInstancedStruct::Make(MoveTemp(MessageData)))
```

<a id="sym-1418547"></a>

## FChaosVDRemoteSessionsHandler::OnBuildingFullSessionInfoResponseMessage::__anonf72965c10502

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosVDRemoteSessionsManager.cpp, строка 104 · function

```
FChaosVDRemoteSessionsHandler::OnBuildingFullSessionInfoResponseMessage::__anonf72965c10502(const TWeakPtr<FChaosVDOptionalDataChannel>& Channel)
```

Лямбда AST · строки 104–116

```
103 Захват лямбды — [&MessageData]
105 Если (const TSharedPtr<FChaosVDOptionalDataChannel> LockedChannel = Channel.Pin())
107   Вызывает MessageData.DataChannelsStates.Emplace( FChaosVDDataChannelState { LockedChannel->GetId().ToString() , LockedChannel->IsChannelEnabled() , LockedChannel->CanChangeEnabledState() })
115 Возвращает true
```

<a id="sym-1418548"></a>

## FChaosVDRemoteSessionsHandler::OnHandlingFullSessionInfoResponseMessage

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosVDRemoteSessionsManager.cpp, строка 121 · function

```
void FChaosVDRemoteSessionsHandler::OnHandlingFullSessionInfoResponseMessage(const UE::TraceBasedDebuggers::FFullSessionInfoResponseMessage & InMessage,const TSharedPtr<UE::TraceBasedDebuggers::FSessionInfo> & InSessionInfo)
```

AST · строки 121–141

```
125 Если (!InSessionInfo.IsValid())
127   Завершает вызов без значения
130 Если (const FChaosVDFullSessionInfoResponseData* MessageData = InMessage.GetDebuggerData<FChaosVDFullSessionInfoResponseData>())
132   Объявляет — FChaosVDSessionData NewSessionData;
133   Вызывает NewSessionData.DataChannelsStatesByName.Reserve(MessageData->DataChannelsStates.Num())
134   Перебор — for (const FChaosVDDataChannelState& ChannelState : MessageData->DataChannelsStates)
136     Вызывает NewSessionData.DataChannelsStatesByName.Emplace(ChannelState.ChannelName, ChannelState)
137   Операция — ;
139   Вызывает InSessionInfo->SetDebuggerData<FChaosVDSessionData>(MoveTemp(NewSessionData))
```

<a id="sym-1418549"></a>

## FChaosVDSessionInfo::GetConnectionDetails

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosVDRemoteSessionsManager.cpp, строка 147 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS const FChaosVDTraceDetails & FChaosVDSessionInfo::GetConnectionDetails()
```

Границы Ctags · строки 147–150

```
149 Возвращает LastKnownConnectionDetails
```

<a id="sym-1418550"></a>

## FChaosVDSessionInfo::GetRecordingMode

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosVDRemoteSessionsManager.cpp, строка 152 · function

```
EChaosVDRecordingMode FChaosVDSessionInfo::GetRecordingMode() const
```

AST · строки 152–155

```
154 Возвращает LastKnownConnectionDetails.Mode
```

<a id="sym-1418551"></a>

## FChaosVDSessionInfo::GetLastRequestedRecordingMode

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosVDRemoteSessionsManager.cpp, строка 157 · function

```
EChaosVDRecordingMode FChaosVDSessionInfo::GetLastRequestedRecordingMode() const
```

AST · строки 157–160

```
159 Возвращает EChaosVDRecordingMode::Invalid
```

<a id="sym-1418552"></a>

## FChaosVDSessionInfo::SetLastRequestedRecordingMode

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosVDRemoteSessionsManager.cpp, строка 162 · function

```
void FChaosVDSessionInfo::SetLastRequestedRecordingMode(EChaosVDRecordingMode NewRecordingMode)
```

Выполняет присваивание LastRequestedRecordingMode из NewRecordingMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 162–165

```
164 Записывает в LastRequestedRecordingMode значение NewRecordingMode
```

<a id="sym-1418553"></a>

## FChaosVDSessionInfo::IsConnected

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosVDRemoteSessionsManager.cpp, строка 167 · function

```
bool FChaosVDSessionInfo::IsConnected() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 167–170

```
169 Возвращает false
```

<a id="sym-1418554"></a>

## FChaosVDMultiSessionInfo::GetRecordingMode

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosVDRemoteSessionsManager.cpp, строка 172 · function

```
EChaosVDRecordingMode FChaosVDMultiSessionInfo::GetRecordingMode() const
```

AST · строки 172–190

```
174 Объявляет — EChaosVDRecordingMode FirstValidInstanceRecordingMode = EChaosVDRecordingMode::Invalid;
175 Вызывает EnumerateInnerSessions([&FirstValidInstanceRecordingMode](const TSharedRef<FChaosVDSessionInfo>& InSessionRef) { EChaosVDRecordingMode RecordingMode = InSessionRef->GetRecordingMode(); if (RecordingMode == EChaosVDRecordingMode::Invalid) { // In multi-session, all recordings will have the same recording mode, but not of them might report connected state at the same time // Therefore we need to continue searching until one of the session has a valid state before giving up. return true; } FirstValidInstanceRecordingMode = RecordingMode; return false; })
189 Возвращает FirstValidInstanceRecordingMode
```

<a id="sym-1418555"></a>

## FChaosVDMultiSessionInfo::GetRecordingMode::__anonf72965c10602

Source/Runtime/Experimental/ChaosSolverEngine/Private/Chaos/ChaosVDRemoteSessionsManager.cpp, строка 176 · function

```
FChaosVDMultiSessionInfo::GetRecordingMode::__anonf72965c10602(const TSharedRef<FChaosVDSessionInfo>& InSessionRef)
```

Лямбда AST · строки 176–187

```
175 Захват лямбды — [&FirstValidInstanceRecordingMode]
177 Объявляет — EChaosVDRecordingMode RecordingMode = InSessionRef->GetRecordingMode();
178 Если (RecordingMode == EChaosVDRecordingMode::Invalid)
182   Возвращает true
185 Записывает в FirstValidInstanceRecordingMode значение RecordingMode
186 Возвращает false
```

<a id="sym-1418556"></a>

## UChaosDebugDrawComponent::UChaosDebugDrawComponent

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosDebugDrawComponent.h, строка 20 · prototype

```
UChaosDebugDrawComponent::UChaosDebugDrawComponent()
```

[Разбор связанной реализации](symbols-1419.md#sym-1418384)

<a id="sym-1418557"></a>

## UChaosDebugDrawComponent::TickComponent

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosDebugDrawComponent.h, строка 23 · prototype

```
void UChaosDebugDrawComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418390)

Комментарий исходника

```
~ Begin UActorComponent interface
```

<a id="sym-1418558"></a>

## UChaosDebugDrawComponent::BeginPlay

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosDebugDrawComponent.h, строка 24 · prototype

```
void UChaosDebugDrawComponent::BeginPlay()
```

[Разбор связанной реализации](symbols-1419.md#sym-1418386)

<a id="sym-1418559"></a>

## UChaosDebugDrawComponent::EndPlay

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosDebugDrawComponent.h, строка 25 · prototype

```
void UChaosDebugDrawComponent::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418387)

<a id="sym-1418560"></a>

## UChaosDebugDrawComponent::BeginDestroy

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosDebugDrawComponent.h, строка 26 · prototype

```
void UChaosDebugDrawComponent::BeginDestroy()
```

[Разбор связанной реализации](symbols-1419.md#sym-1418385)

<a id="sym-1418561"></a>

## UChaosDebugDrawComponent::BindWorldDelegates

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosDebugDrawComponent.h, строка 29 · prototype

```
void UChaosDebugDrawComponent::BindWorldDelegates()
```

[Разбор связанной реализации](symbols-1419.md#sym-1418391)

<a id="sym-1418562"></a>

## UChaosDebugDrawComponent::OnRegister

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosDebugDrawComponent.h, строка 33 · prototype

```
void UChaosDebugDrawComponent::OnRegister()
```

[Разбор связанной реализации](symbols-1419.md#sym-1418388)

<a id="sym-1418563"></a>

## UChaosDebugDrawComponent::OnUnregister

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosDebugDrawComponent.h, строка 34 · prototype

```
void UChaosDebugDrawComponent::OnUnregister()
```

[Разбор связанной реализации](symbols-1419.md#sym-1418389)

<a id="sym-1418564"></a>

## UChaosDebugDrawComponent::HandlePostWorldInitialization

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosDebugDrawComponent.h, строка 38 · prototype

```
void UChaosDebugDrawComponent::HandlePostWorldInitialization(UWorld * World,const UWorld::InitializationValues IVS)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418392)

<a id="sym-1418565"></a>

## UChaosDebugDrawComponent::CreateDebugDrawActor

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosDebugDrawComponent.h, строка 39 · prototype

```
void UChaosDebugDrawComponent::CreateDebugDrawActor(UWorld * World)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418393)

<a id="sym-1418566"></a>

## UChaosDebugDrawSubsystem::ShouldCreateSubsystem

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosDebugDrawSubsystem.h, строка 21 · prototype

```
bool UChaosDebugDrawSubsystem::ShouldCreateSubsystem(UObject * Outer) const
```

[Разбор связанной реализации](symbols-1419.md#sym-1418419)

<a id="sym-1418567"></a>

## UChaosDebugDrawSubsystem::PostInitialize

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosDebugDrawSubsystem.h, строка 22 · prototype

```
void UChaosDebugDrawSubsystem::PostInitialize()
```

[Разбор связанной реализации](symbols-1419.md#sym-1418420)

<a id="sym-1418568"></a>

## UChaosDebugDrawSubsystem::Deinitialize

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosDebugDrawSubsystem.h, строка 23 · prototype

```
void UChaosDebugDrawSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-1419.md#sym-1418421)

<a id="sym-1418569"></a>

## UChaosDebugDrawSubsystem::Startup

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosDebugDrawSubsystem.h, строка 25 · prototype

```
void UChaosDebugDrawSubsystem::Startup()
```

[Разбор связанной реализации](symbols-1419.md#sym-1418422)

<a id="sym-1418570"></a>

## UChaosDebugDrawSubsystem::Shutdown

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosDebugDrawSubsystem.h, строка 26 · prototype

```
void UChaosDebugDrawSubsystem::Shutdown()
```

[Разбор связанной реализации](symbols-1419.md#sym-1418423)

<a id="sym-1418571"></a>

## UChaosDebugDrawSubsystem::GetDebugDrawScene

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosDebugDrawSubsystem.h, строка 31 · function

```
const ChaosDD::Private::FChaosDDScenePtr & UChaosDebugDrawSubsystem::GetDebugDrawScene() const
```

Границы Ctags · строки 31–31

```
31 Возвращает CDDScene
```

<a id="sym-1418572"></a>

## UChaosDebugDrawSubsystem::RenderScene

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosDebugDrawSubsystem.h, строка 35 · prototype

```
void UChaosDebugDrawSubsystem::RenderScene(FChaosDDRenderer & Renderer,const ChaosDD::Private::FChaosDDScenePtr & Scene)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418428)

<a id="sym-1418573"></a>

## UChaosDebugDrawSubsystem::RenderFrame

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosDebugDrawSubsystem.h, строка 36 · prototype

```
void UChaosDebugDrawSubsystem::RenderFrame(FChaosDDRenderer & Renderer,const ChaosDD::Private::FChaosDDFramePtr & Frame)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418429)

<a id="sym-1418574"></a>

## UChaosDebugDrawSubsystem::OnWorldTickStart

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosDebugDrawSubsystem.h, строка 37 · prototype

```
void UChaosDebugDrawSubsystem::OnWorldTickStart(ELevelTick TickType,float Dt)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418424)

<a id="sym-1418575"></a>

## UChaosDebugDrawSubsystem::OnWorldTickEnd

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosDebugDrawSubsystem.h, строка 38 · prototype

```
void UChaosDebugDrawSubsystem::OnWorldTickEnd(ELevelTick TickType,float Dt)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418425)

<a id="sym-1418576"></a>

## UChaosDebugDrawSubsystem::UpdateDrawRegion

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosDebugDrawSubsystem.h, строка 39 · prototype

```
void UChaosDebugDrawSubsystem::UpdateDrawRegion()
```

[Разбор связанной реализации](symbols-1419.md#sym-1418426)

<a id="sym-1418577"></a>

## UChaosDebugDrawSubsystem::RenderScene

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosDebugDrawSubsystem.h, строка 40 · prototype

```
void UChaosDebugDrawSubsystem::RenderScene()
```

[Разбор связанной реализации](symbols-1419.md#sym-1418427)

<a id="sym-1418578"></a>

## UChaosDebugDrawSubsystem::StaticOnWorldTickStart

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosDebugDrawSubsystem.h, строка 41 · prototype

```
void UChaosDebugDrawSubsystem::StaticOnWorldTickStart(UWorld * World,ELevelTick TickType,float Dt)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418432)

<a id="sym-1418579"></a>

## UChaosDebugDrawSubsystem::StaticOnWorldTickEnd

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosDebugDrawSubsystem.h, строка 42 · prototype

```
void UChaosDebugDrawSubsystem::StaticOnWorldTickEnd(UWorld * World,ELevelTick TickType,float Dt)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418433)

<a id="sym-1418580"></a>

## UChaosEventListenerComponent::UChaosEventListenerComponent

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosEventListenerComponent.h, строка 30 · prototype

```
UChaosEventListenerComponent::UChaosEventListenerComponent()
```

[Разбор связанной реализации](symbols-1419.md#sym-1418434)

<a id="sym-1418581"></a>

## UChaosEventListenerComponent::TickComponent

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosEventListenerComponent.h, строка 33 · prototype

```
void UChaosEventListenerComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418435)

Комментарий исходника

```
~ Begin UActorComponent interface
```

<a id="sym-1418582"></a>

## UChaosGameplayEventDispatcher::UChaosGameplayEventDispatcher

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosGameplayEventDispatcher.h, строка 86 · prototype

```
UChaosGameplayEventDispatcher::UChaosGameplayEventDispatcher()
```

[Разбор связанной реализации](symbols-1419.md#sym-1418436)

<a id="sym-1418583"></a>

## UChaosGameplayEventDispatcher::OnRegister

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosGameplayEventDispatcher.h, строка 88 · prototype

```
void UChaosGameplayEventDispatcher::OnRegister()
```

[Разбор связанной реализации](symbols-1419.md#sym-1418437)

<a id="sym-1418584"></a>

## UChaosGameplayEventDispatcher::OnUnregister

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosGameplayEventDispatcher.h, строка 89 · prototype

```
void UChaosGameplayEventDispatcher::OnUnregister()
```

[Разбор связанной реализации](symbols-1419.md#sym-1418438)

<a id="sym-1418585"></a>

## UChaosGameplayEventDispatcher::RegisterChaosEvents

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosGameplayEventDispatcher.h, строка 91 · prototype

```
void UChaosGameplayEventDispatcher::RegisterChaosEvents()
```

[Разбор связанной реализации](symbols-1419.md#sym-1418454)

<a id="sym-1418586"></a>

## UChaosGameplayEventDispatcher::UnregisterChaosEvents

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosGameplayEventDispatcher.h, строка 92 · prototype

```
void UChaosGameplayEventDispatcher::UnregisterChaosEvents()
```

[Разбор связанной реализации](symbols-1419.md#sym-1418455)

<a id="sym-1418587"></a>

## UChaosGameplayEventDispatcher::operator ==

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosGameplayEventDispatcher.h, строка 103 · function

```
bool UChaosGameplayEventDispatcher::operator ==(const FUniqueContactPairKey & Lhs,const FUniqueContactPairKey & Rhs)
```

AST · строки 103–106

```
105 Возвращает Lhs.Body0 == Rhs.Body0 && Lhs.Body1 == Rhs.Body1
```

<a id="sym-1418588"></a>

## UChaosGameplayEventDispatcher::GetTypeHash

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosGameplayEventDispatcher.h, строка 108 · function

```
uint32 UChaosGameplayEventDispatcher::GetTypeHash(FUniqueContactPairKey const & P)
```

AST · строки 108–111

```
110 Возвращает uint32((PTRINT)P.Body0 ^ ((PTRINT)P.Body1 << 18))
```

<a id="sym-1418589"></a>

## UChaosGameplayEventDispatcher::GetPendingCollisionForContactPair

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosGameplayEventDispatcher.h, строка 114 · prototype

```
FCollisionNotifyInfo & UChaosGameplayEventDispatcher::GetPendingCollisionForContactPair(const void * P0,const void * P1,bool & bNewEntry)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418443)

<a id="sym-1418590"></a>

## UChaosGameplayEventDispatcher::GetPendingChaosCollisionForContactPair

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosGameplayEventDispatcher.h, строка 118 · prototype

```
FChaosPendingCollisionNotify & UChaosGameplayEventDispatcher::GetPendingChaosCollisionForContactPair(const void * P0,const void * P1,bool & bNewEntry)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418444)

<a id="sym-1418591"></a>

## UChaosGameplayEventDispatcher::RegisterForCollisionEvents

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosGameplayEventDispatcher.h, строка 134 · prototype

```
void UChaosGameplayEventDispatcher::RegisterForCollisionEvents(UPrimitiveComponent * ComponentToListenTo,UObject * ObjectToNotify)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418446)

Комментарий исходника

```
Use to subscribe to collision events. 
@param ComponentToListenTo	The component whose collisions will be reported
@param ObjectToNotify		The object that will receive the notifications. Should be a PrimitiveComponent or implement IChaosNotifyHandlerInterface, or both.
```

<a id="sym-1418592"></a>

## UChaosGameplayEventDispatcher::UnRegisterForCollisionEvents

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosGameplayEventDispatcher.h, строка 135 · prototype

```
void UChaosGameplayEventDispatcher::UnRegisterForCollisionEvents(UPrimitiveComponent * ComponentToListenTo,UObject * ObjectToNotify)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418447)

<a id="sym-1418593"></a>

## UChaosGameplayEventDispatcher::RegisterForBreakEvents

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosGameplayEventDispatcher.h, строка 137 · prototype

```
void UChaosGameplayEventDispatcher::RegisterForBreakEvents(UPrimitiveComponent * Component,FOnBreakEventCallback InFunc)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418448)

<a id="sym-1418594"></a>

## UChaosGameplayEventDispatcher::UnRegisterForBreakEvents

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosGameplayEventDispatcher.h, строка 138 · prototype

```
void UChaosGameplayEventDispatcher::UnRegisterForBreakEvents(UPrimitiveComponent * Component)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418449)

<a id="sym-1418595"></a>

## UChaosGameplayEventDispatcher::RegisterForRemovalEvents

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosGameplayEventDispatcher.h, строка 140 · prototype

```
void UChaosGameplayEventDispatcher::RegisterForRemovalEvents(UPrimitiveComponent * Component,FOnRemovalEventCallback InFunc)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418450)

<a id="sym-1418596"></a>

## UChaosGameplayEventDispatcher::UnRegisterForRemovalEvents

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosGameplayEventDispatcher.h, строка 141 · prototype

```
void UChaosGameplayEventDispatcher::UnRegisterForRemovalEvents(UPrimitiveComponent * Component)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418451)

<a id="sym-1418597"></a>

## UChaosGameplayEventDispatcher::RegisterForCrumblingEvents

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosGameplayEventDispatcher.h, строка 143 · prototype

```
void UChaosGameplayEventDispatcher::RegisterForCrumblingEvents(UPrimitiveComponent * Component,FOnCrumblingEventCallback InFunc)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418452)

<a id="sym-1418598"></a>

## UChaosGameplayEventDispatcher::UnRegisterForCrumblingEvents

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosGameplayEventDispatcher.h, строка 144 · prototype

```
void UChaosGameplayEventDispatcher::UnRegisterForCrumblingEvents(UPrimitiveComponent * Component)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418453)

<a id="sym-1418599"></a>

## UChaosGameplayEventDispatcher::DispatchPendingCollisionNotifies

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosGameplayEventDispatcher.h, строка 166 · prototype

```
void UChaosGameplayEventDispatcher::DispatchPendingCollisionNotifies()
```

[Разбор связанной реализации](symbols-1419.md#sym-1418445)

<a id="sym-1418600"></a>

## UChaosGameplayEventDispatcher::FillPhysicsProxy

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosGameplayEventDispatcher.h, строка 169 · prototype

```
void UChaosGameplayEventDispatcher::FillPhysicsProxy(FPhysScene_Chaos & Scene,TArray<UObject * > & Result,EventIterator & It)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418456)

<a id="sym-1418601"></a>

## UChaosGameplayEventDispatcher::GetInterestedProxyOwnersForCollisionEvents

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosGameplayEventDispatcher.h, строка 171 · prototype

```
TArray<UObject * > UChaosGameplayEventDispatcher::GetInterestedProxyOwnersForCollisionEvents()
```

[Разбор связанной реализации](symbols-1419.md#sym-1418457)

<a id="sym-1418602"></a>

## UChaosGameplayEventDispatcher::GetInterestedProxyOwnersForBreakingEvents

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosGameplayEventDispatcher.h, строка 172 · prototype

```
TArray<UObject * > UChaosGameplayEventDispatcher::GetInterestedProxyOwnersForBreakingEvents()
```

[Разбор связанной реализации](symbols-1419.md#sym-1418458)

<a id="sym-1418603"></a>

## UChaosGameplayEventDispatcher::GetInterestedProxyOwnersForRemovalEvents

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosGameplayEventDispatcher.h, строка 173 · prototype

```
TArray<UObject * > UChaosGameplayEventDispatcher::GetInterestedProxyOwnersForRemovalEvents()
```

[Разбор связанной реализации](symbols-1419.md#sym-1418459)

<a id="sym-1418604"></a>

## UChaosGameplayEventDispatcher::GetInterestedProxyOwnersForCrumblingEvents

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosGameplayEventDispatcher.h, строка 174 · prototype

```
TArray<UObject * > UChaosGameplayEventDispatcher::GetInterestedProxyOwnersForCrumblingEvents()
```

[Разбор связанной реализации](symbols-1419.md#sym-1418460)

<a id="sym-1418605"></a>

## UChaosGameplayEventDispatcher::HandleCollisionEvents

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosGameplayEventDispatcher.h, строка 177 · prototype

```
void UChaosGameplayEventDispatcher::HandleCollisionEvents(const Chaos::FCollisionEventData & CollisionData)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418461)

Комментарий исходника

```
Chaos Event Handlers
```

<a id="sym-1418606"></a>

## UChaosGameplayEventDispatcher::HandleBreakingEvents

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosGameplayEventDispatcher.h, строка 178 · prototype

```
void UChaosGameplayEventDispatcher::HandleBreakingEvents(const Chaos::FBreakingEventData & BreakingData)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418462)

<a id="sym-1418607"></a>

## UChaosGameplayEventDispatcher::HandleSleepingEvents

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosGameplayEventDispatcher.h, строка 179 · prototype

```
void UChaosGameplayEventDispatcher::HandleSleepingEvents(const Chaos::FSleepingEventData & SleepingData)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418463)

<a id="sym-1418608"></a>

## UChaosGameplayEventDispatcher::HandleRemovalEvents

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosGameplayEventDispatcher.h, строка 180 · prototype

```
void UChaosGameplayEventDispatcher::HandleRemovalEvents(const Chaos::FRemovalEventData & RemovalData)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418464)

<a id="sym-1418609"></a>

## UChaosGameplayEventDispatcher::HandleCrumblingEvents

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosGameplayEventDispatcher.h, строка 181 · prototype

```
void UChaosGameplayEventDispatcher::HandleCrumblingEvents(const Chaos::FCrumblingEventData & CrumblingData)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418465)

<a id="sym-1418610"></a>

## FChaosPhysicsCollisionInfo::FChaosPhysicsCollisionInfo

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosNotifyHandlerInterface.h, строка 17 · prototype

```
FChaosPhysicsCollisionInfo::FChaosPhysicsCollisionInfo()
```

[Разбор связанной реализации](symbols-1419.md#sym-1418469)

<a id="sym-1418611"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosNotifyHandlerInterface.h, строка 55 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnChaosPhysicsCollision,const FChaosPhysicsCollisionInfo &,CollisionInfo)
```

Явное объявление · строки 55–55

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnChaosPhysicsCollision,const FChaosPhysicsCollisionInfo &,CollisionInfo). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1418612"></a>

## IChaosNotifyHandlerInterface::NotifyPhysicsCollision

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosNotifyHandlerInterface.h, строка 70 · function

```
void IChaosNotifyHandlerInterface::NotifyPhysicsCollision(const FChaosPhysicsCollisionInfo & CollisionInfo)
```

Границы Ctags · строки 70–70

```
70 Пустое тело функции.
```

<a id="sym-1418613"></a>

## IChaosNotifyHandlerInterface::DispatchChaosPhysicsCollisionBlueprintEvents

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosNotifyHandlerInterface.h, строка 73 · function

```
void IChaosNotifyHandlerInterface::DispatchChaosPhysicsCollisionBlueprintEvents(const FChaosPhysicsCollisionInfo & CollisionInfo)
```

Границы Ctags · строки 73–73

```
73 Пустое тело функции.
```

<a id="sym-1418614"></a>

## IChaosNotifyHandlerInterface::HandlePhysicsCollision

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosNotifyHandlerInterface.h, строка 76 · prototype

```
void IChaosNotifyHandlerInterface::HandlePhysicsCollision(const FChaosPhysicsCollisionInfo & CollisionInfo)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418467)

Комментарий исходника

```
Entry point for collision notifications, called by the underlying system. Not for overriding.
```

<a id="sym-1418615"></a>

## UChaosSolverEngineBlueprintLibrary::ConvertPhysicsCollisionToHitResult

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosNotifyHandlerInterface.h, строка 92 · prototype

```
FHitResult UChaosSolverEngineBlueprintLibrary::ConvertPhysicsCollisionToHitResult(const FChaosPhysicsCollisionInfo & PhysicsCollision)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418468)

<a id="sym-1418616"></a>

## UChaosSolver::UChaosSolver

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosSolver.h, строка 22 · prototype

```
UChaosSolver::UChaosSolver(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1419.md#sym-1418470)

<a id="sym-1418617"></a>

## UChaosSolver::IsVisible

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosSolver.h, строка 23 · function

```
bool UChaosSolver::IsVisible()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 23–23

```
23 Возвращает true
```

<a id="sym-1418618"></a>

## FChaosDebugSubstepControl::FChaosDebugSubstepControl

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosSolverActor.h, строка 50 · function

```
GENERATED_USTRUCT_BODY () FChaosDebugSubstepControl::FChaosDebugSubstepControl()
```

AST · строки 50–50

```
50 Инициализирует — : bPause(false), bSubstep(false), bStep(false)
50 Пустое тело функции.
```

<a id="sym-1418619"></a>

## FDataflowRigidSolverProxy::FDataflowRigidSolverProxy

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosSolverActor.h, строка 80 · function

```
GENERATED_USTRUCT_BODY () FDataflowRigidSolverProxy::FDataflowRigidSolverProxy()
```

AST · строки 80–81

```
80 Инициализирует — : FDataflowPhysicsSolverProxy()
81 Пустое тело функции.
```

<a id="sym-1418620"></a>

## FDataflowRigidSolverProxy::~FDataflowRigidSolverProxy

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosSolverActor.h, строка 82 · prototype

```
FDataflowRigidSolverProxy::~FDataflowRigidSolverProxy()
```

Явное объявление · строки 82–82

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1418621"></a>

## FDataflowRigidSolverProxy::AdvanceSolverDatas

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosSolverActor.h, строка 85 · prototype

```
void FDataflowRigidSolverProxy::AdvanceSolverDatas(const float DeltaTime)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418478)

Комментарий исходника

```
~ Begin FPhysicsSolverInterface interface
```

<a id="sym-1418622"></a>

## FDataflowRigidSolverProxy::IsValid

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosSolverActor.h, строка 86 · function

```
bool FDataflowRigidSolverProxy::IsValid() const
```

Результат определяет оператор != для левого операнда Solver и правого операнда nullptr.

AST · строки 86–86

```
86 Возвращает Solver != nullptr
```

<a id="sym-1418623"></a>

## FDataflowRigidSolverProxy::GetScriptStruct

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosSolverActor.h, строка 87 · function

```
const UScriptStruct * FDataflowRigidSolverProxy::GetScriptStruct() const
```

Возвращает результат StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–90

```
89 Возвращает StaticStruct()
```

<a id="sym-1418624"></a>

## AChaosSolverActor::SetAsCurrentWorldSolver

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosSolverActor.h, строка 159 · prototype

```
void AChaosSolverActor::SetAsCurrentWorldSolver()
```

[Разбор связанной реализации](symbols-1419.md#sym-1418496)

Комментарий исходника

```
Makes this solver the current world solver. Dynamically spawned objects will have their physics state created in this solver.
```

<a id="sym-1418625"></a>

## AChaosSolverActor::SetSolverActive

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosSolverActor.h, строка 163 · prototype

```
void AChaosSolverActor::SetSolverActive(bool bActive)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418497)

Комментарий исходника

```
Controls whether the solver is able to simulate particles it controls
```

<a id="sym-1418626"></a>

## AChaosSolverActor::GetSimulationName

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosSolverActor.h, строка 166 · function

```
FString AChaosSolverActor::GetSimulationName() const
```

Возвращает результат GetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–166

```
166 Возвращает GetName()
```

<a id="sym-1418627"></a>

## AChaosSolverActor::GetSimulationAsset

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosSolverActor.h, строка 167 · function

```
FDataflowSimulationAsset & AChaosSolverActor::GetSimulationAsset()
```

Границы Ctags · строки 167–167

```
167 Возвращает SimulationAsset
```

<a id="sym-1418628"></a>

## AChaosSolverActor::GetSimulationAsset

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosSolverActor.h, строка 168 · function

```
const FDataflowSimulationAsset & AChaosSolverActor::GetSimulationAsset() const
```

Границы Ctags · строки 168–168

```
168 Возвращает SimulationAsset
```

<a id="sym-1418629"></a>

## AChaosSolverActor::GetSimulationProxy

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosSolverActor.h, строка 169 · function

```
FDataflowSimulationProxy * AChaosSolverActor::GetSimulationProxy()
```

Применяет унарный оператор & к RigidSolverProxy и возвращает результат.

AST · строки 169–169

```
169 Возвращает &RigidSolverProxy
```

<a id="sym-1418630"></a>

## AChaosSolverActor::GetSimulationProxy

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosSolverActor.h, строка 170 · function

```
const FDataflowSimulationProxy * AChaosSolverActor::GetSimulationProxy() const
```

Применяет унарный оператор & к RigidSolverProxy и возвращает результат.

AST · строки 170–170

```
170 Возвращает &RigidSolverProxy
```

<a id="sym-1418631"></a>

## AChaosSolverActor::BuildSimulationProxy

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosSolverActor.h, строка 171 · prototype

```
void AChaosSolverActor::BuildSimulationProxy()
```

[Разбор связанной реализации](symbols-1419.md#sym-1418498)

<a id="sym-1418632"></a>

## AChaosSolverActor::ResetSimulationProxy

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosSolverActor.h, строка 172 · prototype

```
void AChaosSolverActor::ResetSimulationProxy()
```

[Разбор связанной реализации](symbols-1419.md#sym-1418499)

<a id="sym-1418633"></a>

## AChaosSolverActor::WriteToSimulation

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosSolverActor.h, строка 173 · prototype

```
void AChaosSolverActor::WriteToSimulation(const float DeltaTime,const bool bAsyncTask)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418500)

<a id="sym-1418634"></a>

## AChaosSolverActor::ReadFromSimulation

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosSolverActor.h, строка 174 · prototype

```
void AChaosSolverActor::ReadFromSimulation(const float DeltaTime,const bool bAsyncTask)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418501)

<a id="sym-1418635"></a>

## AChaosSolverActor::GetGameplayEventDispatcher

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosSolverActor.h, строка 183 · function

```
UChaosGameplayEventDispatcher * AChaosSolverActor::GetGameplayEventDispatcher() const
```

AST · строки 183–183

```
183 Возвращает GameplayEventDispatcherComponent
```

<a id="sym-1418636"></a>

## AChaosSolverActor::GetPhysicsScene

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosSolverActor.h, строка 185 · function

```
TSharedPtr<FPhysScene_Chaos> AChaosSolverActor::GetPhysicsScene() const
```

AST · строки 185–185

```
185 Возвращает PhysScene
```

<a id="sym-1418637"></a>

## AChaosSolverActor::GetSolver

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosSolverActor.h, строка 186 · function

```
Chaos::FPhysicsSolver * AChaosSolverActor::GetSolver() const
```

AST · строки 186–186

```
186 Возвращает RigidSolverProxy.Solver
```

<a id="sym-1418638"></a>

## AChaosSolverActor::PreRegisterAllComponents

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosSolverActor.h, строка 188 · prototype

```
void AChaosSolverActor::PreRegisterAllComponents()
```

[Разбор связанной реализации](symbols-1419.md#sym-1418491)

<a id="sym-1418639"></a>

## AChaosSolverActor::PostRegisterAllComponents

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosSolverActor.h, строка 189 · prototype

```
void AChaosSolverActor::PostRegisterAllComponents()
```

[Разбор связанной реализации](symbols-1419.md#sym-1418492)

<a id="sym-1418640"></a>

## AChaosSolverActor::PreInitializeComponents

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosSolverActor.h, строка 190 · prototype

```
void AChaosSolverActor::PreInitializeComponents()
```

[Разбор связанной реализации](symbols-1419.md#sym-1418481)

<a id="sym-1418641"></a>

## AChaosSolverActor::PostUnregisterAllComponents

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosSolverActor.h, строка 191 · prototype

```
void AChaosSolverActor::PostUnregisterAllComponents()
```

[Разбор связанной реализации](symbols-1419.md#sym-1418493)

<a id="sym-1418642"></a>

## AChaosSolverActor::BeginPlay

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosSolverActor.h, строка 193 · prototype

```
void AChaosSolverActor::BeginPlay()
```

[Разбор связанной реализации](symbols-1419.md#sym-1418484)

<a id="sym-1418643"></a>

## AChaosSolverActor::EndPlay

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosSolverActor.h, строка 194 · prototype

```
void AChaosSolverActor::EndPlay(const EEndPlayReason::Type ReasonEnd)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418486)

<a id="sym-1418644"></a>

## AChaosSolverActor::PostEditChangeProperty

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosSolverActor.h, строка 198 · prototype

```
void AChaosSolverActor::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418502)

<a id="sym-1418645"></a>

## AChaosSolverActor::CanEditChange

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosSolverActor.h, строка 199 · prototype

```
bool AChaosSolverActor::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-1419.md#sym-1418504)

<a id="sym-1418646"></a>

## AChaosSolverActor::PostLoad

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosSolverActor.h, строка 201 · prototype

```
void AChaosSolverActor::PostLoad()
```

[Разбор связанной реализации](symbols-1419.md#sym-1418488)

<a id="sym-1418647"></a>

## AChaosSolverActor::Serialize

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosSolverActor.h, строка 202 · prototype

```
void AChaosSolverActor::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418490)

<a id="sym-1418648"></a>

## AChaosSolverActor::PostDuplicate

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosSolverActor.h, строка 203 · prototype

```
void AChaosSolverActor::PostDuplicate(EDuplicateMode::Type DuplicateMode)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418494)

<a id="sym-1418649"></a>

## AChaosSolverActor::MakeFloor

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosSolverActor.h, строка 213 · prototype

```
void AChaosSolverActor::MakeFloor()
```

[Разбор связанной реализации](symbols-1419.md#sym-1418495)

Комментарий исходника

```
If floor is enabled, make a particle to represent it
```

<a id="sym-1418650"></a>

## AChaosSolverActor::ConditionalCreateSolver

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosSolverActor.h, строка 221 · prototype

```
void AChaosSolverActor::ConditionalCreateSolver()
```

[Разбор связанной реализации](symbols-1419.md#sym-1418482)

Комментарий исходника

```
Ensure that the solver actor has a valid solver and scene
```

<a id="sym-1418651"></a>

## AChaosSolverActor::MigrateSolver

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosSolverActor.h, строка 224 · prototype

```
void AChaosSolverActor::MigrateSolver() const
```

[Разбор связанной реализации](symbols-1419.md#sym-1418483)

Комментарий исходника

```
Migrate the solver onto the right owner (World vs Actor)
```

<a id="sym-1418652"></a>

## IChaosSolverEnginePlugin::Get

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosSolverEnginePlugin.h, строка 24 · function

```
IChaosSolverEnginePlugin & IChaosSolverEnginePlugin::Get()
```

Границы Ctags · строки 24–27

```
26 Возвращает FModuleManager::LoadModuleChecked< IChaosSolverEnginePlugin >( "ChaosSolverEnginePlugin" )
```

<a id="sym-1418653"></a>

## IChaosSolverEnginePlugin::IsAvailable

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosSolverEnginePlugin.h, строка 34 · function

```
bool IChaosSolverEnginePlugin::IsAvailable()
```

AST · строки 34–37

```
36 Возвращает FModuleManager::Get().IsModuleLoaded( "ChaosSolverEnginePlugin" )
```

<a id="sym-1418654"></a>

## UChaosSolverSettings::UChaosSolverSettings

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosSolverSettings.h, строка 20 · prototype

```
UChaosSolverSettings::UChaosSolverSettings()
```

[Разбор связанной реализации](symbols-1419.md#sym-1418512)

<a id="sym-1418655"></a>

## UChaosSolverSettings::GetSolverActorClass

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosSolverSettings.h, строка 23 · prototype

```
UClass * UChaosSolverSettings::GetSolverActorClass() const
```

[Разбор связанной реализации](symbols-1419.md#sym-1418513)

Комментарий исходника

```
IChaosSolverActorClassProvider interface
```

<a id="sym-1418656"></a>

## UChaosSolverSettings::PostEditChangeProperty

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosSolverSettings.h, строка 30 · prototype

```
void UChaosSolverSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418517)

<a id="sym-1418657"></a>

## UChaosSolverSettings::PostInitProperties

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosSolverSettings.h, строка 33 · prototype

```
void UChaosSolverSettings::PostInitProperties()
```

[Разбор связанной реализации](symbols-1419.md#sym-1418518)

<a id="sym-1418658"></a>

## UChaosSolverSettings::PostReloadConfig

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosSolverSettings.h, строка 34 · prototype

```
void UChaosSolverSettings::PostReloadConfig(class FProperty * PropertyThatWasLoaded)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418519)

<a id="sym-1418659"></a>

## UChaosSolverSettings::UpdateProperty

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosSolverSettings.h, строка 40 · prototype

```
void UChaosSolverSettings::UpdateProperty(FProperty * InProperty)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418514)

Комментарий исходника

```
Chaos can't read the properties here as it doesn't depend on engine, the
following functions push changes to the chaos module as properties change
```

<a id="sym-1418660"></a>

## UChaosSolverSettings::UpdateAllProperties

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosSolverSettings.h, строка 41 · prototype

```
void UChaosSolverSettings::UpdateAllProperties()
```

[Разбор связанной реализации](symbols-1419.md#sym-1418515)

<a id="sym-1418661"></a>

## UChaosSolverSettings::RegisterSolverActorProvider

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosSolverSettings.h, строка 42 · prototype

```
void UChaosSolverSettings::RegisterSolverActorProvider()
```

[Разбор связанной реализации](symbols-1419.md#sym-1418516)

<a id="sym-1418662"></a>

## FChaosVDEngineEditorBridge::FChaosVDEngineEditorBridge

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosVDEngineEditorBridge.h, строка 49 · prototype

```
FChaosVDEngineEditorBridge::FChaosVDEngineEditorBridge()
```

[Разбор связанной реализации](symbols-1419.md#sym-1418532)

<a id="sym-1418663"></a>

## FChaosVDEngineEditorBridge::~FChaosVDEngineEditorBridge

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosVDEngineEditorBridge.h, строка 51 · prototype

```
FChaosVDEngineEditorBridge::~FChaosVDEngineEditorBridge()
```

Явное объявление · строки 51–51

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1418664"></a>

## FChaosVDEngineEditorBridge::Get

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosVDEngineEditorBridge.h, строка 53 · prototype

```
FChaosVDEngineEditorBridge & FChaosVDEngineEditorBridge::Get()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1419.md#sym-1418533) · [вариант 2](symbols-1419.md#sym-1418539)

Употребления имени в той же области · [строка 39](symbols-1419.md#sym-1418510) · [строка 56](symbols-1419.md#sym-1418511)

<a id="sym-1418665"></a>

## FChaosVDEngineEditorBridge::IsInstantiated

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosVDEngineEditorBridge.h, строка 56 · prototype

```
bool FChaosVDEngineEditorBridge::IsInstantiated()
```

[Разбор связанной реализации](symbols-1419.md#sym-1418534)

Комментарий исходника

```
@return Whether the static instance has been created (i.e., Get() was called and teardown is required)
```

<a id="sym-1418666"></a>

## FChaosVDEngineEditorBridge::GetRemoteSessionsManager

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosVDEngineEditorBridge.h, строка 60 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS TSharedPtr<FChaosVDRemoteSessionsManager> FChaosVDEngineEditorBridge::GetRemoteSessionsManager()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 60–63

```
62 Возвращает nullptr
```

<a id="sym-1418667"></a>

## FChaosVDEngineEditorBridge::GetRelayTransportInstance

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosVDEngineEditorBridge.h, строка 68 · function

```
TSharedPtr<Chaos::VD::ITraceDataRelayTransport> FChaosVDEngineEditorBridge::GetRelayTransportInstance()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 68–71

```
70 Возвращает nullptr
```

<a id="sym-1418668"></a>

## FChaosVDEngineEditorBridge::SetExternalTraceRelayInstance

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosVDEngineEditorBridge.h, строка 74 · prototype

```
void FChaosVDEngineEditorBridge::SetExternalTraceRelayInstance(const TSharedPtr<Chaos::VD::ITraceDataRelayTransport> & InExternalTraceRelayInstance)
```

Реализация для этой записи пока не установлена.

<a id="sym-1418669"></a>

## FChaosVDEngineEditorBridge::OnInitializeInternal

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosVDEngineEditorBridge.h, строка 78 · prototype

```
void FChaosVDEngineEditorBridge::OnInitializeInternal()
```

[Разбор связанной реализации](symbols-1419.md#sym-1418537)

<a id="sym-1418670"></a>

## FChaosVDEngineEditorBridge::OnTearDownInternal

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosVDEngineEditorBridge.h, строка 79 · prototype

```
void FChaosVDEngineEditorBridge::OnTearDownInternal()
```

[Разбор связанной реализации](symbols-1419.md#sym-1418538)

<a id="sym-1418671"></a>

## FChaosVDEngineEditorBridge::OnRecordingStartedInternal

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosVDEngineEditorBridge.h, строка 80 · prototype

```
void FChaosVDEngineEditorBridge::OnRecordingStartedInternal()
```

[Разбор связанной реализации](symbols-1419.md#sym-1418523)

<a id="sym-1418672"></a>

## FChaosVDEngineEditorBridge::OnRecordingStoppedInternal

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosVDEngineEditorBridge.h, строка 81 · prototype

```
void FChaosVDEngineEditorBridge::OnRecordingStoppedInternal()
```

[Разбор связанной реализации](symbols-1419.md#sym-1418526)

<a id="sym-1418673"></a>

## FChaosVDEngineEditorBridge::BuildRecordingStatusInternal

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosVDEngineEditorBridge.h, строка 82 · prototype

```
void FChaosVDEngineEditorBridge::BuildRecordingStatusInternal(UE::TraceBasedDebuggers::FRecordingStatusMessage & OutStatusMessage) const
```

[Разбор связанной реализации](symbols-1419.md#sym-1418535)

<a id="sym-1418674"></a>

## FChaosVDEngineEditorBridge::HandleTraceConnectionDetailsUpdated

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosVDEngineEditorBridge.h, строка 84 · prototype

```
void FChaosVDEngineEditorBridge::HandleTraceConnectionDetailsUpdated() const
```

[Разбор связанной реализации](symbols-1419.md#sym-1418527)

<a id="sym-1418675"></a>

## FChaosVDEngineEditorBridge::AddOnScreenRecordingMessage

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosVDEngineEditorBridge.h, строка 85 · prototype

```
bool FChaosVDEngineEditorBridge::AddOnScreenRecordingMessage(float DummyDeltaTime=0.1f)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418520)

<a id="sym-1418676"></a>

## FChaosVDEngineEditorBridge::RemoveOnScreenRecordingMessage

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosVDEngineEditorBridge.h, строка 86 · prototype

```
void FChaosVDEngineEditorBridge::RemoveOnScreenRecordingMessage()
```

[Разбор связанной реализации](symbols-1419.md#sym-1418521)

<a id="sym-1418677"></a>

## FChaosVDEngineEditorBridge::HandleCVDRecordingStarted

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosVDEngineEditorBridge.h, строка 87 · prototype

```
void FChaosVDEngineEditorBridge::HandleCVDRecordingStarted()
```

[Разбор связанной реализации](symbols-1419.md#sym-1418522)

<a id="sym-1418678"></a>

## FChaosVDEngineEditorBridge::HandleCVDPostRecordingStarted

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosVDEngineEditorBridge.h, строка 88 · prototype

```
void FChaosVDEngineEditorBridge::HandleCVDPostRecordingStarted()
```

[Разбор связанной реализации](symbols-1419.md#sym-1418524)

<a id="sym-1418679"></a>

## FChaosVDEngineEditorBridge::HandleCVDRecordingStopped

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosVDEngineEditorBridge.h, строка 89 · prototype

```
void FChaosVDEngineEditorBridge::HandleCVDRecordingStopped()
```

[Разбор связанной реализации](symbols-1419.md#sym-1418525)

<a id="sym-1418680"></a>

## FChaosVDEngineEditorBridge::HandleCVDRecordingStartFailed

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosVDEngineEditorBridge.h, строка 90 · prototype

```
void FChaosVDEngineEditorBridge::HandleCVDRecordingStartFailed(const FText & InFailureReason) const
```

[Разбор связанной реализации](symbols-1419.md#sym-1418528)

<a id="sym-1418681"></a>

## FChaosVDEngineEditorBridge::HandlePIEStarted

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosVDEngineEditorBridge.h, строка 91 · prototype

```
void FChaosVDEngineEditorBridge::HandlePIEStarted(UGameInstance * GameInstance)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418529)

<a id="sym-1418682"></a>

## FChaosVDEngineEditorBridge::HandleDataChannelChanged

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosVDEngineEditorBridge.h, строка 93 · prototype

```
void FChaosVDEngineEditorBridge::HandleDataChannelChanged(TWeakPtr<FChaosVDDataDataChannel> ChannelWeakPtr)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418530)

<a id="sym-1418683"></a>

## FChaosVDEngineEditorBridge::SerializeCollisionChannelsNames

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosVDEngineEditorBridge.h, строка 95 · prototype

```
void FChaosVDEngineEditorBridge::SerializeCollisionChannelsNames()
```

[Разбор связанной реализации](symbols-1419.md#sym-1418531)

<a id="sym-1418684"></a>

## FChaosVDEngineEditorBridge::GenerateParticleMetadata

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosVDEngineEditorBridge.h, строка 97 · prototype

```
FChaosVDParticleMetadata FChaosVDEngineEditorBridge::GenerateParticleMetadata(const IPhysicsProxyBase * ParticleProxy,const Chaos::FGeometryParticleHandle * ParticleHandle)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418536)

<a id="sym-1418685"></a>

## FChaosVDRecordingStatusMessage::FChaosVDRecordingStatusMessage

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosVDRemoteSessionsManager.h, строка 39 · function

```
FChaosVDRecordingStatusMessage::FChaosVDRecordingStatusMessage()
```

AST · строки 39–41

```
40 Пустое тело функции.
```

<a id="sym-1418686"></a>

## FChaosVDRecordingStatusMessage::FChaosVDRecordingStatusMessage

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosVDRemoteSessionsManager.h, строка 43 · prototype

```
FChaosVDRecordingStatusMessage::FChaosVDRecordingStatusMessage(const FChaosVDRecordingStatusMessage & Other)
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1418687"></a>

## FChaosVDRecordingStatusMessage::FChaosVDRecordingStatusMessage

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosVDRemoteSessionsManager.h, строка 44 · prototype

```
FChaosVDRecordingStatusMessage::FChaosVDRecordingStatusMessage(FChaosVDRecordingStatusMessage && Other)
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1418688"></a>

## FChaosVDRecordingStatusMessage::operator =

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosVDRemoteSessionsManager.h, строка 45 · prototype

```
FChaosVDRecordingStatusMessage & FChaosVDRecordingStatusMessage::operator =(const FChaosVDRecordingStatusMessage & Other)
```

Явное объявление · строки 45–45

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1418689"></a>

## FChaosVDRecordingStatusMessage::operator =

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosVDRemoteSessionsManager.h, строка 46 · prototype

```
FChaosVDRecordingStatusMessage & FChaosVDRecordingStatusMessage::operator =(FChaosVDRecordingStatusMessage && Other)
```

Явное объявление · строки 46–46

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1418690"></a>

## FChaosVDRelayTraceDataMessage::FChaosVDRelayTraceDataMessage

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosVDRemoteSessionsManager.h, строка 63 · function

```
FChaosVDRelayTraceDataMessage::FChaosVDRelayTraceDataMessage()
```

AST · строки 63–65

```
64 Пустое тело функции.
```

<a id="sym-1418691"></a>

## FChaosVDRelayTraceStatusMessage::FChaosVDRelayTraceStatusMessage

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosVDRemoteSessionsManager.h, строка 86 · function

```
FChaosVDRelayTraceStatusMessage::FChaosVDRelayTraceStatusMessage()
```

AST · строки 86–88

```
87 Пустое тело функции.
```

<a id="sym-1418692"></a>

## FChaosVDRemoteSessionsHandler::OnCreatingMessageEndpoint

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosVDRemoteSessionsManager.h, строка 170 · prototype

```
UE_API void FChaosVDRemoteSessionsHandler::OnCreatingMessageEndpoint(const TSharedPtr<UE::TraceBasedDebuggers::FRemoteSessionsManager> &,FMessageEndpointBuilder &)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418540)

<a id="sym-1418693"></a>

## FChaosVDRemoteSessionsHandler::OnSubscribingMessageTypes

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosVDRemoteSessionsManager.h, строка 171 · prototype

```
UE_API void FChaosVDRemoteSessionsHandler::OnSubscribingMessageTypes(const TSharedPtr<UE::TraceBasedDebuggers::FRemoteSessionsManager> &,FMessageEndpoint &)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418545)

<a id="sym-1418694"></a>

## FChaosVDRemoteSessionsHandler::OnBuildingFullSessionInfoResponseMessage

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosVDRemoteSessionsManager.h, строка 172 · prototype

```
UE_API void FChaosVDRemoteSessionsHandler::OnBuildingFullSessionInfoResponseMessage(UE::TraceBasedDebuggers::FFullSessionInfoResponseMessage &)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418546)

<a id="sym-1418695"></a>

## FChaosVDRemoteSessionsHandler::OnHandlingFullSessionInfoResponseMessage

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosVDRemoteSessionsManager.h, строка 173 · prototype

```
UE_API void FChaosVDRemoteSessionsHandler::OnHandlingFullSessionInfoResponseMessage(const UE::TraceBasedDebuggers::FFullSessionInfoResponseMessage &,const TSharedPtr<UE::TraceBasedDebuggers::FSessionInfo> &)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418548)

<a id="sym-1418696"></a>

## FChaosVDSessionInfo::FChaosVDSessionInfo

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosVDRemoteSessionsManager.h, строка 205 · function

```
FChaosVDSessionInfo::FChaosVDSessionInfo()
```

AST · строки 205–208

```
205 Инициализирует — : InstanceId(FGuid()), SessionTypeAttributes(EChaosVDRemoteSessionAttributes::CanExpire | EChaosVDRemoteSessionAttributes::SupportsDataChannelChange)
207 Пустое тело функции.
```

<a id="sym-1418697"></a>

## FChaosVDSessionInfo::~FChaosVDSessionInfo

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosVDRemoteSessionsManager.h, строка 210 · prototype

```
FChaosVDSessionInfo::~FChaosVDSessionInfo()
```

Явное объявление · строки 210–210

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1418698"></a>

## FChaosVDSessionInfo::FChaosVDSessionInfo

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosVDRemoteSessionsManager.h, строка 214 · function

```
FChaosVDSessionInfo::FChaosVDSessionInfo(EChaosVDRemoteSessionAttributes InSessionTypeAttributes)
```

AST · строки 214–216

```
214 Инициализирует — : SessionTypeAttributes(InSessionTypeAttributes)
215 Пустое тело функции.
```

<a id="sym-1418699"></a>

## FChaosVDSessionInfo::GetConnectionDetails

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosVDRemoteSessionsManager.h, строка 231 · prototype

```
const FChaosVDTraceDetails & FChaosVDSessionInfo::GetConnectionDetails()
```

[Разбор связанной реализации](symbols-1419.md#sym-1418549)

<a id="sym-1418700"></a>

## FChaosVDSessionInfo::IsRecording

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosVDRemoteSessionsManager.h, строка 233 · prototype

```
bool FChaosVDSessionInfo::IsRecording() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1418701"></a>

## FChaosVDSessionInfo::GetBufferedBytesNum

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosVDRemoteSessionsManager.h, строка 234 · prototype

```
uint64 FChaosVDSessionInfo::GetBufferedBytesNum() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1418702"></a>

## FChaosVDSessionInfo::GetRecordingMode

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosVDRemoteSessionsManager.h, строка 237 · prototype

```
EChaosVDRecordingMode FChaosVDSessionInfo::GetRecordingMode() const
```

[Разбор связанной реализации](symbols-1419.md#sym-1418550)

<a id="sym-1418703"></a>

## FChaosVDSessionInfo::GetLastRequestedRecordingMode

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosVDRemoteSessionsManager.h, строка 239 · prototype

```
EChaosVDRecordingMode FChaosVDSessionInfo::GetLastRequestedRecordingMode() const
```

[Разбор связанной реализации](symbols-1419.md#sym-1418551)

<a id="sym-1418704"></a>

## FChaosVDSessionInfo::SetLastRequestedRecordingMode

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosVDRemoteSessionsManager.h, строка 241 · prototype

```
void FChaosVDSessionInfo::SetLastRequestedRecordingMode(EChaosVDRecordingMode NewRecordingMode)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418552)

<a id="sym-1418705"></a>

## FChaosVDSessionInfo::IsConnected

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosVDRemoteSessionsManager.h, строка 245 · prototype

```
bool FChaosVDSessionInfo::IsConnected() const
```

[Разбор связанной реализации](symbols-1419.md#sym-1418553)

<a id="sym-1418706"></a>

## FChaosVDSessionInfo::GetSessionTypeAttributes

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosVDRemoteSessionsManager.h, строка 247 · function

```
EChaosVDRemoteSessionAttributes FChaosVDSessionInfo::GetSessionTypeAttributes() const
```

AST · строки 247–250

```
249 Возвращает SessionTypeAttributes
```

<a id="sym-1418707"></a>

## FChaosVDSessionInfo::SetReceivedBytesPerSecond

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosVDRemoteSessionsManager.h, строка 252 · prototype

```
void FChaosVDSessionInfo::SetReceivedBytesPerSecond(uint64 InNewBytesPerSecond)
```

Реализация для этой записи пока не установлена.

<a id="sym-1418708"></a>

## FChaosVDSessionInfo::GetReceivedBytesPerSecond

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosVDRemoteSessionsManager.h, строка 253 · prototype

```
uint64 FChaosVDSessionInfo::GetReceivedBytesPerSecond() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1418709"></a>

## FChaosVDMultiSessionInfo::FChaosVDMultiSessionInfo

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosVDRemoteSessionsManager.h, строка 267 · function

```
FChaosVDMultiSessionInfo::FChaosVDMultiSessionInfo()
```

AST · строки 267–269

```
267 Инициализирует — : FChaosVDSessionInfo(EChaosVDRemoteSessionAttributes::IsMultiSessionWrapper)
268 Пустое тело функции.
```

<a id="sym-1418710"></a>

## FChaosVDMultiSessionInfo::~FChaosVDMultiSessionInfo

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosVDRemoteSessionsManager.h, строка 271 · prototype

```
FChaosVDMultiSessionInfo::~FChaosVDMultiSessionInfo()
```

Явное объявление · строки 271–271

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1418711"></a>

## FChaosVDMultiSessionInfo::IsRecording

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosVDRemoteSessionsManager.h, строка 273 · prototype

```
bool FChaosVDMultiSessionInfo::IsRecording() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1418712"></a>

## FChaosVDMultiSessionInfo::GetBufferedBytesNum

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosVDRemoteSessionsManager.h, строка 274 · prototype

```
uint64 FChaosVDMultiSessionInfo::GetBufferedBytesNum() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1418713"></a>

## FChaosVDMultiSessionInfo::GetRecordingMode

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosVDRemoteSessionsManager.h, строка 277 · prototype

```
EChaosVDRecordingMode FChaosVDMultiSessionInfo::GetRecordingMode() const
```

[Разбор связанной реализации](symbols-1419.md#sym-1418554)

<a id="sym-1418714"></a>

## FChaosVDMultiSessionInfo::EnumerateInnerSessions

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosVDRemoteSessionsManager.h, строка 280 · function

```
void FChaosVDMultiSessionInfo::EnumerateInnerSessions(const TCallback & Callback) const
```

AST · строки 280–292

```
282 Перебор — for (const TPair<FGuid, TWeakPtr<FChaosVDSessionInfo>>& InnerSessionWithID : InnerSessionsByInstanceID)
284   Если (const TSharedPtr<FChaosVDSessionInfo> SessionPtr = InnerSessionWithID.Value.Pin())
286     Если (!Callback(SessionPtr.ToSharedRef()))
288       Завершает вызов без значения
```

<a id="sym-1418715"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosVDRemoteSessionsManager.h, строка 297 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogChaosVDRemoteSession,Log,VeryVerbose)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1418716"></a>

## FChaosVDRemoteSessionsManager::FChaosVDRemoteSessionsManager

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosVDRemoteSessionsManager.h, строка 309 · prototype

```
FChaosVDRemoteSessionsManager::FChaosVDRemoteSessionsManager()
```

Реализация для этой записи пока не установлена.

<a id="sym-1418717"></a>

## FChaosVDRemoteSessionsManager::Initialize

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosVDRemoteSessionsManager.h, строка 312 · prototype

```
void FChaosVDRemoteSessionsManager::Initialize(const TSharedPtr<IMessageBus> & InMessageBus)
```

Реализация для этой записи пока не установлена.

<a id="sym-1418718"></a>

## FChaosVDRemoteSessionsManager::OnSessionDiscovered

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosVDRemoteSessionsManager.h, строка 314 · function

```
FChaosVDSessionDiscoverDelegate & FChaosVDRemoteSessionsManager::OnSessionDiscovered()
```

Границы Ctags · строки 314–317

```
316 Возвращает SessionDiscoveredDelegate
```

<a id="sym-1418719"></a>

## FChaosVDRemoteSessionsManager::OnSessionExpired

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosVDRemoteSessionsManager.h, строка 319 · function

```
FChaosVDSessionDiscoverDelegate & FChaosVDRemoteSessionsManager::OnSessionExpired()
```

Границы Ctags · строки 319–322

```
321 Возвращает SessionExpiredDelegate
```

<a id="sym-1418720"></a>

## FChaosVDRemoteSessionsManager::SendStartRecordingCommand

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosVDRemoteSessionsManager.h, строка 329 · prototype

```
void FChaosVDRemoteSessionsManager::SendStartRecordingCommand(const FMessageAddress & InDestinationAddress,const FChaosVDStartRecordingCommandMessage & RecordingStartCommandParams)
```

Комментарий исходника

```
Issues a command to the provided address that will start a CVD recording
@param InDestinationAddress Message bus address that will execute the command
@param RecordingStartCommandParams Desired parameters to be used to start the recording
```

<a id="sym-1418721"></a>

## FChaosVDRemoteSessionsManager::SendDataChannelStateChangeCommand

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosVDRemoteSessionsManager.h, строка 336 · prototype

```
void FChaosVDRemoteSessionsManager::SendDataChannelStateChangeCommand(const FMessageAddress & InDestinationAddress,const FChaosVDChannelStateChangeCommandMessage & InNewStateData)
```

Комментарий исходника

```
Issues a command to the provided address to change the state of a data channel
	@param InDestinationAddress Message bus address that will execute the command
	@param InNewStateData New data channel state to apply in the receiving instance
```

<a id="sym-1418722"></a>

## FChaosVDRemoteSessionsManager::GetSessionInfo

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosVDRemoteSessionsManager.h, строка 342 · prototype

```
TWeakPtr<FChaosVDSessionInfo> FChaosVDRemoteSessionsManager::GetSessionInfo(FGuid Id)
```

Комментарий исходника

```
Returns the session info object for the provided ID 
@param Id CVD SessionID
```

<a id="sym-1418723"></a>

## FChaosVDRemoteSessionsManager::GetFirstAvailableSingleSessionInfo

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosVDRemoteSessionsManager.h, строка 347 · prototype

```
TWeakPtr<FChaosVDSessionInfo> FChaosVDRemoteSessionsManager::GetFirstAvailableSingleSessionInfo()
```

Комментарий исходника

```
Returns the first available session info
```

<a id="sym-1418724"></a>

## FChaosVDRemoteSessionsManager::EnumerateActiveSessions

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosVDRemoteSessionsManager.h, строка 354 · function

```
void FChaosVDRemoteSessionsManager::EnumerateActiveSessions(const CallbackType & Callback)
```

AST · строки 354–368

```
356 Перебор — for (const TPair<FGuid, TSharedPtr<FChaosVDSessionInfo>>& ActiveSession : ActiveSessionsByInstanceId)
358   Если (ActiveSession.Value)
360     Объявляет — bool bContinue = Callback(ActiveSession.Value.ToSharedRef());
362     Если (!bContinue)
364       Завершает вызов без значения
```

<a id="sym-1418725"></a>

## FChaosVDRemoteSessionsManager::PublishRecordingStatusUpdate

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosVDRemoteSessionsManager.h, строка 374 · prototype

```
void FChaosVDRemoteSessionsManager::PublishRecordingStatusUpdate(const FChaosVDRecordingStatusMessage & InUpdateMessage)
```

Комментарий исходника

```
Broadcast to the network a recording state update
@param InUpdateMessage latest recording state of the issuing instance
```

<a id="sym-1418726"></a>

## FChaosVDRemoteSessionsManager::PublishTraceConnectionDetailsUpdate

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosVDRemoteSessionsManager.h, строка 380 · prototype

```
void FChaosVDRemoteSessionsManager::PublishTraceConnectionDetailsUpdate(const FChaosVDTraceConnectionDetailsMessage & InUpdateMessage)
```

Комментарий исходника

```
Broadcast to the network new trace connection details as they become available
@param InUpdateMessage latest connection details
```

<a id="sym-1418727"></a>

## FChaosVDRemoteSessionsManager::PublishDataChannelStateChangeUpdate

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosVDRemoteSessionsManager.h, строка 386 · prototype

```
void FChaosVDRemoteSessionsManager::PublishDataChannelStateChangeUpdate(const FChaosVDChannelStateChangeResponseMessage & InNewStateData)
```

Комментарий исходника

```
Broadcast to the network a data channel state update
@param InNewStateData latest data channel state of the issuing instance
```

<a id="sym-1418728"></a>

## FChaosVDRemoteSessionsManager::OnSessionRecordingStarted

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosVDRemoteSessionsManager.h, строка 391 · function

```
FChaosVDRecordingStateChangeDelegate & FChaosVDRemoteSessionsManager::OnSessionRecordingStarted()
```

Границы Ctags · строки 391–394

```
393 Возвращает RecordingStartedDelegate
```

<a id="sym-1418729"></a>

## FChaosVDRemoteSessionsManager::OnSessionRecordingStopped

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosVDRemoteSessionsManager.h, строка 399 · function

```
FChaosVDRecordingStateChangeDelegate & FChaosVDRemoteSessionsManager::OnSessionRecordingStopped()
```

Границы Ctags · строки 399–402

```
401 Возвращает RecordingStoppedDelegate
```

<a id="sym-1418730"></a>

## Chaos::VD::ITraceDataRelayTransport::~ITraceDataRelayTransport

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosVDTraceRelayTransport.h, строка 46 · prototype

```
Chaos::VD::ITraceDataRelayTransport::~ITraceDataRelayTransport()
```

Явное объявление · строки 46–46

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1418731"></a>

## Chaos::VD::ITraceDataRelayTransport::Initialize

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosVDTraceRelayTransport.h, строка 48 · prototype

```
void Chaos::VD::ITraceDataRelayTransport::Initialize()
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1418732"></a>

## Chaos::VD::ITraceDataRelayTransport::Shutdown

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosVDTraceRelayTransport.h, строка 49 · prototype

```
void Chaos::VD::ITraceDataRelayTransport::Shutdown()
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1418733"></a>

## Chaos::VD::ITraceDataRelayTransport::DECLARE_DELEGATE_OneParam

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosVDTraceRelayTransport.h, строка 51 · prototype

```
Chaos::VD::ITraceDataRelayTransport::DECLARE_DELEGATE_OneParam(FProcessReceivedRelayDataDelegate,const TConstArrayView<uint8> DataPacket)
```

Явное объявление · строки 51–51

```
Объявляет одноадресный делегат. Аргументы объявления — (FProcessReceivedRelayDataDelegate,const TConstArrayView<uint8> DataPacket). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1418734"></a>

## Chaos::VD::ITraceDataRelayTransport::RegisterRelayDataReceiverForSessionID

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosVDTraceRelayTransport.h, строка 52 · prototype

```
void Chaos::VD::ITraceDataRelayTransport::RegisterRelayDataReceiverForSessionID(FGuid RemoteSessionID,const FProcessReceivedRelayDataDelegate & InProcessDataDelegate)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1418735"></a>

## Chaos::VD::ITraceDataRelayTransport::UnregisterRelayDataReceiverForSessionID

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosVDTraceRelayTransport.h, строка 53 · prototype

```
void Chaos::VD::ITraceDataRelayTransport::UnregisterRelayDataReceiverForSessionID(FGuid RemoteSessionID)
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1418736"></a>

## Chaos::VD::ITraceDataRelayTransport::RelayTraceDataFromWriter

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosVDTraceRelayTransport.h, строка 55 · prototype

```
void Chaos::VD::ITraceDataRelayTransport::RelayTraceDataFromWriter(FRelayTraceWriter & InRelayTraceWriter)
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1418737"></a>

## Chaos::VD::ITraceDataRelayTransport::GetConnectionInfo

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosVDTraceRelayTransport.h, строка 57 · prototype

```
FRelayConnectionInfo Chaos::VD::ITraceDataRelayTransport::GetConnectionInfo()
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1418738"></a>

## Chaos::VD::ITraceDataRelayTransport::ConnectToRelay

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosVDTraceRelayTransport.h, строка 58 · prototype

```
EConnectionAttemptResult Chaos::VD::ITraceDataRelayTransport::ConnectToRelay(FGuid RemoteSessionID,const FRelayConnectionInfo ConnectionInfo)
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1418739"></a>

## Chaos::VD::ITraceDataRelayTransport::GetConnectionAttemptResult

Source/Runtime/Experimental/ChaosSolverEngine/Public/Chaos/ChaosVDTraceRelayTransport.h, строка 59 · prototype

```
EConnectionAttemptResult Chaos::VD::ITraceDataRelayTransport::GetConnectionAttemptResult(FGuid RemoteSessionID)
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1418740"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::Union

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Algorithms/AabbTreeAlgorithm.cpp, строка 7 · function

```
FAABB3 Chaos::SpatialPartition::AabbTreeAlgorithm::Union(const FAABB3 & Aabb0,const FAABB3 & Aabb1)
```

AST · строки 7–12

```
9 Объявляет — FAABB3 Result = Aabb0;
10 Вызывает Result.GrowToInclude(Aabb1)
11 Возвращает Result
```

<a id="sym-1418741"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::ComputeDeltaSurfaceArea

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Algorithms/AabbTreeAlgorithm.cpp, строка 14 · function

```
FReal Chaos::SpatialPartition::AabbTreeAlgorithm::ComputeDeltaSurfaceArea(const FAABB3 & OldAabb,const FAABB3 & AabbToInclude)
```

AST · строки 14–20

```
16 Объявляет — const FReal OldArea = OldAabb.GetArea();
17 Объявляет — const FAABB3 CombinedAabb = Union(OldAabb, AabbToInclude);
18 Объявляет — const FReal NewArea = CombinedAabb.GetArea();
19 Возвращает NewArea - OldArea
```

<a id="sym-1418742"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::AllocateNode

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Algorithms/AabbTreeAlgorithm.cpp, строка 22 · function

```
int32 Chaos::SpatialPartition::AabbTreeAlgorithm::AllocateNode(TArray<FAabbTreeNode> & Nodes,int32 & FreeListHead)
```

AST · строки 22–40

```
24 Объявляет — FAabbTreeNode Node;
25 Ветка препроцессора — #ifdef UE_ENABLE_CHAOS_AABBTREE_VISUALIZER
26   Записывает в Node.DebugNodeList значение &Nodes
29 Если (FreeListHead != INDEX_NONE)
31   Объявляет — int32 Index = FreeListHead;
32   Записывает в FreeListHead значение Nodes[FreeListHead].Right
33   Записывает в Nodes[Index] значение Node
34   Возвращает Index
36 Иначе
38   Возвращает Nodes.Emplace(Node)
```

<a id="sym-1418743"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::DeallocateNode

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Algorithms/AabbTreeAlgorithm.cpp, строка 42 · function

```
void Chaos::SpatialPartition::AabbTreeAlgorithm::DeallocateNode(TArray<FAabbTreeNode> & Nodes,int32 & FreeListHead,int32 IndexToFree)
```

AST · строки 42–46

```
44 Записывает в Nodes[IndexToFree].Right значение FreeListHead
45 Записывает в FreeListHead значение IndexToFree
```

<a id="sym-1418744"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::IsLeaf

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Algorithms/AabbTreeAlgorithm.cpp, строка 48 · function

```
bool Chaos::SpatialPartition::AabbTreeAlgorithm::IsLeaf(const FAabbTreeNode & Node)
```

Результат определяет оператор == для левого операнда Node.Left и правого операнда INDEX_NONE.

AST · строки 48–51

```
50 Возвращает Node.Left == INDEX_NONE
```

<a id="sym-1418745"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::GetIndexRef

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Algorithms/AabbTreeAlgorithm.cpp, строка 53 · function

```
int32 & Chaos::SpatialPartition::AabbTreeAlgorithm::GetIndexRef(FAabbTreeNode & ParentNode,const int32 NodeIndex)
```

Границы Ctags · строки 53–56

```
55 Возвращает (ParentNode.Left == NodeIndex) ? ParentNode.Left : ParentNode.Right
```

<a id="sym-1418746"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::GetSiblingRef

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Algorithms/AabbTreeAlgorithm.cpp, строка 58 · function

```
int32 & Chaos::SpatialPartition::AabbTreeAlgorithm::GetSiblingRef(FAabbTreeNode & ParentNode,const int32 NodeIndex)
```

Границы Ctags · строки 58–61

```
60 Возвращает (ParentNode.Left == NodeIndex) ? ParentNode.Right : ParentNode.Left
```

<a id="sym-1418747"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::RecomputeAabb

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Algorithms/AabbTreeAlgorithm.cpp, строка 63 · function

```
void Chaos::SpatialPartition::AabbTreeAlgorithm::RecomputeAabb(TArray<FAabbTreeNode> & Nodes,const int32 Index)
```

AST · строки 63–73

```
65 Вызывает check(Index != INDEX_NONE)
67 Вызывает check(!AabbTreeAlgorithm::IsLeaf(Nodes[Index]))
69 Объявляет — FAabbTreeNode& Node = Nodes[Index];
70 Объявляет — const FAabbTreeNode& Left = Nodes[Node.Left];
71 Объявляет — const FAabbTreeNode& Right = Nodes[Node.Right];
72 Записывает в Node.Aabb значение AabbTreeAlgorithm::Union(Left.Aabb, Right.Aabb)
```

<a id="sym-1418748"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::RotateNodes

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Algorithms/AabbTreeAlgorithm.cpp, строка 75 · function

```
bool Chaos::SpatialPartition::AabbTreeAlgorithm::RotateNodes(TArray<FAabbTreeNode> & Nodes,const int32 AIndex)
```

AST · строки 75–257

```
77 Вызывает check(AIndex < Nodes.Num())
82 Объявляет — FAabbTreeNode& A = Nodes[AIndex];
83 Если (IsLeaf(A))
85   Возвращает false
88 Объявляет — const int32 BIndex = A.Left;
89 Объявляет — const int32 CIndex = A.Right;
90 Объявляет — FAabbTreeNode& B = Nodes[BIndex];
91 Объявляет — FAabbTreeNode& C = Nodes[CIndex];
92 Объявляет — const bool bBIsLeaf = IsLeaf(B);
93 Объявляет — const bool bCIsLeaf = IsLeaf(C);
94 Если (bBIsLeaf && bCIsLeaf)
96   Возвращает false
98 Иначе
98   Если (bBIsLeaf)
100     Объявляет — const int32 FIndex = C.Left;
101     Объявляет — const int32 GIndex = C.Right;
102     Объявляет — FAabbTreeNode& F = Nodes[FIndex];
103     Объявляет — FAabbTreeNode& G = Nodes[GIndex];
104     Объявляет — const FReal BaseCost = C.Aabb.GetArea();
105     Объявляет — const FAABB3 AabbBG = Union(B.Aabb, G.Aabb);
106     Объявляет — const FAABB3 AabbBF = Union(B.Aabb, F.Aabb);
108     Объявляет — const FReal BFCost = AabbBG.GetArea();
109     Объявляет — const FReal BGCost = AabbBF.GetArea();
110     Если (BaseCost <= BFCost && BaseCost <= BGCost)
112       Возвращает false
115     Если (BFCost < BGCost)
118       Записывает в F.Parent значение AIndex
119       Записывает в A.Left значение FIndex
121       Записывает в B.Parent значение CIndex
122       Записывает в C.Left значение BIndex
124       Записывает в C.Aabb значение AabbBG
126     Иначе
129       Записывает в G.Parent значение AIndex
130       Записывает в A.Left значение GIndex
132       Записывает в B.Parent значение CIndex
133       Записывает в C.Right значение BIndex
135       Записывает в C.Aabb значение AabbBF
137     Возвращает true
139   Иначе
139     Если (bCIsLeaf)
141       Объявляет — const int32 DIndex = B.Left;
142       Объявляет — const int32 EIndex = B.Right;
143       Объявляет — FAabbTreeNode& D = Nodes[DIndex];
144       Объявляет — FAabbTreeNode& E = Nodes[EIndex];
145       Объявляет — const FReal BaseCost = B.Aabb.GetArea();
146       Объявляет — const FAABB3 AabbCD = Union(C.Aabb, D.Aabb);
147       Объявляет — const FAABB3 AabbCE = Union(C.Aabb, E.Aabb);
148       Объявляет — const FReal CDCost = AabbCE.GetArea();
149       Объявляет — const FReal CECost = AabbCD.GetArea();
151       Если (BaseCost <= CDCost && BaseCost <= CECost)
153         Возвращает false
156       Если (CDCost < CECost)
159         Записывает в D.Parent значение AIndex
160         Записывает в A.Right значение DIndex
162         Записывает в C.Parent значение BIndex
163         Записывает в B.Left значение CIndex
165         Записывает в B.Aabb значение AabbCE
167       Иначе
170         Записывает в E.Parent значение AIndex
171         Записывает в A.Right значение EIndex
173         Записывает в C.Parent значение BIndex
174         Записывает в B.Right значение CIndex
175         Записывает в B.Aabb значение AabbCD
177       Возвращает true
179     Иначе
182       Объявляет — const int32 DIndex = B.Left;
183       Объявляет — const int32 EIndex = B.Right;
184       Объявляет — const int32 FIndex = C.Left;
185       Объявляет — const int32 GIndex = C.Right;
186       Объявляет — FAabbTreeNode& D = Nodes[DIndex];
187       Объявляет — FAabbTreeNode& E = Nodes[EIndex];
188       Объявляет — FAabbTreeNode& F = Nodes[FIndex];
189       Объявляет — FAabbTreeNode& G = Nodes[GIndex];
191       Объявляет — const FAABB3 AabbBG = Union(B.Aabb, G.Aabb);
192       Объявляет — const FAABB3 AabbBF = Union(B.Aabb, F.Aabb);
193       Объявляет — const FAABB3 AabbCD = Union(C.Aabb, D.Aabb);
194       Объявляет — const FAABB3 AabbCE = Union(C.Aabb, E.Aabb);
195       Объявляет — const FReal AreaB = B.Aabb.GetArea();
196       Объявляет — const FReal AreaC = C.Aabb.GetArea();
197       Объявляет — const FReal BaseCost = AreaB + AreaC;
198       Объявляет — const FReal CostBF = AreaB + AabbBG.GetArea();
199       Объявляет — const FReal CostBG = AreaB + AabbBF.GetArea();
200       Объявляет — const FReal CostCD = AreaC + AabbCE.GetArea();
201       Объявляет — const FReal CostCE = AreaC + AabbCD.GetArea();
202       Если (BaseCost <= CostBF && BaseCost <= CostBG && BaseCost <= CostCD && BaseCost <= CostCE)
204         Возвращает false
207       Если (CostBF <= CostBG && CostBF <= CostCD && CostBF <= CostCE)
210         Записывает в F.Parent значение AIndex
211         Записывает в A.Left значение FIndex
213         Записывает в B.Parent значение CIndex
214         Записывает в C.Left значение BIndex
216         Записывает в C.Aabb значение AabbBG
217         Возвращает true
219       Если (CostBG <= CostBF && CostBG <= CostCD && CostBG <= CostCE)
222         Записывает в G.Parent значение AIndex
223         Записывает в A.Left значение GIndex
225         Записывает в B.Parent значение CIndex
226         Записывает в C.Right значение BIndex
228         Записывает в C.Aabb значение AabbBF
229         Возвращает true
231       Если (CostCD <= CostBF && CostCD <= CostBG && CostCD <= CostCE)
234         Записывает в D.Parent значение AIndex
235         Записывает в A.Right значение DIndex
237         Записывает в C.Parent значение BIndex
238         Записывает в B.Left значение CIndex
240         Записывает в B.Aabb значение AabbCE
241         Возвращает true
243       Если (CostCE <= CostBF && CostCE <= CostBG && CostCE <= CostCD)
246         Записывает в E.Parent значение AIndex
247         Записывает в A.Right значение EIndex
249         Записывает в C.Parent значение BIndex
250         Записывает в B.Right значение CIndex
251         Записывает в B.Aabb значение AabbCD
252         Возвращает true
256 Возвращает false
```

<a id="sym-1418749"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::RecomputeAncestorAabbsAndRotate

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Algorithms/AabbTreeAlgorithm.cpp, строка 259 · function

```
void Chaos::SpatialPartition::AabbTreeAlgorithm::RecomputeAncestorAabbsAndRotate(TArray<FAabbTreeNode> & Nodes,int32 Index,bool bDoRotation)
```

AST · строки 259–275

```
262 Вызывает check(Index != INDEX_NONE && !AabbTreeAlgorithm::IsLeaf(Nodes[Index]))
264 Цикл с условием — while (Index != INDEX_NONE)
266   Вызывает RecomputeAabb(Nodes, Index)
269   Если (bDoRotation)
271     Вызывает AabbTreeAlgorithm::RotateNodes(Nodes, Index)
273   Записывает в Index значение Nodes[Index].Parent
```

<a id="sym-1418750"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::SelectChildNodeBySurfaceArea

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Algorithms/AabbTreeAlgorithm.cpp, строка 277 · function

```
int32 Chaos::SpatialPartition::AabbTreeAlgorithm::SelectChildNodeBySurfaceArea(const TArray<FAabbTreeNode> & Nodes,const FAabbTreeNode & Node,const FAABB3 & Aabb)
```

AST · строки 277–286

```
279 Объявляет — const FReal DeltaLeftArea = ComputeDeltaSurfaceArea(Nodes[Node.Left].Aabb, Aabb);
280 Объявляет — const FReal DeltaRightArea = ComputeDeltaSurfaceArea(Nodes[Node.Right].Aabb, Aabb);
281 Если (DeltaLeftArea < DeltaRightArea)
283   Возвращает Node.Left
285 Возвращает Node.Right
```

<a id="sym-1418751"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::FindBestSiblingGreedy

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Algorithms/AabbTreeAlgorithm.cpp, строка 288 · function

```
int32 Chaos::SpatialPartition::AabbTreeAlgorithm::FindBestSiblingGreedy(const TArray<FAabbTreeNode> & Nodes,const int32 RootIndex,const FAABB3 & NewAabb)
```

AST · строки 288–303

```
290 Если (RootIndex == INDEX_NONE)
292   Возвращает INDEX_NONE
295 Объявляет — int32 Index = RootIndex;
296 Объявляет — const FAabbTreeNode* Node = &Nodes[Index];
297 Цикл с условием — while (!IsLeaf(*Node))
299   Записывает в Index значение SelectChildNodeBySurfaceArea(Nodes, *Node, NewAabb)
300   Записывает в Node значение &Nodes[Index]
302 Возвращает Index
```

<a id="sym-1418752"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::FindBestSiblingAdvancedGreedySAH

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Algorithms/AabbTreeAlgorithm.cpp, строка 305 · function

```
int32 Chaos::SpatialPartition::AabbTreeAlgorithm::FindBestSiblingAdvancedGreedySAH(const TArray<FAabbTreeNode> & Nodes,const int32 RootIndex,const FAABB3 & NewAabb)
```

AST · строки 305–442

```
327 Если (RootIndex == INDEX_NONE)
329   Возвращает INDEX_NONE
332 Объявляет — const FReal NewAabbArea = NewAabb.GetArea();
333 Объявляет — const FVec3 NewAabbCenter = NewAabb.GetCenter();
335 Объявляет — FReal InheritedCost = 0;
336 Объявляет — FReal BestCost = std::numeric_limits<FReal>::max();
337 Объявляет — int32 BestIndex = RootIndex;
338 Объявляет — int32 Index = RootIndex;
340 Объявляет — const FAabbTreeNode& RootNode = Nodes[RootIndex];
341 Объявляет — const FAABB3 UnionAabb = Union(RootNode.Aabb, NewAabb);
342 Объявляет — FReal BaseArea = RootNode.Aabb.GetArea();
343 Объявляет — FReal DirectCost = UnionAabb.GetArea();
345 Цикл с условием — while (!IsLeaf(Nodes[Index]))
347   Объявляет — const FReal DeltaCost = DirectCost - BaseArea;
349   Объявляет — const FAabbTreeNode& Node = Nodes[Index];
350   Объявляет — const FAabbTreeNode& LeftNode = Nodes[Node.Left];
351   Объявляет — const FAabbTreeNode& RightNode = Nodes[Node.Right];
354   Объявляет — const FReal TotalCost = InheritedCost + DirectCost;
355   Если (TotalCost < BestCost)
357     Записывает в BestIndex значение Index
358     Записывает в BestCost значение TotalCost
361   Обновляет InheritedCost операцией += с DeltaCost
363   Объявляет — const bool bLeftIsLeaf = IsLeaf(LeftNode);
364   Объявляет — const FAABB3 LeftUnionAabb = Union(LeftNode.Aabb, NewAabb);
365   Объявляет — const FReal LeftDirectCost = LeftUnionAabb.GetArea();
366   Объявляет — const FReal LeftBaseArea = LeftNode.Aabb.GetArea();
367   Объявляет — FReal LeftLowerBound = std::numeric_limits<FReal>::max();
368   Если (bLeftIsLeaf)
371     Объявляет — const FReal LeftTotalCost = InheritedCost + LeftDirectCost;
372     Если (LeftTotalCost < BestCost)
374       Записывает в BestCost значение LeftTotalCost
375       Записывает в BestIndex значение Node.Left
378   Иначе
381     Записывает в LeftLowerBound значение InheritedCost + LeftDirectCost + FMath::Min(NewAabbArea - LeftBaseArea, 0)
384   Объявляет — const bool bRightIsLeaf = IsLeaf(RightNode);
385   Объявляет — const FAABB3 RightUnionAabb = Union(RightNode.Aabb, NewAabb);
386   Объявляет — const FReal RightDirectCost = RightUnionAabb.GetArea();
387   Объявляет — const FReal RightBaseArea = RightNode.Aabb.GetArea();
388   Объявляет — FReal RightLowerBound = std::numeric_limits<FReal>::max();
389   Если (bRightIsLeaf)
392     Объявляет — const FReal RightTotalCost = InheritedCost + RightDirectCost;
393     Если (RightTotalCost < BestCost)
395       Записывает в BestCost значение RightTotalCost
396       Записывает в BestIndex значение Node.Right
399   Иначе
402     Записывает в RightLowerBound значение InheritedCost + RightDirectCost + FMath::Min(NewAabbArea - RightBaseArea, 0)
406   Если (bLeftIsLeaf && bRightIsLeaf)
408     Выходит из ближайшего цикла или switch — break;
412   Если (BestCost < LeftLowerBound && BestCost < RightLowerBound)
414     Выходит из ближайшего цикла или switch — break;
419   Если (LeftLowerBound == RightLowerBound)
421     Объявляет — const FVec3 LeftDistanceVec = LeftNode.Aabb.GetCenter() - NewAabbCenter;
422     Объявляет — const FVec3 RightDistanceVec = RightNode.Aabb.GetCenter() - NewAabbCenter;
423     Записывает в LeftLowerBound значение LeftDistanceVec.SquaredLength()
424     Записывает в RightLowerBound значение RightDistanceVec.SquaredLength()
428   Если (LeftLowerBound < RightLowerBound)
430     Записывает в Index значение Node.Left
431     Записывает в DirectCost значение LeftDirectCost
432     Записывает в BaseArea значение LeftBaseArea
434   Иначе
436     Записывает в Index значение Node.Right
437     Записывает в DirectCost значение RightDirectCost
438     Записывает в BaseArea значение RightBaseArea
441 Возвращает BestIndex
```

<a id="sym-1418753"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::GlobalSearch

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Algorithms/AabbTreeAlgorithm.cpp, строка 444 · function

```
void Chaos::SpatialPartition::AabbTreeAlgorithm::GlobalSearch(const TArray<FAabbTreeNode> & Nodes,const FAABB3 & NewAabb,int32 NodeIndex,FReal InheritedCost,FReal & BestCost,int32 & BestIndex)
```

AST · строки 444–465

```
446 Если (NodeIndex == INDEX_NONE)
448   Завершает вызов без значения
451 Объявляет — const FAabbTreeNode& Node = Nodes[NodeIndex];
452 Объявляет — const FAABB3 UnionAabb = Union(Node.Aabb, NewAabb);
453 Объявляет — const FReal DirectCost = UnionAabb.GetArea();
454 Объявляет — const FReal DeltaCost = DirectCost - Node.Aabb.GetArea();
455 Объявляет — const FReal TotalCost = DirectCost + InheritedCost;
456 Если (TotalCost < BestCost)
458   Записывает в BestCost значение TotalCost
459   Записывает в BestIndex значение NodeIndex
462 Обновляет InheritedCost операцией += с DeltaCost
463 Вызывает GlobalSearch(Nodes, NewAabb, Node.Left, InheritedCost, BestCost, BestIndex)
464 Вызывает GlobalSearch(Nodes, NewAabb, Node.Right, InheritedCost, BestCost, BestIndex)
```

<a id="sym-1418754"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::FindBestSiblingGlobalSearch

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Algorithms/AabbTreeAlgorithm.cpp, строка 467 · function

```
int32 Chaos::SpatialPartition::AabbTreeAlgorithm::FindBestSiblingGlobalSearch(const TArray<FAabbTreeNode> & Nodes,const int32 RootIndex,const FAABB3 & NewAabb)
```

AST · строки 467–483

```
469 Если (RootIndex == INDEX_NONE)
471   Возвращает INDEX_NONE
476 Объявляет — const FAabbTreeNode& Root = Nodes[RootIndex];
477 Объявляет — FReal BestCost = Union(Root.Aabb, NewAabb).GetArea();
478 Объявляет — FReal InheritedCost = 0;
479 Объявляет — int32 BestIndex = RootIndex;
481 Вызывает GlobalSearch(Nodes, NewAabb, RootIndex, InheritedCost, BestCost, BestIndex)
482 Возвращает BestIndex
```

<a id="sym-1418755"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::FindBestSiblingBranchAndBound

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Algorithms/AabbTreeAlgorithm.cpp, строка 485 · function

```
int32 Chaos::SpatialPartition::AabbTreeAlgorithm::FindBestSiblingBranchAndBound(const TArray<FAabbTreeNode> & Nodes,const int32 RootIndex,const FAABB3 & NewAabb)
```

AST · строки 485–493

```
487 Объявляет — TArray<TPair<int32, FReal>> PriorityQueue;
490 Объявляет — const int32 Height = FMath::CeilToInt32(FMath::Log2((float)Nodes.Num()));
491 Вызывает PriorityQueue.Reserve(2 * Height)
492 Возвращает FindBestSiblingBranchAndBound(Nodes, RootIndex, NewAabb, PriorityQueue)
```

<a id="sym-1418756"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::FCostPriorityQueue::FCostPriorityQueue

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Algorithms/AabbTreeAlgorithm.cpp, строка 502 · function

```
Chaos::SpatialPartition::AabbTreeAlgorithm::FCostPriorityQueue::FCostPriorityQueue(TArray<FPair> & Array)
```

AST · строки 502–505

```
503 Инициализирует — : Array(Array)
504 Пустое тело функции.
```

<a id="sym-1418757"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::FCostPriorityQueue::Reset

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Algorithms/AabbTreeAlgorithm.cpp, строка 507 · function

```
void Chaos::SpatialPartition::AabbTreeAlgorithm::FCostPriorityQueue::Reset()
```

AST · строки 507–511

```
509 Записывает в Index значение 0
510 Вызывает Array.Reset()
```

<a id="sym-1418758"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::FCostPriorityQueue::Push

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Algorithms/AabbTreeAlgorithm.cpp, строка 513 · function

```
void Chaos::SpatialPartition::AabbTreeAlgorithm::FCostPriorityQueue::Push(int32 NodeIndex,FReal Cost)
```

AST · строки 513–527

```
515 Если (TraversalMode == ETraversalMode::Queue)
517   Вызывает Array.Push(FPair{ NodeIndex, Cost })
519 Иначе
519   Если (TraversalMode == ETraversalMode::PriorityQueue)
521     Вызывает Array.HeapPush(FPair{ NodeIndex, Cost }, Compare)
523   Иначе
525     Вызывает Array.Push(FPair{ NodeIndex, Cost })
```

<a id="sym-1418759"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::FCostPriorityQueue::Pop

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Algorithms/AabbTreeAlgorithm.cpp, строка 529 · function

```
FPair Chaos::SpatialPartition::AabbTreeAlgorithm::FCostPriorityQueue::Pop()
```

AST · строки 529–548

```
531 Если (TraversalMode == ETraversalMode::Queue)
533   Объявляет — FPair Result = Array[Index];
534   Операция — ++Index
535   Возвращает Result
537 Иначе
537   Если (TraversalMode == ETraversalMode::PriorityQueue)
539     Объявляет — FPair Result;
540     Вызывает Array.HeapPop(Result, Compare)
541     Возвращает Result
543   Иначе
545     Объявляет — FPair Result = Array.Pop();
546     Возвращает Result
```

<a id="sym-1418760"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::FCostPriorityQueue::IsEmpty

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Algorithms/AabbTreeAlgorithm.cpp, строка 550 · function

```
bool Chaos::SpatialPartition::AabbTreeAlgorithm::FCostPriorityQueue::IsEmpty() const
```

AST · строки 550–564

```
552 Если (TraversalMode == ETraversalMode::Queue)
554   Возвращает Index >= Array.Num()
556 Иначе
556   Если (TraversalMode == ETraversalMode::PriorityQueue)
558     Возвращает Array.IsEmpty()
560   Иначе
562     Возвращает Array.IsEmpty()
```

<a id="sym-1418761"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::FCostPriorityQueue::Compare

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Algorithms/AabbTreeAlgorithm.cpp, строка 566 · function

```
bool Chaos::SpatialPartition::AabbTreeAlgorithm::FCostPriorityQueue::Compare(const FPair & Lhs,const FPair & Rhs)
```

Результат определяет оператор < для левого операнда Lhs.Value и правого операнда Rhs.Value.

AST · строки 566–569

```
568 Возвращает Lhs.Value < Rhs.Value
```

<a id="sym-1418762"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::FindBestSiblingBranchAndBound

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Algorithms/AabbTreeAlgorithm.cpp, строка 575 · function

```
int32 Chaos::SpatialPartition::AabbTreeAlgorithm::FindBestSiblingBranchAndBound(const TArray<FAabbTreeNode> & Nodes,const int32 RootIndex,const FAABB3 & NewAabb,TArray<TPair<int32,FReal>> & Queue)
```

AST · строки 575–628

```
586 Объявляет — const FReal NewAabbArea = NewAabb.GetArea();
589 Объявляет — FReal BestCost = Union(Nodes[RootIndex].Aabb, NewAabb).GetArea();
590 Объявляет — int32 BestIndex = RootIndex;
594 Объявляет — FCostPriorityQueue PriorityQueue(Queue);
595 Вызывает PriorityQueue.Reset()
596 Вызывает PriorityQueue.Push(RootIndex, 0)
597 Цикл с условием — while (!PriorityQueue.IsEmpty())
599   Объявляет — const FCostPriorityQueue::FPair Pair = PriorityQueue.Pop();
600   Объявляет — const int32 NodeIndex = Pair.Key;
601   Объявляет — const FReal InheritedCost = Pair.Value;
603   Объявляет — const FAabbTreeNode& Node = Nodes[NodeIndex];
604   Объявляет — const FAABB3 UnionAabb = Union(Node.Aabb, NewAabb);
605   Объявляет — const FReal UnionArea = UnionAabb.GetArea();
606   Объявляет — const FReal Cost = UnionArea + InheritedCost;
608   Если (Cost < BestCost)
610     Записывает в BestCost значение Cost
611     Записывает в BestIndex значение NodeIndex
614   Если (!IsLeaf(Node))
616     Объявляет — const FReal OriginalArea = Node.Aabb.GetArea();
617     Объявляет — const FReal DeltaArea = UnionArea - OriginalArea;
618     Объявляет — const FReal NewInheritedCost = InheritedCost + DeltaArea;
619     Объявляет — const FReal LowerBound = NewAabbArea + NewInheritedCost;
620     Если (LowerBound < BestCost)
622       Вызывает PriorityQueue.Push(Node.Left, NewInheritedCost)
623       Вызывает PriorityQueue.Push(Node.Right, NewInheritedCost)
627 Возвращает BestIndex
```

<a id="sym-1418763"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::Union

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Algorithms/AabbTreeAlgorithm.h, строка 12 · prototype

```
FAABB3 Chaos::SpatialPartition::AabbTreeAlgorithm::Union(const FAABB3 & Aabb0,const FAABB3 & Aabb1)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418740)

<a id="sym-1418764"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::ComputeDeltaSurfaceArea

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Algorithms/AabbTreeAlgorithm.h, строка 13 · prototype

```
FReal Chaos::SpatialPartition::AabbTreeAlgorithm::ComputeDeltaSurfaceArea(const FAABB3 & OldAabb,const FAABB3 & AabbToInclude)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418741)

<a id="sym-1418765"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::AllocateNode

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Algorithms/AabbTreeAlgorithm.h, строка 15 · prototype

```
int32 Chaos::SpatialPartition::AabbTreeAlgorithm::AllocateNode(TArray<FAabbTreeNode> & Nodes,int32 & FreeListHead)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418742)

<a id="sym-1418766"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::DeallocateNode

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Algorithms/AabbTreeAlgorithm.h, строка 16 · prototype

```
void Chaos::SpatialPartition::AabbTreeAlgorithm::DeallocateNode(TArray<FAabbTreeNode> & Nodes,int32 & FreeListHead,int32 IndexToFree)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418743)

<a id="sym-1418767"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::IsLeaf

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Algorithms/AabbTreeAlgorithm.h, строка 18 · prototype

```
bool Chaos::SpatialPartition::AabbTreeAlgorithm::IsLeaf(const FAabbTreeNode & Node)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418744)

<a id="sym-1418768"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::GetIndexRef

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Algorithms/AabbTreeAlgorithm.h, строка 20 · prototype

```
int32 & Chaos::SpatialPartition::AabbTreeAlgorithm::GetIndexRef(FAabbTreeNode & ParentNode,const int32 NodeIndex)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418745)

Комментарий исходника

```
Given a node and an expected child, returns the reference to the child on the parent.
```

<a id="sym-1418769"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::GetSiblingRef

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Algorithms/AabbTreeAlgorithm.h, строка 22 · prototype

```
int32 & Chaos::SpatialPartition::AabbTreeAlgorithm::GetSiblingRef(FAabbTreeNode & ParentNode,const int32 NodeIndex)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418746)

Комментарий исходника

```
Given a node and an expected child, returns the reference to the sibling on the parent.
```

<a id="sym-1418770"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::RecomputeAabb

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Algorithms/AabbTreeAlgorithm.h, строка 25 · prototype

```
void Chaos::SpatialPartition::AabbTreeAlgorithm::RecomputeAabb(TArray<FAabbTreeNode> & Nodes,const int32 Index)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418747)

Комментарий исходника

```
Recomputes the aabb of the given node from the two children. Only valid for non-leaf nodes.
```

<a id="sym-1418771"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::RotateNodes

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Algorithms/AabbTreeAlgorithm.h, строка 27 · prototype

```
bool Chaos::SpatialPartition::AabbTreeAlgorithm::RotateNodes(TArray<FAabbTreeNode> & Nodes,const int32 Index)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418748)

Комментарий исходника

```
Attempts to perform a rotation of the children of the given node by minimizing surface area.
```

<a id="sym-1418772"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::RecomputeAncestorAabbsAndRotate

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Algorithms/AabbTreeAlgorithm.h, строка 30 · prototype

```
void Chaos::SpatialPartition::AabbTreeAlgorithm::RecomputeAncestorAabbsAndRotate(TArray<FAabbTreeNode> & Nodes,int32 Index,bool bDoRotation)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418749)

Комментарий исходника

```
Recomputes the aabbs of all nodes from the given node up through the root.
This may also performs rotations if necessary to keep the tree balanced.
```

<a id="sym-1418773"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::FindBestSiblingGreedy

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Algorithms/AabbTreeAlgorithm.h, строка 33 · prototype

```
int32 Chaos::SpatialPartition::AabbTreeAlgorithm::FindBestSiblingGreedy(const TArray<FAabbTreeNode> & Nodes,const int32 RootIndex,const FAABB3 & NewAabb)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418751)

Комментарий исходника

```
Finds the best sibling to insert a node at using a greedy surface area heuristic.
```

<a id="sym-1418774"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::FindBestSiblingAdvancedGreedySAH

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Algorithms/AabbTreeAlgorithm.h, строка 36 · prototype

```
int32 Chaos::SpatialPartition::AabbTreeAlgorithm::FindBestSiblingAdvancedGreedySAH(const TArray<FAabbTreeNode> & Nodes,const int32 RootIndex,const FAABB3 & NewAabb)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418752)

Комментарий исходника

```
Finds the best sibling to insert a node at using a more advanced greedy surface area heuristic.
This version keeps track of the overall SA increase and can select internal nodes.
```

<a id="sym-1418775"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::FindBestSiblingGlobalSearch

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Algorithms/AabbTreeAlgorithm.h, строка 38 · prototype

```
int32 Chaos::SpatialPartition::AabbTreeAlgorithm::FindBestSiblingGlobalSearch(const TArray<FAabbTreeNode> & Nodes,const int32 RootIndex,const FAABB3 & NewAabb)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418754)

Комментарий исходника

```
Finds the best sibling to insert a node at using a global search. This is slow and primarily used for testing / validation.
```

<a id="sym-1418776"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::FindBestSiblingBranchAndBound

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Algorithms/AabbTreeAlgorithm.h, строка 40 · prototype

```
int32 Chaos::SpatialPartition::AabbTreeAlgorithm::FindBestSiblingBranchAndBound(const TArray<FAabbTreeNode> & Nodes,const int32 RootIndex,const FAABB3 & NewAabb)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418755)

Комментарий исходника

```
Finds the best sibling to insert a node at by using an efficient global search.
```

<a id="sym-1418777"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::FindBestSiblingBranchAndBound

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Algorithms/AabbTreeAlgorithm.h, строка 43 · prototype

```
int32 Chaos::SpatialPartition::AabbTreeAlgorithm::FindBestSiblingBranchAndBound(const TArray<FAabbTreeNode> & Nodes,const int32 RootIndex,const FAABB3 & NewAabb,TArray<TPair<int32,FReal>> & PriorityQueue)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418762)

Комментарий исходника

```
Finds the best sibling to insert a node at by using an efficient global search.
This takes a priority queue for performance so as to minimize allocations between calls.
```

<a id="sym-1418778"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::Query

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Algorithms/AabbTreeAlgorithm.h, строка 46 · function

```
EVisitResult Chaos::SpatialPartition::AabbTreeAlgorithm::Query(const TArray<FAabbTreeNode> & Nodes,const int32 RootIndex,const QueryDataType & QueryData,LeafCallbackType LeafCallback)
```

AST · строки 46–86

```
48 Если (RootIndex == INDEX_NONE)
50   Возвращает EVisitResult::Continue
57 Объявляет — constexpr int32 MaxNodeStackNumOnSystemStack = 255;
58 Объявляет — TArray<int32, TSizedInlineAllocator<MaxNodeStackNumOnSystemStack, 32> > NodeStack;
60 Вызывает NodeStack.Push(RootIndex)
61 Цикл с условием — while (!NodeStack.IsEmpty())
63   Объявляет — const int32 NodeIndex = NodeStack.Pop(EAllowShrinking::No);
64   Объявляет — const FAabbTreeNode& Node = Nodes[NodeIndex];
66   Если (!QueryData.Test(Node.Aabb))
68     Переходит к следующей итерации — continue;
71   Если (AabbTreeAlgorithm::IsLeaf(Node))
73     Объявляет — EVisitResult VisitResult = LeafCallback(NodeIndex, Node);
74     Если (VisitResult == EVisitResult::Stop)
76       Возвращает EVisitResult::Stop
79   Иначе
81     Вызывает NodeStack.Push(Node.Left)
82     Вызывает NodeStack.Push(Node.Right)
85 Возвращает EVisitResult::Continue
```

<a id="sym-1418779"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::PickLargestAxis

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithms.cpp, строка 9 · function

```
int32 Chaos::SpatialPartition::AabbTreeAlgorithm::PickLargestAxis(const FVec3 & Vector)
```

AST · строки 9–19

```
11 Если (Vector.X > Vector.Y)
13   Возвращает Vector.X > Vector.Z ? 0 : 2
15 Иначе
17   Возвращает Vector.Y > Vector.Z ? 1 : 2
```

<a id="sym-1418780"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::ComputeScaledVariance

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithms.cpp, строка 21 · function

```
void Chaos::SpatialPartition::AabbTreeAlgorithm::ComputeScaledVariance(const FVec3 & Center,int32 & InOutCurrentCount,FVec3 & OutAverageCenter,FVec3 & OutScaledCenterVariance)
```

AST · строки 21–28

```
23 Объявляет — const FVec3 Delta = Center - OutAverageCenter;
24 Операция — ++InOutCurrentCount
25 Обновляет OutAverageCenter операцией += с Delta / InOutCurrentCount
26 Объявляет — const FVec3 Delta2 = Center - OutAverageCenter;
27 Обновляет OutScaledCenterVariance операцией += с Delta2 * Delta
```

<a id="sym-1418781"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::ComputeBoundsForBins

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithms.cpp, строка 30 · function

```
void Chaos::SpatialPartition::AabbTreeAlgorithm::ComputeBoundsForBins(const FAABB3 & CentroidAabb,const int32 Axis,FReal & OutBinsLowerBound,FReal & OutBinBoundsInvSize)
```

AST · строки 30–36

```
32 Записывает в OutBinsLowerBound значение CentroidAabb.Min()[Axis]
33 Объявляет — const FReal BoundsUpperBound = CentroidAabb.Max()[Axis];
34 Объявляет — const FReal BoundsSize = BoundsUpperBound - OutBinsLowerBound;
35 Записывает в OutBinBoundsInvSize значение (BoundsSize != 0) ? (1.0f / BoundsSize) : 0
```

<a id="sym-1418782"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::ComputeBin

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithms.cpp, строка 38 · function

```
void Chaos::SpatialPartition::AabbTreeAlgorithm::ComputeBin(const FAABB3 & ElementAabb,const int32 Axis,const FReal BinsLowerBound,const FReal BinBoundsInvSize,TArray<FAabbBin> & Bins,int32 & OutBinIndex)
```

AST · строки 38–53

```
41 Объявляет — const FReal ElementValue = ElementAabb.GetCenter()[Axis];
42 Объявляет — const FReal Ratio = (ElementValue - BinsLowerBound) * BinBoundsInvSize;
46 Объявляет — const int32 BinCount = Bins.Num();
47 Объявляет — int32 BinIndex = static_cast<int32>(BinCount * Ratio);
48 Записывает в BinIndex значение FMath::Clamp(BinIndex, 0, BinCount - 1)
50 Вызывает Bins[BinIndex].Aabb.GrowToInclude(ElementAabb)
51 Операция — ++Bins[BinIndex].Count
52 Записывает в OutBinIndex значение BinIndex
```

<a id="sym-1418783"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::ComputeBinSplitPlanes

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithms.cpp, строка 55 · function

```
void Chaos::SpatialPartition::AabbTreeAlgorithm::ComputeBinSplitPlanes(const TArray<FAabbBin> & Bins,TArray<FBinSplitPlane> & BinSplitPlanes)
```

AST · строки 55–77

```
57 Объявляет — const int32 SplitCount = Bins.Num() - 1;
58 Вызывает BinSplitPlanes.SetNum(SplitCount)
61 Записывает в BinSplitPlanes[0].LeftAabb значение Bins[0].Aabb
62 Записывает в BinSplitPlanes[0].LeftCount значение Bins[0].Count
63 Цикл — for (int32 I = 1; I < SplitCount; ++I)
65   Записывает в BinSplitPlanes[I].LeftAabb значение AabbTreeAlgorithm::Union(BinSplitPlanes[I - 1].LeftAabb, Bins[I].Aabb)
66   Записывает в BinSplitPlanes[I].LeftCount значение BinSplitPlanes[I - 1].LeftCount + Bins[I].Count
70 Записывает в BinSplitPlanes[SplitCount - 1].RightAabb значение Bins[SplitCount].Aabb
71 Записывает в BinSplitPlanes[SplitCount - 1].RightCount значение Bins[SplitCount].Count
72 Цикл — for (int32 I = SplitCount - 2; I >= 0; --I)
74   Записывает в BinSplitPlanes[I].RightAabb значение AabbTreeAlgorithm::Union(BinSplitPlanes[I + 1].RightAabb, Bins[I + 1].Aabb)
75   Записывает в BinSplitPlanes[I].RightCount значение BinSplitPlanes[I + 1].RightCount + Bins[I + 1].Count
```

<a id="sym-1418784"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::PickBestBinSplitPlane

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithms.cpp, строка 79 · function

```
int32 Chaos::SpatialPartition::AabbTreeAlgorithm::PickBestBinSplitPlane(const TArray<FBinSplitPlane> & BinSplitPlanes)
```

AST · строки 79–98

```
81 Объявляет — int32 BestSplit = 0;
82 Объявляет — FReal BestCost = std::numeric_limits<FReal>::max();
83 Цикл — for (int32 I = 0; I < BinSplitPlanes.Num(); ++I)
85   Объявляет — const FBinSplitPlane& SplitPlane = BinSplitPlanes[I];
86   Объявляет — const FReal LeftArea = SplitPlane.LeftAabb.GetArea();
87   Объявляет — const FReal RightArea = SplitPlane.RightAabb.GetArea();
88   Объявляет — const int LeftCount = SplitPlane.LeftCount;
89   Объявляет — const int RightCount = SplitPlane.RightCount;
90   Объявляет — const FReal Cost = LeftArea * LeftCount + RightArea * RightCount;
91   Если (Cost < BestCost)
93     Записывает в BestCost значение Cost
94     Записывает в BestSplit значение I
97 Возвращает BestSplit
```

<a id="sym-1418785"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::PickLargestAxis

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithms.h, строка 10 · prototype

```
int32 Chaos::SpatialPartition::AabbTreeAlgorithm::PickLargestAxis(const FVec3 & Vector)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418779)

<a id="sym-1418786"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::ComputeCentroidAabb

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithms.h, строка 15 · function

```
void Chaos::SpatialPartition::AabbTreeAlgorithm::ComputeCentroidAabb(const TArrayView<const ElementType> & Elements,FAABB3 & OutAabb)
```

AST · строки 15–21

```
17 Перебор — for (const ElementType& Element : Elements)
19   Вызывает OutAabb.GrowToInclude(Element.GetCenter())
```

<a id="sym-1418787"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::ComputeScaledVariance

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithms.h, строка 25 · prototype

```
void Chaos::SpatialPartition::AabbTreeAlgorithm::ComputeScaledVariance(const FVec3 & Center,int32 & InOutCurrentCount,FVec3 & OutAverageCenter,FVec3 & OutScaledCenterVariance)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418780)

Комментарий исходника

```
Compute the scaled variance using Welford's method. Assumes Count, OutAverageCenter, and OutScaledCenterVariance
are all initialized to zero before the first call. This method is meant to be used incrementally.
```

<a id="sym-1418788"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::ComputeScaledVariance

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithms.h, строка 30 · function

```
void Chaos::SpatialPartition::AabbTreeAlgorithm::ComputeScaledVariance(const TArrayView<const ElementType> & Elements,int32 & InOutCurrentCount,FVec3 & OutAverageCenter,FVec3 & OutScaledCenterVariance)
```

AST · строки 30–36

```
32 Перебор — for (const ElementType& Element : Elements)
34   Вызывает ComputeScaledVariance(Element.GetCenter(), InOutCurrentCount, OutAverageCenter, OutScaledCenterVariance)
```

<a id="sym-1418789"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::ComputeBoundsForBins

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithms.h, строка 39 · prototype

```
void Chaos::SpatialPartition::AabbTreeAlgorithm::ComputeBoundsForBins(const FAABB3 & CentroidAabb,const int32 Axis,FReal & OutBinsLowerBound,FReal & OutBinBoundsInvSize)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418781)

Комментарий исходника

```
Computes the bounds information for all of the bins given the centroid aabb.
```

<a id="sym-1418790"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::ComputeBin

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithms.h, строка 41 · prototype

```
void Chaos::SpatialPartition::AabbTreeAlgorithm::ComputeBin(const FAABB3 & ElementAabb,const int32 Axis,const FReal BinsLowerBound,const FReal BinBoundsInvSize,TArray<FAabbBin> & Bins,int32 & OutBinIndex)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418782)

Комментарий исходника

```
Given a full bounds range (min + inverse size) on an axis, partitions an element into a binned area.
```

<a id="sym-1418791"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::ComputeBins

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithms.h, строка 44 · function

```
void Chaos::SpatialPartition::AabbTreeAlgorithm::ComputeBins(TArrayView<const ElementType> & Elements,const int32 Axis,const FReal BoundsLowerBound,const FReal InvBoundsSize,TArray<FAabbBin> & Bins,TArrayView<int32> & BinIndices)
```

AST · строки 44–52

```
46 Вызывает check(Elements.Num() == BinIndices.Num())
48 Цикл — for (int32 I = 0; I < Elements.Num(); ++I)
50   Вызывает ComputeBin(Elements[I].GetAabb(), Axis, BoundsLowerBound, InvBoundsSize, Bins, BinIndices[I])
```

<a id="sym-1418792"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::ComputeBinSplitPlanes

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithms.h, строка 55 · prototype

```
void Chaos::SpatialPartition::AabbTreeAlgorithm::ComputeBinSplitPlanes(const TArray<FAabbBin> & Bins,TArray<FBinSplitPlane> & BinSplitPlanes)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418783)

Комментарий исходника

```
Computes all of the potential "split planes" for the bins. The split plane N lies between bin N and N + 1.
```

<a id="sym-1418793"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::PickBestBinSplitPlane

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithms.h, строка 57 · prototype

```
int32 Chaos::SpatialPartition::AabbTreeAlgorithm::PickBestBinSplitPlane(const TArray<FBinSplitPlane> & BinSplitPlanes)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418784)

Комментарий исходника

```
Returns the index of the split plane with the lowest cost (using a surface area heuristic).
```

<a id="sym-1418794"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::PartitionElementsInPlace

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithms.h, строка 63 · function

```
bool Chaos::SpatialPartition::AabbTreeAlgorithm::PartitionElementsInPlace(TArrayView<const ElementType> & Elements,const int32 SplitAxis,const FReal SplitPosition,const int32 MaxCount,int32 & Start,int32 & End,int32 & OutSplitIndex)
```

AST · строки 63–90

```
65 Объявляет — int32 Count = 0;
66 Цикл с условием — while (Start < End && Count < MaxCount)
69   Цикл с условием — while (Start < End && Elements[Start].GetCenter()[SplitAxis] < SplitPosition)
71     Операция — ++Start
74   Цикл с условием — while (Start < End && SplitPosition <= Elements[End - 1].GetCenter()[SplitAxis])
76     Операция — --End
80   Если (Start < End)
82     Вызывает Swap(Elements[Start], Elements[End - 1])
83     Операция — ++Start
84     Операция — --End
85     Операция — ++Count
88 Записывает в OutSplitIndex значение Start
89 Возвращает Start < End
```

<a id="sym-1418795"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::PartitionElementsInPlace

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithms.h, строка 95 · function

```
int32 Chaos::SpatialPartition::AabbTreeAlgorithm::PartitionElementsInPlace(TArrayView<const ElementType> & Elements,const int32 SplitAxis,const FReal SplitPosition)
```

AST · строки 95–102

```
97 Объявляет — int32 Start = 0;
98 Объявляет — int32 End = Elements.Num();
99 Объявляет — int32 SplitIndex = 0;
100 Вызывает PartitionElementsInPlace(Elements, SplitAxis, SplitPosition, Elements.Num(), Start, End, SplitIndex)
101 Возвращает SplitIndex
```

<a id="sym-1418796"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::PartitionElementsInPlace

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithms.h, строка 109 · function

```
bool Chaos::SpatialPartition::AabbTreeAlgorithm::PartitionElementsInPlace(TArrayView<const ElementType> & Elements,const TArrayView<int32> & BinIndices,const int32 BestSplit,const int32 MaxCount,int32 & Start,int32 & End,int32 & OutSplitIndex)
```

AST · строки 109–138

```
111 Вызывает check(Elements.Num() == BinIndices.Num())
113 Объявляет — int32 Count = 0;
114 Цикл с условием — while (Start < End && Count < MaxCount)
117   Цикл с условием — while (Start < End && BinIndices[Start] < BestSplit)
119     Операция — ++Start
122   Цикл с условием — while (Start < End && BestSplit <= BinIndices[End - 1])
124     Операция — --End
128   Если (Start < End)
130     Вызывает Swap(Elements[Start], Elements[End - 1])
131     Операция — ++Start
132     Операция — --End
133     Операция — ++Count
136 Записывает в OutSplitIndex значение Start
137 Возвращает Start < End
```

<a id="sym-1418797"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::PartitionElementsInPlace

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithms.h, строка 144 · function

```
int32 Chaos::SpatialPartition::AabbTreeAlgorithm::PartitionElementsInPlace(TArrayView<const ElementType> & Elements,const TArrayView<int32> & BinIndices,const int32 BestSplit)
```

AST · строки 144–151

```
146 Объявляет — int32 Start = 0;
147 Объявляет — int32 End = Elements.Num();
148 Объявляет — int32 SplitIndex = 0;
149 Вызывает PartitionElementsInPlace(Elements, BinIndices, BestSplit, Elements.Num(), Start, End, SplitIndex)
150 Возвращает SplitIndex
```

<a id="sym-1418798"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::ComputeSplitPlaneWithSpatialMedianHeuristic

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithms.h, строка 157 · function

```
void Chaos::SpatialPartition::AabbTreeAlgorithm::ComputeSplitPlaneWithSpatialMedianHeuristic(const TArrayView<const ElementType> & Elements,int32 & OutSplitAxis,FReal & OutSplitPosition)
```

AST · строки 157–167

```
159 Объявляет — FAABB3 Aabb = FAABB3::EmptyAABB();
160 Вызывает ComputeCentroidAabb(Elements, Aabb)
162 Объявляет — const FVec3 Center = Aabb.GetCenter();
163 Объявляет — const FVec3 Extents = Aabb.Extents();
164 Записывает в OutSplitAxis значение PickLargestAxis(Extents)
166 Записывает в OutSplitPosition значение Center[OutSplitAxis]
```

<a id="sym-1418799"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::ComputeSplitPlaneWithMedianVarianceHeuristic

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithms.h, строка 173 · function

```
void Chaos::SpatialPartition::AabbTreeAlgorithm::ComputeSplitPlaneWithMedianVarianceHeuristic(const TArrayView<const ElementType> & Elements,int32 & OutSplitAxis,FReal & OutSplitPosition)
```

AST · строки 173–185

```
175 Объявляет — FVec3 AverageCenter = FVec3::Zero();
176 Объявляет — FVec3 ScaledCenterVariance = FVec3::Zero();
178 Объявляет — int32 Count = 0;
179 Вызывает ComputeScaledVariance(Elements, Count, AverageCenter, ScaledCenterVariance)
183 Записывает в OutSplitAxis значение PickLargestAxis(ScaledCenterVariance)
184 Записывает в OutSplitPosition значение AverageCenter[OutSplitAxis]
```

<a id="sym-1418800"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::ComputeSplitPlaneWithSurfaceAreaHeuristic

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithms.h, строка 189 · function

```
int32 Chaos::SpatialPartition::AabbTreeAlgorithm::ComputeSplitPlaneWithSurfaceAreaHeuristic(TArrayView<const ElementType> & Elements,const int32 BinCount,TArrayView<int32> & BinIndices)
```

AST · строки 189–211

```
191 Объявляет — FAABB3 CentroidAabb = FAABB3::EmptyAABB();
192 Вызывает ComputeCentroidAabb(Elements, CentroidAabb)
194 Объявляет — const int32 SplitAxis = CentroidAabb.LargestAxis();
196 Объявляет — TArray<FAabbBin> Bins;
197 Вызывает Bins.SetNum(BinCount)
199 Объявляет — FReal BinLowerBound;
200 Объявляет — FReal BinBoundsInvSize;
201 Вызывает ComputeBoundsForBins(CentroidAabb, SplitAxis, BinLowerBound, BinBoundsInvSize)
202 Вызывает ComputeBins(Elements, SplitAxis, BinLowerBound, BinBoundsInvSize, Bins, BinIndices)
204 Объявляет — TArray<FBinSplitPlane> BinSplitPlanes;
205 Вызывает ComputeBinSplitPlanes(Bins, BinSplitPlanes)
206 Объявляет — const int32 SplitPlaneIndex = PickBestBinSplitPlane(BinSplitPlanes);
210 Возвращает SplitPlaneIndex + 1
```

<a id="sym-1418801"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::PartitionEntriesWithSpatialMedian

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithms.h, строка 215 · function

```
int32 Chaos::SpatialPartition::AabbTreeAlgorithm::PartitionEntriesWithSpatialMedian(TArrayView<const ElementType> & Elements)
```

AST · строки 215–221

```
217 Объявляет — int32 SplitAxis;
218 Объявляет — FReal SplitPosition;
219 Вызывает ComputeSplitPlaneWithSpatialMedianHeuristic(Elements, SplitAxis, SplitPosition)
220 Возвращает PartitionElementsInPlace(Elements, SplitAxis, SplitPosition)
```

<a id="sym-1418802"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::PartitionEntriesWithMedianVariance

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithms.h, строка 225 · function

```
int32 Chaos::SpatialPartition::AabbTreeAlgorithm::PartitionEntriesWithMedianVariance(TArrayView<const ElementType> & Elements)
```

AST · строки 225–231

```
227 Объявляет — int32 SplitAxis;
228 Объявляет — FReal SplitPosition;
229 Вызывает ComputeSplitPlaneWithMedianVarianceHeuristic(Elements, SplitAxis, SplitPosition)
230 Возвращает PartitionElementsInPlace(Elements, SplitAxis, SplitPosition)
```

<a id="sym-1418803"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::PartitionEntriesWithSurfaceArea

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Algorithms/PartitioningAlgorithms.h, строка 235 · function

```
int32 Chaos::SpatialPartition::AabbTreeAlgorithm::PartitionEntriesWithSurfaceArea(TArrayView<const ElementType> & Elements,const int32 BinCount,TArrayView<int32> & BinIndices)
```

AST · строки 235–241

```
237 Вызывает check(BinIndices.Num() == Elements.Num())
239 Объявляет — const int32 BestBinSplitIndex = ComputeSplitPlaneWithSurfaceAreaHeuristic(Elements, BinCount, BinIndices);
240 Возвращает PartitionElementsInPlace(Elements, BinIndices, BestBinSplitIndex)
```

<a id="sym-1418804"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::FStaticAabbTreeTimeSlicer

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Algorithms/StaticAabbTreeTimeSlicer.cpp, строка 10 · function

```
Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::FStaticAabbTreeTimeSlicer(const FConfig & InConfig,TArray<FAabbTreeLeafElement> && InElements)
```

AST · строки 10–35

```
11 Инициализирует — : Config(InConfig) , Elements(MoveTemp(InElements))
14 Объявляет — const int32 ElementCount = Elements.Num();
15 Если (ElementCount == 0)
17   Завершает вызов без значения
19 Если (!ensure(Config.MaxElementsPerLeaf != 0))
21   Записывает в Config.MaxElementsPerLeaf значение 1
23 Если (!ensure(Config.SurfaceAreaHeuristicBinCount > 0))
25   Записывает в Config.SurfaceAreaHeuristicBinCount значение 1
28 Объявляет — const int32 MinimumLeafCount = (ElementCount / Config.MaxElementsPerLeaf) + 1;
29 Объявляет — const int32 MinimumNodeCount = MinimumLeafCount * 2 - 1;
30 Вызывает Nodes.Reserve(MinimumNodeCount)
31 Записывает в RootIndex значение AllocateNode()
32 Вызывает WorkloadStack.Reserve(MinimumNodeCount)
33 Вызывает Leaves.Reserve(MinimumLeafCount)
34 Вызывает AddNewWorkload(TArrayView<const FAabbTreeLeafElement>(Elements), RootIndex, 0)
```

<a id="sym-1418805"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::Run

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Algorithms/StaticAabbTreeTimeSlicer.cpp, строка 37 · function

```
bool Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::Run()
```

AST · строки 37–65

```
39 Если (IsFinished())
41   Возвращает false
44 Объявляет — FWorkload& Workload = WorkloadStack.Last();
45 Выбор ветви — switch (Workload.State)
47   Ветка EState::Setup
49     Вызывает RunSetup(Workload)
50     Выходит из ближайшего цикла или switch — break;
52   Ветка EState::Partition
54     Вызывает RunPartition(Workload)
55     Выходит из ближайшего цикла или switch — break;
57   Ветка EState::Finish
59     Вызывает RunFinish(Workload)
60     Выходит из ближайшего цикла или switch — break;
64 Возвращает !IsFinished()
```

<a id="sym-1418806"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::IsFinished

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Algorithms/StaticAabbTreeTimeSlicer.cpp, строка 67 · function

```
bool Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::IsFinished() const
```

Возвращает результат WorkloadStack.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–70

```
69 Возвращает WorkloadStack.IsEmpty()
```

<a id="sym-1418807"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::GetRootIndex

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Algorithms/StaticAabbTreeTimeSlicer.cpp, строка 72 · function

```
int32 Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::GetRootIndex() const
```

AST · строки 72–75

```
74 Возвращает RootIndex
```

<a id="sym-1418808"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::GetNodes

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Algorithms/StaticAabbTreeTimeSlicer.cpp, строка 77 · function

```
TArray<FAabbTreeNode> & Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::GetNodes()
```

Границы Ctags · строки 77–80

```
79 Возвращает Nodes
```

<a id="sym-1418809"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::GetLeaves

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Algorithms/StaticAabbTreeTimeSlicer.cpp, строка 82 · function

```
TArray<FAabbTreeLeaf> & Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::GetLeaves()
```

Границы Ctags · строки 82–85

```
84 Возвращает Leaves
```

<a id="sym-1418810"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::AllocateNode

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Algorithms/StaticAabbTreeTimeSlicer.cpp, строка 87 · function

```
int32 Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::AllocateNode()
```

AST · строки 87–92

```
90 Объявляет — int32 UnusedFreeListHead = INDEX_NONE;
91 Возвращает AabbTreeAlgorithm::AllocateNode(Nodes, UnusedFreeListHead)
```

<a id="sym-1418811"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::BuildLeaf

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Algorithms/StaticAabbTreeTimeSlicer.cpp, строка 94 · function

```
int32 Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::BuildLeaf(const TArrayView<const FAabbTreeLeafElement> & InElements,const int32 NodeIndex)
```

AST · строки 94–99

```
96 Объявляет — const int32 LeafIndex = Leaves.Emplace();
97 Вызывает Leaves[LeafIndex].Build(InElements, NodeIndex)
98 Возвращает LeafIndex
```

<a id="sym-1418812"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::AddNewWorkload

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Algorithms/StaticAabbTreeTimeSlicer.cpp, строка 101 · function

```
void Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::AddNewWorkload(const TArrayView<const FAabbTreeLeafElement> & InElements,const int32 NodeIndex,const int32 Depth)
```

AST · строки 101–108

```
103 Объявляет — FWorkload& Workload = WorkloadStack.Emplace_GetRef();
104 Записывает в Workload.Elements значение InElements
105 Записывает в Workload.NodeIndex значение NodeIndex
106 Записывает в Workload.State значение EState::Setup
107 Записывает в Workload.Depth значение Depth
```

<a id="sym-1418813"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::SplitWorkload

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Algorithms/StaticAabbTreeTimeSlicer.cpp, строка 110 · function

```
void Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::SplitWorkload(const FWorkload & ParentWorkload,int32 SplitIndex)
```

AST · строки 110–130

```
112 Объявляет — const int32 Count = ParentWorkload.Elements.Num();
113 Объявляет — int32 RightSize = Count - SplitIndex;
117 Если (SplitIndex == 0 || RightSize == 0)
119   Записывает в SplitIndex значение Count / 2
120   Записывает в RightSize значение Count - SplitIndex
123 Объявляет — TArrayView<const FAabbTreeLeafElement> LeftSlice = ParentWorkload.Elements.Slice(0, SplitIndex);
124 Объявляет — TArrayView<const FAabbTreeLeafElement> RightSlice = ParentWorkload.Elements.Slice(SplitIndex, RightSize);
126 Объявляет — const int32 NewDepth = ParentWorkload.Depth + 1;
127 Объявляет — const FAabbTreeNode& Node = Nodes[ParentWorkload.NodeIndex];
128 Вызывает AddNewWorkload(LeftSlice, Node.Left, NewDepth)
129 Вызывает AddNewWorkload(RightSlice, Node.Right, NewDepth)
```

<a id="sym-1418814"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::Initialize

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Algorithms/StaticAabbTreeTimeSlicer.cpp, строка 132 · function

```
void Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::Initialize(FWorkload & Workload)
```

AST · строки 132–152

```
134 Выбор ветви — switch (Config.PartitioningMethod)
136   Ветка EPartitioningMethod::CentroidSpatialMedian
138     Вызывает CentroidSpatialMedianWorkload.Reset()
139     Выходит из ближайшего цикла или switch — break;
141   Ветка EPartitioningMethod::CentroidVariance
143     Вызывает CentroidVarianceWorkload.Reset()
144     Выходит из ближайшего цикла или switch — break;
146   Ветка EPartitioningMethod::SurfaceArea
148     Вызывает BinnedSurfaceAreaWorkload.Reset()
149     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1418815"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::RunSetup

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Algorithms/StaticAabbTreeTimeSlicer.cpp, строка 154 · function

```
void Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::RunSetup(FWorkload & Workload)
```

AST · строки 154–179

```
156 Вызывает Initialize(Workload)
158 Если (Workload.Elements.Num() <= Config.MaxElementsPerLeaf || Workload.Depth >= Config.MaxTreeDepth)
160   Объявляет — const int32 LeafIndex = BuildLeaf(Workload.Elements, Workload.NodeIndex);
161   Записывает в Nodes[Workload.NodeIndex].UserData значение LeafIndex
162   Записывает в Nodes[Workload.NodeIndex].Aabb значение Leaves[LeafIndex].Aabb
163   Вызывает WorkloadStack.Pop(EAllowShrinking::No)
165 Иначе
169   Объявляет — const int32 LeftIndex = AllocateNode();
170   Объявляет — const int32 RightIndex = AllocateNode();
171   Объявляет — FAabbTreeNode& Node = Nodes[Workload.NodeIndex];
172   Записывает в Node.Left значение LeftIndex
173   Записывает в Node.Right значение RightIndex
174   Записывает в Nodes[Node.Left].Parent значение Workload.NodeIndex
175   Записывает в Nodes[Node.Right].Parent значение Workload.NodeIndex
177   Записывает в Workload.State значение EState::Partition
```

<a id="sym-1418816"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::RunPartition

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Algorithms/StaticAabbTreeTimeSlicer.cpp, строка 181 · function

```
void Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::RunPartition(FWorkload & Workload)
```

AST · строки 181–201

```
183 Выбор ветви — switch (Config.PartitioningMethod)
185   Ветка EPartitioningMethod::CentroidSpatialMedian
187     Вызывает CentroidSpatialMedianWorkload.Run(*this, Workload)
188     Выходит из ближайшего цикла или switch — break;
190   Ветка EPartitioningMethod::CentroidVariance
192     Вызывает CentroidVarianceWorkload.Run(*this, Workload)
193     Выходит из ближайшего цикла или switch — break;
195   Ветка EPartitioningMethod::SurfaceArea
197     Вызывает BinnedSurfaceAreaWorkload.Run(*this, Workload)
198     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1418817"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::RunFinish

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Algorithms/StaticAabbTreeTimeSlicer.cpp, строка 203 · function

```
void Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::RunFinish(FWorkload & Workload)
```

AST · строки 203–210

```
207 Вызывает AabbTreeAlgorithm::RecomputeAabb(Nodes, Workload.NodeIndex)
209 Вызывает WorkloadStack.Pop(EAllowShrinking::No)
```

<a id="sym-1418818"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::ComputeCentroidAabb

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Algorithms/StaticAabbTreeTimeSlicer.cpp, строка 212 · function

```
bool Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::ComputeCentroidAabb(FWorkload & Workload,int32 & Start,FAABB3 & OutCentroidAabb) const
```

AST · строки 212–222

```
214 Объявляет — const int32 RemainingSize = Workload.Elements.Num() - Start;
215 Объявляет — const int32 SliceSize = FMath::Min(Config.BatchSize, RemainingSize);
217 Объявляет — TArrayView<const FAabbTreeLeafElement> WorkSlice = Workload.Elements.Slice(Start, SliceSize);
218 Вызывает AabbTreeAlgorithm::ComputeCentroidAabb(WorkSlice, OutCentroidAabb)
220 Обновляет Start операцией += с SliceSize
221 Возвращает SliceSize == RemainingSize
```

<a id="sym-1418819"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::ComputeCentroidVariance

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Algorithms/StaticAabbTreeTimeSlicer.cpp, строка 224 · function

```
bool Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::ComputeCentroidVariance(FWorkload & Workload,int32 & Start,int32 & ProcessedCount,FVec3 & OutAverageCenter,FVec3 & OutScaledCenterVariance) const
```

AST · строки 224–234

```
226 Объявляет — const int32 RemainingSize = Workload.Elements.Num() - Start;
227 Объявляет — const int32 SliceSize = FMath::Min(Config.BatchSize, RemainingSize);
229 Объявляет — TArrayView<const FAabbTreeLeafElement> WorkSlice = Workload.Elements.Slice(Start, SliceSize);
230 Вызывает AabbTreeAlgorithm::ComputeScaledVariance(WorkSlice, ProcessedCount, OutAverageCenter, OutScaledCenterVariance)
232 Обновляет Start операцией += с SliceSize
233 Возвращает SliceSize == RemainingSize
```

<a id="sym-1418820"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::FCentroidSpatialMedianWorkload::Reset

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Algorithms/StaticAabbTreeTimeSlicer.cpp, строка 236 · function

```
void Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::FCentroidSpatialMedianWorkload::Reset()
```

Границы Ctags · строки 236–244

```
238 Записывает в PartitionState значение EPartitionState::Select
239 Записывает в Start значение 0
240 Записывает в End значение 0
241 Записывает в SplitAxis значение 0
242 Записывает в SplitPosition значение 0
243 Записывает в CentroidAabb значение FAABB3::EmptyAABB()
```

<a id="sym-1418821"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::FCentroidSpatialMedianWorkload::Run

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Algorithms/StaticAabbTreeTimeSlicer.cpp, строка 246 · function

```
void Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::FCentroidSpatialMedianWorkload::Run(FStaticAabbTreeTimeSlicer & TimeSlicer,FWorkload & Workload)
```

Границы Ctags · строки 246–256

```
248 Если (PartitionState == EPartitionState::Select)
250   Вызывает RunSelect(TimeSlicer, Workload)
252 Иначе
252   Если (PartitionState == EPartitionState::Partition)
254     Вызывает RunPartition(TimeSlicer, Workload)
```

<a id="sym-1418822"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::FCentroidSpatialMedianWorkload::RunSelect

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Algorithms/StaticAabbTreeTimeSlicer.cpp, строка 258 · function

```
void Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::FCentroidSpatialMedianWorkload::RunSelect(FStaticAabbTreeTimeSlicer & TimeSlicer,FWorkload & Workload)
```

Границы Ctags · строки 258–272

```
260 Объявляет — const bool bFinished = TimeSlicer.ComputeCentroidAabb(Workload, Start, CentroidAabb);
261 Если (bFinished)
264   Записывает в SplitAxis значение AabbTreeAlgorithm::PickLargestAxis(CentroidAabb.Extents())
265   Записывает в SplitPosition значение CentroidAabb.GetCenter()[SplitAxis]
268   Записывает в PartitionState значение EPartitionState::Partition
269   Записывает в Start значение 0
270   Записывает в End значение Workload.Elements.Num()
```

<a id="sym-1418823"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::FCentroidSpatialMedianWorkload::RunPartition

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Algorithms/StaticAabbTreeTimeSlicer.cpp, строка 274 · function

```
void Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::FCentroidSpatialMedianWorkload::RunPartition(FStaticAabbTreeTimeSlicer & TimeSlicer,FWorkload & Workload)
```

Границы Ctags · строки 274–286

```
276 Объявляет — const int32 MaxCount = TimeSlicer.Config.BatchSize;
278 Объявляет — int32 SplitIndex = 0;
279 Объявляет — const bool bFinished = !AabbTreeAlgorithm::PartitionElementsInPlace(Workload.Elements, SplitAxis, SplitPosition, MaxCount, Start, End, SplitIndex);
280 Если (bFinished)
283   Записывает в Workload.State значение EState::Finish
284   Вызывает TimeSlicer.SplitWorkload(Workload, SplitIndex)
```

<a id="sym-1418824"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::FCentroidVarianceWorkload::Reset

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Algorithms/StaticAabbTreeTimeSlicer.cpp, строка 288 · function

```
void Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::FCentroidVarianceWorkload::Reset()
```

Границы Ctags · строки 288–299

```
290 Записывает в PartitionState значение EPartitionState::Select
291 Записывает в Start значение 0
292 Записывает в End значение 0
293 Записывает в SplitAxis значение 0
294 Записывает в SplitPosition значение 0
295 Записывает в CentroidAabb значение FAABB3::EmptyAABB()
296 Записывает в ProcessedCount значение 0
297 Записывает в AverageCenter значение FVec3::Zero()
298 Записывает в ScaledCenterVariance значение FVec3::Zero()
```

<a id="sym-1418825"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::FCentroidVarianceWorkload::Run

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Algorithms/StaticAabbTreeTimeSlicer.cpp, строка 301 · function

```
void Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::FCentroidVarianceWorkload::Run(FStaticAabbTreeTimeSlicer & TimeSlicer,FWorkload & Workload)
```

Границы Ctags · строки 301–311

```
303 Если (PartitionState == EPartitionState::Select)
305   Вызывает RunSelect(TimeSlicer, Workload)
307 Иначе
307   Если (PartitionState == EPartitionState::Partition)
309     Вызывает RunPartition(TimeSlicer, Workload)
```

<a id="sym-1418826"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::FCentroidVarianceWorkload::RunSelect

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Algorithms/StaticAabbTreeTimeSlicer.cpp, строка 313 · function

```
void Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::FCentroidVarianceWorkload::RunSelect(FStaticAabbTreeTimeSlicer & TimeSlicer,FWorkload & Workload)
```

Границы Ctags · строки 313–328

```
315 Объявляет — bool bFinished = TimeSlicer.ComputeCentroidVariance(Workload, Start, ProcessedCount, AverageCenter, ScaledCenterVariance);
316 Если (bFinished)
320   Записывает в SplitAxis значение PickLargestAxis(ScaledCenterVariance)
321   Записывает в SplitPosition значение AverageCenter[SplitAxis]
324   Записывает в PartitionState значение EPartitionState::Partition
325   Записывает в Start значение 0
326   Записывает в End значение Workload.Elements.Num()
```

<a id="sym-1418827"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::FCentroidVarianceWorkload::RunPartition

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Algorithms/StaticAabbTreeTimeSlicer.cpp, строка 330 · function

```
void Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::FCentroidVarianceWorkload::RunPartition(FStaticAabbTreeTimeSlicer & TimeSlicer,FWorkload & Workload)
```

Границы Ctags · строки 330–342

```
332 Объявляет — const int32 MaxCount = TimeSlicer.Config.BatchSize;
334 Объявляет — int32 SplitIndex = 0;
335 Объявляет — const bool bFinished = !AabbTreeAlgorithm::PartitionElementsInPlace(Workload.Elements, SplitAxis, SplitPosition, MaxCount, Start, End, SplitIndex);
336 Если (bFinished)
339   Записывает в Workload.State значение EState::Finish
340   Вызывает TimeSlicer.SplitWorkload(Workload, SplitIndex)
```

<a id="sym-1418828"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::FBinnedSurfaceAreaWorkload::Reset

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Algorithms/StaticAabbTreeTimeSlicer.cpp, строка 344 · function

```
void Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::FBinnedSurfaceAreaWorkload::Reset()
```

Границы Ctags · строки 344–359

```
346 Записывает в State значение EPartitionState::ComputeBounds
348 Записывает в CentroidAabb значение FAABB3::EmptyAABB()
349 Вызывает Bins.Reset()
350 Вызывает BinIndices.Reset()
351 Вызывает BinSplitPlanes.Reset()
352 Записывает в BoundsLowerBound значение 0
353 Записывает в InvBoundsSize значение 0
354 Записывает в Start значение 0
355 Записывает в End значение 0
356 Записывает в SplitAxis значение 0
357 Записывает в BinSplitIndex значение 0
358 Записывает в SplitIndex значение 0
```

<a id="sym-1418829"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::FBinnedSurfaceAreaWorkload::Run

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Algorithms/StaticAabbTreeTimeSlicer.cpp, строка 361 · function

```
void Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::FBinnedSurfaceAreaWorkload::Run(FStaticAabbTreeTimeSlicer & TimeSlicer,FWorkload & Workload)
```

Границы Ctags · строки 361–375

```
363 Если (State == EPartitionState::ComputeBounds)
365   Вызывает RunComputeBounds(TimeSlicer, Workload)
367 Иначе
367   Если (State == EPartitionState::ComputeBins)
369     Вызывает RunComputeBins(TimeSlicer, Workload)
371   Иначе
371     Если (State == EPartitionState::Partition)
373       Вызывает RunPartition(TimeSlicer, Workload)
```

<a id="sym-1418830"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::FBinnedSurfaceAreaWorkload::RunComputeBounds

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Algorithms/StaticAabbTreeTimeSlicer.cpp, строка 377 · function

```
void Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::FBinnedSurfaceAreaWorkload::RunComputeBounds(FStaticAabbTreeTimeSlicer & TimeSlicer,FWorkload & Workload)
```

Границы Ctags · строки 377–396

```
379 Объявляет — const bool bFinished = TimeSlicer.ComputeCentroidAabb(Workload, Start, CentroidAabb);
380 Если (bFinished)
383   Записывает в SplitAxis значение CentroidAabb.LargestAxis()
386   Записывает в State значение EPartitionState::ComputeBins
387   Записывает в Start значение 0
389   Записывает в BoundsLowerBound значение CentroidAabb.Min()[SplitAxis]
390   Объявляет — const FReal BinUpperBound = CentroidAabb.Max()[SplitAxis];
391   Объявляет — const FReal BoundsSize = BinUpperBound - BoundsLowerBound;
392   Записывает в InvBoundsSize значение BoundsSize != 0 ? (1.0f / BoundsSize) : 0
393   Вызывает Bins.SetNum(TimeSlicer.Config.SurfaceAreaHeuristicBinCount)
394   Вызывает BinIndices.SetNum(Workload.Elements.Num())
```

<a id="sym-1418831"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::FBinnedSurfaceAreaWorkload::RunComputeBins

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Algorithms/StaticAabbTreeTimeSlicer.cpp, строка 398 · function

```
void Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::FBinnedSurfaceAreaWorkload::RunComputeBins(FStaticAabbTreeTimeSlicer & TimeSlicer,FWorkload & Workload)
```

Границы Ctags · строки 398–421

```
400 Объявляет — const int32 RemainingSize = Workload.Elements.Num() - Start;
401 Объявляет — const int32 SliceSize = FMath::Min(TimeSlicer.Config.BatchSize, RemainingSize);
403 Объявляет — TArrayView<const FAabbTreeLeafElement> WorkSlice = Workload.Elements.Slice(Start, SliceSize);
404 Объявляет — TArrayView<int32> BinIndicesSlice = TArrayView<int32>(BinIndices.GetData() + Start, SliceSize);
405 Вызывает AabbTreeAlgorithm::ComputeBins(WorkSlice, SplitAxis, BoundsLowerBound, InvBoundsSize, Bins, BinIndicesSlice)
406 Обновляет Start операцией += с SliceSize
408 Объявляет — const bool bFinished = (SliceSize == RemainingSize);
409 Если (bFinished)
413   Вызывает ComputeBinSplitPlanes(Bins, BinSplitPlanes)
414   Записывает в BinSplitIndex значение AabbTreeAlgorithm::PickBestBinSplitPlane(BinSplitPlanes) + 1
416   Записывает в Start значение 0
417   Записывает в End значение Workload.Elements.Num()
419   Записывает в State значение EPartitionState::Partition
```

<a id="sym-1418832"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::FBinnedSurfaceAreaWorkload::RunPartition

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Algorithms/StaticAabbTreeTimeSlicer.cpp, строка 423 · function

```
void Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::FBinnedSurfaceAreaWorkload::RunPartition(FStaticAabbTreeTimeSlicer & TimeSlicer,FWorkload & Workload)
```

Границы Ctags · строки 423–436

```
425 Объявляет — const int32 MaxCount = TimeSlicer.Config.BatchSize;
427 Объявляет — TArrayView<int32> BinIndicesView(BinIndices);
428 Объявляет — const bool bFinished = !AabbTreeAlgorithm::PartitionElementsInPlace(Workload.Elements, BinIndicesView, BinSplitIndex, MaxCount, Start, End, SplitIndex);
430 Если (bFinished)
433   Записывает в Workload.State значение EState::Finish
434   Вызывает TimeSlicer.SplitWorkload(Workload, SplitIndex)
```

<a id="sym-1418833"></a>

## Chaos::SpatialPartition::ENUM_CLASS_FLAGS

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Collections/DefaultSpatialPartitionCollection.cpp, строка 7 · prototype

```
Chaos::SpatialPartition::ENUM_CLASS_FLAGS(FDefaultSpatialPartitionCollection::EInternalCategory)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1418834"></a>

## Chaos::SpatialPartition::FDefaultSpatialPartitionCollection::FDefaultSpatialPartitionCollection

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Collections/DefaultSpatialPartitionCollection.cpp, строка 9 · function

```
Chaos::SpatialPartition::FDefaultSpatialPartitionCollection::FDefaultSpatialPartitionCollection(const FConfig & Config)
```

AST · строки 9–13

```
10 Инициализирует — : StaticTree(Config.StaticConfig) , DynamicTree(Config.DynamicConfig)
12 Пустое тело функции.
```

<a id="sym-1418835"></a>

## Chaos::SpatialPartition::FDefaultSpatialPartitionCollection::Insert

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Collections/DefaultSpatialPartitionCollection.cpp, строка 15 · function

```
void Chaos::SpatialPartition::FDefaultSpatialPartitionCollection::Insert(const FUserDataType & UserData,const FAABB3 & Aabb,const FSpatialClassification & Classification,FSpatialHandle & OutHandle)
```

AST · строки 15–33

```
18 Вызывает check(!IsRebuilding())
20 Объявляет — const FEntryHandle Handle = Entries.Create();
21 Объявляет — const uint32 HandleValue = Handle.AsUint();
23 Объявляет — const bool bIsGlobal = IsGlobal(Aabb);
24 Объявляет — FEntry* Entry = Entries.Get(Handle);
25 Записывает в Entry->Category значение Classification.GetCategory()
26 Записывает в Entry->UserData значение UserData
27 Записывает в Entry->Aabb значение Aabb
28 Записывает в Entry->InternalCategory значение ToInternalCategory(Entry->Category, true, bIsGlobal)
30 Вызывает InsertInternal(Handle, Aabb, Entry->InternalCategory, Entry->Handle)
32 Вызывает OutHandle.SetValue(HandleValue)
```

<a id="sym-1418836"></a>

## Chaos::SpatialPartition::FDefaultSpatialPartitionCollection::Update

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Collections/DefaultSpatialPartitionCollection.cpp, строка 35 · function

```
void Chaos::SpatialPartition::FDefaultSpatialPartitionCollection::Update(const FUserDataType & UserData,const FAABB3 & Aabb,const FSpatialClassification & Classification,FSpatialHandle & InOutHandle)
```

AST · строки 35–68

```
38 Вызывает check(!IsRebuilding())
40 Объявляет — const uint32 HandleValue = (uint32)InOutHandle.GetValue();
41 Объявляет — FEntryHandle Handle;
42 Вызывает Handle.FromUint(HandleValue)
44 Объявляет — FEntry* Entry = Entries.Get(Handle);
45 Если (!ensure(Entry != nullptr))
47   Завершает вызов без значения
50 Объявляет — const bool bIsGlobal = IsGlobal(Aabb);
51 Объявляет — const EInternalCategory OldCategory = Entry->InternalCategory;
52 Записывает в Entry->Category значение Classification.GetCategory()
53 Записывает в Entry->UserData значение UserData
54 Записывает в Entry->Aabb значение Aabb
55 Записывает в Entry->InternalCategory значение ToInternalCategory(Entry->Category, true, bIsGlobal)
59 Если (Entry->InternalCategory != OldCategory)
61   Вызывает RemoveInternal(OldCategory, Entry->Handle)
62   Вызывает InsertInternal(Handle, Aabb, Entry->InternalCategory, Entry->Handle)
64 Иначе
66   Вызывает UpdateInternal(Handle, Aabb, Entry->InternalCategory, Entry->Handle)
```

<a id="sym-1418837"></a>

## Chaos::SpatialPartition::FDefaultSpatialPartitionCollection::Remove

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Collections/DefaultSpatialPartitionCollection.cpp, строка 70 · function

```
void Chaos::SpatialPartition::FDefaultSpatialPartitionCollection::Remove(FSpatialHandle & InOutHandle)
```

AST · строки 70–88

```
73 Вызывает check(!IsRebuilding())
75 Объявляет — const uint32 HandleValue = (uint32)InOutHandle.GetValue();
76 Вызывает InOutHandle.SetValue(INDEX_NONE)
77 Объявляет — FEntryHandle EntryHandle;
78 Вызывает EntryHandle.FromUint(HandleValue)
80 Объявляет — FEntry* Entry = Entries.Get(EntryHandle);
81 Если (!ensure(Entry != nullptr))
83   Завершает вызов без значения
86 Вызывает RemoveInternal(Entry->InternalCategory, Entry->Handle)
87 Вызывает Entries.Destroy(EntryHandle)
```

<a id="sym-1418838"></a>

## Chaos::SpatialPartition::FDefaultSpatialPartitionCollection::Overlap

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Collections/DefaultSpatialPartitionCollection.cpp, строка 90 · function

```
void Chaos::SpatialPartition::FDefaultSpatialPartitionCollection::Overlap(const FOverlapQueryData & QueryData,FOverlapVisitor & Visitor,ESpatialCategoryMask CategoryMask) const
```

AST · строки 90–95

```
92 Объявляет — FInternalOverlapVisitor CollectionVisitor(this, CategoryMask, Visitor);
93 Объявляет — FOverlapQueryRuntimeData QueryRuntimeData(QueryData);
94 Вызывает QueryInternal(CategoryMask, QueryRuntimeData, CollectionVisitor)
```

<a id="sym-1418839"></a>

## Chaos::SpatialPartition::FDefaultSpatialPartitionCollection::Raycast

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Collections/DefaultSpatialPartitionCollection.cpp, строка 97 · function

```
void Chaos::SpatialPartition::FDefaultSpatialPartitionCollection::Raycast(const FRaycastQueryData & QueryData,FRaycastVisitor & Visitor,ESpatialCategoryMask CategoryMask) const
```

AST · строки 97–102

```
99 Объявляет — FInternalRaycastVisitor CollectionVisitor(this, CategoryMask, Visitor);
100 Объявляет — FRaycastQueryRuntimeData QueryRuntimeData(QueryData);
101 Вызывает QueryInternal(CategoryMask, QueryRuntimeData, CollectionVisitor)
```

<a id="sym-1418840"></a>

## Chaos::SpatialPartition::FDefaultSpatialPartitionCollection::Sweep

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Collections/DefaultSpatialPartitionCollection.cpp, строка 104 · function

```
void Chaos::SpatialPartition::FDefaultSpatialPartitionCollection::Sweep(const FSweepQueryData & QueryData,FSweepVisitor & Visitor,ESpatialCategoryMask CategoryMask) const
```

AST · строки 104–109

```
106 Объявляет — FInternalSweepVisitor CollectionVisitor(this, CategoryMask, Visitor);
107 Объявляет — FSweepQueryRuntimeData QueryRuntimeData(QueryData);
108 Вызывает QueryInternal(CategoryMask, QueryRuntimeData, CollectionVisitor)
```

<a id="sym-1418841"></a>

## Chaos::SpatialPartition::FDefaultSpatialPartitionCollection::NeedsRebuilding

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Collections/DefaultSpatialPartitionCollection.cpp, строка 111 · function

```
bool Chaos::SpatialPartition::FDefaultSpatialPartitionCollection::NeedsRebuilding() const
```

AST · строки 111–114

```
113 Возвращает !DirtyStaticEntries.IsEmpty() || StaticRebuildContext.IsValid()
```

<a id="sym-1418842"></a>

## Chaos::SpatialPartition::FDefaultSpatialPartitionCollection::Rebuild

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Collections/DefaultSpatialPartitionCollection.cpp, строка 116 · function

```
FDefaultSpatialPartitionCollection::ERebuildStatus Chaos::SpatialPartition::FDefaultSpatialPartitionCollection::Rebuild()
```

AST · строки 116–158

```
119 Если (!StaticRebuildContext.IsValid())
122   Если (DirtyStaticEntries.IsEmpty())
124     Возвращает ERebuildStatus::Finished
128   Перебор — for (const FEntryHandle& Handle : DirtyStaticEntries)
130     Объявляет — FEntry* Entry = Entries.Get(Handle);
131     Вызывает check(Entry != nullptr)
135     Если (Entry->Category == ESpatialCategory::Static)
137       Вызывает check(EnumHasAnyFlags(Entry->InternalCategory, EInternalCategory::Dirty))
138       Вызывает EnumRemoveFlags(Entry->InternalCategory, EInternalCategory::Dirty)
139       Вызывает StaticTree.InsertDeferred(Handle.AsUint(), Entry->Aabb, Entry->Handle)
142   Вызывает DirtyStaticEntries.Reset()
145   Записывает в StaticRebuildContext значение MakeUnique<FStaticAabbTree::FRebuildContext>()
146   Вызывает StaticTree.BeginRebuild(*StaticRebuildContext.Get())
149 Объявляет — ERebuildStatus RebuildStatus = StaticRebuildContext->Run();
150 Если (RebuildStatus == ERebuildStatus::Finished)
152   Вызывает StaticTree.CommitRebuild(*StaticRebuildContext.Get())
153   Записывает в StaticRebuildContext значение nullptr
155   Записывает в StaticDirty значение FDynamicAabbTree()
157 Возвращает RebuildStatus
```

<a id="sym-1418843"></a>

## Chaos::SpatialPartition::FDefaultSpatialPartitionCollection::IsGlobal

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Collections/DefaultSpatialPartitionCollection.cpp, строка 160 · function

```
bool Chaos::SpatialPartition::FDefaultSpatialPartitionCollection::IsGlobal(const FAABB3 & Aabb) const
```

AST · строки 160–184

```
162 Объявляет — const FVec3& Min = Aabb.Min();
163 Объявляет — const FVec3& Max = Aabb.Max();
165 Цикл — for (int32 i = 0; i < 3; ++i)
167   Объявляет — const FReal& MinComponent = Min[i];
168   Объявляет — const FReal& MaxComponent = Max[i];
171   Если (MinComponent > MaxComponent)
173     Возвращает true
177   Если (!FMath::IsFinite(MinComponent) || !FMath::IsFinite(MaxComponent))
179     Возвращает true
183 Возвращает false
```

<a id="sym-1418844"></a>

## Chaos::SpatialPartition::FDefaultSpatialPartitionCollection::ToInternalCategory

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Collections/DefaultSpatialPartitionCollection.cpp, строка 186 · function

```
FDefaultSpatialPartitionCollection::EInternalCategory Chaos::SpatialPartition::FDefaultSpatialPartitionCollection::ToInternalCategory(const ESpatialCategory & Category,const bool bDirty,const bool bGlobal)
```

AST · строки 186–193

```
189 Объявляет — EInternalCategory InternalCategory = (Category == ESpatialCategory::Static) ? EInternalCategory::Static : EInternalCategory::Dynamic;
190 Записывает в InternalCategory значение SetOrClearFlag(InternalCategory, EInternalCategory::Dirty, bDirty)
191 Записывает в InternalCategory значение SetOrClearFlag(InternalCategory, EInternalCategory::Global, bGlobal)
192 Возвращает InternalCategory
```

<a id="sym-1418845"></a>

## Chaos::SpatialPartition::FDefaultSpatialPartitionCollection::SetOrClearFlag

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Collections/DefaultSpatialPartitionCollection.cpp, строка 195 · function

```
FDefaultSpatialPartitionCollection::EInternalCategory Chaos::SpatialPartition::FDefaultSpatialPartitionCollection::SetOrClearFlag(const EInternalCategory Flags,const EInternalCategory Flag,bool bState)
```

AST · строки 195–205

```
197 Если (bState)
199   Возвращает Flags | Flag
201 Иначе
203   Возвращает Flags & ~Flag
```

<a id="sym-1418846"></a>

## Chaos::SpatialPartition::FDefaultSpatialPartitionCollection::GetEntryFromHandleValue

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Collections/DefaultSpatialPartitionCollection.cpp, строка 207 · function

```
const FDefaultSpatialPartitionCollection::FEntry * Chaos::SpatialPartition::FDefaultSpatialPartitionCollection::GetEntryFromHandleValue(uint32 Index) const
```

AST · строки 207–212

```
209 Объявляет — FEntryHandle Handle;
210 Вызывает Handle.FromUint(Index)
211 Возвращает Entries.Get(Handle)
```

<a id="sym-1418847"></a>

## Chaos::SpatialPartition::FDefaultSpatialPartitionCollection::IsRebuilding

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Collections/DefaultSpatialPartitionCollection.cpp, строка 214 · function

```
bool Chaos::SpatialPartition::FDefaultSpatialPartitionCollection::IsRebuilding() const
```

Возвращает результат StaticRebuildContext.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 214–217

```
216 Возвращает StaticRebuildContext.IsValid()
```

<a id="sym-1418848"></a>

## Chaos::SpatialPartition::FDefaultSpatialPartitionCollection::InsertInternal

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Collections/DefaultSpatialPartitionCollection.cpp, строка 219 · function

```
void Chaos::SpatialPartition::FDefaultSpatialPartitionCollection::InsertInternal(const FEntryHandle & EntryHandle,const FAABB3 & Aabb,const EInternalCategory Category,FSpatialHandle & OutHandle)
```

AST · строки 219–247

```
221 Объявляет — const uint32 UserData = EntryHandle.AsUint();
222 Выбор ветви — switch (Category)
224   Ветка EInternalCategory::Static
225     Вызывает ensureMsgf(false, TEXT("InsertInternal: State 'Static' shouldn't be possible as static insert are always marked dirty."))
226     Вызывает StaticTree.InsertDeferred(UserData, Aabb, OutHandle)
227     Выходит из ближайшего цикла или switch — break;
228   Ветка EInternalCategory::StaticDirty
229     Вызывает StaticDirty.Insert(UserData, Aabb, OutHandle)
230     Вызывает DirtyStaticEntries.Add(EntryHandle)
231     Выходит из ближайшего цикла или switch — break;
232   Ветка EInternalCategory::StaticGlobal
233     Вызывает StaticGlobal.Insert(UserData, Aabb, OutHandle)
234     Выходит из ближайшего цикла или switch — break;
235   Ветка EInternalCategory::Dynamic
236     Вызывает ensureMsgf(false, TEXT("InsertInternal: State 'Dynamic' shouldn't be possible as inserts are always marked dirty."))
237   Ветка EInternalCategory::DynamicDirty
238     Вызывает DynamicTree.Insert(UserData, Aabb, OutHandle)
239     Выходит из ближайшего цикла или switch — break;
240   Ветка EInternalCategory::DynamicGlobal
241     Вызывает DynamicGlobal.Insert(UserData, Aabb, OutHandle)
242     Выходит из ближайшего цикла или switch — break;
243   Ветка default
244     Вызывает ensure(false)
245     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1418849"></a>

## Chaos::SpatialPartition::FDefaultSpatialPartitionCollection::UpdateInternal

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Collections/DefaultSpatialPartitionCollection.cpp, строка 249 · function

```
void Chaos::SpatialPartition::FDefaultSpatialPartitionCollection::UpdateInternal(const FEntryHandle & EntryHandle,const FAABB3 & Aabb,const EInternalCategory Category,FSpatialHandle & InOutHandle)
```

AST · строки 249–276

```
251 Объявляет — const uint32 UserData = EntryHandle.AsUint();
252 Выбор ветви — switch (Category)
254   Ветка EInternalCategory::Static
255     Вызывает ensureMsgf(false, TEXT("UpdateInternal: State 'Static' shouldn't be possible as static updates are always marked dirty."))
256     Вызывает StaticTree.UpdateDeferred(UserData, Aabb, InOutHandle)
257     Выходит из ближайшего цикла или switch — break;
258   Ветка EInternalCategory::StaticDirty
259     Вызывает StaticDirty.Update(UserData, Aabb, InOutHandle)
260     Выходит из ближайшего цикла или switch — break;
261   Ветка EInternalCategory::StaticGlobal
262     Вызывает StaticGlobal.Update(UserData, Aabb, InOutHandle)
263     Выходит из ближайшего цикла или switch — break;
264   Ветка EInternalCategory::Dynamic
265     Вызывает ensureMsgf(false, TEXT("UpdateInternal: State 'Dynamic' shouldn't be possible as updates are always marked dirty."))
266   Ветка EInternalCategory::DynamicDirty
267     Вызывает DynamicTree.Update(UserData, Aabb, InOutHandle)
268     Выходит из ближайшего цикла или switch — break;
269   Ветка EInternalCategory::DynamicGlobal
270     Вызывает DynamicGlobal.Update(UserData, Aabb, InOutHandle)
271     Выходит из ближайшего цикла или switch — break;
272   Ветка default
273     Вызывает ensure(false)
274     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1418850"></a>

## Chaos::SpatialPartition::FDefaultSpatialPartitionCollection::RemoveInternal

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Collections/DefaultSpatialPartitionCollection.cpp, строка 278 · function

```
void Chaos::SpatialPartition::FDefaultSpatialPartitionCollection::RemoveInternal(const EInternalCategory Category,FSpatialHandle & InOutHandle)
```

AST · строки 278–303

```
280 Выбор ветви — switch (Category)
282   Ветка EInternalCategory::Static
283     Вызывает StaticTree.RemoveMinimal(InOutHandle)
284     Выходит из ближайшего цикла или switch — break;
285   Ветка EInternalCategory::StaticDirty
286     Вызывает StaticDirty.Remove(InOutHandle)
287     Выходит из ближайшего цикла или switch — break;
288   Ветка EInternalCategory::StaticGlobal
289     Вызывает StaticGlobal.Remove(InOutHandle)
290     Выходит из ближайшего цикла или switch — break;
291   Ветка EInternalCategory::Dynamic
292     Вызывает ensureMsgf(false, TEXT("RemoveInternal: State 'Dynamic' shouldn't be possible as dynamic objects are always marked dirty."))
293   Ветка EInternalCategory::DynamicDirty
294     Вызывает DynamicTree.Remove(InOutHandle)
295     Выходит из ближайшего цикла или switch — break;
296   Ветка EInternalCategory::DynamicGlobal
297     Вызывает DynamicGlobal.Remove(InOutHandle)
298     Выходит из ближайшего цикла или switch — break;
299   Ветка default
300     Вызывает ensure(false)
301     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1418851"></a>

## Chaos::SpatialPartition::FNSquaredAabbCollection::Insert

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Collections/NSquaredAabbCollection.cpp, строка 7 · function

```
void Chaos::SpatialPartition::FNSquaredAabbCollection::Insert(const FUserDataType & UserData,const FAABB3 & Aabb,const FSpatialClassification & Classification,FSpatialHandle & OutHandle)
```

AST · строки 7–25

```
9 Объявляет — const ESpatialCategory Category = Classification.GetCategory();
10 Если (!ValidateCategory(Category))
12   Завершает вызов без значения
15 Объявляет — const FEntryHandle EntryHandle = Entries.Create();
17 Объявляет — FEntry* Entry = Entries.Get(EntryHandle);
18 Записывает в Entry->Aabb значение Aabb
19 Записывает в Entry->UserData значение UserData
20 Записывает в Entry->Classification значение Classification
22 Вызывает SpatialPartitions[(int32)Category].Insert(UserData, Aabb, Entry->Handle)
24 Вызывает OutHandle.SetValue((int32)EntryHandle.AsUint())
```

<a id="sym-1418852"></a>

## Chaos::SpatialPartition::FNSquaredAabbCollection::Update

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Collections/NSquaredAabbCollection.cpp, строка 27 · function

```
void Chaos::SpatialPartition::FNSquaredAabbCollection::Update(const FUserDataType & UserData,const FAABB3 & Aabb,const FSpatialClassification & Classification,FSpatialHandle & InOutHandle)
```

AST · строки 27–60

```
29 Объявляет — const ESpatialCategory Category = Classification.GetCategory();
30 Если (!ValidateCategory(Category))
32   Завершает вызов без значения
35 Объявляет — FEntryHandle EntryHandle;
36 Вызывает EntryHandle.FromUint((uint32)InOutHandle.GetValue())
38 Объявляет — FEntry* Entry = Entries.Get(EntryHandle);
39 Если (Entry == nullptr)
41   Завершает вызов без значения
44 Объявляет — const int32 OldCategoryIndex = (int32)Entry->Classification.GetCategory();
45 Объявляет — const int32 NewCategoryIndex = (int32)Category;
47 Записывает в Entry->Aabb значение Aabb
48 Записывает в Entry->UserData значение UserData
49 Записывает в Entry->Classification значение Classification
51 Если (OldCategoryIndex == NewCategoryIndex)
53   Вызывает SpatialPartitions[NewCategoryIndex].Update(UserData, Aabb, Entry->Handle)
55 Иначе
57   Вызывает SpatialPartitions[OldCategoryIndex].Remove(Entry->Handle)
58   Вызывает SpatialPartitions[NewCategoryIndex].Insert(UserData, Aabb, Entry->Handle)
```

<a id="sym-1418853"></a>

## Chaos::SpatialPartition::FNSquaredAabbCollection::Remove

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Collections/NSquaredAabbCollection.cpp, строка 62 · function

```
void Chaos::SpatialPartition::FNSquaredAabbCollection::Remove(FSpatialHandle & InOutHandle)
```

AST · строки 62–78

```
64 Объявляет — FEntryHandle EntryHandle;
65 Вызывает EntryHandle.FromUint((uint32)InOutHandle.GetValue())
66 Вызывает InOutHandle.SetValue(INDEX_NONE)
68 Объявляет — FEntry* Entry = Entries.Get(EntryHandle);
69 Если (Entry == nullptr)
71   Завершает вызов без значения
74 Объявляет — const int32 CategoryIndex = (int32)(Entry->Classification.GetCategory());
75 Вызывает SpatialPartitions[CategoryIndex].Remove(Entry->Handle)
77 Вызывает Entries.Destroy(EntryHandle)
```

<a id="sym-1418854"></a>

## Chaos::SpatialPartition::FNSquaredAabbCollection::Overlap

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Collections/NSquaredAabbCollection.cpp, строка 80 · function

```
void Chaos::SpatialPartition::FNSquaredAabbCollection::Overlap(const FOverlapQueryData & QueryData,FOverlapVisitor & Visitor,ESpatialCategoryMask CategoryMask) const
```

AST · строки 80–84

```
82 Объявляет — FOverlapQueryRuntimeData QueryRuntimeData(QueryData);
83 Вызывает RunQueries(CategoryMask, QueryRuntimeData, Visitor)
```

<a id="sym-1418855"></a>

## Chaos::SpatialPartition::FNSquaredAabbCollection::Raycast

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Collections/NSquaredAabbCollection.cpp, строка 86 · function

```
void Chaos::SpatialPartition::FNSquaredAabbCollection::Raycast(const FRaycastQueryData & QueryData,FRaycastVisitor & Visitor,ESpatialCategoryMask CategoryMask) const
```

AST · строки 86–90

```
88 Объявляет — FRaycastQueryRuntimeData QueryRuntimeData(QueryData);
89 Вызывает RunQueries(CategoryMask, QueryRuntimeData, Visitor)
```

<a id="sym-1418856"></a>

## Chaos::SpatialPartition::FNSquaredAabbCollection::Sweep

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Collections/NSquaredAabbCollection.cpp, строка 92 · function

```
void Chaos::SpatialPartition::FNSquaredAabbCollection::Sweep(const FSweepQueryData & QueryData,FSweepVisitor & Visitor,ESpatialCategoryMask CategoryMask) const
```

AST · строки 92–96

```
94 Объявляет — FSweepQueryRuntimeData QueryRuntimeData(QueryData);
95 Вызывает RunQueries(CategoryMask, QueryRuntimeData, Visitor)
```

<a id="sym-1418857"></a>

## Chaos::SpatialPartition::FNSquaredAabbCollection::Query

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Collections/NSquaredAabbCollection.cpp, строка 98 · function

```
EVisitResult Chaos::SpatialPartition::FNSquaredAabbCollection::Query(int32 CategoryIndex,FOverlapQueryRuntimeData & QueryRuntimeData,FOverlapVisitor & Visitor) const
```

AST · строки 98–101

```
100 Возвращает SpatialPartitions[CategoryIndex].Overlap(QueryRuntimeData, Visitor)
```

<a id="sym-1418858"></a>

## Chaos::SpatialPartition::FNSquaredAabbCollection::Query

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Collections/NSquaredAabbCollection.cpp, строка 103 · function

```
EVisitResult Chaos::SpatialPartition::FNSquaredAabbCollection::Query(int32 CategoryIndex,FRaycastQueryRuntimeData & QueryRuntimeData,FRaycastVisitor & Visitor) const
```

AST · строки 103–106

```
105 Возвращает SpatialPartitions[CategoryIndex].Raycast(QueryRuntimeData, Visitor)
```

<a id="sym-1418859"></a>

## Chaos::SpatialPartition::FNSquaredAabbCollection::Query

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Collections/NSquaredAabbCollection.cpp, строка 108 · function

```
EVisitResult Chaos::SpatialPartition::FNSquaredAabbCollection::Query(int32 CategoryIndex,FSweepQueryRuntimeData & QueryRuntimeData,FSweepVisitor & Visitor) const
```

AST · строки 108–111

```
110 Возвращает SpatialPartitions[CategoryIndex].Sweep(QueryRuntimeData, Visitor)
```

<a id="sym-1418860"></a>

## Chaos::SpatialPartition::FNSquaredAabbCollection::ValidateCategory

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Collections/NSquaredAabbCollection.cpp, строка 113 · function

```
bool Chaos::SpatialPartition::FNSquaredAabbCollection::ValidateCategory(const ESpatialCategory Category) const
```

AST · строки 113–121

```
115 Если (Category == ESpatialCategory::Static || Category == ESpatialCategory::Kinematic || Category == ESpatialCategory::Dynamic)
117   Возвращает true
119 Вызывает ensureMsgf(false, TEXT("Category %d is invalid."), EnumToUnderlyingType(Category))
120 Возвращает false
```

<a id="sym-1418861"></a>

## Chaos::SpatialPartition::FAabbTreeLeafElement::GetCenter

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Library/AabbTreeLeaf.cpp, строка 7 · function

```
FVec3 Chaos::SpatialPartition::FAabbTreeLeafElement::GetCenter() const
```

Возвращает результат Aabb.Center без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7–10

```
9 Возвращает Aabb.Center()
```

<a id="sym-1418862"></a>

## Chaos::SpatialPartition::FAabbTreeLeafElement::GetAabb

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Library/AabbTreeLeaf.cpp, строка 12 · function

```
const FAABB3 & Chaos::SpatialPartition::FAabbTreeLeafElement::GetAabb() const
```

Границы Ctags · строки 12–15

```
14 Возвращает Aabb
```

<a id="sym-1418863"></a>

## Chaos::SpatialPartition::FAabbTreeLeaf::Build

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Library/AabbTreeLeaf.cpp, строка 17 · function

```
void Chaos::SpatialPartition::FAabbTreeLeaf::Build(const TArrayView<const FAabbTreeLeafElement> & InElements,const int32 InNodeIndex)
```

AST · строки 17–22

```
19 Записывает в NodeIndex значение InNodeIndex
20 Записывает в Elements значение InElements
21 Вызывает RecomputeAabb()
```

<a id="sym-1418864"></a>

## Chaos::SpatialPartition::FAabbTreeLeaf::RecomputeAabb

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Library/AabbTreeLeaf.cpp, строка 24 · function

```
void Chaos::SpatialPartition::FAabbTreeLeaf::RecomputeAabb()
```

AST · строки 24–31

```
26 Записывает в Aabb значение FAABB3::EmptyAABB()
27 Перебор — for (const FAabbTreeLeafElement& Element : Elements)
29   Вызывает Aabb.GrowToInclude(Element.Aabb)
```

<a id="sym-1418865"></a>

## Chaos::SpatialPartition::FDynamicAabbTree::FDynamicAabbTree

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Library/DynamicAabbTree.cpp, строка 8 · function

```
Chaos::SpatialPartition::FDynamicAabbTree::FDynamicAabbTree(const FConfig & Config)
```

AST · строки 8–11

```
9 Инициализирует — : Config(Config)
10 Пустое тело функции.
```

<a id="sym-1418866"></a>

## Chaos::SpatialPartition::FDynamicAabbTree::Insert

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Library/DynamicAabbTree.cpp, строка 13 · function

```
void Chaos::SpatialPartition::FDynamicAabbTree::Insert(const FUserDataType & UserData,const FAABB3 & Aabb,FSpatialHandle & OutHandle)
```

AST · строки 13–17

```
15 Объявляет — const FAABB3 ExpandedAabb = Expand(Aabb);
16 Вызывает Insert(UserData, Aabb, ExpandedAabb, OutHandle)
```

<a id="sym-1418867"></a>

## Chaos::SpatialPartition::FDynamicAabbTree::Insert

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Library/DynamicAabbTree.cpp, строка 19 · function

```
void Chaos::SpatialPartition::FDynamicAabbTree::Insert(const FUserDataType & UserData,const FAABB3 & Aabb,const FAABB3 & ExpandedAabb,FSpatialHandle & OutHandle)
```

AST · строки 19–30

```
22 Объявляет — const int32 LeafIndex = AabbTreeAlgorithm::AllocateNode(Nodes, FreeListHeadIndex);
23 Объявляет — FAabbTreeNode& Node = Nodes[LeafIndex];
24 Записывает в Node.Aabb значение ExpandedAabb
25 Записывает в Node.UserData значение UserData
27 Вызывает InsertLeaf(LeafIndex, true)
29 Вызывает OutHandle.SetValue(LeafIndex)
```

<a id="sym-1418868"></a>

## Chaos::SpatialPartition::FDynamicAabbTree::Update

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Library/DynamicAabbTree.cpp, строка 32 · function

```
void Chaos::SpatialPartition::FDynamicAabbTree::Update(const FUserDataType & UserData,const FAABB3 & Aabb,FSpatialHandle & InOutHandle)
```

AST · строки 32–36

```
34 Объявляет — const FAABB3 ExpandedAabb = Expand(Aabb);
35 Вызывает Update(UserData, Aabb, ExpandedAabb, InOutHandle)
```

<a id="sym-1418869"></a>

## Chaos::SpatialPartition::FDynamicAabbTree::Update

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Library/DynamicAabbTree.cpp, строка 38 · function

```
void Chaos::SpatialPartition::FDynamicAabbTree::Update(const FUserDataType & UserData,const FAABB3 & Aabb,const FAABB3 & ExpandedAabb,FSpatialHandle & InOutHandle)
```

AST · строки 38–56

```
40 Объявляет — const int32 NodeIndex = (int32)InOutHandle.GetValue();
42 Записывает в Nodes[NodeIndex].UserData значение UserData
44 Если (Nodes[NodeIndex].Aabb.Contains(Aabb))
46   Завершает вызов без значения
51 Вызывает RemoveLeaf(NodeIndex, true)
53 Записывает в Nodes[NodeIndex].Aabb значение ExpandedAabb
55 Вызывает InsertLeaf(NodeIndex, true)
```

<a id="sym-1418870"></a>

## Chaos::SpatialPartition::FDynamicAabbTree::Remove

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Library/DynamicAabbTree.cpp, строка 58 · function

```
void Chaos::SpatialPartition::FDynamicAabbTree::Remove(FSpatialHandle & InOutHandle)
```

AST · строки 58–64

```
60 Объявляет — const int32 NodeIndex = (int32)InOutHandle.GetValue();
61 Вызывает InOutHandle.SetValue(INDEX_NONE)
62 Вызывает RemoveLeaf(NodeIndex, Config.bRebalanceOnRemove)
63 Вызывает AabbTreeAlgorithm::DeallocateNode(Nodes, FreeListHeadIndex, NodeIndex)
```

<a id="sym-1418871"></a>

## Chaos::SpatialPartition::FDynamicAabbTree::CheckNeedsUpdate

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Library/DynamicAabbTree.cpp, строка 66 · function

```
bool Chaos::SpatialPartition::FDynamicAabbTree::CheckNeedsUpdate(const FAABB3 & Aabb,const FSpatialHandle & InHandle)
```

AST · строки 66–71

```
68 Объявляет — const int32 NodeIndex = (int32)InHandle.GetValue();
69 Объявляет — const FAabbTreeNode& Node = Nodes[NodeIndex];
70 Возвращает !Node.Aabb.Contains(Aabb)
```

<a id="sym-1418872"></a>

## Chaos::SpatialPartition::FDynamicAabbTree::Overlap

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Library/DynamicAabbTree.cpp, строка 73 · function

```
EVisitResult Chaos::SpatialPartition::FDynamicAabbTree::Overlap(FOverlapQueryRuntimeData & QueryData,FOverlapVisitor & Visitor) const
```

AST · строки 73–77

```
75 Объявляет — auto LeafCallback = [&QueryData, &Visitor](const int32 LeafIndex, const FAabbTreeNode& LeafNode) -> EVisitResult { return Visitor.Visit(LeafNode.UserData, QueryData); };
76 Возвращает AabbTreeAlgorithm::Query(Nodes, RootIndex, QueryData, LeafCallback)
```

<a id="sym-1418873"></a>

## Chaos::SpatialPartition::FDynamicAabbTree::Overlap::__anon586fbadf0102

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Library/DynamicAabbTree.cpp, строка 75 · function

```
EVisitResult Chaos::SpatialPartition::FDynamicAabbTree::Overlap::__anon586fbadf0102(const int32 LeafIndex, const FAabbTreeNode& LeafNode)
```

Лямбда AST · строки 75–75

```
75 Захват лямбды — [&QueryData, &Visitor]
75 Возвращает Visitor.Visit(LeafNode.UserData, QueryData)
```

<a id="sym-1418874"></a>

## Chaos::SpatialPartition::FDynamicAabbTree::Raycast

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Library/DynamicAabbTree.cpp, строка 79 · function

```
EVisitResult Chaos::SpatialPartition::FDynamicAabbTree::Raycast(FRaycastQueryRuntimeData & QueryData,FRaycastVisitor & Visitor) const
```

AST · строки 79–83

```
81 Объявляет — auto LeafCallback = [&QueryData, &Visitor](const int32 LeafIndex, const FAabbTreeNode& LeafNode) -> EVisitResult { return Visitor.Visit(LeafNode.UserData, QueryData); };
82 Возвращает AabbTreeAlgorithm::Query(Nodes, RootIndex, QueryData, LeafCallback)
```

<a id="sym-1418875"></a>

## Chaos::SpatialPartition::FDynamicAabbTree::Raycast::__anon586fbadf0202

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Library/DynamicAabbTree.cpp, строка 81 · function

```
EVisitResult Chaos::SpatialPartition::FDynamicAabbTree::Raycast::__anon586fbadf0202(const int32 LeafIndex, const FAabbTreeNode& LeafNode)
```

Лямбда AST · строки 81–81

```
81 Захват лямбды — [&QueryData, &Visitor]
81 Возвращает Visitor.Visit(LeafNode.UserData, QueryData)
```

<a id="sym-1418876"></a>

## Chaos::SpatialPartition::FDynamicAabbTree::Sweep

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Library/DynamicAabbTree.cpp, строка 85 · function

```
EVisitResult Chaos::SpatialPartition::FDynamicAabbTree::Sweep(FSweepQueryRuntimeData & QueryData,FSweepVisitor & Visitor) const
```

AST · строки 85–89

```
87 Объявляет — auto LeafCallback = [&QueryData, &Visitor](const int32 LeafIndex, const FAabbTreeNode& LeafNode) -> EVisitResult { return Visitor.Visit(LeafNode.UserData, QueryData); };
88 Возвращает AabbTreeAlgorithm::Query(Nodes, RootIndex, QueryData, LeafCallback)
```

<a id="sym-1418877"></a>

## Chaos::SpatialPartition::FDynamicAabbTree::Sweep::__anon586fbadf0302

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Library/DynamicAabbTree.cpp, строка 87 · function

```
EVisitResult Chaos::SpatialPartition::FDynamicAabbTree::Sweep::__anon586fbadf0302(const int32 LeafIndex, const FAabbTreeNode& LeafNode)
```

Лямбда AST · строки 87–87

```
87 Захват лямбды — [&QueryData, &Visitor]
87 Возвращает Visitor.Visit(LeafNode.UserData, QueryData)
```

<a id="sym-1418878"></a>

## Chaos::SpatialPartition::FDynamicAabbTree::SelfQuery

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Library/DynamicAabbTree.cpp, строка 91 · function

```
void Chaos::SpatialPartition::FDynamicAabbTree::SelfQuery(FSelfQueryVisitor & Visitor) const
```

AST · строки 91–100

```
93 Если (RootIndex == INDEX_NONE)
95   Завершает вызов без значения
99 Вызывает SelfQuery(Visitor, RootIndex)
```

<a id="sym-1418879"></a>

## Chaos::SpatialPartition::FDynamicAabbTree::Dump

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Library/DynamicAabbTree.cpp, строка 102 · function

```
void Chaos::SpatialPartition::FDynamicAabbTree::Dump(TArray<FAabbTreeNode> & OutData,int32 & OutRootIndex) const
```

AST · строки 102–106

```
104 Записывает в OutData значение Nodes
105 Записывает в OutRootIndex значение RootIndex
```

<a id="sym-1418880"></a>

## Chaos::SpatialPartition::FDynamicAabbTree::Expand

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Library/DynamicAabbTree.cpp, строка 108 · function

```
FAABB3 Chaos::SpatialPartition::FDynamicAabbTree::Expand(const FAABB3 & Aabb) const
```

AST · строки 108–113

```
110 Объявляет — FAABB3 ExpandedAabb = Aabb;
111 Вызывает ExpandedAabb.Thicken(Config.PaddingFactor)
112 Возвращает ExpandedAabb
```

<a id="sym-1418881"></a>

## Chaos::SpatialPartition::FDynamicAabbTree::InsertLeaf

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Library/DynamicAabbTree.cpp, строка 115 · function

```
void Chaos::SpatialPartition::FDynamicAabbTree::InsertLeaf(int32 LeafIndex,bool bDoRotation)
```

AST · строки 115–170

```
118 Если (RootIndex == INDEX_NONE)
120   Записывает в RootIndex значение LeafIndex
121   Завершает вызов без значения
124 Объявляет — const int32 InternalNodeIndex = AabbTreeAlgorithm::AllocateNode(Nodes, FreeListHeadIndex);
125 Объявляет — FAabbTreeNode& InternalNode = Nodes[InternalNodeIndex];
126 Объявляет — FAabbTreeNode& LeafNode = Nodes[LeafIndex];
127 Объявляет — const FAABB3& LeafAabb = LeafNode.Aabb;
129 Объявляет — int32 SiblingIndex = INDEX_NONE;
130 Если (Config.SearchAlgorithm == FConfig::ESearchAlgorithm::BranchAndBound)
132   Записывает в SiblingIndex значение AabbTreeAlgorithm::FindBestSiblingBranchAndBound(Nodes, RootIndex, LeafAabb, PriorityQueue)
134 Иначе
136   Записывает в SiblingIndex значение AabbTreeAlgorithm::FindBestSiblingAdvancedGreedySAH(Nodes, RootIndex, LeafAabb)
138 Объявляет — FAabbTreeNode& SiblingNode = Nodes[SiblingIndex];
139 Объявляет — const int32 OldParentIndex = SiblingNode.Parent;
142 Записывает в InternalNode.Parent значение OldParentIndex
143 Записывает в InternalNode.Left значение SiblingIndex
144 Записывает в InternalNode.Right значение LeafIndex
145 Записывает в LeafNode.Parent значение InternalNodeIndex
146 Записывает в SiblingNode.Parent значение InternalNodeIndex
149 Записывает в InternalNode.Aabb значение AabbTreeAlgorithm::Union(SiblingNode.Aabb, LeafAabb)
156 Объявляет — const int32 GrandParentIndex = InternalNode.Parent;
157 Если (GrandParentIndex != INDEX_NONE)
159   Объявляет — FAabbTreeNode& GrandParent = Nodes[GrandParentIndex];
160   Объявляет — int32& OldSiblingRef = AabbTreeAlgorithm::GetIndexRef(GrandParent, SiblingIndex);
161   Записывает в OldSiblingRef значение InternalNodeIndex
163 Иначе
165   Записывает в RootIndex значение InternalNodeIndex
169 Вызывает AabbTreeAlgorithm::RecomputeAncestorAabbsAndRotate(Nodes, InternalNodeIndex, bDoRotation)
```

<a id="sym-1418882"></a>

## Chaos::SpatialPartition::FDynamicAabbTree::RemoveLeaf

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Library/DynamicAabbTree.cpp, строка 172 · function

```
void Chaos::SpatialPartition::FDynamicAabbTree::RemoveLeaf(int32 LeafIndex,bool bDoRotation)
```

AST · строки 172–209

```
175 Если (LeafIndex == RootIndex)
177   Записывает в RootIndex значение INDEX_NONE
178   Завершает вызов без значения
181 Объявляет — const FAabbTreeNode& LeafNode = Nodes[LeafIndex];
182 Объявляет — const int32 ParentIndex = LeafNode.Parent;
183 Объявляет — FAabbTreeNode& Parent = Nodes[ParentIndex];
184 Объявляет — const int32 SiblingIndex = AabbTreeAlgorithm::GetSiblingRef(Parent, LeafIndex);
185 Объявляет — FAabbTreeNode& Sibling = Nodes[SiblingIndex];
186 Объявляет — const int32 GrandParentIndex = Parent.Parent;
193 Если (GrandParentIndex != INDEX_NONE)
195   Объявляет — FAabbTreeNode& GrandParent = Nodes[GrandParentIndex];
196   Объявляет — int32& OldParentIndex = AabbTreeAlgorithm::GetIndexRef(GrandParent, ParentIndex);
197   Записывает в OldParentIndex значение SiblingIndex
198   Записывает в Sibling.Parent значение GrandParentIndex
200   Вызывает AabbTreeAlgorithm::RecomputeAncestorAabbsAndRotate(Nodes, GrandParentIndex, bDoRotation)
202 Иначе
204   Записывает в RootIndex значение SiblingIndex
205   Записывает в Sibling.Parent значение INDEX_NONE
208 Вызывает AabbTreeAlgorithm::DeallocateNode(Nodes, FreeListHeadIndex, ParentIndex)
```

<a id="sym-1418883"></a>

## Chaos::SpatialPartition::FDynamicAabbTree::SelfQuery

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Library/DynamicAabbTree.cpp, строка 211 · function

```
void Chaos::SpatialPartition::FDynamicAabbTree::SelfQuery(FSelfQueryVisitor & Visitor,const int32 NodeIndex) const
```

AST · строки 211–225

```
216 Объявляет — const FAabbTreeNode& Node = Nodes[NodeIndex];
217 Если (AabbTreeAlgorithm::IsLeaf(Node))
219   Завершает вызов без значения
222 Вызывает SelfQuery(Visitor, Node.Left)
223 Вызывает SelfQuery(Visitor, Node.Right)
224 Вызывает SelfQuery(Visitor, Node.Left, Node.Right)
```

<a id="sym-1418884"></a>

## Chaos::SpatialPartition::FDynamicAabbTree::SelfQuery

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Library/DynamicAabbTree.cpp, строка 227 · function

```
void Chaos::SpatialPartition::FDynamicAabbTree::SelfQuery(FSelfQueryVisitor & Visitor,const int32 Node0Index,const int32 Node1Index) const
```

AST · строки 227–272

```
229 Объявляет — const FAabbTreeNode& Node0 = Nodes[Node0Index];
230 Объявляет — const FAabbTreeNode& Node1 = Nodes[Node1Index];
232 Если (!Node0.Aabb.Intersects(Node1.Aabb))
234   Завершает вызов без значения
237 Объявляет — const bool bIsNode0Leaf = AabbTreeAlgorithm::IsLeaf(Node0);
238 Объявляет — const bool bIsNode1Leaf = AabbTreeAlgorithm::IsLeaf(Node1);
239 Если (bIsNode0Leaf && bIsNode1Leaf)
241   Вызывает Visitor.Visit(Node0.UserData, Node1.UserData)
242   Завершает вызов без значения
244 Иначе
244   Если (bIsNode0Leaf)
246     Вызывает SelfQuery(Visitor, Node0Index, Node1.Left)
247     Вызывает SelfQuery(Visitor, Node0Index, Node1.Right)
249   Иначе
249     Если (bIsNode1Leaf)
251       Вызывает SelfQuery(Visitor, Node0.Left, Node1Index)
252       Вызывает SelfQuery(Visitor, Node0.Right, Node1Index)
254     Иначе
259       Объявляет — const FReal Area0 = Node0.Aabb.GetArea();
260       Объявляет — const FReal Area1 = Node1.Aabb.GetArea();
261       Если (Area0 > Area1)
263         Вызывает SelfQuery(Visitor, Node0.Left, Node1Index)
264         Вызывает SelfQuery(Visitor, Node0.Right, Node1Index)
266       Иначе
268         Вызывает SelfQuery(Visitor, Node0Index, Node1.Left)
269         Вызывает SelfQuery(Visitor, Node0Index, Node1.Right)
```

<a id="sym-1418885"></a>

## Chaos::SpatialPartition::FNSquaredAabb::Insert

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Library/NSquaredAabb.cpp, строка 7 · function

```
void Chaos::SpatialPartition::FNSquaredAabb::Insert(const FUserDataType & UserData,const FAABB3 & Aabb,FSpatialHandle & OutHandle)
```

AST · строки 7–15

```
9 Объявляет — const int32 Index = AllocateEntry();
10 Вызывает OutHandle.SetValue(Index)
12 Объявляет — FEntry& Entry = Entries[Index];
13 Записывает в Entry.Aabb значение Aabb
14 Записывает в Entry.UserData значение UserData
```

<a id="sym-1418886"></a>

## Chaos::SpatialPartition::FNSquaredAabb::Update

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Library/NSquaredAabb.cpp, строка 17 · function

```
void Chaos::SpatialPartition::FNSquaredAabb::Update(const FUserDataType & UserData,const FAABB3 & Aabb,FSpatialHandle & InOutHandle)
```

AST · строки 17–26

```
19 Объявляет — const int32 Index = (int32)InOutHandle.GetValue();
20 Вызывает check(0 <= Index && Index < Entries.Num())
22 Объявляет — FEntry& Entry = Entries[Index];
23 Вызывает check(Entry.bIsUsed)
24 Записывает в Entry.Aabb значение Aabb
25 Записывает в Entry.UserData значение UserData
```

<a id="sym-1418887"></a>

## Chaos::SpatialPartition::FNSquaredAabb::Remove

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Library/NSquaredAabb.cpp, строка 28 · function

```
void Chaos::SpatialPartition::FNSquaredAabb::Remove(FSpatialHandle & InOutHandle)
```

AST · строки 28–35

```
30 Объявляет — const int32 Index = (int32)InOutHandle.GetValue();
31 Вызывает check(0 <= Index && Index < Entries.Num())
33 Объявляет — FEntry& Entry = Entries[Index];
34 Вызывает DeallocateEntry(Index)
```

<a id="sym-1418888"></a>

## Chaos::SpatialPartition::FNSquaredAabb::Overlap

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Library/NSquaredAabb.cpp, строка 37 · function

```
EVisitResult Chaos::SpatialPartition::FNSquaredAabb::Overlap(FOverlapQueryRuntimeData & QueryData,FOverlapVisitor & Visitor) const
```

Возвращает результат QueryImpl с аргументами QueryData, Visitor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает QueryImpl(QueryData, Visitor)
```

<a id="sym-1418889"></a>

## Chaos::SpatialPartition::FNSquaredAabb::Raycast

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Library/NSquaredAabb.cpp, строка 42 · function

```
EVisitResult Chaos::SpatialPartition::FNSquaredAabb::Raycast(FRaycastQueryRuntimeData & QueryData,FRaycastVisitor & Visitor) const
```

Возвращает результат QueryImpl с аргументами QueryData, Visitor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает QueryImpl(QueryData, Visitor)
```

<a id="sym-1418890"></a>

## Chaos::SpatialPartition::FNSquaredAabb::Sweep

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Library/NSquaredAabb.cpp, строка 47 · function

```
EVisitResult Chaos::SpatialPartition::FNSquaredAabb::Sweep(FSweepQueryRuntimeData & QueryData,FSweepVisitor & Visitor) const
```

Возвращает результат QueryImpl с аргументами QueryData, Visitor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает QueryImpl(QueryData, Visitor)
```

<a id="sym-1418891"></a>

## Chaos::SpatialPartition::FNSquaredAabb::SelfQuery

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Library/NSquaredAabb.cpp, строка 52 · function

```
void Chaos::SpatialPartition::FNSquaredAabb::SelfQuery(FSelfQueryVisitor & Visitor) const
```

AST · строки 52–83

```
55 Операция — using FIterator = TArray<FEntry>::RangedForConstIteratorType;
56 Объявляет — const FIterator End = Entries.end();
57 Цикл — for (FIterator It0 = Entries.begin(); It0 != End; ++It0)
59   Объявляет — const FEntry& Entry0 = *It0;
60   Если (!Entry0.bIsUsed)
62     Переходит к следующей итерации — continue;
65   Объявляет — FIterator It1 = It0;
66   Операция — ++It1
67   Цикл — for (; It1 != End; ++It1)
69     Объявляет — const FEntry& Entry1 = *It1;
70     Если (!Entry1.bIsUsed)
72       Переходит к следующей итерации — continue;
75     Если (!Entry0.Aabb.Intersects(Entry1.Aabb))
77       Переходит к следующей итерации — continue;
80     Вызывает Visitor.Visit(Entry0.UserData, Entry1.UserData)
```

<a id="sym-1418892"></a>

## Chaos::SpatialPartition::FNSquaredAabb::QueryImpl

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Library/NSquaredAabb.cpp, строка 86 · function

```
EVisitResult Chaos::SpatialPartition::FNSquaredAabb::QueryImpl(QueryDataType & QueryData,VisitorType & Visitor) const
```

AST · строки 86–103

```
88 Перебор — for (const FEntry& Entry : Entries)
90   Если (Entry.bIsUsed)
92     Если (ShouldVisitEntry(Entry, QueryData))
94       Объявляет — const EVisitResult VisitResult = Visitor.Visit(Entry.UserData, QueryData);
95       Если (VisitResult == EVisitResult::Stop)
97         Возвращает EVisitResult::Stop
102 Возвращает EVisitResult::Continue
```

<a id="sym-1418893"></a>

## Chaos::SpatialPartition::FNSquaredAabb::ShouldVisitEntry

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Library/NSquaredAabb.cpp, строка 105 · function

```
bool Chaos::SpatialPartition::FNSquaredAabb::ShouldVisitEntry(const FEntry & Entry,const FOverlapQueryRuntimeData & QueryData) const
```

Возвращает результат QueryData.Test с аргументами Entry.Aabb. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–108

```
107 Возвращает QueryData.Test(Entry.Aabb)
```

<a id="sym-1418894"></a>

## Chaos::SpatialPartition::FNSquaredAabb::ShouldVisitEntry

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Library/NSquaredAabb.cpp, строка 110 · function

```
bool Chaos::SpatialPartition::FNSquaredAabb::ShouldVisitEntry(const FEntry & Entry,const FRaycastQueryRuntimeData & QueryData) const
```

Возвращает результат QueryData.Test с аргументами Entry.Aabb. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–113

```
112 Возвращает QueryData.Test(Entry.Aabb)
```

<a id="sym-1418895"></a>

## Chaos::SpatialPartition::FNSquaredAabb::ShouldVisitEntry

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Library/NSquaredAabb.cpp, строка 115 · function

```
bool Chaos::SpatialPartition::FNSquaredAabb::ShouldVisitEntry(const FEntry & Entry,const FSweepQueryRuntimeData & QueryData) const
```

Возвращает результат QueryData.Test с аргументами Entry.Aabb. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–118

```
117 Возвращает QueryData.Test(Entry.Aabb)
```

<a id="sym-1418896"></a>

## Chaos::SpatialPartition::FNSquaredAabb::AllocateEntry

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Library/NSquaredAabb.cpp, строка 120 · function

```
int32 Chaos::SpatialPartition::FNSquaredAabb::AllocateEntry()
```

AST · строки 120–134

```
122 Объявляет — int32 Index;
123 Если (!FreeIndices.IsEmpty())
125   Записывает в Index значение FreeIndices.Pop(EAllowShrinking::No)
127 Иначе
129   Записывает в Index значение Entries.Emplace()
131 Вызывает check(!Entries[Index].bIsUsed)
132 Записывает в Entries[Index].bIsUsed значение true
133 Возвращает Index
```

<a id="sym-1418897"></a>

## Chaos::SpatialPartition::FNSquaredAabb::DeallocateEntry

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Library/NSquaredAabb.cpp, строка 136 · function

```
void Chaos::SpatialPartition::FNSquaredAabb::DeallocateEntry(int32 Index)
```

AST · строки 136–141

```
138 Вызывает check(Entries[Index].bIsUsed)
139 Записывает в Entries[Index].bIsUsed значение false
140 Вызывает FreeIndices.Add(Index)
```

<a id="sym-1418898"></a>

## Chaos::SpatialPartition::FStaticAabbTree::FRebuildContext::FRebuildContext

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Library/StaticAabbTree.cpp, строка 13 · function

```
Chaos::SpatialPartition::FStaticAabbTree::FRebuildContext::FRebuildContext()
```

Границы Ctags · строки 13–15

```
14 Пустое тело функции.
```

<a id="sym-1418899"></a>

## Chaos::SpatialPartition::FStaticAabbTree::FRebuildContext::FRebuildContext

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Library/StaticAabbTree.cpp, строка 17 · function

```
Chaos::SpatialPartition::FStaticAabbTree::FRebuildContext::FRebuildContext(const FStaticAabbTree * OwningTree,AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer && TimeSlicer)
```

Границы Ctags · строки 17–22

```
21 Пустое тело функции.
```

<a id="sym-1418900"></a>

## Chaos::SpatialPartition::FStaticAabbTree::FRebuildContext::Run

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Library/StaticAabbTree.cpp, строка 24 · function

```
FStaticAabbTree::ERebuildStatus Chaos::SpatialPartition::FStaticAabbTree::FRebuildContext::Run()
```

Границы Ctags · строки 24–40

```
26 Объявляет — const double StartTimeSeconds = FPlatformTime::Seconds();
28 Объявляет — ERebuildStatus Result = TimeSlicer.Run() ? ERebuildStatus::Continue : ERebuildStatus::Finished;
29 Цикл с условием — while (Result != ERebuildStatus::Finished)
31   Объявляет — const double CurrentTime = FPlatformTime::Seconds();
32   Объявляет — const double ElapsedTime = CurrentTime - StartTimeSeconds;
33   Если (ElapsedTime > TargetTimeSeconds)
35     Выходит из ближайшего цикла или switch — break;
37   Записывает в Result значение TimeSlicer.Run() ? ERebuildStatus::Continue : ERebuildStatus::Finished
39 Возвращает Result
```

<a id="sym-1418901"></a>

## Chaos::SpatialPartition::FStaticAabbTree::FStaticAabbTree

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Library/StaticAabbTree.cpp, строка 42 · function

```
Chaos::SpatialPartition::FStaticAabbTree::FStaticAabbTree()
```

AST · строки 42–44

```
43 Пустое тело функции.
```

<a id="sym-1418902"></a>

## Chaos::SpatialPartition::FStaticAabbTree::FStaticAabbTree

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Library/StaticAabbTree.cpp, строка 46 · function

```
Chaos::SpatialPartition::FStaticAabbTree::FStaticAabbTree(const FConfig & Config)
```

AST · строки 46–49

```
47 Инициализирует — : Config(Config)
48 Пустое тело функции.
```

<a id="sym-1418903"></a>

## Chaos::SpatialPartition::FStaticAabbTree::InsertDeferred

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Library/StaticAabbTree.cpp, строка 51 · function

```
void Chaos::SpatialPartition::FStaticAabbTree::InsertDeferred(const FUserDataType & UserData,const FAABB3 & Aabb,FSpatialHandle & OutHandle)
```

AST · строки 51–56

```
53 Объявляет — const int32 EntryIndex = AllocateEntry();
54 Вызывает UpdateEntry(EntryIndex, UserData, Aabb)
55 Вызывает OutHandle.SetValue(EntryIndex)
```

<a id="sym-1418904"></a>

## Chaos::SpatialPartition::FStaticAabbTree::UpdateIfWithinLeaf

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Library/StaticAabbTree.cpp, строка 58 · function

```
bool Chaos::SpatialPartition::FStaticAabbTree::UpdateIfWithinLeaf(const FUserDataType & UserData,const FAABB3 & Aabb,FSpatialHandle & InOutHandle)
```

AST · строки 58–79

```
60 Объявляет — const int32 EntryIndex = (int32)InOutHandle.GetValue();
61 Если (!ensure(EntryIndex != INDEX_NONE))
63   Возвращает false
66 Объявляет — FEntry& Entry = Entries[EntryIndex];
68 Если (Leaves.IsValidIndex(Entry.LeafIndex))
70   Объявляет — const FAabbTreeLeaf& Leaf = Leaves[Entry.LeafIndex];
71   Если (Leaf.Aabb.Contains(Aabb))
73     Записывает в Entry.Aabb значение Aabb
74     Записывает в Entry.UserData значение UserData
75     Возвращает true
78 Возвращает false
```

<a id="sym-1418905"></a>

## Chaos::SpatialPartition::FStaticAabbTree::UpdateDeferred

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Library/StaticAabbTree.cpp, строка 81 · function

```
void Chaos::SpatialPartition::FStaticAabbTree::UpdateDeferred(const FUserDataType & UserData,const FAABB3 & Aabb,FSpatialHandle & InOutHandle)
```

AST · строки 81–88

```
83 Объявляет — const int32 EntryIndex = (int32)InOutHandle.GetValue();
84 Если (ensure(EntryIndex != INDEX_NONE))
86   Вызывает UpdateEntry(EntryIndex, UserData, Aabb)
```

<a id="sym-1418906"></a>

## Chaos::SpatialPartition::FStaticAabbTree::RemoveMinimal

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Library/StaticAabbTree.cpp, строка 90 · function

```
void Chaos::SpatialPartition::FStaticAabbTree::RemoveMinimal(FSpatialHandle & InOutHandle)
```

AST · строки 90–102

```
92 Объявляет — const int32 EntryIndex = (int32)InOutHandle.GetValue();
93 Вызывает InOutHandle.SetValue(INDEX_NONE)
94 Если (!ensure(EntryIndex != INDEX_NONE))
96   Завершает вызов без значения
100 Вызывает RemoveEntryFromLeaf(EntryIndex)
101 Вызывает FreeEntry(EntryIndex)
```

<a id="sym-1418907"></a>

## Chaos::SpatialPartition::FStaticAabbTree::BeginRebuild

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Library/StaticAabbTree.cpp, строка 104 · function

```
void Chaos::SpatialPartition::FStaticAabbTree::BeginRebuild(FRebuildContext & Context) const
```

AST · строки 104–118

```
106 Объявляет — TArray<FAabbTreeLeafElement> Elements;
107 Вызывает GatherUsedElements(Elements)
109 Объявляет — AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::FConfig TimeSlicerConfig { .PartitioningMethod = Config.PartitioningMethod, .BatchSize = Config.BatchSize, .MaxElementsPerLeaf = Config.MaxElementsPerLeaf, .MaxTreeDepth = Config.MaxTreeDepth, .SurfaceAreaHeuristicBinCount = Config.SurfaceAreaHeuristicBinCount, };
117 Записывает в Context значение FRebuildContext(this, AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer(TimeSlicerConfig, MoveTemp(Elements)))
```

<a id="sym-1418908"></a>

## Chaos::SpatialPartition::FStaticAabbTree::CommitRebuild

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Library/StaticAabbTree.cpp, строка 120 · function

```
void Chaos::SpatialPartition::FStaticAabbTree::CommitRebuild(FRebuildContext & Context)
```

AST · строки 120–137

```
122 Если (!ensureMsgf(Context.OwningTree == this, TEXT("StaticAabbTree can only commit a rebuild context from the same tree.")))
124   Завершает вызов без значения
126 Если (!ensureMsgf(Context.TimeSlicer.IsFinished(), TEXT("StaticAabbTree can only commit a completed rebuild context.")))
128   Завершает вызов без значения
131 Записывает в RootIndex значение Context.TimeSlicer.GetRootIndex()
132 Записывает в Nodes значение MoveTemp(Context.TimeSlicer.GetNodes())
133 Записывает в Leaves значение MoveTemp(Context.TimeSlicer.GetLeaves())
136 Вызывает RecomputeElementLeafIndices()
```

<a id="sym-1418909"></a>

## Chaos::SpatialPartition::FStaticAabbTree::Overlap

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Library/StaticAabbTree.cpp, строка 139 · function

```
EVisitResult Chaos::SpatialPartition::FStaticAabbTree::Overlap(FOverlapQueryRuntimeData & QueryData,FOverlapVisitor & Visitor) const
```

AST · строки 139–147

```
141 Объявляет — auto LeafCallback = [this, &QueryData, &Visitor](const int32 NodeIndex, const FAabbTreeNode& Node) -> EVisitResult { return CastLeafCallback(Node, QueryData, Visitor); };
146 Возвращает AabbTreeAlgorithm::Query(Nodes, RootIndex, QueryData, LeafCallback)
```

<a id="sym-1418910"></a>

## Chaos::SpatialPartition::FStaticAabbTree::Overlap::__anonab1c4ea20102

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Library/StaticAabbTree.cpp, строка 142 · function

```
EVisitResult Chaos::SpatialPartition::FStaticAabbTree::Overlap::__anonab1c4ea20102(const int32 NodeIndex, const FAabbTreeNode& Node)
```

Лямбда AST · строки 142–144

```
141 Захват лямбды — [this, &QueryData, &Visitor]
143 Возвращает CastLeafCallback(Node, QueryData, Visitor)
```

<a id="sym-1418911"></a>

## Chaos::SpatialPartition::FStaticAabbTree::Raycast

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Library/StaticAabbTree.cpp, строка 149 · function

```
EVisitResult Chaos::SpatialPartition::FStaticAabbTree::Raycast(FRaycastQueryRuntimeData & QueryData,FRaycastVisitor & Visitor) const
```

AST · строки 149–156

```
151 Объявляет — auto LeafCallback = [this, &QueryData, &Visitor](const int32 NodeIndex, const FAabbTreeNode& Node) -> EVisitResult { return CastLeafCallback(Node, QueryData, Visitor); };
155 Возвращает AabbTreeAlgorithm::Query(Nodes, RootIndex, QueryData, LeafCallback)
```

<a id="sym-1418912"></a>

## Chaos::SpatialPartition::FStaticAabbTree::Raycast::__anonab1c4ea20202

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Library/StaticAabbTree.cpp, строка 152 · function

```
EVisitResult Chaos::SpatialPartition::FStaticAabbTree::Raycast::__anonab1c4ea20202(const int32 NodeIndex, const FAabbTreeNode& Node)
```

Лямбда AST · строки 152–154

```
151 Захват лямбды — [this, &QueryData, &Visitor]
153 Возвращает CastLeafCallback(Node, QueryData, Visitor)
```

<a id="sym-1418913"></a>

## Chaos::SpatialPartition::FStaticAabbTree::Sweep

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Library/StaticAabbTree.cpp, строка 158 · function

```
EVisitResult Chaos::SpatialPartition::FStaticAabbTree::Sweep(FSweepQueryRuntimeData & QueryData,FSweepVisitor & Visitor) const
```

AST · строки 158–165

```
160 Объявляет — auto LeafCallback = [this, &QueryData, &Visitor](const int32 NodeIndex, const FAabbTreeNode& Node) -> EVisitResult { return CastLeafCallback(Node, QueryData, Visitor); };
164 Возвращает AabbTreeAlgorithm::Query(Nodes, RootIndex, QueryData, LeafCallback)
```

<a id="sym-1418914"></a>

## Chaos::SpatialPartition::FStaticAabbTree::Sweep::__anonab1c4ea20302

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Library/StaticAabbTree.cpp, строка 161 · function

```
EVisitResult Chaos::SpatialPartition::FStaticAabbTree::Sweep::__anonab1c4ea20302(const int32 NodeIndex, const FAabbTreeNode& Node)
```

Лямбда AST · строки 161–163

```
160 Захват лямбды — [this, &QueryData, &Visitor]
162 Возвращает CastLeafCallback(Node, QueryData, Visitor)
```

<a id="sym-1418915"></a>

## Chaos::SpatialPartition::FStaticAabbTree::ComputeStats

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Library/StaticAabbTree.cpp, строка 167 · function

```
FStaticAabbTree::FStats Chaos::SpatialPartition::FStaticAabbTree::ComputeStats() const
```

AST · строки 167–174

```
169 Если (RootIndex == INDEX_NONE)
171   Возвращает FStats()
173 Возвращает ComputeStats(RootIndex)
```

<a id="sym-1418916"></a>

## Chaos::SpatialPartition::FStaticAabbTree::Dump

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Library/StaticAabbTree.cpp, строка 176 · function

```
void Chaos::SpatialPartition::FStaticAabbTree::Dump(TArray<FAabbTreeNode> & OutNodes,int32 & OutRootNodeIndex,TArray<FAabbTreeLeaf> & OutLeaves) const
```

AST · строки 176–190

```
178 Записывает в OutNodes значение Nodes
179 Записывает в OutRootNodeIndex значение RootIndex
180 Записывает в OutLeaves значение Leaves
182 Перебор — for (FAabbTreeLeaf& Leaf : OutLeaves)
184   Перебор — for (FAabbTreeLeafElement& Element : Leaf.Elements)
186     Объявляет — const FEntry& Entry = Entries[Element.Index];
187     Записывает в Element.Index значение Entry.UserData
```

<a id="sym-1418917"></a>

## Chaos::SpatialPartition::FStaticAabbTree::AllocateEntry

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Library/StaticAabbTree.cpp, строка 192 · function

```
int32 Chaos::SpatialPartition::FStaticAabbTree::AllocateEntry()
```

AST · строки 192–209

```
194 Если (EntriesFreeListHead != INDEX_NONE)
196   Объявляет — const int32 Index = EntriesFreeListHead;
197   Записывает в EntriesFreeListHead значение Entries[Index].UserData
199   Записывает в Entries[Index] значение FEntry()
200   Записывает в UsedEntries[Index] значение true
201   Возвращает Index
203 Иначе
205   Объявляет — const int32 Index = Entries.Emplace();
206   Вызывает UsedEntries.Add(true)
207   Возвращает Index
```

<a id="sym-1418918"></a>

## Chaos::SpatialPartition::FStaticAabbTree::UpdateEntry

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Library/StaticAabbTree.cpp, строка 211 · function

```
void Chaos::SpatialPartition::FStaticAabbTree::UpdateEntry(const int32 EntryIndex,const FUserDataType & UserData,const FAABB3 & Aabb)
```

AST · строки 211–217

```
213 Вызывает check(Entries.IsValidIndex(EntryIndex))
214 Объявляет — FEntry& Entry = Entries[EntryIndex];
215 Записывает в Entry.Aabb значение Aabb
216 Записывает в Entry.UserData значение UserData
```

<a id="sym-1418919"></a>

## Chaos::SpatialPartition::FStaticAabbTree::FreeEntry

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Library/StaticAabbTree.cpp, строка 219 · function

```
void Chaos::SpatialPartition::FStaticAabbTree::FreeEntry(const int32 EntryIndex)
```

AST · строки 219–225

```
221 Записывает в Entries[EntryIndex].UserData значение EntriesFreeListHead
222 Записывает в Entries[EntryIndex].Aabb значение FAABB3::EmptyAABB()
223 Записывает в EntriesFreeListHead значение EntryIndex
224 Записывает в UsedEntries[EntryIndex] значение false
```

<a id="sym-1418920"></a>

## Chaos::SpatialPartition::FStaticAabbTree::AllocateNode

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Library/StaticAabbTree.cpp, строка 227 · function

```
int32 Chaos::SpatialPartition::FStaticAabbTree::AllocateNode()
```

Возвращает результат AabbTreeAlgorithm::AllocateNode с аргументами Nodes, NodesFreeListHead. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 227–230

```
229 Возвращает AabbTreeAlgorithm::AllocateNode(Nodes, NodesFreeListHead)
```

<a id="sym-1418921"></a>

## Chaos::SpatialPartition::FStaticAabbTree::FreeNode

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Library/StaticAabbTree.cpp, строка 232 · function

```
void Chaos::SpatialPartition::FStaticAabbTree::FreeNode(const int32 NodeIndex)
```

Передаёт управление AabbTreeAlgorithm::DeallocateNode с аргументами Nodes, NodesFreeListHead, NodeIndex. Сам вызов записан как отдельная инструкция.

AST · строки 232–235

```
234 Вызывает AabbTreeAlgorithm::DeallocateNode(Nodes, NodesFreeListHead, NodeIndex)
```

<a id="sym-1418922"></a>

## Chaos::SpatialPartition::FStaticAabbTree::AllocateLeaf

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Library/StaticAabbTree.cpp, строка 237 · function

```
int32 Chaos::SpatialPartition::FStaticAabbTree::AllocateLeaf()
```

AST · строки 237–252

```
239 Если (LeavesFreeListHead != INDEX_NONE)
241   Объявляет — const int32 Index = LeavesFreeListHead;
242   Записывает в LeavesFreeListHead значение Leaves[Index].NodeIndex
244   Записывает в Leaves[Index] значение FAabbTreeLeaf()
245   Возвращает Index
247 Иначе
249   Объявляет — const int32 Index = Leaves.Emplace();
250   Возвращает Index
```

<a id="sym-1418923"></a>

## Chaos::SpatialPartition::FStaticAabbTree::FreeLeaf

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Library/StaticAabbTree.cpp, строка 254 · function

```
void Chaos::SpatialPartition::FStaticAabbTree::FreeLeaf(const int32 LeafIndex)
```

AST · строки 254–260

```
256 Вызывает Leaves[LeafIndex].Elements.Reset()
257 Записывает в Leaves[LeafIndex].NodeIndex значение LeavesFreeListHead
258 Записывает в Leaves[LeafIndex].Aabb значение FAABB3::EmptyAABB()
259 Записывает в LeavesFreeListHead значение LeafIndex
```

<a id="sym-1418924"></a>

## Chaos::SpatialPartition::FStaticAabbTree::ComputeStats

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Library/StaticAabbTree.cpp, строка 262 · function

```
FStaticAabbTree::FStats Chaos::SpatialPartition::FStaticAabbTree::ComputeStats(const int32 NodeIndex) const
```

AST · строки 262–291

```
264 Объявляет — FStats Stats;
266 Объявляет — const FAabbTreeNode& Node = Nodes[NodeIndex];
267 Если (AabbTreeAlgorithm::IsLeaf(Node))
269   Объявляет — const FAabbTreeLeaf& Leaf = Leaves[Node.UserData];
270   Записывает в Stats.MinElementsPerLeaf значение Stats.MaxElementsPerLeaf = Leaf.Elements.Num()
271   Записывает в Stats.MinHeight значение Stats.MaxHeight = 0
273   Записывает в Stats.TotalSurfaceArea значение Stats.NodeSurfaceArea = Node.Aabb.GetArea()
274   Перебор — for (const FAabbTreeLeafElement& Element : Leaf.Elements)
276     Обновляет Stats.TotalSurfaceArea операцией += с Element.Aabb.GetArea()
279 Иначе
281   Объявляет — const FStats LeftStats = ComputeStats(Node.Left);
282   Объявляет — const FStats RightStats = ComputeStats(Node.Right);
283   Записывает в Stats.MinHeight значение FMath::Min(LeftStats.MinHeight, RightStats.MinHeight) + 1
284   Записывает в Stats.MaxHeight значение FMath::Max(LeftStats.MaxHeight, RightStats.MaxHeight) + 1
285   Записывает в Stats.MinElementsPerLeaf значение FMath::Min(LeftStats.MinElementsPerLeaf, RightStats.MinElementsPerLeaf)
286   Записывает в Stats.MaxElementsPerLeaf значение FMath::Max(LeftStats.MaxElementsPerLeaf, RightStats.MaxElementsPerLeaf)
287   Обновляет Stats.NodeSurfaceArea операцией += с LeftStats.NodeSurfaceArea + RightStats.NodeSurfaceArea
288   Обновляет Stats.TotalSurfaceArea операцией += с LeftStats.TotalSurfaceArea + RightStats.TotalSurfaceArea
290 Возвращает Stats
```

<a id="sym-1418925"></a>

## Chaos::SpatialPartition::FStaticAabbTree::GatherUsedElements

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Library/StaticAabbTree.cpp, строка 293 · function

```
void Chaos::SpatialPartition::FStaticAabbTree::GatherUsedElements(TArray<FAabbTreeLeafElement> & Elements) const
```

AST · строки 293–305

```
295 Объявляет — const int32 EntryCount = Entries.Num();
296 Вызывает Elements.Reset()
297 Вызывает Elements.Reserve(EntryCount)
298 Цикл — for (int32 I = 0; I < EntryCount; ++I)
300   Если (UsedEntries[I])
302     Вызывает Elements.Emplace(FAabbTreeLeafElement{ .Aabb = Entries[I].Aabb, .Index = I })
```

<a id="sym-1418926"></a>

## Chaos::SpatialPartition::FStaticAabbTree::RecomputeElementLeafIndices

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Library/StaticAabbTree.cpp, строка 307 · function

```
void Chaos::SpatialPartition::FStaticAabbTree::RecomputeElementLeafIndices()
```

AST · строки 307–332

```
310 Перебор — for (FEntry& Entry : Entries)
312   Записывает в Entry.LeafIndex значение INDEX_NONE
317 Цикл — for (int32 LeafIndex = 0; LeafIndex < Leaves.Num(); ++LeafIndex)
319   Объявляет — FAabbTreeLeaf& LeafNode = Leaves[LeafIndex];
320   Объявляет — bool bContainsRemovedEntries = false;
321   Перебор — for (const FAabbTreeLeafElement& Element : LeafNode.Elements)
323     Записывает в Entries[Element.Index].LeafIndex значение LeafIndex
324     Обновляет bContainsRemovedEntries операцией |= с !UsedEntries[Element.Index]
327   Если (bContainsRemovedEntries)
329     Вызывает LeafNode.Elements.RemoveAllSwap([this](const FAabbTreeLeafElement& Element) { return UsedEntries[Element.Index] == false; })
```

<a id="sym-1418927"></a>

## Chaos::SpatialPartition::FStaticAabbTree::RecomputeElementLeafIndices::__anonab1c4ea20402

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Library/StaticAabbTree.cpp, строка 329 · function

```
Chaos::SpatialPartition::FStaticAabbTree::RecomputeElementLeafIndices::__anonab1c4ea20402(const FAabbTreeLeafElement& Element)
```

Лямбда AST · строки 329–329

```
329 Захват лямбды — [this]
329 Возвращает UsedEntries[Element.Index] == false
```

<a id="sym-1418928"></a>

## Chaos::SpatialPartition::FStaticAabbTree::RemoveEntryFromLeaf

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Library/StaticAabbTree.cpp, строка 334 · function

```
void Chaos::SpatialPartition::FStaticAabbTree::RemoveEntryFromLeaf(const int32 EntryIndex)
```

AST · строки 334–344

```
336 Объявляет — FEntry& Entry = Entries[EntryIndex];
338 Если (Entry.LeafIndex != INDEX_NONE)
340   Объявляет — FAabbTreeLeaf& LeafNode = Leaves[Entry.LeafIndex];
341   Вызывает LeafNode.Elements.RemoveAllSwap([EntryIndex](const FAabbTreeLeafElement& Element) {return Element.Index == EntryIndex; })
342   Записывает в Entry.LeafIndex значение INDEX_NONE
```

<a id="sym-1418929"></a>

## Chaos::SpatialPartition::FStaticAabbTree::RemoveEntryFromLeaf::__anonab1c4ea20502

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Library/StaticAabbTree.cpp, строка 341 · function

```
Chaos::SpatialPartition::FStaticAabbTree::RemoveEntryFromLeaf::__anonab1c4ea20502(const FAabbTreeLeafElement& Element)
```

Лямбда AST · строки 341–341

```
341 Захват лямбды — [EntryIndex]
341 Возвращает Element.Index == EntryIndex
```

<a id="sym-1418930"></a>

## Chaos::SpatialPartition::FStaticAabbTree::CastLeafCallback

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Library/StaticAabbTree.cpp, строка 347 · function

```
EVisitResult Chaos::SpatialPartition::FStaticAabbTree::CastLeafCallback(const FAabbTreeNode & Node,QueryDataType & QueryData,VisitorType & Visitor) const
```

AST · строки 347–364

```
349 Объявляет — const int32 LeafIndex = Node.UserData;
350 Объявляет — const FAabbTreeLeaf& Leaf = Leaves[LeafIndex];
351 Перебор — for (const FAabbTreeLeafElement& Element : Leaf.Elements)
353   Если (QueryData.Test(Element.Aabb))
355     Объявляет — const FEntry& Entry = Entries[Element.Index];
356     Объявляет — const EVisitResult VisitResult = Visitor.Visit(Entry.UserData, QueryData);
357     Если (VisitResult == EVisitResult::Stop)
359       Возвращает EVisitResult::Stop
363 Возвращает EVisitResult::Continue
```

<a id="sym-1418931"></a>

## Chaos::SpatialPartition::SafeInverse

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/QueryData.cpp, строка 7 · function

```
FReal Chaos::SpatialPartition::SafeInverse(const FReal Value)
```

AST · строки 7–10

```
9 Возвращает (FMath::Abs(Value) < UE_SMALL_NUMBER) ? 0 : (1 / Value)
```

<a id="sym-1418932"></a>

## Chaos::SpatialPartition::IsParallel

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/QueryData.cpp, строка 12 · function

```
bool Chaos::SpatialPartition::IsParallel(const FReal Value)
```

AST · строки 12–15

```
14 Возвращает FMath::Abs(Value) < UE_SMALL_NUMBER
```

<a id="sym-1418933"></a>

## Chaos::SpatialPartition::FQueryRuntimeData::FQueryRuntimeData

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/QueryData.cpp, строка 17 · function

```
Chaos::SpatialPartition::FQueryRuntimeData::FQueryRuntimeData(const FVec3 & Dir,const FReal Length)
```

AST · строки 17–22

```
18 Инициализирует — : InvDir(SafeInverse(Dir[0]), SafeInverse(Dir[1]), SafeInverse(Dir[2])) , bParallel{ IsParallel(Dir[0]), IsParallel(Dir[1]), IsParallel(Dir[2]) }
21 Вызывает SetLength(Length)
```

<a id="sym-1418934"></a>

## Chaos::SpatialPartition::FQueryRuntimeData::SetLength

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/QueryData.cpp, строка 24 · function

```
void Chaos::SpatialPartition::FQueryRuntimeData::SetLength(const FReal Length)
```

AST · строки 24–35

```
26 Записывает в CurrentLength значение Length
27 Если (CurrentLength != 0.0f)
29   Записывает в InvCurrentLength значение 1 / CurrentLength
31 Иначе
33   Записывает в InvCurrentLength значение 0
```

<a id="sym-1418935"></a>

## Chaos::SpatialPartition::FOverlapQueryRuntimeData::FOverlapQueryRuntimeData

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/QueryData.cpp, строка 37 · function

```
Chaos::SpatialPartition::FOverlapQueryRuntimeData::FOverlapQueryRuntimeData(const FOverlapQueryData & InputData)
```

AST · строки 37–40

```
38 Инициализирует — : InputData(InputData)
39 Пустое тело функции.
```

<a id="sym-1418936"></a>

## Chaos::SpatialPartition::FOverlapQueryRuntimeData::FOverlapQueryRuntimeData

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/QueryData.cpp, строка 42 · function

```
Chaos::SpatialPartition::FOverlapQueryRuntimeData::FOverlapQueryRuntimeData(const FAABB3 & Aabb)
```

AST · строки 42–45

```
43 Инициализирует — : InputData(FOverlapQueryData{ .Aabb = Aabb })
44 Пустое тело функции.
```

<a id="sym-1418937"></a>

## Chaos::SpatialPartition::FOverlapQueryRuntimeData::GetInputData

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/QueryData.cpp, строка 47 · function

```
const FOverlapQueryData & Chaos::SpatialPartition::FOverlapQueryRuntimeData::GetInputData() const
```

Границы Ctags · строки 47–50

```
49 Возвращает InputData
```

<a id="sym-1418938"></a>

## Chaos::SpatialPartition::FOverlapQueryRuntimeData::Test

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/QueryData.cpp, строка 52 · function

```
bool Chaos::SpatialPartition::FOverlapQueryRuntimeData::Test(const FAABB3 & Aabb) const
```

Возвращает результат Aabb.Intersects с аргументами InputData.Aabb. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает Aabb.Intersects(InputData.Aabb)
```

<a id="sym-1418939"></a>

## Chaos::SpatialPartition::FRaycastQueryRuntimeData::FRaycastQueryRuntimeData

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/QueryData.cpp, строка 57 · function

```
Chaos::SpatialPartition::FRaycastQueryRuntimeData::FRaycastQueryRuntimeData(const FRaycastQueryData & InputData)
```

AST · строки 57–61

```
58 Инициализирует — : InputData(InputData) , RuntimeData(InputData.Direction, InputData.Length)
60 Пустое тело функции.
```

<a id="sym-1418940"></a>

## Chaos::SpatialPartition::FRaycastQueryRuntimeData::GetInputData

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/QueryData.cpp, строка 63 · function

```
const FRaycastQueryData & Chaos::SpatialPartition::FRaycastQueryRuntimeData::GetInputData() const
```

Границы Ctags · строки 63–66

```
65 Возвращает InputData
```

<a id="sym-1418941"></a>

## Chaos::SpatialPartition::FRaycastQueryRuntimeData::GetCurrentLength

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/QueryData.cpp, строка 68 · function

```
FReal Chaos::SpatialPartition::FRaycastQueryRuntimeData::GetCurrentLength() const
```

AST · строки 68–71

```
70 Возвращает RuntimeData.CurrentLength
```

<a id="sym-1418942"></a>

## Chaos::SpatialPartition::FRaycastQueryRuntimeData::SetCurrentLength

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/QueryData.cpp, строка 73 · function

```
void Chaos::SpatialPartition::FRaycastQueryRuntimeData::SetCurrentLength(const FReal InLength)
```

Передаёт управление RuntimeData.SetLength с аргументами InLength. Сам вызов записан как отдельная инструкция.

AST · строки 73–76

```
75 Вызывает RuntimeData.SetLength(InLength)
```

<a id="sym-1418943"></a>

## Chaos::SpatialPartition::FRaycastQueryRuntimeData::Test

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/QueryData.cpp, строка 78 · function

```
bool Chaos::SpatialPartition::FRaycastQueryRuntimeData::Test(const FAABB3 & Aabb) const
```

AST · строки 78–82

```
80 Объявляет — FReal Time;
81 Возвращает Test(Aabb, Time)
```

<a id="sym-1418944"></a>

## Chaos::SpatialPartition::FRaycastQueryRuntimeData::Test

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/QueryData.cpp, строка 84 · function

```
bool Chaos::SpatialPartition::FRaycastQueryRuntimeData::Test(const FAABB3 & Aabb,FReal & OutTime) const
```

AST · строки 84–88

```
86 Объявляет — FVec3 Position;
87 Возвращает Aabb.RaycastFast(InputData.Start, InputData.Direction, RuntimeData.InvDir, RuntimeData.bParallel, RuntimeData.CurrentLength, RuntimeData.InvCurrentLength, OutTime, Position)
```

<a id="sym-1418945"></a>

## Chaos::SpatialPartition::FSweepQueryRuntimeData::FSweepQueryRuntimeData

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/QueryData.cpp, строка 90 · function

```
Chaos::SpatialPartition::FSweepQueryRuntimeData::FSweepQueryRuntimeData(const FSweepQueryData & InputData)
```

AST · строки 90–94

```
91 Инициализирует — : InputData(InputData) , RuntimeData(InputData.Direction, InputData.Length)
93 Пустое тело функции.
```

<a id="sym-1418946"></a>

## Chaos::SpatialPartition::FSweepQueryRuntimeData::GetInputData

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/QueryData.cpp, строка 96 · function

```
const FSweepQueryData & Chaos::SpatialPartition::FSweepQueryRuntimeData::GetInputData() const
```

Границы Ctags · строки 96–99

```
98 Возвращает InputData
```

<a id="sym-1418947"></a>

## Chaos::SpatialPartition::FSweepQueryRuntimeData::GetCurrentLength

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/QueryData.cpp, строка 101 · function

```
FReal Chaos::SpatialPartition::FSweepQueryRuntimeData::GetCurrentLength() const
```

AST · строки 101–104

```
103 Возвращает RuntimeData.CurrentLength
```

<a id="sym-1418948"></a>

## Chaos::SpatialPartition::FSweepQueryRuntimeData::SetCurrentLength

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/QueryData.cpp, строка 106 · function

```
void Chaos::SpatialPartition::FSweepQueryRuntimeData::SetCurrentLength(const FReal InLength)
```

Передаёт управление RuntimeData.SetLength с аргументами InLength. Сам вызов записан как отдельная инструкция.

AST · строки 106–109

```
108 Вызывает RuntimeData.SetLength(InLength)
```

<a id="sym-1418949"></a>

## Chaos::SpatialPartition::FSweepQueryRuntimeData::Test

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/QueryData.cpp, строка 111 · function

```
bool Chaos::SpatialPartition::FSweepQueryRuntimeData::Test(const FAABB3 & Aabb) const
```

AST · строки 111–115

```
113 Объявляет — FReal Time;
114 Возвращает Test(Aabb, Time)
```

<a id="sym-1418950"></a>

## Chaos::SpatialPartition::FSweepQueryRuntimeData::Test

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/QueryData.cpp, строка 117 · function

```
bool Chaos::SpatialPartition::FSweepQueryRuntimeData::Test(const FAABB3 & Aabb,FReal & OutTime) const
```

AST · строки 117–123

```
119 Объявляет — FAABB3 ExpandedAabb(Aabb.Min() - InputData.HalfExtents, Aabb.Max() + InputData.HalfExtents);
121 Объявляет — FVec3 Position;
122 Возвращает ExpandedAabb.RaycastFast(InputData.Start, InputData.Direction, RuntimeData.InvDir, RuntimeData.bParallel, RuntimeData.CurrentLength, RuntimeData.InvCurrentLength, OutTime, Position)
```

<a id="sym-1418951"></a>

## Chaos::SpatialPartition::ToString

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/SpatialClassification.cpp, строка 7 · function

```
FString Chaos::SpatialPartition::ToString(ESpatialCategory Category)
```

AST · строки 7–20

```
9 Выбор ветви — switch (Category)
11   Ветка ESpatialCategory::Static
12     Возвращает "Static"
13   Ветка ESpatialCategory::Kinematic
14     Возвращает "Kinematic"
15   Ветка ESpatialCategory::Dynamic
16     Возвращает "Dynamic"
17   Ветка default
18     Возвращает "Invalid"
```

<a id="sym-1418952"></a>

## Chaos::SpatialPartition::ToString

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/SpatialClassification.cpp, строка 22 · function

```
FString Chaos::SpatialPartition::ToString(ESpatialCategoryMask Mask)
```

AST · строки 22–47

```
24 Операция — using FMaskNamePair = TPair< ESpatialCategoryMask, const char*>;
25 Объявляет — static const TArray<FMaskNamePair> MaskNames { FMaskNamePair(ESpatialCategoryMask::Static, "Static"), FMaskNamePair(ESpatialCategoryMask::Kinematic, "Kinematic"), FMaskNamePair(ESpatialCategoryMask::Dynamic, "Dynamic"), };
32 Объявляет — TStringBuilder<32> Builder;
33 Объявляет — int32 Count = 0;
34 Цикл — for (int32 I = 0; I < MaskNames.Num(); ++I)
36   Если (EnumHasAnyFlags(Mask, MaskNames[I].Key))
38     Если (Count != 0)
40       Операция — Builder << "|"
42     Операция — Builder << MaskNames[I].Value
43     Операция — ++Count
46 Возвращает FString(Builder.ToString())
```

<a id="sym-1418953"></a>

## Chaos::SpatialPartition::ToCategoryMask

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/SpatialClassification.cpp, строка 49 · function

```
ESpatialCategoryMask Chaos::SpatialPartition::ToCategoryMask(const ESpatialCategory Category)
```

AST · строки 49–54

```
51 Вызывает check(Category != ESpatialCategory::Invalid)
52 Объявляет — uint32 CategoryValue = (uint32)(Category);
53 Возвращает (ESpatialCategoryMask)(1 << CategoryValue)
```

<a id="sym-1418954"></a>

## Chaos::SpatialPartition::FSpatialClassification::FSpatialClassification

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/SpatialClassification.cpp, строка 56 · function

```
Chaos::SpatialPartition::FSpatialClassification::FSpatialClassification(ESpatialCategory InCategory)
```

AST · строки 56–59

```
57 Инициализирует — : Category(InCategory)
58 Пустое тело функции.
```

<a id="sym-1418955"></a>

## Chaos::SpatialPartition::FSpatialClassification::GetCategory

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/SpatialClassification.cpp, строка 61 · function

```
ESpatialCategory Chaos::SpatialPartition::FSpatialClassification::GetCategory() const
```

AST · строки 61–64

```
63 Возвращает Category
```

<a id="sym-1418956"></a>

## Chaos::SpatialPartition::FSpatialClassification::SetCategory

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/SpatialClassification.cpp, строка 66 · function

```
void Chaos::SpatialPartition::FSpatialClassification::SetCategory(ESpatialCategory InCategory)
```

Выполняет присваивание Category из InCategory. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 66–69

```
68 Записывает в Category значение InCategory
```

<a id="sym-1418957"></a>

## Chaos::SpatialPartition::FSpatialHandle::GetValue

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/SpatialHandle.cpp, строка 7 · function

```
int64 Chaos::SpatialPartition::FSpatialHandle::GetValue() const
```

AST · строки 7–10

```
9 Возвращает Value
```

<a id="sym-1418958"></a>

## Chaos::SpatialPartition::FSpatialHandle::SetValue

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/SpatialHandle.cpp, строка 12 · function

```
void Chaos::SpatialPartition::FSpatialHandle::SetValue(int64 InValue)
```

Выполняет присваивание Value из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 12–15

```
14 Записывает в Value значение InValue
```

<a id="sym-1418959"></a>

## Chaos::SpatialPartition::FOverlapVisitor::FOverlapVisitor

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Visitors.cpp, строка 7 · function

```
Chaos::SpatialPartition::FOverlapVisitor::FOverlapVisitor(FCallbackType Callback,void * CallbackData)
```

AST · строки 7–12

```
8 Инициализирует — : Callback(Callback) , CallbackData(CallbackData)
11 Вызывает check(Callback != nullptr)
```

<a id="sym-1418960"></a>

## Chaos::SpatialPartition::FOverlapVisitor::Visit

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Visitors.cpp, строка 14 · function

```
EVisitResult Chaos::SpatialPartition::FOverlapVisitor::Visit(const FUserDataType & UserData,FOverlapQueryRuntimeData & QueryRuntimeData)
```

Возвращает результат Callback с аргументами CallbackData, UserData, QueryRuntimeData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает Callback(CallbackData, UserData, QueryRuntimeData)
```

<a id="sym-1418961"></a>

## Chaos::SpatialPartition::FRaycastVisitor::FRaycastVisitor

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Visitors.cpp, строка 19 · function

```
Chaos::SpatialPartition::FRaycastVisitor::FRaycastVisitor(FCallbackType Callback,void * CallbackData)
```

AST · строки 19–24

```
20 Инициализирует — : Callback(Callback) , CallbackData(CallbackData)
23 Вызывает check(Callback != nullptr)
```

<a id="sym-1418962"></a>

## Chaos::SpatialPartition::FRaycastVisitor::Visit

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Visitors.cpp, строка 26 · function

```
EVisitResult Chaos::SpatialPartition::FRaycastVisitor::Visit(const FUserDataType & UserData,FRaycastQueryRuntimeData & QueryRuntimeData)
```

Возвращает результат Callback с аргументами CallbackData, UserData, QueryRuntimeData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает Callback(CallbackData, UserData, QueryRuntimeData)
```

<a id="sym-1418963"></a>

## Chaos::SpatialPartition::FSweepVisitor::FSweepVisitor

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Visitors.cpp, строка 31 · function

```
Chaos::SpatialPartition::FSweepVisitor::FSweepVisitor(FCallbackType Callback,void * CallbackData)
```

AST · строки 31–36

```
32 Инициализирует — : Callback(Callback) , CallbackData(CallbackData)
35 Вызывает check(Callback != nullptr)
```

<a id="sym-1418964"></a>

## Chaos::SpatialPartition::FSweepVisitor::Visit

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Visitors.cpp, строка 38 · function

```
EVisitResult Chaos::SpatialPartition::FSweepVisitor::Visit(const FUserDataType & UserData,FSweepQueryRuntimeData & QueryRuntimeData)
```

Возвращает результат Callback с аргументами CallbackData, UserData, QueryRuntimeData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает Callback(CallbackData, UserData, QueryRuntimeData)
```

<a id="sym-1418965"></a>

## Chaos::SpatialPartition::FSelfQueryVisitor::FSelfQueryVisitor

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Visitors.cpp, строка 43 · function

```
Chaos::SpatialPartition::FSelfQueryVisitor::FSelfQueryVisitor(FCallbackType Callback,void * CallbackData)
```

AST · строки 43–48

```
44 Инициализирует — : Callback(Callback) , CallbackData(CallbackData)
47 Вызывает check(Callback != nullptr)
```

<a id="sym-1418966"></a>

## Chaos::SpatialPartition::FSelfQueryVisitor::Visit

Source/Runtime/Experimental/ChaosSpatialPartitions/Private/ChaosSpatialPartitions/Visitors.cpp, строка 50 · function

```
void Chaos::SpatialPartition::FSelfQueryVisitor::Visit(const FUserDataType & UserData0,const FUserDataType & UserData1)
```

Передаёт управление Callback с аргументами CallbackData, UserData0, UserData1. Сам вызов записан как отдельная инструкция.

AST · строки 50–53

```
52 Вызывает Callback(CallbackData, UserData0, UserData1)
```

<a id="sym-1418967"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::FStaticAabbTreeTimeSlicer

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Algorithms/StaticAabbTreeTimeSlicer.h, строка 27 · prototype

```
Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::FStaticAabbTreeTimeSlicer()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1418968"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::FStaticAabbTreeTimeSlicer

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Algorithms/StaticAabbTreeTimeSlicer.h, строка 28 · prototype

```
UE_INTERNAL Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::FStaticAabbTreeTimeSlicer(const FConfig & InConfig,TArray<FAabbTreeLeafElement> && InElements)
```

Реализация для этой записи пока не установлена.

<a id="sym-1418969"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::FStaticAabbTreeTimeSlicer

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Algorithms/StaticAabbTreeTimeSlicer.h, строка 29 · prototype

```
Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::FStaticAabbTreeTimeSlicer(FStaticAabbTreeTimeSlicer &&)
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1418970"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::operator =

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Algorithms/StaticAabbTreeTimeSlicer.h, строка 31 · prototype

```
FStaticAabbTreeTimeSlicer & Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::operator =(FStaticAabbTreeTimeSlicer &&)
```

Явное объявление · строки 31–31

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1418971"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::Run

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Algorithms/StaticAabbTreeTimeSlicer.h, строка 34 · prototype

```
UE_INTERNAL bool Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::Run()
```

Комментарий исходника

```
Runs the next iteration of work. Returns true as long as there is remaining work to do.
```

<a id="sym-1418972"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::IsFinished

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Algorithms/StaticAabbTreeTimeSlicer.h, строка 35 · prototype

```
UE_INTERNAL bool Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::IsFinished() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1418973"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::GetRootIndex

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Algorithms/StaticAabbTreeTimeSlicer.h, строка 37 · prototype

```
UE_INTERNAL int32 Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::GetRootIndex() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1418974"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::GetNodes

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Algorithms/StaticAabbTreeTimeSlicer.h, строка 38 · prototype

```
UE_INTERNAL TArray<FAabbTreeNode> & Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::GetNodes()
```

Реализация для этой записи пока не установлена.

<a id="sym-1418975"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::GetLeaves

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Algorithms/StaticAabbTreeTimeSlicer.h, строка 39 · prototype

```
UE_INTERNAL TArray<FAabbTreeLeaf> & Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::GetLeaves()
```

Реализация для этой записи пока не установлена.

<a id="sym-1418976"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::AllocateNode

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Algorithms/StaticAabbTreeTimeSlicer.h, строка 51 · prototype

```
int32 Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::AllocateNode()
```

[Разбор связанной реализации](symbols-1419.md#sym-1418810)

<a id="sym-1418977"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::BuildLeaf

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Algorithms/StaticAabbTreeTimeSlicer.h, строка 52 · prototype

```
int32 Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::BuildLeaf(const TArrayView<const FAabbTreeLeafElement> & Elements,const int32 NodeIndex)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418811)

<a id="sym-1418978"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::AddNewWorkload

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Algorithms/StaticAabbTreeTimeSlicer.h, строка 54 · prototype

```
void Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::AddNewWorkload(const TArrayView<const FAabbTreeLeafElement> & Elements,const int32 NodeIndex,const int32 Depth)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418812)

<a id="sym-1418979"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::SplitWorkload

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Algorithms/StaticAabbTreeTimeSlicer.h, строка 55 · prototype

```
void Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::SplitWorkload(const FWorkload & ParentWorkload,const int32 SplitIndex)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418813)

<a id="sym-1418980"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::Initialize

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Algorithms/StaticAabbTreeTimeSlicer.h, строка 57 · prototype

```
void Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::Initialize(FWorkload & Workload)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418814)

<a id="sym-1418981"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::RunSetup

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Algorithms/StaticAabbTreeTimeSlicer.h, строка 58 · prototype

```
void Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::RunSetup(FWorkload & Workload)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418815)

<a id="sym-1418982"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::RunPartition

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Algorithms/StaticAabbTreeTimeSlicer.h, строка 59 · prototype

```
void Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::RunPartition(FWorkload & Workload)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418816)

<a id="sym-1418983"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::RunFinish

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Algorithms/StaticAabbTreeTimeSlicer.h, строка 60 · prototype

```
void Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::RunFinish(FWorkload & Workload)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418817)

<a id="sym-1418984"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::ComputeCentroidAabb

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Algorithms/StaticAabbTreeTimeSlicer.h, строка 63 · prototype

```
bool Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::ComputeCentroidAabb(FWorkload & Workload,int32 & Start,FAABB3 & OutCentroidAabb) const
```

[Разбор связанной реализации](symbols-1419.md#sym-1418818)

Комментарий исходника

```
Incrementally compute the centroid aabb for a workload. Returns true if the computation is finished.
```

<a id="sym-1418985"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::ComputeCentroidVariance

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Algorithms/StaticAabbTreeTimeSlicer.h, строка 65 · prototype

```
bool Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::ComputeCentroidVariance(FWorkload & Workload,int32 & Start,int32 & ProcessedCount,FVec3 & OutAverageCenter,FVec3 & OutScaledCenterVariance) const
```

[Разбор связанной реализации](symbols-1419.md#sym-1418819)

Комментарий исходника

```
Incrementally compute the variance of the centroids for a workload. Returns true if the computation is finished.
```

<a id="sym-1418986"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::FCentroidSpatialMedianWorkload::Reset

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Algorithms/StaticAabbTreeTimeSlicer.h, строка 85 · prototype

```
void Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::FCentroidSpatialMedianWorkload::Reset()
```

[Разбор связанной реализации](symbols-1419.md#sym-1418820)

<a id="sym-1418987"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::FCentroidSpatialMedianWorkload::Run

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Algorithms/StaticAabbTreeTimeSlicer.h, строка 86 · prototype

```
void Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::FCentroidSpatialMedianWorkload::Run(FStaticAabbTreeTimeSlicer & TimeSlicer,FWorkload & Workload)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418821)

<a id="sym-1418988"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::FCentroidSpatialMedianWorkload::RunSelect

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Algorithms/StaticAabbTreeTimeSlicer.h, строка 89 · prototype

```
void Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::FCentroidSpatialMedianWorkload::RunSelect(FStaticAabbTreeTimeSlicer & TimeSlicer,FWorkload & Workload)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418822)

<a id="sym-1418989"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::FCentroidSpatialMedianWorkload::RunPartition

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Algorithms/StaticAabbTreeTimeSlicer.h, строка 90 · prototype

```
void Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::FCentroidSpatialMedianWorkload::RunPartition(FStaticAabbTreeTimeSlicer & TimeSlicer,FWorkload & Workload)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418823)

<a id="sym-1418990"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::FCentroidVarianceWorkload::Reset

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Algorithms/StaticAabbTreeTimeSlicer.h, строка 95 · prototype

```
void Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::FCentroidVarianceWorkload::Reset()
```

[Разбор связанной реализации](symbols-1419.md#sym-1418824)

<a id="sym-1418991"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::FCentroidVarianceWorkload::Run

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Algorithms/StaticAabbTreeTimeSlicer.h, строка 96 · prototype

```
void Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::FCentroidVarianceWorkload::Run(FStaticAabbTreeTimeSlicer & TimeSlicer,FWorkload & Workload)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418825)

<a id="sym-1418992"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::FCentroidVarianceWorkload::RunSelect

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Algorithms/StaticAabbTreeTimeSlicer.h, строка 99 · prototype

```
void Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::FCentroidVarianceWorkload::RunSelect(FStaticAabbTreeTimeSlicer & TimeSlicer,FWorkload & Workload)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418826)

<a id="sym-1418993"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::FCentroidVarianceWorkload::RunPartition

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Algorithms/StaticAabbTreeTimeSlicer.h, строка 100 · prototype

```
void Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::FCentroidVarianceWorkload::RunPartition(FStaticAabbTreeTimeSlicer & TimeSlicer,FWorkload & Workload)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418827)

<a id="sym-1418994"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::FBinnedSurfaceAreaWorkload::Reset

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Algorithms/StaticAabbTreeTimeSlicer.h, строка 109 · prototype

```
void Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::FBinnedSurfaceAreaWorkload::Reset()
```

[Разбор связанной реализации](symbols-1419.md#sym-1418828)

<a id="sym-1418995"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::FBinnedSurfaceAreaWorkload::Run

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Algorithms/StaticAabbTreeTimeSlicer.h, строка 110 · prototype

```
void Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::FBinnedSurfaceAreaWorkload::Run(FStaticAabbTreeTimeSlicer & TimeSlicer,FWorkload & Workload)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418829)

<a id="sym-1418996"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::FBinnedSurfaceAreaWorkload::RunComputeBounds

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Algorithms/StaticAabbTreeTimeSlicer.h, строка 113 · prototype

```
void Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::FBinnedSurfaceAreaWorkload::RunComputeBounds(FStaticAabbTreeTimeSlicer & TimeSlicer,FWorkload & Workload)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418830)

<a id="sym-1418997"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::FBinnedSurfaceAreaWorkload::RunComputeBins

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Algorithms/StaticAabbTreeTimeSlicer.h, строка 114 · prototype

```
void Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::FBinnedSurfaceAreaWorkload::RunComputeBins(FStaticAabbTreeTimeSlicer & TimeSlicer,FWorkload & Workload)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418831)

<a id="sym-1418998"></a>

## Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::FBinnedSurfaceAreaWorkload::RunPartition

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Algorithms/StaticAabbTreeTimeSlicer.h, строка 115 · prototype

```
void Chaos::SpatialPartition::AabbTreeAlgorithm::FStaticAabbTreeTimeSlicer::FBinnedSurfaceAreaWorkload::RunPartition(FStaticAabbTreeTimeSlicer & TimeSlicer,FWorkload & Workload)
```

[Разбор связанной реализации](symbols-1419.md#sym-1418832)

<a id="sym-1418999"></a>

## Chaos::SpatialPartition::FDefaultSpatialPartitionCollection::FDefaultSpatialPartitionCollection

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Collections/DefaultSpatialPartitionCollection.h, строка 28 · prototype

```
Chaos::SpatialPartition::FDefaultSpatialPartitionCollection::FDefaultSpatialPartitionCollection(const FConfig & Config=FConfig ())
```

[Разбор связанной реализации](symbols-1419.md#sym-1418834)

<a id="sym-1419000"></a>

## Chaos::SpatialPartition::FDefaultSpatialPartitionCollection::FDefaultSpatialPartitionCollection

Source/Runtime/Experimental/ChaosSpatialPartitions/Public/ChaosSpatialPartitions/Collections/DefaultSpatialPartitionCollection.h, строка 29 · prototype

```
Chaos::SpatialPartition::FDefaultSpatialPartitionCollection::FDefaultSpatialPartitionCollection(FDefaultSpatialPartitionCollection &&)
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

