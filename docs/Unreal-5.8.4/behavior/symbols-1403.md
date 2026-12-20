# Записи 1402001–1403000

[По модулям](README.md) · [Предыдущий том](symbols-1402.md) · [Следующий том](symbols-1404.md)

<a id="sym-1402001"></a>

## Chaos::DebugDraw::DrawCollidingShapes

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosDebugDraw.h, строка 231 · prototype

```
void Chaos::DebugDraw::DrawCollidingShapes(const FRigidTransform3 & SpaceTransform,const FPBDCollisionConstraints & Collisions,FRealSingle ColorScale,const FRealSingle Duration=0.f,const FChaosDebugDrawSettings * Settings=nullptr)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394784)

<a id="sym-1402002"></a>

## Chaos::DebugDraw::DrawCollidingShapes

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosDebugDraw.h, строка 232 · prototype

```
void Chaos::DebugDraw::DrawCollidingShapes(const FRigidTransform3 & SpaceTransform,const FPBDCollisionConstraint & Collision,FRealSingle ColorScale,const FRealSingle Duration=0.f,const FChaosDebugDrawSettings * Settings=nullptr)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394785)

<a id="sym-1402003"></a>

## Chaos::DebugDraw::DrawSpatialAccelerationStructure

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosDebugDraw.h, строка 233 · prototype

```
void Chaos::DebugDraw::DrawSpatialAccelerationStructure(const ISpatialAcceleration<FAccelerationStructureHandle,FReal,3> & SpatialAccelerationStructure,const FChaosDebugDrawSettings * Settings=nullptr)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394790)

<a id="sym-1402004"></a>

## Chaos::DebugDraw::DrawSuspensionConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosDebugDraw.h, строка 234 · prototype

```
void Chaos::DebugDraw::DrawSuspensionConstraints(const FRigidTransform3 & SpaceTransform,const FPBDSuspensionConstraints & Constraints,const FChaosDebugDrawSettings * Settings=nullptr)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394791)

<a id="sym-1402005"></a>

## Chaos::DebugDraw::DrawCCDAxisThreshold

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosDebugDraw.h, строка 235 · prototype

```
void Chaos::DebugDraw::DrawCCDAxisThreshold(const FVec3 & X,const FVec3 & AxisThreshold,const FVec3 & DeltaX,const FQuat & R)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394794)

<a id="sym-1402006"></a>

## Chaos::DebugDraw::DrawCCDCollisionImpulse

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosDebugDraw.h, строка 236 · prototype

```
void Chaos::DebugDraw::DrawCCDCollisionImpulse(const FRigidTransform3 & SpaceTransform,const FCCDConstraint & CCDConstraint,const int32 ManifoldPointIndex,const FVec3 & Impulse,const FChaosDebugDrawSettings * Settings=nullptr)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394793)

<a id="sym-1402007"></a>

## Chaos::DebugDraw::DrawShape

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosDebugDraw.h, строка 240 · function

```
void Chaos::DebugDraw::DrawShape(const FRigidTransform3 & ShapeTransform,const FImplicitObject * Implicit,const FShapeOrShapesArray & Shapes,const FColor & Color,const FChaosDebugDrawSettings * Settings=nullptr)
```

AST · строки 240–243

```
242 Вызывает DrawShape(ShapeTransform, Implicit, Shapes.IsSingleShape() ? Shapes.GetShape() : nullptr, Color, 0.0f, Settings)
```

<a id="sym-1402008"></a>

## Chaos::DebugDraw::DrawShape

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosDebugDraw.h, строка 246 · function

```
void Chaos::DebugDraw::DrawShape(const FRigidTransform3 & ShapeTransform,const FImplicitObject * Implicit,const FShapeOrShapesArray & Shapes,const FColor & Color,const float Duration,const FChaosDebugDrawSettings * Settings=nullptr)
```

AST · строки 246–249

```
248 Вызывает DrawShape(ShapeTransform, Implicit, Shapes.IsSingleShape() ? Shapes.GetShape() : nullptr, Color, Duration, Settings)
```

<a id="sym-1402009"></a>

## Chaos::DebugDraw::DrawSimulationSpace

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosDebugDraw.h, строка 252 · function

```
void Chaos::DebugDraw::DrawSimulationSpace(const FSimulationSpace & SimSpace,const FChaosDebugDrawSettings * Settings=nullptr)
```

AST · строки 252–254

```
253 Пустое тело функции.
```

<a id="sym-1402010"></a>

## Chaos::IDebugDrawInterface::IDebugDrawMesh::~IDebugDrawMesh

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosDebugDrawInterface.h, строка 17 · prototype

```
Chaos::IDebugDrawInterface::IDebugDrawMesh::~IDebugDrawMesh()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1402011"></a>

## Chaos::IDebugDrawInterface::IDebugDrawMesh::GetMaxVertexIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosDebugDrawInterface.h, строка 19 · prototype

```
int32 Chaos::IDebugDrawInterface::IDebugDrawMesh::GetMaxVertexIndex() const
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1402012"></a>

## Chaos::IDebugDrawInterface::IDebugDrawMesh::IsValidVertex

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosDebugDrawInterface.h, строка 20 · prototype

```
bool Chaos::IDebugDrawInterface::IDebugDrawMesh::IsValidVertex(int32 VertexIndex) const
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1402013"></a>

## Chaos::IDebugDrawInterface::IDebugDrawMesh::GetVertexPosition

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosDebugDrawInterface.h, строка 21 · prototype

```
FVector Chaos::IDebugDrawInterface::IDebugDrawMesh::GetVertexPosition(int32 VertexIndex) const
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1402014"></a>

## Chaos::IDebugDrawInterface::IDebugDrawMesh::GetVertexNormal

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosDebugDrawInterface.h, строка 22 · prototype

```
FVector Chaos::IDebugDrawInterface::IDebugDrawMesh::GetVertexNormal(int32 VertexIndex) const
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1402015"></a>

## Chaos::IDebugDrawInterface::IDebugDrawMesh::GetMaxTriangleIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosDebugDrawInterface.h, строка 24 · prototype

```
int32 Chaos::IDebugDrawInterface::IDebugDrawMesh::GetMaxTriangleIndex() const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1402016"></a>

## Chaos::IDebugDrawInterface::IDebugDrawMesh::IsValidTriangle

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosDebugDrawInterface.h, строка 25 · prototype

```
bool Chaos::IDebugDrawInterface::IDebugDrawMesh::IsValidTriangle(int32 TriangleIndex) const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1402017"></a>

## Chaos::IDebugDrawInterface::IDebugDrawMesh::GetTriangle

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosDebugDrawInterface.h, строка 26 · prototype

```
FIntVector3 Chaos::IDebugDrawInterface::IDebugDrawMesh::GetTriangle(int32 TriangleIndex) const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1402018"></a>

## Chaos::IDebugDrawInterface::~IDebugDrawInterface

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosDebugDrawInterface.h, строка 29 · prototype

```
Chaos::IDebugDrawInterface::~IDebugDrawInterface()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1402019"></a>

## Chaos::IDebugDrawInterface::SetColor

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosDebugDrawInterface.h, строка 33 · prototype

```
void Chaos::IDebugDrawInterface::SetColor(const FLinearColor & InColor)
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1402020"></a>

## Chaos::IDebugDrawInterface::SetPointSize

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosDebugDrawInterface.h, строка 34 · prototype

```
void Chaos::IDebugDrawInterface::SetPointSize(float Size)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1402021"></a>

## Chaos::IDebugDrawInterface::SetLineWidth

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosDebugDrawInterface.h, строка 35 · prototype

```
void Chaos::IDebugDrawInterface::SetLineWidth(double Width)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1402022"></a>

## Chaos::IDebugDrawInterface::SetWireframe

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosDebugDrawInterface.h, строка 36 · prototype

```
void Chaos::IDebugDrawInterface::SetWireframe(bool bInWireframe)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1402023"></a>

## Chaos::IDebugDrawInterface::SetShaded

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosDebugDrawInterface.h, строка 37 · prototype

```
void Chaos::IDebugDrawInterface::SetShaded(bool bInShaded)
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1402024"></a>

## Chaos::IDebugDrawInterface::SetTranslucent

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosDebugDrawInterface.h, строка 38 · prototype

```
void Chaos::IDebugDrawInterface::SetTranslucent(bool bInShadedTranslucent)
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1402025"></a>

## Chaos::IDebugDrawInterface::SetForegroundPriority

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosDebugDrawInterface.h, строка 39 · prototype

```
void Chaos::IDebugDrawInterface::SetForegroundPriority()
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1402026"></a>

## Chaos::IDebugDrawInterface::SetWorldPriority

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosDebugDrawInterface.h, строка 40 · prototype

```
void Chaos::IDebugDrawInterface::SetWorldPriority()
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1402027"></a>

## Chaos::IDebugDrawInterface::ResetAllState

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosDebugDrawInterface.h, строка 41 · prototype

```
void Chaos::IDebugDrawInterface::ResetAllState()
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1402028"></a>

## Chaos::IDebugDrawInterface::ReservePoints

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosDebugDrawInterface.h, строка 43 · prototype

```
void Chaos::IDebugDrawInterface::ReservePoints(int32 NumAdditionalPoints)
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1402029"></a>

## Chaos::IDebugDrawInterface::DrawPoint

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosDebugDrawInterface.h, строка 46 · prototype

```
void Chaos::IDebugDrawInterface::DrawPoint(const FVector & Position)
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1402030"></a>

## Chaos::IDebugDrawInterface::DrawLine

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosDebugDrawInterface.h, строка 47 · prototype

```
void Chaos::IDebugDrawInterface::DrawLine(const FVector & Start,const FVector & End) const
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1402031"></a>

## Chaos::IDebugDrawInterface::DrawText3d

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosDebugDrawInterface.h, строка 48 · prototype

```
void Chaos::IDebugDrawInterface::DrawText3d(const FString & String,const FVector & Location) const
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1402032"></a>

## Chaos::IDebugDrawInterface::DrawBox

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosDebugDrawInterface.h, строка 49 · prototype

```
void Chaos::IDebugDrawInterface::DrawBox(const FVector & Extents,const FQuat & Rotation,const FVector & Center,double UniformScale) const
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1402033"></a>

## Chaos::IDebugDrawInterface::DrawSphere

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosDebugDrawInterface.h, строка 50 · prototype

```
void Chaos::IDebugDrawInterface::DrawSphere(const FVector & Center,double Radius) const
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1402034"></a>

## Chaos::IDebugDrawInterface::DrawCapsule

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosDebugDrawInterface.h, строка 51 · prototype

```
void Chaos::IDebugDrawInterface::DrawCapsule(const FVector & Center,const double & Radius,const double & HalfHeight,const FVector & XAxis,const FVector & YAxis,const FVector & ZAxis) const
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1402035"></a>

## Chaos::IDebugDrawInterface::DrawMesh

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosDebugDrawInterface.h, строка 52 · prototype

```
void Chaos::IDebugDrawInterface::DrawMesh(const IDebugDrawMesh & Mesh) const
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1402036"></a>

## Chaos::FSharedDebugName::Make

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosDebugName.h, строка 19 · function

```
FSharedDebugName Chaos::FSharedDebugName::Make(const TCHAR * InName)
```

Возвращает результат FSharedDebugName с аргументами InName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает FSharedDebugName(InName)
```

<a id="sym-1402037"></a>

## Chaos::FSharedDebugName::Make

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosDebugName.h, строка 25 · function

```
FSharedDebugName Chaos::FSharedDebugName::Make(const TCHAR * InFmt,ArgTypes...Args)
```

AST · строки 25–29

```
27 Объявляет — FStringFormatOrderedArguments ArgsArray = { std::forward<ArgTypes>(Args)... };
28 Возвращает FSharedDebugName(FString::Format(InFmt, ArgsArray))
```

<a id="sym-1402038"></a>

## Chaos::FSharedDebugName::FSharedDebugName

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosDebugName.h, строка 32 · prototype

```
Chaos::FSharedDebugName::FSharedDebugName()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1402039"></a>

## Chaos::FSharedDebugName::FSharedDebugName

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosDebugName.h, строка 33 · prototype

```
Chaos::FSharedDebugName::FSharedDebugName(const FSharedDebugName & Other)
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1402040"></a>

## Chaos::FSharedDebugName::FSharedDebugName

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosDebugName.h, строка 34 · prototype

```
Chaos::FSharedDebugName::FSharedDebugName(FSharedDebugName && Other)
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1402041"></a>

## Chaos::FSharedDebugName::operator =

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosDebugName.h, строка 35 · prototype

```
FSharedDebugName & Chaos::FSharedDebugName::operator =(const FSharedDebugName & Other)
```

Явное объявление · строки 35–35

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1402042"></a>

## Chaos::FSharedDebugName::operator =

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosDebugName.h, строка 36 · prototype

```
FSharedDebugName & Chaos::FSharedDebugName::operator =(FSharedDebugName && Other)
```

Явное объявление · строки 36–36

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1402043"></a>

## Chaos::FSharedDebugName::FSharedDebugName

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosDebugName.h, строка 38 · prototype

```
Chaos::FSharedDebugName::FSharedDebugName(const FString & S)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1403.md#sym-1402048) · [вариант 2](symbols-1403.md#sym-1402053)

Употребления имени в той же области · [строка 21](symbols-1403.md#sym-1402036) · [строка 28](symbols-1403.md#sym-1402037)

<a id="sym-1402044"></a>

## Chaos::FSharedDebugName::FSharedDebugName

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosDebugName.h, строка 39 · prototype

```
Chaos::FSharedDebugName::FSharedDebugName(FString && S)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1403.md#sym-1402049) · [вариант 2](symbols-1403.md#sym-1402054)

Употребления имени в той же области · [строка 21](symbols-1403.md#sym-1402036) · [строка 28](symbols-1403.md#sym-1402037)

<a id="sym-1402045"></a>

## Chaos::FSharedDebugName::IsValid

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosDebugName.h, строка 41 · prototype

```
bool Chaos::FSharedDebugName::IsValid() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1403.md#sym-1402050) · [вариант 2](symbols-1403.md#sym-1402055)

<a id="sym-1402046"></a>

## Chaos::FSharedDebugName::Value

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosDebugName.h, строка 42 · prototype

```
const FString & Chaos::FSharedDebugName::Value() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1403.md#sym-1402051) · [вариант 2](symbols-1403.md#sym-1402056)

<a id="sym-1402047"></a>

## Chaos::FSharedDebugName::SharedValue

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosDebugName.h, строка 43 · prototype

```
const TSharedPtr<FString,ESPMode::ThreadSafe> & Chaos::FSharedDebugName::SharedValue() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1403.md#sym-1402052) · [вариант 2](symbols-1403.md#sym-1402057)

<a id="sym-1402048"></a>

## Chaos::FSharedDebugName::FSharedDebugName

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosDebugName.h, строка 53 · function

```
Chaos::FSharedDebugName::FSharedDebugName(const FString & S)
```

Внешние ветви препроцессора по исходному тексту

```
#if CHAOS_DEBUG_NAME
```

AST · строки 53–56

```
54 Инициализирует — : Name(TSharedPtr<FString, ESPMode::ThreadSafe>(new FString(S)))
55 Пустое тело функции.
```

<a id="sym-1402049"></a>

## Chaos::FSharedDebugName::FSharedDebugName

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosDebugName.h, строка 58 · function

```
Chaos::FSharedDebugName::FSharedDebugName(FString && S)
```

Внешние ветви препроцессора по исходному тексту

```
#if CHAOS_DEBUG_NAME
```

AST · строки 58–61

```
59 Инициализирует — : Name(TSharedPtr<FString, ESPMode::ThreadSafe>(new FString(MoveTemp(S))))
60 Пустое тело функции.
```

<a id="sym-1402050"></a>

## Chaos::FSharedDebugName::IsValid

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosDebugName.h, строка 63 · function

```
bool Chaos::FSharedDebugName::IsValid() const
```

Внешние ветви препроцессора по исходному тексту

```
#if CHAOS_DEBUG_NAME
```

Возвращает результат Name.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает Name.IsValid()
```

<a id="sym-1402051"></a>

## Chaos::FSharedDebugName::Value

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosDebugName.h, строка 68 · function

```
const FString & Chaos::FSharedDebugName::Value() const
```

Внешние ветви препроцессора по исходному тексту

```
#if CHAOS_DEBUG_NAME
```

Границы Ctags · строки 68–75

```
70 Если (Name.IsValid())
72   Возвращает *Name.Get()
74 Возвращает *DefaultName.Get()
```

<a id="sym-1402052"></a>

## Chaos::FSharedDebugName::SharedValue

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosDebugName.h, строка 77 · function

```
const TSharedPtr<FString,ESPMode::ThreadSafe> & Chaos::FSharedDebugName::SharedValue() const
```

Внешние ветви препроцессора по исходному тексту

```
#if CHAOS_DEBUG_NAME
```

Границы Ctags · строки 77–80

```
79 Возвращает Name
```

<a id="sym-1402053"></a>

## Chaos::FSharedDebugName::FSharedDebugName

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosDebugName.h, строка 82 · function

```
Chaos::FSharedDebugName::FSharedDebugName(const FString & S)
```

Внешние ветви препроцессора по исходному тексту

```
#if CHAOS_DEBUG_NAME → #else
```

AST · строки 82–82

```
82 Пустое тело функции.
```

<a id="sym-1402054"></a>

## Chaos::FSharedDebugName::FSharedDebugName

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosDebugName.h, строка 83 · function

```
Chaos::FSharedDebugName::FSharedDebugName(FString && S)
```

Внешние ветви препроцессора по исходному тексту

```
#if CHAOS_DEBUG_NAME → #else
```

AST · строки 83–83

```
83 Пустое тело функции.
```

<a id="sym-1402055"></a>

## Chaos::FSharedDebugName::IsValid

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosDebugName.h, строка 84 · function

```
bool Chaos::FSharedDebugName::IsValid() const
```

Внешние ветви препроцессора по исходному тексту

```
#if CHAOS_DEBUG_NAME → #else
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 84–84

```
84 Возвращает false
```

<a id="sym-1402056"></a>

## Chaos::FSharedDebugName::Value

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosDebugName.h, строка 85 · function

```
const FString & Chaos::FSharedDebugName::Value() const
```

Внешние ветви препроцессора по исходному тексту

```
#if CHAOS_DEBUG_NAME → #else
```

Границы Ctags · строки 85–85

```
85 Возвращает *DefaultName.Get()
```

<a id="sym-1402057"></a>

## Chaos::FSharedDebugName::SharedValue

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosDebugName.h, строка 86 · function

```
const TSharedPtr<FString,ESPMode::ThreadSafe> & Chaos::FSharedDebugName::SharedValue() const
```

Внешние ветви препроцессора по исходному тексту

```
#if CHAOS_DEBUG_NAME → #else
```

Границы Ctags · строки 86–86

```
86 Возвращает DefaultName
```

<a id="sym-1402058"></a>

## Chaos::ToString

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosLogUtil.h, строка 13 · prototype

```
FString Chaos::ToString(const EObjectStateType ObjectState)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394797)

<a id="sym-1402059"></a>

## Chaos::FDirtyProxy::FDirtyProxy

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosMarshallingManager.h, строка 27 · function

```
Chaos::FDirtyProxy::FDirtyProxy(IPhysicsProxyBase * InProxy)
```

AST · строки 27–30

```
28 Инициализирует — : Proxy(InProxy)
29 Пустое тело функции.
```

<a id="sym-1402060"></a>

## Chaos::FDirtyProxy::SetDirtyIdx

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosMarshallingManager.h, строка 32 · function

```
void Chaos::FDirtyProxy::SetDirtyIdx(int32 Idx)
```

Передаёт управление Proxy->SetDirtyIdx с аргументами Idx. Сам вызов записан как отдельная инструкция.

AST · строки 32–35

```
34 Вызывает Proxy->SetDirtyIdx(Idx)
```

<a id="sym-1402061"></a>

## Chaos::FDirtyProxy::AddShape

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosMarshallingManager.h, строка 37 · function

```
void Chaos::FDirtyProxy::AddShape(int32 ShapeDataIdx)
```

Передаёт управление ShapeDataIndices.Add с аргументами ShapeDataIdx. Сам вызов записан как отдельная инструкция.

AST · строки 37–40

```
39 Вызывает ShapeDataIndices.Add(ShapeDataIdx)
```

<a id="sym-1402062"></a>

## Chaos::FDirtyProxy::Clear

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosMarshallingManager.h, строка 42 · function

```
void Chaos::FDirtyProxy::Clear(FDirtyPropertiesManager & Manager,int32 DataIdx,FShapeDirtyData * ShapesData)
```

AST · строки 42–49

```
44 Вызывает PropertyData.Clear(Manager,DataIdx)
45 Перебор — for(int32 ShapeDataIdx : ShapeDataIndices)
47   Вызывает ShapesData[ShapeDataIdx].Clear(Manager,ShapeDataIdx)
```

<a id="sym-1402063"></a>

## Chaos::FDirtyProxy::MoveData

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosMarshallingManager.h, строка 51 · function

```
void Chaos::FDirtyProxy::MoveData(FDirtyPropertiesManager & Manager,int32 FromIdx,int32 ToIdx)
```

Передаёт управление PropertyData.MoveData с аргументами Manager, FromIdx, ToIdx. Сам вызов записан как отдельная инструкция.

AST · строки 51–54

```
53 Вызывает PropertyData.MoveData(Manager, FromIdx, ToIdx)
```

<a id="sym-1402064"></a>

## Chaos::FDirtySet::Add

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosMarshallingManager.h, строка 65 · function

```
void Chaos::FDirtySet::Add(IPhysicsProxyBase * Base)
```

AST · строки 65–77

```
67 Если (Base->GetDirtyIdx() == INDEX_NONE)
69   Объявляет — FDirtyProxiesBucket& Bucket = DirtyProxyBuckets[(uint32)Base->GetType()];
70   Операция — ++DirtyProxyBucketInfo.Num[(uint32)Base->GetType()]
71   Операция — ++DirtyProxyBucketInfo.TotalNum
73   Объявляет — const int32 Idx = Bucket.ProxiesData.Num();
74   Вызывает Base->SetDirtyIdx(Idx)
75   Вызывает Bucket.ProxiesData.Add(Base)
```

<a id="sym-1402065"></a>

## Chaos::FDirtySet::AddMultipleUnsafe

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosMarshallingManager.h, строка 82 · function

```
void Chaos::FDirtySet::AddMultipleUnsafe(TProxiesArray & ProxiesArray)
```

AST · строки 82–100

```
84 Если (ProxiesArray.Num())
86   Объявляет — FDirtyProxiesBucket& Bucket = DirtyProxyBuckets[(uint32)ProxiesArray[0]->GetType()];
87   Объявляет — int32 Idx = Bucket.ProxiesData.Num();
88   Вызывает Bucket.ProxiesData.Append(ProxiesArray)
90   Перебор — for (IPhysicsProxyBase* Proxy : ProxiesArray)
92     Вызывает Proxy->SetDirtyIdx(Idx++)
93     Вызывает ensure(ProxiesArray[0]->GetType() == Proxy->GetType())
96   Обновляет DirtyProxyBucketInfo.Num[(uint32)ProxiesArray[0]->GetType()] операцией += с ProxiesArray.Num()
97   Обновляет DirtyProxyBucketInfo.TotalNum операцией += с ProxiesArray.Num()
```

<a id="sym-1402066"></a>

## Chaos::FDirtySet::Remove

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosMarshallingManager.h, строка 103 · function

```
void Chaos::FDirtySet::Remove(IPhysicsProxyBase * Base)
```

AST · строки 103–127

```
105 Объявляет — const int32 Idx = Base->GetDirtyIdx();
106 Если (Idx != INDEX_NONE)
108   Объявляет — FDirtyProxiesBucket& Bucket = DirtyProxyBuckets[(uint32)Base->GetType()];
109   Если (Idx == Bucket.ProxiesData.Num() - 1)
112     Вызывает Bucket.ProxiesData.Pop(EAllowShrinking::No)
113     Операция — --DirtyProxyBucketInfo.Num[(uint32)Base->GetType()]
114     Операция — --DirtyProxyBucketInfo.TotalNum
116   Иначе
116     Если (Bucket.ProxiesData.IsValidIndex(Idx))
119       Вызывает Bucket.ProxiesData.RemoveAtSwap(Idx)
120       Вызывает Bucket.ProxiesData[Idx].SetDirtyIdx(Idx)
121       Операция — --DirtyProxyBucketInfo.Num[(uint32)Base->GetType()]
122       Операция — --DirtyProxyBucketInfo.TotalNum
125   Вызывает Base->ResetDirtyIdx()
```

<a id="sym-1402067"></a>

## Chaos::FDirtySet::RemoveWithoutDirtyIdx

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosMarshallingManager.h, строка 131 · function

```
void Chaos::FDirtySet::RemoveWithoutDirtyIdx(IPhysicsProxyBase * Base,FDirtyPropertiesManager & Manager)
```

AST · строки 131–164

```
133 Объявляет — FDirtyProxiesBucket& Bucket = DirtyProxyBuckets[(uint32)Base->GetType()];
134 Цикл — for (int32 Idx = Bucket.ProxiesData.Num() - 1; Idx >= 0; Idx--)
136   Если (Bucket.ProxiesData[Idx].Proxy == Base)
138     Объявляет — const int32 LastIdx = Bucket.ProxiesData.Num() - 1;
141     Вызывает Bucket.ProxiesData[Idx].Clear(Manager, Idx, GetShapesDirtyData())
143     Если (Idx == LastIdx)
146       Вызывает Bucket.ProxiesData.Pop(EAllowShrinking::No)
148     Иначе
151       Вызывает Bucket.ProxiesData.RemoveAtSwap(Idx)
154       Вызывает Bucket.ProxiesData[Idx].MoveData(Manager, /*FromIdx*/LastIdx, /*ToIdx*/Idx)
157     Операция — --DirtyProxyBucketInfo.Num[(uint32)Base->GetType()]
158     Операция — --DirtyProxyBucketInfo.TotalNum
161     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1402068"></a>

## Chaos::FDirtySet::RemoveIfNoShapesAreDirty

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosMarshallingManager.h, строка 167 · function

```
void Chaos::FDirtySet::RemoveIfNoShapesAreDirty(IPhysicsProxyBase * Base)
```

AST · строки 167–182

```
169 Объявляет — const int32 Idx = Base->GetDirtyIdx();
170 Если (Idx != INDEX_NONE)
172   Объявляет — FDirtyProxiesBucket& Bucket = DirtyProxyBuckets[(uint32)Base->GetType()];
173   Если (Bucket.ProxiesData.IsValidIndex(Idx))
175     Объявляет — FDirtyProxy& ProxyData = Bucket.ProxiesData[Idx];
176     Если (ProxyData.ShapeDataIndices.IsEmpty())
178       Вызывает Remove(Base)
```

<a id="sym-1402069"></a>

## Chaos::FDirtySet::Reset

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosMarshallingManager.h, строка 184 · function

```
void Chaos::FDirtySet::Reset()
```

AST · строки 184–193

```
186 Перебор — for(FDirtyProxiesBucket& Bucket : DirtyProxyBuckets)
188   Вызывает Bucket.ProxiesData.Reset()
191 Вызывает DirtyProxyBucketInfo.Reset()
192 Вызывает ShapesData.Reset()
```

<a id="sym-1402070"></a>

## Chaos::FDirtySet::GetDirtyProxyBucketInfo

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosMarshallingManager.h, строка 195 · function

```
const FDirtyProxiesBucketInfo & Chaos::FDirtySet::GetDirtyProxyBucketInfo() const
```

Границы Ctags · строки 195–195

```
195 Возвращает DirtyProxyBucketInfo
```

<a id="sym-1402071"></a>

## Chaos::FDirtySet::NumDirtyShapes

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosMarshallingManager.h, строка 196 · function

```
int32 Chaos::FDirtySet::NumDirtyShapes() const
```

Возвращает результат ShapesData.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 196–196

```
196 Возвращает ShapesData.Num()
```

<a id="sym-1402072"></a>

## Chaos::FDirtySet::GetShapesDirtyData

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosMarshallingManager.h, строка 198 · function

```
FShapeDirtyData * Chaos::FDirtySet::GetShapesDirtyData()
```

Возвращает результат ShapesData.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 198–198

```
198 Возвращает ShapesData.GetData()
```

<a id="sym-1402073"></a>

## Chaos::FDirtySet::GetDirtyProxyAt

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosMarshallingManager.h, строка 199 · function

```
FDirtyProxy & Chaos::FDirtySet::GetDirtyProxyAt(EPhysicsProxyType ProxyType,int32 Idx)
```

Границы Ctags · строки 199–199

```
199 Возвращает DirtyProxyBuckets[(uint32)ProxyType].ProxiesData[Idx]
```

<a id="sym-1402074"></a>

## Chaos::FDirtySet::ParallelForEachProxy

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosMarshallingManager.h, строка 202 · function

```
void Chaos::FDirtySet::ParallelForEachProxy(const Lambda & Func)
```

AST · строки 202–210

```
204 Вызывает ::ParallelFor( TEXT("Chaos.PF"),DirtyProxyBucketInfo.TotalNum,1, [this,&Func](int32 Idx) { int32 BucketIdx, InnerIdx; DirtyProxyBucketInfo.GetBucketIdx(Idx, BucketIdx, InnerIdx); Func(InnerIdx, DirtyProxyBuckets[BucketIdx].ProxiesData[InnerIdx]); })
```

<a id="sym-1402075"></a>

## Chaos::FDirtySet::ParallelForEachProxy::__anon45f0d94e0102

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosMarshallingManager.h, строка 205 · function

```
Chaos::FDirtySet::ParallelForEachProxy::__anon45f0d94e0102(int32 Idx)
```

Лямбда AST · строки 205–209

```
204 Захват лямбды — [this,&Func]
206 Объявляет — int32 BucketIdx, InnerIdx;
207 Вызывает DirtyProxyBucketInfo.GetBucketIdx(Idx, BucketIdx, InnerIdx)
208 Вызывает Func(InnerIdx, DirtyProxyBuckets[BucketIdx].ProxiesData[InnerIdx])
```

<a id="sym-1402076"></a>

## Chaos::FDirtySet::ParallelForEachProxy

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosMarshallingManager.h, строка 213 · function

```
void Chaos::FDirtySet::ParallelForEachProxy(const Lambda & Func) const
```

AST · строки 213–221

```
215 Вызывает ::ParallelFor(DirtyProxyBucketInfo.TotalNum,[this,&Func](int32 Idx) { int32 BucketIdx, InnerIdx; DirtyProxyBucketInfo.GetBucketIdx(Idx, BucketIdx, InnerIdx); Func(InnerIdx, DirtyProxyBuckets[BucketIdx].ProxiesData[InnerIdx]); })
```

<a id="sym-1402077"></a>

## Chaos::FDirtySet::ParallelForEachProxy::__anon45f0d94e0202

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosMarshallingManager.h, строка 216 · function

```
Chaos::FDirtySet::ParallelForEachProxy::__anon45f0d94e0202(int32 Idx)
```

Лямбда AST · строки 216–220

```
215 Захват лямбды — [this,&Func]
217 Объявляет — int32 BucketIdx, InnerIdx;
218 Вызывает DirtyProxyBucketInfo.GetBucketIdx(Idx, BucketIdx, InnerIdx)
219 Вызывает Func(InnerIdx, DirtyProxyBuckets[BucketIdx].ProxiesData[InnerIdx])
```

<a id="sym-1402078"></a>

## Chaos::FDirtySet::ForEachProxy

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosMarshallingManager.h, строка 224 · function

```
void Chaos::FDirtySet::ForEachProxy(const Lambda & Func)
```

AST · строки 224–234

```
226 Цикл — for(int32 BucketIdx = 0; BucketIdx < (uint32)EPhysicsProxyType::Count; ++BucketIdx)
228   Объявляет — int32 Idx = 0;
229   Перебор — for (FDirtyProxy& Dirty : DirtyProxyBuckets[BucketIdx].ProxiesData)
231     Вызывает Func(Idx++, Dirty)
```

<a id="sym-1402079"></a>

## Chaos::FDirtySet::ForEachProxy

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosMarshallingManager.h, строка 237 · function

```
void Chaos::FDirtySet::ForEachProxy(const Lambda & Func) const
```

AST · строки 237–247

```
239 Цикл — for (int32 BucketIdx = 0; BucketIdx < (uint32)EPhysicsProxyType::Count; ++BucketIdx)
241   Объявляет — int32 Idx = 0;
242   Перебор — for (const FDirtyProxy& Dirty : DirtyProxyBuckets[BucketIdx].ProxiesData)
244     Вызывает Func(Idx++, Dirty)
```

<a id="sym-1402080"></a>

## Chaos::FDirtySet::AddShape

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosMarshallingManager.h, строка 249 · function

```
void Chaos::FDirtySet::AddShape(IPhysicsProxyBase * Proxy,int32 ShapeIdx)
```

AST · строки 249–258

```
251 Вызывает Add(Proxy)
252 Объявляет — FDirtyProxy& Dirty = DirtyProxyBuckets[(uint32)Proxy->GetType()].ProxiesData[(uint32)Proxy->GetDirtyIdx()];
253 Цикл — for(int32 NewShapeIdx = Dirty.ShapeDataIndices.Num(); NewShapeIdx <= ShapeIdx; ++NewShapeIdx)
255   Объявляет — const int32 ShapeDataIdx = ShapesData.Add(FShapeDirtyData(NewShapeIdx));
256   Вызывает Dirty.AddShape(ShapeDataIdx)
```

<a id="sym-1402081"></a>

## Chaos::FDirtySet::SetNumDirtyShapes

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosMarshallingManager.h, строка 260 · function

```
void Chaos::FDirtySet::SetNumDirtyShapes(IPhysicsProxyBase * Proxy,int32 NumShapes)
```

AST · строки 260–276

```
262 Вызывает Add(Proxy)
263 Объявляет — FDirtyProxy& Dirty = DirtyProxyBuckets[(uint32)Proxy->GetType()].ProxiesData[Proxy->GetDirtyIdx()];
265 Если (NumShapes < Dirty.ShapeDataIndices.Num())
267   Вызывает Dirty.ShapeDataIndices.SetNum(NumShapes)
268 Иначе
270   Цикл — for(int32 NewShapeIdx = Dirty.ShapeDataIndices.Num(); NewShapeIdx < NumShapes; ++NewShapeIdx)
272     Объявляет — const int32 ShapeDataIdx = ShapesData.Add(FShapeDirtyData(NewShapeIdx));
273     Вызывает Dirty.AddShape(ShapeDataIdx)
```

<a id="sym-1402082"></a>

## Chaos::FPushPhysicsData::Reset

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosMarshallingManager.h, строка 303 · prototype

```
void Chaos::FPushPhysicsData::Reset()
```

[Разбор связанной реализации](symbols-1395.md#sym-1394807)

<a id="sym-1402083"></a>

## Chaos::FPushPhysicsData::ResetForHistory

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosMarshallingManager.h, строка 304 · prototype

```
void Chaos::FPushPhysicsData::ResetForHistory()
```

[Разбор связанной реализации](symbols-1395.md#sym-1394808)

<a id="sym-1402084"></a>

## Chaos::FPushPhysicsData::ResetDirtyProxiesBuffer

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosMarshallingManager.h, строка 305 · prototype

```
void Chaos::FPushPhysicsData::ResetDirtyProxiesBuffer()
```

[Разбор связанной реализации](symbols-1395.md#sym-1394809)

<a id="sym-1402085"></a>

## Chaos::FPushPhysicsData::ClearAsyncInputs

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosMarshallingManager.h, строка 306 · prototype

```
void Chaos::FPushPhysicsData::ClearAsyncInputs()
```

[Разбор связанной реализации](symbols-1395.md#sym-1394811)

<a id="sym-1402086"></a>

## Chaos::FPushPhysicsData::ClearSimCommands

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosMarshallingManager.h, строка 307 · prototype

```
void Chaos::FPushPhysicsData::ClearSimCommands()
```

[Разбор связанной реализации](symbols-1395.md#sym-1394812)

<a id="sym-1402087"></a>

## Chaos::FPushPhysicsData::ClearAsyncInputForCallback

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosMarshallingManager.h, строка 308 · prototype

```
void Chaos::FPushPhysicsData::ClearAsyncInputForCallback(ISimCallbackObject * Callback)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394813)

<a id="sym-1402088"></a>

## Chaos::FPushPhysicsData::CopySubstepData

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosMarshallingManager.h, строка 309 · prototype

```
void Chaos::FPushPhysicsData::CopySubstepData(const FPushPhysicsData & FirstStepData)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394818)

<a id="sym-1402089"></a>

## Chaos::FChaosMarshallingManager::FChaosMarshallingManager

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosMarshallingManager.h, строка 317 · prototype

```
Chaos::FChaosMarshallingManager::FChaosMarshallingManager()
```

[Разбор связанной реализации](symbols-1395.md#sym-1394798)

<a id="sym-1402090"></a>

## Chaos::FChaosMarshallingManager::~FChaosMarshallingManager

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosMarshallingManager.h, строка 318 · prototype

```
Chaos::FChaosMarshallingManager::~FChaosMarshallingManager()
```

[Разбор связанной реализации](symbols-1395.md#sym-1394799)

<a id="sym-1402091"></a>

## Chaos::FChaosMarshallingManager::GetProducerData_External

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosMarshallingManager.h, строка 321 · function

```
FPushPhysicsData * Chaos::FChaosMarshallingManager::GetProducerData_External()
```

AST · строки 321–324

```
323 Возвращает ProducerData
```

<a id="sym-1402092"></a>

## Chaos::FChaosMarshallingManager::GetConsumerData_Internal

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosMarshallingManager.h, строка 327 · function

```
FPushPhysicsData * Chaos::FChaosMarshallingManager::GetConsumerData_Internal()
```

AST · строки 327–330

```
329 Возвращает ConsumerData
```

<a id="sym-1402093"></a>

## Chaos::FChaosMarshallingManager::SetConsumerData_Internal

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosMarshallingManager.h, строка 333 · function

```
void Chaos::FChaosMarshallingManager::SetConsumerData_Internal(FPushPhysicsData * InPushData)
```

Выполняет присваивание ConsumerData из InPushData. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 333–336

```
335 Записывает в ConsumerData значение InPushData
```

<a id="sym-1402094"></a>

## Chaos::FChaosMarshallingManager::AddDirtyProxy

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosMarshallingManager.h, строка 338 · function

```
void Chaos::FChaosMarshallingManager::AddDirtyProxy(IPhysicsProxyBase * ProxyBaseIn)
```

AST · строки 338–342

```
340 Вызывает UE_CHAOS_ASYNC_INITBODY_WRITESCOPELOCK(MarshallingManagerLock)
341 Вызывает ProducerData->DirtyProxiesDataBuffer.Add(ProxyBaseIn)
```

<a id="sym-1402095"></a>

## Chaos::FChaosMarshallingManager::RemoveDirtyProxy

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosMarshallingManager.h, строка 344 · function

```
void Chaos::FChaosMarshallingManager::RemoveDirtyProxy(IPhysicsProxyBase * ProxyBaseIn)
```

AST · строки 344–348

```
346 Вызывает UE_CHAOS_ASYNC_INITBODY_WRITESCOPELOCK(MarshallingManagerLock)
347 Вызывает ProducerData->DirtyProxiesDataBuffer.Remove(ProxyBaseIn)
```

<a id="sym-1402096"></a>

## Chaos::FChaosMarshallingManager::RemoveDirtyProxyFromHistory_Internal

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosMarshallingManager.h, строка 350 · function

```
void Chaos::FChaosMarshallingManager::RemoveDirtyProxyFromHistory_Internal(IPhysicsProxyBase * ProxyBaseIn)
```

AST · строки 350–367

```
353 Если (HistoryQueue_Internal.Num() > 0)
355   Если (ConsumerData)
358     Вызывает ConsumerData->DirtyProxiesDataBuffer.RemoveWithoutDirtyIdx(ProxyBaseIn, ConsumerData->DirtyPropertiesManager)
362   Перебор — for (FPushPhysicsData* PushDataHistoryEntry : HistoryQueue_Internal)
364     Вызывает PushDataHistoryEntry->DirtyProxiesDataBuffer.RemoveWithoutDirtyIdx(ProxyBaseIn, PushDataHistoryEntry->DirtyPropertiesManager)
```

<a id="sym-1402097"></a>

## Chaos::FChaosMarshallingManager::RemoveDirtyProxyIfNoShapesAreDirty

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosMarshallingManager.h, строка 369 · function

```
void Chaos::FChaosMarshallingManager::RemoveDirtyProxyIfNoShapesAreDirty(IPhysicsProxyBase * ProxyBaseIn)
```

AST · строки 369–373

```
371 Вызывает UE_CHAOS_ASYNC_INITBODY_WRITESCOPELOCK(MarshallingManagerLock)
372 Вызывает ProducerData->DirtyProxiesDataBuffer.RemoveIfNoShapesAreDirty(ProxyBaseIn)
```

<a id="sym-1402098"></a>

## Chaos::FChaosMarshallingManager::GetDirtyProxyBucketInfo_External

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosMarshallingManager.h, строка 375 · function

```
const FDirtyProxiesBucketInfo & Chaos::FChaosMarshallingManager::GetDirtyProxyBucketInfo_External()
```

Границы Ctags · строки 375–379

```
377 Вызывает ensureAlwaysMsgf(!Chaos::CVars::bEnableAsyncInitBody, TEXT("This method is not safe when p.Chaos.EnableAsyncInitBody is true"))
378 Возвращает ProducerData->DirtyProxiesDataBuffer.GetDirtyProxyBucketInfo()
```

<a id="sym-1402099"></a>

## Chaos::FChaosMarshallingManager::GetDirtyProxyBucketInfoNum_External

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosMarshallingManager.h, строка 381 · function

```
int32 Chaos::FChaosMarshallingManager::GetDirtyProxyBucketInfoNum_External(EPhysicsProxyType Type)
```

AST · строки 381–385

```
383 Вызывает UE_CHAOS_ASYNC_INITBODY_READSCOPELOCK(MarshallingManagerLock)
384 Возвращает ProducerData->DirtyProxiesDataBuffer.GetDirtyProxyBucketInfo().Num[(uint32)Type]
```

<a id="sym-1402100"></a>

## Chaos::FChaosMarshallingManager::AddDirtyProxiesUnsafe

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosMarshallingManager.h, строка 389 · function

```
void Chaos::FChaosMarshallingManager::AddDirtyProxiesUnsafe(TProxiesArray & ProxiesArray)
```

AST · строки 389–393

```
391 Вызывает UE_CHAOS_ASYNC_INITBODY_WRITESCOPELOCK(MarshallingManagerLock)
392 Вызывает ProducerData->DirtyProxiesDataBuffer.AddMultipleUnsafe(ProxiesArray)
```

<a id="sym-1402101"></a>

## Chaos::FChaosMarshallingManager::AddDirtyProxyShape

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosMarshallingManager.h, строка 395 · function

```
void Chaos::FChaosMarshallingManager::AddDirtyProxyShape(IPhysicsProxyBase * ProxyBaseIn,int32 ShapeIdx)
```

AST · строки 395–399

```
397 Вызывает UE_CHAOS_ASYNC_INITBODY_WRITESCOPELOCK(MarshallingManagerLock)
398 Вызывает ProducerData->DirtyProxiesDataBuffer.AddShape(ProxyBaseIn, ShapeIdx)
```

<a id="sym-1402102"></a>

## Chaos::FChaosMarshallingManager::SetNumDirtyShapes

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosMarshallingManager.h, строка 401 · function

```
void Chaos::FChaosMarshallingManager::SetNumDirtyShapes(IPhysicsProxyBase * Proxy,int32 NumShapes)
```

AST · строки 401–405

```
403 Вызывает UE_CHAOS_ASYNC_INITBODY_WRITESCOPELOCK(MarshallingManagerLock)
404 Вызывает ProducerData->DirtyProxiesDataBuffer.SetNumDirtyShapes(Proxy, NumShapes)
```

<a id="sym-1402103"></a>

## Chaos::FChaosMarshallingManager::RegisterSimCallbackObject_External

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosMarshallingManager.h, строка 407 · function

```
void Chaos::FChaosMarshallingManager::RegisterSimCallbackObject_External(ISimCallbackObject * SimCallbackObject)
```

AST · строки 407–411

```
409 Вызывает UE_CHAOS_ASYNC_INITBODY_WRITESCOPELOCK(MarshallingManagerLock)
410 Вызывает ProducerData->SimCallbackObjectsToAdd.Add(SimCallbackObject)
```

<a id="sym-1402104"></a>

## Chaos::FChaosMarshallingManager::RegisterSimCommand_External

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosMarshallingManager.h, строка 413 · function

```
void Chaos::FChaosMarshallingManager::RegisterSimCommand_External(FSimCallbackCommandObject * SimCommand)
```

AST · строки 413–417

```
415 Вызывает UE_CHAOS_ASYNC_INITBODY_WRITESCOPELOCK(MarshallingManagerLock)
416 Вызывает ProducerData->SimCommands.Add(SimCommand)
```

<a id="sym-1402105"></a>

## Chaos::FChaosMarshallingManager::EnqueueCommandScheduled_Internal

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosMarshallingManager.h, строка 419 · function

```
void Chaos::FChaosMarshallingManager::EnqueueCommandScheduled_Internal(FSimCallbackCommandObject * SimCommand)
```

Передаёт управление SimCommandsScheduled_Internal.Add с аргументами SimCommand. Сам вызов записан как отдельная инструкция.

AST · строки 419–422

```
421 Вызывает SimCommandsScheduled_Internal.Add(SimCommand)
```

<a id="sym-1402106"></a>

## Chaos::FChaosMarshallingManager::GetSimCommandsScheduled_Internal

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosMarshallingManager.h, строка 424 · function

```
TArray<FSimCallbackCommandObject * > & Chaos::FChaosMarshallingManager::GetSimCommandsScheduled_Internal()
```

Границы Ctags · строки 424–427

```
426 Возвращает SimCommandsScheduled_Internal
```

<a id="sym-1402107"></a>

## Chaos::FChaosMarshallingManager::UnregisterSimCallbackObject_External

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosMarshallingManager.h, строка 429 · function

```
void Chaos::FChaosMarshallingManager::UnregisterSimCallbackObject_External(ISimCallbackObject * SimCallbackObject)
```

AST · строки 429–434

```
431 Вызывает UE_CHAOS_ASYNC_INITBODY_WRITESCOPELOCK(MarshallingManagerLock)
432 Записывает в SimCallbackObject->bPendingDelete_External значение true
433 Вызывает ProducerData->SimCallbackObjectsToRemove.Add(SimCallbackObject)
```

<a id="sym-1402108"></a>

## Chaos::FChaosMarshallingManager::AddSimCallbackInputData_External

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosMarshallingManager.h, строка 436 · function

```
void Chaos::FChaosMarshallingManager::AddSimCallbackInputData_External(ISimCallbackObject * SimCallbackObject,FSimCallbackInput * InputData)
```

Передаёт управление ProducerData->SimCallbackInputs.Add с аргументами FSimCallbackInputAndObject{ SimCallbackObject, InputData }. Сам вызов записан как отдельная инструкция.

AST · строки 436–439

```
438 Вызывает ProducerData->SimCallbackInputs.Add(FSimCallbackInputAndObject{ SimCallbackObject, InputData })
```

<a id="sym-1402109"></a>

## Chaos::FChaosMarshallingManager::Step_External

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosMarshallingManager.h, строка 441 · prototype

```
void Chaos::FChaosMarshallingManager::Step_External(FReal ExternalDT,const int32 NumSteps=1,bool bSolverSubstepped=false)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394803)

Комментарий исходника

```
Step forward using the external delta time. Should only be called by external thread
```

<a id="sym-1402110"></a>

## Chaos::FChaosMarshallingManager::StepInternalTime_External

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosMarshallingManager.h, строка 444 · prototype

```
FPushPhysicsData * Chaos::FChaosMarshallingManager::StepInternalTime_External()
```

[Разбор связанной реализации](symbols-1395.md#sym-1394804)

Комментарий исходника

```
Step the internal time forward if possible
```

<a id="sym-1402111"></a>

## Chaos::FChaosMarshallingManager::FreeData_Internal

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosMarshallingManager.h, строка 447 · prototype

```
void Chaos::FChaosMarshallingManager::FreeData_Internal(FPushPhysicsData * PushData)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394805)

Комментарий исходника

```
Frees the push data back into the pool. Internal thread should call this when finished processing data
```

<a id="sym-1402112"></a>

## Chaos::FChaosMarshallingManager::FreeDataToHistory_Internal

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosMarshallingManager.h, строка 450 · prototype

```
void Chaos::FChaosMarshallingManager::FreeDataToHistory_Internal(FPushPhysicsData * PushData)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394814)

Комментарий исходника

```
May record data to history, or may free immediately depending on rewind needs. Either way you should assume data is gone after calling this
```

<a id="sym-1402113"></a>

## Chaos::FChaosMarshallingManager::FreePullData_External

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosMarshallingManager.h, строка 453 · prototype

```
void Chaos::FChaosMarshallingManager::FreePullData_External(FPullPhysicsData * PullData)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394806)

Комментарий исходника

```
Frees the pull data back into the pool. External thread should call this when finished processing data
```

<a id="sym-1402114"></a>

## Chaos::FChaosMarshallingManager::GetExternalTimestamp_External

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosMarshallingManager.h, строка 456 · function

```
int32 Chaos::FChaosMarshallingManager::GetExternalTimestamp_External() const
```

AST · строки 456–456

```
456 Возвращает ExternalTimestamp_External
```

<a id="sym-1402115"></a>

## Chaos::FChaosMarshallingManager::GetExternalTime_External

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosMarshallingManager.h, строка 459 · function

```
FReal Chaos::FChaosMarshallingManager::GetExternalTime_External() const
```

AST · строки 459–459

```
459 Возвращает ExternalTime_External
```

<a id="sym-1402116"></a>

## Chaos::FChaosMarshallingManager::GetInternalStep_External

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosMarshallingManager.h, строка 462 · function

```
int32 Chaos::FChaosMarshallingManager::GetInternalStep_External() const
```

AST · строки 462–462

```
462 Возвращает InternalStep_External
```

<a id="sym-1402117"></a>

## Chaos::FChaosMarshallingManager::SetTickDelay_External

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosMarshallingManager.h, строка 465 · function

```
void Chaos::FChaosMarshallingManager::SetTickDelay_External(int32 InDelay)
```

Выполняет присваивание Delay из InDelay. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 465–465

```
465 Записывает в Delay значение InDelay
```

<a id="sym-1402118"></a>

## Chaos::FChaosMarshallingManager::GetCurrentPullData_Internal

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosMarshallingManager.h, строка 468 · function

```
FPullPhysicsData * Chaos::FChaosMarshallingManager::GetCurrentPullData_Internal()
```

AST · строки 468–468

```
468 Возвращает CurPullData
```

<a id="sym-1402119"></a>

## Chaos::FChaosMarshallingManager::FinalizePullData_Internal

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosMarshallingManager.h, строка 471 · prototype

```
void Chaos::FChaosMarshallingManager::FinalizePullData_Internal(int32 LatestExternalTimestampConsumed,FReal SimStartTime,FReal DeltaTime)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394800)

Комментарий исходника

```
Hands pull data off to external thread
```

<a id="sym-1402120"></a>

## Chaos::FChaosMarshallingManager::PopPullData_External

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosMarshallingManager.h, строка 474 · function

```
FPullPhysicsData * Chaos::FChaosMarshallingManager::PopPullData_External()
```

AST · строки 474–479

```
476 Объявляет — FPullPhysicsData* Result = nullptr;
477 Вызывает PullDataQueue.Dequeue(Result)
478 Возвращает Result
```

<a id="sym-1402121"></a>

## Chaos::FChaosMarshallingManager::SetHistoryLength_Internal

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosMarshallingManager.h, строка 481 · prototype

```
void Chaos::FChaosMarshallingManager::SetHistoryLength_Internal(int32 InHistoryLength)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394815)

<a id="sym-1402122"></a>

## Chaos::FChaosMarshallingManager::StealHistory_Internal

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosMarshallingManager.h, строка 484 · prototype

```
TArray<FPushPhysicsData * > Chaos::FChaosMarshallingManager::StealHistory_Internal(int32 NumFrames)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394817)

Комментарий исходника

```
Returns the history buffer of the latest NumFrames. The history that comes before these frames is discarded
```

<a id="sym-1402123"></a>

## Chaos::FChaosMarshallingManager::DebugHistory_Internal

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosMarshallingManager.h, строка 487 · prototype

```
void Chaos::FChaosMarshallingManager::DebugHistory_Internal(int32 NumFrames)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394816)

Комментарий исходника

```
Debug and print the history buffer of the latest NumFrames.
```

<a id="sym-1402124"></a>

## Chaos::FChaosMarshallingManager::GetNumHistory_Internal

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosMarshallingManager.h, строка 490 · function

```
int32 Chaos::FChaosMarshallingManager::GetNumHistory_Internal() const
```

Возвращает результат HistoryQueue_Internal.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 490–490

```
490 Возвращает HistoryQueue_Internal.Num()
```

<a id="sym-1402125"></a>

## Chaos::FChaosMarshallingManager::GetMarshallingManagerLock

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosMarshallingManager.h, строка 493 · function

```
FRWLock & Chaos::FChaosMarshallingManager::GetMarshallingManagerLock()
```

Границы Ctags · строки 493–493

```
493 Возвращает MarshallingManagerLock
```

<a id="sym-1402126"></a>

## Chaos::FChaosMarshallingManager::PrepareExternalQueue_External

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosMarshallingManager.h, строка 520 · prototype

```
void Chaos::FChaosMarshallingManager::PrepareExternalQueue_External()
```

[Разбор связанной реализации](symbols-1395.md#sym-1394802)

<a id="sym-1402127"></a>

## Chaos::FChaosMarshallingManager::PreparePullData

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosMarshallingManager.h, строка 521 · prototype

```
void Chaos::FChaosMarshallingManager::PreparePullData()
```

[Разбор связанной реализации](symbols-1395.md#sym-1394801)

<a id="sym-1402128"></a>

## FChaosScopedDurationTimeLogger::FChaosScopedDurationTimeLogger

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosPerfTest.h, строка 22 · function

```
FChaosScopedDurationTimeLogger::FChaosScopedDurationTimeLogger(const TCHAR * InLabel)
```

AST · строки 22–29

```
23 Инициализирует — : Label(InLabel) , Device(GLog) , Accumulator(0.0) , Timer(Accumulator)
28 Вызывает Timer.Start()
```

<a id="sym-1402129"></a>

## FChaosScopedDurationTimeLogger::~FChaosScopedDurationTimeLogger

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosPerfTest.h, строка 31 · function

```
FChaosScopedDurationTimeLogger::~FChaosScopedDurationTimeLogger()
```

AST · строки 31–41

```
33 Объявляет — static const float Multipliers[static_cast<int>(EChaosPerfUnits::Num)] = { 1.f, 1000.f, 1000000.f };
34 Объявляет — static const TCHAR* Units[static_cast<int>(EChaosPerfUnits::Num)] = { TEXT("s"), TEXT("ms"), TEXT("us") };
35 Вызывает Timer.Stop()
36 Если (GlobalLabel)
39   Вызывает Device->Logf(TEXT("%s - %s: %f%s"), GlobalLabel, Label, Accumulator * Multipliers[static_cast<int>(GlobalUnits)], Units[static_cast<int>(GlobalUnits)])
```

<a id="sym-1402130"></a>

## FScopedChaosPerfTest::FScopedChaosPerfTest

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosPerfTest.h, строка 55 · function

```
FScopedChaosPerfTest::FScopedChaosPerfTest(const TCHAR * InLabel,EChaosPerfUnits Units)
```

AST · строки 55–59

```
57 Записывает в FChaosScopedDurationTimeLogger::GlobalLabel значение InLabel
58 Записывает в FChaosScopedDurationTimeLogger::GlobalUnits значение Units
```

<a id="sym-1402131"></a>

## FScopedChaosPerfTest::~FScopedChaosPerfTest

Source/Runtime/Experimental/Chaos/Public/Chaos/ChaosPerfTest.h, строка 60 · function

```
FScopedChaosPerfTest::~FScopedChaosPerfTest()
```

Выполняет присваивание FChaosScopedDurationTimeLogger::GlobalLabel из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 60–60

```
60 Записывает в FChaosScopedDurationTimeLogger::GlobalLabel значение nullptr
```

<a id="sym-1402132"></a>

## Chaos::FCharacterGroundConstraint::FCharacterGroundConstraint

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraint.h, строка 24 · prototype

```
Chaos::FCharacterGroundConstraint::FCharacterGroundConstraint()
```

[Разбор связанной реализации](symbols-1395.md#sym-1394821)

<a id="sym-1402133"></a>

## Chaos::FCharacterGroundConstraint::~FCharacterGroundConstraint

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraint.h, строка 25 · prototype

```
Chaos::FCharacterGroundConstraint::~FCharacterGroundConstraint()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1402134"></a>

## Chaos::FCharacterGroundConstraint::Init

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraint.h, строка 29 · prototype

```
void Chaos::FCharacterGroundConstraint::Init(FSingleParticlePhysicsProxy * InCharacterProxy)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394822)

Комментарий исходника

```
The constraint requires a character body, which is fixed, but the ground body is
optional and can be changed dynamically using SetGroundParticleProxy
```

<a id="sym-1402135"></a>

## Chaos::FCharacterGroundConstraint::GetCharacterParticleProxy

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraint.h, строка 34 · function

```
FSingleParticlePhysicsProxy * Chaos::FCharacterGroundConstraint::GetCharacterParticleProxy() const
```

AST · строки 34–37

```
36 Возвращает CharacterProxy.Read().ParticleProxy
```

<a id="sym-1402136"></a>

## Chaos::FCharacterGroundConstraint::GetGroundParticleProxy

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraint.h, строка 39 · function

```
FSingleParticlePhysicsProxy * Chaos::FCharacterGroundConstraint::GetGroundParticleProxy() const
```

AST · строки 39–42

```
41 Возвращает GroundProxy.Read().ParticleProxy
```

<a id="sym-1402137"></a>

## Chaos::FCharacterGroundConstraint::SetGroundParticleProxy

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraint.h, строка 44 · function

```
void Chaos::FCharacterGroundConstraint::SetGroundParticleProxy(FSingleParticlePhysicsProxy * InGroundProxy)
```

AST · строки 44–54

```
46 Вызывает GroundProxy.Modify(/*bInvalidate=*/true, DirtyFlags, Proxy, [InGroundProxy](FParticleProxyProperty& Data) { Data.ParticleProxy = InGroundProxy; })
50 Если (InGroundProxy)
52   Вызывает WakeGroundBody()
```

<a id="sym-1402138"></a>

## Chaos::FCharacterGroundConstraint::SetGroundParticleProxy::__anon4ddc6c100102

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraint.h, строка 47 · function

```
Chaos::FCharacterGroundConstraint::SetGroundParticleProxy::__anon4ddc6c100102(FParticleProxyProperty& Data)
```

Лямбда AST · строки 47–49

```
46 Захват лямбды — [InGroundProxy]
48 Записывает в Data.ParticleProxy значение InGroundProxy
```

<a id="sym-1402139"></a>

## Chaos::FCharacterGroundConstraint::SetGroundNormal

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraint.h, строка 61 · function

```
void Chaos::FCharacterGroundConstraint::SetGroundNormal(const FVec3 & Normal)
```

AST · строки 61–72

```
63 Объявляет — FVec3 Tmp = Normal;
64 Объявляет — FReal SizeSq = Tmp.SizeSquared();
65 Если (!FMath::IsNearlyEqual(SizeSq, FReal(1.0)))
67   Обновляет Tmp операцией *= с FMath::InvSqrt(SizeSq)
69 Вызывает ConstraintData.Modify(true, DirtyFlags, Proxy, [&Tmp](FCharacterGroundConstraintDynamicData& Data) { Data.GroundNormal = Tmp; })
```

<a id="sym-1402140"></a>

## Chaos::FCharacterGroundConstraint::SetGroundNormal::__anon4ddc6c100202

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraint.h, строка 69 · function

```
Chaos::FCharacterGroundConstraint::SetGroundNormal::__anon4ddc6c100202(FCharacterGroundConstraintDynamicData& Data)
```

Лямбда AST · строки 69–71

```
69 Захват лямбды — [&Tmp]
70 Записывает в Data.GroundNormal значение Tmp
```

<a id="sym-1402141"></a>

## Chaos::FCharacterGroundConstraint::GetGroundNormal

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraint.h, строка 73 · function

```
FVec3 Chaos::FCharacterGroundConstraint::GetGroundNormal() const
```

AST · строки 73–73

```
73 Возвращает ConstraintData.Read().GroundNormal
```

<a id="sym-1402142"></a>

## Chaos::FCharacterGroundConstraint::SetVerticalAxis

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraint.h, строка 77 · function

```
void Chaos::FCharacterGroundConstraint::SetVerticalAxis(const FVec3 & Axis)
```

AST · строки 77–88

```
79 Объявляет — FVec3 Tmp = Axis;
80 Объявляет — FReal SizeSq = Tmp.SizeSquared();
81 Если (!FMath::IsNearlyEqual(SizeSq, FReal(1.0)))
83   Обновляет Tmp операцией *= с FMath::InvSqrt(SizeSq)
85 Вызывает ConstraintSettings.Modify(true, DirtyFlags, Proxy, [&Tmp](FCharacterGroundConstraintSettings& Data) { Data.VerticalAxis = Tmp; })
```

<a id="sym-1402143"></a>

## Chaos::FCharacterGroundConstraint::SetVerticalAxis::__anon4ddc6c100302

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraint.h, строка 85 · function

```
Chaos::FCharacterGroundConstraint::SetVerticalAxis::__anon4ddc6c100302(FCharacterGroundConstraintSettings& Data)
```

Лямбда AST · строки 85–87

```
85 Захват лямбды — [&Tmp]
86 Записывает в Data.VerticalAxis значение Tmp
```

<a id="sym-1402144"></a>

## Chaos::FCharacterGroundConstraint::GetVerticalAxis

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraint.h, строка 89 · function

```
FVec3 Chaos::FCharacterGroundConstraint::GetVerticalAxis() const
```

AST · строки 89–89

```
89 Возвращает ConstraintSettings.Read().VerticalAxis
```

<a id="sym-1402145"></a>

## Chaos::FCharacterGroundConstraint::SetGroundDistance

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraint.h, строка 95 · function

```
void Chaos::FCharacterGroundConstraint::SetGroundDistance(const FReal & Value)
```

AST · строки 95–101

```
97 Вызывает ConstraintData.Modify(true, DirtyFlags, Proxy, [&Value](FCharacterGroundConstraintDynamicData& Data) { Data.GroundDistance = Value > FReal(0.0) ? Value : FReal(0.0); })
100 Вызывает WakeCharacterBody()
```

<a id="sym-1402146"></a>

## Chaos::FCharacterGroundConstraint::SetGroundDistance::__anon4ddc6c100402

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraint.h, строка 97 · function

```
Chaos::FCharacterGroundConstraint::SetGroundDistance::__anon4ddc6c100402(FCharacterGroundConstraintDynamicData& Data)
```

Лямбда AST · строки 97–99

```
97 Захват лямбды — [&Value]
98 Записывает в Data.GroundDistance значение Value > FReal(0.0) ? Value : FReal(0.0)
```

<a id="sym-1402147"></a>

## Chaos::FCharacterGroundConstraint::GetGroundDistance

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraint.h, строка 102 · function

```
FReal Chaos::FCharacterGroundConstraint::GetGroundDistance() const
```

AST · строки 102–102

```
102 Возвращает ConstraintData.Read().GroundDistance
```

<a id="sym-1402148"></a>

## Chaos::FCharacterGroundConstraint::SetTargetHeight

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraint.h, строка 108 · function

```
void Chaos::FCharacterGroundConstraint::SetTargetHeight(const FReal & Value)
```

AST · строки 108–113

```
110 Вызывает ConstraintSettings.Modify(true, DirtyFlags, Proxy, [&Value](FCharacterGroundConstraintSettings& Data) { Data.TargetHeight = Value > FReal(0.0) ? Value : FReal(0.0); })
```

<a id="sym-1402149"></a>

## Chaos::FCharacterGroundConstraint::SetTargetHeight::__anon4ddc6c100502

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraint.h, строка 110 · function

```
Chaos::FCharacterGroundConstraint::SetTargetHeight::__anon4ddc6c100502(FCharacterGroundConstraintSettings& Data)
```

Лямбда AST · строки 110–112

```
110 Захват лямбды — [&Value]
111 Записывает в Data.TargetHeight значение Value > FReal(0.0) ? Value : FReal(0.0)
```

<a id="sym-1402150"></a>

## Chaos::FCharacterGroundConstraint::GetTargetHeight

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraint.h, строка 114 · function

```
FReal Chaos::FCharacterGroundConstraint::GetTargetHeight() const
```

AST · строки 114–114

```
114 Возвращает ConstraintSettings.Read().TargetHeight
```

<a id="sym-1402151"></a>

## Chaos::FCharacterGroundConstraint::SetDampingFactor

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraint.h, строка 121 · function

```
void Chaos::FCharacterGroundConstraint::SetDampingFactor(const FReal & Value)
```

AST · строки 121–126

```
123 Вызывает ConstraintSettings.Modify(true, DirtyFlags, Proxy, [&Value](FCharacterGroundConstraintSettings& Data) { Data.DampingFactor = Value > FReal(0.0) ? Value : FReal(0.0); })
```

<a id="sym-1402152"></a>

## Chaos::FCharacterGroundConstraint::SetDampingFactor::__anon4ddc6c100602

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraint.h, строка 123 · function

```
Chaos::FCharacterGroundConstraint::SetDampingFactor::__anon4ddc6c100602(FCharacterGroundConstraintSettings& Data)
```

Лямбда AST · строки 123–125

```
123 Захват лямбды — [&Value]
124 Записывает в Data.DampingFactor значение Value > FReal(0.0) ? Value : FReal(0.0)
```

<a id="sym-1402153"></a>

## Chaos::FCharacterGroundConstraint::GetDampingFactor

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraint.h, строка 127 · function

```
FReal Chaos::FCharacterGroundConstraint::GetDampingFactor() const
```

AST · строки 127–127

```
127 Возвращает ConstraintSettings.Read().DampingFactor
```

<a id="sym-1402154"></a>

## Chaos::FCharacterGroundConstraint::SetMotionTargetMassBias

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraint.h, строка 133 · function

```
void Chaos::FCharacterGroundConstraint::SetMotionTargetMassBias(const FReal & Value)
```

AST · строки 133–138

```
135 Вызывает ConstraintSettings.Modify(true, DirtyFlags, Proxy, [&Value](FCharacterGroundConstraintSettings& Data) { Data.MotionTargetMassBias = FMath::Clamp(Value, 0.0, 1.0); })
```

<a id="sym-1402155"></a>

## Chaos::FCharacterGroundConstraint::SetMotionTargetMassBias::__anon4ddc6c100702

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraint.h, строка 135 · function

```
Chaos::FCharacterGroundConstraint::SetMotionTargetMassBias::__anon4ddc6c100702(FCharacterGroundConstraintSettings& Data)
```

Лямбда AST · строки 135–137

```
135 Захват лямбды — [&Value]
136 Записывает в Data.MotionTargetMassBias значение FMath::Clamp(Value, 0.0, 1.0)
```

<a id="sym-1402156"></a>

## Chaos::FCharacterGroundConstraint::GetMotionTargetMassBias

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraint.h, строка 139 · function

```
FReal Chaos::FCharacterGroundConstraint::GetMotionTargetMassBias() const
```

AST · строки 139–139

```
139 Возвращает ConstraintSettings.Read().MotionTargetMassBias
```

<a id="sym-1402157"></a>

## Chaos::FCharacterGroundConstraint::SetRadialForceMotionTargetScaling

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraint.h, строка 145 · function

```
void Chaos::FCharacterGroundConstraint::SetRadialForceMotionTargetScaling(const FReal & Value)
```

AST · строки 145–150

```
147 Вызывает ConstraintSettings.Modify(true, DirtyFlags, Proxy, [&Value](FCharacterGroundConstraintSettings& Data) { Data.RadialForceMotionTargetScaling = FMath::Clamp(Value, 0.0, 1.0); })
```

<a id="sym-1402158"></a>

## Chaos::FCharacterGroundConstraint::SetRadialForceMotionTargetScaling::__anon4ddc6c100802

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraint.h, строка 147 · function

```
Chaos::FCharacterGroundConstraint::SetRadialForceMotionTargetScaling::__anon4ddc6c100802(FCharacterGroundConstraintSettings& Data)
```

Лямбда AST · строки 147–149

```
147 Захват лямбды — [&Value]
148 Записывает в Data.RadialForceMotionTargetScaling значение FMath::Clamp(Value, 0.0, 1.0)
```

<a id="sym-1402159"></a>

## Chaos::FCharacterGroundConstraint::GetRadialForceMotionTargetScaling

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraint.h, строка 151 · function

```
FReal Chaos::FCharacterGroundConstraint::GetRadialForceMotionTargetScaling() const
```

AST · строки 151–151

```
151 Возвращает ConstraintSettings.Read().RadialForceMotionTargetScaling
```

<a id="sym-1402160"></a>

## Chaos::FCharacterGroundConstraint::SetAssumedOnGroundHeight

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraint.h, строка 159 · function

```
void Chaos::FCharacterGroundConstraint::SetAssumedOnGroundHeight(const FReal & Value)
```

AST · строки 159–164

```
161 Вызывает ConstraintSettings.Modify(true, DirtyFlags, Proxy, [&Value](FCharacterGroundConstraintSettings& Data) { Data.AssumedOnGroundHeight = Value > FReal(0.0) ? Value : FReal(0.0); })
```

<a id="sym-1402161"></a>

## Chaos::FCharacterGroundConstraint::SetAssumedOnGroundHeight::__anon4ddc6c100902

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraint.h, строка 161 · function

```
Chaos::FCharacterGroundConstraint::SetAssumedOnGroundHeight::__anon4ddc6c100902(FCharacterGroundConstraintSettings& Data)
```

Лямбда AST · строки 161–163

```
161 Захват лямбды — [&Value]
162 Записывает в Data.AssumedOnGroundHeight значение Value > FReal(0.0) ? Value : FReal(0.0)
```

<a id="sym-1402162"></a>

## Chaos::FCharacterGroundConstraint::GetAssumedOnGroundHeight

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraint.h, строка 165 · function

```
FReal Chaos::FCharacterGroundConstraint::GetAssumedOnGroundHeight() const
```

AST · строки 165–165

```
165 Возвращает ConstraintSettings.Read().AssumedOnGroundHeight
```

<a id="sym-1402163"></a>

## Chaos::FCharacterGroundConstraint::SetMaxWalkableSlopeAngle

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraint.h, строка 171 · function

```
void Chaos::FCharacterGroundConstraint::SetMaxWalkableSlopeAngle(const FReal & Value)
```

AST · строки 171–177

```
173 Вызывает ConstraintSettings.Modify(true, DirtyFlags, Proxy, [&Value](FCharacterGroundConstraintSettings& Data) { FReal Angle = FMath::Clamp(Value, 0.0, UE_HALF_PI); Data.CosMaxWalkableSlopeAngle = FMath::Cos(Angle); })
```

<a id="sym-1402164"></a>

## Chaos::FCharacterGroundConstraint::SetMaxWalkableSlopeAngle::__anon4ddc6c100a02

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraint.h, строка 173 · function

```
Chaos::FCharacterGroundConstraint::SetMaxWalkableSlopeAngle::__anon4ddc6c100a02(FCharacterGroundConstraintSettings& Data)
```

Лямбда AST · строки 173–176

```
173 Захват лямбды — [&Value]
174 Объявляет — FReal Angle = FMath::Clamp(Value, 0.0, UE_HALF_PI);
175 Записывает в Data.CosMaxWalkableSlopeAngle значение FMath::Cos(Angle)
```

<a id="sym-1402165"></a>

## Chaos::FCharacterGroundConstraint::GetMaxWalkableSlopeAngle

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraint.h, строка 178 · function

```
FReal Chaos::FCharacterGroundConstraint::GetMaxWalkableSlopeAngle() const
```

AST · строки 178–178

```
178 Возвращает FMath::Acos(ConstraintSettings.Read().CosMaxWalkableSlopeAngle)
```

<a id="sym-1402166"></a>

## Chaos::FCharacterGroundConstraint::SetCosMaxWalkableSlopeAngle

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraint.h, строка 180 · function

```
void Chaos::FCharacterGroundConstraint::SetCosMaxWalkableSlopeAngle(const FReal & Value)
```

AST · строки 180–186

```
182 Вызывает ConstraintSettings.Modify(true, DirtyFlags, Proxy, [&Value](FCharacterGroundConstraintSettings& Data) { FReal CosAngle = FMath::Clamp(Value, -1.0, 1.0); Data.CosMaxWalkableSlopeAngle = CosAngle; })
```

<a id="sym-1402167"></a>

## Chaos::FCharacterGroundConstraint::SetCosMaxWalkableSlopeAngle::__anon4ddc6c100b02

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraint.h, строка 182 · function

```
Chaos::FCharacterGroundConstraint::SetCosMaxWalkableSlopeAngle::__anon4ddc6c100b02(FCharacterGroundConstraintSettings& Data)
```

Лямбда AST · строки 182–185

```
182 Захват лямбды — [&Value]
183 Объявляет — FReal CosAngle = FMath::Clamp(Value, -1.0, 1.0);
184 Записывает в Data.CosMaxWalkableSlopeAngle значение CosAngle
```

<a id="sym-1402168"></a>

## Chaos::FCharacterGroundConstraint::GetCosMaxWalkableSlopeAngle

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraint.h, строка 187 · function

```
FReal Chaos::FCharacterGroundConstraint::GetCosMaxWalkableSlopeAngle() const
```

AST · строки 187–187

```
187 Возвращает ConstraintSettings.Read().CosMaxWalkableSlopeAngle
```

<a id="sym-1402169"></a>

## Chaos::FCharacterGroundConstraint::SetTargetDeltaPosition

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraint.h, строка 198 · function

```
void Chaos::FCharacterGroundConstraint::SetTargetDeltaPosition(const FVec3 & Value)
```

AST · строки 198–204

```
200 Вызывает ConstraintData.Modify(true, DirtyFlags, Proxy, [&Value](FCharacterGroundConstraintDynamicData& Data) { Data.TargetDeltaPosition = Value; })
203 Вызывает WakeCharacterBody()
```

<a id="sym-1402170"></a>

## Chaos::FCharacterGroundConstraint::SetTargetDeltaPosition::__anon4ddc6c100c02

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraint.h, строка 200 · function

```
Chaos::FCharacterGroundConstraint::SetTargetDeltaPosition::__anon4ddc6c100c02(FCharacterGroundConstraintDynamicData& Data)
```

Лямбда AST · строки 200–202

```
200 Захват лямбды — [&Value]
201 Записывает в Data.TargetDeltaPosition значение Value
```

<a id="sym-1402171"></a>

## Chaos::FCharacterGroundConstraint::GetTargetDeltaPosition

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraint.h, строка 205 · function

```
FVec3 Chaos::FCharacterGroundConstraint::GetTargetDeltaPosition() const
```

AST · строки 205–205

```
205 Возвращает ConstraintData.Read().TargetDeltaPosition
```

<a id="sym-1402172"></a>

## Chaos::FCharacterGroundConstraint::SetTargetDeltaFacing

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraint.h, строка 215 · function

```
void Chaos::FCharacterGroundConstraint::SetTargetDeltaFacing(const FReal & Value)
```

AST · строки 215–221

```
217 Вызывает ConstraintData.Modify(true, DirtyFlags, Proxy, [&Value](FCharacterGroundConstraintDynamicData& Data) { Data.TargetDeltaFacing = Value; })
220 Вызывает WakeCharacterBody()
```

<a id="sym-1402173"></a>

## Chaos::FCharacterGroundConstraint::SetTargetDeltaFacing::__anon4ddc6c100d02

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraint.h, строка 217 · function

```
Chaos::FCharacterGroundConstraint::SetTargetDeltaFacing::__anon4ddc6c100d02(FCharacterGroundConstraintDynamicData& Data)
```

Лямбда AST · строки 217–219

```
217 Захват лямбды — [&Value]
218 Записывает в Data.TargetDeltaFacing значение Value
```

<a id="sym-1402174"></a>

## Chaos::FCharacterGroundConstraint::GetTargetDeltaFacing

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraint.h, строка 222 · function

```
FReal Chaos::FCharacterGroundConstraint::GetTargetDeltaFacing() const
```

AST · строки 222–222

```
222 Возвращает ConstraintData.Read().TargetDeltaFacing
```

<a id="sym-1402175"></a>

## Chaos::FCharacterGroundConstraint::SetMotionTarget

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraint.h, строка 226 · function

```
void Chaos::FCharacterGroundConstraint::SetMotionTarget(const FVector & TargetDeltaPosition,const FReal & TargetDeltaFacing)
```

AST · строки 226–233

```
228 Вызывает ConstraintData.Modify(true, DirtyFlags, Proxy, [&TargetDeltaPosition, &TargetDeltaFacing](FCharacterGroundConstraintDynamicData& Data) { Data.TargetDeltaPosition = TargetDeltaPosition; Data.TargetDeltaFacing = TargetDeltaFacing; })
232 Вызывает WakeCharacterBody()
```

<a id="sym-1402176"></a>

## Chaos::FCharacterGroundConstraint::SetMotionTarget::__anon4ddc6c100e02

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraint.h, строка 228 · function

```
Chaos::FCharacterGroundConstraint::SetMotionTarget::__anon4ddc6c100e02(FCharacterGroundConstraintDynamicData& Data)
```

Лямбда AST · строки 228–231

```
228 Захват лямбды — [&TargetDeltaPosition, &TargetDeltaFacing]
229 Записывает в Data.TargetDeltaPosition значение TargetDeltaPosition
230 Записывает в Data.TargetDeltaFacing значение TargetDeltaFacing
```

<a id="sym-1402177"></a>

## Chaos::FCharacterGroundConstraint::SetRadialForceLimit

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraint.h, строка 238 · function

```
void Chaos::FCharacterGroundConstraint::SetRadialForceLimit(const FReal & Value)
```

AST · строки 238–243

```
240 Вызывает ConstraintSettings.Modify(true, DirtyFlags, Proxy, [&Value](FCharacterGroundConstraintSettings& Data) { Data.RadialForceLimit = Value > FReal(0.0) ? Value : FReal(0.0); })
```

<a id="sym-1402178"></a>

## Chaos::FCharacterGroundConstraint::SetRadialForceLimit::__anon4ddc6c100f02

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraint.h, строка 240 · function

```
Chaos::FCharacterGroundConstraint::SetRadialForceLimit::__anon4ddc6c100f02(FCharacterGroundConstraintSettings& Data)
```

Лямбда AST · строки 240–242

```
240 Захват лямбды — [&Value]
241 Записывает в Data.RadialForceLimit значение Value > FReal(0.0) ? Value : FReal(0.0)
```

<a id="sym-1402179"></a>

## Chaos::FCharacterGroundConstraint::GetRadialForceLimit

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraint.h, строка 244 · function

```
FReal Chaos::FCharacterGroundConstraint::GetRadialForceLimit() const
```

AST · строки 244–244

```
244 Возвращает ConstraintSettings.Read().RadialForceLimit
```

<a id="sym-1402180"></a>

## Chaos::FCharacterGroundConstraint::SetFrictionForceLimit

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraint.h, строка 249 · function

```
void Chaos::FCharacterGroundConstraint::SetFrictionForceLimit(const FReal & Value)
```

AST · строки 249–254

```
251 Вызывает ConstraintSettings.Modify(true, DirtyFlags, Proxy, [&Value](FCharacterGroundConstraintSettings& Data) { Data.FrictionForceLimit = Value > FReal(0.0) ? Value : FReal(0.0); })
```

<a id="sym-1402181"></a>

## Chaos::FCharacterGroundConstraint::SetFrictionForceLimit::__anon4ddc6c101002

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraint.h, строка 251 · function

```
Chaos::FCharacterGroundConstraint::SetFrictionForceLimit::__anon4ddc6c101002(FCharacterGroundConstraintSettings& Data)
```

Лямбда AST · строки 251–253

```
251 Захват лямбды — [&Value]
252 Записывает в Data.FrictionForceLimit значение Value > FReal(0.0) ? Value : FReal(0.0)
```

<a id="sym-1402182"></a>

## Chaos::FCharacterGroundConstraint::GetFrictionForceLimit

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraint.h, строка 255 · function

```
FReal Chaos::FCharacterGroundConstraint::GetFrictionForceLimit() const
```

AST · строки 255–255

```
255 Возвращает ConstraintSettings.Read().FrictionForceLimit
```

<a id="sym-1402183"></a>

## Chaos::FCharacterGroundConstraint::SetTwistTorqueLimit

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraint.h, строка 260 · function

```
void Chaos::FCharacterGroundConstraint::SetTwistTorqueLimit(const FReal & Value)
```

AST · строки 260–265

```
262 Вызывает ConstraintSettings.Modify(true, DirtyFlags, Proxy, [&Value](FCharacterGroundConstraintSettings& Data) { Data.TwistTorqueLimit = Value > FReal(0.0) ? Value : FReal(0.0); })
```

<a id="sym-1402184"></a>

## Chaos::FCharacterGroundConstraint::SetTwistTorqueLimit::__anon4ddc6c101102

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraint.h, строка 262 · function

```
Chaos::FCharacterGroundConstraint::SetTwistTorqueLimit::__anon4ddc6c101102(FCharacterGroundConstraintSettings& Data)
```

Лямбда AST · строки 262–264

```
262 Захват лямбды — [&Value]
263 Записывает в Data.TwistTorqueLimit значение Value > FReal(0.0) ? Value : FReal(0.0)
```

<a id="sym-1402185"></a>

## Chaos::FCharacterGroundConstraint::GetTwistTorqueLimit

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraint.h, строка 266 · function

```
FReal Chaos::FCharacterGroundConstraint::GetTwistTorqueLimit() const
```

AST · строки 266–266

```
266 Возвращает ConstraintSettings.Read().TwistTorqueLimit
```

<a id="sym-1402186"></a>

## Chaos::FCharacterGroundConstraint::SetSwingTorqueLimit

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraint.h, строка 270 · function

```
void Chaos::FCharacterGroundConstraint::SetSwingTorqueLimit(const FReal & Value)
```

AST · строки 270–275

```
272 Вызывает ConstraintSettings.Modify(true, DirtyFlags, Proxy, [&Value](FCharacterGroundConstraintSettings& Data) { Data.SwingTorqueLimit = Value > FReal(0.0) ? Value : FReal(0.0); })
```

<a id="sym-1402187"></a>

## Chaos::FCharacterGroundConstraint::SetSwingTorqueLimit::__anon4ddc6c101202

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraint.h, строка 272 · function

```
Chaos::FCharacterGroundConstraint::SetSwingTorqueLimit::__anon4ddc6c101202(FCharacterGroundConstraintSettings& Data)
```

Лямбда AST · строки 272–274

```
272 Захват лямбды — [&Value]
273 Записывает в Data.SwingTorqueLimit значение Value > FReal(0.0) ? Value : FReal(0.0)
```

<a id="sym-1402188"></a>

## Chaos::FCharacterGroundConstraint::GetSwingTorqueLimit

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraint.h, строка 276 · function

```
FReal Chaos::FCharacterGroundConstraint::GetSwingTorqueLimit() const
```

AST · строки 276–276

```
276 Возвращает ConstraintSettings.Read().SwingTorqueLimit
```

<a id="sym-1402189"></a>

## Chaos::FCharacterGroundConstraint::SetUserData

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraint.h, строка 278 · function

```
void Chaos::FCharacterGroundConstraint::SetUserData(void * Value)
```

AST · строки 278–283

```
280 Вызывает ConstraintSettings.Modify(true, DirtyFlags, Proxy, [&Value](FCharacterGroundConstraintSettings& Data) { Data.UserData = Value; })
```

<a id="sym-1402190"></a>

## Chaos::FCharacterGroundConstraint::SetUserData::__anon4ddc6c101302

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraint.h, строка 280 · function

```
Chaos::FCharacterGroundConstraint::SetUserData::__anon4ddc6c101302(FCharacterGroundConstraintSettings& Data)
```

Лямбда AST · строки 280–282

```
280 Захват лямбды — [&Value]
281 Записывает в Data.UserData значение Value
```

<a id="sym-1402191"></a>

## Chaos::FCharacterGroundConstraint::GetUserData

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraint.h, строка 284 · function

```
void * Chaos::FCharacterGroundConstraint::GetUserData() const
```

AST · строки 284–284

```
284 Возвращает ConstraintSettings.Read().UserData
```

<a id="sym-1402192"></a>

## Chaos::FCharacterGroundConstraint::SetMaxCharacterGroundMassRatio

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraint.h, строка 291 · function

```
void Chaos::FCharacterGroundConstraint::SetMaxCharacterGroundMassRatio(const FReal & Value)
```

AST · строки 291–296

```
293 Вызывает ConstraintSettings.Modify(true, DirtyFlags, Proxy, [&Value](FCharacterGroundConstraintSettings& Data) { Data.MaxCharacterGroundMassRatio = Value; })
```

<a id="sym-1402193"></a>

## Chaos::FCharacterGroundConstraint::SetMaxCharacterGroundMassRatio::__anon4ddc6c101402

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraint.h, строка 293 · function

```
Chaos::FCharacterGroundConstraint::SetMaxCharacterGroundMassRatio::__anon4ddc6c101402(FCharacterGroundConstraintSettings& Data)
```

Лямбда AST · строки 293–295

```
293 Захват лямбды — [&Value]
294 Записывает в Data.MaxCharacterGroundMassRatio значение Value
```

<a id="sym-1402194"></a>

## Chaos::FCharacterGroundConstraint::GetMaxCharacterGroundMassRatio

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraint.h, строка 297 · function

```
FReal Chaos::FCharacterGroundConstraint::GetMaxCharacterGroundMassRatio() const
```

AST · строки 297–297

```
297 Возвращает ConstraintSettings.Read().MaxCharacterGroundMassRatio
```

<a id="sym-1402195"></a>

## Chaos::FCharacterGroundConstraint::GetSolverAppliedForce

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraint.h, строка 303 · function

```
FVector Chaos::FCharacterGroundConstraint::GetSolverAppliedForce() const
```

AST · строки 303–303

```
303 Возвращает SolverAppliedForce
```

<a id="sym-1402196"></a>

## Chaos::FCharacterGroundConstraint::GetSolverAppliedTorque

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraint.h, строка 306 · function

```
FVector Chaos::FCharacterGroundConstraint::GetSolverAppliedTorque() const
```

AST · строки 306–306

```
306 Возвращает SolverAppliedTorque
```

<a id="sym-1402197"></a>

## Chaos::FCharacterGroundConstraint::WakeCharacterBody

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraint.h, строка 309 · function

```
void Chaos::FCharacterGroundConstraint::WakeCharacterBody()
```

AST · строки 309–319

```
311 Если (FSingleParticlePhysicsProxy* Character = CharacterProxy.Read().ParticleProxy)
313   Объявляет — FRigidBodyHandle_External& Body = Character->GetGameThreadAPI();
314   Если (Body.ObjectState() == EObjectStateType::Sleeping)
316     Вызывает Body.SetObjectState(EObjectStateType::Dynamic)
```

<a id="sym-1402198"></a>

## Chaos::FCharacterGroundConstraint::WakeGroundBody

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraint.h, строка 321 · function

```
void Chaos::FCharacterGroundConstraint::WakeGroundBody()
```

AST · строки 321–331

```
323 Если (FSingleParticlePhysicsProxy* Ground = GroundProxy.Read().ParticleProxy)
325   Объявляет — FRigidBodyHandle_External& Body = Ground->GetGameThreadAPI();
326   Если (Body.ObjectState() == EObjectStateType::Sleeping)
328     Вызывает Body.SetObjectState(EObjectStateType::Dynamic)
```

<a id="sym-1402199"></a>

## Chaos::FCharacterGroundConstraint::SyncRemoteDataImp

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraint.h, строка 335 · prototype

```
void Chaos::FCharacterGroundConstraint::SyncRemoteDataImp(FDirtyPropertiesManager & Manager,int32 DataIdx,FDirtyChaosProperties & RemoteData)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394824)

Комментарий исходника

```

FConstraintBase implementation
```

<a id="sym-1402200"></a>

## Chaos::FCharacterGroundConstraintHandle::FCharacterGroundConstraintHandle

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraintContainer.h, строка 40 · function

```
Chaos::FCharacterGroundConstraintHandle::FCharacterGroundConstraintHandle()
```

AST · строки 40–43

```
41 Инициализирует — : TIntrusiveConstraintHandle<FCharacterGroundConstraintHandle>()
42 Пустое тело функции.
```

<a id="sym-1402201"></a>

## Chaos::FCharacterGroundConstraintHandle::StaticType

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraintContainer.h, строка 45 · function

```
const FConstraintHandleTypeID & Chaos::FCharacterGroundConstraintHandle::StaticType()
```

Границы Ctags · строки 45–49

```
47 Объявляет — static FConstraintHandleTypeID STypeID(TEXT("FCharacterGroundConstraintHandle"), &FIndexedConstraintHandle::StaticType());
48 Возвращает STypeID
```

<a id="sym-1402202"></a>

## Chaos::FCharacterGroundConstraintHandle::GetSyncState

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraintContainer.h, строка 51 · function

```
ESyncState Chaos::FCharacterGroundConstraintHandle::GetSyncState() const
```

AST · строки 51–51

```
51 Возвращает SyncState
```

<a id="sym-1402203"></a>

## Chaos::FCharacterGroundConstraintHandle::SetSyncState

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraintContainer.h, строка 52 · function

```
void Chaos::FCharacterGroundConstraintHandle::SetSyncState(ESyncState InSyncState)
```

Выполняет присваивание SyncState из InSyncState. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 52–52

```
52 Записывает в SyncState значение InSyncState
```

<a id="sym-1402204"></a>

## Chaos::FCharacterGroundConstraintHandle::GetResimType

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraintContainer.h, строка 54 · function

```
EResimType Chaos::FCharacterGroundConstraintHandle::GetResimType() const
```

AST · строки 54–54

```
54 Возвращает ResimType
```

<a id="sym-1402205"></a>

## Chaos::FCharacterGroundConstraintHandle::GetEnabledDuringResim

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraintContainer.h, строка 55 · function

```
bool Chaos::FCharacterGroundConstraintHandle::GetEnabledDuringResim() const
```

AST · строки 55–55

```
55 Возвращает bEnabledDuringResim
```

<a id="sym-1402206"></a>

## Chaos::FCharacterGroundConstraintHandle::SetEnabledDuringResim

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraintContainer.h, строка 56 · function

```
void Chaos::FCharacterGroundConstraintHandle::SetEnabledDuringResim(bool bEnabled)
```

Выполняет присваивание bEnabledDuringResim из bEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 56–56

```
56 Записывает в bEnabledDuringResim значение bEnabled
```

<a id="sym-1402207"></a>

## Chaos::FCharacterGroundConstraintHandle::SetEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraintContainer.h, строка 58 · function

```
void Chaos::FCharacterGroundConstraintHandle::SetEnabled(bool InEnabled)
```

AST · строки 58–58

```
58 Записывает в bDisabled значение !InEnabled
```

<a id="sym-1402208"></a>

## Chaos::FCharacterGroundConstraintHandle::IsEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraintContainer.h, строка 59 · function

```
bool Chaos::FCharacterGroundConstraintHandle::IsEnabled() const
```

Возвращает результат применения оператора ! к bDisabled.

AST · строки 59–59

```
59 Возвращает !bDisabled
```

<a id="sym-1402209"></a>

## Chaos::FCharacterGroundConstraintHandle::GetSettings

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraintContainer.h, строка 63 · function

```
const FCharacterGroundConstraintSettings & Chaos::FCharacterGroundConstraintHandle::GetSettings() const
```

Границы Ctags · строки 63–63

```
63 Возвращает Settings
```

<a id="sym-1402210"></a>

## Chaos::FCharacterGroundConstraintHandle::GetData

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraintContainer.h, строка 64 · function

```
const FCharacterGroundConstraintDynamicData & Chaos::FCharacterGroundConstraintHandle::GetData() const
```

Границы Ctags · строки 64–64

```
64 Возвращает Data
```

<a id="sym-1402211"></a>

## Chaos::FCharacterGroundConstraintHandle::SetData

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraintContainer.h, строка 66 · function

```
void Chaos::FCharacterGroundConstraintHandle::SetData(const FCharacterGroundConstraintDynamicData & InData)
```

AST · строки 66–99

```
68 Если (!CharacterParticle || bDisabled)
70   Завершает вызов без значения
73 Записывает в Data значение InData
75 Объявляет — FVec3 NewLocalCharacterPosition = ComputeLocalCharacterPosition();
80 Объявляет — const float InputMovementThresholdSq = CVars::Chaos_CharacterGroundConstraint_InputMovementThreshold * CVars::Chaos_CharacterGroundConstraint_InputMovementThreshold;
81 Объявляет — const float MovementThresholdSq = CVars::Chaos_CharacterGroundConstraint_ExternalMovementThreshold * CVars::Chaos_CharacterGroundConstraint_ExternalMovementThreshold;
82 Если ((InData.TargetDeltaPosition.SizeSquared() > InputMovementThresholdSq) || ((NewLocalCharacterPosition - LocalCharacterPosition).SizeSquared() > MovementThresholdSq))
84   Записывает в LocalCharacterPosition значение NewLocalCharacterPosition
86 Иначе
88   Если (GroundParticle)
90     Записывает в Data.TargetDeltaPosition значение GroundParticle->GetR() * LocalCharacterPosition + GroundParticle->GetX() - CharacterParticle->GetX() + Data.TargetDeltaPosition
92   Иначе
94     Записывает в Data.TargetDeltaPosition значение LocalCharacterPosition - CharacterParticle->GetX() + Data.TargetDeltaPosition
98 Вызывает SetDirtyFlag(EDirtyDataFlags::Data)
```

<a id="sym-1402212"></a>

## Chaos::FCharacterGroundConstraintHandle::SetSettings

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraintContainer.h, строка 101 · function

```
void Chaos::FCharacterGroundConstraintHandle::SetSettings(const FCharacterGroundConstraintSettings & InSettings)
```

AST · строки 101–105

```
103 Записывает в Settings значение InSettings
104 Вызывает SetDirtyFlag(EDirtyDataFlags::Settings)
```

<a id="sym-1402213"></a>

## Chaos::FCharacterGroundConstraintHandle::GetSettings_Mutable

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraintContainer.h, строка 107 · function

```
FCharacterGroundConstraintSettings & Chaos::FCharacterGroundConstraintHandle::GetSettings_Mutable()
```

Границы Ctags · строки 107–111

```
109 Вызывает SetDirtyFlag(EDirtyDataFlags::Settings)
110 Возвращает Settings
```

<a id="sym-1402214"></a>

## Chaos::FCharacterGroundConstraintHandle::GetConstrainedParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraintContainer.h, строка 114 · function

```
FParticlePair Chaos::FCharacterGroundConstraintHandle::GetConstrainedParticles() const
```

AST · строки 114–114

```
114 Возвращает { CharacterParticle, GroundParticle }
```

<a id="sym-1402215"></a>

## Chaos::FCharacterGroundConstraintHandle::GetCharacterParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraintContainer.h, строка 115 · function

```
FGeometryParticleHandle * Chaos::FCharacterGroundConstraintHandle::GetCharacterParticle() const
```

AST · строки 115–115

```
115 Возвращает CharacterParticle
```

<a id="sym-1402216"></a>

## Chaos::FCharacterGroundConstraintHandle::GetGroundParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraintContainer.h, строка 116 · function

```
FGeometryParticleHandle * Chaos::FCharacterGroundConstraintHandle::GetGroundParticle() const
```

AST · строки 116–116

```
116 Возвращает GroundParticle
```

<a id="sym-1402217"></a>

## Chaos::FCharacterGroundConstraintHandle::SetGroundParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraintContainer.h, строка 118 · function

```
void Chaos::FCharacterGroundConstraintHandle::SetGroundParticle(FGeometryParticleHandle * InGroundParticle)
```

AST · строки 118–146

```
120 Если (InGroundParticle != GroundParticle)
122   Если (InGroundParticle)
124     Если (FPBDRigidParticleHandle* PBDRigid = InGroundParticle->CastToRigidParticle())
126       Если (PBDRigid->Disabled())
128         Записывает в InGroundParticle значение nullptr
133   Если (GroundParticle)
135     Вызывает GroundParticle->RemoveConstraintHandle(this)
137   Записывает в GroundParticle значение InGroundParticle
138   Если (GroundParticle)
140     Вызывает GroundParticle->AddConstraintHandle(this)
142   Записывает в LocalCharacterPosition значение ComputeLocalCharacterPosition()
144   Вызывает SetDirtyFlag(EDirtyDataFlags::GroundParticle)
```

<a id="sym-1402218"></a>

## Chaos::FCharacterGroundConstraintHandle::GetSolverAppliedForce

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraintContainer.h, строка 149 · function

```
FVec3 Chaos::FCharacterGroundConstraintHandle::GetSolverAppliedForce() const
```

AST · строки 149–149

```
149 Возвращает SolverAppliedForce
```

<a id="sym-1402219"></a>

## Chaos::FCharacterGroundConstraintHandle::GetSolverAppliedTorque

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraintContainer.h, строка 152 · function

```
FVec3 Chaos::FCharacterGroundConstraintHandle::GetSolverAppliedTorque() const
```

AST · строки 152–152

```
152 Возвращает SolverAppliedTorque
```

<a id="sym-1402220"></a>

## Chaos::FCharacterGroundConstraintHandle::HasGroundParticleChanged

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraintContainer.h, строка 154 · function

```
bool Chaos::FCharacterGroundConstraintHandle::HasGroundParticleChanged() const
```

Возвращает результат IsFlagSet с аргументами EDirtyDataFlags::GroundParticle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 154–157

```
156 Возвращает IsFlagSet(EDirtyDataFlags::GroundParticle)
```

<a id="sym-1402221"></a>

## Chaos::FCharacterGroundConstraintHandle::HaveSettingsChanged

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraintContainer.h, строка 159 · function

```
bool Chaos::FCharacterGroundConstraintHandle::HaveSettingsChanged() const
```

Возвращает результат IsFlagSet с аргументами EDirtyDataFlags::Settings. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 159–162

```
161 Возвращает IsFlagSet(EDirtyDataFlags::Settings)
```

<a id="sym-1402222"></a>

## Chaos::FCharacterGroundConstraintHandle::HasDataChanged

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraintContainer.h, строка 164 · function

```
bool Chaos::FCharacterGroundConstraintHandle::HasDataChanged() const
```

Возвращает результат IsFlagSet с аргументами EDirtyDataFlags::Data. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–167

```
166 Возвращает IsFlagSet(EDirtyDataFlags::Data)
```

<a id="sym-1402223"></a>

## Chaos::FCharacterGroundConstraintHandle::ClearDirtyFlags

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraintContainer.h, строка 169 · function

```
void Chaos::FCharacterGroundConstraintHandle::ClearDirtyFlags()
```

Выполняет присваивание DirtyFlags из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 169–172

```
171 Записывает в DirtyFlags значение 0
```

<a id="sym-1402224"></a>

## Chaos::FCharacterGroundConstraintHandle::IsFlagSet

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraintContainer.h, строка 187 · function

```
bool Chaos::FCharacterGroundConstraintHandle::IsFlagSet(EDirtyDataFlags Flag) const
```

AST · строки 187–190

```
189 Возвращает (DirtyFlags & (uint8)Flag) == (uint8)Flag
```

<a id="sym-1402225"></a>

## Chaos::FCharacterGroundConstraintHandle::SetDirtyFlag

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraintContainer.h, строка 191 · function

```
void Chaos::FCharacterGroundConstraintHandle::SetDirtyFlag(EDirtyDataFlags Flag)
```

AST · строки 191–194

```
193 Обновляет DirtyFlags операцией |= с (uint8)Flag
```

<a id="sym-1402226"></a>

## Chaos::FCharacterGroundConstraintHandle::ComputeLocalCharacterPosition

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraintContainer.h, строка 196 · function

```
FVec3 Chaos::FCharacterGroundConstraintHandle::ComputeLocalCharacterPosition()
```

AST · строки 196–211

```
198 Если (!CharacterParticle || bDisabled)
200   Возвращает FVec3::ZeroVector
203 Объявляет — FVec3 LocalPos = CharacterParticle->GetX();
205 Если (GroundParticle)
207   Записывает в LocalPos значение GroundParticle->GetR().Inverse() * (LocalPos - GroundParticle->GetX())
210 Возвращает LocalPos
```

<a id="sym-1402227"></a>

## Chaos::FCharacterGroundConstraintContainer::FCharacterGroundConstraintContainer

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraintContainer.h, строка 234 · prototype

```
Chaos::FCharacterGroundConstraintContainer::FCharacterGroundConstraintContainer()
```

[Разбор связанной реализации](symbols-1395.md#sym-1394825)

<a id="sym-1402228"></a>

## Chaos::FCharacterGroundConstraintContainer::~FCharacterGroundConstraintContainer

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraintContainer.h, строка 235 · prototype

```
Chaos::FCharacterGroundConstraintContainer::~FCharacterGroundConstraintContainer()
```

[Разбор связанной реализации](symbols-1395.md#sym-1394826)

<a id="sym-1402229"></a>

## Chaos::FCharacterGroundConstraintContainer::NumConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraintContainer.h, строка 237 · function

```
int32 Chaos::FCharacterGroundConstraintContainer::NumConstraints() const
```

Возвращает результат Constraints.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 237–237

```
237 Возвращает Constraints.Num()
```

<a id="sym-1402230"></a>

## Chaos::FCharacterGroundConstraintContainer::AddConstraint

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraintContainer.h, строка 239 · prototype

```
FCharacterGroundConstraintHandle * Chaos::FCharacterGroundConstraintContainer::AddConstraint(const FCharacterGroundConstraintSettings & InConstraintSettings,const FCharacterGroundConstraintDynamicData & InConstraintData,FGeometryParticleHandle * CharacterParticle,FGeometryParticleHandle * GroundParticle=nullptr)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394828)

<a id="sym-1402231"></a>

## Chaos::FCharacterGroundConstraintContainer::RemoveConstraint

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraintContainer.h, строка 245 · prototype

```
void Chaos::FCharacterGroundConstraintContainer::RemoveConstraint(FCharacterGroundConstraintHandle * Constraint)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394829)

<a id="sym-1402232"></a>

## Chaos::FCharacterGroundConstraintContainer::GetConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraintContainer.h, строка 247 · function

```
FConstraints Chaos::FCharacterGroundConstraintContainer::GetConstraints()
```

Возвращает результат MakeArrayView с аргументами Constraints. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 247–247

```
247 Возвращает MakeArrayView(Constraints)
```

<a id="sym-1402233"></a>

## Chaos::FCharacterGroundConstraintContainer::GetConstConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraintContainer.h, строка 248 · function

```
FConstConstraints Chaos::FCharacterGroundConstraintContainer::GetConstConstraints() const
```

Возвращает результат MakeArrayView с аргументами Constraints. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 248–248

```
248 Возвращает MakeArrayView(Constraints)
```

<a id="sym-1402234"></a>

## Chaos::FCharacterGroundConstraintContainer::GetConstraint

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraintContainer.h, строка 250 · function

```
FCharacterGroundConstraintHandle * Chaos::FCharacterGroundConstraintContainer::GetConstraint(int32 ConstraintIndex)
```

AST · строки 250–250

```
250 Вызывает check(ConstraintIndex < NumConstraints())
250 Возвращает Constraints[ConstraintIndex]
```

<a id="sym-1402235"></a>

## Chaos::FCharacterGroundConstraintContainer::GetConstraint

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraintContainer.h, строка 251 · function

```
const FCharacterGroundConstraintHandle * Chaos::FCharacterGroundConstraintContainer::GetConstraint(int32 ConstraintIndex) const
```

AST · строки 251–251

```
251 Вызывает check(ConstraintIndex < NumConstraints())
251 Возвращает Constraints[ConstraintIndex]
```

<a id="sym-1402236"></a>

## Chaos::FCharacterGroundConstraintContainer::CreateSceneSolver

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraintContainer.h, строка 255 · prototype

```
TUniquePtr<FConstraintContainerSolver> Chaos::FCharacterGroundConstraintContainer::CreateSceneSolver(const int32 Priority)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394830)

Комментарий исходника

```

FConstraintContainer Implementation
```

<a id="sym-1402237"></a>

## Chaos::FCharacterGroundConstraintContainer::CreateGroupSolver

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraintContainer.h, строка 256 · prototype

```
TUniquePtr<FConstraintContainerSolver> Chaos::FCharacterGroundConstraintContainer::CreateGroupSolver(const int32 Priority)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394831)

<a id="sym-1402238"></a>

## Chaos::FCharacterGroundConstraintContainer::GetNumConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraintContainer.h, строка 257 · function

```
int32 Chaos::FCharacterGroundConstraintContainer::GetNumConstraints() const
```

Возвращает результат Constraints.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 257–257

```
257 Возвращает Constraints.Num()
```

<a id="sym-1402239"></a>

## Chaos::FCharacterGroundConstraintContainer::ResetConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraintContainer.h, строка 258 · function

```
void Chaos::FCharacterGroundConstraintContainer::ResetConstraints()
```

AST · строки 258–258

```
258 Пустое тело функции.
```

<a id="sym-1402240"></a>

## Chaos::FCharacterGroundConstraintContainer::AddConstraintsToGraph

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraintContainer.h, строка 259 · prototype

```
void Chaos::FCharacterGroundConstraintContainer::AddConstraintsToGraph(Private::FPBDIslandManager & IslandManager)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394832)

<a id="sym-1402241"></a>

## Chaos::FCharacterGroundConstraintContainer::PrepareTick

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraintContainer.h, строка 260 · prototype

```
void Chaos::FCharacterGroundConstraintContainer::PrepareTick()
```

[Разбор связанной реализации](symbols-1395.md#sym-1394833)

<a id="sym-1402242"></a>

## Chaos::FCharacterGroundConstraintContainer::UnprepareTick

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraintContainer.h, строка 261 · prototype

```
void Chaos::FCharacterGroundConstraintContainer::UnprepareTick()
```

[Разбор связанной реализации](symbols-1395.md#sym-1394834)

<a id="sym-1402243"></a>

## Chaos::FCharacterGroundConstraintContainer::DisconnectConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraintContainer.h, строка 262 · prototype

```
void Chaos::FCharacterGroundConstraintContainer::DisconnectConstraints(const TSet<TGeometryParticleHandle<FReal,3> * > & RemovedParticles)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394835)

<a id="sym-1402244"></a>

## Chaos::FCharacterGroundConstraintContainer::OnDisableParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraintContainer.h, строка 263 · prototype

```
void Chaos::FCharacterGroundConstraintContainer::OnDisableParticle(FGeometryParticleHandle * DisabledParticle)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394836)

<a id="sym-1402245"></a>

## Chaos::FCharacterGroundConstraintContainer::OnEnableParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraintContainer.h, строка 264 · prototype

```
void Chaos::FCharacterGroundConstraintContainer::OnEnableParticle(FGeometryParticleHandle * EnabledParticle)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394837)

<a id="sym-1402246"></a>

## Chaos::FCharacterGroundConstraintContainer::SetConstraintEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraintContainer.h, строка 268 · prototype

```
void Chaos::FCharacterGroundConstraintContainer::SetConstraintEnabled(int32 ConstraintIndex,bool bEnabled)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394827)

Комментарий исходника

```

Required API from FConstraintContainer
```

<a id="sym-1402247"></a>

## Chaos::FCharacterGroundConstraintContainer::IsConstraintEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraintContainer.h, строка 269 · function

```
bool Chaos::FCharacterGroundConstraintContainer::IsConstraintEnabled(int32 ConstraintIndex) const
```

AST · строки 269–269

```
269 Вызывает check(ConstraintIndex < NumConstraints())
269 Возвращает Constraints[ConstraintIndex]->IsEnabled()
```

<a id="sym-1402248"></a>

## Chaos::FCharacterGroundConstraintContainer::CanEvaluate

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraintContainer.h, строка 272 · prototype

```
bool Chaos::FCharacterGroundConstraintContainer::CanEvaluate(const FCharacterGroundConstraintHandle * Constraint) const
```

[Разбор связанной реализации](symbols-1395.md#sym-1394838)

<a id="sym-1402249"></a>

## Chaos::FCharacterGroundConstraintSettings::operator ==

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraintSettings.h, строка 11 · function

```
bool Chaos::FCharacterGroundConstraintSettings::operator ==(const FCharacterGroundConstraintSettings & Other) const
```

AST · строки 11–14

```
13 Возвращает !FMemory::Memcmp(this, &Other, sizeof(*this))
```

<a id="sym-1402250"></a>

## Chaos::FCharacterGroundConstraintDynamicData::operator ==

Source/Runtime/Experimental/Chaos/Public/Chaos/Character/CharacterGroundConstraintSettings.h, строка 34 · function

```
bool Chaos::FCharacterGroundConstraintDynamicData::operator ==(const FCharacterGroundConstraintDynamicData & Other) const
```

AST · строки 34–37

```
36 Возвращает !FMemory::Memcmp(this, &Other, sizeof(*this))
```

<a id="sym-1402251"></a>

## Chaos::FClusterCreationParameters::FClusterCreationParameters

Source/Runtime/Experimental/Chaos/Public/Chaos/ClusterCreationParameters.h, строка 25 · function

```
Chaos::FClusterCreationParameters::FClusterCreationParameters(FReal CoillisionThicknessPercentIn=(FReal)0.3,int32 MaxNumConnectionsIn=100,bool bCleanCollisionParticlesIn=true,bool bCopyCollisionParticlesIn=true,bool bGenerateConnectionGraphIn=true,EConnectionMethod ConnectionMethodIn=EConnectionMethod::MinimalSpanningSubsetDelaunayTriangulation,FReal ConnectionGraphBoundsFilteringMarginIn=0,FBVHParticles * CollisionParticlesIn=nullptr,Chaos::TPBDRigidClusteredParticleHandle<Chaos::FReal,3> * ClusterParticleHandleIn=nullptr,const FVec3 & ScaleIn=FVec3::OneVector,bool bIsAnchoredIn=false,bool bInEnableStrainOnCollision=true)
```

AST · строки 25–51

```
39 Инициализирует — : CoillisionThicknessPercent(CoillisionThicknessPercentIn) , MaxNumConnections(MaxNumConnectionsIn) , bCleanCollisionParticles(bCleanCollisionParticlesIn) , bCopyCollisionParticles(bCopyCollisionParticlesIn) , bGenerateConnectionGraph(bGenerateConnectionGraphIn) , ConnectionMethod(ConnectionMethodIn) , ConnectionGraphBoundsFilteringMargin(ConnectionGraphBoundsFilteringMarginIn) , CollisionParticles(CollisionParticlesIn) , ClusterParticleHandle(ClusterParticleHandleIn) , Scale(ScaleIn) , bIsAnchored(bIsAnchoredIn) , bEnableStrainOnCollision(bInEnableStrainOnCollision)
51 Пустое тело функции.
```

<a id="sym-1402252"></a>

## Chaos::ENUM_CLASS_FLAGS

Source/Runtime/Experimental/Chaos/Public/Chaos/ClusterUnionManager.h, строка 49 · prototype

```
Chaos::ENUM_CLASS_FLAGS(EUpdateClusterUnionPropertiesFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1402253"></a>

## Chaos::FClusterUnionParticleProperties::FClusterUnionParticleProperties

Source/Runtime/Experimental/Chaos/Public/Chaos/ClusterUnionManager.h, строка 75 · function

```
Chaos::FClusterUnionParticleProperties::FClusterUnionParticleProperties()
```

AST · строки 75–78

```
76 Инициализирует — : bIsAuxiliaryParticle(0) , bEdgesAreGenerated(0)
78 Пустое тело функции.
```

<a id="sym-1402254"></a>

## Chaos::FClusterUnion::IsGravityOverrideSet

Source/Runtime/Experimental/Chaos/Public/Chaos/ClusterUnionManager.h, строка 133 · function

```
bool Chaos::FClusterUnion::IsGravityOverrideSet() const
```

Результат определяет оператор != для левого операнда ClusterUnionParameters.GravityGroupOverride и правого операнда INDEX_NONE.

AST · строки 133–133

```
133 Возвращает ClusterUnionParameters.GravityGroupOverride != INDEX_NONE
```

<a id="sym-1402255"></a>

## Chaos::FClusterUnion::GetPendingGeometryOperationParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/ClusterUnionManager.h, строка 135 · prototype

```
const TArray<FPBDRigidParticleHandle * > & Chaos::FClusterUnion::GetPendingGeometryOperationParticles(EClusterUnionGeometryOperation Op) const
```

[Разбор связанной реализации](symbols-1395.md#sym-1394932)

<a id="sym-1402256"></a>

## Chaos::FClusterUnion::AddPendingGeometryOperation

Source/Runtime/Experimental/Chaos/Public/Chaos/ClusterUnionManager.h, строка 136 · prototype

```
void Chaos::FClusterUnion::AddPendingGeometryOperation(EClusterUnionGeometryOperation Op,FPBDRigidParticleHandle * Particle)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394933)

<a id="sym-1402257"></a>

## Chaos::FClusterUnion::ClearAllPendingGeometryOperations

Source/Runtime/Experimental/Chaos/Public/Chaos/ClusterUnionManager.h, строка 137 · prototype

```
void Chaos::FClusterUnion::ClearAllPendingGeometryOperations()
```

[Разбор связанной реализации](symbols-1395.md#sym-1394934)

<a id="sym-1402258"></a>

## Chaos::FClusterUnion::ClearPendingGeometryOperations

Source/Runtime/Experimental/Chaos/Public/Chaos/ClusterUnionManager.h, строка 138 · prototype

```
void Chaos::FClusterUnion::ClearPendingGeometryOperations(EClusterUnionGeometryOperation Op)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394935)

<a id="sym-1402259"></a>

## Chaos::FClusterUnionManager::CreateTransformGeometryForClusterUnion

Source/Runtime/Experimental/Chaos/Public/Chaos/ClusterUnionManager.h, строка 163 · function

```
FImplicitObjectTransformed * Chaos::FClusterUnionManager::CreateTransformGeometryForClusterUnion(TThreadRigidParticle<Id> * Child,const FTransform & Frame)
```

AST · строки 163–168

```
165 Объявляет — FImplicitObjectTransformed* TransformedChildGeometry = new TImplicitObjectTransformed<FReal, 3>(Child->GetGeometry(), Frame);
166 Вызывает TransformedChildGeometry->SetGeometry(Child->GetGeometry())
167 Возвращает TransformedChildGeometry
```

<a id="sym-1402260"></a>

## Chaos::FClusterUnionManager::FClusterUnionManager

Source/Runtime/Experimental/Chaos/Public/Chaos/ClusterUnionManager.h, строка 170 · prototype

```
Chaos::FClusterUnionManager::FClusterUnionManager(FRigidClustering & InClustering,FPBDRigidsEvolutionGBF & InEvolution)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394936)

<a id="sym-1402261"></a>

## Chaos::FClusterUnionManager::CreateNewClusterUnion

Source/Runtime/Experimental/Chaos/Public/Chaos/ClusterUnionManager.h, строка 173 · prototype

```
FClusterUnionIndex Chaos::FClusterUnionManager::CreateNewClusterUnion(const FClusterCreationParameters & Parameters,const FClusterUnionCreationParameters & ClusterUnionParameters=FClusterUnionCreationParameters{})
```

[Разбор связанной реализации](symbols-1395.md#sym-1394937)

Комментарий исходника

```
Creates a new cluster union with an automatically assigned cluster union index.
```

<a id="sym-1402262"></a>

## Chaos::FClusterUnionManager::DestroyClusterUnion

Source/Runtime/Experimental/Chaos/Public/Chaos/ClusterUnionManager.h, строка 176 · prototype

```
void Chaos::FClusterUnionManager::DestroyClusterUnion(FClusterUnionIndex Index)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394938)

Комментарий исходника

```
Destroy a given cluster union.
```

<a id="sym-1402263"></a>

## Chaos::FClusterUnionManager::AddPendingExplicitIndexOperation

Source/Runtime/Experimental/Chaos/Public/Chaos/ClusterUnionManager.h, строка 179 · prototype

```
void Chaos::FClusterUnionManager::AddPendingExplicitIndexOperation(FClusterUnionExplicitIndex Index,EClusterUnionOperation Op,const TArray<FPBDRigidParticleHandle * > & Particles)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394941)

Комментарий исходника

```
Add a new operation to the queue. Note that we currently only support the pending/flush operations for explicit operations. The behavior is legacy anyway so this should be fine.
```

<a id="sym-1402264"></a>

## Chaos::FClusterUnionManager::AddPendingClusterIndexOperation

Source/Runtime/Experimental/Chaos/Public/Chaos/ClusterUnionManager.h, строка 180 · prototype

```
void Chaos::FClusterUnionManager::AddPendingClusterIndexOperation(FClusterUnionIndex Index,EClusterUnionOperation Op,const TArray<FPBDRigidParticleHandle * > & Particles)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394942)

<a id="sym-1402265"></a>

## Chaos::FClusterUnionManager::HandleAddOperation

Source/Runtime/Experimental/Chaos/Public/Chaos/ClusterUnionManager.h, строка 183 · prototype

```
void Chaos::FClusterUnionManager::HandleAddOperation(FClusterUnionIndex ClusterIndex,const TArray<FPBDRigidParticleHandle * > & InParticles,bool bReleaseClustersFirst)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394950)

Комментарий исходника

```
Actually performs the change specified in the FClusterUnionOperationData structure.
```

<a id="sym-1402266"></a>

## Chaos::FClusterUnionManager::HandleRemoveOperation

Source/Runtime/Experimental/Chaos/Public/Chaos/ClusterUnionManager.h, строка 186 · prototype

```
void Chaos::FClusterUnionManager::HandleRemoveOperation(FClusterUnionIndex ClusterIndex,const TArray<FPBDRigidParticleHandle * > & Particles,EClusterUnionOperationTiming UpdateClusterPropertiesTiming)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394955)

Комментарий исходника

```
Removes the specified particles from the specified cluster.
```

<a id="sym-1402267"></a>

## Chaos::FClusterUnionManager::HandleRemoveOperationWithClusterLookup

Source/Runtime/Experimental/Chaos/Public/Chaos/ClusterUnionManager.h, строка 189 · prototype

```
void Chaos::FClusterUnionManager::HandleRemoveOperationWithClusterLookup(const TArray<FPBDRigidParticleHandle * > & InParticles,EClusterUnionOperationTiming UpdateClusterPropertiesTiming)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394957)

Комментарий исходника

```
Helper function to remove particles given only the particle handle. This will consult the lookup table to find which cluster the particle is in before doing a normal remove operation.
```

<a id="sym-1402268"></a>

## Chaos::FClusterUnionManager::HandleUpdateChildToParentOperation

Source/Runtime/Experimental/Chaos/Public/Chaos/ClusterUnionManager.h, строка 192 · prototype

```
void Chaos::FClusterUnionManager::HandleUpdateChildToParentOperation(FClusterUnionIndex ClusterIndex,const TArray<FPBDRigidParticleHandle * > & Particles)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394973)

Комментарий исходника

```
Performs the queued child to parent modifications.
```

<a id="sym-1402269"></a>

## Chaos::FClusterUnionManager::FlushPendingOperations

Source/Runtime/Experimental/Chaos/Public/Chaos/ClusterUnionManager.h, строка 195 · prototype

```
void Chaos::FClusterUnionManager::FlushPendingOperations()
```

[Разбор связанной реализации](symbols-1395.md#sym-1394943)

Комментарий исходника

```
Will be called at the beginning of every time step to ensure that all the expected cluster unions have been modified.
```

<a id="sym-1402270"></a>

## Chaos::FClusterUnionManager::HandleDeferredClusterUnionUpdateProperties

Source/Runtime/Experimental/Chaos/Public/Chaos/ClusterUnionManager.h, строка 198 · prototype

```
void Chaos::FClusterUnionManager::HandleDeferredClusterUnionUpdateProperties()
```

[Разбор связанной реализации](symbols-1395.md#sym-1394954)

Комментарий исходника

```
Update cluster union properties here if they were deferred. This can be called manually but will otherwise also be handled in FlushPendingOperations.
```

<a id="sym-1402271"></a>

## Chaos::FClusterUnionManager::FindClusterUnionFromExplicitIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/ClusterUnionManager.h, строка 201 · prototype

```
FClusterUnion * Chaos::FClusterUnionManager::FindClusterUnionFromExplicitIndex(FClusterUnionExplicitIndex Index)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394945)

Комментарий исходника

```
Access the cluster union externally.
```

<a id="sym-1402272"></a>

## Chaos::FClusterUnionManager::FindClusterUnion

Source/Runtime/Experimental/Chaos/Public/Chaos/ClusterUnionManager.h, строка 202 · prototype

```
FClusterUnion * Chaos::FClusterUnionManager::FindClusterUnion(FClusterUnionIndex Index)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394946)

<a id="sym-1402273"></a>

## Chaos::FClusterUnionManager::FindClusterUnion

Source/Runtime/Experimental/Chaos/Public/Chaos/ClusterUnionManager.h, строка 203 · prototype

```
const FClusterUnion * Chaos::FClusterUnionManager::FindClusterUnion(FClusterUnionIndex Index) const
```

[Разбор связанной реализации](symbols-1395.md#sym-1394947)

<a id="sym-1402274"></a>

## Chaos::FClusterUnionManager::FindClusterUnionFromParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/ClusterUnionManager.h, строка 204 · prototype

```
FClusterUnion * Chaos::FClusterUnionManager::FindClusterUnionFromParticle(FPBDRigidParticleHandle * Particle)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394948)

<a id="sym-1402275"></a>

## Chaos::FClusterUnionManager::FindClusterUnionFromParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/ClusterUnionManager.h, строка 205 · prototype

```
const FClusterUnion * Chaos::FClusterUnionManager::FindClusterUnionFromParticle(const FPBDRigidParticleHandle * Particle) const
```

[Разбор связанной реализации](symbols-1395.md#sym-1394949)

<a id="sym-1402276"></a>

## Chaos::FClusterUnionManager::FindClusterUnionIndexFromParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/ClusterUnionManager.h, строка 206 · prototype

```
FClusterUnionIndex Chaos::FClusterUnionManager::FindClusterUnionIndexFromParticle(const FPBDRigidParticleHandle * Particle) const
```

[Разбор связанной реализации](symbols-1395.md#sym-1394970)

<a id="sym-1402277"></a>

## Chaos::FClusterUnionManager::IsClusterUnionParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/ClusterUnionManager.h, строка 209 · prototype

```
bool Chaos::FClusterUnionManager::IsClusterUnionParticle(FPBDRigidClusteredParticleHandle * Particle)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394971)

Комментарий исходника

```
An extension to FindClusterUnionIndexFromParticle to check whether or not the given particle is the cluster union particle itself.
```

<a id="sym-1402278"></a>

## Chaos::FClusterUnionManager::UpdateClusterUnionParticlesChildToParent

Source/Runtime/Experimental/Chaos/Public/Chaos/ClusterUnionManager.h, строка 212 · prototype

```
void Chaos::FClusterUnionManager::UpdateClusterUnionParticlesChildToParent(FClusterUnionIndex Index,const TArray<FPBDRigidParticleHandle * > & Particles,const TArray<FTransform> & ChildToParent,bool bLock)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394972)

Комментарий исходника

```
Changes the ChildToParent of a number of particles in a cluster union. bLock will prevent other functions from overriding the ChildToParent (aside from another call to UpdateClusterUnionParticlesChildToParent).
```

<a id="sym-1402279"></a>

## Chaos::FClusterUnionManager::UpdateAllClusterUnionProperties

Source/Runtime/Experimental/Chaos/Public/Chaos/ClusterUnionManager.h, строка 215 · prototype

```
void Chaos::FClusterUnionManager::UpdateAllClusterUnionProperties(FClusterUnion & ClusterUnion,EUpdateClusterUnionPropertiesFlags Flags=EUpdateClusterUnionPropertiesFlags::All)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394958)

Комментарий исходника

```
Update the cluster union's properties after its set of particle changes.
```

<a id="sym-1402280"></a>

## Chaos::FClusterUnionManager::AddParticleToConnectionGraphInCluster

Source/Runtime/Experimental/Chaos/Public/Chaos/ClusterUnionManager.h, строка 217 · prototype

```
void Chaos::FClusterUnionManager::AddParticleToConnectionGraphInCluster(FClusterUnion & ClusterUnion,FPBDRigidParticleHandle * Particle)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394959)

<a id="sym-1402281"></a>

## Chaos::FClusterUnionManager::GenerateInterclusterEdgesForParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/ClusterUnionManager.h, строка 219 · prototype

```
void Chaos::FClusterUnionManager::GenerateInterclusterEdgesForParticle(FClusterUnion & ClusterUnion,FPBDRigidParticleHandle * Particle)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394960)

<a id="sym-1402282"></a>

## Chaos::FClusterUnionManager::GenerateInterclusterEdgesBetweenParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/ClusterUnionManager.h, строка 220 · prototype

```
void Chaos::FClusterUnionManager::GenerateInterclusterEdgesBetweenParticles(FClusterUnion & ClusterUnion,FPBDRigidParticleHandle * Particle,FPBDRigidParticleHandle * OtherParticle)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394962)

<a id="sym-1402283"></a>

## Chaos::FClusterUnionManager::GetAllClusterUnions

Source/Runtime/Experimental/Chaos/Public/Chaos/ClusterUnionManager.h, строка 223 · function

```
const TMap<FClusterUnionIndex,FClusterUnion> & Chaos::FClusterUnionManager::GetAllClusterUnions() const
```

Границы Ctags · строки 223–223

```
223 Возвращает ClusterUnions
```

<a id="sym-1402284"></a>

## Chaos::FClusterUnionManager::IsDirectlyConnectedToMainParticleInClusterUnion

Source/Runtime/Experimental/Chaos/Public/Chaos/ClusterUnionManager.h, строка 225 · prototype

```
bool Chaos::FClusterUnionManager::IsDirectlyConnectedToMainParticleInClusterUnion(const FClusterUnion & ClusterUnion,FPBDRigidParticleHandle * Particle) const
```

[Разбор связанной реализации](symbols-1395.md#sym-1394974)

<a id="sym-1402285"></a>

## Chaos::FClusterUnionManager::RequestDeferredClusterPropertiesUpdate

Source/Runtime/Experimental/Chaos/Public/Chaos/ClusterUnionManager.h, строка 228 · prototype

```
void Chaos::FClusterUnionManager::RequestDeferredClusterPropertiesUpdate(FClusterUnionIndex ClusterIndex,EUpdateClusterUnionPropertiesFlags Flags)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394976)

Комментарий исходника

```
Put in a deferred request to update the properties of the specified cluster union. Flags can limit the scope of the update.
```

<a id="sym-1402286"></a>

## Chaos::FClusterUnionManager::AddPendingOperation

Source/Runtime/Experimental/Chaos/Public/Chaos/ClusterUnionManager.h, строка 243 · function

```
void Chaos::FClusterUnionManager::AddPendingOperation(TClusterIndexOpMap<TIndex> & OpMap,TIndex Index,EClusterUnionOperation Op,const TArray<FPBDRigidParticleHandle * > & Particles)
```

AST · строки 243–248

```
245 Объявляет — FClusterOpMap& Ops = OpMap.FindOrAdd(Index);
246 Объявляет — TArray<FPBDRigidParticleHandle*>& OpData = Ops.FindOrAdd(Op);
247 Вызывает OpData.Append(Particles)
```

<a id="sym-1402287"></a>

## Chaos::FClusterUnionManager::ClaimNextUnionIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/ClusterUnionManager.h, строка 262 · prototype

```
FClusterUnionIndex Chaos::FClusterUnionManager::ClaimNextUnionIndex()
```

[Разбор связанной реализации](symbols-1395.md#sym-1394940)

Комментарий исходника

```

There are two ways we can pick a new union index:
- If a cluster union gets released/destroyed, that index can be reused.
- Otherwise, we use the NextAvailableUnionIndex which is just the max index we've seen + 1.
```

<a id="sym-1402288"></a>

## Chaos::FClusterUnionManager::DefaultClusterCreationParameters

Source/Runtime/Experimental/Chaos/Public/Chaos/ClusterUnionManager.h, строка 271 · prototype

```
FClusterCreationParameters Chaos::FClusterUnionManager::DefaultClusterCreationParameters() const
```

[Разбор связанной реализации](symbols-1395.md#sym-1394969)

<a id="sym-1402289"></a>

## Chaos::FClusterUnionManager::GetOrCreateClusterUnionIndexFromExplicitIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/ClusterUnionManager.h, строка 274 · prototype

```
FClusterUnionIndex Chaos::FClusterUnionManager::GetOrCreateClusterUnionIndexFromExplicitIndex(FClusterUnionExplicitIndex InIndex)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394968)

Комментарий исходника

```
If no cluster index is set but an explicit index is set, map the explicit index to a regular index.
```

<a id="sym-1402290"></a>

## Chaos::FClusterUnionManager::ForceRecreateClusterUnionGeometry

Source/Runtime/Experimental/Chaos/Public/Chaos/ClusterUnionManager.h, строка 277 · prototype

```
FImplicitObjectPtr Chaos::FClusterUnionManager::ForceRecreateClusterUnionGeometry(const FClusterUnion & Union)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394939)

Комментарий исходника

```
Forcefully recreate the shared geometry on a cluster. Potentially expensive so ideally should be used rarely.
```

<a id="sym-1402291"></a>

## Chaos::FClusterUnionManager::ForceRecreateClusterUnionSharedGeometry

Source/Runtime/Experimental/Chaos/Public/Chaos/ClusterUnionManager.h, строка 280 · function

```
TSharedPtr<FImplicitObject,ESPMode::ThreadSafe> Chaos::FClusterUnionManager::ForceRecreateClusterUnionSharedGeometry(const FClusterUnion & Union)
```

AST · строки 280–284

```
282 Вызывает check(false)
283 Возвращает nullptr
```

<a id="sym-1402292"></a>

## Chaos::FClusterUnionManager::DeferredClusterUnionUpdate

Source/Runtime/Experimental/Chaos/Public/Chaos/ClusterUnionManager.h, строка 287 · prototype

```
void Chaos::FClusterUnionManager::DeferredClusterUnionUpdate(FClusterUnion & Union,EUpdateClusterUnionPropertiesFlags Flags)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394953)

Комментарий исходника

```
Handles updating the cluster union.
```

<a id="sym-1402293"></a>

## Chaos::FClusterUnionManager::FlushIncrementalConnectivityGraphOperations

Source/Runtime/Experimental/Chaos/Public/Chaos/ClusterUnionManager.h, строка 290 · prototype

```
void Chaos::FClusterUnionManager::FlushIncrementalConnectivityGraphOperations(FClusterUnion & ClusterUnion)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394963)

Комментарий исходника

```
Flush the cluster union's incremental connectivity operations
```

<a id="sym-1402294"></a>

## Chaos::FClusterUnionManager::ForceRegenerateGeometry

Source/Runtime/Experimental/Chaos/Public/Chaos/ClusterUnionManager.h, строка 293 · prototype

```
void Chaos::FClusterUnionManager::ForceRegenerateGeometry(FClusterUnion & ClusterUnion,const TSet<FPBDRigidParticleHandle * > & FullChildrenSet)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394964)

Комментарий исходника

```
Forcefully regenerate the cluster union's geometry.
```

<a id="sym-1402295"></a>

## Chaos::FClusterUnionManager::FlushIncrementalGeometryOperations

Source/Runtime/Experimental/Chaos/Public/Chaos/ClusterUnionManager.h, строка 296 · prototype

```
void Chaos::FClusterUnionManager::FlushIncrementalGeometryOperations(FClusterUnion & ClusterUnion)
```

[Разбор связанной реализации](symbols-1395.md#sym-1394966)

Комментарий исходника

```
Flush the cluster union's incremental geometry operations.
```

<a id="sym-1402296"></a>

## Chaos::TransferClusterUnionShapeData

Source/Runtime/Experimental/Chaos/Public/Chaos/ClusterUnionManager.h, строка 300 · function

```
void Chaos::TransferClusterUnionShapeData(const TUniquePtr<Chaos::FPerShapeData> & ShapeData,TParticle * TemplateParticle,const TUniquePtr<Chaos::FPerShapeData> & TemplateShape,int32 ActorId,int32 ComponentId)
```

AST · строки 300–332

```
302 Если (ShapeData && TemplateShape)
305   Объявляет — FCollisionData Data = TemplateShape->GetCollisionData();
306   Записывает в Data.UserData значение nullptr
307   Вызывает ShapeData->SetCollisionData(Data)
311   Объявляет — const Chaos::Filter::FInstanceData InstanceData(ActorId, ComponentId);
312   Вызывает ShapeData->SetFilterInstanceData(InstanceData)
313   Вызывает ShapeData->SetShapeFilterData(TemplateShape->GetShapeFilterData())
317   Объявляет — const int32 NumTemplateMaterials = TemplateShape->NumMaterials();
319   Если (NumTemplateMaterials == 1)
324     Вызывает ShapeData->SetMaterial(TemplateShape->GetMaterial(0))
326   Иначе
326     Если (NumTemplateMaterials > 1)
328       Вызывает ShapeData->SetMaterials(TemplateShape->GetMaterials())
```

<a id="sym-1402297"></a>

## Chaos::ModifyAdditionOfChildrenToClusterUnionGeometry

Source/Runtime/Experimental/Chaos/Public/Chaos/ClusterUnionManager.h, строка 341 · function

```
void Chaos::ModifyAdditionOfChildrenToClusterUnionGeometry(TClusterParticle * ClusterParticle,const TArray<TParticle * > & Particles,int32 ActorId,int32 ComponentId,TLambda && Func)
```

AST · строки 341–384

```
343 Если (!ClusterParticle || Particles.IsEmpty())
345   Завершает вызов без значения
348 Объявляет — FImplicitObjectUnion* ImplicitUnion = ClusterParticle->GetGeometry() ? ClusterParticle->GetGeometry()->template AsA<FImplicitObjectUnion>() : nullptr;
349 Объявляет — const int32 OldNumChildShapes = ImplicitUnion ? ImplicitUnion->GetNumRootObjects() : 0;
351 Вызывает Func()
355 Вызывает check(ClusterParticle->GetGeometry() != nullptr)
356 Записывает в ImplicitUnion значение ClusterParticle->GetGeometry()->template AsA<FImplicitObjectUnion>()
357 Вызывает check(ImplicitUnion != nullptr)
359 Объявляет — const int32 NewNumChildShapes = ImplicitUnion->GetNumRootObjects();
360 Объявляет — const FShapesArray& ShapeArray = ClusterParticle->ShapesArray();
361 Вызывает check(ShapeArray.Num() == NewNumChildShapes)
362 Вызывает check(Particles.Num() == NewNumChildShapes - OldNumChildShapes)
364 Цикл — for (int32 Index = 0; Index < Particles.Num(); ++Index)
366   Объявляет — TParticle* Particle = Particles[Index];
367   Если (!Particle)
369     Переходит к следующей итерации — continue;
372   Объявляет — const TUniquePtr<Chaos::FPerShapeData>& TemplateShape = Particle->ShapesArray()[0];
373   Если (!TemplateShape)
375     Переходит к следующей итерации — continue;
378   Объявляет — const int32 ShapeIndex = OldNumChildShapes + Index;
379   Если (const TUniquePtr<Chaos::FPerShapeData>& ShapeData = ShapeArray[ShapeIndex])
381     Вызывает TransferClusterUnionShapeData(ShapeData, Particle, TemplateShape, ActorId, ComponentId)
```

<a id="sym-1402298"></a>

## Chaos::RemoveParticlesFromClusterUnionGeometry

Source/Runtime/Experimental/Chaos/Public/Chaos/ClusterUnionManager.h, строка 390 · function

```
void Chaos::RemoveParticlesFromClusterUnionGeometry(TClusterParticle * ClusterParticle,const TArray<TParticle * > & ShapeParticles,TArray<TParticle * > & AllChildParticles)
```

AST · строки 390–460

```
392 Если (!ensure(ClusterParticle))
394   Завершает вызов без значения
398 Если (!ClusterParticle->ShapesArray().IsEmpty() && !AllChildParticles.IsEmpty())
400   Ветка препроцессора — #if WITH_EDITOR
401     Вызывает ensureMsgf( AllChildParticles.Num() == ClusterParticle->ShapesArray().Num(), TEXT("RemoveParticlesFromClusterUnionGeometry : More than one shape per child particle : ShapeArray=[%d] AllChildParticles=[%d] ShapeParticles=[%d]"), ClusterParticle->ShapesArray().Num(), AllChildParticles.Num(), ShapeParticles.Num() )
408     Ветка препроцессора — #else
409       Вызывает checkf( AllChildParticles.Num() == ClusterParticle->ShapesArray().Num(), TEXT("RemoveParticlesFromClusterUnionGeometry : More than one shape per child particle : ShapeArray=[%d] AllChildParticles=[%d] ShapeParticles=[%d]"), ClusterParticle->ShapesArray().Num(), AllChildParticles.Num(), ShapeParticles.Num() )
419   Объявляет — TArray<int32> ShapeIndicesToRemove;
420   Вызывает ShapeIndicesToRemove.Reserve(ShapeParticles.Num())
421   Перебор — for (TParticle* ShapeParticle : ShapeParticles)
423     Вызывает check(ShapeParticle != nullptr)
424     Объявляет — const int32 Index = AllChildParticles.Find(ShapeParticle);
425     Если (Index != INDEX_NONE)
427       Вызывает ShapeIndicesToRemove.Add(Index)
431   Вызывает ShapeIndicesToRemove.Sort()
433   Вызывает ClusterParticle->RemoveShapesAtSortedIndices(ShapeIndicesToRemove)
435   Вызывает RemoveArrayItemsAtSortedIndices(AllChildParticles, ShapeIndicesToRemove)
437   Ветка препроцессора — #if WITH_EDITOR
438     Вызывает ensureMsgf( AllChildParticles.Num() == ClusterParticle->ShapesArray().Num(), TEXT("RemoveParticlesFromClusterUnionGeometry : More than one shape per child particle : ShapeArray=[%d] AllChildParticles=[%d] ShapeParticles=[%d]"), ClusterParticle->ShapesArray().Num(), AllChildParticles.Num(), ShapeParticles.Num() )
445     Ветка препроцессора — #else
446       Вызывает checkf( AllChildParticles.Num() == ClusterParticle->ShapesArray().Num(), TEXT("RemoveParticlesFromClusterUnionGeometry : More than one shape per child particle : ShapeArray=[%d] AllChildParticles=[%d] ShapeParticles=[%d]"), ClusterParticle->ShapesArray().Num(), AllChildParticles.Num(), ShapeParticles.Num() )
456 Если (ClusterParticle->ShapesArray().IsEmpty())
458   Вызывает ClusterParticle->SetGeometry(MakeImplicitObjectPtr<FImplicitObjectUnionClustered>())
```

<a id="sym-1402299"></a>

## Chaos::Softs::FEmbeddedSpringBaseFacade::FEmbeddedSpringBaseFacade

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionEmbeddedSpringConstraintFacade.h, строка 24 · prototype

```
Chaos::Softs::FEmbeddedSpringBaseFacade::FEmbeddedSpringBaseFacade(FManagedArrayCollection & InCollection,const FName & InVerticesGroup=FGeometryCollection::VerticesGroup)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395013)

<a id="sym-1402300"></a>

## Chaos::Softs::FEmbeddedSpringBaseFacade::FEmbeddedSpringBaseFacade

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionEmbeddedSpringConstraintFacade.h, строка 25 · prototype

```
Chaos::Softs::FEmbeddedSpringBaseFacade::FEmbeddedSpringBaseFacade(const FManagedArrayCollection & InCollection,const FName & InVerticesGroup=FGeometryCollection::VerticesGroup)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395014)

<a id="sym-1402301"></a>

## Chaos::Softs::FEmbeddedSpringBaseFacade::IsValid

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionEmbeddedSpringConstraintFacade.h, строка 27 · prototype

```
bool Chaos::Softs::FEmbeddedSpringBaseFacade::IsValid() const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395015)

<a id="sym-1402302"></a>

## Chaos::Softs::FEmbeddedSpringBaseFacade::DefineSchema

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionEmbeddedSpringConstraintFacade.h, строка 28 · prototype

```
void Chaos::Softs::FEmbeddedSpringBaseFacade::DefineSchema()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395016)

<a id="sym-1402303"></a>

## Chaos::Softs::FEmbeddedSpringConstraintFacade::FEmbeddedSpringConstraintFacade

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionEmbeddedSpringConstraintFacade.h, строка 47 · prototype

```
Chaos::Softs::FEmbeddedSpringConstraintFacade::FEmbeddedSpringConstraintFacade()
```

Явное объявление · строки 47–47

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1402304"></a>

## Chaos::Softs::FEmbeddedSpringConstraintFacade::FEmbeddedSpringConstraintFacade

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionEmbeddedSpringConstraintFacade.h, строка 48 · prototype

```
Chaos::Softs::FEmbeddedSpringConstraintFacade::FEmbeddedSpringConstraintFacade(const FEmbeddedSpringConstraintFacade &)
```

Явное объявление · строки 48–48

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1402305"></a>

## Chaos::Softs::FEmbeddedSpringConstraintFacade::FEmbeddedSpringConstraintFacade

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionEmbeddedSpringConstraintFacade.h, строка 49 · prototype

```
Chaos::Softs::FEmbeddedSpringConstraintFacade::FEmbeddedSpringConstraintFacade(FEmbeddedSpringConstraintFacade &&)
```

Явное объявление · строки 49–49

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1402306"></a>

## Chaos::Softs::FEmbeddedSpringConstraintFacade::operator =

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionEmbeddedSpringConstraintFacade.h, строка 50 · prototype

```
FEmbeddedSpringConstraintFacade & Chaos::Softs::FEmbeddedSpringConstraintFacade::operator =(const FEmbeddedSpringConstraintFacade &)
```

Явное объявление · строки 50–50

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1402307"></a>

## Chaos::Softs::FEmbeddedSpringConstraintFacade::operator =

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionEmbeddedSpringConstraintFacade.h, строка 51 · prototype

```
FEmbeddedSpringConstraintFacade & Chaos::Softs::FEmbeddedSpringConstraintFacade::operator =(FEmbeddedSpringConstraintFacade &&)
```

Явное объявление · строки 51–51

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1402308"></a>

## Chaos::Softs::FEmbeddedSpringConstraintFacade::Reset

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionEmbeddedSpringConstraintFacade.h, строка 53 · prototype

```
void Chaos::Softs::FEmbeddedSpringConstraintFacade::Reset()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395028)

<a id="sym-1402309"></a>

## Chaos::Softs::FEmbeddedSpringConstraintFacade::GetConstraintIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionEmbeddedSpringConstraintFacade.h, строка 55 · function

```
int32 Chaos::Softs::FEmbeddedSpringConstraintFacade::GetConstraintIndex() const
```

AST · строки 55–58

```
57 Возвращает ConstraintIndex
```

<a id="sym-1402310"></a>

## Chaos::Softs::FEmbeddedSpringConstraintFacade::GetNumSprings

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionEmbeddedSpringConstraintFacade.h, строка 60 · prototype

```
int32 Chaos::Softs::FEmbeddedSpringConstraintFacade::GetNumSprings() const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395029)

<a id="sym-1402311"></a>

## Chaos::Softs::FEmbeddedSpringConstraintFacade::RemoveSprings

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionEmbeddedSpringConstraintFacade.h, строка 61 · prototype

```
void Chaos::Softs::FEmbeddedSpringConstraintFacade::RemoveSprings(const TArray<int32> & SortedSpringsToRemove)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395030)

<a id="sym-1402312"></a>

## Chaos::Softs::FEmbeddedSpringConstraintFacade::Initialize

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionEmbeddedSpringConstraintFacade.h, строка 67 · prototype

```
void Chaos::Softs::FEmbeddedSpringConstraintFacade::Initialize(const TConstArrayView<FIntVector2> & EndPoints,const TConstArrayView<float> & InSpringLength,const TConstArrayView<float> & InExtensionStiffnesWeight=TConstArrayView<float> (),const TConstArrayView<float> & InCompressionStiffnessWeight=TConstArrayView<float> (),const TConstArrayView<float> & InDampingWeight=TConstArrayView<float> (),const FString & InConstraintName=TEXT (""))
```

[Разбор связанной реализации](symbols-1396.md#sym-1395033)

Комментарий исходника

```
Initialize from a list of Vertex-Vertex springs.
 Spring Indices are VerticesGroup indices.
 Stiffness and Damping weights are expected have a value in [0.f, 1.f]. They will be set to constant 0.f if not supplied.
```

<a id="sym-1402313"></a>

## Chaos::Softs::FEmbeddedSpringConstraintFacade::Append

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionEmbeddedSpringConstraintFacade.h, строка 74 · prototype

```
void Chaos::Softs::FEmbeddedSpringConstraintFacade::Append(const TConstArrayView<FIntVector2> & EndPoints,const TConstArrayView<float> & InSpringLength,const TConstArrayView<float> & InExtensionStiffnesWeight=TConstArrayView<float> (),const TConstArrayView<float> & InCompressionStiffnessWeight=TConstArrayView<float> (),const TConstArrayView<float> & InDampingWeight=TConstArrayView<float> ())
```

[Разбор связанной реализации](symbols-1396.md#sym-1395034)

Комментарий исходника

```
Append from a list of Vertex-Vertex springs. Only succeeds if existing EndPointNumIndices == (1,1)
 Spring Indices are VerticesGroup indices.
 Stiffness and Damping weights are expected have a value in [0.f, 1.f]. They will be set to constant 0.f if not supplied.
```

<a id="sym-1402314"></a>

## Chaos::Softs::FEmbeddedSpringConstraintFacade::Initialize

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionEmbeddedSpringConstraintFacade.h, строка 84 · prototype

```
void Chaos::Softs::FEmbeddedSpringConstraintFacade::Initialize(const FUintVector2 & EndPointNumIndices,const TConstArrayView<TArray<int32>> & InSourceIndices,const TConstArrayView<TArray<float>> & InSourceWeights,const TConstArrayView<TArray<int32>> & InTargetIndices,const TConstArrayView<TArray<float>> & InTargetWeights,const TConstArrayView<float> & InSpringLength,const TConstArrayView<float> & InExtensionStiffnesWeight=TConstArrayView<float> (),const TConstArrayView<float> & InCompressionStiffnessWeight=TConstArrayView<float> (),const TConstArrayView<float> & InDampingWeight=TConstArrayView<float> (),const FString & InConstraintName=TEXT (""))
```

[Разбор связанной реализации](symbols-1396.md#sym-1395035)

Комментарий исходника

```
Initialize from a list of springs. This is generic for any number of end point indices. If you have vertex-vertex constraints, use the Initialize method above which skips setting weights.
 Source Indices and Weights arrays are expected to be exactly EndPointNumIndices[0] long.
 Target Indices and Weights arrays are expected to be exactly EndPointNumIndices[1] long.
 Indices and Weights will be truncated or filled in with zeros if they aren't the expected length.
 Spring Indices are VerticesGroup indices.
 Stiffness and Damping weights are expected have a value in [0.f, 1.f]. They will be set to constant 0.f if not supplied.
```

<a id="sym-1402315"></a>

## Chaos::Softs::FEmbeddedSpringConstraintFacade::Append

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionEmbeddedSpringConstraintFacade.h, строка 96 · prototype

```
void Chaos::Softs::FEmbeddedSpringConstraintFacade::Append(const TConstArrayView<TArray<int32>> & InSourceIndices,const TConstArrayView<TArray<float>> & InSourceWeights,const TConstArrayView<TArray<int32>> & InTargetIndices,const TConstArrayView<TArray<float>> & InTargetWeights,const TConstArrayView<float> & InSpringLength,const TConstArrayView<float> & InExtensionStiffnesWeight=TConstArrayView<float> (),const TConstArrayView<float> & InCompressionStiffnessWeight=TConstArrayView<float> (),const TConstArrayView<float> & InDampingWeight=TConstArrayView<float> ())
```

[Разбор связанной реализации](symbols-1396.md#sym-1395036)

Комментарий исходника

```
Append from a list of springs. This is generic for any number of end point indices. If you have vertex-vertex constraints, use the Append method above which skips setting weights.
 Source Indices and Weights arrays are expected to be exactly EndPointNumIndices[0] long.
 Target Indices and Weights arrays are expected to be exactly EndPointNumIndices[1] long.
 Indices and Weights will be truncated or filled in with zeros if they aren't the expected length.
 Spring Indices are VerticesGroup indices.
 Stiffness and Damping weights are expected have a value in [0.f, 1.f]. They will be set to constant 0.f if not supplied.
```

<a id="sym-1402316"></a>

## Chaos::Softs::FEmbeddedSpringConstraintFacade::GetConstraintEndPointNumIndices

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionEmbeddedSpringConstraintFacade.h, строка 102 · function

```
FUintVector2 Chaos::Softs::FEmbeddedSpringConstraintFacade::GetConstraintEndPointNumIndices() const
```

Возвращает результат индексирования ConstraintEndPointNumIndicesAttribute значением ConstraintIndex. Проверка допустимости индекса внутри оператора [] зависит от типа ConstraintEndPointNumIndicesAttribute.

AST · строки 102–105

```
104 Возвращает ConstraintEndPointNumIndicesAttribute[ConstraintIndex]
```

<a id="sym-1402317"></a>

## Chaos::Softs::FEmbeddedSpringConstraintFacade::GetConstraintName

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionEmbeddedSpringConstraintFacade.h, строка 107 · function

```
const FString & Chaos::Softs::FEmbeddedSpringConstraintFacade::GetConstraintName() const
```

Возвращает результат индексирования ConstraintNameAttribute значением ConstraintIndex. Проверка допустимости индекса внутри оператора [] зависит от типа ConstraintNameAttribute.

Границы Ctags · строки 107–110

```
109 Возвращает ConstraintNameAttribute[ConstraintIndex]
```

<a id="sym-1402318"></a>

## Chaos::Softs::FEmbeddedSpringConstraintFacade::SetConstraintName

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionEmbeddedSpringConstraintFacade.h, строка 112 · function

```
void Chaos::Softs::FEmbeddedSpringConstraintFacade::SetConstraintName(const FString & InName)
```

Передаёт управление ConstraintNameAttribute.ModifyAt с аргументами ConstraintIndex, InName. Сам вызов записан как отдельная инструкция.

AST · строки 112–115

```
114 Вызывает ConstraintNameAttribute.ModifyAt(ConstraintIndex, InName)
```

<a id="sym-1402319"></a>

## Chaos::Softs::FEmbeddedSpringConstraintFacade::GetSpringLength

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionEmbeddedSpringConstraintFacade.h, строка 118 · prototype

```
TArrayView<float> Chaos::Softs::FEmbeddedSpringConstraintFacade::GetSpringLength()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395039)

Комментарий исходника

```
~ Group PositionTargets
```

<a id="sym-1402320"></a>

## Chaos::Softs::FEmbeddedSpringConstraintFacade::GetSpringLengthConst

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionEmbeddedSpringConstraintFacade.h, строка 119 · prototype

```
TConstArrayView<float> Chaos::Softs::FEmbeddedSpringConstraintFacade::GetSpringLengthConst() const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395040)

<a id="sym-1402321"></a>

## Chaos::Softs::FEmbeddedSpringConstraintFacade::GetExtensionStiffness

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionEmbeddedSpringConstraintFacade.h, строка 120 · prototype

```
TArrayView<float> Chaos::Softs::FEmbeddedSpringConstraintFacade::GetExtensionStiffness()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395041)

<a id="sym-1402322"></a>

## Chaos::Softs::FEmbeddedSpringConstraintFacade::GetExtensionStiffnessConst

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionEmbeddedSpringConstraintFacade.h, строка 121 · prototype

```
TConstArrayView<float> Chaos::Softs::FEmbeddedSpringConstraintFacade::GetExtensionStiffnessConst() const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395042)

<a id="sym-1402323"></a>

## Chaos::Softs::FEmbeddedSpringConstraintFacade::GetCompressionStiffness

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionEmbeddedSpringConstraintFacade.h, строка 122 · prototype

```
TArrayView<float> Chaos::Softs::FEmbeddedSpringConstraintFacade::GetCompressionStiffness()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395043)

<a id="sym-1402324"></a>

## Chaos::Softs::FEmbeddedSpringConstraintFacade::GetCompressionStiffnessConst

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionEmbeddedSpringConstraintFacade.h, строка 123 · prototype

```
TConstArrayView<float> Chaos::Softs::FEmbeddedSpringConstraintFacade::GetCompressionStiffnessConst() const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395044)

<a id="sym-1402325"></a>

## Chaos::Softs::FEmbeddedSpringConstraintFacade::GetDamping

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionEmbeddedSpringConstraintFacade.h, строка 124 · prototype

```
TArrayView<float> Chaos::Softs::FEmbeddedSpringConstraintFacade::GetDamping()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395045)

<a id="sym-1402326"></a>

## Chaos::Softs::FEmbeddedSpringConstraintFacade::GetDampingConst

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionEmbeddedSpringConstraintFacade.h, строка 125 · prototype

```
TConstArrayView<float> Chaos::Softs::FEmbeddedSpringConstraintFacade::GetDampingConst() const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395046)

<a id="sym-1402327"></a>

## Chaos::Softs::FEmbeddedSpringConstraintFacade::GetSourceIndexConst

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionEmbeddedSpringConstraintFacade.h, строка 126 · prototype

```
TConstArrayView<TArray<int32>> Chaos::Softs::FEmbeddedSpringConstraintFacade::GetSourceIndexConst() const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395048)

<a id="sym-1402328"></a>

## Chaos::Softs::FEmbeddedSpringConstraintFacade::GetSourceWeightsConst

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionEmbeddedSpringConstraintFacade.h, строка 127 · prototype

```
TConstArrayView<TArray<float>> Chaos::Softs::FEmbeddedSpringConstraintFacade::GetSourceWeightsConst() const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395050)

<a id="sym-1402329"></a>

## Chaos::Softs::FEmbeddedSpringConstraintFacade::GetTargetIndexConst

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionEmbeddedSpringConstraintFacade.h, строка 128 · prototype

```
TConstArrayView<TArray<int32>> Chaos::Softs::FEmbeddedSpringConstraintFacade::GetTargetIndexConst() const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395052)

<a id="sym-1402330"></a>

## Chaos::Softs::FEmbeddedSpringConstraintFacade::GetTargetWeightsConst

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionEmbeddedSpringConstraintFacade.h, строка 129 · prototype

```
TConstArrayView<TArray<float>> Chaos::Softs::FEmbeddedSpringConstraintFacade::GetTargetWeightsConst() const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395054)

<a id="sym-1402331"></a>

## Chaos::Softs::FEmbeddedSpringConstraintFacade::SetIndicesAndWeights

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionEmbeddedSpringConstraintFacade.h, строка 135 · prototype

```
void Chaos::Softs::FEmbeddedSpringConstraintFacade::SetIndicesAndWeights(const int32 SpringIndex,const TConstArrayView<int32> & InSourceIndices,const TConstArrayView<float> & InSourceWeights,const TConstArrayView<int32> & InTargetIndices,const TConstArrayView<float> & InTargetWeights)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395055)

Комментарий исходника

```
Set Indices and Weights for a single spring.
 Source Indices and Weights arrays are expected to be exactly EndPointNumIndices[0] long.
 Target Indices and Weights arrays are expected to be exactly EndPointNumIndices[1] long.
 Indices and Weights will be truncated or filled in with zeros if they aren't the expected length.
 Spring Indices are VerticesGroup indices.
```

<a id="sym-1402332"></a>

## Chaos::Softs::FEmbeddedSpringConstraintFacade::Initialize

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionEmbeddedSpringConstraintFacade.h, строка 139 · prototype

```
void Chaos::Softs::FEmbeddedSpringConstraintFacade::Initialize(const FEmbeddedSpringConstraintFacade & Other,const int32 VertexOffset)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395037)

Комментарий исходника

```
Initialize from another constraint.
```

<a id="sym-1402333"></a>

## Chaos::Softs::FEmbeddedSpringConstraintFacade::Append

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionEmbeddedSpringConstraintFacade.h, строка 141 · prototype

```
void Chaos::Softs::FEmbeddedSpringConstraintFacade::Append(const FEmbeddedSpringConstraintFacade & Other,const int32 VertexOffset)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395038)

Комментарий исходника

```
Append from another constraint. Must have same ConstraintEndPointNumIndices
```

<a id="sym-1402334"></a>

## Chaos::Softs::FEmbeddedSpringConstraintFacade::CalculateTypeHash

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionEmbeddedSpringConstraintFacade.h, строка 143 · prototype

```
uint32 Chaos::Softs::FEmbeddedSpringConstraintFacade::CalculateTypeHash(uint32 PreviousHash=0) const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395056)

<a id="sym-1402335"></a>

## Chaos::Softs::FEmbeddedSpringConstraintFacade::CleanupAndCompactInvalidSprings

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionEmbeddedSpringConstraintFacade.h, строка 146 · prototype

```
void Chaos::Softs::FEmbeddedSpringConstraintFacade::CleanupAndCompactInvalidSprings()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395057)

Комментарий исходника

```
Remove springs with invalid vertices.
```

<a id="sym-1402336"></a>

## Chaos::Softs::FEmbeddedSpringConstraintFacade::FEmbeddedSpringConstraintFacade

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionEmbeddedSpringConstraintFacade.h, строка 150 · prototype

```
Chaos::Softs::FEmbeddedSpringConstraintFacade::FEmbeddedSpringConstraintFacade(FManagedArrayCollection & InCollection,const FName & InVerticesGroup,int32 InConstraintIndex)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395025)

<a id="sym-1402337"></a>

## Chaos::Softs::FEmbeddedSpringConstraintFacade::FEmbeddedSpringConstraintFacade

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionEmbeddedSpringConstraintFacade.h, строка 151 · prototype

```
Chaos::Softs::FEmbeddedSpringConstraintFacade::FEmbeddedSpringConstraintFacade(const FManagedArrayCollection & InCollection,const FName & InVerticesGroup,int32 InConstraintIndex)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395026)

<a id="sym-1402338"></a>

## Chaos::Softs::FEmbeddedSpringConstraintFacade::SetDefaults

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionEmbeddedSpringConstraintFacade.h, строка 153 · prototype

```
void Chaos::Softs::FEmbeddedSpringConstraintFacade::SetDefaults()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395027)

<a id="sym-1402339"></a>

## Chaos::Softs::FEmbeddedSpringConstraintFacade::SetNumSprings

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionEmbeddedSpringConstraintFacade.h, строка 154 · prototype

```
void Chaos::Softs::FEmbeddedSpringConstraintFacade::SetNumSprings(int32 NumSprings)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395031)

<a id="sym-1402340"></a>

## Chaos::Softs::FEmbeddedSpringConstraintFacade::SetConstraintEndPointNumIndices

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionEmbeddedSpringConstraintFacade.h, строка 157 · function

```
void Chaos::Softs::FEmbeddedSpringConstraintFacade::SetConstraintEndPointNumIndices(const FUintVector2 & NumIndices)
```

Передаёт управление ConstraintEndPointNumIndicesAttribute.ModifyAt с аргументами ConstraintIndex, NumIndices. Сам вызов записан как отдельная инструкция.

AST · строки 157–160

```
159 Вызывает ConstraintEndPointNumIndicesAttribute.ModifyAt(ConstraintIndex, NumIndices)
```

<a id="sym-1402341"></a>

## Chaos::Softs::FEmbeddedSpringConstraintFacade::GetSourceIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionEmbeddedSpringConstraintFacade.h, строка 163 · prototype

```
TArrayView<TArray<int32>> Chaos::Softs::FEmbeddedSpringConstraintFacade::GetSourceIndex()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395047)

Комментарий исходника

```
~ Group PositionTargets
```

<a id="sym-1402342"></a>

## Chaos::Softs::FEmbeddedSpringConstraintFacade::GetSourceWeights

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionEmbeddedSpringConstraintFacade.h, строка 164 · prototype

```
TArrayView<TArray<float>> Chaos::Softs::FEmbeddedSpringConstraintFacade::GetSourceWeights()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395049)

<a id="sym-1402343"></a>

## Chaos::Softs::FEmbeddedSpringConstraintFacade::GetTargetIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionEmbeddedSpringConstraintFacade.h, строка 165 · prototype

```
TArrayView<TArray<int32>> Chaos::Softs::FEmbeddedSpringConstraintFacade::GetTargetIndex()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395051)

<a id="sym-1402344"></a>

## Chaos::Softs::FEmbeddedSpringConstraintFacade::GetTargetWeights

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionEmbeddedSpringConstraintFacade.h, строка 166 · prototype

```
TArrayView<TArray<float>> Chaos::Softs::FEmbeddedSpringConstraintFacade::GetTargetWeights()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395053)

<a id="sym-1402345"></a>

## Chaos::Softs::FEmbeddedSpringFacade::FEmbeddedSpringFacade

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionEmbeddedSpringConstraintFacade.h, строка 176 · function

```
Chaos::Softs::FEmbeddedSpringFacade::FEmbeddedSpringFacade(FManagedArrayCollection & InCollection,const FName & InVerticesGroup=FGeometryCollection::VerticesGroup)
```

AST · строки 176–179

```
177 Инициализирует — : Base(InCollection, InVerticesGroup)
178 Пустое тело функции.
```

<a id="sym-1402346"></a>

## Chaos::Softs::FEmbeddedSpringFacade::FEmbeddedSpringFacade

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionEmbeddedSpringConstraintFacade.h, строка 181 · function

```
Chaos::Softs::FEmbeddedSpringFacade::FEmbeddedSpringFacade(const FManagedArrayCollection & InCollection,const FName & InVerticesGroup=FGeometryCollection::VerticesGroup)
```

AST · строки 181–183

```
182 Инициализирует — : Base(InCollection, InVerticesGroup)
183 Пустое тело функции.
```

<a id="sym-1402347"></a>

## Chaos::Softs::FEmbeddedSpringFacade::Append

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionEmbeddedSpringConstraintFacade.h, строка 186 · prototype

```
void Chaos::Softs::FEmbeddedSpringFacade::Append(const FEmbeddedSpringFacade & Other,int32 VertexOffset)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395017)

Комментарий исходника

```
Append contents of another facade to this one.
```

<a id="sym-1402348"></a>

## Chaos::Softs::FEmbeddedSpringFacade::GetNumSpringConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionEmbeddedSpringConstraintFacade.h, строка 189 · function

```
int32 Chaos::Softs::FEmbeddedSpringFacade::GetNumSpringConstraints() const
```

Возвращает результат ConstraintStartAttribute.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 189–192

```
191 Возвращает ConstraintStartAttribute.Num()
```

<a id="sym-1402349"></a>

## Chaos::Softs::FEmbeddedSpringFacade::SetNumSpringConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionEmbeddedSpringConstraintFacade.h, строка 193 · prototype

```
void Chaos::Softs::FEmbeddedSpringFacade::SetNumSpringConstraints(int32 Num)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395018)

<a id="sym-1402350"></a>

## Chaos::Softs::FEmbeddedSpringFacade::GetSpringConstraint

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionEmbeddedSpringConstraintFacade.h, строка 194 · prototype

```
FEmbeddedSpringConstraintFacade Chaos::Softs::FEmbeddedSpringFacade::GetSpringConstraint(int32 ConstraintIndex)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395019)

<a id="sym-1402351"></a>

## Chaos::Softs::FEmbeddedSpringFacade::GetSpringConstraintConst

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionEmbeddedSpringConstraintFacade.h, строка 195 · prototype

```
FEmbeddedSpringConstraintFacade Chaos::Softs::FEmbeddedSpringFacade::GetSpringConstraintConst(int32 ConstraintIndex) const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395020)

<a id="sym-1402352"></a>

## Chaos::Softs::FEmbeddedSpringFacade::AddSpringConstraint

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionEmbeddedSpringConstraintFacade.h, строка 196 · prototype

```
int32 Chaos::Softs::FEmbeddedSpringFacade::AddSpringConstraint()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395021)

<a id="sym-1402353"></a>

## Chaos::Softs::FEmbeddedSpringFacade::AddGetSpringConstraint

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionEmbeddedSpringConstraintFacade.h, строка 197 · function

```
FEmbeddedSpringConstraintFacade Chaos::Softs::FEmbeddedSpringFacade::AddGetSpringConstraint()
```

AST · строки 197–200

```
199 Возвращает GetSpringConstraint(AddSpringConstraint())
```

<a id="sym-1402354"></a>

## Chaos::Softs::FEmbeddedSpringFacade::RemoveSpringConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionEmbeddedSpringConstraintFacade.h, строка 201 · prototype

```
void Chaos::Softs::FEmbeddedSpringFacade::RemoveSpringConstraints(const TArray<int32> & SortedDeletionList)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395022)

<a id="sym-1402355"></a>

## Chaos::Softs::FEmbeddedSpringFacade::CalculateTypeHash

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionEmbeddedSpringConstraintFacade.h, строка 203 · prototype

```
uint32 Chaos::Softs::FEmbeddedSpringFacade::CalculateTypeHash(uint32 PreviousHash=0) const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395023)

<a id="sym-1402356"></a>

## Chaos::Softs::FEmbeddedSpringFacade::CleanupAndCompactInvalidSprings

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionEmbeddedSpringConstraintFacade.h, строка 206 · prototype

```
void Chaos::Softs::FEmbeddedSpringFacade::CleanupAndCompactInvalidSprings()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395024)

Комментарий исходника

```
Remove springs with invalid vertices.
```

<a id="sym-1402357"></a>

## Chaos::Softs::FCollectionPropertyConstFacade::FCollectionPropertyConstFacade

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 51 · prototype

```
Chaos::Softs::FCollectionPropertyConstFacade::FCollectionPropertyConstFacade(const TSharedPtr<const FManagedArrayCollection> & InManagedArrayCollection)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395059)

<a id="sym-1402358"></a>

## Chaos::Softs::FCollectionPropertyConstFacade::~FCollectionPropertyConstFacade

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 52 · prototype

```
Chaos::Softs::FCollectionPropertyConstFacade::~FCollectionPropertyConstFacade()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395058)

<a id="sym-1402359"></a>

## Chaos::Softs::FCollectionPropertyConstFacade::FCollectionPropertyConstFacade

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 54 · prototype

```
Chaos::Softs::FCollectionPropertyConstFacade::FCollectionPropertyConstFacade()
```

Явное объявление · строки 54–54

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1402360"></a>

## Chaos::Softs::FCollectionPropertyConstFacade::FCollectionPropertyConstFacade

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 55 · prototype

```
Chaos::Softs::FCollectionPropertyConstFacade::FCollectionPropertyConstFacade(const FCollectionPropertyConstFacade &)
```

Явное объявление · строки 55–55

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1402361"></a>

## Chaos::Softs::FCollectionPropertyConstFacade::operator =

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 56 · prototype

```
FCollectionPropertyConstFacade & Chaos::Softs::FCollectionPropertyConstFacade::operator =(const FCollectionPropertyConstFacade &)
```

Явное объявление · строки 56–56

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1402362"></a>

## Chaos::Softs::FCollectionPropertyConstFacade::FCollectionPropertyConstFacade

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 58 · prototype

```
Chaos::Softs::FCollectionPropertyConstFacade::FCollectionPropertyConstFacade(FCollectionPropertyConstFacade &&)
```

Явное объявление · строки 58–58

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1402363"></a>

## Chaos::Softs::FCollectionPropertyConstFacade::operator =

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 59 · prototype

```
FCollectionPropertyConstFacade & Chaos::Softs::FCollectionPropertyConstFacade::operator =(FCollectionPropertyConstFacade &&)
```

Явное объявление · строки 59–59

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1402364"></a>

## Chaos::Softs::FCollectionPropertyConstFacade::IsValid

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 62 · prototype

```
bool Chaos::Softs::FCollectionPropertyConstFacade::IsValid() const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395061)

Комментарий исходника

```
Return whether the facade is defined on the collection.
```

<a id="sym-1402365"></a>

## Chaos::Softs::FCollectionPropertyConstFacade::IsDirty

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 65 · prototype

```
bool Chaos::Softs::FCollectionPropertyConstFacade::IsDirty() const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395062)

Комментарий исходника

```
Return whether this collection facade is dirty (does not rely on individual property flags).
```

<a id="sym-1402366"></a>

## Chaos::Softs::FCollectionPropertyConstFacade::Num

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 68 · function

```
int32 Chaos::Softs::FCollectionPropertyConstFacade::Num() const
```

Возвращает результат KeyNameIndices.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–68

```
68 Возвращает KeyNameIndices.Num()
```

<a id="sym-1402367"></a>

## Chaos::Softs::FCollectionPropertyConstFacade::GetKeyNameIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 71 · function

```
int32 Chaos::Softs::FCollectionPropertyConstFacade::GetKeyNameIndex(const FName & Key) const
```

AST · строки 71–71

```
71 Объявляет — const int32* const Index = KeyNameIndices.Find(Key);
71 Возвращает Index ? *Index : INDEX_NONE
```

<a id="sym-1402368"></a>

## Chaos::Softs::FCollectionPropertyConstFacade::GetKeyIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 73 · function

```
int32 Chaos::Softs::FCollectionPropertyConstFacade::GetKeyIndex(const FString & Key) const
```

AST · строки 73–73

```
73 Объявляет — const int32* const Index = KeyNameIndices.Find(FName(Key));
73 Возвращает Index ? *Index : INDEX_NONE
```

<a id="sym-1402369"></a>

## Chaos::Softs::FCollectionPropertyConstFacade::GetKeyName

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 77 · function

```
const FName & Chaos::Softs::FCollectionPropertyConstFacade::GetKeyName(int32 KeyIndex) const
```

Границы Ctags · строки 77–77

```
77 Возвращает GetValue<const FName&>(KeyIndex, KeyNameArray)
```

<a id="sym-1402370"></a>

## Chaos::Softs::FCollectionPropertyConstFacade::GetKey

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 79 · function

```
FString Chaos::Softs::FCollectionPropertyConstFacade::GetKey(int32 KeyIndex) const
```

AST · строки 79–79

```
79 Возвращает GetValue<const FName&>(KeyIndex, KeyNameArray).ToString()
```

<a id="sym-1402371"></a>

## Chaos::Softs::FCollectionPropertyConstFacade::GetLowValue

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 82 · function

```
T Chaos::Softs::FCollectionPropertyConstFacade::GetLowValue(int32 KeyIndex) const
```

AST · строки 82–82

```
82 Возвращает GetValue<T>(KeyIndex, LowValueArray)
```

<a id="sym-1402372"></a>

## Chaos::Softs::FCollectionPropertyConstFacade::GetHighValue

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 85 · function

```
T Chaos::Softs::FCollectionPropertyConstFacade::GetHighValue(int32 KeyIndex) const
```

AST · строки 85–85

```
85 Возвращает GetValue<T>(KeyIndex, HighValueArray)
```

<a id="sym-1402373"></a>

## Chaos::Softs::FCollectionPropertyConstFacade::GetWeightedValue

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 88 · function

```
TPair<T,T> Chaos::Softs::FCollectionPropertyConstFacade::GetWeightedValue(int32 KeyIndex) const
```

AST · строки 88–88

```
88 Возвращает MakeTuple(GetLowValue<T>(KeyIndex), GetHighValue<T>(KeyIndex))
```

<a id="sym-1402374"></a>

## Chaos::Softs::FCollectionPropertyConstFacade::GetWeightedFloatValue

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 90 · function

```
FVector2f Chaos::Softs::FCollectionPropertyConstFacade::GetWeightedFloatValue(int32 KeyIndex) const
```

AST · строки 90–90

```
90 Возвращает FVector2f(GetLowValue<float>(KeyIndex), GetHighValue<float>(KeyIndex))
```

<a id="sym-1402375"></a>

## Chaos::Softs::FCollectionPropertyConstFacade::GetValue

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 93 · function

```
T Chaos::Softs::FCollectionPropertyConstFacade::GetValue(int32 KeyIndex) const
```

AST · строки 93–93

```
93 Возвращает GetLowValue<T>(KeyIndex)
```

<a id="sym-1402376"></a>

## Chaos::Softs::FCollectionPropertyConstFacade::GetStringValue

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 95 · function

```
const FString & Chaos::Softs::FCollectionPropertyConstFacade::GetStringValue(int32 KeyIndex) const
```

Границы Ctags · строки 95–95

```
95 Возвращает GetValue<const FString&>(KeyIndex, StringValueArray)
```

<a id="sym-1402377"></a>

## Chaos::Softs::FCollectionPropertyConstFacade::GetFlags

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 97 · function

```
ECollectionPropertyFlags Chaos::Softs::FCollectionPropertyConstFacade::GetFlags(int32 KeyIndex) const
```

AST · строки 97–97

```
97 Возвращает (ECollectionPropertyFlags)FlagsArray[KeyIndex]
```

<a id="sym-1402378"></a>

## Chaos::Softs::FCollectionPropertyConstFacade::IsEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 99 · function

```
bool Chaos::Softs::FCollectionPropertyConstFacade::IsEnabled(int32 KeyIndex) const
```

Возвращает результат HasAnyFlags с аргументами KeyIndex, ECollectionPropertyFlags::Enabled. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–99

```
99 Возвращает HasAnyFlags(KeyIndex, ECollectionPropertyFlags::Enabled)
```

<a id="sym-1402379"></a>

## Chaos::Softs::FCollectionPropertyConstFacade::IsAnimatable

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 100 · function

```
bool Chaos::Softs::FCollectionPropertyConstFacade::IsAnimatable(int32 KeyIndex) const
```

Возвращает результат HasAnyFlags с аргументами KeyIndex, ECollectionPropertyFlags::Animatable. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–100

```
100 Возвращает HasAnyFlags(KeyIndex, ECollectionPropertyFlags::Animatable)
```

<a id="sym-1402380"></a>

## Chaos::Softs::FCollectionPropertyConstFacade::IsLegacy

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 101 · function

```
bool Chaos::Softs::FCollectionPropertyConstFacade::IsLegacy(int32 KeyIndex) const
```

Возвращает результат HasAnyFlags с аргументами KeyIndex, ECollectionPropertyFlags::Legacy. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–101

```
101 Возвращает HasAnyFlags(KeyIndex, ECollectionPropertyFlags::Legacy)
```

<a id="sym-1402381"></a>

## Chaos::Softs::FCollectionPropertyConstFacade::IsIntrinsic

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 102 · function

```
bool Chaos::Softs::FCollectionPropertyConstFacade::IsIntrinsic(int32 KeyIndex) const
```

Возвращает результат HasAnyFlags с аргументами KeyIndex, ECollectionPropertyFlags::Intrinsic. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–102

```
102 Возвращает HasAnyFlags(KeyIndex, ECollectionPropertyFlags::Intrinsic)
```

<a id="sym-1402382"></a>

## Chaos::Softs::FCollectionPropertyConstFacade::IsStringDirty

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 103 · function

```
bool Chaos::Softs::FCollectionPropertyConstFacade::IsStringDirty(int32 KeyIndex) const
```

Возвращает результат HasAnyFlags с аргументами KeyIndex, ECollectionPropertyFlags::StringDirty. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–103

```
103 Возвращает HasAnyFlags(KeyIndex, ECollectionPropertyFlags::StringDirty)
```

<a id="sym-1402383"></a>

## Chaos::Softs::FCollectionPropertyConstFacade::IsDirty

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 104 · function

```
bool Chaos::Softs::FCollectionPropertyConstFacade::IsDirty(int32 KeyIndex) const
```

Возвращает результат HasAnyFlags с аргументами KeyIndex, ECollectionPropertyFlags::Dirty. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–104

```
104 Возвращает HasAnyFlags(KeyIndex, ECollectionPropertyFlags::Dirty)
```

<a id="sym-1402384"></a>

## Chaos::Softs::FCollectionPropertyConstFacade::IsInterpolable

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 105 · function

```
bool Chaos::Softs::FCollectionPropertyConstFacade::IsInterpolable(int32 KeyIndex) const
```

Возвращает результат HasAnyFlags с аргументами KeyIndex, ECollectionPropertyFlags::Interpolable. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–105

```
105 Возвращает HasAnyFlags(KeyIndex, ECollectionPropertyFlags::Interpolable)
```

<a id="sym-1402385"></a>

## Chaos::Softs::FCollectionPropertyConstFacade::GetLowValue

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 109 · function

```
T Chaos::Softs::FCollectionPropertyConstFacade::GetLowValue(const FName & Key,const T & Default=T (0),int32 * OutKeyIndex=nullptr) const
```

AST · строки 109–112

```
111 Возвращает SafeGet(Key, [this](int32 KeyIndex)->T { return GetLowValue<T>(KeyIndex); }, Default, OutKeyIndex)
```

<a id="sym-1402386"></a>

## Chaos::Softs::FCollectionPropertyConstFacade::GetLowValue::__anon1712b7980102

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 111 · function

```
T Chaos::Softs::FCollectionPropertyConstFacade::GetLowValue::__anon1712b7980102(int32 KeyIndex)
```

Лямбда AST · строки 111–111

```
111 Захват лямбды — [this]
111 Возвращает GetLowValue<T>(KeyIndex)
```

<a id="sym-1402387"></a>

## Chaos::Softs::FCollectionPropertyConstFacade::GetHighValue

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 115 · function

```
T Chaos::Softs::FCollectionPropertyConstFacade::GetHighValue(const FName & Key,const T & Default=T (0),int32 * OutKeyIndex=nullptr) const
```

AST · строки 115–118

```
117 Возвращает SafeGet(Key, [this](int32 KeyIndex)->T { return GetHighValue<T>(KeyIndex); }, Default, OutKeyIndex)
```

<a id="sym-1402388"></a>

## Chaos::Softs::FCollectionPropertyConstFacade::GetHighValue::__anon1712b7980202

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 117 · function

```
T Chaos::Softs::FCollectionPropertyConstFacade::GetHighValue::__anon1712b7980202(int32 KeyIndex)
```

Лямбда AST · строки 117–117

```
117 Захват лямбды — [this]
117 Возвращает GetHighValue<T>(KeyIndex)
```

<a id="sym-1402389"></a>

## Chaos::Softs::FCollectionPropertyConstFacade::GetWeightedValue

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 121 · function

```
TPair<T,T> Chaos::Softs::FCollectionPropertyConstFacade::GetWeightedValue(const FName & Key,const T & Default=T (0),int32 * OutKeyIndex=nullptr) const
```

AST · строки 121–124

```
123 Возвращает SafeGet(Key, [this](int32 KeyIndex)->TPair<T, T> { return GetWeightedValue<T>(KeyIndex); }, MakeTuple(Default, Default), OutKeyIndex)
```

<a id="sym-1402390"></a>

## Chaos::Softs::FCollectionPropertyConstFacade::GetWeightedValue::__anon1712b7980302

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 123 · function

```
TPair<T,T> Chaos::Softs::FCollectionPropertyConstFacade::GetWeightedValue::__anon1712b7980302(int32 KeyIndex)
```

Лямбда AST · строки 123–123

```
123 Захват лямбды — [this]
123 Возвращает GetWeightedValue<T>(KeyIndex)
```

<a id="sym-1402391"></a>

## Chaos::Softs::FCollectionPropertyConstFacade::GetWeightedFloatValue

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 126 · function

```
FVector2f Chaos::Softs::FCollectionPropertyConstFacade::GetWeightedFloatValue(const FName & Key,const float & Default=0.f,int32 * OutKeyIndex=nullptr) const
```

AST · строки 126–129

```
128 Возвращает SafeGet(Key, [this](int32 KeyIndex)->FVector2f { return GetWeightedFloatValue(KeyIndex); }, FVector2f(Default), OutKeyIndex)
```

<a id="sym-1402392"></a>

## Chaos::Softs::FCollectionPropertyConstFacade::GetWeightedFloatValue::__anon1712b7980402

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 128 · function

```
FVector2f Chaos::Softs::FCollectionPropertyConstFacade::GetWeightedFloatValue::__anon1712b7980402(int32 KeyIndex)
```

Лямбда AST · строки 128–128

```
128 Захват лямбды — [this]
128 Возвращает GetWeightedFloatValue(KeyIndex)
```

<a id="sym-1402393"></a>

## Chaos::Softs::FCollectionPropertyConstFacade::GetWeightedFloatValue

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 131 · function

```
FVector2f Chaos::Softs::FCollectionPropertyConstFacade::GetWeightedFloatValue(const FName & Key,const FVector2f & Default,int32 * OutKeyIndex=nullptr) const
```

AST · строки 131–134

```
133 Возвращает SafeGet(Key, [this](int32 KeyIndex)->FVector2f { return GetWeightedFloatValue(KeyIndex); }, Default, OutKeyIndex)
```

<a id="sym-1402394"></a>

## Chaos::Softs::FCollectionPropertyConstFacade::GetWeightedFloatValue::__anon1712b7980502

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 133 · function

```
FVector2f Chaos::Softs::FCollectionPropertyConstFacade::GetWeightedFloatValue::__anon1712b7980502(int32 KeyIndex)
```

Лямбда AST · строки 133–133

```
133 Захват лямбды — [this]
133 Возвращает GetWeightedFloatValue(KeyIndex)
```

<a id="sym-1402395"></a>

## Chaos::Softs::FCollectionPropertyConstFacade::GetValue

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 137 · function

```
T Chaos::Softs::FCollectionPropertyConstFacade::GetValue(const FName & Key,const T & Default=T (0),int32 * OutKeyIndex=nullptr) const
```

AST · строки 137–140

```
139 Возвращает SafeGet(Key, [this](int32 KeyIndex)->T { return GetValue<T>(KeyIndex); }, Default, OutKeyIndex)
```

<a id="sym-1402396"></a>

## Chaos::Softs::FCollectionPropertyConstFacade::GetValue::__anon1712b7980602

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 139 · function

```
T Chaos::Softs::FCollectionPropertyConstFacade::GetValue::__anon1712b7980602(int32 KeyIndex)
```

Лямбда AST · строки 139–139

```
139 Захват лямбды — [this]
139 Возвращает GetValue<T>(KeyIndex)
```

<a id="sym-1402397"></a>

## Chaos::Softs::FCollectionPropertyConstFacade::GetStringValue

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 142 · function

```
FString Chaos::Softs::FCollectionPropertyConstFacade::GetStringValue(const FName & Key,const FString & Default="",int32 * OutKeyIndex=nullptr) const
```

AST · строки 142–145

```
144 Возвращает SafeGet(Key, [this](int32 KeyIndex)->FString { return GetStringValue(KeyIndex); }, Default, OutKeyIndex)
```

<a id="sym-1402398"></a>

## Chaos::Softs::FCollectionPropertyConstFacade::GetStringValue::__anon1712b7980702

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 144 · function

```
FString Chaos::Softs::FCollectionPropertyConstFacade::GetStringValue::__anon1712b7980702(int32 KeyIndex)
```

Лямбда AST · строки 144–144

```
144 Захват лямбды — [this]
144 Возвращает GetStringValue(KeyIndex)
```

<a id="sym-1402399"></a>

## Chaos::Softs::FCollectionPropertyConstFacade::GetFlags

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 147 · function

```
ECollectionPropertyFlags Chaos::Softs::FCollectionPropertyConstFacade::GetFlags(const FName & Key,uint8 Default=0,int32 * OutKeyIndex=nullptr) const
```

AST · строки 147–150

```
149 Возвращает SafeGet(Key, [this](int32 KeyIndex)->ECollectionPropertyFlags { return GetFlags(KeyIndex); }, (ECollectionPropertyFlags)Default, OutKeyIndex)
```

<a id="sym-1402400"></a>

## Chaos::Softs::FCollectionPropertyConstFacade::GetFlags::__anon1712b7980802

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 149 · function

```
ECollectionPropertyFlags Chaos::Softs::FCollectionPropertyConstFacade::GetFlags::__anon1712b7980802(int32 KeyIndex)
```

Лямбда AST · строки 149–149

```
149 Захват лямбды — [this]
149 Возвращает GetFlags(KeyIndex)
```

<a id="sym-1402401"></a>

## Chaos::Softs::FCollectionPropertyConstFacade::IsEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 152 · function

```
bool Chaos::Softs::FCollectionPropertyConstFacade::IsEnabled(const FName & Key,bool bDefault=false,int32 * OutKeyIndex=nullptr) const
```

AST · строки 152–155

```
154 Возвращает SafeGet(Key, [this](int32 KeyIndex)->bool { return IsEnabled(KeyIndex); }, bDefault, OutKeyIndex)
```

<a id="sym-1402402"></a>

## Chaos::Softs::FCollectionPropertyConstFacade::IsEnabled::__anon1712b7980902

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 154 · function

```
bool Chaos::Softs::FCollectionPropertyConstFacade::IsEnabled::__anon1712b7980902(int32 KeyIndex)
```

Лямбда AST · строки 154–154

```
154 Захват лямбды — [this]
154 Возвращает IsEnabled(KeyIndex)
```

<a id="sym-1402403"></a>

## Chaos::Softs::FCollectionPropertyConstFacade::IsAnimatable

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 157 · function

```
bool Chaos::Softs::FCollectionPropertyConstFacade::IsAnimatable(const FName & Key,bool bDefault=false,int32 * OutKeyIndex=nullptr) const
```

AST · строки 157–160

```
159 Возвращает SafeGet(Key, [this](int32 KeyIndex)->bool { return IsAnimatable(KeyIndex); }, bDefault, OutKeyIndex)
```

<a id="sym-1402404"></a>

## Chaos::Softs::FCollectionPropertyConstFacade::IsAnimatable::__anon1712b7980a02

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 159 · function

```
bool Chaos::Softs::FCollectionPropertyConstFacade::IsAnimatable::__anon1712b7980a02(int32 KeyIndex)
```

Лямбда AST · строки 159–159

```
159 Захват лямбды — [this]
159 Возвращает IsAnimatable(KeyIndex)
```

<a id="sym-1402405"></a>

## Chaos::Softs::FCollectionPropertyConstFacade::IsLegacy

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 162 · function

```
bool Chaos::Softs::FCollectionPropertyConstFacade::IsLegacy(const FName & Key,bool bDefault=false,int32 * OutKeyIndex=nullptr) const
```

AST · строки 162–165

```
164 Возвращает SafeGet(Key, [this](int32 KeyIndex)->bool { return IsLegacy(KeyIndex); }, bDefault, OutKeyIndex)
```

<a id="sym-1402406"></a>

## Chaos::Softs::FCollectionPropertyConstFacade::IsLegacy::__anon1712b7980b02

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 164 · function

```
bool Chaos::Softs::FCollectionPropertyConstFacade::IsLegacy::__anon1712b7980b02(int32 KeyIndex)
```

Лямбда AST · строки 164–164

```
164 Захват лямбды — [this]
164 Возвращает IsLegacy(KeyIndex)
```

<a id="sym-1402407"></a>

## Chaos::Softs::FCollectionPropertyConstFacade::IsIntrinsic

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 167 · function

```
bool Chaos::Softs::FCollectionPropertyConstFacade::IsIntrinsic(const FName & Key,bool bDefault=false,int32 * OutKeyIndex=nullptr) const
```

AST · строки 167–170

```
169 Возвращает SafeGet(Key, [this](int32 KeyIndex)->bool { return IsIntrinsic(KeyIndex); }, bDefault, OutKeyIndex)
```

<a id="sym-1402408"></a>

## Chaos::Softs::FCollectionPropertyConstFacade::IsIntrinsic::__anon1712b7980c02

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 169 · function

```
bool Chaos::Softs::FCollectionPropertyConstFacade::IsIntrinsic::__anon1712b7980c02(int32 KeyIndex)
```

Лямбда AST · строки 169–169

```
169 Захват лямбды — [this]
169 Возвращает IsIntrinsic(KeyIndex)
```

<a id="sym-1402409"></a>

## Chaos::Softs::FCollectionPropertyConstFacade::IsStringDirty

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 172 · function

```
bool Chaos::Softs::FCollectionPropertyConstFacade::IsStringDirty(const FName & Key,bool bDefault=false,int32 * OutKeyIndex=nullptr) const
```

AST · строки 172–175

```
174 Возвращает SafeGet(Key, [this](int32 KeyIndex)->bool { return IsStringDirty(KeyIndex); }, bDefault, OutKeyIndex)
```

<a id="sym-1402410"></a>

## Chaos::Softs::FCollectionPropertyConstFacade::IsStringDirty::__anon1712b7980d02

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 174 · function

```
bool Chaos::Softs::FCollectionPropertyConstFacade::IsStringDirty::__anon1712b7980d02(int32 KeyIndex)
```

Лямбда AST · строки 174–174

```
174 Захват лямбды — [this]
174 Возвращает IsStringDirty(KeyIndex)
```

<a id="sym-1402411"></a>

## Chaos::Softs::FCollectionPropertyConstFacade::IsDirty

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 177 · function

```
bool Chaos::Softs::FCollectionPropertyConstFacade::IsDirty(const FName & Key,bool bDefault=false,int32 * OutKeyIndex=nullptr) const
```

AST · строки 177–180

```
179 Возвращает SafeGet(Key, [this](int32 KeyIndex)->bool { return IsDirty(KeyIndex); }, bDefault, OutKeyIndex)
```

<a id="sym-1402412"></a>

## Chaos::Softs::FCollectionPropertyConstFacade::IsDirty::__anon1712b7980e02

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 179 · function

```
bool Chaos::Softs::FCollectionPropertyConstFacade::IsDirty::__anon1712b7980e02(int32 KeyIndex)
```

Лямбда AST · строки 179–179

```
179 Захват лямбды — [this]
179 Возвращает IsDirty(KeyIndex)
```

<a id="sym-1402413"></a>

## Chaos::Softs::FCollectionPropertyConstFacade::IsInterpolable

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 182 · function

```
bool Chaos::Softs::FCollectionPropertyConstFacade::IsInterpolable(const FName & Key,bool bDefault=false,int32 * OutKeyIndex=nullptr) const
```

AST · строки 182–185

```
184 Возвращает SafeGet(Key, [this](int32 KeyIndex)->bool { return IsInterpolable(KeyIndex); }, bDefault, OutKeyIndex)
```

<a id="sym-1402414"></a>

## Chaos::Softs::FCollectionPropertyConstFacade::IsInterpolable::__anon1712b7980f02

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 184 · function

```
bool Chaos::Softs::FCollectionPropertyConstFacade::IsInterpolable::__anon1712b7980f02(int32 KeyIndex)
```

Лямбда AST · строки 184–184

```
184 Захват лямбды — [this]
184 Возвращает IsInterpolable(KeyIndex)
```

<a id="sym-1402415"></a>

## Chaos::Softs::FCollectionPropertyConstFacade::GetLowValue

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 190 · function

```
T Chaos::Softs::FCollectionPropertyConstFacade::GetLowValue(const StringType Key,const T & Default=T (0),int32 * OutKeyIndex=nullptr) const
```

AST · строки 190–193

```
192 Возвращает SafeGet(FName(Key), [this](int32 KeyIndex)->T { return GetLowValue<T>(KeyIndex); }, Default, OutKeyIndex)
```

<a id="sym-1402416"></a>

## Chaos::Softs::FCollectionPropertyConstFacade::GetLowValue::__anon1712b7981002

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 192 · function

```
T Chaos::Softs::FCollectionPropertyConstFacade::GetLowValue::__anon1712b7981002(int32 KeyIndex)
```

Лямбда AST · строки 192–192

```
192 Захват лямбды — [this]
192 Возвращает GetLowValue<T>(KeyIndex)
```

<a id="sym-1402417"></a>

## Chaos::Softs::FCollectionPropertyConstFacade::GetHighValue

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 197 · function

```
T Chaos::Softs::FCollectionPropertyConstFacade::GetHighValue(const StringType Key,const T & Default=T (0),int32 * OutKeyIndex=nullptr) const
```

AST · строки 197–200

```
199 Возвращает SafeGet(FName(Key), [this](int32 KeyIndex)->T { return GetHighValue<T>(KeyIndex); }, Default, OutKeyIndex)
```

<a id="sym-1402418"></a>

## Chaos::Softs::FCollectionPropertyConstFacade::GetHighValue::__anon1712b7981102

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 199 · function

```
T Chaos::Softs::FCollectionPropertyConstFacade::GetHighValue::__anon1712b7981102(int32 KeyIndex)
```

Лямбда AST · строки 199–199

```
199 Захват лямбды — [this]
199 Возвращает GetHighValue<T>(KeyIndex)
```

<a id="sym-1402419"></a>

## Chaos::Softs::FCollectionPropertyConstFacade::GetWeightedValue

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 204 · function

```
TPair<T,T> Chaos::Softs::FCollectionPropertyConstFacade::GetWeightedValue(const StringType Key,const T & Default=T (0),int32 * OutKeyIndex=nullptr) const
```

AST · строки 204–207

```
206 Возвращает SafeGet(FName(Key), [this](int32 KeyIndex)->TPair<T, T> { return GetWeightedValue<T>(KeyIndex); }, MakeTuple(Default, Default), OutKeyIndex)
```

<a id="sym-1402420"></a>

## Chaos::Softs::FCollectionPropertyConstFacade::GetWeightedValue::__anon1712b7981202

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 206 · function

```
TPair<T,T> Chaos::Softs::FCollectionPropertyConstFacade::GetWeightedValue::__anon1712b7981202(int32 KeyIndex)
```

Лямбда AST · строки 206–206

```
206 Захват лямбды — [this]
206 Возвращает GetWeightedValue<T>(KeyIndex)
```

<a id="sym-1402421"></a>

## Chaos::Softs::FCollectionPropertyConstFacade::GetWeightedFloatValue

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 211 · function

```
FVector2f Chaos::Softs::FCollectionPropertyConstFacade::GetWeightedFloatValue(const StringType Key,const float & Default=0.f,int32 * OutKeyIndex=nullptr) const
```

AST · строки 211–214

```
213 Возвращает SafeGet(FName(Key), [this](int32 KeyIndex)->FVector2f { return GetWeightedFloatValue(KeyIndex); }, FVector2f(Default), OutKeyIndex)
```

<a id="sym-1402422"></a>

## Chaos::Softs::FCollectionPropertyConstFacade::GetWeightedFloatValue::__anon1712b7981302

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 213 · function

```
FVector2f Chaos::Softs::FCollectionPropertyConstFacade::GetWeightedFloatValue::__anon1712b7981302(int32 KeyIndex)
```

Лямбда AST · строки 213–213

```
213 Захват лямбды — [this]
213 Возвращает GetWeightedFloatValue(KeyIndex)
```

<a id="sym-1402423"></a>

## Chaos::Softs::FCollectionPropertyConstFacade::GetWeightedFloatValue

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 218 · function

```
FVector2f Chaos::Softs::FCollectionPropertyConstFacade::GetWeightedFloatValue(const StringType Key,const FVector2f & Default,int32 * OutKeyIndex=nullptr) const
```

AST · строки 218–221

```
220 Возвращает SafeGet(FName(Key), [this](int32 KeyIndex)->FVector2f { return GetWeightedFloatValue(KeyIndex); }, Default, OutKeyIndex)
```

<a id="sym-1402424"></a>

## Chaos::Softs::FCollectionPropertyConstFacade::GetWeightedFloatValue::__anon1712b7981402

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 220 · function

```
FVector2f Chaos::Softs::FCollectionPropertyConstFacade::GetWeightedFloatValue::__anon1712b7981402(int32 KeyIndex)
```

Лямбда AST · строки 220–220

```
220 Захват лямбды — [this]
220 Возвращает GetWeightedFloatValue(KeyIndex)
```

<a id="sym-1402425"></a>

## Chaos::Softs::FCollectionPropertyConstFacade::GetValue

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 225 · function

```
T Chaos::Softs::FCollectionPropertyConstFacade::GetValue(const StringType Key,const T & Default=T (0),int32 * OutKeyIndex=nullptr) const
```

AST · строки 225–228

```
227 Возвращает SafeGet(FName(Key), [this](int32 KeyIndex)->T { return GetValue<T>(KeyIndex); }, Default, OutKeyIndex)
```

<a id="sym-1402426"></a>

## Chaos::Softs::FCollectionPropertyConstFacade::GetValue::__anon1712b7981502

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 227 · function

```
T Chaos::Softs::FCollectionPropertyConstFacade::GetValue::__anon1712b7981502(int32 KeyIndex)
```

Лямбда AST · строки 227–227

```
227 Захват лямбды — [this]
227 Возвращает GetValue<T>(KeyIndex)
```

<a id="sym-1402427"></a>

## Chaos::Softs::FCollectionPropertyConstFacade::GetStringValue

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 232 · function

```
FString Chaos::Softs::FCollectionPropertyConstFacade::GetStringValue(const StringType Key,const FString & Default="",int32 * OutKeyIndex=nullptr) const
```

AST · строки 232–235

```
234 Возвращает SafeGet(FName(Key), [this](int32 KeyIndex)->FString { return GetStringValue(KeyIndex); }, Default, OutKeyIndex)
```

<a id="sym-1402428"></a>

## Chaos::Softs::FCollectionPropertyConstFacade::GetStringValue::__anon1712b7981602

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 234 · function

```
FString Chaos::Softs::FCollectionPropertyConstFacade::GetStringValue::__anon1712b7981602(int32 KeyIndex)
```

Лямбда AST · строки 234–234

```
234 Захват лямбды — [this]
234 Возвращает GetStringValue(KeyIndex)
```

<a id="sym-1402429"></a>

## Chaos::Softs::FCollectionPropertyConstFacade::GetFlags

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 239 · function

```
ECollectionPropertyFlags Chaos::Softs::FCollectionPropertyConstFacade::GetFlags(const StringType Key,uint8 Default=0,int32 * OutKeyIndex=nullptr) const
```

AST · строки 239–242

```
241 Возвращает SafeGet(FName(Key), [this](int32 KeyIndex)->ECollectionPropertyFlags { return GetFlags(KeyIndex); }, (ECollectionPropertyFlags)Default, OutKeyIndex)
```

<a id="sym-1402430"></a>

## Chaos::Softs::FCollectionPropertyConstFacade::GetFlags::__anon1712b7981702

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 241 · function

```
ECollectionPropertyFlags Chaos::Softs::FCollectionPropertyConstFacade::GetFlags::__anon1712b7981702(int32 KeyIndex)
```

Лямбда AST · строки 241–241

```
241 Захват лямбды — [this]
241 Возвращает GetFlags(KeyIndex)
```

<a id="sym-1402431"></a>

## Chaos::Softs::FCollectionPropertyConstFacade::IsEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 246 · function

```
bool Chaos::Softs::FCollectionPropertyConstFacade::IsEnabled(const StringType Key,bool bDefault=false,int32 * OutKeyIndex=nullptr) const
```

AST · строки 246–249

```
248 Возвращает SafeGet(FName(Key), [this](int32 KeyIndex)->bool { return IsEnabled(KeyIndex); }, bDefault, OutKeyIndex)
```

<a id="sym-1402432"></a>

## Chaos::Softs::FCollectionPropertyConstFacade::IsEnabled::__anon1712b7981802

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 248 · function

```
bool Chaos::Softs::FCollectionPropertyConstFacade::IsEnabled::__anon1712b7981802(int32 KeyIndex)
```

Лямбда AST · строки 248–248

```
248 Захват лямбды — [this]
248 Возвращает IsEnabled(KeyIndex)
```

<a id="sym-1402433"></a>

## Chaos::Softs::FCollectionPropertyConstFacade::IsAnimatable

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 253 · function

```
bool Chaos::Softs::FCollectionPropertyConstFacade::IsAnimatable(const StringType Key,bool bDefault=false,int32 * OutKeyIndex=nullptr) const
```

AST · строки 253–256

```
255 Возвращает SafeGet(FName(Key), [this](int32 KeyIndex)->bool { return IsAnimatable(KeyIndex); }, bDefault, OutKeyIndex)
```

<a id="sym-1402434"></a>

## Chaos::Softs::FCollectionPropertyConstFacade::IsAnimatable::__anon1712b7981902

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 255 · function

```
bool Chaos::Softs::FCollectionPropertyConstFacade::IsAnimatable::__anon1712b7981902(int32 KeyIndex)
```

Лямбда AST · строки 255–255

```
255 Захват лямбды — [this]
255 Возвращает IsAnimatable(KeyIndex)
```

<a id="sym-1402435"></a>

## Chaos::Softs::FCollectionPropertyConstFacade::IsLegacy

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 260 · function

```
bool Chaos::Softs::FCollectionPropertyConstFacade::IsLegacy(const StringType Key,bool bDefault=false,int32 * OutKeyIndex=nullptr) const
```

AST · строки 260–263

```
262 Возвращает SafeGet(FName(Key), [this](int32 KeyIndex)->bool { return IsLegacy(KeyIndex); }, bDefault, OutKeyIndex)
```

<a id="sym-1402436"></a>

## Chaos::Softs::FCollectionPropertyConstFacade::IsLegacy::__anon1712b7981a02

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 262 · function

```
bool Chaos::Softs::FCollectionPropertyConstFacade::IsLegacy::__anon1712b7981a02(int32 KeyIndex)
```

Лямбда AST · строки 262–262

```
262 Захват лямбды — [this]
262 Возвращает IsLegacy(KeyIndex)
```

<a id="sym-1402437"></a>

## Chaos::Softs::FCollectionPropertyConstFacade::IsIntrinsic

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 267 · function

```
bool Chaos::Softs::FCollectionPropertyConstFacade::IsIntrinsic(const StringType Key,bool bDefault=false,int32 * OutKeyIndex=nullptr) const
```

AST · строки 267–270

```
269 Возвращает SafeGet(FName(Key), [this](int32 KeyIndex)->bool { return IsIntrinsic(KeyIndex); }, bDefault, OutKeyIndex)
```

<a id="sym-1402438"></a>

## Chaos::Softs::FCollectionPropertyConstFacade::IsIntrinsic::__anon1712b7981b02

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 269 · function

```
bool Chaos::Softs::FCollectionPropertyConstFacade::IsIntrinsic::__anon1712b7981b02(int32 KeyIndex)
```

Лямбда AST · строки 269–269

```
269 Захват лямбды — [this]
269 Возвращает IsIntrinsic(KeyIndex)
```

<a id="sym-1402439"></a>

## Chaos::Softs::FCollectionPropertyConstFacade::IsStringDirty

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 274 · function

```
bool Chaos::Softs::FCollectionPropertyConstFacade::IsStringDirty(const StringType Key,bool bDefault=false,int32 * OutKeyIndex=nullptr) const
```

AST · строки 274–277

```
276 Возвращает SafeGet(FName(Key), [this](int32 KeyIndex)->bool { return IsStringDirty(KeyIndex); }, bDefault, OutKeyIndex)
```

<a id="sym-1402440"></a>

## Chaos::Softs::FCollectionPropertyConstFacade::IsStringDirty::__anon1712b7981c02

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 276 · function

```
bool Chaos::Softs::FCollectionPropertyConstFacade::IsStringDirty::__anon1712b7981c02(int32 KeyIndex)
```

Лямбда AST · строки 276–276

```
276 Захват лямбды — [this]
276 Возвращает IsStringDirty(KeyIndex)
```

<a id="sym-1402441"></a>

## Chaos::Softs::FCollectionPropertyConstFacade::IsDirty

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 281 · function

```
bool Chaos::Softs::FCollectionPropertyConstFacade::IsDirty(const StringType Key,bool bDefault=false,int32 * OutKeyIndex=nullptr) const
```

AST · строки 281–284

```
283 Возвращает SafeGet(FName(Key), [this](int32 KeyIndex)->bool { return IsDirty(KeyIndex); }, bDefault, OutKeyIndex)
```

<a id="sym-1402442"></a>

## Chaos::Softs::FCollectionPropertyConstFacade::IsDirty::__anon1712b7981d02

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 283 · function

```
bool Chaos::Softs::FCollectionPropertyConstFacade::IsDirty::__anon1712b7981d02(int32 KeyIndex)
```

Лямбда AST · строки 283–283

```
283 Захват лямбды — [this]
283 Возвращает IsDirty(KeyIndex)
```

<a id="sym-1402443"></a>

## Chaos::Softs::FCollectionPropertyConstFacade::IsInterpolable

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 288 · function

```
bool Chaos::Softs::FCollectionPropertyConstFacade::IsInterpolable(const StringType Key,bool bDefault=false,int32 * OutKeyIndex=nullptr) const
```

AST · строки 288–291

```
290 Возвращает SafeGet(FName(Key), [this](int32 KeyIndex)->bool { return IsInterpolable(KeyIndex); }, bDefault, OutKeyIndex)
```

<a id="sym-1402444"></a>

## Chaos::Softs::FCollectionPropertyConstFacade::IsInterpolable::__anon1712b7981e02

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 290 · function

```
bool Chaos::Softs::FCollectionPropertyConstFacade::IsInterpolable::__anon1712b7981e02(int32 KeyIndex)
```

Лямбда AST · строки 290–290

```
290 Захват лямбды — [this]
290 Возвращает IsInterpolable(KeyIndex)
```

<a id="sym-1402445"></a>

## Chaos::Softs::GetTypeHash

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 293 · function

```
::uint32 Chaos::Softs::GetTypeHash(const Chaos::Softs::FCollectionPropertyConstFacade & PropertyFacade)
```

AST · строки 293–305

```
295 Объявляет — uint32 Hash = 0;
296 Если (PropertyFacade.IsValid())
298   Записывает в Hash значение GetArrayHash(PropertyFacade.KeyNameArray.GetData(), PropertyFacade.KeyNameArray.Num(), Hash)
299   Записывает в Hash значение GetArrayHash(PropertyFacade.LowValueArray.GetData(), PropertyFacade.LowValueArray.Num(), Hash)
300   Записывает в Hash значение GetArrayHash(PropertyFacade.HighValueArray.GetData(), PropertyFacade.HighValueArray.Num(), Hash)
301   Записывает в Hash значение GetArrayHash(PropertyFacade.StringValueArray.GetData(), PropertyFacade.StringValueArray.Num(), Hash)
302   Записывает в Hash значение GetArrayHash(PropertyFacade.FlagsArray.GetData(), PropertyFacade.FlagsArray.Num(), Hash)
304 Возвращает Hash
```

<a id="sym-1402446"></a>

## Chaos::Softs::FCollectionPropertyConstFacade::AreValuesEqual

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 308 · function

```
bool Chaos::Softs::FCollectionPropertyConstFacade::AreValuesEqual(const FCollectionPropertyConstFacade & Facade,int32 KeyIndex,const FCollectionPropertyConstFacade & Other,int32 OtherKeyIndex)
```

AST · строки 308–315

```
310 Возвращает Facade.GetLowValue<FVector3f>(KeyIndex) == Other.GetLowValue<FVector3f>(OtherKeyIndex) && Facade.GetHighValue<FVector3f>(KeyIndex) == Other.GetHighValue<FVector3f>(OtherKeyIndex) && Facade.GetStringValue(KeyIndex) == Other.GetStringValue(OtherKeyIndex) && EnumOnlyContainsFlags(Facade.GetFlags(KeyIndex) ^ Other.GetFlags(OtherKeyIndex), ECollectionPropertyFlags::Dirty | ECollectionPropertyFlags::StringDirty)
```

<a id="sym-1402447"></a>

## Chaos::Softs::FCollectionPropertyConstFacade::AreValuesEqual

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 318 · function

```
bool Chaos::Softs::FCollectionPropertyConstFacade::AreValuesEqual(const FCollectionPropertyConstFacade & Facade,const FCollectionPropertyConstFacade & Other,int32 KeyIndex)
```

Возвращает результат AreValuesEqual с аргументами Facade, KeyIndex, Other, KeyIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 318–321

```
320 Возвращает AreValuesEqual(Facade, KeyIndex, Other, KeyIndex)
```

<a id="sym-1402448"></a>

## Chaos::Softs::FCollectionPropertyConstFacade::FCollectionPropertyConstFacade

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 325 · prototype

```
Chaos::Softs::FCollectionPropertyConstFacade::FCollectionPropertyConstFacade(const TSharedPtr<const FManagedArrayCollection> & InManagedArrayCollection,ENoInit)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395060)

Комментарий исходника

```
No init constructor for FCollectionPropertyFacade
```

<a id="sym-1402449"></a>

## Chaos::Softs::FCollectionPropertyConstFacade::UpdateArrays

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 328 · prototype

```
void Chaos::Softs::FCollectionPropertyConstFacade::UpdateArrays()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395063)

Комментарий исходника

```
Update the array views
```

<a id="sym-1402450"></a>

## Chaos::Softs::FCollectionPropertyConstFacade::RebuildKeyIndices

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 331 · prototype

```
void Chaos::Softs::FCollectionPropertyConstFacade::RebuildKeyIndices()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395064)

Комментарий исходника

```
Rebuild the search map
```

<a id="sym-1402451"></a>

## Chaos::Softs::FCollectionPropertyConstFacade::SafeGet

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 334 · function

```
ReturnType Chaos::Softs::FCollectionPropertyConstFacade::SafeGet(const FName & Key,CallableType && Callable,ReturnType Default,int32 * OutKeyIndex) const
```

AST · строки 334–342

```
336 Объявляет — const int32 KeyIndex = GetKeyNameIndex(Key);
337 Если (OutKeyIndex)
339   Записывает в *OutKeyIndex значение KeyIndex
341 Возвращает KeyIndex != INDEX_NONE ? Callable(KeyIndex) : Default
```

<a id="sym-1402452"></a>

## Chaos::Softs::FCollectionPropertyConstFacade::SafeGet

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 346 · function

```
ReturnType Chaos::Softs::FCollectionPropertyConstFacade::SafeGet(const StringKeyType Key,CallableType && Callable,ReturnType Default,int32 * OutKeyIndex) const
```

AST · строки 346–349

```
348 Возвращает SafeGet(FName(Key), Callable, Default, OutKeyIndex)
```

<a id="sym-1402453"></a>

## Chaos::Softs::FCollectionPropertyConstFacade::GetValue

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 352 · prototype

```
T Chaos::Softs::FCollectionPropertyConstFacade::GetValue(int32 KeyIndex,const TConstArrayView<ElementType> & ValueArray) const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395065)

<a id="sym-1402454"></a>

## Chaos::Softs::FCollectionPropertyConstFacade::GetArray

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 355 · prototype

```
TConstArrayView<T> Chaos::Softs::FCollectionPropertyConstFacade::GetArray(const FName & Name) const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395077)

<a id="sym-1402455"></a>

## Chaos::Softs::FCollectionPropertyConstFacade::HasAnyFlags

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 357 · function

```
bool Chaos::Softs::FCollectionPropertyConstFacade::HasAnyFlags(int32 KeyIndex,ECollectionPropertyFlags Flags) const
```

AST · строки 357–357

```
357 Возвращает EnumHasAnyFlags(GetValue<ECollectionPropertyFlags, uint8>(KeyIndex, FlagsArray), Flags)
```

<a id="sym-1402456"></a>

## Chaos::Softs::FCollectionPropertyFacade::FCollectionPropertyFacade

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 390 · prototype

```
Chaos::Softs::FCollectionPropertyFacade::FCollectionPropertyFacade(const TSharedPtr<FManagedArrayCollection> & InManagedArrayCollection)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395078)

<a id="sym-1402457"></a>

## Chaos::Softs::FCollectionPropertyFacade::~FCollectionPropertyFacade

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 391 · prototype

```
Chaos::Softs::FCollectionPropertyFacade::~FCollectionPropertyFacade()
```

Явное объявление · строки 391–391

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1402458"></a>

## Chaos::Softs::FCollectionPropertyFacade::FCollectionPropertyFacade

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 393 · prototype

```
Chaos::Softs::FCollectionPropertyFacade::FCollectionPropertyFacade()
```

Явное объявление · строки 393–393

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1402459"></a>

## Chaos::Softs::FCollectionPropertyFacade::FCollectionPropertyFacade

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 394 · prototype

```
Chaos::Softs::FCollectionPropertyFacade::FCollectionPropertyFacade(const FCollectionPropertyFacade &)
```

Явное объявление · строки 394–394

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1402460"></a>

## Chaos::Softs::FCollectionPropertyFacade::operator =

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 395 · prototype

```
FCollectionPropertyFacade & Chaos::Softs::FCollectionPropertyFacade::operator =(const FCollectionPropertyFacade &)
```

Явное объявление · строки 395–395

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1402461"></a>

## Chaos::Softs::FCollectionPropertyFacade::FCollectionPropertyFacade

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 397 · prototype

```
Chaos::Softs::FCollectionPropertyFacade::FCollectionPropertyFacade(FCollectionPropertyFacade &&)
```

Явное объявление · строки 397–397

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1402462"></a>

## Chaos::Softs::FCollectionPropertyFacade::operator =

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 398 · prototype

```
FCollectionPropertyFacade & Chaos::Softs::FCollectionPropertyFacade::operator =(FCollectionPropertyFacade &&)
```

Явное объявление · строки 398–398

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1402463"></a>

## Chaos::Softs::FCollectionPropertyFacade::SetLowValue

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 402 · function

```
void Chaos::Softs::FCollectionPropertyFacade::SetLowValue(int32 KeyIndex,const T & Value)
```

AST · строки 402–402

```
402 Вызывает SetValue(KeyIndex, ModifyLowValueArray(), FVector3f(Value))
```

<a id="sym-1402464"></a>

## Chaos::Softs::FCollectionPropertyFacade::SetHighValue

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 405 · function

```
void Chaos::Softs::FCollectionPropertyFacade::SetHighValue(int32 KeyIndex,const T & Value)
```

AST · строки 405–405

```
405 Вызывает SetValue(KeyIndex, ModifyHighValueArray(), FVector3f(Value))
```

<a id="sym-1402465"></a>

## Chaos::Softs::FCollectionPropertyFacade::SetWeightedValue

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 408 · function

```
void Chaos::Softs::FCollectionPropertyFacade::SetWeightedValue(int32 KeyIndex,const T & LowValue,const T & HighValue)
```

AST · строки 408–408

```
408 Вызывает SetLowValue(KeyIndex, LowValue)
408 Вызывает SetHighValue(KeyIndex, HighValue)
```

<a id="sym-1402466"></a>

## Chaos::Softs::FCollectionPropertyFacade::SetWeightedFloatValue

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 410 · function

```
void Chaos::Softs::FCollectionPropertyFacade::SetWeightedFloatValue(int32 KeyIndex,const FVector2f & Value)
```

AST · строки 410–410

```
410 Вызывает SetLowValue<float>(KeyIndex, Value.X)
410 Вызывает SetHighValue<float>(KeyIndex, Value.Y)
```

<a id="sym-1402467"></a>

## Chaos::Softs::FCollectionPropertyFacade::SetValue

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 413 · function

```
void Chaos::Softs::FCollectionPropertyFacade::SetValue(int32 KeyIndex,const T & Value)
```

Передаёт управление SetWeightedValue с аргументами KeyIndex, Value, Value. Сам вызов записан как отдельная инструкция.

AST · строки 413–413

```
413 Вызывает SetWeightedValue(KeyIndex, Value, Value)
```

<a id="sym-1402468"></a>

## Chaos::Softs::FCollectionPropertyFacade::SetStringValue

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 415 · function

```
void Chaos::Softs::FCollectionPropertyFacade::SetStringValue(int32 KeyIndex,const FString & Value)
```

AST · строки 415–415

```
415 Если (StringValueArray[KeyIndex] != Value)
415   Записывает в ModifyStringValueArray()[KeyIndex] значение Value
415   Вызывает SetStringDirty(KeyIndex)
```

<a id="sym-1402469"></a>

## Chaos::Softs::FCollectionPropertyFacade::SetFlags

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 418 · prototype

```
void Chaos::Softs::FCollectionPropertyFacade::SetFlags(int32 KeyIndex,ECollectionPropertyFlags Flags)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395085)

Комментарий исходника

```
SetFlags cannot be used to remove Dirty, StringDirty, Interpolable or Intrinsic flags. Use ClearDirtyFlags to remove dirty flags.
```

<a id="sym-1402470"></a>

## Chaos::Softs::FCollectionPropertyFacade::SetEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 420 · function

```
void Chaos::Softs::FCollectionPropertyFacade::SetEnabled(int32 KeyIndex,bool bEnabled)
```

Передаёт управление EnableFlags с аргументами KeyIndex, ECollectionPropertyFlags::Enabled, bEnabled. Сам вызов записан как отдельная инструкция.

AST · строки 420–420

```
420 Вызывает EnableFlags(KeyIndex, ECollectionPropertyFlags::Enabled, bEnabled)
```

<a id="sym-1402471"></a>

## Chaos::Softs::FCollectionPropertyFacade::SetAnimatable

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 421 · function

```
void Chaos::Softs::FCollectionPropertyFacade::SetAnimatable(int32 KeyIndex,bool bAnimatable)
```

Передаёт управление EnableFlags с аргументами KeyIndex, ECollectionPropertyFlags::Animatable, bAnimatable. Сам вызов записан как отдельная инструкция.

AST · строки 421–421

```
421 Вызывает EnableFlags(KeyIndex, ECollectionPropertyFlags::Animatable, bAnimatable)
```

<a id="sym-1402472"></a>

## Chaos::Softs::FCollectionPropertyFacade::SetLegacy

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 422 · function

```
void Chaos::Softs::FCollectionPropertyFacade::SetLegacy(int32 KeyIndex,bool bLegacy)
```

Передаёт управление EnableFlags с аргументами KeyIndex, ECollectionPropertyFlags::Legacy, bLegacy. Сам вызов записан как отдельная инструкция.

AST · строки 422–422

```
422 Вызывает EnableFlags(KeyIndex, ECollectionPropertyFlags::Legacy, bLegacy)
```

<a id="sym-1402473"></a>

## Chaos::Softs::FCollectionPropertyFacade::SetIntrinsic

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 425 · function

```
void Chaos::Softs::FCollectionPropertyFacade::SetIntrinsic(int32 KeyIndex)
```

Передаёт управление EnableFlags с аргументами KeyIndex, ECollectionPropertyFlags::Intrinsic, true. Сам вызов записан как отдельная инструкция.

AST · строки 425–425

```
425 Вызывает EnableFlags(KeyIndex, ECollectionPropertyFlags::Intrinsic, true)
```

<a id="sym-1402474"></a>

## Chaos::Softs::FCollectionPropertyFacade::SetDirty

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 426 · function

```
void Chaos::Softs::FCollectionPropertyFacade::SetDirty(int32 KeyIndex)
```

Передаёт управление EnableFlags с аргументами KeyIndex, ECollectionPropertyFlags::Dirty, true. Сам вызов записан как отдельная инструкция.

AST · строки 426–426

```
426 Вызывает EnableFlags(KeyIndex, ECollectionPropertyFlags::Dirty, true)
```

<a id="sym-1402475"></a>

## Chaos::Softs::FCollectionPropertyFacade::SetStringDirty

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 427 · function

```
void Chaos::Softs::FCollectionPropertyFacade::SetStringDirty(int32 KeyIndex)
```

Передаёт управление EnableFlags с аргументами KeyIndex, ECollectionPropertyFlags::StringDirty, true. Сам вызов записан как отдельная инструкция.

AST · строки 427–427

```
427 Вызывает EnableFlags(KeyIndex, ECollectionPropertyFlags::StringDirty, true)
```

<a id="sym-1402476"></a>

## Chaos::Softs::FCollectionPropertyFacade::SetInterpolable

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 428 · function

```
void Chaos::Softs::FCollectionPropertyFacade::SetInterpolable(int32 KeyIndex)
```

Передаёт управление EnableFlags с аргументами KeyIndex, ECollectionPropertyFlags::Interpolable, true. Сам вызов записан как отдельная инструкция.

AST · строки 428–428

```
428 Вызывает EnableFlags(KeyIndex, ECollectionPropertyFlags::Interpolable, true)
```

<a id="sym-1402477"></a>

## Chaos::Softs::FCollectionPropertyFacade::SetLowValue

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 432 · function

```
int32 Chaos::Softs::FCollectionPropertyFacade::SetLowValue(const FName & Key,const T & Value)
```

AST · строки 432–435

```
434 Возвращает SafeSet(Key, [this, &Value](int32 KeyIndex) { SetLowValue(KeyIndex, Value); })
```

<a id="sym-1402478"></a>

## Chaos::Softs::FCollectionPropertyFacade::SetLowValue::__anon1712b7981f02

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 434 · function

```
Chaos::Softs::FCollectionPropertyFacade::SetLowValue::__anon1712b7981f02(int32 KeyIndex)
```

Лямбда AST · строки 434–434

```
434 Захват лямбды — [this, &Value]
434 Вызывает SetLowValue(KeyIndex, Value)
```

<a id="sym-1402479"></a>

## Chaos::Softs::FCollectionPropertyFacade::SetHighValue

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 438 · function

```
int32 Chaos::Softs::FCollectionPropertyFacade::SetHighValue(const FName & Key,const T & Value)
```

AST · строки 438–441

```
440 Возвращает SafeSet(Key, [this, &Value](int32 KeyIndex) { SetHighValue(KeyIndex, Value); })
```

<a id="sym-1402480"></a>

## Chaos::Softs::FCollectionPropertyFacade::SetHighValue::__anon1712b7982002

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 440 · function

```
Chaos::Softs::FCollectionPropertyFacade::SetHighValue::__anon1712b7982002(int32 KeyIndex)
```

Лямбда AST · строки 440–440

```
440 Захват лямбды — [this, &Value]
440 Вызывает SetHighValue(KeyIndex, Value)
```

<a id="sym-1402481"></a>

## Chaos::Softs::FCollectionPropertyFacade::SetWeightedValue

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 444 · function

```
int32 Chaos::Softs::FCollectionPropertyFacade::SetWeightedValue(const FName & Key,const T & LowValue,const T & HighValue)
```

AST · строки 444–447

```
446 Возвращает SafeSet(Key, [this, &LowValue, &HighValue](int32 KeyIndex) { SetWeightedValue(KeyIndex, LowValue, HighValue); })
```

<a id="sym-1402482"></a>

## Chaos::Softs::FCollectionPropertyFacade::SetWeightedValue::__anon1712b7982102

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 446 · function

```
Chaos::Softs::FCollectionPropertyFacade::SetWeightedValue::__anon1712b7982102(int32 KeyIndex)
```

Лямбда AST · строки 446–446

```
446 Захват лямбды — [this, &LowValue, &HighValue]
446 Вызывает SetWeightedValue(KeyIndex, LowValue, HighValue)
```

<a id="sym-1402483"></a>

## Chaos::Softs::FCollectionPropertyFacade::SetWeightedFloatValue

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 449 · function

```
int32 Chaos::Softs::FCollectionPropertyFacade::SetWeightedFloatValue(const FName & Key,const FVector2f & Value)
```

AST · строки 449–452

```
451 Возвращает SafeSet(Key, [this, &Value](int32 KeyIndex) { SetWeightedFloatValue(KeyIndex, Value); })
```

<a id="sym-1402484"></a>

## Chaos::Softs::FCollectionPropertyFacade::SetWeightedFloatValue::__anon1712b7982202

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 451 · function

```
Chaos::Softs::FCollectionPropertyFacade::SetWeightedFloatValue::__anon1712b7982202(int32 KeyIndex)
```

Лямбда AST · строки 451–451

```
451 Захват лямбды — [this, &Value]
451 Вызывает SetWeightedFloatValue(KeyIndex, Value)
```

<a id="sym-1402485"></a>

## Chaos::Softs::FCollectionPropertyFacade::SetValue

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 455 · function

```
int32 Chaos::Softs::FCollectionPropertyFacade::SetValue(const FName & Key,const T & Value)
```

AST · строки 455–458

```
457 Возвращает SafeSet(Key, [this, &Value](int32 KeyIndex) { SetValue(KeyIndex, Value); })
```

<a id="sym-1402486"></a>

## Chaos::Softs::FCollectionPropertyFacade::SetValue::__anon1712b7982302

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 457 · function

```
Chaos::Softs::FCollectionPropertyFacade::SetValue::__anon1712b7982302(int32 KeyIndex)
```

Лямбда AST · строки 457–457

```
457 Захват лямбды — [this, &Value]
457 Вызывает SetValue(KeyIndex, Value)
```

<a id="sym-1402487"></a>

## Chaos::Softs::FCollectionPropertyFacade::SetStringValue

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 460 · function

```
int32 Chaos::Softs::FCollectionPropertyFacade::SetStringValue(const FName & Key,const FString & Value)
```

AST · строки 460–463

```
462 Возвращает SafeSet(Key, [this, &Value](int32 KeyIndex) { SetStringValue(KeyIndex, Value); })
```

<a id="sym-1402488"></a>

## Chaos::Softs::FCollectionPropertyFacade::SetStringValue::__anon1712b7982402

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 462 · function

```
Chaos::Softs::FCollectionPropertyFacade::SetStringValue::__anon1712b7982402(int32 KeyIndex)
```

Лямбда AST · строки 462–462

```
462 Захват лямбды — [this, &Value]
462 Вызывает SetStringValue(KeyIndex, Value)
```

<a id="sym-1402489"></a>

## Chaos::Softs::FCollectionPropertyFacade::SetFlags

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 465 · function

```
int32 Chaos::Softs::FCollectionPropertyFacade::SetFlags(const FName & Key,ECollectionPropertyFlags Flags)
```

AST · строки 465–468

```
467 Возвращает SafeSet(Key, [this, Flags](int32 KeyIndex) { SetFlags(KeyIndex, Flags); })
```

<a id="sym-1402490"></a>

## Chaos::Softs::FCollectionPropertyFacade::SetFlags::__anon1712b7982502

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 467 · function

```
Chaos::Softs::FCollectionPropertyFacade::SetFlags::__anon1712b7982502(int32 KeyIndex)
```

Лямбда AST · строки 467–467

```
467 Захват лямбды — [this, Flags]
467 Вызывает SetFlags(KeyIndex, Flags)
```

<a id="sym-1402491"></a>

## Chaos::Softs::FCollectionPropertyFacade::SetEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 470 · function

```
int32 Chaos::Softs::FCollectionPropertyFacade::SetEnabled(const FName & Key,bool bEnabled)
```

AST · строки 470–473

```
472 Возвращает SafeSet(Key, [this, bEnabled](int32 KeyIndex) { SetEnabled(KeyIndex, bEnabled); })
```

<a id="sym-1402492"></a>

## Chaos::Softs::FCollectionPropertyFacade::SetEnabled::__anon1712b7982602

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 472 · function

```
Chaos::Softs::FCollectionPropertyFacade::SetEnabled::__anon1712b7982602(int32 KeyIndex)
```

Лямбда AST · строки 472–472

```
472 Захват лямбды — [this, bEnabled]
472 Вызывает SetEnabled(KeyIndex, bEnabled)
```

<a id="sym-1402493"></a>

## Chaos::Softs::FCollectionPropertyFacade::SetAnimatable

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 475 · function

```
int32 Chaos::Softs::FCollectionPropertyFacade::SetAnimatable(const FName & Key,bool bAnimatable)
```

AST · строки 475–478

```
477 Возвращает SafeSet(Key, [this, bAnimatable](int32 KeyIndex) { SetAnimatable(KeyIndex, bAnimatable); })
```

<a id="sym-1402494"></a>

## Chaos::Softs::FCollectionPropertyFacade::SetAnimatable::__anon1712b7982702

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 477 · function

```
Chaos::Softs::FCollectionPropertyFacade::SetAnimatable::__anon1712b7982702(int32 KeyIndex)
```

Лямбда AST · строки 477–477

```
477 Захват лямбды — [this, bAnimatable]
477 Вызывает SetAnimatable(KeyIndex, bAnimatable)
```

<a id="sym-1402495"></a>

## Chaos::Softs::FCollectionPropertyFacade::SetLegacy

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 480 · function

```
int32 Chaos::Softs::FCollectionPropertyFacade::SetLegacy(const FName & Key,bool bLegacy)
```

AST · строки 480–483

```
482 Возвращает SafeSet(Key, [this, bLegacy](int32 KeyIndex) { SetLegacy(KeyIndex, bLegacy); })
```

<a id="sym-1402496"></a>

## Chaos::Softs::FCollectionPropertyFacade::SetLegacy::__anon1712b7982802

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 482 · function

```
Chaos::Softs::FCollectionPropertyFacade::SetLegacy::__anon1712b7982802(int32 KeyIndex)
```

Лямбда AST · строки 482–482

```
482 Захват лямбды — [this, bLegacy]
482 Вызывает SetLegacy(KeyIndex, bLegacy)
```

<a id="sym-1402497"></a>

## Chaos::Softs::FCollectionPropertyFacade::SetIntrinsic

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 486 · function

```
int32 Chaos::Softs::FCollectionPropertyFacade::SetIntrinsic(const FName & Key)
```

AST · строки 486–489

```
488 Возвращает SafeSet(Key, [this](int32 KeyIndex) { SetIntrinsic(KeyIndex); })
```

<a id="sym-1402498"></a>

## Chaos::Softs::FCollectionPropertyFacade::SetIntrinsic::__anon1712b7982902

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 488 · function

```
Chaos::Softs::FCollectionPropertyFacade::SetIntrinsic::__anon1712b7982902(int32 KeyIndex)
```

Лямбда AST · строки 488–488

```
488 Захват лямбды — [this]
488 Вызывает SetIntrinsic(KeyIndex)
```

<a id="sym-1402499"></a>

## Chaos::Softs::FCollectionPropertyFacade::SetDirty

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 491 · function

```
int32 Chaos::Softs::FCollectionPropertyFacade::SetDirty(const FName & Key)
```

AST · строки 491–494

```
493 Возвращает SafeSet(Key, [this](int32 KeyIndex) { SetDirty(KeyIndex); })
```

<a id="sym-1402500"></a>

## Chaos::Softs::FCollectionPropertyFacade::SetDirty::__anon1712b7982a02

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 493 · function

```
Chaos::Softs::FCollectionPropertyFacade::SetDirty::__anon1712b7982a02(int32 KeyIndex)
```

Лямбда AST · строки 493–493

```
493 Захват лямбды — [this]
493 Вызывает SetDirty(KeyIndex)
```

<a id="sym-1402501"></a>

## Chaos::Softs::FCollectionPropertyFacade::SetStringDirty

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 496 · function

```
int32 Chaos::Softs::FCollectionPropertyFacade::SetStringDirty(const FName & Key)
```

AST · строки 496–499

```
498 Возвращает SafeSet(Key, [this](int32 KeyIndex) { SetStringDirty(KeyIndex); })
```

<a id="sym-1402502"></a>

## Chaos::Softs::FCollectionPropertyFacade::SetStringDirty::__anon1712b7982b02

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 498 · function

```
Chaos::Softs::FCollectionPropertyFacade::SetStringDirty::__anon1712b7982b02(int32 KeyIndex)
```

Лямбда AST · строки 498–498

```
498 Захват лямбды — [this]
498 Вызывает SetStringDirty(KeyIndex)
```

<a id="sym-1402503"></a>

## Chaos::Softs::FCollectionPropertyFacade::SetInterpolable

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 501 · function

```
int32 Chaos::Softs::FCollectionPropertyFacade::SetInterpolable(const FName & Key)
```

AST · строки 501–504

```
503 Возвращает SafeSet(Key, [this](int32 KeyIndex) { SetInterpolable(KeyIndex); })
```

<a id="sym-1402504"></a>

## Chaos::Softs::FCollectionPropertyFacade::SetInterpolable::__anon1712b7982c02

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 503 · function

```
Chaos::Softs::FCollectionPropertyFacade::SetInterpolable::__anon1712b7982c02(int32 KeyIndex)
```

Лямбда AST · строки 503–503

```
503 Захват лямбды — [this]
503 Вызывает SetInterpolable(KeyIndex)
```

<a id="sym-1402505"></a>

## Chaos::Softs::FCollectionPropertyFacade::SetLowValue

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 509 · function

```
int32 Chaos::Softs::FCollectionPropertyFacade::SetLowValue(const StringType Key,const T & Value)
```

AST · строки 509–512

```
511 Возвращает SafeSet(FName(Key), [this, &Value](int32 KeyIndex) { SetLowValue(KeyIndex, Value); })
```

<a id="sym-1402506"></a>

## Chaos::Softs::FCollectionPropertyFacade::SetLowValue::__anon1712b7982d02

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 511 · function

```
Chaos::Softs::FCollectionPropertyFacade::SetLowValue::__anon1712b7982d02(int32 KeyIndex)
```

Лямбда AST · строки 511–511

```
511 Захват лямбды — [this, &Value]
511 Вызывает SetLowValue(KeyIndex, Value)
```

<a id="sym-1402507"></a>

## Chaos::Softs::FCollectionPropertyFacade::SetHighValue

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 516 · function

```
int32 Chaos::Softs::FCollectionPropertyFacade::SetHighValue(const StringType Key,const T & Value)
```

AST · строки 516–519

```
518 Возвращает SafeSet(FName(Key), [this, &Value](int32 KeyIndex) { SetHighValue(KeyIndex, Value); })
```

<a id="sym-1402508"></a>

## Chaos::Softs::FCollectionPropertyFacade::SetHighValue::__anon1712b7982e02

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 518 · function

```
Chaos::Softs::FCollectionPropertyFacade::SetHighValue::__anon1712b7982e02(int32 KeyIndex)
```

Лямбда AST · строки 518–518

```
518 Захват лямбды — [this, &Value]
518 Вызывает SetHighValue(KeyIndex, Value)
```

<a id="sym-1402509"></a>

## Chaos::Softs::FCollectionPropertyFacade::SetWeightedValue

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 523 · function

```
int32 Chaos::Softs::FCollectionPropertyFacade::SetWeightedValue(const StringType Key,const T & LowValue,const T & HighValue)
```

AST · строки 523–526

```
525 Возвращает SafeSet(FName(Key), [this, &LowValue, &HighValue](int32 KeyIndex) { SetWeightedValue(KeyIndex, LowValue, HighValue); })
```

<a id="sym-1402510"></a>

## Chaos::Softs::FCollectionPropertyFacade::SetWeightedValue::__anon1712b7982f02

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 525 · function

```
Chaos::Softs::FCollectionPropertyFacade::SetWeightedValue::__anon1712b7982f02(int32 KeyIndex)
```

Лямбда AST · строки 525–525

```
525 Захват лямбды — [this, &LowValue, &HighValue]
525 Вызывает SetWeightedValue(KeyIndex, LowValue, HighValue)
```

<a id="sym-1402511"></a>

## Chaos::Softs::FCollectionPropertyFacade::SetWeightedFloatValue

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 530 · function

```
int32 Chaos::Softs::FCollectionPropertyFacade::SetWeightedFloatValue(const StringType Key,const FVector2f & Value)
```

AST · строки 530–533

```
532 Возвращает SafeSet(FName(Key), [this, &Value](int32 KeyIndex) { SetWeightedFloatValue(KeyIndex, Value); })
```

<a id="sym-1402512"></a>

## Chaos::Softs::FCollectionPropertyFacade::SetWeightedFloatValue::__anon1712b7983002

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 532 · function

```
Chaos::Softs::FCollectionPropertyFacade::SetWeightedFloatValue::__anon1712b7983002(int32 KeyIndex)
```

Лямбда AST · строки 532–532

```
532 Захват лямбды — [this, &Value]
532 Вызывает SetWeightedFloatValue(KeyIndex, Value)
```

<a id="sym-1402513"></a>

## Chaos::Softs::FCollectionPropertyFacade::SetValue

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 537 · function

```
int32 Chaos::Softs::FCollectionPropertyFacade::SetValue(const StringType Key,const T & Value)
```

AST · строки 537–540

```
539 Возвращает SafeSet(FName(Key), [this, &Value](int32 KeyIndex) { SetValue(KeyIndex, Value); })
```

<a id="sym-1402514"></a>

## Chaos::Softs::FCollectionPropertyFacade::SetValue::__anon1712b7983102

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 539 · function

```
Chaos::Softs::FCollectionPropertyFacade::SetValue::__anon1712b7983102(int32 KeyIndex)
```

Лямбда AST · строки 539–539

```
539 Захват лямбды — [this, &Value]
539 Вызывает SetValue(KeyIndex, Value)
```

<a id="sym-1402515"></a>

## Chaos::Softs::FCollectionPropertyFacade::SetStringValue

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 544 · function

```
int32 Chaos::Softs::FCollectionPropertyFacade::SetStringValue(const StringType Key,const FString & Value)
```

AST · строки 544–547

```
546 Возвращает SafeSet(FName(Key), [this, &Value](int32 KeyIndex) { SetStringValue(KeyIndex, Value); })
```

<a id="sym-1402516"></a>

## Chaos::Softs::FCollectionPropertyFacade::SetStringValue::__anon1712b7983202

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 546 · function

```
Chaos::Softs::FCollectionPropertyFacade::SetStringValue::__anon1712b7983202(int32 KeyIndex)
```

Лямбда AST · строки 546–546

```
546 Захват лямбды — [this, &Value]
546 Вызывает SetStringValue(KeyIndex, Value)
```

<a id="sym-1402517"></a>

## Chaos::Softs::FCollectionPropertyFacade::SetFlags

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 551 · function

```
int32 Chaos::Softs::FCollectionPropertyFacade::SetFlags(const StringType Key,ECollectionPropertyFlags Flags)
```

AST · строки 551–554

```
553 Возвращает SafeSet(FName(Key), [this, Flags](int32 KeyIndex) { SetFlags(KeyIndex, Flags); })
```

<a id="sym-1402518"></a>

## Chaos::Softs::FCollectionPropertyFacade::SetFlags::__anon1712b7983302

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 553 · function

```
Chaos::Softs::FCollectionPropertyFacade::SetFlags::__anon1712b7983302(int32 KeyIndex)
```

Лямбда AST · строки 553–553

```
553 Захват лямбды — [this, Flags]
553 Вызывает SetFlags(KeyIndex, Flags)
```

<a id="sym-1402519"></a>

## Chaos::Softs::FCollectionPropertyFacade::SetEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 558 · function

```
int32 Chaos::Softs::FCollectionPropertyFacade::SetEnabled(const StringType Key,bool bEnabled)
```

AST · строки 558–561

```
560 Возвращает SafeSet(FName(Key), [this, bEnabled](int32 KeyIndex) { SetEnabled(KeyIndex, bEnabled); })
```

<a id="sym-1402520"></a>

## Chaos::Softs::FCollectionPropertyFacade::SetEnabled::__anon1712b7983402

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 560 · function

```
Chaos::Softs::FCollectionPropertyFacade::SetEnabled::__anon1712b7983402(int32 KeyIndex)
```

Лямбда AST · строки 560–560

```
560 Захват лямбды — [this, bEnabled]
560 Вызывает SetEnabled(KeyIndex, bEnabled)
```

<a id="sym-1402521"></a>

## Chaos::Softs::FCollectionPropertyFacade::SetAnimatable

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 565 · function

```
int32 Chaos::Softs::FCollectionPropertyFacade::SetAnimatable(const StringType Key,bool bAnimatable)
```

AST · строки 565–568

```
567 Возвращает SafeSet(FName(Key), [this, bAnimatable](int32 KeyIndex) { SetAnimatable(KeyIndex, bAnimatable); })
```

<a id="sym-1402522"></a>

## Chaos::Softs::FCollectionPropertyFacade::SetAnimatable::__anon1712b7983502

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 567 · function

```
Chaos::Softs::FCollectionPropertyFacade::SetAnimatable::__anon1712b7983502(int32 KeyIndex)
```

Лямбда AST · строки 567–567

```
567 Захват лямбды — [this, bAnimatable]
567 Вызывает SetAnimatable(KeyIndex, bAnimatable)
```

<a id="sym-1402523"></a>

## Chaos::Softs::FCollectionPropertyFacade::SetLegacy

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 572 · function

```
int32 Chaos::Softs::FCollectionPropertyFacade::SetLegacy(const StringType Key,bool bLegacy)
```

AST · строки 572–575

```
574 Возвращает SafeSet(FName(Key), [this, bLegacy](int32 KeyIndex) { SetLegacy(KeyIndex, bLegacy); })
```

<a id="sym-1402524"></a>

## Chaos::Softs::FCollectionPropertyFacade::SetLegacy::__anon1712b7983602

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 574 · function

```
Chaos::Softs::FCollectionPropertyFacade::SetLegacy::__anon1712b7983602(int32 KeyIndex)
```

Лямбда AST · строки 574–574

```
574 Захват лямбды — [this, bLegacy]
574 Вызывает SetLegacy(KeyIndex, bLegacy)
```

<a id="sym-1402525"></a>

## Chaos::Softs::FCollectionPropertyFacade::SetIntrinsic

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 580 · function

```
int32 Chaos::Softs::FCollectionPropertyFacade::SetIntrinsic(const StringType Key)
```

AST · строки 580–583

```
582 Возвращает SafeSet(FName(Key), [this](int32 KeyIndex) { SetIntrinsic(KeyIndex); })
```

<a id="sym-1402526"></a>

## Chaos::Softs::FCollectionPropertyFacade::SetIntrinsic::__anon1712b7983702

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 582 · function

```
Chaos::Softs::FCollectionPropertyFacade::SetIntrinsic::__anon1712b7983702(int32 KeyIndex)
```

Лямбда AST · строки 582–582

```
582 Захват лямбды — [this]
582 Вызывает SetIntrinsic(KeyIndex)
```

<a id="sym-1402527"></a>

## Chaos::Softs::FCollectionPropertyFacade::SetDirty

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 587 · function

```
int32 Chaos::Softs::FCollectionPropertyFacade::SetDirty(const StringType Key)
```

AST · строки 587–590

```
589 Возвращает SafeSet(FName(Key), [this](int32 KeyIndex) { SetDirty(KeyIndex); })
```

<a id="sym-1402528"></a>

## Chaos::Softs::FCollectionPropertyFacade::SetDirty::__anon1712b7983802

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 589 · function

```
Chaos::Softs::FCollectionPropertyFacade::SetDirty::__anon1712b7983802(int32 KeyIndex)
```

Лямбда AST · строки 589–589

```
589 Захват лямбды — [this]
589 Вызывает SetDirty(KeyIndex)
```

<a id="sym-1402529"></a>

## Chaos::Softs::FCollectionPropertyFacade::SetStringDirty

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 594 · function

```
int32 Chaos::Softs::FCollectionPropertyFacade::SetStringDirty(const StringType Key)
```

AST · строки 594–597

```
596 Возвращает SafeSet(FName(Key), [this](int32 KeyIndex) { SetStringDirty(KeyIndex); })
```

<a id="sym-1402530"></a>

## Chaos::Softs::FCollectionPropertyFacade::SetStringDirty::__anon1712b7983902

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 596 · function

```
Chaos::Softs::FCollectionPropertyFacade::SetStringDirty::__anon1712b7983902(int32 KeyIndex)
```

Лямбда AST · строки 596–596

```
596 Захват лямбды — [this]
596 Вызывает SetStringDirty(KeyIndex)
```

<a id="sym-1402531"></a>

## Chaos::Softs::FCollectionPropertyFacade::SetInterpolable

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 601 · function

```
int32 Chaos::Softs::FCollectionPropertyFacade::SetInterpolable(const StringType Key)
```

AST · строки 601–604

```
603 Возвращает SafeSet(FName(Key), [this](int32 KeyIndex) { SetInterpolable(KeyIndex); })
```

<a id="sym-1402532"></a>

## Chaos::Softs::FCollectionPropertyFacade::SetInterpolable::__anon1712b7983a02

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 603 · function

```
Chaos::Softs::FCollectionPropertyFacade::SetInterpolable::__anon1712b7983a02(int32 KeyIndex)
```

Лямбда AST · строки 603–603

```
603 Захват лямбды — [this]
603 Вызывает SetInterpolable(KeyIndex)
```

<a id="sym-1402533"></a>

## Chaos::Softs::FCollectionPropertyFacade::ClearDirtyFlags

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 607 · prototype

```
void Chaos::Softs::FCollectionPropertyFacade::ClearDirtyFlags()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395086)

Комментарий исходника

```
Clear all individual properties' dirty flags and this collection facade dirty flag.
```

<a id="sym-1402534"></a>

## Chaos::Softs::FCollectionPropertyFacade::MakeDirty

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 610 · prototype

```
void Chaos::Softs::FCollectionPropertyFacade::MakeDirty()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395087)

Комментарий исходника

```
Make this collection facade dirty (does not change individual property flags).
```

<a id="sym-1402535"></a>

## Chaos::Softs::FCollectionPropertyFacade::UpdateProperties

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 612 · prototype

```
void Chaos::Softs::FCollectionPropertyFacade::UpdateProperties(const TSharedPtr<const FManagedArrayCollection> & InManagedArrayCollection)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395089)

<a id="sym-1402536"></a>

## Chaos::Softs::FCollectionPropertyFacade::FCollectionPropertyFacade

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 616 · prototype

```
Chaos::Softs::FCollectionPropertyFacade::FCollectionPropertyFacade(const TSharedPtr<FManagedArrayCollection> & InManagedArrayCollection,ENoInit)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395079)

Комментарий исходника

```
No init constructor for FCollectionPropertyMutableFacade
```

<a id="sym-1402537"></a>

## Chaos::Softs::FCollectionPropertyFacade::GetManagedArrayCollection

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 619 · function

```
TSharedPtr<FManagedArrayCollection> Chaos::Softs::FCollectionPropertyFacade::GetManagedArrayCollection()
```

AST · строки 619–619

```
619 Возвращает ConstCastSharedPtr<FManagedArrayCollection>(ManagedArrayCollection)
```

<a id="sym-1402538"></a>

## Chaos::Softs::FCollectionPropertyFacade::ModifyKeyNameArray

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 622 · prototype

```
TArrayView<FName> Chaos::Softs::FCollectionPropertyFacade::ModifyKeyNameArray()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395080)

Комментарий исходника

```
Mutable array accessors via ModifyAttribute (marks collection dirty)
```

<a id="sym-1402539"></a>

## Chaos::Softs::FCollectionPropertyFacade::ModifyLowValueArray

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 623 · prototype

```
TArrayView<FVector3f> Chaos::Softs::FCollectionPropertyFacade::ModifyLowValueArray()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395081)

<a id="sym-1402540"></a>

## Chaos::Softs::FCollectionPropertyFacade::ModifyHighValueArray

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 624 · prototype

```
TArrayView<FVector3f> Chaos::Softs::FCollectionPropertyFacade::ModifyHighValueArray()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395082)

<a id="sym-1402541"></a>

## Chaos::Softs::FCollectionPropertyFacade::ModifyStringValueArray

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 625 · prototype

```
TArrayView<FString> Chaos::Softs::FCollectionPropertyFacade::ModifyStringValueArray()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395083)

<a id="sym-1402542"></a>

## Chaos::Softs::FCollectionPropertyFacade::ModifyFlagsArray

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 626 · prototype

```
TArrayView<ECollectionPropertyFlags> Chaos::Softs::FCollectionPropertyFacade::ModifyFlagsArray()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395084)

<a id="sym-1402543"></a>

## Chaos::Softs::FCollectionPropertyFacade::GetKeyNameArray

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 629 · function

```
const TArrayView<FName> & Chaos::Softs::FCollectionPropertyFacade::GetKeyNameArray()
```

Границы Ctags · строки 629–629

```
629 Возвращает reinterpret_cast<TArrayView<FName>&>(KeyNameArray)
```

<a id="sym-1402544"></a>

## Chaos::Softs::FCollectionPropertyFacade::GetLowValueArray

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 631 · function

```
const TArrayView<FVector3f> & Chaos::Softs::FCollectionPropertyFacade::GetLowValueArray()
```

Границы Ctags · строки 631–631

```
631 Возвращает reinterpret_cast<TArrayView<FVector3f>&>(LowValueArray)
```

<a id="sym-1402545"></a>

## Chaos::Softs::FCollectionPropertyFacade::GetHighValueArray

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 633 · function

```
const TArrayView<FVector3f> & Chaos::Softs::FCollectionPropertyFacade::GetHighValueArray()
```

Границы Ctags · строки 633–633

```
633 Возвращает reinterpret_cast<TArrayView<FVector3f>&>(HighValueArray)
```

<a id="sym-1402546"></a>

## Chaos::Softs::FCollectionPropertyFacade::GetStringValueArray

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 635 · function

```
const TArrayView<FString> & Chaos::Softs::FCollectionPropertyFacade::GetStringValueArray()
```

Границы Ctags · строки 635–635

```
635 Возвращает reinterpret_cast<TArrayView<FString>&>(StringValueArray)
```

<a id="sym-1402547"></a>

## Chaos::Softs::FCollectionPropertyFacade::GetFlagsArray

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 637 · function

```
const TArrayView<ECollectionPropertyFlags> & Chaos::Softs::FCollectionPropertyFacade::GetFlagsArray()
```

Границы Ctags · строки 637–637

```
637 Возвращает reinterpret_cast<const TArrayView<ECollectionPropertyFlags>&>(FlagsArray)
```

<a id="sym-1402548"></a>

## Chaos::Softs::FCollectionPropertyFacade::GetKeyArray

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 640 · function

```
const TArrayView<FString> & Chaos::Softs::FCollectionPropertyFacade::GetKeyArray()
```

Границы Ctags с фрагментами · строки 640–645

```
642 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return reinterpret_cast<TArrayView<FString>&>(KeyArray);
644 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1402549"></a>

## Chaos::Softs::FCollectionPropertyFacade::SafeSet

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 650 · function

```
int32 Chaos::Softs::FCollectionPropertyFacade::SafeSet(const StringType Key,CallableType && Callable)
```

AST · строки 650–653

```
652 Возвращает SafeSet(FName(Key), Callable)
```

<a id="sym-1402550"></a>

## Chaos::Softs::FCollectionPropertyFacade::SafeSet

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 656 · function

```
int32 Chaos::Softs::FCollectionPropertyFacade::SafeSet(const FName & Key,CallableType && Callable)
```

AST · строки 656–664

```
658 Объявляет — const int32 KeyIndex = GetKeyNameIndex(Key);
659 Если (KeyIndex != INDEX_NONE)
661   Вызывает Callable(KeyIndex)
663 Возвращает KeyIndex
```

<a id="sym-1402551"></a>

## Chaos::Softs::FCollectionPropertyFacade::SetValue

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 667 · prototype

```
void Chaos::Softs::FCollectionPropertyFacade::SetValue(int32 KeyIndex,const TArrayView<T> & ValueArray,const T & Value)
```

[Разбор связанной реализации](symbols-1403.md#sym-1402589)

<a id="sym-1402552"></a>

## Chaos::Softs::FCollectionPropertyFacade::EnableFlags

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 669 · prototype

```
void Chaos::Softs::FCollectionPropertyFacade::EnableFlags(int32 KeyIndex,ECollectionPropertyFlags Flags,bool bEnable)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395088)

<a id="sym-1402553"></a>

## Chaos::Softs::FCollectionPropertyMutableFacade::FCollectionPropertyMutableFacade

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 691 · prototype

```
Chaos::Softs::FCollectionPropertyMutableFacade::FCollectionPropertyMutableFacade(const TSharedPtr<FManagedArrayCollection> & InManagedArrayCollection)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395090)

<a id="sym-1402554"></a>

## Chaos::Softs::FCollectionPropertyMutableFacade::~FCollectionPropertyMutableFacade

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 692 · prototype

```
Chaos::Softs::FCollectionPropertyMutableFacade::~FCollectionPropertyMutableFacade()
```

Явное объявление · строки 692–692

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1402555"></a>

## Chaos::Softs::FCollectionPropertyMutableFacade::FCollectionPropertyMutableFacade

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 694 · prototype

```
Chaos::Softs::FCollectionPropertyMutableFacade::FCollectionPropertyMutableFacade()
```

Явное объявление · строки 694–694

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1402556"></a>

## Chaos::Softs::FCollectionPropertyMutableFacade::FCollectionPropertyMutableFacade

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 695 · prototype

```
Chaos::Softs::FCollectionPropertyMutableFacade::FCollectionPropertyMutableFacade(const FCollectionPropertyMutableFacade &)
```

Явное объявление · строки 695–695

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1402557"></a>

## Chaos::Softs::FCollectionPropertyMutableFacade::operator =

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 696 · prototype

```
FCollectionPropertyMutableFacade & Chaos::Softs::FCollectionPropertyMutableFacade::operator =(const FCollectionPropertyMutableFacade &)
```

Явное объявление · строки 696–696

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1402558"></a>

## Chaos::Softs::FCollectionPropertyMutableFacade::FCollectionPropertyMutableFacade

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 698 · prototype

```
Chaos::Softs::FCollectionPropertyMutableFacade::FCollectionPropertyMutableFacade(FCollectionPropertyMutableFacade &&)
```

Явное объявление · строки 698–698

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1402559"></a>

## Chaos::Softs::FCollectionPropertyMutableFacade::operator =

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 699 · prototype

```
FCollectionPropertyMutableFacade & Chaos::Softs::FCollectionPropertyMutableFacade::operator =(FCollectionPropertyMutableFacade &&)
```

Явное объявление · строки 699–699

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1402560"></a>

## Chaos::Softs::FCollectionPropertyMutableFacade::DefineSchema

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 702 · prototype

```
void Chaos::Softs::FCollectionPropertyMutableFacade::DefineSchema()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395091)

Комментарий исходника

```
Create this facade's groups and attributes.
```

<a id="sym-1402561"></a>

## Chaos::Softs::FCollectionPropertyMutableFacade::AddProperty

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 705 · prototype

```
int32 Chaos::Softs::FCollectionPropertyMutableFacade::AddProperty(const FName & Key,ECollectionPropertyFlags Flags=ECollectionPropertyFlags::Enabled)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395093)

Комментарий исходника

```
Add a single property, and return its index.
```

<a id="sym-1402562"></a>

## Chaos::Softs::FCollectionPropertyMutableFacade::AddProperty

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 708 · function

```
int32 Chaos::Softs::FCollectionPropertyMutableFacade::AddProperty(const StringType Key,ECollectionPropertyFlags Flags=ECollectionPropertyFlags::Enabled)
```

AST · строки 708–711

```
710 Возвращает AddProperty(FName(Key), Flags)
```

<a id="sym-1402563"></a>

## Chaos::Softs::FCollectionPropertyMutableFacade::AddProperty

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 714 · prototype

```
int32 Chaos::Softs::FCollectionPropertyMutableFacade::AddProperty(const FName & Key,bool bEnabled,bool bAnimatable=false,bool bIntrinsic=false)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395092)

Комментарий исходника

```
Add a single property, and return its index.
```

<a id="sym-1402564"></a>

## Chaos::Softs::FCollectionPropertyMutableFacade::AddProperty

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 717 · function

```
int32 Chaos::Softs::FCollectionPropertyMutableFacade::AddProperty(const StringType Key,bool bEnabled,bool bAnimatable=false,bool bIntrinsic=false)
```

AST · строки 717–720

```
719 Возвращает AddProperty(FName(Key), bEnabled, bAnimatable, bIntrinsic)
```

<a id="sym-1402565"></a>

## Chaos::Softs::FCollectionPropertyMutableFacade::AddProperties

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 723 · prototype

```
int32 Chaos::Softs::FCollectionPropertyMutableFacade::AddProperties(const TArray<FName> & Keys,ECollectionPropertyFlags Flags=ECollectionPropertyFlags::Enabled)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395095)

Комментарий исходника

```
Add new properties, and return the index of the first added property.
```

<a id="sym-1402566"></a>

## Chaos::Softs::FCollectionPropertyMutableFacade::AddProperties

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 726 · function

```
int32 Chaos::Softs::FCollectionPropertyMutableFacade::AddProperties(const TArray<StringType> & InKeys,ECollectionPropertyFlags Flags=ECollectionPropertyFlags::Enabled)
```

AST · строки 726–735

```
728 Объявляет — TArray<FName> Keys;
729 Вызывает Keys.Reserve(Keys.Num())
730 Перебор — for (const StringType& Key : InKeys)
732   Вызывает Keys.Emplace(FName(Key))
734 Возвращает AddProperties(Keys, Flags)
```

<a id="sym-1402567"></a>

## Chaos::Softs::FCollectionPropertyMutableFacade::AddProperties

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 738 · prototype

```
int32 Chaos::Softs::FCollectionPropertyMutableFacade::AddProperties(const TArray<FName> & Keys,bool bEnabled,bool bAnimatable=false,bool bIntrinsic=false)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395094)

Комментарий исходника

```
Add new properties, and return the index of the first added property.
```

<a id="sym-1402568"></a>

## Chaos::Softs::FCollectionPropertyMutableFacade::AddProperties

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 741 · function

```
int32 Chaos::Softs::FCollectionPropertyMutableFacade::AddProperties(const TArray<StringType> & InKeys,bool bEnabled,bool bAnimatable=false,bool bIntrinsic=false)
```

AST · строки 741–750

```
743 Объявляет — TArray<FName> Keys;
744 Вызывает Keys.Reserve(Keys.Num())
745 Перебор — for (const StringType& Key : InKeys)
747   Вызывает Keys.Emplace(FName(Key))
749 Возвращает AddProperties(Keys, bEnabled, bAnimatable, bIntrinsic)
```

<a id="sym-1402569"></a>

## Chaos::Softs::FCollectionPropertyMutableFacade::Append

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 759 · prototype

```
void Chaos::Softs::FCollectionPropertyMutableFacade::Append(const TSharedPtr<const FManagedArrayCollection> & InManagedArrayCollection,bool bUpdateExistingProperties)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395096)

Комментарий исходника

```
Append all properties and values from an existing collection to this property collection.
This won't copy any other groups, only data from PropertyGroup.
Modified properties will be marked dirty.

@param bUpdateExistingProperties: Update existing property values. Otherwise, only new properties will be added.
```

<a id="sym-1402570"></a>

## Chaos::Softs::FCollectionPropertyMutableFacade::Copy

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 767 · prototype

```
void Chaos::Softs::FCollectionPropertyMutableFacade::Copy(const FManagedArrayCollection & InManagedArrayCollection)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395097)

Комментарий исходника

```
Copy all properties and values from an existing collection to this property collection.
Dirty flags will be copied directly.
This won't copy any other groups, only data from PropertyGroup.
Any pre-xisting data will be removed/replaced.
```

<a id="sym-1402571"></a>

## Chaos::Softs::FCollectionPropertyMutableFacade::Update

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 774 · prototype

```
void Chaos::Softs::FCollectionPropertyMutableFacade::Update(const TSharedPtr<const FManagedArrayCollection> & InManagedArrayCollection,ECollectionPropertyUpdateFlags UpdateFlags)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395098)

Комментарий исходника

```
Update all properties and values from an existing collection to this property collection.
This won't copy any other groups, only data from PropertyGroup.
Modified properties will be marked dirty.
```

<a id="sym-1402572"></a>

## Chaos::Softs::FCollectionPropertyMutableFacade::AddWeightedValue

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 778 · prototype

```
int32 Chaos::Softs::FCollectionPropertyMutableFacade::AddWeightedValue(const FName & Key,const T & LowValue,const T & HighValue,ECollectionPropertyFlags Flags=ECollectionPropertyFlags::Enabled)
```

[Разбор связанной реализации](symbols-1403.md#sym-1402590)

Комментарий исходника

```
~ Add values
```

<a id="sym-1402573"></a>

## Chaos::Softs::FCollectionPropertyMutableFacade::AddWeightedValue

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 780 · prototype

```
int32 Chaos::Softs::FCollectionPropertyMutableFacade::AddWeightedValue(const FName & Key,const T & LowValue,const T & HighValue,bool bEnabled,bool bAnimatable=false,bool bIntrinsic=false)
```

[Разбор связанной реализации](symbols-1403.md#sym-1402591)

<a id="sym-1402574"></a>

## Chaos::Softs::FCollectionPropertyMutableFacade::AddWeightedFloatValue

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 782 · prototype

```
int32 Chaos::Softs::FCollectionPropertyMutableFacade::AddWeightedFloatValue(const FName & Key,const FVector2f & Value,ECollectionPropertyFlags Flags=ECollectionPropertyFlags::Enabled)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395100)

<a id="sym-1402575"></a>

## Chaos::Softs::FCollectionPropertyMutableFacade::AddWeightedFloatValue

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 783 · prototype

```
int32 Chaos::Softs::FCollectionPropertyMutableFacade::AddWeightedFloatValue(const FName & Key,const FVector2f & Value,bool bEnabled,bool bAnimatable,bool bIntrinsic=false)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395099)

<a id="sym-1402576"></a>

## Chaos::Softs::FCollectionPropertyMutableFacade::AddValue

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 786 · function

```
int32 Chaos::Softs::FCollectionPropertyMutableFacade::AddValue(const FName & Key,const T & Value,ECollectionPropertyFlags Flags=ECollectionPropertyFlags::Enabled)
```

Возвращает результат AddWeightedValue с аргументами Key, Value, Value, Flags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 786–786

```
786 Возвращает AddWeightedValue(Key, Value, Value, Flags)
```

<a id="sym-1402577"></a>

## Chaos::Softs::FCollectionPropertyMutableFacade::AddValue

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 788 · function

```
int32 Chaos::Softs::FCollectionPropertyMutableFacade::AddValue(const FName & Key,const T & Value,bool bEnabled,bool bAnimatable=false)
```

Возвращает результат AddWeightedValue с аргументами Key, Value, Value, bEnabled, bAnimatable. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 788–788

```
788 Возвращает AddWeightedValue(Key, Value, Value, bEnabled, bAnimatable)
```

<a id="sym-1402578"></a>

## Chaos::Softs::FCollectionPropertyMutableFacade::AddStringValue

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 790 · prototype

```
int32 Chaos::Softs::FCollectionPropertyMutableFacade::AddStringValue(const FName & Key,const FString & Value,ECollectionPropertyFlags Flags=ECollectionPropertyFlags::Enabled)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395102)

<a id="sym-1402579"></a>

## Chaos::Softs::FCollectionPropertyMutableFacade::AddStringValue

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 791 · prototype

```
int32 Chaos::Softs::FCollectionPropertyMutableFacade::AddStringValue(const FName & Key,const FString & Value,bool bEnabled,bool bAnimatable=false,bool bIntrinsic=false)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395101)

<a id="sym-1402580"></a>

## Chaos::Softs::FCollectionPropertyMutableFacade::AddWeightedValue

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 796 · function

```
int32 Chaos::Softs::FCollectionPropertyMutableFacade::AddWeightedValue(const StringType Key,const T & LowValue,const T & HighValue,ECollectionPropertyFlags Flags=ECollectionPropertyFlags::Enabled)
```

AST · строки 796–799

```
798 Возвращает AddWeightedValue(FName(Key), LowValue, HighValue, Flags)
```

<a id="sym-1402581"></a>

## Chaos::Softs::FCollectionPropertyMutableFacade::AddWeightedValue

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 803 · function

```
int32 Chaos::Softs::FCollectionPropertyMutableFacade::AddWeightedValue(const StringType Key,const T & LowValue,const T & HighValue,bool bEnabled,bool bAnimatable=false,bool bIntrinsic=false)
```

AST · строки 803–806

```
805 Возвращает AddWeightedValue(FName(Key), LowValue, HighValue, bEnabled, bAnimatable, bIntrinsic)
```

<a id="sym-1402582"></a>

## Chaos::Softs::FCollectionPropertyMutableFacade::AddWeightedFloatValue

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 810 · function

```
int32 Chaos::Softs::FCollectionPropertyMutableFacade::AddWeightedFloatValue(const StringType Key,const FVector2f & Value,ECollectionPropertyFlags Flags=ECollectionPropertyFlags::Enabled)
```

AST · строки 810–813

```
812 Возвращает AddWeightedFloatValue(FName(Key), Value, Flags)
```

<a id="sym-1402583"></a>

## Chaos::Softs::FCollectionPropertyMutableFacade::AddWeightedFloatValue

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 817 · function

```
int32 Chaos::Softs::FCollectionPropertyMutableFacade::AddWeightedFloatValue(const StringType Key,const FVector2f & Value,bool bEnabled,bool bAnimatable,bool bIntrinsic=false)
```

AST · строки 817–820

```
819 Возвращает AddWeightedFloatValue(FName(Key), Value, bEnabled, bAnimatable, bIntrinsic)
```

<a id="sym-1402584"></a>

## Chaos::Softs::FCollectionPropertyMutableFacade::AddValue

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 824 · function

```
int32 Chaos::Softs::FCollectionPropertyMutableFacade::AddValue(const StringType Key,const T & Value,ECollectionPropertyFlags Flags=ECollectionPropertyFlags::Enabled)
```

AST · строки 824–827

```
826 Возвращает AddWeightedValue(FName(Key), Value, Value, Flags)
```

<a id="sym-1402585"></a>

## Chaos::Softs::FCollectionPropertyMutableFacade::AddValue

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 831 · function

```
int32 Chaos::Softs::FCollectionPropertyMutableFacade::AddValue(const StringType Key,const T & Value,bool bEnabled,bool bAnimatable=false)
```

AST · строки 831–834

```
833 Возвращает AddWeightedValue(FName(Key), Value, Value, bEnabled, bAnimatable)
```

<a id="sym-1402586"></a>

## Chaos::Softs::FCollectionPropertyMutableFacade::AddStringValue

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 838 · function

```
int32 Chaos::Softs::FCollectionPropertyMutableFacade::AddStringValue(const StringType Key,const FString & Value,ECollectionPropertyFlags Flags=ECollectionPropertyFlags::Enabled)
```

AST · строки 838–841

```
840 Возвращает AddStringValue(FName(Key), Value, Flags)
```

<a id="sym-1402587"></a>

## Chaos::Softs::FCollectionPropertyMutableFacade::AddStringValue

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 845 · function

```
int32 Chaos::Softs::FCollectionPropertyMutableFacade::AddStringValue(const StringType Key,const FString & Value,bool bEnabled,bool bAnimatable=false,bool bIntrinsic=false)
```

AST · строки 845–848

```
847 Возвращает AddStringValue(FName(Key), Value, bEnabled, bAnimatable, bIntrinsic)
```

<a id="sym-1402588"></a>

## Chaos::Softs::FCollectionPropertyMutableFacade::PostSerialize

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 850 · prototype

```
void Chaos::Softs::FCollectionPropertyMutableFacade::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395103)

<a id="sym-1402589"></a>

## Chaos::Softs::FCollectionPropertyFacade::SetValue

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 854 · function

```
void Chaos::Softs::FCollectionPropertyFacade::SetValue(int32 KeyIndex,const TArrayView<T> & ValueArray,const T & Value)
```

AST · строки 854–861

```
856 Если (ValueArray[KeyIndex] != Value)
858   Записывает в ValueArray[KeyIndex] значение Value
859   Вызывает SetDirty(KeyIndex)
```

<a id="sym-1402590"></a>

## Chaos::Softs::FCollectionPropertyMutableFacade::AddWeightedValue

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 864 · function

```
int32 Chaos::Softs::FCollectionPropertyMutableFacade::AddWeightedValue(const FName & Key,const T & LowValue,const T & HighValue,ECollectionPropertyFlags Flags)
```

AST · строки 864–869

```
866 Объявляет — const int32 KeyIndex = AddProperty(Key, Flags);
867 Вызывает SetWeightedValue(KeyIndex, LowValue, HighValue)
868 Возвращает KeyIndex
```

<a id="sym-1402591"></a>

## Chaos::Softs::FCollectionPropertyMutableFacade::AddWeightedValue

Source/Runtime/Experimental/Chaos/Public/Chaos/CollectionPropertyFacade.h, строка 872 · function

```
int32 Chaos::Softs::FCollectionPropertyMutableFacade::AddWeightedValue(const FName & Key,const T & LowValue,const T & HighValue,bool bEnabled,bool bAnimatable,bool bIntrinsic)
```

AST · строки 872–877

```
874 Объявляет — const int32 KeyIndex = AddProperty(Key, bEnabled, bAnimatable, bIntrinsic);
875 Вызывает SetWeightedValue(KeyIndex, LowValue, HighValue)
876 Возвращает KeyIndex
```

<a id="sym-1402592"></a>

## Chaos::FBasicBroadPhase::FBasicBroadPhase

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/BasicBroadPhase.h, строка 25 · function

```
Chaos::FBasicBroadPhase::FBasicBroadPhase(const TArray<FParticlePair> * InParticlePairs,const TArray<FParticleHandle * > * InParticlesA,const TArray<FParticleHandle * > * InParticlesB)
```

AST · строки 25–30

```
26 Инициализирует — : ParticlePairs(InParticlePairs) , ParticlesA(InParticlesA) , ParticlesB(InParticlesB)
29 Пустое тело функции.
```

<a id="sym-1402593"></a>

## Chaos::FBasicBroadPhase::ProduceOverlaps

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/BasicBroadPhase.h, строка 35 · function

```
void Chaos::FBasicBroadPhase::ProduceOverlaps(FReal Dt,Private::FCollisionConstraintAllocator * Allocator,const FCollisionDetectorSettings & Settings)
```

AST · строки 35–79

```
40 Вызывает SCOPE_CYCLE_COUNTER(STAT_Collisions_ParticlePairBroadPhase)
42 Вызывает Allocator->SetMaxContexts(1)
44 Объявляет — FCollisionContext Context;
45 Вызывает Context.SetSettings(Settings)
46 Записывает в Context.Allocator значение Allocator->GetContextAllocator(0)
48 Если (ParticlePairs != nullptr)
50   Перебор — for (const FParticlePair& ParticlePair : *ParticlePairs)
53     Объявляет — FParticleHandle* ParticleA = const_cast<FParticleHandle*>(ParticlePair[0]);
54     Объявляет — FParticleHandle* ParticleB = const_cast<FParticleHandle*>(ParticlePair[1]);
56     Если ((ParticleA != nullptr) && (ParticleB != nullptr))
58       Вызывает ProduceOverlaps(Dt, Context, ParticleA, ParticleB, ParticleA)
63 Если ((ParticlesA != nullptr) && (ParticlesB != nullptr))
65   Перебор — for (FParticleHandle* ParticleA : *ParticlesA)
67     Если (ParticleA != nullptr)
69       Перебор — for (FParticleHandle* ParticleB : *ParticlesB)
71         Если (ParticleB != nullptr)
73           Вызывает ProduceOverlaps(Dt, Context, ParticleA, ParticleB, ParticleA)
```

<a id="sym-1402594"></a>

## Chaos::FBasicBroadPhase::ProduceOverlaps

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/BasicBroadPhase.h, строка 82 · function

```
void Chaos::FBasicBroadPhase::ProduceOverlaps(FReal Dt,const FCollisionContext & Context,FParticleHandle * ParticleA,FParticleHandle * ParticleB,FParticleHandle * SearchParticle)
```

AST · строки 82–103

```
89 Если (!ParticleA->HasCollision() || !ParticleB->HasCollision())
91   Завершает вызов без значения
93 Объявляет — const FAABB3& Box0 = ParticleA->WorldSpaceInflatedBounds();
94 Объявляет — const FAABB3& Box1 = ParticleB->WorldSpaceInflatedBounds();
95 Если (Box0.Intersects(Box1))
97   Объявляет — FParticlePairMidPhase* MidPhase = Context.GetAllocator()->GetMidPhase(ParticleA, ParticleB, SearchParticle, Context);
98   Если (MidPhase != nullptr)
100     Вызывает MidPhase->GenerateCollisions(Context.GetSettings().BoundsExpansion, Dt, Context)
```

<a id="sym-1402595"></a>

## Chaos::FBasicCollisionDetector::FBasicCollisionDetector

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/BasicCollisionDetector.h, строка 17 · function

```
Chaos::FBasicCollisionDetector::FBasicCollisionDetector(FBasicBroadPhase & InBroadPhase,FPBDCollisionConstraints & InCollisionContainer)
```

AST · строки 17–21

```
18 Инициализирует — : FCollisionDetector(InCollisionContainer) , BroadPhase(InBroadPhase)
20 Пустое тело функции.
```

<a id="sym-1402596"></a>

## Chaos::FBasicCollisionDetector::GetBroadPhase

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/BasicCollisionDetector.h, строка 23 · function

```
FBasicBroadPhase & Chaos::FBasicCollisionDetector::GetBroadPhase()
```

Границы Ctags · строки 23–23

```
23 Возвращает BroadPhase
```

<a id="sym-1402597"></a>

## Chaos::FBasicCollisionDetector::DetectCollisions

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/BasicCollisionDetector.h, строка 25 · function

```
void Chaos::FBasicCollisionDetector::DetectCollisions(const FReal Dt,FEvolutionResimCache * Unused)
```

AST · строки 25–42

```
27 Вызывает SCOPE_CYCLE_COUNTER(STAT_Collisions_Detect)
28 Вызывает CHAOS_SCOPED_TIMER(DetectCollisions)
29 Вызывает CSV_SCOPED_TIMING_STAT(Chaos, DetectCollisions)
31 Если (!GetCollisionContainer().GetCollisionsEnabled())
33   Завершает вызов без значения
36 Вызывает CollisionContainer.BeginDetectCollisions()
39 Вызывает BroadPhase.ProduceOverlaps(Dt, &GetCollisionContainer().GetConstraintAllocator(), GetCollisionContainer().GetDetectorSettings())
41 Вызывает CollisionContainer.EndDetectCollisions()
```

<a id="sym-1402598"></a>

## Chaos::CapsuleConvexContactPoint

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CapsuleConvexContactPoint.h, строка 11 · prototype

```
FContactPoint Chaos::CapsuleConvexContactPoint(const FImplicitCapsule3 & Capsule,const FRigidTransform3 & CapsuleTransform,const FImplicitObject & Convex,const FRigidTransform3 & ConvexTransform)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395105)

<a id="sym-1402599"></a>

## Chaos::ConstructCapsuleTriangleOneShotManifold2

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CapsuleTriangleContactPoint.h, строка 10 · prototype

```
void Chaos::ConstructCapsuleTriangleOneShotManifold2(const FImplicitCapsule3 & Capsule,const FTriangle & Triangle,const FReal CullDistance,FContactPointManifold & OutContactPoints)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395109)

<a id="sym-1402600"></a>

## Chaos::Private::FCollisionContextAllocator::FCollisionContextAllocator

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionConstraintAllocator.h, строка 30 · function

```
Chaos::Private::FCollisionContextAllocator::FCollisionContextAllocator(FPBDCollisionConstraints * InCollisionContainer,const int32 InNumCollisionsPerBlock,const int32 InCurrentEpoch)
```

AST · строки 30–40

```
31 Инициализирует — : CollisionContainer(InCollisionContainer) , CurrentEpoch(InCurrentEpoch) #if CHAOS_COLLISION_OBJECTPOOL_ENABLED , ConstraintPool(InNumCollisionsPerBlock, 0) #endif #if CHAOS_MIDPHASE_OBJECTPOOL_ENABLED , MidPhasePool(InNumCollisionsPerBlock, 0)
39 Пустое тело функции.
```

<a id="sym-1402601"></a>

## Chaos::Private::FCollisionContextAllocator::GetCurrentEpoch

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionConstraintAllocator.h, строка 45 · function

```
int32 Chaos::Private::FCollisionContextAllocator::GetCurrentEpoch() const
```

AST · строки 45–48

```
47 Возвращает CurrentEpoch
```

<a id="sym-1402602"></a>

## Chaos::Private::FCollisionContextAllocator::CreateConstraint

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionConstraintAllocator.h, строка 53 · prototype

```
FPBDCollisionConstraintPtr Chaos::Private::FCollisionContextAllocator::CreateConstraint(FGeometryParticleHandle * Particle0,const FImplicitObject * Implicit0,const FPerShapeData * Shape0,const FBVHParticles * Simplicial0,const FRigidTransform3 & ShapeRelativeTransform0,FGeometryParticleHandle * Particle1,const FImplicitObject * Implicit1,const FPerShapeData * Shape1,const FBVHParticles * Simplicial1,const FRigidTransform3 & ShapeRelativeTransform1,const FReal CullDistance,const bool bUseManifold,const EContactShapesType ShapePairType)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395113)

Комментарий исходника

```
Create a constraint (called by the MidPhase)
```

<a id="sym-1402603"></a>

## Chaos::Private::FCollisionContextAllocator::CreateConstraint

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionConstraintAllocator.h, строка 71 · function

```
FPBDCollisionConstraintPtr Chaos::Private::FCollisionContextAllocator::CreateConstraint()
```

AST · строки 71–79

```
73 Ветка препроцессора — #if CHAOS_COLLISION_OBJECTPOOL_ENABLED
74   Объявляет — FPBDCollisionConstraint* Constraint = ConstraintPool.Alloc();
75   Возвращает FPBDCollisionConstraintPtr(Constraint, FPBDCollisionConstraintDeleter(ConstraintPool))
76   Ветка препроцессора — #else
77     Возвращает MakeUnique<FPBDCollisionConstraint>()
```

<a id="sym-1402604"></a>

## Chaos::Private::FCollisionContextAllocator::ActivateConstraint

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionConstraintAllocator.h, строка 86 · function

```
bool Chaos::Private::FCollisionContextAllocator::ActivateConstraint(FPBDCollisionConstraint * Constraint)
```

AST · строки 86–105

```
88 Объявляет — FPBDCollisionConstraintContainerCookie& Cookie = Constraint->GetContainerCookie();
92 Если (Cookie.LastUsedEpoch != CurrentEpoch)
94   Записывает в Cookie.LastUsedEpoch значение CurrentEpoch
95   Записывает в Cookie.ConstraintIndex значение INDEX_NONE
96   Записывает в Cookie.CCDConstraintIndex значение INDEX_NONE
98   Вызывает NewActiveConstraints.Push(Constraint)
100   Вызывает Constraint->Activate()
102   Возвращает true
104 Возвращает false
```

<a id="sym-1402605"></a>

## Chaos::Private::FCollisionContextAllocator::GetMidPhase

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionConstraintAllocator.h, строка 114 · function

```
FParticlePairMidPhase * Chaos::Private::FCollisionContextAllocator::GetMidPhase(FGeometryParticleHandle * Particle0,FGeometryParticleHandle * Particle1,FGeometryParticleHandle * SearchParticlePerformanceHint,const FCollisionContext & Context)
```

AST · строки 114–123

```
116 Объявляет — FParticlePairMidPhase* MidPhase = FindMidPhaseImpl(Particle0, Particle1, SearchParticlePerformanceHint);
117 Если (MidPhase == nullptr)
119   Записывает в MidPhase значение CreateMidPhase(Particle0, Particle1, Context)
122 Возвращает MidPhase
```

<a id="sym-1402606"></a>

## Chaos::Private::FCollisionContextAllocator::FindMidPhase

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionConstraintAllocator.h, строка 128 · function

```
FParticlePairMidPhase * Chaos::Private::FCollisionContextAllocator::FindMidPhase(FGeometryParticleHandle * Particle0,FGeometryParticleHandle * Particle1,FGeometryParticleHandle * SearchParticlePerformanceHint)
```

Возвращает результат FindMidPhaseImpl с аргументами Particle0, Particle1, SearchParticlePerformanceHint. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–131

```
130 Возвращает FindMidPhaseImpl(Particle0, Particle1, SearchParticlePerformanceHint)
```

<a id="sym-1402607"></a>

## Chaos::Private::FCollisionContextAllocator::Reset

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionConstraintAllocator.h, строка 140 · function

```
void Chaos::Private::FCollisionContextAllocator::Reset()
```

AST · строки 140–148

```
142 Ветка препроцессора — #if CHAOS_COLLISION_OBJECTPOOL_ENABLED
143   Вызывает ConstraintPool.Reset()
145 Ветка препроцессора — #if CHAOS_MIDPHASE_OBJECTPOOL_ENABLED
146   Вызывает MidPhasePool.Reset()
```

<a id="sym-1402608"></a>

## Chaos::Private::FCollisionContextAllocator::BeginDetectCollisions

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionConstraintAllocator.h, строка 150 · function

```
void Chaos::Private::FCollisionContextAllocator::BeginDetectCollisions(const int32 InEpoch)
```

AST · строки 150–156

```
152 Вызывает check(NewActiveConstraints.IsEmpty())
153 Вызывает check(NewMidPhases.IsEmpty())
155 Записывает в CurrentEpoch значение InEpoch
```

<a id="sym-1402609"></a>

## Chaos::Private::FCollisionContextAllocator::FindMidPhaseImpl

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionConstraintAllocator.h, строка 160 · function

```
FParticlePairMidPhase * Chaos::Private::FCollisionContextAllocator::FindMidPhaseImpl(FGeometryParticleHandle * Particle0,FGeometryParticleHandle * Particle1,FGeometryParticleHandle * SearchParticle)
```

AST · строки 160–166

```
162 Вызывает check((SearchParticle == Particle0) || (SearchParticle == Particle1))
164 Объявляет — const Private::FCollisionParticlePairKey Key = Private::FCollisionParticlePairKey(Particle0, Particle1);
165 Возвращает SearchParticle->ParticleCollisions().FindMidPhase(Key.GetKey())
```

<a id="sym-1402610"></a>

## Chaos::Private::FCollisionContextAllocator::CreateMidPhase

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionConstraintAllocator.h, строка 169 · function

```
FParticlePairMidPhase * Chaos::Private::FCollisionContextAllocator::CreateMidPhase(FGeometryParticleHandle * Particle0,FGeometryParticleHandle * Particle1,const FCollisionContext & Context)
```

AST · строки 169–184

```
171 Объявляет — const Private::FCollisionParticlePairKey Key = Private::FCollisionParticlePairKey(Particle0, Particle1);
174 Ветка препроцессора — #if CHAOS_MIDPHASE_OBJECTPOOL_ENABLED
175   Объявляет — FParticlePairMidPhase* MidPhase = MidPhasePool.Alloc();
176   Ветка препроцессора — #else
177     Объявляет — FParticlePairMidPhase* MidPhase = FParticlePairMidPhase::Make(Particle0, Particle1);
180 Вызывает NewMidPhases.Add(MidPhase)
182 Вызывает MidPhase->Init(Particle0, Particle1, Key, Context)
183 Возвращает MidPhase
```

<a id="sym-1402611"></a>

## Chaos::Private::FCollisionConstraintAllocator::UE_NONCOPYABLE

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionConstraintAllocator.h, строка 236 · prototype

```
Chaos::Private::FCollisionConstraintAllocator::UE_NONCOPYABLE(FCollisionConstraintAllocator)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1402612"></a>

## Chaos::Private::FCollisionConstraintAllocator::FCollisionConstraintAllocator

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionConstraintAllocator.h, строка 238 · function

```
Chaos::Private::FCollisionConstraintAllocator::FCollisionConstraintAllocator(const int32 InNumCollisionsPerBlock=1000)
```

AST · строки 238–249

```
239 Инициализирует — : CollisionContainer(nullptr) , ContextAllocators() , NumCollisionsPerBlock(InNumCollisionsPerBlock) , ParticlePairMidPhases() , ActiveConstraints() , ActiveCCDConstraints() , CurrentEpoch(0) , bIsDeteministic(false) , bInCollisionDetectionPhase(false)
248 Пустое тело функции.
```

<a id="sym-1402613"></a>

## Chaos::Private::FCollisionConstraintAllocator::~FCollisionConstraintAllocator

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionConstraintAllocator.h, строка 251 · function

```
Chaos::Private::FCollisionConstraintAllocator::~FCollisionConstraintAllocator()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 251–255

```
254 Вызывает Reset()
```

<a id="sym-1402614"></a>

## Chaos::Private::FCollisionConstraintAllocator::SetCollisionContainer

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionConstraintAllocator.h, строка 257 · function

```
void Chaos::Private::FCollisionConstraintAllocator::SetCollisionContainer(FPBDCollisionConstraints * InCollisionContainer)
```

Выполняет присваивание CollisionContainer из InCollisionContainer. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 257–260

```
259 Записывает в CollisionContainer значение InCollisionContainer
```

<a id="sym-1402615"></a>

## Chaos::Private::FCollisionConstraintAllocator::SetMaxContexts

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionConstraintAllocator.h, строка 262 · function

```
void Chaos::Private::FCollisionConstraintAllocator::SetMaxContexts(const int32 MaxContexts)
```

AST · строки 262–278

```
268 Объявляет — const int32 NumNewContexts = MaxContexts - ContextAllocators.Num();
269 Если (NumNewContexts > 0)
271   Вызывает ContextAllocators.Reserve(MaxContexts)
272   Цикл — for (int32 NewIndex = 0; NewIndex < NumNewContexts; ++NewIndex)
274     Объявляет — TUniquePtr<FCollisionContextAllocator> ContextAllocator = MakeUnique<FCollisionContextAllocator>(CollisionContainer, NumCollisionsPerBlock, CurrentEpoch);
275     Вызывает ContextAllocators.Emplace(MoveTemp(ContextAllocator))
```

<a id="sym-1402616"></a>

## Chaos::Private::FCollisionConstraintAllocator::GetContextAllocator

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionConstraintAllocator.h, строка 280 · function

```
FCollisionContextAllocator * Chaos::Private::FCollisionConstraintAllocator::GetContextAllocator(const int32 Index)
```

AST · строки 280–283

```
282 Возвращает ContextAllocators[Index].Get()
```

<a id="sym-1402617"></a>

## Chaos::Private::FCollisionConstraintAllocator::GetConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionConstraintAllocator.h, строка 291 · function

```
TArrayView<FPBDCollisionConstraint * const> Chaos::Private::FCollisionConstraintAllocator::GetConstraints() const
```

Возвращает результат MakeArrayView с аргументами ActiveConstraints. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 291–294

```
293 Возвращает MakeArrayView(ActiveConstraints)
```

<a id="sym-1402618"></a>

## Chaos::Private::FCollisionConstraintAllocator::GetCCDConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionConstraintAllocator.h, строка 302 · function

```
TArrayView<FPBDCollisionConstraint * const> Chaos::Private::FCollisionConstraintAllocator::GetCCDConstraints() const
```

Возвращает результат MakeArrayView с аргументами ActiveCCDConstraints. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 302–305

```
304 Возвращает MakeArrayView(ActiveCCDConstraints)
```

<a id="sym-1402619"></a>

## Chaos::Private::FCollisionConstraintAllocator::GetConstConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionConstraintAllocator.h, строка 313 · function

```
TArrayView<const FPBDCollisionConstraint * const> Chaos::Private::FCollisionConstraintAllocator::GetConstConstraints() const
```

Возвращает результат MakeArrayView с аргументами ActiveConstraints. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 313–316

```
315 Возвращает MakeArrayView(ActiveConstraints)
```

<a id="sym-1402620"></a>

## Chaos::Private::FCollisionConstraintAllocator::GetCurrentEpoch

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionConstraintAllocator.h, строка 318 · function

```
int32 Chaos::Private::FCollisionConstraintAllocator::GetCurrentEpoch() const
```

AST · строки 318–321

```
320 Возвращает CurrentEpoch
```

<a id="sym-1402621"></a>

## Chaos::Private::FCollisionConstraintAllocator::IsConstraintExpired

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionConstraintAllocator.h, строка 330 · function

```
bool Chaos::Private::FCollisionConstraintAllocator::IsConstraintExpired(const FPBDCollisionConstraint & Constraint)
```

AST · строки 330–334

```
332 Объявляет — const bool bIsExpired = Constraint.GetContainerCookie().LastUsedEpoch < CurrentEpoch;
333 Возвращает bIsExpired
```

<a id="sym-1402622"></a>

## Chaos::Private::FCollisionConstraintAllocator::Reset

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionConstraintAllocator.h, строка 339 · function

```
void Chaos::Private::FCollisionConstraintAllocator::Reset()
```

AST · строки 339–347

```
341 Вызывает ActiveConstraints.Reset()
342 Вызывает ActiveCCDConstraints.Reset()
343 Вызывает ParticlePairMidPhases.Reset()
346 Вызывает ContextAllocators.Reset()
```

<a id="sym-1402623"></a>

## Chaos::Private::FCollisionConstraintAllocator::BeginFrame

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionConstraintAllocator.h, строка 353 · function

```
void Chaos::Private::FCollisionConstraintAllocator::BeginFrame()
```

AST · строки 353–359

```
355 Вызывает ResetActiveConstraints()
357 Вызывает ActiveConstraints.Reset()
358 Вызывает ActiveCCDConstraints.Reset()
```

<a id="sym-1402624"></a>

## Chaos::Private::FCollisionConstraintAllocator::BeginDetectCollisions

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionConstraintAllocator.h, строка 365 · function

```
void Chaos::Private::FCollisionConstraintAllocator::BeginDetectCollisions()
```

AST · строки 365–388

```
367 Вызывает check(!bInCollisionDetectionPhase)
368 Записывает в bInCollisionDetectionPhase значение true
376 Операция — ++CurrentEpoch
378 Перебор — for (const TUniquePtr<FCollisionContextAllocator>& ContextAllocator : ContextAllocators)
380   Вызывает ContextAllocator->BeginDetectCollisions(CurrentEpoch)
383 Вызывает ResetActiveConstraints()
386 Вызывает ActiveConstraints.Reset()
387 Вызывает ActiveCCDConstraints.Reset()
```

<a id="sym-1402625"></a>

## Chaos::Private::FCollisionConstraintAllocator::EndDetectCollisions

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionConstraintAllocator.h, строка 394 · prototype

```
void Chaos::Private::FCollisionConstraintAllocator::EndDetectCollisions()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395123)

Комментарий исходника

```
@brief Called after collision detection to clean up
Prunes unused contacts
```

<a id="sym-1402626"></a>

## Chaos::Private::FCollisionConstraintAllocator::PruneExpiredItems

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionConstraintAllocator.h, строка 399 · function

```
void Chaos::Private::FCollisionConstraintAllocator::PruneExpiredItems()
```

Передаёт управление PruneExpiredMidPhases без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 399–402

```
401 Вызывает PruneExpiredMidPhases()
```

<a id="sym-1402627"></a>

## Chaos::Private::FCollisionConstraintAllocator::ProcessNewMidPhases

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionConstraintAllocator.h, строка 407 · prototype

```
void Chaos::Private::FCollisionConstraintAllocator::ProcessNewMidPhases()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395114)

Комментарий исходника

```
Collect all the midphases created on the context allocators (probably on multiple threads) and register them
```

<a id="sym-1402628"></a>

## Chaos::Private::FCollisionConstraintAllocator::ProcessInjectedConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionConstraintAllocator.h, строка 412 · function

```
void Chaos::Private::FCollisionConstraintAllocator::ProcessInjectedConstraints()
```

Передаёт управление ProcessNewItems без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 412–415

```
414 Вызывает ProcessNewItems()
```

<a id="sym-1402629"></a>

## Chaos::Private::FCollisionConstraintAllocator::AddActiveConstraint

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionConstraintAllocator.h, строка 423 · prototype

```
void Chaos::Private::FCollisionConstraintAllocator::AddActiveConstraint(FPBDCollisionConstraint * Constraint)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395126)

Комментарий исходника

```
This should be called when a sleeping constraint is activated after the narrow phase, typically
in the island manager. This is mainly so that any systems asking for a list of active constraints
are provided all constraints that may have contributed to the simulation, including those that
were added when an island is awoken.
```

<a id="sym-1402630"></a>

## Chaos::Private::FCollisionConstraintAllocator::AddResimConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionConstraintAllocator.h, строка 429 · function

```
void Chaos::Private::FCollisionConstraintAllocator::AddResimConstraints(const TArray<FPBDCollisionConstraint> & InConstraints,const FCollisionContext Context)
```

AST · строки 429–456

```
431 Перебор — for (const FPBDCollisionConstraint& SourceConstraint : InConstraints)
436   Объявляет — FGeometryParticleHandle* Particle0 = SourceConstraint.Particle[0];
437   Объявляет — FGeometryParticleHandle* Particle1 = SourceConstraint.Particle[1];
438   Если (ShouldSwapParticleOrder(Particle0, Particle1))
440     Вызывает Swap(Particle0, Particle1)
443   Объявляет — FParticlePairMidPhase* MidPhase = Context.GetAllocator()->GetMidPhase(Particle0, Particle1, SourceConstraint.Particle[0], Context);
447   Вызывает ProcessNewMidPhases()
449   Если (MidPhase != nullptr)
451     Вызывает MidPhase->InjectCollision(SourceConstraint, Context)
455 Вызывает ProcessNewConstraints()
```

<a id="sym-1402631"></a>

## Chaos::Private::FCollisionConstraintAllocator::SortConstraintsHandles

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionConstraintAllocator.h, строка 461 · function

```
void Chaos::Private::FCollisionConstraintAllocator::SortConstraintsHandles()
```

Передаёт управление SortActiveConstraints без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 461–464

```
463 Вызывает SortActiveConstraints()
```

<a id="sym-1402632"></a>

## Chaos::Private::FCollisionConstraintAllocator::RemoveParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionConstraintAllocator.h, строка 470 · prototype

```
void Chaos::Private::FCollisionConstraintAllocator::RemoveParticle(FGeometryParticleHandle * Particle)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395130)

Комментарий исходника

```
@brief Destroy all collision and caches involving the particle
Called when a particle is destroyed or disabled (not sleeping).
```

<a id="sym-1402633"></a>

## Chaos::Private::FCollisionConstraintAllocator::VisitConstCollisions

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionConstraintAllocator.h, строка 477 · function

```
void Chaos::Private::FCollisionConstraintAllocator::VisitConstCollisions(const TLambda & Visitor,const ECollisionVisitorFlags & VisitFlags=ECollisionVisitorFlags::VisitDefault) const
```

AST · строки 477–486

```
479 Перебор — for (const FParticlePairMidPhasePtr& MidPhase : ParticlePairMidPhases)
481   Если (MidPhase->VisitConstCollisions(Visitor, VisitFlags) == ECollisionVisitorResult::Stop)
483     Завершает вызов без значения
```

<a id="sym-1402634"></a>

## Chaos::Private::FCollisionConstraintAllocator::VisitCollisions

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionConstraintAllocator.h, строка 493 · function

```
void Chaos::Private::FCollisionConstraintAllocator::VisitCollisions(const TLambda & Visitor) const
```

AST · строки 493–502

```
495 Перебор — for (const FParticlePairMidPhasePtr& MidPhase : ParticlePairMidPhases)
497   Если (MidPhase->VisitCollisions(Visitor) == ECollisionVisitorResult::Stop)
499     Завершает вызов без значения
```

<a id="sym-1402635"></a>

## Chaos::Private::FCollisionConstraintAllocator::VisitMidPhases

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionConstraintAllocator.h, строка 509 · function

```
void Chaos::Private::FCollisionConstraintAllocator::VisitMidPhases(const TLambda & Visitor)
```

AST · строки 509–518

```
511 Перебор — for (FParticlePairMidPhasePtr& MidPhase : ParticlePairMidPhases)
513   Если (Visitor(*MidPhase) == ECollisionVisitorResult::Stop)
515     Завершает вызов без значения
```

<a id="sym-1402636"></a>

## Chaos::Private::FCollisionConstraintAllocator::GetNumMidPhases

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionConstraintAllocator.h, строка 523 · function

```
int32 Chaos::Private::FCollisionConstraintAllocator::GetNumMidPhases() const
```

Возвращает результат ParticlePairMidPhases.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 523–526

```
525 Возвращает ParticlePairMidPhases.Num()
```

<a id="sym-1402637"></a>

## Chaos::Private::FCollisionConstraintAllocator::SetIsDeterministic

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionConstraintAllocator.h, строка 531 · function

```
void Chaos::Private::FCollisionConstraintAllocator::SetIsDeterministic(const bool bInIsDeterministic)
```

Выполняет присваивание bIsDeteministic из bInIsDeterministic. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 531–534

```
533 Записывает в bIsDeteministic значение bInIsDeterministic
```

<a id="sym-1402638"></a>

## Chaos::Private::FCollisionConstraintAllocator::ProcessNewItems

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionConstraintAllocator.h, строка 540 · prototype

```
void Chaos::Private::FCollisionConstraintAllocator::ProcessNewItems()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395121)

Комментарий исходника

```
Gather all the newly created items and finalize their setup
```

<a id="sym-1402639"></a>

## Chaos::Private::FCollisionConstraintAllocator::AddMidPhase

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionConstraintAllocator.h, строка 542 · function

```
void Chaos::Private::FCollisionConstraintAllocator::AddMidPhase(FParticlePairMidPhasePtr && MidPhase)
```

AST · строки 542–545

```
544 Вызывает ParticlePairMidPhases.Emplace(MoveTemp(MidPhase))
```

<a id="sym-1402640"></a>

## Chaos::Private::FCollisionConstraintAllocator::DetachParticlePairMidPhase

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionConstraintAllocator.h, строка 550 · function

```
void Chaos::Private::FCollisionConstraintAllocator::DetachParticlePairMidPhase(FParticlePairMidPhase * MidPhase)
```

AST · строки 550–561

```
552 Если (FGeometryParticleHandle* Particle0 = MidPhase->GetParticle0())
554   Вызывает Particle0->ParticleCollisions().RemoveMidPhase(Particle0, MidPhase)
557 Если (FGeometryParticleHandle* Particle1 = MidPhase->GetParticle1())
559   Вызывает Particle1->ParticleCollisions().RemoveMidPhase(Particle1, MidPhase)
```

<a id="sym-1402641"></a>

## Chaos::Private::FCollisionConstraintAllocator::PruneExpiredMidPhases

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionConstraintAllocator.h, строка 564 · prototype

```
void Chaos::Private::FCollisionConstraintAllocator::PruneExpiredMidPhases()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395125)

Комментарий исходника

```
Find all midphases that have not been updated this tick (i.e., bounds no longer overlap) and destroy them
```

<a id="sym-1402642"></a>

## Chaos::Private::FCollisionConstraintAllocator::ProcessNewConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionConstraintAllocator.h, строка 567 · prototype

```
void Chaos::Private::FCollisionConstraintAllocator::ProcessNewConstraints()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395120)

Комментарий исходника

```
Collect all the constraints activated in the collision tasks and register them (calls ActivateConstraintImp on each)
```

<a id="sym-1402643"></a>

## Chaos::Private::FCollisionConstraintAllocator::ProcessNewNonCcdConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionConstraintAllocator.h, строка 568 · prototype

```
void Chaos::Private::FCollisionConstraintAllocator::ProcessNewNonCcdConstraints(const TArray<FPBDCollisionConstraint * > & NewConstraints,TArray<FPBDCollisionConstraint * > & AllCCDConstraints)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395116)

<a id="sym-1402644"></a>

## Chaos::Private::FCollisionConstraintAllocator::ProcessNewCcdConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionConstraintAllocator.h, строка 569 · prototype

```
void Chaos::Private::FCollisionConstraintAllocator::ProcessNewCcdConstraints()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395118)

<a id="sym-1402645"></a>

## Chaos::Private::FCollisionConstraintAllocator::AddActiveConstraintImpl

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionConstraintAllocator.h, строка 571 · prototype

```
void Chaos::Private::FCollisionConstraintAllocator::AddActiveConstraintImpl(FPBDCollisionConstraint * Constraint)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395127)

<a id="sym-1402646"></a>

## Chaos::Private::FCollisionConstraintAllocator::SetConstraintCookie

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionConstraintAllocator.h, строка 572 · prototype

```
void Chaos::Private::FCollisionConstraintAllocator::SetConstraintCookie(FPBDCollisionConstraint * Constraint,int32 Index)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395128)

<a id="sym-1402647"></a>

## Chaos::Private::FCollisionConstraintAllocator::RemoveActiveConstraint

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionConstraintAllocator.h, строка 573 · prototype

```
void Chaos::Private::FCollisionConstraintAllocator::RemoveActiveConstraint(FPBDCollisionConstraint & Constraint)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395129)

<a id="sym-1402648"></a>

## Chaos::Private::FCollisionConstraintAllocator::SortActiveConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionConstraintAllocator.h, строка 575 · prototype

```
void Chaos::Private::FCollisionConstraintAllocator::SortActiveConstraints()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395133)

<a id="sym-1402649"></a>

## Chaos::Private::FCollisionConstraintAllocator::ResetActiveConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionConstraintAllocator.h, строка 577 · prototype

```
void Chaos::Private::FCollisionConstraintAllocator::ResetActiveConstraints()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395124)

<a id="sym-1402650"></a>

## Chaos::CollisionVisitorShouldVisit

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionConstraintAllocator.h, строка 618 · function

```
bool Chaos::CollisionVisitorShouldVisit(const FPBDCollisionConstraint * Constraint,const ECollisionVisitorFlags VisitFlags)
```

AST · строки 618–664

```
620 Если (Constraint == nullptr)
622   Возвращает false
625 Если (!(VisitFlags & ECollisionVisitorFlags::VisitDisabled))
629   Если (!(VisitFlags & ECollisionVisitorFlags::VisitSleeping))
632     Если (!Constraint->IsEnabled())
634       Возвращает false
637   Иначе
640     Если (!Constraint->IsEnabled() && !Constraint->IsSleeping())
642       Возвращает false
647 Если (!(VisitFlags & ECollisionVisitorFlags::VisitSleeping))
649   Если (Constraint->IsSleeping())
651     Возвращает false
655 Если (!(VisitFlags & ECollisionVisitorFlags::VisitExpired))
657   Если (!Constraint->IsCurrent())
659     Возвращает false
663 Возвращает true
```

<a id="sym-1402651"></a>

## Chaos::FParticlePairMidPhase::VisitCollisions

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionConstraintAllocator.h, строка 667 · function

```
ECollisionVisitorResult Chaos::FParticlePairMidPhase::VisitCollisions(const TLambda & Visitor,const ECollisionVisitorFlags VisitFlags)
```

AST · строки 667–719

```
669 Если (GetMidPhaseType() == EParticlePairMidPhaseType::ShapePair)
671   Объявляет — FShapePairParticlePairMidPhase* This = static_cast<FShapePairParticlePairMidPhase*>(this);
673   Перебор — for (FSingleShapePairCollisionDetector& ShapePair : This->ShapePairDetectors)
675     Если (CollisionVisitorShouldVisit(ShapePair.GetConstraint(), VisitFlags))
677       Если (Visitor(*ShapePair.GetConstraint()) == ECollisionVisitorResult::Stop)
679         Возвращает ECollisionVisitorResult::Stop
685 Если (GetMidPhaseType() == EParticlePairMidPhaseType::Generic)
687   Объявляет — FGenericParticlePairMidPhase* This = static_cast<FGenericParticlePairMidPhase*>(this);
688   Перебор — for (auto& KVP : This->Constraints)
690     Объявляет — FPBDCollisionConstraintPtr& Constraint = KVP.Value;
692     Если (CollisionVisitorShouldVisit(Constraint.Get(), VisitFlags))
694       Если (Visitor(*Constraint) == ECollisionVisitorResult::Stop)
696         Возвращает ECollisionVisitorResult::Stop
702 Если (GetMidPhaseType() == EParticlePairMidPhaseType::SphereApproximation)
704   Объявляет — FSphereApproximationParticlePairMidPhase* This = static_cast<FSphereApproximationParticlePairMidPhase*>(this);
705   Объявляет — FPBDCollisionConstraint* Constraint = This->Constraint.Get();
706   Если (Constraint != nullptr)
708     Если (CollisionVisitorShouldVisit(Constraint, VisitFlags))
710       Если (Visitor(*Constraint) == ECollisionVisitorResult::Stop)
712         Возвращает ECollisionVisitorResult::Stop
718 Возвращает ECollisionVisitorResult::Continue
```

<a id="sym-1402652"></a>

## Chaos::FParticlePairMidPhase::VisitConstCollisions

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionConstraintAllocator.h, строка 723 · function

```
ECollisionVisitorResult Chaos::FParticlePairMidPhase::VisitConstCollisions(const TLambda & Visitor,const ECollisionVisitorFlags VisitFlags) const
```

AST · строки 723–774

```
725 Если (GetMidPhaseType() == EParticlePairMidPhaseType::ShapePair)
727   Объявляет — const FShapePairParticlePairMidPhase* This = static_cast<const FShapePairParticlePairMidPhase*>(this);
728   Перебор — for (const FSingleShapePairCollisionDetector& ShapePair : This->ShapePairDetectors)
730     Если (CollisionVisitorShouldVisit(ShapePair.GetConstraint(), VisitFlags))
732       Если (Visitor(*ShapePair.GetConstraint()) == ECollisionVisitorResult::Stop)
734         Возвращает ECollisionVisitorResult::Stop
740 Если (GetMidPhaseType() == EParticlePairMidPhaseType::Generic)
742   Объявляет — const FGenericParticlePairMidPhase* This = static_cast<const FGenericParticlePairMidPhase*>(this);
743   Перебор — for (const auto& KVP : This->Constraints)
745     Объявляет — const FPBDCollisionConstraintPtr& Constraint = KVP.Value;
747     Если (CollisionVisitorShouldVisit(Constraint.Get(), VisitFlags))
749       Если (Visitor(*Constraint) == ECollisionVisitorResult::Stop)
751         Возвращает ECollisionVisitorResult::Stop
757 Если (GetMidPhaseType() == EParticlePairMidPhaseType::SphereApproximation)
759   Объявляет — const FSphereApproximationParticlePairMidPhase* This = static_cast<const FSphereApproximationParticlePairMidPhase*>(this);
760   Объявляет — const FPBDCollisionConstraint* Constraint = This->Constraint.Get();
761   Если (Constraint != nullptr)
763     Если (CollisionVisitorShouldVisit(Constraint, VisitFlags))
765       Если (Visitor(*Constraint) == ECollisionVisitorResult::Stop)
767         Возвращает ECollisionVisitorResult::Stop
773 Возвращает ECollisionVisitorResult::Continue
```

<a id="sym-1402653"></a>

## Chaos::FParticleCollisions::VisitMidPhases

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionConstraintAllocator.h, строка 778 · function

```
ECollisionVisitorResult Chaos::FParticleCollisions::VisitMidPhases(const TLambda & Lambda)
```

AST · строки 778–788

```
780 Цикл — for (int32 Index = 0; Index < MidPhases.Num(); ++Index)
782   Если (Lambda(*MidPhases[Index].Value) == ECollisionVisitorResult::Stop)
784     Возвращает ECollisionVisitorResult::Stop
787 Возвращает ECollisionVisitorResult::Continue
```

<a id="sym-1402654"></a>

## Chaos::FParticleCollisions::VisitConstMidPhases

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionConstraintAllocator.h, строка 791 · function

```
ECollisionVisitorResult Chaos::FParticleCollisions::VisitConstMidPhases(const TLambda & Lambda) const
```

AST · строки 791–801

```
793 Цикл — for (int32 Index = 0; Index < MidPhases.Num(); ++Index)
795   Если (Lambda(*MidPhases[Index].Value) == ECollisionVisitorResult::Stop)
797     Возвращает ECollisionVisitorResult::Stop
800 Возвращает ECollisionVisitorResult::Continue
```

<a id="sym-1402655"></a>

## Chaos::FParticleCollisions::VisitCollisions

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionConstraintAllocator.h, строка 804 · function

```
ECollisionVisitorResult Chaos::FParticleCollisions::VisitCollisions(const TLambda & Visitor,const ECollisionVisitorFlags VisitFlags)
```

AST · строки 804–814

```
806 Возвращает VisitMidPhases([&Visitor, VisitFlags](FParticlePairMidPhase& MidPhase) { if (MidPhase.VisitCollisions(Visitor, VisitFlags) == ECollisionVisitorResult::Stop) { return ECollisionVisitorResult::Stop; } return ECollisionVisitorResult::Continue; })
```

<a id="sym-1402656"></a>

## Chaos::FParticleCollisions::VisitCollisions::__anon83e6b7800102

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionConstraintAllocator.h, строка 807 · function

```
Chaos::FParticleCollisions::VisitCollisions::__anon83e6b7800102(FParticlePairMidPhase& MidPhase)
```

Лямбда AST · строки 807–813

```
806 Захват лямбды — [&Visitor, VisitFlags]
808 Если (MidPhase.VisitCollisions(Visitor, VisitFlags) == ECollisionVisitorResult::Stop)
810   Возвращает ECollisionVisitorResult::Stop
812 Возвращает ECollisionVisitorResult::Continue
```

<a id="sym-1402657"></a>

## Chaos::FParticleCollisions::VisitConstCollisions

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionConstraintAllocator.h, строка 817 · function

```
ECollisionVisitorResult Chaos::FParticleCollisions::VisitConstCollisions(const TLambda & Visitor,const ECollisionVisitorFlags VisitFlags) const
```

AST · строки 817–827

```
819 Возвращает VisitConstMidPhases([&Visitor, VisitFlags](const FParticlePairMidPhase& MidPhase) { if (MidPhase.VisitConstCollisions(Visitor, VisitFlags) == ECollisionVisitorResult::Stop) { return ECollisionVisitorResult::Stop; } return ECollisionVisitorResult::Continue; })
```

<a id="sym-1402658"></a>

## Chaos::FParticleCollisions::VisitConstCollisions::__anon83e6b7800202

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionConstraintAllocator.h, строка 820 · function

```
Chaos::FParticleCollisions::VisitConstCollisions::__anon83e6b7800202(const FParticlePairMidPhase& MidPhase)
```

Лямбда AST · строки 820–826

```
819 Захват лямбды — [&Visitor, VisitFlags]
821 Если (MidPhase.VisitConstCollisions(Visitor, VisitFlags) == ECollisionVisitorResult::Stop)
823   Возвращает ECollisionVisitorResult::Stop
825 Возвращает ECollisionVisitorResult::Continue
```

<a id="sym-1402659"></a>

## Chaos::FIgnoreCollisionManager::FStorageData::Reset

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionConstraintFlags.h, строка 46 · function

```
void Chaos::FIgnoreCollisionManager::FStorageData::Reset()
```

AST · строки 46–51

```
48 Вызывает PendingActivations.Reset()
49 Вызывает PendingDeactivations.Reset()
50 Записывает в ExternalTimestamp значение INDEX_NONE
```

<a id="sym-1402660"></a>

## Chaos::FIgnoreCollisionManager::FIgnoreCollisionManager

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionConstraintFlags.h, строка 54 · function

```
Chaos::FIgnoreCollisionManager::FIgnoreCollisionManager()
```

AST · строки 54–58

```
55 Инициализирует — : StorageDataProducer(nullptr)
57 Записывает в StorageDataProducer значение GetNewStorageData()
```

<a id="sym-1402661"></a>

## Chaos::FIgnoreCollisionManager::ContainsHandle

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionConstraintFlags.h, строка 66 · prototype

```
bool Chaos::FIgnoreCollisionManager::ContainsHandle(FHandleID Body0) const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395135)

<a id="sym-1402662"></a>

## Chaos::FIgnoreCollisionManager::IgnoresCollision

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionConstraintFlags.h, строка 68 · prototype

```
bool Chaos::FIgnoreCollisionManager::IgnoresCollision(FHandleID Body0,FHandleID Body1) const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395136)

<a id="sym-1402663"></a>

## Chaos::FIgnoreCollisionManager::NumIgnoredCollision

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionConstraintFlags.h, строка 70 · prototype

```
int32 Chaos::FIgnoreCollisionManager::NumIgnoredCollision(FHandleID Body0) const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395138)

<a id="sym-1402664"></a>

## Chaos::FIgnoreCollisionManager::IgnoresCollision

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionConstraintFlags.h, строка 75 · prototype

```
bool Chaos::FIgnoreCollisionManager::IgnoresCollision(const FGeometryParticleHandle * Particle0,const FGeometryParticleHandle * Particle1) const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395143)

Комментарий исходника

```
Return true if we should ignore collisions between the two particles
```

<a id="sym-1402665"></a>

## Chaos::FIgnoreCollisionManager::AddIgnoreCollisions

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionConstraintFlags.h, строка 81 · prototype

```
void Chaos::FIgnoreCollisionManager::AddIgnoreCollisions(FGeometryParticleHandle * Particle0,FGeometryParticleHandle * Particle1)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395145)

Комментарий исходника

```
Add an ignore entry for collisions of Particle0->Particle1.
Note, this will add an entry for both particles against the other if both particles are dynamic or kinematic.
```

<a id="sym-1402666"></a>

## Chaos::FIgnoreCollisionManager::RemoveIgnoreCollisions

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionConstraintFlags.h, строка 86 · prototype

```
void Chaos::FIgnoreCollisionManager::RemoveIgnoreCollisions(FGeometryParticleHandle * Particle0,FGeometryParticleHandle * Particle1)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395146)

Комментарий исходника

```
Remove an ignore entry for collisions of Particle0->Particle1 (in both directions if applicable)
```

<a id="sym-1402667"></a>

## Chaos::FIgnoreCollisionManager::GetPendingActivationsForGameThread

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionConstraintFlags.h, строка 94 · function

```
FPendingMap & Chaos::FIgnoreCollisionManager::GetPendingActivationsForGameThread(int32 ExternalTimestamp)
```

Границы Ctags · строки 94–106

```
96 Если (StorageDataProducer->ExternalTimestamp == INDEX_NONE)
98   Записывает в StorageDataProducer->ExternalTimestamp значение ExternalTimestamp
100 Иначе
102   Вызывает ensure(StorageDataProducer->ExternalTimestamp == ExternalTimestamp)
105 Возвращает StorageDataProducer->PendingActivations
```

<a id="sym-1402668"></a>

## Chaos::FIgnoreCollisionManager::GetPendingDeactivationsForGameThread

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionConstraintFlags.h, строка 108 · function

```
FDeactivationSet & Chaos::FIgnoreCollisionManager::GetPendingDeactivationsForGameThread(int32 ExternalTimestamp)
```

Границы Ctags · строки 108–120

```
110 Если (StorageDataProducer->ExternalTimestamp == INDEX_NONE)
112   Записывает в StorageDataProducer->ExternalTimestamp значение ExternalTimestamp
114 Иначе
116   Вызывает ensure(StorageDataProducer->ExternalTimestamp == ExternalTimestamp)
119 Возвращает StorageDataProducer->PendingDeactivations
```

<a id="sym-1402669"></a>

## Chaos::FIgnoreCollisionManager::PushProducerStorageData_External

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionConstraintFlags.h, строка 122 · function

```
void Chaos::FIgnoreCollisionManager::PushProducerStorageData_External(int32 ExternalTimestamp)
```

AST · строки 122–130

```
124 Если (StorageDataProducer->ExternalTimestamp != INDEX_NONE)
126   Вызывает ensure(ExternalTimestamp == StorageDataProducer->ExternalTimestamp)
127   Вызывает StorageDataQueue.Enqueue(StorageDataProducer)
128   Записывает в StorageDataProducer значение GetNewStorageData()
```

<a id="sym-1402670"></a>

## Chaos::FIgnoreCollisionManager::ProcessPendingQueues

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionConstraintFlags.h, строка 141 · prototype

```
void Chaos::FIgnoreCollisionManager::ProcessPendingQueues(FPBDRigidsSolver & Solver)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395149)

<a id="sym-1402671"></a>

## Chaos::FIgnoreCollisionManager::PopStorageData_Internal

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionConstraintFlags.h, строка 146 · prototype

```
void Chaos::FIgnoreCollisionManager::PopStorageData_Internal(int32 ExternalTimestamp)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395148)

<a id="sym-1402672"></a>

## Chaos::FIgnoreCollisionManager::AddIgnoreCollisionsFor

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionConstraintFlags.h, строка 151 · function

```
void Chaos::FIgnoreCollisionManager::AddIgnoreCollisionsFor(FHandleID Body0,FHandleID Body1)
```

AST · строки 151–151

```
151 Пустое тело функции.
```

<a id="sym-1402673"></a>

## Chaos::FIgnoreCollisionManager::RemoveIgnoreCollisionsFor

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionConstraintFlags.h, строка 153 · function

```
int32 Chaos::FIgnoreCollisionManager::RemoveIgnoreCollisionsFor(FHandleID Body0,FHandleID Body1)
```

AST · строки 153–153

```
153 Возвращает 0
```

<a id="sym-1402674"></a>

## Chaos::FIgnoreCollisionManager::GetParticleHandle

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionConstraintFlags.h, строка 157 · prototype

```
FGeometryParticleHandle * Chaos::FIgnoreCollisionManager::GetParticleHandle(FHandleID Body,FPBDRigidsSolver & Solver)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395147)

<a id="sym-1402675"></a>

## Chaos::FIgnoreCollisionManager::SetIgnoreCollisionFlag

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionConstraintFlags.h, строка 158 · prototype

```
void Chaos::FIgnoreCollisionManager::SetIgnoreCollisionFlag(FPBDRigidParticleHandle * Rigid,const bool bUsesIgnoreCollisionManager)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395144)

<a id="sym-1402676"></a>

## Chaos::FIgnoreCollisionManager::AddIgnoreCollisionsImpl

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionConstraintFlags.h, строка 159 · prototype

```
void Chaos::FIgnoreCollisionManager::AddIgnoreCollisionsImpl(FHandleID Body0,FHandleID Body1)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395139)

<a id="sym-1402677"></a>

## Chaos::FIgnoreCollisionManager::RemoveIgnoreCollisionsImpl

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionConstraintFlags.h, строка 160 · prototype

```
int32 Chaos::FIgnoreCollisionManager::RemoveIgnoreCollisionsImpl(FHandleID Body0,FHandleID Body1)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395141)

<a id="sym-1402678"></a>

## Chaos::FIgnoreCollisionManager::FIgnoreEntry::FIgnoreEntry

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionConstraintFlags.h, строка 167 · prototype

```
Chaos::FIgnoreCollisionManager::FIgnoreEntry::FIgnoreEntry()
```

Явное объявление · строки 167–167

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1402679"></a>

## Chaos::FIgnoreCollisionManager::FIgnoreEntry::FIgnoreEntry

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionConstraintFlags.h, строка 168 · function

```
Chaos::FIgnoreCollisionManager::FIgnoreEntry::FIgnoreEntry(FHandleID InId)
```

AST · строки 168–171

```
169 Инициализирует — : Id(InId) , Count(1)
171 Пустое тело функции.
```

<a id="sym-1402680"></a>

## Chaos::FIgnoreCollisionManager::GetNewStorageData

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionConstraintFlags.h, строка 177 · function

```
FStorageData * Chaos::FIgnoreCollisionManager::GetNewStorageData()
```

AST · строки 177–187

```
179 Объявляет — FStorageData* StorageData;
180 Если (StorageDataFreePool.Dequeue(StorageData))
182   Возвращает StorageData
185 Вызывает StorageDataBackingBuffer.Emplace(MakeUnique<FStorageData>())
186 Возвращает StorageDataBackingBuffer.Last().Get()
```

<a id="sym-1402681"></a>

## Chaos::FIgnoreCollisionManager::ReleaseStorageData

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionConstraintFlags.h, строка 189 · function

```
void Chaos::FIgnoreCollisionManager::ReleaseStorageData(FStorageData * InStorageData)
```

AST · строки 189–193

```
191 Вызывает InStorageData->Reset()
192 Вызывает StorageDataFreePool.Enqueue(InStorageData)
```

<a id="sym-1402682"></a>

## Chaos::FCollisionDetectorSettings::FCollisionDetectorSettings

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionContext.h, строка 19 · function

```
Chaos::FCollisionDetectorSettings::FCollisionDetectorSettings()
```

AST · строки 19–33

```
20 Инициализирует — : BoundsExpansion(0) , BoundsVelocityInflation(0) , MaxVelocityBoundsExpansion(0) , BoundsVelocityInflationMACD(0) , MaxVelocityBoundsExpansionMACD(0) , bFilteringEnabled(true) , bDeferNarrowPhase(false) , bAllowManifolds(true) , bAllowManifoldReuse(true) , bAllowCCD(true) , bAllowMACD(false) , EvolutionName()
32 Пустое тело функции.
```

<a id="sym-1402683"></a>

## Chaos::FCollisionDetectorSettings::GetName

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionContext.h, строка 73 · function

```
const FString & Chaos::FCollisionDetectorSettings::GetName() const
```

Возвращает результат EvolutionName.Value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 73–76

```
75 Возвращает EvolutionName.Value()
```

<a id="sym-1402684"></a>

## Chaos::FCollisionContext::FCollisionContext

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionContext.h, строка 85 · function

```
Chaos::FCollisionContext::FCollisionContext()
```

AST · строки 85–90

```
86 Инициализирует — : Settings(nullptr) , Allocator(nullptr) , MidPhase(nullptr)
89 Пустое тело функции.
```

<a id="sym-1402685"></a>

## Chaos::FCollisionContext::Reset

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionContext.h, строка 92 · function

```
void Chaos::FCollisionContext::Reset()
```

AST · строки 92–97

```
94 Записывает в Settings значение nullptr
95 Записывает в Allocator значение nullptr
96 Записывает в MidPhase значение nullptr
```

<a id="sym-1402686"></a>

## Chaos::FCollisionContext::GetSettings

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionContext.h, строка 99 · function

```
const FCollisionDetectorSettings & Chaos::FCollisionContext::GetSettings() const
```

Границы Ctags · строки 99–99

```
99 Возвращает *Settings
```

<a id="sym-1402687"></a>

## Chaos::FCollisionContext::SetSettings

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionContext.h, строка 100 · function

```
void Chaos::FCollisionContext::SetSettings(const FCollisionDetectorSettings & InSettings)
```

AST · строки 100–100

```
100 Записывает в Settings значение &InSettings
```

<a id="sym-1402688"></a>

## Chaos::FCollisionContext::GetAllocator

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionContext.h, строка 102 · function

```
Private::FCollisionContextAllocator * Chaos::FCollisionContext::GetAllocator() const
```

AST · строки 102–102

```
102 Возвращает Allocator
```

<a id="sym-1402689"></a>

## Chaos::FCollisionContext::SetAllocator

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionContext.h, строка 103 · function

```
void Chaos::FCollisionContext::SetAllocator(Private::FCollisionContextAllocator * InAllocator)
```

Выполняет присваивание Allocator из InAllocator. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 103–103

```
103 Записывает в Allocator значение InAllocator
```

<a id="sym-1402690"></a>

## Chaos::FCollisionDetector::FCollisionDetector

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionDetector.h, строка 16 · function

```
Chaos::FCollisionDetector::FCollisionDetector(FPBDCollisionConstraints & InCollisionContainer)
```

AST · строки 16–19

```
17 Инициализирует — : CollisionContainer(InCollisionContainer)
18 Пустое тело функции.
```

<a id="sym-1402691"></a>

## Chaos::FCollisionDetector::~FCollisionDetector

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionDetector.h, строка 21 · prototype

```
Chaos::FCollisionDetector::~FCollisionDetector()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1402692"></a>

## Chaos::FCollisionDetector::GetSettings

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionDetector.h, строка 24 · prototype

```
const FCollisionDetectorSettings & Chaos::FCollisionDetector::GetSettings() const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395150)

<a id="sym-1402693"></a>

## Chaos::FCollisionDetector::SetSettings

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionDetector.h, строка 27 · prototype

```
void Chaos::FCollisionDetector::SetSettings(const FCollisionDetectorSettings & InSettings)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395151)

<a id="sym-1402694"></a>

## Chaos::FCollisionDetector::SetBoundsExpansion

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionDetector.h, строка 30 · prototype

```
void Chaos::FCollisionDetector::SetBoundsExpansion(const FReal InBoundsExpansion)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395152)

<a id="sym-1402695"></a>

## Chaos::FCollisionDetector::SetBoundsVelocityInflation

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionDetector.h, строка 33 · function

```
void Chaos::FCollisionDetector::SetBoundsVelocityInflation(const FReal InBoundsVelocityInflation)
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-1402696"></a>

## Chaos::FCollisionDetector::GetCollisionContainer

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionDetector.h, строка 35 · function

```
FPBDCollisionConstraints & Chaos::FCollisionDetector::GetCollisionContainer()
```

Границы Ctags · строки 35–35

```
35 Возвращает CollisionContainer
```

<a id="sym-1402697"></a>

## Chaos::FCollisionDetector::DetectCollisions

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionDetector.h, строка 37 · prototype

```
void Chaos::FCollisionDetector::DetectCollisions(const FReal Dt,FEvolutionResimCache * ResimCache)
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1402698"></a>

## Chaos::ParticlePairBroadPhaseFilter

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionFilter.h, строка 22 · function

```
bool Chaos::ParticlePairBroadPhaseFilter(const FGeometryParticleHandle * Particle1,const FGeometryParticleHandle * Particle2,const FIgnoreCollisionManager * IgnoreCollisionManager)
```

AST · строки 22–95

```
27 Если (Particle1 == Particle2)
29   Возвращает false
32 Объявляет — bool bIsKinematic1 = true;
33 Объявляет — bool bUseIgnoreCollisionManager1 = false;
34 Объявляет — bool bDisabled1 = false;
35 Объявляет — int32 CollisionGroup1 = 0;
36 Объявляет — const FPBDRigidParticleHandle* Rigid1 = Particle1->CastToRigidParticle();
37 Если (Rigid1 != nullptr)
39   Записывает в bIsKinematic1 значение Rigid1->IsKinematic()
40   Записывает в bUseIgnoreCollisionManager1 значение Rigid1->UseIgnoreCollisionManager()
41   Записывает в bDisabled1 значение Rigid1->Disabled()
42   Записывает в CollisionGroup1 значение Rigid1->CollisionGroup()
45 Объявляет — bool bIsKinematic2 = true;
46 Объявляет — bool bUseIgnoreCollisionManager2 = false;
47 Объявляет — bool bDisabled2 = false;
48 Объявляет — int32 CollisionGroup2 = 0;
49 Объявляет — const FPBDRigidParticleHandle* Rigid2 = Particle2->CastToRigidParticle();
50 Если (Rigid2 != nullptr)
52   Записывает в bIsKinematic2 значение Rigid2->IsKinematic()
53   Записывает в bUseIgnoreCollisionManager2 значение Rigid2->UseIgnoreCollisionManager()
54   Записывает в bDisabled2 значение Rigid2->Disabled()
55   Записывает в CollisionGroup2 значение Rigid2->CollisionGroup()
60 Если (bDisabled1 || bDisabled2)
62   Возвращает false
66 Если (bIsKinematic1 && bIsKinematic2)
68   Возвращает false
70 Вызывает check((Rigid1 != nullptr) || (Rigid2 != nullptr))
76 Если (CollisionGroup1 == INDEX_NONE || CollisionGroup2 == INDEX_NONE)
78   Возвращает false
80 Если ((CollisionGroup1 != 0) && (CollisionGroup2 != 0) && (CollisionGroup1 != CollisionGroup2))
82   Возвращает false
86 Если ((bUseIgnoreCollisionManager1 || bUseIgnoreCollisionManager2) && (IgnoreCollisionManager != nullptr))
88   Если (IgnoreCollisionManager->IgnoresCollision(Particle1, Particle2))
90     Возвращает false
94 Возвращает true
```

<a id="sym-1402699"></a>

## Chaos::IsFilterValid

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionFilter.h, строка 102 · function

```
bool Chaos::IsFilterValid(const FCollisionFilterData & Filter)
```

AST · строки 102–105

```
104 Возвращает Filter.Word0 || Filter.Word1 || Filter.Word2 || Filter.Word3
```

<a id="sym-1402700"></a>

## Chaos::FilterHasSimEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionFilter.h, строка 110 · function

```
bool Chaos::FilterHasSimEnabled(const FPerShapeData * Shape)
```

AST · строки 110–113

```
112 Возвращает (!Shape || (Shape->GetSimEnabled() && Shape->GetShapeFilterData().IsSimValid()))
```

<a id="sym-1402701"></a>

## Chaos::DoCollide

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionFilter.h, строка 115 · function

```
bool Chaos::DoCollide(EImplicitObjectType ImplicitType,const FPerShapeData * Shape)
```

AST · строки 115–142

```
120 Если (!FilterHasSimEnabled(Shape))
120   Возвращает false
125 Если (Shape)
127   Если (ImplicitType == ImplicitObjectType::TriangleMesh && Shape->GetCollisionTraceType() != EChaosCollisionTraceFlag::Chaos_CTF_UseComplexAsSimple)
129     Возвращает false
131   Иначе
131     Если (Shape->GetCollisionTraceType() == EChaosCollisionTraceFlag::Chaos_CTF_UseComplexAsSimple && ImplicitType != ImplicitObjectType::TriangleMesh)
133       Возвращает false
136 Иначе
136   Если (ImplicitType == ImplicitObjectType::TriangleMesh)
138     Возвращает false
141 Возвращает true
```

<a id="sym-1402702"></a>

## Chaos::DoCollide

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionFilter.h, строка 147 · function

```
bool Chaos::DoCollide(EImplicitObjectType Implicit0Type,const FPerShapeData * Shape0,EImplicitObjectType Implicit1Type,const FPerShapeData * Shape1)
```

AST · строки 147–165

```
150 Если (!DoCollide(Implicit0Type, Shape0))
150   Возвращает false
151 Если (!DoCollide(Implicit1Type, Shape1))
151   Возвращает false
156 Если (Shape0 && Shape1)
158   Объявляет — const Filter::FShapeFilterData& ShapeFilter0 = Shape0->GetShapeFilterData();
159   Объявляет — const Filter::FShapeFilterData& ShapeFilter1 = Shape1->GetShapeFilterData();
160   Объявляет — const Filter::ENarrowFilterResult HitType = ShapeFilter0.NarrowFilter(ShapeFilter1);
161   Возвращает HitType != Filter::ENarrowFilterResult::None
164 Возвращает true
```

<a id="sym-1402703"></a>

## Chaos::ShapePairNarrowPhaseFilter

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionFilter.h, строка 173 · function

```
bool Chaos::ShapePairNarrowPhaseFilter(EImplicitObjectType Implicit0Type,const FPerShapeData * Shape0,EImplicitObjectType Implicit1Type,const FPerShapeData * Shape1)
```

Возвращает результат DoCollide с аргументами Implicit0Type, Shape0, Implicit1Type, Shape1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 173–176

```
175 Возвращает DoCollide(Implicit0Type, Shape0, Implicit1Type, Shape1)
```

<a id="sym-1402704"></a>

## Chaos::OrderIndependentHashCombine

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionKeys.h, строка 13 · function

```
uint32 Chaos::OrderIndependentHashCombine(const uint32 A,const uint32 B)
```

AST · строки 13–23

```
15 Если (A < B)
17   Возвращает ::HashCombine(A, B)
19 Иначе
21   Возвращает ::HashCombine(B, A)
```

<a id="sym-1402705"></a>

## Chaos::AreParticlesInPreferredOrder

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionKeys.h, строка 28 · function

```
bool Chaos::AreParticlesInPreferredOrder(const FGeometryParticleHandle * Particle0,const FGeometryParticleHandle * Particle1)
```

AST · строки 28–31

```
30 Возвращает (Particle1->ParticleID() < Particle0->ParticleID())
```

<a id="sym-1402706"></a>

## Chaos::ShouldSwapParticleOrder

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionKeys.h, строка 37 · function

```
bool Chaos::ShouldSwapParticleOrder(const bool bIsDynamicOrSleeping0,const bool bIsDynamicOrSleeping1,const bool bIsParticle0Preferred)
```

AST · строки 37–40

```
39 Возвращает !bIsDynamicOrSleeping0 || (bIsDynamicOrSleeping1 && !bIsParticle0Preferred)
```

<a id="sym-1402707"></a>

## Chaos::ShouldSwapParticleOrder

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionKeys.h, строка 41 · function

```
bool Chaos::ShouldSwapParticleOrder(const FGeometryParticleHandle * Particle0,const FGeometryParticleHandle * Particle1)
```

AST · строки 41–48

```
43 Объявляет — const EObjectStateType ObjectState0 = Particle0->ObjectState();
44 Объявляет — const EObjectStateType ObjectState1 = Particle1->ObjectState();
45 Объявляет — const bool bIsDynamicOrSleeping0 = (ObjectState0 == EObjectStateType::Dynamic) || (ObjectState0 == EObjectStateType::Sleeping);
46 Объявляет — const bool bIsDynamicOrSleeping1 = (ObjectState1 == EObjectStateType::Dynamic) || (ObjectState1 == EObjectStateType::Sleeping);
47 Возвращает ShouldSwapParticleOrder(bIsDynamicOrSleeping0, bIsDynamicOrSleeping1, AreParticlesInPreferredOrder(Particle0, Particle1))
```

<a id="sym-1402708"></a>

## Chaos::Private::FCollisionParticlePairKey::FCollisionParticlePairKey

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionKeys.h, строка 63 · function

```
Chaos::Private::FCollisionParticlePairKey::FCollisionParticlePairKey()
```

Выполняет присваивание Key.Key64 из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 63–66

```
65 Записывает в Key.Key64 значение 0
```

<a id="sym-1402709"></a>

## Chaos::Private::FCollisionParticlePairKey::FCollisionParticlePairKey

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionKeys.h, строка 68 · function

```
Chaos::Private::FCollisionParticlePairKey::FCollisionParticlePairKey(const FGeometryParticleHandle * Particle0,const FGeometryParticleHandle * Particle1,const bool bSymmetric=true)
```

Передаёт управление GenerateKey с аргументами Particle0, Particle1, bSymmetric. Сам вызов записан как отдельная инструкция.

AST · строки 68–71

```
70 Вызывает GenerateKey(Particle0, Particle1, bSymmetric)
```

<a id="sym-1402710"></a>

## Chaos::Private::FCollisionParticlePairKey::GetKey

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionKeys.h, строка 73 · function

```
uint64 Chaos::Private::FCollisionParticlePairKey::GetKey() const
```

AST · строки 73–76

```
75 Возвращает Key.Key64
```

<a id="sym-1402711"></a>

## Chaos::Private::FCollisionParticlePairKey::GetHash

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionKeys.h, строка 78 · function

```
uint32 Chaos::Private::FCollisionParticlePairKey::GetHash() const
```

AST · строки 78–83

```
82 Возвращает ::HashCombineFast(uint32(Key.Key64 & 0xFFFFFFFF), uint32((Key.Key64 >> 32) & 0xFFFFFFFF))
```

<a id="sym-1402712"></a>

## Chaos::Private::operator ==

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionKeys.h, строка 85 · function

```
bool Chaos::Private::operator ==(const FCollisionParticlePairKey & L,const FCollisionParticlePairKey & R)
```

Результат определяет оператор == для левого операнда L.Key.Key64 и правого операнда R.Key.Key64.

AST · строки 85–88

```
87 Возвращает L.Key.Key64 == R.Key.Key64
```

<a id="sym-1402713"></a>

## Chaos::Private::operator !=

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionKeys.h, строка 90 · function

```
bool Chaos::Private::operator !=(const FCollisionParticlePairKey & L,const FCollisionParticlePairKey & R)
```

Результат определяет оператор != для левого операнда L.Key.Key64 и правого операнда R.Key.Key64.

AST · строки 90–93

```
92 Возвращает L.Key.Key64 != R.Key.Key64
```

<a id="sym-1402714"></a>

## Chaos::Private::operator <

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionKeys.h, строка 95 · function

```
bool Chaos::Private::operator <(const FCollisionParticlePairKey & L,const FCollisionParticlePairKey & R)
```

Результат определяет оператор < для левого операнда L.Key.Key64 и правого операнда R.Key.Key64.

AST · строки 95–98

```
97 Возвращает L.Key.Key64 < R.Key.Key64
```

<a id="sym-1402715"></a>

## Chaos::Private::FCollisionParticlePairKey::GenerateKey

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionKeys.h, строка 101 · function

```
void Chaos::Private::FCollisionParticlePairKey::GenerateKey(const FGeometryParticleHandle * Particle0,const FGeometryParticleHandle * Particle1,const bool bSymmetric)
```

AST · строки 101–127

```
103 Записывает в Key.Key64 значение 0
104 Если ((Particle0 != nullptr) && (Particle1 != nullptr))
106   Объявляет — const bool bIsLocalID0 = Particle0->ParticleID().LocalID != INDEX_NONE;
107   Объявляет — const bool bIsLocalID1 = Particle1->ParticleID().LocalID != INDEX_NONE;
108   Объявляет — const uint32 ID0 = uint32((bIsLocalID0) ? Particle0->ParticleID().LocalID : Particle0->ParticleID().GlobalID);
109   Объявляет — const uint32 ID1 = uint32((bIsLocalID1) ? Particle1->ParticleID().LocalID : Particle1->ParticleID().GlobalID);
112   Если (!bSymmetric || (ID0 < ID1))
114     Записывает в Key.Key32s[0].Key31 значение ID0
115     Записывает в Key.Key32s[0].IsLocal значение bIsLocalID0
116     Записывает в Key.Key32s[1].Key31 значение ID1
117     Записывает в Key.Key32s[1].IsLocal значение bIsLocalID1
119   Иначе
121     Записывает в Key.Key32s[0].Key31 значение ID1
122     Записывает в Key.Key32s[0].IsLocal значение bIsLocalID1
123     Записывает в Key.Key32s[1].Key31 значение ID0
124     Записывает в Key.Key32s[1].IsLocal значение bIsLocalID0
```

<a id="sym-1402716"></a>

## Chaos::Private::FCollisionShapePairKey::FCollisionShapePairKey

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionKeys.h, строка 158 · function

```
Chaos::Private::FCollisionShapePairKey::FCollisionShapePairKey()
```

AST · строки 158–161

```
159 Инициализирует — : Key(0)
160 Пустое тело функции.
```

<a id="sym-1402717"></a>

## Chaos::Private::FCollisionShapePairKey::FCollisionShapePairKey

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionKeys.h, строка 163 · function

```
Chaos::Private::FCollisionShapePairKey::FCollisionShapePairKey(const int32 InShapeID0,const int32 InShapeID1)
```

AST · строки 163–167

```
164 Инициализирует — : ShapeID0(InShapeID0) , ShapeID1(InShapeID1)
166 Пустое тело функции.
```

<a id="sym-1402718"></a>

## Chaos::Private::FCollisionShapePairKey::GetKey

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionKeys.h, строка 169 · function

```
uint64 Chaos::Private::FCollisionShapePairKey::GetKey() const
```

AST · строки 169–172

```
171 Возвращает Key
```

<a id="sym-1402719"></a>

## Chaos::Private::operator ==

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionKeys.h, строка 174 · function

```
bool Chaos::Private::operator ==(const FCollisionShapePairKey & L,const FCollisionShapePairKey & R)
```

Результат определяет оператор == для левого операнда L.Key и правого операнда R.Key.

AST · строки 174–177

```
176 Возвращает L.Key == R.Key
```

<a id="sym-1402720"></a>

## Chaos::Private::operator !=

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionKeys.h, строка 179 · function

```
bool Chaos::Private::operator !=(const FCollisionShapePairKey & L,const FCollisionShapePairKey & R)
```

Результат определяет оператор != для левого операнда L.Key и правого операнда R.Key.

AST · строки 179–182

```
181 Возвращает L.Key != R.Key
```

<a id="sym-1402721"></a>

## Chaos::Private::operator <

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionKeys.h, строка 184 · function

```
bool Chaos::Private::operator <(const FCollisionShapePairKey & L,const FCollisionShapePairKey & R)
```

Результат определяет оператор < для левого операнда L.Key и правого операнда R.Key.

AST · строки 184–187

```
186 Возвращает L.Key < R.Key
```

<a id="sym-1402722"></a>

## Chaos::Private::FCollisionSortKeyHashed::FCollisionSortKeyHashed

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionKeys.h, строка 212 · function

```
Chaos::Private::FCollisionSortKeyHashed::FCollisionSortKeyHashed()
```

AST · строки 212–215

```
213 Инициализирует — : Key(0)
214 Пустое тело функции.
```

<a id="sym-1402723"></a>

## Chaos::Private::FCollisionSortKeyHashed::FCollisionSortKeyHashed

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionKeys.h, строка 217 · function

```
Chaos::Private::FCollisionSortKeyHashed::FCollisionSortKeyHashed(const FGeometryParticleHandle * InParticle0,const int32 InShapeID0,const FGeometryParticleHandle * InParticle1,const int32 InShapeID1)
```

AST · строки 217–225

```
221 Вызывает check(false)
222 Объявляет — FCollisionParticlePairKey ParticlePairKey = FCollisionParticlePairKey(InParticle0, InParticle1, false);
223 Записывает в ParticlesKey значение ParticlePairKey.GetHash()
224 Записывает в ShapesKey значение ::HashCombineFast(::GetTypeHash(InShapeID0), ::GetTypeHash(InShapeID1))
```

<a id="sym-1402724"></a>

## Chaos::Private::operator ==

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionKeys.h, строка 227 · function

```
bool Chaos::Private::operator ==(const FCollisionSortKeyHashed & L,const FCollisionSortKeyHashed & R)
```

Результат определяет оператор == для левого операнда L.Key и правого операнда R.Key.

AST · строки 227–230

```
229 Возвращает L.Key == R.Key
```

<a id="sym-1402725"></a>

## Chaos::Private::operator !=

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionKeys.h, строка 232 · function

```
bool Chaos::Private::operator !=(const FCollisionSortKeyHashed & L,const FCollisionSortKeyHashed & R)
```

Результат определяет оператор != для левого операнда L.Key и правого операнда R.Key.

AST · строки 232–235

```
234 Возвращает L.Key != R.Key
```

<a id="sym-1402726"></a>

## Chaos::Private::operator <

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionKeys.h, строка 237 · function

```
bool Chaos::Private::operator <(const FCollisionSortKeyHashed & L,const FCollisionSortKeyHashed & R)
```

Результат определяет оператор < для левого операнда L.Key и правого операнда R.Key.

AST · строки 237–240

```
239 Возвращает L.Key < R.Key
```

<a id="sym-1402727"></a>

## Chaos::Private::FCollisionSortKeyNonHashed::FCollisionSortKeyNonHashed

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionKeys.h, строка 263 · function

```
Chaos::Private::FCollisionSortKeyNonHashed::FCollisionSortKeyNonHashed()
```

AST · строки 263–267

```
264 Инициализирует — : ParticlePairKey() , ShapePairKey()
266 Пустое тело функции.
```

<a id="sym-1402728"></a>

## Chaos::Private::FCollisionSortKeyNonHashed::FCollisionSortKeyNonHashed

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionKeys.h, строка 269 · function

```
Chaos::Private::FCollisionSortKeyNonHashed::FCollisionSortKeyNonHashed(const FGeometryParticleHandle * InParticle0,const int32 InShapeID0,const FGeometryParticleHandle * InParticle1,const int32 InShapeID1)
```

AST · строки 269–275

```
272 Инициализирует — : ParticlePairKey(InParticle0, InParticle1, false) , ShapePairKey(InShapeID0, InShapeID1)
274 Пустое тело функции.
```

<a id="sym-1402729"></a>

## Chaos::Private::operator ==

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionKeys.h, строка 277 · function

```
bool Chaos::Private::operator ==(const FCollisionSortKeyNonHashed & L,const FCollisionSortKeyNonHashed & R)
```

AST · строки 277–280

```
279 Возвращает (L.ParticlePairKey == R.ParticlePairKey) && (L.ShapePairKey == R.ShapePairKey)
```

<a id="sym-1402730"></a>

## Chaos::Private::operator !=

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionKeys.h, строка 282 · function

```
bool Chaos::Private::operator !=(const FCollisionSortKeyNonHashed & L,const FCollisionSortKeyNonHashed & R)
```

AST · строки 282–285

```
284 Возвращает (L.ParticlePairKey != R.ParticlePairKey) || (L.ShapePairKey != R.ShapePairKey)
```

<a id="sym-1402731"></a>

## Chaos::Private::operator <

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionKeys.h, строка 287 · function

```
bool Chaos::Private::operator <(const FCollisionSortKeyNonHashed & L,const FCollisionSortKeyNonHashed & R)
```

AST · строки 287–294

```
290 Объявляет — const bool ParticlePairLess = (L.ParticlePairKey < R.ParticlePairKey);
291 Объявляет — const bool ShapePairLess = (L.ShapePairKey < R.ShapePairKey);
292 Объявляет — const bool ParticlePairNotEqual = (L.ParticlePairKey != R.ParticlePairKey);
293 Возвращает ParticlePairNotEqual ? ParticlePairLess : ShapePairLess
```

<a id="sym-1402732"></a>

## Chaos::FCollisionParticlePairConstraintKey::FCollisionParticlePairConstraintKey

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionKeys.h, строка 321 · function

```
Chaos::FCollisionParticlePairConstraintKey::FCollisionParticlePairConstraintKey()
```

AST · строки 321–324

```
322 Инициализирует — : Key(0)
323 Пустое тело функции.
```

<a id="sym-1402733"></a>

## Chaos::FCollisionParticlePairConstraintKey::FCollisionParticlePairConstraintKey

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionKeys.h, строка 327 · function

```
Chaos::FCollisionParticlePairConstraintKey::FCollisionParticlePairConstraintKey(const FImplicitObject * Implicit0,const FBVHParticles * Simplicial0,const FImplicitObject * Implicit1,const FBVHParticles * Simplicial1)
```

AST · строки 327–333

```
328 Инициализирует — : Key(0)
330 Вызывает check((Implicit0 != nullptr) || (Simplicial0 != nullptr))
331 Вызывает check((Implicit1 != nullptr) || (Simplicial1 != nullptr))
332 Вызывает GenerateHash(nullptr, Implicit0, 0, Simplicial0, nullptr, Implicit1, 0, Simplicial1)
```

<a id="sym-1402734"></a>

## Chaos::FCollisionParticlePairConstraintKey::FCollisionParticlePairConstraintKey

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionKeys.h, строка 335 · function

```
Chaos::FCollisionParticlePairConstraintKey::FCollisionParticlePairConstraintKey(const FShapeInstance * Shape0,const FImplicitObject * Implicit0,const int32 ImplicitId0,const FBVHParticles * Simplicial0,const FShapeInstance * Shape1,const FImplicitObject * Implicit1,const int32 ImplicitId1,const FBVHParticles * Simplicial1)
```

AST · строки 335–349

```
344 Инициализирует — : Key(0)
346 Вызывает check((Implicit0 != nullptr) || (Simplicial0 != nullptr))
347 Вызывает check((Implicit1 != nullptr) || (Simplicial1 != nullptr))
348 Вызывает GenerateHash(Shape0, Implicit0, ImplicitId0, Simplicial0, Shape1, Implicit1, ImplicitId1, Simplicial1)
```

<a id="sym-1402735"></a>

## Chaos::FCollisionParticlePairConstraintKey::GetKey

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionKeys.h, строка 351 · function

```
uint32 Chaos::FCollisionParticlePairConstraintKey::GetKey() const
```

AST · строки 351–354

```
353 Возвращает Key
```

<a id="sym-1402736"></a>

## Chaos::operator ==

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionKeys.h, строка 356 · function

```
bool Chaos::operator ==(const FCollisionParticlePairConstraintKey & L,const FCollisionParticlePairConstraintKey & R)
```

Результат определяет оператор == для левого операнда L.Key и правого операнда R.Key.

AST · строки 356–359

```
358 Возвращает L.Key == R.Key
```

<a id="sym-1402737"></a>

## Chaos::operator !=

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionKeys.h, строка 361 · function

```
bool Chaos::operator !=(const FCollisionParticlePairConstraintKey & L,const FCollisionParticlePairConstraintKey & R)
```

AST · строки 361–364

```
363 Возвращает !(L == R)
```

<a id="sym-1402738"></a>

## Chaos::operator <

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionKeys.h, строка 366 · function

```
bool Chaos::operator <(const FCollisionParticlePairConstraintKey & L,const FCollisionParticlePairConstraintKey & R)
```

Результат определяет оператор < для левого операнда L.Key и правого операнда R.Key.

AST · строки 366–369

```
368 Возвращает L.Key < R.Key
```

<a id="sym-1402739"></a>

## Chaos::FCollisionParticlePairConstraintKey::GenerateHash

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionKeys.h, строка 372 · function

```
void Chaos::FCollisionParticlePairConstraintKey::GenerateHash(const FShapeInstance * Shape0,const FImplicitObject * Implicit0,const int32 ImplicitId0,const FBVHParticles * Simplicial0,const FShapeInstance * Shape1,const FImplicitObject * Implicit1,const int32 ImplicitId1,const FBVHParticles * Simplicial1)
```

AST · строки 372–387

```
382 Объявляет — uint32 Hash0 = (Implicit0 != nullptr) ? ::GetTypeHash(Implicit0) : ::GetTypeHash(Simplicial0);
383 Записывает в Hash0 значение HashCombine(Hash0, ImplicitId0)
384 Объявляет — uint32 Hash1 = (Implicit1 != nullptr) ? ::GetTypeHash(Implicit1) : ::GetTypeHash(Simplicial1);
385 Записывает в Hash1 значение HashCombine(Hash1, ImplicitId1)
386 Записывает в Key значение HashCombine(Hash0, Hash1)
```

<a id="sym-1402740"></a>

## Chaos::FParticleEdgeCollisionPruner::FParticleEdgeCollisionPruner

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionPruning.h, строка 19 · function

```
Chaos::FParticleEdgeCollisionPruner::FParticleEdgeCollisionPruner(FGeometryParticleHandle * InParticle)
```

AST · строки 19–22

```
20 Инициализирует — : Particle(InParticle)
21 Пустое тело функции.
```

<a id="sym-1402741"></a>

## Chaos::FParticleEdgeCollisionPruner::Prune

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionPruning.h, строка 24 · prototype

```
void Chaos::FParticleEdgeCollisionPruner::Prune()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395160)

<a id="sym-1402742"></a>

## Chaos::FParticleMeshCollisionPruner::FParticleMeshCollisionPruner

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionPruning.h, строка 37 · function

```
Chaos::FParticleMeshCollisionPruner::FParticleMeshCollisionPruner(FGeometryParticleHandle * InParticle)
```

AST · строки 37–40

```
38 Инициализирует — : Particle(InParticle)
39 Пустое тело функции.
```

<a id="sym-1402743"></a>

## Chaos::FParticleMeshCollisionPruner::Prune

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionPruning.h, строка 42 · prototype

```
void Chaos::FParticleMeshCollisionPruner::Prune()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395163)

<a id="sym-1402744"></a>

## Chaos::FParticleSubSurfaceCollisionPruner::FParticleSubSurfaceCollisionPruner

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionPruning.h, строка 56 · function

```
Chaos::FParticleSubSurfaceCollisionPruner::FParticleSubSurfaceCollisionPruner(FGeometryParticleHandle * InParticle)
```

AST · строки 56–59

```
57 Инициализирует — : Particle(InParticle)
58 Пустое тело функции.
```

<a id="sym-1402745"></a>

## Chaos::FParticleSubSurfaceCollisionPruner::Prune

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionPruning.h, строка 61 · prototype

```
void Chaos::FParticleSubSurfaceCollisionPruner::Prune(const FVec3 & UpVector)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395173)

<a id="sym-1402746"></a>

## Chaos::Private::GetImplicitCollisionType

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionUtil.h, строка 17 · function

```
EImplicitObjectType Chaos::Private::GetImplicitCollisionType(const FGeometryParticleHandle * Particle,const FImplicitObject * Implicit)
```

AST · строки 17–37

```
22 Объявляет — EImplicitObjectType ImplicitType = (Implicit != nullptr) ? GetInnerType(Implicit->GetCollisionType()) : ImplicitObjectType::Unknown;
25 Если ((ImplicitType == ImplicitObjectType::LevelSet) || (ImplicitType == ImplicitObjectType::Unknown))
27   Объявляет — const FBVHParticles* Simplicial = FConstGenericParticleHandle(Particle)->CollisionParticles().Get();
28   Объявляет — const bool bHasSimplicial = (Simplicial != nullptr) && (Simplicial->Size() > 0);
29   Если (!bHasSimplicial)
32     Записывает в ImplicitType значение (Implicit != nullptr) ? GetInnerType(Implicit->GetType()) : ImplicitObjectType::Unknown
36 Возвращает ImplicitType
```

<a id="sym-1402747"></a>

## Chaos::Private::CalculateImplicitBoundsTestFlags

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionUtil.h, строка 41 · function

```
FImplicitBoundsTestFlags Chaos::Private::CalculateImplicitBoundsTestFlags(FGeometryParticleHandle * Particle0,const FImplicitObject * Implicit0,const FPerShapeData * Shape0,FGeometryParticleHandle * Particle1,const FImplicitObject * Implicit1,const FPerShapeData * Shape1,FRealSingle & OutDistanceCheckSize)
```

AST · строки 41–85

```
46 Объявляет — FImplicitBoundsTestFlags Flags;
48 Объявляет — const EImplicitObjectType ImplicitType0 = GetImplicitCollisionType(Particle0, Implicit0);
49 Объявляет — const EImplicitObjectType ImplicitType1 = GetImplicitCollisionType(Particle1, Implicit1);
50 Объявляет — const bool bIsSphere0 = (ImplicitType0 == ImplicitObjectType::Sphere);
51 Объявляет — const bool bIsSphere1 = (ImplicitType1 == ImplicitObjectType::Sphere);
52 Объявляет — const bool bIsCapsule0 = (ImplicitType0 == ImplicitObjectType::Capsule);
53 Объявляет — const bool bIsCapsule1 = (ImplicitType1 == ImplicitObjectType::Capsule);
54 Объявляет — const bool bIsMesh0 = (ImplicitType0 == ImplicitObjectType::TriangleMesh) || (ImplicitType0 == ImplicitObjectType::HeightField);
55 Объявляет — const bool bIsMesh1 = (ImplicitType1 == ImplicitObjectType::TriangleMesh) || (ImplicitType1 == ImplicitObjectType::HeightField);
56 Объявляет — const bool bIsLevelSet = ((ImplicitType0 == ImplicitObjectType::LevelSet) || (ImplicitType1 == ImplicitObjectType::LevelSet));
58 Объявляет — const bool bHasBounds0 = (Implicit0 != nullptr) && Implicit0->HasBoundingBox();
59 Объявляет — const bool bHasBounds1 = (Implicit1 != nullptr) && Implicit1->HasBoundingBox();
60 Объявляет — const bool bAllowBoundsCheck = bChaos_Collision_EnableBoundsChecks && bHasBounds0 && bHasBounds1;
62 Записывает в Flags.bEnableAABBCheck значение bAllowBoundsCheck && !(bIsSphere0 && bIsSphere1)
63 Записывает в Flags.bEnableOBBCheck0 значение bAllowBoundsCheck && !bIsSphere0
64 Записывает в Flags.bEnableOBBCheck1 значение bAllowBoundsCheck && !bIsSphere1
65 Записывает в Flags.bEnableDistanceCheck значение bAllowBoundsCheck && bIsSphere0 && bIsSphere1
67 Записывает в OutDistanceCheckSize значение (Flags.bEnableDistanceCheck) ? FRealSingle(Implicit0->GetMarginf() + Implicit1->GetMarginf()) : 0
71 Записывает в Flags.bEnableManifoldUpdate значение !bIsSphere0 && !bIsSphere1 && !bIsCapsule0 && !bIsCapsule1 && !bIsLevelSet
75 Если (!bChaos_Collision_EnableLargeMeshManifolds)
77   Записывает в Flags.bEnableManifoldUpdate значение Flags.bEnableManifoldUpdate && !bIsMesh0 && !bIsMesh1
82 Записывает в Flags.bIsProbe значение Shape0->GetIsProbe() || Shape1->GetIsProbe()
84 Возвращает Flags
```

<a id="sym-1402748"></a>

## Chaos::ENUM_CLASS_FLAGS

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/CollisionVisitor.h, строка 33 · prototype

```
Chaos::ENUM_CLASS_FLAGS(ECollisionVisitorFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1402749"></a>

## Chaos::InvalidPhi

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ContactPoint.h, строка 29 · function

```
T Chaos::InvalidPhi()
```

AST · строки 29–32

```
31 Возвращает TNumericLimits<T>::Max()
```

<a id="sym-1402750"></a>

## Chaos::TContactPoint::TContactPoint

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ContactPoint.h, строка 61 · function

```
Chaos::TContactPoint::TContactPoint()
```

AST · строки 61–66

```
62 Инициализирует — : Phi(InvalidPhi<FRealType>()) , FaceIndex(INDEX_NONE) , ContactType(EContactPointType::Unknown)
65 Пустое тело функции.
```

<a id="sym-1402751"></a>

## Chaos::TContactPoint::TContactPoint

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ContactPoint.h, строка 69 · function

```
Chaos::TContactPoint::TContactPoint(const TContactPoint<U> & Other)
```

AST · строки 69–76

```
70 Инициализирует — : ShapeContactPoints{ TVec3<FRealType>(Other.ShapeContactPoints[0]), TVec3<FRealType>(Other.ShapeContactPoints[1]) } , ShapeContactNormal{ TVec3<FRealType>(Other.ShapeContactNormal) } , Phi(FRealType(Other.Phi)) , FaceIndex(Other.FaceIndex) , ContactType(Other.ContactType)
75 Пустое тело функции.
```

<a id="sym-1402752"></a>

## Chaos::TContactPoint::IsSet

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ContactPoint.h, строка 79 · function

```
bool Chaos::TContactPoint::IsSet() const
```

AST · строки 79–82

```
81 Возвращает (Phi != InvalidPhi<FRealType>())
```

<a id="sym-1402753"></a>

## Chaos::FManifoldPoint::FFlags::FFlags

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ContactPoint.h, строка 101 · function

```
Chaos::FManifoldPoint::FFlags::FFlags()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 101–101

```
101 Вызывает Reset()
```

<a id="sym-1402754"></a>

## Chaos::FManifoldPoint::FFlags::Reset

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ContactPoint.h, строка 103 · function

```
void Chaos::FManifoldPoint::FFlags::Reset()
```

Выполняет присваивание Bits из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 103–103

```
103 Записывает в Bits значение 0
```

<a id="sym-1402755"></a>

## Chaos::FManifoldPoint::FManifoldPoint

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ContactPoint.h, строка 122 · function

```
Chaos::FManifoldPoint::FManifoldPoint()
```

AST · строки 122–129

```
123 Инициализирует — : ContactPoint() , Flags() , TargetPhi(0) , InitialPhi(0) , ShapeAnchorPoints{ FVec3f(0), FVec3f(0) } , InitialShapeContactPoints{ FVec3f(0), FVec3f(0) }
129 Пустое тело функции.
```

<a id="sym-1402756"></a>

## Chaos::FManifoldPoint::FManifoldPoint

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ContactPoint.h, строка 131 · function

```
Chaos::FManifoldPoint::FManifoldPoint(const FContactPointf & InContactPoint)
```

AST · строки 131–138

```
132 Инициализирует — : ContactPoint(InContactPoint) , Flags() , TargetPhi(0) , InitialPhi(0) , ShapeAnchorPoints{ FVec3f(0), FVec3f(0) } , InitialShapeContactPoints{ FVec3f(0), FVec3f(0) }
138 Пустое тело функции.
```

<a id="sym-1402757"></a>

## Chaos::FSavedManifoldPoint::FSavedManifoldPoint

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ContactPoint.h, строка 178 · function

```
Chaos::FSavedManifoldPoint::FSavedManifoldPoint(const FVec3f & InShapeContactPoint0,const FVec3f & InShapeContactPoint1,FRealSingle InInitialPhi)
```

AST · строки 178–182

```
179 Инициализирует — : ShapeContactPoints{ InShapeContactPoint0, InShapeContactPoint1 } , InitialPhi(InInitialPhi)
181 Пустое тело функции.
```

<a id="sym-1402758"></a>

## Chaos::FManifoldPointResult::FManifoldPointResult

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ContactPoint.h, строка 191 · function

```
Chaos::FManifoldPointResult::FManifoldPointResult()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 191–194

```
193 Вызывает Reset()
```

<a id="sym-1402759"></a>

## Chaos::FManifoldPointResult::Reset

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ContactPoint.h, строка 196 · function

```
void Chaos::FManifoldPointResult::Reset()
```

AST · строки 196–202

```
198 Записывает в NetPushOut значение FVec3f(0)
199 Записывает в NetImpulse значение FVec3f(0)
200 Записывает в bIsValid значение false
201 Записывает в bInsideStaticFrictionCone значение false
```

<a id="sym-1402760"></a>

## Chaos::ComputeSweptContactTOIAndPhiAtTargetPenetration

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ContactPointsMiscShapes.h, строка 29 · prototype

```
bool Chaos::ComputeSweptContactTOIAndPhiAtTargetPenetration(const FReal DirDotNormal,const FReal SweepLength,const FReal HitDistance,const FReal IgnorePenetration,const FReal TargetPenetration,FReal & OutTOI,FReal & OutPhi)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395181)

Комментарий исходника

```
@brief Given a sweep result, calculate the sweep time at which the penetration depth will be TargetPenetration
This is based on the initial and final contact separation from the sweep test but modified so that
- we ignore separating contacts (increasing Phi)
- we ignore contacts that are separated at T=1 (EndPhi > 0)
- we ignore contacts if the penetration is less than the IgnorePenetration
- we calculate the TOI that leaves a penetration depth of TargetPenetration (except when initially overlapping by more than TargetPenetration, in which case TOI=0)

@param SweepLength The length of the sweep test
@param HitDistance The distance along the sweep where the shapes first touch
@param IgnorePenetration Ignore contacts if the depth at T=1 is less than this
@param TargetPenetration Calculate the TOI for this penetration depth
@param OutTOI The sweep time at which we hit the TargetPenetration, or "infinity" (numeric max)
@param OutPhi The depth at OutTOI, which is usually TargetPenetration unless OutTOI is zero
@return true if we have a TOI less than 1
```

<a id="sym-1402761"></a>

## Chaos::ComputeSweptContactTOIAndPhiAtTargetPenetration

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ContactPointsMiscShapes.h, строка 30 · prototype

```
bool Chaos::ComputeSweptContactTOIAndPhiAtTargetPenetration(const FVec3 & ContactNormal,const FVec3 & Dir,const FReal SweepLength,const FReal HitDistance,const FReal IgnorePenetration,const FReal TargetPenetration,FReal & OutTOI,FReal & OutPhi)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395182)

<a id="sym-1402762"></a>

## Chaos::LegacyComputeSweptContactTOIAndPhiAtTargetPenetration

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ContactPointsMiscShapes.h, строка 31 · prototype

```
void Chaos::LegacyComputeSweptContactTOIAndPhiAtTargetPenetration(const FReal DirDotNormal,const FReal Length,const FReal IgnorePenetration,const FReal TargetPenetration,FReal & InOutTOI,FReal & InOutPhi)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395183)

<a id="sym-1402763"></a>

## Chaos::GJKImplicitSweptContactPoint

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ContactPointsMiscShapes.h, строка 35 · prototype

```
FContactPoint Chaos::GJKImplicitSweptContactPoint(const FImplicitObject & A,const FRigidTransform3 & AStartTransform,const GeometryB & B,const FRigidTransform3 & BTransform,const FVec3 & Dir,const FReal Length,const FReal IgnorePenetration,const FReal TargetPenetration,FReal & TOI)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395175)

<a id="sym-1402764"></a>

## Chaos::GJKImplicitContactPoint

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ContactPointsMiscShapes.h, строка 39 · prototype

```
FContactPoint Chaos::GJKImplicitContactPoint(const FImplicitObject & A,const FRigidTransform3 & ATransform,const GeometryB & B,const FRigidTransform3 & BTransform,const FReal CullDistance)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395184)

<a id="sym-1402765"></a>

## Chaos::SphereSphereContactPoint

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ContactPointsMiscShapes.h, строка 41 · prototype

```
FContactPoint Chaos::SphereSphereContactPoint(const FSphere & Sphere1,const FRigidTransform3 & Sphere1Transform,const FSphere & Sphere2,const FRigidTransform3 & Sphere2Transform,const FRealSingle CullDistance)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395187)

<a id="sym-1402766"></a>

## Chaos::SpherePlaneContactPoint

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ContactPointsMiscShapes.h, строка 42 · prototype

```
FContactPoint Chaos::SpherePlaneContactPoint(const FSphere & Sphere,const FRigidTransform3 & SphereTransform,const TPlane<FReal,3> & Plane,const FRigidTransform3 & PlaneTransform)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395188)

<a id="sym-1402767"></a>

## Chaos::SphereBoxContactPoint

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ContactPointsMiscShapes.h, строка 43 · prototype

```
FContactPoint Chaos::SphereBoxContactPoint(const FSphere & Sphere,const FRigidTransform3 & SphereTransform,const FImplicitBox3 & Box,const FRigidTransform3 & BoxTransform)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395189)

<a id="sym-1402768"></a>

## Chaos::SphereCapsuleContactPoint

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ContactPointsMiscShapes.h, строка 44 · prototype

```
FContactPoint Chaos::SphereCapsuleContactPoint(const FSphere & A,const FRigidTransform3 & ATransform,const FCapsule & B,const FRigidTransform3 & BTransform)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395190)

<a id="sym-1402769"></a>

## Chaos::SphereTriangleMeshContactPoint

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ContactPointsMiscShapes.h, строка 47 · prototype

```
FContactPoint Chaos::SphereTriangleMeshContactPoint(const FSphere & A,const FRigidTransform3 & ATransform,const TriMeshType & B,const FRigidTransform3 & BTransform,const FReal CullDistance)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395191)

<a id="sym-1402770"></a>

## Chaos::SphereTriangleMeshSweptContactPoint

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ContactPointsMiscShapes.h, строка 50 · prototype

```
FContactPoint Chaos::SphereTriangleMeshSweptContactPoint(const FSphere & A,const FRigidTransform3 & ATransform,const TriMeshType & B,const FRigidTransform3 & BStartTransform,const FVec3 & Dir,const FReal Length,const FReal IgnorePenetration,const FReal TargetPenetration,FReal & TOI)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395192)

<a id="sym-1402771"></a>

## Chaos::BoxHeightFieldContactPoint

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ContactPointsMiscShapes.h, строка 52 · prototype

```
FContactPoint Chaos::BoxHeightFieldContactPoint(const FImplicitBox3 & A,const FRigidTransform3 & ATransform,const FHeightField & B,const FRigidTransform3 & BTransform,const FReal CullDistance)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395193)

<a id="sym-1402772"></a>

## Chaos::BoxTriangleMeshContactPoint

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ContactPointsMiscShapes.h, строка 55 · prototype

```
FContactPoint Chaos::BoxTriangleMeshContactPoint(const FImplicitBox3 & A,const FRigidTransform3 & ATransform,const TriMeshType & B,const FRigidTransform3 & BTransform,const FReal CullDistance)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395194)

<a id="sym-1402773"></a>

## Chaos::SphereHeightFieldContactPoint

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ContactPointsMiscShapes.h, строка 57 · prototype

```
FContactPoint Chaos::SphereHeightFieldContactPoint(const FSphere & A,const FRigidTransform3 & ATransform,const FHeightField & B,const FRigidTransform3 & BTransform,const FReal CullDistance)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395195)

<a id="sym-1402774"></a>

## Chaos::CapsuleHeightFieldContactPoint

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ContactPointsMiscShapes.h, строка 58 · prototype

```
FContactPoint Chaos::CapsuleHeightFieldContactPoint(const FCapsule & A,const FRigidTransform3 & ATransform,const FHeightField & B,const FRigidTransform3 & BTransform,const FReal CullDistance)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395196)

<a id="sym-1402775"></a>

## Chaos::CapsuleTriangleMeshContactPoint

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ContactPointsMiscShapes.h, строка 60 · prototype

```
FContactPoint Chaos::CapsuleTriangleMeshContactPoint(const FCapsule & A,const FRigidTransform3 & ATransform,const TriMeshType & B,const FRigidTransform3 & BTransform,const FReal CullDistance)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395197)

<a id="sym-1402776"></a>

## Chaos::CapsuleTriangleMeshSweptContactPoint

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ContactPointsMiscShapes.h, строка 62 · prototype

```
FContactPoint Chaos::CapsuleTriangleMeshSweptContactPoint(const FCapsule & A,const FRigidTransform3 & ATransform,const TriMeshType & B,const FRigidTransform3 & BStartTransform,const FVec3 & Dir,const FReal Length,const FReal IgnorePenetration,const FReal TargetPenetration,FReal & TOI)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395198)

<a id="sym-1402777"></a>

## Chaos::ConvexHeightFieldContactPoint

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ContactPointsMiscShapes.h, строка 64 · prototype

```
FContactPoint Chaos::ConvexHeightFieldContactPoint(const FImplicitObject & A,const FRigidTransform3 & ATransform,const FHeightField & B,const FRigidTransform3 & BTransform,const FReal CullDistance)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395199)

<a id="sym-1402778"></a>

## Chaos::ConvexTriangleMeshContactPoint

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ContactPointsMiscShapes.h, строка 65 · prototype

```
FContactPoint Chaos::ConvexTriangleMeshContactPoint(const FImplicitObject & A,const FRigidTransform3 & ATransform,const FImplicitObject & B,const FRigidTransform3 & BTransform,const FReal CullDistance)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395200)

<a id="sym-1402779"></a>

## Chaos::ConvexTriangleMeshSweptContactPoint

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ContactPointsMiscShapes.h, строка 67 · prototype

```
FContactPoint Chaos::ConvexTriangleMeshSweptContactPoint(const FImplicitObject & A,const FRigidTransform3 & ATransform,const TriMeshType & B,const FRigidTransform3 & BStartTransform,const FVec3 & Dir,const FReal Length,const FReal IgnorePenetration,const FReal TargetPenetration,FReal & TOI)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395202)

<a id="sym-1402780"></a>

## Chaos::CapsuleCapsuleContactPoint

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ContactPointsMiscShapes.h, строка 69 · prototype

```
FContactPoint Chaos::CapsuleCapsuleContactPoint(const FCapsule & A,const FRigidTransform3 & ATransform,const FCapsule & B,const FRigidTransform3 & BTransform)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395203)

<a id="sym-1402781"></a>

## Chaos::CapsuleBoxContactPoint

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ContactPointsMiscShapes.h, строка 70 · prototype

```
FContactPoint Chaos::CapsuleBoxContactPoint(const FCapsule & A,const FRigidTransform3 & ATransform,const FImplicitBox3 & B,const FRigidTransform3 & BTransform,const FVec3 & InitialDir)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395204)

<a id="sym-1402782"></a>

## Chaos::GetTriangleEdgeVerticesAtPosition

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ContactTriangles.h, строка 16 · function

```
bool Chaos::GetTriangleEdgeVerticesAtPosition(const FVec3 & Position,const FVec3 VertexA,const FVec3 VertexB,const FVec3 VertexC,int32 & OutEdgeVertexIndexA,int32 & OutEdgeVertexIndexB,const FReal BaryCentricTolerance=UE_KINDA_SMALL_NUMBER)
```

AST · строки 16–65

```
22 Записывает в OutEdgeVertexIndexA значение INDEX_NONE
23 Записывает в OutEdgeVertexIndexB значение INDEX_NONE
25 Объявляет — const FVec3 BaryCentric = ToBarycentric(Position, VertexA, VertexB, VertexC);
28 Если (FMath::IsNearlyEqual(BaryCentric.X, FReal(1), BaryCentricTolerance))
30   Записывает в OutEdgeVertexIndexA значение 0
31   Возвращает true
33 Если (FMath::IsNearlyEqual(BaryCentric.Y, FReal(1), BaryCentricTolerance))
35   Записывает в OutEdgeVertexIndexA значение 1
36   Возвращает true
38 Если (FMath::IsNearlyEqual(BaryCentric.Z, FReal(1), BaryCentricTolerance))
40   Записывает в OutEdgeVertexIndexA значение 2
41   Возвращает true
45 Если (FMath::IsNearlyEqual(BaryCentric.X, FReal(0), BaryCentricTolerance))
47   Записывает в OutEdgeVertexIndexA значение 1
48   Записывает в OutEdgeVertexIndexB значение 2
49   Возвращает true
51 Если (FMath::IsNearlyEqual(BaryCentric.Y, FReal(0), BaryCentricTolerance))
53   Записывает в OutEdgeVertexIndexA значение 2
54   Записывает в OutEdgeVertexIndexB значение 0
55   Возвращает true
57 Если (FMath::IsNearlyEqual(BaryCentric.Z, FReal(0), BaryCentricTolerance))
59   Записывает в OutEdgeVertexIndexA значение 0
60   Записывает в OutEdgeVertexIndexB значение 1
61   Возвращает true
64 Возвращает false
```

<a id="sym-1402783"></a>

## Chaos::GetTriangleEdgeVerticesAtPosition

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ContactTriangles.h, строка 67 · function

```
bool Chaos::GetTriangleEdgeVerticesAtPosition(const FVec3 & Position,const FVec3 Vertices[],int32 & OutEdgeVertexIndexA,int32 & OutEdgeVertexIndexB,const FReal BaryCentricTolerance=UE_KINDA_SMALL_NUMBER)
```

Возвращает результат GetTriangleEdgeVerticesAtPosition с аргументами  Position, Vertices[0], Vertices[1], Vertices[2], OutEdgeVertexIndexA, OutEdgeVertexIndexB, BaryCentricTolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–78

```
73 Возвращает GetTriangleEdgeVerticesAtPosition( Position, Vertices[0], Vertices[1], Vertices[2], OutEdgeVertexIndexA, OutEdgeVertexIndexB, BaryCentricTolerance)
```

<a id="sym-1402784"></a>

## Chaos::FContactTriangle::HasVertexIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ContactTriangles.h, строка 96 · function

```
bool Chaos::FContactTriangle::HasVertexIndex(const int32 VertexIndex) const
```

AST · строки 96–99

```
98 Возвращает (VertexIndices[0] == VertexIndex) || (VertexIndices[1] == VertexIndex) || (VertexIndices[2] == VertexIndex)
```

<a id="sym-1402785"></a>

## Chaos::FContactTriangle::GetCentroid

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ContactTriangles.h, строка 102 · function

```
FVec3 Chaos::FContactTriangle::GetCentroid() const
```

AST · строки 102–105

```
104 Возвращает (Vertices[0] + Vertices[1] + Vertices[2]) / FReal(3)
```

<a id="sym-1402786"></a>

## Chaos::FContactTriangle::GetOtherVertexPositions

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ContactTriangles.h, строка 108 · function

```
bool Chaos::FContactTriangle::GetOtherVertexPositions(const int32 VertexIndex,FVec3 & OutVertex0,FVec3 & OutVertex1) const
```

AST · строки 108–129

```
110 Если (VertexIndex == VertexIndices[0])
112   Записывает в OutVertex0 значение Vertices[1]
113   Записывает в OutVertex1 значение Vertices[2]
114   Возвращает true
116 Иначе
116   Если (VertexIndex == VertexIndices[1])
118     Записывает в OutVertex0 значение Vertices[2]
119     Записывает в OutVertex1 значение Vertices[0]
120     Возвращает true
122   Иначе
122     Если (VertexIndex == VertexIndices[2])
124       Записывает в OutVertex0 значение Vertices[0]
125       Записывает в OutVertex1 значение Vertices[1]
126       Возвращает true
128 Возвращает false
```

<a id="sym-1402787"></a>

## Chaos::FContactTriangle::GetEdgeVerticesAtPosition

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ContactTriangles.h, строка 133 · function

```
bool Chaos::FContactTriangle::GetEdgeVerticesAtPosition(const FVec3 & ContactPosition,FVec3 & OutEdgeVertexA,FVec3 & OutEdgeVertexB,int32 & OutEdgeVertexIndexA,int32 & OutEdgeVertexIndexB,const FReal BaryCentricTolerance=UE_KINDA_SMALL_NUMBER) const
```

AST · строки 133–155

```
135 Записывает в OutEdgeVertexIndexA значение INDEX_NONE
136 Записывает в OutEdgeVertexIndexB значение INDEX_NONE
138 Объявляет — int32 TriVertexIndexA, TriVertexIndexB;
139 Если (GetTriangleEdgeVerticesAtPosition(ContactPosition, Vertices, TriVertexIndexA, TriVertexIndexB, BaryCentricTolerance))
141   Если (TriVertexIndexA != INDEX_NONE)
143     Записывает в OutEdgeVertexIndexA значение VertexIndices[TriVertexIndexA]
144     Записывает в OutEdgeVertexA значение Vertices[TriVertexIndexA]
146   Если (TriVertexIndexB != INDEX_NONE)
148     Записывает в OutEdgeVertexIndexB значение VertexIndices[TriVertexIndexB]
149     Записывает в OutEdgeVertexB значение Vertices[TriVertexIndexB]
151   Возвращает true
154 Возвращает false
```

<a id="sym-1402788"></a>

## Chaos::FContactEdgeID::FContactEdgeID

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ContactTriangles.h, строка 164 · function

```
Chaos::FContactEdgeID::FContactEdgeID()
```

Границы Ctags · строки 164–167

```
166 Пустое тело функции.
```

<a id="sym-1402789"></a>

## Chaos::FContactEdgeID::FContactEdgeID

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ContactTriangles.h, строка 169 · function

```
Chaos::FContactEdgeID::FContactEdgeID(const FContactVertexID VertexIndexA,const FContactVertexID VertexIndexB)
```

AST · строки 169–183

```
173 Если ((VertexIndexA < VertexIndexB) || (VertexIndexB == INDEX_NONE))
175   Записывает в VertexIDs[0] значение VertexIndexA
176   Записывает в VertexIDs[1] значение VertexIndexB
178 Иначе
180   Записывает в VertexIDs[0] значение VertexIndexB
181   Записывает в VertexIDs[1] значение VertexIndexA
```

<a id="sym-1402790"></a>

## Chaos::FContactEdgeID::IsValid

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ContactTriangles.h, строка 185 · function

```
bool Chaos::FContactEdgeID::IsValid() const
```

AST · строки 185–188

```
187 Возвращает (VertexIDs[0] != INDEX_NONE) && (VertexIDs[1] != INDEX_NONE)
```

<a id="sym-1402791"></a>

## Chaos::operator ==

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ContactTriangles.h, строка 190 · function

```
bool Chaos::operator ==(const FContactEdgeID & L,const FContactEdgeID & R)
```

Результат определяет оператор == для левого операнда L.EdgeID и правого операнда R.EdgeID.

AST · строки 190–193

```
192 Возвращает L.EdgeID == R.EdgeID
```

<a id="sym-1402792"></a>

## Chaos::operator !=

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ContactTriangles.h, строка 195 · function

```
bool Chaos::operator !=(const FContactEdgeID & L,const FContactEdgeID & R)
```

Результат определяет оператор != для левого операнда L.EdgeID и правого операнда R.EdgeID.

AST · строки 195–198

```
197 Возвращает L.EdgeID != R.EdgeID
```

<a id="sym-1402793"></a>

## Chaos::operator <

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ContactTriangles.h, строка 200 · function

```
bool Chaos::operator <(const FContactEdgeID & L,const FContactEdgeID & R)
```

Результат определяет оператор < для левого операнда L.EdgeID и правого операнда R.EdgeID.

AST · строки 200–203

```
202 Возвращает L.EdgeID < R.EdgeID
```

<a id="sym-1402794"></a>

## Chaos::GetTypeHash

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ContactTriangles.h, строка 205 · function

```
uint32 Chaos::GetTypeHash(const FContactEdgeID & V)
```

AST · строки 205–208

```
207 Возвращает ::GetTypeHash(V.EdgeID)
```

<a id="sym-1402795"></a>

## Chaos::FContactEdgeOrVertexID::FContactEdgeOrVertexID

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ContactTriangles.h, строка 249 · function

```
Chaos::FContactEdgeOrVertexID::FContactEdgeOrVertexID()
```

Границы Ctags · строки 249–252

```
251 Пустое тело функции.
```

<a id="sym-1402796"></a>

## Chaos::FContactEdgeOrVertexID::FContactEdgeOrVertexID

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ContactTriangles.h, строка 254 · function

```
Chaos::FContactEdgeOrVertexID::FContactEdgeOrVertexID(const FContactVertexID VertexIndex)
```

AST · строки 254–258

```
256 Записывает в EdgeID.VertexIDs[0] значение VertexIndex
257 Записывает в EdgeID.VertexIDs[1] значение INDEX_NONE
```

<a id="sym-1402797"></a>

## Chaos::FContactEdgeOrVertexID::FContactEdgeOrVertexID

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ContactTriangles.h, строка 260 · function

```
Chaos::FContactEdgeOrVertexID::FContactEdgeOrVertexID(const FContactVertexID VertexIndexA,const FContactVertexID VertexIndexB)
```

AST · строки 260–263

```
262 Записывает в EdgeID значение FContactEdgeID(VertexIndexA, VertexIndexB)
```

<a id="sym-1402798"></a>

## Chaos::FContactEdgeOrVertexID::IsValid

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ContactTriangles.h, строка 265 · function

```
bool Chaos::FContactEdgeOrVertexID::IsValid() const
```

AST · строки 265–268

```
267 Возвращает (EdgeID.VertexIDs[0] != INDEX_NONE)
```

<a id="sym-1402799"></a>

## Chaos::FContactEdgeOrVertexID::IsVertex

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ContactTriangles.h, строка 270 · function

```
bool Chaos::FContactEdgeOrVertexID::IsVertex() const
```

AST · строки 270–273

```
272 Возвращает (EdgeID.VertexIDs[0] != INDEX_NONE) && (EdgeID.VertexIDs[1] == INDEX_NONE)
```

<a id="sym-1402800"></a>

## Chaos::FContactEdgeOrVertexID::IsEdge

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ContactTriangles.h, строка 275 · function

```
bool Chaos::FContactEdgeOrVertexID::IsEdge() const
```

AST · строки 275–278

```
277 Возвращает (EdgeID.VertexIDs[0] != INDEX_NONE) && (EdgeID.VertexIDs[1] != INDEX_NONE)
```

<a id="sym-1402801"></a>

## Chaos::FContactEdgeOrVertexID::GetVertexID

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ContactTriangles.h, строка 280 · function

```
const FContactVertexID & Chaos::FContactEdgeOrVertexID::GetVertexID() const
```

Возвращает результат индексирования EdgeID.VertexIDs значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа EdgeID.VertexIDs.

Границы Ctags · строки 280–283

```
282 Возвращает EdgeID.VertexIDs[0]
```

<a id="sym-1402802"></a>

## Chaos::FContactEdgeOrVertexID::GetEdgeID

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ContactTriangles.h, строка 285 · function

```
const FContactEdgeID & Chaos::FContactEdgeOrVertexID::GetEdgeID() const
```

Границы Ctags · строки 285–288

```
287 Возвращает EdgeID
```

<a id="sym-1402803"></a>

## Chaos::operator ==

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ContactTriangles.h, строка 290 · function

```
bool Chaos::operator ==(const FContactEdgeOrVertexID & L,const FContactEdgeOrVertexID & R)
```

Результат определяет оператор == для левого операнда L.EdgeID и правого операнда R.EdgeID.

AST · строки 290–293

```
292 Возвращает L.EdgeID == R.EdgeID
```

<a id="sym-1402804"></a>

## Chaos::operator !=

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ContactTriangles.h, строка 295 · function

```
bool Chaos::operator !=(const FContactEdgeOrVertexID & L,const FContactEdgeOrVertexID & R)
```

Результат определяет оператор != для левого операнда L.EdgeID и правого операнда R.EdgeID.

AST · строки 295–298

```
297 Возвращает L.EdgeID != R.EdgeID
```

<a id="sym-1402805"></a>

## Chaos::operator <

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ContactTriangles.h, строка 300 · function

```
bool Chaos::operator <(const FContactEdgeOrVertexID & L,const FContactEdgeOrVertexID & R)
```

Результат определяет оператор < для левого операнда L.EdgeID и правого операнда R.EdgeID.

AST · строки 300–303

```
302 Возвращает L.EdgeID < R.EdgeID
```

<a id="sym-1402806"></a>

## Chaos::GetTypeHash

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ContactTriangles.h, строка 305 · function

```
uint32 Chaos::GetTypeHash(const FContactEdgeOrVertexID & V)
```

AST · строки 305–308

```
307 Возвращает (V.IsVertex()) ? V.GetVertexID() : GetTypeHash(V.GetEdgeID())
```

<a id="sym-1402807"></a>

## Chaos::FTriangleContactPointData::FTriangleContactPointData

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ContactTriangles.h, строка 323 · function

```
Chaos::FTriangleContactPointData::FTriangleContactPointData()
```

Границы Ctags · строки 323–329

```
328 Пустое тело функции.
```

<a id="sym-1402808"></a>

## Chaos::FTriangleContactPointData::SetVertexID

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ContactTriangles.h, строка 331 · function

```
void Chaos::FTriangleContactPointData::SetVertexID(const FContactVertexID InVertexID)
```

AST · строки 331–334

```
333 Записывает в EdgeOrVertexID значение FContactEdgeOrVertexID(InVertexID)
```

<a id="sym-1402809"></a>

## Chaos::FTriangleContactPointData::SetEdgeID

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ContactTriangles.h, строка 336 · function

```
void Chaos::FTriangleContactPointData::SetEdgeID(const FContactVertexID InVertexIDA,const FContactVertexID InVertexIDB)
```

AST · строки 336–339

```
338 Записывает в EdgeOrVertexID значение FContactEdgeOrVertexID(InVertexIDA, InVertexIDB)
```

<a id="sym-1402810"></a>

## Chaos::FTriangleContactPointData::SetEdgeOrVertexID

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ContactTriangles.h, строка 341 · function

```
void Chaos::FTriangleContactPointData::SetEdgeOrVertexID(const FContactEdgeOrVertexID InEdgeOrVertexID)
```

Выполняет присваивание EdgeOrVertexID из InEdgeOrVertexID. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 341–344

```
343 Записывает в EdgeOrVertexID значение InEdgeOrVertexID
```

<a id="sym-1402811"></a>

## Chaos::FTriangleContactPointData::SetTriangleIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ContactTriangles.h, строка 346 · function

```
void Chaos::FTriangleContactPointData::SetTriangleIndex(const int32 InTriangleIndex)
```

Выполняет присваивание ContactTriangleIndex из InTriangleIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 346–349

```
348 Записывает в ContactTriangleIndex значение InTriangleIndex
```

<a id="sym-1402812"></a>

## Chaos::FTriangleContactPointData::SetContactNormalDotTriangleNormal

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ContactTriangles.h, строка 351 · function

```
void Chaos::FTriangleContactPointData::SetContactNormalDotTriangleNormal(const FRealSingle InContactNormalDotTriangleNormal)
```

Выполняет присваивание ContactNormalDotTriangleNormal из InContactNormalDotTriangleNormal. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 351–354

```
353 Записывает в ContactNormalDotTriangleNormal значение InContactNormalDotTriangleNormal
```

<a id="sym-1402813"></a>

## Chaos::FTriangleContactPointData::SetEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ContactTriangles.h, строка 356 · function

```
void Chaos::FTriangleContactPointData::SetEnabled()
```

Выполняет присваивание bIsEnabled из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 356–359

```
358 Записывает в bIsEnabled значение true
```

<a id="sym-1402814"></a>

## Chaos::FTriangleContactPointData::SetDisabled

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ContactTriangles.h, строка 361 · function

```
void Chaos::FTriangleContactPointData::SetDisabled()
```

Выполняет присваивание bIsEnabled из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 361–364

```
363 Записывает в bIsEnabled значение false
```

<a id="sym-1402815"></a>

## Chaos::FTriangleContactPointData::IsEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ContactTriangles.h, строка 366 · function

```
bool Chaos::FTriangleContactPointData::IsEnabled() const
```

AST · строки 366–369

```
368 Возвращает bIsEnabled
```

<a id="sym-1402816"></a>

## Chaos::FTriangleContactPointData::GetTriangleIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ContactTriangles.h, строка 371 · function

```
int32 Chaos::FTriangleContactPointData::GetTriangleIndex() const
```

AST · строки 371–374

```
373 Возвращает ContactTriangleIndex
```

<a id="sym-1402817"></a>

## Chaos::FTriangleContactPointData::IsVertex

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ContactTriangles.h, строка 376 · function

```
bool Chaos::FTriangleContactPointData::IsVertex() const
```

Возвращает результат EdgeOrVertexID.IsVertex без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 376–379

```
378 Возвращает EdgeOrVertexID.IsVertex()
```

<a id="sym-1402818"></a>

## Chaos::FTriangleContactPointData::IsEdge

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ContactTriangles.h, строка 381 · function

```
bool Chaos::FTriangleContactPointData::IsEdge() const
```

Возвращает результат EdgeOrVertexID.IsEdge без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 381–384

```
383 Возвращает EdgeOrVertexID.IsEdge()
```

<a id="sym-1402819"></a>

## Chaos::FTriangleContactPointData::GetVertexID

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ContactTriangles.h, строка 386 · function

```
FContactVertexID Chaos::FTriangleContactPointData::GetVertexID() const
```

Возвращает результат EdgeOrVertexID.GetVertexID без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 386–389

```
388 Возвращает EdgeOrVertexID.GetVertexID()
```

<a id="sym-1402820"></a>

## Chaos::FTriangleContactPointData::GetEdgeID

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ContactTriangles.h, строка 391 · function

```
FContactEdgeID Chaos::FTriangleContactPointData::GetEdgeID() const
```

Возвращает результат EdgeOrVertexID.GetEdgeID без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 391–394

```
393 Возвращает EdgeOrVertexID.GetEdgeID()
```

<a id="sym-1402821"></a>

## Chaos::FTriangleContactPointData::GetContactNormalDotTriangleNormal

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ContactTriangles.h, строка 396 · function

```
FRealSingle Chaos::FTriangleContactPointData::GetContactNormalDotTriangleNormal() const
```

AST · строки 396–399

```
398 Возвращает ContactNormalDotTriangleNormal
```

<a id="sym-1402822"></a>

## Chaos::FContactTriangleCollector::FContactTriangleCollector

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ContactTriangles.h, строка 416 · function

```
Chaos::FContactTriangleCollector::FContactTriangleCollector(const bool bInOneSided,const FRigidTransform3 & InConvexTransform)
```

AST · строки 416–423

```
417 Инициализирует — : PhiTolerance(0.1) , DistanceTolerance(0.1) , NumDisabledTriangleContactPoints(0) , bOneSidedCollision(bInOneSided) , ConvexTransform(InConvexTransform)
422 Пустое тело функции.
```

<a id="sym-1402823"></a>

## Chaos::FContactTriangleCollector::FContactTriangleCollector

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ContactTriangles.h, строка 425 · function

```
Chaos::FContactTriangleCollector::FContactTriangleCollector(const bool bInOneSided,const FReal InPhiTolerance,const FReal InDistanceTolerance,const FRigidTransform3 & InConvexTransform)
```

AST · строки 425–436

```
430 Инициализирует — : PhiTolerance(InPhiTolerance) , DistanceTolerance(InDistanceTolerance) , NumDisabledTriangleContactPoints(0) , bOneSidedCollision(bInOneSided) , ConvexTransform(InConvexTransform)
435 Пустое тело функции.
```

<a id="sym-1402824"></a>

## Chaos::FContactTriangleCollector::GetContactPoints

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ContactTriangles.h, строка 438 · function

```
TArrayView<const FContactPoint> Chaos::FContactTriangleCollector::GetContactPoints() const
```

Возвращает результат MakeArrayView с аргументами TriangleContactPoints. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 438–441

```
440 Возвращает MakeArrayView(TriangleContactPoints)
```

<a id="sym-1402825"></a>

## Chaos::FContactTriangleCollector::AddTriangleContacts

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ContactTriangles.h, строка 444 · function

```
void Chaos::FContactTriangleCollector::AddTriangleContacts(const TArrayView<const FContactPoint> & InContactPoints,const FTriangle & Triangle,const int32 TriangleIndex,const int32 VertexIndex0,const int32 VertexIndex1,const int32 VertexIndex2,const FReal CullDistance)
```

AST · строки 444–470

```
446 Если (InContactPoints.Num() > 0)
448   Объявляет — const int32 ContactTriangleIndex = AddTriangle(Triangle, TriangleIndex, VertexIndex0, VertexIndex1, VertexIndex2);
450   Объявляет — const int32 NewNumContactPoints = TriangleContactPoints.Num() + InContactPoints.Num();
451   Вызывает TriangleContactPoints.Reserve(NewNumContactPoints)
452   Вызывает TriangleContactPointDatas.Reserve(NewNumContactPoints)
454   Перебор — for (const FContactPoint& ContactPoint : InContactPoints)
456     Если (ContactPoint.Phi < CullDistance)
458       Объявляет — const FReal ContactNormalDotTriangleNormal = FVec3::DotProduct(ContactPoint.ShapeContactNormal, ContactTriangles[ContactTriangleIndex].FaceNormal);
460       Объявляет — const int32 ContactIndex = TriangleContactPoints.Add(ContactPoint);
461       Вызывает TriangleContactPointDatas.AddDefaulted()
463       Записывает в TriangleContactPoints[ContactIndex].FaceIndex значение TriangleIndex
464       Вызывает TriangleContactPointDatas[ContactIndex].SetTriangleIndex(ContactTriangleIndex)
465       Вызывает TriangleContactPointDatas[ContactIndex].SetContactNormalDotTriangleNormal(FRealSingle(ContactNormalDotTriangleNormal))
466       Вызывает TriangleContactPointDatas[ContactIndex].SetEnabled()
```

<a id="sym-1402826"></a>

## Chaos::FContactTriangleCollector::ProcessContacts

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ContactTriangles.h, строка 473 · prototype

```
void Chaos::FContactTriangleCollector::ProcessContacts(const FRigidTransform3 & MeshToConvexTransform)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395219)

Комментарий исходника

```
To be called when all contacts have been added. Reduces the set of contacts to a minimum and transforms data into shape space
```

<a id="sym-1402827"></a>

## Chaos::FContactTriangleCollector::SetNumContacts

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ContactTriangles.h, строка 476 · prototype

```
void Chaos::FContactTriangleCollector::SetNumContacts(const int32 Num)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395212)

<a id="sym-1402828"></a>

## Chaos::FContactTriangleCollector::DisableContact

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ContactTriangles.h, строка 477 · prototype

```
void Chaos::FContactTriangleCollector::DisableContact(const int32 ContactIndex)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395213)

<a id="sym-1402829"></a>

## Chaos::FContactTriangleCollector::RemoveDisabledContacts

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ContactTriangles.h, строка 478 · prototype

```
void Chaos::FContactTriangleCollector::RemoveDisabledContacts()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395214)

<a id="sym-1402830"></a>

## Chaos::FContactTriangleCollector::BuildContactFeatureSets

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ContactTriangles.h, строка 480 · prototype

```
void Chaos::FContactTriangleCollector::BuildContactFeatureSets()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395218)

<a id="sym-1402831"></a>

## Chaos::FContactTriangleCollector::SortContactPointsForPruning

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ContactTriangles.h, строка 481 · prototype

```
void Chaos::FContactTriangleCollector::SortContactPointsForPruning()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395220)

<a id="sym-1402832"></a>

## Chaos::FContactTriangleCollector::SortContactPointsForSolving

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ContactTriangles.h, строка 482 · prototype

```
void Chaos::FContactTriangleCollector::SortContactPointsForSolving()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395222)

<a id="sym-1402833"></a>

## Chaos::FContactTriangleCollector::PruneEdgeAndVertexContactPoints

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ContactTriangles.h, строка 483 · prototype

```
void Chaos::FContactTriangleCollector::PruneEdgeAndVertexContactPoints(const bool bPruneEdges,const bool bPruneVertices)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395225)

<a id="sym-1402834"></a>

## Chaos::FContactTriangleCollector::FixInvalidNormalContactPoints

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ContactTriangles.h, строка 484 · prototype

```
void Chaos::FContactTriangleCollector::FixInvalidNormalContactPoints()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395226)

<a id="sym-1402835"></a>

## Chaos::FContactTriangleCollector::PruneInfacingContactPoints

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ContactTriangles.h, строка 485 · prototype

```
void Chaos::FContactTriangleCollector::PruneInfacingContactPoints()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395227)

<a id="sym-1402836"></a>

## Chaos::FContactTriangleCollector::PruneUnnecessaryContactPoints

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ContactTriangles.h, строка 486 · prototype

```
void Chaos::FContactTriangleCollector::PruneUnnecessaryContactPoints()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395228)

<a id="sym-1402837"></a>

## Chaos::FContactTriangleCollector::ReduceManifoldContactPointsTriangeMesh

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ContactTriangles.h, строка 487 · prototype

```
void Chaos::FContactTriangleCollector::ReduceManifoldContactPointsTriangeMesh()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395229)

<a id="sym-1402838"></a>

## Chaos::FContactTriangleCollector::FinalizeContacts

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ContactTriangles.h, строка 488 · prototype

```
void Chaos::FContactTriangleCollector::FinalizeContacts(const FRigidTransform3 & MeshToConvexTransform)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395230)

<a id="sym-1402839"></a>

## Chaos::FContactTriangleCollector::AddTriangle

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ContactTriangles.h, строка 490 · prototype

```
int32 Chaos::FContactTriangleCollector::AddTriangle(const FTriangle & Triangle,const int32 TriangleIndex,const int32 VertexIndex0,const int32 VertexIndex1,const int32 VertexIndex2)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395215)

<a id="sym-1402840"></a>

## Chaos::FContactTriangleCollector::GetOtherTriangleIndexSharingEdge

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ContactTriangles.h, строка 491 · prototype

```
int32 Chaos::FContactTriangleCollector::GetOtherTriangleIndexSharingEdge(const int32 KnownTriangleIndex,const int32 EdgeVertexIndexA,const int32 EdgeVertexIndexB) const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395216)

<a id="sym-1402841"></a>

## Chaos::FContactTriangleCollector::GetNextTriangleIndexSharingVertex

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ContactTriangles.h, строка 492 · prototype

```
int32 Chaos::FContactTriangleCollector::GetNextTriangleIndexSharingVertex(const int32 LastContactTriangleIndex,const int32 VertexIndex) const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395217)

<a id="sym-1402842"></a>

## Chaos::FContactTriangleCollector::DebugDrawContactPoints

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ContactTriangles.h, строка 494 · prototype

```
void Chaos::FContactTriangleCollector::DebugDrawContactPoints(const FColor & Color,const FReal LineThickness)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395231)

<a id="sym-1402843"></a>

## Chaos::Private::TConvexContactPoint::TConvexContactPoint

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ConvexContactPoint.h, строка 17 · function

```
Chaos::Private::TConvexContactPoint::TConvexContactPoint()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 17–20

```
19 Вызывает Reset()
```

<a id="sym-1402844"></a>

## Chaos::Private::TConvexContactPoint::Reset

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ConvexContactPoint.h, строка 22 · function

```
void Chaos::Private::TConvexContactPoint::Reset()
```

AST · строки 22–25

```
24 Записывает в Phi значение InvalidPhi<FRealType>()
```

<a id="sym-1402845"></a>

## Chaos::Private::TConvexContactPoint::IsSet

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ConvexContactPoint.h, строка 27 · function

```
bool Chaos::Private::TConvexContactPoint::IsSet() const
```

AST · строки 27–30

```
29 Возвращает Phi != InvalidPhi<FRealType>()
```

<a id="sym-1402846"></a>

## Chaos::Private::TConvexContactPoint::GetContactPointType

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ConvexContactPoint.h, строка 33 · function

```
EContactPointType Chaos::Private::TConvexContactPoint::GetContactPointType() const
```

AST · строки 33–60

```
35 Если (!IsSet())
37   Возвращает EContactPointType::Unknown
41 Если ((Features[0].FeatureType == EConvexFeatureType::Unknown) || (Features[1].FeatureType == EConvexFeatureType::Unknown))
43   Возвращает EContactPointType::Unknown
47 Если (Features[1].FeatureType == EConvexFeatureType::Plane)
49   Возвращает EContactPointType::VertexPlane
53 Если (Features[0].FeatureType == EConvexFeatureType::Plane)
55   Возвращает EContactPointType::PlaneVertex
59 Возвращает EContactPointType::EdgeEdge
```

<a id="sym-1402847"></a>

## Chaos::Private::ProjectOntoAxis

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ConvexContactPointUtilities.h, строка 15 · function

```
void Chaos::Private::ProjectOntoAxis(const ConvexType & Convex,const FVec3 & AxisN,const FVec3 & AxisX,FReal & PMin,FReal & PMax,int32 & MinVertexIndex,int32 & MaxVertexIndex,TArrayView<FReal> * VertexDs)
```

AST · строки 15–38

```
17 Записывает в PMin значение std::numeric_limits<FReal>::max()
18 Записывает в PMax значение std::numeric_limits<FReal>::lowest()
19 Цикл — for (int32 VertexIndex = 0; VertexIndex < Convex.NumVertices(); ++VertexIndex)
21   Объявляет — const FVec3 V = Convex.GetVertex(VertexIndex);
22   Объявляет — const FReal D = FVec3::DotProduct(V - AxisX, AxisN);
23   Если (D < PMin)
25     Записывает в PMin значение D
26     Записывает в MinVertexIndex значение VertexIndex
28   Если (D > PMax)
30     Записывает в PMax значение D
31     Записывает в MaxVertexIndex значение VertexIndex
33   Если (VertexDs != nullptr)
35     Записывает в (*VertexDs)[VertexIndex] значение D
```

<a id="sym-1402848"></a>

## Chaos::Private::ProjectOntoAxis

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ConvexContactPointUtilities.h, строка 41 · function

```
void Chaos::Private::ProjectOntoAxis(const FTriangle & Triangle,const FVec3 & AxisN,const FVec3 & AxisX,FReal & PMin,FReal & PMax,int32 & MinVertexIndex,int32 & MaxVertexIndex)
```

AST · строки 41–56

```
43 Объявляет — const FVec3& V0 = Triangle.GetVertex(0);
44 Объявляет — const FVec3& V1 = Triangle.GetVertex(1);
45 Объявляет — const FVec3& V2 = Triangle.GetVertex(2);
46 Объявляет — const FReal Ds[3] = { FVec3::DotProduct(V0 - AxisX, AxisN), FVec3::DotProduct(V1 - AxisX, AxisN), FVec3::DotProduct(V2 - AxisX, AxisN) };
52 Записывает в MinVertexIndex значение FMath::Min3Index(Ds[0], Ds[1], Ds[2])
53 Записывает в MaxVertexIndex значение FMath::Max3Index(Ds[0], Ds[1], Ds[2])
54 Записывает в PMin значение Ds[MinVertexIndex]
55 Записывает в PMax значение Ds[MaxVertexIndex]
```

<a id="sym-1402849"></a>

## Chaos::Private::ProjectOntoAxis

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ConvexContactPointUtilities.h, строка 59 · function

```
void Chaos::Private::ProjectOntoAxis(const FCapsule & Capsule,const FVec3 & AxisN,const FVec3 & AxisX,FReal & PMin,FReal & PMax,int32 & MinVertexIndex,int32 & MaxVertexIndex)
```

AST · строки 59–79

```
61 Объявляет — const FVec3 V0 = Capsule.GetX1f();
62 Объявляет — const FVec3 V1 = Capsule.GetX2f();
63 Объявляет — const FReal D0 = FVec3::DotProduct(V0 - AxisX, AxisN);
64 Объявляет — const FReal D1 = FVec3::DotProduct(V1 - AxisX, AxisN);
65 Если (D0 < D1)
67   Записывает в MinVertexIndex значение 0
68   Записывает в MaxVertexIndex значение 1
69   Записывает в PMin значение D0
70   Записывает в PMax значение D1
72 Иначе
74   Записывает в MinVertexIndex значение 1
75   Записывает в MaxVertexIndex значение 0
76   Записывает в PMin значение D1
77   Записывает в PMax значение D0
```

<a id="sym-1402850"></a>

## Chaos::Private::GetConvexFeature

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ConvexContactPointUtilities.h, строка 83 · function

```
bool Chaos::Private::GetConvexFeature(const ConvexType & Convex,const FVec3 & Position,const FVec3 & Normal,Private::FConvexFeature & OutFeature)
```

AST · строки 83–171

```
85 Объявляет — const FReal NormalTolerance = FReal(1.e-6);
86 Объявляет — const FReal PositionTolerance = FReal(1.e-4);
87 Объявляет — const FReal ToleranceSizeMultiplier = Convex.BoundingBox().Extents().GetAbsMax();
88 Объявляет — const FReal EdgeNormalTolerance = ToleranceSizeMultiplier * FReal(1.e-3);
90 Объявляет — int32 BestPlaneIndex = INDEX_NONE;
91 Объявляет — FReal BestPlaneDotNormal = FReal(-1);
94 Объявляет — int SupportVertexIndex = INDEX_NONE;
95 Вызывает Convex.SupportCore(Normal, 0, nullptr, SupportVertexIndex)
97 Если (SupportVertexIndex != INDEX_NONE)
100   Объявляет — int32 VertexPlanes[16];
101   Объявляет — int32 NumVertexPlanes = Convex.FindVertexPlanes(SupportVertexIndex, VertexPlanes, UE_ARRAY_COUNT(VertexPlanes));
102   Цикл — for (int32 VertexPlaneIndex = 0; VertexPlaneIndex < NumVertexPlanes; ++VertexPlaneIndex)
104     Объявляет — const int32 PlaneIndex = VertexPlanes[VertexPlaneIndex];
105     Объявляет — FVec3 PlaneN, PlaneX;
106     Вызывает Convex.GetPlaneNX(PlaneIndex, PlaneN, PlaneX)
107     Объявляет — const FReal PlaneDotNormal = FVec3::DotProduct(PlaneN, Normal);
108     Если (FMath::IsNearlyEqual(PlaneDotNormal, FReal(1), NormalTolerance))
110       Записывает в OutFeature.FeatureType значение Private::EConvexFeatureType::Plane
111       Записывает в OutFeature.PlaneIndex значение PlaneIndex
112       Записывает в OutFeature.PlaneFeatureIndex значение 0
113       Возвращает true
116     Если (PlaneDotNormal > BestPlaneDotNormal)
118       Записывает в BestPlaneIndex значение PlaneIndex
119       Записывает в BestPlaneDotNormal значение PlaneDotNormal
125   Если (BestPlaneIndex != INDEX_NONE)
127     Объявляет — int32 BestPlaneVertexIndex = INDEX_NONE;
129     Объявляет — const int32 NumPlaneVertices = Convex.NumPlaneVertices(BestPlaneIndex);
130     Цикл — for (int32 PlaneVertexIndex = 0; PlaneVertexIndex < NumPlaneVertices; ++PlaneVertexIndex)
132       Объявляет — const int32 VertexIndex0 = Convex.GetPlaneVertex(BestPlaneIndex, PlaneVertexIndex);
133       Объявляет — const int32 VertexIndex1 = (PlaneVertexIndex == NumPlaneVertices - 1) ? Convex.GetPlaneVertex(BestPlaneIndex, 0) : Convex.GetPlaneVertex(BestPlaneIndex, PlaneVertexIndex + 1);
135       Если (VertexIndex0 == SupportVertexIndex)
137         Записывает в BestPlaneVertexIndex значение PlaneVertexIndex
140       Если ((VertexIndex0 == SupportVertexIndex) || (VertexIndex1 == SupportVertexIndex))
142         Объявляет — const FVec3 Vertex0 = Convex.GetVertex(VertexIndex0);
143         Объявляет — const FVec3 Vertex1 = Convex.GetVertex(VertexIndex1);
144         Объявляет — const FVec3 EdgeDelta = Vertex1 - Vertex0;
145         Объявляет — const FReal EdgeDotNormal = FVec3::DotProduct(EdgeDelta, Normal);
146         Если (FMath::Abs(EdgeDotNormal) < EdgeNormalTolerance)
150           Записывает в OutFeature.FeatureType значение Private::EConvexFeatureType::Edge
151           Записывает в OutFeature.PlaneIndex значение BestPlaneIndex
152           Записывает в OutFeature.PlaneFeatureIndex значение PlaneVertexIndex
153           Возвращает true
160     Если (BestPlaneVertexIndex != INDEX_NONE)
162       Записывает в OutFeature.FeatureType значение Private::EConvexFeatureType::Vertex
163       Записывает в OutFeature.PlaneIndex значение BestPlaneIndex
164       Записывает в OutFeature.PlaneFeatureIndex значение BestPlaneVertexIndex
166     Возвращает true
170 Возвращает false
```

<a id="sym-1402851"></a>

## Chaos::Private::GetTriangleFeature

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ConvexContactPointUtilities.h, строка 174 · function

```
bool Chaos::Private::GetTriangleFeature(const FTriangle & Triangle,const FVec3 & TriangleNormal,const FVec3 & Position,const FVec3 & Normal,Private::FConvexFeature & OutFeature)
```

AST · строки 174–218

```
180 Объявляет — const FReal NormalEpsilon = FReal(0.02);
181 Объявляет — const FReal NormalDot = FVec3::DotProduct(Normal, TriangleNormal);
182 Если (FMath::IsNearlyEqual(NormalDot, FReal(1), NormalEpsilon))
184   Записывает в OutFeature.FeatureType значение Private::EConvexFeatureType::Plane
185   Записывает в OutFeature.PlaneIndex значение 0
186   Записывает в OutFeature.PlaneFeatureIndex значение 0
187   Возвращает true
190 Объявляет — const FReal BarycentricTolerance = FReal(1.e-6);
191 Объявляет — int32 VertexIndex0, VertexIndex1;
192 Если (GetTriangleEdgeVerticesAtPosition(Position, &Triangle.GetVertex(0), VertexIndex0, VertexIndex1, BarycentricTolerance))
194   Если ((VertexIndex0 != INDEX_NONE) && (VertexIndex1 != INDEX_NONE))
196     Записывает в OutFeature.FeatureType значение Private::EConvexFeatureType::Edge
197     Записывает в OutFeature.PlaneIndex значение 0
198     Записывает в OutFeature.PlaneFeatureIndex значение VertexIndex0
199     Возвращает true
201   Иначе
201     Если (VertexIndex0 != INDEX_NONE)
203       Записывает в OutFeature.FeatureType значение Private::EConvexFeatureType::Vertex
204       Записывает в OutFeature.PlaneIndex значение 0
205       Записывает в OutFeature.PlaneFeatureIndex значение VertexIndex0
206       Возвращает true
208     Иначе
208       Если (VertexIndex1 != INDEX_NONE)
210         Записывает в OutFeature.FeatureType значение Private::EConvexFeatureType::Vertex
211         Записывает в OutFeature.PlaneIndex значение 0
212         Записывает в OutFeature.PlaneFeatureIndex значение VertexIndex1
213         Возвращает true
217 Возвращает false
```

<a id="sym-1402852"></a>

## Chaos::Private::IsOnMinkowskiSumConvexConvex

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ConvexContactPointUtilities.h, строка 224 · function

```
bool Chaos::Private::IsOnMinkowskiSumConvexConvex(const TVec3<RealType> & A,const TVec3<RealType> & B,const TVec3<RealType> & C,const TVec3<RealType> & D,const RealType Tolerance=1.e-2f)
```

AST · строки 224–234

```
226 Объявляет — const TVec3<RealType> BA = TVec3<RealType>::CrossProduct(B, A);
227 Объявляет — const TVec3<RealType> DC = TVec3<RealType>::CrossProduct(D, C);
228 Объявляет — const RealType CBA = TVec3<RealType>::DotProduct(C, BA);
229 Объявляет — const RealType DBA = TVec3<RealType>::DotProduct(D, BA);
230 Объявляет — const RealType ADC = TVec3<RealType>::DotProduct(A, DC);
231 Объявляет — const RealType BDC = TVec3<RealType>::DotProduct(B, DC);
233 Возвращает ((CBA * DBA) < -Tolerance) && ((ADC * BDC) < -Tolerance) && ((CBA * BDC) > Tolerance)
```

<a id="sym-1402853"></a>

## Chaos::Private::IsOnMinkowskiSumConvexTriangle

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ConvexContactPointUtilities.h, строка 249 · function

```
bool Chaos::Private::IsOnMinkowskiSumConvexTriangle(const FVec3 & A,const FVec3 & B,const FVec3 & BA,const FVec3 & C,const FVec3 & DC)
```

AST · строки 249–257

```
251 Объявляет — const FReal CBA = FVec3::DotProduct(C, BA);
252 Объявляет — const FReal ADC = FVec3::DotProduct(A, DC);
253 Объявляет — const FReal BDC = FVec3::DotProduct(B, DC);
255 Объявляет — const FReal Tolerance = 1.e-2f;
256 Возвращает ((ADC * BDC) < -Tolerance) && ((CBA * BDC) > Tolerance)
```

<a id="sym-1402854"></a>

## Chaos::ProjectOntoAxis

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ConvexContactPointUtilities.h, строка 265 · function

```
void Chaos::ProjectOntoAxis(const ConvexType & Convex,const FVec3 & AxisN,const FVec3 & AxisX,FReal & PMin,FReal & PMax,int32 & MinVertexIndex,int32 & MaxVertexIndex,TArrayView<FReal> * VertexDs)
```

Возвращает результат Private::ProjectOntoAxis с аргументами Convex, AxisN, AxisX, PMin, PMax, MinVertexIndex, MaxVertexIndex, VertexDs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 265–268

```
267 Возвращает Private::ProjectOntoAxis(Convex, AxisN, AxisX, PMin, PMax, MinVertexIndex, MaxVertexIndex, VertexDs)
```

<a id="sym-1402855"></a>

## Chaos::ProjectOntoAxis

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ConvexContactPointUtilities.h, строка 271 · function

```
void Chaos::ProjectOntoAxis(const FTriangle & Triangle,const FVec3 & AxisN,const FVec3 & AxisX,FReal & PMin,FReal & PMax,int32 & MinVertexIndex,int32 & MaxVertexIndex)
```

Возвращает результат Private::ProjectOntoAxis с аргументами Triangle, AxisN, AxisX, PMin, PMax, MinVertexIndex, MaxVertexIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 271–274

```
273 Возвращает Private::ProjectOntoAxis(Triangle, AxisN, AxisX, PMin, PMax, MinVertexIndex, MaxVertexIndex)
```

<a id="sym-1402856"></a>

## Chaos::ProjectOntoAxis

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ConvexContactPointUtilities.h, строка 277 · function

```
void Chaos::ProjectOntoAxis(const FCapsule & Capsule,const FVec3 & AxisN,const FVec3 & AxisX,FReal & PMin,FReal & PMax,int32 & MinVertexIndex,int32 & MaxVertexIndex)
```

Возвращает результат Private::ProjectOntoAxis с аргументами Capsule, AxisN, AxisX, PMin, PMax, MinVertexIndex, MaxVertexIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 277–280

```
279 Возвращает Private::ProjectOntoAxis(Capsule, AxisN, AxisX, PMin, PMax, MinVertexIndex, MaxVertexIndex)
```

<a id="sym-1402857"></a>

## Chaos::Private::FindClosestFeatures

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ConvexTriangleContactPoint.h, строка 14 · prototype

```
bool Chaos::Private::FindClosestFeatures(const ConvexType & Convex,const FTriangle & Triangle,const FVec3 & TriangleNormal,const FVec3 & ConvexRelativeMovement,const FReal CullDistance,FConvexContactPoint & OutContact)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395239)

<a id="sym-1402858"></a>

## Chaos::Private::FindClosestFeatures

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ConvexTriangleContactPoint.h, строка 16 · prototype

```
bool Chaos::Private::FindClosestFeatures(const FImplicitSphere3 & Convex,const FTriangle & Triangle,const FVec3 & TriangleNormal,const FVec3 & ConvexRelativeMovement,const FReal CullDistance,FConvexContactPoint & OutContactPoint)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395240)

<a id="sym-1402859"></a>

## Chaos::Private::ConvexTriangleManifoldFromContact

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ConvexTriangleContactPoint.h, строка 19 · prototype

```
void Chaos::Private::ConvexTriangleManifoldFromContact(const ConvexType & Convex,const FTriangle & Triangle,const FVec3 & TriangleNormal,const FConvexContactPoint & Contact,const FReal CullDistance,FContactPointManifold & OutManifold)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395236)

<a id="sym-1402860"></a>

## Chaos::ConstructConvexTriangleOneShotManifold2

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/ConvexTriangleContactPoint.h, строка 23 · prototype

```
void Chaos::ConstructConvexTriangleOneShotManifold2(const ConvexType & Convex,const FTriangle & Triangle,const FReal CullDistance,FContactPointManifold & OutContactPoints)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395234)

<a id="sym-1402861"></a>

## Chaos::Private::FMeshContactGeneratorSettings::FMeshContactGeneratorSettings

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/MeshContactGenerator.h, строка 17 · prototype

```
Chaos::Private::FMeshContactGeneratorSettings::FMeshContactGeneratorSettings()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395248)

<a id="sym-1402862"></a>

## Chaos::Private::FMeshContactGeneratorTriangle::FMeshContactGeneratorTriangle

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/MeshContactGenerator.h, строка 63 · function

```
Chaos::Private::FMeshContactGeneratorTriangle::FMeshContactGeneratorTriangle(const FTriangle & InTriangle,const int32 InTriangleIndex,const int32 InVertexIndex0,const int32 InVertexIndex1,const int32 InVertexIndex2)
```

AST · строки 63–72

```
64 Инициализирует — : Triangle(InTriangle) , Normal(InvalidNormalMarker) , TriangleIndex(InTriangleIndex) , VertexIndices{ InVertexIndex0, InVertexIndex1, InVertexIndex2 } , NumFaceEdgeCollisions(0) , VisitIndex(INDEX_NONE) , bEnabled(true)
71 Пустое тело функции.
```

<a id="sym-1402863"></a>

## Chaos::Private::FMeshContactGeneratorTriangle::HasVertexID

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/MeshContactGenerator.h, строка 75 · function

```
bool Chaos::Private::FMeshContactGeneratorTriangle::HasVertexID(const int32 VertexIndex) const
```

AST · строки 75–78

```
77 Возвращает (VertexIndices[0] == VertexIndex) || (VertexIndices[1] == VertexIndex) || (VertexIndices[2] == VertexIndex)
```

<a id="sym-1402864"></a>

## Chaos::Private::FMeshContactGeneratorTriangle::GetVertexWithID

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/MeshContactGenerator.h, строка 81 · function

```
bool Chaos::Private::FMeshContactGeneratorTriangle::GetVertexWithID(const int32 VertexID,FVec3 & OutVertex) const
```

AST · строки 81–99

```
83 Если (VertexID == VertexIndices[0])
85   Записывает в OutVertex значение Triangle.GetVertex(0)
86   Возвращает true
88 Иначе
88   Если (VertexID == VertexIndices[1])
90     Записывает в OutVertex значение Triangle.GetVertex(1)
91     Возвращает true
93   Иначе
93     Если (VertexID == VertexIndices[2])
95       Записывает в OutVertex значение Triangle.GetVertex(2)
96       Возвращает true
98 Возвращает false
```

<a id="sym-1402865"></a>

## Chaos::Private::FMeshContactGeneratorTriangle::GetOtherVertexIDs

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/MeshContactGenerator.h, строка 101 · function

```
bool Chaos::Private::FMeshContactGeneratorTriangle::GetOtherVertexIDs(const int32 VertexID,int32 & OutVertexID0,int32 & OutVertexID1) const
```

AST · строки 101–122

```
103 Если (VertexID == VertexIndices[0])
105   Записывает в OutVertexID0 значение VertexIndices[1]
106   Записывает в OutVertexID1 значение VertexIndices[2]
107   Возвращает true
109 Иначе
109   Если (VertexID == VertexIndices[1])
111     Записывает в OutVertexID0 значение VertexIndices[2]
112     Записывает в OutVertexID1 значение VertexIndices[0]
113     Возвращает true
115   Иначе
115     Если (VertexID == VertexIndices[2])
117       Записывает в OutVertexID0 значение VertexIndices[0]
118       Записывает в OutVertexID1 значение VertexIndices[1]
119       Возвращает true
121 Возвращает false
```

<a id="sym-1402866"></a>

## Chaos::Private::FMeshContactGeneratorTriangle::GetOtherVerticesFromID

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/MeshContactGenerator.h, строка 125 · function

```
bool Chaos::Private::FMeshContactGeneratorTriangle::GetOtherVerticesFromID(const int32 VertexID,FVec3 & OutVertex0,FVec3 & OutVertex1) const
```

AST · строки 125–146

```
127 Если (VertexID == VertexIndices[0])
129   Записывает в OutVertex0 значение Triangle.GetVertex(1)
130   Записывает в OutVertex1 значение Triangle.GetVertex(2)
131   Возвращает true
133 Иначе
133   Если (VertexID == VertexIndices[1])
135     Записывает в OutVertex0 значение Triangle.GetVertex(2)
136     Записывает в OutVertex1 значение Triangle.GetVertex(0)
137     Возвращает true
139   Иначе
139     Если (VertexID == VertexIndices[2])
141       Записывает в OutVertex0 значение Triangle.GetVertex(0)
142       Записывает в OutVertex1 значение Triangle.GetVertex(1)
143       Возвращает true
145 Возвращает false
```

<a id="sym-1402867"></a>

## Chaos::Private::FMeshContactGeneratorTriangle::GetLocalVertexIndexAt

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/MeshContactGenerator.h, строка 148 · function

```
int32 Chaos::Private::FMeshContactGeneratorTriangle::GetLocalVertexIndexAt(const FVec3 & InPos,const FReal InTolerance) const
```

AST · строки 148–158

```
150 Цикл — for (int32 LocalVertexIndex = 0; LocalVertexIndex < 3; ++LocalVertexIndex)
152   Если (FVec3::IsNearlyEqual(GetVertex(LocalVertexIndex), InPos, InTolerance))
154     Возвращает LocalVertexIndex
157 Возвращает INDEX_NONE
```

<a id="sym-1402868"></a>

## Chaos::Private::FMeshContactGeneratorTriangle::GetVertexIDAt

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/MeshContactGenerator.h, строка 160 · function

```
int32 Chaos::Private::FMeshContactGeneratorTriangle::GetVertexIDAt(const FVec3 & InPos,const FReal InTolerance) const
```

AST · строки 160–168

```
162 Объявляет — const int32 LocalVertexIndex = GetLocalVertexIndexAt(InPos, InTolerance);
163 Если (LocalVertexIndex != INDEX_NONE)
165   Возвращает VertexIndices[LocalVertexIndex]
167 Возвращает INDEX_NONE
```

<a id="sym-1402869"></a>

## Chaos::Private::FMeshContactGeneratorTriangle::GetTriangle

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/MeshContactGenerator.h, строка 170 · function

```
const FTriangle & Chaos::Private::FMeshContactGeneratorTriangle::GetTriangle() const
```

Границы Ctags · строки 170–173

```
172 Возвращает Triangle
```

<a id="sym-1402870"></a>

## Chaos::Private::FMeshContactGeneratorTriangle::GetVertex

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/MeshContactGenerator.h, строка 176 · function

```
const FVec3 & Chaos::Private::FMeshContactGeneratorTriangle::GetVertex(const int32 LocalVertexIndex) const
```

Возвращает результат Triangle.GetVertex с аргументами LocalVertexIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 176–179

```
178 Возвращает Triangle.GetVertex(LocalVertexIndex)
```

<a id="sym-1402871"></a>

## Chaos::Private::FMeshContactGeneratorTriangle::GetTriangleIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/MeshContactGenerator.h, строка 181 · function

```
int32 Chaos::Private::FMeshContactGeneratorTriangle::GetTriangleIndex() const
```

AST · строки 181–184

```
183 Возвращает TriangleIndex
```

<a id="sym-1402872"></a>

## Chaos::Private::FMeshContactGeneratorTriangle::GetVertexIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/MeshContactGenerator.h, строка 186 · function

```
int32 Chaos::Private::FMeshContactGeneratorTriangle::GetVertexIndex(const int32 LocalIndex) const
```

Возвращает результат индексирования VertexIndices значением LocalIndex. Проверка допустимости индекса внутри оператора [] зависит от типа VertexIndices.

AST · строки 186–189

```
188 Возвращает VertexIndices[LocalIndex]
```

<a id="sym-1402873"></a>

## Chaos::Private::FMeshContactGeneratorTriangle::GetNormal

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/MeshContactGenerator.h, строка 191 · function

```
const FVec3 & Chaos::Private::FMeshContactGeneratorTriangle::GetNormal() const
```

Границы Ctags · строки 191–198

```
193 Если (Normal.X == InvalidNormalMarker)
195   Записывает в Normal значение Triangle.GetNormal()
197 Возвращает Normal
```

<a id="sym-1402874"></a>

## Chaos::Private::FMeshContactGeneratorTriangle::GetCentroid

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/MeshContactGenerator.h, строка 200 · function

```
FVec3 Chaos::Private::FMeshContactGeneratorTriangle::GetCentroid() const
```

Возвращает результат Triangle.GetCentroid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 200–203

```
202 Возвращает Triangle.GetCentroid()
```

<a id="sym-1402875"></a>

## Chaos::Private::FMeshContactGeneratorTriangle::SetVisitIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/MeshContactGenerator.h, строка 205 · function

```
void Chaos::Private::FMeshContactGeneratorTriangle::SetVisitIndex(const int8 InVisitIndex)
```

Выполняет присваивание VisitIndex из InVisitIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 205–208

```
207 Записывает в VisitIndex значение InVisitIndex
```

<a id="sym-1402876"></a>

## Chaos::Private::FMeshContactGeneratorTriangle::GetVisitIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/MeshContactGenerator.h, строка 210 · function

```
int8 Chaos::Private::FMeshContactGeneratorTriangle::GetVisitIndex() const
```

AST · строки 210–213

```
212 Возвращает VisitIndex
```

<a id="sym-1402877"></a>

## Chaos::Private::FMeshContactGeneratorTriangle::SetEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/MeshContactGenerator.h, строка 215 · function

```
void Chaos::Private::FMeshContactGeneratorTriangle::SetEnabled(const bool bInEnabled)
```

Выполняет присваивание bEnabled из bInEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 215–218

```
217 Записывает в bEnabled значение bInEnabled
```

<a id="sym-1402878"></a>

## Chaos::Private::FMeshContactGeneratorTriangle::GetIsEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/MeshContactGenerator.h, строка 220 · function

```
bool Chaos::Private::FMeshContactGeneratorTriangle::GetIsEnabled() const
```

AST · строки 220–223

```
222 Возвращает bEnabled
```

<a id="sym-1402879"></a>

## Chaos::Private::FMeshContactGeneratorTriangle::AddFaceEdgeCollision

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/MeshContactGenerator.h, строка 225 · function

```
void Chaos::Private::FMeshContactGeneratorTriangle::AddFaceEdgeCollision()
```

AST · строки 225–228

```
227 Операция — ++NumFaceEdgeCollisions
```

<a id="sym-1402880"></a>

## Chaos::Private::FMeshContactGeneratorTriangle::GetNumFaceEdgeCollisions

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/MeshContactGenerator.h, строка 230 · function

```
int32 Chaos::Private::FMeshContactGeneratorTriangle::GetNumFaceEdgeCollisions() const
```

AST · строки 230–233

```
232 Возвращает NumFaceEdgeCollisions
```

<a id="sym-1402881"></a>

## Chaos::Private::FMeshContactGenerator::FMeshContactGenerator

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/MeshContactGenerator.h, строка 251 · prototype

```
Chaos::Private::FMeshContactGenerator::FMeshContactGenerator(const FMeshContactGeneratorSettings & InSettings)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395249)

<a id="sym-1402882"></a>

## Chaos::Private::FMeshContactGenerator::SetFixNormalsEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/MeshContactGenerator.h, строка 254 · function

```
void Chaos::Private::FMeshContactGenerator::SetFixNormalsEnabled(const bool bInFixNormals)
```

Выполняет присваивание Settings.bFixNormals из bInFixNormals. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 254–257

```
256 Записывает в Settings.bFixNormals значение bInFixNormals
```

<a id="sym-1402883"></a>

## Chaos::Private::FMeshContactGenerator::BeginCollect

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/MeshContactGenerator.h, строка 260 · function

```
void Chaos::Private::FMeshContactGenerator::BeginCollect(const int32 InNumTriangles)
```

AST · строки 260–264

```
262 Объявляет — const int32 ExpectedNumContacts = FMath::Min(InNumTriangles * 4, Settings.MaxContactsBufferSize);
263 Вызывает Reset(InNumTriangles, ExpectedNumContacts)
```

<a id="sym-1402884"></a>

## Chaos::Private::FMeshContactGenerator::AddTriangle

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/MeshContactGenerator.h, строка 267 · function

```
void Chaos::Private::FMeshContactGenerator::AddTriangle(const FTriangle & MeshTriangle,const int32 MeshTriangleIndex,const int32 VertexIndex0,const int32 VertexIndex1,const int32 VertexIndex2)
```

Передаёт управление Triangles.Emplace с аргументами MeshTriangle, MeshTriangleIndex, VertexIndex0, VertexIndex1, VertexIndex2. Сам вызов записан как отдельная инструкция.

AST · строки 267–270

```
269 Вызывает Triangles.Emplace(MeshTriangle, MeshTriangleIndex, VertexIndex0, VertexIndex1, VertexIndex2)
```

<a id="sym-1402885"></a>

## Chaos::Private::FMeshContactGenerator::EndCollect

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/MeshContactGenerator.h, строка 273 · function

```
void Chaos::Private::FMeshContactGenerator::EndCollect()
```

AST · строки 273–282

```
275 Цикл — for (int32 LocalTriangleIndex = 0; LocalTriangleIndex < GetNumTriangles(); ++LocalTriangleIndex)
277   Объявляет — const FTriangleExt& Triangle = Triangles[LocalTriangleIndex];
278   Вызывает AddTriangleEdge(LocalTriangleIndex, Triangle.GetVertexIndex(0), Triangle.GetVertexIndex(1))
279   Вызывает AddTriangleEdge(LocalTriangleIndex, Triangle.GetVertexIndex(1), Triangle.GetVertexIndex(2))
280   Вызывает AddTriangleEdge(LocalTriangleIndex, Triangle.GetVertexIndex(2), Triangle.GetVertexIndex(0))
```

<a id="sym-1402886"></a>

## Chaos::Private::FMeshContactGenerator::GenerateMeshContacts

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/MeshContactGenerator.h, строка 287 · function

```
void Chaos::Private::FMeshContactGenerator::GenerateMeshContacts(const TriangleContactGeneratorType & TriangleContactGenerator)
```

AST · строки 287–297

```
289 Если (!!Settings.bUseTwoPassLoop)
291   Вызывает GenerateMeshContactsTwoPass<TriangleContactGeneratorType>(TriangleContactGenerator)
293 Иначе
295   Вызывает GenerateMeshContactsOnePass<TriangleContactGeneratorType>(TriangleContactGenerator)
```

<a id="sym-1402887"></a>

## Chaos::Private::FMeshContactGenerator::ProcessGeneratedContacts

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/MeshContactGenerator.h, строка 301 · prototype

```
void Chaos::Private::FMeshContactGenerator::ProcessGeneratedContacts(const FRigidTransform3 & ConvexTransform,const FRigidTransform3 & MeshToConvexTransform)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395252)

Комментарий исходника

```
Process all the contact points generated by GenerateMeshContacts. This prunes duplicates, fixes normals, and
transforms the contact data back into shape-local space.
```

<a id="sym-1402888"></a>

## Chaos::Private::FMeshContactGenerator::GetContactPoints

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/MeshContactGenerator.h, строка 304 · function

```
TArrayView<const FContactPoint> Chaos::Private::FMeshContactGenerator::GetContactPoints() const
```

Возвращает результат MakeArrayView с аргументами Contacts. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 304–307

```
306 Возвращает MakeArrayView(Contacts)
```

<a id="sym-1402889"></a>

## Chaos::Private::FMeshContactGenerator::FVertexContactData::FVertexContactData

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/MeshContactGenerator.h, строка 317 · function

```
Chaos::Private::FMeshContactGenerator::FVertexContactData::FVertexContactData()
```

AST · строки 317–319

```
318 Пустое тело функции.
```

<a id="sym-1402890"></a>

## Chaos::Private::FMeshContactGenerator::FVertexContactData::FVertexContactData

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/MeshContactGenerator.h, строка 321 · function

```
Chaos::Private::FMeshContactGenerator::FVertexContactData::FVertexContactData(const FContactVertexID & InID,const int32 InContactIndex,const bool bInIsFaceContact)
```

AST · строки 321–326

```
322 Инициализирует — : ID(InID) , ContactIndex(InContactIndex) , bIsFaceContact(bInIsFaceContact)
325 Пустое тело функции.
```

<a id="sym-1402891"></a>

## Chaos::Private::FMeshContactGenerator::FEdgeContactData::FEdgeContactData

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/MeshContactGenerator.h, строка 337 · function

```
Chaos::Private::FMeshContactGenerator::FEdgeContactData::FEdgeContactData()
```

AST · строки 337–339

```
338 Пустое тело функции.
```

<a id="sym-1402892"></a>

## Chaos::Private::FMeshContactGenerator::FEdgeContactData::FEdgeContactData

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/MeshContactGenerator.h, строка 341 · function

```
Chaos::Private::FMeshContactGenerator::FEdgeContactData::FEdgeContactData(const FContactEdgeID & InID,const int32 InLocalTriangleIndex)
```

Передаёт управление Init с аргументами InID, InLocalTriangleIndex. Сам вызов записан как отдельная инструкция.

AST · строки 341–344

```
343 Вызывает Init(InID, InLocalTriangleIndex)
```

<a id="sym-1402893"></a>

## Chaos::Private::FMeshContactGenerator::FEdgeContactData::Init

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/MeshContactGenerator.h, строка 346 · function

```
void Chaos::Private::FMeshContactGenerator::FEdgeContactData::Init(const FContactEdgeID & InID,const int32 InLocalTriangleIndex)
```

AST · строки 346–354

```
348 Записывает в ID значение InID
349 Записывает в LocalTriangleIndex значение InLocalTriangleIndex
350 Записывает в ContactIndices[0] значение INDEX_NONE
351 Записывает в ContactIndices[1] значение INDEX_NONE
352 Записывает в ContactNormalDotTriangleNormal значение 0.0f
353 Записывает в bIsFaceContact значение false
```

<a id="sym-1402894"></a>

## Chaos::Private::FMeshContactGenerator::FEdgeContactData::AddContact

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/MeshContactGenerator.h, строка 356 · function

```
void Chaos::Private::FMeshContactGenerator::FEdgeContactData::AddContact(int32 InContactIndex,const FRealSingle InContactNormalDotTriangleNormal,const bool bInIsFaceContact)
```

AST · строки 356–368

```
358 Если (ContactIndices[0] == INDEX_NONE)
360   Записывает в ContactIndices[0] значение InContactIndex
362 Иначе
364   Записывает в ContactIndices[1] значение InContactIndex
366 Записывает в ContactNormalDotTriangleNormal значение FMath::Max(ContactNormalDotTriangleNormal, InContactNormalDotTriangleNormal)
367 Записывает в bIsFaceContact значение bIsFaceContact || bInIsFaceContact
```

<a id="sym-1402895"></a>

## Chaos::Private::FMeshContactGenerator::FEdgeTriangleIndices::FEdgeTriangleIndices

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/MeshContactGenerator.h, строка 380 · function

```
Chaos::Private::FMeshContactGenerator::FEdgeTriangleIndices::FEdgeTriangleIndices(const FContactEdgeID & InEdgeID,const int32 InIndex0,const int32 InIndex1)
```

AST · строки 380–384

```
381 Инициализирует — : ID(InEdgeID) , LocalTriangleIndices{ InIndex0, InIndex1 }
383 Пустое тело функции.
```

<a id="sym-1402896"></a>

## Chaos::Private::FMeshContactGenerator::GenerateMeshContactsOnePass

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/MeshContactGenerator.h, строка 391 · function

```
void Chaos::Private::FMeshContactGenerator::GenerateMeshContactsOnePass(const TriangleContactGeneratorType & TriangleContactGenerator)
```

AST · строки 391–399

```
393 Цикл — for (int32 LocalTriangleIndex = 0; LocalTriangleIndex < GetNumTriangles(); ++LocalTriangleIndex)
395   Вызывает TriangleContactGenerator(*this, LocalTriangleIndex)
397   Вызывает SetTriangleVisited(LocalTriangleIndex, 0)
```

<a id="sym-1402897"></a>

## Chaos::Private::FMeshContactGenerator::GenerateMeshContactsTwoPass

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/MeshContactGenerator.h, строка 402 · function

```
void Chaos::Private::FMeshContactGenerator::GenerateMeshContactsTwoPass(const TriangleContactGeneratorType & TriangleContactGenerator)
```

AST · строки 402–428

```
407 Цикл — for (int32 LocalTriangleIndex = 0; LocalTriangleIndex < GetNumTriangles(); ++LocalTriangleIndex)
409   Если (GetNumTriangleFaceCollisions(LocalTriangleIndex) == 0)
411     Вызывает TriangleContactGenerator(*this, LocalTriangleIndex)
413     Вызывает SetTriangleVisited(LocalTriangleIndex, 0)
419 Цикл — for (int32 LocalTriangleIndex = 0; LocalTriangleIndex < GetNumTriangles(); ++LocalTriangleIndex)
421   Если (!IsTriangleVisited(LocalTriangleIndex) && (GetNumTriangleFaceCollisions(LocalTriangleIndex) < 3))
423     Вызывает TriangleContactGenerator(*this, LocalTriangleIndex)
425     Вызывает SetTriangleVisited(LocalTriangleIndex, 1)
```

<a id="sym-1402898"></a>

## Chaos::Private::FMeshContactGenerator::Reset

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/MeshContactGenerator.h, строка 430 · prototype

```
void Chaos::Private::FMeshContactGenerator::Reset(const int32 InMaxTriangles,const int32 InMaxContacts)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395250)

<a id="sym-1402899"></a>

## Chaos::Private::FMeshContactGenerator::AddTriangleEdge

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/MeshContactGenerator.h, строка 432 · function

```
void Chaos::Private::FMeshContactGenerator::AddTriangleEdge(const int32 LocalTriangleIndex,const int32 VertexIndex0,const int32 VertexIndex1)
```

AST · строки 432–444

```
434 Объявляет — const FContactEdgeID EdgeID = FContactEdgeID(VertexIndex0, VertexIndex1);
435 Объявляет — FEdgeTriangleIndices* EdgeTriangleIndices = EdgeTriangleIndicesMap.Find(EdgeID);
436 Если (EdgeTriangleIndices == nullptr)
438   Вызывает EdgeTriangleIndicesMap.Emplace(EdgeID, EdgeID, LocalTriangleIndex, INDEX_NONE)
440 Иначе
442   Записывает в EdgeTriangleIndices->LocalTriangleIndices[1] значение LocalTriangleIndex
```

<a id="sym-1402900"></a>

## Chaos::Private::FMeshContactGenerator::IsSharedEdge

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/MeshContactGenerator.h, строка 446 · function

```
bool Chaos::Private::FMeshContactGenerator::IsSharedEdge(const FContactEdgeID & EdgeID) const
```

AST · строки 446–454

```
448 Объявляет — const FEdgeTriangleIndices* EdgeTriangleIndices = EdgeTriangleIndicesMap.Find(EdgeID);
449 Если (EdgeTriangleIndices != nullptr)
451   Возвращает (EdgeTriangleIndices->LocalTriangleIndices[0] != INDEX_NONE) && (EdgeTriangleIndices->LocalTriangleIndices[1] != INDEX_NONE)
453 Возвращает false
```

<a id="sym-1402901"></a>

## Chaos::Private::FMeshContactGenerator::GetOtherTriangleIndexForEdge

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/MeshContactGenerator.h, строка 456 · function

```
int32 Chaos::Private::FMeshContactGenerator::GetOtherTriangleIndexForEdge(const int32 LocalTriangleIndex,const FContactEdgeID & EdgeID)
```

AST · строки 456–464

```
458 Объявляет — FEdgeTriangleIndices* EdgeTriangleIndices = EdgeTriangleIndicesMap.Find(EdgeID);
459 Если (EdgeTriangleIndices != nullptr)
461   Возвращает (EdgeTriangleIndices->LocalTriangleIndices[0] == LocalTriangleIndex) ? EdgeTriangleIndices->LocalTriangleIndices[1] : EdgeTriangleIndices->LocalTriangleIndices[0]
463 Возвращает INDEX_NONE
```

<a id="sym-1402902"></a>

## Chaos::Private::FMeshContactGenerator::HasFaceVertexCollision

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/MeshContactGenerator.h, строка 466 · function

```
bool Chaos::Private::FMeshContactGenerator::HasFaceVertexCollision(const FContactVertexID VertexID) const
```

AST · строки 466–473

```
468 Если (const FVertexContactData* ContactData = VertexContactDataMap.Find(VertexID))
470   Возвращает ContactData->bIsFaceContact
472 Возвращает false
```

<a id="sym-1402903"></a>

## Chaos::Private::FMeshContactGenerator::GetNumTriangleFaceCollisions

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/MeshContactGenerator.h, строка 475 · function

```
int32 Chaos::Private::FMeshContactGenerator::GetNumTriangleFaceCollisions(const int32 LocalTriangleIndex) const
```

AST · строки 475–485

```
477 Объявляет — const int32 MeshVertexIndex0 = Triangles[LocalTriangleIndex].GetVertexIndex(0);
478 Объявляет — const int32 MeshVertexIndex1 = Triangles[LocalTriangleIndex].GetVertexIndex(1);
479 Объявляет — const int32 MeshVertexIndex2 = Triangles[LocalTriangleIndex].GetVertexIndex(2);
480 Объявляет — int32 NumCollisions = Triangles[LocalTriangleIndex].GetNumFaceEdgeCollisions();
481 Обновляет NumCollisions операцией += с HasFaceVertexCollision(MeshVertexIndex0) ? 1 : 0
482 Обновляет NumCollisions операцией += с HasFaceVertexCollision(MeshVertexIndex1) ? 1 : 0
483 Обновляет NumCollisions операцией += с HasFaceVertexCollision(MeshVertexIndex2) ? 1 : 0
484 Возвращает NumCollisions
```

<a id="sym-1402904"></a>

## Chaos::Private::FMeshContactGenerator::IsTriangleVisited

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/MeshContactGenerator.h, строка 487 · function

```
bool Chaos::Private::FMeshContactGenerator::IsTriangleVisited(const int32 LocalTriangleIndex) const
```

AST · строки 487–490

```
489 Возвращает Triangles[LocalTriangleIndex].GetVisitIndex() != INDEX_NONE
```

<a id="sym-1402905"></a>

## Chaos::Private::FMeshContactGenerator::SetTriangleVisited

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/MeshContactGenerator.h, строка 492 · function

```
void Chaos::Private::FMeshContactGenerator::SetTriangleVisited(const int32 LocalTriangleIndex,const int8 VisitIndex)
```

AST · строки 492–495

```
494 Вызывает Triangles[LocalTriangleIndex].SetVisitIndex(VisitIndex)
```

<a id="sym-1402906"></a>

## Chaos::Private::FMeshContactGenerator::GetNumTriangles

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/MeshContactGenerator.h, строка 498 · function

```
int32 Chaos::Private::FMeshContactGenerator::GetNumTriangles() const
```

Возвращает результат Triangles.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 498–501

```
500 Возвращает Triangles.Num()
```

<a id="sym-1402907"></a>

## Chaos::Private::FMeshContactGenerator::GetTriangle

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/MeshContactGenerator.h, строка 503 · function

```
const FTriangle & Chaos::Private::FMeshContactGenerator::GetTriangle(const int32 LocalTriangleIndex) const
```

Границы Ctags · строки 503–506

```
505 Возвращает Triangles[LocalTriangleIndex].GetTriangle()
```

<a id="sym-1402908"></a>

## Chaos::Private::FMeshContactGenerator::GetTriangleNormal

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/MeshContactGenerator.h, строка 508 · function

```
const FVec3 & Chaos::Private::FMeshContactGenerator::GetTriangleNormal(const int32 LocalTriangleIndex) const
```

Границы Ctags · строки 508–511

```
510 Возвращает Triangles[LocalTriangleIndex].GetNormal()
```

<a id="sym-1402909"></a>

## Chaos::Private::FMeshContactGenerator::FixFeature

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/MeshContactGenerator.h, строка 513 · prototype

```
bool Chaos::Private::FMeshContactGenerator::FixFeature(const int32 LocalTriangleIndex,Private::EConvexFeatureType & InOutFeatureType,int32 & InOutFeatureIndex,FVec3 & InOutPlaneNormal)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395255)

<a id="sym-1402910"></a>

## Chaos::Private::FMeshContactGenerator::AddTriangleContacts

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/MeshContactGenerator.h, строка 515 · prototype

```
void Chaos::Private::FMeshContactGenerator::AddTriangleContacts(const int32 LocalTriangleIndex,const TArrayView<FContactPoint> & TriangleContactPoints)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395251)

<a id="sym-1402911"></a>

## Chaos::Private::FMeshContactGenerator::PruneAndCorrectContacts

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/MeshContactGenerator.h, строка 518 · prototype

```
void Chaos::Private::FMeshContactGenerator::PruneAndCorrectContacts()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395253)

<a id="sym-1402912"></a>

## Chaos::Private::FMeshContactGenerator::FixContactNormal

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/MeshContactGenerator.h, строка 519 · prototype

```
void Chaos::Private::FMeshContactGenerator::FixContactNormal(const int32 ContactIndex)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395254)

<a id="sym-1402913"></a>

## Chaos::Private::FMeshContactGenerator::RemoveDisabledContacts

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/MeshContactGenerator.h, строка 520 · prototype

```
void Chaos::Private::FMeshContactGenerator::RemoveDisabledContacts()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395260)

<a id="sym-1402914"></a>

## Chaos::Private::FMeshContactGenerator::SortContactByPhi

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/MeshContactGenerator.h, строка 521 · prototype

```
void Chaos::Private::FMeshContactGenerator::SortContactByPhi()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395256)

<a id="sym-1402915"></a>

## Chaos::Private::FMeshContactGenerator::SortContactsForSolverConvergence

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/MeshContactGenerator.h, строка 522 · prototype

```
void Chaos::Private::FMeshContactGenerator::SortContactsForSolverConvergence()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395258)

<a id="sym-1402916"></a>

## Chaos::Private::FMeshContactGenerator::FinalizeContacts

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/MeshContactGenerator.h, строка 523 · prototype

```
void Chaos::Private::FMeshContactGenerator::FinalizeContacts(const FRigidTransform3 & MeshToConvexTransform)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395261)

<a id="sym-1402917"></a>

## Chaos::Private::FMeshContactGenerator::DebugDrawContacts

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/MeshContactGenerator.h, строка 525 · prototype

```
void Chaos::Private::FMeshContactGenerator::DebugDrawContacts(const FRigidTransform3 & ConvexTransform,const FColor & Color,const FReal LineScale)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395262)

<a id="sym-1402918"></a>

## Chaos::Private::FMeshContactGenerator::DebugDrawTriangles

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/MeshContactGenerator.h, строка 526 · prototype

```
void Chaos::Private::FMeshContactGenerator::DebugDrawTriangles(const FRigidTransform3 & ConvexTransform,const FColor & VisitedColor,const FColor & IgnoredColor)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395263)

<a id="sym-1402919"></a>

## Chaos::Private::FMeshContactGenerator::DebugDrawTriangle

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/MeshContactGenerator.h, строка 527 · prototype

```
void Chaos::Private::FMeshContactGenerator::DebugDrawTriangle(const FRigidTransform3 & ConvexTransform,const FTriangleExt & TriangleData,const FColor & Color)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395264)

<a id="sym-1402920"></a>

## Chaos::Private::FMeshContactGenerator::FEdgeTriangleIndicesMapTraits::GetIDHash

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/MeshContactGenerator.h, строка 543 · function

```
uint32 Chaos::Private::FMeshContactGenerator::FEdgeTriangleIndicesMapTraits::GetIDHash(const FContactEdgeID & EdgeID)
```

AST · строки 543–543

```
543 Возвращает uint32(MurmurFinalize64(EdgeID.EdgeID))
```

<a id="sym-1402921"></a>

## Chaos::Private::FMeshContactGenerator::FEdgeTriangleIndicesMapTraits::GetElementID

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/MeshContactGenerator.h, строка 544 · function

```
FContactEdgeID Chaos::Private::FMeshContactGenerator::FEdgeTriangleIndicesMapTraits::GetElementID(const FEdgeTriangleIndices & TriangleIndices)
```

AST · строки 544–544

```
544 Возвращает TriangleIndices.ID
```

<a id="sym-1402922"></a>

## Chaos::Private::FMeshContactGenerator::FVertexContactIndicesMapTraits::GetIDHash

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/MeshContactGenerator.h, строка 551 · function

```
uint32 Chaos::Private::FMeshContactGenerator::FVertexContactIndicesMapTraits::GetIDHash(const FContactVertexID & VertexID)
```

Возвращает результат MurmurFinalize32 с аргументами VertexID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 551–551

```
551 Возвращает MurmurFinalize32(VertexID)
```

<a id="sym-1402923"></a>

## Chaos::Private::FMeshContactGenerator::FVertexContactIndicesMapTraits::GetElementID

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/MeshContactGenerator.h, строка 552 · function

```
FContactVertexID Chaos::Private::FMeshContactGenerator::FVertexContactIndicesMapTraits::GetElementID(const FVertexContactData & VertexContactData)
```

AST · строки 552–552

```
552 Возвращает VertexContactData.ID
```

<a id="sym-1402924"></a>

## Chaos::Private::FMeshContactGenerator::FEdgeContactIndicesMapTraits::GetIDHash

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/MeshContactGenerator.h, строка 559 · function

```
uint32 Chaos::Private::FMeshContactGenerator::FEdgeContactIndicesMapTraits::GetIDHash(const FContactEdgeID & EdgeID)
```

AST · строки 559–559

```
559 Возвращает uint32(MurmurFinalize64(EdgeID.EdgeID))
```

<a id="sym-1402925"></a>

## Chaos::Private::FMeshContactGenerator::FEdgeContactIndicesMapTraits::GetElementID

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/MeshContactGenerator.h, строка 560 · function

```
FContactEdgeID Chaos::Private::FMeshContactGenerator::FEdgeContactIndicesMapTraits::GetElementID(const FEdgeContactData & EdgeContactData)
```

AST · строки 560–560

```
560 Возвращает EdgeContactData.ID
```

<a id="sym-1402926"></a>

## Chaos::ContactConstraintSortPredicate

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 40 · prototype

```
bool Chaos::ContactConstraintSortPredicate(const FPBDCollisionConstraint & L,const FPBDCollisionConstraint & R)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395266)

<a id="sym-1402927"></a>

## Chaos::FPBDCollisionConstraintMaterial::FPBDCollisionConstraintMaterial

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 53 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS Chaos::FPBDCollisionConstraintMaterial::FPBDCollisionConstraintMaterial()
```

AST · строки 53–65

```
54 Инициализирует — : FaceIndex(INDEX_NONE) , DynamicFriction(0) , StaticFriction(0) , Restitution(0) , RestitutionThreshold(0) , InvMassScale0(1) , InvMassScale1(1) , InvInertiaScale0(1) , InvInertiaScale1(1) , SoftSeparation(0) , BaseFrictionImpulse(0)
65 Пустое тело функции.
```

<a id="sym-1402928"></a>

## Chaos::FPBDCollisionConstraintMaterial::FPBDCollisionConstraintMaterial

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 67 · function

```
Chaos::FPBDCollisionConstraintMaterial::FPBDCollisionConstraintMaterial(const FPBDCollisionConstraintMaterial & Other)
```

AST · строки 67–79

```
68 Инициализирует — : FaceIndex(Other.FaceIndex) , DynamicFriction(Other.DynamicFriction) , StaticFriction(Other.StaticFriction) , Restitution(Other.Restitution) , RestitutionThreshold(Other.RestitutionThreshold) , InvMassScale0(Other.InvMassScale0) , InvMassScale1(Other.InvMassScale1) , InvInertiaScale0(Other.InvInertiaScale0) , InvInertiaScale1(Other.InvInertiaScale1) , SoftSeparation(Other.SoftSeparation) , BaseFrictionImpulse(Other.BaseFrictionImpulse)
79 Пустое тело функции.
```

<a id="sym-1402929"></a>

## Chaos::FPBDCollisionConstraintMaterial::operator =

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 81 · function

```
FPBDCollisionConstraintMaterial & Chaos::FPBDCollisionConstraintMaterial::operator =(const FPBDCollisionConstraintMaterial & Other)
```

Границы Ctags · строки 81–95

```
83 Записывает в FaceIndex значение Other.FaceIndex
84 Записывает в DynamicFriction значение Other.DynamicFriction
85 Записывает в StaticFriction значение Other.StaticFriction
86 Записывает в Restitution значение Other.Restitution
87 Записывает в RestitutionThreshold значение Other.RestitutionThreshold
88 Записывает в InvMassScale0 значение Other.InvMassScale0
89 Записывает в InvMassScale1 значение Other.InvMassScale1
90 Записывает в InvInertiaScale0 значение Other.InvInertiaScale0
91 Записывает в InvInertiaScale1 значение Other.InvInertiaScale1
92 Записывает в SoftSeparation значение Other.SoftSeparation
93 Записывает в BaseFrictionImpulse значение Other.BaseFrictionImpulse
94 Возвращает *this
```

<a id="sym-1402930"></a>

## Chaos::Private::FImplicitBoundsTestFlags::FImplicitBoundsTestFlags

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 139 · function

```
Chaos::Private::FImplicitBoundsTestFlags::FImplicitBoundsTestFlags()
```

AST · строки 139–139

```
139 Инициализирует — : Bits(0)
139 Пустое тело функции.
```

<a id="sym-1402931"></a>

## Chaos::Private::CalculateImplicitBoundsTestFlags

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 152 · prototype

```
FImplicitBoundsTestFlags Chaos::Private::CalculateImplicitBoundsTestFlags(FGeometryParticleHandle * Particle0,const FImplicitObject * Implicit0,const FPerShapeData * Shape0,FGeometryParticleHandle * Particle1,const FImplicitObject * Implicit1,const FPerShapeData * Shape1,FRealSingle & OutDistanceCheckSize)
```

[Разбор связанной реализации](symbols-1403.md#sym-1402747)

<a id="sym-1402932"></a>

## Chaos::FPBDCollisionConstraintContainerCookie::FPBDCollisionConstraintContainerCookie

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 166 · function

```
Chaos::FPBDCollisionConstraintContainerCookie::FPBDCollisionConstraintContainerCookie()
```

AST · строки 166–174

```
167 Инициализирует — : MidPhase(nullptr) , CreationEpoch(INDEX_NONE) , LastUsedEpoch(INDEX_NONE) , ConstraintIndex(INDEX_NONE) , bIsMultiShapePair(false) , CCDConstraintIndex(INDEX_NONE)
173 Пустое тело функции.
```

<a id="sym-1402933"></a>

## Chaos::FPBDCollisionConstraintContainerCookie::ClearContainerData

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 181 · function

```
void Chaos::FPBDCollisionConstraintContainerCookie::ClearContainerData()
```

AST · строки 181–186

```
183 Записывает в MidPhase значение nullptr
184 Записывает в ConstraintIndex значение INDEX_NONE
185 Записывает в CCDConstraintIndex значение INDEX_NONE
```

<a id="sym-1402934"></a>

## Chaos::FPBDCollisionConstraint::Make

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 248 · prototype

```
void Chaos::FPBDCollisionConstraint::Make(FGeometryParticleHandle * Particle0,const FImplicitObject * Implicit0,const FPerShapeData * Shape0,const FBVHParticles * Simplicial0,const FRigidTransform3 & ImplicitLocalTransform0,FGeometryParticleHandle * Particle1,const FImplicitObject * Implicit1,const FPerShapeData * Shape1,const FBVHParticles * Simplicial1,const FRigidTransform3 & ImplicitLocalTransform1,const FReal InCullDistance,const bool bInUseManifold,const EContactShapesType ShapesType,FPBDCollisionConstraint & OutConstraint)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395267)

Комментарий исходника

```
@brief Create a contact constraint
Initializes a constraint stored inline in an object. Only intended to be called once right after construction.
Does not reinitialize all data so not intended to reset a constraint for reuse with different particles etc.
```

<a id="sym-1402935"></a>

## Chaos::FPBDCollisionConstraint::MakeTriangle

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 268 · prototype

```
FPBDCollisionConstraint Chaos::FPBDCollisionConstraint::MakeTriangle(const FImplicitObject * Implicit0)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395268)

Комментарий исходника

```
@brief For use by the tri mesh and heighfield collision detection as a temporary measure
@see FHeightField::ContactManifoldImp, FTriangleMeshImplicitObject::ContactManifoldImp
```

<a id="sym-1402936"></a>

## Chaos::FPBDCollisionConstraint::MakeCopy

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 274 · prototype

```
FPBDCollisionConstraint Chaos::FPBDCollisionConstraint::MakeCopy(const FPBDCollisionConstraint & Source)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395269)

Комментарий исходника

```
@brief Return a constraint copied from the Source constraint, for use in the Resim Cache or other system
@note Unlike the other factory method, this version returns a constraint by value for emplacing into an array (ther others are by pointer)
```

<a id="sym-1402937"></a>

## Chaos::FPBDCollisionConstraint::RestoreFrom

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 281 · prototype

```
void Chaos::FPBDCollisionConstraint::RestoreFrom(const FPBDCollisionConstraint & Source)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395270)

Комментарий исходника

```
Restore the properties of a collision from the properties of another. Used by the rewind/resim system when restoring
a collision constraint that was saved (and called MakeCopy).
This takes care not to overwrite any data maintained for the use of other systems (the ContainerCookie, Graph data, etc)
```

<a id="sym-1402938"></a>

## Chaos::FPBDCollisionConstraint::FPBDCollisionConstraint

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 283 · prototype

```
Chaos::FPBDCollisionConstraint::FPBDCollisionConstraint()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395271)

<a id="sym-1402939"></a>

## Chaos::FPBDCollisionConstraint::~FPBDCollisionConstraint

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 284 · prototype

```
Chaos::FPBDCollisionConstraint::~FPBDCollisionConstraint()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395273)

<a id="sym-1402940"></a>

## Chaos::FPBDCollisionConstraint::GetCCDEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 290 · function

```
bool Chaos::FPBDCollisionConstraint::GetCCDEnabled() const
```

AST · строки 290–290

```
290 Возвращает Flags.bCCDEnabled
```

<a id="sym-1402941"></a>

## Chaos::FPBDCollisionConstraint::SetCCDEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 295 · function

```
void Chaos::FPBDCollisionConstraint::SetCCDEnabled(const bool bCCDEnabled)
```

AST · строки 295–305

```
297 Записывает в Flags.bCCDEnabled значение bCCDEnabled
298 Записывает в Flags.bCCDSweepEnabled значение bCCDEnabled
301 Если (bCCDEnabled && (CCDEnablePenetration == FReal(0)))
303   Вызывает InitCCDThreshold()
```

<a id="sym-1402942"></a>

## Chaos::FPBDCollisionConstraint::GetCCDSweepEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 318 · function

```
bool Chaos::FPBDCollisionConstraint::GetCCDSweepEnabled() const
```

AST · строки 318–318

```
318 Возвращает Flags.bCCDSweepEnabled
```

<a id="sym-1402943"></a>

## Chaos::FPBDCollisionConstraint::SetCCDSweepEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 324 · function

```
void Chaos::FPBDCollisionConstraint::SetCCDSweepEnabled(const bool bCCDSweepEnabled)
```

Выполняет присваивание Flags.bCCDSweepEnabled из bCCDSweepEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 324–327

```
326 Записывает в Flags.bCCDSweepEnabled значение bCCDSweepEnabled
```

<a id="sym-1402944"></a>

## Chaos::FPBDCollisionConstraint::GetCCDEnablePenetration

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 332 · function

```
FReal Chaos::FPBDCollisionConstraint::GetCCDEnablePenetration() const
```

AST · строки 332–335

```
334 Возвращает CCDEnablePenetration
```

<a id="sym-1402945"></a>

## Chaos::FPBDCollisionConstraint::GetCCDTargetPenetration

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 340 · function

```
FReal Chaos::FPBDCollisionConstraint::GetCCDTargetPenetration() const
```

AST · строки 340–343

```
342 Возвращает CCDTargetPenetration
```

<a id="sym-1402946"></a>

## Chaos::FPBDCollisionConstraint::GetParticle0

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 349 · function

```
FGeometryParticleHandle * Chaos::FPBDCollisionConstraint::GetParticle0() const
```

Возвращает результат индексирования Particle значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа Particle.

AST · строки 349–349

```
349 Возвращает Particle[0]
```

<a id="sym-1402947"></a>

## Chaos::FPBDCollisionConstraint::GetParticle1

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 350 · function

```
FGeometryParticleHandle * Chaos::FPBDCollisionConstraint::GetParticle1() const
```

Возвращает результат индексирования Particle значением 1. Проверка допустимости индекса внутри оператора [] зависит от типа Particle.

AST · строки 350–350

```
350 Возвращает Particle[1]
```

<a id="sym-1402948"></a>

## Chaos::FPBDCollisionConstraint::GetParticle

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 351 · function

```
FGeometryParticleHandle * Chaos::FPBDCollisionConstraint::GetParticle(const int32 ParticleIndex) const
```

AST · строки 351–351

```
351 Вызывает check((ParticleIndex >= 0) && (ParticleIndex < 2))
351 Возвращает Particle[ParticleIndex]
```

<a id="sym-1402949"></a>

## Chaos::FPBDCollisionConstraint::GetImplicit0

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 353 · function

```
const FImplicitObject * Chaos::FPBDCollisionConstraint::GetImplicit0() const
```

Возвращает результат индексирования Implicit значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа Implicit.

AST · строки 353–353

```
353 Возвращает Implicit[0]
```

<a id="sym-1402950"></a>

## Chaos::FPBDCollisionConstraint::GetImplicit1

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 354 · function

```
const FImplicitObject * Chaos::FPBDCollisionConstraint::GetImplicit1() const
```

Возвращает результат индексирования Implicit значением 1. Проверка допустимости индекса внутри оператора [] зависит от типа Implicit.

AST · строки 354–354

```
354 Возвращает Implicit[1]
```

<a id="sym-1402951"></a>

## Chaos::FPBDCollisionConstraint::GetImplicit

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 355 · function

```
const FImplicitObject * Chaos::FPBDCollisionConstraint::GetImplicit(const int32 ParticleIndex) const
```

AST · строки 355–355

```
355 Вызывает check((ParticleIndex >= 0) && (ParticleIndex < 2))
355 Возвращает Implicit[ParticleIndex]
```

<a id="sym-1402952"></a>

## Chaos::FPBDCollisionConstraint::GetShape0

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 357 · function

```
const FShapeInstance * Chaos::FPBDCollisionConstraint::GetShape0() const
```

Возвращает результат индексирования Shape значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа Shape.

AST · строки 357–357

```
357 Возвращает Shape[0]
```

<a id="sym-1402953"></a>

## Chaos::FPBDCollisionConstraint::GetShape1

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 358 · function

```
const FShapeInstance * Chaos::FPBDCollisionConstraint::GetShape1() const
```

Возвращает результат индексирования Shape значением 1. Проверка допустимости индекса внутри оператора [] зависит от типа Shape.

AST · строки 358–358

```
358 Возвращает Shape[1]
```

<a id="sym-1402954"></a>

## Chaos::FPBDCollisionConstraint::GetShape

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 359 · function

```
const FShapeInstance * Chaos::FPBDCollisionConstraint::GetShape(const int32 ParticleIndex) const
```

AST · строки 359–359

```
359 Вызывает check((ParticleIndex >= 0) && (ParticleIndex < 2))
359 Возвращает Shape[ParticleIndex]
```

<a id="sym-1402955"></a>

## Chaos::FPBDCollisionConstraint::GetCollisionParticles0

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 361 · function

```
const FBVHParticles * Chaos::FPBDCollisionConstraint::GetCollisionParticles0() const
```

Возвращает результат индексирования Simplicial значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа Simplicial.

AST · строки 361–361

```
361 Возвращает Simplicial[0]
```

<a id="sym-1402956"></a>

## Chaos::FPBDCollisionConstraint::GetCollisionParticles1

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 362 · function

```
const FBVHParticles * Chaos::FPBDCollisionConstraint::GetCollisionParticles1() const
```

Возвращает результат индексирования Simplicial значением 1. Проверка допустимости индекса внутри оператора [] зависит от типа Simplicial.

AST · строки 362–362

```
362 Возвращает Simplicial[1]
```

<a id="sym-1402957"></a>

## Chaos::FPBDCollisionConstraint::GetCollisionParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 363 · function

```
const FBVHParticles * Chaos::FPBDCollisionConstraint::GetCollisionParticles(const int32 ParticleIndex) const
```

AST · строки 363–363

```
363 Вызывает check((ParticleIndex >= 0) && (ParticleIndex < 2))
363 Возвращает Simplicial[ParticleIndex]
```

<a id="sym-1402958"></a>

## Chaos::FPBDCollisionConstraint::GetCollisionMargin0

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 365 · function

```
const FReal Chaos::FPBDCollisionConstraint::GetCollisionMargin0() const
```

Возвращает результат индексирования CollisionMargins значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа CollisionMargins.

AST · строки 365–365

```
365 Возвращает CollisionMargins[0]
```

<a id="sym-1402959"></a>

## Chaos::FPBDCollisionConstraint::GetCollisionMargin1

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 366 · function

```
const FReal Chaos::FPBDCollisionConstraint::GetCollisionMargin1() const
```

Возвращает результат индексирования CollisionMargins значением 1. Проверка допустимости индекса внутри оператора [] зависит от типа CollisionMargins.

AST · строки 366–366

```
366 Возвращает CollisionMargins[1]
```

<a id="sym-1402960"></a>

## Chaos::FPBDCollisionConstraint::IsQuadratic0

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 368 · function

```
const bool Chaos::FPBDCollisionConstraint::IsQuadratic0() const
```

AST · строки 368–368

```
368 Возвращает Flags.bIsQuadratic0
```

<a id="sym-1402961"></a>

## Chaos::FPBDCollisionConstraint::IsQuadratic1

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 369 · function

```
const bool Chaos::FPBDCollisionConstraint::IsQuadratic1() const
```

AST · строки 369–369

```
369 Возвращает Flags.bIsQuadratic1
```

<a id="sym-1402962"></a>

## Chaos::FPBDCollisionConstraint::HasQuadraticShape

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 370 · function

```
const bool Chaos::FPBDCollisionConstraint::HasQuadraticShape() const
```

AST · строки 370–370

```
370 Возвращает (Flags.bIsQuadratic0 || Flags.bIsQuadratic1)
```

<a id="sym-1402963"></a>

## Chaos::FPBDCollisionConstraint::GetCollisionRadius0

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 371 · function

```
const FReal Chaos::FPBDCollisionConstraint::GetCollisionRadius0() const
```

AST · строки 371–371

```
371 Возвращает (Flags.bIsQuadratic0) ? CollisionMargins[0] : FReal(0)
```

<a id="sym-1402964"></a>

## Chaos::FPBDCollisionConstraint::GetCollisionRadius1

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 372 · function

```
const FReal Chaos::FPBDCollisionConstraint::GetCollisionRadius1() const
```

AST · строки 372–372

```
372 Возвращает (Flags.bIsQuadratic1) ? CollisionMargins[1] : FReal(0)
```

<a id="sym-1402965"></a>

## Chaos::FPBDCollisionConstraint::Activate

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 377 · prototype

```
void Chaos::FPBDCollisionConstraint::Activate()
```

[Разбор связанной реализации](symbols-1396.md#sym-1395277)

Комментарий исходника

```
Called each frame when the constraint is active after primary collision detection (but not per incremental collision detection call if enabled)
```

<a id="sym-1402966"></a>

## Chaos::FPBDCollisionConstraint::Activate

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 380 · function

```
void Chaos::FPBDCollisionConstraint::Activate(const FReal Dt)
```

Передаёт управление Activate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 380–380

```
380 Вызывает Activate()
```

<a id="sym-1402967"></a>

## Chaos::FPBDCollisionConstraint::UpdateParticleTransform

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 383 · prototype

```
void Chaos::FPBDCollisionConstraint::UpdateParticleTransform(FGeometryParticleHandle * InParticle)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395283)

Комментарий исходника

```
When a particle is moved under user control, we need to update some cached state to prevent friction from undoing the move
```

<a id="sym-1402968"></a>

## Chaos::FPBDCollisionConstraint::ResetPhi

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 387 · function

```
void Chaos::FPBDCollisionConstraint::ResetPhi(FReal InPhi)
```

Выполняет присваивание ClosestManifoldPointIndex из INDEX_NONE. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 387–387

```
387 Записывает в ClosestManifoldPointIndex значение INDEX_NONE
```

<a id="sym-1402969"></a>

## Chaos::FPBDCollisionConstraint::GetPhi

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 388 · function

```
FReal Chaos::FPBDCollisionConstraint::GetPhi() const
```

AST · строки 388–388

```
388 Возвращает (ClosestManifoldPointIndex != INDEX_NONE) ? ManifoldPoints[ClosestManifoldPointIndex].ContactPoint.Phi : TNumericLimits<FReal>::Max()
```

<a id="sym-1402970"></a>

## Chaos::FPBDCollisionConstraint::BeginTick

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 391 · function

```
void Chaos::FPBDCollisionConstraint::BeginTick()
```

AST · строки 391–400

```
393 Записывает в Flags.bDisabled значение true
394 Если (!IsSleeping())
396   Записывает в Flags.bIsCurrent значение false
398 Записывает в ContainerCookie.ConstraintIndex значение INDEX_NONE
399 Записывает в ContainerCookie.CCDConstraintIndex значение INDEX_NONE
```

<a id="sym-1402971"></a>

## Chaos::FPBDCollisionConstraint::IsCurrent

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 407 · function

```
bool Chaos::FPBDCollisionConstraint::IsCurrent() const
```

AST · строки 407–407

```
407 Возвращает Flags.bIsCurrent
```

<a id="sym-1402972"></a>

## Chaos::FPBDCollisionConstraint::SetDisabled

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 410 · function

```
void Chaos::FPBDCollisionConstraint::SetDisabled(bool bInDisabled)
```

Выполняет присваивание Flags.bDisabled из bInDisabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 410–410

```
410 Записывает в Flags.bDisabled значение bInDisabled
```

<a id="sym-1402973"></a>

## Chaos::FPBDCollisionConstraint::GetDisabled

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 413 · function

```
bool Chaos::FPBDCollisionConstraint::GetDisabled() const
```

AST · строки 413–413

```
413 Возвращает Flags.bDisabled
```

<a id="sym-1402974"></a>

## Chaos::FPBDCollisionConstraint::GetIsOneWayInteraction

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 415 · function

```
bool Chaos::FPBDCollisionConstraint::GetIsOneWayInteraction() const
```

AST · строки 415–415

```
415 Возвращает Flags.bIsOneWayInteraction
```

<a id="sym-1402975"></a>

## Chaos::FPBDCollisionConstraint::SetIsProbe

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 417 · function

```
void Chaos::FPBDCollisionConstraint::SetIsProbe(bool bInProbe)
```

Выполняет присваивание Flags.bIsProbe из bInProbe. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 417–417

```
417 Записывает в Flags.bIsProbe значение bInProbe
```

<a id="sym-1402976"></a>

## Chaos::FPBDCollisionConstraint::GetIsProbe

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 418 · function

```
bool Chaos::FPBDCollisionConstraint::GetIsProbe() const
```

AST · строки 418–418

```
418 Возвращает Flags.bIsProbe
```

<a id="sym-1402977"></a>

## Chaos::FPBDCollisionConstraint::SetIsInitialContact

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 421 · function

```
void Chaos::FPBDCollisionConstraint::SetIsInitialContact(const bool bInIsInitialContact)
```

Выполняет присваивание Flags.bInitialContact из bInIsInitialContact. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 421–421

```
421 Записывает в Flags.bInitialContact значение bInIsInitialContact
```

<a id="sym-1402978"></a>

## Chaos::FPBDCollisionConstraint::IsInitialContact

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 422 · function

```
bool Chaos::FPBDCollisionConstraint::IsInitialContact() const
```

AST · строки 422–422

```
422 Возвращает Flags.bInitialContact
```

<a id="sym-1402979"></a>

## Chaos::FPBDCollisionConstraint::GetMinInitialPhi

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 423 · function

```
FRealSingle Chaos::FPBDCollisionConstraint::GetMinInitialPhi() const
```

AST · строки 423–423

```
423 Возвращает MinInitialPhi
```

<a id="sym-1402980"></a>

## Chaos::FPBDCollisionConstraint::UsePerContactInitialPhi

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 424 · function

```
bool Chaos::FPBDCollisionConstraint::UsePerContactInitialPhi() const
```

AST · строки 424–424

```
424 Возвращает Flags.bUsePerContactInitialPhi
```

<a id="sym-1402981"></a>

## Chaos::FPBDCollisionConstraint::SupportsSleeping

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 426 · function

```
bool Chaos::FPBDCollisionConstraint::SupportsSleeping() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 426–426

```
426 Возвращает true
```

<a id="sym-1402982"></a>

## Chaos::FPBDCollisionConstraint::SupportsPartialIslandSleeping

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 427 · function

```
bool Chaos::FPBDCollisionConstraint::SupportsPartialIslandSleeping() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 427–427

```
427 Возвращает true
```

<a id="sym-1402983"></a>

## Chaos::FPBDCollisionConstraint::IsSleeping

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 428 · prototype

```
bool Chaos::FPBDCollisionConstraint::IsSleeping() const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395280)

<a id="sym-1402984"></a>

## Chaos::FPBDCollisionConstraint::SetIsSleeping

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 429 · prototype

```
void Chaos::FPBDCollisionConstraint::SetIsSleeping(const bool bInIsSleeping)
```

[Разбор связанной реализации](symbols-1396.md#sym-1395281)

<a id="sym-1402985"></a>

## Chaos::FPBDCollisionConstraint::GetNetLinearImpulse

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 432 · prototype

```
FVec3f Chaos::FPBDCollisionConstraint::GetNetLinearImpulse() const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395282)

Комментарий исходника

```
The total impulse for a collision constraint is computed summing over the net impulse of all manifold points.
```

<a id="sym-1402986"></a>

## Chaos::FPBDCollisionConstraint::CalculateWorldContactNormal

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 436 · prototype

```
FVec3 Chaos::FPBDCollisionConstraint::CalculateWorldContactNormal() const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395285)

Комментарий исходника

```
Get the world-space normal of the closest manifold point
@todo(chaos): remove (used by legacy RBAN collision solver)
```

<a id="sym-1402987"></a>

## Chaos::FPBDCollisionConstraint::CalculateWorldContactLocation

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 440 · prototype

```
FVec3 Chaos::FPBDCollisionConstraint::CalculateWorldContactLocation() const
```

[Разбор связанной реализации](symbols-1396.md#sym-1395284)

Комментарий исходника

```
Get the world-space contact location of the closest manifold point
@todo(chaos): remove (used by legacy RBAN collision solver)
```

<a id="sym-1402988"></a>

## Chaos::FPBDCollisionConstraint::ClearMaterialProperties

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 443 · function

```
void Chaos::FPBDCollisionConstraint::ClearMaterialProperties()
```

Выполняет присваивание Flags.bMaterialSet из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 443–446

```
445 Записывает в Flags.bMaterialSet значение false
```

<a id="sym-1402989"></a>

## Chaos::FPBDCollisionConstraint::UpdateMaterialProperties

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 450 · function

```
void Chaos::FPBDCollisionConstraint::UpdateMaterialProperties()
```

AST · строки 450–457

```
452 Если (!Flags.bMaterialSet)
454   Вызывает UpdateMaterialPropertiesImpl()
455   Записывает в Flags.bMaterialSet значение true
```

<a id="sym-1402990"></a>

## Chaos::FPBDCollisionConstraint::SetModifierApplied

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 459 · function

```
void Chaos::FPBDCollisionConstraint::SetModifierApplied()
```

Выполняет присваивание Flags.bModifierApplied из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 459–459

```
459 Записывает в Flags.bModifierApplied значение true
```

<a id="sym-1402991"></a>

## Chaos::FPBDCollisionConstraint::GetCollisionMaterial

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 462 · function

```
const FPBDCollisionConstraintMaterial & Chaos::FPBDCollisionConstraint::GetCollisionMaterial() const
```

Границы Ctags · строки 462–462

```
462 Возвращает Material
```

<a id="sym-1402992"></a>

## Chaos::FPBDCollisionConstraint::SetInvMassScale0

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 464 · function

```
void Chaos::FPBDCollisionConstraint::SetInvMassScale0(const FReal InInvMassScale)
```

AST · строки 464–464

```
464 Записывает в Material.InvMassScale0 значение FRealSingle(InInvMassScale)
```

<a id="sym-1402993"></a>

## Chaos::FPBDCollisionConstraint::GetInvMassScale0

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 465 · function

```
FReal Chaos::FPBDCollisionConstraint::GetInvMassScale0() const
```

AST · строки 465–465

```
465 Возвращает Material.InvMassScale0
```

<a id="sym-1402994"></a>

## Chaos::FPBDCollisionConstraint::SetInvMassScale1

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 467 · function

```
void Chaos::FPBDCollisionConstraint::SetInvMassScale1(const FReal InInvMassScale)
```

AST · строки 467–467

```
467 Записывает в Material.InvMassScale1 значение FRealSingle(InInvMassScale)
```

<a id="sym-1402995"></a>

## Chaos::FPBDCollisionConstraint::GetInvMassScale1

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 468 · function

```
FReal Chaos::FPBDCollisionConstraint::GetInvMassScale1() const
```

AST · строки 468–468

```
468 Возвращает Material.InvMassScale1
```

<a id="sym-1402996"></a>

## Chaos::FPBDCollisionConstraint::SetInvInertiaScale0

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 470 · function

```
void Chaos::FPBDCollisionConstraint::SetInvInertiaScale0(const FReal InInvInertiaScale)
```

AST · строки 470–470

```
470 Записывает в Material.InvInertiaScale0 значение FRealSingle(InInvInertiaScale)
```

<a id="sym-1402997"></a>

## Chaos::FPBDCollisionConstraint::GetInvInertiaScale0

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 471 · function

```
FReal Chaos::FPBDCollisionConstraint::GetInvInertiaScale0() const
```

AST · строки 471–471

```
471 Возвращает Material.InvInertiaScale0
```

<a id="sym-1402998"></a>

## Chaos::FPBDCollisionConstraint::SetInvInertiaScale1

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 473 · function

```
void Chaos::FPBDCollisionConstraint::SetInvInertiaScale1(const FReal InInvInertiaScale)
```

AST · строки 473–473

```
473 Записывает в Material.InvInertiaScale1 значение FRealSingle(InInvInertiaScale)
```

<a id="sym-1402999"></a>

## Chaos::FPBDCollisionConstraint::GetInvInertiaScale1

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 474 · function

```
FReal Chaos::FPBDCollisionConstraint::GetInvInertiaScale1() const
```

AST · строки 474–474

```
474 Возвращает Material.InvInertiaScale1
```

<a id="sym-1403000"></a>

## Chaos::FPBDCollisionConstraint::SetStiffness

Source/Runtime/Experimental/Chaos/Public/Chaos/Collision/PBDCollisionConstraint.h, строка 476 · function

```
void Chaos::FPBDCollisionConstraint::SetStiffness(FReal InStiffness)
```

AST · строки 476–476

```
476 Записывает в Stiffness значение FRealSingle(InStiffness)
```

