# Записи 1276001–1277000

[По модулям](README.md) · [Предыдущий том](symbols-1276.md) · [Следующий том](symbols-1278.md)

<a id="sym-1276001"></a>

## UE::CADKernel::FSurface::Deserialize

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Surfaces/Surface.h, строка 113 · prototype

```
TSharedPtr<FSurface> UE::CADKernel::FSurface::Deserialize(FCADKernelArchive & Archive)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274176)

Комментарий исходника

```
Specific method for surface family to instantiate the correct derived class of FCurve
```

<a id="sym-1276002"></a>

## UE::CADKernel::FSurface::~FSurface

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Surfaces/Surface.h, строка 115 · prototype

```
UE::CADKernel::FSurface::~FSurface()
```

Явное объявление · строки 115–115

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1276003"></a>

## UE::CADKernel::FSurface::GetInfo

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Surfaces/Surface.h, строка 118 · prototype

```
FInfoEntity & UE::CADKernel::FSurface::GetInfo(FInfoEntity &) const
```

[Разбор связанной реализации](symbols-1275.md#sym-1274156)

<a id="sym-1276004"></a>

## UE::CADKernel::FSurface::GetEntityType

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Surfaces/Surface.h, строка 121 · function

```
EEntity UE::CADKernel::FSurface::GetEntityType() const
```

AST · строки 121–124

```
123 Возвращает EEntity::Surface
```

<a id="sym-1276005"></a>

## UE::CADKernel::FSurface::GetSurfaceType

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Surfaces/Surface.h, строка 126 · prototype

```
ESurface UE::CADKernel::FSurface::GetSurfaceType() const
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1276006"></a>

## UE::CADKernel::FSurface::GetBoundary

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Surfaces/Surface.h, строка 128 · function

```
const FSurfacicBoundary & UE::CADKernel::FSurface::GetBoundary() const
```

Границы Ctags · строки 128–132

```
130 Вызывает ensureCADKernel(Boundary.IsValid())
131 Возвращает Boundary
```

<a id="sym-1276007"></a>

## UE::CADKernel::FSurface::TrimBoundaryTo

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Surfaces/Surface.h, строка 134 · function

```
void UE::CADKernel::FSurface::TrimBoundaryTo(const FSurfacicBoundary NewLimit)
```

Передаёт управление Boundary.TrimAt с аргументами NewLimit. Сам вызов записан как отдельная инструкция.

AST · строки 134–137

```
136 Вызывает Boundary.TrimAt(NewLimit)
```

<a id="sym-1276008"></a>

## UE::CADKernel::FSurface::ExtendBoundaryTo

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Surfaces/Surface.h, строка 139 · function

```
void UE::CADKernel::FSurface::ExtendBoundaryTo(const FSurfacicBoundary MaxLimit)
```

Передаёт управление Boundary.ExtendTo с аргументами MaxLimit. Сам вызов записан как отдельная инструкция.

AST · строки 139–142

```
141 Вызывает Boundary.ExtendTo(MaxLimit)
```

<a id="sym-1276009"></a>

## UE::CADKernel::FSurface::ApplyMatrix

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Surfaces/Surface.h, строка 144 · prototype

```
TSharedPtr<FEntityGeom> UE::CADKernel::FSurface::ApplyMatrix(const FMatrixH & InMatrix) const
```

Явное объявление · строки 144–144

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1276010"></a>

## UE::CADKernel::FSurface::GetIsoTolerances

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Surfaces/Surface.h, строка 153 · function

```
const FSurfacicTolerance & UE::CADKernel::FSurface::GetIsoTolerances() const
```

Границы Ctags · строки 153–157

```
155 Вызывает ensureCADKernel(MinToleranceIso.IsValid())
156 Возвращает *MinToleranceIso
```

<a id="sym-1276011"></a>

## UE::CADKernel::FSurface::GetIsoTolerance

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Surfaces/Surface.h, строка 164 · function

```
double UE::CADKernel::FSurface::GetIsoTolerance(EIso Iso) const
```

AST · строки 164–168

```
166 Вызывает ensureCADKernel(MinToleranceIso.IsValid())
167 Возвращает (*MinToleranceIso)[Iso]
```

<a id="sym-1276012"></a>

## UE::CADKernel::FSurface::Get3DTolerance

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Surfaces/Surface.h, строка 170 · function

```
double UE::CADKernel::FSurface::Get3DTolerance() const
```

AST · строки 170–173

```
172 Возвращает Tolerance3D
```

<a id="sym-1276013"></a>

## UE::CADKernel::FSurface::EvaluatePoint

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Surfaces/Surface.h, строка 176 · prototype

```
void UE::CADKernel::FSurface::EvaluatePoint(const FVector2d & InSurfacicCoordinate,FSurfacicPoint & OutPoint3D,int32 InDerivativeOrder=0) const
```

Явное объявление · строки 176–176

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1276014"></a>

## UE::CADKernel::FSurface::EvaluatePoints

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Surfaces/Surface.h, строка 178 · prototype

```
void UE::CADKernel::FSurface::EvaluatePoints(const TArray<FVector2d> & InSurfacicCoordinates,TArray<FSurfacicPoint> & OutPoint3D,int32 InDerivativeOrder=0) const
```

[Разбор связанной реализации](symbols-1275.md#sym-1274160)

<a id="sym-1276015"></a>

## UE::CADKernel::FSurface::EvaluatePoints

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Surfaces/Surface.h, строка 179 · prototype

```
void UE::CADKernel::FSurface::EvaluatePoints(const TArray<FCurvePoint2D> & InSurfacicCoordinates,TArray<FSurfacicPoint> & OutPoint3D,int32 InDerivativeOrder=0) const
```

[Разбор связанной реализации](symbols-1275.md#sym-1274161)

<a id="sym-1276016"></a>

## UE::CADKernel::FSurface::EvaluatePoints

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Surfaces/Surface.h, строка 180 · prototype

```
void UE::CADKernel::FSurface::EvaluatePoints(const TArray<FCurvePoint2D> & InSurfacicCoordinates,TArray<FCurvePoint> & OutPoint3D,int32 InDerivativeOrder=0) const
```

[Разбор связанной реализации](symbols-1275.md#sym-1274162)

<a id="sym-1276017"></a>

## UE::CADKernel::FSurface::EvaluatePoints

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Surfaces/Surface.h, строка 181 · prototype

```
void UE::CADKernel::FSurface::EvaluatePoints(FSurfacicPolyline & Polyline) const
```

[Разбор связанной реализации](symbols-1275.md#sym-1274163)

<a id="sym-1276018"></a>

## UE::CADKernel::FSurface::EvaluatePoints

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Surfaces/Surface.h, строка 182 · prototype

```
void UE::CADKernel::FSurface::EvaluatePoints(const TArray<FCurvePoint2D> & Points2D,FSurfacicPolyline & Polyline) const
```

[Разбор связанной реализации](symbols-1275.md#sym-1274164)

<a id="sym-1276019"></a>

## UE::CADKernel::FSurface::EvaluatePointInCylindricalSpace

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Surfaces/Surface.h, строка 195 · function

```
FVector2d UE::CADKernel::FSurface::EvaluatePointInCylindricalSpace(const FVector2d & InSurfacicCoordinate) const
```

AST · строки 195–195

```
195 Возвращает FVector2d::ZeroVector
```

<a id="sym-1276020"></a>

## UE::CADKernel::FSurface::EvaluatePointGridInCylindricalSpace

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Surfaces/Surface.h, строка 196 · function

```
void UE::CADKernel::FSurface::EvaluatePointGridInCylindricalSpace(const FCoordinateGrid & Coordinates,TArray<FVector2d> &) const
```

AST · строки 196–196

```
196 Операция — ;
```

<a id="sym-1276021"></a>

## UE::CADKernel::FSurface::EvaluatePointGrid

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Surfaces/Surface.h, строка 198 · prototype

```
void UE::CADKernel::FSurface::EvaluatePointGrid(const FCoordinateGrid & Coordinates,FSurfacicSampling & OutPoints,bool bComputeNormals=false) const
```

[Разбор связанной реализации](symbols-1275.md#sym-1274166)

<a id="sym-1276022"></a>

## UE::CADKernel::FSurface::EvaluateGrid

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Surfaces/Surface.h, строка 199 · prototype

```
void UE::CADKernel::FSurface::EvaluateGrid(FGrid & Grid) const
```

[Разбор связанной реализации](symbols-1275.md#sym-1274167)

<a id="sym-1276023"></a>

## UE::CADKernel::FSurface::EvaluateNormals

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Surfaces/Surface.h, строка 201 · prototype

```
void UE::CADKernel::FSurface::EvaluateNormals(const TArray<FVector2d> & Points2D,TArray<FVector3f> & Normals) const
```

[Разбор связанной реализации](symbols-1275.md#sym-1274165)

<a id="sym-1276024"></a>

## UE::CADKernel::FSurface::EvaluatePointAndNormal

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Surfaces/Surface.h, строка 203 · function

```
void UE::CADKernel::FSurface::EvaluatePointAndNormal(const FVector2d & InPoint2D,FVector & Point,FVector3f & Normal) const
```

AST · строки 203–213

```
205 Объявляет — int32 DerivativeOrder = 1;
206 Объявляет — FSurfacicPoint SurfacicPoint;
207 Вызывает EvaluatePoint(InPoint2D, SurfacicPoint, DerivativeOrder)
209 Записывает в Point значение SurfacicPoint.Point
211 Объявляет — FVector NormalD = SurfacicPoint.GradientU ^ SurfacicPoint.GradientV;
212 Записывает в Normal значение (FVector3f)NormalD.GetSafeNormal()
```

<a id="sym-1276025"></a>

## UE::CADKernel::FSurface::EvaluateNormal

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Surfaces/Surface.h, строка 215 · function

```
FVector UE::CADKernel::FSurface::EvaluateNormal(const FVector2d & InPoint2D) const
```

AST · строки 215–224

```
217 Объявляет — int32 DerivativeOrder = 1;
218 Объявляет — FSurfacicPoint Point3D;
219 Вызывает EvaluatePoint(InPoint2D, Point3D, DerivativeOrder)
221 Объявляет — FVector Normal = Point3D.GradientU ^ Point3D.GradientV;
222 Вызывает Normal.Normalize()
223 Возвращает Normal
```

<a id="sym-1276026"></a>

## UE::CADKernel::FSurface::Sample

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Surfaces/Surface.h, строка 229 · prototype

```
void UE::CADKernel::FSurface::Sample(const FSurfacicBoundary & Bounds,int32 NumberOfSubdivisions[2],FSurfacicSampling & OutPointSampling) const
```

[Разбор связанной реализации](symbols-1275.md#sym-1274158)

Комментарий исходника

```
Divide the parametric space in the desired number of regular subdivisions and compute the associated PointGrid
```

<a id="sym-1276027"></a>

## UE::CADKernel::FSurface::Sample

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Surfaces/Surface.h, строка 234 · prototype

```
void UE::CADKernel::FSurface::Sample(const FSurfacicBoundary & Boundary,int32 NumberOfSubdivisions[2],FCoordinateGrid & OutCoordinateSampling) const
```

[Разбор связанной реализации](symbols-1275.md#sym-1274157)

Комментарий исходника

```
Divide the parametric space in the desired number of regular subdivisions and compute the associated CoordinateGrid
```

<a id="sym-1276028"></a>

## UE::CADKernel::FSurface::Presample

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Surfaces/Surface.h, строка 240 · prototype

```
void UE::CADKernel::FSurface::Presample(const FSurfacicBoundary & InBoundaries,FCoordinateGrid & OutCoordinates)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274159)

Комментарий исходника

```
Generate a pre-sampling of the surface saved in OutCoordinates.
This sampling is light enough to allow a fast computation of the grid, precise enough to compute accurately meshing criteria
```

<a id="sym-1276029"></a>

## UE::CADKernel::FSurface::LinesNotDerivables

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Surfaces/Surface.h, строка 242 · function

```
void UE::CADKernel::FSurface::LinesNotDerivables(const FSurfacicBoundary & Bounds,int32 InDerivativeOrder,FCoordinateGrid & OutNotDerivableCoordinates) const
```

Передаёт управление OutNotDerivableCoordinates.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 242–245

```
244 Вызывает OutNotDerivableCoordinates.Empty()
```

<a id="sym-1276030"></a>

## UE::CADKernel::FSurface::LinesNotDerivables

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Surfaces/Surface.h, строка 247 · function

```
void UE::CADKernel::FSurface::LinesNotDerivables(int32 InDerivativeOrder,FCoordinateGrid & OutNotDerivableCoordinates) const
```

Передаёт управление LinesNotDerivables с аргументами Boundary, InDerivativeOrder, OutNotDerivableCoordinates. Сам вызов записан как отдельная инструкция.

AST · строки 247–250

```
249 Вызывает LinesNotDerivables(Boundary, InDerivativeOrder, OutNotDerivableCoordinates)
```

<a id="sym-1276031"></a>

## UE::CADKernel::FSurface::IsSurfaceClosed

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Surfaces/Surface.h, строка 257 · function

```
void UE::CADKernel::FSurface::IsSurfaceClosed(bool & bOutClosedAlongU,bool & bOutClosedAlongV) const
```

AST · строки 257–261

```
259 Записывает в bOutClosedAlongU значение false
260 Записывает в bOutClosedAlongV значение false
```

<a id="sym-1276032"></a>

## UE::CADKernel::FSurface::PresampleIsoCircle

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Surfaces/Surface.h, строка 263 · function

```
void UE::CADKernel::FSurface::PresampleIsoCircle(const FSurfacicBoundary & InBoundaries,FCoordinateGrid & Coordinates,EIso Iso)
```

AST · строки 263–277

```
265 Объявляет — constexpr double SixOverPi = 6 / DOUBLE_PI;
266 Объявляет — double Delta = InBoundaries.Length(Iso);
267 Объявляет — int32 SampleCount = /*FMath::Max(3, */ (int32)(Delta * SixOverPi + 1)/*)*/;
268 Обновляет Delta операцией /= с SampleCount
270 Вызывает Coordinates[Iso].Empty(SampleCount + 1)
271 Объявляет — double Sample = InBoundaries[Iso].GetMin();
272 Цикл — for (int32 Index = 0; Index <= SampleCount; ++Index)
274   Вызывает Coordinates[Iso].Add(Sample)
275   Обновляет Sample операцией += с Delta
```

<a id="sym-1276033"></a>

## UE::CADKernel::FSurface::ComputeScaleAlongAxis

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Surfaces/Surface.h, строка 286 · function

```
double UE::CADKernel::FSurface::ComputeScaleAlongAxis(const FVector & InAxis,const FMatrixH & InMatrix,const FVector & InOrigin)
```

AST · строки 286–291

```
288 Объявляет — FVector Point = InMatrix.Multiply(InAxis);
289 Объявляет — double Length = FVector::Distance(InOrigin, Point);
290 Возвращает Length
```

<a id="sym-1276034"></a>

## UE::CADKernel::SurfaceUtilities::GetPoles

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Surfaces/SurfaceUtilities.h, строка 12 · prototype

```
TArray<TArray<FVector3f>> UE::CADKernel::SurfaceUtilities::GetPoles(const UE::CADKernel::FSurface & Surface)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274177)

<a id="sym-1276035"></a>

## UE::CADKernel::SurfaceUtilities::IsPlanar

Source/Runtime/Datasmith/CADKernel/Base/Public/Geo/Surfaces/SurfaceUtilities.h, строка 13 · prototype

```
bool UE::CADKernel::SurfaceUtilities::IsPlanar(const UE::CADKernel::FSurface & Surface)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274181)

<a id="sym-1276036"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Aabb.h, строка 17 · prototype

```
ENUM_CLASS_FLAGS(EAABBBoundary)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1276037"></a>

## UE::CADKernel::TAABB::TAABB

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Aabb.h, строка 30 · function

```
UE::CADKernel::TAABB::TAABB()
```

AST · строки 30–32

```
31 Пустое тело функции.
```

<a id="sym-1276038"></a>

## UE::CADKernel::TAABB::TAABB

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Aabb.h, строка 34 · function

```
UE::CADKernel::TAABB::TAABB(const PointType & InMinCorner,const PointType & InMaxCorner)
```

AST · строки 34–38

```
35 Инициализирует — : MinCorner(InMinCorner) , MaxCorner(InMaxCorner)
37 Пустое тело функции.
```

<a id="sym-1276039"></a>

## UE::CADKernel::operator <<

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Aabb.h, строка 40 · function

```
FArchive & UE::CADKernel::operator <<(FArchive & Ar,TAABB & AABB)
```

Границы Ctags · строки 40–45

```
42 Операция — Ar << AABB.MinCorner
43 Операция — Ar << AABB.MaxCorner
44 Возвращает Ar
```

<a id="sym-1276040"></a>

## UE::CADKernel::TAABB::IsValid

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Aabb.h, строка 47 · function

```
bool UE::CADKernel::TAABB::IsValid() const
```

AST · строки 47–57

```
49 Цикл — for (int32 Axis = 0; Axis < Dimension; Axis++)
51   Если (MinCorner[Axis] > MaxCorner[Axis])
53     Возвращает false
56 Возвращает true
```

<a id="sym-1276041"></a>

## UE::CADKernel::TAABB::Empty

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Aabb.h, строка 59 · function

```
void UE::CADKernel::TAABB::Empty()
```

AST · строки 59–61

```
60 Пустое тело функции.
```

<a id="sym-1276042"></a>

## UE::CADKernel::TAABB::Contains

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Aabb.h, строка 63 · function

```
bool UE::CADKernel::TAABB::Contains(const PointType & Point) const
```

AST · строки 63–73

```
65 Цикл — for (int32 Axis = 0; Axis < Dimension; Axis++)
67   Если ((Point[Axis] < MinCorner[Axis]) || (Point[Axis] > MaxCorner[Axis]))
69     Возвращает false
72 Возвращает true
```

<a id="sym-1276043"></a>

## UE::CADKernel::TAABB::SetMinSize

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Aabb.h, строка 75 · function

```
void UE::CADKernel::TAABB::SetMinSize(double MinSize)
```

AST · строки 75–87

```
77 Цикл — for (int32 Axis = 0; Axis < Dimension; Axis++)
79   Объявляет — double AxisSize = GetSize(Axis);
80   Если (AxisSize < MinSize)
82     Объявляет — double Offset = (MinSize - AxisSize) / 2;
83     Обновляет MinCorner[Axis] операцией -= с Offset
84     Обновляет MaxCorner[Axis] операцией += с Offset
```

<a id="sym-1276044"></a>

## UE::CADKernel::TAABB::GetMaxSize

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Aabb.h, строка 89 · function

```
double UE::CADKernel::TAABB::GetMaxSize() const
```

AST · строки 89–101

```
91 Объявляет — double MaxSideSize = 0;
92 Цикл — for (int32 Index = 0; Index < Dimension; Index++)
94   Объявляет — double Size = GetSize(Index);
95   Если (Size > MaxSideSize)
97     Записывает в MaxSideSize значение Size
100 Возвращает MaxSideSize
```

<a id="sym-1276045"></a>

## UE::CADKernel::TAABB::GetSize

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Aabb.h, строка 103 · function

```
double UE::CADKernel::TAABB::GetSize(int32 Axis) const
```

AST · строки 103–106

```
105 Возвращает MaxCorner[Axis] - MinCorner[Axis]
```

<a id="sym-1276046"></a>

## UE::CADKernel::TAABB::DiagonalLength

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Aabb.h, строка 108 · function

```
double UE::CADKernel::TAABB::DiagonalLength() const
```

Возвращает результат PointType::Distance с аргументами MaxCorner, MinCorner. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–111

```
110 Возвращает PointType::Distance(MaxCorner, MinCorner)
```

<a id="sym-1276047"></a>

## UE::CADKernel::TAABB::Diagonal

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Aabb.h, строка 113 · function

```
PointType UE::CADKernel::TAABB::Diagonal() const
```

AST · строки 113–116

```
115 Возвращает MaxCorner - MinCorner
```

<a id="sym-1276048"></a>

## UE::CADKernel::TAABB::Contains

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Aabb.h, строка 118 · function

```
bool UE::CADKernel::TAABB::Contains(const TAABB & Aabb) const
```

AST · строки 118–121

```
120 Возвращает IsValid() && Aabb.IsValid() && Contains(Aabb.MinCorner) && Contains(Aabb.MaxCorner)
```

<a id="sym-1276049"></a>

## UE::CADKernel::TAABB::GetMin

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Aabb.h, строка 123 · function

```
const PointType & UE::CADKernel::TAABB::GetMin() const
```

Границы Ctags · строки 123–126

```
125 Возвращает MinCorner
```

<a id="sym-1276050"></a>

## UE::CADKernel::TAABB::GetMax

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Aabb.h, строка 128 · function

```
const PointType & UE::CADKernel::TAABB::GetMax() const
```

Границы Ctags · строки 128–131

```
130 Возвращает MaxCorner
```

<a id="sym-1276051"></a>

## UE::CADKernel::TAABB::operator +=

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Aabb.h, строка 133 · function

```
TAABB & UE::CADKernel::TAABB::operator +=(const double * Point)
```

Границы Ctags · строки 133–147

```
135 Цикл — for (int32 Index = 0; Index < Dimension; Index++)
137   Если (Point[Index] < MinCorner[Index])
139     Записывает в MinCorner[Index] значение Point[Index]
141   Если (Point[Index] > MaxCorner[Index])
143     Записывает в MaxCorner[Index] значение Point[Index]
146 Возвращает *this
```

<a id="sym-1276052"></a>

## UE::CADKernel::TAABB::operator +=

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Aabb.h, строка 149 · function

```
TAABB & UE::CADKernel::TAABB::operator +=(const PointType & Point)
```

Границы Ctags · строки 149–163

```
151 Цикл — for (int32 Index = 0; Index < Dimension; Index++)
153   Если (Point[Index] < MinCorner[Index])
155     Записывает в MinCorner[Index] значение Point[Index]
157   Если (Point[Index] > MaxCorner[Index])
159     Записывает в MaxCorner[Index] значение Point[Index]
162 Возвращает *this
```

<a id="sym-1276053"></a>

## UE::CADKernel::TAABB::operator +=

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Aabb.h, строка 166 · function

```
TAABB & UE::CADKernel::TAABB::operator +=(const TArray<PointType> & Points)
```

Границы Ctags · строки 166–173

```
168 Перебор — for (const PointType& Point : Points)
170   Обновляет *this операцией += с Point
172 Возвращает *this
```

<a id="sym-1276054"></a>

## UE::CADKernel::TAABB::Offset

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Aabb.h, строка 176 · function

```
void UE::CADKernel::TAABB::Offset(double Offset)
```

AST · строки 176–183

```
178 Цикл — for (int32 Index = 0; Index < Dimension; Index++)
180   Обновляет MinCorner[Index] операцией -= с Offset
181   Обновляет MaxCorner[Index] операцией += с Offset
```

<a id="sym-1276055"></a>

## UE::CADKernel::TAABB::operator +=

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Aabb.h, строка 185 · function

```
TAABB & UE::CADKernel::TAABB::operator +=(const TAABB & aabb)
```

Границы Ctags · строки 185–190

```
187 Обновляет *this операцией += с aabb.MinCorner
188 Обновляет *this операцией += с aabb.MaxCorner
189 Возвращает *this
```

<a id="sym-1276056"></a>

## UE::CADKernel::TAABB::operator +

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Aabb.h, строка 192 · function

```
TAABB UE::CADKernel::TAABB::operator +(const PointType & Point) const
```

AST · строки 192–197

```
194 Объявляет — TAABB Other = *this;
195 Обновляет Other операцией += с Point
196 Возвращает Other
```

<a id="sym-1276057"></a>

## UE::CADKernel::TAABB::operator +

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Aabb.h, строка 200 · function

```
TAABB UE::CADKernel::TAABB::operator +(const TAABB & Aabb) const
```

AST · строки 200–205

```
202 Объявляет — TAABB Other = *this;
203 Обновляет Other операцией += с Aabb
204 Возвращает Other
```

<a id="sym-1276058"></a>

## UE::CADKernel::TAABB::TAABB

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Aabb.h, строка 209 · function

```
UE::CADKernel::TAABB::TAABB()
```

AST · строки 209–213

```
210 Инициализирует — : MinCorner(FVectorUtil::FarawayPoint2D) , MaxCorner(-FVectorUtil::FarawayPoint2D)
212 Пустое тело функции.
```

<a id="sym-1276059"></a>

## UE::CADKernel::TAABB::TAABB

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Aabb.h, строка 216 · function

```
UE::CADKernel::TAABB::TAABB()
```

AST · строки 216–220

```
217 Инициализирует — : MinCorner(FVectorUtil::FarawayPoint3D) , MaxCorner(-FVectorUtil::FarawayPoint3D)
219 Пустое тело функции.
```

<a id="sym-1276060"></a>

## UE::CADKernel::TAABB::Empty

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Aabb.h, строка 223 · function

```
void UE::CADKernel::TAABB::Empty()
```

AST · строки 223–227

```
225 Записывает в MinCorner значение FVectorUtil::FarawayPoint2D
226 Записывает в MaxCorner значение -FVectorUtil::FarawayPoint2D
```

<a id="sym-1276061"></a>

## UE::CADKernel::TAABB::Empty

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Aabb.h, строка 230 · function

```
void UE::CADKernel::TAABB::Empty()
```

AST · строки 230–234

```
232 Записывает в MinCorner значение FVectorUtil::FarawayPoint3D
233 Записывает в MaxCorner значение -FVectorUtil::FarawayPoint3D
```

<a id="sym-1276062"></a>

## UE::CADKernel::FAABB::FAABB

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Aabb.h, строка 241 · function

```
UE::CADKernel::FAABB::FAABB()
```

AST · строки 241–244

```
242 Инициализирует — : TAABB<FVector>()
243 Пустое тело функции.
```

<a id="sym-1276063"></a>

## UE::CADKernel::FAABB::FAABB

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Aabb.h, строка 246 · function

```
UE::CADKernel::FAABB::FAABB(const FVector & InMinCorner,const FVector & InMaxCorner)
```

AST · строки 246–249

```
247 Инициализирует — : TAABB<FVector>(InMinCorner, InMaxCorner)
248 Пустое тело функции.
```

<a id="sym-1276064"></a>

## UE::CADKernel::FAABB::GetCorner

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Aabb.h, строка 251 · function

```
FVector UE::CADKernel::FAABB::GetCorner(int32 Corner) const
```

Возвращает результат FVector с аргументами  Corner & EAABBBoundary::XMin ? MinCorner[0] : MaxCorner[0], Corner & EAABBBoundary::YMin ? MinCorner[1] : MaxCorner[1], Corner & EAABBBoundary::ZMin ? MinCorner[2] : MaxCorner[2] . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 251–258

```
253 Возвращает FVector( Corner & EAABBBoundary::XMin ? MinCorner[0] : MaxCorner[0], Corner & EAABBBoundary::YMin ? MinCorner[1] : MaxCorner[1], Corner & EAABBBoundary::ZMin ? MinCorner[2] : MaxCorner[2] )
```

<a id="sym-1276065"></a>

## UE::CADKernel::FAABB2D::FAABB2D

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Aabb.h, строка 264 · function

```
UE::CADKernel::FAABB2D::FAABB2D()
```

AST · строки 264–267

```
265 Инициализирует — : TAABB<FVector2d, 2>()
266 Пустое тело функции.
```

<a id="sym-1276066"></a>

## UE::CADKernel::FAABB2D::FAABB2D

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Aabb.h, строка 269 · function

```
UE::CADKernel::FAABB2D::FAABB2D(const FVector & InMinCorner,const FVector & InMaxCorner)
```

AST · строки 269–272

```
270 Инициализирует — : TAABB<FVector2d, 2>(FVector2d(InMinCorner.X, InMinCorner.Y), FVector2d(InMaxCorner.X, InMaxCorner.Y))
271 Пустое тело функции.
```

<a id="sym-1276067"></a>

## UE::CADKernel::FAABB2D::GetCorner

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Aabb.h, строка 274 · function

```
FVector2d UE::CADKernel::FAABB2D::GetCorner(int32 CornerIndex) const
```

Возвращает результат FVector2d с аргументами  CornerIndex & EAABBBoundary::XMin ? MinCorner[0] : MaxCorner[0], CornerIndex & EAABBBoundary::YMin ? MinCorner[1] : MaxCorner[1] . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 274–280

```
276 Возвращает FVector2d( CornerIndex & EAABBBoundary::XMin ? MinCorner[0] : MaxCorner[0], CornerIndex & EAABBBoundary::YMin ? MinCorner[1] : MaxCorner[1] )
```

<a id="sym-1276068"></a>

## UE::CADKernel::BSpline::Bernstein

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/BSpline.h, строка 27 · prototype

```
void UE::CADKernel::BSpline::Bernstein(int32 Degree,double InCoordinateU,double * BernsteinValuesAtU,double * BernsteinGradientsAtU,double * BernsteinLaplaciansAtU)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274228)

Комментарий исходника

```
Compute the values of Bernstein polynomial
```

<a id="sym-1276069"></a>

## UE::CADKernel::BSpline::FindNotDerivableParameters

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/BSpline.h, строка 29 · prototype

```
void UE::CADKernel::BSpline::FindNotDerivableParameters(const FNURBSCurve &,int32 InDerivativeOrder,const FLinearBoundary & Boundary,TArray<double> & OutNotDerivableParameters)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274249)

<a id="sym-1276070"></a>

## UE::CADKernel::BSpline::FindNotDerivableParameters

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/BSpline.h, строка 30 · prototype

```
void UE::CADKernel::BSpline::FindNotDerivableParameters(const FNURBSSurface &,int32 InDerivativeOrder,const FSurfacicBoundary & Boundary,FCoordinateGrid & OutNotDerivableParameters)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274250)

<a id="sym-1276071"></a>

## UE::CADKernel::BSpline::Evaluate2DPoint

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/BSpline.h, строка 32 · prototype

```
void UE::CADKernel::BSpline::Evaluate2DPoint(const FNURBSCurve &,double Coordinate,FCurvePoint2D & OutPoint,int32 DerivativeOrder)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274234)

<a id="sym-1276072"></a>

## UE::CADKernel::BSpline::EvaluatePoint

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/BSpline.h, строка 33 · prototype

```
void UE::CADKernel::BSpline::EvaluatePoint(const FNURBSCurve &,double Coordinate,FCurvePoint & OutPoint,int32 DerivativeOrder)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274233)

<a id="sym-1276073"></a>

## UE::CADKernel::BSpline::EvaluatePoint

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/BSpline.h, строка 35 · prototype

```
void UE::CADKernel::BSpline::EvaluatePoint(const FNURBSSurface &,const FVector2d & InPoint2D,FSurfacicPoint & OutPoint3D,int32 InDerivativeOrder)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274236)

<a id="sym-1276074"></a>

## UE::CADKernel::BSpline::EvaluatePointGrid

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/BSpline.h, строка 36 · prototype

```
void UE::CADKernel::BSpline::EvaluatePointGrid(const FNURBSSurface &,const FCoordinateGrid & Coords,FSurfacicSampling & OutPoints,bool bComputeNormals)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274237)

<a id="sym-1276075"></a>

## UE::CADKernel::BSpline::DuplicateNurbsCurveWithHigherDegree

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/BSpline.h, строка 38 · prototype

```
TSharedPtr<FNURBSCurve> UE::CADKernel::BSpline::DuplicateNurbsCurveWithHigherDegree(int32 degre,const FNURBSCurve & InCurve)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274235)

<a id="sym-1276076"></a>

## UE::CADKernel::FLinearBoundary::FLinearBoundary

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Boundary.h, строка 26 · function

```
UE::CADKernel::FLinearBoundary::FLinearBoundary()
```

AST · строки 26–30

```
28 Записывает в Min значение 0.
29 Записывает в Max значение 1.
```

<a id="sym-1276077"></a>

## UE::CADKernel::FLinearBoundary::FLinearBoundary

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Boundary.h, строка 32 · function

```
UE::CADKernel::FLinearBoundary::FLinearBoundary(const FLinearBoundary & Boundary)
```

AST · строки 32–36

```
33 Инициализирует — : Min(Boundary.Min) , Max(Boundary.Max)
35 Пустое тело функции.
```

<a id="sym-1276078"></a>

## UE::CADKernel::FLinearBoundary::FLinearBoundary

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Boundary.h, строка 38 · function

```
UE::CADKernel::FLinearBoundary::FLinearBoundary(const double UMin,const double UMax)
```

Передаёт управление Set с аргументами UMin, UMax. Сам вызов записан как отдельная инструкция.

AST · строки 38–41

```
40 Вызывает Set(UMin, UMax)
```

<a id="sym-1276079"></a>

## UE::CADKernel::FLinearBoundary::FLinearBoundary

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Boundary.h, строка 43 · function

```
UE::CADKernel::FLinearBoundary::FLinearBoundary(const FLinearBoundary & Boundary,const double OffsetTolerance)
```

AST · строки 43–47

```
44 Инициализирует — : Min(Boundary.Min - OffsetTolerance) , Max(Boundary.Max + OffsetTolerance)
46 Пустое тело функции.
```

<a id="sym-1276080"></a>

## UE::CADKernel::FLinearBoundary::FLinearBoundary

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Boundary.h, строка 49 · function

```
UE::CADKernel::FLinearBoundary::FLinearBoundary(const double UMin,const double UMax,const double OffsetTolerance)
```

AST · строки 49–53

```
51 Вызывает Set(UMin, UMax)
52 Вызывает Offset(OffsetTolerance)
```

<a id="sym-1276081"></a>

## UE::CADKernel::operator <<

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Boundary.h, строка 55 · function

```
FArchive & UE::CADKernel::operator <<(FArchive & Ar,FLinearBoundary & Boundary)
```

Границы Ctags · строки 55–59

```
57 Вызывает Ar.Serialize(&Boundary, sizeof(FLinearBoundary))
58 Возвращает Ar
```

<a id="sym-1276082"></a>

## UE::CADKernel::FLinearBoundary::GetMin

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Boundary.h, строка 61 · function

```
double UE::CADKernel::FLinearBoundary::GetMin() const
```

AST · строки 61–64

```
63 Возвращает Min
```

<a id="sym-1276083"></a>

## UE::CADKernel::FLinearBoundary::GetMax

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Boundary.h, строка 66 · function

```
double UE::CADKernel::FLinearBoundary::GetMax() const
```

AST · строки 66–69

```
68 Возвращает Max
```

<a id="sym-1276084"></a>

## UE::CADKernel::FLinearBoundary::GetAt

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Boundary.h, строка 71 · function

```
double UE::CADKernel::FLinearBoundary::GetAt(const double Coordinate) const
```

AST · строки 71–74

```
73 Возвращает Min + (Max - Min) * Coordinate
```

<a id="sym-1276085"></a>

## UE::CADKernel::FLinearBoundary::GetMiddle

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Boundary.h, строка 76 · function

```
double UE::CADKernel::FLinearBoundary::GetMiddle() const
```

AST · строки 76–79

```
78 Возвращает (Min + Max) * 0.5
```

<a id="sym-1276086"></a>

## UE::CADKernel::FLinearBoundary::Size

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Boundary.h, строка 81 · function

```
double UE::CADKernel::FLinearBoundary::Size() const
```

AST · строки 81–81

```
81 Возвращает Max - Min
```

<a id="sym-1276087"></a>

## UE::CADKernel::FLinearBoundary::SetMin

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Boundary.h, строка 83 · function

```
void UE::CADKernel::FLinearBoundary::SetMin(const double Coordinates)
```

Передаёт управление FMath::GetMinMax с аргументами Coordinates, Max, Min, Max. Сам вызов записан как отдельная инструкция.

AST · строки 83–86

```
85 Вызывает FMath::GetMinMax(Coordinates, Max, Min, Max)
```

<a id="sym-1276088"></a>

## UE::CADKernel::FLinearBoundary::SetMax

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Boundary.h, строка 88 · function

```
void UE::CADKernel::FLinearBoundary::SetMax(const double Coordinates)
```

Передаёт управление FMath::GetMinMax с аргументами Min, Coordinates, Min, Max. Сам вызов записан как отдельная инструкция.

AST · строки 88–91

```
90 Вызывает FMath::GetMinMax(Min, Coordinates, Min, Max)
```

<a id="sym-1276089"></a>

## UE::CADKernel::FLinearBoundary::Set

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Boundary.h, строка 93 · function

```
void UE::CADKernel::FLinearBoundary::Set(const double InUMin=0.,const double InUMax=1.)
```

Передаёт управление FMath::GetMinMax с аргументами InUMin, InUMax, Min, Max. Сам вызов записан как отдельная инструкция.

AST · строки 93–96

```
95 Вызывает FMath::GetMinMax(InUMin, InUMax, Min, Max)
```

<a id="sym-1276090"></a>

## UE::CADKernel::FLinearBoundary::Set

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Boundary.h, строка 101 · function

```
void UE::CADKernel::FLinearBoundary::Set(const TArray<double> & Coordinates)
```

AST · строки 101–108

```
103 Вызывает Init()
104 Перебор — for (const double& Coordinate : Coordinates)
106   Вызывает ExtendTo(Coordinate)
```

<a id="sym-1276091"></a>

## UE::CADKernel::FLinearBoundary::IsValid

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Boundary.h, строка 111 · function

```
bool UE::CADKernel::FLinearBoundary::IsValid() const
```

Результат определяет оператор <= для левого операнда Min и правого операнда Max.

AST · строки 111–114

```
113 Возвращает Min <= Max
```

<a id="sym-1276092"></a>

## UE::CADKernel::FLinearBoundary::Contains

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Boundary.h, строка 116 · function

```
bool UE::CADKernel::FLinearBoundary::Contains(const double Coordinate) const
```

AST · строки 116–119

```
118 Возвращает RealCompare(Coordinate, Min) >= 0 && RealCompare(Coordinate, Max) <= 0
```

<a id="sym-1276093"></a>

## UE::CADKernel::FLinearBoundary::Length

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Boundary.h, строка 121 · function

```
double UE::CADKernel::FLinearBoundary::Length() const
```

AST · строки 121–124

```
123 Возвращает GetMax() - GetMin()
```

<a id="sym-1276094"></a>

## UE::CADKernel::FLinearBoundary::IsDegenerated

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Boundary.h, строка 129 · function

```
bool UE::CADKernel::FLinearBoundary::IsDegenerated() const
```

AST · строки 129–133

```
131 Объявляет — double DeltaU = (Max - Min);
132 Возвращает (DeltaU < DOUBLE_SMALL_NUMBER)
```

<a id="sym-1276095"></a>

## UE::CADKernel::FLinearBoundary::ComputeMinimalTolerance

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Boundary.h, строка 141 · function

```
double UE::CADKernel::FLinearBoundary::ComputeMinimalTolerance() const
```

AST · строки 141–144

```
143 Возвращает Length() * MINIMAL_UNIT_LINEAR_TOLERANCE
```

<a id="sym-1276096"></a>

## UE::CADKernel::FLinearBoundary::MoveInsideIfNot

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Boundary.h, строка 149 · function

```
void UE::CADKernel::FLinearBoundary::MoveInsideIfNot(double & Coordinate,const double Tolerance=DOUBLE_SMALL_NUMBER) const
```

AST · строки 149–159

```
151 Если (Coordinate <= Min)
153   Записывает в Coordinate значение Min + Tolerance
155 Иначе
155   Если (Coordinate >= Max)
157     Записывает в Coordinate значение Max - Tolerance
```

<a id="sym-1276097"></a>

## UE::CADKernel::FLinearBoundary::Offset

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Boundary.h, строка 161 · function

```
void UE::CADKernel::FLinearBoundary::Offset(const double Tolerance=DOUBLE_SMALL_NUMBER)
```

AST · строки 161–165

```
163 Обновляет Min операцией -= с Tolerance
164 Обновляет Max операцией += с Tolerance
```

<a id="sym-1276098"></a>

## UE::CADKernel::FLinearBoundary::Init

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Boundary.h, строка 170 · function

```
void UE::CADKernel::FLinearBoundary::Init()
```

AST · строки 170–174

```
172 Записывает в Min значение HUGE_VALUE
173 Записывает в Max значение -HUGE_VALUE
```

<a id="sym-1276099"></a>

## UE::CADKernel::FLinearBoundary::ExtendTo

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Boundary.h, строка 176 · function

```
void UE::CADKernel::FLinearBoundary::ExtendTo(double MinCoordinate,double MaxCoordinate)
```

AST · строки 176–181

```
178 Вызывает FMath::GetMinMax(MinCoordinate, MaxCoordinate)
179 Записывает в Min значение FMath::Min(Min, MinCoordinate)
180 Записывает в Max значение FMath::Max(Max, MaxCoordinate)
```

<a id="sym-1276100"></a>

## UE::CADKernel::FLinearBoundary::TrimAt

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Boundary.h, строка 183 · function

```
void UE::CADKernel::FLinearBoundary::TrimAt(const FLinearBoundary & MaxBound)
```

AST · строки 183–193

```
185 Если (Max < MaxBound.Min || Min > MaxBound.Max)
187   Записывает в *this значение MaxBound
188   Завершает вызов без значения
191 Записывает в Min значение FMath::Max(Min, MaxBound.Min)
192 Записывает в Max значение FMath::Min(Max, MaxBound.Max)
```

<a id="sym-1276101"></a>

## UE::CADKernel::FLinearBoundary::ExtendTo

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Boundary.h, строка 195 · function

```
void UE::CADKernel::FLinearBoundary::ExtendTo(const FLinearBoundary & MaxBound)
```

AST · строки 195–199

```
197 Записывает в Min значение FMath::Min(Min, MaxBound.Min)
198 Записывает в Max значение FMath::Max(Max, MaxBound.Max)
```

<a id="sym-1276102"></a>

## UE::CADKernel::FLinearBoundary::ExtendTo

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Boundary.h, строка 201 · function

```
void UE::CADKernel::FLinearBoundary::ExtendTo(const double Coordinate)
```

AST · строки 201–212

```
203 Если (Coordinate < Min)
205   Записывает в Min значение Coordinate
208 Если (Coordinate > Max)
210   Записывает в Max значение Coordinate
```

<a id="sym-1276103"></a>

## UE::CADKernel::FLinearBoundary::RestrictTo

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Boundary.h, строка 214 · function

```
void UE::CADKernel::FLinearBoundary::RestrictTo(const FLinearBoundary & MaxBound)
```

AST · строки 214–224

```
216 Если (MaxBound.Min > Min)
218   Записывает в Min значение MaxBound.Min
220 Если (MaxBound.Max < Max)
222   Записывает в Max значение MaxBound.Max
```

<a id="sym-1276104"></a>

## UE::CADKernel::FLinearBoundary::WidenIfDegenerated

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Boundary.h, строка 229 · function

```
void UE::CADKernel::FLinearBoundary::WidenIfDegenerated()
```

AST · строки 229–236

```
231 Если (FMath::IsNearlyEqual(Min, Max))
233   Обновляет Min операцией -= с DOUBLE_SMALL_NUMBER
234   Обновляет Max операцией += с DOUBLE_SMALL_NUMBER
```

<a id="sym-1276105"></a>

## UE::CADKernel::FLinearBoundary::operator =

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Boundary.h, строка 238 · function

```
FLinearBoundary & UE::CADKernel::FLinearBoundary::operator =(const FLinearBoundary & InBounds)
```

Границы Ctags · строки 238–243

```
240 Записывает в Min значение InBounds.Min
241 Записывает в Max значение InBounds.Max
242 Возвращает *this
```

<a id="sym-1276106"></a>

## UE::CADKernel::FSurfacicBoundary::FSurfacicBoundary

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Boundary.h, строка 256 · prototype

```
UE::CADKernel::FSurfacicBoundary::FSurfacicBoundary()
```

Явное объявление · строки 256–256

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1276107"></a>

## UE::CADKernel::FSurfacicBoundary::FSurfacicBoundary

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Boundary.h, строка 258 · function

```
UE::CADKernel::FSurfacicBoundary::FSurfacicBoundary(const double InUMin,const double InUMax,const double InVMin,const double InVMax)
```

AST · строки 258–262

```
260 Вызывает UVBoundaries[EIso::IsoU].Set(InUMin, InUMax)
261 Вызывает UVBoundaries[EIso::IsoV].Set(InVMin, InVMax)
```

<a id="sym-1276108"></a>

## UE::CADKernel::FSurfacicBoundary::FSurfacicBoundary

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Boundary.h, строка 264 · function

```
UE::CADKernel::FSurfacicBoundary::FSurfacicBoundary(const double InUMin,const double InUMax,const double InVMin,const double InVMax,const double OffsetTolerance)
```

AST · строки 264–269

```
266 Вызывает UVBoundaries[EIso::IsoU].Set(InUMin, InUMax)
267 Вызывает UVBoundaries[EIso::IsoV].Set(InVMin, InVMax)
268 Вызывает Offset(OffsetTolerance)
```

<a id="sym-1276109"></a>

## UE::CADKernel::FSurfacicBoundary::FSurfacicBoundary

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Boundary.h, строка 271 · function

```
UE::CADKernel::FSurfacicBoundary::FSurfacicBoundary(const FVector2d & Point1,const FVector2d & Point2)
```

Передаёт управление Set с аргументами Point1, Point2. Сам вызов записан как отдельная инструкция.

AST · строки 271–274

```
273 Вызывает Set(Point1, Point2)
```

<a id="sym-1276110"></a>

## UE::CADKernel::FSurfacicBoundary::FSurfacicBoundary

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Boundary.h, строка 276 · function

```
UE::CADKernel::FSurfacicBoundary::FSurfacicBoundary(const FVector2d & Point1,const FVector2d & Point2,const double OffsetTolerance)
```

AST · строки 276–280

```
278 Вызывает Set(Point1, Point2)
279 Вызывает Offset(OffsetTolerance)
```

<a id="sym-1276111"></a>

## UE::CADKernel::FSurfacicBoundary::Set

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Boundary.h, строка 282 · function

```
void UE::CADKernel::FSurfacicBoundary::Set(const FVector2d & Point1,const FVector2d & Point2)
```

AST · строки 282–286

```
284 Вызывает UVBoundaries[EIso::IsoU].Set(Point1.X, Point2.X)
285 Вызывает UVBoundaries[EIso::IsoV].Set(Point1.Y, Point2.Y)
```

<a id="sym-1276112"></a>

## UE::CADKernel::operator <<

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Boundary.h, строка 288 · function

```
FArchive & UE::CADKernel::operator <<(FArchive & Ar,FSurfacicBoundary & Boundary)
```

Границы Ctags · строки 288–293

```
290 Операция — Ar << Boundary[EIso::IsoU]
291 Операция — Ar << Boundary[EIso::IsoV]
292 Возвращает Ar
```

<a id="sym-1276113"></a>

## UE::CADKernel::FSurfacicBoundary::Set

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Boundary.h, строка 295 · function

```
void UE::CADKernel::FSurfacicBoundary::Set(const FLinearBoundary & BoundU,const FLinearBoundary & BoundV)
```

AST · строки 295–299

```
297 Записывает в UVBoundaries[EIso::IsoU] значение BoundU
298 Записывает в UVBoundaries[EIso::IsoV] значение BoundV
```

<a id="sym-1276114"></a>

## UE::CADKernel::FSurfacicBoundary::Set

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Boundary.h, строка 301 · function

```
void UE::CADKernel::FSurfacicBoundary::Set(const double InUMin,const double InUMax,const double InVMin,const double InVMax)
```

AST · строки 301–305

```
303 Вызывает UVBoundaries[EIso::IsoU].Set(InUMin, InUMax)
304 Вызывает UVBoundaries[EIso::IsoV].Set(InVMin, InVMax)
```

<a id="sym-1276115"></a>

## UE::CADKernel::FSurfacicBoundary::Set

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Boundary.h, строка 307 · function

```
void UE::CADKernel::FSurfacicBoundary::Set()
```

AST · строки 307–311

```
309 Вызывает UVBoundaries[EIso::IsoU].Set()
310 Вызывает UVBoundaries[EIso::IsoV].Set()
```

<a id="sym-1276116"></a>

## UE::CADKernel::FSurfacicBoundary::Set

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Boundary.h, строка 316 · function

```
void UE::CADKernel::FSurfacicBoundary::Set(const TArray<FVector2d> & Points)
```

AST · строки 316–323

```
318 Вызывает Init()
319 Перебор — for (const FVector2d& Point : Points)
321   Вызывает ExtendTo(Point)
```

<a id="sym-1276117"></a>

## UE::CADKernel::FSurfacicBoundary::Get

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Boundary.h, строка 325 · function

```
const FLinearBoundary & UE::CADKernel::FSurfacicBoundary::Get(EIso Type) const
```

Возвращает результат индексирования UVBoundaries значением Type. Проверка допустимости индекса внутри оператора [] зависит от типа UVBoundaries.

Границы Ctags · строки 325–328

```
327 Возвращает UVBoundaries[Type]
```

<a id="sym-1276118"></a>

## UE::CADKernel::FSurfacicBoundary::IsValid

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Boundary.h, строка 330 · function

```
bool UE::CADKernel::FSurfacicBoundary::IsValid() const
```

AST · строки 330–333

```
332 Возвращает UVBoundaries[EIso::IsoU].IsValid() && UVBoundaries[EIso::IsoV].IsValid()
```

<a id="sym-1276119"></a>

## UE::CADKernel::FSurfacicBoundary::IsDegenerated

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Boundary.h, строка 338 · function

```
bool UE::CADKernel::FSurfacicBoundary::IsDegenerated() const
```

AST · строки 338–341

```
340 Возвращает UVBoundaries[EIso::IsoU].IsDegenerated() || UVBoundaries[EIso::IsoV].IsDegenerated()
```

<a id="sym-1276120"></a>

## UE::CADKernel::FSurfacicBoundary::IsInside

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Boundary.h, строка 343 · function

```
ESituation UE::CADKernel::FSurfacicBoundary::IsInside(const FSurfacicBoundary & OtherBoundary,const FSurfacicTolerance & Tolerance2D)
```

AST · строки 343–373

```
345 Объявляет — int32 Inside = 0;
346 Объявляет — int32 Outside = 0;
347 Объявляет — TFunction<void(double, double, double)> CheckInside = [&](double LeftSide, double RigthSide, double Tolerance) { if (LeftSide + Tolerance < RigthSide) { Inside++; } else if (RigthSide + Tolerance < LeftSide) { Outside++; } };
359 Вызывает CheckInside(OtherBoundary[EIso::IsoU].GetMin(), UVBoundaries[EIso::IsoU].GetMin(), Tolerance2D[EIso::IsoU])
360 Вызывает CheckInside(OtherBoundary[EIso::IsoV].GetMin(), UVBoundaries[EIso::IsoV].GetMin(), Tolerance2D[EIso::IsoV])
361 Вызывает CheckInside(UVBoundaries[EIso::IsoU].GetMax(), OtherBoundary[EIso::IsoU].GetMax(), Tolerance2D[EIso::IsoU])
362 Вызывает CheckInside(UVBoundaries[EIso::IsoV].GetMax(), OtherBoundary[EIso::IsoV].GetMax(), Tolerance2D[EIso::IsoV])
364 Если (Inside > 2)
366   Возвращает ESituation::Inside
368 Если (Outside > 2)
370   Возвращает ESituation::Outside
372 Возвращает ESituation::Undefined
```

<a id="sym-1276121"></a>

## UE::CADKernel::FSurfacicBoundary::IsInside::__anonca73ad090102

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Boundary.h, строка 348 · function

```
UE::CADKernel::FSurfacicBoundary::IsInside::__anonca73ad090102(double LeftSide, double RigthSide, double Tolerance)
```

Лямбда AST · строки 348–357

```
347 Захват лямбды — [&]
349 Если (LeftSide + Tolerance < RigthSide)
351   Операция — Inside++
353 Иначе
353   Если (RigthSide + Tolerance < LeftSide)
355     Операция — Outside++
```

<a id="sym-1276122"></a>

## UE::CADKernel::FSurfacicBoundary::Init

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Boundary.h, строка 378 · function

```
void UE::CADKernel::FSurfacicBoundary::Init()
```

AST · строки 378–382

```
380 Вызывает UVBoundaries[EIso::IsoU].Init()
381 Вызывает UVBoundaries[EIso::IsoV].Init()
```

<a id="sym-1276123"></a>

## UE::CADKernel::FSurfacicBoundary::TrimAt

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Boundary.h, строка 384 · function

```
void UE::CADKernel::FSurfacicBoundary::TrimAt(const FSurfacicBoundary & MaxLimit)
```

AST · строки 384–388

```
386 Вызывает UVBoundaries[EIso::IsoU].TrimAt(MaxLimit[EIso::IsoU])
387 Вызывает UVBoundaries[EIso::IsoV].TrimAt(MaxLimit[EIso::IsoV])
```

<a id="sym-1276124"></a>

## UE::CADKernel::FSurfacicBoundary::ExtendTo

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Boundary.h, строка 390 · function

```
void UE::CADKernel::FSurfacicBoundary::ExtendTo(const FSurfacicBoundary & MaxLimit)
```

AST · строки 390–394

```
392 Вызывает UVBoundaries[EIso::IsoU].ExtendTo(MaxLimit[EIso::IsoU])
393 Вызывает UVBoundaries[EIso::IsoV].ExtendTo(MaxLimit[EIso::IsoV])
```

<a id="sym-1276125"></a>

## UE::CADKernel::FSurfacicBoundary::ExtendTo

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Boundary.h, строка 396 · function

```
void UE::CADKernel::FSurfacicBoundary::ExtendTo(const FVector2d & Point)
```

AST · строки 396–400

```
398 Вызывает UVBoundaries[EIso::IsoU].ExtendTo(Point.X)
399 Вызывает UVBoundaries[EIso::IsoV].ExtendTo(Point.Y)
```

<a id="sym-1276126"></a>

## UE::CADKernel::FSurfacicBoundary::ExtendTo

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Boundary.h, строка 402 · function

```
void UE::CADKernel::FSurfacicBoundary::ExtendTo(const FVector & Point)
```

AST · строки 402–406

```
404 Вызывает UVBoundaries[EIso::IsoU].ExtendTo(Point.X)
405 Вызывает UVBoundaries[EIso::IsoV].ExtendTo(Point.Y)
```

<a id="sym-1276127"></a>

## UE::CADKernel::FSurfacicBoundary::RestrictTo

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Boundary.h, строка 408 · function

```
void UE::CADKernel::FSurfacicBoundary::RestrictTo(const FSurfacicBoundary & MaxBound)
```

AST · строки 408–412

```
410 Вызывает UVBoundaries[EIso::IsoU].RestrictTo(MaxBound.UVBoundaries[EIso::IsoU])
411 Вызывает UVBoundaries[EIso::IsoV].RestrictTo(MaxBound.UVBoundaries[EIso::IsoV])
```

<a id="sym-1276128"></a>

## UE::CADKernel::FSurfacicBoundary::WidenIfDegenerated

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Boundary.h, строка 417 · function

```
void UE::CADKernel::FSurfacicBoundary::WidenIfDegenerated()
```

AST · строки 417–421

```
419 Вызывает UVBoundaries[EIso::IsoU].WidenIfDegenerated()
420 Вызывает UVBoundaries[EIso::IsoV].WidenIfDegenerated()
```

<a id="sym-1276129"></a>

## UE::CADKernel::FSurfacicBoundary::MoveInsideIfNot

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Boundary.h, строка 426 · function

```
void UE::CADKernel::FSurfacicBoundary::MoveInsideIfNot(FVector & Point,const double Tolerance=DOUBLE_SMALL_NUMBER) const
```

AST · строки 426–430

```
428 Вызывает UVBoundaries[EIso::IsoU].MoveInsideIfNot(Point.X, Tolerance)
429 Вызывает UVBoundaries[EIso::IsoV].MoveInsideIfNot(Point.Y, Tolerance)
```

<a id="sym-1276130"></a>

## UE::CADKernel::FSurfacicBoundary::MoveInsideIfNot

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Boundary.h, строка 435 · function

```
void UE::CADKernel::FSurfacicBoundary::MoveInsideIfNot(FVector2d & Point,const double Tolerance=DOUBLE_SMALL_NUMBER) const
```

AST · строки 435–439

```
437 Вызывает UVBoundaries[EIso::IsoU].MoveInsideIfNot(Point.X, Tolerance)
438 Вызывает UVBoundaries[EIso::IsoV].MoveInsideIfNot(Point.Y, Tolerance)
```

<a id="sym-1276131"></a>

## UE::CADKernel::FSurfacicBoundary::Length

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Boundary.h, строка 441 · function

```
double UE::CADKernel::FSurfacicBoundary::Length(const EIso & Iso) const
```

AST · строки 441–444

```
443 Возвращает UVBoundaries[Iso].Length()
```

<a id="sym-1276132"></a>

## UE::CADKernel::FSurfacicBoundary::operator []

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Boundary.h, строка 446 · function

```
const FLinearBoundary & UE::CADKernel::FSurfacicBoundary::operator [](const EIso & Iso) const
```

Возвращает результат индексирования UVBoundaries значением Iso. Проверка допустимости индекса внутри оператора [] зависит от типа UVBoundaries.

Границы Ctags · строки 446–449

```
448 Возвращает UVBoundaries[Iso]
```

<a id="sym-1276133"></a>

## UE::CADKernel::FSurfacicBoundary::operator []

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Boundary.h, строка 451 · function

```
FLinearBoundary & UE::CADKernel::FSurfacicBoundary::operator [](const EIso & Iso)
```

Возвращает результат индексирования UVBoundaries значением Iso. Проверка допустимости индекса внутри оператора [] зависит от типа UVBoundaries.

Границы Ctags · строки 451–454

```
453 Возвращает UVBoundaries[Iso]
```

<a id="sym-1276134"></a>

## UE::CADKernel::FSurfacicBoundary::Offset

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Boundary.h, строка 456 · function

```
void UE::CADKernel::FSurfacicBoundary::Offset(const double Tolerance=DOUBLE_SMALL_NUMBER)
```

AST · строки 456–460

```
458 Вызывает UVBoundaries[EIso::IsoU].Offset(Tolerance)
459 Вызывает UVBoundaries[EIso::IsoV].Offset(Tolerance)
```

<a id="sym-1276135"></a>

## UE::CADKernel::FSurfaceCurvature::operator []

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Curvature.h, строка 19 · function

```
const FIsoCurvature & UE::CADKernel::FSurfaceCurvature::operator [](const EIso & Iso) const
```

Возвращает результат индексирования Curvatures значением Iso. Проверка допустимости индекса внутри оператора [] зависит от типа Curvatures.

Границы Ctags · строки 19–22

```
21 Возвращает Curvatures[Iso]
```

<a id="sym-1276136"></a>

## UE::CADKernel::FSurfaceCurvature::operator []

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Curvature.h, строка 24 · function

```
FIsoCurvature & UE::CADKernel::FSurfaceCurvature::operator [](const EIso & Iso)
```

Возвращает результат индексирования Curvatures значением Iso. Проверка допустимости индекса внутри оператора [] зависит от типа Curvatures.

Границы Ctags · строки 24–27

```
26 Возвращает Curvatures[Iso]
```

<a id="sym-1276137"></a>

## UE::CADKernel::IntersectionTool::SetTolerance

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Geometry.h, строка 24 · prototype

```
void UE::CADKernel::IntersectionTool::SetTolerance(const double Tolerance)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274263)

<a id="sym-1276138"></a>

## UE::CADKernel::ComputeCircumCircleCenter

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Geometry.h, строка 32 · function

```
FVector2d UE::CADKernel::ComputeCircumCircleCenter(const FVector2d & InPoint0,const FVector2d & InPoint1,const FVector2d & InPoint2)
```

AST · строки 32–52

```
34 Объявляет — FVector2d Segment_P0_P1 = InPoint1 - InPoint0;
35 Объявляет — FVector2d Segment_P0_P2 = InPoint2 - InPoint0;
38 Объявляет — double D = 2. * Segment_P0_P1 ^ Segment_P0_P2;
39 Если (FMath::IsNearlyZero(D, SMALL_NUMBER_SQUARE))
41   Возвращает FVector2d::ZeroVector
46 Объявляет — double SquareNormB = Segment_P0_P1.SquaredLength();
47 Объявляет — double SquareNormC = Segment_P0_P2.SquaredLength();
48 Объявляет — double CenterU = (SquareNormB * Segment_P0_P2.Y - SquareNormC * Segment_P0_P1.Y) / D;
49 Объявляет — double CenterV = (SquareNormC * Segment_P0_P1.X - SquareNormB * Segment_P0_P2.X) / D;
51 Возвращает FVector2d(CenterU, CenterV) + InPoint0
```

<a id="sym-1276139"></a>

## UE::CADKernel::ComputeCircumCircleCenter

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Geometry.h, строка 54 · function

```
FVector UE::CADKernel::ComputeCircumCircleCenter(const FVector & Point0,const FVector & Point1,const FVector & Point2)
```

AST · строки 54–85

```
56 Объявляет — FVector Test = Point1 - Point0;
57 Объявляет — FVector AxisZ = (Point1 - Point0) ^ (Point2 - Point0);
58 Вызывает AxisZ.Normalize()
60 Объявляет — FVector AxisX = Point1 - Point0;
61 Вызывает AxisX.Normalize()
62 Объявляет — FVector AxisY = AxisZ ^ AxisX;
64 Объявляет — FMatrixH Matrix(Point0, AxisX, AxisY, AxisZ);
65 Объявляет — FMatrixH MatrixInverse = Matrix;
66 Вызывает MatrixInverse.Inverse()
68 Объявляет — FVector2d D2Point1 = FVectorUtil::FromVector(MatrixInverse * Point1);
69 Объявляет — FVector2d D2Point2 = FVectorUtil::FromVector(MatrixInverse * Point2);
71 Объявляет — double D = 2. * D2Point1 ^ D2Point2;
72 Если (FMath::IsNearlyZero(D, SMALL_NUMBER_SQUARE))
74   Возвращает FVector::ZeroVector
77 Объявляет — double SquareNormB = D2Point1.SquaredLength();
78 Объявляет — double SquareNormC = D2Point2.SquaredLength();
80 Объявляет — double CenterU = (SquareNormB * D2Point2.Y - SquareNormC * D2Point1.Y) / D;
81 Объявляет — double CenterV = (SquareNormC * D2Point1.X - SquareNormB * D2Point2.X) / D;
83 Объявляет — FVector Center2D(CenterU, CenterV, 0);
84 Возвращает Matrix * Center2D
```

<a id="sym-1276140"></a>

## UE::CADKernel::ComputeCircumCircleCenterAndSquareRadius

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Geometry.h, строка 88 · function

```
FVector2d UE::CADKernel::ComputeCircumCircleCenterAndSquareRadius(const FVector2d & InPoint0,const FVector2d & InPoint1,const FVector2d & InPoint2,double & OutSquareRadius)
```

AST · строки 88–109

```
90 Объявляет — FVector2d Segment_P0_P1 = InPoint1 - InPoint0;
91 Объявляет — FVector2d Segment_P0_P2 = InPoint2 - InPoint0;
93 Объявляет — double D = 2. * Segment_P0_P1 ^ Segment_P0_P2;
94 Если (FMath::IsNearlyZero(D, SMALL_NUMBER_SQUARE))
96   Записывает в OutSquareRadius значение 0
97   Возвращает FVector2d::ZeroVector
100 Объявляет — double SquareNormB = Segment_P0_P1.SquaredLength();
101 Объявляет — double SquareNormC = Segment_P0_P2.SquaredLength();
102 Объявляет — double CenterU = (SquareNormB * Segment_P0_P2.Y - SquareNormC * Segment_P0_P1.Y) / D;
103 Объявляет — double CenterV = (SquareNormC * Segment_P0_P1.X - SquareNormB * Segment_P0_P2.X) / D;
105 Объявляет — FVector2d Center(CenterU, CenterV);
106 Записывает в OutSquareRadius значение Center.SquaredLength()
108 Возвращает Center + InPoint0
```

<a id="sym-1276141"></a>

## UE::CADKernel::ProjectPointOnSegment

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Geometry.h, строка 116 · function

```
PointType UE::CADKernel::ProjectPointOnSegment(const PointType & Point,const PointType & InSegmentA,const PointType & InSegmentB,double & OutCoordinate,bool bRestrictCoodinateToInside=true)
```

AST · строки 116–151

```
118 Объявляет — PointType Segment = InSegmentB - InSegmentA;
120 Объявляет — double SquaredLength = Segment | Segment;
122 Если (SquaredLength <= 0.0)
124   Записывает в OutCoordinate значение 0.0
125   Возвращает InSegmentA
127 Иначе
129   Объявляет — PointType APoint = Point - InSegmentA;
130   Записывает в OutCoordinate значение (APoint | Segment) / SquaredLength
132   Если (bRestrictCoodinateToInside)
134     Если (OutCoordinate < 0.0)
136       Записывает в OutCoordinate значение 0.0
137       Возвращает InSegmentA
140     Если (OutCoordinate > 1.0)
142       Записывает в OutCoordinate значение 1.0
143       Возвращает InSegmentB
147   Объявляет — PointType ProjectedPoint = Segment * OutCoordinate;
148   Обновляет ProjectedPoint операцией += с InSegmentA
149   Возвращает ProjectedPoint
```

<a id="sym-1276142"></a>

## UE::CADKernel::ProjectPointOnPlane

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Geometry.h, строка 153 · function

```
FVector UE::CADKernel::ProjectPointOnPlane(const FVector & Point,const FVector & Origin,const FVector & InNormal,double & OutDistance)
```

AST · строки 153–163

```
155 Объявляет — FVector Normal = InNormal;
156 Вызывает ensureCADKernel(!FMath::IsNearlyZero(Normal.Length()))
157 Вызывает Normal.Normalize()
159 Объявляет — FVector OP = Point - Origin;
160 Записывает в OutDistance значение OP | Normal
162 Возвращает Point - (Normal * OutDistance)
```

<a id="sym-1276143"></a>

## UE::CADKernel::PointOnSegment

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Geometry.h, строка 169 · function

```
PointType UE::CADKernel::PointOnSegment(const PointType & InSegmentA,const PointType & InSegmentB,double InCoordinate)
```

AST · строки 169–173

```
171 Объявляет — PointType Segment = InSegmentB - InSegmentA;
172 Возвращает InSegmentA + Segment * InCoordinate
```

<a id="sym-1276144"></a>

## UE::CADKernel::DistanceOfPointToSegment

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Geometry.h, строка 180 · function

```
double UE::CADKernel::DistanceOfPointToSegment(const PointType & Point,const PointType & SegmentPoint1,const PointType & SegmentPoint2)
```

AST · строки 180–184

```
182 Объявляет — double Coordinate;
183 Возвращает PointType::Distance(ProjectPointOnSegment<PointType>(Point, SegmentPoint1, SegmentPoint2, Coordinate, /*bRestrictCoodinateToInside*/ true), Point)
```

<a id="sym-1276145"></a>

## UE::CADKernel::SquareDistanceOfPointToSegment

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Geometry.h, строка 191 · function

```
double UE::CADKernel::SquareDistanceOfPointToSegment(const PointType & Point,const PointType & SegmentPoint1,const PointType & SegmentPoint2)
```

AST · строки 191–195

```
193 Объявляет — double Coordinate;
194 Возвращает FVector2d::DistSquared(ProjectPointOnSegment<PointType>(Point, SegmentPoint1, SegmentPoint2, Coordinate, /*bRestrictCoodinateToInside*/ true), Point)
```

<a id="sym-1276146"></a>

## UE::CADKernel::DistanceOfPointToLine

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Geometry.h, строка 201 · function

```
double UE::CADKernel::DistanceOfPointToLine(const PointType & Point,const PointType & LinePoint1,const PointType & LineDirection)
```

AST · строки 201–205

```
203 Объявляет — double Coordinate;
204 Возвращает ProjectPointOnSegment<PointType>(Point, LinePoint1, LinePoint1 + LineDirection, Coordinate, /*bRestrictCoodinateToInside*/ false).Distance(Point)
```

<a id="sym-1276147"></a>

## UE::CADKernel::ComputeCurvature

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Geometry.h, строка 207 · prototype

```
double UE::CADKernel::ComputeCurvature(const FVector & Gradient,const FVector & Laplacian)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274271)

<a id="sym-1276148"></a>

## UE::CADKernel::ComputeCurvature

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Geometry.h, строка 208 · prototype

```
double UE::CADKernel::ComputeCurvature(const FVector & normal,const FVector & Gradient,const FVector & Laplacian)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274272)

<a id="sym-1276149"></a>

## UE::CADKernel::CoordinateOfProjectedPointOnSegment

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Geometry.h, строка 214 · function

```
double UE::CADKernel::CoordinateOfProjectedPointOnSegment(const PointType & Point,const PointType & InSegmentA,const PointType & InSegmentB,bool bRestrictCoodinateToInside=true)
```

AST · строки 214–244

```
216 Объявляет — PointType Segment = InSegmentB - InSegmentA;
218 Объявляет — double SquaredLength = Segment | Segment;
220 Если (SquaredLength <= 0.0)
222   Возвращает 0.0
224 Иначе
226   Объявляет — PointType APoint = Point - InSegmentA;
227   Объявляет — double Coordinate = (APoint | Segment) / SquaredLength;
229   Если (bRestrictCoodinateToInside)
231     Если (Coordinate < 0.0)
233       Возвращает 0.0
236     Если (Coordinate > 1.0)
238       Возвращает 1.0
242   Возвращает Coordinate
```

<a id="sym-1276150"></a>

## UE::CADKernel::FindLoopIntersectionsWithIso

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Geometry.h, строка 246 · prototype

```
void UE::CADKernel::FindLoopIntersectionsWithIso(const EIso Iso,const double IsoParameter,const TArray<TArray<FVector2d>> & Loops,TArray<double> & OutIntersections)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274273)

<a id="sym-1276151"></a>

## UE::CADKernel::TSegment::TSegment

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Geometry.h, строка 255 · function

```
UE::CADKernel::TSegment::TSegment(const PointType & InPoint0,const PointType & InPoint1)
```

AST · строки 255–259

```
256 Инициализирует — : Point0(InPoint0) , Point1(InPoint1)
258 Пустое тело функции.
```

<a id="sym-1276152"></a>

## UE::CADKernel::TSegment::operator []

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Geometry.h, строка 261 · function

```
const PointType & UE::CADKernel::TSegment::operator [](int32 Index) const
```

Границы Ctags · строки 261–273

```
263 Вызывает ensureCADKernel(Index < 2)
264 Выбор ветви — switch (Index)
266   Ветка 0
267     Возвращает Point0
268   Ветка 1
269     Возвращает Point1
270   Ветка default
271     Возвращает Dummy
```

<a id="sym-1276153"></a>

## UE::CADKernel::TSegment::SquaredLength

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Geometry.h, строка 275 · function

```
double UE::CADKernel::TSegment::SquaredLength() const
```

Возвращает результат FVector2d::DistSquared с аргументами Point0, Point1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 275–278

```
277 Возвращает FVector2d::DistSquared(Point0, Point1)
```

<a id="sym-1276154"></a>

## UE::CADKernel::TSegment::GetVector

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Geometry.h, строка 280 · function

```
PointType UE::CADKernel::TSegment::GetVector() const
```

AST · строки 280–283

```
282 Возвращает Point1 - Point0
```

<a id="sym-1276155"></a>

## UE::CADKernel::TTriangle::TTriangle

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Geometry.h, строка 296 · function

```
UE::CADKernel::TTriangle::TTriangle(const PointType & InPoint0,const PointType & InPoint1,const PointType & InPoint2)
```

AST · строки 296–301

```
297 Инициализирует — : Point0(InPoint0) , Point1(InPoint1) , Point2(InPoint2)
300 Пустое тело функции.
```

<a id="sym-1276156"></a>

## UE::CADKernel::TTriangle::operator []

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Geometry.h, строка 303 · function

```
const PointType & UE::CADKernel::TTriangle::operator [](int32 Index) const
```

Границы Ctags · строки 303–317

```
305 Вызывает ensureCADKernel(Index < 3)
306 Выбор ветви — switch (Index)
308   Ветка 0
309     Возвращает Point0
310   Ветка 1
311     Возвращает Point1
312   Ветка 2
313     Возвращает Point2
314   Ветка default
315     Возвращает PointType::ZeroVector
```

<a id="sym-1276157"></a>

## UE::CADKernel::TTriangle::ProjectPoint

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Geometry.h, строка 319 · function

```
PointType UE::CADKernel::TTriangle::ProjectPoint(const PointType & InPoint,FVector2d & OutCoordinate)
```

AST · строки 319–404

```
321 Объявляет — PointType Segment01 = Point1 - Point0;
322 Объявляет — PointType Segment02 = Point2 - Point0;
323 Объявляет — double SquareLength01 = Segment01.SquaredLength();
324 Объявляет — double SquareLength02 = Segment02.SquaredLength();
325 Объявляет — double Seg01Seg02 = Segment01 | Segment02;
326 Объявляет — double Det = SquareLength01 * SquareLength02 - FMath::Square(Seg01Seg02);
328 Объявляет — int32 SideIndex;
330 Если (FMath::IsNearlyZero(Det))
332   Объявляет — double MaxLength = SquareLength01;
333   Записывает в SideIndex значение Side01
334   Если (SquareLength02 > MaxLength)
336     Записывает в MaxLength значение SquareLength02
337     Записывает в SideIndex значение Side20
340   Объявляет — PointType Segment12 = Point2 - Point1;
341   Если (Segment12.SquaredLength() > MaxLength)
343     Записывает в SideIndex значение Side12
346 Иначе
349   Объявляет — PointType Segment1Point = InPoint - Point0;
350   Объявляет — double Segment1PointSegment01 = Segment1Point | Segment01;
351   Объявляет — double Segment1PointSegment02 = Segment1Point | Segment02;
353   Записывает в OutCoordinate.X значение ((Segment1PointSegment01 * SquareLength02) - (Segment1PointSegment02 * Seg01Seg02)) / Det
354   Записывает в OutCoordinate.Y значение ((Segment1PointSegment02 * SquareLength01) - (Segment1PointSegment02 * Seg01Seg02)) / Det
357   Если (OutCoordinate.X < 0.0)
360     Записывает в SideIndex значение Side20
362   Иначе
362     Если (OutCoordinate.Y < 0.0)
365       Записывает в SideIndex значение Side01
367     Иначе
367       Если ((OutCoordinate.X + OutCoordinate.Y) > 1.0)
370         Записывает в SideIndex значение Side12
372       Иначе
374         Записывает в Segment01 значение Segment01 * OutCoordinate.X
375         Записывает в Segment02 значение Segment02 * OutCoordinate.Y
376         Объявляет — PointType ProjectedPoint = Segment01 + Segment02;
377         Записывает в ProjectedPoint значение ProjectedPoint + Point0
378         Возвращает ProjectedPoint
383 Объявляет — PointType ProjectedPoint;
384 Объявляет — double SegmentCoordinate;
385 Выбор ветви — switch (SideIndex)
387   Ветка Side01
388     Записывает в ProjectedPoint значение ProjectPointOnSegment<PointType>(InPoint, Point0, Point1, SegmentCoordinate)
389     Записывает в OutCoordinate.X значение SegmentCoordinate
390     Записывает в OutCoordinate.Y значение 0.0
391     Выходит из ближайшего цикла или switch — break;
392   Ветка Side20
393     Записывает в ProjectedPoint значение ProjectPointOnSegment<PointType>(InPoint, Point0, Point2, SegmentCoordinate)
394     Записывает в OutCoordinate.X значение 0.0
395     Записывает в OutCoordinate.Y значение SegmentCoordinate
396     Выходит из ближайшего цикла или switch — break;
397   Ветка Side12
398     Записывает в ProjectedPoint значение ProjectPointOnSegment<PointType>(InPoint, Point1, Point2, SegmentCoordinate)
399     Записывает в OutCoordinate.X значение 1.0 - SegmentCoordinate
400     Записывает в OutCoordinate.Y значение SegmentCoordinate
401     Выходит из ближайшего цикла или switch — break;
403 Возвращает ProjectedPoint
```

<a id="sym-1276158"></a>

## UE::CADKernel::TTriangle::CircumCircleCenter

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Geometry.h, строка 406 · function

```
PointType UE::CADKernel::TTriangle::CircumCircleCenter() const
```

Возвращает результат ComputeCircumCircleCenter с аргументами Point0, Point1, Point2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 406–409

```
408 Возвращает ComputeCircumCircleCenter(Point0, Point1, Point2)
```

<a id="sym-1276159"></a>

## UE::CADKernel::FTriangle::FTriangle

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Geometry.h, строка 414 · function

```
UE::CADKernel::FTriangle::FTriangle(const FVector & InPoint0,const FVector & InPoint1,const FVector & InPoint2)
```

AST · строки 414–417

```
415 Инициализирует — : TTriangle<FVector>(InPoint0, InPoint1, InPoint2)
416 Пустое тело функции.
```

<a id="sym-1276160"></a>

## UE::CADKernel::FTriangle::ComputeNormal

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Geometry.h, строка 419 · function

```
FVector UE::CADKernel::FTriangle::ComputeNormal() const
```

AST · строки 419–424

```
421 Объявляет — FVector Normal = (Point1 - Point0) ^ (Point2 - Point0);
422 Вызывает Normal.Normalize()
423 Возвращает Normal
```

<a id="sym-1276161"></a>

## UE::CADKernel::FTriangle2D::FTriangle2D

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Geometry.h, строка 429 · function

```
UE::CADKernel::FTriangle2D::FTriangle2D(const FVector2d & InPoint0,const FVector2d & InPoint1,const FVector2d & InPoint2)
```

AST · строки 429–432

```
430 Инициализирует — : TTriangle<FVector2d>(InPoint0, InPoint1, InPoint2)
431 Пустое тело функции.
```

<a id="sym-1276162"></a>

## UE::CADKernel::FTriangle2D::CircumCircleCenterWithSquareRadius

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Geometry.h, строка 434 · function

```
FVector2d UE::CADKernel::FTriangle2D::CircumCircleCenterWithSquareRadius(double & SquareRadius) const
```

Возвращает результат ComputeCircumCircleCenterAndSquareRadius с аргументами this->Point0, this->Point1, this->Point2, SquareRadius. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 434–437

```
436 Возвращает ComputeCircumCircleCenterAndSquareRadius(this->Point0, this->Point1, this->Point2, SquareRadius)
```

<a id="sym-1276163"></a>

## UE::CADKernel::FindIntersectionOfSegments2D

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Geometry.h, строка 443 · function

```
FVector2d UE::CADKernel::FindIntersectionOfSegments2D(const FSegment2D & SegmentAB,const FSegment2D & SegmentCD,double & OutABIntersectionCoordinate)
```

AST · строки 443–487

```
445 Объявляет — const FVector2d AB = SegmentAB[1] - SegmentAB[0];
446 Объявляет — const FVector2d DC = SegmentCD[0] - SegmentCD[1];
447 Объявляет — const FVector2d AC = SegmentCD[0] - SegmentAB[0];
449 Объявляет — double ParallelCoef = DC ^ AB;
450 Если (FMath::IsNearlyZero(ParallelCoef))
452   Объявляет — const double SquareAB = AB | AB;
453   Объявляет — double CCoordinate = (AB | AC) / SquareAB;
455   Объявляет — const FVector2d AD = SegmentCD[1] - SegmentAB[0];
456   Объявляет — double DCoordinate = (AB | AD) / SquareAB;
458   Если (CCoordinate >= -DOUBLE_KINDA_SMALL_NUMBER && CCoordinate <= 1 + DOUBLE_KINDA_SMALL_NUMBER)
460     Если (DCoordinate >= -DOUBLE_KINDA_SMALL_NUMBER && DCoordinate <= 1 + DOUBLE_KINDA_SMALL_NUMBER)
462       Записывает в OutABIntersectionCoordinate значение (DCoordinate + CCoordinate) * 0.5
463       Возвращает (SegmentCD[0] + SegmentCD[1]) * 0.5
466     Записывает в CCoordinate значение FMath::Clamp(CCoordinate, 0., 1.)
467     Записывает в OutABIntersectionCoordinate значение CCoordinate
468     Возвращает SegmentCD[0]
470   Иначе
470     Если (DCoordinate >= -DOUBLE_KINDA_SMALL_NUMBER && DCoordinate <= 1 + DOUBLE_KINDA_SMALL_NUMBER)
472       Записывает в DCoordinate значение FMath::Clamp(DCoordinate, 0., 1.)
473       Записывает в OutABIntersectionCoordinate значение DCoordinate
474       Возвращает SegmentCD[1]
476     Иначе
478       Записывает в OutABIntersectionCoordinate значение 0.5
479       Возвращает (SegmentAB[0] + SegmentAB[1]) * 0.5
483 Записывает в OutABIntersectionCoordinate значение (DC ^ AC) / ParallelCoef
484 Записывает в OutABIntersectionCoordinate значение FMath::Clamp(OutABIntersectionCoordinate, 0., 1.)
486 Возвращает SegmentAB[0] + AB * OutABIntersectionCoordinate
```

<a id="sym-1276164"></a>

## UE::CADKernel::FindIntersectionOfSegments2D

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Geometry.h, строка 492 · function

```
FVector2d UE::CADKernel::FindIntersectionOfSegments2D(const FSegment2D & SegmentAB,const FSegment2D & SegmentCD)
```

AST · строки 492–496

```
494 Объявляет — double ABIntersectionCoordinate;
495 Возвращает FindIntersectionOfSegments2D(SegmentAB, SegmentCD, ABIntersectionCoordinate)
```

<a id="sym-1276165"></a>

## UE::CADKernel::FindIntersectionOfLines2D

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Geometry.h, строка 501 · function

```
bool UE::CADKernel::FindIntersectionOfLines2D(const FSegment2D & LineAB,const FSegment2D & LineCD,FVector2d & OutIntersectionPoint)
```

AST · строки 501–519

```
503 Объявляет — constexpr const double Min = -DOUBLE_SMALL_NUMBER;
504 Объявляет — constexpr const double Max = 1. + DOUBLE_SMALL_NUMBER;
506 Объявляет — const FVector2d AB = LineAB[1] - LineAB[0];
507 Объявляет — const FVector2d DC = LineCD[0] - LineCD[1];
508 Объявляет — const FVector2d AC = LineCD[0] - LineAB[0];
510 Объявляет — double ParallelCoef = DC ^ AB;
511 Если (FMath::IsNearlyZero(ParallelCoef))
513   Возвращает false
516 Объявляет — double OutABIntersectionCoordinate = (DC ^ AC) / ParallelCoef;
517 Записывает в OutIntersectionPoint значение LineAB[0] + AB * OutABIntersectionCoordinate
518 Возвращает true
```

<a id="sym-1276166"></a>

## UE::CADKernel::DoIntersect

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Geometry.h, строка 525 · prototype

```
bool UE::CADKernel::DoIntersect(const FSegment2D & SegmentAB,const FSegment2D & SegmentCD)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274278)

Комментарий исходника

```
Similar as FastDoIntersect but check intersection if both segment are carried by the same line.
This method is 50% slower than FastIntersectSegments2D even if the segments tested are never carried by the same line
```

<a id="sym-1276167"></a>

## UE::CADKernel::DoIntersectInside

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Geometry.h, строка 526 · prototype

```
bool UE::CADKernel::DoIntersectInside(const FSegment2D & SegmentAB,const FSegment2D & SegmentCD)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274277)

<a id="sym-1276168"></a>

## UE::CADKernel::AreParallel

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Geometry.h, строка 528 · function

```
bool UE::CADKernel::AreParallel(const FSegment2D & SegmentAB,const FSegment2D & SegmentCD)
```

AST · строки 528–534

```
530 Объявляет — const FVector2d AB = SegmentAB.GetVector().GetSafeNormal();
531 Объявляет — const FVector2d CD = SegmentCD.GetVector().GetSafeNormal();
532 Объявляет — const double ParallelCoef = AB ^ CD;
533 Возвращает (FMath::IsNearlyZero(ParallelCoef, DOUBLE_KINDA_SMALL_NUMBER))
```

<a id="sym-1276169"></a>

## UE::CADKernel::GetMinMax

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/MathConst.h, строка 12 · function

```
const void UE::CADKernel::GetMinMax(const ValueType & ValueA,const ValueType & ValueB,ValueType & OutMin,ValueType & OutMax)
```

Передаёт управление FMath::GetMinMax с аргументами ValueA, ValueB, OutMin, OutMax. Сам вызов записан как отдельная инструкция.

AST · строки 12–15

```
14 Вызывает FMath::GetMinMax(ValueA, ValueB, OutMin, OutMax)
```

<a id="sym-1276170"></a>

## UE::CADKernel::GetMinMax

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/MathConst.h, строка 21 · function

```
const void UE::CADKernel::GetMinMax(ValueType & Min,ValueType & Max)
```

Передаёт управление FMath::GetMinMax с аргументами Min, Max. Сам вызов записан как отдельная инструкция.

AST · строки 21–24

```
23 Вызывает FMath::GetMinMax(Min, Max)
```

<a id="sym-1276171"></a>

## UE::CADKernel::IsWithinExclusive

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/MathConst.h, строка 27 · function

```
bool UE::CADKernel::IsWithinExclusive(const ValueType & TestValue,const ValueType & MinValue,const ValueType & MaxValue)
```

AST · строки 27–30

```
29 Возвращает ((TestValue > MinValue) && (TestValue < MaxValue))
```

<a id="sym-1276172"></a>

## UE::CADKernel::RealCompare

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/MathConst.h, строка 32 · function

```
int32 UE::CADKernel::RealCompare(const double Value1,const double Value2,const double Tolerance=DOUBLE_SMALL_NUMBER)
```

AST · строки 32–44

```
34 Объявляет — double Difference = Value1 - Value2;
35 Если (Difference < -Tolerance)
37   Возвращает -1
39 Если (Difference > Tolerance)
41   Возвращает 1
43 Возвращает 0
```

<a id="sym-1276173"></a>

## UE::CADKernel::Cubic

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/MathConst.h, строка 47 · function

```
T UE::CADKernel::Cubic(const T A)
```

AST · строки 47–50

```
49 Возвращает A * A * A
```

<a id="sym-1276174"></a>

## UE::CADKernel::ToUInt8

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/MathConst.h, строка 53 · function

```
uint8 UE::CADKernel::ToUInt8(T Value)
```

AST · строки 53–56

```
55 Возвращает FMath::Clamp((uint8)(Value / 255.), (uint8)0, (uint8)255)
```

<a id="sym-1276175"></a>

## UE::CADKernel::WrapTo

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/MathConst.h, строка 65 · function

```
double UE::CADKernel::WrapTo(double Slope,const double StartOfPeriod,const double EndOfPeriod,const double PeriodLength)
```

AST · строки 65–81

```
67 Если (FMath::Abs(Slope) > DOUBLE_BIG_NUMBER)
69   Возвращает 0
72 Цикл с условием — while (Slope < StartOfPeriod)
74   Обновляет Slope операцией += с PeriodLength
76 Цикл с условием — while (Slope >= EndOfPeriod)
78   Обновляет Slope операцией -= с PeriodLength
80 Возвращает Slope
```

<a id="sym-1276176"></a>

## UE::CADKernel::FMatrixH::FMatrixH

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/MatrixH.h, строка 22 · function

```
UE::CADKernel::FMatrixH::FMatrixH()
```

Передаёт управление SetIdentity без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 22–25

```
24 Вызывает SetIdentity()
```

<a id="sym-1276177"></a>

## UE::CADKernel::FMatrixH::FMatrixH

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/MatrixH.h, строка 27 · function

```
UE::CADKernel::FMatrixH::FMatrixH(const double * const InMatrix16)
```

AST · строки 27–33

```
29 Цикл — for (int32 Index = 0; Index < 16; Index++)
31   Записывает в Matrix[Index] значение InMatrix16[Index]
```

<a id="sym-1276178"></a>

## UE::CADKernel::FMatrixH::FMatrixH

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/MatrixH.h, строка 35 · function

```
UE::CADKernel::FMatrixH::FMatrixH(const double InMatrix44[][4])
```

AST · строки 35–44

```
37 Цикл — for (int32 Row = 0; Row < 4; Row++)
39   Цикл — for (int32 Column = 0; Column < 4; Column++)
41     Записывает в Matrix[4 * Row + Column] значение InMatrix44[Row][Column]
```

<a id="sym-1276179"></a>

## UE::CADKernel::FMatrixH::FMatrixH

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/MatrixH.h, строка 46 · function

```
UE::CADKernel::FMatrixH::FMatrixH(const FVector & Origin,const FVector & Ox,const FVector & Oy,const FVector & Oz)
```

Передаёт управление BuildChangeOfCoordinateSystemMatrix с аргументами Ox, Oy, Oz, Origin. Сам вызов записан как отдельная инструкция.

AST · строки 46–49

```
48 Вызывает BuildChangeOfCoordinateSystemMatrix(Ox, Oy, Oz, Origin)
```

<a id="sym-1276180"></a>

## UE::CADKernel::operator <<

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/MatrixH.h, строка 51 · function

```
FArchive & UE::CADKernel::operator <<(FArchive & Ar,FMatrixH & InMatrix)
```

Границы Ctags · строки 51–55

```
53 Вызывает Ar.Serialize(InMatrix.Matrix, 16 * sizeof(double))
54 Возвращает Ar
```

<a id="sym-1276181"></a>

## UE::CADKernel::FMatrixH::SetIdentity

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/MatrixH.h, строка 57 · function

```
void UE::CADKernel::FMatrixH::SetIdentity()
```

AST · строки 57–66

```
59 Цикл — for (int32 Row = 0; Row < 4; Row++)
61   Цикл — for (int32 Column = 0; Column < 4; Column++)
63     Записывает в Get(Row, Column) значение Row == Column ? 1. : 0.
```

<a id="sym-1276182"></a>

## UE::CADKernel::FMatrixH::FromAxisOrigin

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/MatrixH.h, строка 68 · prototype

```
void UE::CADKernel::FMatrixH::FromAxisOrigin(const FVector & Axis,const FVector & Origin)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274280)

<a id="sym-1276183"></a>

## UE::CADKernel::FMatrixH::BuildChangeOfCoordinateSystemMatrix

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/MatrixH.h, строка 77 · prototype

```
void UE::CADKernel::FMatrixH::BuildChangeOfCoordinateSystemMatrix(const FVector & Xaxis,const FVector & Yaxis,const FVector & Zaxis,const FVector & Origin)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274279)

Комментарий исходника

```
@param Xaxis the vector X of the old coordinate system in the new coordinate system
@param Yaxis the vector Y of the old coordinate system in the new coordinate system
@param Zaxis the vector Z of the old coordinate system in the new coordinate system
@param Origin Origin of the old coordinate system in the new coordinate system
@return the transform matrix
```

<a id="sym-1276184"></a>

## UE::CADKernel::FMatrixH::Multiply

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/MatrixH.h, строка 79 · function

```
FVector UE::CADKernel::FMatrixH::Multiply(const FVector & InPoint) const
```

AST · строки 79–86

```
81 Возвращает FVector( InPoint.X * Get(0, 0) + InPoint.Y * Get(0, 1) + InPoint.Z * Get(0, 2) + Get(0, 3), InPoint.X * Get(1, 0) + InPoint.Y * Get(1, 1) + InPoint.Z * Get(1, 2) + Get(1, 3), InPoint.X * Get(2, 0) + InPoint.Y * Get(2, 1) + InPoint.Z * Get(2, 2) + Get(2, 3) )
```

<a id="sym-1276185"></a>

## UE::CADKernel::FMatrixH::Multiply

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/MatrixH.h, строка 88 · function

```
FVector UE::CADKernel::FMatrixH::Multiply(const FVector2d & Point2D) const
```

AST · строки 88–91

```
90 Возвращает Multiply(FVector(Point2D, 0.))
```

<a id="sym-1276186"></a>

## UE::CADKernel::FMatrixH::Multiply2D

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/MatrixH.h, строка 93 · function

```
FVector2d UE::CADKernel::FMatrixH::Multiply2D(const FVector2d & Point2D) const
```

AST · строки 93–97

```
95 Объявляет — const FVector Point = Multiply(FVector(Point2D, 0.));
96 Возвращает FVector2d(Point.X, Point.Y)
```

<a id="sym-1276187"></a>

## UE::CADKernel::FMatrixH::MultiplyVector

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/MatrixH.h, строка 99 · function

```
FVector UE::CADKernel::FMatrixH::MultiplyVector(const FVector & InVector) const
```

AST · строки 99–106

```
101 Возвращает FVector( InVector.X * Get(0, 0) + InVector.Y * Get(0, 1) + InVector.Z * Get(0, 2), InVector.X * Get(1, 0) + InVector.Y * Get(1, 1) + InVector.Z * Get(1, 2), InVector.X * Get(2, 0) + InVector.Y * Get(2, 1) + InVector.Z * Get(2, 2) )
```

<a id="sym-1276188"></a>

## UE::CADKernel::FMatrixH::MultiplyVector

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/MatrixH.h, строка 108 · function

```
FVector UE::CADKernel::FMatrixH::MultiplyVector(const FVector2d & Point2D) const
```

AST · строки 108–111

```
110 Возвращает MultiplyVector(FVector(Point2D, 0.))
```

<a id="sym-1276189"></a>

## UE::CADKernel::FMatrixH::MultiplyVector2D

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/MatrixH.h, строка 113 · function

```
FVector2d UE::CADKernel::FMatrixH::MultiplyVector2D(const FVector2d & Point2D) const
```

AST · строки 113–117

```
115 Объявляет — const FVector Point = MultiplyVector(FVector(Point2D, 0.));
116 Возвращает FVector2d(Point.X, Point.Y)
```

<a id="sym-1276190"></a>

## UE::CADKernel::FMatrixH::MultiplyVector

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/MatrixH.h, строка 119 · function

```
FVector3f UE::CADKernel::FMatrixH::MultiplyVector(const FVector3f & InVector) const
```

AST · строки 119–126

```
121 Возвращает FVector3f( (float)(InVector.X * Get(0, 0) + InVector.Y * Get(0, 1) + InVector.Z * Get(0, 2)), (float)(InVector.X * Get(1, 0) + InVector.Y * Get(1, 1) + InVector.Z * Get(1, 2)), (float)(InVector.X * Get(2, 0) + InVector.Y * Get(2, 1) + InVector.Z * Get(2, 2)) )
```

<a id="sym-1276191"></a>

## UE::CADKernel::FMatrixH::MakeRotationMatrix

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/MatrixH.h, строка 128 · prototype

```
FMatrixH UE::CADKernel::FMatrixH::MakeRotationMatrix(double InAngle,const FVector InAxe)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274281)

<a id="sym-1276192"></a>

## UE::CADKernel::FMatrixH::MakeTranslationMatrix

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/MatrixH.h, строка 130 · prototype

```
FMatrixH UE::CADKernel::FMatrixH::MakeTranslationMatrix(const FVector & InPoint)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274282)

<a id="sym-1276193"></a>

## UE::CADKernel::FMatrixH::MakeScaleMatrix

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/MatrixH.h, строка 132 · prototype

```
FMatrixH UE::CADKernel::FMatrixH::MakeScaleMatrix(FVector & Scale)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274284)

<a id="sym-1276194"></a>

## UE::CADKernel::FMatrixH::MakeScaleMatrix

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/MatrixH.h, строка 133 · prototype

```
FMatrixH UE::CADKernel::FMatrixH::MakeScaleMatrix(double ScaleX,double ScaleY,double ScaleZ)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274283)

<a id="sym-1276195"></a>

## UE::CADKernel::FMatrixH::PointRotation

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/MatrixH.h, строка 138 · function

```
FVector UE::CADKernel::FMatrixH::PointRotation(const FVector & PointToRotate,const FVector & Origin) const
```

AST · строки 138–149

```
140 Объявляет — FVector Result = Origin;
141 Цикл — for (int32 Index = 0; Index < 3; Index++)
143   Цикл — for (int32 Jndex = 0; Jndex < 3; Jndex++)
145     Обновляет Result[Index] операцией += с Get(Index, Jndex) * (PointToRotate[Jndex] - Origin[Jndex])
148 Возвращает Result
```

<a id="sym-1276196"></a>

## UE::CADKernel::FMatrixH::PointRotation

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/MatrixH.h, строка 151 · function

```
FVector2d UE::CADKernel::FMatrixH::PointRotation(const FVector2d & PointToRotate,const FVector2d & Origin) const
```

AST · строки 151–162

```
153 Объявляет — FVector2d Result = Origin;
154 Цикл — for (int32 Index = 0; Index < 2; Index++)
156   Цикл — for (int32 Jndex = 0; Jndex < 2; Jndex++)
158     Обновляет Result[Index] операцией += с Get(Index, Jndex) * (PointToRotate[Jndex] - Origin[Jndex])
161 Возвращает Result
```

<a id="sym-1276197"></a>

## UE::CADKernel::FMatrixH::Inverse

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/MatrixH.h, строка 164 · prototype

```
void UE::CADKernel::FMatrixH::Inverse()
```

[Разбор связанной реализации](symbols-1275.md#sym-1274285)

<a id="sym-1276198"></a>

## UE::CADKernel::FMatrixH::GetInverse

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/MatrixH.h, строка 166 · function

```
FMatrixH UE::CADKernel::FMatrixH::GetInverse() const
```

AST · строки 166–171

```
168 Объявляет — FMatrixH NewMatrix = *this;
169 Вызывает NewMatrix.Inverse()
170 Возвращает NewMatrix
```

<a id="sym-1276199"></a>

## UE::CADKernel::FMatrixH::Transpose

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/MatrixH.h, строка 173 · function

```
void UE::CADKernel::FMatrixH::Transpose()
```

AST · строки 173–183

```
175 Объявляет — FMatrixH Tmp = *this;
176 Цикл — for (int32 Index = 0; Index < 4; Index++)
178   Цикл — for (int32 Jndex = 0; Jndex < 4; Jndex++)
180     Записывает в Get(Index, Jndex) значение Tmp.Get(Jndex, Index)
```

<a id="sym-1276200"></a>

## UE::CADKernel::FMatrixH::Get

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/MatrixH.h, строка 185 · function

```
double & UE::CADKernel::FMatrixH::Get(int32 Row,int32 Column)
```

Границы Ctags · строки 185–188

```
187 Возвращает Matrix[Row * 4 + Column]
```

<a id="sym-1276201"></a>

## UE::CADKernel::FMatrixH::Get

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/MatrixH.h, строка 190 · function

```
double UE::CADKernel::FMatrixH::Get(int32 Row,int32 Column) const
```

AST · строки 190–193

```
192 Возвращает Matrix[Row * 4 + Column]
```

<a id="sym-1276202"></a>

## UE::CADKernel::FMatrixH::operator ()

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/MatrixH.h, строка 195 · function

```
double & UE::CADKernel::FMatrixH::operator ()(int32 Row,int32 Column)
```

Границы Ctags · строки 195–198

```
197 Возвращает Matrix[Row * 4 + Column]
```

<a id="sym-1276203"></a>

## UE::CADKernel::FMatrixH::operator ()

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/MatrixH.h, строка 200 · function

```
double UE::CADKernel::FMatrixH::operator ()(int32 Row,int32 Column) const
```

AST · строки 200–203

```
202 Возвращает Matrix[Row * 4 + Column]
```

<a id="sym-1276204"></a>

## UE::CADKernel::FMatrixH::operator []

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/MatrixH.h, строка 205 · function

```
double & UE::CADKernel::FMatrixH::operator [](int32 Index)
```

Возвращает результат индексирования Matrix значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Matrix.

Границы Ctags · строки 205–208

```
207 Возвращает Matrix[Index]
```

<a id="sym-1276205"></a>

## UE::CADKernel::FMatrixH::operator *

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/MatrixH.h, строка 210 · function

```
FMatrixH UE::CADKernel::FMatrixH::operator *(const FMatrixH & InMatrix) const
```

AST · строки 210–226

```
212 Объявляет — FMatrixH Result;
214 Цикл — for (int32 Index = 0; Index < 4; Index++)
216   Цикл — for (int32 Jndex = 0; Jndex < 4; Jndex++)
218     Записывает в Result.Get(Index, Jndex) значение 0
219     Цикл — for (int32 Kndex = 0; Kndex < 4; Kndex++)
221       Записывает в Result.Get(Index, Jndex) значение Result.Get(Index, Jndex) + (Get(Index, Kndex) * InMatrix.Get(Kndex, Jndex))
225 Возвращает Result
```

<a id="sym-1276206"></a>

## UE::CADKernel::FMatrixH::operator *=

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/MatrixH.h, строка 228 · function

```
void UE::CADKernel::FMatrixH::operator *=(const FMatrixH & InMatrix)
```

AST · строки 228–232

```
230 Объявляет — FMatrixH Result = *this * InMatrix;
231 Вызывает Move(*this, Result)
```

<a id="sym-1276207"></a>

## UE::CADKernel::FMatrixH::operator *

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/MatrixH.h, строка 234 · function

```
FVector UE::CADKernel::FMatrixH::operator *(const FVector & Point) const
```

Возвращает результат Multiply с аргументами Point. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 234–237

```
236 Возвращает Multiply(Point)
```

<a id="sym-1276208"></a>

## UE::CADKernel::FMatrixH::operator +

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/MatrixH.h, строка 239 · function

```
FMatrixH UE::CADKernel::FMatrixH::operator +(const FMatrixH & InMatrix) const
```

AST · строки 239–247

```
241 Объявляет — FMatrixH Result;
242 Цикл — for (int32 i = 0; i < 16; i++)
244   Записывает в Result.Matrix[i] значение Matrix[i] + InMatrix.Matrix[i]
246 Возвращает Result
```

<a id="sym-1276209"></a>

## UE::CADKernel::FMatrixH::GetMatrixDouble

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/MatrixH.h, строка 249 · function

```
void UE::CADKernel::FMatrixH::GetMatrixDouble(double * OutMatrix) const
```

AST · строки 249–252

```
251 Вызывает memcpy(OutMatrix, Matrix, 16 * sizeof(double))
```

<a id="sym-1276210"></a>

## UE::CADKernel::FMatrixH::Column

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/MatrixH.h, строка 254 · function

```
FVector UE::CADKernel::FMatrixH::Column(int32 Index) const
```

AST · строки 254–257

```
256 Возвращает FVector(Get(0, Index), Get(1, Index), Get(2, Index))
```

<a id="sym-1276211"></a>

## UE::CADKernel::FMatrixH::Row

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/MatrixH.h, строка 259 · function

```
FVector UE::CADKernel::FMatrixH::Row(int32 Index) const
```

AST · строки 259–262

```
261 Возвращает FVector(Get(Index, 0), Get(Index, 1), Get(Index, 2))
```

<a id="sym-1276212"></a>

## UE::CADKernel::FMatrixH::IsId

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/MatrixH.h, строка 264 · function

```
bool UE::CADKernel::FMatrixH::IsId() const
```

AST · строки 264–281

```
266 Цикл — for (int32 Row = 0; Row < 4; Row++)
268   Цикл — for (int32 Column = 0; Column < 4; Column++)
270     Если (Row == Column)
272       Если (!FMath::IsNearlyEqual(Get(Row, Column), 1.))
272         Возвращает false
274     Иначе
276       Если (!FMath::IsNearlyZero(Get(Row, Column)))
276         Возвращает false
280 Возвращает true
```

<a id="sym-1276213"></a>

## UE::CADKernel::InverseMatrixN

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/MatrixH.h, строка 284 · prototype

```
void UE::CADKernel::InverseMatrixN(double * Matrix,int32 n)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274286)

<a id="sym-1276214"></a>

## UE::CADKernel::MatrixProduct

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/MatrixH.h, строка 286 · prototype

```
void UE::CADKernel::MatrixProduct(int32 ARowNum,int32 AColumnNum,int32 ResultRank,const double * InMatrixA,const double * InMatrixB,double * OutMatrix)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274287)

<a id="sym-1276215"></a>

## UE::CADKernel::TransposeMatrix

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/MatrixH.h, строка 288 · prototype

```
void UE::CADKernel::TransposeMatrix(int32 RowNum,int32 ColumnNum,const double * InMatrix,double * OutMatrix)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274288)

<a id="sym-1276216"></a>

## UE::CADKernel::FVectorUtil::FromVector

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Point.h, строка 18 · function

```
FVector2d UE::CADKernel::FVectorUtil::FromVector(const FVector & Src)
```

Возвращает результат FVector2d с аргументами Src.X, Src.Y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает FVector2d(Src.X, Src.Y)
```

<a id="sym-1276217"></a>

## UE::CADKernel::FVectorUtil::ComputeCosinus

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Point.h, строка 24 · function

```
double UE::CADKernel::FVectorUtil::ComputeCosinus(const VectorType & Vec1,const VectorType & Vec2)
```

AST · строки 24–35

```
26 Объявляет — VectorType ThisNormalized(Vec1);
27 Объявляет — VectorType OtherNormalized(Vec2);
29 Вызывает ThisNormalized.Normalize()
30 Вызывает OtherNormalized.Normalize()
32 Объявляет — const double Cosinus = ThisNormalized | OtherNormalized;
34 Возвращает FMath::Max(-1.0, FMath::Min(Cosinus, 1.0))
```

<a id="sym-1276218"></a>

## UE::CADKernel::FVectorUtil::ComputeAngle

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Point.h, строка 38 · function

```
double UE::CADKernel::FVectorUtil::ComputeAngle(const VectorType & Vec1,const VectorType & Vec2)
```

AST · строки 38–47

```
40 Объявляет — VectorType ThisNormalized(Vec1);
41 Объявляет — VectorType OtherNormalized(Vec2);
43 Вызывает ThisNormalized.Normalize()
44 Вызывает OtherNormalized.Normalize()
46 Возвращает FMath::Acos(ThisNormalized | OtherNormalized)
```

<a id="sym-1276219"></a>

## UE::CADKernel::FVectorUtil::DiagonalAxisCoordinate

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Point.h, строка 53 · function

```
double UE::CADKernel::FVectorUtil::DiagonalAxisCoordinate(const FVector & Vec)
```

AST · строки 53–56

```
55 Возвращает Vec.X + Vec.Y + Vec.Z
```

<a id="sym-1276220"></a>

## UE::CADKernel::FVectorUtil::DiagonalAxisCoordinate

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/Point.h, строка 58 · function

```
double UE::CADKernel::FVectorUtil::DiagonalAxisCoordinate(const FVector2d & Vec)
```

AST · строки 58–61

```
60 Возвращает Vec.X + Vec.Y
```

<a id="sym-1276221"></a>

## UE::CADKernel::TransformIntoOrientedSlope

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/SlopeUtils.h, строка 124 · function

```
double UE::CADKernel::TransformIntoOrientedSlope(double Slope)
```

Возвращает результат WrapTo с аргументами Slope, -Slope::PiSlope, Slope::PiSlope, Slope::TwoPiSlope. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–127

```
126 Возвращает WrapTo(Slope, -Slope::PiSlope, Slope::PiSlope, Slope::TwoPiSlope)
```

<a id="sym-1276222"></a>

## UE::CADKernel::TransformIntoClockwiseSlope

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/SlopeUtils.h, строка 129 · function

```
double UE::CADKernel::TransformIntoClockwiseSlope(double Slope)
```

AST · строки 129–132

```
131 Возвращает Slope::TwoPiSlope - Slope
```

<a id="sym-1276223"></a>

## UE::CADKernel::TransformIntoUnorientedSlope

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/SlopeUtils.h, строка 138 · function

```
double UE::CADKernel::TransformIntoUnorientedSlope(double Slope)
```

AST · строки 138–141

```
140 Возвращает FMath::Abs(WrapTo(Slope, -Slope::PiSlope, Slope::PiSlope, Slope::TwoPiSlope))
```

<a id="sym-1276224"></a>

## UE::CADKernel::TransformIntoPositiveSlope

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/SlopeUtils.h, строка 147 · function

```
double UE::CADKernel::TransformIntoPositiveSlope(double Slope)
```

Возвращает результат WrapTo с аргументами Slope, Slope::NullSlope, Slope::TwoPiSlope, Slope::TwoPiSlope. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–150

```
149 Возвращает WrapTo(Slope, Slope::NullSlope, Slope::TwoPiSlope, Slope::TwoPiSlope)
```

<a id="sym-1276225"></a>

## UE::CADKernel::TransformIntoSlopeRelativeToReferenceAxis

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/SlopeUtils.h, строка 157 · function

```
double UE::CADKernel::TransformIntoSlopeRelativeToReferenceAxis(double Slope)
```

AST · строки 157–167

```
159 Записывает в Slope значение TransformIntoUnorientedSlope(Slope)
161 Если (Slope > Slope::RightSlope)
163   Записывает в Slope значение Slope::PiSlope - Slope
166 Возвращает Slope
```

<a id="sym-1276226"></a>

## UE::CADKernel::SwapSlopeOrientation

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/SlopeUtils.h, строка 174 · function

```
double UE::CADKernel::SwapSlopeOrientation(double Slope)
```

AST · строки 174–178

```
176 Объявляет — const double SwapedSlope = Slope < Slope::PiSlope ? Slope + Slope::PiSlope : Slope - Slope::PiSlope;
177 Возвращает TransformIntoPositiveSlope(SwapedSlope)
```

<a id="sym-1276227"></a>

## UE::CADKernel::ComputeSlope

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/SlopeUtils.h, строка 180 · function

```
double UE::CADKernel::ComputeSlope(const FVector2d & StartPoint,const FVector2d & EndPoint)
```

AST · строки 180–262

```
182 Объявляет — double DeltaU = EndPoint.X - StartPoint.X;
183 Объявляет — double DeltaV = EndPoint.Y - StartPoint.Y;
184 Объявляет — double Delta;
186 Если (FMath::Abs(DeltaU) < DOUBLE_SMALL_NUMBER && FMath::Abs(DeltaV) < DOUBLE_SMALL_NUMBER)
188   Возвращает 0
191 Если (DeltaU > DOUBLE_SMALL_NUMBER)
193   Если (DeltaV > DOUBLE_SMALL_NUMBER)
195     Если (DeltaU > DeltaV)
197       Записывает в Delta значение DeltaV / DeltaU
199     Иначе
201       Записывает в Delta значение 2. - DeltaU / DeltaV
204   Иначе
206     Если (DeltaU > -DeltaV)
208       Записывает в Delta значение 8. + DeltaV / DeltaU
210     Иначе
210       Если (fabs(DeltaV) > DOUBLE_SMALL_NUMBER)
212         Записывает в Delta значение 6. - DeltaU / DeltaV
214       Иначе
216         Записывает в Delta значение 8.
220 Иначе
220   Если (-DeltaU > DOUBLE_SMALL_NUMBER)
222     Если (DeltaV > DOUBLE_SMALL_NUMBER)
224       Если (-DeltaU > DeltaV)
226         Записывает в Delta значение 4. + DeltaV / DeltaU
228       Иначе
230         Записывает в Delta значение 2. - DeltaU / DeltaV
233     Иначе
235       Если (-DeltaU > -DeltaV)
237         Записывает в Delta значение 4. + DeltaV / DeltaU
239       Иначе
239         Если (fabs(DeltaV) > DOUBLE_SMALL_NUMBER)
241           Записывает в Delta значение 6. - DeltaU / DeltaV
243         Иначе
245           Записывает в Delta значение 4.
249   Иначе
251     Если (DeltaV > 0)
253       Записывает в Delta значение 2.
255     Иначе
257       Записывает в Delta значение 6.
261 Возвращает Delta
```

<a id="sym-1276228"></a>

## UE::CADKernel::ComputeSlope

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/SlopeUtils.h, строка 268 · function

```
double UE::CADKernel::ComputeSlope(const FVector2d & StartPoint,const FVector2d & EndPoint,double ReferenceSlope)
```

AST · строки 268–272

```
270 Объявляет — const double Slope = ComputeSlope(StartPoint, EndPoint);
271 Возвращает Slope - ReferenceSlope
```

<a id="sym-1276229"></a>

## UE::CADKernel::ComputeSlope

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/SlopeUtils.h, строка 278 · function

```
double UE::CADKernel::ComputeSlope(const FVector2d & StartPoint,const FVector2d & EndPoint1,const FVector2d & EndPoint2)
```

AST · строки 278–283

```
280 Объявляет — const double ReferenceSlope = ComputeSlope(StartPoint, EndPoint1);
281 Объявляет — const double Slope = ComputeSlope(StartPoint, EndPoint2);
282 Возвращает Slope - ReferenceSlope
```

<a id="sym-1276230"></a>

## UE::CADKernel::ComputePositiveSlope

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/SlopeUtils.h, строка 290 · function

```
double UE::CADKernel::ComputePositiveSlope(const FVector2d & StartPoint,const FVector2d & EndPoint,double ReferenceSlope)
```

AST · строки 290–294

```
292 Объявляет — double Slope = ComputeSlope(StartPoint, EndPoint, ReferenceSlope);
293 Возвращает TransformIntoPositiveSlope(Slope)
```

<a id="sym-1276231"></a>

## UE::CADKernel::ComputePositiveSlope

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/SlopeUtils.h, строка 300 · function

```
double UE::CADKernel::ComputePositiveSlope(const FVector2d & StartPoint,const FVector2d & EndPoint1,const FVector2d & EndPoint2)
```

AST · строки 300–304

```
302 Объявляет — double Slope = ComputeSlope(StartPoint, EndPoint1, EndPoint2);
303 Возвращает TransformIntoPositiveSlope(Slope)
```

<a id="sym-1276232"></a>

## UE::CADKernel::ClockwiseSlope

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/SlopeUtils.h, строка 306 · function

```
double UE::CADKernel::ClockwiseSlope(const FVector2d & StartPoint,const FVector2d & EndPoint,double ReferenceSlope)
```

AST · строки 306–309

```
308 Возвращает TransformIntoClockwiseSlope(ComputePositiveSlope(StartPoint, EndPoint, ReferenceSlope))
```

<a id="sym-1276233"></a>

## UE::CADKernel::CounterClockwiseSlope

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/SlopeUtils.h, строка 311 · function

```
double UE::CADKernel::CounterClockwiseSlope(const FVector2d & StartPoint,const FVector2d & EndPoint,double ReferenceSlope)
```

Возвращает результат ComputePositiveSlope с аргументами StartPoint, EndPoint, ReferenceSlope. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 311–314

```
313 Возвращает ComputePositiveSlope(StartPoint, EndPoint, ReferenceSlope)
```

<a id="sym-1276234"></a>

## UE::CADKernel::ComputeOrientedSlope

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/SlopeUtils.h, строка 320 · function

```
double UE::CADKernel::ComputeOrientedSlope(const FVector2d & StartPoint,const FVector2d & EndPoint,double ReferenceSlope)
```

AST · строки 320–323

```
322 Возвращает TransformIntoOrientedSlope(ComputeSlope(StartPoint, EndPoint, ReferenceSlope))
```

<a id="sym-1276235"></a>

## UE::CADKernel::ComputeOrientedSlope

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/SlopeUtils.h, строка 329 · function

```
double UE::CADKernel::ComputeOrientedSlope(const FVector2d & StartPoint,const FVector2d & EndPoint1,const FVector2d & EndPoint2)
```

AST · строки 329–332

```
331 Возвращает TransformIntoOrientedSlope(ComputeSlope(StartPoint, EndPoint1, EndPoint2))
```

<a id="sym-1276236"></a>

## UE::CADKernel::ComputeUnorientedSlope

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/SlopeUtils.h, строка 337 · function

```
double UE::CADKernel::ComputeUnorientedSlope(const FVector2d & StartPoint,const FVector2d & EndPoint,double ReferenceSlope)
```

AST · строки 337–341

```
339 Объявляет — const double Slope = ComputeSlope(StartPoint, EndPoint, ReferenceSlope);
340 Возвращает TransformIntoUnorientedSlope(Slope)
```

<a id="sym-1276237"></a>

## UE::CADKernel::ComputeSlopeRelativeToNearestAxis

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/SlopeUtils.h, строка 349 · function

```
double UE::CADKernel::ComputeSlopeRelativeToNearestAxis(const FVector2d & StartPoint,const FVector2d & EndPoint)
```

AST · строки 349–366

```
351 Объявляет — double Slope = TransformIntoUnorientedSlope(ComputeSlope(StartPoint, EndPoint));
352 Если (Slope > Slope::RightSlope)
354   Записывает в Slope значение Slope::PiSlope - Slope
360 Если (Slope > Slope::QuaterPiSlope)
362   Записывает в Slope значение Slope::RightSlope - Slope
365 Возвращает Slope
```

<a id="sym-1276238"></a>

## UE::CADKernel::ComputeSlopeRelativeToReferenceAxis

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/SlopeUtils.h, строка 373 · function

```
double UE::CADKernel::ComputeSlopeRelativeToReferenceAxis(const FVector2d & StartPoint,const FVector2d & EndPoint,double ReferenceAxisSlope)
```

AST · строки 373–377

```
375 Объявляет — const double Slope = ComputeSlope(StartPoint, EndPoint, ReferenceAxisSlope);
376 Возвращает TransformIntoSlopeRelativeToReferenceAxis(Slope)
```

<a id="sym-1276239"></a>

## UE::CADKernel::ComputeUnorientedSlope

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/SlopeUtils.h, строка 382 · function

```
double UE::CADKernel::ComputeUnorientedSlope(const FVector2d & StartPoint,const FVector2d & EndPoint1,const FVector2d & EndPoint2)
```

AST · строки 382–385

```
384 Возвращает TransformIntoUnorientedSlope(ComputeSlope(StartPoint, EndPoint1, EndPoint2))
```

<a id="sym-1276240"></a>

## UE::CADKernel::IsPointPInsideSectorABC

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/SlopeUtils.h, строка 401 · function

```
bool UE::CADKernel::IsPointPInsideSectorABC(const FVector2d & PointA,const FVector2d & PointB,const FVector2d & PointC,const FVector2d & PointP,const double FlatAngle)
```

AST · строки 401–411

```
403 Объявляет — double SlopWithNextBoundary = ComputeSlope(PointB, PointC);
404 Объявляет — double BoundaryDeltaSlope = ComputePositiveSlope(PointB, PointA, SlopWithNextBoundary);
405 Объявляет — double SegmentSlope = ComputePositiveSlope(PointB, PointP, SlopWithNextBoundary);
406 Если (SegmentSlope < FlatAngle || SegmentSlope + FlatAngle > BoundaryDeltaSlope)
408   Возвращает false
410 Возвращает true
```

<a id="sym-1276241"></a>

## UE::CADKernel::ArePointsInsideSectorABC

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/SlopeUtils.h, строка 426 · function

```
bool UE::CADKernel::ArePointsInsideSectorABC(const FVector2d & PointA,const FVector2d & PointB,const FVector2d & PointC,const TArray<const FVector2d * > & Points,const double FlatAngle=-DOUBLE_SMALL_NUMBER)
```

AST · строки 426–448

```
428 Объявляет — double SlopWithNextBoundary = ComputeSlope(PointB, PointC);
429 Объявляет — double BoundaryDeltaSlope = ComputePositiveSlope(PointB, PointA, SlopWithNextBoundary);
431 Возвращает Algo::AllOf(Points, [&](const FVector2d* PointP) { double DeltaU = PointB.X - PointP->X; double DeltaV = PointB.Y - PointP->Y; if (FMath::Abs(DeltaU) < DOUBLE_SMALL_NUMBER && FMath::Abs(DeltaV) < DOUBLE_SMALL_NUMBER) { return true; } double SegmentSlope = ComputePositiveSlope(PointB, *PointP, SlopWithNextBoundary); if (SegmentSlope < FlatAngle || SegmentSlope + FlatAngle > BoundaryDeltaSlope) { return false; } return true; })
```

<a id="sym-1276242"></a>

## UE::CADKernel::ArePointsInsideSectorABC::__anon0b119bd90102

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/SlopeUtils.h, строка 432 · function

```
UE::CADKernel::ArePointsInsideSectorABC::__anon0b119bd90102(const FVector2d* PointP)
```

Лямбда AST · строки 432–447

```
431 Захват лямбды — [&]
433 Объявляет — double DeltaU = PointB.X - PointP->X;
434 Объявляет — double DeltaV = PointB.Y - PointP->Y;
436 Если (FMath::Abs(DeltaU) < DOUBLE_SMALL_NUMBER && FMath::Abs(DeltaV) < DOUBLE_SMALL_NUMBER)
438   Возвращает true
441 Объявляет — double SegmentSlope = ComputePositiveSlope(PointB, *PointP, SlopWithNextBoundary);
442 Если (SegmentSlope < FlatAngle || SegmentSlope + FlatAngle > BoundaryDeltaSlope)
444   Возвращает false
446 Возвращает true
```

<a id="sym-1276243"></a>

## UE::CADKernel::SlopeToVector

Source/Runtime/Datasmith/CADKernel/Base/Public/Math/SlopeUtils.h, строка 450 · function

```
FVector2d UE::CADKernel::SlopeToVector(const double Slope)
```

AST · строки 450–501

```
452 Объявляет — int32 SlopeStep = (int32)(Slope);
453 Объявляет — FVector2d Vector = FVector2d::ZeroVector;
454 Выбор ветви — switch (SlopeStep)
456   Ветка 0
458     Записывает в Vector[0] значение 1.
459     Записывает в Vector[1] значение Slope
460     Выходит из ближайшего цикла или switch — break;
461   Ветка 1
463     Записывает в Vector[0] значение 2. - Slope
464     Записывает в Vector[1] значение 1.
465     Выходит из ближайшего цикла или switch — break;
466   Ветка 2
468     Записывает в Vector[0] значение 2. - Slope
469     Записывает в Vector[1] значение 1.
470     Выходит из ближайшего цикла или switch — break;
471   Ветка 3
473     Записывает в Vector[0] значение -1.
474     Записывает в Vector[1] значение 4. - Slope
475     Выходит из ближайшего цикла или switch — break;
476   Ветка 4
478     Записывает в Vector[0] значение -1.
479     Записывает в Vector[1] значение 4. - Slope
480     Выходит из ближайшего цикла или switch — break;
481   Ветка 5
483     Записывает в Vector[0] значение Slope - 6.
484     Записывает в Vector[1] значение -1.
485     Выходит из ближайшего цикла или switch — break;
486   Ветка 6
488     Записывает в Vector[0] значение Slope - 6.
489     Записывает в Vector[1] значение -1.
490     Выходит из ближайшего цикла или switch — break;
491   Ветка 7
493     Записывает в Vector[0] значение 1.
494     Записывает в Vector[1] значение Slope - 8.
495     Выходит из ближайшего цикла или switch — break;
496   Ветка default
497     Выходит из ближайшего цикла или switch — break;
500 Возвращает Vector
```

<a id="sym-1276244"></a>

## UE::CADKernel::FCriterion::FCriterion

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Criteria/Criterion.h, строка 29 · prototype

```
UE::CADKernel::FCriterion::FCriterion()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1276245"></a>

## UE::CADKernel::FCriterion::Serialize

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Criteria/Criterion.h, строка 33 · function

```
void UE::CADKernel::FCriterion::Serialize(FCADKernelArchive & Ar)
```

AST · строки 33–42

```
36 Если (Ar.IsSaving())
38   Объявляет — ECriterion CriterionType = GetCriterionType();
39   Операция — Ar << CriterionType
41 Вызывает FEntity::Serialize(Ar)
```

<a id="sym-1276246"></a>

## UE::CADKernel::FCriterion::Deserialize

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Criteria/Criterion.h, строка 47 · prototype

```
TSharedPtr<FCriterion> UE::CADKernel::FCriterion::Deserialize(FCADKernelArchive & Archive)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274325)

Комментарий исходника

```
Specific method for curve family to instantiate the correct derived class of FCurve
```

<a id="sym-1276247"></a>

## UE::CADKernel::FCriterion::CreateCriterion

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Criteria/Criterion.h, строка 49 · prototype

```
TSharedPtr<FCriterion> UE::CADKernel::FCriterion::CreateCriterion(ECriterion type,double value=0.)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274326)

<a id="sym-1276248"></a>

## UE::CADKernel::FCriterion::GetInfo

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Criteria/Criterion.h, строка 52 · prototype

```
FInfoEntity & UE::CADKernel::FCriterion::GetInfo(FInfoEntity &) const
```

[Разбор связанной реализации](symbols-1275.md#sym-1274328)

<a id="sym-1276249"></a>

## UE::CADKernel::FCriterion::GetEntityType

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Criteria/Criterion.h, строка 55 · function

```
EEntity UE::CADKernel::FCriterion::GetEntityType() const
```

AST · строки 55–58

```
57 Возвращает EEntity::Criterion
```

<a id="sym-1276250"></a>

## UE::CADKernel::FCriterion::ApplyOnEdgeParameters

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Criteria/Criterion.h, строка 64 · prototype

```
void UE::CADKernel::FCriterion::ApplyOnEdgeParameters(FTopologicalEdge & Edge,const TArray<double> & Coordinates,const TArray<FCurvePoint> & Points) const
```

[Разбор связанной реализации](symbols-1275.md#sym-1274324)

Комментарий исходника

```
Sag & Angle criterion.pdf
https://docs.google.com/presentation/d/1bUnrRFWCW3sDn9ngb9ftfQS-2JxNJaUZlh783hZMMEw/edit?usp=sharing
```

<a id="sym-1276251"></a>

## UE::CADKernel::FCriterion::GetCriterionType

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Criteria/Criterion.h, строка 66 · prototype

```
ECriterion UE::CADKernel::FCriterion::GetCriterionType() const
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1276252"></a>

## UE::CADKernel::FCriterion::GetCriterionName

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Criteria/Criterion.h, строка 68 · function

```
FString UE::CADKernel::FCriterion::GetCriterionName()
```

AST · строки 68–71

```
70 Возвращает CriterionTypeNames[(int32)GetCriterionType()]
```

<a id="sym-1276253"></a>

## UE::CADKernel::FCriterion::Value

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Criteria/Criterion.h, строка 73 · prototype

```
double UE::CADKernel::FCriterion::Value() const
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1276254"></a>

## UE::CADKernel::FCriterion::EvaluateSag

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Criteria/Criterion.h, строка 75 · function

```
double UE::CADKernel::FCriterion::EvaluateSag(const FVector & PointPoint,const FVector & PointNext,const FVector & PointMiddle,double & Length)
```

AST · строки 75–100

```
77 Объявляет — FVector ChordVec = PointNext - PointPoint;
78 Объявляет — FVector MiddleVec = PointMiddle - PointPoint;
80 Объявляет — double Sag = 0.0;
81 Объявляет — double NormSqrVec = ChordVec | ChordVec;
82 Записывает в Length значение sqrt(NormSqrVec)
84 Если (NormSqrVec > DOUBLE_SMALL_NUMBER)
86   Объявляет — FVector VecSag = ChordVec ^ MiddleVec;
87   Объявляет — double NormSqrSag = VecSag | VecSag;
88   Записывает в Sag значение NormSqrSag / NormSqrVec
90   Если (Sag < SMALL_NUMBER_SQUARE)
92     Записывает в Sag значение 0.
94   Иначе
96     Записывает в Sag значение sqrt(Sag)
99 Возвращает Sag
```

<a id="sym-1276255"></a>

## UE::CADKernel::FCriterion::IsAppliedBetweenBreaks

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Criteria/Criterion.h, строка 102 · function

```
bool UE::CADKernel::FCriterion::IsAppliedBetweenBreaks() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 102–105

```
104 Возвращает false
```

<a id="sym-1276256"></a>

## UE::CADKernel::FCriterion::GetCriterionName

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Criteria/Criterion.h, строка 107 · function

```
FString UE::CADKernel::FCriterion::GetCriterionName(ECriterion CriterionType)
```

AST · строки 107–110

```
109 Возвращает CriterionTypeNames[(int32)CriterionType]
```

<a id="sym-1276257"></a>

## UE::CADKernel::FCriterion::DefaultValue

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Criteria/Criterion.h, строка 113 · prototype

```
double UE::CADKernel::FCriterion::DefaultValue(ECriterion type)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274327)

<a id="sym-1276258"></a>

## UE::CADKernel::FCriterion::UpdateDelta

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Criteria/Criterion.h, строка 125 · function

```
void UE::CADKernel::FCriterion::UpdateDelta(double InDeltaU,double InUSag,double InDiagonalSag,double InVSag,double ChordLength,double DiagonalLength,double & OutDeltaUMax,double & OutDeltaUMin,FIsoCurvature & SurfaceCurvature) const
```

AST · строки 125–136

```
128 Объявляет — const double DiagonalSagU = FMath::Abs(InDiagonalSag - InVSag) * ChordLength / DiagonalLength;
129 Записывает в InUSag значение FMath::Max(InUSag, DiagonalSagU)
131 Если (InUSag > DOUBLE_SMALL_NUMBER)
133   Объявляет — const double CriterionDeltaUMax = ComputeDeltaU(ChordLength, InDeltaU, InUSag);
134   Вызывает UpdateWithUMaxValue(CriterionDeltaUMax, OutDeltaUMax, OutDeltaUMin)
```

<a id="sym-1276259"></a>

## UE::CADKernel::FCriterion::ComputeDeltaU

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Criteria/Criterion.h, строка 140 · function

```
double UE::CADKernel::FCriterion::ComputeDeltaU(double ChordLength,double DeltaU,double Sag) const
```

AST · строки 140–144

```
142 Вызывает ensureCADKernel(false)
143 Возвращает 0.0
```

<a id="sym-1276260"></a>

## UE::CADKernel::FCriterion::UpdateWithUMaxValue

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Criteria/Criterion.h, строка 149 · function

```
void UE::CADKernel::FCriterion::UpdateWithUMaxValue(double NewMaxValue,double & OutDeltaUMax,const double & OutDeltaUMin) const
```

AST · строки 149–162

```
151 Если (NewMaxValue < OutDeltaUMax)
153   Если (NewMaxValue < OutDeltaUMin)
155     Записывает в OutDeltaUMax значение OutDeltaUMin
157   Иначе
159     Записывает в OutDeltaUMax значение NewMaxValue
```

<a id="sym-1276261"></a>

## UE::CADKernel::FCriterion::UpdateWithUMinValue

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Criteria/Criterion.h, строка 169 · function

```
void UE::CADKernel::FCriterion::UpdateWithUMinValue(double NewMinValue,double & OutDeltaUMax,double & OutDeltaUMin) const
```

AST · строки 169–179

```
171 Если (OutDeltaUMin < NewMinValue)
173   Записывает в OutDeltaUMin значение NewMinValue
175 Если (OutDeltaUMax < NewMinValue)
177   Записывает в OutDeltaUMax значение NewMinValue
```

<a id="sym-1276262"></a>

## UE::CADKernel::GridSpace::ToString

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/MeshEnum.h, строка 43 · function

```
FString UE::CADKernel::GridSpace::ToString(EGridSpace Space)
```

AST · строки 43–56

```
45 Выбор ветви — switch (Space)
47   Ветка Default2D
48     Возвращает FString("Default2D")
49   Ветка Scaled
50     Возвращает FString("Scaled")
51   Ветка UniformScaled
52     Возвращает FString("UniformScaled")
53   Ветка default
54     Возвращает FString()
```

<a id="sym-1276263"></a>

## UE::CADKernel::FMesher::FMesher

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Meshers/Mesher.h, строка 23 · prototype

```
UE::CADKernel::FMesher::FMesher(FModelMesh & InMeshModel,double GeometricTolerance,bool bActivateThinZoneMeshing)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274913)

<a id="sym-1276264"></a>

## UE::CADKernel::FMesher::MeshEntities

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Meshers/Mesher.h, строка 25 · prototype

```
void UE::CADKernel::FMesher::MeshEntities(TArray<FTopologicalShapeEntity * > & InEntities)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274914)

<a id="sym-1276265"></a>

## UE::CADKernel::FMesher::MeshEntity

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Meshers/Mesher.h, строка 27 · function

```
void UE::CADKernel::FMesher::MeshEntity(FTopologicalShapeEntity & InEntity)
```

AST · строки 27–32

```
29 Объявляет — TArray<FTopologicalShapeEntity*> Entities;
30 Вызывает Entities.Add(&InEntity)
31 Вызывает MeshEntities(Entities)
```

<a id="sym-1276266"></a>

## UE::CADKernel::FEdgeMesh::FEdgeMesh

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/EdgeMesh.h, строка 22 · function

```
UE::CADKernel::FEdgeMesh::FEdgeMesh(FModelMesh & Model,FTopologicalEntity & TopologicalEntity)
```

AST · строки 22–25

```
23 Инициализирует — : FMesh(Model, TopologicalEntity)
24 Пустое тело функции.
```

<a id="sym-1276267"></a>

## UE::CADKernel::FEdgeMesh::Mesh

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/EdgeMesh.h, строка 27 · function

```
void UE::CADKernel::FEdgeMesh::Mesh(int32 StartVertexNodeIndex,int32 EndVertexNodeIndex)
```

AST · строки 27–36

```
29 Вызывает EdgeVerticesIndex.Reserve(NodeCoordinates.Num() + 2)
30 Вызывает EdgeVerticesIndex.Add(StartVertexNodeIndex)
31 Цикл — for (int32 Index = StartNodeId; Index < NodeCoordinates.Num() + StartNodeId; ++Index)
33   Вызывает EdgeVerticesIndex.Add(Index)
35 Вызывает EdgeVerticesIndex.Add(EndVertexNodeIndex)
```

<a id="sym-1276268"></a>

## UE::CADKernel::FEdgeMesh::GetNodeCount

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/EdgeMesh.h, строка 38 · function

```
int32 UE::CADKernel::FEdgeMesh::GetNodeCount() const
```

Возвращает результат EdgeVerticesIndex.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает EdgeVerticesIndex.Num()
```

<a id="sym-1276269"></a>

## UE::CADKernel::FEdgeMesh::GetElementLengths

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/EdgeMesh.h, строка 43 · prototype

```
TArray<double> UE::CADKernel::FEdgeMesh::GetElementLengths() const
```

[Разбор связанной реализации](symbols-1276.md#sym-1275183)

<a id="sym-1276270"></a>

## UE::CADKernel::FEdgeSegment::FEdgeSegment

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/EdgeSegment.h, строка 45 · function

```
UE::CADKernel::FEdgeSegment::FEdgeSegment()
```

AST · строки 45–56

```
46 Инициализирует — : Edge(nullptr) , NextSegment(nullptr) , PreviousSegment(nullptr) , ClosedSegment(nullptr) , AxisMin(0.) , SquareDistanceToClosedSegment(HUGE_VALUE) , Length(-1.) , ChainIndex(Ident::Undefined) , Id(0)
55 Пустое тело функции.
```

<a id="sym-1276271"></a>

## UE::CADKernel::FEdgeSegment::FEdgeSegment

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/EdgeSegment.h, строка 58 · prototype

```
UE::CADKernel::FEdgeSegment::FEdgeSegment(const FEdgeSegment & Segment)
```

Явное объявление · строки 58–58

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1276272"></a>

## UE::CADKernel::FEdgeSegment::~FEdgeSegment

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/EdgeSegment.h, строка 60 · prototype

```
UE::CADKernel::FEdgeSegment::~FEdgeSegment()
```

Явное объявление · строки 60–60

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1276273"></a>

## UE::CADKernel::FEdgeSegment::SetBoundarySegment

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/EdgeSegment.h, строка 62 · function

```
void UE::CADKernel::FEdgeSegment::SetBoundarySegment(bool bInIsInnerLoop,FTopologicalEdge * InEdge,double InStartU,double InEndU,const FVector2d & InStartPoint,const FVector2d & InEndPoint)
```

AST · строки 62–87

```
64 Если (bInIsInnerLoop)
66   Вызывает SetInner()
69 Записывает в Edge значение InEdge
70 Записывает в Coordinates[ELimit::Start] значение InStartU
71 Записывает в Coordinates[ELimit::End] значение InEndU
72 Записывает в USSPoints[ELimit::Start] значение InStartPoint
73 Записывает в USSPoints[ELimit::End] значение InEndPoint
74 Записывает в NextSegment значение nullptr
75 Записывает в PreviousSegment значение nullptr
76 Записывает в ClosedSegment значение nullptr
78 Записывает в SquareDistanceToClosedSegment значение HUGE_VAL
79 Записывает в Length значение FVector2d::Distance(USSPoints[ELimit::Start], USSPoints[ELimit::End])
81 Записывает в Id значение ++LastId
82 Записывает в ChainIndex значение Ident::Undefined
84 Вызывает Boundary.Set(USSPoints[ELimit::Start], USSPoints[ELimit::End])
86 Записывает в AxisMin значение Boundary[EIso::IsoU].Min + Boundary[EIso::IsoV].Min
```

<a id="sym-1276274"></a>

## UE::CADKernel::FEdgeSegment::UpdateReferences

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/EdgeSegment.h, строка 89 · function

```
void UE::CADKernel::FEdgeSegment::UpdateReferences(TMap<int32,FEdgeSegment * > & Map)
```

AST · строки 89–110

```
91 Объявляет — TFunction<void(FEdgeSegment*&)> UpdateReference = [&](FEdgeSegment*& Reference) { if (Reference) { FEdgeSegment** NewReference = Map.Find(Reference->GetId()); if (NewReference) { Reference = *NewReference; } else { Reference = nullptr; } } };
107 Вызывает UpdateReference(NextSegment)
108 Вызывает UpdateReference(PreviousSegment)
109 Вызывает UpdateReference(ClosedSegment)
```

<a id="sym-1276275"></a>

## UE::CADKernel::FEdgeSegment::UpdateReferences::__anonb0dad8d00102

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/EdgeSegment.h, строка 92 · function

```
UE::CADKernel::FEdgeSegment::UpdateReferences::__anonb0dad8d00102(FEdgeSegment*& Reference)
```

Лямбда AST · строки 92–105

```
91 Захват лямбды — [&]
93 Если (Reference)
95   Объявляет — FEdgeSegment** NewReference = Map.Find(Reference->GetId());
96   Если (NewReference)
98     Записывает в Reference значение *NewReference
100   Иначе
102     Записывает в Reference значение nullptr
```

<a id="sym-1276276"></a>

## UE::CADKernel::FEdgeSegment::GetAxeMin

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/EdgeSegment.h, строка 112 · function

```
double UE::CADKernel::FEdgeSegment::GetAxeMin() const
```

AST · строки 112–115

```
114 Возвращает AxisMin
```

<a id="sym-1276277"></a>

## UE::CADKernel::FEdgeSegment::GetChainIndex

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/EdgeSegment.h, строка 117 · function

```
FIdent UE::CADKernel::FEdgeSegment::GetChainIndex() const
```

AST · строки 117–120

```
119 Возвращает ChainIndex
```

<a id="sym-1276278"></a>

## UE::CADKernel::FEdgeSegment::SetChainIndex

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/EdgeSegment.h, строка 122 · function

```
void UE::CADKernel::FEdgeSegment::SetChainIndex(FIdent index)
```

Выполняет присваивание ChainIndex из index. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 122–125

```
124 Записывает в ChainIndex значение index
```

<a id="sym-1276279"></a>

## UE::CADKernel::FEdgeSegment::IsInner

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/EdgeSegment.h, строка 127 · function

```
bool UE::CADKernel::FEdgeSegment::IsInner() const
```

AST · строки 127–130

```
129 Возвращает ((States & EHaveStates::IsInner) == EHaveStates::IsInner)
```

<a id="sym-1276280"></a>

## UE::CADKernel::FEdgeSegment::SetInner

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/EdgeSegment.h, строка 132 · function

```
void UE::CADKernel::FEdgeSegment::SetInner()
```

AST · строки 132–135

```
134 Обновляет States операцией |= с EHaveStates::IsInner
```

<a id="sym-1276281"></a>

## UE::CADKernel::FEdgeSegment::GetId

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/EdgeSegment.h, строка 137 · function

```
FIdent UE::CADKernel::FEdgeSegment::GetId() const
```

AST · строки 137–140

```
139 Возвращает Id
```

<a id="sym-1276282"></a>

## UE::CADKernel::FEdgeSegment::GetEdge

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/EdgeSegment.h, строка 142 · function

```
FTopologicalEdge * UE::CADKernel::FEdgeSegment::GetEdge() const
```

AST · строки 142–145

```
144 Возвращает Edge
```

<a id="sym-1276283"></a>

## UE::CADKernel::FEdgeSegment::GetLength

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/EdgeSegment.h, строка 147 · function

```
double UE::CADKernel::FEdgeSegment::GetLength() const
```

AST · строки 147–150

```
149 Возвращает Length
```

<a id="sym-1276284"></a>

## UE::CADKernel::FEdgeSegment::GetCenter

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/EdgeSegment.h, строка 155 · function

```
FVector2d UE::CADKernel::FEdgeSegment::GetCenter() const
```

AST · строки 155–158

```
157 Возвращает (USSPoints[ELimit::Start] + USSPoints[ELimit::End]) * 0.5
```

<a id="sym-1276285"></a>

## UE::CADKernel::FEdgeSegment::ComputeEdgePoint

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/EdgeSegment.h, строка 163 · function

```
FVector2d UE::CADKernel::FEdgeSegment::ComputeEdgePoint(double EdgeParamU) const
```

AST · строки 163–167

```
165 Объявляет — double SegmentParamS = (EdgeParamU - Coordinates[ELimit::Start]) / (Coordinates[ELimit::End] - Coordinates[ELimit::Start]);
166 Возвращает USSPoints[ELimit::Start] + (USSPoints[ELimit::End] - USSPoints[ELimit::Start]) * SegmentParamS
```

<a id="sym-1276286"></a>

## UE::CADKernel::FEdgeSegment::GetExtemity

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/EdgeSegment.h, строка 172 · function

```
const FVector2d & UE::CADKernel::FEdgeSegment::GetExtemity(const ELimit Limit) const
```

Возвращает результат индексирования USSPoints значением Limit. Проверка допустимости индекса внутри оператора [] зависит от типа USSPoints.

Границы Ctags · строки 172–175

```
174 Возвращает USSPoints[Limit]
```

<a id="sym-1276287"></a>

## UE::CADKernel::FEdgeSegment::GetCoordinate

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/EdgeSegment.h, строка 177 · function

```
double UE::CADKernel::FEdgeSegment::GetCoordinate(const ELimit Limit) const
```

Возвращает результат индексирования Coordinates значением Limit. Проверка допустимости индекса внутри оператора [] зависит от типа Coordinates.

AST · строки 177–180

```
179 Возвращает Coordinates[Limit]
```

<a id="sym-1276288"></a>

## UE::CADKernel::FEdgeSegment::IsForward

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/EdgeSegment.h, строка 182 · function

```
bool UE::CADKernel::FEdgeSegment::IsForward() const
```

AST · строки 182–185

```
184 Возвращает (Coordinates[ELimit::End] - Coordinates[ELimit::Start]) >= 0
```

<a id="sym-1276289"></a>

## UE::CADKernel::FEdgeSegment::ComputeUnorientedSlopeOf

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/EdgeSegment.h, строка 190 · function

```
double UE::CADKernel::FEdgeSegment::ComputeUnorientedSlopeOf(const FEdgeSegment * Segment) const
```

AST · строки 190–194

```
192 Объявляет — double ReferenceSlope = ComputeSlope(USSPoints[ELimit::Start], USSPoints[ELimit::End]);
193 Возвращает ComputeUnorientedSlope(Segment->USSPoints[ELimit::Start], Segment->USSPoints[ELimit::End], ReferenceSlope)
```

<a id="sym-1276290"></a>

## UE::CADKernel::FEdgeSegment::ComputeOrientedSlopeOf

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/EdgeSegment.h, строка 199 · function

```
double UE::CADKernel::FEdgeSegment::ComputeOrientedSlopeOf(const FEdgeSegment * Segment) const
```

AST · строки 199–203

```
201 Объявляет — double ReferenceSlope = ComputeSlope(USSPoints[ELimit::Start], USSPoints[ELimit::End]);
202 Возвращает ComputeOrientedSlope(Segment->USSPoints[ELimit::Start], Segment->USSPoints[ELimit::End], ReferenceSlope)
```

<a id="sym-1276291"></a>

## UE::CADKernel::FEdgeSegment::ComputeUnorientedSlopeOf

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/EdgeSegment.h, строка 208 · function

```
double UE::CADKernel::FEdgeSegment::ComputeUnorientedSlopeOf(const FVector2d & Middle,const FVector2d & Projection) const
```

AST · строки 208–212

```
210 Объявляет — double ReferenceSlope = ComputeSlope(USSPoints[ELimit::Start], USSPoints[ELimit::End]);
211 Возвращает ComputeUnorientedSlope(Projection, Middle, ReferenceSlope)
```

<a id="sym-1276292"></a>

## UE::CADKernel::FEdgeSegment::ComputeOrientedSlopeOf

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/EdgeSegment.h, строка 217 · function

```
double UE::CADKernel::FEdgeSegment::ComputeOrientedSlopeOf(const FVector2d & Middle,const FVector2d & Projection) const
```

AST · строки 217–221

```
219 Объявляет — double ReferenceSlope = ComputeSlope(USSPoints[ELimit::Start], USSPoints[ELimit::End]);
220 Возвращает ComputeOrientedSlope(Projection, Middle, ReferenceSlope)
```

<a id="sym-1276293"></a>

## UE::CADKernel::FEdgeSegment::GetNext

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/EdgeSegment.h, строка 223 · function

```
FEdgeSegment * UE::CADKernel::FEdgeSegment::GetNext() const
```

AST · строки 223–226

```
225 Возвращает NextSegment
```

<a id="sym-1276294"></a>

## UE::CADKernel::FEdgeSegment::GetPrevious

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/EdgeSegment.h, строка 228 · function

```
FEdgeSegment * UE::CADKernel::FEdgeSegment::GetPrevious() const
```

AST · строки 228–231

```
230 Возвращает PreviousSegment
```

<a id="sym-1276295"></a>

## UE::CADKernel::FEdgeSegment::GetCloseSegment

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/EdgeSegment.h, строка 233 · function

```
FEdgeSegment * UE::CADKernel::FEdgeSegment::GetCloseSegment() const
```

AST · строки 233–236

```
235 Возвращает ClosedSegment
```

<a id="sym-1276296"></a>

## UE::CADKernel::FEdgeSegment::ResetCloseData

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/EdgeSegment.h, строка 238 · function

```
void UE::CADKernel::FEdgeSegment::ResetCloseData()
```

AST · строки 238–246

```
240 Если (ClosedSegment->ClosedSegment == this)
242   Записывает в ClosedSegment->ClosedSegment значение nullptr
244 Записывает в ClosedSegment значение nullptr
245 Записывает в SquareDistanceToClosedSegment значение HUGE_VAL
```

<a id="sym-1276297"></a>

## UE::CADKernel::FEdgeSegment::SetCloseSegment

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/EdgeSegment.h, строка 248 · function

```
void UE::CADKernel::FEdgeSegment::SetCloseSegment(FEdgeSegment * InSegmentA,double InDistance)
```

AST · строки 248–258

```
250 Записывает в ClosedSegment значение InSegmentA
251 Записывает в SquareDistanceToClosedSegment значение InDistance
253 Если (InDistance < InSegmentA->SquareDistanceToClosedSegment)
255   Записывает в InSegmentA->ClosedSegment значение this
256   Записывает в InSegmentA->SquareDistanceToClosedSegment значение InDistance
```

<a id="sym-1276298"></a>

## UE::CADKernel::FEdgeSegment::GetCloseSquareDistance

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/EdgeSegment.h, строка 260 · function

```
double UE::CADKernel::FEdgeSegment::GetCloseSquareDistance() const
```

AST · строки 260–263

```
262 Возвращает SquareDistanceToClosedSegment
```

<a id="sym-1276299"></a>

## UE::CADKernel::FEdgeSegment::SetNext

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/EdgeSegment.h, строка 265 · function

```
void UE::CADKernel::FEdgeSegment::SetNext(FEdgeSegment * Segment)
```

AST · строки 265–269

```
267 Записывает в NextSegment значение Segment
268 Вызывает Segment->SetPrevious(this)
```

<a id="sym-1276300"></a>

## UE::CADKernel::FEdgeSegment::ComputeEdgeCoordinate

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/EdgeSegment.h, строка 271 · function

```
double UE::CADKernel::FEdgeSegment::ComputeEdgeCoordinate(const double SegmentU) const
```

AST · строки 271–274

```
273 Возвращает Coordinates[ELimit::Start] + (Coordinates[ELimit::End] - Coordinates[ELimit::Start]) * SegmentU
```

<a id="sym-1276301"></a>

## UE::CADKernel::FEdgeSegment::ComputeDeltaU

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/EdgeSegment.h, строка 277 · function

```
double UE::CADKernel::FEdgeSegment::ComputeDeltaU(const double DeltaLength) const
```

AST · строки 277–280

```
279 Возвращает FMath::Abs(Coordinates[ELimit::End] - Coordinates[ELimit::Start]) * DeltaLength / Length
```

<a id="sym-1276302"></a>

## UE::CADKernel::FEdgeSegment::ProjectPoint

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/EdgeSegment.h, строка 282 · function

```
FVector2d UE::CADKernel::FEdgeSegment::ProjectPoint(const FVector2d & PointToProject,double & SegmentU) const
```

AST · строки 282–285

```
284 Возвращает ProjectPointOnSegment<FVector2d>(PointToProject, USSPoints[ELimit::Start], USSPoints[ELimit::End], SegmentU, true)
```

<a id="sym-1276303"></a>

## UE::CADKernel::FEdgeSegment::SetPrevious

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/EdgeSegment.h, строка 288 · function

```
void UE::CADKernel::FEdgeSegment::SetPrevious(FEdgeSegment * Segment)
```

Выполняет присваивание PreviousSegment из Segment. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 288–291

```
290 Записывает в PreviousSegment значение Segment
```

<a id="sym-1276304"></a>

## UE::CADKernel::FFaceMesh::FFaceMesh

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/FaceMesh.h, строка 32 · function

```
UE::CADKernel::FFaceMesh::FFaceMesh(FModelMesh & InMeshModel,FTopologicalEntity & InTopologicalEntity)
```

AST · строки 32–35

```
33 Инициализирует — : FMesh(InMeshModel, InTopologicalEntity)
34 Пустое тело функции.
```

<a id="sym-1276305"></a>

## UE::CADKernel::FFaceMesh::Init

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/FaceMesh.h, строка 37 · function

```
void UE::CADKernel::FFaceMesh::Init(int32 TriangleNum,int32 VertexNum)
```

AST · строки 37–44

```
39 Вызывает TrianglesVerticesIndex.Reserve(TriangleNum * 3)
41 Вызывает VerticesGlobalIndex.Reserve(VertexNum)
42 Вызывает Normals.Reserve(VertexNum)
43 Вызывает UVMap.Reserve(VertexNum)
```

<a id="sym-1276306"></a>

## UE::CADKernel::FFaceMesh::AddTriangle

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/FaceMesh.h, строка 46 · function

```
void UE::CADKernel::FFaceMesh::AddTriangle(int32 IndexA,int32 IndexB,int32 IndexC)
```

AST · строки 46–56

```
48 Если (VerticesGlobalIndex[IndexA] == VerticesGlobalIndex[IndexB] || VerticesGlobalIndex[IndexA] == VerticesGlobalIndex[IndexC] || VerticesGlobalIndex[IndexB] == VerticesGlobalIndex[IndexC])
50   Завершает вызов без значения
53 Вызывает TrianglesVerticesIndex.Add(IndexA)
54 Вызывает TrianglesVerticesIndex.Add(IndexB)
55 Вызывает TrianglesVerticesIndex.Add(IndexC)
```

<a id="sym-1276307"></a>

## UE::CADKernel::FFaceMesh::InverseOrientation

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/FaceMesh.h, строка 58 · prototype

```
void UE::CADKernel::FFaceMesh::InverseOrientation()
```

[Разбор связанной реализации](symbols-1275.md#sym-1274945)

<a id="sym-1276308"></a>

## UE::CADKernel::FFaceMesh::GetNodeIdToCoordinates

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/FaceMesh.h, строка 60 · prototype

```
void UE::CADKernel::FFaceMesh::GetNodeIdToCoordinates(TMap<int32,const FVector * > & NodeIdToCoordinates) const
```

[Разбор связанной реализации](symbols-1275.md#sym-1274944)

<a id="sym-1276309"></a>

## UE::CADKernel::FMesh::FMesh

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/Mesh.h, строка 29 · function

```
UE::CADKernel::FMesh::FMesh(FModelMesh & InMeshModel,FTopologicalEntity & InTopologicalEntity)
```

AST · строки 29–37

```
30 Инициализирует — : FEntityGeom() , ModelMesh(InMeshModel) , TopologicalEntity(InTopologicalEntity) , StartNodeId(0) , LastNodeIndex(0) , MeshModelIndex(0)
36 Пустое тело функции.
```

<a id="sym-1276310"></a>

## UE::CADKernel::FMesh::~FMesh

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/Mesh.h, строка 39 · prototype

```
UE::CADKernel::FMesh::~FMesh()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1276311"></a>

## UE::CADKernel::FMesh::GetInfo

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/Mesh.h, строка 42 · prototype

```
FInfoEntity & UE::CADKernel::FMesh::GetInfo(FInfoEntity &) const
```

[Разбор связанной реализации](symbols-1276.md#sym-1275185)

<a id="sym-1276312"></a>

## UE::CADKernel::FMesh::GetEntityType

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/Mesh.h, строка 45 · function

```
EEntity UE::CADKernel::FMesh::GetEntityType() const
```

AST · строки 45–48

```
47 Возвращает EEntity::Mesh
```

<a id="sym-1276313"></a>

## UE::CADKernel::FMesh::GetNodeCoordinates

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/Mesh.h, строка 50 · function

```
TArray<FVector> & UE::CADKernel::FMesh::GetNodeCoordinates()
```

Границы Ctags · строки 50–53

```
52 Возвращает NodeCoordinates
```

<a id="sym-1276314"></a>

## UE::CADKernel::FMesh::GetNodeCoordinates

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/Mesh.h, строка 55 · function

```
const TArray<FVector> & UE::CADKernel::FMesh::GetNodeCoordinates() const
```

Границы Ctags · строки 55–58

```
57 Возвращает NodeCoordinates
```

<a id="sym-1276315"></a>

## UE::CADKernel::FMesh::RegisterCoordinates

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/Mesh.h, строка 60 · prototype

```
int32 UE::CADKernel::FMesh::RegisterCoordinates()
```

[Разбор связанной реализации](symbols-1276.md#sym-1275184)

<a id="sym-1276316"></a>

## UE::CADKernel::FMesh::GetStartVertexId

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/Mesh.h, строка 62 · function

```
const int32 UE::CADKernel::FMesh::GetStartVertexId() const
```

AST · строки 62–65

```
64 Возвращает StartNodeId
```

<a id="sym-1276317"></a>

## UE::CADKernel::FMesh::GetLastVertexIndex

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/Mesh.h, строка 67 · function

```
const int32 UE::CADKernel::FMesh::GetLastVertexIndex() const
```

AST · строки 67–70

```
69 Возвращает LastNodeIndex
```

<a id="sym-1276318"></a>

## UE::CADKernel::FMesh::GetIndexInMeshModel

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/Mesh.h, строка 72 · function

```
const int32 UE::CADKernel::FMesh::GetIndexInMeshModel() const
```

AST · строки 72–75

```
74 Возвращает MeshModelIndex
```

<a id="sym-1276319"></a>

## UE::CADKernel::FMesh::GetMeshModel

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/Mesh.h, строка 77 · function

```
FModelMesh & UE::CADKernel::FMesh::GetMeshModel()
```

Границы Ctags · строки 77–80

```
79 Возвращает ModelMesh
```

<a id="sym-1276320"></a>

## UE::CADKernel::FMesh::GetMeshModel

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/Mesh.h, строка 82 · function

```
const FModelMesh & UE::CADKernel::FMesh::GetMeshModel() const
```

Границы Ctags · строки 82–85

```
84 Возвращает ModelMesh
```

<a id="sym-1276321"></a>

## UE::CADKernel::FMesh::GetGeometricEntity

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/Mesh.h, строка 87 · function

```
const FTopologicalEntity & UE::CADKernel::FMesh::GetGeometricEntity() const
```

Границы Ctags · строки 87–90

```
89 Возвращает TopologicalEntity
```

<a id="sym-1276322"></a>

## UE::CADKernel::FMesh::GetGeometricEntity

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/Mesh.h, строка 92 · function

```
FTopologicalEntity & UE::CADKernel::FMesh::GetGeometricEntity()
```

Границы Ctags · строки 92–95

```
94 Возвращает TopologicalEntity
```

<a id="sym-1276323"></a>

## UE::CADKernel::FModelMesh::FModelMesh

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/ModelMesh.h, строка 39 · function

```
UE::CADKernel::FModelMesh::FModelMesh()
```

AST · строки 39–43

```
40 Инициализирует — : FEntityGeom() , LastIdUsed(0)
42 Пустое тело функции.
```

<a id="sym-1276324"></a>

## UE::CADKernel::FModelMesh::GetGlobalPointCloud

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/ModelMesh.h, строка 47 · function

```
const TArray<TArray<FVector> * > & UE::CADKernel::FModelMesh::GetGlobalPointCloud() const
```

Границы Ctags · строки 47–47

```
47 Возвращает GlobalPointCloud
```

<a id="sym-1276325"></a>

## UE::CADKernel::FModelMesh::GetFaceCount

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/ModelMesh.h, строка 49 · function

```
int32 UE::CADKernel::FModelMesh::GetFaceCount() const
```

Возвращает результат FaceMeshes.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–52

```
51 Возвращает FaceMeshes.Num()
```

<a id="sym-1276326"></a>

## UE::CADKernel::FModelMesh::GetVertexCount

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/ModelMesh.h, строка 54 · function

```
int32 UE::CADKernel::FModelMesh::GetVertexCount() const
```

AST · строки 54–57

```
56 Возвращает LastIdUsed
```

<a id="sym-1276327"></a>

## UE::CADKernel::FModelMesh::GetTriangleCount

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/ModelMesh.h, строка 59 · prototype

```
int32 UE::CADKernel::FModelMesh::GetTriangleCount() const
```

[Разбор связанной реализации](symbols-1276.md#sym-1275192)

<a id="sym-1276328"></a>

## UE::CADKernel::FModelMesh::SpawnIdent

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/ModelMesh.h, строка 61 · function

```
void UE::CADKernel::FModelMesh::SpawnIdent(FDatabase & Database)
```

AST · строки 61–71

```
63 Если (!FEntity::SetId(Database))
65   Завершает вызов без значения
68 Вызывает SpawnIdentOnEntities((TArray<FEntity*>&) VertexMeshes, Database)
69 Вызывает SpawnIdentOnEntities((TArray<FEntity*>&) EdgeMeshes, Database)
70 Вызывает SpawnIdentOnEntities((TArray<FEntity*>&) FaceMeshes, Database)
```

<a id="sym-1276329"></a>

## UE::CADKernel::FModelMesh::ResetMarkersRecursively

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/ModelMesh.h, строка 73 · function

```
void UE::CADKernel::FModelMesh::ResetMarkersRecursively() const
```

AST · строки 73–79

```
75 Вызывает ResetMarkers()
76 Вызывает ResetMarkersRecursivelyOnEntities((TArray<FEntity*>&) VertexMeshes)
77 Вызывает ResetMarkersRecursivelyOnEntities((TArray<FEntity*>&) EdgeMeshes)
78 Вызывает ResetMarkersRecursivelyOnEntities((TArray<FEntity*>&) FaceMeshes)
```

<a id="sym-1276330"></a>

## UE::CADKernel::FModelMesh::GetEntityType

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/ModelMesh.h, строка 82 · function

```
EEntity UE::CADKernel::FModelMesh::GetEntityType() const
```

AST · строки 82–85

```
84 Возвращает EEntity::MeshModel
```

<a id="sym-1276331"></a>

## UE::CADKernel::FModelMesh::GetCriteria

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/ModelMesh.h, строка 87 · function

```
const TArray<TSharedPtr<FCriterion>> & UE::CADKernel::FModelMesh::GetCriteria() const
```

Границы Ctags · строки 87–90

```
89 Возвращает Criteria
```

<a id="sym-1276332"></a>

## UE::CADKernel::FModelMesh::AddCriterion

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/ModelMesh.h, строка 92 · prototype

```
void UE::CADKernel::FModelMesh::AddCriterion(TSharedPtr<FCriterion> & Criterion)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275186)

<a id="sym-1276333"></a>

## UE::CADKernel::FModelMesh::GetGeometricTolerance

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/ModelMesh.h, строка 94 · function

```
double UE::CADKernel::FModelMesh::GetGeometricTolerance() const
```

AST · строки 94–97

```
96 Возвращает MinSize * 0.5
```

<a id="sym-1276334"></a>

## UE::CADKernel::FModelMesh::GetMinSize

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/ModelMesh.h, строка 99 · function

```
double UE::CADKernel::FModelMesh::GetMinSize() const
```

AST · строки 99–102

```
101 Возвращает MinSize
```

<a id="sym-1276335"></a>

## UE::CADKernel::FModelMesh::GetMaxSize

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/ModelMesh.h, строка 104 · function

```
double UE::CADKernel::FModelMesh::GetMaxSize() const
```

AST · строки 104–107

```
106 Возвращает MaxSize
```

<a id="sym-1276336"></a>

## UE::CADKernel::FModelMesh::GetAngleCriteria

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/ModelMesh.h, строка 109 · function

```
double UE::CADKernel::FModelMesh::GetAngleCriteria()
```

AST · строки 109–112

```
111 Возвращает MaxAngle
```

<a id="sym-1276337"></a>

## UE::CADKernel::FModelMesh::GetSag

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/ModelMesh.h, строка 114 · function

```
double UE::CADKernel::FModelMesh::GetSag() const
```

AST · строки 114–117

```
116 Возвращает Sag
```

<a id="sym-1276338"></a>

## UE::CADKernel::FModelMesh::AddMesh

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/ModelMesh.h, строка 119 · function

```
void UE::CADKernel::FModelMesh::AddMesh(FVertexMesh & Mesh)
```

Передаёт управление VertexMeshes.Add с аргументами &Mesh. Сам вызов записан как отдельная инструкция.

AST · строки 119–122

```
121 Вызывает VertexMeshes.Add(&Mesh)
```

<a id="sym-1276339"></a>

## UE::CADKernel::FModelMesh::AddMesh

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/ModelMesh.h, строка 124 · function

```
void UE::CADKernel::FModelMesh::AddMesh(FEdgeMesh & Mesh)
```

Передаёт управление EdgeMeshes.Add с аргументами &Mesh. Сам вызов записан как отдельная инструкция.

AST · строки 124–127

```
126 Вызывает EdgeMeshes.Add(&Mesh)
```

<a id="sym-1276340"></a>

## UE::CADKernel::FModelMesh::AddMesh

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/ModelMesh.h, строка 129 · function

```
void UE::CADKernel::FModelMesh::AddMesh(FFaceMesh & Mesh)
```

Передаёт управление FaceMeshes.Add с аргументами &Mesh. Сам вызов записан как отдельная инструкция.

AST · строки 129–132

```
131 Вызывает FaceMeshes.Add(&Mesh)
```

<a id="sym-1276341"></a>

## UE::CADKernel::FModelMesh::RegisterCoordinates

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/ModelMesh.h, строка 134 · function

```
void UE::CADKernel::FModelMesh::RegisterCoordinates(TArray<FVector> & Coordinates,int32 & OutStartVertexId,int32 & OutIndex)
```

AST · строки 134–141

```
136 Записывает в OutIndex значение (int32)GlobalPointCloud.Num()
137 Записывает в OutStartVertexId значение LastIdUsed
139 Вызывает GlobalPointCloud.Add(&Coordinates)
140 Обновляет LastIdUsed операцией += с (int32)Coordinates.Num()
```

<a id="sym-1276342"></a>

## UE::CADKernel::FModelMesh::GetMeshOfVertexNodeId

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/ModelMesh.h, строка 147 · prototype

```
const FVertexMesh * UE::CADKernel::FModelMesh::GetMeshOfVertexNodeId(const int32 Id) const
```

[Разбор связанной реализации](symbols-1276.md#sym-1275188)

<a id="sym-1276343"></a>

## UE::CADKernel::FModelMesh::GetNodeCoordinates

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/ModelMesh.h, строка 149 · prototype

```
void UE::CADKernel::FModelMesh::GetNodeCoordinates(TArray<FVector> & NodeCoordinates) const
```

[Разбор связанной реализации](symbols-1276.md#sym-1275189)

<a id="sym-1276344"></a>

## UE::CADKernel::FModelMesh::GetNodeCoordinates

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/ModelMesh.h, строка 150 · prototype

```
void UE::CADKernel::FModelMesh::GetNodeCoordinates(TArray<FVector3f> & NodeCoordinates) const
```

[Разбор связанной реализации](symbols-1276.md#sym-1275190)

<a id="sym-1276345"></a>

## UE::CADKernel::FModelMesh::GetMeshes

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/ModelMesh.h, строка 152 · prototype

```
const TArray<FMesh * > & UE::CADKernel::FModelMesh::GetMeshes() const
```

[Разбор связанной реализации](symbols-1276.md#sym-1275191)

<a id="sym-1276346"></a>

## UE::CADKernel::FModelMesh::GetFaceMeshes

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/ModelMesh.h, строка 154 · function

```
const TArray<FFaceMesh * > & UE::CADKernel::FModelMesh::GetFaceMeshes() const
```

Границы Ctags · строки 154–157

```
156 Возвращает FaceMeshes
```

<a id="sym-1276347"></a>

## UE::CADKernel::FModelMesh::GetInfo

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/ModelMesh.h, строка 160 · prototype

```
FInfoEntity & UE::CADKernel::FModelMesh::GetInfo(FInfoEntity &) const
```

[Разбор связанной реализации](symbols-1276.md#sym-1275187)

<a id="sym-1276348"></a>

## UE::CADKernel::FThinZoneSide::FThinZoneSide

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/ThinZone2D.h, строка 55 · prototype

```
UE::CADKernel::FThinZoneSide::FThinZoneSide(FThinZoneSide * InFrontSide,const TArray<FEdgeSegment * > & InSegments)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275243)

<a id="sym-1276349"></a>

## UE::CADKernel::FThinZoneSide::~FThinZoneSide

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/ThinZone2D.h, строка 57 · prototype

```
UE::CADKernel::FThinZoneSide::~FThinZoneSide()
```

Явное объявление · строки 57–57

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1276350"></a>

## UE::CADKernel::FThinZoneSide::Empty

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/ThinZone2D.h, строка 59 · function

```
void UE::CADKernel::FThinZoneSide::Empty()
```

Передаёт управление Segments.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 59–62

```
61 Вызывает Segments.Empty()
```

<a id="sym-1276351"></a>

## UE::CADKernel::FThinZoneSide::GetFirst

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/ThinZone2D.h, строка 64 · function

```
const FEdgeSegment & UE::CADKernel::FThinZoneSide::GetFirst() const
```

Возвращает результат индексирования Segments значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа Segments.

Границы Ctags · строки 64–67

```
66 Возвращает Segments[0]
```

<a id="sym-1276352"></a>

## UE::CADKernel::FThinZoneSide::GetLast

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/ThinZone2D.h, строка 69 · function

```
const FEdgeSegment & UE::CADKernel::FThinZoneSide::GetLast() const
```

Возвращает результат Segments.Last без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 69–72

```
71 Возвращает Segments.Last()
```

<a id="sym-1276353"></a>

## UE::CADKernel::FThinZoneSide::GetEdges

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/ThinZone2D.h, строка 78 · prototype

```
void UE::CADKernel::FThinZoneSide::GetEdges(TArray<FTopologicalEdge * > & OutEdges) const
```

[Разбор связанной реализации](symbols-1276.md#sym-1275249)

Комментарий исходника

```
Use Marker1 flag to selected edges once 
Edge Marker1 has to be reset after.
```

<a id="sym-1276354"></a>

## UE::CADKernel::FThinZoneSide::GetEdges

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/ThinZone2D.h, строка 80 · function

```
const TArray<FTopologicalEdge * > & UE::CADKernel::FThinZoneSide::GetEdges() const
```

Границы Ctags · строки 80–83

```
82 Возвращает Edges
```

<a id="sym-1276355"></a>

## UE::CADKernel::FThinZoneSide::GetEdges

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/ThinZone2D.h, строка 85 · function

```
TArray<FTopologicalEdge * > & UE::CADKernel::FThinZoneSide::GetEdges()
```

Границы Ctags · строки 85–88

```
87 Возвращает Edges
```

<a id="sym-1276356"></a>

## UE::CADKernel::FThinZoneSide::AddToEdge

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/ThinZone2D.h, строка 90 · prototype

```
void UE::CADKernel::FThinZoneSide::AddToEdge()
```

[Разбор связанной реализации](symbols-1276.md#sym-1275250)

<a id="sym-1276357"></a>

## UE::CADKernel::FThinZoneSide::CleanMesh

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/ThinZone2D.h, строка 92 · prototype

```
void UE::CADKernel::FThinZoneSide::CleanMesh()
```

[Разбор связанной реализации](symbols-1276.md#sym-1275256)

<a id="sym-1276358"></a>

## UE::CADKernel::FThinZoneSide::GetSegments

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/ThinZone2D.h, строка 94 · function

```
const TArray<FEdgeSegment> & UE::CADKernel::FThinZoneSide::GetSegments() const
```

Границы Ctags · строки 94–97

```
96 Возвращает Segments
```

<a id="sym-1276359"></a>

## UE::CADKernel::FThinZoneSide::GetSegments

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/ThinZone2D.h, строка 99 · function

```
TArray<FEdgeSegment> & UE::CADKernel::FThinZoneSide::GetSegments()
```

Границы Ctags · строки 99–102

```
101 Возвращает Segments
```

<a id="sym-1276360"></a>

## UE::CADKernel::FThinZoneSide::GetMeshingState

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/ThinZone2D.h, строка 104 · prototype

```
EMeshingState UE::CADKernel::FThinZoneSide::GetMeshingState() const
```

[Разбор связанной реализации](symbols-1276.md#sym-1275258)

<a id="sym-1276361"></a>

## UE::CADKernel::FThinZoneSide::Length

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/ThinZone2D.h, строка 106 · function

```
double UE::CADKernel::FThinZoneSide::Length() const
```

AST · строки 106–109

```
108 Возвращает SideLength
```

<a id="sym-1276362"></a>

## UE::CADKernel::FThinZoneSide::GetThickness

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/ThinZone2D.h, строка 111 · function

```
double UE::CADKernel::FThinZoneSide::GetThickness() const
```

AST · строки 111–114

```
113 Возвращает MediumThickness
```

<a id="sym-1276363"></a>

## UE::CADKernel::FThinZoneSide::GetMaxThickness

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/ThinZone2D.h, строка 116 · function

```
double UE::CADKernel::FThinZoneSide::GetMaxThickness() const
```

AST · строки 116–119

```
118 Возвращает MaxThickness
```

<a id="sym-1276364"></a>

## UE::CADKernel::FThinZoneSide::IsInner

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/ThinZone2D.h, строка 121 · function

```
bool UE::CADKernel::FThinZoneSide::IsInner() const
```

AST · строки 121–128

```
123 Если (Segments.Num() == 0)
125   Возвращает true
127 Возвращает Segments[0].IsInner()
```

<a id="sym-1276365"></a>

## UE::CADKernel::FThinZoneSide::IsClosed

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/ThinZone2D.h, строка 130 · function

```
bool UE::CADKernel::FThinZoneSide::IsClosed() const
```

AST · строки 130–137

```
132 Если (Segments.Num() && (Segments[0].GetPrevious() == &Segments.Last()))
134   Возвращает true
136 Возвращает false
```

<a id="sym-1276366"></a>

## UE::CADKernel::FThinZoneSide::GetFrontThinZoneSide

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/ThinZone2D.h, строка 139 · function

```
FThinZoneSide & UE::CADKernel::FThinZoneSide::GetFrontThinZoneSide()
```

Границы Ctags · строки 139–142

```
141 Возвращает FrontSide
```

<a id="sym-1276367"></a>

## UE::CADKernel::FThinZoneSide::CheckEdgesZoneSide

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/ThinZone2D.h, строка 144 · prototype

```
void UE::CADKernel::FThinZoneSide::CheckEdgesZoneSide()
```

[Разбор связанной реализации](symbols-1276.md#sym-1275252)

<a id="sym-1276368"></a>

## UE::CADKernel::FThinZoneSide::SetEdgesZoneSide

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/ThinZone2D.h, строка 145 · prototype

```
void UE::CADKernel::FThinZoneSide::SetEdgesZoneSide(ESide Side)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275253)

<a id="sym-1276369"></a>

## UE::CADKernel::FThinZoneSide::GetImposedPointCount

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/ThinZone2D.h, строка 147 · prototype

```
int32 UE::CADKernel::FThinZoneSide::GetImposedPointCount()
```

[Разбор связанной реализации](symbols-1276.md#sym-1275247)

<a id="sym-1276370"></a>

## UE::CADKernel::FThinZoneSide::GetExistingMeshNodes

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/ThinZone2D.h, строка 149 · prototype

```
void UE::CADKernel::FThinZoneSide::GetExistingMeshNodes(const FTopologicalFace & Face,FModelMesh & MeshModel,FReserveContainerFunc & Reserve,FAddMeshNodeFunc & AddMeshNode,const bool bWithTolerance) const
```

[Разбор связанной реализации](symbols-1276.md#sym-1275260)

<a id="sym-1276371"></a>

## UE::CADKernel::FThinZoneSide::ComputeThicknessAndLength

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/ThinZone2D.h, строка 152 · prototype

```
void UE::CADKernel::FThinZoneSide::ComputeThicknessAndLength()
```

[Разбор связанной реализации](symbols-1276.md#sym-1275248)

<a id="sym-1276372"></a>

## UE::CADKernel::FThinZone2D::FThinZone2D

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/ThinZone2D.h, строка 176 · function

```
UE::CADKernel::FThinZone2D::FThinZone2D(const TArray<FEdgeSegment * > & InFirstSideSegments,const TArray<FEdgeSegment * > & InSecondSideSegments)
```

AST · строки 176–182

```
177 Инициализирует — : SideA(&SideB, InFirstSideSegments) , SideB(&SideA, InSecondSideSegments) , Category(EThinZone2DType::Undefined)
181 Вызывает Finalize()
```

<a id="sym-1276373"></a>

## UE::CADKernel::FThinZone2D::~FThinZone2D

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/ThinZone2D.h, строка 184 · prototype

```
UE::CADKernel::FThinZone2D::~FThinZone2D()
```

Явное объявление · строки 184–184

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1276374"></a>

## UE::CADKernel::FThinZone2D::Empty

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/ThinZone2D.h, строка 186 · function

```
void UE::CADKernel::FThinZone2D::Empty()
```

AST · строки 186–191

```
188 Вызывает SideA.Empty()
189 Вызывает SideB.Empty()
190 Записывает в Thickness значение -1
```

<a id="sym-1276375"></a>

## UE::CADKernel::FThinZone2D::GetThickness

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/ThinZone2D.h, строка 193 · function

```
double UE::CADKernel::FThinZone2D::GetThickness() const
```

AST · строки 193–196

```
195 Возвращает Thickness
```

<a id="sym-1276376"></a>

## UE::CADKernel::FThinZone2D::GetMaxThickness

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/ThinZone2D.h, строка 198 · function

```
double UE::CADKernel::FThinZone2D::GetMaxThickness() const
```

AST · строки 198–201

```
200 Возвращает MaxThickness
```

<a id="sym-1276377"></a>

## UE::CADKernel::FThinZone2D::GetSide

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/ThinZone2D.h, строка 203 · function

```
const FThinZoneSide & UE::CADKernel::FThinZone2D::GetSide(ESide Side) const
```

Границы Ctags · строки 203–206

```
205 Возвращает ((Side == ESide::Second) == bIsSwap) ? SideA : SideB
```

<a id="sym-1276378"></a>

## UE::CADKernel::FThinZone2D::GetSide

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/ThinZone2D.h, строка 208 · function

```
FThinZoneSide & UE::CADKernel::FThinZone2D::GetSide(ESide Side)
```

Границы Ctags · строки 208–211

```
210 Возвращает const_cast<FThinZoneSide&> (static_cast<const FThinZone2D*>(this)->GetSide(Side))
```

<a id="sym-1276379"></a>

## UE::CADKernel::FThinZone2D::GetFirstSide

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/ThinZone2D.h, строка 213 · function

```
FThinZoneSide & UE::CADKernel::FThinZone2D::GetFirstSide()
```

Выбирает возвращаемое выражение по условию bIsSwap. При истинном условии вычисляется SideB, при ложном — SideA.

Границы Ctags · строки 213–216

```
215 Возвращает bIsSwap ? SideB : SideA
```

<a id="sym-1276380"></a>

## UE::CADKernel::FThinZone2D::GetSecondSide

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/ThinZone2D.h, строка 218 · function

```
FThinZoneSide & UE::CADKernel::FThinZone2D::GetSecondSide()
```

Выбирает возвращаемое выражение по условию bIsSwap. При истинном условии вычисляется SideA, при ложном — SideB.

Границы Ctags · строки 218–221

```
220 Возвращает bIsSwap ? SideA : SideB
```

<a id="sym-1276381"></a>

## UE::CADKernel::FThinZone2D::GetFirstSide

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/ThinZone2D.h, строка 223 · function

```
const FThinZoneSide & UE::CADKernel::FThinZone2D::GetFirstSide() const
```

Выбирает возвращаемое выражение по условию bIsSwap. При истинном условии вычисляется SideB, при ложном — SideA.

Границы Ctags · строки 223–226

```
225 Возвращает bIsSwap ? SideB : SideA
```

<a id="sym-1276382"></a>

## UE::CADKernel::FThinZone2D::GetSecondSide

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/ThinZone2D.h, строка 228 · function

```
const FThinZoneSide & UE::CADKernel::FThinZone2D::GetSecondSide() const
```

Выбирает возвращаемое выражение по условию bIsSwap. При истинном условии вычисляется SideA, при ложном — SideB.

Границы Ctags · строки 228–231

```
230 Возвращает bIsSwap ? SideA : SideB
```

<a id="sym-1276383"></a>

## UE::CADKernel::FThinZone2D::GetCategory

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/ThinZone2D.h, строка 233 · function

```
EThinZone2DType UE::CADKernel::FThinZone2D::GetCategory() const
```

AST · строки 233–236

```
235 Возвращает Category
```

<a id="sym-1276384"></a>

## UE::CADKernel::FThinZone2D::SetPeakEdgesMarker

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/ThinZone2D.h, строка 238 · prototype

```
void UE::CADKernel::FThinZone2D::SetPeakEdgesMarker(const TArray<const FTopologicalEdge * > &)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275257)

<a id="sym-1276385"></a>

## UE::CADKernel::FThinZone2D::Length

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/ThinZone2D.h, строка 240 · function

```
double UE::CADKernel::FThinZone2D::Length() const
```

AST · строки 240–243

```
242 Возвращает SideA.Length() + SideB.Length()
```

<a id="sym-1276386"></a>

## UE::CADKernel::FThinZone2D::GetMaxSideLength

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/ThinZone2D.h, строка 245 · function

```
double UE::CADKernel::FThinZone2D::GetMaxSideLength() const
```

AST · строки 245–248

```
247 Возвращает FMath::Max(SideA.Length(), SideB.Length())
```

<a id="sym-1276387"></a>

## UE::CADKernel::FThinZone2D::SetCategory

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/ThinZone2D.h, строка 250 · function

```
void UE::CADKernel::FThinZone2D::SetCategory(EThinZone2DType InType)
```

Выполняет присваивание Category из InType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 250–253

```
252 Записывает в Category значение InType
```

<a id="sym-1276388"></a>

## UE::CADKernel::FThinZone2D::GetEdges

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/ThinZone2D.h, строка 259 · function

```
void UE::CADKernel::FThinZone2D::GetEdges(TArray<FTopologicalEdge * > & OutSideAEdges,TArray<FTopologicalEdge * > & OutSideBEdges) const
```

AST · строки 259–263

```
261 Вызывает SideA.GetEdges(OutSideAEdges)
262 Вызывает SideB.GetEdges(OutSideBEdges)
```

<a id="sym-1276389"></a>

## UE::CADKernel::FThinZone2D::CheckEdgesZoneSide

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/ThinZone2D.h, строка 269 · function

```
void UE::CADKernel::FThinZone2D::CheckEdgesZoneSide()
```

AST · строки 269–273

```
271 Вызывает SideA.CheckEdgesZoneSide()
272 Вызывает SideB.CheckEdgesZoneSide()
```

<a id="sym-1276390"></a>

## UE::CADKernel::FThinZone2D::SetEdgesZoneSide

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/ThinZone2D.h, строка 278 · function

```
void UE::CADKernel::FThinZone2D::SetEdgesZoneSide()
```

AST · строки 278–282

```
280 Вызывает SideA.SetEdgesZoneSide(ESide::First)
281 Вызывает SideB.SetEdgesZoneSide(ESide::Second)
```

<a id="sym-1276391"></a>

## UE::CADKernel::FThinZone2D::AddToEdge

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/ThinZone2D.h, строка 284 · prototype

```
void UE::CADKernel::FThinZone2D::AddToEdge()
```

[Разбор связанной реализации](symbols-1276.md#sym-1275259)

<a id="sym-1276392"></a>

## UE::CADKernel::FThinZone2D::Swap

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/ThinZone2D.h, строка 286 · function

```
void UE::CADKernel::FThinZone2D::Swap()
```

AST · строки 286–304

```
288 Записывает в bIsSwap значение !bIsSwap
289 Выбор ветви — switch (Category)
291   Ветка EThinZone2DType::PeakStart
293     Записывает в Category значение EThinZone2DType::PeakStart
294     Выходит из ближайшего цикла или switch — break;
296   Ветка EThinZone2DType::PeakEnd
298     Записывает в Category значение EThinZone2DType::PeakStart
299     Выходит из ближайшего цикла или switch — break;
301   Ветка default
302     Выходит из ближайшего цикла или switch — break;
303 Операция — ;
```

<a id="sym-1276393"></a>

## UE::CADKernel::FThinZone2D::Display

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/ThinZone2D.h, строка 307 · prototype

```
void UE::CADKernel::FThinZone2D::Display(const FString & Title,EVisuProperty VisuProperty) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1276394"></a>

## UE::CADKernel::FThinZone2D::Finalize

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/ThinZone2D.h, строка 311 · prototype

```
void UE::CADKernel::FThinZone2D::Finalize()
```

[Разбор связанной реализации](symbols-1276.md#sym-1275244)

<a id="sym-1276395"></a>

## UE::CADKernel::FVertexMesh::FVertexMesh

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/VertexMesh.h, строка 15 · function

```
UE::CADKernel::FVertexMesh::FVertexMesh(FModelMesh & Model,FTopologicalEntity & TopologicalEntity)
```

AST · строки 15–18

```
16 Инициализирует — : FMesh(Model, TopologicalEntity)
17 Пустое тело функции.
```

<a id="sym-1276396"></a>

## UE::CADKernel::FVertexMesh::GetMesh

Source/Runtime/Datasmith/CADKernel/Base/Public/Mesh/Structure/VertexMesh.h, строка 20 · function

```
int32 UE::CADKernel::FVertexMesh::GetMesh() const
```

AST · строки 20–23

```
22 Возвращает StartNodeId
```

<a id="sym-1276397"></a>

## UE::CADKernel::FBody::FBody

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Body.h, строка 28 · prototype

```
UE::CADKernel::FBody::FBody()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1276398"></a>

## UE::CADKernel::FBody::FBody

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Body.h, строка 30 · function

```
UE::CADKernel::FBody::FBody(const TArray<TSharedPtr<FShell>> & InShells)
```

AST · строки 30–39

```
32 Перебор — for (TSharedPtr<FShell> Shell : InShells)
34   Если (Shell.IsValid())
36     Вызывает AddShell(Shell.ToSharedRef())
```

<a id="sym-1276399"></a>

## UE::CADKernel::FBody::~FBody

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Body.h, строка 43 · function

```
UE::CADKernel::FBody::~FBody()
```

Передаёт управление FBody::Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 43–46

```
45 Вызывает FBody::Empty()
```

<a id="sym-1276400"></a>

## UE::CADKernel::FBody::Serialize

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Body.h, строка 48 · function

```
void UE::CADKernel::FBody::Serialize(FCADKernelArchive & Ar)
```

AST · строки 48–52

```
50 Вызывает FTopologicalShapeEntity::Serialize(Ar)
51 Вызывает SerializeIdents(Ar, Shells)
```

<a id="sym-1276401"></a>

## UE::CADKernel::FBody::SpawnIdent

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Body.h, строка 55 · function

```
void UE::CADKernel::FBody::SpawnIdent(FDatabase & Database)
```

AST · строки 55–63

```
57 Если (!FEntity::SetId(Database))
59   Завершает вызов без значения
62 Вызывает SpawnIdentOnEntities(Shells, Database)
```

<a id="sym-1276402"></a>

## UE::CADKernel::FBody::ResetMarkersRecursively

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Body.h, строка 65 · function

```
void UE::CADKernel::FBody::ResetMarkersRecursively() const
```

AST · строки 65–69

```
67 Вызывает ResetMarkers()
68 Вызывает ResetMarkersRecursivelyOnEntities(Shells)
```

<a id="sym-1276403"></a>

## UE::CADKernel::FBody::GetInfo

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Body.h, строка 72 · prototype

```
FInfoEntity & UE::CADKernel::FBody::GetInfo(FInfoEntity &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1276404"></a>

## UE::CADKernel::FBody::GetEntityType

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Body.h, строка 75 · function

```
EEntity UE::CADKernel::FBody::GetEntityType() const
```

AST · строки 75–78

```
77 Возвращает EEntity::Body
```

<a id="sym-1276405"></a>

## UE::CADKernel::FBody::AddShell

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Body.h, строка 80 · prototype

```
void UE::CADKernel::FBody::AddShell(TSharedRef<FShell> Shell)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275297)

<a id="sym-1276406"></a>

## UE::CADKernel::FBody::RemoveEmptyShell

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Body.h, строка 82 · prototype

```
void UE::CADKernel::FBody::RemoveEmptyShell()
```

[Разбор связанной реализации](symbols-1276.md#sym-1275298)

<a id="sym-1276407"></a>

## UE::CADKernel::FBody::Remove

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Body.h, строка 84 · prototype

```
void UE::CADKernel::FBody::Remove(const FTopologicalShapeEntity * ShellToRemove)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275299)

<a id="sym-1276408"></a>

## UE::CADKernel::FBody::Empty

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Body.h, строка 86 · function

```
void UE::CADKernel::FBody::Empty()
```

AST · строки 86–93

```
88 Перебор — for (TSharedPtr<FShell>& Shell : Shells)
90   Вызывает Shell->ResetHost()
92 Вызывает Shells.Empty()
```

<a id="sym-1276409"></a>

## UE::CADKernel::FBody::GetShells

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Body.h, строка 95 · function

```
const TArray<TSharedPtr<FShell>> & UE::CADKernel::FBody::GetShells() const
```

Границы Ctags · строки 95–98

```
97 Возвращает Shells
```

<a id="sym-1276410"></a>

## UE::CADKernel::FBody::ShellCount

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Body.h, строка 100 · function

```
int32 UE::CADKernel::FBody::ShellCount() const
```

Возвращает результат Shells.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–103

```
102 Возвращает Shells.Num()
```

<a id="sym-1276411"></a>

## UE::CADKernel::FBody::IsEmpty

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Body.h, строка 105 · function

```
bool UE::CADKernel::FBody::IsEmpty() const
```

Возвращает результат Shells.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–108

```
107 Возвращает Shells.IsEmpty()
```

<a id="sym-1276412"></a>

## UE::CADKernel::FBody::FaceCount

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Body.h, строка 110 · function

```
int32 UE::CADKernel::FBody::FaceCount() const
```

AST · строки 110–118

```
112 Объявляет — int32 FaceCount = 0;
113 Перебор — for (const TSharedPtr<FShell>& Shell : Shells)
115   Обновляет FaceCount операцией += с Shell->FaceCount()
117 Возвращает FaceCount
```

<a id="sym-1276413"></a>

## UE::CADKernel::FBody::GetFaces

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Body.h, строка 120 · function

```
void UE::CADKernel::FBody::GetFaces(TArray<FTopologicalFace * > & Faces)
```

AST · строки 120–126

```
122 Перебор — for (const TSharedPtr<FShell>& Shell : Shells)
124   Вызывает Shell->GetFaces(Faces)
```

<a id="sym-1276414"></a>

## UE::CADKernel::FBody::CompleteMetaData

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Body.h, строка 128 · function

```
void UE::CADKernel::FBody::CompleteMetaData()
```

AST · строки 128–135

```
130 Вызывает CompleteMetaDataWithHostMetaData()
131 Перебор — for (TSharedPtr<FShell>& Shell : Shells)
133   Вызывает Shell->CompleteMetaData()
```

<a id="sym-1276415"></a>

## UE::CADKernel::FBody::PropagateBodyOrientation

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Body.h, строка 137 · function

```
void UE::CADKernel::FBody::PropagateBodyOrientation()
```

AST · строки 137–143

```
139 Перебор — for (const TSharedPtr<FShell>& Shell : Shells)
141   Вызывает Shell->PropagateBodyOrientation()
```

<a id="sym-1276416"></a>

## UE::CADKernel::FBody::Orient

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Body.h, строка 145 · function

```
void UE::CADKernel::FBody::Orient()
```

AST · строки 145–151

```
147 Перебор — for (const TSharedPtr<FShell>& Shell : Shells)
149   Вызывает Shell->Orient()
```

<a id="sym-1276417"></a>

## UE::CADKernel::FBody::FillTopologyReport

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Body.h, строка 154 · prototype

```
void UE::CADKernel::FBody::FillTopologyReport(FTopologyReport & Report) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1276418"></a>

## UE::CADKernel::TLinkable::TLinkable

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Linkable.h, строка 20 · prototype

```
UE::CADKernel::TLinkable::TLinkable()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1276419"></a>

## UE::CADKernel::TLinkable::~TLinkable

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Linkable.h, строка 22 · function

```
UE::CADKernel::TLinkable::~TLinkable()
```

Передаёт управление TLinkable::Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 22–25

```
24 Вызывает TLinkable::Empty()
```

<a id="sym-1276420"></a>

## UE::CADKernel::TLinkable::Finalize

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Linkable.h, строка 27 · function

```
void UE::CADKernel::TLinkable::Finalize()
```

AST · строки 27–31

```
29 Вызывает ensureCADKernel(!TopologicalLink.IsValid())
30 Записывает в TopologicalLink значение FEntity::MakeShared<LinkType>((EntityType&)(*this))
```

<a id="sym-1276421"></a>

## UE::CADKernel::TLinkable::Serialize

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Linkable.h, строка 33 · function

```
void UE::CADKernel::TLinkable::Serialize(FCADKernelArchive & Ar)
```

AST · строки 33–37

```
35 Вызывает FTopologicalEntity::Serialize(Ar)
36 Вызывает SerializeIdent(Ar, TopologicalLink)
```

<a id="sym-1276422"></a>

## UE::CADKernel::TLinkable::Empty

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Linkable.h, строка 39 · function

```
void UE::CADKernel::TLinkable::Empty()
```

Передаёт управление TopologicalLink.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 39–42

```
41 Вызывает TopologicalLink.Reset()
```

<a id="sym-1276423"></a>

## UE::CADKernel::TLinkable::GetLinkActiveEntity

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Linkable.h, строка 44 · function

```
const TSharedRef<const EntityType> UE::CADKernel::TLinkable::GetLinkActiveEntity() const
```

AST · строки 44–49

```
46 Вызывает ensureCADKernel(TopologicalLink.IsValid())
47 Объявляет — EntityType* ActiveEntity = TopologicalLink->GetActiveEntity();
48 Возвращает StaticCastSharedRef<EntityType>(ActiveEntity->AsShared())
```

<a id="sym-1276424"></a>

## UE::CADKernel::TLinkable::GetLinkActiveEntity

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Linkable.h, строка 51 · function

```
TSharedRef<EntityType> UE::CADKernel::TLinkable::GetLinkActiveEntity()
```

AST · строки 51–56

```
53 Вызывает ensureCADKernel(TopologicalLink.IsValid())
54 Объявляет — EntityType* ActiveEntity = TopologicalLink->GetActiveEntity();
55 Возвращает StaticCastSharedRef<EntityType>(ActiveEntity->AsShared())
```

<a id="sym-1276425"></a>

## UE::CADKernel::TLinkable::IsActiveEntity

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Linkable.h, строка 58 · function

```
bool UE::CADKernel::TLinkable::IsActiveEntity() const
```

AST · строки 58–68

```
60 Вызывает ensureCADKernel(TopologicalLink.IsValid())
62 Если (TopologicalLink->GetTwinEntityNum() == 1)
64   Возвращает true
67 Возвращает (TopologicalLink->GetActiveEntity() == this)
```

<a id="sym-1276426"></a>

## UE::CADKernel::TLinkable::Activate

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Linkable.h, строка 70 · function

```
void UE::CADKernel::TLinkable::Activate()
```

AST · строки 70–74

```
72 Вызывает ensureCADKernel(TopologicalLink.IsValid())
73 Вызывает TopologicalLink->ActivateEntity(*this)
```

<a id="sym-1276427"></a>

## UE::CADKernel::TLinkable::GetLink

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Linkable.h, строка 76 · function

```
TSharedPtr<LinkType> UE::CADKernel::TLinkable::GetLink() const
```

AST · строки 76–80

```
78 Вызывает ensureCADKernel(TopologicalLink.IsValid())
79 Возвращает TopologicalLink
```

<a id="sym-1276428"></a>

## UE::CADKernel::TLinkable::GetLink

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Linkable.h, строка 82 · function

```
TSharedPtr<LinkType> UE::CADKernel::TLinkable::GetLink()
```

AST · строки 82–86

```
84 Вызывает ensureCADKernel(TopologicalLink.IsValid())
85 Возвращает TopologicalLink
```

<a id="sym-1276429"></a>

## UE::CADKernel::TLinkable::ResetTopologicalLink

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Linkable.h, строка 88 · function

```
void UE::CADKernel::TLinkable::ResetTopologicalLink()
```

AST · строки 88–92

```
90 Вызывает TopologicalLink.Reset()
91 Записывает в TopologicalLink значение FEntity::MakeShared<LinkType>((EntityType&)(*this))
```

<a id="sym-1276430"></a>

## UE::CADKernel::TLinkable::IsLinkedTo

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Linkable.h, строка 94 · function

```
bool UE::CADKernel::TLinkable::IsLinkedTo(const TSharedRef<EntityType> & Entity) const
```

AST · строки 94–101

```
96 Если (this == &*Entity)
98   Возвращает true
100 Возвращает (Entity->TopologicalLink == TopologicalLink)
```

<a id="sym-1276431"></a>

## UE::CADKernel::TLinkable::IsLinkedTo

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Linkable.h, строка 103 · function

```
bool UE::CADKernel::TLinkable::IsLinkedTo(const EntityType & Entity) const
```

AST · строки 103–110

```
105 Если (this == &Entity)
107   Возвращает true
109 Возвращает (Entity.TopologicalLink == TopologicalLink)
```

<a id="sym-1276432"></a>

## UE::CADKernel::TLinkable::GetTwinEntityCount

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Linkable.h, строка 112 · function

```
int32 UE::CADKernel::TLinkable::GetTwinEntityCount() const
```

AST · строки 112–116

```
114 Вызывает ensureCADKernel(TopologicalLink.IsValid())
115 Возвращает TopologicalLink->GetTwinEntityNum()
```

<a id="sym-1276433"></a>

## UE::CADKernel::TLinkable::HasTwin

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Linkable.h, строка 118 · function

```
bool UE::CADKernel::TLinkable::HasTwin() const
```

AST · строки 118–121

```
120 Возвращает GetTwinEntityCount() != 1
```

<a id="sym-1276434"></a>

## UE::CADKernel::TLinkable::GetTwinEntities

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Linkable.h, строка 123 · function

```
const TArray<EntityType * > & UE::CADKernel::TLinkable::GetTwinEntities() const
```

Границы Ctags · строки 123–127

```
125 Вызывает ensureCADKernel(TopologicalLink.IsValid())
126 Возвращает TopologicalLink->GetTwinEntities()
```

<a id="sym-1276435"></a>

## UE::CADKernel::TLinkable::RemoveFromLink

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Linkable.h, строка 129 · function

```
void UE::CADKernel::TLinkable::RemoveFromLink()
```

AST · строки 129–134

```
131 Вызывает ensureCADKernel(TopologicalLink.IsValid())
132 Вызывает TopologicalLink->RemoveEntity((EntityType&)*this)
133 Вызывает ResetTopologicalLink()
```

<a id="sym-1276436"></a>

## UE::CADKernel::TLinkable::UnlinkTwinEntities

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Linkable.h, строка 139 · function

```
void UE::CADKernel::TLinkable::UnlinkTwinEntities()
```

AST · строки 139–146

```
141 Объявляет — TArray<EntityType*> Twins = GetTwinEntities();
142 Перебор — for (EntityType* Entity : Twins)
144   Вызывает Entity->ResetTopologicalLink()
```

<a id="sym-1276437"></a>

## UE::CADKernel::TLinkable::IsThinZone

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Linkable.h, строка 148 · function

```
const bool UE::CADKernel::TLinkable::IsThinZone() const
```

AST · строки 148–151

```
150 Возвращает ((States & EHaveStates::ThinZone) == EHaveStates::ThinZone)
```

<a id="sym-1276438"></a>

## UE::CADKernel::TLinkable::SetThinZoneMarker

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Linkable.h, строка 153 · function

```
void UE::CADKernel::TLinkable::SetThinZoneMarker()
```

AST · строки 153–156

```
155 Обновляет States операцией |= с EHaveStates::ThinZone
```

<a id="sym-1276439"></a>

## UE::CADKernel::TLinkable::ResetThinZone

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Linkable.h, строка 158 · function

```
void UE::CADKernel::TLinkable::ResetThinZone()
```

AST · строки 158–161

```
160 Обновляет States операцией &= с ~EHaveStates::ThinZone
```

<a id="sym-1276440"></a>

## UE::CADKernel::TLinkable::ResetMarkersRecursively

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Linkable.h, строка 163 · function

```
void UE::CADKernel::TLinkable::ResetMarkersRecursively() const
```

Передаёт управление TopologicalLink->ResetMarkersRecursively без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 163–166

```
165 Вызывает TopologicalLink->ResetMarkersRecursively()
```

<a id="sym-1276441"></a>

## UE::CADKernel::TLinkable::MakeLink

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Linkable.h, строка 171 · function

```
void UE::CADKernel::TLinkable::MakeLink(EntityType & Twin)
```

AST · строки 171–194

```
173 Объявляет — TSharedPtr<LinkType> Link1 = TopologicalLink;
174 Объявляет — TSharedPtr<LinkType> Link2 = Twin.TopologicalLink;
176 Вызывает ensureCADKernel(Link1.IsValid() && Link2.IsValid())
178 Если (Link1 == Link2)
180   Завершает вызов без значения
183 Если (Link2->GetTwinEntityNum() > Link1->GetTwinEntityNum())
185   Вызывает Swap(Link1, Link2)
188 Вызывает Link1->AddEntities(Link2->GetTwinEntities())
189 Перебор — for (EntityType* Entity : Link2->GetTwinEntities())
191   Вызывает Entity->SetTopologicalLink(Link1)
193 Вызывает Link2->Delete()
```

<a id="sym-1276442"></a>

## UE::CADKernel::TLinkable::SetTopologicalLink

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Linkable.h, строка 197 · function

```
void UE::CADKernel::TLinkable::SetTopologicalLink(TSharedPtr<LinkType> Link)
```

Выполняет присваивание TopologicalLink из Link. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 197–200

```
199 Записывает в TopologicalLink значение Link
```

<a id="sym-1276443"></a>

## UE::CADKernel::FModel::FModel

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Model.h, строка 29 · function

```
UE::CADKernel::FModel::FModel()
```

Передаёт управление Bodies.Reserve с аргументами 100. Сам вызов записан как отдельная инструкция.

AST · строки 29–32

```
31 Вызывает Bodies.Reserve(100)
```

<a id="sym-1276444"></a>

## UE::CADKernel::FModel::~FModel

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Model.h, строка 36 · function

```
UE::CADKernel::FModel::~FModel()
```

Передаёт управление FModel::Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает FModel::Empty()
```

<a id="sym-1276445"></a>

## UE::CADKernel::FModel::Serialize

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Model.h, строка 41 · function

```
void UE::CADKernel::FModel::Serialize(FCADKernelArchive & Ar)
```

AST · строки 41–54

```
43 Вызывает FTopologicalShapeEntity::Serialize(Ar)
44 Вызывает SerializeIdents(Ar, (TArray<TSharedPtr<FEntity>>&) Bodies)
46 Если (Ar.IsLoading())
49   Если (Ar.ArchiveModel == nullptr)
51     Записывает в Ar.ArchiveModel значение this
```

<a id="sym-1276446"></a>

## UE::CADKernel::FModel::SpawnIdent

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Model.h, строка 56 · function

```
void UE::CADKernel::FModel::SpawnIdent(FDatabase & Database)
```

AST · строки 56–64

```
58 Если (!FEntity::SetId(Database))
60   Завершает вызов без значения
63 Вызывает SpawnIdentOnEntities(Bodies, Database)
```

<a id="sym-1276447"></a>

## UE::CADKernel::FModel::ResetMarkersRecursively

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Model.h, строка 66 · function

```
void UE::CADKernel::FModel::ResetMarkersRecursively() const
```

AST · строки 66–70

```
68 Вызывает ResetMarkers()
69 Вызывает ResetMarkersRecursivelyOnEntities(Bodies)
```

<a id="sym-1276448"></a>

## UE::CADKernel::FModel::GetInfo

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Model.h, строка 73 · prototype

```
FInfoEntity & UE::CADKernel::FModel::GetInfo(FInfoEntity &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1276449"></a>

## UE::CADKernel::FModel::GetEntityType

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Model.h, строка 76 · function

```
EEntity UE::CADKernel::FModel::GetEntityType() const
```

AST · строки 76–79

```
78 Возвращает EEntity::Model
```

<a id="sym-1276450"></a>

## UE::CADKernel::FModel::AddEntity

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Model.h, строка 81 · prototype

```
void UE::CADKernel::FModel::AddEntity(TSharedRef<FTopologicalEntity> InEntity)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275331)

<a id="sym-1276451"></a>

## UE::CADKernel::FModel::Append

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Model.h, строка 83 · function

```
void UE::CADKernel::FModel::Append(TArray<TSharedPtr<FBody>> & InNewBody)
```

Передаёт управление Bodies.Append с аргументами InNewBody. Сам вызов записан как отдельная инструкция.

AST · строки 83–86

```
85 Вызывает Bodies.Append(InNewBody)
```

<a id="sym-1276452"></a>

## UE::CADKernel::FModel::Add

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Model.h, строка 88 · function

```
void UE::CADKernel::FModel::Add(const TSharedPtr<FBody> & InBody)
```

Передаёт управление Bodies.Add с аргументами InBody. Сам вызов записан как отдельная инструкция.

AST · строки 88–91

```
90 Вызывает Bodies.Add(InBody)
```

<a id="sym-1276453"></a>

## UE::CADKernel::FModel::Empty

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Model.h, строка 93 · function

```
void UE::CADKernel::FModel::Empty()
```

AST · строки 93–97

```
95 Вызывает Bodies.Empty()
96 Вызывает FTopologicalShapeEntity::Empty()
```

<a id="sym-1276454"></a>

## UE::CADKernel::FModel::Remove

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Model.h, строка 99 · function

```
void UE::CADKernel::FModel::Remove(const FTopologicalShapeEntity * InBody)
```

AST · строки 99–111

```
101 Если (!InBody)
103   Завершает вызов без значения
106 Объявляет — int32 Index = Bodies.IndexOfByPredicate([&](const TSharedPtr<FBody>& Body) { return (InBody == (FTopologicalShapeEntity*) Body.Get()); });
107 Если (Index != INDEX_NONE)
109   Вызывает Bodies.RemoveAt(Index)
```

<a id="sym-1276455"></a>

## UE::CADKernel::FModel::Remove::__anon183007ae0102

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Model.h, строка 106 · function

```
UE::CADKernel::FModel::Remove::__anon183007ae0102(const TSharedPtr<FBody>& Body)
```

Лямбда AST · строки 106–106

```
106 Захват лямбды — [&]
106 Возвращает (InBody == (FTopologicalShapeEntity*) Body.Get())
```

<a id="sym-1276456"></a>

## UE::CADKernel::FModel::RemoveEmptyBodies

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Model.h, строка 113 · prototype

```
void UE::CADKernel::FModel::RemoveEmptyBodies()
```

[Разбор связанной реализации](symbols-1276.md#sym-1275334)

<a id="sym-1276457"></a>

## UE::CADKernel::FModel::Contains

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Model.h, строка 115 · prototype

```
bool UE::CADKernel::FModel::Contains(TSharedPtr<FTopologicalEntity> InEntity)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275332)

<a id="sym-1276458"></a>

## UE::CADKernel::FModel::Copy

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Model.h, строка 120 · function

```
void UE::CADKernel::FModel::Copy(const TSharedPtr<FModel> & OtherModel)
```

Передаёт управление Bodies.Append с аргументами OtherModel->Bodies. Сам вызов записан как отдельная инструкция.

AST · строки 120–123

```
122 Вызывает Bodies.Append(OtherModel->Bodies)
```

<a id="sym-1276459"></a>

## UE::CADKernel::FModel::Copy

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Model.h, строка 128 · function

```
void UE::CADKernel::FModel::Copy(const FModel & OtherModel)
```

Передаёт управление Bodies.Append с аргументами OtherModel.Bodies. Сам вызов записан как отдельная инструкция.

AST · строки 128–131

```
130 Вызывает Bodies.Append(OtherModel.Bodies)
```

<a id="sym-1276460"></a>

## UE::CADKernel::FModel::Merge

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Model.h, строка 137 · function

```
void UE::CADKernel::FModel::Merge(FModel & OtherModel)
```

AST · строки 137–141

```
139 Вызывает Copy(OtherModel)
140 Вызывает OtherModel.Bodies.Empty()
```

<a id="sym-1276461"></a>

## UE::CADKernel::FModel::EntityCount

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Model.h, строка 143 · function

```
int32 UE::CADKernel::FModel::EntityCount() const
```

Возвращает результат Bodies.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 143–146

```
145 Возвращает Bodies.Num()
```

<a id="sym-1276462"></a>

## UE::CADKernel::FModel::BodyCount

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Model.h, строка 148 · function

```
int32 UE::CADKernel::FModel::BodyCount() const
```

Возвращает результат Bodies.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–151

```
150 Возвращает Bodies.Num()
```

<a id="sym-1276463"></a>

## UE::CADKernel::FModel::IsEmpty

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Model.h, строка 153 · function

```
bool UE::CADKernel::FModel::IsEmpty() const
```

Возвращает результат Bodies.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–156

```
155 Возвращает Bodies.IsEmpty()
```

<a id="sym-1276464"></a>

## UE::CADKernel::FModel::GetFaces

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Model.h, строка 158 · prototype

```
void UE::CADKernel::FModel::GetFaces(TArray<FTopologicalFace * > & OutFaces)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275335)

<a id="sym-1276465"></a>

## UE::CADKernel::FModel::FaceCount

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Model.h, строка 160 · prototype

```
int32 UE::CADKernel::FModel::FaceCount() const
```

[Разбор связанной реализации](symbols-1276.md#sym-1275333)

<a id="sym-1276466"></a>

## UE::CADKernel::FModel::GetBodies

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Model.h, строка 162 · function

```
const TArray<TSharedPtr<FBody>> & UE::CADKernel::FModel::GetBodies() const
```

Границы Ctags · строки 162–165

```
164 Возвращает Bodies
```

<a id="sym-1276467"></a>

## UE::CADKernel::FModel::PropagateBodyOrientation

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Model.h, строка 167 · prototype

```
void UE::CADKernel::FModel::PropagateBodyOrientation()
```

[Разбор связанной реализации](symbols-1276.md#sym-1275336)

<a id="sym-1276468"></a>

## UE::CADKernel::FModel::CompleteMetaData

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Model.h, строка 169 · prototype

```
void UE::CADKernel::FModel::CompleteMetaData()
```

[Разбор связанной реализации](symbols-1276.md#sym-1275337)

<a id="sym-1276469"></a>

## UE::CADKernel::FModel::CheckTopology

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Model.h, строка 176 · prototype

```
void UE::CADKernel::FModel::CheckTopology()
```

[Разбор связанной реализации](symbols-1276.md#sym-1275339)

Комментарий исходника

```
Check topology of each body
```

<a id="sym-1276470"></a>

## UE::CADKernel::FModel::FillTopologyReport

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Model.h, строка 179 · prototype

```
void UE::CADKernel::FModel::FillTopologyReport(FTopologyReport & Report) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1276471"></a>

## UE::CADKernel::FModel::Orient

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Model.h, строка 182 · prototype

```
void UE::CADKernel::FModel::Orient()
```

[Разбор связанной реализации](symbols-1276.md#sym-1275340)

<a id="sym-1276472"></a>

## UE::CADKernel::ShellTools::UnlinkFromOther

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Shell.h, строка 26 · prototype

```
void UE::CADKernel::ShellTools::UnlinkFromOther(TArray<FTopologicalFace * > & Faces,TArray<FTopologicalVertex * > & VerticesToLink)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275368)

<a id="sym-1276473"></a>

## UE::CADKernel::FOrientedFace::FOrientedFace

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Shell.h, строка 32 · function

```
UE::CADKernel::FOrientedFace::FOrientedFace(TSharedPtr<FTopologicalFace> & InEntity,EOrientation InOrientation)
```

AST · строки 32–35

```
33 Инициализирует — : TOrientedEntity(InEntity, InOrientation)
34 Пустое тело функции.
```

<a id="sym-1276474"></a>

## UE::CADKernel::FOrientedFace::FOrientedFace

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Shell.h, строка 37 · function

```
UE::CADKernel::FOrientedFace::FOrientedFace()
```

AST · строки 37–40

```
38 Инициализирует — : TOrientedEntity()
39 Пустое тело функции.
```

<a id="sym-1276475"></a>

## UE::CADKernel::FShell::FShell

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Shell.h, строка 50 · prototype

```
UE::CADKernel::FShell::FShell()
```

Явное объявление · строки 50–50

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1276476"></a>

## UE::CADKernel::FShell::FShell

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Shell.h, строка 52 · function

```
UE::CADKernel::FShell::FShell(const TArray<FOrientedFace> InTopologicalFaces,bool bIsInnerShell=false)
```

AST · строки 52–60

```
53 Инициализирует — : FTopologicalShapeEntity() , TopologicalFaces(InTopologicalFaces)
56 Если (bIsInnerShell)
58   Вызывает SetInner()
```

<a id="sym-1276477"></a>

## UE::CADKernel::FShell::FShell

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Shell.h, строка 62 · prototype

```
UE::CADKernel::FShell::FShell(const TArray<TSharedPtr<FTopologicalFace>> & InTopologicalFaces,bool bIsInnerShell=true)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275341)

<a id="sym-1276478"></a>

## UE::CADKernel::FShell::FShell

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Shell.h, строка 64 · prototype

```
UE::CADKernel::FShell::FShell(const TArray<TSharedPtr<FTopologicalFace>> & InTopologicalFaces,const TArray<EOrientation> & InOrientations,bool bIsInnerShell=true)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275342)

<a id="sym-1276479"></a>

## UE::CADKernel::FShell::~FShell

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Shell.h, строка 69 · function

```
UE::CADKernel::FShell::~FShell()
```

Передаёт управление FShell::Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 69–72

```
71 Вызывает FShell::Empty()
```

<a id="sym-1276480"></a>

## UE::CADKernel::FShell::Serialize

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Shell.h, строка 74 · function

```
void UE::CADKernel::FShell::Serialize(FCADKernelArchive & Ar)
```

AST · строки 74–78

```
76 Вызывает FTopologicalShapeEntity::Serialize(Ar)
77 Вызывает SerializeIdents(Ar, (TArray<TOrientedEntity<FEntity>>&) TopologicalFaces)
```

<a id="sym-1276481"></a>

## UE::CADKernel::FShell::SpawnIdent

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Shell.h, строка 80 · function

```
void UE::CADKernel::FShell::SpawnIdent(FDatabase & Database)
```

AST · строки 80–88

```
82 Если (!FEntity::SetId(Database))
84   Завершает вызов без значения
87 Вызывает SpawnIdentOnEntities((TArray<TOrientedEntity<FEntity>>&) TopologicalFaces, Database)
```

<a id="sym-1276482"></a>

## UE::CADKernel::FShell::ResetMarkersRecursively

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Shell.h, строка 90 · function

```
void UE::CADKernel::FShell::ResetMarkersRecursively() const
```

AST · строки 90–94

```
92 Вызывает ResetMarkers()
93 Вызывает ResetMarkersRecursivelyOnEntities((TArray<TOrientedEntity<FEntity>>&) TopologicalFaces)
```

<a id="sym-1276483"></a>

## UE::CADKernel::FShell::RemoveFaces

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Shell.h, строка 96 · prototype

```
void UE::CADKernel::FShell::RemoveFaces()
```

[Разбор связанной реализации](symbols-1276.md#sym-1275343)

<a id="sym-1276484"></a>

## UE::CADKernel::FShell::RemoveDeletedOrDegeneratedFaces

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Shell.h, строка 98 · prototype

```
void UE::CADKernel::FShell::RemoveDeletedOrDegeneratedFaces()
```

[Разбор связанной реализации](symbols-1276.md#sym-1275344)

<a id="sym-1276485"></a>

## UE::CADKernel::FShell::Empty

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Shell.h, строка 100 · prototype

```
void UE::CADKernel::FShell::Empty()
```

[Разбор связанной реализации](symbols-1276.md#sym-1275345)

<a id="sym-1276486"></a>

## UE::CADKernel::FShell::Add

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Shell.h, строка 102 · prototype

```
void UE::CADKernel::FShell::Add(TSharedRef<FTopologicalFace> InTopologicalFace,EOrientation InOrientation)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275347)

<a id="sym-1276487"></a>

## UE::CADKernel::FShell::Add

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Shell.h, строка 103 · prototype

```
void UE::CADKernel::FShell::Add(TArray<FTopologicalFace * > & Faces)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275346)

<a id="sym-1276488"></a>

## UE::CADKernel::FShell::GetInfo

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Shell.h, строка 106 · prototype

```
FInfoEntity & UE::CADKernel::FShell::GetInfo(FInfoEntity &) const
```

[Разбор связанной реализации](symbols-1276.md#sym-1275350)

<a id="sym-1276489"></a>

## UE::CADKernel::FShell::GetEntityType

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Shell.h, строка 109 · function

```
EEntity UE::CADKernel::FShell::GetEntityType() const
```

AST · строки 109–112

```
111 Возвращает EEntity::Shell
```

<a id="sym-1276490"></a>

## UE::CADKernel::FShell::FaceCount

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Shell.h, строка 114 · function

```
int32 UE::CADKernel::FShell::FaceCount() const
```

Возвращает результат TopologicalFaces.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–117

```
116 Возвращает TopologicalFaces.Num()
```

<a id="sym-1276491"></a>

## UE::CADKernel::FShell::ReplaceFaces

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Shell.h, строка 119 · function

```
void UE::CADKernel::FShell::ReplaceFaces(TArray<FOrientedFace> & NewFaces)
```

AST · строки 119–123

```
121 Вызывает Swap(TopologicalFaces, NewFaces)
122 Вызывает NewFaces.Reset()
```

<a id="sym-1276492"></a>

## UE::CADKernel::FShell::GetFaces

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Shell.h, строка 125 · function

```
const TArray<FOrientedFace> & UE::CADKernel::FShell::GetFaces() const
```

Границы Ctags · строки 125–128

```
127 Возвращает TopologicalFaces
```

<a id="sym-1276493"></a>

## UE::CADKernel::FShell::GetFaces

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Shell.h, строка 130 · function

```
TArray<FOrientedFace> & UE::CADKernel::FShell::GetFaces()
```

Границы Ctags · строки 130–133

```
132 Возвращает TopologicalFaces
```

<a id="sym-1276494"></a>

## UE::CADKernel::FShell::GetFaces

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Shell.h, строка 135 · prototype

```
void UE::CADKernel::FShell::GetFaces(TArray<FTopologicalFace * > & OutFaces)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275351)

<a id="sym-1276495"></a>

## UE::CADKernel::FShell::Merge

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Shell.h, строка 137 · prototype

```
void UE::CADKernel::FShell::Merge(TSharedPtr<FShell> & Shell)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275352)

<a id="sym-1276496"></a>

## UE::CADKernel::FShell::PropagateBodyOrientation

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Shell.h, строка 139 · prototype

```
void UE::CADKernel::FShell::PropagateBodyOrientation()
```

[Разбор связанной реализации](symbols-1276.md#sym-1275353)

<a id="sym-1276497"></a>

## UE::CADKernel::FShell::CompleteMetaData

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Shell.h, строка 141 · prototype

```
void UE::CADKernel::FShell::CompleteMetaData()
```

[Разбор связанной реализации](symbols-1276.md#sym-1275354)

<a id="sym-1276498"></a>

## UE::CADKernel::FShell::UpdateShellOrientation

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Shell.h, строка 146 · prototype

```
void UE::CADKernel::FShell::UpdateShellOrientation()
```

[Разбор связанной реализации](symbols-1276.md#sym-1275355)

Комментарий исходника

```
Update each FOrientedFace::Direction according to FOrientedFace::Entity->IsBackOriented() flag
```

<a id="sym-1276499"></a>

## UE::CADKernel::FShell::CheckTopology

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Shell.h, строка 148 · prototype

```
void UE::CADKernel::FShell::CheckTopology(TArray<FFaceSubset> & Subshells)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275357)

<a id="sym-1276500"></a>

## UE::CADKernel::FShell::UnlinkFromOther

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Shell.h, строка 150 · function

```
void UE::CADKernel::FShell::UnlinkFromOther(TArray<FTopologicalVertex * > & OutVerticesToLink)
```

AST · строки 150–155

```
152 Объявляет — TArray<FTopologicalFace*> Faces;
153 Вызывает GetFaces(Faces)
154 Вызывает ShellTools::UnlinkFromOther(Faces, OutVerticesToLink)
```

<a id="sym-1276501"></a>

## UE::CADKernel::FShell::FillTopologyReport

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Shell.h, строка 158 · prototype

```
void UE::CADKernel::FShell::FillTopologyReport(FTopologyReport & Report) const
```

[Разбор связанной реализации](symbols-1276.md#sym-1275360)

<a id="sym-1276502"></a>

## UE::CADKernel::FShell::IsOpenShell

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Shell.h, строка 164 · prototype

```
bool UE::CADKernel::FShell::IsOpenShell()
```

[Разбор связанной реализации](symbols-1276.md#sym-1275356)

Комментарий исходника

```
@return true if the shell has at least one border edge
```

<a id="sym-1276503"></a>

## UE::CADKernel::FShell::IsInner

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Shell.h, строка 166 · function

```
bool UE::CADKernel::FShell::IsInner() const
```

AST · строки 166–169

```
168 Возвращает ((States & EHaveStates::IsInner) == EHaveStates::IsInner)
```

<a id="sym-1276504"></a>

## UE::CADKernel::FShell::IsOuter

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Shell.h, строка 171 · function

```
bool UE::CADKernel::FShell::IsOuter() const
```

AST · строки 171–174

```
173 Возвращает ((States & EHaveStates::IsInner) != EHaveStates::IsInner)
```

<a id="sym-1276505"></a>

## UE::CADKernel::FShell::SetInner

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Shell.h, строка 176 · function

```
void UE::CADKernel::FShell::SetInner()
```

AST · строки 176–179

```
178 Обновляет States операцией |= с EHaveStates::IsInner
```

<a id="sym-1276506"></a>

## UE::CADKernel::FShell::SetOuter

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Shell.h, строка 181 · function

```
void UE::CADKernel::FShell::SetOuter()
```

AST · строки 181–184

```
183 Обновляет States операцией &= с ~EHaveStates::IsInner
```

<a id="sym-1276507"></a>

## UE::CADKernel::FShell::Orient

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Shell.h, строка 193 · prototype

```
int32 UE::CADKernel::FShell::Orient()
```

[Разбор связанной реализации](symbols-1276.md#sym-1275361)

Комментарий исходника

```
Orient each connected sub-shell: each connected face will have the same orientation 
Each connected subset of faces will be oriented:
- towards the outside if it's a closed subset (without border edge) 
- according to its main/average orientation if it's an open shell 
@return SwapFaceCount for report purpose
```

<a id="sym-1276508"></a>

## UE::CADKernel::FShell::Remove

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Shell.h, строка 195 · prototype

```
void UE::CADKernel::FShell::Remove(const FTopologicalShapeEntity *)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275348)

<a id="sym-1276509"></a>

## UE::CADKernel::FImposedCuttingPoint::FImposedCuttingPoint

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 35 · function

```
UE::CADKernel::FImposedCuttingPoint::FImposedCuttingPoint()
```

AST · строки 35–37

```
36 Пустое тело функции.
```

<a id="sym-1276510"></a>

## UE::CADKernel::FImposedCuttingPoint::FImposedCuttingPoint

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 39 · function

```
UE::CADKernel::FImposedCuttingPoint::FImposedCuttingPoint(const double InCoordinate,const int32 NodeIndex1,const double InDeltaU=0.)
```

AST · строки 39–44

```
40 Инициализирует — : Coordinate(InCoordinate) , OppositNodeIndex(NodeIndex1) , DeltaU(InDeltaU)
43 Пустое тело функции.
```

<a id="sym-1276511"></a>

## UE::CADKernel::GetCuttingPointCoordinates

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 48 · prototype

```
void UE::CADKernel::GetCuttingPointCoordinates(const TArray<FCuttingPointType> & CuttingPoints,TArray<double> & CuttingPointCoordinates)
```

[Разбор связанной реализации](symbols-1277.md#sym-1276662)

<a id="sym-1276512"></a>

## UE::CADKernel::FTopologicalEdge::FTopologicalEdge

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 125 · prototype

```
UE::CADKernel::FTopologicalEdge::FTopologicalEdge(const TSharedRef<FRestrictionCurve> & InCurve,const TSharedRef<FTopologicalVertex> & InVertex1,const TSharedRef<FTopologicalVertex> & InVertex2,const FLinearBoundary & InBoundary)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275370)

Комментарий исходника

```
MANDATORY
Constructors of FEdge cannot be used directly, use FEdge::Make to create an FEdge object.
```

<a id="sym-1276513"></a>

## UE::CADKernel::FTopologicalEdge::FTopologicalEdge

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 126 · prototype

```
UE::CADKernel::FTopologicalEdge::FTopologicalEdge(const TSharedRef<FRestrictionCurve> & InCurve,const TSharedRef<FTopologicalVertex> & InVertex1,const TSharedRef<FTopologicalVertex> & InVertex2)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275371)

<a id="sym-1276514"></a>

## UE::CADKernel::FTopologicalEdge::FTopologicalEdge

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 127 · prototype

```
UE::CADKernel::FTopologicalEdge::FTopologicalEdge(const TSharedRef<FRestrictionCurve> & InCurve,const FLinearBoundary & InBoundary)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275372)

<a id="sym-1276515"></a>

## UE::CADKernel::FTopologicalEdge::FTopologicalEdge

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 128 · prototype

```
UE::CADKernel::FTopologicalEdge::FTopologicalEdge(const TSharedRef<FSurface> & InSurface,const FVector2d & InCoordinateVertex1,const TSharedRef<FTopologicalVertex> & InVertex1,const FVector2d & InCoordinateVertex2,const TSharedRef<FTopologicalVertex> & InVertex2)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275373)

<a id="sym-1276516"></a>

## UE::CADKernel::FTopologicalEdge::FTopologicalEdge

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 130 · prototype

```
UE::CADKernel::FTopologicalEdge::FTopologicalEdge()
```

Явное объявление · строки 130–130

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1276517"></a>

## UE::CADKernel::FTopologicalEdge::SetLoop

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 132 · function

```
void UE::CADKernel::FTopologicalEdge::SetLoop(FTopologicalLoop & NewBoundary)
```

AST · строки 132–135

```
134 Записывает в Loop значение &NewBoundary
```

<a id="sym-1276518"></a>

## UE::CADKernel::FTopologicalEdge::RemoveLoop

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 137 · function

```
void UE::CADKernel::FTopologicalEdge::RemoveLoop()
```

Выполняет присваивание Loop из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 137–140

```
139 Записывает в Loop значение nullptr
```

<a id="sym-1276519"></a>

## UE::CADKernel::FTopologicalEdge::CheckVertices

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 148 · prototype

```
bool UE::CADKernel::FTopologicalEdge::CheckVertices()
```

[Разбор связанной реализации](symbols-1276.md#sym-1275375)

Комментарий исходника

```
Used by FEdge::Make
Sort vertex coordinate to ensure that start coordinate < end coordinate
Swap vertices if needed i.e. to ensure that 3D point at start (and end) coordinate is near to start (and end) vertex 3d coordinates
@return false if one vertex is too far to the associated curve 3d point
```

<a id="sym-1276520"></a>

## UE::CADKernel::FTopologicalEdge::Make

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 152 · prototype

```
TSharedPtr<FTopologicalEdge> UE::CADKernel::FTopologicalEdge::Make(const TSharedRef<FRestrictionCurve> & InCurve,const TSharedRef<FTopologicalVertex> & InVertex1,const TSharedRef<FTopologicalVertex> & InVertex2,const FLinearBoundary & InBoundary)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275378)

<a id="sym-1276521"></a>

## UE::CADKernel::FTopologicalEdge::Make

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 153 · prototype

```
TSharedPtr<FTopologicalEdge> UE::CADKernel::FTopologicalEdge::Make(const TSharedRef<FRestrictionCurve> & InCurve,const TSharedRef<FTopologicalVertex> & InVertex1,const TSharedRef<FTopologicalVertex> & InVertex2)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275379)

<a id="sym-1276522"></a>

## UE::CADKernel::FTopologicalEdge::Make

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 154 · prototype

```
TSharedPtr<FTopologicalEdge> UE::CADKernel::FTopologicalEdge::Make(const TSharedRef<FRestrictionCurve> & InCurve,const FLinearBoundary & InBoundary)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275380)

<a id="sym-1276523"></a>

## UE::CADKernel::FTopologicalEdge::Make

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 155 · prototype

```
TSharedPtr<FTopologicalEdge> UE::CADKernel::FTopologicalEdge::Make(const TSharedRef<FRestrictionCurve> & InCurve)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275381)

<a id="sym-1276524"></a>

## UE::CADKernel::FTopologicalEdge::Make

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 160 · prototype

```
TSharedPtr<FTopologicalEdge> UE::CADKernel::FTopologicalEdge::Make(const TSharedRef<FSurface> & InSurface,const FVector2d & InCoordinateVertex1,const TSharedRef<FTopologicalVertex> & InVertex1,const FVector2d & InCoordinateVertex2,const TSharedRef<FTopologicalVertex> & InVertex2)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275382)

Комментарий исходника

```
Build an edge to connect two vertices carried by a 2d segment
```

<a id="sym-1276525"></a>

## UE::CADKernel::FTopologicalEdge::ReturnIfValid

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 165 · prototype

```
TSharedPtr<FTopologicalEdge> UE::CADKernel::FTopologicalEdge::ReturnIfValid(TSharedRef<FTopologicalEdge> & InEdge,bool bCheckVertices)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275383)

Комментарий исходника

```
To check the build edge before returning it or return TSharedPtr<FTopologicalEdge>() if the edge is not valid
```

<a id="sym-1276526"></a>

## UE::CADKernel::FTopologicalEdge::~FTopologicalEdge

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 167 · function

```
UE::CADKernel::FTopologicalEdge::~FTopologicalEdge()
```

Передаёт управление FTopologicalEdge::Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 167–170

```
169 Вызывает FTopologicalEdge::Empty()
```

<a id="sym-1276527"></a>

## UE::CADKernel::FTopologicalEdge::Empty

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 172 · prototype

```
void UE::CADKernel::FTopologicalEdge::Empty()
```

[Разбор связанной реализации](symbols-1276.md#sym-1275391)

<a id="sym-1276528"></a>

## UE::CADKernel::FTopologicalEdge::Serialize

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 174 · function

```
void UE::CADKernel::FTopologicalEdge::Serialize(FCADKernelArchive & Ar)
```

AST · строки 174–184

```
176 Вызывает TLinkable<FTopologicalEdge, FEdgeLink>::Serialize(Ar)
177 Вызывает SerializeIdent(Ar, StartVertex)
178 Вызывает SerializeIdent(Ar, EndVertex)
179 Вызывает SerializeIdent(Ar, Curve)
180 Операция — Ar << Boundary
181 Вызывает SerializeIdent(Ar, &Loop)
182 Операция — Ar << Length3D
183 Записывает в Max2DTolerance значение Length3D * FactorToComputeMaxTol
```

<a id="sym-1276529"></a>

## UE::CADKernel::FTopologicalEdge::SpawnIdent

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 186 · prototype

```
void UE::CADKernel::FTopologicalEdge::SpawnIdent(FDatabase & Database)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275428)

<a id="sym-1276530"></a>

## UE::CADKernel::FTopologicalEdge::ResetMarkersRecursively

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 188 · function

```
void UE::CADKernel::FTopologicalEdge::ResetMarkersRecursively() const
```

AST · строки 188–195

```
190 Вызывает TLinkable<FTopologicalEdge, FEdgeLink>::ResetMarkersRecursively()
191 Вызывает StartVertex->ResetMarkersRecursively()
192 Вызывает EndVertex->ResetMarkersRecursively()
194 Вызывает Curve->ResetMarkersRecursively()
194 Операция — ;
```

<a id="sym-1276531"></a>

## UE::CADKernel::FTopologicalEdge::GetInfo

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 198 · prototype

```
FInfoEntity & UE::CADKernel::FTopologicalEdge::GetInfo(FInfoEntity &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1276532"></a>

## UE::CADKernel::FTopologicalEdge::GetTolerance3D

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 201 · function

```
double UE::CADKernel::FTopologicalEdge::GetTolerance3D() const
```

AST · строки 201–204

```
203 Возвращает GetCurve()->GetCarrierSurface()->Get3DTolerance()
```

<a id="sym-1276533"></a>

## UE::CADKernel::FTopologicalEdge::GetTolerance2DAt

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 206 · function

```
double UE::CADKernel::FTopologicalEdge::GetTolerance2DAt(double Coordinate) const
```

AST · строки 206–209

```
208 Возвращает FMath::Min(Max2DTolerance, GetCurve()->GetToleranceAt(Coordinate))
```

<a id="sym-1276534"></a>

## UE::CADKernel::FTopologicalEdge::GetEntityType

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 211 · function

```
EEntity UE::CADKernel::FTopologicalEdge::GetEntityType() const
```

AST · строки 211–214

```
213 Возвращает EEntity::TopologicalEdge
```

<a id="sym-1276535"></a>

## UE::CADKernel::FTopologicalEdge::LinkVertex

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 218 · prototype

```
void UE::CADKernel::FTopologicalEdge::LinkVertex()
```

[Разбор связанной реализации](symbols-1276.md#sym-1275374)

<a id="sym-1276536"></a>

## UE::CADKernel::FTopologicalEdge::CheckIfDegenerated

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 224 · prototype

```
bool UE::CADKernel::FTopologicalEdge::CheckIfDegenerated() const
```

[Разбор связанной реализации](symbols-1276.md#sym-1275377)

Комментарий исходника

```
Checks if the carrier curve is degenerated i.e. the 2d length of the curve is nearly zero
If the 3d length is nearly zero, the edge is flag as degenerated
```

<a id="sym-1276537"></a>

## UE::CADKernel::FTopologicalEdge::IsLinkableTo

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 231 · prototype

```
bool UE::CADKernel::FTopologicalEdge::IsLinkableTo(const FTopologicalEdge & Edge,double EdgeLengthTolerance) const
```

[Разбор связанной реализации](symbols-1276.md#sym-1275387)

Комментарий исходника

```
It can be linked to the edge if :
 - they have the same length (5% or +/- EdgeLengthTolerance)
 - they are ~tangent at their extremities i.e @see IsTangentAtExtremitiesWith
```

<a id="sym-1276538"></a>

## UE::CADKernel::FTopologicalEdge::LinkIfCoincident

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 241 · prototype

```
void UE::CADKernel::FTopologicalEdge::LinkIfCoincident(FTopologicalEdge & OtherEdge,double EdgeLengthTolerance,double SquareJoiningTolerance)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275388)

Комментарий исходника

```
Link two edges.
Two edges can be linked if :
 - Their extremities coincide following SquareJoiningTolerance's criteria,
 - They are linkable (@see IsLinkableTo)

This step must be done when the loop is finalize because in some case edges can be delete, split, extend... to avoid problems
```

<a id="sym-1276539"></a>

## UE::CADKernel::FTopologicalEdge::Link

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 248 · prototype

```
void UE::CADKernel::FTopologicalEdge::Link(FTopologicalEdge & OtherEdge)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275389)

Комментарий исходника

```
Link with the other edge.
No check is performed except check if degenerated ot deleted.
If checks are needed, use LinkIfCoincident
```

<a id="sym-1276540"></a>

## UE::CADKernel::FTopologicalEdge::Disjoin

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 254 · prototype

```
void UE::CADKernel::FTopologicalEdge::Disjoin()
```

[Разбор связанной реализации](symbols-1276.md#sym-1275390)

Комментарий исходника

```
Remove the edge and the extremity vertices of the linked entity
vs UnlinkTwinEntities delete only the edge link
```

<a id="sym-1276541"></a>

## UE::CADKernel::FTopologicalEdge::Unlink

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 260 · function

```
void UE::CADKernel::FTopologicalEdge::Unlink()
```

Передаёт управление Disjoin без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 260–263

```
262 Вызывает Disjoin()
```

<a id="sym-1276542"></a>

## UE::CADKernel::FTopologicalEdge::GetLinkActiveEdge

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 266 · function

```
TSharedRef<const FTopologicalEdge> UE::CADKernel::FTopologicalEdge::GetLinkActiveEdge() const
```

AST · строки 266–269

```
268 Возвращает StaticCastSharedRef<const FTopologicalEdge>(GetLinkActiveEntity())
```

<a id="sym-1276543"></a>

## UE::CADKernel::FTopologicalEdge::GetLinkActiveEdge

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 271 · function

```
TSharedRef<FTopologicalEdge> UE::CADKernel::FTopologicalEdge::GetLinkActiveEdge()
```

AST · строки 271–274

```
273 Возвращает StaticCastSharedRef<FTopologicalEdge>(GetLinkActiveEntity())
```

<a id="sym-1276544"></a>

## UE::CADKernel::FTopologicalEdge::GetFirstTwinEdge

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 276 · function

```
FTopologicalEdge * UE::CADKernel::FTopologicalEdge::GetFirstTwinEdge() const
```

AST · строки 276–290

```
278 Если (!TopologicalLink)
280   Возвращает nullptr
283 Если (TopologicalLink->GetTwinEntities().Num() < 2)
285   Возвращает nullptr
288 Объявляет — FTopologicalEdge* FirstTwinEdge = (TopologicalLink->GetTwinEntities()[0] == this) ? TopologicalLink->GetTwinEntities()[1] : TopologicalLink->GetTwinEntities()[0];
289 Возвращает FirstTwinEdge
```

<a id="sym-1276545"></a>

## UE::CADKernel::FTopologicalEdge::GetTwinEdge

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 292 · function

```
FTopologicalEdge * UE::CADKernel::FTopologicalEdge::GetTwinEdge() const
```

AST · строки 292–300

```
294 Объявляет — const TArray<FTopologicalEdge*>& TwinEdges = GetTwinEntities();
295 Если (TwinEdges.Num() > 1)
297   Возвращает TwinEdges[0] == this ? TwinEdges[1] : TwinEdges[0]
299 Возвращает nullptr
```

<a id="sym-1276546"></a>

## UE::CADKernel::FTopologicalEdge::IsSameDirection

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 305 · prototype

```
bool UE::CADKernel::FTopologicalEdge::IsSameDirection(const FTopologicalEdge & Edge) const
```

[Разбор связанной реализации](symbols-1276.md#sym-1275413)

Комментарий исходника

```
@return true if the twin edge is in the same direction as this
```

<a id="sym-1276547"></a>

## UE::CADKernel::FTopologicalEdge::IsTangentAtExtremitiesWith

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 310 · prototype

```
bool UE::CADKernel::FTopologicalEdge::IsTangentAtExtremitiesWith(const FTopologicalEdge & Edge) const
```

[Разбор связанной реализации](symbols-1276.md#sym-1275385)

Комментарий исходника

```
@return true if it is ~tangent with the edge at their extremities i.e Cos(tangents) > cos(30 deg)
```

<a id="sym-1276548"></a>

## UE::CADKernel::FTopologicalEdge::IsClosed

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 315 · function

```
bool UE::CADKernel::FTopologicalEdge::IsClosed() const
```

AST · строки 315–318

```
317 Возвращает StartVertex->GetLinkActiveEntity() == EndVertex->GetLinkActiveEntity()
```

<a id="sym-1276549"></a>

## UE::CADKernel::FTopologicalEdge::ReplaceEdgeVertex

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 338 · prototype

```
void UE::CADKernel::FTopologicalEdge::ReplaceEdgeVertex(bool bIsStartVertex,TSharedRef<FTopologicalVertex> & NewVertex)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275423)

Комментарий исходника

```
This function is used to :
  - sew exactly two edges of the same loop
  - prepare to disconnect two edges connected by the same vertex

OldVertex = bStartVertex ? StartVertex : EndVertex
OldVertex can be an extremity of other edges
OldVertex can be link to other vertices (TopologicalLink can be valid or not)

NewVertex can be an extremity of other edges
NewVertex can be linked to other vertices (TopologicalLink can be valid or not)
NewVertex can be not linked to OldVertex

After the process:
OldVertex is no more connected to this edge but stay connected to its other linked edges
If OldVertex is isolated (not connected to any edge), OldVertex is deleted
otherwise OldVertex is linked to NewVertex
```

<a id="sym-1276550"></a>

## UE::CADKernel::FTopologicalEdge::GetLoop

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 343 · function

```
const FTopologicalLoop * UE::CADKernel::FTopologicalEdge::GetLoop() const
```

AST · строки 343–346

```
345 Возвращает Loop
```

<a id="sym-1276551"></a>

## UE::CADKernel::FTopologicalEdge::GetLoop

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 351 · function

```
FTopologicalLoop * UE::CADKernel::FTopologicalEdge::GetLoop()
```

AST · строки 351–354

```
353 Возвращает Loop
```

<a id="sym-1276552"></a>

## UE::CADKernel::FTopologicalEdge::GetFace

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 359 · prototype

```
FTopologicalFace * UE::CADKernel::FTopologicalEdge::GetFace() const
```

[Разбор связанной реализации](symbols-1276.md#sym-1275392)

Комментарий исходника

```
@return the carrier topological face
```

<a id="sym-1276553"></a>

## UE::CADKernel::FTopologicalEdge::GetStartVertex

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 363 · function

```
const TSharedRef<FTopologicalVertex> UE::CADKernel::FTopologicalEdge::GetStartVertex(EOrientation Forward) const
```

AST · строки 363–366

```
365 Возвращает (Forward == EOrientation::Front ? StartVertex.ToSharedRef() : EndVertex.ToSharedRef())
```

<a id="sym-1276554"></a>

## UE::CADKernel::FTopologicalEdge::GetEndVertex

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 368 · function

```
const TSharedRef<FTopologicalVertex> UE::CADKernel::FTopologicalEdge::GetEndVertex(EOrientation Forward) const
```

AST · строки 368–371

```
370 Возвращает (Forward == EOrientation::Front ? EndVertex.ToSharedRef() : StartVertex.ToSharedRef())
```

<a id="sym-1276555"></a>

## UE::CADKernel::FTopologicalEdge::GetStartVertex

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 373 · function

```
const TSharedRef<FTopologicalVertex> UE::CADKernel::FTopologicalEdge::GetStartVertex(bool Forward) const
```

AST · строки 373–376

```
375 Возвращает (Forward ? StartVertex.ToSharedRef() : EndVertex.ToSharedRef())
```

<a id="sym-1276556"></a>

## UE::CADKernel::FTopologicalEdge::GetEndVertex

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 378 · function

```
const TSharedRef<FTopologicalVertex> UE::CADKernel::FTopologicalEdge::GetEndVertex(bool Forward) const
```

AST · строки 378–381

```
380 Возвращает (Forward ? EndVertex.ToSharedRef() : StartVertex.ToSharedRef())
```

<a id="sym-1276557"></a>

## UE::CADKernel::FTopologicalEdge::GetStartVertex

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 383 · function

```
const TSharedRef<FTopologicalVertex> UE::CADKernel::FTopologicalEdge::GetStartVertex() const
```

Возвращает результат StartVertex.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 383–386

```
385 Возвращает StartVertex.ToSharedRef()
```

<a id="sym-1276558"></a>

## UE::CADKernel::FTopologicalEdge::GetEndVertex

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 388 · function

```
const TSharedRef<FTopologicalVertex> UE::CADKernel::FTopologicalEdge::GetEndVertex() const
```

Возвращает результат EndVertex.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 388–391

```
390 Возвращает EndVertex.ToSharedRef()
```

<a id="sym-1276559"></a>

## UE::CADKernel::FTopologicalEdge::GetStartVertex

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 393 · function

```
TSharedRef<FTopologicalVertex> UE::CADKernel::FTopologicalEdge::GetStartVertex()
```

Возвращает результат StartVertex.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 393–396

```
395 Возвращает StartVertex.ToSharedRef()
```

<a id="sym-1276560"></a>

## UE::CADKernel::FTopologicalEdge::GetEndVertex

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 398 · function

```
TSharedRef<FTopologicalVertex> UE::CADKernel::FTopologicalEdge::GetEndVertex()
```

Возвращает результат EndVertex.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 398–401

```
400 Возвращает EndVertex.ToSharedRef()
```

<a id="sym-1276561"></a>

## UE::CADKernel::FTopologicalEdge::GetOtherVertex

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 403 · function

```
TSharedPtr<FTopologicalVertex> UE::CADKernel::FTopologicalEdge::GetOtherVertex(const TSharedRef<FTopologicalVertex> & Vertex)
```

AST · строки 403–406

```
405 Возвращает (Vertex->GetLink() == StartVertex->GetLink() ? EndVertex : (Vertex->GetLink() == EndVertex->GetLink() ? StartVertex : TSharedPtr<FTopologicalVertex>()))
```

<a id="sym-1276562"></a>

## UE::CADKernel::FTopologicalEdge::GetOtherVertex

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 408 · function

```
FTopologicalVertex * UE::CADKernel::FTopologicalEdge::GetOtherVertex(FTopologicalVertex & Vertex)
```

AST · строки 408–411

```
410 Возвращает (Vertex.GetLink() == StartVertex->GetLink() ? EndVertex.Get() : (Vertex.GetLink() == EndVertex->GetLink() ? StartVertex.Get() : nullptr))
```

<a id="sym-1276563"></a>

## UE::CADKernel::FTopologicalEdge::GetOtherVertex

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 413 · function

```
const FTopologicalVertex * UE::CADKernel::FTopologicalEdge::GetOtherVertex(const FTopologicalVertex & Vertex) const
```

AST · строки 413–416

```
415 Возвращает (Vertex.GetLink() == StartVertex->GetLink() ? EndVertex.Get() : (Vertex.GetLink() == EndVertex->GetLink() ? StartVertex.Get() : nullptr))
```

<a id="sym-1276564"></a>

## UE::CADKernel::FTopologicalEdge::GetOtherVertex

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 418 · function

```
const TSharedPtr<FTopologicalVertex> UE::CADKernel::FTopologicalEdge::GetOtherVertex(const TSharedRef<FTopologicalVertex> & Vertex) const
```

AST · строки 418–421

```
420 Возвращает (Vertex->GetLink() == StartVertex->GetLink() ? EndVertex : (Vertex->GetLink() == EndVertex->GetLink() ? StartVertex : TSharedPtr<FTopologicalVertex>()))
```

<a id="sym-1276565"></a>

## UE::CADKernel::FTopologicalEdge::SetStartVertex

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 423 · prototype

```
void UE::CADKernel::FTopologicalEdge::SetStartVertex(const double NewCoordinate)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275394)

<a id="sym-1276566"></a>

## UE::CADKernel::FTopologicalEdge::SetEndVertex

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 424 · prototype

```
void UE::CADKernel::FTopologicalEdge::SetEndVertex(const double NewCoordinate)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275395)

<a id="sym-1276567"></a>

## UE::CADKernel::FTopologicalEdge::SetStartVertex

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 426 · prototype

```
void UE::CADKernel::FTopologicalEdge::SetStartVertex(const double NewCoordinate,const FVector & NewPoint3D)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275396)

<a id="sym-1276568"></a>

## UE::CADKernel::FTopologicalEdge::SetEndVertex

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 427 · prototype

```
void UE::CADKernel::FTopologicalEdge::SetEndVertex(const double NewCoordinate,const FVector & NewPoint3D)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275397)

<a id="sym-1276569"></a>

## UE::CADKernel::FTopologicalEdge::GetBoundary

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 431 · function

```
const FLinearBoundary & UE::CADKernel::FTopologicalEdge::GetBoundary() const
```

Границы Ctags · строки 431–434

```
433 Возвращает Boundary
```

<a id="sym-1276570"></a>

## UE::CADKernel::FTopologicalEdge::GetStartCurvilinearCoordinates

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 436 · function

```
double UE::CADKernel::FTopologicalEdge::GetStartCurvilinearCoordinates() const
```

Возвращает результат Boundary.GetMin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 436–439

```
438 Возвращает Boundary.GetMin()
```

<a id="sym-1276571"></a>

## UE::CADKernel::FTopologicalEdge::GetEndCurvilinearCoordinates

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 441 · function

```
double UE::CADKernel::FTopologicalEdge::GetEndCurvilinearCoordinates() const
```

Возвращает результат Boundary.GetMax без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 441–444

```
443 Возвращает Boundary.GetMax()
```

<a id="sym-1276572"></a>

## UE::CADKernel::FTopologicalEdge::GetStartBarycenter

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 449 · function

```
FVector UE::CADKernel::FTopologicalEdge::GetStartBarycenter()
```

Возвращает результат StartVertex->GetBarycenter без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 449–452

```
451 Возвращает StartVertex->GetBarycenter()
```

<a id="sym-1276573"></a>

## UE::CADKernel::FTopologicalEdge::GetEndBarycenter

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 457 · function

```
FVector UE::CADKernel::FTopologicalEdge::GetEndBarycenter()
```

Возвращает результат EndVertex->GetBarycenter без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 457–460

```
459 Возвращает EndVertex->GetBarycenter()
```

<a id="sym-1276574"></a>

## UE::CADKernel::FTopologicalEdge::GetStartCoordinate

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 465 · function

```
FVector UE::CADKernel::FTopologicalEdge::GetStartCoordinate()
```

Возвращает результат StartVertex->GetCoordinates без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 465–468

```
467 Возвращает StartVertex->GetCoordinates()
```

<a id="sym-1276575"></a>

## UE::CADKernel::FTopologicalEdge::GetEndCoordinate

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 473 · function

```
FVector UE::CADKernel::FTopologicalEdge::GetEndCoordinate()
```

Возвращает результат EndVertex->GetCoordinates без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 473–476

```
475 Возвращает EndVertex->GetCoordinates()
```

<a id="sym-1276576"></a>

## UE::CADKernel::FTopologicalEdge::GetTangentsAtExtremities

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 478 · prototype

```
void UE::CADKernel::FTopologicalEdge::GetTangentsAtExtremities(FVector & StartTangent,FVector & EndTangent,bool bForward) const
```

[Разбор связанной реализации](symbols-1276.md#sym-1275400)

<a id="sym-1276577"></a>

## UE::CADKernel::FTopologicalEdge::GetTangentsAtExtremities

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 479 · function

```
void UE::CADKernel::FTopologicalEdge::GetTangentsAtExtremities(FVector & StartTangent,FVector & EndTangent,EOrientation Orientation) const
```

Передаёт управление GetTangentsAtExtremities с аргументами StartTangent, EndTangent, Orientation == EOrientation::Front. Сам вызов записан как отдельная инструкция.

AST · строки 479–482

```
481 Вызывает GetTangentsAtExtremities(StartTangent, EndTangent, Orientation == EOrientation::Front)
```

<a id="sym-1276578"></a>

## UE::CADKernel::FTopologicalEdge::GetMesh

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 486 · function

```
const FEdgeMesh * UE::CADKernel::FTopologicalEdge::GetMesh() const
```

AST · строки 486–497

```
488 Если (GetLinkActiveEntity() != AsShared())
490   Возвращает GetLinkActiveEdge()->GetMesh()
492 Если (Mesh.IsValid())
494   Возвращает Mesh.Get()
496 Возвращает nullptr
```

<a id="sym-1276579"></a>

## UE::CADKernel::FTopologicalEdge::GetOrCreateMesh

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 499 · prototype

```
FEdgeMesh & UE::CADKernel::FTopologicalEdge::GetOrCreateMesh(FModelMesh & MeshModel)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275414)

<a id="sym-1276580"></a>

## UE::CADKernel::FTopologicalEdge::RemovePreMesh

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 505 · prototype

```
void UE::CADKernel::FTopologicalEdge::RemovePreMesh()
```

[Разбор связанной реализации](symbols-1276.md#sym-1275415)

Комментарий исходника

```
If the mesh of the edge is not built, Empty the CuttingPoints 
This allows to recompute a new discretization of the mesh based among other things on a new imposed cutting points (mesh of thin zone process)
```

<a id="sym-1276581"></a>

## UE::CADKernel::FTopologicalEdge::GetPreMeshedTwin

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 507 · prototype

```
const FTopologicalEdge * UE::CADKernel::FTopologicalEdge::GetPreMeshedTwin() const
```

[Разбор связанной реализации](symbols-1276.md#sym-1275416)

<a id="sym-1276582"></a>

## UE::CADKernel::FTopologicalEdge::GetPreMeshedTwin

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 508 · function

```
FTopologicalEdge * UE::CADKernel::FTopologicalEdge::GetPreMeshedTwin()
```

AST · строки 508–511

```
510 Возвращает const_cast<FTopologicalEdge*> (static_cast<const FTopologicalEdge*>(this)->GetPreMeshedTwin())
```

<a id="sym-1276583"></a>

## UE::CADKernel::FTopologicalEdge::ComputeCrossingPointCoordinates

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 518 · prototype

```
void UE::CADKernel::FTopologicalEdge::ComputeCrossingPointCoordinates()
```

[Разбор связанной реализации](symbols-1276.md#sym-1275393)

Комментарий исходника

```
Generate a sampling of the curve.
This sampling is used by apply meshing criteria function to defined the optimal mesh of the edge.
This sampling is saved in CrossingPointUs TArray.
```

<a id="sym-1276584"></a>

## UE::CADKernel::FTopologicalEdge::EvaluateCuttingPointNum

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 520 · prototype

```
int32 UE::CADKernel::FTopologicalEdge::EvaluateCuttingPointNum()
```

[Разбор связанной реализации](symbols-1276.md#sym-1275402)

<a id="sym-1276585"></a>

## UE::CADKernel::FTopologicalEdge::InitDeltaUs

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 522 · function

```
void UE::CADKernel::FTopologicalEdge::InitDeltaUs()
```

AST · строки 522–529

```
524 Объявляет — int32 Size = CrossingPointUs.Num();
525 Вызывает ensureCADKernel(Size >= 2)
526 Вызывает CrossingPointUs.SetNum(Size)
527 Вызывает CrossingPointDeltaUMins.Init(DOUBLE_SMALL_NUMBER, Size - 1)
528 Вызывает CrossingPointDeltaUMaxs.Init(2.0 * (GetEndCurvilinearCoordinates() - GetStartCurvilinearCoordinates()), Size - 1)
```

<a id="sym-1276586"></a>

## UE::CADKernel::FTopologicalEdge::GetCrossingPointUs

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 531 · function

```
const TArray<double> & UE::CADKernel::FTopologicalEdge::GetCrossingPointUs() const
```

Границы Ctags · строки 531–534

```
533 Возвращает CrossingPointUs
```

<a id="sym-1276587"></a>

## UE::CADKernel::FTopologicalEdge::GetCrossingPointUs

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 536 · function

```
TArray<double> & UE::CADKernel::FTopologicalEdge::GetCrossingPointUs()
```

Границы Ctags · строки 536–539

```
538 Возвращает CrossingPointUs
```

<a id="sym-1276588"></a>

## UE::CADKernel::FTopologicalEdge::GetDeltaUMins

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 541 · function

```
TArray<double> & UE::CADKernel::FTopologicalEdge::GetDeltaUMins()
```

Границы Ctags · строки 541–544

```
543 Возвращает CrossingPointDeltaUMins
```

<a id="sym-1276589"></a>

## UE::CADKernel::FTopologicalEdge::GetDeltaUMaxs

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 546 · function

```
TArray<double> & UE::CADKernel::FTopologicalEdge::GetDeltaUMaxs()
```

Границы Ctags · строки 546–549

```
548 Возвращает CrossingPointDeltaUMaxs
```

<a id="sym-1276590"></a>

## UE::CADKernel::FTopologicalEdge::GetDeltaUMaxs

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 551 · function

```
const TArray<double> & UE::CADKernel::FTopologicalEdge::GetDeltaUMaxs() const
```

Границы Ctags · строки 551–554

```
553 Возвращает CrossingPointDeltaUMaxs
```

<a id="sym-1276591"></a>

## UE::CADKernel::FTopologicalEdge::GetDeltaUFor

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 556 · function

```
double UE::CADKernel::FTopologicalEdge::GetDeltaUFor(double Coordinate,int32 & Index) const
```

AST · строки 556–574

```
558 Цикл — for (; Index < CrossingPointUs.Num() - 1; ++Index)
560   Если (Coordinate < CrossingPointUs[Index + 1])
562     Если (Coordinate > CrossingPointUs[Index] - DOUBLE_SMALL_NUMBER)
564       Выходит из ближайшего цикла или switch — break;
566     Записывает в Index значение 0
567     Если (Coordinate < CrossingPointUs[1])
569       Выходит из ближайшего цикла или switch — break;
573 Возвращает CrossingPointDeltaUMaxs[Index]
```

<a id="sym-1276592"></a>

## UE::CADKernel::FTopologicalEdge::GetCuttingPoints

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 576 · function

```
TArray<FCuttingPoint> & UE::CADKernel::FTopologicalEdge::GetCuttingPoints()
```

Границы Ctags · строки 576–579

```
578 Возвращает CuttingPointUs
```

<a id="sym-1276593"></a>

## UE::CADKernel::FTopologicalEdge::GetCuttingPoints

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 581 · function

```
const TArray<FCuttingPoint> & UE::CADKernel::FTopologicalEdge::GetCuttingPoints() const
```

Границы Ctags · строки 581–584

```
583 Возвращает CuttingPointUs
```

<a id="sym-1276594"></a>

## UE::CADKernel::FTopologicalEdge::GetCuttingPointCoordinates

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 586 · prototype

```
TArray<double> UE::CADKernel::FTopologicalEdge::GetCuttingPointCoordinates() const
```

[Разбор связанной реализации](symbols-1276.md#sym-1275420)

<a id="sym-1276595"></a>

## UE::CADKernel::FTopologicalEdge::TransferCuttingPointFromMeshedEdge

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 588 · prototype

```
void UE::CADKernel::FTopologicalEdge::TransferCuttingPointFromMeshedEdge(bool bOnlyWithOppositeNode,FAddCuttingPointFunc AddCuttingPoint)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275419)

<a id="sym-1276596"></a>

## UE::CADKernel::FTopologicalEdge::GetPreElementLengths

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 593 · prototype

```
TArray<double> UE::CADKernel::FTopologicalEdge::GetPreElementLengths() const
```

[Разбор связанной реализации](symbols-1276.md#sym-1275421)

Комментарий исходника

```
Compute the lengths of each pre-elements of the edge i.e the elements based of the cutting points of the edges.
```

<a id="sym-1276597"></a>

## UE::CADKernel::FTopologicalEdge::SortImposedCuttingPoints

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 596 · prototype

```
void UE::CADKernel::FTopologicalEdge::SortImposedCuttingPoints()
```

[Разбор связанной реализации](symbols-1276.md#sym-1275409)

Комментарий исходника

```
For thin zone purpose
```

<a id="sym-1276598"></a>

## UE::CADKernel::FTopologicalEdge::GetImposedCuttingPoints

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 598 · function

```
const TArray<FImposedCuttingPoint> & UE::CADKernel::FTopologicalEdge::GetImposedCuttingPoints() const
```

Границы Ctags · строки 598–601

```
600 Возвращает ImposedCuttingPointUs
```

<a id="sym-1276599"></a>

## UE::CADKernel::FTopologicalEdge::AddThinZone

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 603 · function

```
void UE::CADKernel::FTopologicalEdge::AddThinZone(FThinZoneSide * InThinZoneSide,const FLinearBoundary & InThinZoneBounds)
```

AST · строки 603–610

```
605 Если (InThinZoneSide)
607   Вызывает ThinZoneSides.AddUnique(InThinZoneSide)
608   Вызывает ThinZoneBounds.Add(InThinZoneBounds)
```

<a id="sym-1276600"></a>

## UE::CADKernel::FTopologicalEdge::GetThinZoneCount

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 612 · function

```
int32 UE::CADKernel::FTopologicalEdge::GetThinZoneCount() const
```

Возвращает результат ThinZoneSides.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 612–615

```
614 Возвращает ThinZoneSides.Num()
```

<a id="sym-1276601"></a>

## UE::CADKernel::FTopologicalEdge::GetThinZoneSides

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 617 · function

```
const TArray<FThinZoneSide * > & UE::CADKernel::FTopologicalEdge::GetThinZoneSides() const
```

Границы Ctags · строки 617–620

```
619 Возвращает ThinZoneSides
```

<a id="sym-1276602"></a>

## UE::CADKernel::FTopologicalEdge::GetThinZoneBounds

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 622 · function

```
const TArray<FLinearBoundary> & UE::CADKernel::FTopologicalEdge::GetThinZoneBounds() const
```

Границы Ctags · строки 622–625

```
624 Возвращает ThinZoneBounds
```

<a id="sym-1276603"></a>

## UE::CADKernel::FTopologicalEdge::AddImposedCuttingPointU

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 627 · prototype

```
void UE::CADKernel::FTopologicalEdge::AddImposedCuttingPointU(const double ImposedCuttingPointU,const int32 OppositeNodeIndex,const double DeltaU)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275417)

<a id="sym-1276604"></a>

## UE::CADKernel::FTopologicalEdge::AddTwinsCuttingPoint

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 628 · prototype

```
void UE::CADKernel::FTopologicalEdge::AddTwinsCuttingPoint(const double Coord,const double DeltaU)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275418)

<a id="sym-1276605"></a>

## UE::CADKernel::FTopologicalEdge::GenerateMeshElements

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 630 · prototype

```
void UE::CADKernel::FTopologicalEdge::GenerateMeshElements(FModelMesh & MeshModel)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275412)

<a id="sym-1276606"></a>

## UE::CADKernel::FTopologicalEdge::GetCurve

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 634 · function

```
TSharedRef<FRestrictionCurve> UE::CADKernel::FTopologicalEdge::GetCurve() const
```

Возвращает результат Curve.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 634–637

```
636 Возвращает Curve.ToSharedRef()
```

<a id="sym-1276607"></a>

## UE::CADKernel::FTopologicalEdge::GetCurve

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 639 · function

```
TSharedRef<FRestrictionCurve> UE::CADKernel::FTopologicalEdge::GetCurve()
```

Возвращает результат Curve.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 639–642

```
641 Возвращает Curve.ToSharedRef()
```

<a id="sym-1276608"></a>

## UE::CADKernel::FTopologicalEdge::ComputeLength

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 644 · prototype

```
void UE::CADKernel::FTopologicalEdge::ComputeLength()
```

[Разбор связанной реализации](symbols-1276.md#sym-1275398)

<a id="sym-1276609"></a>

## UE::CADKernel::FTopologicalEdge::Length

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 645 · prototype

```
double UE::CADKernel::FTopologicalEdge::Length() const
```

[Разбор связанной реализации](symbols-1276.md#sym-1275399)

<a id="sym-1276610"></a>

## UE::CADKernel::FTopologicalEdge::Sample

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 650 · prototype

```
void UE::CADKernel::FTopologicalEdge::Sample(const double DesiredSegmentLength,TArray<double> & OutCoordinates) const
```

[Разбор связанной реализации](symbols-1276.md#sym-1275401)

Комментарий исходника

```
Samples the curve with segments of a desired length
```

<a id="sym-1276611"></a>

## UE::CADKernel::FTopologicalEdge::EvaluatePoint

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 656 · function

```
void UE::CADKernel::FTopologicalEdge::EvaluatePoint(double InCoordinate,int32 Derivative,FCurvePoint & Point) const
```

Передаёт управление Curve->EvaluatePoint с аргументами InCoordinate, Point, Derivative. Сам вызов записан как отдельная инструкция.

AST · строки 656–659

```
658 Вызывает Curve->EvaluatePoint(InCoordinate, Point, Derivative)
```

<a id="sym-1276612"></a>

## UE::CADKernel::FTopologicalEdge::EvaluatePoints

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 665 · function

```
void UE::CADKernel::FTopologicalEdge::EvaluatePoints(const TArray<double> & InCoordinates,int32 DerivativeOrder,TArray<FCurvePoint> & OutPoints) const
```

Передаёт управление Curve->EvaluatePoints с аргументами InCoordinates, OutPoints, DerivativeOrder. Сам вызов записан как отдельная инструкция.

AST · строки 665–668

```
667 Вызывает Curve->EvaluatePoints(InCoordinates, OutPoints, DerivativeOrder)
```

<a id="sym-1276613"></a>

## UE::CADKernel::FTopologicalEdge::ApproximatePoints

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 673 · function

```
void UE::CADKernel::FTopologicalEdge::ApproximatePoints(const TArray<double> & InCoordinates,TArray<FVector> & OutPoints) const
```

Передаёт управление Curve->Approximate3DPoints с аргументами InCoordinates, OutPoints. Сам вызов записан как отдельная инструкция.

AST · строки 673–676

```
675 Вызывает Curve->Approximate3DPoints(InCoordinates, OutPoints)
```

<a id="sym-1276614"></a>

## UE::CADKernel::FTopologicalEdge::Approximate2DPoint

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 681 · function

```
FVector2d UE::CADKernel::FTopologicalEdge::Approximate2DPoint(const double InCoordinate) const
```

Возвращает результат Curve->Approximate2DPoint с аргументами InCoordinate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 681–684

```
683 Возвращает Curve->Approximate2DPoint(InCoordinate)
```

<a id="sym-1276615"></a>

## UE::CADKernel::FTopologicalEdge::Approximate2DPoints

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 689 · function

```
void UE::CADKernel::FTopologicalEdge::Approximate2DPoints(const TArray<double> & InCoordinates,TArray<FVector2d> & OutPoints) const
```

Передаёт управление Curve->Approximate2DPoints с аргументами InCoordinates, OutPoints. Сам вызов записан как отдельная инструкция.

AST · строки 689–692

```
691 Вызывает Curve->Approximate2DPoints(InCoordinates, OutPoints)
```

<a id="sym-1276616"></a>

## UE::CADKernel::FTopologicalEdge::ApproximatePolyline

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 697 · function

```
void UE::CADKernel::FTopologicalEdge::ApproximatePolyline(FSurfacicPolyline & Polyline) const
```

Передаёт управление Curve->ApproximatePolyline с аргументами Polyline. Сам вызов записан как отдельная инструкция.

AST · строки 697–700

```
699 Вызывает Curve->ApproximatePolyline(Polyline)
```

<a id="sym-1276617"></a>

## UE::CADKernel::FTopologicalEdge::GetTangentAt

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 702 · function

```
FVector UE::CADKernel::FTopologicalEdge::GetTangentAt(const double InCoordinate) const
```

Возвращает результат Curve->GetTangentAt с аргументами InCoordinate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 702–705

```
704 Возвращает Curve->GetTangentAt(InCoordinate)
```

<a id="sym-1276618"></a>

## UE::CADKernel::FTopologicalEdge::GetTangent2DAt

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 707 · function

```
FVector2d UE::CADKernel::FTopologicalEdge::GetTangent2DAt(const double InCoordinate) const
```

Возвращает результат Curve->GetTangent2DAt с аргументами InCoordinate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 707–710

```
709 Возвращает Curve->GetTangent2DAt(InCoordinate)
```

<a id="sym-1276619"></a>

## UE::CADKernel::FTopologicalEdge::GetTangentAt

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 715 · prototype

```
FVector UE::CADKernel::FTopologicalEdge::GetTangentAt(const FTopologicalVertex & InVertex)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275426)

Комментарий исходника

```
Return the tangent at the input vertex
```

<a id="sym-1276620"></a>

## UE::CADKernel::FTopologicalEdge::GetTangent2DAt

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 716 · prototype

```
FVector2d UE::CADKernel::FTopologicalEdge::GetTangent2DAt(const FTopologicalVertex & InVertex)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275427)

<a id="sym-1276621"></a>

## UE::CADKernel::FTopologicalEdge::ProjectPoint

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 722 · function

```
double UE::CADKernel::FTopologicalEdge::ProjectPoint(const PointType & InPointToProject,PointType & OutProjectedPoint) const
```

Возвращает результат Curve->GetCoordinateOfProjectedPoint с аргументами Boundary, InPointToProject, OutProjectedPoint. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 722–725

```
724 Возвращает Curve->GetCoordinateOfProjectedPoint(Boundary, InPointToProject, OutProjectedPoint)
```

<a id="sym-1276622"></a>

## UE::CADKernel::FTopologicalEdge::ProjectPoints

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 730 · function

```
void UE::CADKernel::FTopologicalEdge::ProjectPoints(const TArray<FVector> & InPointsToProject,TArray<double> & OutProjectedPointCoords,TArray<FVector> & OutProjectedPoints) const
```

Передаёт управление Curve->ProjectPoints с аргументами Boundary, InPointsToProject, OutProjectedPointCoords, OutProjectedPoints. Сам вызов записан как отдельная инструкция.

AST · строки 730–733

```
732 Вызывает Curve->ProjectPoints(Boundary, InPointsToProject, OutProjectedPointCoords, OutProjectedPoints)
```

<a id="sym-1276623"></a>

## UE::CADKernel::FTopologicalEdge::ProjectTwinEdgePoints

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 738 · function

```
void UE::CADKernel::FTopologicalEdge::ProjectTwinEdgePoints(const TArray<FVector> & InPointsToProject,bool bSameOrientation,TArray<double> & OutProjectedPointCoords) const
```

AST · строки 738–742

```
740 Объявляет — const double ToleranceOfProjection = Length3D * 0.1;
741 Вызывает Curve->ProjectTwinCurvePoints(Boundary, InPointsToProject, bSameOrientation, OutProjectedPointCoords, ToleranceOfProjection)
```

<a id="sym-1276624"></a>

## UE::CADKernel::FTopologicalEdge::ProjectTwinEdgePointsOn2DCurve

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 747 · prototype

```
void UE::CADKernel::FTopologicalEdge::ProjectTwinEdgePointsOn2DCurve(const TSharedRef<FTopologicalEdge> & InTwinEdge,const TArray<double> & InTwinEdgePointCoords,TArray<FVector2d> & OutPoints2D)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275411)

Комментарий исходника

```
Compute 2D points of the edge coincident the points of the twin edge defined by their coordinates
```

<a id="sym-1276625"></a>

## UE::CADKernel::FTopologicalEdge::ComputeIntersectionsWithIsos

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 749 · function

```
void UE::CADKernel::FTopologicalEdge::ComputeIntersectionsWithIsos(const TArray<double> & InIsoCoordinates,const EIso InTypeIso,const FSurfacicTolerance & ToleranceIso,TArray<double> & OutIntersection) const
```

Передаёт управление Curve->ComputeIntersectionsWithIsos с аргументами Boundary, InIsoCoordinates, InTypeIso, ToleranceIso, OutIntersection. Сам вызов записан как отдельная инструкция.

AST · строки 749–752

```
751 Вызывает Curve->ComputeIntersectionsWithIsos(Boundary, InIsoCoordinates, InTypeIso, ToleranceIso, OutIntersection)
```

<a id="sym-1276626"></a>

## UE::CADKernel::FTopologicalEdge::GetDiscretization2DPoints

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 758 · function

```
void UE::CADKernel::FTopologicalEdge::GetDiscretization2DPoints(EOrientation Orientation,TArray<PointType> & OutPoints) const
```

Передаёт управление Curve->GetDiscretizationPoints с аргументами Boundary, Orientation, OutPoints. Сам вызов записан как отдельная инструкция.

AST · строки 758–761

```
760 Вызывает Curve->GetDiscretizationPoints(Boundary, Orientation, OutPoints)
```

<a id="sym-1276627"></a>

## UE::CADKernel::FTopologicalEdge::TransformLocalCoordinateToActiveEdgeCoordinate

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 763 · prototype

```
double UE::CADKernel::FTopologicalEdge::TransformLocalCoordinateToActiveEdgeCoordinate(const double LocalCoordinate) const
```

[Разбор связанной реализации](symbols-1276.md#sym-1275404)

<a id="sym-1276628"></a>

## UE::CADKernel::FTopologicalEdge::TransformActiveEdgeCoordinateToLocalCoordinate

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 764 · prototype

```
double UE::CADKernel::FTopologicalEdge::TransformActiveEdgeCoordinateToLocalCoordinate(const double ActiveEdgeCoordinate) const
```

[Разбор связанной реализации](symbols-1276.md#sym-1275405)

<a id="sym-1276629"></a>

## UE::CADKernel::FTopologicalEdge::TransformTwinEdgeCoordinateToLocalCoordinate

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 765 · prototype

```
double UE::CADKernel::FTopologicalEdge::TransformTwinEdgeCoordinateToLocalCoordinate(const FTopologicalEdge & TwinEdge,const double InTwinCoordinate) const
```

[Разбор связанной реализации](symbols-1276.md#sym-1275403)

<a id="sym-1276630"></a>

## UE::CADKernel::FTopologicalEdge::TransformTwinEdgeCoordinatesToLocalCoordinates

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 767 · prototype

```
void UE::CADKernel::FTopologicalEdge::TransformTwinEdgeCoordinatesToLocalCoordinates(const FTopologicalEdge & TwinEdge,const TArray<double> & InActiveEdgeCoordinate,TArray<double> & OutLocalCoordinate) const
```

[Разбор связанной реализации](symbols-1276.md#sym-1275406)

<a id="sym-1276631"></a>

## UE::CADKernel::FTopologicalEdge::TransformActiveEdgeCoordinatesToLocalCoordinates

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 768 · prototype

```
void UE::CADKernel::FTopologicalEdge::TransformActiveEdgeCoordinatesToLocalCoordinates(const TArray<double> & InActiveEdgeCoordinate,TArray<double> & OutLocalCoordinate) const
```

[Разбор связанной реализации](symbols-1276.md#sym-1275408)

<a id="sym-1276632"></a>

## UE::CADKernel::FTopologicalEdge::TransformLocalCoordinatesToActiveEdgeCoordinates

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 769 · prototype

```
void UE::CADKernel::FTopologicalEdge::TransformLocalCoordinatesToActiveEdgeCoordinates(const TArray<double> & InLocalCoordinate,TArray<double> & OutActiveEdgeCoordinate) const
```

[Разбор связанной реализации](symbols-1276.md#sym-1275407)

<a id="sym-1276633"></a>

## UE::CADKernel::FTopologicalEdge::ComputeEdge2DProperties

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 774 · prototype

```
void UE::CADKernel::FTopologicalEdge::ComputeEdge2DProperties(FEdge2DProperties & SlopeCharacteristics)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275425)

Комментарий исходника

```
Compute the edge 2D properties i.e. the mean and standard deviation of the slop of the edge in the parametric space of the carrier surface
```

<a id="sym-1276634"></a>

## UE::CADKernel::FTopologicalEdge::GetExtremities

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 776 · function

```
void UE::CADKernel::FTopologicalEdge::GetExtremities(FSurfacicCurveExtremities & Extremities) const
```

Передаёт управление Curve->GetExtremities с аргументами Boundary, Extremities. Сам вызов записан как отдельная инструкция.

AST · строки 776–779

```
778 Вызывает Curve->GetExtremities(Boundary, Extremities)
```

<a id="sym-1276635"></a>

## UE::CADKernel::FTopologicalEdge::Offset2D

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 781 · prototype

```
void UE::CADKernel::FTopologicalEdge::Offset2D(const FVector2d & OffsetDirection)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275431)

<a id="sym-1276636"></a>

## UE::CADKernel::FTopologicalEdge::SplitAt

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 792 · prototype

```
FTopologicalVertex * UE::CADKernel::FTopologicalEdge::SplitAt(double SplittingCoordinate,const FVector & NewVertexCoordinate,bool bKeepStartVertexConnectivity,TSharedPtr<FTopologicalEdge> & OutNewEdge)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275429)

Комментарий исходника

```
Split the edge at input coordinate. The initial edge will be used for the first edge, the second edge will be return.
@param SplittingCoordinate
@param NewVertexCoordinate
@param bKeepStartVertexConnectivity: if true the new edge is connected to endVertex, otherwise the new edge is connected to start vertex
@param OutNewEdge, the second edge
```

<a id="sym-1276637"></a>

## UE::CADKernel::FTopologicalEdge::ExtendTo

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 798 · prototype

```
bool UE::CADKernel::FTopologicalEdge::ExtendTo(bool bStartExtremity,const FVector2d & NewExtremityCoordinate,TSharedRef<FTopologicalVertex> & NewVertex)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275424)

Комментарий исходника

```
Extend the Edge to the NewVertex.
NewVertex become the new extremity of the edge. The old vertex is unconnected of the edge.
```

<a id="sym-1276638"></a>

## UE::CADKernel::FTopologicalEdge::IsSharpEdge

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 800 · prototype

```
bool UE::CADKernel::FTopologicalEdge::IsSharpEdge() const
```

[Разбор связанной реализации](symbols-1276.md#sym-1275430)

<a id="sym-1276639"></a>

## UE::CADKernel::FTopologicalEdge::HasSameLengthAs

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 803 · prototype

```
bool UE::CADKernel::FTopologicalEdge::HasSameLengthAs(const FTopologicalEdge & Edge,double EdgeLengthTolerance) const
```

[Разбор связанной реализации](symbols-1276.md#sym-1275384)

Комментарий исходника

```
@return true if they have the same length +/- 5 % or +/- EdgeLengthTolerance
```

<a id="sym-1276640"></a>

## UE::CADKernel::FTopologicalEdge::IsDegenerated

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 811 · function

```
bool UE::CADKernel::FTopologicalEdge::IsDegenerated() const
```

Возвращает результат FHaveStates::IsDegenerated без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 811–814

```
813 Возвращает FHaveStates::IsDegenerated()
```

<a id="sym-1276641"></a>

## UE::CADKernel::FTopologicalEdge::IsThinPeak

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 829 · function

```
bool UE::CADKernel::FTopologicalEdge::IsThinPeak() const
```

AST · строки 829–832

```
831 Возвращает ((States & EHaveStates::ThinPeak) == EHaveStates::ThinPeak)
```

<a id="sym-1276642"></a>

## UE::CADKernel::FTopologicalEdge::SetThinPeakMarker

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 834 · function

```
void UE::CADKernel::FTopologicalEdge::SetThinPeakMarker() const
```

AST · строки 834–837

```
836 Обновляет States операцией |= с EHaveStates::ThinPeak
```

<a id="sym-1276643"></a>

## UE::CADKernel::FTopologicalEdge::ResetThinPeakMarker

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 839 · function

```
void UE::CADKernel::FTopologicalEdge::ResetThinPeakMarker() const
```

AST · строки 839–842

```
841 Обновляет States операцией &= с ~EHaveStates::ThinPeak
```

<a id="sym-1276644"></a>

## UE::CADKernel::FTopologicalEdge::IsVirtuallyMeshed

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 844 · function

```
bool UE::CADKernel::FTopologicalEdge::IsVirtuallyMeshed() const
```

AST · строки 844–847

```
846 Возвращает ((States & EHaveStates::IsVirtuallyMeshed) == EHaveStates::IsVirtuallyMeshed)
```

<a id="sym-1276645"></a>

## UE::CADKernel::FTopologicalEdge::SetVirtuallyMeshedMarker

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 849 · function

```
void UE::CADKernel::FTopologicalEdge::SetVirtuallyMeshedMarker() const
```

AST · строки 849–852

```
851 Обновляет States операцией |= с EHaveStates::IsVirtuallyMeshed
```

<a id="sym-1276646"></a>

## UE::CADKernel::FTopologicalEdge::ResetVirtuallyMeshedMarker

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 854 · function

```
void UE::CADKernel::FTopologicalEdge::ResetVirtuallyMeshedMarker() const
```

AST · строки 854–857

```
856 Обновляет States операцией &= с ~EHaveStates::IsVirtuallyMeshed
```

<a id="sym-1276647"></a>

## UE::CADKernel::FTopologicalEdge::IsBorder

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 862 · function

```
bool UE::CADKernel::FTopologicalEdge::IsBorder() const
```

AST · строки 862–865

```
864 Возвращает GetTwinEntityCount() == 1
```

<a id="sym-1276648"></a>

## UE::CADKernel::FTopologicalEdge::IsSurfacic

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 870 · function

```
bool UE::CADKernel::FTopologicalEdge::IsSurfacic() const
```

AST · строки 870–873

```
872 Возвращает GetTwinEntityCount() == 2
```

<a id="sym-1276649"></a>

## UE::CADKernel::FTopologicalEdge::IsConnectedTo

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 875 · prototype

```
bool UE::CADKernel::FTopologicalEdge::IsConnectedTo(const FTopologicalFace * Face) const
```

[Разбор связанной реализации](symbols-1276.md#sym-1275432)

<a id="sym-1276650"></a>

## UE::CADKernel::FTopologicalEdge::GetLinkedFaces

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 877 · prototype

```
TArray<FTopologicalFace * > UE::CADKernel::FTopologicalEdge::GetLinkedFaces() const
```

[Разбор связанной реализации](symbols-1276.md#sym-1275433)

<a id="sym-1276651"></a>

## UE::CADKernel::FTopologicalEdge::CreateEdgeByMergingEdges

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 885 · prototype

```
TSharedPtr<FTopologicalEdge> UE::CADKernel::FTopologicalEdge::CreateEdgeByMergingEdges(const double SmallEdgeTolerance,TArray<FOrientedEdge> & Edges,const TSharedRef<FTopologicalVertex> & StartVertex,const TSharedRef<FTopologicalVertex> & EndVertex)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275422)

Комментарий исходника

```
Merge successive edges of a face in a single edge.
Edges must not be topological linked to other faces i.e. edges must be border edges
The merged edges are deleted
@return TSharedPtr<FTopologicalEdge>() if failed
```

<a id="sym-1276652"></a>

## UE::CADKernel::FEdge2DProperties::Add

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 897 · function

```
void UE::CADKernel::FEdge2DProperties::Add(double InSlope,double InLength)
```

AST · строки 897–904

```
899 Объявляет — double Temp = InSlope * InLength;
900 Обновляет MediumSlope операцией += с Temp
901 Обновляет Temp операцией *= с InSlope
902 Обновляет StandardDeviation операцией += с Temp
903 Обновляет Length3D операцией += с InLength
```

<a id="sym-1276653"></a>

## UE::CADKernel::FEdge2DProperties::Add2

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 907 · function

```
void UE::CADKernel::FEdge2DProperties::Add2(FEdge2DProperties & Property)
```

AST · строки 907–917

```
909 Записывает в StandardDeviation значение (FMath::Square(StandardDeviation) + FMath::Square(MediumSlope)) * Length3D + (FMath::Square(Property.StandardDeviation) + FMath::Square(Property.MediumSlope)) * Property.Length3D
910 Записывает в MediumSlope значение MediumSlope * Length3D + Property.MediumSlope * Property.Length3D
911 Обновляет Length3D операцией += с Property.Length3D
913 Обновляет MediumSlope операцией /= с Length3D
914 Обновляет StandardDeviation операцией /= с Length3D
915 Обновляет StandardDeviation операцией -= с FMath::Square(MediumSlope)
916 Записывает в StandardDeviation значение sqrt(StandardDeviation)
```

<a id="sym-1276654"></a>

## UE::CADKernel::FEdge2DProperties::Add

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 920 · function

```
void UE::CADKernel::FEdge2DProperties::Add(FEdge2DProperties & Property)
```

AST · строки 920–925

```
922 Обновляет StandardDeviation операцией += с Property.StandardDeviation
923 Обновляет MediumSlope операцией += с Property.MediumSlope
924 Обновляет Length3D операцией += с Property.Length3D
```

<a id="sym-1276655"></a>

## UE::CADKernel::FEdge2DProperties::Finalize

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 927 · function

```
void UE::CADKernel::FEdge2DProperties::Finalize()
```

AST · строки 927–956

```
929 Обновляет MediumSlope операцией /= с Length3D
930 Обновляет StandardDeviation операцией /= с Length3D
931 Обновляет StandardDeviation операцией -= с FMath::Square(MediumSlope)
932 Если (StandardDeviation < 0)
934   Записывает в StandardDeviation значение 0
936 Иначе
938   Записывает в StandardDeviation значение sqrt(StandardDeviation)
940 Записывает в IsoType значение EIso::UndefinedIso
942 Если (MediumSlope < 0.2)
944   Если (StandardDeviation < 0.1)
946     Записывает в IsoType значение EIso::IsoU
949 Иначе
949   Если (MediumSlope > 1.8)
951     Если (StandardDeviation < 0.1)
953       Записывает в IsoType значение EIso::IsoV
```

<a id="sym-1276656"></a>

## UE::CADKernel::FCuttingPoint::FCuttingPoint

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 973 · function

```
UE::CADKernel::FCuttingPoint::FCuttingPoint()
```

AST · строки 973–979

```
974 Инициализирует — : Coordinate(0) , Type(ECoordinateType::OtherCoordinate) , OppositNodeIndices(FPairOfIndex::Undefined) , IsoDeltaU(HUGE_VAL)
978 Пустое тело функции.
```

<a id="sym-1276657"></a>

## UE::CADKernel::FCuttingPoint::FCuttingPoint

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 981 · function

```
UE::CADKernel::FCuttingPoint::FCuttingPoint(double InCoordinate,ECoordinateType InType)
```

AST · строки 981–987

```
982 Инициализирует — : Coordinate(InCoordinate) , Type(InType) , OppositNodeIndices(FPairOfIndex::Undefined) , IsoDeltaU(HUGE_VAL)
986 Пустое тело функции.
```

<a id="sym-1276658"></a>

## UE::CADKernel::FCuttingPoint::FCuttingPoint

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 989 · function

```
UE::CADKernel::FCuttingPoint::FCuttingPoint(double InCoordinate,ECoordinateType InType,FPairOfIndex InOppositNodeIndices,double DeltaU)
```

AST · строки 989–995

```
990 Инициализирует — : Coordinate(InCoordinate) , Type(InType) , OppositNodeIndices(InOppositNodeIndices) , IsoDeltaU(DeltaU)
994 Пустое тело функции.
```

<a id="sym-1276659"></a>

## UE::CADKernel::FCuttingPoint::FCuttingPoint

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 997 · function

```
UE::CADKernel::FCuttingPoint::FCuttingPoint(double InCoordinate,ECoordinateType InType,int32 InOppositeNodeId,double DeltaU)
```

AST · строки 997–1003

```
998 Инициализирует — : Coordinate(InCoordinate) , Type(InType) , OppositNodeIndices(InOppositeNodeId) , IsoDeltaU(DeltaU)
1002 Пустое тело функции.
```

<a id="sym-1276660"></a>

## UE::CADKernel::FCuttingGrid::operator []

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 1010 · function

```
TArray<FCuttingPoint> & UE::CADKernel::FCuttingGrid::operator [](EIso Iso)
```

Границы Ctags · строки 1010–1014

```
1012 Вызывает ensureCADKernel(Iso == 0 || Iso == 1)
1013 Возвращает Coordinates[Iso]
```

<a id="sym-1276661"></a>

## UE::CADKernel::FCuttingGrid::operator []

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 1016 · function

```
const TArray<FCuttingPoint> & UE::CADKernel::FCuttingGrid::operator [](EIso Iso) const
```

Границы Ctags · строки 1016–1020

```
1018 Вызывает ensureCADKernel(Iso == 0 || Iso == 1)
1019 Возвращает Coordinates[Iso]
```

<a id="sym-1276662"></a>

## UE::CADKernel::GetCuttingPointCoordinates

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEdge.h, строка 1025 · function

```
void UE::CADKernel::GetCuttingPointCoordinates(const TArray<FCuttingPointType> & CuttingPoints,TArray<double> & CuttingPointCoordinates)
```

AST · строки 1025–1032

```
1027 Вызывает CuttingPointCoordinates.Empty(CuttingPoints.Num())
1028 Перебор — for (const FCuttingPointType& CuttingPoint : CuttingPoints)
1030   Вызывает CuttingPointCoordinates.Add(CuttingPoint.Coordinate)
```

<a id="sym-1276663"></a>

## UE::CADKernel::FTopologicalEntity::GetKioId

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEntity.h, строка 24 · function

```
FIdent UE::CADKernel::FTopologicalEntity::GetKioId() const
```

AST · строки 24–27

```
26 Возвращает CtKioId
```

<a id="sym-1276664"></a>

## UE::CADKernel::FTopologicalEntity::Serialize

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEntity.h, строка 29 · function

```
void UE::CADKernel::FTopologicalEntity::Serialize(FCADKernelArchive & Ar)
```

AST · строки 29–33

```
31 Вызывает FEntity::Serialize(Ar)
32 Операция — Ar << CtKioId
```

<a id="sym-1276665"></a>

## UE::CADKernel::FTopologicalEntity::GetInfo

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEntity.h, строка 36 · prototype

```
FInfoEntity & UE::CADKernel::FTopologicalEntity::GetInfo(FInfoEntity &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1276666"></a>

## UE::CADKernel::FTopologicalEntity::IsApplyCriteria

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEntity.h, строка 39 · function

```
const bool UE::CADKernel::FTopologicalEntity::IsApplyCriteria() const
```

AST · строки 39–42

```
41 Возвращает ((States & EHaveStates::IsApplyCriteria) == EHaveStates::IsApplyCriteria)
```

<a id="sym-1276667"></a>

## UE::CADKernel::FTopologicalEntity::SetApplyCriteriaMarker

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEntity.h, строка 44 · function

```
void UE::CADKernel::FTopologicalEntity::SetApplyCriteriaMarker() const
```

AST · строки 44–47

```
46 Обновляет States операцией |= с EHaveStates::IsApplyCriteria
```

<a id="sym-1276668"></a>

## UE::CADKernel::FTopologicalEntity::ResetApplyCriteria

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEntity.h, строка 49 · function

```
void UE::CADKernel::FTopologicalEntity::ResetApplyCriteria()
```

AST · строки 49–52

```
51 Обновляет States операцией &= с ~EHaveStates::IsApplyCriteria
```

<a id="sym-1276669"></a>

## UE::CADKernel::FTopologicalEntity::IsNotMeshable

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEntity.h, строка 54 · function

```
bool UE::CADKernel::FTopologicalEntity::IsNotMeshable() const
```

AST · строки 54–58

```
56 Объявляет — constexpr EHaveStates MeshedOrDeletedOrDegenerated = EHaveStates::IsMeshed | EHaveStates::Degenerated | EHaveStates::IsDeleted;
57 Возвращает ((States & MeshedOrDeletedOrDegenerated) != EHaveStates::None)
```

<a id="sym-1276670"></a>

## UE::CADKernel::FTopologicalEntity::IsMeshable

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEntity.h, строка 60 · function

```
bool UE::CADKernel::FTopologicalEntity::IsMeshable() const
```

AST · строки 60–64

```
62 Объявляет — constexpr EHaveStates MeshedOrDeletedOrDegenerated = EHaveStates::IsMeshed | EHaveStates::Degenerated | EHaveStates::IsDeleted;
63 Возвращает ((States & MeshedOrDeletedOrDegenerated) == EHaveStates::None)
```

<a id="sym-1276671"></a>

## UE::CADKernel::FTopologicalEntity::IsPreMeshed

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEntity.h, строка 70 · function

```
bool UE::CADKernel::FTopologicalEntity::IsPreMeshed() const
```

AST · строки 70–74

```
72 Объявляет — constexpr EHaveStates MeshedOrPreMeshed = EHaveStates::IsMeshed | EHaveStates::IsPreMeshed;
73 Возвращает ((States & MeshedOrPreMeshed) != EHaveStates::None)
```

<a id="sym-1276672"></a>

## UE::CADKernel::FTopologicalEntity::IsMeshed

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEntity.h, строка 76 · function

```
bool UE::CADKernel::FTopologicalEntity::IsMeshed() const
```

AST · строки 76–79

```
78 Возвращает ((States & EHaveStates::IsMeshed) == EHaveStates::IsMeshed)
```

<a id="sym-1276673"></a>

## UE::CADKernel::FTopologicalEntity::SetPreMeshedMarker

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEntity.h, строка 81 · function

```
void UE::CADKernel::FTopologicalEntity::SetPreMeshedMarker()
```

AST · строки 81–84

```
83 Обновляет States операцией |= с EHaveStates::IsPreMeshed
```

<a id="sym-1276674"></a>

## UE::CADKernel::FTopologicalEntity::SetMeshedMarker

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEntity.h, строка 86 · function

```
void UE::CADKernel::FTopologicalEntity::SetMeshedMarker()
```

AST · строки 86–90

```
88 Объявляет — constexpr EHaveStates MeshedOrPreMeshed = EHaveStates::IsMeshed | EHaveStates::IsPreMeshed;
89 Обновляет States операцией |= с MeshedOrPreMeshed
```

<a id="sym-1276675"></a>

## UE::CADKernel::FTopologicalEntity::ResetPreMeshed

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalEntity.h, строка 92 · function

```
void UE::CADKernel::FTopologicalEntity::ResetPreMeshed()
```

AST · строки 92–95

```
94 Обновляет States операцией &= с ~EHaveStates::IsPreMeshed
```

<a id="sym-1276676"></a>

## UE::CADKernel::FTopologicalFace::FTopologicalFace

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFace.h, строка 91 · function

```
UE::CADKernel::FTopologicalFace::FTopologicalFace(const TSharedPtr<FSurface> & InCarrierSurface)
```

AST · строки 91–97

```
92 Инициализирует — : FTopologicalShapeEntity() , CarrierSurface(InCarrierSurface) , Mesh(TSharedPtr<FFaceMesh>())
96 Вызывает ResetElementStatus()
```

<a id="sym-1276677"></a>

## UE::CADKernel::FTopologicalFace::FTopologicalFace

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFace.h, строка 99 · prototype

```
UE::CADKernel::FTopologicalFace::FTopologicalFace()
```

Явное объявление · строки 99–99

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1276678"></a>

## UE::CADKernel::FTopologicalFace::ComputeBoundary

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFace.h, строка 104 · prototype

```
void UE::CADKernel::FTopologicalFace::ComputeBoundary() const
```

[Разбор связанной реализации](symbols-1276.md#sym-1275434)

Комментарий исходника

```
Compute the bounds of the topological surface according to the Loops
```

<a id="sym-1276679"></a>

## UE::CADKernel::FTopologicalFace::~FTopologicalFace

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFace.h, строка 108 · function

```
UE::CADKernel::FTopologicalFace::~FTopologicalFace()
```

Передаёт управление FTopologicalFace::Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 108–111

```
110 Вызывает FTopologicalFace::Empty()
```

<a id="sym-1276680"></a>

## UE::CADKernel::FTopologicalFace::Serialize

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFace.h, строка 113 · function

```
void UE::CADKernel::FTopologicalFace::Serialize(FCADKernelArchive & Ar)
```

AST · строки 113–118

```
115 Вызывает FTopologicalShapeEntity::Serialize(Ar)
116 Вызывает SerializeIdent(Ar, CarrierSurface)
117 Вызывает SerializeIdents(Ar, (TArray<TSharedPtr<FEntity>>&) Loops)
```

<a id="sym-1276681"></a>

## UE::CADKernel::FTopologicalFace::SpawnIdent

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFace.h, строка 120 · prototype

```
void UE::CADKernel::FTopologicalFace::SpawnIdent(FDatabase & Database)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275453)

<a id="sym-1276682"></a>

## UE::CADKernel::FTopologicalFace::ResetMarkersRecursively

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFace.h, строка 122 · function

```
void UE::CADKernel::FTopologicalFace::ResetMarkersRecursively() const
```

AST · строки 122–127

```
124 Вызывает ResetMarkers()
125 Вызывает ResetMarkersRecursivelyOnEntities(Loops)
126 Вызывает CarrierSurface->ResetMarkersRecursively()
```

<a id="sym-1276683"></a>

## UE::CADKernel::FTopologicalFace::GetInfo

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFace.h, строка 130 · prototype

```
FInfoEntity & UE::CADKernel::FTopologicalFace::GetInfo(FInfoEntity &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1276684"></a>

## UE::CADKernel::FTopologicalFace::GetEntityType

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFace.h, строка 133 · function

```
EEntity UE::CADKernel::FTopologicalFace::GetEntityType() const
```

AST · строки 133–136

```
135 Возвращает EEntity::TopologicalFace
```

<a id="sym-1276685"></a>

## UE::CADKernel::FTopologicalFace::GetIsoTolerances

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFace.h, строка 138 · function

```
const FSurfacicTolerance & UE::CADKernel::FTopologicalFace::GetIsoTolerances() const
```

Возвращает результат CarrierSurface->GetIsoTolerances без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 138–141

```
140 Возвращает CarrierSurface->GetIsoTolerances()
```

<a id="sym-1276686"></a>

## UE::CADKernel::FTopologicalFace::GetIsoTolerance

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFace.h, строка 143 · function

```
double UE::CADKernel::FTopologicalFace::GetIsoTolerance(EIso Iso) const
```

Возвращает результат CarrierSurface->GetIsoTolerance с аргументами Iso. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 143–146

```
145 Возвращает CarrierSurface->GetIsoTolerance(Iso)
```

<a id="sym-1276687"></a>

## UE::CADKernel::FTopologicalFace::GetBoundary

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFace.h, строка 148 · function

```
const FSurfacicBoundary & UE::CADKernel::FTopologicalFace::GetBoundary() const
```

Границы Ctags · строки 148–155

```
150 Если (!Boundary.IsValid())
152   Вызывает ComputeBoundary()
154 Возвращает Boundary
```

<a id="sym-1276688"></a>

## UE::CADKernel::FTopologicalFace::FaceCount

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFace.h, строка 157 · function

```
int32 UE::CADKernel::FTopologicalFace::FaceCount() const
```

AST · строки 157–160

```
159 Возвращает 1
```

<a id="sym-1276689"></a>

## UE::CADKernel::FTopologicalFace::GetFaces

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFace.h, строка 162 · function

```
void UE::CADKernel::FTopologicalFace::GetFaces(TArray<FTopologicalFace * > & OutFaces)
```

AST · строки 162–169

```
164 Если (!HasMarker1())
166   Вызывает OutFaces.Emplace(this)
167   Вызывает SetMarker1()
```

<a id="sym-1276690"></a>

## UE::CADKernel::FTopologicalFace::CompleteMetaData

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFace.h, строка 171 · function

```
void UE::CADKernel::FTopologicalFace::CompleteMetaData()
```

Передаёт управление CompleteMetaDataWithHostMetaData без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 171–174

```
173 Вызывает CompleteMetaDataWithHostMetaData()
```

<a id="sym-1276691"></a>

## UE::CADKernel::FTopologicalFace::PropagateBodyOrientation

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFace.h, строка 176 · function

```
void UE::CADKernel::FTopologicalFace::PropagateBodyOrientation()
```

AST · строки 176–178

```
177 Пустое тело функции.
```

<a id="sym-1276692"></a>

## UE::CADKernel::FTopologicalFace::RemoveLoop

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFace.h, строка 182 · prototype

```
void UE::CADKernel::FTopologicalFace::RemoveLoop(const TSharedPtr<FTopologicalLoop> & Loop)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275441)

<a id="sym-1276693"></a>

## UE::CADKernel::FTopologicalFace::AddLoop

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFace.h, строка 183 · function

```
void UE::CADKernel::FTopologicalFace::AddLoop(const TSharedPtr<FTopologicalLoop> & Loop)
```

AST · строки 183–190

```
185 Если (Loop.IsValid())
187   Вызывает Loop->SetSurface(this)
188   Вызывает Loops.Add(Loop)
```

<a id="sym-1276694"></a>

## UE::CADKernel::FTopologicalFace::AddLoops

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFace.h, строка 195 · prototype

```
void UE::CADKernel::FTopologicalFace::AddLoops(const TArray<TSharedPtr<FTopologicalLoop>> & Loops,int32 & DoubtfulLoopOrientationCount)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275440)

Комментарий исходника

```
Trimmed the face with an outer boundary (first boundary of the array) and inners boundaries
```

<a id="sym-1276695"></a>

## UE::CADKernel::FTopologicalFace::AddLoops

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFace.h, строка 200 · prototype

```
void UE::CADKernel::FTopologicalFace::AddLoops(const TArray<TSharedPtr<FCurve>> & Restrictions)
```

Комментарий исходника

```
Trimmed the face with curves i.e. Edges will be build from the cures to make boundaries.
```

<a id="sym-1276696"></a>

## UE::CADKernel::FTopologicalFace::ApplyNaturalLoops

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFace.h, строка 206 · prototype

```
void UE::CADKernel::FTopologicalFace::ApplyNaturalLoops()
```

[Разбор связанной реализации](symbols-1276.md#sym-1275437)

Комментарий исходника

```
Trimmed the face with its natural limit curves (Iso UMin,  ...). This function is called to trim untrimmed topological face.
This function should not be called if the topological face already has a loop.
```

<a id="sym-1276697"></a>

## UE::CADKernel::FTopologicalFace::ApplyNaturalLoops

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFace.h, строка 212 · prototype

```
void UE::CADKernel::FTopologicalFace::ApplyNaturalLoops(const FSurfacicBoundary & Boundaries)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275438)

Комментарий исходника

```
Trimmed the face with the boundary limit curves (Iso UMin,  ...). This function is called to trim untrimmed topological face.
This function should not be called if the topological face already has a loop.
```

<a id="sym-1276698"></a>

## UE::CADKernel::FTopologicalFace::LoopCount

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFace.h, строка 214 · function

```
int32 UE::CADKernel::FTopologicalFace::LoopCount() const
```

Возвращает результат Loops.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 214–217

```
216 Возвращает Loops.Num()
```

<a id="sym-1276699"></a>

## UE::CADKernel::FTopologicalFace::GetLoops

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFace.h, строка 219 · function

```
const TArray<TSharedPtr<FTopologicalLoop>> & UE::CADKernel::FTopologicalFace::GetLoops() const
```

Границы Ctags · строки 219–222

```
221 Возвращает Loops
```

<a id="sym-1276700"></a>

## UE::CADKernel::FTopologicalFace::GetExternalLoop

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFace.h, строка 224 · prototype

```
const TSharedPtr<FTopologicalLoop> UE::CADKernel::FTopologicalFace::GetExternalLoop() const
```

[Разбор связанной реализации](symbols-1276.md#sym-1275465)

<a id="sym-1276701"></a>

## UE::CADKernel::FTopologicalFace::Get2DLoopSampling

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFace.h, строка 230 · prototype

```
const void UE::CADKernel::FTopologicalFace::Get2DLoopSampling(TArray<TArray<FVector2d>> & OutLoopSamplings) const
```

[Разбор связанной реализации](symbols-1276.md#sym-1275452)

Комментарий исходника

```
Get a sampling of each loop of the face
@param OutLoopSamplings an array of 2d points
```

<a id="sym-1276702"></a>

## UE::CADKernel::FTopologicalFace::GetLinkedEdge

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFace.h, строка 237 · prototype

```
const FTopologicalEdge * UE::CADKernel::FTopologicalFace::GetLinkedEdge(const FTopologicalEdge & LinkedEdge) const
```

[Разбор связанной реализации](symbols-1276.md#sym-1275449)

Комментарий исходника

```
@return the twin edge of linked edge belonging this topological face
```

<a id="sym-1276703"></a>

## UE::CADKernel::FTopologicalFace::GetEdgeIndex

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFace.h, строка 245 · prototype

```
void UE::CADKernel::FTopologicalFace::GetEdgeIndex(const FTopologicalEdge & Edge,int32 & OutBoundaryIndex,int32 & OutEdgeIndex) const
```

[Разбор связанной реализации](symbols-1276.md#sym-1275451)

Комментарий исходника

```
Finds the boundary containing the twin edge of Edge
@param Edge
@param OutBoundaryIndex: the index of the boundary containing the twin edge
@param OutEdgeIndex: the index in the boundary of the twin edge
```

<a id="sym-1276704"></a>

## UE::CADKernel::FTopologicalFace::EdgeCount

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFace.h, строка 250 · function

```
void UE::CADKernel::FTopologicalFace::EdgeCount(int32 & EdgeCount) const
```

AST · строки 250–256

```
252 Перебор — for (const TSharedPtr<FTopologicalLoop>& Loop : Loops)
254   Обновляет EdgeCount операцией += с Loop->GetEdges().Num()
```

<a id="sym-1276705"></a>

## UE::CADKernel::FTopologicalFace::GetActiveEdges

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFace.h, строка 262 · function

```
void UE::CADKernel::FTopologicalFace::GetActiveEdges(TArray<TSharedPtr<FTopologicalEdge>> & OutEdges) const
```

AST · строки 262–268

```
264 Перебор — for (const TSharedPtr<FTopologicalLoop>& Loop : Loops)
266   Вызывает Loop->GetActiveEdges(OutEdges)
```

<a id="sym-1276706"></a>

## UE::CADKernel::FTopologicalFace::EdgeCount

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFace.h, строка 270 · function

```
int32 UE::CADKernel::FTopologicalFace::EdgeCount() const
```

AST · строки 270–278

```
272 Объявляет — int32 EdgeNum = 0;
273 Перебор — for (const TSharedPtr<FTopologicalLoop>& Loop : Loops)
275   Обновляет EdgeNum операцией += с Loop->EdgeCount()
277 Возвращает EdgeNum
```

<a id="sym-1276707"></a>

## UE::CADKernel::FTopologicalFace::GetCarrierSurface

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFace.h, строка 282 · function

```
TSharedRef<FSurface> UE::CADKernel::FTopologicalFace::GetCarrierSurface() const
```

Возвращает результат CarrierSurface.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 282–285

```
284 Возвращает CarrierSurface.ToSharedRef()
```

<a id="sym-1276708"></a>

## UE::CADKernel::FTopologicalFace::EvaluatePointGrid

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFace.h, строка 289 · function

```
void UE::CADKernel::FTopologicalFace::EvaluatePointGrid(const FCoordinateGrid & Coordinates,FSurfacicSampling & OutPoints,bool bComputeNormals=false) const
```

Передаёт управление CarrierSurface->EvaluatePointGrid с аргументами Coordinates, OutPoints, bComputeNormals. Сам вызов записан как отдельная инструкция.

AST · строки 289–292

```
291 Вызывает CarrierSurface->EvaluatePointGrid(Coordinates, OutPoints, bComputeNormals)
```

<a id="sym-1276709"></a>

## UE::CADKernel::FTopologicalFace::EvaluateGrid

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFace.h, строка 294 · prototype

```
void UE::CADKernel::FTopologicalFace::EvaluateGrid(FGrid & Grid) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1276710"></a>

## UE::CADKernel::FTopologicalFace::UpdateBBox

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFace.h, строка 300 · prototype

```
void UE::CADKernel::FTopologicalFace::UpdateBBox(int32 IsoCount,const double ApproximationFactor,FBBoxWithNormal & BBox)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275435)

Комментарий исходника

```
Update the bounding box with an approximation of the surface based of n iso curves 
@param ApproximationFactor: the factor apply to the geometric tolerance to defined the SAG error of the ISO
```

<a id="sym-1276711"></a>

## UE::CADKernel::FTopologicalFace::Remove

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFace.h, строка 307 · function

```
void UE::CADKernel::FTopologicalFace::Remove(TArray<FTopologicalEdge * > * NewBorderEdges=nullptr)
```

AST · строки 307–311

```
309 Вызывает Disjoin(NewBorderEdges)
310 Вызывает Delete()
```

<a id="sym-1276712"></a>

## UE::CADKernel::FTopologicalFace::Empty

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFace.h, строка 313 · function

```
void UE::CADKernel::FTopologicalFace::Empty()
```

AST · строки 313–340

```
315 Ветка препроцессора — #ifndef DONT_DELETE_FACE_FOR_DEBUG
316   Вызывает CarrierSurface.Reset()
317   Перебор — for (TSharedPtr<FTopologicalLoop>& Loop : Loops)
319     Перебор — for (FOrientedEdge& Edge : Loop->GetEdges())
321       Вызывает Edge.Entity->Delete()
324     Вызывает Loop->Empty()
326   Вызывает Loops.Empty()
329 Вызывает Mesh.Reset()
330 Вызывает MeshCuttingCoordinates.Empty()
331 Вызывает CrossingCoordinates.Empty()
332 Вызывает CrossingPointDeltaMins.Empty()
333 Вызывает CrossingPointDeltaMaxs.Empty()
335 Вызывает SurfaceCorners.Empty()
336 Вызывает StartSideIndices.Empty()
337 Вызывает SideProperties.Empty()
339 Вызывает FTopologicalShapeEntity::Empty()
```

<a id="sym-1276713"></a>

## UE::CADKernel::FTopologicalFace::IsANonManifoldFace

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFace.h, строка 343 · prototype

```
bool UE::CADKernel::FTopologicalFace::IsANonManifoldFace() const
```

[Разбор связанной реализации](symbols-1276.md#sym-1275445)

Комментарий исходника

```
Has at least one non manifold edge
```

<a id="sym-1276714"></a>

## UE::CADKernel::FTopologicalFace::IsABorderFace

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFace.h, строка 346 · prototype

```
bool UE::CADKernel::FTopologicalFace::IsABorderFace() const
```

[Разбор связанной реализации](symbols-1276.md#sym-1275447)

Комментарий исходника

```
Has at least one border edge
```

<a id="sym-1276715"></a>

## UE::CADKernel::FTopologicalFace::IsAFullyNonManifoldFace

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFace.h, строка 349 · prototype

```
bool UE::CADKernel::FTopologicalFace::IsAFullyNonManifoldFace() const
```

[Разбор связанной реализации](symbols-1276.md#sym-1275448)

Комментарий исходника

```
All its edges are non manifold
```

<a id="sym-1276716"></a>

## UE::CADKernel::FTopologicalFace::IsADuplicatedFace

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFace.h, строка 352 · prototype

```
bool UE::CADKernel::FTopologicalFace::IsADuplicatedFace() const
```

[Разбор связанной реализации](symbols-1276.md#sym-1275444)

Комментарий исходника

```
one adjacent face shares the same loops
```

<a id="sym-1276717"></a>

## UE::CADKernel::FTopologicalFace::HasSameBoundariesAs

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFace.h, строка 357 · prototype

```
bool UE::CADKernel::FTopologicalFace::HasSameBoundariesAs(const FTopologicalFace * OtherFace) const
```

[Разбор связанной реализации](symbols-1276.md#sym-1275443)

Комментарий исходника

```
Checks if the face and the other face have the same boundaries i.e. each non degenerated edge is linked to an edge of the other face
```

<a id="sym-1276718"></a>

## UE::CADKernel::FTopologicalFace::Disjoin

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFace.h, строка 363 · prototype

```
void UE::CADKernel::FTopologicalFace::Disjoin(TArray<FTopologicalEdge * > * NewBorderEdges=nullptr)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275442)

Комментарий исходника

```
Disconnects the face of its neighbors i.e. remove topological edge and vertex link with its neighbors
@param OutNewBorderEdges the neighbors edges
```

<a id="sym-1276719"></a>

## UE::CADKernel::FTopologicalFace::DeleteNonmanifoldLink

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFace.h, строка 369 · prototype

```
void UE::CADKernel::FTopologicalFace::DeleteNonmanifoldLink()
```

[Разбор связанной реализации](symbols-1276.md#sym-1275446)

Комментарий исходника

```
Delete only nonmanifold edge link
```

<a id="sym-1276720"></a>

## UE::CADKernel::FTopologicalFace::FillTopologyReport

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFace.h, строка 373 · prototype

```
void UE::CADKernel::FTopologicalFace::FillTopologyReport(FTopologyReport & Report) const
```

[Разбор связанной реализации](symbols-1276.md#sym-1275450)

<a id="sym-1276721"></a>

## UE::CADKernel::FTopologicalFace::GetOrCreateMesh

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFace.h, строка 378 · prototype

```
FFaceMesh & UE::CADKernel::FTopologicalFace::GetOrCreateMesh(FModelMesh & ModelMesh)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275454)

<a id="sym-1276722"></a>

## UE::CADKernel::FTopologicalFace::HasTesselation

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFace.h, строка 380 · function

```
const bool UE::CADKernel::FTopologicalFace::HasTesselation() const
```

Возвращает результат Mesh.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 380–383

```
382 Возвращает Mesh.IsValid()
```

<a id="sym-1276723"></a>

## UE::CADKernel::FTopologicalFace::GetMesh

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFace.h, строка 385 · function

```
FFaceMesh * UE::CADKernel::FTopologicalFace::GetMesh() const
```

AST · строки 385–392

```
387 Если (Mesh.IsValid())
389   Возвращает Mesh.Get()
391 Возвращает nullptr
```

<a id="sym-1276724"></a>

## UE::CADKernel::FTopologicalFace::InitDeltaUs

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFace.h, строка 394 · prototype

```
void UE::CADKernel::FTopologicalFace::InitDeltaUs()
```

[Разбор связанной реализации](symbols-1276.md#sym-1275455)

<a id="sym-1276725"></a>

## UE::CADKernel::FTopologicalFace::GetCuttingCoordinatesAlongIso

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFace.h, строка 396 · function

```
const TArray<double> & UE::CADKernel::FTopologicalFace::GetCuttingCoordinatesAlongIso(EIso Iso) const
```

Возвращает результат индексирования MeshCuttingCoordinates значением Iso. Проверка допустимости индекса внутри оператора [] зависит от типа MeshCuttingCoordinates.

Границы Ctags · строки 396–399

```
398 Возвращает MeshCuttingCoordinates[Iso]
```

<a id="sym-1276726"></a>

## UE::CADKernel::FTopologicalFace::GetCuttingCoordinatesAlongIso

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFace.h, строка 401 · function

```
TArray<double> & UE::CADKernel::FTopologicalFace::GetCuttingCoordinatesAlongIso(EIso Iso)
```

Возвращает результат индексирования MeshCuttingCoordinates значением Iso. Проверка допустимости индекса внутри оператора [] зависит от типа MeshCuttingCoordinates.

Границы Ctags · строки 401–404

```
403 Возвращает MeshCuttingCoordinates[Iso]
```

<a id="sym-1276727"></a>

## UE::CADKernel::FTopologicalFace::GetCuttingPointCoordinates

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFace.h, строка 406 · function

```
const FCoordinateGrid & UE::CADKernel::FTopologicalFace::GetCuttingPointCoordinates() const
```

Границы Ctags · строки 406–409

```
408 Возвращает MeshCuttingCoordinates
```

<a id="sym-1276728"></a>

## UE::CADKernel::FTopologicalFace::GetCuttingPointCoordinates

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFace.h, строка 411 · function

```
FCoordinateGrid & UE::CADKernel::FTopologicalFace::GetCuttingPointCoordinates()
```

Границы Ctags · строки 411–414

```
413 Возвращает MeshCuttingCoordinates
```

<a id="sym-1276729"></a>

## UE::CADKernel::FTopologicalFace::GetCrossingPointCoordinates

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFace.h, строка 416 · function

```
const FCoordinateGrid & UE::CADKernel::FTopologicalFace::GetCrossingPointCoordinates() const
```

Границы Ctags · строки 416–419

```
418 Возвращает CrossingCoordinates
```

<a id="sym-1276730"></a>

## UE::CADKernel::FTopologicalFace::GetCrossingPointCoordinates

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFace.h, строка 421 · function

```
const TArray<double> & UE::CADKernel::FTopologicalFace::GetCrossingPointCoordinates(EIso Iso) const
```

Возвращает результат индексирования CrossingCoordinates значением Iso. Проверка допустимости индекса внутри оператора [] зависит от типа CrossingCoordinates.

Границы Ctags · строки 421–424

```
423 Возвращает CrossingCoordinates[Iso]
```

<a id="sym-1276731"></a>

## UE::CADKernel::FTopologicalFace::GetCrossingPointCoordinates

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFace.h, строка 426 · function

```
TArray<double> & UE::CADKernel::FTopologicalFace::GetCrossingPointCoordinates(EIso Iso)
```

Возвращает результат индексирования CrossingCoordinates значением Iso. Проверка допустимости индекса внутри оператора [] зависит от типа CrossingCoordinates.

Границы Ctags · строки 426–429

```
428 Возвращает CrossingCoordinates[Iso]
```

<a id="sym-1276732"></a>

## UE::CADKernel::FTopologicalFace::ComputeCriteriaGridSampling

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFace.h, строка 436 · prototype

```
bool UE::CADKernel::FTopologicalFace::ComputeCriteriaGridSampling()
```

[Разбор связанной реализации](symbols-1276.md#sym-1275456)

Комментарий исходника

```
Generate a pre-sampling of the surface saved in CrossingCoordinate.
This sampling is light enough to allow a fast computation of the grid, precise enough to compute accurately meshing criteria
@return false if the face is considered as degenerate and so removed
```

<a id="sym-1276733"></a>

## UE::CADKernel::FTopologicalFace::ApplyCriteria

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFace.h, строка 441 · prototype

```
void UE::CADKernel::FTopologicalFace::ApplyCriteria(const TArray<TSharedPtr<FCriterion>> & Criteria,const FCriteriaGrid & Grid)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275457)

Комментарий исходника

```
Compute CrossingPointDeltaMins and CrossingPointDeltaMaxs respecting the meshing criteria
```

<a id="sym-1276734"></a>

## UE::CADKernel::FTopologicalFace::GetCrossingPointDeltaMins

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFace.h, строка 443 · function

```
const TArray<double> & UE::CADKernel::FTopologicalFace::GetCrossingPointDeltaMins(EIso Iso) const
```

Возвращает результат индексирования CrossingPointDeltaMins значением Iso. Проверка допустимости индекса внутри оператора [] зависит от типа CrossingPointDeltaMins.

Границы Ctags · строки 443–446

```
445 Возвращает CrossingPointDeltaMins[Iso]
```

<a id="sym-1276735"></a>

## UE::CADKernel::FTopologicalFace::GetCrossingPointDeltaMaxs

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFace.h, строка 448 · function

```
const TArray<double> & UE::CADKernel::FTopologicalFace::GetCrossingPointDeltaMaxs(EIso Iso) const
```

Возвращает результат индексирования CrossingPointDeltaMaxs значением Iso. Проверка допустимости индекса внутри оператора [] зависит от типа CrossingPointDeltaMaxs.

Границы Ctags · строки 448–451

```
450 Возвращает CrossingPointDeltaMaxs[Iso]
```

<a id="sym-1276736"></a>

## UE::CADKernel::FTopologicalFace::GetQuadType

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFace.h, строка 455 · function

```
const EQuadType UE::CADKernel::FTopologicalFace::GetQuadType() const
```

AST · строки 455–458

```
457 Возвращает QuadType
```

<a id="sym-1276737"></a>

## UE::CADKernel::FTopologicalFace::HasThinZone

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFace.h, строка 460 · function

```
const bool UE::CADKernel::FTopologicalFace::HasThinZone() const
```

AST · строки 460–463

```
462 Возвращает ((States & EHaveStates::ThinZone) == EHaveStates::ThinZone)
```

<a id="sym-1276738"></a>

## UE::CADKernel::FTopologicalFace::SetHasThinZoneMarker

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFace.h, строка 465 · function

```
void UE::CADKernel::FTopologicalFace::SetHasThinZoneMarker()
```

AST · строки 465–468

```
467 Обновляет States операцией |= с EHaveStates::ThinZone
```

<a id="sym-1276739"></a>

## UE::CADKernel::FTopologicalFace::ResetHasThinSurface

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFace.h, строка 470 · function

```
void UE::CADKernel::FTopologicalFace::ResetHasThinSurface()
```

AST · строки 470–473

```
472 Обновляет States операцией &= с ~EHaveStates::ThinZone
```

<a id="sym-1276740"></a>

## UE::CADKernel::FTopologicalFace::IsBackOriented

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFace.h, строка 475 · function

```
bool UE::CADKernel::FTopologicalFace::IsBackOriented() const
```

AST · строки 475–478

```
477 Возвращает ((States & EHaveStates::IsBackOriented) == EHaveStates::IsBackOriented)
```

<a id="sym-1276741"></a>

## UE::CADKernel::FTopologicalFace::SwapOrientation

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFace.h, строка 480 · function

```
void UE::CADKernel::FTopologicalFace::SwapOrientation() const
```

AST · строки 480–490

```
482 Если (IsBackOriented())
484   Вызывает ResetBackOriented()
486 Иначе
488   Вызывает SetBackOriented()
```

<a id="sym-1276742"></a>

## UE::CADKernel::FTopologicalFace::SetBackOriented

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFace.h, строка 492 · function

```
void UE::CADKernel::FTopologicalFace::SetBackOriented() const
```

AST · строки 492–495

```
494 Обновляет States операцией |= с EHaveStates::IsBackOriented
```

<a id="sym-1276743"></a>

## UE::CADKernel::FTopologicalFace::ResetBackOriented

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFace.h, строка 497 · function

```
void UE::CADKernel::FTopologicalFace::ResetBackOriented() const
```

AST · строки 497–500

```
499 Обновляет States операцией &= с ~EHaveStates::IsBackOriented
```

<a id="sym-1276744"></a>

## UE::CADKernel::FTopologicalFace::Remove

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFace.h, строка 502 · function

```
void UE::CADKernel::FTopologicalFace::Remove(const FTopologicalShapeEntity *)
```

AST · строки 502–504

```
503 Пустое тело функции.
```

<a id="sym-1276745"></a>

## UE::CADKernel::FTopologicalFace::MoveThinZones

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFace.h, строка 513 · function

```
void UE::CADKernel::FTopologicalFace::MoveThinZones(TArray<FThinZone2D> & InThinZones)
```

AST · строки 513–516

```
515 Записывает в ThinZones значение MoveTemp(InThinZones)
```

<a id="sym-1276746"></a>

## UE::CADKernel::FTopologicalFace::GetThinZones

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFace.h, строка 518 · function

```
const TArray<FThinZone2D> & UE::CADKernel::FTopologicalFace::GetThinZones() const
```

Границы Ctags · строки 518–521

```
520 Возвращает ThinZones
```

<a id="sym-1276747"></a>

## UE::CADKernel::FTopologicalFace::GetThinZones

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFace.h, строка 523 · function

```
TArray<FThinZone2D> & UE::CADKernel::FTopologicalFace::GetThinZones()
```

Границы Ctags · строки 523–526

```
525 Возвращает ThinZones
```

<a id="sym-1276748"></a>

## UE::CADKernel::FTopologicalFace::ComputeQuadCriteria

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFace.h, строка 543 · prototype

```
void UE::CADKernel::FTopologicalFace::ComputeQuadCriteria()
```

[Разбор связанной реализации](symbols-1276.md#sym-1275461)

<a id="sym-1276749"></a>

## UE::CADKernel::FTopologicalFace::GetQuadCriteria

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFace.h, строка 544 · prototype

```
double UE::CADKernel::FTopologicalFace::GetQuadCriteria()
```

[Разбор связанной реализации](symbols-1276.md#sym-1275460)

<a id="sym-1276750"></a>

## UE::CADKernel::FTopologicalFace::GetCurvatures

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFace.h, строка 546 · function

```
const FSurfaceCurvature & UE::CADKernel::FTopologicalFace::GetCurvatures() const
```

Границы Ctags · строки 546–549

```
548 Возвращает Curvatures
```

<a id="sym-1276751"></a>

## UE::CADKernel::FTopologicalFace::GetCurvatures

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFace.h, строка 551 · function

```
FSurfaceCurvature & UE::CADKernel::FTopologicalFace::GetCurvatures()
```

Границы Ctags · строки 551–554

```
553 Возвращает Curvatures
```

<a id="sym-1276752"></a>

## UE::CADKernel::FTopologicalFace::GetCurvature

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFace.h, строка 556 · function

```
const FIsoCurvature & UE::CADKernel::FTopologicalFace::GetCurvature(EIso Iso) const
```

Возвращает результат индексирования Curvatures значением Iso. Проверка допустимости индекса внутри оператора [] зависит от типа Curvatures.

Границы Ctags · строки 556–559

```
558 Возвращает Curvatures[Iso]
```

<a id="sym-1276753"></a>

## UE::CADKernel::FTopologicalFace::ComputeSurfaceSideProperties

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFace.h, строка 561 · prototype

```
void UE::CADKernel::FTopologicalFace::ComputeSurfaceSideProperties()
```

[Разбор связанной реализации](symbols-1276.md#sym-1275462)

<a id="sym-1276754"></a>

## UE::CADKernel::FTopologicalFace::DefineSurfaceType

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFace.h, строка 566 · prototype

```
void UE::CADKernel::FTopologicalFace::DefineSurfaceType()
```

[Разбор связанной реализации](symbols-1276.md#sym-1275464)

Комментарий исходника

```
Defines if the surface is either EQuadType::QUAD, either EQuadType::TRIANGULAR or EQuadType::OTHER
```

<a id="sym-1276755"></a>

## UE::CADKernel::FTopologicalFace::GetSideProperties

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFace.h, строка 568 · function

```
const TArray<FEdge2DProperties> & UE::CADKernel::FTopologicalFace::GetSideProperties() const
```

Границы Ctags · строки 568–571

```
570 Возвращает SideProperties
```

<a id="sym-1276756"></a>

## UE::CADKernel::FTopologicalFace::GetSideProperty

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFace.h, строка 573 · function

```
FEdge2DProperties & UE::CADKernel::FTopologicalFace::GetSideProperty(int32 Index)
```

Возвращает результат индексирования SideProperties значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа SideProperties.

Границы Ctags · строки 573–576

```
575 Возвращает SideProperties[Index]
```

<a id="sym-1276757"></a>

## UE::CADKernel::FTopologicalFace::GetSideProperty

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFace.h, строка 578 · function

```
const FEdge2DProperties & UE::CADKernel::FTopologicalFace::GetSideProperty(int32 Index) const
```

Возвращает результат индексирования SideProperties значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа SideProperties.

Границы Ctags · строки 578–581

```
580 Возвращает SideProperties[Index]
```

<a id="sym-1276758"></a>

## UE::CADKernel::FTopologicalFace::MeshedSideNum

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFace.h, строка 583 · function

```
int32 & UE::CADKernel::FTopologicalFace::MeshedSideNum()
```

Границы Ctags · строки 583–586

```
585 Возвращает NumOfMeshedSide
```

<a id="sym-1276759"></a>

## UE::CADKernel::FTopologicalFace::MeshedSideNum

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFace.h, строка 588 · function

```
const int32 & UE::CADKernel::FTopologicalFace::MeshedSideNum() const
```

Границы Ctags · строки 588–591

```
590 Возвращает NumOfMeshedSide
```

<a id="sym-1276760"></a>

## UE::CADKernel::FTopologicalFace::AddMeshedLength

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFace.h, строка 593 · function

```
void UE::CADKernel::FTopologicalFace::AddMeshedLength(double Length)
```

AST · строки 593–596

```
595 Обновляет LengthOfMeshedSide операцией += с Length
```

<a id="sym-1276761"></a>

## UE::CADKernel::FTopologicalFace::MeshedSideRatio

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFace.h, строка 598 · function

```
double UE::CADKernel::FTopologicalFace::MeshedSideRatio() const
```

AST · строки 598–601

```
600 Возвращает LengthOfMeshedSide / LoopLength
```

<a id="sym-1276762"></a>

## UE::CADKernel::FTopologicalFace::GetStartEdgeIndexOfSide

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFace.h, строка 603 · function

```
int32 UE::CADKernel::FTopologicalFace::GetStartEdgeIndexOfSide(int32 Index) const
```

Возвращает результат индексирования StartSideIndices значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа StartSideIndices.

AST · строки 603–606

```
605 Возвращает StartSideIndices[Index]
```

<a id="sym-1276763"></a>

## UE::CADKernel::FTopologicalFace::GetStartSideIndices

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFace.h, строка 608 · function

```
const TArray<int32> & UE::CADKernel::FTopologicalFace::GetStartSideIndices() const
```

Границы Ctags · строки 608–611

```
610 Возвращает StartSideIndices
```

<a id="sym-1276764"></a>

## UE::CADKernel::FTopologicalFace::GetSideIndex

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFace.h, строка 613 · function

```
int32 UE::CADKernel::FTopologicalFace::GetSideIndex(FTopologicalEdge & Edge) const
```

AST · строки 613–621

```
615 Объявляет — int32 EdgeIndex = Loops[0]->GetEdgeIndex(Edge);
616 Если (EdgeIndex < 0)
618   Возвращает -1
620 Возвращает GetSideIndex(EdgeIndex)
```

<a id="sym-1276765"></a>

## UE::CADKernel::FTopologicalFace::GetSideIndex

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFace.h, строка 623 · function

```
int32 UE::CADKernel::FTopologicalFace::GetSideIndex(int32 EdgeIndex) const
```

AST · строки 623–645

```
625 Если (StartSideIndices.Num() == 0)
627   Возвращает -1
630 Если (StartSideIndices[0] > EdgeIndex)
632   Возвращает (int32)StartSideIndices.Num() - 1
634 Иначе
636   Цикл — for (int32 SideIndex = 0; SideIndex < StartSideIndices.Num() - 1; ++SideIndex)
638     Если (StartSideIndices[SideIndex] <= EdgeIndex && EdgeIndex < StartSideIndices[SideIndex + 1])
640       Возвращает SideIndex
643   Возвращает (int32)StartSideIndices.Num() - 1
```

<a id="sym-1276766"></a>

## UE::CADKernel::FTopologicalFace::SetEstimatedMinimalElementLength

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFace.h, строка 647 · function

```
void UE::CADKernel::FTopologicalFace::SetEstimatedMinimalElementLength(double Value)
```

AST · строки 647–653

```
649 Если (Value < EstimatedMinimalElementLength)
651   Записывает в EstimatedMinimalElementLength значение Value
```

<a id="sym-1276767"></a>

## UE::CADKernel::FTopologicalFace::GetEstimatedMinimalElementLength

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFace.h, строка 658 · function

```
double UE::CADKernel::FTopologicalFace::GetEstimatedMinimalElementLength() const
```

AST · строки 658–661

```
660 Возвращает EstimatedMinimalElementLength
```

<a id="sym-1276768"></a>

## UE::CADKernel::FFaceSubset::SetMainShell

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFace.h, строка 676 · prototype

```
void UE::CADKernel::FFaceSubset::SetMainShell(TMap<FTopologicalShapeEntity *,int32> & ShellToFaceCount)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275466)

<a id="sym-1276769"></a>

## UE::CADKernel::FFaceSubset::SetMainBody

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFace.h, строка 677 · prototype

```
void UE::CADKernel::FFaceSubset::SetMainBody(TMap<FTopologicalShapeEntity *,int32> & BodyToFaceCount)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275467)

<a id="sym-1276770"></a>

## UE::CADKernel::FFaceSubset::SetMainName

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFace.h, строка 678 · prototype

```
void UE::CADKernel::FFaceSubset::SetMainName(TMap<FString,int32> & NameToFaceCount)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275468)

<a id="sym-1276771"></a>

## UE::CADKernel::FFaceSubset::SetMainColor

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFace.h, строка 679 · prototype

```
void UE::CADKernel::FFaceSubset::SetMainColor(TMap<uint32,int32> & ColorToFaceCount)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275469)

<a id="sym-1276772"></a>

## UE::CADKernel::FFaceSubset::SetMainMaterial

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFace.h, строка 680 · prototype

```
void UE::CADKernel::FFaceSubset::SetMainMaterial(TMap<uint32,int32> & MaterialToFaceCount)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275470)

<a id="sym-1276773"></a>

## UE::CADKernel::FBBoxWithNormal::FBBoxWithNormal

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFace.h, строка 696 · function

```
UE::CADKernel::FBBoxWithNormal::FBBoxWithNormal()
```

AST · строки 696–700

```
697 Инициализирует — : Max(-HUGE_VALUE, -HUGE_VALUE, -HUGE_VALUE) , Min(HUGE_VALUE, HUGE_VALUE, HUGE_VALUE)
699 Пустое тело функции.
```

<a id="sym-1276774"></a>

## UE::CADKernel::FBBoxWithNormal::Length

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFace.h, строка 705 · function

```
double UE::CADKernel::FBBoxWithNormal::Length()
```

AST · строки 705–711

```
707 Объявляет — double XLength = Max.X - Min.X;
708 Объявляет — double YLength = Max.Y - Min.Y;
709 Объявляет — double ZLength = Max.Z - Min.Z;
710 Возвращает XLength + YLength + ZLength
```

<a id="sym-1276775"></a>

## UE::CADKernel::FBBoxWithNormal::CheckOrientation

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFace.h, строка 716 · function

```
bool UE::CADKernel::FBBoxWithNormal::CheckOrientation(bool bHasWrongOrientation)
```

AST · строки 716–748

```
718 Объявляет — int32 GoodOrientation = 0;
719 Объявляет — int32 WrongOrientation = 0;
721 Объявляет — const FVector BBoxNormals[] = { FVector(1., 0., 0.) , FVector(0., 1., 0.) , FVector(0., 0., 1.) };
723 Цикл — for (int32 Index = 0; Index < 3; ++Index)
725   Объявляет — double DotProduct = MaxPointNormals[Index] | BBoxNormals[Index];
726   Если (DotProduct > DOUBLE_KINDA_SMALL_NUMBER)
728     Операция — GoodOrientation++
730   Иначе
730     Если (DotProduct < DOUBLE_KINDA_SMALL_NUMBER)
732       Операция — WrongOrientation++
735   Записывает в DotProduct значение MinPointNormals[Index] | BBoxNormals[Index]
736   Если (DotProduct < DOUBLE_KINDA_SMALL_NUMBER)
738     Операция — GoodOrientation++
740   Иначе
740     Если (DotProduct > DOUBLE_KINDA_SMALL_NUMBER)
742       Операция — WrongOrientation++
746 Записывает в bHasWrongOrientation значение (GoodOrientation < WrongOrientation)
747 Возвращает ((GoodOrientation >= 3) || (WrongOrientation >= 3)) && (GoodOrientation != WrongOrientation)
```

<a id="sym-1276776"></a>

## UE::CADKernel::FBBoxWithNormal::Update

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFace.h, строка 750 · function

```
void UE::CADKernel::FBBoxWithNormal::Update(const FPolylineBBox & PolylineBBox,const EIso IsoType,double IsoCoordinate)
```

AST · строки 750–770

```
752 Цикл — for (int32 Index = 0; Index < 3; ++Index)
754   Если (PolylineBBox.Max[Index] > Max[Index])
756     Записывает в Max[Index] значение PolylineBBox.Max[Index]
757     Записывает в MaxPoints[Index] значение PolylineBBox.MaxPoints[Index]
758     Записывает в MaxCoordinates[Index] значение (IsoType == IsoU) ? FVector2d(IsoCoordinate, PolylineBBox.CoordinateOfMaxPoint[Index]) : FVector2d(PolylineBBox.CoordinateOfMaxPoint[Index], IsoCoordinate)
759     Записывает в MaxNormalNeedUpdate[Index] значение true
762   Если (PolylineBBox.Min[Index] < Min[Index])
764     Записывает в Min[Index] значение PolylineBBox.Min[Index]
765     Записывает в MinPoints[Index] значение PolylineBBox.MinPoints[Index]
766     Записывает в MinCoordinates[Index] значение (IsoType == IsoU) ? FVector2d(IsoCoordinate, PolylineBBox.CoordinateOfMinPoint[Index]) : FVector2d(PolylineBBox.CoordinateOfMinPoint[Index], IsoCoordinate)
767     Записывает в MinNormalNeedUpdate[Index] значение true
```

<a id="sym-1276777"></a>

## UE::CADKernel::FBBoxWithNormal::Update

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFace.h, строка 772 · function

```
void UE::CADKernel::FBBoxWithNormal::Update(const FVector & Point,const FVector2d InPoint2D)
```

AST · строки 772–792

```
774 Цикл — for (int32 Index = 0; Index < 3; ++Index)
776   Если (Point[Index] > Max[Index])
778     Записывает в Max[Index] значение Point[Index]
779     Записывает в MaxPoints[Index] значение Point
780     Записывает в MaxCoordinates[Index] значение InPoint2D
781     Записывает в MaxNormalNeedUpdate[Index] значение true
784   Если (Point[Index] < Min[Index])
786     Записывает в Min[Index] значение Point[Index]
787     Записывает в MinPoints[Index] значение Point
788     Записывает в MinCoordinates[Index] значение InPoint2D
789     Записывает в MinNormalNeedUpdate[Index] значение true
```

<a id="sym-1276778"></a>

## UE::CADKernel::FBBoxWithNormal::UpdateNormal

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFace.h, строка 794 · function

```
void UE::CADKernel::FBBoxWithNormal::UpdateNormal(const FTopologicalFace & Face)
```

AST · строки 794–821

```
796 Объявляет — const FSurface& Surface = *Face.GetCarrierSurface();
797 Объявляет — bool bSwapOrientation = Face.IsBackOriented();
799 Цикл — for (int32 Index = 0; Index < 3; ++Index)
801   Если (MaxNormalNeedUpdate[Index])
803     Записывает в MaxPointNormals[Index] значение Surface.EvaluateNormal(MaxCoordinates[Index])
804     Если (bSwapOrientation)
806       Обновляет MaxPointNormals[Index] операцией *= с -1.
808     Записывает в MaxNormalNeedUpdate[Index] значение false
811   Если (MinNormalNeedUpdate[Index])
813     Записывает в MinPointNormals[Index] значение Surface.EvaluateNormal(MinCoordinates[Index])
814     Если (bSwapOrientation)
816       Обновляет MinPointNormals[Index] операцией *= с -1.
818     Записывает в MinNormalNeedUpdate[Index] значение false
```

<a id="sym-1276779"></a>

## UE::CADKernel::TopologicalFaceUtilities::IsPlanar

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFaceUtilities.h, строка 15 · prototype

```
bool UE::CADKernel::TopologicalFaceUtilities::IsPlanar(const UE::CADKernel::FTopologicalFace & Face)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275471)

<a id="sym-1276780"></a>

## UE::CADKernel::TopologicalFaceUtilities::Get2DPolyline

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFaceUtilities.h, строка 16 · prototype

```
TArray<FVector2d> UE::CADKernel::TopologicalFaceUtilities::Get2DPolyline(const UE::CADKernel::FTopologicalEdge & Edge)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275472)

<a id="sym-1276781"></a>

## UE::CADKernel::TopologicalFaceUtilities::Get2DPolyline

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFaceUtilities.h, строка 17 · prototype

```
TArray<FVector2d> UE::CADKernel::TopologicalFaceUtilities::Get2DPolyline(const UE::CADKernel::FOrientedEdge & Edge)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275474)

<a id="sym-1276782"></a>

## UE::CADKernel::TopologicalFaceUtilities::Get2DPolyline

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFaceUtilities.h, строка 18 · prototype

```
TArray<FVector2d> UE::CADKernel::TopologicalFaceUtilities::Get2DPolyline(const UE::CADKernel::FTopologicalLoop & Loop)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275475)

<a id="sym-1276783"></a>

## UE::CADKernel::TopologicalFaceUtilities::Get3DPolyline

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFaceUtilities.h, строка 19 · prototype

```
TArray<FVector> UE::CADKernel::TopologicalFaceUtilities::Get3DPolyline(const UE::CADKernel::FTopologicalEdge & Edge)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275476)

<a id="sym-1276784"></a>

## UE::CADKernel::TopologicalFaceUtilities::Get3DPolyline

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFaceUtilities.h, строка 20 · prototype

```
TArray<FVector> UE::CADKernel::TopologicalFaceUtilities::Get3DPolyline(const UE::CADKernel::FOrientedEdge & Edge)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275478)

<a id="sym-1276785"></a>

## UE::CADKernel::TopologicalFaceUtilities::Get3DPolyline

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalFaceUtilities.h, строка 21 · prototype

```
TArray<FVector> UE::CADKernel::TopologicalFaceUtilities::Get3DPolyline(const UE::CADKernel::FTopologicalLoop & Loop)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275479)

<a id="sym-1276786"></a>

## UE::CADKernel::TTopologicalLink::TTopologicalLink

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalLink.h, строка 26 · function

```
UE::CADKernel::TTopologicalLink::TTopologicalLink()
```

AST · строки 26–29

```
27 Инициализирует — : ActiveEntity(nullptr)
28 Пустое тело функции.
```

<a id="sym-1276787"></a>

## UE::CADKernel::TTopologicalLink::TTopologicalLink

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalLink.h, строка 31 · function

```
UE::CADKernel::TTopologicalLink::TTopologicalLink(EntityType & Entity)
```

AST · строки 31–35

```
32 Инициализирует — : ActiveEntity(&Entity)
34 Вызывает TwinEntities.Add(&Entity)
```

<a id="sym-1276788"></a>

## UE::CADKernel::TTopologicalLink::~TTopologicalLink

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalLink.h, строка 39 · function

```
UE::CADKernel::TTopologicalLink::~TTopologicalLink()
```

Передаёт управление TTopologicalLink::Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 39–42

```
41 Вызывает TTopologicalLink::Empty()
```

<a id="sym-1276789"></a>

## UE::CADKernel::TTopologicalLink::Serialize

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalLink.h, строка 44 · function

```
void UE::CADKernel::TTopologicalLink::Serialize(FCADKernelArchive & Ar)
```

AST · строки 44–56

```
46 Ветка препроцессора — #ifdef CADKERNEL_DEV
47   Если (Ar.IsSaving())
49     Вызывает ensureCADKernel(ActiveEntity != nullptr)
50     Вызывает ensureCADKernel(!ActiveEntity->IsDeleted())
53 Вызывает FEntity::Serialize(Ar)
54 Вызывает SerializeIdent(Ar, &ActiveEntity, false)
55 Вызывает SerializeIdents(Ar, TwinEntities, false)
```

<a id="sym-1276790"></a>

## UE::CADKernel::TTopologicalLink::Empty

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalLink.h, строка 58 · function

```
void UE::CADKernel::TTopologicalLink::Empty()
```

AST · строки 58–62

```
60 Вызывает TwinEntities.Empty()
61 Записывает в ActiveEntity значение nullptr
```

<a id="sym-1276791"></a>

## UE::CADKernel::TTopologicalLink::GetActiveEntity

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalLink.h, строка 64 · function

```
const EntityType * UE::CADKernel::TTopologicalLink::GetActiveEntity() const
```

AST · строки 64–68

```
66 Вызывает ensureCADKernel(ActiveEntity)
67 Возвращает ActiveEntity
```

<a id="sym-1276792"></a>

## UE::CADKernel::TTopologicalLink::GetActiveEntity

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalLink.h, строка 70 · function

```
EntityType * UE::CADKernel::TTopologicalLink::GetActiveEntity()
```

AST · строки 70–74

```
72 Вызывает ensureCADKernel(ActiveEntity)
73 Возвращает ActiveEntity
```

<a id="sym-1276793"></a>

## UE::CADKernel::TTopologicalLink::GetTwinEntityNum

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalLink.h, строка 76 · function

```
int32 UE::CADKernel::TTopologicalLink::GetTwinEntityNum() const
```

Возвращает результат TwinEntities.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–79

```
78 Возвращает TwinEntities.Num()
```

<a id="sym-1276794"></a>

## UE::CADKernel::TTopologicalLink::GetTwinEntities

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalLink.h, строка 81 · function

```
const TArray<EntityType * > & UE::CADKernel::TTopologicalLink::GetTwinEntities() const
```

Границы Ctags · строки 81–84

```
83 Возвращает TwinEntities
```

<a id="sym-1276795"></a>

## UE::CADKernel::TTopologicalLink::ActivateEntity

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalLink.h, строка 86 · function

```
void UE::CADKernel::TTopologicalLink::ActivateEntity(const EntityType & NewActiveEntity)
```

AST · строки 86–102

```
88 Объявляет — TFunction<bool()> CheckEntityIsATwin = [&]() { for (EntityType* Entity : TwinEntities) { if (Entity == &NewActiveEntity) { return true; } } UE_LOGF(LogCADKernelBase, Warning, "FTopologicalLink::ActivateEntity, the topological entity is not found in the twins entities"); return false; };
100 Вызывает ensureCADKernel(CheckEntityIsATwin())
101 Записывает в ActiveEntity значение &NewActiveEntity
```

<a id="sym-1276796"></a>

## UE::CADKernel::TTopologicalLink::ActivateEntity::__anon92514d680102

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalLink.h, строка 88 · function

```
UE::CADKernel::TTopologicalLink::ActivateEntity::__anon92514d680102()
```

Лямбда AST · строки 88–98

```
88 Захват лямбды — [&]
89 Перебор — for (EntityType* Entity : TwinEntities)
91   Если (Entity == &NewActiveEntity)
93     Возвращает true
96 Вызывает UE_LOGF(LogCADKernelBase, Warning, "FTopologicalLink::ActivateEntity, the topological entity is not found in the twins entities")
97 Возвращает false
```

<a id="sym-1276797"></a>

## UE::CADKernel::TTopologicalLink::RemoveEntity

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalLink.h, строка 104 · function

```
void UE::CADKernel::TTopologicalLink::RemoveEntity(TSharedPtr<EntityType> & Entity)
```

AST · строки 104–108

```
106 Объявляет — EntityType* EntityPtr = *Entity;
107 Вызывает RemoveEntity(*EntityPtr)
```

<a id="sym-1276798"></a>

## UE::CADKernel::TTopologicalLink::RemoveEntity

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalLink.h, строка 110 · function

```
void UE::CADKernel::TTopologicalLink::RemoveEntity(EntityType & Entity)
```

AST · строки 110–123

```
112 Вызывает TwinEntities.Remove(&Entity)
113 Если (&Entity == ActiveEntity && TwinEntities.Num() > 0)
115   Записывает в ActiveEntity значение TwinEntities.HeapTop()
118 Если (TwinEntities.Num() == 0)
120   Записывает в ActiveEntity значение nullptr
121   Вызывает Delete()
```

<a id="sym-1276799"></a>

## UE::CADKernel::TTopologicalLink::GetInfo

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalLink.h, строка 135 · prototype

```
FInfoEntity & UE::CADKernel::TTopologicalLink::GetInfo(FInfoEntity & Info) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1276800"></a>

## UE::CADKernel::TTopologicalLink::GetEntityType

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalLink.h, строка 138 · function

```
EEntity UE::CADKernel::TTopologicalLink::GetEntityType() const
```

AST · строки 138–141

```
140 Возвращает EEntity::EdgeLink
```

<a id="sym-1276801"></a>

## UE::CADKernel::TTopologicalLink::AddEntity

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalLink.h, строка 143 · function

```
void UE::CADKernel::TTopologicalLink::AddEntity(EntityType * Entity)
```

Передаёт управление TwinEntities.Add с аргументами Entity. Сам вызов записан как отдельная инструкция.

AST · строки 143–146

```
145 Вызывает TwinEntities.Add(Entity)
```

<a id="sym-1276802"></a>

## UE::CADKernel::TTopologicalLink::AddEntity

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalLink.h, строка 148 · function

```
void UE::CADKernel::TTopologicalLink::AddEntity(EntityType & Entity)
```

Передаёт управление TwinEntities.Add с аргументами &Entity. Сам вызов записан как отдельная инструкция.

AST · строки 148–151

```
150 Вызывает TwinEntities.Add(&Entity)
```

<a id="sym-1276803"></a>

## UE::CADKernel::TTopologicalLink::AddEntity

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalLink.h, строка 154 · function

```
void UE::CADKernel::TTopologicalLink::AddEntity(const LinkableType * Entity)
```

AST · строки 154–157

```
156 Вызывает TwinEntities.Add((EntityType*)Entity)
```

<a id="sym-1276804"></a>

## UE::CADKernel::TTopologicalLink::AddEntities

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalLink.h, строка 160 · function

```
void UE::CADKernel::TTopologicalLink::AddEntities(const ArrayType & Entities)
```

AST · строки 160–163

```
162 Вызывает TwinEntities.Insert(Entities, TwinEntities.Num())
```

<a id="sym-1276805"></a>

## UE::CADKernel::TTopologicalLink::CleanLink

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalLink.h, строка 168 · function

```
bool UE::CADKernel::TTopologicalLink::CleanLink()
```

AST · строки 168–190

```
170 Объявляет — TArray<EntityType*> NewTwinsEntities;
171 Вызывает NewTwinsEntities.Reserve(TwinEntities.Num())
172 Перебор — for (EntityType* Entity : TwinEntities)
174   Если (Entity)
176     Вызывает NewTwinsEntities.Add(Entity)
180 Если (NewTwinsEntities.Num() != TwinEntities.Num())
182   Вызывает Swap(NewTwinsEntities, TwinEntities)
183   Если (TwinEntities.Num())
185     Записывает в ActiveEntity значение TwinEntities.HeapTop()
186     Возвращает true
189 Возвращает false
```

<a id="sym-1276806"></a>

## UE::CADKernel::TTopologicalLink::ResetMarkersRecursively

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalLink.h, строка 192 · function

```
void UE::CADKernel::TTopologicalLink::ResetMarkersRecursively() const
```

AST · строки 192–201

```
194 Перебор — for (EntityType* Entity : TwinEntities)
196   Если (Entity)
198     Вызывает Entity->ResetMarkers()
```

<a id="sym-1276807"></a>

## UE::CADKernel::FOrientedEdge::FOrientedEdge

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalLoop.h, строка 23 · function

```
UE::CADKernel::FOrientedEdge::FOrientedEdge(TSharedPtr<FTopologicalEdge> & InEntity,EOrientation InDirection)
```

AST · строки 23–26

```
24 Инициализирует — : TOrientedEntity(InEntity, InDirection)
25 Пустое тело функции.
```

<a id="sym-1276808"></a>

## UE::CADKernel::FOrientedEdge::FOrientedEdge

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalLoop.h, строка 28 · function

```
UE::CADKernel::FOrientedEdge::FOrientedEdge()
```

AST · строки 28–31

```
29 Инициализирует — : TOrientedEntity()
30 Пустое тело функции.
```

<a id="sym-1276809"></a>

## UE::CADKernel::FOrientedEdge::operator ==

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalLoop.h, строка 33 · function

```
bool UE::CADKernel::FOrientedEdge::operator ==(const FOrientedEdge & Edge) const
```

Результат определяет оператор == для левого операнда Entity и правого операнда Edge.Entity.

AST · строки 33–36

```
35 Возвращает Entity == Edge.Entity
```

<a id="sym-1276810"></a>

## UE::CADKernel::FOrientedEdge::GetStartVertex

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalLoop.h, строка 38 · function

```
TSharedRef<FTopologicalVertex> UE::CADKernel::FOrientedEdge::GetStartVertex()
```

AST · строки 38–41

```
40 Возвращает Direction == EOrientation::Front ? Entity->GetStartVertex() : Entity->GetEndVertex()
```

<a id="sym-1276811"></a>

## UE::CADKernel::FOrientedEdge::GetEndVertex

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalLoop.h, строка 43 · function

```
TSharedRef<FTopologicalVertex> UE::CADKernel::FOrientedEdge::GetEndVertex()
```

AST · строки 43–46

```
45 Возвращает Direction == EOrientation::Front ? Entity->GetEndVertex() : Entity->GetStartVertex()
```

<a id="sym-1276812"></a>

## UE::CADKernel::FOrientedEdge::GetStartCoordinate

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalLoop.h, строка 48 · function

```
double UE::CADKernel::FOrientedEdge::GetStartCoordinate()
```

AST · строки 48–51

```
50 Возвращает Direction == EOrientation::Front ? Entity->GetBoundary().GetMin() : Entity->GetBoundary().GetMax()
```

<a id="sym-1276813"></a>

## UE::CADKernel::FOrientedEdge::GetEndCoordinate

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalLoop.h, строка 53 · function

```
double UE::CADKernel::FOrientedEdge::GetEndCoordinate()
```

AST · строки 53–56

```
55 Возвращает Direction == EOrientation::Front ? Entity->GetBoundary().GetMax() : Entity->GetBoundary().GetMin()
```

<a id="sym-1276814"></a>

## UE::CADKernel::FTopologicalLoop::FTopologicalLoop

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalLoop.h, строка 75 · prototype

```
UE::CADKernel::FTopologicalLoop::FTopologicalLoop(const TArray<TSharedPtr<FTopologicalEdge>> & Edges,const TArray<EOrientation> & EdgeDirections,const bool bIsEternalLoop)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275482)

<a id="sym-1276815"></a>

## UE::CADKernel::FTopologicalLoop::FTopologicalLoop

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalLoop.h, строка 77 · prototype

```
UE::CADKernel::FTopologicalLoop::FTopologicalLoop()
```

Явное объявление · строки 77–77

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1276816"></a>

## UE::CADKernel::FTopologicalLoop::SetSurface

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalLoop.h, строка 81 · function

```
void UE::CADKernel::FTopologicalLoop::SetSurface(FTopologicalFace * HostedFace)
```

Выполняет присваивание Face из HostedFace. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 81–84

```
83 Записывает в Face значение HostedFace
```

<a id="sym-1276817"></a>

## UE::CADKernel::FTopologicalLoop::ResetSurface

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalLoop.h, строка 86 · function

```
void UE::CADKernel::FTopologicalLoop::ResetSurface()
```

Выполняет присваивание Face из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 86–89

```
88 Записывает в Face значение nullptr
```

<a id="sym-1276818"></a>

## UE::CADKernel::FTopologicalLoop::~FTopologicalLoop

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalLoop.h, строка 93 · function

```
UE::CADKernel::FTopologicalLoop::~FTopologicalLoop()
```

Передаёт управление FTopologicalLoop::Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 93–96

```
95 Вызывает FTopologicalLoop::Empty()
```

<a id="sym-1276819"></a>

## UE::CADKernel::FTopologicalLoop::Empty

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalLoop.h, строка 98 · function

```
void UE::CADKernel::FTopologicalLoop::Empty()
```

AST · строки 98–106

```
100 Перебор — for (FOrientedEdge& Edge : Edges)
102   Вызывает Edge.Entity->Empty()
104 Вызывает Edges.Empty()
105 Вызывает FTopologicalEntity::Empty()
```

<a id="sym-1276820"></a>

## UE::CADKernel::FTopologicalLoop::Make

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalLoop.h, строка 108 · prototype

```
TSharedPtr<FTopologicalLoop> UE::CADKernel::FTopologicalLoop::Make(const TArray<TSharedPtr<FTopologicalEdge>> & EdgeList,const TArray<EOrientation> & EdgeDirections,const bool bIsExternalLoop,const double GeometricTolerance)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275480)

<a id="sym-1276821"></a>

## UE::CADKernel::FTopologicalLoop::DeleteLoopEdges

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalLoop.h, строка 110 · prototype

```
void UE::CADKernel::FTopologicalLoop::DeleteLoopEdges()
```

[Разбор связанной реализации](symbols-1276.md#sym-1275483)

<a id="sym-1276822"></a>

## UE::CADKernel::FTopologicalLoop::Serialize

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalLoop.h, строка 112 · function

```
void UE::CADKernel::FTopologicalLoop::Serialize(FCADKernelArchive & Ar)
```

AST · строки 112–118

```
114 Вызывает FTopologicalEntity::Serialize(Ar)
115 Вызывает SerializeIdents(Ar, (TArray<TOrientedEntity<FEntity>>&) Edges)
116 Вызывает SerializeIdent(Ar, &Face)
117 Операция — Ar << bIsExternal
```

<a id="sym-1276823"></a>

## UE::CADKernel::FTopologicalLoop::SpawnIdent

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalLoop.h, строка 120 · function

```
void UE::CADKernel::FTopologicalLoop::SpawnIdent(FDatabase & Database)
```

AST · строки 120–128

```
122 Если (!FEntity::SetId(Database))
124   Завершает вызов без значения
127 Вызывает SpawnIdentOnEntities((TArray<TOrientedEntity<FEntity>>&) Edges, Database)
```

<a id="sym-1276824"></a>

## UE::CADKernel::FTopologicalLoop::ResetMarkersRecursively

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalLoop.h, строка 130 · function

```
void UE::CADKernel::FTopologicalLoop::ResetMarkersRecursively() const
```

AST · строки 130–134

```
132 Вызывает ResetMarkers()
133 Вызывает ResetMarkersRecursivelyOnEntities((TArray<TOrientedEntity<FEntity>>&) Edges)
```

<a id="sym-1276825"></a>

## UE::CADKernel::FTopologicalLoop::GetInfo

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalLoop.h, строка 137 · prototype

```
FInfoEntity & UE::CADKernel::FTopologicalLoop::GetInfo(FInfoEntity &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1276826"></a>

## UE::CADKernel::FTopologicalLoop::GetEntityType

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalLoop.h, строка 140 · function

```
EEntity UE::CADKernel::FTopologicalLoop::GetEntityType() const
```

AST · строки 140–143

```
142 Возвращает EEntity::TopologicalLoop
```

<a id="sym-1276827"></a>

## UE::CADKernel::FTopologicalLoop::Length

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalLoop.h, строка 145 · prototype

```
double UE::CADKernel::FTopologicalLoop::Length() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1276828"></a>

## UE::CADKernel::FTopologicalLoop::EdgeCount

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalLoop.h, строка 147 · function

```
const int32 UE::CADKernel::FTopologicalLoop::EdgeCount() const
```

Возвращает результат Edges.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–150

```
149 Возвращает Edges.Num()
```

<a id="sym-1276829"></a>

## UE::CADKernel::FTopologicalLoop::GetEdges

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalLoop.h, строка 152 · function

```
const TArray<FOrientedEdge> & UE::CADKernel::FTopologicalLoop::GetEdges() const
```

Границы Ctags · строки 152–155

```
154 Возвращает Edges
```

<a id="sym-1276830"></a>

## UE::CADKernel::FTopologicalLoop::GetEdges

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalLoop.h, строка 157 · function

```
TArray<FOrientedEdge> & UE::CADKernel::FTopologicalLoop::GetEdges()
```

Границы Ctags · строки 157–160

```
159 Возвращает Edges
```

<a id="sym-1276831"></a>

## UE::CADKernel::FTopologicalLoop::GetOrientedEdge

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalLoop.h, строка 162 · function

```
const FOrientedEdge * UE::CADKernel::FTopologicalLoop::GetOrientedEdge(const FTopologicalEdge * InEdge) const
```

AST · строки 162–172

```
164 Перебор — for (const FOrientedEdge& Edge : Edges)
166   Если (Edge.Entity.Get() == InEdge)
168     Возвращает &Edge
171 Возвращает nullptr
```

<a id="sym-1276832"></a>

## UE::CADKernel::FTopologicalLoop::GetActiveEdges

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalLoop.h, строка 178 · function

```
void UE::CADKernel::FTopologicalLoop::GetActiveEdges(TArray<TSharedPtr<FTopologicalEdge>> & OutEdges) const
```

AST · строки 178–189

```
180 Перебор — for (const FOrientedEdge& Edge : Edges)
182   Объявляет — TSharedPtr<FTopologicalEdge> ActiveEdge = Edge.Entity->GetLinkActiveEdge();
183   Если (!ActiveEdge->HasMarker1())
185     Вызывает ActiveEdge->SetMarker1()
186     Вызывает OutEdges.Emplace(ActiveEdge)
```

<a id="sym-1276833"></a>

## UE::CADKernel::FTopologicalLoop::GetFace

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalLoop.h, строка 191 · function

```
FTopologicalFace * UE::CADKernel::FTopologicalLoop::GetFace() const
```

AST · строки 191–194

```
193 Возвращает Face
```

<a id="sym-1276834"></a>

## UE::CADKernel::FTopologicalLoop::IsExternal

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalLoop.h, строка 196 · function

```
bool UE::CADKernel::FTopologicalLoop::IsExternal() const
```

AST · строки 196–199

```
198 Возвращает bIsExternal
```

<a id="sym-1276835"></a>

## UE::CADKernel::FTopologicalLoop::SetExternal

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalLoop.h, строка 201 · function

```
void UE::CADKernel::FTopologicalLoop::SetExternal()
```

Выполняет присваивание bIsExternal из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 201–204

```
203 Записывает в bIsExternal значение true
```

<a id="sym-1276836"></a>

## UE::CADKernel::FTopologicalLoop::SetInternal

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalLoop.h, строка 206 · function

```
void UE::CADKernel::FTopologicalLoop::SetInternal()
```

Выполняет присваивание bIsExternal из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 206–209

```
208 Записывает в bIsExternal значение false
```

<a id="sym-1276837"></a>

## UE::CADKernel::FTopologicalLoop::Orient

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalLoop.h, строка 214 · prototype

```
bool UE::CADKernel::FTopologicalLoop::Orient()
```

[Разбор связанной реализации](symbols-1276.md#sym-1275488)

Комментарий исходника

```
@return false if the orientation is doubtful
```

<a id="sym-1276838"></a>

## UE::CADKernel::FTopologicalLoop::SwapOrientation

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalLoop.h, строка 215 · prototype

```
void UE::CADKernel::FTopologicalLoop::SwapOrientation()
```

[Разбор связанной реализации](symbols-1276.md#sym-1275491)

<a id="sym-1276839"></a>

## UE::CADKernel::FTopologicalLoop::ReplaceEdge

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalLoop.h, строка 217 · prototype

```
void UE::CADKernel::FTopologicalLoop::ReplaceEdge(TSharedPtr<FTopologicalEdge> & OldEdge,TSharedPtr<FTopologicalEdge> & NewEdge)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275492)

<a id="sym-1276840"></a>

## UE::CADKernel::FTopologicalLoop::ReplaceEdge

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalLoop.h, строка 218 · prototype

```
void UE::CADKernel::FTopologicalLoop::ReplaceEdge(TSharedPtr<FTopologicalEdge> & Edge,TArray<TSharedPtr<FTopologicalEdge>> & NewEdges)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275494)

<a id="sym-1276841"></a>

## UE::CADKernel::FTopologicalLoop::ReplaceEdges

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalLoop.h, строка 219 · prototype

```
void UE::CADKernel::FTopologicalLoop::ReplaceEdges(TArray<FOrientedEdge> & Candidates,TSharedPtr<FTopologicalEdge> & NewEdge)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275495)

<a id="sym-1276842"></a>

## UE::CADKernel::FTopologicalLoop::SplitEdge

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalLoop.h, строка 226 · prototype

```
void UE::CADKernel::FTopologicalLoop::SplitEdge(FTopologicalEdge & Edge,TSharedPtr<FTopologicalEdge> NewEdge,bool bNewEdgeIsFirst)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275493)

Комментарий исходника

```
The Edge is split in two edges : Edge + NewEdge
@param bNewEdgeIsFirst == true => StartVertex Connected to Edge, EndVertexConnected to NewEdge
According to the direction of Edge, if bNewEdgeIsFirst == true, NewEdge is added in the loop after (EOrientation::Front) or before (EOrientation::Back)
```

<a id="sym-1276843"></a>

## UE::CADKernel::FTopologicalLoop::RemoveEdge

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalLoop.h, строка 228 · prototype

```
void UE::CADKernel::FTopologicalLoop::RemoveEdge(TSharedPtr<FTopologicalEdge> & Edge)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275484)

<a id="sym-1276844"></a>

## UE::CADKernel::FTopologicalLoop::GetDirection

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalLoop.h, строка 231 · prototype

```
EOrientation UE::CADKernel::FTopologicalLoop::GetDirection(TSharedPtr<FTopologicalEdge> & Edge,bool bAllowLinkedEdge=false) const
```

[Разбор связанной реализации](symbols-1276.md#sym-1275485)

<a id="sym-1276845"></a>

## UE::CADKernel::FTopologicalLoop::GetDirection

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalLoop.h, строка 233 · function

```
EOrientation UE::CADKernel::FTopologicalLoop::GetDirection(int32 Index) const
```

AST · строки 233–236

```
235 Возвращает Edges[Index].Direction
```

<a id="sym-1276846"></a>

## UE::CADKernel::FTopologicalLoop::GetEdge

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalLoop.h, строка 238 · function

```
const TSharedPtr<FTopologicalEdge> & UE::CADKernel::FTopologicalLoop::GetEdge(int32 Index) const
```

Границы Ctags · строки 238–241

```
240 Возвращает Edges[Index].Entity
```

<a id="sym-1276847"></a>

## UE::CADKernel::FTopologicalLoop::GetEdgeIndex

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalLoop.h, строка 243 · function

```
int32 UE::CADKernel::FTopologicalLoop::GetEdgeIndex(const FTopologicalEdge & Edge) const
```

AST · строки 243–253

```
245 Цикл — for (int32 Index = 0; Index < Edges.Num(); ++Index)
247   Если (&Edge == Edges[Index].Entity.Get())
249     Возвращает Index
252 Возвращает -1
```

<a id="sym-1276848"></a>

## UE::CADKernel::FTopologicalLoop::Get2DSampling

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalLoop.h, строка 255 · prototype

```
void UE::CADKernel::FTopologicalLoop::Get2DSampling(TArray<FVector2d> & LoopSampling) const
```

[Разбор связанной реализации](symbols-1276.md#sym-1275486)

<a id="sym-1276849"></a>

## UE::CADKernel::FTopologicalLoop::Get2DSamplingWithoutDegeneratedEdges

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalLoop.h, строка 264 · prototype

```
bool UE::CADKernel::FTopologicalLoop::Get2DSamplingWithoutDegeneratedEdges(TArray<FVector2d> & LoopSampling) const
```

[Разбор связанной реализации](symbols-1276.md#sym-1275487)

Комментарий исходника

```
The idea is to remove degenerated edges of the loop i.e. where the surface is degenerated
- so where projections on these area are hazardous
- so where 2d curve computation based on hazardous projection is hazardous...
- so where the sampling could be in self-intersecting
@return false if the loop is degenerated
```

<a id="sym-1276850"></a>

## UE::CADKernel::FTopologicalLoop::FindSurfaceCorners

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalLoop.h, строка 266 · prototype

```
void UE::CADKernel::FTopologicalLoop::FindSurfaceCorners(TArray<TSharedPtr<FTopologicalVertex>> & OutCorners,TArray<int32> & OutStartSideIndex) const
```

[Разбор связанной реализации](symbols-1276.md#sym-1275496)

<a id="sym-1276851"></a>

## UE::CADKernel::FTopologicalLoop::FindBreaks

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalLoop.h, строка 267 · prototype

```
void UE::CADKernel::FTopologicalLoop::FindBreaks(TArray<TSharedPtr<FTopologicalVertex>> & Ruptures,TArray<int32> & OutStartSideIndex,TArray<double> & RuptureValues) const
```

[Разбор связанной реализации](symbols-1276.md#sym-1275504)

<a id="sym-1276852"></a>

## UE::CADKernel::FTopologicalLoop::ComputeBoundaryProperties

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalLoop.h, строка 269 · prototype

```
void UE::CADKernel::FTopologicalLoop::ComputeBoundaryProperties(const TArray<int32> & StartSideIndex,TArray<FEdge2DProperties> & OutSideProperties) const
```

[Разбор связанной реализации](symbols-1276.md#sym-1275497)

<a id="sym-1276853"></a>

## UE::CADKernel::FTopologicalLoop::EnsureLogicalClosing

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalLoop.h, строка 271 · prototype

```
void UE::CADKernel::FTopologicalLoop::EnsureLogicalClosing(const double GeometricTolerance)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275503)

<a id="sym-1276854"></a>

## UE::CADKernel::FTopologicalLoop::CheckEdgesOrientation

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalLoop.h, строка 273 · prototype

```
void UE::CADKernel::FTopologicalLoop::CheckEdgesOrientation()
```

[Разбор связанной реализации](symbols-1276.md#sym-1275498)

<a id="sym-1276855"></a>

## UE::CADKernel::FTopologicalLoop::CheckLoopWithTwoEdgesOrientation

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalLoop.h, строка 274 · prototype

```
void UE::CADKernel::FTopologicalLoop::CheckLoopWithTwoEdgesOrientation()
```

[Разбор связанной реализации](symbols-1276.md#sym-1275500)

<a id="sym-1276856"></a>

## UE::CADKernel::FTopologicalLoop::RemoveDegeneratedEdges

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalLoop.h, строка 275 · prototype

```
void UE::CADKernel::FTopologicalLoop::RemoveDegeneratedEdges()
```

[Разбор связанной реализации](symbols-1276.md#sym-1275501)

<a id="sym-1276857"></a>

## UE::CADKernel::FTopologicalLoop::IsInside

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalLoop.h, строка 277 · prototype

```
bool UE::CADKernel::FTopologicalLoop::IsInside(const FTopologicalLoop & Other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1276858"></a>

## UE::CADKernel::FTopologicalShapeEntity::~FTopologicalShapeEntity

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalShapeEntity.h, строка 25 · function

```
UE::CADKernel::FTopologicalShapeEntity::~FTopologicalShapeEntity()
```

Передаёт управление FTopologicalShapeEntity::Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает FTopologicalShapeEntity::Empty()
```

<a id="sym-1276859"></a>

## UE::CADKernel::FTopologicalShapeEntity::Serialize

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalShapeEntity.h, строка 30 · function

```
void UE::CADKernel::FTopologicalShapeEntity::Serialize(FCADKernelArchive & Ar)
```

AST · строки 30–35

```
32 Вызывает FTopologicalEntity::Serialize(Ar)
33 Вызывает Dictionary.Serialize(Ar)
34 Вызывает SerializeIdent(Ar, &HostedBy)
```

<a id="sym-1276860"></a>

## UE::CADKernel::FTopologicalShapeEntity::Empty

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalShapeEntity.h, строка 37 · function

```
void UE::CADKernel::FTopologicalShapeEntity::Empty()
```

AST · строки 37–41

```
39 Записывает в HostedBy значение nullptr
40 Вызывает FTopologicalEntity::Empty()
```

<a id="sym-1276861"></a>

## UE::CADKernel::FTopologicalShapeEntity::GetMetaDataDictionary

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalShapeEntity.h, строка 43 · function

```
const FMetadataDictionary & UE::CADKernel::FTopologicalShapeEntity::GetMetaDataDictionary() const
```

Границы Ctags · строки 43–46

```
45 Возвращает Dictionary
```

<a id="sym-1276862"></a>

## UE::CADKernel::FTopologicalShapeEntity::ExtractMetaData

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalShapeEntity.h, строка 48 · function

```
void UE::CADKernel::FTopologicalShapeEntity::ExtractMetaData(TMap<FString,FString> & OutMetaData) const
```

Передаёт управление Dictionary.ExtractMetaData с аргументами OutMetaData. Сам вызов записан как отдельная инструкция.

AST · строки 48–51

```
50 Вызывает Dictionary.ExtractMetaData(OutMetaData)
```

<a id="sym-1276863"></a>

## UE::CADKernel::FTopologicalShapeEntity::CompleteMetaData

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalShapeEntity.h, строка 53 · prototype

```
void UE::CADKernel::FTopologicalShapeEntity::CompleteMetaData()
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1276864"></a>

## UE::CADKernel::FTopologicalShapeEntity::CompleteMetaDataWithHostMetaData

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalShapeEntity.h, строка 54 · prototype

```
void UE::CADKernel::FTopologicalShapeEntity::CompleteMetaDataWithHostMetaData()
```

[Разбор связанной реализации](symbols-1276.md#sym-1275505)

<a id="sym-1276865"></a>

## UE::CADKernel::FTopologicalShapeEntity::FaceCount

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalShapeEntity.h, строка 56 · prototype

```
int32 UE::CADKernel::FTopologicalShapeEntity::FaceCount() const
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1276866"></a>

## UE::CADKernel::FTopologicalShapeEntity::GetFaces

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalShapeEntity.h, строка 57 · prototype

```
void UE::CADKernel::FTopologicalShapeEntity::GetFaces(TArray<FTopologicalFace * > & OutFaces)
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1276867"></a>

## UE::CADKernel::FTopologicalShapeEntity::PropagateBodyOrientation

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalShapeEntity.h, строка 63 · prototype

```
void UE::CADKernel::FTopologicalShapeEntity::PropagateBodyOrientation()
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1276868"></a>

## UE::CADKernel::FTopologicalShapeEntity::FillTopologyReport

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalShapeEntity.h, строка 66 · prototype

```
void UE::CADKernel::FTopologicalShapeEntity::FillTopologyReport(FTopologyReport & Report) const
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1276869"></a>

## UE::CADKernel::FTopologicalShapeEntity::GetHost

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalShapeEntity.h, строка 69 · function

```
FTopologicalShapeEntity * UE::CADKernel::FTopologicalShapeEntity::GetHost()
```

AST · строки 69–72

```
71 Возвращает HostedBy
```

<a id="sym-1276870"></a>

## UE::CADKernel::FTopologicalShapeEntity::GetHost

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalShapeEntity.h, строка 74 · function

```
const FTopologicalShapeEntity * UE::CADKernel::FTopologicalShapeEntity::GetHost() const
```

AST · строки 74–77

```
76 Возвращает HostedBy
```

<a id="sym-1276871"></a>

## UE::CADKernel::FTopologicalShapeEntity::SetHost

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalShapeEntity.h, строка 79 · function

```
void UE::CADKernel::FTopologicalShapeEntity::SetHost(FTopologicalShapeEntity * Body)
```

AST · строки 79–86

```
81 Если (HostedBy)
83   Вызывает HostedBy->Remove(this)
85 Записывает в HostedBy значение Body
```

<a id="sym-1276872"></a>

## UE::CADKernel::FTopologicalShapeEntity::Remove

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalShapeEntity.h, строка 88 · prototype

```
void UE::CADKernel::FTopologicalShapeEntity::Remove(const FTopologicalShapeEntity *)
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1276873"></a>

## UE::CADKernel::FTopologicalShapeEntity::SetHostId

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalShapeEntity.h, строка 90 · function

```
void UE::CADKernel::FTopologicalShapeEntity::SetHostId(const int32 InHostId)
```

Передаёт управление Dictionary.SetHostId с аргументами InHostId. Сам вызов записан как отдельная инструкция.

AST · строки 90–93

```
92 Вызывает Dictionary.SetHostId(InHostId)
```

<a id="sym-1276874"></a>

## UE::CADKernel::FTopologicalShapeEntity::GetHostId

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalShapeEntity.h, строка 95 · function

```
int32 UE::CADKernel::FTopologicalShapeEntity::GetHostId() const
```

Возвращает результат Dictionary.GetHostId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–98

```
97 Возвращает Dictionary.GetHostId()
```

<a id="sym-1276875"></a>

## UE::CADKernel::FTopologicalShapeEntity::SetLayer

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalShapeEntity.h, строка 100 · function

```
void UE::CADKernel::FTopologicalShapeEntity::SetLayer(const int32 InLayerId)
```

Передаёт управление Dictionary.SetLayer с аргументами InLayerId. Сам вызов записан как отдельная инструкция.

AST · строки 100–103

```
102 Вызывает Dictionary.SetLayer(InLayerId)
```

<a id="sym-1276876"></a>

## UE::CADKernel::FTopologicalShapeEntity::SetName

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalShapeEntity.h, строка 105 · function

```
void UE::CADKernel::FTopologicalShapeEntity::SetName(const FString & InName)
```

Передаёт управление Dictionary.SetName с аргументами InName. Сам вызов записан как отдельная инструкция.

AST · строки 105–108

```
107 Вызывает Dictionary.SetName(InName)
```

<a id="sym-1276877"></a>

## UE::CADKernel::FTopologicalShapeEntity::HasName

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalShapeEntity.h, строка 110 · function

```
bool UE::CADKernel::FTopologicalShapeEntity::HasName() const
```

Возвращает результат Dictionary.HasName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–113

```
112 Возвращает Dictionary.HasName()
```

<a id="sym-1276878"></a>

## UE::CADKernel::FTopologicalShapeEntity::GetName

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalShapeEntity.h, строка 115 · function

```
const TCHAR * UE::CADKernel::FTopologicalShapeEntity::GetName() const
```

Возвращает результат Dictionary.GetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–118

```
117 Возвращает Dictionary.GetName()
```

<a id="sym-1276879"></a>

## UE::CADKernel::FTopologicalShapeEntity::SetColorId

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalShapeEntity.h, строка 120 · function

```
void UE::CADKernel::FTopologicalShapeEntity::SetColorId(const uint32 & InColorId)
```

Передаёт управление Dictionary.SetColorId с аргументами InColorId. Сам вызов записан как отдельная инструкция.

AST · строки 120–123

```
122 Вызывает Dictionary.SetColorId(InColorId)
```

<a id="sym-1276880"></a>

## UE::CADKernel::FTopologicalShapeEntity::GetColorId

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalShapeEntity.h, строка 125 · function

```
uint32 UE::CADKernel::FTopologicalShapeEntity::GetColorId() const
```

Возвращает результат Dictionary.GetColorId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–128

```
127 Возвращает Dictionary.GetColorId()
```

<a id="sym-1276881"></a>

## UE::CADKernel::FTopologicalShapeEntity::SetMaterialId

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalShapeEntity.h, строка 130 · function

```
void UE::CADKernel::FTopologicalShapeEntity::SetMaterialId(const uint32 & InMaterialId)
```

Передаёт управление Dictionary.SetMaterialId с аргументами InMaterialId. Сам вызов записан как отдельная инструкция.

AST · строки 130–133

```
132 Вызывает Dictionary.SetMaterialId(InMaterialId)
```

<a id="sym-1276882"></a>

## UE::CADKernel::FTopologicalShapeEntity::GetMaterialId

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalShapeEntity.h, строка 135 · function

```
uint32 UE::CADKernel::FTopologicalShapeEntity::GetMaterialId() const
```

Возвращает результат Dictionary.GetMaterialId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–138

```
137 Возвращает Dictionary.GetMaterialId()
```

<a id="sym-1276883"></a>

## UE::CADKernel::FTopologicalShapeEntity::SetDisplayData

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalShapeEntity.h, строка 140 · function

```
void UE::CADKernel::FTopologicalShapeEntity::SetDisplayData(const uint32 & InColorId,const uint32 & InMaterialId)
```

AST · строки 140–150

```
142 Если (InColorId)
144   Вызывает Dictionary.SetColorId(InColorId)
146 Если (InMaterialId)
148   Вызывает Dictionary.SetMaterialId(InMaterialId)
```

<a id="sym-1276884"></a>

## UE::CADKernel::FTopologicalShapeEntity::SetDisplayData

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalShapeEntity.h, строка 152 · function

```
void UE::CADKernel::FTopologicalShapeEntity::SetDisplayData(const FTopologicalShapeEntity & DisplayData)
```

AST · строки 152–155

```
154 Вызывает SetDisplayData(DisplayData.GetColorId(), DisplayData.GetMaterialId())
```

<a id="sym-1276885"></a>

## UE::CADKernel::FTopologicalShapeEntity::SetPatchId

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalShapeEntity.h, строка 157 · function

```
void UE::CADKernel::FTopologicalShapeEntity::SetPatchId(int32 InPatchId)
```

Передаёт управление Dictionary.SetPatchId с аргументами InPatchId. Сам вызов записан как отдельная инструкция.

AST · строки 157–160

```
159 Вызывает Dictionary.SetPatchId(InPatchId)
```

<a id="sym-1276886"></a>

## UE::CADKernel::FTopologicalShapeEntity::GetPatchId

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalShapeEntity.h, строка 162 · function

```
int32 UE::CADKernel::FTopologicalShapeEntity::GetPatchId() const
```

Возвращает результат Dictionary.GetPatchId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 162–165

```
164 Возвращает Dictionary.GetPatchId()
```

<a id="sym-1276887"></a>

## UE::CADKernel::FTopologicalShapeEntity::GetInfo

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalShapeEntity.h, строка 168 · prototype

```
FInfoEntity & UE::CADKernel::FTopologicalShapeEntity::GetInfo(FInfoEntity &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1276888"></a>

## UE::CADKernel::FTopologicalShapeEntity::ResetHost

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalShapeEntity.h, строка 175 · function

```
void UE::CADKernel::FTopologicalShapeEntity::ResetHost()
```

Выполняет присваивание HostedBy из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 175–178

```
177 Записывает в HostedBy значение nullptr
```

<a id="sym-1276889"></a>

## UE::CADKernel::FVertexLink::SetBarycenter

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalVertex.h, строка 30 · function

```
void UE::CADKernel::FVertexLink::SetBarycenter(const FVector & Point)
```

Выполняет присваивание Barycenter из Point. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 30–33

```
32 Записывает в Barycenter значение Point
```

<a id="sym-1276890"></a>

## UE::CADKernel::FVertexLink::FVertexLink

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalVertex.h, строка 36 · function

```
UE::CADKernel::FVertexLink::FVertexLink()
```

AST · строки 36–39

```
37 Инициализирует — : Barycenter(FVector::ZeroVector)
38 Пустое тело функции.
```

<a id="sym-1276891"></a>

## UE::CADKernel::FVertexLink::FVertexLink

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalVertex.h, строка 41 · function

```
UE::CADKernel::FVertexLink::FVertexLink(FTopologicalVertex & Entity)
```

AST · строки 41–45

```
42 Инициализирует — : TTopologicalLink<FTopologicalVertex>(Entity) , Barycenter(FVector::ZeroVector)
44 Пустое тело функции.
```

<a id="sym-1276892"></a>

## UE::CADKernel::FVertexLink::Serialize

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalVertex.h, строка 47 · function

```
void UE::CADKernel::FVertexLink::Serialize(FCADKernelArchive & Ar)
```

AST · строки 47–51

```
49 Вызывает TTopologicalLink<FTopologicalVertex>::Serialize(Ar)
50 Операция — Ar << Barycenter
```

<a id="sym-1276893"></a>

## UE::CADKernel::FVertexLink::GetInfo

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalVertex.h, строка 54 · prototype

```
FInfoEntity & UE::CADKernel::FVertexLink::GetInfo(FInfoEntity & Info) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1276894"></a>

## UE::CADKernel::FVertexLink::GetBarycenter

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalVertex.h, строка 57 · function

```
const FVector & UE::CADKernel::FVertexLink::GetBarycenter() const
```

Границы Ctags · строки 57–60

```
59 Возвращает Barycenter
```

<a id="sym-1276895"></a>

## UE::CADKernel::FVertexLink::CleanLink

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalVertex.h, строка 62 · function

```
bool UE::CADKernel::FVertexLink::CleanLink()
```

AST · строки 62–71

```
64 Если (TTopologicalLink::CleanLink())
66   Вызывает ComputeBarycenter()
67   Вызывает DefineActiveEntity()
68   Возвращает true
70 Возвращает false
```

<a id="sym-1276896"></a>

## UE::CADKernel::FVertexLink::GetEntityType

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalVertex.h, строка 73 · function

```
EEntity UE::CADKernel::FVertexLink::GetEntityType() const
```

AST · строки 73–76

```
75 Возвращает EEntity::VertexLink
```

<a id="sym-1276897"></a>

## UE::CADKernel::FVertexLink::ComputeBarycenter

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalVertex.h, строка 78 · prototype

```
void UE::CADKernel::FVertexLink::ComputeBarycenter()
```

[Разбор связанной реализации](symbols-1276.md#sym-1275513)

<a id="sym-1276898"></a>

## UE::CADKernel::FVertexLink::DefineActiveEntity

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalVertex.h, строка 79 · prototype

```
void UE::CADKernel::FVertexLink::DefineActiveEntity()
```

[Разбор связанной реализации](symbols-1276.md#sym-1275514)

<a id="sym-1276899"></a>

## UE::CADKernel::FTopologicalVertex::FTopologicalVertex

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalVertex.h, строка 93 · function

```
UE::CADKernel::FTopologicalVertex::FTopologicalVertex(const FVector & InCoordinates)
```

AST · строки 93–96

```
94 Инициализирует — : Coordinates(InCoordinates)
95 Пустое тело функции.
```

<a id="sym-1276900"></a>

## UE::CADKernel::FTopologicalVertex::FTopologicalVertex

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalVertex.h, строка 98 · prototype

```
UE::CADKernel::FTopologicalVertex::FTopologicalVertex()
```

Явное объявление · строки 98–98

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1276901"></a>

## UE::CADKernel::FTopologicalVertex::~FTopologicalVertex

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalVertex.h, строка 102 · function

```
UE::CADKernel::FTopologicalVertex::~FTopologicalVertex()
```

Передаёт управление FTopologicalVertex::Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 102–105

```
104 Вызывает FTopologicalVertex::Empty()
```

<a id="sym-1276902"></a>

## UE::CADKernel::FTopologicalVertex::Make

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalVertex.h, строка 107 · function

```
TSharedRef<FTopologicalVertex> UE::CADKernel::FTopologicalVertex::Make(const FVector & InCoordinate)
```

AST · строки 107–112

```
109 Объявляет — TSharedRef<FTopologicalVertex> Vertex = FEntity::MakeShared<FTopologicalVertex>(InCoordinate);
110 Вызывает Vertex->Finalize()
111 Возвращает Vertex
```

<a id="sym-1276903"></a>

## UE::CADKernel::FTopologicalVertex::Serialize

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalVertex.h, строка 114 · function

```
void UE::CADKernel::FTopologicalVertex::Serialize(FCADKernelArchive & Ar)
```

AST · строки 114–124

```
116 Если (Ar.IsSaving())
118   Вызывает ensureCADKernel(ConnectedEdges.Num())
121 Вызывает TLinkable<FTopologicalVertex, FVertexLink>::Serialize(Ar)
122 Вызывает Ar.Serialize(Coordinates)
123 Вызывает SerializeIdents(Ar, ConnectedEdges)
```

<a id="sym-1276904"></a>

## UE::CADKernel::FTopologicalVertex::SpawnIdent

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalVertex.h, строка 126 · prototype

```
void UE::CADKernel::FTopologicalVertex::SpawnIdent(FDatabase & Database)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275516)

<a id="sym-1276905"></a>

## UE::CADKernel::FTopologicalVertex::GetInfo

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalVertex.h, строка 129 · prototype

```
FInfoEntity & UE::CADKernel::FTopologicalVertex::GetInfo(FInfoEntity &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1276906"></a>

## UE::CADKernel::FTopologicalVertex::GetEntityType

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalVertex.h, строка 132 · function

```
EEntity UE::CADKernel::FTopologicalVertex::GetEntityType() const
```

AST · строки 132–135

```
134 Возвращает EEntity::TopologicalVertex
```

<a id="sym-1276907"></a>

## UE::CADKernel::FTopologicalVertex::GetBarycenter

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalVertex.h, строка 140 · function

```
const FVector & UE::CADKernel::FTopologicalVertex::GetBarycenter() const
```

Границы Ctags · строки 140–147

```
142 Если (TopologicalLink.IsValid() && TopologicalLink->GetTwinEntityNum() > 1)
144   Возвращает TopologicalLink->GetBarycenter()
146 Возвращает Coordinates
```

<a id="sym-1276908"></a>

## UE::CADKernel::FTopologicalVertex::GetCoordinates

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalVertex.h, строка 152 · function

```
const FVector & UE::CADKernel::FTopologicalVertex::GetCoordinates() const
```

Границы Ctags · строки 152–155

```
154 Возвращает Coordinates
```

<a id="sym-1276909"></a>

## UE::CADKernel::FTopologicalVertex::SetCoordinates

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalVertex.h, строка 157 · function

```
void UE::CADKernel::FTopologicalVertex::SetCoordinates(const FVector & NewCoordinates)
```

AST · строки 157–173

```
159 Если (GetLink()->GetTwinEntityNum() > 1)
162   Объявляет — FVector BaryCenter = GetLink()->GetBarycenter() * (double)GetLink()->GetTwinEntityNum();
163   Обновляет BaryCenter операцией -= с Coordinates
164   Обновляет BaryCenter операцией += с NewCoordinates
165   Обновляет BaryCenter операцией /= с (double)GetLink()->GetTwinEntityNum()
166   Вызывает GetLink()->SetBarycenter(BaryCenter)
168 Иначе
170   Вызывает GetLink()->SetBarycenter(NewCoordinates)
172 Записывает в Coordinates значение NewCoordinates
```

<a id="sym-1276910"></a>

## UE::CADKernel::FTopologicalVertex::Distance

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalVertex.h, строка 175 · function

```
double UE::CADKernel::FTopologicalVertex::Distance(const FTopologicalVertex & OtherVertex) const
```

Возвращает результат FVector::Distance с аргументами Coordinates, OtherVertex.Coordinates. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 175–178

```
177 Возвращает FVector::Distance(Coordinates, OtherVertex.Coordinates)
```

<a id="sym-1276911"></a>

## UE::CADKernel::FTopologicalVertex::SquareDistance

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalVertex.h, строка 180 · function

```
double UE::CADKernel::FTopologicalVertex::SquareDistance(const FTopologicalVertex & OtherVertex) const
```

Возвращает результат FVector::DistSquared с аргументами Coordinates, OtherVertex.Coordinates. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 180–183

```
182 Возвращает FVector::DistSquared(Coordinates, OtherVertex.Coordinates)
```

<a id="sym-1276912"></a>

## UE::CADKernel::FTopologicalVertex::SquareDistanceBetweenBarycenters

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalVertex.h, строка 185 · function

```
double UE::CADKernel::FTopologicalVertex::SquareDistanceBetweenBarycenters(const FTopologicalVertex & OtherVertex) const
```

AST · строки 185–188

```
187 Возвращает FVector::DistSquared(GetLink()->GetBarycenter(), OtherVertex.GetLink()->GetBarycenter())
```

<a id="sym-1276913"></a>

## UE::CADKernel::FTopologicalVertex::SquareDistance

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalVertex.h, строка 190 · function

```
double UE::CADKernel::FTopologicalVertex::SquareDistance(const FVector & Point) const
```

Возвращает результат FVector::DistSquared с аргументами Coordinates, Point. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 190–193

```
192 Возвращает FVector::DistSquared(Coordinates, Point)
```

<a id="sym-1276914"></a>

## UE::CADKernel::FTopologicalVertex::GetOrCreateMesh

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalVertex.h, строка 195 · prototype

```
FVertexMesh & UE::CADKernel::FTopologicalVertex::GetOrCreateMesh(FModelMesh & MeshModel)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275515)

<a id="sym-1276915"></a>

## UE::CADKernel::FTopologicalVertex::GetMesh

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalVertex.h, строка 197 · function

```
const FVertexMesh * UE::CADKernel::FTopologicalVertex::GetMesh() const
```

AST · строки 197–208

```
199 Если (!IsActiveEntity())
201   Возвращает GetLinkActiveEntity()->GetMesh()
203 Если (Mesh.IsValid())
205   Возвращает Mesh.Get()
207 Возвращает nullptr
```

<a id="sym-1276916"></a>

## UE::CADKernel::FTopologicalVertex::Link

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalVertex.h, строка 210 · prototype

```
void UE::CADKernel::FTopologicalVertex::Link(FTopologicalVertex & InEntity)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275511)

<a id="sym-1276917"></a>

## UE::CADKernel::FTopologicalVertex::UnlinkTo

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalVertex.h, строка 212 · prototype

```
void UE::CADKernel::FTopologicalVertex::UnlinkTo(FTopologicalVertex & Entity)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275512)

<a id="sym-1276918"></a>

## UE::CADKernel::FTopologicalVertex::RemoveFromLink

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalVertex.h, строка 214 · function

```
void UE::CADKernel::FTopologicalVertex::RemoveFromLink()
```

AST · строки 214–222

```
216 Если (TopologicalLink.IsValid())
218   Вызывает TopologicalLink->RemoveEntity(*this)
219   Вызывает TopologicalLink->ComputeBarycenter()
220   Вызывает ResetTopologicalLink()
```

<a id="sym-1276919"></a>

## UE::CADKernel::FTopologicalVertex::DeleteIfIsolated

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalVertex.h, строка 224 · function

```
void UE::CADKernel::FTopologicalVertex::DeleteIfIsolated()
```

AST · строки 224–239

```
226 Если (ConnectedEdges.Num() == 0)
228   Если (TopologicalLink.IsValid())
230     Вызывает TopologicalLink->RemoveEntity(*this)
231     Если (!TopologicalLink->IsDeleted())
233       Вызывает TopologicalLink->ComputeBarycenter()
235     Вызывает TopologicalLink.Reset()
237   Вызывает Delete()
```

<a id="sym-1276920"></a>

## UE::CADKernel::FTopologicalVertex::Empty

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalVertex.h, строка 241 · function

```
void UE::CADKernel::FTopologicalVertex::Empty()
```

AST · строки 241–246

```
243 Вызывает ConnectedEdges.Empty()
244 Вызывает Mesh.Reset()
245 Вызывает TLinkable<FTopologicalVertex, FVertexLink>::Empty()
```

<a id="sym-1276921"></a>

## UE::CADKernel::FTopologicalVertex::IsBorderVertex

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalVertex.h, строка 248 · prototype

```
bool UE::CADKernel::FTopologicalVertex::IsBorderVertex() const
```

[Разбор связанной реализации](symbols-1276.md#sym-1275508)

<a id="sym-1276922"></a>

## UE::CADKernel::FTopologicalVertex::AddConnectedEdge

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalVertex.h, строка 250 · prototype

```
void UE::CADKernel::FTopologicalVertex::AddConnectedEdge(FTopologicalEdge & Edge)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275506)

<a id="sym-1276923"></a>

## UE::CADKernel::FTopologicalVertex::RemoveConnectedEdge

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalVertex.h, строка 251 · prototype

```
void UE::CADKernel::FTopologicalVertex::RemoveConnectedEdge(FTopologicalEdge & Edge)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275507)

<a id="sym-1276924"></a>

## UE::CADKernel::FTopologicalVertex::GetDirectConnectedEdges

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalVertex.h, строка 263 · function

```
const TArray<FTopologicalEdge * > & UE::CADKernel::FTopologicalVertex::GetDirectConnectedEdges() const
```

Границы Ctags · строки 263–266

```
265 Возвращает ConnectedEdges
```

<a id="sym-1276925"></a>

## UE::CADKernel::FTopologicalVertex::GetFace

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalVertex.h, строка 268 · prototype

```
const FTopologicalFace * UE::CADKernel::FTopologicalVertex::GetFace() const
```

[Разбор связанной реализации](symbols-1276.md#sym-1275509)

<a id="sym-1276926"></a>

## UE::CADKernel::FTopologicalVertex::GetConnectedEdges

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalVertex.h, строка 270 · function

```
void UE::CADKernel::FTopologicalVertex::GetConnectedEdges(TArray<FTopologicalEdge * > & OutConnectedEdges) const
```

AST · строки 270–284

```
272 Если (!TopologicalLink.IsValid())
274   Записывает в OutConnectedEdges значение ConnectedEdges
276 Иначе
278   Вызывает OutConnectedEdges.Reserve(100)
279   Перебор — for (const FTopologicalVertex* Vertex : GetLink()->GetTwinEntities())
281     Вызывает OutConnectedEdges.Append(Vertex->ConnectedEdges)
```

<a id="sym-1276927"></a>

## UE::CADKernel::FTopologicalVertex::ConnectedEdgeCount

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalVertex.h, строка 286 · function

```
const int32 UE::CADKernel::FTopologicalVertex::ConnectedEdgeCount()
```

AST · строки 286–301

```
288 Если (!TopologicalLink.IsValid())
290   Возвращает ConnectedEdges.Num()
292 Иначе
294   Объявляет — int32 Count = 0;
295   Перебор — for (const FTopologicalVertex* Vertex : GetLink()->GetTwinEntities())
297     Обновляет Count операцией += с Vertex->ConnectedEdges.Num()
299   Возвращает Count
```

<a id="sym-1276928"></a>

## UE::CADKernel::FTopologicalVertex::GetConnectedEdges

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/TopologicalVertex.h, строка 306 · prototype

```
void UE::CADKernel::FTopologicalVertex::GetConnectedEdges(const FTopologicalVertex & OtherVertex,TArray<FTopologicalEdge * > & Edges) const
```

[Разбор связанной реализации](symbols-1276.md#sym-1275510)

<a id="sym-1276929"></a>

## UE::CADKernel::ENUM_CLASS_FLAGS

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Topomaker.h, строка 31 · prototype

```
UE::CADKernel::ENUM_CLASS_FLAGS(ESewOption)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1276930"></a>

## UE::CADKernel::SewOption::GetFromOptions

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Topomaker.h, строка 36 · function

```
ESewOption UE::CADKernel::SewOption::GetFromOptions(bool bGStitchingForceSew,bool bGStitchingRemoveThinFaces,bool bGStitchingRemoveDuplicatedFaces)
```

AST · строки 36–56

```
38 Объявляет — ESewOption Option = ESewOption::None;
40 Если (bGStitchingForceSew)
42   Обновляет Option операцией |= с ESewOption::ForceJoining
45 Если (bGStitchingRemoveThinFaces)
47   Обновляет Option операцией |= с ESewOption::RemoveThinFaces
50 Если (bGStitchingRemoveDuplicatedFaces)
52   Обновляет Option операцией |= с ESewOption::RemoveDuplicatedFaces
55 Возвращает Option
```

<a id="sym-1276931"></a>

## UE::CADKernel::TopomakerTools::MergeCoincidentVertices

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Topomaker.h, строка 67 · prototype

```
void UE::CADKernel::TopomakerTools::MergeCoincidentVertices(TArray<FTopologicalVertex * > & VerticesToMerge,double Tolerance)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275520)

Комментарий исходника

```
Merge Border Vertices with other vertices.
@param Vertices: the initial array of active vertices to process, this array is updated at the end of the process
```

<a id="sym-1276932"></a>

## UE::CADKernel::FTopomakerOptions::FTopomakerOptions

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Topomaker.h, строка 77 · function

```
UE::CADKernel::FTopomakerOptions::FTopomakerOptions(ESewOption InSewOptions,double InTolerance,double InForceJoinFactor)
```

AST · строки 77–81

```
78 Инициализирует — : SewOptions(InSewOptions) , Tolerance(InTolerance) , ForceJoinFactor(InForceJoinFactor)
81 Пустое тело функции.
```

<a id="sym-1276933"></a>

## UE::CADKernel::FTopomaker::FTopomaker

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Topomaker.h, строка 101 · prototype

```
UE::CADKernel::FTopomaker::FTopomaker(FSession & InSession,const FTopomakerOptions & InOptions)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275529)

<a id="sym-1276934"></a>

## UE::CADKernel::FTopomaker::FTopomaker

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Topomaker.h, строка 102 · prototype

```
UE::CADKernel::FTopomaker::FTopomaker(FSession & InSession,const TArray<TSharedPtr<FShell>> & Shells,const FTopomakerOptions & InOptions)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275530)

<a id="sym-1276935"></a>

## UE::CADKernel::FTopomaker::FTopomaker

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Topomaker.h, строка 103 · prototype

```
UE::CADKernel::FTopomaker::FTopomaker(FSession & InSession,const TArray<TSharedPtr<FTopologicalFace>> & Faces,const FTopomakerOptions & InOptions)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275531)

<a id="sym-1276936"></a>

## UE::CADKernel::FTopomaker::SetTolerance

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Topomaker.h, строка 105 · function

```
void UE::CADKernel::FTopomaker::SetTolerance(const FTopomakerOptions Options)
```

AST · строки 105–125

```
107 Записывает в SewOptions значение Options.SewOptions
108 Записывает в Tolerance значение Options.Tolerance
109 Записывает в ForceJoinFactor значение Options.ForceJoinFactor
111 Записывает в SewTolerance значение Tolerance * UE_DOUBLE_SQRT_2
119 Записывает в EdgeLengthTolerance значение SewTolerance * 2.
121 Записывает в SewToleranceToForceJoin значение Tolerance * ForceJoinFactor
122 Записывает в LargeEdgeLengthTolerance значение SewToleranceToForceJoin * 2.
124 Записывает в ThinFaceWidth значение Tolerance * ForceJoinFactor * 0.5
```

<a id="sym-1276937"></a>

## UE::CADKernel::FTopomaker::Sew

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Topomaker.h, строка 127 · prototype

```
void UE::CADKernel::FTopomaker::Sew()
```

[Разбор связанной реализации](symbols-1276.md#sym-1275534)

<a id="sym-1276938"></a>

## UE::CADKernel::FTopomaker::SplitIntoConnectedShells

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Topomaker.h, строка 132 · prototype

```
void UE::CADKernel::FTopomaker::SplitIntoConnectedShells()
```

[Разбор связанной реализации](symbols-1276.md#sym-1275547)

Комментарий исходника

```
Split into connected shell and put each shell into the appropriate body
```

<a id="sym-1276939"></a>

## UE::CADKernel::FTopomaker::OrientShells

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Topomaker.h, строка 134 · prototype

```
void UE::CADKernel::FTopomaker::OrientShells()
```

[Разбор связанной реализации](symbols-1276.md#sym-1275551)

<a id="sym-1276940"></a>

## UE::CADKernel::FTopomaker::UnlinkNonManifoldVertex

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Topomaker.h, строка 139 · prototype

```
void UE::CADKernel::FTopomaker::UnlinkNonManifoldVertex()
```

[Разбор связанной реализации](symbols-1276.md#sym-1275540)

Комментарий исходника

```
Unlink Non-Manifold Vertex i.e. Vertex belong to tow or more shell
```

<a id="sym-1276941"></a>

## UE::CADKernel::FTopomaker::UnlinkFromOther

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Topomaker.h, строка 144 · prototype

```
void UE::CADKernel::FTopomaker::UnlinkFromOther()
```

[Разбор связанной реализации](symbols-1276.md#sym-1275556)

Комментарий исходника

```
Mandatory: UnlinkNonManifoldVertex has to be call before
```

<a id="sym-1276942"></a>

## UE::CADKernel::FTopomaker::RemoveThinFaces

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Topomaker.h, строка 146 · prototype

```
void UE::CADKernel::FTopomaker::RemoveThinFaces()
```

[Разбор связанной реализации](symbols-1276.md#sym-1275543)

<a id="sym-1276943"></a>

## UE::CADKernel::FTopomaker::DeleteNonmanifoldLink

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Topomaker.h, строка 152 · prototype

```
void UE::CADKernel::FTopomaker::DeleteNonmanifoldLink()
```

[Разбор связанной реализации](symbols-1276.md#sym-1275555)

Комментарий исходника

```
Mandatory: 
UnlinkNonManifoldVertex has to be call after
```

<a id="sym-1276944"></a>

## UE::CADKernel::FTopomaker::PrintSewReport

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Topomaker.h, строка 155 · function

```
void UE::CADKernel::FTopomaker::PrintSewReport()
```

Передаёт управление Report.PrintSewReport без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 155–158

```
157 Вызывает Report.PrintSewReport()
```

<a id="sym-1276945"></a>

## UE::CADKernel::FTopomaker::PrintRemoveThinFacesReport

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Topomaker.h, строка 160 · function

```
void UE::CADKernel::FTopomaker::PrintRemoveThinFacesReport()
```

Передаёт управление Report.PrintRemoveThinFacesReport без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 160–163

```
162 Вызывает Report.PrintRemoveThinFacesReport()
```

<a id="sym-1276946"></a>

## UE::CADKernel::FTopomaker::InitFaces

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Topomaker.h, строка 172 · prototype

```
void UE::CADKernel::FTopomaker::InitFaces()
```

[Разбор связанной реализации](symbols-1276.md#sym-1275532)

Комментарий исходника

```
Call by constructor.
For each shell, add their faces into Faces array, complete the metadata and set the states for the joining process
```

<a id="sym-1276947"></a>

## UE::CADKernel::FTopomaker::EmptyShells

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Topomaker.h, строка 174 · prototype

```
void UE::CADKernel::FTopomaker::EmptyShells()
```

[Разбор связанной реализации](symbols-1276.md#sym-1275533)

<a id="sym-1276948"></a>

## UE::CADKernel::FTopomaker::RemoveEmptyShells

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Topomaker.h, строка 176 · prototype

```
void UE::CADKernel::FTopomaker::RemoveEmptyShells()
```

[Разбор связанной реализации](symbols-1276.md#sym-1275550)

<a id="sym-1276949"></a>

## UE::CADKernel::FTopomaker::RemoveDuplicatedFaces

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Topomaker.h, строка 178 · prototype

```
void UE::CADKernel::FTopomaker::RemoveDuplicatedFaces()
```

[Разбор связанной реализации](symbols-1276.md#sym-1275552)

<a id="sym-1276950"></a>

## UE::CADKernel::FTopomaker::GetVertices

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Topomaker.h, строка 183 · prototype

```
void UE::CADKernel::FTopomaker::GetVertices(TArray<FTopologicalVertex * > & Vertices)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275535)

Комментарий исходника

```
Return an array of active vertices.
```

<a id="sym-1276951"></a>

## UE::CADKernel::FTopomaker::GetBorderVertices

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Topomaker.h, строка 188 · prototype

```
void UE::CADKernel::FTopomaker::GetBorderVertices(TArray<FTopologicalVertex * > & BorderVertices)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275536)

Комментарий исходника

```
Return an array of active border vertices.
```

<a id="sym-1276952"></a>

## UE::CADKernel::FTopomaker::CheckSelfConnectedEdge

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Topomaker.h, строка 190 · prototype

```
void UE::CADKernel::FTopomaker::CheckSelfConnectedEdge(double MaxLengthOfDegeneratedEdge,TArray<FTopologicalVertex * > & OutBorderVertices)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275545)

<a id="sym-1276953"></a>

## UE::CADKernel::FTopomaker::RemoveIsolatedEdges

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Topomaker.h, строка 191 · prototype

```
void UE::CADKernel::FTopomaker::RemoveIsolatedEdges()
```

[Разбор связанной реализации](symbols-1276.md#sym-1275538)

<a id="sym-1276954"></a>

## UE::CADKernel::FTopomaker::SetSelfConnectedEdgeDegenerated

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Topomaker.h, строка 193 · prototype

```
void UE::CADKernel::FTopomaker::SetSelfConnectedEdgeDegenerated(TArray<FTopologicalVertex * > & Vertices)
```

[Разбор связанной реализации](symbols-1276.md#sym-1275544)

<a id="sym-1276955"></a>

## UE::CADKernel::FTopomaker::MergeUnconnectedSuccessiveEdges

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Topomaker.h, строка 212 · prototype

```
void UE::CADKernel::FTopomaker::MergeUnconnectedSuccessiveEdges()
```

[Разбор связанной реализации](symbols-1276.md#sym-1275537)

Комментарий исходника

```
For each loop of each surface, check if successive edges are unconnected and if their common vertices are connected only to them (UV vs CV: vertex connected to many faces ).
These edges must be tangent together.
These edges are merged into one edge.
E.g. :
Face A has 3 successive unconnected edges. If these 3 edges are merged to give only one edge, the new edge could be linked to its parallel edge of Face B

 CV: Connected vertex i.e. linked to different faces


             \                          Face A                                   |    Face C
              \                                                                  |
   Face E     CV ------------------ UV -------------------- UV ---------------- CV --------------------
              CV -------------------------------------------------------------- CV --------------------
              /                         Face B                                   |    Face D
             /                                                                   |
```

<a id="sym-1276956"></a>

## UE::CADKernel::FTopomaker::SetToProcessMarkerOfFaces

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Topomaker.h, строка 214 · prototype

```
void UE::CADKernel::FTopomaker::SetToProcessMarkerOfFaces()
```

[Разбор связанной реализации](symbols-1276.md#sym-1275553)

<a id="sym-1276957"></a>

## UE::CADKernel::FTopomaker::ResetMarkersOfFaces

Source/Runtime/Datasmith/CADKernel/Base/Public/Topo/Topomaker.h, строка 215 · prototype

```
void UE::CADKernel::FTopomaker::ResetMarkersOfFaces()
```

[Разбор связанной реализации](symbols-1276.md#sym-1275554)

<a id="sym-1276958"></a>

## UE::CADKernel::TCache::TCache

Source/Runtime/Datasmith/CADKernel/Base/Public/Utils/Cache.h, строка 18 · function

```
UE::CADKernel::TCache::TCache()
```

AST · строки 18–22

```
19 Инициализирует — : Value() , bReady(false)
21 Пустое тело функции.
```

<a id="sym-1276959"></a>

## UE::CADKernel::TCache::TCache

Source/Runtime/Datasmith/CADKernel/Base/Public/Utils/Cache.h, строка 25 · function

```
UE::CADKernel::TCache::TCache(InArgTypes &&...Args)
```

AST · строки 25–29

```
26 Инициализирует — : Value(Forward<InArgTypes>(Args)...) , bReady(true)
28 Пустое тело функции.
```

<a id="sym-1276960"></a>

## UE::CADKernel::operator <<

Source/Runtime/Datasmith/CADKernel/Base/Public/Utils/Cache.h, строка 31 · function

```
FArchive & UE::CADKernel::operator <<(FArchive & Ar,TCache<ObjectType> & Cache)
```

Границы Ctags · строки 31–36

```
33 Операция — Ar << Cache.Value
34 Операция — Ar << Cache.bReady
35 Возвращает Ar
```

<a id="sym-1276961"></a>

## UE::CADKernel::TCache::Set

Source/Runtime/Datasmith/CADKernel/Base/Public/Utils/Cache.h, строка 38 · function

```
void UE::CADKernel::TCache::Set(const ObjectType & NewValue)
```

AST · строки 38–42

```
40 Записывает в Value значение NewValue
41 Записывает в bReady значение true
```

<a id="sym-1276962"></a>

## UE::CADKernel::TCache::Set

Source/Runtime/Datasmith/CADKernel/Base/Public/Utils/Cache.h, строка 45 · function

```
void UE::CADKernel::TCache::Set(InArgTypes &&...Args)
```

AST · строки 45–49

```
47 Вызывает Value.Set(Forward<InArgTypes>(Args)...)
48 Записывает в bReady значение true
```

<a id="sym-1276963"></a>

## UE::CADKernel::TCache::operator =

Source/Runtime/Datasmith/CADKernel/Base/Public/Utils/Cache.h, строка 51 · function

```
void UE::CADKernel::TCache::operator =(const ObjectType & NewValue)
```

AST · строки 51–55

```
53 Записывает в Value значение NewValue
54 Записывает в bReady значение true
```

<a id="sym-1276964"></a>

## UE::CADKernel::TCache::operator +=

Source/Runtime/Datasmith/CADKernel/Base/Public/Utils/Cache.h, строка 57 · function

```
void UE::CADKernel::TCache::operator +=(const ObjectType & NewValue)
```

AST · строки 57–61

```
59 Вызывает ensureCADKernel(bReady)
60 Обновляет Value операцией += с NewValue
```

<a id="sym-1276965"></a>

## UE::CADKernel::TCache::operator ->

Source/Runtime/Datasmith/CADKernel/Base/Public/Utils/Cache.h, строка 63 · function

```
ObjectType * UE::CADKernel::TCache::operator ->()
```

Применяет унарный оператор & к Value и возвращает результат.

AST · строки 63–66

```
65 Возвращает &Value
```

<a id="sym-1276966"></a>

## UE::CADKernel::TCache::operator ObjectType&

Source/Runtime/Datasmith/CADKernel/Base/Public/Utils/Cache.h, строка 68 · function

```
UE::CADKernel::TCache::operator ObjectType&()
```

Границы Ctags · строки 68–71

```
70 Возвращает Value
```

<a id="sym-1276967"></a>

## UE::CADKernel::TCache::operator *

Source/Runtime/Datasmith/CADKernel/Base/Public/Utils/Cache.h, строка 73 · function

```
const ObjectType & UE::CADKernel::TCache::operator *() const
```

Границы Ctags · строки 73–76

```
75 Возвращает Value
```

<a id="sym-1276968"></a>

## UE::CADKernel::TCache::SetReady

Source/Runtime/Datasmith/CADKernel/Base/Public/Utils/Cache.h, строка 78 · function

```
void UE::CADKernel::TCache::SetReady()
```

Выполняет присваивание bReady из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 78–81

```
80 Записывает в bReady значение true
```

<a id="sym-1276969"></a>

## UE::CADKernel::TCache::IsValid

Source/Runtime/Datasmith/CADKernel/Base/Public/Utils/Cache.h, строка 83 · function

```
bool UE::CADKernel::TCache::IsValid() const
```

AST · строки 83–86

```
85 Возвращает bReady
```

<a id="sym-1276970"></a>

## UE::CADKernel::TCache::Empty

Source/Runtime/Datasmith/CADKernel/Base/Public/Utils/Cache.h, строка 88 · function

```
void UE::CADKernel::TCache::Empty()
```

Выполняет присваивание bReady из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 88–91

```
90 Записывает в bReady значение false
```

<a id="sym-1276971"></a>

## UE::CADKernel::FIndexOfCoordinateFinder::FIndexOfCoordinateFinder

Source/Runtime/Datasmith/CADKernel/Base/Public/Utils/IndexOfCoordinateFinder.h, строка 24 · function

```
UE::CADKernel::FIndexOfCoordinateFinder::FIndexOfCoordinateFinder(const TArray<double> & InPolylineCoordinates)
```

AST · строки 24–27

```
25 Инициализирует — : Coordinates(InPolylineCoordinates)
26 Пустое тело функции.
```

<a id="sym-1276972"></a>

## UE::CADKernel::FIndexOfCoordinateFinder::Find

Source/Runtime/Datasmith/CADKernel/Base/Public/Utils/IndexOfCoordinateFinder.h, строка 29 · prototype

```
int32 UE::CADKernel::FIndexOfCoordinateFinder::Find(const double InCoordinate)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1276973"></a>

## UE::CADKernel::FLinearFinder::FLinearFinder

Source/Runtime/Datasmith/CADKernel/Base/Public/Utils/IndexOfCoordinateFinder.h, строка 37 · function

```
UE::CADKernel::FLinearFinder::FLinearFinder(const TArray<double> & InPolylineCoordinates,int32 & InOutIndex)
```

AST · строки 37–41

```
38 Инициализирует — : FIndexOfCoordinateFinder(InPolylineCoordinates) , Index(InOutIndex)
40 Пустое тело функции.
```

<a id="sym-1276974"></a>

## UE::CADKernel::FLinearFinder::Find

Source/Runtime/Datasmith/CADKernel/Base/Public/Utils/IndexOfCoordinateFinder.h, строка 43 · function

```
int32 UE::CADKernel::FLinearFinder::Find(const double InCoordinate)
```

AST · строки 43–81

```
45 Если ((Coordinates.Num() < 3) || (InCoordinate < Coordinates[0]))
47   Записывает в Index значение 0
48   Возвращает Index
51 Если (InCoordinate > Coordinates.Last())
53   Записывает в Index значение Coordinates.Num() - 2
54   Возвращает Index
57 Если (InCoordinate < Coordinates[Index])
60   Цикл с условием — while (Index > 0)
62     Операция — --Index
63     Если (InCoordinate + DOUBLE_SMALL_NUMBER >= Coordinates[Index])
65       Возвращает Index
68   Возвращает Index
72 Цикл — for (; Index < Coordinates.Num() - 2; ++Index)
74   Если (InCoordinate <= Coordinates[Index + 1])
76     Возвращает Index
79 Записывает в Index значение Coordinates.Num() - 2
80 Возвращает Index
```

<a id="sym-1276975"></a>

## UE::CADKernel::FDichotomyFinder::FDichotomyFinder

Source/Runtime/Datasmith/CADKernel/Base/Public/Utils/IndexOfCoordinateFinder.h, строка 88 · function

```
UE::CADKernel::FDichotomyFinder::FDichotomyFinder(const TArray<double> & InPolylineCoordinates)
```

AST · строки 88–93

```
89 Инициализирует — : FIndexOfCoordinateFinder(InPolylineCoordinates) , StartLower(0) , StartUpper(InPolylineCoordinates.Num() - 2)
92 Пустое тело функции.
```

<a id="sym-1276976"></a>

## UE::CADKernel::FDichotomyFinder::FDichotomyFinder

Source/Runtime/Datasmith/CADKernel/Base/Public/Utils/IndexOfCoordinateFinder.h, строка 95 · function

```
UE::CADKernel::FDichotomyFinder::FDichotomyFinder(const TArray<double> & InPolylineCoordinates,int32 InStartLowerBound,int32 InStartUpperBound)
```

AST · строки 95–100

```
96 Инициализирует — : FIndexOfCoordinateFinder(InPolylineCoordinates) , StartLower(InStartLowerBound) , StartUpper(InStartUpperBound)
99 Пустое тело функции.
```

<a id="sym-1276977"></a>

## UE::CADKernel::FDichotomyFinder::Find

Source/Runtime/Datasmith/CADKernel/Base/Public/Utils/IndexOfCoordinateFinder.h, строка 105 · function

```
int32 UE::CADKernel::FDichotomyFinder::Find(const double InCoordinate)
```

AST · строки 105–144

```
107 Если (StartUpper < 0)
109   Записывает в StartUpper значение Coordinates.Num() - 2
112 Если ((StartUpper - StartLower < 1) || (InCoordinate < Coordinates[StartLower + 1]))
114   Возвращает StartLower
117 Если (InCoordinate > Coordinates[StartUpper])
119   Записывает в StartLower значение StartUpper
120   Возвращает StartUpper
123 Объявляет — int32 LowerBound = StartLower;
124 Объявляет — int32 UpperBound = StartUpper;
126 Цикл с условием — while (LowerBound <= UpperBound)
128   Объявляет — int32 Center = (LowerBound + UpperBound) >> 1;
129   Если (InCoordinate >= Coordinates[Center] && InCoordinate <= Coordinates[Center + 1])
131     Записывает в StartLower значение Center
132     Возвращает Center
134   Иначе
134     Если (InCoordinate < Coordinates[Center])
136       Записывает в UpperBound значение Center
138     Иначе
140       Записывает в LowerBound значение Center + 1
143 Возвращает StartUpper
```

<a id="sym-1276978"></a>

## UE::CADKernel::Utils::ToString

Source/Runtime/Datasmith/CADKernel/Base/Public/Utils/StringUtil.h, строка 20 · function

```
std::string UE::CADKernel::Utils::ToString(const TCHAR * WideString)
```

Возвращает результат TCHAR_TO_UTF8 с аргументами WideString. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает TCHAR_TO_UTF8(WideString)
```

<a id="sym-1276979"></a>

## UE::CADKernel::Utils::ToString

Source/Runtime/Datasmith/CADKernel/Base/Public/Utils/StringUtil.h, строка 26 · function

```
std::string UE::CADKernel::Utils::ToString(const ValueType & v)
```

AST · строки 26–31

```
28 Объявляет — std::stringstream stream;
29 Операция — stream << v
30 Возвращает stream.str()
```

<a id="sym-1276980"></a>

## UE::CADKernel::Utils::ToString

Source/Runtime/Datasmith/CADKernel/Base/Public/Utils/StringUtil.h, строка 33 · function

```
std::string UE::CADKernel::Utils::ToString(const FVector & p)
```

AST · строки 33–38

```
35 Объявляет — std::string Message = "dm.FVector(";
36 Обновляет Message операцией += с Utils::ToString(p.X) + "," + Utils::ToString(p.Y) + "," + Utils::ToString(p.Z) + ")"
37 Возвращает Message
```

<a id="sym-1276981"></a>

## UE::CADKernel::Utils::ToFString

Source/Runtime/Datasmith/CADKernel/Base/Public/Utils/StringUtil.h, строка 40 · function

```
FString UE::CADKernel::Utils::ToFString(const char * Text)
```

Возвращает результат UTF8_TO_TCHAR с аргументами Text. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает UTF8_TO_TCHAR(Text)
```

<a id="sym-1276982"></a>

## UE::CADKernel::Utils::ToFString

Source/Runtime/Datasmith/CADKernel/Base/Public/Utils/StringUtil.h, строка 45 · function

```
FString UE::CADKernel::Utils::ToFString(const double & Value)
```

AST · строки 45–48

```
47 Возвращает FString::Printf(TEXT("%f"), Value)
```

<a id="sym-1276983"></a>

## UE::CADKernel::Utils::ToFString

Source/Runtime/Datasmith/CADKernel/Base/Public/Utils/StringUtil.h, строка 50 · function

```
FString UE::CADKernel::Utils::ToFString(const int32 & Value)
```

AST · строки 50–53

```
52 Возвращает FString::Printf(TEXT("%d"), Value)
```

<a id="sym-1276984"></a>

## UE::CADKernel::Utils::ToFString

Source/Runtime/Datasmith/CADKernel/Base/Public/Utils/StringUtil.h, строка 55 · function

```
FString UE::CADKernel::Utils::ToFString(const uint32 & Value)
```

AST · строки 55–58

```
57 Возвращает FString::Printf(TEXT("%u"), Value)
```

<a id="sym-1276985"></a>

## UE::CADKernel::Utils::ToFString

Source/Runtime/Datasmith/CADKernel/Base/Public/Utils/StringUtil.h, строка 60 · function

```
FString UE::CADKernel::Utils::ToFString(const bool & Value)
```

AST · строки 60–63

```
62 Возвращает FString::Printf(TEXT("%d"), Value)
```

<a id="sym-1276986"></a>

## UE::CADKernel::Utils::ToFString

Source/Runtime/Datasmith/CADKernel/Base/Public/Utils/StringUtil.h, строка 65 · function

```
FString UE::CADKernel::Utils::ToFString(const FVector & p)
```

AST · строки 65–68

```
67 Возвращает FString::Printf(TEXT("dm.FVector(%f, %f, %f)"), p.X, p.Y, p.Z)
```

<a id="sym-1276987"></a>

## UE::CADKernel::Utils::Explode

Source/Runtime/Datasmith/CADKernel/Base/Public/Utils/StringUtil.h, строка 70 · prototype

```
void UE::CADKernel::Utils::Explode(const FString & FullString,const TCHAR * Separator,TArray<FString> & StringArray)
```

Реализация для этой записи пока не установлена.

<a id="sym-1276988"></a>

## UE::CADKernel::Utils::EscapeBackSlashes

Source/Runtime/Datasmith/CADKernel/Base/Public/Utils/StringUtil.h, строка 72 · function

```
FString UE::CADKernel::Utils::EscapeBackSlashes(const FString & InputString)
```

AST · строки 72–84

```
74 Объявляет — FString ret;
75 Вызывает ret.Reserve(InputString.Len())
76 Перебор — for (TCHAR Char : InputString)
78   Если (Char == TEXT('\\'))
79     Вызывает ret.AppendChar(TEXT('\\'))
81   Вызывает ret.AppendChar(Char)
83 Возвращает ret
```

<a id="sym-1276989"></a>

## UE::CADKernel::Utils::RemoveUnwantedChar

Source/Runtime/Datasmith/CADKernel/Base/Public/Utils/StringUtil.h, строка 86 · function

```
void UE::CADKernel::Utils::RemoveUnwantedChar(FString & String,const TCHAR UnwantedChar)
```

AST · строки 86–98

```
88 Объявляет — FString NewString;
89 Вызывает NewString.Reserve(String.Len())
90 Перебор — for (const TCHAR& Char : String)
92   Если (Char != UnwantedChar)
94     Вызывает NewString.AppendChar(Char)
97 Вызывает Move(String, NewString)
```

<a id="sym-1276990"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Datasmith/CADKernel/Editor/Private/CADKernelRetessellateAction.cpp, строка 25 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogCADKernelRetessellation,Log,All) const
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1276991"></a>

## UE::CADKernel::FRetessellationUtils::ConfirmAndUpdateTessellation

Source/Runtime/Datasmith/CADKernel/Editor/Private/CADKernelRetessellateAction.cpp, строка 43 · function

```
bool UE::CADKernel::FRetessellationUtils::ConfirmAndUpdateTessellation(FCADKernelRetessellationSettings & Settings)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 43–46

```
45 Возвращает false
```

<a id="sym-1276992"></a>

## UE::CADKernel::FRetessellationUtils::GetParametricSurfaceData

Source/Runtime/Datasmith/CADKernel/Editor/Private/CADKernelRetessellateAction.cpp, строка 48 · function

```
UParametricSurfaceData * UE::CADKernel::FRetessellationUtils::GetParametricSurfaceData(UStaticMesh * StaticMesh)
```

AST · строки 48–58

```
50 Объявляет — UParametricSurfaceData* ParametricSurfaceData = nullptr;
52 Если (IInterface_AssetUserData* AssetUserData = Cast<IInterface_AssetUserData>(StaticMesh))
54   Записывает в ParametricSurfaceData значение AssetUserData->GetAssetUserData<UParametricSurfaceData>()
57 Возвращает ParametricSurfaceData
```

<a id="sym-1276993"></a>

## UE::CADKernel::FRetessellationUtils::Retessellate

Source/Runtime/Datasmith/CADKernel/Editor/Private/CADKernelRetessellateAction.cpp, строка 60 · function

```
bool UE::CADKernel::FRetessellationUtils::Retessellate(UStaticMesh & StaticMesh,const FLegacyParametricSurfaceData * LegacyData=nullptr)
```

AST · строки 60–85

```
62 Объявляет — IInterface_AssetUserData* AssetUserData = Cast<IInterface_AssetUserData>(&StaticMesh);
63 Если (!ensure(AssetUserData))
65   Возвращает false
68 Объявляет — UParametricSurfaceData* ParametricSurfaceData = LegacyData ? LegacyData->ToCADKernel() : GetParametricSurfaceData(&StaticMesh);
69 Если (!ensure(ParametricSurfaceData))
71   Возвращает false
74 Если (GCADKernelRetessellation)
77   Если (LegacyData)
79     Вызывает ParametricSurfaceData->Rename(nullptr, &StaticMesh, REN_DontCreateRedirectors | REN_NonTransactional)
80     Вызывает AssetUserData->AddAssetUserData(ParametricSurfaceData)
84 Возвращает GCADKernelRetessellation
```

<a id="sym-1276994"></a>

## UE::CADKernel::FRetessellationUtils::FinalizeChanges

Source/Runtime/Datasmith/CADKernel/Editor/Private/CADKernelRetessellateAction.cpp, строка 88 · function

```
void UE::CADKernel::FRetessellationUtils::FinalizeChanges(UStaticMesh * StaticMesh)
```

AST · строки 88–99

```
90 Вызывает StaticMesh->PostEditChange()
91 Вызывает StaticMesh->MarkPackageDirty()
94 Объявляет — TSharedPtr<IToolkit> EditingToolkit = FToolkitManager::Get().FindEditorForAsset(StaticMesh);
95 Если (IStaticMeshEditor* StaticMeshEditorInUse = StaticCastSharedPtr<IStaticMeshEditor>(EditingToolkit).Get())
97   Вызывает StaticMeshEditorInUse->RefreshTool()
```

<a id="sym-1276995"></a>

## FCADKernelRetessellateAction::CanRetessellate

Source/Runtime/Datasmith/CADKernel/Editor/Private/CADKernelRetessellateAction.cpp, строка 104 · function

```
bool FCADKernelRetessellateAction::CanRetessellate(UStaticMesh * StaticMesh)
```

AST · строки 104–108

```
106 Объявляет — using namespace UE::CADKernel;
107 Возвращает FRetessellationUtils::GetParametricSurfaceData(StaticMesh) != nullptr
```

<a id="sym-1276996"></a>

## FCADKernelRetessellateAction::RetessellateArray

Source/Runtime/Datasmith/CADKernel/Editor/Private/CADKernelRetessellateAction.cpp, строка 110 · function

```
bool FCADKernelRetessellateAction::RetessellateArray(const TArray<UStaticMesh * > & StaticMeshes)
```

AST · строки 110–115

```
112 Объявляет — using namespace UE::CADKernel;
114 Возвращает false
```

<a id="sym-1276997"></a>

## FCADKernelRetessellateAction::RetessellateArray

Source/Runtime/Datasmith/CADKernel/Editor/Private/CADKernelRetessellateAction.cpp, строка 117 · function

```
bool FCADKernelRetessellateAction::RetessellateArray(const TArray<FAssetData> & Assets)
```

AST · строки 117–131

```
119 Объявляет — TArray<UStaticMesh*> StaticMeshes;
120 Вызывает StaticMeshes.Reserve(Assets.Num())
122 Перебор — for (const FAssetData& AssetData : Assets)
124   Если (UStaticMesh* StaticMesh = Cast<UStaticMesh>(AssetData.GetAsset()))
126     Вызывает StaticMeshes.Add(StaticMesh)
130 Возвращает RetessellateArray(StaticMeshes)
```

<a id="sym-1276998"></a>

## FCADKernelRetessellateAction::RetessellateArray

Source/Runtime/Datasmith/CADKernel/Editor/Private/CADKernelRetessellateAction.cpp, строка 133 · function

```
bool FCADKernelRetessellateAction::RetessellateArray(const TArray<AStaticMeshActor * > & StaticMeshActors)
```

AST · строки 133–153

```
135 Объявляет — TSet<UStaticMesh*> StaticMeshes;
136 Вызывает StaticMeshes.Reserve(StaticMeshActors.Num())
138 Перебор — for (AStaticMeshActor* StaticMeshActor : StaticMeshActors)
140   Если (StaticMeshActor)
142     Если (UStaticMeshComponent* MeshComponent = StaticMeshActor->GetStaticMeshComponent())
144       Если (UStaticMesh* StaticMesh = MeshComponent->GetStaticMesh())
146         Вызывает StaticMeshes.Add(StaticMesh)
152 Возвращает RetessellateArray(StaticMeshes.Array())
```

<a id="sym-1276999"></a>

## FCADKernelRetessellateAction::RetessellateLegacy

Source/Runtime/Datasmith/CADKernel/Editor/Private/CADKernelRetessellateAction.cpp, строка 155 · function

```
bool FCADKernelRetessellateAction::RetessellateLegacy(UStaticMesh & StaticMesh,FArchive & Ar)
```

AST · строки 155–165

```
157 Объявляет — using namespace UE::CADKernel;
159 Вызывает ensure(Ar.IsLoading())
161 Объявляет — FLegacyParametricSurfaceData LegacyParametricSurfaceData;
162 Вызывает LegacyParametricSurfaceData.Serialize(Ar)
164 Возвращает FRetessellationUtils::Retessellate(StaticMesh, &LegacyParametricSurfaceData)
```

<a id="sym-1277000"></a>

## MenuExtension_CADKernel_StaticMesh::ExecuteRetessellation

Source/Runtime/Datasmith/CADKernel/Editor/Private/CADKernelRetessellateAction.cpp, строка 174 · function

```
void MenuExtension_CADKernel_StaticMesh::ExecuteRetessellation(const FToolMenuContext & MenuContext)
```

AST · строки 174–178

```
176 Объявляет — const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(MenuContext);
177 Вызывает FCADKernelRetessellateAction::RetessellateArray(CBContext->LoadSelectedObjects<UStaticMesh>())
```

