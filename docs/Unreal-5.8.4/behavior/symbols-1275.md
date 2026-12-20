# Записи 1274001–1275000

[По модулям](README.md) · [Предыдущий том](symbols-1274.md) · [Следующий том](symbols-1276.md)

<a id="sym-1274001"></a>

## UE::CADKernel::FCylinderSurface::FCylinderSurface

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/CylinderSurface.h, строка 33 · prototype

```
UE::CADKernel::FCylinderSurface::FCylinderSurface()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1274002"></a>

## UE::CADKernel::FCylinderSurface::ComputeMinToleranceIso

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/CylinderSurface.h, строка 35 · function

```
void UE::CADKernel::FCylinderSurface::ComputeMinToleranceIso()
```

AST · строки 35–49

```
37 Объявляет — FVector Origin = Matrix.Multiply(FVector::ZeroVector);
39 Объявляет — FVector Point2DU{ 1 , 0, 0 };
40 Объявляет — double ToleranceU = Tolerance3D / Radius;
42 Объявляет — double ScaleU = ComputeScaleAlongAxis(Point2DU, Matrix, Origin);
43 Обновляет ToleranceU операцией /= с ScaleU
45 Объявляет — FVector Point2DV{ 0, 1, 0 };
46 Объявляет — double ToleranceV = Tolerance3D / ComputeScaleAlongAxis(Point2DV, Matrix, Origin);
48 Вызывает MinToleranceIso.Set(ToleranceU, ToleranceV)
```

<a id="sym-1274003"></a>

## UE::CADKernel::FCylinderSurface::Serialize

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/CylinderSurface.h, строка 53 · function

```
void UE::CADKernel::FCylinderSurface::Serialize(FCADKernelArchive & Ar)
```

AST · строки 53–58

```
55 Вызывает FSurface::Serialize(Ar)
56 Операция — Ar << Matrix
57 Операция — Ar << Radius
```

<a id="sym-1274004"></a>

## UE::CADKernel::FCylinderSurface::ApplyMatrix

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/CylinderSurface.h, строка 60 · prototype

```
TSharedPtr<FEntityGeom> UE::CADKernel::FCylinderSurface::ApplyMatrix(const FMatrixH & InMatrix) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273997)

<a id="sym-1274005"></a>

## UE::CADKernel::FCylinderSurface::GetInfo

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/CylinderSurface.h, строка 63 · prototype

```
FInfoEntity & UE::CADKernel::FCylinderSurface::GetInfo(FInfoEntity &) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273998)

<a id="sym-1274006"></a>

## UE::CADKernel::FCylinderSurface::GetSurfaceType

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/CylinderSurface.h, строка 66 · function

```
ESurface UE::CADKernel::FCylinderSurface::GetSurfaceType() const
```

AST · строки 66–69

```
68 Возвращает ESurface::Cylinder
```

<a id="sym-1274007"></a>

## UE::CADKernel::FCylinderSurface::InitBoundary

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/CylinderSurface.h, строка 71 · prototype

```
void UE::CADKernel::FCylinderSurface::InitBoundary()
```

[Разбор связанной реализации](symbols-1274.md#sym-1273995)

<a id="sym-1274008"></a>

## UE::CADKernel::FCylinderSurface::EvaluatePoint

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/CylinderSurface.h, строка 73 · prototype

```
void UE::CADKernel::FCylinderSurface::EvaluatePoint(const FVector2d & InSurfacicCoordinate,FSurfacicPoint & OutPoint3D,int32 InDerivativeOrder=0) const
```

[Разбор связанной реализации](symbols-1274.md#sym-1273996)

<a id="sym-1274009"></a>

## UE::CADKernel::FCylinderSurface::Presample

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/CylinderSurface.h, строка 75 · function

```
void UE::CADKernel::FCylinderSurface::Presample(const FSurfacicBoundary & InBoundaries,FCoordinateGrid & OutCoordinates)
```

AST · строки 75–83

```
77 Вызывает PresampleIsoCircle(InBoundaries, OutCoordinates, EIso::IsoU)
79 Вызывает OutCoordinates[EIso::IsoV].Empty(3)
80 Вызывает OutCoordinates[EIso::IsoV].Add(InBoundaries[EIso::IsoV].Min)
81 Вызывает OutCoordinates[EIso::IsoV].Add((InBoundaries[EIso::IsoV].Max + InBoundaries[EIso::IsoV].Min) / 2.0)
82 Вызывает OutCoordinates[EIso::IsoV].Add(InBoundaries[EIso::IsoV].Max)
```

<a id="sym-1274010"></a>

## UE::CADKernel::FNURBSSurface::ApplyMatrix

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/NURBSSurface.cpp, строка 11 · function

```
TSharedPtr<FEntityGeom> UE::CADKernel::FNURBSSurface::ApplyMatrix(const FMatrixH & InMatrix) const
```

AST · строки 11–22

```
13 Объявляет — TArray<FVector> TransformedPoles;
14 Вызывает TransformedPoles.Reserve(Poles.Num())
16 Перебор — for (const FVector& Pole : Poles)
18   Вызывает TransformedPoles.Emplace(InMatrix.Multiply(Pole))
21 Возвращает FEntity::MakeShared<FNURBSSurface>(Tolerance3D, PoleUCount, PoleVCount, UDegree, VDegree, UNodalVector, VNodalVector, TransformedPoles, Weights)
```

<a id="sym-1274011"></a>

## UE::CADKernel::FNURBSSurface::GetInfo

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/NURBSSurface.cpp, строка 25 · function

```
FInfoEntity & UE::CADKernel::FNURBSSurface::GetInfo(FInfoEntity & Info) const
```

Границы Ctags · строки 25–35

```
27 Возвращает FSurface::GetInfo(Info) .Add(TEXT("Degre"), UDegree, VDegree) .Add(TEXT("Is Rational"), bIsRational) .Add(TEXT("Poles Num"), PoleUCount, PoleVCount) .Add(TEXT("Nodal Vector U"), UNodalVector) .Add(TEXT("Nodal Vector V"), VNodalVector) .Add(TEXT("Poles"), Poles) .Add(TEXT("Weights"), Weights)
```

<a id="sym-1274012"></a>

## UE::CADKernel::FNURBSSurface::Finalize

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/NURBSSurface.cpp, строка 38 · function

```
void UE::CADKernel::FNURBSSurface::Finalize()
```

AST · строки 38–96

```
40 Если (bIsRational && Weights.IsEmpty())
42   Записывает в bIsRational значение false
45 Если (bIsRational)
47   Объявляет — const double FirstWeigth = Weights[0];
49   Объявляет — bool bIsReallyRational = false;
50   Перебор — for (const double& Weight : Weights)
52     Если (!FMath::IsNearlyEqual(Weight, FirstWeigth))
54       Записывает в bIsReallyRational значение true
55       Выходит из ближайшего цикла или switch — break;
59   Если (!bIsReallyRational)
61     Если (!FMath::IsNearlyEqual(1., FirstWeigth))
63       Перебор — for (FVector& Pole : Poles)
65         Обновляет Pole операцией /= с FirstWeigth
68     Записывает в bIsRational значение false
72 Если (bIsRational)
74   Вызывает HomogeneousPoles.SetNum(Poles.Num() * 4)
75   Цикл — for (int32 Index = 0, Jndex = 0; Index < Poles.Num(); Index++)
77     Записывает в HomogeneousPoles[Jndex++] значение Poles[Index].X * Weights[Index]
78     Записывает в HomogeneousPoles[Jndex++] значение Poles[Index].Y * Weights[Index]
79     Записывает в HomogeneousPoles[Jndex++] значение Poles[Index].Z * Weights[Index]
80     Записывает в HomogeneousPoles[Jndex++] значение Weights[Index]
83 Иначе
85   Вызывает HomogeneousPoles.SetNum(Poles.Num() * 3)
86   Вызывает memcpy(HomogeneousPoles.GetData(), Poles.GetData(), sizeof(FVector) * Poles.Num())
89 Объявляет — double UMin = UNodalVector[UDegree];
90 Объявляет — double UMax = UNodalVector[UNodalVector.Num() - 1 - UDegree];
91 Объявляет — double VMin = VNodalVector[VDegree];
92 Объявляет — double VMax = VNodalVector[VNodalVector.Num() - 1 - VDegree];
94 Вызывает Boundary.Set(UMin, UMax, VMin, VMax)
95 Вызывает ComputeMinToleranceIso()
```

<a id="sym-1274013"></a>

## UE::CADKernel::FNURBSSurface::FillNurbs

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/NURBSSurface.cpp, строка 98 · function

```
void UE::CADKernel::FNURBSSurface::FillNurbs(FNurbsSurfaceHomogeneousData & NurbsData)
```

AST · строки 98–139

```
100 Записывает в bIsRational значение NurbsData.bIsRational
102 Записывает в PoleUCount значение NurbsData.PoleUCount
103 Записывает в PoleVCount значение NurbsData.PoleVCount
105 Записывает в UDegree значение NurbsData.UDegree
106 Записывает в VDegree значение NurbsData.VDegree
108 Вызывает Swap(UNodalVector, NurbsData.UNodalVector)
109 Вызывает Swap(VNodalVector, NurbsData.VNodalVector)
111 Объявляет — int32 PoleCount = PoleUCount * PoleVCount;
112 Вызывает Poles.Reserve(PoleCount)
114 Объявляет — const int32 Dimension = bIsRational ? 4 : 3;
115 Объявляет — const int32 UOffSet = Dimension * PoleVCount;
116 Объявляет — const double* HomogeneousPolesPtr = NurbsData.HomogeneousPoles.GetData();
117 Цикл — for (int32 Vndex = 0, VOffset = 0; Vndex < PoleVCount; ++Vndex, VOffset += Dimension)
119   Объявляет — const double* RawPolesPtr = HomogeneousPolesPtr + VOffset;
120   Цикл — for (int32 Undex = 0; Undex < PoleUCount; ++Undex, RawPolesPtr += UOffSet)
122     Вызывает Poles.Emplace(RawPolesPtr[0], RawPolesPtr[1], RawPolesPtr[2])
126 Если (bIsRational)
128   Вызывает Weights.Reserve(PoleCount)
129   Цикл — for (int32 Vndex = 3, VOffset = 3; Vndex < (PoleVCount * Dimension); Vndex += Dimension, VOffset += Dimension)
131     Объявляет — const double* RawPolesPtr = HomogeneousPolesPtr + VOffset;
132     Цикл — for (int32 Undex = 0; Undex < PoleUCount; ++Undex, RawPolesPtr += UOffSet)
134       Вызывает Weights.Emplace(*RawPolesPtr)
138 Вызывает Finalize()
```

<a id="sym-1274014"></a>

## UE::CADKernel::FNURBSSurface::ComputeMinToleranceIso

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/NURBSSurface.cpp, строка 141 · function

```
void UE::CADKernel::FNURBSSurface::ComputeMinToleranceIso()
```

AST · строки 141–178

```
143 Объявляет — double LengthU = 0;
144 Объявляет — double LengthV = 0;
146 Цикл — for (int32 IndexV = 0, Index = 0; IndexV < PoleVCount; IndexV++)
148   Объявляет — FAABB ControlPolygonAABB;
149   Цикл — for (int32 IndexU = 0; IndexU < PoleUCount; IndexU++, Index++)
151     Обновляет ControlPolygonAABB операцией += с Poles[Index]
153   Объявляет — double Length = ControlPolygonAABB.DiagonalLength();
154   Если (Length > LengthU)
156     Записывает в LengthU значение Length
160 Цикл — for (int32 IndexU = 0; IndexU < PoleUCount; IndexU++)
162   Объявляет — FAABB ControlPolygonAABB;
163   Цикл — for (int32 IndexV = 0, Index = IndexU; IndexV < PoleVCount; IndexV++, Index += PoleUCount)
165     Обновляет ControlPolygonAABB операцией += с Poles[Index]
167   Объявляет — double Length = ControlPolygonAABB.DiagonalLength();
168   Если (Length > LengthV)
170     Записывает в LengthV значение Length
174 Объявляет — double ToleranceU = Tolerance3D * Boundary[EIso::IsoU].Length() / LengthU * 0.1;
175 Объявляет — double ToleranceV = Tolerance3D * Boundary[EIso::IsoV].Length() / LengthV * 0.1;
177 Вызывает MinToleranceIso.Set(ToleranceU, ToleranceV)
```

<a id="sym-1274015"></a>

## UE::CADKernel::FNURBSSurface::FNURBSSurface

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/NURBSSurface.h, строка 40 · function

```
UE::CADKernel::FNURBSSurface::FNURBSSurface(const double InToleranceGeometric,int32 InPoleUCount,int32 InPoleVCount,int32 InDegreU,int32 InDegreV,const TArray<double> & InNodalVectorU,const TArray<double> & InNodalVectorV,const TArray<FVector> & InPoles)
```

AST · строки 40–52

```
41 Инициализирует — : FSurface(InToleranceGeometric) , PoleUCount(InPoleUCount) , PoleVCount(InPoleVCount) , UDegree(InDegreU) , VDegree(InDegreV) , UNodalVector(InNodalVectorU) , VNodalVector(InNodalVectorV) , Poles(InPoles) , bIsRational(false)
51 Вызывает Finalize()
```

<a id="sym-1274016"></a>

## UE::CADKernel::FNURBSSurface::FNURBSSurface

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/NURBSSurface.h, строка 59 · function

```
UE::CADKernel::FNURBSSurface::FNURBSSurface(const double InToleranceGeometric,int32 InPoleUCount,int32 InPoleVCount,int32 InDegreU,int32 InDegreV,const TArray<double> & InNodalVectorU,const TArray<double> & InNodalVectorV,const TArray<FVector> & InPoles,const TArray<double> & InWeights)
```

AST · строки 59–73

```
60 Инициализирует — : FSurface(InToleranceGeometric) , PoleUCount(InPoleUCount) , PoleVCount(InPoleVCount) , UDegree(InDegreU) , VDegree(InDegreV) , UNodalVector(InNodalVectorU) , VNodalVector(InNodalVectorV) , Weights(InWeights) , Poles(InPoles) , bIsRational(true)
71 Вызывает ComputeMinToleranceIso()
72 Вызывает Finalize()
```

<a id="sym-1274017"></a>

## UE::CADKernel::FNURBSSurface::FNURBSSurface

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/NURBSSurface.h, строка 80 · function

```
UE::CADKernel::FNURBSSurface::FNURBSSurface(const double InToleranceGeometric,FNurbsSurfaceData NurbsData)
```

AST · строки 80–94

```
81 Инициализирует — : FSurface(InToleranceGeometric) , PoleUCount(NurbsData.PoleUCount) , PoleVCount(NurbsData.PoleVCount) , UDegree(NurbsData.UDegree) , VDegree(NurbsData.VDegree) , UNodalVector(NurbsData.UNodalVector) , VNodalVector(NurbsData.VNodalVector) , Weights(NurbsData.Weights) , Poles(NurbsData.Poles) , bIsRational(true)
92 Вызывает ComputeMinToleranceIso()
93 Вызывает Finalize()
```

<a id="sym-1274018"></a>

## UE::CADKernel::FNURBSSurface::FNURBSSurface

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/NURBSSurface.h, строка 101 · function

```
UE::CADKernel::FNURBSSurface::FNURBSSurface(const double InToleranceGeometric,FNurbsSurfaceHomogeneousData NurbsData)
```

AST · строки 101–105

```
102 Инициализирует — : FSurface(InToleranceGeometric)
104 Вызывает FillNurbs(NurbsData)
```

<a id="sym-1274019"></a>

## UE::CADKernel::FNURBSSurface::FNURBSSurface

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/NURBSSurface.h, строка 107 · prototype

```
UE::CADKernel::FNURBSSurface::FNURBSSurface()
```

Явное объявление · строки 107–107

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1274020"></a>

## UE::CADKernel::FNURBSSurface::ValidateUVPoints

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/NURBSSurface.h, строка 112 · function

```
void UE::CADKernel::FNURBSSurface::ValidateUVPoints(TArray<FVector2d> & UVPoints) const
```

AST · строки 112–146

```
114 Объявляет — const double ToleranceU = GetIsoTolerance(EIso::IsoU);
115 Объявляет — const double ToleranceV = GetIsoTolerance(EIso::IsoV);
117 Объявляет — auto ValidateValue = [](double& Value, const double& Reference, const double& Tolerance) { if (FMath::IsNearlyEqual(Value, Reference, Tolerance)) { Value = Reference; return true; } return false; };
128 Перебор — for (FVector2d& UVPoint : UVPoints)
130   Перебор — for (const double& NodalValue : UNodalVector)
132     Если (ValidateValue(UVPoint.X, NodalValue, ToleranceU))
134       Выходит из ближайшего цикла или switch — break;
138   Перебор — for (const double& NodalValue : VNodalVector)
140     Если (ValidateValue(UVPoint.Y, NodalValue, ToleranceV))
142       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1274021"></a>

## UE::CADKernel::FNURBSSurface::ValidateUVPoints::__anond5276eb00102

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/NURBSSurface.h, строка 118 · function

```
UE::CADKernel::FNURBSSurface::ValidateUVPoints::__anond5276eb00102(double& Value, const double& Reference, const double& Tolerance)
```

Лямбда AST · строки 118–126

```
117 Захват лямбды — []
119 Если (FMath::IsNearlyEqual(Value, Reference, Tolerance))
121   Записывает в Value значение Reference
122   Возвращает true
125 Возвращает false
```

<a id="sym-1274022"></a>

## UE::CADKernel::FNURBSSurface::Serialize

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/NURBSSurface.h, строка 148 · function

```
void UE::CADKernel::FNURBSSurface::Serialize(FCADKernelArchive & Ar)
```

AST · строки 148–165

```
150 Вызывает FSurface::Serialize(Ar)
151 Операция — Ar << PoleUCount
152 Операция — Ar << PoleVCount
153 Операция — Ar << UDegree
154 Операция — Ar << VDegree
155 Вызывает Ar.Serialize(UNodalVector)
156 Вызывает Ar.Serialize(VNodalVector)
157 Вызывает Ar.Serialize(Weights)
158 Вызывает Ar.Serialize(Poles)
159 Операция — Ar << bIsRational
161 Если (Ar.IsLoading())
163   Вызывает Finalize()
```

<a id="sym-1274023"></a>

## UE::CADKernel::FNURBSSurface::GetSurfaceType

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/NURBSSurface.h, строка 167 · function

```
ESurface UE::CADKernel::FNURBSSurface::GetSurfaceType() const
```

AST · строки 167–170

```
169 Возвращает ESurface::Nurbs
```

<a id="sym-1274024"></a>

## UE::CADKernel::FNURBSSurface::GetInfo

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/NURBSSurface.h, строка 173 · prototype

```
FInfoEntity & UE::CADKernel::FNURBSSurface::GetInfo(FInfoEntity &) const
```

[Разбор связанной реализации](symbols-1275.md#sym-1274011)

<a id="sym-1274025"></a>

## UE::CADKernel::FNURBSSurface::GetDegree

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/NURBSSurface.h, строка 176 · function

```
const int32 UE::CADKernel::FNURBSSurface::GetDegree(EIso Iso) const
```

AST · строки 176–186

```
178 Выбор ветви — switch (Iso)
180   Ветка EIso::IsoU
181     Возвращает UDegree
182   Ветка EIso::IsoV
183   Ветка default
184     Возвращает VDegree
```

<a id="sym-1274026"></a>

## UE::CADKernel::FNURBSSurface::GetPoleCount

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/NURBSSurface.h, строка 188 · function

```
const int32 UE::CADKernel::FNURBSSurface::GetPoleCount(EIso Iso) const
```

AST · строки 188–198

```
190 Выбор ветви — switch (Iso)
192   Ветка EIso::IsoU
193     Возвращает PoleUCount
194   Ветка EIso::IsoV
195   Ветка default
196     Возвращает PoleVCount
```

<a id="sym-1274027"></a>

## UE::CADKernel::FNURBSSurface::GetPoles

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/NURBSSurface.h, строка 200 · function

```
const TArray<FVector> & UE::CADKernel::FNURBSSurface::GetPoles() const
```

Границы Ctags · строки 200–203

```
202 Возвращает Poles
```

<a id="sym-1274028"></a>

## UE::CADKernel::FNURBSSurface::GetWeights

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/NURBSSurface.h, строка 205 · function

```
const TArray<double> & UE::CADKernel::FNURBSSurface::GetWeights() const
```

Границы Ctags · строки 205–208

```
207 Возвращает Weights
```

<a id="sym-1274029"></a>

## UE::CADKernel::FNURBSSurface::GetHPoles

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/NURBSSurface.h, строка 210 · function

```
const TArray<double> & UE::CADKernel::FNURBSSurface::GetHPoles() const
```

Границы Ctags · строки 210–213

```
212 Возвращает HomogeneousPoles
```

<a id="sym-1274030"></a>

## UE::CADKernel::FNURBSSurface::GetNodalVector

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/NURBSSurface.h, строка 215 · function

```
const TArray<double> & UE::CADKernel::FNURBSSurface::GetNodalVector(EIso Iso) const
```

Границы Ctags · строки 215–225

```
217 Выбор ветви — switch (Iso)
219   Ветка EIso::IsoU
220     Возвращает UNodalVector
221   Ветка EIso::IsoV
222   Ветка default
223     Возвращает VNodalVector
```

<a id="sym-1274031"></a>

## UE::CADKernel::FNURBSSurface::IsRational

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/NURBSSurface.h, строка 227 · function

```
bool UE::CADKernel::FNURBSSurface::IsRational() const
```

AST · строки 227–230

```
229 Возвращает bIsRational
```

<a id="sym-1274032"></a>

## UE::CADKernel::FNURBSSurface::ApplyMatrix

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/NURBSSurface.h, строка 233 · prototype

```
TSharedPtr<FEntityGeom> UE::CADKernel::FNURBSSurface::ApplyMatrix(const FMatrixH & InMatrix) const
```

[Разбор связанной реализации](symbols-1275.md#sym-1274010)

<a id="sym-1274033"></a>

## UE::CADKernel::FNURBSSurface::EvaluatePoint

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/NURBSSurface.h, строка 235 · function

```
void UE::CADKernel::FNURBSSurface::EvaluatePoint(const FVector2d & InSurfacicCoordinate,FSurfacicPoint & OutPoint3D,int32 InDerivativeOrder=0) const
```

Передаёт управление BSpline::EvaluatePoint с аргументами *this, InSurfacicCoordinate, OutPoint3D, InDerivativeOrder. Сам вызов записан как отдельная инструкция.

AST · строки 235–238

```
237 Вызывает BSpline::EvaluatePoint(*this, InSurfacicCoordinate, OutPoint3D, InDerivativeOrder)
```

<a id="sym-1274034"></a>

## UE::CADKernel::FNURBSSurface::EvaluatePointGrid

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/NURBSSurface.h, строка 240 · function

```
void UE::CADKernel::FNURBSSurface::EvaluatePointGrid(const FCoordinateGrid & InSurfacicCoordinates,FSurfacicSampling & OutPoints,bool bComputeNormals) const
```

Передаёт управление BSpline::EvaluatePointGrid с аргументами *this, InSurfacicCoordinates, OutPoints, bComputeNormals. Сам вызов записан как отдельная инструкция.

AST · строки 240–243

```
242 Вызывает BSpline::EvaluatePointGrid(*this, InSurfacicCoordinates, OutPoints, bComputeNormals)
```

<a id="sym-1274035"></a>

## UE::CADKernel::FNURBSSurface::LinesNotDerivables

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/NURBSSurface.h, строка 245 · function

```
void UE::CADKernel::FNURBSSurface::LinesNotDerivables(const FSurfacicBoundary & InBoundary,int32 InDerivativeOrder,FCoordinateGrid & OutNotDerivableCoordinates) const
```

Передаёт управление BSpline::FindNotDerivableParameters с аргументами *this, InDerivativeOrder, InBoundary, OutNotDerivableCoordinates. Сам вызов записан как отдельная инструкция.

AST · строки 245–248

```
247 Вызывает BSpline::FindNotDerivableParameters(*this, InDerivativeOrder, InBoundary, OutNotDerivableCoordinates)
```

<a id="sym-1274036"></a>

## UE::CADKernel::FNURBSSurface::ComputeMinToleranceIso

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/NURBSSurface.h, строка 250 · prototype

```
void UE::CADKernel::FNURBSSurface::ComputeMinToleranceIso()
```

[Разбор связанной реализации](symbols-1275.md#sym-1274014)

<a id="sym-1274037"></a>

## UE::CADKernel::FNURBSSurface::Finalize

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/NURBSSurface.h, строка 253 · prototype

```
void UE::CADKernel::FNURBSSurface::Finalize()
```

[Разбор связанной реализации](symbols-1275.md#sym-1274012)

<a id="sym-1274038"></a>

## UE::CADKernel::FNURBSSurface::FillNurbs

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/NURBSSurface.h, строка 254 · prototype

```
void UE::CADKernel::FNURBSSurface::FillNurbs(FNurbsSurfaceHomogeneousData & NurbsData)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274013)

<a id="sym-1274039"></a>

## UE::CADKernel::FOffsetSurface::InitBoundary

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/OffsetSurface.cpp, строка 11 · function

```
void UE::CADKernel::FOffsetSurface::InitBoundary()
```

AST · строки 11–14

```
13 Записывает в Boundary значение BaseSurface->GetBoundary()
```

<a id="sym-1274040"></a>

## UE::CADKernel::FOffsetSurface::LinesNotDerivables

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/OffsetSurface.cpp, строка 16 · function

```
void UE::CADKernel::FOffsetSurface::LinesNotDerivables(const FSurfacicBoundary & Bounds,int32 derivatedOrder,FCoordinateGrid & NotDerivables) const
```

Передаёт управление BaseSurface->LinesNotDerivables с аргументами Bounds, derivatedOrder, NotDerivables. Сам вызов записан как отдельная инструкция.

AST · строки 16–19

```
18 Вызывает BaseSurface->LinesNotDerivables(Bounds, derivatedOrder, NotDerivables)
```

<a id="sym-1274041"></a>

## UE::CADKernel::FOffsetSurface::ApplyMatrix

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/OffsetSurface.cpp, строка 21 · function

```
TSharedPtr<FEntityGeom> UE::CADKernel::FOffsetSurface::ApplyMatrix(const FMatrixH & InMatrix) const
```

AST · строки 21–32

```
23 Объявляет — TSharedPtr<FSurface> TransformedBaseSurface;
25 Записывает в TransformedBaseSurface значение StaticCastSharedPtr<FSurface>(BaseSurface->ApplyMatrix(InMatrix))
26 Если (!TransformedBaseSurface.IsValid())
28   Возвращает TSharedPtr<FEntityGeom>()
31 Возвращает FEntity::MakeShared<FOffsetSurface>(Tolerance3D, TransformedBaseSurface.ToSharedRef(), Offset)
```

<a id="sym-1274042"></a>

## UE::CADKernel::FOffsetSurface::GetInfo

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/OffsetSurface.cpp, строка 35 · function

```
FInfoEntity & UE::CADKernel::FOffsetSurface::GetInfo(FInfoEntity & Info) const
```

Границы Ctags · строки 35–39

```
37 Возвращает FSurface::GetInfo(Info).Add(TEXT("base Surface"), BaseSurface) .Add(TEXT("distance"), Offset)
```

<a id="sym-1274043"></a>

## UE::CADKernel::FOffsetSurface::EvaluatePoint

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/OffsetSurface.cpp, строка 42 · function

```
void UE::CADKernel::FOffsetSurface::EvaluatePoint(const FVector2d & InSurfacicCoordinate,FSurfacicPoint & OutPoint3D,int32 InDerivativeOrder) const
```

AST · строки 42–53

```
44 Если (InDerivativeOrder == 0)
46   Операция — ++InDerivativeOrder
48 Вызывает BaseSurface->EvaluatePoint(InSurfacicCoordinate, OutPoint3D, InDerivativeOrder)
50 Объявляет — FVector Normal = OutPoint3D.GradientU ^ OutPoint3D.GradientV;
51 Вызывает Normal.Normalize()
52 Обновляет OutPoint3D.Point операцией += с Normal*Offset
```

<a id="sym-1274044"></a>

## UE::CADKernel::FOffsetSurface::EvaluatePoints

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/OffsetSurface.cpp, строка 55 · function

```
void UE::CADKernel::FOffsetSurface::EvaluatePoints(const TArray<FVector2d> & InSurfacicCoordinates,TArray<FSurfacicPoint> & OutPoint3D,int32 InDerivativeOrder) const
```

AST · строки 55–70

```
57 Если (InDerivativeOrder == 0)
59   Операция — ++InDerivativeOrder
62 Вызывает BaseSurface->EvaluatePoints(InSurfacicCoordinates, OutPoint3D, InDerivativeOrder)
64 Перебор — for (FSurfacicPoint& Point : OutPoint3D)
66   Объявляет — FVector Normal = Point.GradientU ^ Point.GradientV;
67   Вызывает Normal.Normalize()
68   Обновляет Point.Point операцией += с Normal * Offset
```

<a id="sym-1274045"></a>

## UE::CADKernel::FOffsetSurface::EvaluatePointGrid

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/OffsetSurface.cpp, строка 72 · function

```
void UE::CADKernel::FOffsetSurface::EvaluatePointGrid(const FCoordinateGrid & Coords,FSurfacicSampling & OutPoints,bool bComputeNormals) const
```

AST · строки 72–81

```
74 Записывает в OutPoints.bWithNormals значение bComputeNormals
75 Вызывает BaseSurface->EvaluatePointGrid(Coords, OutPoints, true)
77 Цикл — for (int32 Index = 0; Index < OutPoints.Count(); ++Index)
79   Обновляет OutPoints.Points3D[Index] операцией += с FVector(OutPoints.Normals[Index]) * Offset
```

<a id="sym-1274046"></a>

## UE::CADKernel::FOffsetSurface::Presample

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/OffsetSurface.cpp, строка 83 · function

```
void UE::CADKernel::FOffsetSurface::Presample(const FSurfacicBoundary & InBoundaries,FCoordinateGrid & Coordinates)
```

Передаёт управление BaseSurface->Presample с аргументами InBoundaries, Coordinates. Сам вызов записан как отдельная инструкция.

AST · строки 83–86

```
85 Вызывает BaseSurface->Presample(InBoundaries, Coordinates)
```

<a id="sym-1274047"></a>

## UE::CADKernel::FOffsetSurface::FOffsetSurface

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/OffsetSurface.h, строка 18 · function

```
UE::CADKernel::FOffsetSurface::FOffsetSurface(const double InToleranceGeometric,TSharedRef<FSurface> InBaseSurface,double InOffset)
```

AST · строки 18–24

```
19 Инициализирует — : FSurface(InToleranceGeometric) , BaseSurface(InBaseSurface) , Offset(InOffset)
23 Вызывает ComputeMinToleranceIso()
```

<a id="sym-1274048"></a>

## UE::CADKernel::FOffsetSurface::FOffsetSurface

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/OffsetSurface.h, строка 26 · prototype

```
UE::CADKernel::FOffsetSurface::FOffsetSurface()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1274049"></a>

## UE::CADKernel::FOffsetSurface::ComputeMinToleranceIso

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/OffsetSurface.h, строка 28 · function

```
void UE::CADKernel::FOffsetSurface::ComputeMinToleranceIso()
```

AST · строки 28–31

```
30 Записывает в MinToleranceIso значение BaseSurface->GetIsoTolerances()
```

<a id="sym-1274050"></a>

## UE::CADKernel::FOffsetSurface::Serialize

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/OffsetSurface.h, строка 35 · function

```
void UE::CADKernel::FOffsetSurface::Serialize(FCADKernelArchive & Ar)
```

AST · строки 35–40

```
37 Вызывает FSurface::Serialize(Ar)
38 Вызывает SerializeIdent(Ar, BaseSurface)
39 Операция — Ar << Offset
```

<a id="sym-1274051"></a>

## UE::CADKernel::FOffsetSurface::SpawnIdent

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/OffsetSurface.h, строка 42 · function

```
void UE::CADKernel::FOffsetSurface::SpawnIdent(FDatabase & Database)
```

AST · строки 42–50

```
44 Если (!FEntity::SetId(Database))
46   Завершает вызов без значения
49 Вызывает BaseSurface->SpawnIdent(Database)
```

<a id="sym-1274052"></a>

## UE::CADKernel::FOffsetSurface::ResetMarkersRecursively

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/OffsetSurface.h, строка 52 · function

```
void UE::CADKernel::FOffsetSurface::ResetMarkersRecursively() const
```

AST · строки 52–56

```
54 Вызывает ResetMarkers()
55 Вызывает BaseSurface->ResetMarkersRecursively()
```

<a id="sym-1274053"></a>

## UE::CADKernel::FOffsetSurface::GetSurfaceType

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/OffsetSurface.h, строка 58 · function

```
ESurface UE::CADKernel::FOffsetSurface::GetSurfaceType() const
```

AST · строки 58–61

```
60 Возвращает ESurface::Offset
```

<a id="sym-1274054"></a>

## UE::CADKernel::FOffsetSurface::GetOffset

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/OffsetSurface.h, строка 63 · function

```
const double UE::CADKernel::FOffsetSurface::GetOffset() const
```

AST · строки 63–66

```
65 Возвращает Offset
```

<a id="sym-1274055"></a>

## UE::CADKernel::FOffsetSurface::GetBaseSurface

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/OffsetSurface.h, строка 68 · function

```
TSharedPtr<FSurface> UE::CADKernel::FOffsetSurface::GetBaseSurface() const
```

AST · строки 68–71

```
70 Возвращает BaseSurface
```

<a id="sym-1274056"></a>

## UE::CADKernel::FOffsetSurface::InitBoundary

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/OffsetSurface.h, строка 73 · prototype

```
void UE::CADKernel::FOffsetSurface::InitBoundary()
```

[Разбор связанной реализации](symbols-1275.md#sym-1274039)

<a id="sym-1274057"></a>

## UE::CADKernel::FOffsetSurface::GetInfo

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/OffsetSurface.h, строка 76 · prototype

```
FInfoEntity & UE::CADKernel::FOffsetSurface::GetInfo(FInfoEntity &) const
```

[Разбор связанной реализации](symbols-1275.md#sym-1274042)

<a id="sym-1274058"></a>

## UE::CADKernel::FOffsetSurface::ApplyMatrix

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/OffsetSurface.h, строка 79 · prototype

```
TSharedPtr<FEntityGeom> UE::CADKernel::FOffsetSurface::ApplyMatrix(const FMatrixH & InMatrix) const
```

[Разбор связанной реализации](symbols-1275.md#sym-1274041)

<a id="sym-1274059"></a>

## UE::CADKernel::FOffsetSurface::LinesNotDerivables

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/OffsetSurface.h, строка 81 · prototype

```
void UE::CADKernel::FOffsetSurface::LinesNotDerivables(const FSurfacicBoundary & Bounds,int32 InDerivativeOrder,FCoordinateGrid & OutNotDerivableCoordinates) const
```

[Разбор связанной реализации](symbols-1275.md#sym-1274040)

<a id="sym-1274060"></a>

## UE::CADKernel::FOffsetSurface::EvaluatePoint

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/OffsetSurface.h, строка 86 · prototype

```
void UE::CADKernel::FOffsetSurface::EvaluatePoint(const FVector2d & InSurfacicCoordinate,FSurfacicPoint & OutPoint3D,int32 InDerivativeOrder=0) const
```

[Разбор связанной реализации](symbols-1275.md#sym-1274043)

Комментарий исходника

```
The Gradient and Laplacian are approximated by their value on the carrier surface.
```

<a id="sym-1274061"></a>

## UE::CADKernel::FOffsetSurface::EvaluatePoints

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/OffsetSurface.h, строка 87 · prototype

```
void UE::CADKernel::FOffsetSurface::EvaluatePoints(const TArray<FVector2d> & InSurfacicCoordinates,TArray<FSurfacicPoint> & OutPoint3D,int32 InDerivativeOrder=0) const
```

[Разбор связанной реализации](symbols-1275.md#sym-1274044)

<a id="sym-1274062"></a>

## UE::CADKernel::FOffsetSurface::EvaluatePointGrid

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/OffsetSurface.h, строка 88 · prototype

```
void UE::CADKernel::FOffsetSurface::EvaluatePointGrid(const FCoordinateGrid & Coordinates,FSurfacicSampling & OutPoints,bool bComputeNormals=false) const
```

[Разбор связанной реализации](symbols-1275.md#sym-1274045)

<a id="sym-1274063"></a>

## UE::CADKernel::FOffsetSurface::Presample

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/OffsetSurface.h, строка 90 · prototype

```
void UE::CADKernel::FOffsetSurface::Presample(const FSurfacicBoundary & InBoundaries,FCoordinateGrid & OutCoordinates)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274046)

<a id="sym-1274064"></a>

## UE::CADKernel::FPlaneSurface::FPlaneSurface

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/PlaneSurface.cpp, строка 11 · function

```
UE::CADKernel::FPlaneSurface::FPlaneSurface(const double InToleranceGeometric,const FMatrixH & InMatrix,const FSurfacicBoundary & InBoundary)
```

AST · строки 11–21

```
12 Инициализирует — : FSurface(InToleranceGeometric, InBoundary)
14 Записывает в Matrix значение InMatrix
16 Вызывает ensureCADKernel(FMath::IsNearlyZero(Matrix.Get(3, 0)) && FMath::IsNearlyZero(Matrix.Get(3, 1)) && FMath::IsNearlyZero(Matrix.Get(3, 2)))
18 Записывает в InverseMatrix значение Matrix
19 Вызывает InverseMatrix.Inverse()
20 Вызывает ComputeMinToleranceIso()
```

<a id="sym-1274065"></a>

## UE::CADKernel::FPlaneSurface::FPlaneSurface

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/PlaneSurface.cpp, строка 23 · function

```
UE::CADKernel::FPlaneSurface::FPlaneSurface(const double InToleranceGeometric,const FVector & InPosition,FVector InNormal,const FSurfacicBoundary & InBoundary)
```

AST · строки 23–32

```
24 Инициализирует — : FSurface(InToleranceGeometric, InBoundary)
26 Вызывает InNormal.Normalize()
27 Вызывает Matrix.FromAxisOrigin(InNormal, InPosition)
29 Записывает в InverseMatrix значение Matrix
30 Вызывает InverseMatrix.Inverse()
31 Вызывает ComputeMinToleranceIso()
```

<a id="sym-1274066"></a>

## UE::CADKernel::FPlaneSurface::GetPlane

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/PlaneSurface.cpp, строка 34 · function

```
FPlane UE::CADKernel::FPlaneSurface::GetPlane() const
```

AST · строки 34–40

```
36 Объявляет — FSurfacicPoint Point3D;
37 Вызывает EvaluatePoint(FVector2d::ZeroVector, Point3D, 0)
38 Объявляет — FVector Normal = Matrix.Column(2);
39 Возвращает FPlane(Point3D.Point, Normal)
```

<a id="sym-1274067"></a>

## UE::CADKernel::FPlaneSurface::EvaluatePoint

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/PlaneSurface.cpp, строка 42 · function

```
void UE::CADKernel::FPlaneSurface::EvaluatePoint(const FVector2d & InSurfacicCoordinate,FSurfacicPoint & OutPoint3D,int32 InDerivativeOrder) const
```

AST · строки 42–58

```
44 Записывает в OutPoint3D.DerivativeOrder значение InDerivativeOrder
45 Записывает в OutPoint3D.Point значение Matrix.Multiply(InSurfacicCoordinate)
46 Если (InDerivativeOrder>0)
48   Записывает в OutPoint3D.GradientU значение Matrix.Column(0)
49   Записывает в OutPoint3D.GradientV значение Matrix.Column(1)
52 Если (InDerivativeOrder>1)
54   Записывает в OutPoint3D.LaplacianU значение FVector::ZeroVector
55   Записывает в OutPoint3D.LaplacianV значение FVector::ZeroVector
56   Записывает в OutPoint3D.LaplacianUV значение FVector::ZeroVector
```

<a id="sym-1274068"></a>

## UE::CADKernel::FPlaneSurface::EvaluatePoints

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/PlaneSurface.cpp, строка 60 · function

```
void UE::CADKernel::FPlaneSurface::EvaluatePoints(const TArray<FVector2d> & InSurfacicCoordinates,TArray<FSurfacicPoint> & OutPoint3D,int32 InDerivativeOrder) const
```

AST · строки 60–90

```
62 Объявляет — int32 PointNum = InSurfacicCoordinates.Num();
63 Вызывает OutPoint3D.SetNum(PointNum)
65 Цикл — for (int32 Index = 0; Index < PointNum; ++Index)
67   Записывает в OutPoint3D[Index].DerivativeOrder значение InDerivativeOrder
70 Цикл — for (int32 Index = 0; Index < PointNum; ++Index)
72   Записывает в OutPoint3D[Index].Point значение Matrix.Multiply(InSurfacicCoordinates[Index])
75 Если (InDerivativeOrder > 0)
77   Объявляет — FVector GradientU(Matrix.Column(0));
78   Объявляет — FVector GradientV(Matrix.Column(1));
80   Цикл — for (int32 Index = 0; Index < PointNum; ++Index)
82     Записывает в OutPoint3D[Index].GradientU значение GradientU
85   Цикл — for (int32 Index = 0; Index < PointNum; ++Index)
87     Записывает в OutPoint3D[Index].GradientV значение GradientV
```

<a id="sym-1274069"></a>

## UE::CADKernel::FPlaneSurface::EvaluatePointGrid

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/PlaneSurface.cpp, строка 92 · function

```
void UE::CADKernel::FPlaneSurface::EvaluatePointGrid(const FCoordinateGrid & Coordinates,FSurfacicSampling & OutPoints,bool bComputeNormals) const
```

AST · строки 92–111

```
94 Записывает в OutPoints.bWithNormals значение bComputeNormals
96 Объявляет — int32 PointNum = Coordinates.Count();
97 Вызывает OutPoints.Reserve(PointNum)
99 Вызывает OutPoints.Set2DCoordinates(Coordinates)
101 Перебор — for (FVector2d& Point : OutPoints.Points2D)
103   Вызывает OutPoints.Points3D.Emplace(Matrix.Multiply(Point))
106 Если (bComputeNormals)
108   Объявляет — FVector Normal(Matrix.Column(2));
109   Вызывает OutPoints.Normals.Init((FVector3f)Normal, PointNum)
```

<a id="sym-1274070"></a>

## UE::CADKernel::FPlaneSurface::ProjectPoint

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/PlaneSurface.cpp, строка 113 · function

```
FVector UE::CADKernel::FPlaneSurface::ProjectPoint(const FVector & Point,FVector * OutProjectedPoint) const
```

AST · строки 113–124

```
115 Объявляет — FVector PointCoordinate = InverseMatrix.Multiply(Point);
116 Записывает в PointCoordinate.Z значение 0.0
118 Если (OutProjectedPoint)
120   Записывает в *OutProjectedPoint значение Matrix.Multiply(PointCoordinate)
123 Возвращает PointCoordinate
```

<a id="sym-1274071"></a>

## UE::CADKernel::FPlaneSurface::ProjectPoints

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/PlaneSurface.cpp, строка 126 · function

```
void UE::CADKernel::FPlaneSurface::ProjectPoints(const TArray<FVector> & Points,TArray<FVector> * PointCoordinates,TArray<FVector> * OutProjectedPointS) const
```

AST · строки 126–147

```
128 Вызывает PointCoordinates->Reserve(Points.Num())
129 Если (OutProjectedPointS)
131   Вызывает OutProjectedPointS->Reserve(Points.Num())
134 Перебор — for (const FVector& Point : Points)
136   Объявляет — FVector& PointCoordinate = PointCoordinates->Emplace_GetRef(InverseMatrix.Multiply(Point));
137   Записывает в PointCoordinate.Z значение 0.0
140 Если (OutProjectedPointS)
142   Перебор — for (const FVector& PointCoordinate : *PointCoordinates)
144     Вызывает OutProjectedPointS->Emplace(Matrix.Multiply(PointCoordinate))
```

<a id="sym-1274072"></a>

## UE::CADKernel::FPlaneSurface::ApplyMatrix

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/PlaneSurface.cpp, строка 149 · function

```
TSharedPtr<FEntityGeom> UE::CADKernel::FPlaneSurface::ApplyMatrix(const FMatrixH & InMatrix) const
```

AST · строки 149–153

```
151 Объявляет — FMatrixH NewMatrix = InMatrix * Matrix;
152 Возвращает FEntity::MakeShared<FPlaneSurface>(Tolerance3D, NewMatrix, Boundary)
```

<a id="sym-1274073"></a>

## UE::CADKernel::FPlaneSurface::GetInfo

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/PlaneSurface.cpp, строка 156 · function

```
FInfoEntity & UE::CADKernel::FPlaneSurface::GetInfo(FInfoEntity & Info) const
```

Границы Ctags · строки 156–161

```
158 Возвращает FSurface::GetInfo(Info) .Add(TEXT("Matrix"), Matrix) .Add(TEXT("Inverse"), InverseMatrix)
```

<a id="sym-1274074"></a>

## UE::CADKernel::FPlaneSurface::FPlaneSurface

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/PlaneSurface.h, строка 21 · prototype

```
UE::CADKernel::FPlaneSurface::FPlaneSurface(const double InToleranceGeometric,const FMatrixH & InMatrix,const FSurfacicBoundary & InBoundary)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274064)

Комментарий исходника

```
The plane surface is the plane XY.
The surface is placed at its final position and orientation by the Matrix
```

<a id="sym-1274075"></a>

## UE::CADKernel::FPlaneSurface::FPlaneSurface

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/PlaneSurface.h, строка 28 · function

```
UE::CADKernel::FPlaneSurface::FPlaneSurface(const double InToleranceGeometric,double InDistanceFromOrigin,FVector InNormal,const FSurfacicBoundary & InBoundary)
```

AST · строки 28–31

```
29 Инициализирует — : FPlaneSurface(InToleranceGeometric, InNormal* InDistanceFromOrigin, InNormal, InBoundary)
30 Пустое тело функции.
```

<a id="sym-1274076"></a>

## UE::CADKernel::FPlaneSurface::FPlaneSurface

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/PlaneSurface.h, строка 38 · prototype

```
UE::CADKernel::FPlaneSurface::FPlaneSurface(const double InToleranceGeometric,const FVector & Position,FVector Normal,const FSurfacicBoundary & InBoundary)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274065)

Комментарий исходника

```
The plane surface is the plane XY.
The surface is placed at its final position and orientation by the Matrix
The matrix is calculated from the plan origin at its final position and its final normal
```

<a id="sym-1274077"></a>

## UE::CADKernel::FPlaneSurface::FPlaneSurface

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/PlaneSurface.h, строка 40 · prototype

```
UE::CADKernel::FPlaneSurface::FPlaneSurface()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1274078"></a>

## UE::CADKernel::FPlaneSurface::ComputeMinToleranceIso

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/PlaneSurface.h, строка 42 · function

```
void UE::CADKernel::FPlaneSurface::ComputeMinToleranceIso()
```

AST · строки 42–53

```
44 Объявляет — FVector Origin = Matrix.Multiply(FVector::ZeroVector);
46 Объявляет — FVector Point2DU{ 1 , 0, 0 };
47 Объявляет — FVector Point2DV{ 0, 1, 0 };
49 Объявляет — double ToleranceU = Tolerance3D / ComputeScaleAlongAxis(Point2DU, Matrix, Origin);
50 Объявляет — double ToleranceV = Tolerance3D / ComputeScaleAlongAxis(Point2DV, Matrix, Origin);
52 Вызывает MinToleranceIso.Set(ToleranceU, ToleranceV)
```

<a id="sym-1274079"></a>

## UE::CADKernel::FPlaneSurface::Serialize

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/PlaneSurface.h, строка 57 · function

```
void UE::CADKernel::FPlaneSurface::Serialize(FCADKernelArchive & Ar)
```

AST · строки 57–62

```
59 Вызывает FSurface::Serialize(Ar)
60 Операция — Ar << Matrix
61 Операция — Ar << InverseMatrix
```

<a id="sym-1274080"></a>

## UE::CADKernel::FPlaneSurface::GetSurfaceType

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/PlaneSurface.h, строка 64 · function

```
ESurface UE::CADKernel::FPlaneSurface::GetSurfaceType() const
```

AST · строки 64–67

```
66 Возвращает ESurface::Plane
```

<a id="sym-1274081"></a>

## UE::CADKernel::FPlaneSurface::GetMatrix

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/PlaneSurface.h, строка 69 · function

```
const FMatrixH & UE::CADKernel::FPlaneSurface::GetMatrix() const
```

Границы Ctags · строки 69–72

```
71 Возвращает Matrix
```

<a id="sym-1274082"></a>

## UE::CADKernel::FPlaneSurface::GetPlane

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/PlaneSurface.h, строка 74 · prototype

```
FPlane UE::CADKernel::FPlaneSurface::GetPlane() const
```

[Разбор связанной реализации](symbols-1275.md#sym-1274066)

<a id="sym-1274083"></a>

## UE::CADKernel::FPlaneSurface::GetInfo

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/PlaneSurface.h, строка 77 · prototype

```
FInfoEntity & UE::CADKernel::FPlaneSurface::GetInfo(FInfoEntity &) const
```

[Разбор связанной реализации](symbols-1275.md#sym-1274073)

<a id="sym-1274084"></a>

## UE::CADKernel::FPlaneSurface::ApplyMatrix

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/PlaneSurface.h, строка 80 · prototype

```
TSharedPtr<FEntityGeom> UE::CADKernel::FPlaneSurface::ApplyMatrix(const FMatrixH & InMatrix) const
```

[Разбор связанной реализации](symbols-1275.md#sym-1274072)

<a id="sym-1274085"></a>

## UE::CADKernel::FPlaneSurface::EvaluatePoint

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/PlaneSurface.h, строка 82 · prototype

```
void UE::CADKernel::FPlaneSurface::EvaluatePoint(const FVector2d & InSurfacicCoordinate,FSurfacicPoint & OutPoint3D,int32 InDerivativeOrder=0) const
```

[Разбор связанной реализации](symbols-1275.md#sym-1274067)

<a id="sym-1274086"></a>

## UE::CADKernel::FPlaneSurface::EvaluatePoints

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/PlaneSurface.h, строка 83 · prototype

```
void UE::CADKernel::FPlaneSurface::EvaluatePoints(const TArray<FVector2d> & InSurfacicCoordinates,TArray<FSurfacicPoint> & OutPoint3D,int32 InDerivativeOrder=0) const
```

[Разбор связанной реализации](symbols-1275.md#sym-1274068)

<a id="sym-1274087"></a>

## UE::CADKernel::FPlaneSurface::EvaluatePointGrid

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/PlaneSurface.h, строка 84 · prototype

```
void UE::CADKernel::FPlaneSurface::EvaluatePointGrid(const FCoordinateGrid & Coordinates,FSurfacicSampling & OutPoints,bool bComputeNormals=false) const
```

[Разбор связанной реализации](symbols-1275.md#sym-1274069)

<a id="sym-1274088"></a>

## UE::CADKernel::FPlaneSurface::ProjectPoint

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/PlaneSurface.h, строка 86 · prototype

```
FVector UE::CADKernel::FPlaneSurface::ProjectPoint(const FVector & InPoint,FVector * OutProjectedPoint=nullptr) const
```

[Разбор связанной реализации](symbols-1275.md#sym-1274070)

<a id="sym-1274089"></a>

## UE::CADKernel::FPlaneSurface::ProjectPoints

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/PlaneSurface.h, строка 87 · prototype

```
void UE::CADKernel::FPlaneSurface::ProjectPoints(const TArray<FVector> & InPoints,TArray<FVector> * OutProjectedPointCoordinates,TArray<FVector> * OutProjectedPoints=nullptr) const
```

[Разбор связанной реализации](symbols-1275.md#sym-1274071)

<a id="sym-1274090"></a>

## UE::CADKernel::FPlaneSurface::Presample

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/PlaneSurface.h, строка 89 · function

```
void UE::CADKernel::FPlaneSurface::Presample(const FSurfacicBoundary & InBoundaries,FCoordinateGrid & OutCoordinates)
```

AST · строки 89–100

```
91 Вызывает OutCoordinates[EIso::IsoU].Empty(3)
92 Вызывает OutCoordinates[EIso::IsoU].Add(InBoundaries[EIso::IsoU].Min)
93 Вызывает OutCoordinates[EIso::IsoU].Add(InBoundaries[EIso::IsoU].GetMiddle())
94 Вызывает OutCoordinates[EIso::IsoU].Add(InBoundaries[EIso::IsoU].Max)
96 Вызывает OutCoordinates[EIso::IsoV].Empty(3)
97 Вызывает OutCoordinates[EIso::IsoV].Add(InBoundaries[EIso::IsoV].Min)
98 Вызывает OutCoordinates[EIso::IsoV].Add(InBoundaries[EIso::IsoV].GetMiddle())
99 Вызывает OutCoordinates[EIso::IsoV].Add(InBoundaries[EIso::IsoV].Max)
```

<a id="sym-1274091"></a>

## UE::CADKernel::FPlaneSurface::IsSurfaceClosed

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/PlaneSurface.h, строка 102 · function

```
void UE::CADKernel::FPlaneSurface::IsSurfaceClosed(bool & bOutClosedAlongU,bool & bOutClosedAlongV) const
```

AST · строки 102–106

```
104 Записывает в bOutClosedAlongU значение false
105 Записывает в bOutClosedAlongV значение false
```

<a id="sym-1274092"></a>

## UE::CADKernel::FRevolutionSurface::FRevolutionSurface

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/RevolutionSurface.cpp, строка 13 · function

```
UE::CADKernel::FRevolutionSurface::FRevolutionSurface(const double InToleranceGeometric,TSharedRef<FSegmentCurve> InAxe,TSharedRef<FCurve> InGeneratrix,double InMinAngle,double InMaxAngle)
```

AST · строки 13–25

```
14 Инициализирует — : FSurface(InToleranceGeometric) , Axis(InAxe) , Generatrix(InGeneratrix)
18 Объявляет — const FLinearBoundary& GeneratrixBounds = Generatrix->GetBoundary();
19 Вызывает Boundary.Set(GeneratrixBounds.Min, GeneratrixBounds.Max, InMinAngle, InMaxAngle)
22 Записывает в RotationAxis значение Axis->GetEndPoint() - Axis->GetStartPoint()
23 Вызывает RotationAxis.Normalize()
24 Вызывает ComputeDefaultMinToleranceIso()
```

<a id="sym-1274093"></a>

## UE::CADKernel::FRevolutionSurface::EvaluatePoint

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/RevolutionSurface.cpp, строка 27 · function

```
void UE::CADKernel::FRevolutionSurface::EvaluatePoint(const FVector2d & InSurfacicCoordinate,FSurfacicPoint & OutPoint3D,int32 InDerivativeOrder) const
```

AST · строки 27–51

```
29 Объявляет — FCurvePoint GeneratrixPoint;
30 Вызывает Generatrix->EvaluatePoint(InSurfacicCoordinate.X, GeneratrixPoint, InDerivativeOrder)
32 Объявляет — FMatrixH Matrix = FMatrixH::MakeRotationMatrix(InSurfacicCoordinate.Y, RotationAxis);
34 Записывает в OutPoint3D.DerivativeOrder значение InDerivativeOrder
35 Записывает в OutPoint3D.Point значение Matrix.PointRotation(GeneratrixPoint.Point, Axis->GetStartPoint())
37 Если (InDerivativeOrder > 0)
39   Объявляет — FVector Vector = OutPoint3D.Point - Axis->GetStartPoint();
40   Записывает в OutPoint3D.GradientU значение Matrix.MultiplyVector(GeneratrixPoint.Gradient)
42   Записывает в OutPoint3D.GradientV значение RotationAxis ^ Vector
44   Если (InDerivativeOrder > 1)
46     Записывает в OutPoint3D.LaplacianU значение Matrix.MultiplyVector(GeneratrixPoint.Laplacian)
47     Записывает в OutPoint3D.LaplacianV значение RotationAxis ^ OutPoint3D.GradientV
48     Записывает в OutPoint3D.LaplacianUV значение RotationAxis ^ OutPoint3D.GradientU
```

<a id="sym-1274094"></a>

## UE::CADKernel::FRevolutionSurface::EvaluatePointGrid

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/RevolutionSurface.cpp, строка 53 · function

```
void UE::CADKernel::FRevolutionSurface::EvaluatePointGrid(const FCoordinateGrid & Coordinates,FSurfacicSampling & OutPoints,bool bComputeNormals) const
```

AST · строки 53–101

```
55 Записывает в OutPoints.bWithNormals значение bComputeNormals
57 Объявляет — int32 PointNum = Coordinates.Count();
58 Вызывает OutPoints.Reserve(PointNum)
60 Вызывает OutPoints.Set2DCoordinates(Coordinates)
62 Объявляет — int32 DerivativeOrder = bComputeNormals ? 1 : 0;
63 Объявляет — TArray<FCurvePoint> GeneratrixPoints;
64 Объявляет — TArray<FVector> GeneratrixGradientU;
65 Вызывает Generatrix->EvaluatePoints(Coordinates[EIso::IsoU], GeneratrixPoints, DerivativeOrder)
67 Объявляет — TArray<FMatrixH> Matrix;
68 Вызывает Matrix.SetNum(Coordinates.IsoCount(EIso::IsoV))
70 Цикл — for (int32 Vndex = 0, Index = 0; Vndex < Coordinates.IsoCount(EIso::IsoV); ++Vndex)
72   Записывает в Matrix[Vndex] значение FMatrixH::MakeRotationMatrix(Coordinates[EIso::IsoV][Vndex], RotationAxis)
75 Цикл — for (int32 Vndex = 0, Index = 0; Vndex < Coordinates.IsoCount(EIso::IsoV); ++Vndex)
77   Перебор — for (FCurvePoint GeneratrixPoint : GeneratrixPoints)
79     Вызывает OutPoints.Points3D.Emplace(Matrix[Vndex].PointRotation(GeneratrixPoint.Point, Axis->GetStartPoint()))
83 Если (bComputeNormals)
85   Цикл — for (int32 Vndex = 0, Index = 0; Vndex < Coordinates.IsoCount(EIso::IsoV); ++Vndex)
87     Перебор — for (FCurvePoint GeneratrixPoint : GeneratrixPoints)
89       Объявляет — FVector GradientU = Matrix[Vndex].MultiplyVector(GeneratrixPoint.Gradient);
91       Объявляет — FVector Vector = OutPoints.Points3D[Index] - Axis->GetStartPoint();
92       Объявляет — FVector GradientV = RotationAxis ^ Vector;
94       Вызывает OutPoints.Normals.Emplace(GradientU ^ GradientV)
95       Операция — Index++
98   Вызывает OutPoints.NormalizeNormals()
```

<a id="sym-1274095"></a>

## UE::CADKernel::FRevolutionSurface::Presample

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/RevolutionSurface.cpp, строка 103 · function

```
void UE::CADKernel::FRevolutionSurface::Presample(const FSurfacicBoundary & InBoundaries,FCoordinateGrid & Coordinates)
```

AST · строки 103–107

```
105 Вызывает Generatrix->Presample(Coordinates[EIso::IsoU], Tolerance3D)
106 Вызывает PresampleIsoCircle(InBoundaries, Coordinates, EIso::IsoV)
```

<a id="sym-1274096"></a>

## UE::CADKernel::FRevolutionSurface::LinesNotDerivables

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/RevolutionSurface.cpp, строка 109 · function

```
void UE::CADKernel::FRevolutionSurface::LinesNotDerivables(const FSurfacicBoundary & Bounds,int32 InDerivativeOrder,FCoordinateGrid & OutCoordinates) const
```

Передаёт управление Generatrix->FindNotDerivableCoordinates с аргументами InDerivativeOrder, OutCoordinates[EIso::IsoU]. Сам вызов записан как отдельная инструкция.

AST · строки 109–112

```
111 Вызывает Generatrix->FindNotDerivableCoordinates(InDerivativeOrder, OutCoordinates[EIso::IsoU])
```

<a id="sym-1274097"></a>

## UE::CADKernel::FRevolutionSurface::ApplyMatrix

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/RevolutionSurface.cpp, строка 114 · function

```
TSharedPtr<FEntityGeom> UE::CADKernel::FRevolutionSurface::ApplyMatrix(const FMatrixH & InMatrix) const
```

AST · строки 114–129

```
116 Объявляет — TSharedPtr<FSegmentCurve> TransformedAxe = StaticCastSharedPtr<FSegmentCurve>(Axis->ApplyMatrix(InMatrix));
117 Если (!TransformedAxe.IsValid())
119   Возвращает TSharedPtr<FEntityGeom>()
122 Объявляет — TSharedPtr<FCurve> TransformedGeneratrix = StaticCastSharedPtr<FCurve>(Generatrix->ApplyMatrix(InMatrix));
123 Если (!TransformedGeneratrix.IsValid())
125   Возвращает TSharedPtr<FEntityGeom>()
128 Возвращает FEntity::MakeShared<FRevolutionSurface>(Tolerance3D, TransformedAxe.ToSharedRef(), TransformedGeneratrix.ToSharedRef(), Boundary[EIso::IsoU].Min, Boundary[EIso::IsoU].Max)
```

<a id="sym-1274098"></a>

## UE::CADKernel::FRevolutionSurface::GetInfo

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/RevolutionSurface.cpp, строка 132 · function

```
FInfoEntity & UE::CADKernel::FRevolutionSurface::GetInfo(FInfoEntity & Info) const
```

Границы Ctags · строки 132–138

```
134 Возвращает FSurface::GetInfo(Info).Add(TEXT("axis"), Axis) .Add(TEXT("Generatrix"), Generatrix) .Add(TEXT("Min angle"), Boundary[EIso::IsoU].Min) .Add(TEXT("Max angle"), Boundary[EIso::IsoU].Max)
```

<a id="sym-1274099"></a>

## UE::CADKernel::FRevolutionSurface::SpawnIdent

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/RevolutionSurface.cpp, строка 141 · function

```
void UE::CADKernel::FRevolutionSurface::SpawnIdent(FDatabase & Database)
```

AST · строки 141–150

```
143 Если (!FEntity::SetId(Database))
145   Завершает вызов без значения
148 Вызывает Axis->SpawnIdent(Database)
149 Вызывает Generatrix->SpawnIdent(Database)
```

<a id="sym-1274100"></a>

## UE::CADKernel::FRevolutionSurface::ResetMarkersRecursively

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/RevolutionSurface.cpp, строка 152 · function

```
void UE::CADKernel::FRevolutionSurface::ResetMarkersRecursively() const
```

AST · строки 152–157

```
154 Вызывает ResetMarkers()
155 Вызывает Axis->ResetMarkersRecursively()
156 Вызывает Generatrix->ResetMarkersRecursively()
```

<a id="sym-1274101"></a>

## UE::CADKernel::FRevolutionSurface::FRevolutionSurface

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/RevolutionSurface.h, строка 33 · prototype

```
UE::CADKernel::FRevolutionSurface::FRevolutionSurface(const double InToleranceGeometric,TSharedRef<FSegmentCurve> Axe,TSharedRef<FCurve> Generatrix,double MinAngle,double MaxAngle)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274092)

Комментарий исходника

```
A surface of revolution is defined by an axis of rotation (Axis) and a generatrix.
The start and terminate rotation angles can limited the surface.
The surface is created by rotating the generatrix about the axis of rotation through the start and terminating angles.

The bounds of the surface of revolution are defined as follow:
Bounds[EIso::IsoU].Min = Start rotation angle;
Bounds[EIso::IsoU].Max = Terminate rotation angle;
Bounds[EIso::IsoV].Min = Min Generatrix bounds;
Bounds[EIso::IsoV].Max = Max Generatrix bounds;
```

<a id="sym-1274102"></a>

## UE::CADKernel::FRevolutionSurface::FRevolutionSurface

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/RevolutionSurface.h, строка 35 · prototype

```
UE::CADKernel::FRevolutionSurface::FRevolutionSurface()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1274103"></a>

## UE::CADKernel::FRevolutionSurface::Serialize

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/RevolutionSurface.h, строка 39 · function

```
void UE::CADKernel::FRevolutionSurface::Serialize(FCADKernelArchive & Ar)
```

AST · строки 39–45

```
41 Вызывает FSurface::Serialize(Ar)
42 Вызывает SerializeIdent(Ar, Axis)
43 Вызывает SerializeIdent(Ar, Generatrix)
44 Операция — Ar << RotationAxis
```

<a id="sym-1274104"></a>

## UE::CADKernel::FRevolutionSurface::SpawnIdent

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/RevolutionSurface.h, строка 47 · prototype

```
void UE::CADKernel::FRevolutionSurface::SpawnIdent(FDatabase & Database)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274099)

<a id="sym-1274105"></a>

## UE::CADKernel::FRevolutionSurface::ResetMarkersRecursively

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/RevolutionSurface.h, строка 48 · prototype

```
void UE::CADKernel::FRevolutionSurface::ResetMarkersRecursively() const
```

[Разбор связанной реализации](symbols-1275.md#sym-1274100)

<a id="sym-1274106"></a>

## UE::CADKernel::FRevolutionSurface::GetSurfaceType

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/RevolutionSurface.h, строка 50 · function

```
ESurface UE::CADKernel::FRevolutionSurface::GetSurfaceType() const
```

AST · строки 50–53

```
52 Возвращает ESurface::Revolution
```

<a id="sym-1274107"></a>

## UE::CADKernel::FRevolutionSurface::GetGeneratrix

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/RevolutionSurface.h, строка 55 · function

```
TSharedPtr<FCurve> UE::CADKernel::FRevolutionSurface::GetGeneratrix() const
```

AST · строки 55–58

```
57 Возвращает Generatrix
```

<a id="sym-1274108"></a>

## UE::CADKernel::FRevolutionSurface::GetAxe

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/RevolutionSurface.h, строка 60 · function

```
TSharedPtr<FSegmentCurve> UE::CADKernel::FRevolutionSurface::GetAxe() const
```

AST · строки 60–63

```
62 Возвращает Axis
```

<a id="sym-1274109"></a>

## UE::CADKernel::FRevolutionSurface::GetInfo

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/RevolutionSurface.h, строка 66 · prototype

```
FInfoEntity & UE::CADKernel::FRevolutionSurface::GetInfo(FInfoEntity &) const
```

[Разбор связанной реализации](symbols-1275.md#sym-1274098)

<a id="sym-1274110"></a>

## UE::CADKernel::FRevolutionSurface::ApplyMatrix

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/RevolutionSurface.h, строка 69 · prototype

```
TSharedPtr<FEntityGeom> UE::CADKernel::FRevolutionSurface::ApplyMatrix(const FMatrixH & InMatrix) const
```

[Разбор связанной реализации](symbols-1275.md#sym-1274097)

<a id="sym-1274111"></a>

## UE::CADKernel::FRevolutionSurface::EvaluatePoint

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/RevolutionSurface.h, строка 71 · prototype

```
void UE::CADKernel::FRevolutionSurface::EvaluatePoint(const FVector2d & InSurfacicCoordinate,FSurfacicPoint & OutPoint3D,int32 InDerivativeOrder=0) const
```

[Разбор связанной реализации](symbols-1275.md#sym-1274093)

<a id="sym-1274112"></a>

## UE::CADKernel::FRevolutionSurface::EvaluatePointGrid

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/RevolutionSurface.h, строка 72 · prototype

```
void UE::CADKernel::FRevolutionSurface::EvaluatePointGrid(const FCoordinateGrid & Coordinates,FSurfacicSampling & OutPoints,bool bComputeNormals=false) const
```

[Разбор связанной реализации](symbols-1275.md#sym-1274094)

<a id="sym-1274113"></a>

## UE::CADKernel::FRevolutionSurface::LinesNotDerivables

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/RevolutionSurface.h, строка 74 · prototype

```
void UE::CADKernel::FRevolutionSurface::LinesNotDerivables(const FSurfacicBoundary & Bounds,int32 InDerivativeOrder,FCoordinateGrid & OutCoordinates) const
```

[Разбор связанной реализации](symbols-1275.md#sym-1274096)

<a id="sym-1274114"></a>

## UE::CADKernel::FRevolutionSurface::Presample

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/RevolutionSurface.h, строка 76 · prototype

```
void UE::CADKernel::FRevolutionSurface::Presample(const FSurfacicBoundary & InBoundaries,FCoordinateGrid & OutCoordinates)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274095)

<a id="sym-1274115"></a>

## UE::CADKernel::FRuledSurface::LinesNotDerivables

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/RuledSurface.cpp, строка 12 · function

```
void UE::CADKernel::FRuledSurface::LinesNotDerivables(const FSurfacicBoundary & InBoundary,int32 InDerivativeOrder,FCoordinateGrid & OutCoordinates) const
```

AST · строки 12–33

```
14 Объявляет — TFunction<void(int32, TArray<double>&)> FindNotDerivableCoordinates = [&](int32 CurveIndex, TArray<double>& NotDerivables) { Curves[CurveIndex]->FindNotDerivableCoordinates(InDerivativeOrder, NotDerivables); double ULength = Curves[CurveIndex]->GetUMax() - Curves[CurveIndex]->GetUMin(); double UMin = Curves[CurveIndex]->GetUMin(); for (double& NotDerivableU : NotDerivables) { NotDerivableU = (NotDerivableU - UMin) / ULength; } };
27 Вызывает FindNotDerivableCoordinates(0, OutCoordinates[EIso::IsoU])
28 Объявляет — TArray<double> LinesNotDerivablesCurve1;
29 Вызывает FindNotDerivableCoordinates(1, LinesNotDerivablesCurve1)
32 Вызывает ArrayUtils::Complete(OutCoordinates[EIso::IsoU], LinesNotDerivablesCurve1, GetIsoTolerances()[IsoU])
```

<a id="sym-1274116"></a>

## UE::CADKernel::FRuledSurface::LinesNotDerivables::__anon752d7e5d0102

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/RuledSurface.cpp, строка 15 · function

```
UE::CADKernel::FRuledSurface::LinesNotDerivables::__anon752d7e5d0102(int32 CurveIndex, TArray<double>& NotDerivables)
```

Лямбда AST · строки 15–25

```
14 Захват лямбды — [&]
16 Вызывает Curves[CurveIndex]->FindNotDerivableCoordinates(InDerivativeOrder, NotDerivables)
18 Объявляет — double ULength = Curves[CurveIndex]->GetUMax() - Curves[CurveIndex]->GetUMin();
19 Объявляет — double UMin = Curves[CurveIndex]->GetUMin();
21 Перебор — for (double& NotDerivableU : NotDerivables)
23   Записывает в NotDerivableU значение (NotDerivableU - UMin) / ULength
```

<a id="sym-1274117"></a>

## UE::CADKernel::FRuledSurface::EvaluatePoint

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/RuledSurface.cpp, строка 35 · function

```
void UE::CADKernel::FRuledSurface::EvaluatePoint(const FVector2d & InPoint2D,FSurfacicPoint & OutPoint3D,int32 InDerivativeOrder) const
```

AST · строки 35–60

```
37 Объявляет — double CoordinateCurve0 = Curves[0]->GetBoundary().Min + InPoint2D.X * (Curves[0]->GetBoundary().Max - Curves[0]->GetBoundary().Min);
38 Объявляет — double CoordinateCurve1 = Curves[1]->GetBoundary().Min + InPoint2D.X * (Curves[1]->GetBoundary().Max - Curves[1]->GetBoundary().Min);
40 Объявляет — FCurvePoint CurvePoint[2];
41 Вызывает Curves[0]->EvaluatePoint(CoordinateCurve0, CurvePoint[0], InDerivativeOrder)
42 Вызывает Curves[1]->EvaluatePoint(CoordinateCurve1, CurvePoint[1], InDerivativeOrder)
44 Записывает в OutPoint3D.GradientV значение CurvePoint[1].Point - CurvePoint[0].Point
46 Записывает в OutPoint3D.DerivativeOrder значение InDerivativeOrder
47 Записывает в OutPoint3D.Point значение CurvePoint[0].Point + OutPoint3D.GradientV * InPoint2D.Y
49 Если (InDerivativeOrder > 0)
51   Записывает в OutPoint3D.LaplacianUV значение CurvePoint[1].Gradient - CurvePoint[0].Gradient
52   Записывает в OutPoint3D.GradientU значение CurvePoint[0].Gradient + InPoint2D.Y * OutPoint3D.LaplacianUV
54   Если (InDerivativeOrder > 1)
56     Записывает в OutPoint3D.LaplacianU значение CurvePoint[0].Laplacian + InPoint2D.Y * (CurvePoint[1].Laplacian - CurvePoint[0].Laplacian)
57     Записывает в OutPoint3D.LaplacianV значение FVector(0.0, 0.0, 0.0)
```

<a id="sym-1274118"></a>

## UE::CADKernel::FRuledSurface::EvaluatePointGrid

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/RuledSurface.cpp, строка 62 · function

```
void UE::CADKernel::FRuledSurface::EvaluatePointGrid(const FCoordinateGrid & Coordinates,FSurfacicSampling & OutPoints,bool bComputeNormals) const
```

AST · строки 62–118

```
64 Записывает в OutPoints.bWithNormals значение bComputeNormals
66 Объявляет — int32 PointCount = Coordinates.Count();
68 Вызывает OutPoints.Set2DCoordinates(Coordinates)
70 Объявляет — int32 DerivativeOrder = bComputeNormals ? 1 : 0;
72 Объявляет — TFunction<void(TSharedPtr<FCurve>, TArray<FCurvePoint>&)> ComputeCurveCoords = [&](TSharedPtr<FCurve> Curve, TArray<FCurvePoint>& Points) { TArray<double> OutCurveCoords; OutCurveCoords.Empty(Coordinates.IsoCount(EIso::IsoU)); const double Min = Curve->GetBoundary().Min; const double ParametricLength = Curve->GetBoundary().Length(); for (const double Coord : Coordinates[EIso::IsoU]) { OutCurveCoords.Emplace(Min + Coord * ParametricLength); } Curve->EvaluatePoints(OutCurveCoords, Points, DerivativeOrder); };
87 Объявляет — TArray<FCurvePoint> CurveCoords[2];
88 Объявляет — TArray<FCurvePoint> CurveGradients[2];
89 Вызывает ComputeCurveCoords(Curves[0], CurveCoords[0])
90 Вызывает ComputeCurveCoords(Curves[1], CurveCoords[1])
92 Объявляет — int32 UCount = Coordinates.IsoCount(EIso::IsoU);
93 Объявляет — int32 VCount = Coordinates.IsoCount(EIso::IsoV);
95 Вызывает OutPoints.SetNum(PointCount)
97 Цикл — for (int32 Undex = 0; Undex < Coordinates.IsoCount(EIso::IsoU); Undex++)
99   Объявляет — FVector GradientV = CurveCoords[1][Undex].Point - CurveCoords[0][Undex].Point;
101   Цикл — for (int32 Vndex = 0, Index = Undex; Vndex < VCount; ++Vndex)
103     Записывает в OutPoints.Points3D[Index] значение CurveCoords[0][Undex].Point + GradientV * Coordinates[EIso::IsoV][Vndex]
104     Обновляет Index операцией += с UCount
107   Если (bComputeNormals)
109     Цикл — for (int32 Vndex = 0, Index = Undex; Vndex < VCount; ++Vndex)
111       Объявляет — FVector GradientU = CurveCoords[0][Undex].Gradient + Coordinates[EIso::IsoV][Vndex] * (CurveCoords[1][Undex].Gradient - CurveCoords[0][Undex].Gradient);
112       Записывает в OutPoints.Normals[Index] значение (FVector3f)(GradientU ^ GradientV)
113       Обновляет Index операцией += с UCount
116   Вызывает OutPoints.NormalizeNormals()
```

<a id="sym-1274119"></a>

## UE::CADKernel::FRuledSurface::EvaluatePointGrid::__anon752d7e5d0202

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/RuledSurface.cpp, строка 73 · function

```
UE::CADKernel::FRuledSurface::EvaluatePointGrid::__anon752d7e5d0202(TSharedPtr<FCurve> Curve, TArray<FCurvePoint>& Points)
```

Лямбда AST · строки 73–84

```
72 Захват лямбды — [&]
74 Объявляет — TArray<double> OutCurveCoords;
75 Вызывает OutCurveCoords.Empty(Coordinates.IsoCount(EIso::IsoU))
76 Объявляет — const double Min = Curve->GetBoundary().Min;
77 Объявляет — const double ParametricLength = Curve->GetBoundary().Length();
79 Перебор — for (const double Coord : Coordinates[EIso::IsoU])
81   Вызывает OutCurveCoords.Emplace(Min + Coord * ParametricLength)
83 Вызывает Curve->EvaluatePoints(OutCurveCoords, Points, DerivativeOrder)
```

<a id="sym-1274120"></a>

## UE::CADKernel::FRuledSurface::Presample

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/RuledSurface.cpp, строка 120 · function

```
void UE::CADKernel::FRuledSurface::Presample(const FSurfacicBoundary & InBoundaries,FCoordinateGrid & Coordinates)
```

AST · строки 120–146

```
122 Объявляет — TFunction<void(int32, TArray<double>&)> PresampleCurve = [&](int32 CurveIndex, TArray<double>& Sample) { Curves[CurveIndex]->Presample(Sample, Tolerance3D); double ULength = Curves[CurveIndex]->GetUMax() - Curves[CurveIndex]->GetUMin(); double UMin = Curves[CurveIndex]->GetUMin(); for (double& Coordinate : Sample) { Coordinate = (Coordinate - UMin) / ULength; } };
135 Вызывает PresampleCurve(0, Coordinates[EIso::IsoU])
136 Объявляет — TArray<double> Curve1Sample;
137 Вызывает PresampleCurve(1, Curve1Sample)
140 Вызывает ArrayUtils::InsertInside(Coordinates[EIso::IsoU], Curve1Sample, GetIsoTolerance(IsoU))
142 Вызывает Coordinates[EIso::IsoV].Empty(3)
143 Вызывает Coordinates[EIso::IsoV].Add(InBoundaries[EIso::IsoV].Min)
144 Вызывает Coordinates[EIso::IsoV].Add((InBoundaries[EIso::IsoV].Max + InBoundaries[EIso::IsoV].Min) / 2.0)
145 Вызывает Coordinates[EIso::IsoV].Add(InBoundaries[EIso::IsoV].Max)
```

<a id="sym-1274121"></a>

## UE::CADKernel::FRuledSurface::Presample::__anon752d7e5d0302

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/RuledSurface.cpp, строка 123 · function

```
UE::CADKernel::FRuledSurface::Presample::__anon752d7e5d0302(int32 CurveIndex, TArray<double>& Sample)
```

Лямбда AST · строки 123–133

```
122 Захват лямбды — [&]
124 Вызывает Curves[CurveIndex]->Presample(Sample, Tolerance3D)
126 Объявляет — double ULength = Curves[CurveIndex]->GetUMax() - Curves[CurveIndex]->GetUMin();
127 Объявляет — double UMin = Curves[CurveIndex]->GetUMin();
129 Перебор — for (double& Coordinate : Sample)
131   Записывает в Coordinate значение (Coordinate - UMin) / ULength
```

<a id="sym-1274122"></a>

## UE::CADKernel::FRuledSurface::ApplyMatrix

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/RuledSurface.cpp, строка 148 · function

```
TSharedPtr<FEntityGeom> UE::CADKernel::FRuledSurface::ApplyMatrix(const FMatrixH & InMatrix) const
```

AST · строки 148–163

```
150 Объявляет — TSharedPtr<FCurve> TransformedCurveU = StaticCastSharedPtr<FCurve>(Curves[0]->ApplyMatrix(InMatrix));
151 Если (!TransformedCurveU.IsValid())
153   Возвращает nullptr
156 Объявляет — TSharedPtr<FCurve> TransformedCurveV = StaticCastSharedPtr<FCurve>(Curves[1]->ApplyMatrix(InMatrix));
157 Если (!TransformedCurveV.IsValid())
159   Возвращает nullptr
162 Возвращает FEntity::MakeShared<FRuledSurface>(Tolerance3D, TransformedCurveU, TransformedCurveV)
```

<a id="sym-1274123"></a>

## UE::CADKernel::FRuledSurface::GetInfo

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/RuledSurface.cpp, строка 166 · function

```
FInfoEntity & UE::CADKernel::FRuledSurface::GetInfo(FInfoEntity & Info) const
```

Границы Ctags · строки 166–170

```
168 Возвращает FSurface::GetInfo(Info).Add(TEXT("Curve 0"), Curves[0]) .Add(TEXT("Curve 1"), Curves[1])
```

<a id="sym-1274124"></a>

## UE::CADKernel::FRuledSurface::SpawnIdent

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/RuledSurface.cpp, строка 173 · function

```
void UE::CADKernel::FRuledSurface::SpawnIdent(FDatabase & Database)
```

AST · строки 173–182

```
175 Если (!FEntity::SetId(Database))
177   Завершает вызов без значения
180 Вызывает Curves[0]->SpawnIdent(Database)
181 Вызывает Curves[1]->SpawnIdent(Database)
```

<a id="sym-1274125"></a>

## UE::CADKernel::FRuledSurface::ResetMarkersRecursively

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/RuledSurface.cpp, строка 184 · function

```
void UE::CADKernel::FRuledSurface::ResetMarkersRecursively() const
```

AST · строки 184–189

```
186 Вызывает ResetMarkers()
187 Вызывает Curves[0]->ResetMarkersRecursively()
188 Вызывает Curves[1]->ResetMarkersRecursively()
```

<a id="sym-1274126"></a>

## UE::CADKernel::FRuledSurface::FRuledSurface

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/RuledSurface.h, строка 18 · function

```
UE::CADKernel::FRuledSurface::FRuledSurface(const double InToleranceGeometric,TSharedPtr<FCurve> InCurveU,TSharedPtr<FCurve> InCurveV)
```

AST · строки 18–24

```
19 Инициализирует — : FSurface(InToleranceGeometric, 0., 1., 0., 1.)
21 Записывает в Curves[0] значение InCurveU
22 Записывает в Curves[1] значение InCurveV
23 Вызывает ComputeDefaultMinToleranceIso()
```

<a id="sym-1274127"></a>

## UE::CADKernel::FRuledSurface::FRuledSurface

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/RuledSurface.h, строка 26 · prototype

```
UE::CADKernel::FRuledSurface::FRuledSurface()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1274128"></a>

## UE::CADKernel::FRuledSurface::Serialize

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/RuledSurface.h, строка 30 · function

```
void UE::CADKernel::FRuledSurface::Serialize(FCADKernelArchive & Ar)
```

AST · строки 30–35

```
32 Вызывает FSurface::Serialize(Ar)
33 Вызывает SerializeIdent(Ar, Curves[0])
34 Вызывает SerializeIdent(Ar, Curves[1])
```

<a id="sym-1274129"></a>

## UE::CADKernel::FRuledSurface::SpawnIdent

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/RuledSurface.h, строка 37 · prototype

```
void UE::CADKernel::FRuledSurface::SpawnIdent(FDatabase & Database)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274124)

<a id="sym-1274130"></a>

## UE::CADKernel::FRuledSurface::ResetMarkersRecursively

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/RuledSurface.h, строка 38 · prototype

```
void UE::CADKernel::FRuledSurface::ResetMarkersRecursively() const
```

[Разбор связанной реализации](symbols-1275.md#sym-1274125)

<a id="sym-1274131"></a>

## UE::CADKernel::FRuledSurface::GetSurfaceType

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/RuledSurface.h, строка 40 · function

```
ESurface UE::CADKernel::FRuledSurface::GetSurfaceType() const
```

AST · строки 40–43

```
42 Возвращает ESurface::Ruled
```

<a id="sym-1274132"></a>

## UE::CADKernel::FRuledSurface::GetCurve

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/RuledSurface.h, строка 45 · function

```
const TSharedPtr<FCurve> & UE::CADKernel::FRuledSurface::GetCurve(EIso Iso) const
```

Возвращает результат индексирования Curves значением Iso. Проверка допустимости индекса внутри оператора [] зависит от типа Curves.

Границы Ctags · строки 45–48

```
47 Возвращает Curves[Iso]
```

<a id="sym-1274133"></a>

## UE::CADKernel::FRuledSurface::GetInfo

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/RuledSurface.h, строка 51 · prototype

```
FInfoEntity & UE::CADKernel::FRuledSurface::GetInfo(FInfoEntity &) const
```

[Разбор связанной реализации](symbols-1275.md#sym-1274123)

<a id="sym-1274134"></a>

## UE::CADKernel::FRuledSurface::ApplyMatrix

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/RuledSurface.h, строка 54 · prototype

```
TSharedPtr<FEntityGeom> UE::CADKernel::FRuledSurface::ApplyMatrix(const FMatrixH & InMatrix) const
```

[Разбор связанной реализации](symbols-1275.md#sym-1274122)

<a id="sym-1274135"></a>

## UE::CADKernel::FRuledSurface::EvaluatePoint

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/RuledSurface.h, строка 56 · prototype

```
void UE::CADKernel::FRuledSurface::EvaluatePoint(const FVector2d & InSurfacicCoordinate,FSurfacicPoint & OutPoint3D,int32 InDerivativeOrder=0) const
```

[Разбор связанной реализации](symbols-1275.md#sym-1274117)

<a id="sym-1274136"></a>

## UE::CADKernel::FRuledSurface::EvaluatePointGrid

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/RuledSurface.h, строка 57 · prototype

```
void UE::CADKernel::FRuledSurface::EvaluatePointGrid(const FCoordinateGrid & Coordinates,FSurfacicSampling & OutPoints,bool bComputeNormals=false) const
```

[Разбор связанной реализации](symbols-1275.md#sym-1274118)

<a id="sym-1274137"></a>

## UE::CADKernel::FRuledSurface::LinesNotDerivables

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/RuledSurface.h, строка 59 · prototype

```
void UE::CADKernel::FRuledSurface::LinesNotDerivables(const FSurfacicBoundary & Bounds,int32 InDerivativeOrder,FCoordinateGrid & OutCoordinates) const
```

[Разбор связанной реализации](symbols-1275.md#sym-1274115)

<a id="sym-1274138"></a>

## UE::CADKernel::FRuledSurface::Presample

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/RuledSurface.h, строка 61 · prototype

```
void UE::CADKernel::FRuledSurface::Presample(const FSurfacicBoundary & InBoundaries,FCoordinateGrid & OutCoordinates)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274120)

<a id="sym-1274139"></a>

## UE::CADKernel::FSphericalSurface::EvaluatePointGridInCylindricalSpace

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/SphericalSurface.cpp, строка 11 · function

```
void UE::CADKernel::FSphericalSurface::EvaluatePointGridInCylindricalSpace(const FCoordinateGrid & Coordinates,TArray<FVector2d> & OutPoints) const
```

AST · строки 11–44

```
13 Объявляет — int32 PointNum = Coordinates.Count();
14 Вызывает OutPoints.Empty(PointNum)
16 Объявляет — int32 UCount = Coordinates.IsoCount(EIso::IsoU);
18 Объявляет — TArray<double> CosU;
19 Объявляет — TArray<double> SinU;
20 Вызывает CosU.Reserve(UCount)
21 Вызывает SinU.Reserve(UCount)
23 Перебор — for (double Angle : Coordinates[EIso::IsoU])
25   Вызывает CosU.Emplace(cos(Angle))
28 Перебор — for (double Angle : Coordinates[EIso::IsoU])
30   Вызывает SinU.Emplace(sin(Angle))
33 Перебор — for (double VAngle : Coordinates[EIso::IsoV])
35   Объявляет — double CosV = cos(VAngle);
36   Объявляет — double Rho = Radius * CosV;
37   Объявляет — double SwapOrientation = (VAngle < DOUBLE_PI && VAngle >= 0) ? 1.0 : -1.0;
39   Цикл — for (int32 Undex = 0; Undex < UCount; Undex++)
41     Вызывает OutPoints.Emplace(Rho * CosU[Undex] * SwapOrientation, Rho * SinU[Undex])
```

<a id="sym-1274140"></a>

## UE::CADKernel::FSphericalSurface::EvaluatePointGrid

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/SphericalSurface.cpp, строка 46 · function

```
void UE::CADKernel::FSphericalSurface::EvaluatePointGrid(const FCoordinateGrid & Coordinates,FSurfacicSampling & OutPoints,bool bComputeNormals) const
```

AST · строки 46–99

```
48 Записывает в OutPoints.bWithNormals значение bComputeNormals
50 Объявляет — int32 PointNum = Coordinates.Count();
51 Вызывает OutPoints.Reserve(PointNum)
53 Вызывает OutPoints.Set2DCoordinates(Coordinates)
55 Объявляет — int32 UCount = Coordinates.IsoCount(EIso::IsoU);
57 Объявляет — TArray<double> CosU;
58 Объявляет — TArray<double> SinU;
59 Вызывает CosU.Reserve(UCount)
60 Вызывает SinU.Reserve(UCount)
62 Перебор — for (double Angle : Coordinates[EIso::IsoU])
64   Вызывает CosU.Emplace(cos(Angle))
67 Перебор — for (double Angle : Coordinates[EIso::IsoU])
69   Вызывает SinU.Emplace(sin(Angle))
72 Перебор — for (double VAngle : Coordinates[EIso::IsoV])
74   Объявляет — double CosV = cos(VAngle);
75   Объявляет — double SinV = sin(VAngle);
76   Объявляет — double Rho = Radius * CosV;
77   Объявляет — double Height = Radius * SinV;
79   Цикл — for (int32 Undex = 0; Undex < UCount; Undex++)
81     Вызывает OutPoints.Points3D.Emplace(Rho * CosU[Undex], Rho * SinU[Undex], Height)
85 Перебор — for (FVector& Point : OutPoints.Points3D)
87   Записывает в Point значение Matrix.Multiply(Point)
90 Если (bComputeNormals)
92   Объявляет — FVector Center = Matrix.Column(3);
93   Перебор — for (FVector& Point : OutPoints.Points3D)
95     Вызывает OutPoints.Normals.Emplace(Point - Center)
97   Вызывает OutPoints.NormalizeNormals()
```

<a id="sym-1274141"></a>

## UE::CADKernel::FSphericalSurface::ApplyMatrix

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/SphericalSurface.cpp, строка 101 · function

```
TSharedPtr<FEntityGeom> UE::CADKernel::FSphericalSurface::ApplyMatrix(const FMatrixH & InMatrix) const
```

AST · строки 101–107

```
103 Объявляет — FMatrixH NewMatrix = InMatrix * Matrix;
104 Возвращает FEntity::MakeShared<FSphericalSurface>(Tolerance3D, NewMatrix, Radius, Boundary[EIso::IsoU].Min, Boundary[EIso::IsoU].Max, Boundary[EIso::IsoV].Min, Boundary[EIso::IsoV].Max)
```

<a id="sym-1274142"></a>

## UE::CADKernel::FSphericalSurface::GetInfo

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/SphericalSurface.cpp, строка 110 · function

```
FInfoEntity & UE::CADKernel::FSphericalSurface::GetInfo(FInfoEntity & Info) const
```

Границы Ctags · строки 110–119

```
112 Возвращает FSurface::GetInfo(Info) .Add(TEXT("Matrix"), Matrix) .Add(TEXT("Radius"), Radius) .Add(TEXT("MeridianStartAngle"), Boundary[EIso::IsoU].Min) .Add(TEXT("MeridianEndAngle"), Boundary[EIso::IsoU].Max) .Add(TEXT("ParallelStartAngle"), Boundary[EIso::IsoV].Min) .Add(TEXT("ParallelEndAngle"), Boundary[EIso::IsoV].Max)
```

<a id="sym-1274143"></a>

## UE::CADKernel::FSphericalSurface::FSphericalSurface

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/SphericalSurface.h, строка 23 · function

```
UE::CADKernel::FSphericalSurface::FSphericalSurface(const double InToleranceGeometric,const FMatrixH & InMatrix,double InRadius,double InParallelStartAngle=0.0,double InParallelEndAngle=DOUBLE_TWO_PI,double InMeridianStartAngle=-DOUBLE_HALF_PI,double InMeridianEndAngle=DOUBLE_HALF_PI)
```

AST · строки 23–26

```
24 Инициализирует — : FSphericalSurface(InToleranceGeometric, InMatrix, InRadius, FSurfacicBoundary(InParallelStartAngle, InParallelEndAngle, InMeridianStartAngle, InMeridianEndAngle))
25 Пустое тело функции.
```

<a id="sym-1274144"></a>

## UE::CADKernel::FSphericalSurface::FSphericalSurface

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/SphericalSurface.h, строка 41 · function

```
UE::CADKernel::FSphericalSurface::FSphericalSurface(const double InToleranceGeometric,const FMatrixH & InMatrix,double InRadius,const FSurfacicBoundary & Boundary)
```

AST · строки 41–47

```
42 Инициализирует — : FSurface(InToleranceGeometric, Boundary) , Matrix(InMatrix) , Radius(InRadius)
46 Вызывает ComputeMinToleranceIso()
```

<a id="sym-1274145"></a>

## UE::CADKernel::FSphericalSurface::FSphericalSurface

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/SphericalSurface.h, строка 49 · prototype

```
UE::CADKernel::FSphericalSurface::FSphericalSurface()
```

Явное объявление · строки 49–49

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1274146"></a>

## UE::CADKernel::FSphericalSurface::ComputeMinToleranceIso

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/SphericalSurface.h, строка 51 · function

```
void UE::CADKernel::FSphericalSurface::ComputeMinToleranceIso()
```

AST · строки 51–64

```
53 Объявляет — double Tolerance2D = Tolerance3D / Radius;
55 Объявляет — FVector Origin = Matrix.Multiply(FVector::ZeroVector);
57 Объявляет — FVector Point2DU{ 1 , 0, 0 };
58 Объявляет — FVector Point2DV{ 0, 1, 0 };
60 Объявляет — double ToleranceU = Tolerance2D / ComputeScaleAlongAxis(Point2DU, Matrix, Origin);
61 Объявляет — double ToleranceV = Tolerance2D / ComputeScaleAlongAxis(Point2DV, Matrix, Origin);
63 Вызывает MinToleranceIso.Set(ToleranceU, ToleranceV)
```

<a id="sym-1274147"></a>

## UE::CADKernel::FSphericalSurface::Serialize

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/SphericalSurface.h, строка 68 · function

```
void UE::CADKernel::FSphericalSurface::Serialize(FCADKernelArchive & Ar)
```

AST · строки 68–73

```
70 Вызывает FSurface::Serialize(Ar)
71 Операция — Ar << Matrix
72 Операция — Ar << Radius
```

<a id="sym-1274148"></a>

## UE::CADKernel::FSphericalSurface::GetSurfaceType

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/SphericalSurface.h, строка 75 · function

```
ESurface UE::CADKernel::FSphericalSurface::GetSurfaceType() const
```

AST · строки 75–78

```
77 Возвращает ESurface::Sphere
```

<a id="sym-1274149"></a>

## UE::CADKernel::FSphericalSurface::GetInfo

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/SphericalSurface.h, строка 81 · prototype

```
FInfoEntity & UE::CADKernel::FSphericalSurface::GetInfo(FInfoEntity &) const
```

[Разбор связанной реализации](symbols-1275.md#sym-1274142)

<a id="sym-1274150"></a>

## UE::CADKernel::FSphericalSurface::ApplyMatrix

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/SphericalSurface.h, строка 84 · prototype

```
TSharedPtr<FEntityGeom> UE::CADKernel::FSphericalSurface::ApplyMatrix(const FMatrixH & InMatrix) const
```

[Разбор связанной реализации](symbols-1275.md#sym-1274141)

<a id="sym-1274151"></a>

## UE::CADKernel::FSphericalSurface::EvaluatePoint

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/SphericalSurface.h, строка 86 · function

```
void UE::CADKernel::FSphericalSurface::EvaluatePoint(const FVector2d & InSurfacicCoordinate,FSurfacicPoint & OutPoint3D,int32 InDerivativeOrder=0) const
```

AST · строки 86–117

```
88 Объявляет — double CosU = cos(InSurfacicCoordinate.X);
89 Объявляет — double CosV = cos(InSurfacicCoordinate.Y);
91 Объявляет — double SinU = sin(InSurfacicCoordinate.X);
92 Объявляет — double SinV = sin(InSurfacicCoordinate.Y);
94 Записывает в OutPoint3D.DerivativeOrder значение InDerivativeOrder
95 Вызывает OutPoint3D.Point.Set(Radius * CosV * CosU, Radius * CosV * SinU, Radius * SinV)
96 Записывает в OutPoint3D.Point значение Matrix.Multiply(OutPoint3D.Point)
98 Если (InDerivativeOrder > 0)
100   Записывает в OutPoint3D.GradientU значение FVector(-Radius * CosV * SinU, Radius * CosV * CosU, 0.0)
101   Записывает в OutPoint3D.GradientV значение FVector(-Radius * SinV * CosU, -Radius * SinV * SinU, Radius * CosV)
103   Записывает в OutPoint3D.GradientU значение Matrix.MultiplyVector(OutPoint3D.GradientU)
104   Записывает в OutPoint3D.GradientV значение Matrix.MultiplyVector(OutPoint3D.GradientV)
107 Если (InDerivativeOrder > 1)
109   Записывает в OutPoint3D.LaplacianU значение FVector(-Radius * CosV * CosU, -Radius * CosV * SinU, 0.0)
110   Записывает в OutPoint3D.LaplacianV значение FVector(OutPoint3D.LaplacianU.X, OutPoint3D.LaplacianU.Y, -Radius * SinV)
111   Записывает в OutPoint3D.LaplacianUV значение FVector(Radius * SinV * SinU, -Radius * SinV * CosU, 0.)
113   Записывает в OutPoint3D.LaplacianU значение Matrix.MultiplyVector(OutPoint3D.LaplacianU)
114   Записывает в OutPoint3D.LaplacianV значение Matrix.MultiplyVector(OutPoint3D.LaplacianV)
115   Записывает в OutPoint3D.LaplacianUV значение Matrix.MultiplyVector(OutPoint3D.LaplacianUV)
```

<a id="sym-1274152"></a>

## UE::CADKernel::FSphericalSurface::EvaluatePointGrid

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/SphericalSurface.h, строка 119 · prototype

```
void UE::CADKernel::FSphericalSurface::EvaluatePointGrid(const FCoordinateGrid & Coordinates,FSurfacicSampling & OutPoints,bool bComputeNormals=false) const
```

[Разбор связанной реализации](symbols-1275.md#sym-1274140)

<a id="sym-1274153"></a>

## UE::CADKernel::FSphericalSurface::EvaluatePointInCylindricalSpace

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/SphericalSurface.h, строка 121 · function

```
FVector2d UE::CADKernel::FSphericalSurface::EvaluatePointInCylindricalSpace(const FVector2d & InSurfacicCoordinate) const
```

AST · строки 121–130

```
123 Объявляет — double CosU = cos(InSurfacicCoordinate.X);
124 Объявляет — double CosV = cos(InSurfacicCoordinate.Y);
126 Объявляет — double SinU = sin(InSurfacicCoordinate.X);
127 Объявляет — double SwapOrientation = (InSurfacicCoordinate.Y < DOUBLE_PI&& InSurfacicCoordinate.Y >= 0) ? 1.0 : -1.0;
129 Возвращает FVector2d(Radius * CosV * CosU * SwapOrientation, Radius * CosV * SinU)
```

<a id="sym-1274154"></a>

## UE::CADKernel::FSphericalSurface::EvaluatePointGridInCylindricalSpace

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/SphericalSurface.h, строка 132 · prototype

```
void UE::CADKernel::FSphericalSurface::EvaluatePointGridInCylindricalSpace(const FCoordinateGrid & Coordinates,TArray<FVector2d> &) const
```

[Разбор связанной реализации](symbols-1275.md#sym-1274139)

<a id="sym-1274155"></a>

## UE::CADKernel::FSphericalSurface::Presample

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/SphericalSurface.h, строка 134 · function

```
void UE::CADKernel::FSphericalSurface::Presample(const FSurfacicBoundary & InBoundaries,FCoordinateGrid & OutCoordinates)
```

AST · строки 134–138

```
136 Вызывает PresampleIsoCircle(InBoundaries, OutCoordinates, EIso::IsoU)
137 Вызывает PresampleIsoCircle(InBoundaries, OutCoordinates, EIso::IsoV)
```

<a id="sym-1274156"></a>

## UE::CADKernel::FSurface::GetInfo

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/Surface.cpp, строка 15 · function

```
FInfoEntity & UE::CADKernel::FSurface::GetInfo(FInfoEntity & Info) const
```

Границы Ctags · строки 15–21

```
17 Возвращает FEntityGeom::GetInfo(Info) .Add(TEXT("Surface type"), SurfacesTypesNames[(uint8)GetSurfaceType()]) .Add(TEXT("Boundary"), Boundary) .Add(TEXT("MinToleranceIso"), (FVector2d)*MinToleranceIso)
```

<a id="sym-1274157"></a>

## UE::CADKernel::FSurface::Sample

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/Surface.cpp, строка 24 · function

```
void UE::CADKernel::FSurface::Sample(const FSurfacicBoundary & InBoundary,int32 NumberOfSubdivisions[2],FCoordinateGrid & OutCoordinateSampling) const
```

AST · строки 24–39

```
26 Цикл — for (int32 Index = EIso::IsoU; Index <= EIso::IsoV; Index++)
28   Объявляет — EIso Iso = (EIso)Index;
29   Объявляет — double Step = (InBoundary[Iso].Max - InBoundary[Iso].Min) / ((double)(NumberOfSubdivisions[Iso] - 1));
31   Вызывает OutCoordinateSampling[Iso].Empty(NumberOfSubdivisions[Iso])
32   Объявляет — double Value = InBoundary[Iso].Min;
33   Цикл — for (int32 Kndex = 0; Kndex < NumberOfSubdivisions[Iso]; Kndex++)
35     Вызывает OutCoordinateSampling[Iso].Add(Value)
36     Обновляет Value операцией += с Step
```

<a id="sym-1274158"></a>

## UE::CADKernel::FSurface::Sample

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/Surface.cpp, строка 41 · function

```
void UE::CADKernel::FSurface::Sample(const FSurfacicBoundary & Bounds,int32 NumberOfSubdivisions[2],FSurfacicSampling & OutPointSampling) const
```

AST · строки 41–46

```
43 Объявляет — FCoordinateGrid CoordinateSampling;
44 Вызывает Sample(Bounds, NumberOfSubdivisions, CoordinateSampling)
45 Вызывает EvaluatePointGrid(CoordinateSampling, OutPointSampling)
```

<a id="sym-1274159"></a>

## UE::CADKernel::FSurface::Presample

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/Surface.cpp, строка 48 · function

```
void UE::CADKernel::FSurface::Presample(const FSurfacicBoundary & InBoundaries,FCoordinateGrid & OutCoordinates)
```

AST · строки 48–53

```
50 Объявляет — FPolyline3D TemporaryPolyline;
51 Объявляет — FSurfaceSamplerOnParam Sampler(*this, InBoundaries, Tolerance3D * 10, Tolerance3D, TemporaryPolyline, OutCoordinates);
52 Вызывает Sampler.Sample()
```

<a id="sym-1274160"></a>

## UE::CADKernel::FSurface::EvaluatePoints

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/Surface.cpp, строка 55 · function

```
void UE::CADKernel::FSurface::EvaluatePoints(const TArray<FVector2d> & InSurfacicCoordinates,TArray<FSurfacicPoint> & OutPoint3D,int32 InDerivativeOrder) const
```

AST · строки 55–62

```
57 Вызывает OutPoint3D.SetNum(InSurfacicCoordinates.Num())
58 Цикл — for (int32 Index = 0; Index < InSurfacicCoordinates.Num(); ++Index)
60   Вызывает EvaluatePoint(InSurfacicCoordinates[Index], OutPoint3D[Index], InDerivativeOrder)
```

<a id="sym-1274161"></a>

## UE::CADKernel::FSurface::EvaluatePoints

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/Surface.cpp, строка 64 · function

```
void UE::CADKernel::FSurface::EvaluatePoints(const TArray<FCurvePoint2D> & InSurfacicCoordinates,TArray<FSurfacicPoint> & OutPoint3D,int32 InDerivativeOrder) const
```

AST · строки 64–71

```
66 Вызывает OutPoint3D.SetNum(InSurfacicCoordinates.Num())
67 Цикл — for (int32 Index = 0; Index < InSurfacicCoordinates.Num(); Index++)
69   Вызывает EvaluatePoint(InSurfacicCoordinates[Index].Point, OutPoint3D[Index], InDerivativeOrder)
```

<a id="sym-1274162"></a>

## UE::CADKernel::FSurface::EvaluatePoints

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/Surface.cpp, строка 73 · function

```
void UE::CADKernel::FSurface::EvaluatePoints(const TArray<FCurvePoint2D> & InSurfacicCoordinates,TArray<FCurvePoint> & OutPoints3D,int32 InDerivativeOrder) const
```

AST · строки 73–82

```
75 Вызывает OutPoints3D.SetNum(InSurfacicCoordinates.Num())
76 Объявляет — TArray<FSurfacicPoint> SurfacicPoints3D;
77 Вызывает EvaluatePoints(InSurfacicCoordinates, SurfacicPoints3D, InDerivativeOrder)
78 Цикл — for (int32 Index = 0; Index < InSurfacicCoordinates.Num(); ++Index)
80   Вызывает OutPoints3D[Index].Combine(InSurfacicCoordinates[Index], SurfacicPoints3D[Index])
```

<a id="sym-1274163"></a>

## UE::CADKernel::FSurface::EvaluatePoints

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/Surface.cpp, строка 84 · function

```
void UE::CADKernel::FSurface::EvaluatePoints(FSurfacicPolyline & Polyline) const
```

AST · строки 84–109

```
86 Объявляет — int32 DerivativeOrder = Polyline.bWithNormals ? 1 : 0;
88 Объявляет — TArray<FSurfacicPoint> Point3D;
89 Вызывает EvaluatePoints(Polyline.Points2D, Point3D, DerivativeOrder)
91 Вызывает Polyline.Points3D.Empty(Polyline.Points2D.Num())
92 Перебор — for (FSurfacicPoint Point : Point3D)
94   Вызывает Polyline.Points3D.Emplace(Point.Point)
97 Если (Polyline.bWithNormals)
99   Вызывает Polyline.Normals.Empty(Polyline.Points2D.Num())
100   Перебор — for (FSurfacicPoint Point : Point3D)
102     Вызывает Polyline.Normals.Emplace(Point.GradientU ^ Point.GradientV)
104   Перебор — for (FVector3f Normal : Polyline.Normals)
106     Вызывает Normal.Normalize()
```

<a id="sym-1274164"></a>

## UE::CADKernel::FSurface::EvaluatePoints

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/Surface.cpp, строка 111 · function

```
void UE::CADKernel::FSurface::EvaluatePoints(const TArray<FCurvePoint2D> & InPoints2D,FSurfacicPolyline & Polyline) const
```

AST · строки 111–147

```
113 Объявляет — int32 DerivativeOrder = 1;
115 Объявляет — TArray<FSurfacicPoint> Points3D;
116 Вызывает EvaluatePoints(InPoints2D, Points3D, DerivativeOrder)
118 Вызывает Polyline.Points2D.Empty(InPoints2D.Num())
119 Вызывает Polyline.Points3D.Empty(InPoints2D.Num())
120 Вызывает Polyline.Tangents.Empty(InPoints2D.Num())
121 Вызывает Polyline.Normals.Empty(InPoints2D.Num())
123 Перебор — for (const FCurvePoint2D& Point : InPoints2D)
125   Вызывает Polyline.Points2D.Emplace(Point.Point)
128 Перебор — for (const FSurfacicPoint& Point : Points3D)
130   Вызывает Polyline.Points3D.Emplace(Point.Point)
133 Цикл — for (int32 Index = 0; Index < InPoints2D.Num(); ++Index)
135   Вызывает Polyline.Tangents.Emplace(Points3D[Index].GradientU * InPoints2D[Index].Gradient.X + Points3D[Index].GradientV * InPoints2D[Index].Gradient.Y)
138 Перебор — for (const FSurfacicPoint& Point : Points3D)
140   Вызывает Polyline.Normals.Emplace(Point.GradientU ^ Point.GradientV)
143 Перебор — for (FVector3f& Normal : Polyline.Normals)
145   Вызывает Normal.Normalize()
```

<a id="sym-1274165"></a>

## UE::CADKernel::FSurface::EvaluateNormals

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/Surface.cpp, строка 149 · function

```
void UE::CADKernel::FSurface::EvaluateNormals(const TArray<FVector2d> & InPoints2D,TArray<FVector3f> & Normals) const
```

AST · строки 149–166

```
151 Объявляет — int32 DerivativeOrder = 1;
152 Объявляет — TArray<FSurfacicPoint> Points3D;
153 Вызывает EvaluatePoints(InPoints2D, Points3D, DerivativeOrder)
155 Вызывает Normals.Empty(InPoints2D.Num())
157 Перебор — for (const FSurfacicPoint& Point : Points3D)
159   Вызывает Normals.Emplace(Point.GradientU ^ Point.GradientV)
162 Перебор — for (FVector3f& Normal : Normals)
164   Вызывает Normal.Normalize()
```

<a id="sym-1274166"></a>

## UE::CADKernel::FSurface::EvaluatePointGrid

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/Surface.cpp, строка 168 · function

```
void UE::CADKernel::FSurface::EvaluatePointGrid(const FCoordinateGrid & Coordinates,FSurfacicSampling & OutPoints,bool bComputeNormals) const
```

AST · строки 168–194

```
170 Вызывает OutPoints.Reserve(Coordinates.Count())
172 Вызывает OutPoints.Set2DCoordinates(Coordinates)
174 Объявляет — int32 DerivativeOrder = bComputeNormals ? 1 : 0;
175 Объявляет — TArray<FSurfacicPoint> Point3D;
176 Вызывает EvaluatePoints(OutPoints.Points2D, Point3D, DerivativeOrder)
178 Записывает в OutPoints.bWithNormals значение bComputeNormals
180 Перебор — for (FSurfacicPoint Point : Point3D)
182   Вызывает OutPoints.Points3D.Emplace(Point.Point)
185 Если (bComputeNormals)
187   Перебор — for (FSurfacicPoint Point : Point3D)
189     Объявляет — const FVector Normal = Point.GradientU ^ Point.GradientV;
190     Вызывает OutPoints.Normals.Emplace(Normal)
192   Вызывает OutPoints.NormalizeNormals()
```

<a id="sym-1274167"></a>

## UE::CADKernel::FSurface::EvaluateGrid

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/Surface.cpp, строка 196 · function

```
void UE::CADKernel::FSurface::EvaluateGrid(FGrid & Grid) const
```

AST · строки 196–205

```
198 Объявляет — FSurfacicSampling OutPoints;
200 Объявляет — const FCoordinateGrid& CoordinateGrid = Grid.GetCuttingCoordinates();
201 Вызывает EvaluatePointGrid(CoordinateGrid, OutPoints, true)
203 Записывает в Grid.GetInner3DPoints() значение MoveTemp(OutPoints.Points3D)
204 Записывает в Grid.GetNormals() значение MoveTemp(OutPoints.Normals)
```

<a id="sym-1274168"></a>

## UE::CADKernel::FSurface::MakeBezierSurface

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/SurfaceMaker.cpp, строка 22 · function

```
TSharedPtr<FSurface> UE::CADKernel::FSurface::MakeBezierSurface(const double InToleranceGeometric,int32 InUDegre,int32 InVDegre,const TArray<FVector> & InPoles)
```

AST · строки 22–25

```
24 Возвращает UE::CADKernel::FEntity::MakeShared<UE::CADKernel::FBezierSurface>(InToleranceGeometric, InUDegre, InVDegre, InPoles)
```

<a id="sym-1274169"></a>

## UE::CADKernel::FSurface::MakeConeSurface

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/SurfaceMaker.cpp, строка 27 · function

```
TSharedPtr<FSurface> UE::CADKernel::FSurface::MakeConeSurface(const double InToleranceGeometric,const FMatrixH & InMatrix,double InStartRadius,double InConeAngle,const FSurfacicBoundary & InBoundary)
```

AST · строки 27–30

```
29 Возвращает UE::CADKernel::FEntity::MakeShared<UE::CADKernel::FConeSurface>(InToleranceGeometric, InMatrix, InStartRadius, InConeAngle, InBoundary)
```

<a id="sym-1274170"></a>

## UE::CADKernel::FSurface::MakeCylinderSurface

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/SurfaceMaker.cpp, строка 32 · function

```
TSharedPtr<FSurface> UE::CADKernel::FSurface::MakeCylinderSurface(const double InToleranceGeometric,const FMatrixH & InMatrix,const double InRadius,const FSurfacicBoundary & InBoundary)
```

AST · строки 32–35

```
34 Возвращает UE::CADKernel::FEntity::MakeShared<UE::CADKernel::FCylinderSurface>(InToleranceGeometric, InMatrix, InRadius, InBoundary)
```

<a id="sym-1274171"></a>

## UE::CADKernel::FSurface::MakeNurbsSurface

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/SurfaceMaker.cpp, строка 37 · function

```
TSharedPtr<FSurface> UE::CADKernel::FSurface::MakeNurbsSurface(const double InToleranceGeometric,const FNurbsSurfaceHomogeneousData & NurbsData)
```

AST · строки 37–40

```
39 Возвращает UE::CADKernel::FEntity::MakeShared<UE::CADKernel::FNURBSSurface>(InToleranceGeometric, NurbsData)
```

<a id="sym-1274172"></a>

## UE::CADKernel::FSurface::MakeNurbsSurface

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/SurfaceMaker.cpp, строка 42 · function

```
TSharedPtr<FSurface> UE::CADKernel::FSurface::MakeNurbsSurface(const double InToleranceGeometric,const FNurbsSurfaceData & NurbsData)
```

AST · строки 42–45

```
44 Возвращает UE::CADKernel::FEntity::MakeShared<UE::CADKernel::FNURBSSurface>(InToleranceGeometric, NurbsData)
```

<a id="sym-1274173"></a>

## UE::CADKernel::FSurface::MakePlaneSurface

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/SurfaceMaker.cpp, строка 47 · function

```
TSharedPtr<FSurface> UE::CADKernel::FSurface::MakePlaneSurface(const double InToleranceGeometric,const FMatrixH & InMatrix,const FSurfacicBoundary & InBoundary)
```

AST · строки 47–50

```
49 Возвращает UE::CADKernel::FEntity::MakeShared<UE::CADKernel::FPlaneSurface>(InToleranceGeometric, InMatrix, InBoundary)
```

<a id="sym-1274174"></a>

## UE::CADKernel::FSurface::MakeSphericalSurface

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/SurfaceMaker.cpp, строка 52 · function

```
TSharedPtr<FSurface> UE::CADKernel::FSurface::MakeSphericalSurface(const double InToleranceGeometric,const FMatrixH & InMatrix,double InRadius,const FSurfacicBoundary & InBoundary)
```

AST · строки 52–55

```
54 Возвращает UE::CADKernel::FEntity::MakeShared<UE::CADKernel::FSphericalSurface>(InToleranceGeometric, InMatrix, InRadius, InBoundary)
```

<a id="sym-1274175"></a>

## UE::CADKernel::FSurface::MakeTorusSurface

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/SurfaceMaker.cpp, строка 57 · function

```
TSharedPtr<FSurface> UE::CADKernel::FSurface::MakeTorusSurface(const double InToleranceGeometric,const FMatrixH & InMatrix,double InMajorRadius,double InMinorRadius,const FSurfacicBoundary & InBoundary)
```

AST · строки 57–60

```
59 Возвращает UE::CADKernel::FEntity::MakeShared<UE::CADKernel::FTorusSurface>(InToleranceGeometric, InMatrix, InMajorRadius, InMinorRadius, InBoundary)
```

<a id="sym-1274176"></a>

## UE::CADKernel::FSurface::Deserialize

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/SurfaceSerialize.cpp, строка 24 · function

```
TSharedPtr<FSurface> UE::CADKernel::FSurface::Deserialize(FCADKernelArchive & Archive)
```

AST · строки 24–60

```
26 Объявляет — ESurface SurfaceType = ESurface::None;
27 Операция — Archive << SurfaceType
29 Выбор ветви — switch (SurfaceType)
31   Ветка ESurface::Bezier
32     Возвращает FEntity::MakeShared<FBezierSurface>(Archive)
33   Ветка ESurface::Cone
34     Возвращает FEntity::MakeShared<FConeSurface>(Archive)
35   Ветка ESurface::Composite
36     Возвращает FEntity::MakeShared<FCompositeSurface>(Archive)
37   Ветка ESurface::Coons
38     Возвращает FEntity::MakeShared<FCoonsSurface>(Archive)
39   Ветка ESurface::Cylinder
40     Возвращает FEntity::MakeShared<FCylinderSurface>(Archive)
41   Ветка ESurface::Nurbs
42     Возвращает FEntity::MakeShared<FNURBSSurface>(Archive)
43   Ветка ESurface::Offset
44     Возвращает FEntity::MakeShared<FOffsetSurface>(Archive)
45   Ветка ESurface::Plane
46     Возвращает FEntity::MakeShared<FPlaneSurface>(Archive)
47   Ветка ESurface::Revolution
48     Возвращает FEntity::MakeShared<FRevolutionSurface>(Archive)
49   Ветка ESurface::Ruled
50     Возвращает FEntity::MakeShared<FRuledSurface>(Archive)
51   Ветка ESurface::Sphere
52     Возвращает FEntity::MakeShared<FSphericalSurface>(Archive)
53   Ветка ESurface::TabulatedCylinder
54     Возвращает FEntity::MakeShared<FTabulatedCylinderSurface>(Archive)
55   Ветка ESurface::Torus
56     Возвращает FEntity::MakeShared<FTorusSurface>(Archive)
57   Ветка default
58     Возвращает TSharedPtr<FSurface>()
```

<a id="sym-1274177"></a>

## UE::CADKernel::SurfaceUtilities::GetPoles

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/SurfaceUtilities.cpp, строка 14 · function

```
TArray<TArray<FVector3f>> UE::CADKernel::SurfaceUtilities::GetPoles(const UE::CADKernel::FSurface & Surface)
```

AST · строки 14–21

```
16 Объявляет — using namespace UE::CADKernel;
18 Объявляет — TArray<TArray<FVector3f>> Poles;
20 Возвращает Poles
```

<a id="sym-1274178"></a>

## UE::CADKernel::SurfaceUtilities::AreControlPointsPlanar

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/SurfaceUtilities.cpp, строка 23 · function

```
bool UE::CADKernel::SurfaceUtilities::AreControlPointsPlanar(const TArray<FVector> & Poles,int32 UPoleCount)
```

AST · строки 23–42

```
25 Объявляет — using namespace UE::CADKernel;
27 Объявляет — const FVector Origin(Poles[0].X, Poles[0].Y, Poles[0].Z);
28 Объявляет — const FVector UDir(Poles[1].X, Poles[1].Y, Poles[1].Z);
29 Объявляет — const FVector VDir(Poles[UPoleCount].X, Poles[UPoleCount].Y, Poles[UPoleCount].Z);
30 Объявляет — const FVector Normal = ((UDir - Origin) ^ (VDir - Origin)).GetSafeNormal();
32 Цикл — for (int32 Index = 1; Index < Poles.Num(); ++Index)
34   Объявляет — const double Dot = Normal | (FVector(Poles[Index].X, Poles[Index].Y, Poles[Index].Z) - Origin).GetSafeNormal();
35   Если (FMath::Abs(Dot) > 0.01745241 /* Angle between Normal and segment is more than 89 degrees */)
37     Возвращает false
41 Возвращает true
```

<a id="sym-1274179"></a>

## UE::CADKernel::SurfaceUtilities::IsSurfacePlanar

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/SurfaceUtilities.cpp, строка 44 · function

```
bool UE::CADKernel::SurfaceUtilities::IsSurfacePlanar(const UE::CADKernel::FBezierSurface & Surface)
```

AST · строки 44–52

```
46 Если (Surface.GetUDegree() == 1 && Surface.GetVDegree() == 1)
48   Возвращает true
51 Возвращает AreControlPointsPlanar(Surface.GetPoles(), Surface.GetUDegree() + 1)
```

<a id="sym-1274180"></a>

## UE::CADKernel::SurfaceUtilities::IsSurfacePlanar

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/SurfaceUtilities.cpp, строка 54 · function

```
bool UE::CADKernel::SurfaceUtilities::IsSurfacePlanar(const UE::CADKernel::FNURBSSurface & Surface)
```

AST · строки 54–68

```
56 Если (Surface.GetDegree(EIso::IsoU) == 1 && Surface.GetDegree(EIso::IsoV) == 1)
58   Возвращает true
62 Если (Surface.IsRational())
64   Возвращает false
67 Возвращает AreControlPointsPlanar(Surface.GetPoles(), Surface.GetPoleCount(EIso::IsoU))
```

<a id="sym-1274181"></a>

## UE::CADKernel::SurfaceUtilities::IsPlanar

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/SurfaceUtilities.cpp, строка 70 · function

```
bool UE::CADKernel::SurfaceUtilities::IsPlanar(const UE::CADKernel::FSurface & Surface)
```

AST · строки 70–105

```
72 Объявляет — using namespace UE::CADKernel;
74 Выбор ветви — switch (Surface.GetSurfaceType())
76   Ветка ESurface::Nurbs
77     Возвращает IsSurfacePlanar(static_cast<const FNURBSSurface&>(Surface))
79   Ветка ESurface::Bezier
80     Возвращает IsSurfacePlanar(static_cast<const FBezierSurface&>(Surface))
82   Ветка ESurface::Offset
83     Возвращает IsPlanar(*static_cast<const FOffsetSurface&>(Surface).GetBaseSurface())
85   Ветка ESurface::Composite
86   Ветка ESurface::Cone
87   Ветка ESurface::Coons
88   Ветка ESurface::Cylinder
89   Ветка ESurface::Revolution
90   Ветка ESurface::Ruled
91   Ветка ESurface::Sphere
92   Ветка ESurface::TabulatedCylinder
93   Ветка ESurface::Torus
94     Возвращает false
96   Ветка ESurface::Plane
97     Возвращает true
99   Ветка default
100     Вызывает ensureCADKernel(false)
101     Выходит из ближайшего цикла или switch — break;
104 Возвращает false
```

<a id="sym-1274182"></a>

## UE::CADKernel::FTabulatedCylinderSurface::SpawnIdent

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/TabulatedCylinderSurface.cpp, строка 12 · function

```
void UE::CADKernel::FTabulatedCylinderSurface::SpawnIdent(FDatabase & Database)
```

AST · строки 12–20

```
14 Если (!FEntity::SetId(Database))
16   Завершает вызов без значения
19 Вызывает GuideCurve->SpawnIdent(Database)
```

<a id="sym-1274183"></a>

## UE::CADKernel::FTabulatedCylinderSurface::ResetMarkersRecursively

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/TabulatedCylinderSurface.cpp, строка 22 · function

```
void UE::CADKernel::FTabulatedCylinderSurface::ResetMarkersRecursively() const
```

AST · строки 22–26

```
24 Вызывает ResetMarkers()
25 Вызывает GuideCurve->ResetMarkersRecursively()
```

<a id="sym-1274184"></a>

## UE::CADKernel::FTabulatedCylinderSurface::EvaluatePoint

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/TabulatedCylinderSurface.cpp, строка 28 · function

```
void UE::CADKernel::FTabulatedCylinderSurface::EvaluatePoint(const FVector2d & InSurfacicCoordinate,FSurfacicPoint & OutPoint3D,int32 InDerivativeOrder) const
```

AST · строки 28–50

```
30 Объявляет — const FLinearBoundary& CurveBounds = GuideCurve->GetBoundary();
32 Объявляет — FCurvePoint PointU;
33 Вызывает GuideCurve->EvaluatePoint(CurveBounds.GetAt(InSurfacicCoordinate.X), PointU, InDerivativeOrder)
35 Записывает в OutPoint3D.DerivativeOrder значение InDerivativeOrder
36 Записывает в OutPoint3D.Point значение PointU.Point + DirectorVector * InSurfacicCoordinate.Y
38 Если (InDerivativeOrder > 0)
40   Записывает в OutPoint3D.GradientU значение PointU.Gradient * CurveBounds.Length()
41   Записывает в OutPoint3D.GradientV значение DirectorVector
43   Если (InDerivativeOrder > 1)
45     Записывает в OutPoint3D.LaplacianU значение PointU.Laplacian * FMath::Square(CurveBounds.Length())
46     Записывает в OutPoint3D.LaplacianV значение FVector::ZeroVector
47     Записывает в OutPoint3D.LaplacianUV значение FVector::ZeroVector
```

<a id="sym-1274185"></a>

## UE::CADKernel::FTabulatedCylinderSurface::EvaluatePointGrid

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/TabulatedCylinderSurface.cpp, строка 52 · function

```
void UE::CADKernel::FTabulatedCylinderSurface::EvaluatePointGrid(const FCoordinateGrid & Coordinates,FSurfacicSampling & OutPoints,bool bComputeNormals) const
```

AST · строки 52–92

```
54 Записывает в OutPoints.bWithNormals значение bComputeNormals
56 Объявляет — int32 PointNum = Coordinates.Count();
57 Вызывает OutPoints.Reserve(PointNum)
59 Вызывает OutPoints.Set2DCoordinates(Coordinates)
61 Объявляет — int32 DerivativeOrder = bComputeNormals ? 1 : 0;
62 Объявляет — TArray<FCurvePoint> GuidePoints;
63 Вызывает GuideCurve->EvaluatePoints(Coordinates[EIso::IsoU], GuidePoints, DerivativeOrder)
65 Перебор — for (double VCoordinate : Coordinates[EIso::IsoV])
67   Перебор — for (const FCurvePoint& Point : GuidePoints)
69     Вызывает OutPoints.Points3D.Emplace(Point.Point + DirectorVector * VCoordinate)
73 Если (bComputeNormals)
75   Вызывает OutPoints.Normals.SetNum(PointNum)
76   Объявляет — int32 NumU = Coordinates.IsoCount(EIso::IsoU);
77   Объявляет — int32 NumV = Coordinates.IsoCount(EIso::IsoV);
78   Объявляет — int32 Undex = 0;
79   Перебор — for (const FCurvePoint& Point : GuidePoints)
81     Объявляет — int32 Index = Undex++;
82     Объявляет — FVector3f Normal = (FVector3f)(Point.Gradient ^ DirectorVector);
83     Цикл — for (int32 Vndex = 0; Vndex < NumV; ++Vndex)
85       Записывает в OutPoints.Normals[Index] значение Normal
86       Обновляет Index операцией += с NumU
89   Вызывает OutPoints.NormalizeNormals()
```

<a id="sym-1274186"></a>

## UE::CADKernel::FTabulatedCylinderSurface::Presample

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/TabulatedCylinderSurface.cpp, строка 94 · function

```
void UE::CADKernel::FTabulatedCylinderSurface::Presample(const FSurfacicBoundary & InBoundaries,FCoordinateGrid & Coordinates)
```

AST · строки 94–102

```
96 Вызывает GuideCurve->Presample(Coordinates[EIso::IsoU], Tolerance3D)
98 Вызывает Coordinates[EIso::IsoV].Empty(3)
99 Вызывает Coordinates[EIso::IsoV].Add(InBoundaries[EIso::IsoV].Min)
100 Вызывает Coordinates[EIso::IsoV].Add((InBoundaries[EIso::IsoV].Max + InBoundaries[EIso::IsoV].Min) / 2.0)
101 Вызывает Coordinates[EIso::IsoV].Add(InBoundaries[EIso::IsoV].Max)
```

<a id="sym-1274187"></a>

## UE::CADKernel::FTabulatedCylinderSurface::LinesNotDerivables

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/TabulatedCylinderSurface.cpp, строка 104 · function

```
void UE::CADKernel::FTabulatedCylinderSurface::LinesNotDerivables(const FSurfacicBoundary & Bounds,int32 InDerivativeOrder,FCoordinateGrid & OutNotDerivables) const
```

AST · строки 104–115

```
106 Объявляет — const FLinearBoundary& CurveBounds = GuideCurve->GetBoundary();
107 Объявляет — double Length = CurveBounds.Length();
109 Вызывает GuideCurve->FindNotDerivableCoordinates(InDerivativeOrder, OutNotDerivables[EIso::IsoU])
111 Перебор — for (double& NotDerivable : OutNotDerivables[EIso::IsoU])
113   Записывает в NotDerivable значение (NotDerivable - CurveBounds.Min) / Length
```

<a id="sym-1274188"></a>

## UE::CADKernel::FTabulatedCylinderSurface::ApplyMatrix

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/TabulatedCylinderSurface.cpp, строка 117 · function

```
TSharedPtr<FEntityGeom> UE::CADKernel::FTabulatedCylinderSurface::ApplyMatrix(const FMatrixH & InMatrix) const
```

AST · строки 117–135

```
119 Объявляет — TSharedPtr<FEntityGeom> TransformedGuideCurve = GuideCurve->ApplyMatrix(InMatrix);
121 Если (!TransformedGuideCurve.IsValid())
123   Возвращает TSharedPtr<FEntityGeom>()
126 Объявляет — double GuideUMin = GuideCurve->GetUMin();
127 Объявляет — FVector Point = GuideCurve->EvaluatePoint(GuideUMin);
128 Обновляет Point операцией += с DirectorVector
130 Объявляет — FVector TransformedPoint = InMatrix.Multiply(Point);
131 Записывает в Point значение StaticCastSharedPtr<FCurve>(TransformedGuideCurve)->EvaluatePoint(GuideUMin)
132 Объявляет — FVector NewDirector = TransformedPoint - Point;
134 Возвращает FEntity::MakeShared<FTabulatedCylinderSurface>(Tolerance3D, StaticCastSharedPtr<FCurve>(TransformedGuideCurve), NewDirector, Boundary[EIso::IsoV].Min, Boundary[EIso::IsoV].Max)
```

<a id="sym-1274189"></a>

## UE::CADKernel::FTabulatedCylinderSurface::GetInfo

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/TabulatedCylinderSurface.cpp, строка 138 · function

```
FInfoEntity & UE::CADKernel::FTabulatedCylinderSurface::GetInfo(FInfoEntity & Info) const
```

Границы Ctags · строки 138–145

```
140 Возвращает FSurface::GetInfo(Info) .Add(TEXT("guide curve"), GuideCurve) .Add(TEXT("direction vector"), DirectorVector) .Add(TEXT("VMin"), Boundary[EIso::IsoV].Min) .Add(TEXT("VMax"), Boundary[EIso::IsoV].Max)
```

<a id="sym-1274190"></a>

## UE::CADKernel::FTabulatedCylinderSurface::FTabulatedCylinderSurface

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/TabulatedCylinderSurface.h, строка 28 · function

```
UE::CADKernel::FTabulatedCylinderSurface::FTabulatedCylinderSurface(const double InToleranceGeometric,TSharedPtr<FCurve> InGuideCurve,const FVector & InDirectorVector,double InVMin=0.,double InVMax=1.)
```

AST · строки 28–34

```
29 Инициализирует — : FSurface(InToleranceGeometric, 0.0, 1.0, InVMin, InVMax) , GuideCurve(InGuideCurve) , DirectorVector(InDirectorVector)
33 Вызывает ComputeDefaultMinToleranceIso()
```

<a id="sym-1274191"></a>

## UE::CADKernel::FTabulatedCylinderSurface::FTabulatedCylinderSurface

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/TabulatedCylinderSurface.h, строка 36 · prototype

```
UE::CADKernel::FTabulatedCylinderSurface::FTabulatedCylinderSurface()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1274192"></a>

## UE::CADKernel::FTabulatedCylinderSurface::Serialize

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/TabulatedCylinderSurface.h, строка 40 · function

```
void UE::CADKernel::FTabulatedCylinderSurface::Serialize(FCADKernelArchive & Ar)
```

AST · строки 40–45

```
42 Вызывает FSurface::Serialize(Ar)
43 Вызывает SerializeIdent(Ar, GuideCurve)
44 Операция — Ar << DirectorVector
```

<a id="sym-1274193"></a>

## UE::CADKernel::FTabulatedCylinderSurface::SpawnIdent

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/TabulatedCylinderSurface.h, строка 47 · prototype

```
void UE::CADKernel::FTabulatedCylinderSurface::SpawnIdent(FDatabase & Database)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274182)

<a id="sym-1274194"></a>

## UE::CADKernel::FTabulatedCylinderSurface::ResetMarkersRecursively

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/TabulatedCylinderSurface.h, строка 48 · prototype

```
void UE::CADKernel::FTabulatedCylinderSurface::ResetMarkersRecursively() const
```

[Разбор связанной реализации](symbols-1275.md#sym-1274183)

<a id="sym-1274195"></a>

## UE::CADKernel::FTabulatedCylinderSurface::GetSurfaceType

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/TabulatedCylinderSurface.h, строка 50 · function

```
ESurface UE::CADKernel::FTabulatedCylinderSurface::GetSurfaceType() const
```

AST · строки 50–53

```
52 Возвращает ESurface::TabulatedCylinder
```

<a id="sym-1274196"></a>

## UE::CADKernel::FTabulatedCylinderSurface::GetGuideCurve

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/TabulatedCylinderSurface.h, строка 55 · function

```
TSharedPtr<FCurve> UE::CADKernel::FTabulatedCylinderSurface::GetGuideCurve() const
```

AST · строки 55–58

```
57 Возвращает GuideCurve
```

<a id="sym-1274197"></a>

## UE::CADKernel::FTabulatedCylinderSurface::GetDirectorVector

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/TabulatedCylinderSurface.h, строка 60 · function

```
FVector UE::CADKernel::FTabulatedCylinderSurface::GetDirectorVector() const
```

AST · строки 60–63

```
62 Возвращает DirectorVector
```

<a id="sym-1274198"></a>

## UE::CADKernel::FTabulatedCylinderSurface::EvaluatePoint

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/TabulatedCylinderSurface.h, строка 65 · prototype

```
void UE::CADKernel::FTabulatedCylinderSurface::EvaluatePoint(const FVector2d & InSurfacicCoordinate,FSurfacicPoint & OutPoint3D,int32 InDerivativeOrder=0) const
```

[Разбор связанной реализации](symbols-1275.md#sym-1274184)

<a id="sym-1274199"></a>

## UE::CADKernel::FTabulatedCylinderSurface::EvaluatePointGrid

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/TabulatedCylinderSurface.h, строка 66 · prototype

```
void UE::CADKernel::FTabulatedCylinderSurface::EvaluatePointGrid(const FCoordinateGrid & Coordinates,FSurfacicSampling & OutPoints,bool bComputeNormals=false) const
```

[Разбор связанной реализации](symbols-1275.md#sym-1274185)

<a id="sym-1274200"></a>

## UE::CADKernel::FTabulatedCylinderSurface::LinesNotDerivables

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/TabulatedCylinderSurface.h, строка 68 · prototype

```
void UE::CADKernel::FTabulatedCylinderSurface::LinesNotDerivables(const FSurfacicBoundary & Bounds,int32 InDerivativeOrder,FCoordinateGrid & OutNotDerivables) const
```

[Разбор связанной реализации](symbols-1275.md#sym-1274187)

<a id="sym-1274201"></a>

## UE::CADKernel::FTabulatedCylinderSurface::Presample

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/TabulatedCylinderSurface.h, строка 70 · prototype

```
void UE::CADKernel::FTabulatedCylinderSurface::Presample(const FSurfacicBoundary & InBoundaries,FCoordinateGrid & OutCoordinates)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274186)

<a id="sym-1274202"></a>

## UE::CADKernel::FTabulatedCylinderSurface::ApplyMatrix

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/TabulatedCylinderSurface.h, строка 72 · prototype

```
TSharedPtr<FEntityGeom> UE::CADKernel::FTabulatedCylinderSurface::ApplyMatrix(const FMatrixH & InMatrix) const
```

[Разбор связанной реализации](symbols-1275.md#sym-1274188)

<a id="sym-1274203"></a>

## UE::CADKernel::FTabulatedCylinderSurface::GetInfo

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/TabulatedCylinderSurface.h, строка 75 · prototype

```
FInfoEntity & UE::CADKernel::FTabulatedCylinderSurface::GetInfo(FInfoEntity &) const
```

[Разбор связанной реализации](symbols-1275.md#sym-1274189)

<a id="sym-1274204"></a>

## UE::CADKernel::FTorusSurface::ApplyMatrix

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/TorusSurface.cpp, строка 11 · function

```
TSharedPtr<FEntityGeom> UE::CADKernel::FTorusSurface::ApplyMatrix(const FMatrixH & InMatrix) const
```

AST · строки 11–15

```
13 Объявляет — FMatrixH NewMatrix = InMatrix * Matrix;
14 Возвращает FEntity::MakeShared<FTorusSurface>(Tolerance3D, NewMatrix, MajorRadius, MinorRadius, Boundary[EIso::IsoU].Min, Boundary[EIso::IsoU].Max, Boundary[EIso::IsoV].Min, Boundary[EIso::IsoV].Max)
```

<a id="sym-1274205"></a>

## UE::CADKernel::FTorusSurface::GetInfo

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/TorusSurface.cpp, строка 18 · function

```
FInfoEntity & UE::CADKernel::FTorusSurface::GetInfo(FInfoEntity & Info) const
```

Границы Ctags · строки 18–28

```
20 Возвращает FSurface::GetInfo(Info) .Add(TEXT("Matrix"), Matrix) .Add(TEXT("MajorRadius"), MajorRadius) .Add(TEXT("MinorRadius"), MinorRadius) .Add(TEXT("MajorStartAngle"), Boundary[EIso::IsoU].Min) .Add(TEXT("MajorEndAngle"), Boundary[EIso::IsoU].Max) .Add(TEXT("MinorStartAngle"), Boundary[EIso::IsoV].Min) .Add(TEXT("MinorEndAngle"), Boundary[EIso::IsoV].Max)
```

<a id="sym-1274206"></a>

## UE::CADKernel::FTorusSurface::EvaluatePointGridInCylindricalSpace

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/TorusSurface.cpp, строка 31 · function

```
void UE::CADKernel::FTorusSurface::EvaluatePointGridInCylindricalSpace(const FCoordinateGrid & Coordinates,TArray<FVector2d> & OutPoints) const
```

AST · строки 31–65

```
33 Объявляет — int32 PointNum = Coordinates.Count();
35 Вызывает OutPoints.Empty(PointNum)
37 Объявляет — int32 UCount = Coordinates.IsoCount(EIso::IsoU);
39 Объявляет — TArray<double> CosU;
40 Объявляет — TArray<double> SinU;
41 Вызывает CosU.Reserve(UCount)
42 Вызывает SinU.Reserve(UCount)
44 Перебор — for (double Angle : Coordinates[EIso::IsoU])
46   Вызывает CosU.Emplace(cos(Angle))
49 Перебор — for (double Angle : Coordinates[EIso::IsoU])
51   Вызывает SinU.Emplace(sin(Angle))
54 Перебор — for (double Angle : Coordinates[EIso::IsoV])
56   Объявляет — double CosV = cos(Angle);
57   Объявляет — double Rho = MajorRadius + MinorRadius * CosV;
59   Объявляет — double SwapOrientation = (Angle < DOUBLE_PI && Angle >= 0) ? 1.0 : -1.0;
60   Цикл — for (int32 Undex = 0; Undex < UCount; Undex++)
62     Вызывает OutPoints.Emplace(Rho * CosU[Undex] * SwapOrientation, Rho * SinU[Undex])
```

<a id="sym-1274207"></a>

## UE::CADKernel::FTorusSurface::EvaluatePointGrid

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/TorusSurface.cpp, строка 67 · function

```
void UE::CADKernel::FTorusSurface::EvaluatePointGrid(const FCoordinateGrid & Coordinates,FSurfacicSampling & OutPoints,bool bComputeNormals) const
```

AST · строки 67–132

```
69 Объявляет — int32 PointNum = Coordinates.Count();
71 Записывает в OutPoints.bWithNormals значение bComputeNormals
73 Вызывает OutPoints.Reserve(PointNum)
74 Вызывает OutPoints.Set2DCoordinates(Coordinates)
76 Объявляет — int32 UCount = Coordinates.IsoCount(EIso::IsoU);
78 Объявляет — TArray<double> CosU;
79 Объявляет — TArray<double> SinU;
80 Вызывает CosU.Reserve(UCount)
81 Вызывает SinU.Reserve(UCount)
83 Перебор — for (double Angle : Coordinates[EIso::IsoU])
85   Вызывает CosU.Emplace(cos(Angle))
88 Перебор — for (double Angle : Coordinates[EIso::IsoU])
90   Вызывает SinU.Emplace(sin(Angle))
94 Перебор — for (double Angle : Coordinates[EIso::IsoV])
96   Объявляет — double CosV = cos(Angle);
97   Объявляет — double SinV = sin(Angle);
98   Объявляет — double Rho = MajorRadius + MinorRadius * CosV;
99   Объявляет — double Height = MinorRadius * SinV;
101   Цикл — for (int32 Undex = 0; Undex < UCount; Undex++)
103     Вызывает OutPoints.Points3D.Emplace(Rho * CosU[Undex], Rho * SinU[Undex], Height)
106   Если (bComputeNormals)
108     Объявляет — double DeltaHeight = MinorRadius * CosV;
109     Цикл — for (int32 Undex = 0; Undex < UCount; Undex++)
111       Объявляет — FVector GradientU = FVector(Rho * (-SinU[Undex]), Rho * CosU[Undex], 0.0);
112       Объявляет — FVector GradientV = FVector(-Height * CosU[Undex], -Height * SinU[Undex], DeltaHeight);
113       Вызывает OutPoints.Normals.Emplace(GradientU ^ GradientV)
118 Перебор — for (FVector& Point : OutPoints.Points3D)
120   Записывает в Point значение Matrix.Multiply(Point)
123 Если (bComputeNormals)
125   Объявляет — FVector3f Center = (FVector3f)Matrix.Column(3);
126   Перебор — for (FVector3f& Normal : OutPoints.Normals)
128     Записывает в Normal значение Matrix.MultiplyVector(Normal)
130   Вызывает OutPoints.NormalizeNormals()
```

<a id="sym-1274208"></a>

## UE::CADKernel::FTorusSurface::FTorusSurface

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/TorusSurface.h, строка 25 · function

```
UE::CADKernel::FTorusSurface::FTorusSurface(const double InToleranceGeometric,const FMatrixH & InMatrix,double InMajorRadius,double InMinorRadius,double InMajorStartAngle=0.0,double InMajorEndAngle=DOUBLE_TWO_PI,double InMinorStartAngle=0.0,double InMinorEndAngle=DOUBLE_TWO_PI)
```

AST · строки 25–28

```
26 Инициализирует — : FTorusSurface(InToleranceGeometric, InMatrix, InMajorRadius, InMinorRadius, FSurfacicBoundary(InMajorStartAngle, InMajorEndAngle, InMinorStartAngle, InMinorEndAngle))
27 Пустое тело функции.
```

<a id="sym-1274209"></a>

## UE::CADKernel::FTorusSurface::FTorusSurface

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/TorusSurface.h, строка 44 · function

```
UE::CADKernel::FTorusSurface::FTorusSurface(const double InToleranceGeometric,const FMatrixH & InMatrix,double InMajorRadius,double InMinorRadius,const FSurfacicBoundary & InBoundary)
```

AST · строки 44–51

```
45 Инициализирует — : FSurface(InToleranceGeometric, InBoundary) , Matrix(InMatrix) , MajorRadius(InMajorRadius) , MinorRadius(InMinorRadius)
50 Вызывает ComputeMinToleranceIso()
```

<a id="sym-1274210"></a>

## UE::CADKernel::FTorusSurface::FTorusSurface

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/TorusSurface.h, строка 53 · prototype

```
UE::CADKernel::FTorusSurface::FTorusSurface()
```

Явное объявление · строки 53–53

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1274211"></a>

## UE::CADKernel::FTorusSurface::ComputeMinToleranceIso

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/TorusSurface.h, строка 55 · function

```
void UE::CADKernel::FTorusSurface::ComputeMinToleranceIso()
```

AST · строки 55–69

```
57 Объявляет — double Tolerance2DU = Tolerance3D / MajorRadius;
58 Объявляет — double Tolerance2DV = Tolerance3D / MinorRadius;
60 Объявляет — FVector Origin = Matrix.Multiply(FVector::ZeroVector);
62 Объявляет — FVector Point2DU{ 1 , 0, 0 };
63 Объявляет — FVector Point2DV{ 0, 1, 0 };
65 Обновляет Tolerance2DU операцией /= с ComputeScaleAlongAxis(Point2DU, Matrix, Origin)
66 Обновляет Tolerance2DV операцией /= с ComputeScaleAlongAxis(Point2DV, Matrix, Origin)
68 Вызывает MinToleranceIso.Set(FMath::Abs(Tolerance2DU), FMath::Abs(Tolerance2DV))
```

<a id="sym-1274212"></a>

## UE::CADKernel::FTorusSurface::Serialize

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/TorusSurface.h, строка 73 · function

```
void UE::CADKernel::FTorusSurface::Serialize(FCADKernelArchive & Ar)
```

AST · строки 73–79

```
75 Вызывает FSurface::Serialize(Ar)
76 Операция — Ar << Matrix
77 Операция — Ar << MajorRadius
78 Операция — Ar << MinorRadius
```

<a id="sym-1274213"></a>

## UE::CADKernel::FTorusSurface::GetSurfaceType

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/TorusSurface.h, строка 81 · function

```
ESurface UE::CADKernel::FTorusSurface::GetSurfaceType() const
```

AST · строки 81–84

```
83 Возвращает ESurface::Torus
```

<a id="sym-1274214"></a>

## UE::CADKernel::FTorusSurface::GetInfo

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/TorusSurface.h, строка 87 · prototype

```
FInfoEntity & UE::CADKernel::FTorusSurface::GetInfo(FInfoEntity &) const
```

[Разбор связанной реализации](symbols-1275.md#sym-1274205)

<a id="sym-1274215"></a>

## UE::CADKernel::FTorusSurface::ApplyMatrix

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/TorusSurface.h, строка 90 · prototype

```
TSharedPtr<FEntityGeom> UE::CADKernel::FTorusSurface::ApplyMatrix(const FMatrixH & InMatrix) const
```

[Разбор связанной реализации](symbols-1275.md#sym-1274204)

<a id="sym-1274216"></a>

## UE::CADKernel::FTorusSurface::EvaluatePoint

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/TorusSurface.h, строка 92 · function

```
void UE::CADKernel::FTorusSurface::EvaluatePoint(const FVector2d & InSurfacicCoordinate,FSurfacicPoint & OutPoint3D,int32 InDerivativeOrder=0) const
```

AST · строки 92–125

```
94 Объявляет — const double CosU = cos(InSurfacicCoordinate.X);
95 Объявляет — const double CosV = cos(InSurfacicCoordinate.Y);
97 Объявляет — const double SinU = sin(InSurfacicCoordinate.X);
98 Объявляет — const double SinV = sin(InSurfacicCoordinate.Y);
99 Объявляет — double Rho = (MajorRadius + MinorRadius * CosV);
101 Записывает в OutPoint3D.DerivativeOrder значение InDerivativeOrder
102 Вызывает OutPoint3D.Point.Set(Rho * CosU, Rho * SinU, MinorRadius * SinV)
104 Записывает в OutPoint3D.Point значение Matrix.Multiply(OutPoint3D.Point)
106 Если (InDerivativeOrder > 0)
108   Записывает в OutPoint3D.GradientU значение FVector((MajorRadius + MinorRadius * CosV) * -SinU, (MajorRadius + MinorRadius * CosV) * CosU, 0.0)
109   Записывает в OutPoint3D.GradientV значение FVector((MinorRadius * -SinV) * CosU, (MinorRadius * -SinV) * SinU, MinorRadius * CosV)
111   Записывает в OutPoint3D.GradientU значение Matrix.MultiplyVector(OutPoint3D.GradientU)
112   Записывает в OutPoint3D.GradientV значение Matrix.MultiplyVector(OutPoint3D.GradientV)
114   Если (InDerivativeOrder > 1)
116     Записывает в OutPoint3D.LaplacianU значение FVector((MajorRadius + MinorRadius * CosV) * -CosU, (MajorRadius + MinorRadius * CosV) * -SinU, 0.0)
117     Записывает в OutPoint3D.LaplacianV значение FVector((MinorRadius * -CosV) * CosU, (MinorRadius * -CosV) * SinU, MinorRadius * -SinV)
118     Записывает в OutPoint3D.LaplacianUV значение FVector((MinorRadius * -SinV) * -SinU, (MinorRadius * -SinV) * CosU, 0.0)
120     Записывает в OutPoint3D.LaplacianU значение Matrix.MultiplyVector(OutPoint3D.LaplacianU)
121     Записывает в OutPoint3D.LaplacianV значение Matrix.MultiplyVector(OutPoint3D.LaplacianV)
122     Записывает в OutPoint3D.LaplacianUV значение Matrix.MultiplyVector(OutPoint3D.LaplacianUV)
```

<a id="sym-1274217"></a>

## UE::CADKernel::FTorusSurface::EvaluatePointGrid

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/TorusSurface.h, строка 127 · prototype

```
void UE::CADKernel::FTorusSurface::EvaluatePointGrid(const FCoordinateGrid & Coordinates,FSurfacicSampling & OutPoints,bool bComputeNormals=false) const
```

[Разбор связанной реализации](symbols-1275.md#sym-1274207)

<a id="sym-1274218"></a>

## UE::CADKernel::FTorusSurface::EvaluatePointGridInCylindricalSpace

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/TorusSurface.h, строка 129 · prototype

```
void UE::CADKernel::FTorusSurface::EvaluatePointGridInCylindricalSpace(const FCoordinateGrid & Coordinates,TArray<FVector2d> &) const
```

[Разбор связанной реализации](symbols-1275.md#sym-1274206)

<a id="sym-1274219"></a>

## UE::CADKernel::FTorusSurface::EvaluatePointInCylindricalSpace

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/TorusSurface.h, строка 131 · function

```
FVector2d UE::CADKernel::FTorusSurface::EvaluatePointInCylindricalSpace(const FVector2d & InSurfacicCoordinate) const
```

AST · строки 131–143

```
133 Объявляет — const double CosU = cos(InSurfacicCoordinate.X);
134 Объявляет — const double CosV = cos(InSurfacicCoordinate.Y);
136 Объявляет — const double SinU = sin(InSurfacicCoordinate.X);
138 Объявляет — double Rho = (MajorRadius + MinorRadius * CosV);
140 Объявляет — double SwapOrientation = (InSurfacicCoordinate.Y < DOUBLE_PI&& InSurfacicCoordinate.Y >= 0) ? 1.0 : -1.0;
142 Возвращает FVector2d(Rho * CosU * SwapOrientation, Rho * SinU)
```

<a id="sym-1274220"></a>

## UE::CADKernel::FTorusSurface::Presample

Source/Runtime/Datasmith/CADKernel/Base/Private/Geo/Surfaces/TorusSurface.h, строка 145 · function

```
void UE::CADKernel::FTorusSurface::Presample(const FSurfacicBoundary & InBoundaries,FCoordinateGrid & OutCoordinates)
```

AST · строки 145–149

```
147 Вызывает PresampleIsoCircle(InBoundaries, OutCoordinates, EIso::IsoU)
148 Вызывает PresampleIsoCircle(InBoundaries, OutCoordinates, EIso::IsoV)
```

<a id="sym-1274221"></a>

## UE::CADKernel::BSpline::DeBoorValeursBSpline

Source/Runtime/Datasmith/CADKernel/Base/Private/Math/BSpline.cpp, строка 23 · prototype

```
void UE::CADKernel::BSpline::DeBoorValeursBSpline(const int32 degre,const double * const knot,const int32 segment,const int32 ndim,const int32 derivee,const double u,double * const pole_aux,double * const grad_aux,double * const lap_aux,double * const valeur,double * const Gradient,double * const Laplacian)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274238)

Комментарий исходника

```
DeBoor Valeurs B-Spline
```

<a id="sym-1274222"></a>

## UE::CADKernel::BSpline::InsertKnot

Source/Runtime/Datasmith/CADKernel/Base/Private/Math/BSpline.cpp, строка 24 · prototype

```
void UE::CADKernel::BSpline::InsertKnot(TArray<double> & vn,TArray<FVector> & poles,TArray<double> & weights,double u,double * newU=nullptr)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274255)

<a id="sym-1274223"></a>

## UE::CADKernel::BSpline::Blossom

Source/Runtime/Datasmith/CADKernel/Base/Private/Math/BSpline.cpp, строка 25 · prototype

```
void UE::CADKernel::BSpline::Blossom(int32 degre,const TArray<FVector> & poles,const TArray<double> & vecteurNodal,const TArray<double> & poids,int32 seg,TArray<double> & params,FVector & pnt,double & weight)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274260)

<a id="sym-1274224"></a>

## UE::CADKernel::BSpline::DuplicateNurbsCurveWithHigherDegree

Source/Runtime/Datasmith/CADKernel/Base/Private/Math/BSpline.cpp, строка 26 · prototype

```
void UE::CADKernel::BSpline::DuplicateNurbsCurveWithHigherDegree(int32 degre,const TArray<FVector> & poles,const TArray<double> & nodalVector,const TArray<double> & weights,TArray<FVector> & newPoles,TArray<double> & newNodalVector,TArray<double> & newWeights)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274252)

<a id="sym-1274225"></a>

## UE::CADKernel::BSpline::fact_r

Source/Runtime/Datasmith/CADKernel/Base/Private/Math/BSpline.cpp, строка 46 · function

```
int32 UE::CADKernel::BSpline::fact_r(int32 n)
```

AST · строки 46–50

```
48 Если (n <= 0)
48   Возвращает 1
49 Возвращает n * fact_r(n - 1)
```

<a id="sym-1274226"></a>

## UE::CADKernel::BSpline::fact

Source/Runtime/Datasmith/CADKernel/Base/Private/Math/BSpline.cpp, строка 52 · function

```
int32 UE::CADKernel::BSpline::fact(int32 n)
```

AST · строки 52–63

```
54 Если (n <= 0)
54   Возвращает 1
55 Объявляет — int32 k = n;
56 Объявляет — int32 result = k--;
57 Цикл с условием — while (k > 0)
59   Обновляет result операцией *= с k
60   Операция — k--
62 Возвращает result
```

<a id="sym-1274227"></a>

## UE::CADKernel::BSpline::CoefficientBinomial

Source/Runtime/Datasmith/CADKernel/Base/Private/Math/BSpline.cpp, строка 65 · function

```
int32 UE::CADKernel::BSpline::CoefficientBinomial(int32 n,int32 k)
```

AST · строки 65–69

```
67 Если (n <= DEGRE_MAX_POLY)
67   Возвращает CoefficientsBinomiaux[n][k]
68 Возвращает fact(n) / (fact(k) * fact(n - k))
```

<a id="sym-1274228"></a>

## UE::CADKernel::BSpline::Bernstein

Source/Runtime/Datasmith/CADKernel/Base/Private/Math/BSpline.cpp, строка 72 · function

```
void UE::CADKernel::BSpline::Bernstein(int32 Degree,double InCoordinateU,double * BernsteinValuesAtU,double * BernsteinGradientsAtU,double * BernsteinLaplaciansAtU)
```

AST · строки 72–147

```
74 Объявляет — int32 i;
75 Объявляет — double t, s;
77 Объявляет — const int32 Order = Degree + 1;
78 Объявляет — TArray<double> Buffer;
79 Вызывает Buffer.SetNum(3 * Order)
81 Объявляет — double* ti = Buffer.GetData();
82 Объявляет — double* si = ti + Order;
83 Объявляет — double* ci = si + Order;
86 Записывает в ci[0] значение 1
87 Записывает в ci[Degree] значение 1
89 Цикл — for (i = 1; i < Degree; i++)
91   Записывает в ci[i] значение ci[i - 1] * (Order - i) / (double)i
94 Записывает в ti[0] значение 1.
95 Записывает в si[0] значение 1.
98 Записывает в t значение InCoordinateU
99 Записывает в s значение 1. - InCoordinateU
100 Цикл — for (i = 1; i <= Degree; i++)
102   Записывает в ti[i] значение ti[i - 1] * t
103   Записывает в si[i] значение si[i - 1] * s
107 Цикл — for (i = 0; i <= Degree; i++)
109   Записывает в BernsteinValuesAtU[i] значение ci[i] * ti[i] * si[Degree - i]
112 Если (BernsteinGradientsAtU)
115   Записывает в BernsteinGradientsAtU[0] значение -Degree * si[Degree - 1]
116   Записывает в BernsteinGradientsAtU[Degree] значение Degree * ti[Degree - 1]
117   Цикл — for (i = 1; i < Degree; i++)
119     Записывает в BernsteinGradientsAtU[i] значение ci[i] * (i * ti[i - 1] * si[Degree - i] - (Degree - i) * ti[i] * si[Degree - i - 1])
122   Если (BernsteinLaplaciansAtU)
125     Если (Degree > 1)
127       Записывает в BernsteinLaplaciansAtU[0] значение Degree * (Degree - 1) * si[Degree - 2]
128       Записывает в BernsteinLaplaciansAtU[1] значение ci[1] * (-2) * (Degree - 1) * si[Degree - 2]
129       Если (Degree > 2)
129         Обновляет BernsteinLaplaciansAtU[1] операцией += с ci[1] * (Degree - 1) * (Degree - 2) * ti[1] * si[Degree - 3]
130       Записывает в BernsteinLaplaciansAtU[Degree] значение Degree * (Degree - 1) * ti[Degree - 2]
131       Записывает в BernsteinLaplaciansAtU[Degree - 1] значение ci[Degree - 1] * (-2) * (Degree - 1) * ti[Degree - 2]
132       Если (Degree > 2)
132         Обновляет BernsteinLaplaciansAtU[Degree - 1] операцией += с ci[Degree - 1] * (Degree - 1) * (Degree - 2) * ti[Degree - 3] * si[1]
134       Цикл — for (i = 2; i < Degree - 1; i++)
136         Записывает в BernsteinLaplaciansAtU[i] значение ci[i] * (i * (i - 1) * ti[i - 2] * si[Degree - i] - 2 * i * (Degree - i) * ti[i - 1] * si[Degree - i - 1] + (Degree - i) * (Degree - i - 1) * ti[i] * si[Degree - i - 2])
141     Иначе
143       Записывает в BernsteinLaplaciansAtU[0] значение 0.0f
```

<a id="sym-1274229"></a>

## UE::CADKernel::BSpline::Dichotomy

Source/Runtime/Datasmith/CADKernel/Base/Private/Math/BSpline.cpp, строка 149 · function

```
int32 UE::CADKernel::BSpline::Dichotomy(const double * const tab,double key,int32 first,int32 last)
```

AST · строки 149–167

```
151 Объявляет — int32 center;
152 Объявляет — int32 a = first;
153 Объявляет — int32 b = last;
154 Цикл с условием — while (a < b)
155   Записывает в center значение (a + b) >> 1
156   Если (key > tab[center] && key <= tab[center + 1])
157     Возвращает center
159   Иначе
159     Если (key <= tab[center])
160       Записывает в b значение center
162     Иначе
163       Записывает в a значение center + 1
166 Возвращает a
```

<a id="sym-1274230"></a>

## UE::CADKernel::BSpline::Interpolate1DBSpline

Source/Runtime/Datasmith/CADKernel/Base/Private/Math/BSpline.cpp, строка 180 · function

```
void UE::CADKernel::BSpline::Interpolate1DBSpline(const int32 Degre,const int32 PoleNum,const double * const NodalVector,const int32 SpaceDimension,const double * const Poles,const int32 PointNum,const double * const Coordinate,const int32 Derivee,double * const OutPoints,double * const OutGradient,double * const OutLaplacian)
```

AST · строки 180–260

```
194 Объявляет — TArray<double> pole_aux;
195 Объявляет — TArray<double> grad_aux;
196 Объявляет — TArray<double> lap_aux;
198 Объявляет — int32 Index, IndexK, StartIndex, EndIndex, Segment, PreviousSegment, IndexSegment, DegrePlus1, SquareDegre;
200 Объявляет — TArray<double> tab_u;
201 Вызывает tab_u.SetNum(PointNum)
202 Вызывает std::copy(Coordinate, Coordinate + PointNum, tab_u.GetData())
204 Записывает в DegrePlus1 значение Degre + 1
205 Записывает в SquareDegre значение DegrePlus1 * DegrePlus1
209 Вызывает pole_aux.Init(0., SquareDegre * SpaceDimension)
211 Если (Derivee >= 1)
213   Вызывает grad_aux.Init(0., SquareDegre * SpaceDimension)
216 Если (Derivee >= 2)
218   Вызывает lap_aux.Init(0., SquareDegre * SpaceDimension)
222 Записывает в StartIndex значение Degre
223 Записывает в EndIndex значение PoleNum
224 Записывает в PreviousSegment значение 0
227 Цикл — for (Index = 0; Index < PointNum; Index++)
229   Объявляет — double& currentU = tab_u[Index];
232   Если (currentU < NodalVector[Degre])
232     Записывает в currentU значение NodalVector[Degre]
233   Если (currentU > NodalVector[EndIndex])
233     Записывает в currentU значение NodalVector[EndIndex]
236   Если (currentU < NodalVector[StartIndex])
236     Записывает в StartIndex значение Degre
238   Записывает в IndexSegment значение Dichotomy(NodalVector, currentU, StartIndex, EndIndex)
239   Если (IndexSegment > EndIndex)
239     Записывает в IndexSegment значение EndIndex
241   Записывает в Segment значение IndexSegment
244   Записывает в StartIndex значение IndexSegment
247   Если (Segment != PreviousSegment)
250     Цикл — for (IndexK = 0; IndexK <= Degre; ++IndexK)
252       Вызывает memcpy(&pole_aux[IndexK * SpaceDimension], &Poles[(Segment - Degre + IndexK) * SpaceDimension], SpaceDimension * sizeof(pole_aux[0]))
256   Вызывает DeBoorValeursBSpline(Degre, NodalVector, Segment, SpaceDimension, Derivee, currentU, &(pole_aux[0]), Derivee > 0 ? &(grad_aux[0]) : nullptr, Derivee > 1 ? &(lap_aux[0]) : nullptr, OutPoints + (Index * SpaceDimension), OutGradient + (Index * SpaceDimension), OutLaplacian + (Index * SpaceDimension))
258   Записывает в PreviousSegment значение Segment
```

<a id="sym-1274231"></a>

## UE::CADKernel::BSpline::InterpolerBSpline2D

Source/Runtime/Datasmith/CADKernel/Base/Private/Math/BSpline.cpp, строка 272 · function

```
void UE::CADKernel::BSpline::InterpolerBSpline2D(const FNURBSSurface & Nurbs,FGrid & Grid)
```

AST · строки 272–274

```
273 Пустое тело функции.
```

<a id="sym-1274232"></a>

## UE::CADKernel::BSpline::Interpolate2DBSpline

Source/Runtime/Datasmith/CADKernel/Base/Private/Math/BSpline.cpp, строка 286 · function

```
void UE::CADKernel::BSpline::Interpolate2DBSpline(const int32 UDegre,const int32 VDegre,const int32 PoleUNum,const int32 PoleVNum,const double * const UNodalVector,const double * const VNodalVector,const int32 ndim,const double * const PoleUV,const int32 nb_pt_u,const double * const tab_u,const int32 nb_pt_v,const double * const tab_v,const int32 derivee,double * const valeur,double * const deru,double * const derv,double * const deruu,double * const dervv,double * const deruv)
```

AST · строки 286–574

```
310 Объявляет — EIso IsoType;
311 Объявляет — int32 deg1, deg2, nb_pt1, nb_pt2, nb_pole1, nb_pole2;
312 Объявляет — bool inversion_uv;
313 Объявляет — int32 IndexV, IndexU;
316 Объявляет — TArray<double> tab_t1;
317 Объявляет — TArray<double> tab_t2;
318 Объявляет — TArray<double> pole1;
319 Объявляет — TArray<double> pole2;
320 Объявляет — TArray<double> pole_aux;
321 Объявляет — TArray<double> val_aux;
322 Объявляет — TArray<double> d1pole_aux;
323 Объявляет — TArray<double> d1pole2;
324 Объявляет — TArray<double> d1val_aux;
325 Объявляет — TArray<double> d2val_aux;
326 Объявляет — TArray<double> d11pole_aux;
327 Объявляет — TArray<double> d11pole2;
328 Объявляет — TArray<double> d11val_aux;
329 Объявляет — TArray<double> d22val_aux;
330 Объявляет — TArray<double> d21val_aux;
332 Объявляет — double const* knot1;
333 Объявляет — double const* knot2;
340 Если (((1 + derivee) * (nb_pt_v * PoleUNum * VDegre * (VDegre + 1)) + (1 + 2 * derivee) * (nb_pt_u * nb_pt_v * UDegre * (UDegre + 1))) < ((1 + derivee) * (nb_pt_u * PoleVNum * UDegre * (UDegre + 1)) + (1 + 2 * derivee) * (nb_pt_u * nb_pt_v * VDegre * (VDegre + 1))))
343   Записывает в nb_pt1 значение nb_pt_v
344   Записывает в knot1 значение VNodalVector
345   Записывает в nb_pt2 значение nb_pt_u
346   Записывает в knot2 значение UNodalVector
347   Записывает в deg1 значение VDegre
348   Записывает в deg2 значение UDegre
349   Записывает в nb_pole1 значение PoleVNum
350   Записывает в nb_pole2 значение PoleUNum
351   Записывает в IsoType значение EIso::IsoV
352   Записывает в inversion_uv значение true
354 Иначе
357   Записывает в nb_pt1 значение nb_pt_u
358   Записывает в knot1 значение UNodalVector
359   Записывает в nb_pt2 значение nb_pt_v
360   Записывает в knot2 значение VNodalVector
361   Записывает в deg1 значение UDegre
362   Записывает в deg2 значение VDegre
363   Записывает в nb_pole1 значение PoleUNum
364   Записывает в nb_pole2 значение PoleVNum
365   Записывает в IsoType значение EIso::IsoU
366   Записывает в inversion_uv значение false
370 Вызывает tab_t1.SetNum(nb_pt1)
371 Вызывает tab_t2.SetNum(nb_pt2)
373 Если (IsoType == EIso::IsoV)
375   Вызывает std::copy(tab_v, tab_v + nb_pt1, tab_t1.GetData())
376   Вызывает std::copy(tab_u, tab_u + nb_pt2, tab_t2.GetData())
378 Иначе
380   Вызывает std::copy(tab_u, tab_u + nb_pt1, tab_t1.GetData())
381   Вызывает std::copy(tab_v, tab_v + nb_pt2, tab_t2.GetData())
385 Вызывает pole1.SetNum(nb_pole2 * nb_pole1 * ndim)
388 Если (IsoType == EIso::IsoV)
390   Цикл — for (IndexV = 0; IndexV < nb_pole1; IndexV++)
392     Цикл — for (IndexU = 0; IndexU < nb_pole2; IndexU++)
394       Вызывает std::copy(PoleUV + ((IndexV * PoleUNum + IndexU) * ndim), PoleUV + ((IndexV * PoleUNum + IndexU) + 1) * ndim, pole1.GetData() + ((IndexV * nb_pole2 + IndexU) * ndim))
398 Иначе
400   Цикл — for (IndexV = 0; IndexV < nb_pole1; IndexV++)
402     Цикл — for (IndexU = 0; IndexU < nb_pole2; IndexU++)
404       Вызывает std::copy(PoleUV + (IndexU * PoleUNum + IndexV) * ndim, PoleUV + ((IndexU * PoleUNum + IndexV) + 1) * ndim, pole1.GetData() + ((IndexV * nb_pole2 + IndexU) * ndim))
410 Вызывает pole_aux.SetNum(nb_pt1 * nb_pole2 * ndim)
413 Если (derivee >= 1)
415   Вызывает d1pole_aux.SetNum(nb_pt1 * nb_pole2 * ndim)
419 Если (derivee >= 2)
421   Вызывает d11pole_aux.SetNum(nb_pt1 * nb_pole2 * ndim)
426 Вызывает pole2.SetNum(nb_pole2 * nb_pt1 * ndim)
427 Вызывает val_aux.SetNum(nb_pt2 * nb_pt1 * ndim)
430 Если (derivee >= 1)
432   Вызывает d1pole2.SetNum(nb_pole2 * nb_pt1 * ndim)
433   Вызывает d1val_aux.SetNum(nb_pt2 * nb_pt1 * ndim)
434   Вызывает d2val_aux.SetNum(nb_pt2 * nb_pt1 * ndim)
438 Если (derivee >= 2)
440   Вызывает d11pole2.SetNum(nb_pole2 * nb_pt1 * ndim)
441   Вызывает d11val_aux.SetNum(nb_pt2 * nb_pt1 * ndim)
442   Вызывает d22val_aux.SetNum(nb_pt2 * nb_pt1 * ndim)
443   Вызывает d21val_aux.SetNum(nb_pt2 * nb_pt1 * ndim)
447 Вызывает Interpolate1DBSpline(deg1, nb_pole1, knot1, nb_pole2 * ndim, &(pole1[0]), nb_pt1, &(tab_t1[0]), derivee, &(pole_aux[0]), derivee > 0 ? &(d1pole_aux[0]) : nullptr, derivee > 1 ? &(d11pole_aux[0]) : nullptr)
452 Цикл — for (IndexV = 0; IndexV < nb_pole2; IndexV++)
454   Цикл — for (IndexU = 0; IndexU < nb_pt1; IndexU++)
456     Вызывает std::copy(pole_aux.GetData() + (IndexU * nb_pole2 + IndexV) * ndim, pole_aux.GetData() + ((IndexU * nb_pole2 + IndexV) + 1) * ndim, pole2.GetData() + (IndexV * nb_pt1 + IndexU) * ndim)
461 Если (derivee >= 1)
463   Цикл — for (IndexV = 0; IndexV < nb_pole2; IndexV++)
465     Цикл — for (IndexU = 0; IndexU < nb_pt1; IndexU++)
468       Вызывает std::copy(d1pole_aux.GetData() + (IndexU * nb_pole2 + IndexV) * ndim, d1pole_aux.GetData() + ((IndexU * nb_pole2 + IndexV) + 1) * ndim, d1pole2.GetData() + (IndexV * nb_pt1 + IndexU) * ndim)
474 Если (derivee >= 2)
476   Цикл — for (IndexV = 0; IndexV < nb_pole2; IndexV++)
478     Цикл — for (IndexU = 0; IndexU < nb_pt1; IndexU++)
481       Вызывает std::copy(d11pole_aux.GetData() + (IndexU * nb_pole2 + IndexV) * ndim, d11pole_aux.GetData() + ((IndexU * nb_pole2 + IndexV) + 1) * ndim, d11pole2.GetData() + (IndexV * nb_pt1 + IndexU) * ndim)
487 Вызывает Interpolate1DBSpline(deg2, nb_pole2, knot2, nb_pt1 * ndim, &(pole2[0]), nb_pt2, &(tab_t2[0]), derivee, &(val_aux[0]), derivee > 0 ? &(d2val_aux[0]) : nullptr, derivee > 1 ? &(d22val_aux[0]) : nullptr)
490 Если (inversion_uv)
492   Цикл — for (IndexV = 0; IndexV < nb_pt2; IndexV++)
494     Цикл — for (IndexU = 0; IndexU < nb_pt1; IndexU++)
496       Вызывает std::copy(val_aux.GetData() + (IndexV * nb_pt1 + IndexU) * ndim, val_aux.GetData() + ((IndexV * nb_pt1 + IndexU) + 1) * ndim, valeur + (IndexU * nb_pt2 + IndexV) * ndim)
500 Иначе
502   Цикл — for (IndexV = 0; IndexV < nb_pt2; IndexV++)
504     Цикл — for (IndexU = 0; IndexU < nb_pt1; IndexU++)
506       Вызывает std::copy(val_aux.GetData() + (IndexV * nb_pt1 + IndexU) * ndim, val_aux.GetData() + ((IndexV * nb_pt1 + IndexU) + 1) * ndim, valeur + (IndexV * nb_pt1 + IndexU) * ndim)
512 Если (derivee >= 1)
515   Вызывает Interpolate1DBSpline(deg2, nb_pole2, knot2, nb_pt1 * ndim, &(d1pole2[0]), nb_pt2, &(tab_t2[0]), derivee - 1, &(d1val_aux[0]), derivee > 1 ? &(d21val_aux[0]) : nullptr, nullptr)
518   Если (IsoType == EIso::IsoV)
520     Цикл — for (IndexV = 0; IndexV < nb_pt2; IndexV++)
522       Цикл — for (IndexU = 0; IndexU < nb_pt1; IndexU++)
524         Вызывает std::copy(d2val_aux.GetData() + (IndexV * nb_pt1 + IndexU) * ndim, d2val_aux.GetData() + ((IndexV * nb_pt1 + IndexU) + 1) * ndim, deru + (IndexU * nb_pt2 + IndexV) * ndim)
525         Вызывает std::copy(d1val_aux.GetData() + (IndexV * nb_pt1 + IndexU) * ndim, d1val_aux.GetData() + ((IndexV * nb_pt1 + IndexU) + 1) * ndim, derv + (IndexU * nb_pt2 + IndexV) * ndim)
529   Иначе
531     Цикл — for (IndexV = 0; IndexV < nb_pt2; IndexV++)
533       Цикл — for (IndexU = 0; IndexU < nb_pt1; IndexU++)
535         Вызывает std::copy(d1val_aux.GetData() + (IndexV * nb_pt1 + IndexU) * ndim, d1val_aux.GetData() + ((IndexV * nb_pt1 + IndexU) + 1) * ndim, deru + (IndexV * nb_pt1 + IndexU) * ndim)
536         Вызывает std::copy(d2val_aux.GetData() + (IndexV * nb_pt1 + IndexU) * ndim, d2val_aux.GetData() + ((IndexV * nb_pt1 + IndexU) + 1) * ndim, derv + (IndexV * nb_pt1 + IndexU) * ndim)
543 Если (derivee >= 2)
546   Вызывает Interpolate1DBSpline(deg2, nb_pole2, knot2, nb_pt1 * ndim, &(d11pole2[0]), nb_pt2, &(tab_t2[0]), (int32)0, &(d11val_aux[0]), nullptr, nullptr)
549   Если (IsoType == EIso::IsoV)
551     Цикл — for (IndexV = 0; IndexV < nb_pt2; IndexV++)
553       Цикл — for (IndexU = 0; IndexU < nb_pt1; IndexU++)
555         Вызывает std::copy(d22val_aux.GetData() + (IndexV * nb_pt1 + IndexU) * ndim, d22val_aux.GetData() + ((IndexV * nb_pt1 + IndexU) + 1) * ndim, deruu + (IndexU * nb_pt2 + IndexV) * ndim)
556         Вызывает std::copy(d11val_aux.GetData() + (IndexV * nb_pt1 + IndexU) * ndim, d11val_aux.GetData() + ((IndexV * nb_pt1 + IndexU) + 1) * ndim, dervv + (IndexU * nb_pt2 + IndexV) * ndim)
557         Вызывает std::copy(d21val_aux.GetData() + (IndexV * nb_pt1 + IndexU) * ndim, d21val_aux.GetData() + ((IndexV * nb_pt1 + IndexU) + 1) * ndim, deruv + (IndexU * nb_pt2 + IndexV) * ndim)
561   Иначе
563     Цикл — for (IndexV = 0; IndexV < nb_pt2; IndexV++)
565       Цикл — for (IndexU = 0; IndexU < nb_pt1; IndexU++)
567         Вызывает std::copy(d11val_aux.GetData() + (IndexV * nb_pt1 + IndexU) * ndim, d11val_aux.GetData() + ((IndexV * nb_pt1 + IndexU) + 1) * ndim, deruu + (IndexV * nb_pt1 + IndexU) * ndim)
568         Вызывает std::copy(d22val_aux.GetData() + (IndexV * nb_pt1 + IndexU) * ndim, d22val_aux.GetData() + ((IndexV * nb_pt1 + IndexU) + 1) * ndim, dervv + (IndexV * nb_pt1 + IndexU) * ndim)
569         Вызывает std::copy(d21val_aux.GetData() + (IndexV * nb_pt1 + IndexU) * ndim, d21val_aux.GetData() + ((IndexV * nb_pt1 + IndexU) + 1) * ndim, deruv + (IndexV * nb_pt1 + IndexU) * ndim)
```

<a id="sym-1274233"></a>

## UE::CADKernel::BSpline::EvaluatePoint

Source/Runtime/Datasmith/CADKernel/Base/Private/Math/BSpline.cpp, строка 576 · function

```
void UE::CADKernel::BSpline::EvaluatePoint(const FNURBSCurve & Nurbs,double Coordinate,FCurvePoint & OutPoint,int32 DerivativeOrder)
```

AST · строки 576–626

```
578 Вызывает ensureCADKernel(Nurbs.GetDimension() == 3)
580 Записывает в OutPoint.DerivativeOrder значение DerivativeOrder
582 Объявляет — double ValueH[4];
583 Объявляет — double GradientH[4];
584 Объявляет — double LaplacianH[4];
586 Объявляет — int32 PoleDimension = Nurbs.GetDimension() + (Nurbs.IsRational() ? 1 : 0);
588 Вызывает BSpline::Interpolate1DBSpline(Nurbs.GetDegree(), Nurbs.GetPoleCount(), Nurbs.GetNodalVector().GetData(), PoleDimension, Nurbs.GetHPoles().GetData(), 1, &Coordinate, DerivativeOrder, ValueH, GradientH, LaplacianH)
590 Если (Nurbs.IsRational())
592   Вызывает OutPoint.Point.Set(ValueH[0] / ValueH[3], ValueH[1] / ValueH[3], ValueH[2] / ValueH[3])
594 Иначе
596   Вызывает OutPoint.Point.Set(ValueH[0], ValueH[1], ValueH[2])
599 Если (DerivativeOrder > 0)
601   Если (Nurbs.IsRational())
603     Записывает в OutPoint.Gradient.X значение (GradientH[0] - GradientH[3] * ValueH[0] / ValueH[3]) / ValueH[3]
604     Записывает в OutPoint.Gradient.Y значение (GradientH[1] - GradientH[3] * ValueH[1] / ValueH[3]) / ValueH[3]
605     Записывает в OutPoint.Gradient.Z значение (GradientH[2] - GradientH[3] * ValueH[2] / ValueH[3]) / ValueH[3]
607   Иначе
609     Вызывает OutPoint.Gradient.Set(GradientH[0], GradientH[1], GradientH[2])
612   Если (DerivativeOrder > 1)
614     Если (Nurbs.IsRational())
616       Записывает в OutPoint.Laplacian.X значение (LaplacianH[0] * ValueH[3] - LaplacianH[3] * ValueH[0] - 2.0 * GradientH[3] * (GradientH[0] - GradientH[3] * ValueH[0] / ValueH[3])) / (ValueH[3] * ValueH[3])
617       Записывает в OutPoint.Laplacian.Y значение (LaplacianH[1] * ValueH[3] - LaplacianH[3] * ValueH[1] - 2.0 * GradientH[3] * (GradientH[1] - GradientH[3] * ValueH[1] / ValueH[3])) / (ValueH[3] * ValueH[3])
618       Записывает в OutPoint.Laplacian.Z значение (LaplacianH[2] * ValueH[3] - LaplacianH[3] * ValueH[2] - 2.0 * GradientH[3] * (GradientH[2] - GradientH[3] * ValueH[2] / ValueH[3])) / (ValueH[3] * ValueH[3])
620     Иначе
622       Вызывает OutPoint.Laplacian.Set(LaplacianH[0], LaplacianH[1], LaplacianH[2])
```

<a id="sym-1274234"></a>

## UE::CADKernel::BSpline::Evaluate2DPoint

Source/Runtime/Datasmith/CADKernel/Base/Private/Math/BSpline.cpp, строка 628 · function

```
void UE::CADKernel::BSpline::Evaluate2DPoint(const FNURBSCurve & Nurbs,double Coordinate,FCurvePoint2D & OutPoint,int32 DerivativeOrder)
```

AST · строки 628–679

```
630 Вызывает ensureCADKernel(Nurbs.GetDimension() == 2)
632 Записывает в OutPoint.DerivativeOrder значение DerivativeOrder
634 Объявляет — double ValueH[3];
635 Объявляет — double GradientH[3];
636 Объявляет — double LaplacianH[3];
638 Объявляет — int32 PoleDimension = Nurbs.GetDimension() + (Nurbs.IsRational() ? 1 : 0);
639 Вызывает BSpline::Interpolate1DBSpline(Nurbs.GetDegree(), Nurbs.GetPoleCount(), Nurbs.GetNodalVector().GetData(), PoleDimension, Nurbs.GetHPoles().GetData(), 1, &Coordinate, DerivativeOrder, ValueH, GradientH, LaplacianH)
641 Объявляет — const double InvWeight = 1. / ValueH[2];
643 Если (Nurbs.IsRational())
645   Вызывает OutPoint.Point.Set(ValueH[0] * InvWeight, ValueH[1] * InvWeight)
647 Иначе
649   Вызывает OutPoint.Point.Set(ValueH[0], ValueH[1])
652 Если (DerivativeOrder > 0)
654   Если (Nurbs.IsRational())
656     Записывает в OutPoint.Gradient.X значение (GradientH[0] - GradientH[2] * ValueH[0] * InvWeight) * InvWeight
657     Записывает в OutPoint.Gradient.Y значение (GradientH[1] - GradientH[2] * ValueH[1] * InvWeight) * InvWeight
659   Иначе
661     Вызывает OutPoint.Gradient.Set(GradientH[0], GradientH[1])
664   Если (DerivativeOrder > 1)
666     Если (Nurbs.IsRational())
668       Объявляет — const double InvWeightSquared = InvWeight * InvWeight;
670       Записывает в OutPoint.Laplacian.X значение (LaplacianH[0] * ValueH[2] - LaplacianH[2] * ValueH[0] - 2.0 * GradientH[2] * (GradientH[0] - GradientH[2] * ValueH[0] * InvWeight)) * InvWeightSquared
671       Записывает в OutPoint.Laplacian.Y значение (LaplacianH[1] * ValueH[2] - LaplacianH[2] * ValueH[1] - 2.0 * GradientH[2] * (GradientH[1] - GradientH[2] * ValueH[1] * InvWeight)) * InvWeightSquared
673     Иначе
675       Вызывает OutPoint.Laplacian.Set(LaplacianH[0], LaplacianH[1])
```

<a id="sym-1274235"></a>

## UE::CADKernel::BSpline::DuplicateNurbsCurveWithHigherDegree

Source/Runtime/Datasmith/CADKernel/Base/Private/Math/BSpline.cpp, строка 681 · function

```
TSharedPtr<FNURBSCurve> UE::CADKernel::BSpline::DuplicateNurbsCurveWithHigherDegree(int32 Degre,const FNURBSCurve & InCurve)
```

AST · строки 681–698

```
684 Возвращает TSharedPtr<FNURBSCurve>()
686 Ветка препроцессора — #ifdef UETOOL_5046_WIP
687   Объявляет — TArray<FVector> NewPoles;
688   Объявляет — TArray<double> NewNodalVector;
689   Объявляет — TArray<double> NewWeights;
691   Вызывает DuplicateNurbsCurveWithHigherDegree(Degre, InCurve.GetPoles(), InCurve.GetNodalVector(), InCurve.GetWeights(), NewPoles, NewNodalVector, NewWeights)
692   Если (NewPoles.IsEmpty())
694     Возвращает TSharedPtr<FNURBSCurve>()
696   Возвращает FEntity::MakeShared<FNURBSCurve>(Degre, NewNodalVector, NewPoles, NewWeights, InCurve.GetDimension())
```

<a id="sym-1274236"></a>

## UE::CADKernel::BSpline::EvaluatePoint

Source/Runtime/Datasmith/CADKernel/Base/Private/Math/BSpline.cpp, строка 701 · function

```
void UE::CADKernel::BSpline::EvaluatePoint(const FNURBSSurface & Nurbs,const FVector2d & InPoint2D,FSurfacicPoint & OutPoint3D,int32 InDerivativeOrder)
```

AST · строки 701–770

```
703 Объявляет — double Point4[4];
704 Объявляет — double GradientU[4];
705 Объявляет — double GradientV[4];
706 Объявляет — double LaplacianU[4];
707 Объявляет — double LaplacianV[4];
708 Объявляет — double LaplacianUV[4];
710 Вызывает BSpline::Interpolate2DBSpline(Nurbs.GetDegree(EIso::IsoU), Nurbs.GetDegree(EIso::IsoV), Nurbs.GetPoleCount(EIso::IsoU), Nurbs.GetPoleCount(EIso::IsoV), Nurbs.GetNodalVector(EIso::IsoU).GetData(), Nurbs.GetNodalVector(EIso::IsoV).GetData(), Nurbs.IsRational() ? 4 : 3, Nurbs.GetHPoles().GetData(), 1, &InPoint2D.X, 1, &InPoint2D.Y, InDerivativeOrder, Point4, GradientU, GradientV, LaplacianU, LaplacianV, LaplacianUV)
714 Записывает в OutPoint3D.DerivativeOrder значение InDerivativeOrder
716 Если (Nurbs.IsRational())
718   Вызывает OutPoint3D.Point.Set(Point4[0] / Point4[3], Point4[1] / Point4[3], Point4[2] / Point4[3])
720   Объявляет — double PointHSquare = FMath::Square(Point4[3]);
722   Если (InDerivativeOrder > 0)
724     Записывает в OutPoint3D.GradientU.X значение (GradientU[0] * Point4[3] - Point4[0] * GradientU[3]) / PointHSquare
725     Записывает в OutPoint3D.GradientU.Y значение (GradientU[1] * Point4[3] - Point4[1] * GradientU[3]) / PointHSquare
726     Записывает в OutPoint3D.GradientU.Z значение (GradientU[2] * Point4[3] - Point4[2] * GradientU[3]) / PointHSquare
728     Записывает в OutPoint3D.GradientV.X значение (GradientV[0] * Point4[3] - Point4[0] * GradientV[3]) / PointHSquare
729     Записывает в OutPoint3D.GradientV.Y значение (GradientV[1] * Point4[3] - Point4[1] * GradientV[3]) / PointHSquare
730     Записывает в OutPoint3D.GradientV.Z значение (GradientV[2] * Point4[3] - Point4[2] * GradientV[3]) / PointHSquare
733   Если (InDerivativeOrder > 1)
735     Объявляет — double PointHCubic = Point4[3] * Point4[3] * Point4[3];
736     Объявляет — double GradientUHSquare = FMath::Square(GradientU[3]);
737     Объявляет — double GradientVHSquare = FMath::Square(GradientV[3]);
738     Объявляет — double GradientUHVH = GradientU[3] * GradientV[3];
740     Записывает в OutPoint3D.LaplacianU.X значение (LaplacianU[0] * Point4[3] - Point4[0] * LaplacianU[3] - 2.0 * GradientU[0] * GradientU[3]) / PointHSquare + 2.0 * Point4[0] * GradientUHSquare / PointHCubic
741     Записывает в OutPoint3D.LaplacianU.Y значение (LaplacianU[1] * Point4[3] - Point4[1] * LaplacianU[3] - 2.0 * GradientU[1] * GradientU[3]) / PointHSquare + 2.0 * Point4[1] * GradientUHSquare / PointHCubic
742     Записывает в OutPoint3D.LaplacianU.Z значение (LaplacianU[2] * Point4[3] - Point4[2] * LaplacianU[3] - 2.0 * GradientU[2] * GradientU[3]) / PointHSquare + 2.0 * Point4[2] * GradientUHSquare / PointHCubic
744     Записывает в OutPoint3D.LaplacianV.X значение (LaplacianV[0] * Point4[3] - Point4[0] * LaplacianV[3] - 2.0 * GradientV[0] * GradientV[3]) / PointHSquare + 2.0 * Point4[0] * GradientVHSquare / PointHCubic
745     Записывает в OutPoint3D.LaplacianV.Y значение (LaplacianV[1] * Point4[3] - Point4[1] * LaplacianV[3] - 2.0 * GradientV[1] * GradientV[3]) / PointHSquare + 2.0 * Point4[1] * GradientVHSquare / PointHCubic
746     Записывает в OutPoint3D.LaplacianV.Z значение (LaplacianV[2] * Point4[3] - Point4[2] * LaplacianV[3] - 2.0 * GradientV[2] * GradientV[3]) / PointHSquare + 2.0 * Point4[2] * GradientVHSquare / PointHCubic
748     Записывает в OutPoint3D.LaplacianUV.X значение (LaplacianUV[0] * Point4[3] - Point4[0] * LaplacianUV[3] - GradientU[0] * GradientV[3] - GradientV[0] * GradientU[3]) / PointHSquare + 2.0 * Point4[0] * GradientUHVH / PointHCubic
749     Записывает в OutPoint3D.LaplacianUV.Y значение (LaplacianUV[1] * Point4[3] - Point4[1] * LaplacianUV[3] - GradientU[1] * GradientV[3] - GradientV[1] * GradientU[3]) / PointHSquare + 2.0 * Point4[1] * GradientUHVH / PointHCubic
750     Записывает в OutPoint3D.LaplacianUV.Z значение (LaplacianUV[2] * Point4[3] - Point4[2] * LaplacianUV[3] - GradientU[2] * GradientV[3] - GradientV[2] * GradientU[3]) / PointHSquare + 2.0 * Point4[2] * GradientUHVH / PointHCubic
753 Иначе
755   Вызывает OutPoint3D.Point.Set(Point4[0], Point4[1], Point4[2])
757   Если (InDerivativeOrder > 0)
759     Вызывает OutPoint3D.GradientU.Set(GradientU[0], GradientU[1], GradientU[2])
760     Вызывает OutPoint3D.GradientV.Set(GradientV[0], GradientV[1], GradientV[2])
762     Если (InDerivativeOrder > 1)
764       Вызывает OutPoint3D.LaplacianU.Set(LaplacianU[0], LaplacianU[1], LaplacianU[2])
765       Вызывает OutPoint3D.LaplacianV.Set(LaplacianV[0], LaplacianV[1], LaplacianV[2])
766       Вызывает OutPoint3D.LaplacianUV.Set(LaplacianUV[0], LaplacianUV[1], LaplacianUV[2])
```

<a id="sym-1274237"></a>

## UE::CADKernel::BSpline::EvaluatePointGrid

Source/Runtime/Datasmith/CADKernel/Base/Private/Math/BSpline.cpp, строка 772 · function

```
void UE::CADKernel::BSpline::EvaluatePointGrid(const FNURBSSurface & Nurbs,const FCoordinateGrid & Coords,FSurfacicSampling & OutPoints,bool bComputeNormals)
```

AST · строки 772–859

```
774 Объявляет — const int32 ULineCount = (int32)Coords.IsoCount(EIso::IsoU);
775 Объявляет — const int32 VLineCount = (int32)Coords.IsoCount(EIso::IsoV);
776 Объявляет — const int32 PointCount = ULineCount * VLineCount;
778 Записывает в OutPoints.bWithNormals значение bComputeNormals
780 Вызывает OutPoints.Set2DCoordinates(Coords)
783 Объявляет — TArray<double> HPoints;
784 Объявляет — int32 PointDim = Nurbs.IsRational() ? 4 : 3;
785 Вызывает HPoints.SetNum(PointCount * PointDim)
787 Объявляет — TArray<double> UGradients;
788 Объявляет — TArray<double> VGradients;
790 Объявляет — int32 DerivativeOrder = 0;
791 Если (bComputeNormals)
793   Записывает в OutPoints.bWithNormals значение true
794   Вызывает UGradients.SetNum(PointCount * PointDim)
795   Вызывает VGradients.SetNum(PointCount * PointDim)
796   Записывает в DerivativeOrder значение 1
799 Вызывает BSpline::Interpolate2DBSpline(Nurbs.GetDegree(EIso::IsoU), Nurbs.GetDegree(EIso::IsoV), Nurbs.GetPoleCount(EIso::IsoU), Nurbs.GetPoleCount(EIso::IsoV), Nurbs.GetNodalVector(EIso::IsoU).GetData(), Nurbs.GetNodalVector(EIso::IsoV).GetData(), Nurbs.IsRational() ? 4 : 3, Nurbs.GetHPoles().GetData(), ULineCount, Coords[EIso::IsoU].GetData(), VLineCount, Coords[EIso::IsoV].GetData(), DerivativeOrder, HPoints.GetData(), UGradients.GetData(), VGradients.GetData(), nullptr, nullptr, nullptr)
804 Вызывает OutPoints.Points3D.SetNum(PointCount)
805 Если (Nurbs.IsRational())
807   Цикл — for (int32 Index = 0, Hndex = 0; Index < PointCount; Index++, Hndex += 4)
809     Объявляет — double* HPoint = HPoints.GetData() + Hndex;
810     Вызывает OutPoints.Points3D[Index].Set(HPoint[0] / HPoint[3], HPoint[1] / HPoint[3], HPoint[2] / HPoint[3])
813 Иначе
815   Вызывает memcpy(OutPoints.Points3D.GetData(), HPoints.GetData(), PointCount * sizeof(FVector))
818 Если (bComputeNormals)
820   Вызывает OutPoints.Normals.SetNum(PointCount)
822   Если (Nurbs.IsRational())
824     Объявляет — FVector DeltaU;
825     Объявляет — FVector DeltaV;
826     Цикл — for (int32 Index = 0; Index < PointCount; Index++)
828       Объявляет — double* HPoint = HPoints.GetData() + Index * 4;
829       Объявляет — double SquarePointH = FMath::Square(HPoint[3]);
830       Объявляет — double* UGradient = UGradients.GetData() + Index * 4;
831       Объявляет — double* VGradient = VGradients.GetData() + Index * 4;
833       Записывает в DeltaU.X значение (UGradient[0] * HPoint[3] - HPoint[0] * UGradient[3]) / SquarePointH
834       Записывает в DeltaU.Y значение (UGradient[1] * HPoint[3] - HPoint[1] * UGradient[3]) / SquarePointH
835       Записывает в DeltaU.Z значение (UGradient[2] * HPoint[3] - HPoint[2] * UGradient[3]) / SquarePointH
837       Записывает в DeltaV.X значение (VGradient[0] * HPoint[3] - HPoint[0] * VGradient[3]) / SquarePointH
838       Записывает в DeltaV.Y значение (VGradient[1] * HPoint[3] - HPoint[1] * VGradient[3]) / SquarePointH
839       Записывает в DeltaV.Z значение (VGradient[2] * HPoint[3] - HPoint[2] * VGradient[3]) / SquarePointH
841       Записывает в OutPoints.Normals[Index] значение (FVector3f)(DeltaU ^ DeltaV)
844   Иначе
846     Объявляет — double* UGradientsPtr = UGradients.GetData();
847     Объявляет — double* VGradientsPtr = VGradients.GetData();
848     Цикл — for (int32 Index = 0; Index < PointCount; Index++, UGradientsPtr += 3, VGradientsPtr += 3)
850       Объявляет — const FVector UGradient(UGradientsPtr[0], UGradientsPtr[1], UGradientsPtr[2]);
851       Объявляет — const FVector VGradient(VGradientsPtr[0], VGradientsPtr[1], VGradientsPtr[2]);
853       Записывает в OutPoints.Normals[Index] значение (FVector3f)(UGradient ^ VGradient)
857   Вызывает OutPoints.NormalizeNormals()
```

<a id="sym-1274238"></a>

## UE::CADKernel::BSpline::DeBoorValeursBSpline

Source/Runtime/Datasmith/CADKernel/Base/Private/Math/BSpline.cpp, строка 873 · function

```
void UE::CADKernel::BSpline::DeBoorValeursBSpline(const int32 Degre,const double * const NodalVector,const int32 SegmentIndex,const int32 PointDimension,const int32 DeriveOrder,const double Coordinate,double * const InterationPoles,double * const InterationGardient,double * const lap_aux,double * const OutPoint,double * const OutGradient,double * const OutLaplacien)
```

AST · строки 873–958

```
888 Объявляет — double DeltaU, OneOnDeltaU, tu, tu1;
889 Объявляет — int32 Index, IndexJ, i_aux, IndexK, deg1;
891 Записывает в deg1 значение Degre + 1
894 Цикл — for (IndexK = 1; IndexK <= Degre; IndexK++)
896   Цикл — for (Index = SegmentIndex - Degre + IndexK + 1, i_aux = IndexK; Index <= SegmentIndex + 1; Index++, i_aux++)
898     Записывает в DeltaU значение NodalVector[Index + Degre - IndexK] - NodalVector[Index - 1]
899     Если (DeltaU <= 1.e-13)
901       Записывает в tu значение 0.
902       Записывает в OneOnDeltaU значение 0.
904     Иначе
906       Записывает в tu значение (Coordinate - NodalVector[Index - 1]) / DeltaU
907       Записывает в OneOnDeltaU значение 1. / DeltaU
910     Записывает в tu1 значение 1. - tu
913     Объявляет — int32 A = (i_aux + IndexK * deg1) * PointDimension;
914     Объявляет — int32 B = A - deg1 * PointDimension;
915     Цикл — for (IndexJ = 0; IndexJ < PointDimension; IndexJ++, A++, B++)
917       Записывает в InterationPoles[A] значение InterationPoles[B - PointDimension] * tu1 + InterationPoles[B] * tu
922     Если (DeriveOrder >= 1)
924       Записывает в A значение (i_aux + IndexK * deg1) * PointDimension
925       Записывает в B значение A - deg1 * PointDimension
926       Цикл — for (IndexJ = 0; IndexJ < PointDimension; IndexJ++, A++, B++)
928         Записывает в InterationGardient[A] значение (InterationPoles[B] - InterationPoles[B - PointDimension]) * OneOnDeltaU + InterationGardient[B - PointDimension] * tu1 + InterationGardient[B] * tu
934     Если (DeriveOrder >= 2)
936       Цикл — for (IndexJ = 0; IndexJ < PointDimension; IndexJ++)
938         Записывает в lap_aux[(i_aux + IndexK * deg1) * PointDimension + IndexJ] значение lap_aux[(i_aux - 1 + (IndexK - 1) * deg1) * PointDimension + IndexJ] * tu1 + lap_aux[(i_aux + (IndexK - 1) * deg1) * PointDimension + IndexJ] * tu + 2. * (InterationGardient[(i_aux + (IndexK - 1) * deg1) * PointDimension + IndexJ] - InterationGardient[(i_aux - 1 + (IndexK - 1) * deg1) * PointDimension + IndexJ]) * OneOnDeltaU
945 Вызывает std::copy(InterationPoles + (deg1 * deg1 - 1) * PointDimension, InterationPoles + ((deg1 * deg1 - 1) + 1) * PointDimension, OutPoint)
948 Если (DeriveOrder > 0)
950   Вызывает std::copy(InterationGardient + (deg1 * deg1 - 1) * PointDimension, InterationGardient + ((deg1 * deg1 - 1) + 1) * PointDimension, OutGradient)
954 Если (DeriveOrder > 1)
956   Вызывает std::copy(lap_aux + (deg1 * deg1 - 1) * PointDimension, lap_aux + ((deg1 * deg1 - 1) + 1) * PointDimension, OutLaplacien)
```

<a id="sym-1274239"></a>

## UE::CADKernel::BSpline::calculerBaseBSpline

Source/Runtime/Datasmith/CADKernel/Base/Private/Math/BSpline.cpp, строка 974 · function

```
void UE::CADKernel::BSpline::calculerBaseBSpline(const int32 degre,const int32 derivee,const int32 nb_pole,const double * const knot,const int32 nb_pt,const double * const tab_u,double * const valeur,double * const Gradient,double * const Laplacian)
```

AST · строки 974–1027

```
986 Объявляет — TArray<double> tab_p, val, gra, la;
987 Объявляет — int32 i, ndim;
989 Записывает в ndim значение 1
993 Вызывает tab_p.SetNum(nb_pole)
994 Вызывает val.SetNum(nb_pt)
996 Если (derivee > 0)
998   Вызывает gra.SetNum(nb_pt)
999   Если (derivee > 1)
1001     Вызывает la.SetNum(nb_pt)
1005 Цикл — for (i = 0; i < nb_pole; i++)
1008   Вызывает tab_p.Init(0.0, nb_pole)
1009   Записывает в tab_p[i] значение 1.0
1011   Вызывает Interpolate1DBSpline(degre, nb_pole, knot, ndim, &tab_p[0], nb_pt, tab_u, derivee, &val[0], derivee > 0 ? &gra[0] : nullptr, derivee > 1 ? &la[0] : nullptr)
1014   Вызывает std::copy(valeur + i * nb_pt, valeur + i * nb_pt + nb_pt, val.GetData())
1016   Если (derivee > 0)
1019     Вызывает std::copy(Gradient + i * nb_pt, Gradient + i * nb_pt + nb_pt, gra.GetData())
1020     Если (derivee > 1)
1023       Вызывает std::copy(Laplacian + i * nb_pt, Laplacian + i * nb_pt + nb_pt, la.GetData())
```

<a id="sym-1274240"></a>

## UE::CADKernel::BSpline::calculateN_HR

Source/Runtime/Datasmith/CADKernel/Base/Private/Math/BSpline.cpp, строка 1029 · function

```
double UE::CADKernel::BSpline::calculateN_HR(double u,const double * knots,int32 n,int32 l)
```

AST · строки 1029–1046

```
1031 Если (n == 0)
1033   Если (FMath::IsNearlyEqual(knots[l - 1], knots[l]) && FMath::IsNearlyEqual(u, knots[l]))
1033     Возвращает 1
1034   Иначе
1034     Если (knots[l - 1] <= u && u < knots[l])
1034       Возвращает 1
1035   Возвращает 0
1038 Объявляет — double n1 = calculateN_HR(u, knots, n - 1, l);
1039 Объявляет — double n2 = calculateN_HR(u, knots, n - 1, l + 1);
1041 Объявляет — double c1 = 0, c2 = 0;
1042 Если (!FMath::IsNearlyZero(n1))
1042   Записывает в c1 значение (u - knots[l - 1]) / (knots[l + n - 1] - knots[l - 1])
1043 Если (!FMath::IsNearlyZero(n2))
1043   Записывает в c2 значение (knots[l + n] - u) / (knots[l + n] - knots[l])
1045 Возвращает c1 * n1 + c2 * n2
```

<a id="sym-1274241"></a>

## UE::CADKernel::BSpline::calculateNd1_HR

Source/Runtime/Datasmith/CADKernel/Base/Private/Math/BSpline.cpp, строка 1048 · function

```
double UE::CADKernel::BSpline::calculateNd1_HR(double u,const double * knots,int32 n,int32 l)
```

AST · строки 1048–1065

```
1050 Если (n == 0)
1050   Возвращает 0
1052 Объявляет — double n1 = calculateN_HR(u, knots, n - 1, l);
1053 Объявляет — double n2 = calculateN_HR(u, knots, n - 1, l + 1);
1054 Объявляет — double n1d1 = calculateNd1_HR(u, knots, n - 1, l);
1055 Объявляет — double n2d1 = calculateNd1_HR(u, knots, n - 1, l + 1);
1057 Объявляет — double c1 = 0, c2 = 0, c1d1 = 0, c2d1 = 0;
1058 Если (!FMath::IsNearlyZero(n1))
1058   Записывает в c1d1 значение (1. - 0.) / (knots[l + n - 1] - knots[l - 1])
1059 Если (!FMath::IsNearlyZero(n1d1))
1059   Записывает в c1 значение (u - knots[l - 1]) / (knots[l + n - 1] - knots[l - 1])
1060 Если (!FMath::IsNearlyZero(n2))
1060   Записывает в c2d1 значение (0. - 1.) / (knots[l + n] - knots[l])
1061 Если (!FMath::IsNearlyZero(n2d1))
1061   Записывает в c2 значение (knots[l + n] - u) / (knots[l + n] - knots[l])
1063 Возвращает c1d1 * n1 + c1 * n1d1 + c2d1 * n2 + c2 * n2d1
```

<a id="sym-1274242"></a>

## UE::CADKernel::BSpline::calculateNd2_HR

Source/Runtime/Datasmith/CADKernel/Base/Private/Math/BSpline.cpp, строка 1067 · function

```
double UE::CADKernel::BSpline::calculateNd2_HR(double u,const double * knots,int32 n,int32 l)
```

AST · строки 1067–1091

```
1069 Если (n == 0)
1071   Возвращает 0
1074 Объявляет — double n1 = calculateN_HR(u, knots, n - 1, l);
1075 Объявляет — double n2 = calculateN_HR(u, knots, n - 1, l + 1);
1076 Объявляет — double n1d1 = calculateNd1_HR(u, knots, n - 1, l);
1077 Объявляет — double n2d1 = calculateNd1_HR(u, knots, n - 1, l + 1);
1078 Объявляет — double n1d2 = calculateNd2_HR(u, knots, n - 1, l);
1079 Объявляет — double n2d2 = calculateNd2_HR(u, knots, n - 1, l + 1);
1081 Объявляет — double c1 = 0, c2 = 0, c1d1 = 0, c2d1 = 0, c1d2 = 0, c2d2 = 0;
1082 Если (!FMath::IsNearlyZero(knots[l + n - 1] - knots[l - 1]))
1082   Записывает в c1d1 значение (1. - 0.) / (knots[l + n - 1] - knots[l - 1])
1083 Если (!FMath::IsNearlyZero(knots[l + n - 1] - knots[l - 1]))
1083   Записывает в c1 значение (u - knots[l - 1]) / (knots[l + n - 1] - knots[l - 1])
1084 Если (!FMath::IsNearlyZero(knots[l + n] - knots[l]))
1084   Записывает в c2d1 значение (0. - 1.) / (knots[l + n] - knots[l])
1085 Если (!FMath::IsNearlyZero(knots[l + n] - knots[l]))
1085   Записывает в c2 значение (knots[l + n] - u) / (knots[l + n] - knots[l])
1087 Возвращает c1d2 * n1 + c1d1 * n1d1 + c1d1 * n1d1 + c1 * n1d2 + c2d2 * n2 + c2d1 * n2d1 + c2d1 * n2d1 + c2 * n2d2
```

<a id="sym-1274243"></a>

## UE::CADKernel::BSpline::calculateNd3_HR

Source/Runtime/Datasmith/CADKernel/Base/Private/Math/BSpline.cpp, строка 1093 · function

```
double UE::CADKernel::BSpline::calculateNd3_HR(double u,const double * knots,int32 n,int32 l)
```

AST · строки 1093–1120

```
1095 Если (n == 0)
1095   Возвращает 0
1097 Объявляет — double n1 = calculateN_HR(u, knots, n - 1, l);
1098 Объявляет — double n2 = calculateN_HR(u, knots, n - 1, l + 1);
1099 Объявляет — double n1d1 = calculateNd1_HR(u, knots, n - 1, l);
1100 Объявляет — double n2d1 = calculateNd1_HR(u, knots, n - 1, l + 1);
1101 Объявляет — double n1d2 = calculateNd2_HR(u, knots, n - 1, l);
1102 Объявляет — double n2d2 = calculateNd2_HR(u, knots, n - 1, l + 1);
1103 Объявляет — double n1d3 = calculateNd3_HR(u, knots, n - 1, l);
1104 Объявляет — double n2d3 = calculateNd3_HR(u, knots, n - 1, l + 1);
1106 Объявляет — double c1 = 0, c2 = 0, c1d1 = 0, c2d1 = 0, c1d2 = 0, c2d2 = 0, c1d3 = 0, c2d3 = 0;
1107 Если (!FMath::IsNearlyZero(knots[l + n - 1] - knots[l - 1]))
1107   Записывает в c1d1 значение (1. - 0.) / (knots[l + n - 1] - knots[l - 1])
1108 Если (!FMath::IsNearlyZero(knots[l + n - 1] - knots[l - 1]))
1108   Записывает в c1 значение (u - knots[l - 1]) / (knots[l + n - 1] - knots[l - 1])
1109 Если (!FMath::IsNearlyZero(knots[l + n] - knots[l]))
1109   Записывает в c2d1 значение (0. - 1.) / (knots[l + n] - knots[l])
1110 Если (!FMath::IsNearlyZero(knots[l + n] - knots[l]))
1110   Записывает в c2 значение (knots[l + n] - u) / (knots[l + n] - knots[l])
1112 Возвращает c1d3 * n1 + c1d2 * n1d1 + c1d2 * n1d1 + c1d1 * n1d2 + c1d2 * n1d1 + c1d1 * n1d2 + c1d1 * n1d2 + c1 * n1d3 + c2d3 * n2 + c2d2 * n2d1 + c2d2 * n2d1 + c2d1 * n2d2 + c2d2 * n2d1 + c2d1 * n2d2 + c2d1 * n2d2 + c2 * n2d3
```

<a id="sym-1274244"></a>

## UE::CADKernel::BSpline::calculerBaseBSpline_HR

Source/Runtime/Datasmith/CADKernel/Base/Private/Math/BSpline.cpp, строка 1122 · function

```
void UE::CADKernel::BSpline::calculerBaseBSpline_HR(const int32 degre,const int32 derivee,const int32 nb_pole,const double * const knot,const int32 nb_pt,const double * const tab_u,TArray<double> & valeur,TArray<double> & Gradient,TArray<double> & Laplacian,TArray<double> & der3)
```

AST · строки 1122–1159

```
1135 Объявляет — int32 cnt = 0;
1137 Цикл — for (int32 p = 0; p < nb_pole; p++)
1139   Цикл — for (int32 v = 0; v < nb_pt; v++)
1142     Записывает в valeur[cnt] значение calculateN_HR(tab_u[v], knot + 1, degre, p)
1144     Если (derivee >= 1)
1146       Записывает в Gradient[cnt] значение calculateNd1_HR(tab_u[v], knot + 1, degre, p)
1148     Если (derivee >= 2)
1150       Записывает в Laplacian[cnt] значение calculateNd2_HR(tab_u[v], knot + 1, degre, p)
1152     Если (derivee >= 3)
1154       Записывает в der3[cnt] значение calculateNd3_HR(tab_u[v], knot + 1, degre, p)
1156     Операция — cnt++
```

<a id="sym-1274245"></a>

## UE::CADKernel::BSpline::matricePassageMonomeBernstein

Source/Runtime/Datasmith/CADKernel/Base/Private/Math/BSpline.cpp, строка 1161 · function

```
void UE::CADKernel::BSpline::matricePassageMonomeBernstein(int32 ordre,TArray<double> & matrice)
```

AST · строки 1161–1200

```
1163 Объявляет — int32 i, j, n, signe;
1164 Объявляет — TArray<double> C;
1166 Записывает в n значение ordre - 1
1169 Вызывает C.SetNum(ordre * ordre)
1172 Цикл — for (i = 0; i < ordre * ordre; i++)
1174   Записывает в C[i] значение 0.0
1175   Записывает в matrice[i] значение 0.0
1179 Цикл — for (i = 0; i < ordre; i++)
1181   Записывает в C[i * ordre + 0] значение 1.0
1182   Записывает в C[i * ordre + i] значение 1.0
1184   Цикл — for (j = 1; j < i; j++)
1186     Записывает в C[i * ordre + j] значение C[i * ordre + j - 1] * (i - j + 1) / j
1191 Цикл — for (i = 0; i < ordre; i++)
1193   Записывает в signe значение 1
1194   Цикл — for (j = i; j < ordre; j++)
1196     Записывает в matrice[i * ordre + j] значение signe * C[n * ordre + j] * C[j * ordre + i]
1197     Обновляет signe операцией *= с -1
```

<a id="sym-1274246"></a>

## UE::CADKernel::BSpline::coeffCourbeToPolesBezier

Source/Runtime/Datasmith/CADKernel/Base/Private/Math/BSpline.cpp, строка 1202 · function

```
void UE::CADKernel::BSpline::coeffCourbeToPolesBezier(int32 order,int32 nbDim,TArray<double> & tabCoeff,TArray<double> & tabPoles)
```

AST · строки 1202–1216

```
1204 Объявляет — TArray<double> C;
1206 Вызывает C.SetNum(order * order)
1209 Вызывает matricePassageMonomeBernstein(order, C)
1212 Вызывает InverseMatrixN(C.GetData(), order)
1215 Вызывает MatrixProduct(nbDim, order, order, tabCoeff.GetData(), C.GetData(), tabPoles.GetData())
```

<a id="sym-1274247"></a>

## UE::CADKernel::BSpline::coeffSurfaceToPolesBezier

Source/Runtime/Datasmith/CADKernel/Base/Private/Math/BSpline.cpp, строка 1218 · function

```
void UE::CADKernel::BSpline::coeffSurfaceToPolesBezier(int32 orderU,int32 orderV,int32 nbDim,const TArray<double> & tabCoeff,TArray<double> & tabPoles)
```

AST · строки 1218–1264

```
1220 Объявляет — TArray<double> Cu, Cv, Cvt, Mtp;
1221 Объявляет — int32 nbVal = orderU * orderV;
1222 Объявляет — TArray<double> vecCoeff;
1223 Объявляет — TArray<double> vecPoles;
1225 Вызывает Cu.SetNum(orderU * orderU)
1226 Вызывает Cv.SetNum(orderV * orderV)
1227 Вызывает Cvt.SetNum(orderV * orderV)
1228 Вызывает Mtp.SetNum(orderU * orderV)
1230 Вызывает vecPoles.SetNum(nbVal)
1233 Вызывает matricePassageMonomeBernstein(orderU, Cu)
1236 Вызывает matricePassageMonomeBernstein(orderV, Cv)
1239 Вызывает TransposeMatrix(orderV, orderV, Cv.GetData(), Cvt.GetData())
1242 Вызывает InverseMatrixN(Cu.GetData(), orderU)
1243 Вызывает InverseMatrixN(Cvt.GetData(), orderV)
1247 Цикл — for (int32 i = 0; i < nbDim; i++)
1249   Вызывает vecCoeff.Empty()
1250   Вызывает vecCoeff.Reserve(nbVal)
1251   Цикл — for (int32 k = 0; k < nbVal; k++)
1253     Вызывает vecCoeff.Add(tabCoeff[i * nbVal + k])
1256   Вызывает MatrixProduct(orderV, orderV, orderU, Cvt.GetData(), vecCoeff.GetData(), Mtp.GetData())
1257   Вызывает MatrixProduct(orderV, orderU, orderU, Mtp.GetData(), Cu.GetData(), vecPoles.GetData())
1259   Цикл — for (int32 k = 0; k < nbVal; k++)
1261     Записывает в tabPoles[i * nbVal + k] значение vecPoles[k]
```

<a id="sym-1274248"></a>

## UE::CADKernel::BSpline::FindNotDerivableParameters

Source/Runtime/Datasmith/CADKernel/Base/Private/Math/BSpline.cpp, строка 1266 · function

```
void UE::CADKernel::BSpline::FindNotDerivableParameters(int32 Degree,int32 PoleCount,const TArray<double> & NodalVector,int32 DerivativeOrder,const FLinearBoundary & Boundary,TArray<double> & OutNotDerivableParameters)
```

AST · строки 1266–1304

```
1268 Объявляет — double udeb;
1269 Объявляет — int32 i, multiplicite;
1271 Записывает в udeb значение NodalVector[0]
1272 Записывает в i значение 1
1273 Записывает в multiplicite значение 1
1275 Цикл с условием — while (i < Degree + PoleCount + 1)
1278   Записывает в udeb значение NodalVector[i]
1279   Записывает в multiplicite значение 1
1282   Цикл с условием — while (i < Degree + PoleCount)
1284     Если (FMath::Abs(NodalVector[i + 1] - udeb) > DOUBLE_SMALL_NUMBER)
1284       Выходит из ближайшего цикла или switch — break;
1285     Операция — multiplicite++
1286     Операция — i++
1290   Если ((udeb > NodalVector[0]) && (udeb < NodalVector[Degree + PoleCount]))
1293     Если ((udeb > Boundary.Min) && (udeb < Boundary.Max))
1296       Если (multiplicite > Degree - DerivativeOrder)
1298         Вызывает OutNotDerivableParameters.Add(udeb)
1302   Операция — i++
```

<a id="sym-1274249"></a>

## UE::CADKernel::BSpline::FindNotDerivableParameters

Source/Runtime/Datasmith/CADKernel/Base/Private/Math/BSpline.cpp, строка 1306 · function

```
void UE::CADKernel::BSpline::FindNotDerivableParameters(const FNURBSCurve & Curve,int32 InDerivativeOrder,const FLinearBoundary & Boundary,TArray<double> & OutNotDerivableParameters)
```

AST · строки 1306–1309

```
1308 Вызывает FindNotDerivableParameters(Curve.GetDegree(), Curve.GetPoleCount(), Curve.GetNodalVector(), InDerivativeOrder, Boundary, OutNotDerivableParameters)
```

<a id="sym-1274250"></a>

## UE::CADKernel::BSpline::FindNotDerivableParameters

Source/Runtime/Datasmith/CADKernel/Base/Private/Math/BSpline.cpp, строка 1311 · function

```
void UE::CADKernel::BSpline::FindNotDerivableParameters(const FNURBSSurface & Nurbs,int32 InDerivativeOrder,const FSurfacicBoundary & Boundary,FCoordinateGrid & OutNotDerivableParameters)
```

AST · строки 1311–1315

```
1313 Вызывает FindNotDerivableParameters(Nurbs.GetDegree(EIso::IsoU), Nurbs.GetPoleCount(EIso::IsoU), Nurbs.GetNodalVector(EIso::IsoU), InDerivativeOrder, Boundary[EIso::IsoU], OutNotDerivableParameters[EIso::IsoU])
1314 Вызывает FindNotDerivableParameters(Nurbs.GetDegree(EIso::IsoV), Nurbs.GetPoleCount(EIso::IsoV), Nurbs.GetNodalVector(EIso::IsoV), InDerivativeOrder, Boundary[EIso::IsoV], OutNotDerivableParameters[EIso::IsoV])
```

<a id="sym-1274251"></a>

## UE::CADKernel::BSpline::SampleNodalVector

Source/Runtime/Datasmith/CADKernel/Base/Private/Math/BSpline.cpp, строка 1317 · function

```
void UE::CADKernel::BSpline::SampleNodalVector(double UMin,double UMax,TArray<double> & nodalVector,int32 nbPoles,int32 degre,TArray<double> * TabU)
```

AST · строки 1317–1377

```
1319 Объявляет — int32 ideb = degre;
1320 Объявляет — int32 ifin = nbPoles;
1322 Объявляет — double uCourant = nodalVector[ideb];
1323 Объявляет — double u1 = UMin;
1324 Объявляет — double u2 = UMax;
1326 Вызывает TabU->Empty()
1328 Цикл — for (int32 i = ideb; i < ifin; i++)
1330   Если (nodalVector[i + 1] < UMin)
1332     Записывает в uCourant значение nodalVector[i + 1]
1333     Переходит к следующей итерации — continue;
1337   Если (FMath::Abs(nodalVector[i + 1] - nodalVector[i]) < DOUBLE_SMALL_NUMBER)
1337     Переходит к следующей итерации — continue;
1338   Иначе
1338     Записывает в uCourant значение nodalVector[i]
1341   Если (uCourant > u1 + DOUBLE_SMALL_NUMBER)
1341     Записывает в u1 значение uCourant
1342   Если (nodalVector[i + 1] < u2 - DOUBLE_SMALL_NUMBER)
1342     Записывает в u2 значение nodalVector[i + 1]
1345   Если (degre <= 1)
1349     Если (u1 > UMin && u2 < UMax)
1351       Вызывает TabU->Add((u1 + u2) / 2.0)
1353     Иначе
1353       Если (FMath::IsNearlyEqual(u1, UMin))
1355         Вызывает TabU->Add(u1)
1358   Иначе
1360     Вызывает TabU->Reserve(TabU->Num() + degre)
1361     Цикл — for (int32 j = 0; j < degre; j++)
1363       Вызывает TabU->Add(u1 + (u2 - u1) * (double)j / (double)degre)
1368   Если (u2 > UMax - DOUBLE_SMALL_NUMBER)
1368     Выходит из ближайшего цикла или switch — break;
1371   Записывает в u1 значение u2
1372   Записывает в u2 значение UMax
1376 Вызывает TabU->Add(UMax)
```

<a id="sym-1274252"></a>

## UE::CADKernel::BSpline::DuplicateNurbsCurveWithHigherDegree

Source/Runtime/Datasmith/CADKernel/Base/Private/Math/BSpline.cpp, строка 1379 · function

```
void UE::CADKernel::BSpline::DuplicateNurbsCurveWithHigherDegree(int32 degre,const TArray<FVector> & poles,const TArray<double> & nodalVector,const TArray<double> & weights,TArray<FVector> & newPoles,TArray<double> & newNodalVector,TArray<double> & newWeights)
```

AST · строки 1379–1476

```
1384 Объявляет — TArray<int32> segMaps;
1385 Вызывает newNodalVector.Empty()
1386 Объявляет — int32 nbSegs = 0;
1387 Цикл — for (int32 i = 0; i < nodalVector.Num(); i++)
1389   Вызывает newNodalVector.Add(nodalVector[i])
1390   Если (i == nodalVector.Num() - 1)
1392     Вызывает newNodalVector.Add(nodalVector[i])
1393     Выходит из ближайшего цикла или switch — break;
1395   Если (!FMath::IsNearlyEqual(nodalVector[i], nodalVector[i + 1]))
1397     Вызывает segMaps.Add(i)
1398     Вызывает segMaps.Add((int32)newNodalVector.Num())
1399     Вызывает newNodalVector.Add(nodalVector[i])
1400     Операция — nbSegs++
1404 Вызывает newPoles.SetNum(poles.Num() + nbSegs)
1405 Вызывает newWeights.SetNum(poles.Num() + nbSegs)
1408 Объявляет — int32 newN = degre + 1;
1410 Если (newPoles.Num() + newN - 1 != newNodalVector.Num())
1413   Вызывает newPoles.Empty()
1414   Завершает вызов без значения
1417 Объявляет — TArray<bool> polesDone;
1418 Вызывает polesDone.Init(false, newPoles.Num())
1421 Цикл — for (int32 l = 0; l < segMaps.Num(); l += 2)
1423   Объявляет — int32 seg = segMaps[l];
1424   Объявляет — int32 newSeg = segMaps[l + 1];
1426   Объявляет — int32 i;
1427   Цикл — for (i = 0; i < newN + 1; i++)
1429     Если (polesDone[newSeg - newN + 1 + i])
1429       Переходит к следующей итерации — continue;
1430     Объявляет — TArray<TArray<double>> params;
1430     Вызывает params.SetNum(newN)
1432     Цикл — for (int32 j = 0; j < newN; j++)
1434       Цикл — for (int32 k = 0; k < newN; k++)
1436         Если (k != j)
1438           Вызывает params[j].Add(newNodalVector[newSeg - newN + 1 + k + i])
1443     Объявляет — TArray<FVector> poles_;
1444     Вызывает poles_.SetNum(newN)
1445     Объявляет — TArray<double> weightsTmp;
1446     Вызывает weightsTmp.SetNum(newN)
1447     Цикл — for (int32 k = 0; k < newN; k++)
1449       Вызывает Blossom(degre, poles, nodalVector, weights, seg, params[k], poles_[k], weightsTmp[k])
1452     Объявляет — FVector pole(0, 0, 0);
1453     Объявляет — double w = 0;
1454     Цикл — for (int32 k = 0; k < newN; k++)
1456       Обновляет pole[0] операцией += с poles_[k][0] * weightsTmp[k]
1457       Обновляет pole[1] операцией += с poles_[k][1] * weightsTmp[k]
1458       Обновляет pole[2] операцией += с poles_[k][2] * weightsTmp[k]
1459       Обновляет w операцией += с weightsTmp[k]
1461     Обновляет pole[0] операцией *= с 1.0 / newN
1462     Обновляет pole[1] операцией *= с 1.0 / newN
1463     Обновляет pole[2] операцией *= с 1.0 / newN
1465     Обновляет w операцией /= с newN
1466     Обновляет pole[0] операцией *= с 1.0 / w
1467     Обновляет pole[1] операцией *= с 1.0 / w
1468     Обновляет pole[2] операцией *= с 1.0 / w
1469     Записывает в newPoles[newSeg - newN + 1 + i][0] значение pole[0]
1470     Записывает в newPoles[newSeg - newN + 1 + i][1] значение pole[1]
1471     Записывает в newPoles[newSeg - newN + 1 + i][2] значение pole[2]
1472     Записывает в newWeights[newSeg - newN + 1 + i] значение w
1473     Записывает в polesDone[newSeg - newN + 1 + i] значение true
```

<a id="sym-1274253"></a>

## UE::CADKernel::BSpline::getKnotMultiplicity

Source/Runtime/Datasmith/CADKernel/Base/Private/Math/BSpline.cpp, строка 1478 · function

```
int32 UE::CADKernel::BSpline::getKnotMultiplicity(const TArray<double> & knots,double u)
```

AST · строки 1478–1485

```
1480 Объявляет — int32 m = 0;
1481 Цикл — for (int32 i = 0; i < (int32)knots.Num(); i++)
1482   Если (FMath::IsNearlyEqual(knots[i], u))
1482     Операция — m++
1484 Возвращает m
```

<a id="sym-1274254"></a>

## UE::CADKernel::BSpline::insertKnotInKnots

Source/Runtime/Datasmith/CADKernel/Base/Private/Math/BSpline.cpp, строка 1488 · function

```
void UE::CADKernel::BSpline::insertKnotInKnots(TArray<double> & vn,double u,double * newU=nullptr)
```

AST · строки 1488–1504

```
1490 Объявляет — TArray<double> newKnots;
1491 Вызывает newKnots.Reserve(vn.Num() + 1)
1492 Объявляет — bool done = false;
1493 Цикл — for (int32 i = 0; i < (int32)vn.Num() - 1; i++)
1495   Вызывает newKnots.Add(vn[i])
1496   Если ((!done) && vn[i] <= u && u <= vn[i + 1])
1498     Вызывает newKnots.Add(newU ? *newU : u)
1499     Записывает в done значение true
1502 Вызывает newKnots.Add(vn[vn.Num() - 1])
1503 Вызывает Swap(vn, newKnots)
```

<a id="sym-1274255"></a>

## UE::CADKernel::BSpline::InsertKnot

Source/Runtime/Datasmith/CADKernel/Base/Private/Math/BSpline.cpp, строка 1506 · function

```
void UE::CADKernel::BSpline::InsertKnot(TArray<double> & vn,TArray<FVector> & poles,TArray<double> & weights,double u,double * newU)
```

AST · строки 1506–1547

```
1508 Объявляет — int32 i = 0;
1510 Объявляет — int32 n = (int32)vn.Num() - (int32)poles.Num() + 1;
1511 Объявляет — TArray<FVector> newPoles;
1512 Объявляет — TArray<double> newWeights;
1514 Вызывает newPoles.Reserve(poles.Num() + vn.Num())
1515 Вызывает newWeights.Reserve(poles.Num() + vn.Num())
1517 Вызывает newPoles.Add(poles[0])
1518 Вызывает newWeights.Add(weights[0])
1519 Объявляет — int32 front = 1;
1520 Цикл — for (i = 0; i < (int32)poles.Num() - 1; i++)
1522   Если (vn[i] <= u && u < vn[i + n])
1524     Объявляет — double w1 = weights[i];
1525     Объявляет — double w2 = weights[i + 1];
1526     Объявляет — double c1 = ((vn[i + n] - u) / (vn[i + n] - vn[i]));
1527     Объявляет — double c2 = ((u - vn[i]) / (vn[i + n] - vn[i]));
1528     Объявляет — double w = w1 * c1 + w2 * c2;
1529     Объявляет — FVector p((poles[i][0] * w1 * c1 + poles[i + 1][0] * w2 * c2) / w, (poles[i][1] * w1 * c1 + poles[i + 1][1] * w2 * c2) / w, (poles[i][2] * w1 * c1 + poles[i + 1][2] * w2 * c2) / w);
1532     Вызывает newPoles.Add(p)
1533     Вызывает newWeights.Add(w)
1534     Записывает в front значение 0
1535     Переходит к следующей итерации — continue;
1537   Вызывает newPoles.Add(poles[i + front])
1538   Вызывает newWeights.Add(weights[i + front])
1540 Вызывает newPoles.Add(poles[poles.Num() - 1])
1541 Вызывает newWeights.Add(weights[poles.Num() - 1])
1543 Вызывает Swap(poles, newPoles)
1544 Вызывает Swap(weights, newWeights)
1546 Вызывает insertKnotInKnots(vn, u, newU)
```

<a id="sym-1274256"></a>

## UE::CADKernel::BSpline::insertKnotVInPatch

Source/Runtime/Datasmith/CADKernel/Base/Private/Math/BSpline.cpp, строка 1549 · function

```
void UE::CADKernel::BSpline::insertKnotVInPatch(double v,int32 nbTime,TArray<double> & knotsV,TArray<TArray<FVector>> & poles,TArray<TArray<double>> & weights)
```

AST · строки 1549–1562

```
1551 Объявляет — TArray<double> knotsTmp;
1552 Объявляет — int32 nbCurveV = (int32)poles.Num();
1553 Цикл — for (int32 i = 0; i < nbCurveV; i++)
1555   Записывает в knotsTmp значение knotsV
1556   Цикл — for (int32 j = 0; j < nbTime; j++)
1558     Вызывает InsertKnot(knotsTmp, poles[i], weights[i], v)
1561 Записывает в knotsV значение knotsTmp
```

<a id="sym-1274257"></a>

## UE::CADKernel::BSpline::insertKnotUInPatch

Source/Runtime/Datasmith/CADKernel/Base/Private/Math/BSpline.cpp, строка 1564 · function

```
void UE::CADKernel::BSpline::insertKnotUInPatch(double u,int32 nbTime,TArray<double> & knotsU,TArray<TArray<FVector>> & poles,TArray<TArray<double>> & weights)
```

AST · строки 1564–1604

```
1566 Объявляет — int32 nbCurveU = (int32)poles[0].Num();
1567 Объявляет — int32 nbPoleCurveU = (int32)poles.Num();
1568 Объявляет — int32 i, j;
1569 Объявляет — TArray<FVector> polesCurveU;
1570 Объявляет — TArray<double> weightsCurveU;
1571 Объявляет — TArray<double> knotsTmp;
1573 Цикл — for (j = 0; j < nbTime; j++)
1575   Объявляет — TArray<FVector>& SubPoles = poles.Emplace_GetRef();
1576   Вызывает SubPoles.SetNum(nbCurveU)
1577   Объявляет — TArray<double>& SubWeights = weights.Emplace_GetRef();
1578   Вызывает SubWeights.Reserve(nbCurveU)
1581 Цикл — for (i = 0; i < nbCurveU; i++)
1583   Записывает в knotsTmp значение knotsU
1584   Вызывает polesCurveU.SetNum(nbPoleCurveU)
1585   Вызывает weightsCurveU.SetNum(nbPoleCurveU)
1586   Цикл — for (j = 0; j < nbPoleCurveU; j++)
1588     Записывает в polesCurveU[j] значение poles[j][i]
1589     Записывает в weightsCurveU[j] значение weights[j][i]
1592   Цикл — for (j = 0; j < nbTime; j++)
1594     Вызывает InsertKnot(knotsTmp, polesCurveU, weightsCurveU, u)
1597   Цикл — for (j = 0; j < (int32)polesCurveU.Num(); j++)
1599     Записывает в poles[j][i] значение polesCurveU[j]
1600     Записывает в weights[j][i] значение weightsCurveU[j]
1603 Записывает в knotsU значение knotsTmp
```

<a id="sym-1274258"></a>

## UE::CADKernel::BSpline::rebound

Source/Runtime/Datasmith/CADKernel/Base/Private/Math/BSpline.cpp, строка 1606 · function

```
void UE::CADKernel::BSpline::rebound(TArray<double> & knots,TArray<FVector> & poles,TArray<double> & weights,double u1,double u2)
```

AST · строки 1606–1652

```
1609 Если (u1 > u2)
1612   Вызывает Algo::Reverse(knots)
1613   Вызывает Algo::Reverse(poles)
1614   Вызывает Algo::Reverse(weights)
1617 Объявляет — int32 deg = (int32)knots.Num() - (int32)poles.Num() + 1;
1620 Цикл с условием — while (getKnotMultiplicity(knots, u1) < deg)
1622   Вызывает InsertKnot(knots, poles, weights, u1)
1624 Цикл с условием — while (getKnotMultiplicity(knots, u2) < deg)
1626   Вызывает InsertKnot(knots, poles, weights, u2)
1630 Объявляет — int32 u1Ind = -1, u2Ind = -1;
1631 Цикл — for (int32 i = 0; i < (int32)knots.Num(); i++)
1633   Если (FMath::IsNearlyEqual(knots[i], u1) && u1Ind == -1)
1633     Записывает в u1Ind значение i
1634   Если (FMath::IsNearlyEqual(knots[i], u2) && u2Ind == -1)
1634     Записывает в u2Ind значение i
1638 Объявляет — TArray<double> tKnots;
1639 Вызывает tKnots.Append(knots.GetData() + u1Ind, u2Ind + 1 - u1Ind)
1640 Объявляет — TArray<FVector> tPoles;
1641 Вызывает tPoles.Append(poles.GetData() + u1Ind, u2Ind + 1 - u1Ind)
1642 Объявляет — TArray<double> tWeights;
1643 Вызывает tWeights.Append(weights.GetData() + u1Ind, u2Ind + 1 - u1Ind)
1646 Вызывает tKnots.Reserve(tKnots.Num() + deg - 1)
1647 Цикл — for (int32 i = 0; i < deg - 1; i++)
1647   Вызывает tKnots.Add(knots[u2Ind])
1649 Вызывает Swap(poles, tPoles)
1650 Вызывает Swap(weights, tWeights)
1651 Вызывает Swap(knots, tKnots)
```

<a id="sym-1274259"></a>

## UE::CADKernel::BSpline::homogeniseCurveKnots

Source/Runtime/Datasmith/CADKernel/Base/Private/Math/BSpline.cpp, строка 1654 · function

```
TArray<double> UE::CADKernel::BSpline::homogeniseCurveKnots(TArray<TArray<double>> & cbKnots,double uMin,double uMax)
```

AST · строки 1654–1694

```
1656 Объявляет — TArray<double> knots;
1657 Объявляет — int32 j = 0;
1659 Цикл — for (int32 i = 0; i < (int32)cbKnots.Num(); i++)
1661   Объявляет — TArray<double>& cbKnot = cbKnots[i];
1662   Если (cbKnot.Num() == 0)
1662     Переходит к следующей итерации — continue;
1663   Объявляет — double cbUMin = cbKnot[0], cbUMax = cbKnot[0];
1664   Цикл — for (j = 1; j < (int32)cbKnot.Num(); j++)
1666     Если (cbUMin > cbKnot[j])
1666       Записывает в cbUMin значение cbKnot[j]
1667     Если (cbUMax < cbKnot[j])
1667       Записывает в cbUMax значение cbKnot[j]
1670   Цикл — for (j = 0; j < (int32)cbKnot.Num(); j++)
1671     Записывает в cbKnot[j] значение uMin + (uMax - uMin) * (cbKnot[j] - cbUMin) / (cbUMax - cbUMin)
1672   Цикл — for (j = 0; j < (int32)cbKnot.Num(); j++)
1674     Цикл с условием — while (getKnotMultiplicity(knots, cbKnot[j]) < getKnotMultiplicity(cbKnot, cbKnot[j]))
1676       Вызывает knots.Add(cbKnot[j])
1679   Цикл — for (int32 k = 0; k < (int32)knots.Num(); k++)
1681     Цикл — for (j = k; j < (int32)knots.Num(); j++)
1683       Если (knots[j] < knots[k])
1685         Объявляет — double t = knots[j];
1686         Записывает в knots[j] значение knots[k]
1687         Записывает в knots[k] значение t
1693 Возвращает knots
```

<a id="sym-1274260"></a>

## UE::CADKernel::BSpline::Blossom

Source/Runtime/Datasmith/CADKernel/Base/Private/Math/BSpline.cpp, строка 1696 · function

```
void UE::CADKernel::BSpline::Blossom(int32 degre,const TArray<FVector> & poles,const TArray<double> & nodalVector,const TArray<double> & weights,int32 seg,TArray<double> & params,FVector & pnt,double & weight)
```

AST · строки 1696–1799

```
1698 Объявляет — int32 n = degre;
1699 Объявляет — int32 i = 0;
1703 Если (seg < n - 1)
1703   Записывает в seg значение n - 1
1704 Если (seg > (int32)nodalVector.Num() - n - 1)
1704   Записывает в seg значение (int32)nodalVector.Num() - n - 1
1714 Объявляет — TArray<TArray<FVector>> recursion;
1715 Вызывает recursion.SetNum(n + 1)
1716 Цикл — for (i = 0; i < n + 1; i++)
1718   Вызывает recursion[i].SetNum(n + 1)
1721 Объявляет — TArray<TArray<double>> recWeights;
1722 Вызывает recWeights.SetNum(n + 1)
1723 Цикл — for (i = 0; i < n + 1; i++)
1725   Вызывает recWeights[i].SetNum(n + 1)
1733 Объявляет — TArray<TArray<double>> startParam;
1734 Вызывает startParam.SetNum(n + 1)
1735 Цикл — for (i = 0; i < n + 1; i++)
1737   Вызывает startParam[i].SetNum(n + 1)
1740 Объявляет — TArray<TArray<double>> endParam;
1741 Вызывает endParam.SetNum(n + 1)
1742 Цикл — for (i = 0; i < n + 1; i++)
1744   Вызывает endParam[i].SetNum(n + 1)
1748 Объявляет — int32 firstPole = seg - n + 1;
1749 Объявляет — int32 lastPole = firstPole + n;
1752 Цикл — for (i = firstPole; i <= lastPole; i++)
1754   Записывает в recursion[i - firstPole][0][0] значение poles[i][0] * weights[i]
1755   Записывает в recursion[i - firstPole][0][1] значение poles[i][1] * weights[i]
1756   Записывает в recursion[i - firstPole][0][2] значение poles[i][2] * weights[i]
1757   Записывает в recWeights[i - firstPole][0] значение weights[i]
1760 Цикл — for (i = firstPole; i <= lastPole; i++)
1762   Записывает в startParam[i - firstPole][0] значение nodalVector[i]
1763   Записывает в endParam[i - firstPole][0] значение nodalVector[i + n - 1]
1768 Цикл — for (int32 c = 1; c <= n; c++)
1772   Цикл — for (int32 l = c; l <= n; l++)
1776     Объявляет — double dt = (endParam[l - 0][c - 1] - startParam[l - 1][c - 1]);
1777     Объявляет — FVector pole;
1778     Объявляет — double div = (params[c - 1] - startParam[l - 1][c - 1]) / dt;
1779     Записывает в pole[0] значение recursion[l - 1][c - 1][0] * 1.0 + (-recursion[l - 1][c - 1][0] + recursion[l][c - 1][0]) * div
1780     Записывает в pole[1] значение recursion[l - 1][c - 1][1] * 1.0 + (-recursion[l - 1][c - 1][1] + recursion[l][c - 1][1]) * div
1781     Записывает в pole[2] значение recursion[l - 1][c - 1][2] * 1.0 + (-recursion[l - 1][c - 1][2] + recursion[l][c - 1][2]) * div
1782     Объявляет — double w = recWeights[l - 1][c - 1] * 1.0 + (-recWeights[l - 1][c - 1] + recWeights[l][c - 1]) * div;
1784     Записывает в recursion[l][c][0] значение pole[0]
1785     Записывает в recursion[l][c][1] значение pole[1]
1786     Записывает в recursion[l][c][2] значение pole[2]
1787     Записывает в recWeights[l][c] значение w
1790     Записывает в startParam[l][c] значение startParam[l][c - 1]
1791     Записывает в endParam[l][c] значение endParam[l - 1][c - 1]
1795 Записывает в pnt[0] значение recursion[n][n][0] / recWeights[n][n]
1796 Записывает в pnt[1] значение recursion[n][n][1] / recWeights[n][n]
1797 Записывает в pnt[2] значение recursion[n][n][2] / recWeights[n][n]
1798 Записывает в weight значение recWeights[n][n]
```

<a id="sym-1274261"></a>

## UE::CADKernel::BSpline::composeNodalVector

Source/Runtime/Datasmith/CADKernel/Base/Private/Math/BSpline.cpp, строка 1801 · function

```
void UE::CADKernel::BSpline::composeNodalVector(double UMin,double UMax,int32 degre,int32 nbPoles,TArray<double> * nodalVector)
```

AST · строки 1801–1819

```
1803 Вызывает nodalVector->Empty()
1804 Вызывает nodalVector->Reserve(2 * (degre + 1) + nbPoles - degre + 1)
1806 Цикл — for (int32 k = 0; k < degre + 1; k++)
1808   Вызывает nodalVector->Add(UMin)
1811 Объявляет — int32 nbInter = nbPoles + 1 - degre;
1812 Цикл — for (int32 k = 1; k < nbInter - 1; k++)
1814   Объявляет — double val = UMin + ((double)k) / (nbInter - 1) * (UMax - UMin);
1815   Вызывает nodalVector->Add(val)
1818 Цикл — for (int32 k = 0; k < degre + 1; k++)
1818   Вызывает nodalVector->Add(UMax)
```

<a id="sym-1274262"></a>

## UE::CADKernel::BSpline::hermite

Source/Runtime/Datasmith/CADKernel/Base/Private/Math/BSpline.cpp, строка 1821 · function

```
void UE::CADKernel::BSpline::hermite(double t,double * H,double * dH,double * ddH)
```

AST · строки 1821–1843

```
1823 Записывает в H[0] значение 2.0 * t * t * t - 3.0 * t * t + 1.0
1824 Записывает в H[1] значение t * t * t - 2.0 * t * t + t
1825 Записывает в H[2] значение t * t * t - t * t
1826 Записывает в H[3] значение -2.0 * t * t * t + 3.0 * t * t
1828 Если (dH)
1830   Записывает в dH[0] значение 6. * t * t - 6. * t
1831   Записывает в dH[1] значение 3. * t * t - 4. * t + 1.
1832   Записывает в dH[2] значение 3. * t * t - 2. * t
1833   Записывает в dH[3] значение -6. * t * t + 6. * t
1836 Если (ddH)
1838   Записывает в ddH[0] значение 12. * t - 6.
1839   Записывает в ddH[1] значение 6. * t - 4.
1840   Записывает в ddH[2] значение 6. * t - 2.
1841   Записывает в ddH[3] значение -12. * t + 6.
```

<a id="sym-1274263"></a>

## UE::CADKernel::IntersectionTool::SetTolerance

Source/Runtime/Datasmith/CADKernel/Base/Private/Math/Geometry.cpp, строка 16 · function

```
void UE::CADKernel::IntersectionTool::SetTolerance(const double Tolerance)
```

Выполняет присваивание IntersectionToolTolerance из Tolerance. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 16–19

```
18 Записывает в IntersectionToolTolerance значение Tolerance
```

<a id="sym-1274264"></a>

## UE::CADKernel::IntersectionTool::FIntersectionContext::FIntersectionContext

Source/Runtime/Datasmith/CADKernel/Base/Private/Math/Geometry.cpp, строка 32 · function

```
UE::CADKernel::IntersectionTool::FIntersectionContext::FIntersectionContext(const FSegment2D & InSegmentAB,const FSegment2D & InSegmentCD)
```

AST · строки 32–39

```
33 Инициализирует — : SegmentAB(InSegmentAB) , SegmentCD(InSegmentCD) , AB(SegmentAB.GetVector()) , CD(SegmentCD.GetVector()) , CA(SegmentAB[0] - SegmentCD[0])
38 Пустое тело функции.
```

<a id="sym-1274265"></a>

## UE::CADKernel::IntersectionTool::DoCoincidentSegmentsIntersectInside

Source/Runtime/Datasmith/CADKernel/Base/Private/Math/Geometry.cpp, строка 42 · function

```
bool UE::CADKernel::IntersectionTool::DoCoincidentSegmentsIntersectInside(double A,double B,double C,double D)
```

AST · строки 42–45

```
44 Возвращает !((D < A + DOUBLE_KINDA_SMALL_NUMBER) || (B < C + DOUBLE_KINDA_SMALL_NUMBER))
```

<a id="sym-1274266"></a>

## UE::CADKernel::IntersectionTool::DoCoincidentSegmentsIntersect

Source/Runtime/Datasmith/CADKernel/Base/Private/Math/Geometry.cpp, строка 47 · function

```
bool UE::CADKernel::IntersectionTool::DoCoincidentSegmentsIntersect(double A,double B,double C,double D)
```

AST · строки 47–50

```
49 Возвращает !((D < A) || (B < C))
```

<a id="sym-1274267"></a>

## UE::CADKernel::IntersectionTool::MinValue

Source/Runtime/Datasmith/CADKernel/Base/Private/Math/Geometry.cpp, строка 52 · function

```
double UE::CADKernel::IntersectionTool::MinValue(bool OnlyInside)
```

AST · строки 52–55

```
54 Возвращает OnlyInside ? DOUBLE_KINDA_SMALL_NUMBER : -DOUBLE_KINDA_SMALL_NUMBER
```

<a id="sym-1274268"></a>

## UE::CADKernel::IntersectionTool::MaxValue

Source/Runtime/Datasmith/CADKernel/Base/Private/Math/Geometry.cpp, строка 57 · function

```
double UE::CADKernel::IntersectionTool::MaxValue(bool OnlyInside)
```

AST · строки 57–60

```
59 Возвращает OnlyInside ? 1. - DOUBLE_KINDA_SMALL_NUMBER : 1. + DOUBLE_KINDA_SMALL_NUMBER
```

<a id="sym-1274269"></a>

## UE::CADKernel::IntersectionTool::ConfirmIntersectionWhenNearlyCoincident

Source/Runtime/Datasmith/CADKernel/Base/Private/Math/Geometry.cpp, строка 62 · function

```
bool UE::CADKernel::IntersectionTool::ConfirmIntersectionWhenNearlyCoincident(const FVector2d & AB,const FVector2d & AC,const FVector2d & AD,const double NormAB)
```

AST · строки 62–72

```
64 Объявляет — double HeightC = (AB ^ AC) / NormAB;
65 Объявляет — double HeightD = (AB ^ AD) / NormAB;
67 Если (fabs(HeightC) < IntersectionToolTolerance || fabs(HeightD) < IntersectionToolTolerance)
69   Возвращает true
71 Возвращает HeightC * HeightD < 0
```

<a id="sym-1274270"></a>

## UE::CADKernel::IntersectionTool::ConfirmIntersectionWhenNearlyCoincident

Source/Runtime/Datasmith/CADKernel/Base/Private/Math/Geometry.cpp, строка 74 · function

```
bool UE::CADKernel::IntersectionTool::ConfirmIntersectionWhenNearlyCoincident(const FIntersectionContext & Context)
```

AST · строки 74–86

```
76 Если (Context.NormAB > Context.NormCD)
78   Объявляет — const FVector2d DA = Context.SegmentAB[0] - Context.SegmentCD[1];
79   Возвращает ConfirmIntersectionWhenNearlyCoincident(Context.AB, Context.CA, DA, Context.NormAB)
81 Иначе
83   Объявляет — const FVector2d CB = Context.SegmentAB[1] - Context.SegmentCD[0];
84   Возвращает ConfirmIntersectionWhenNearlyCoincident(Context.CD, Context.CA, CB, Context.NormCD)
```

<a id="sym-1274271"></a>

## UE::CADKernel::ComputeCurvature

Source/Runtime/Datasmith/CADKernel/Base/Private/Math/Geometry.cpp, строка 91 · function

```
double UE::CADKernel::ComputeCurvature(const FVector & Gradient,const FVector & Laplacian)
```

AST · строки 91–97

```
93 Объявляет — const FVector GradientCopy = Gradient.GetSafeNormal();
94 Объявляет — const FVector LaplacianCopy = Laplacian.GetSafeNormal();
95 Объявляет — const FVector Normal = GradientCopy ^ LaplacianCopy;
96 Возвращает (Normal.Length() * Laplacian.Length()) / (Gradient.Length() * Gradient.Length())
```

<a id="sym-1274272"></a>

## UE::CADKernel::ComputeCurvature

Source/Runtime/Datasmith/CADKernel/Base/Private/Math/Geometry.cpp, строка 99 · function

```
double UE::CADKernel::ComputeCurvature(const FVector & Normal,const FVector & Gradient,const FVector & Laplacian)
```

AST · строки 99–106

```
101 Объявляет — const FVector GradientCopy = Gradient.GetSafeNormal();
102 Объявляет — const FVector LaplacianCopy = Laplacian.GetSafeNormal();
103 Объявляет — const FVector NormalCopy = Normal.GetSafeNormal();
104 Объявляет — const FVector Coef = (LaplacianCopy ^ GradientCopy) ^ NormalCopy;
105 Возвращает (Coef.Length() * Laplacian.Length()) / Gradient.SquaredLength()
```

<a id="sym-1274273"></a>

## UE::CADKernel::FindLoopIntersectionsWithIso

Source/Runtime/Datasmith/CADKernel/Base/Private/Math/Geometry.cpp, строка 108 · function

```
void UE::CADKernel::FindLoopIntersectionsWithIso(const EIso Iso,const double IsoParameter,const TArray<TArray<FVector2d>> & Loops,TArray<double> & OutIntersections)
```

AST · строки 108–164

```
110 Объявляет — TArray<double> LocalIntersections;
111 Вызывает LocalIntersections.Reserve(8)
113 Объявляет — const int32 UIndex = Iso == EIso::IsoU ? 0 : 1;
114 Объявляет — const int32 VIndex = Iso == EIso::IsoU ? 1 : 0;
116 Объявляет — TFunction<void(const FVector2d&, const FVector2d&)> ComputeIntersection = [&](const FVector2d& Point1, const FVector2d& Point2) { if (IsoParameter > Point1[UIndex] && IsoParameter <= Point2[UIndex]) { const double Intersection = (IsoParameter - Point1[UIndex]) / (Point2[UIndex] - Point1[UIndex]) * (Point2[VIndex] - Point1[VIndex]) + Point1[VIndex]; LocalIntersections.Add(Intersection); } };
125 Перебор — for (const TArray<FVector2d>& Loop : Loops)
127   Объявляет — const FVector2d* Point1 = &Loop.Last();
128   Перебор — for (const FVector2d& Point2 : Loop)
130     Если (!FMath::IsNearlyEqual((*Point1)[UIndex], Point2[UIndex]))
132       Если ((*Point1)[UIndex] < Point2[UIndex])
134         Вызывает ComputeIntersection(*Point1, Point2)
136       Иначе
138         Вызывает ComputeIntersection(Point2, *Point1)
141     Записывает в Point1 значение &Point2
145 Если (LocalIntersections.Num() == 0)
147   Вызывает OutIntersections.Empty()
148   Завершает вызов без значения
151 Вызывает Algo::Sort(LocalIntersections)
154 Вызывает OutIntersections.Empty(LocalIntersections.Num())
155 Вызывает OutIntersections.Add(LocalIntersections[0])
156 Цикл — for (int32 Index = 1; Index < LocalIntersections.Num(); ++Index)
158   Если (FMath::IsNearlyEqual(LocalIntersections[Index], OutIntersections.Last(), UE_DOUBLE_SMALL_NUMBER))
160     Переходит к следующей итерации — continue;
162   Вызывает OutIntersections.Add(LocalIntersections[Index])
```

<a id="sym-1274274"></a>

## UE::CADKernel::FindLoopIntersectionsWithIso::__anone1a75c880102

Source/Runtime/Datasmith/CADKernel/Base/Private/Math/Geometry.cpp, строка 117 · function

```
UE::CADKernel::FindLoopIntersectionsWithIso::__anone1a75c880102(const FVector2d& Point1, const FVector2d& Point2)
```

Лямбда AST · строки 117–123

```
116 Захват лямбды — [&]
118 Если (IsoParameter > Point1[UIndex] && IsoParameter <= Point2[UIndex])
120   Объявляет — const double Intersection = (IsoParameter - Point1[UIndex]) / (Point2[UIndex] - Point1[UIndex]) * (Point2[VIndex] - Point1[VIndex]) + Point1[VIndex];
121   Вызывает LocalIntersections.Add(Intersection)
```

<a id="sym-1274275"></a>

## UE::CADKernel::DoIntersect

Source/Runtime/Datasmith/CADKernel/Base/Private/Math/Geometry.cpp, строка 166 · function

```
bool UE::CADKernel::DoIntersect(const FSegment2D & SegmentAB,const FSegment2D & SegmentCD,TFunction<bool (double,double,double,double)> DoCoincidentSegmentsIntersect,const double Min,const double Max)
```

AST · строки 166–249

```
168 Объявляет — using namespace IntersectionTool;
170 Объявляет — TFunction<bool(double, double, double, double)> FastIntersectionTestWhenCoincident = [&DoCoincidentSegmentsIntersect](double A, double B, double C, double D) -> bool { if (A < B) { if (C < D) { return DoCoincidentSegmentsIntersect(A, B, C, D); } else { return DoCoincidentSegmentsIntersect(A, B, D, C); } } else { if (C < D) { return DoCoincidentSegmentsIntersect(B, A, C, D); } else { return DoCoincidentSegmentsIntersect(B, A, D, C); } } };
196 Объявляет — FIntersectionContext Context(SegmentAB, SegmentCD);
198 Объявляет — const double ParallelCoef = Context.CD ^ Context.AB;
199 Если (FMath::IsNearlyZero(ParallelCoef, DOUBLE_KINDA_SMALL_NUMBER))
203   Объявляет — FVector2d NormalizedAB = Context.AB;
204   Объявляет — FVector2d NormalizedCD = Context.CD;
205   Объявляет — FVector2d NormalizedCA = Context.CA;
207   Вызывает NormalizedAB.Normalize(Context.NormAB)
208   Вызывает NormalizedCD.Normalize(Context.NormCD)
209   Вызывает NormalizedCA.Normalize()
211   Объявляет — const double NormalizedParallelCoef = NormalizedCD ^ NormalizedAB;
212   Если (FMath::IsNearlyZero(NormalizedParallelCoef, DOUBLE_KINDA_SMALL_NUMBER))
214     Объявляет — const double NormalizedParallelCoef2 = NormalizedCA ^ NormalizedAB;
215     Если (!FMath::IsNearlyZero(NormalizedParallelCoef2, DOUBLE_KINDA_SMALL_NUMBER))
217       Возвращает false
220     Если (fabs(Context.AB.X) > fabs(Context.AB.Y))
222       Если (FastIntersectionTestWhenCoincident(SegmentAB[0].X, SegmentAB[1].X, SegmentCD[0].X, SegmentCD[1].X))
224         Возвращает ConfirmIntersectionWhenNearlyCoincident(Context)
226       Иначе
228         Возвращает false
231     Иначе
233       Если (FastIntersectionTestWhenCoincident(SegmentAB[0].Y, SegmentAB[1].Y, SegmentCD[0].Y, SegmentCD[1].Y))
235         Возвращает ConfirmIntersectionWhenNearlyCoincident(Context)
237       Иначе
239         Возвращает false
246 Объявляет — const double ABIntersectionCoordinate = (Context.CA ^ Context.CD) / ParallelCoef;
247 Объявляет — const double CDIntersectionCoordinate = (Context.CA ^ Context.AB) / ParallelCoef;
248 Возвращает (ABIntersectionCoordinate <= Max && ABIntersectionCoordinate >= Min && CDIntersectionCoordinate <= Max && CDIntersectionCoordinate >= Min)
```

<a id="sym-1274276"></a>

## UE::CADKernel::DoIntersect::__anone1a75c880202

Source/Runtime/Datasmith/CADKernel/Base/Private/Math/Geometry.cpp, строка 171 · function

```
bool UE::CADKernel::DoIntersect::__anone1a75c880202(double A, double B, double C, double D)
```

Лямбда AST · строки 171–194

```
170 Захват лямбды — [&DoCoincidentSegmentsIntersect]
172 Если (A < B)
174   Если (C < D)
176     Возвращает DoCoincidentSegmentsIntersect(A, B, C, D)
178   Иначе
180     Возвращает DoCoincidentSegmentsIntersect(A, B, D, C)
183 Иначе
185   Если (C < D)
187     Возвращает DoCoincidentSegmentsIntersect(B, A, C, D)
189   Иначе
191     Возвращает DoCoincidentSegmentsIntersect(B, A, D, C)
```

<a id="sym-1274277"></a>

## UE::CADKernel::DoIntersectInside

Source/Runtime/Datasmith/CADKernel/Base/Private/Math/Geometry.cpp, строка 251 · function

```
bool UE::CADKernel::DoIntersectInside(const FSegment2D & SegmentAB,const FSegment2D & SegmentCD)
```

AST · строки 251–254

```
253 Возвращает DoIntersect(SegmentAB, SegmentCD, IntersectionTool::DoCoincidentSegmentsIntersectInside, IntersectionTool::MinValue(true), IntersectionTool::MaxValue(true))
```

<a id="sym-1274278"></a>

## UE::CADKernel::DoIntersect

Source/Runtime/Datasmith/CADKernel/Base/Private/Math/Geometry.cpp, строка 256 · function

```
bool UE::CADKernel::DoIntersect(const FSegment2D & SegmentAB,const FSegment2D & SegmentCD)
```

AST · строки 256–259

```
258 Возвращает DoIntersect(SegmentAB, SegmentCD, IntersectionTool::DoCoincidentSegmentsIntersect, IntersectionTool::MinValue(false), IntersectionTool::MaxValue(false))
```

<a id="sym-1274279"></a>

## UE::CADKernel::FMatrixH::BuildChangeOfCoordinateSystemMatrix

Source/Runtime/Datasmith/CADKernel/Base/Private/Math/MatrixH.cpp, строка 13 · function

```
void UE::CADKernel::FMatrixH::BuildChangeOfCoordinateSystemMatrix(const FVector & Xaxis,const FVector & Yaxis,const FVector & Zaxis,const FVector & Origin)
```

AST · строки 13–34

```
15 Записывает в Get(0, 0) значение Xaxis[0]
16 Записывает в Get(1, 0) значение Xaxis[1]
17 Записывает в Get(2, 0) значение Xaxis[2]
18 Записывает в Get(3, 0) значение 0.0
20 Записывает в Get(0, 1) значение Yaxis[0]
21 Записывает в Get(1, 1) значение Yaxis[1]
22 Записывает в Get(2, 1) значение Yaxis[2]
23 Записывает в Get(3, 1) значение 0.0
25 Записывает в Get(0, 2) значение Zaxis[0]
26 Записывает в Get(1, 2) значение Zaxis[1]
27 Записывает в Get(2, 2) значение Zaxis[2]
28 Записывает в Get(3, 2) значение 0.0
30 Записывает в Get(0, 3) значение Origin[0]
31 Записывает в Get(1, 3) значение Origin[1]
32 Записывает в Get(2, 3) значение Origin[2]
33 Записывает в Get(3, 3) значение 1.0
```

<a id="sym-1274280"></a>

## UE::CADKernel::FMatrixH::FromAxisOrigin

Source/Runtime/Datasmith/CADKernel/Base/Private/Math/MatrixH.cpp, строка 36 · function

```
void UE::CADKernel::FMatrixH::FromAxisOrigin(const FVector & Axis,const FVector & Origin)
```

AST · строки 36–65

```
38 Объявляет — FVector Zaxis = FVector(0, 1, 0);
39 Объявляет — FVector Xaxis = Zaxis ^ Axis;
42 Вызывает Xaxis.Normalize()
43 Если (FMath::Abs(Xaxis.Length()) < DOUBLE_SMALL_NUMBER)
45   Записывает в Zaxis значение FVector(1, 0, 0)
46   Записывает в Xaxis значение Axis ^ Zaxis
47   Вызывает Xaxis.Normalize()
48   Если (FMath::Abs(Xaxis.Length()) < DOUBLE_SMALL_NUMBER)
50     Записывает в Zaxis значение FVector(0, 0, 1)
51     Записывает в Xaxis значение Axis ^ Zaxis
53     Вызывает Xaxis.Normalize()
54     Вызывает ensureCADKernel(FMath::Abs(Xaxis.Length()) > DOUBLE_SMALL_NUMBER)
58 Объявляет — FVector YAxis = Axis ^ Xaxis;
59 Записывает в Zaxis значение Axis
61 Вызывает YAxis.Normalize()
62 Вызывает Zaxis.Normalize()
64 Вызывает BuildChangeOfCoordinateSystemMatrix(Xaxis, YAxis, Zaxis, Origin)
```

<a id="sym-1274281"></a>

## UE::CADKernel::FMatrixH::MakeRotationMatrix

Source/Runtime/Datasmith/CADKernel/Base/Private/Math/MatrixH.cpp, строка 67 · function

```
FMatrixH UE::CADKernel::FMatrixH::MakeRotationMatrix(double Angle,FVector Axe)
```

AST · строки 67–87

```
69 Объявляет — FMatrixH Matrix;
70 Вызывает Matrix.SetIdentity()
72 Вызывает ensureCADKernel(Axe.Length() > DOUBLE_SMALL_NUMBER)
73 Вызывает Axe.Normalize()
75 Записывает в Matrix.Get(0, 0) значение Axe[0] * Axe[0] + (double)cos(Angle) * ((double)1.0 - Axe[0] * Axe[0])
76 Записывает в Matrix.Get(0, 1) значение (double)(1.0 - cos(Angle)) * Axe[0] * Axe[1] - (double)sin(Angle) * Axe[2]
77 Записывает в Matrix.Get(0, 2) значение (double)(1.0 - cos(Angle)) * Axe[0] * Axe[2] + (double)sin(Angle) * Axe[1]
79 Записывает в Matrix.Get(1, 0) значение (double)(1.0 - cos(Angle)) * Axe[1] * Axe[0] + (double)sin(Angle) * Axe[2]
80 Записывает в Matrix.Get(1, 1) значение Axe[1] * Axe[1] + (double)cos(Angle) * ((double)1.0 - Axe[1] * Axe[1])
81 Записывает в Matrix.Get(1, 2) значение (double)(1.0 - cos(Angle)) * Axe[1] * Axe[2] - (double)sin(Angle) * Axe[0]
83 Записывает в Matrix.Get(2, 0) значение (double)(1.0 - cos(Angle)) * Axe[2] * Axe[0] - (double)sin(Angle) * Axe[1]
84 Записывает в Matrix.Get(2, 1) значение (double)(1.0 - cos(Angle)) * Axe[2] * Axe[1] + (double)sin(Angle) * Axe[0]
85 Записывает в Matrix.Get(2, 2) значение Axe[2] * Axe[2] + (double)cos(Angle) * ((double)1.0 - Axe[2] * Axe[2])
86 Возвращает Matrix
```

<a id="sym-1274282"></a>

## UE::CADKernel::FMatrixH::MakeTranslationMatrix

Source/Runtime/Datasmith/CADKernel/Base/Private/Math/MatrixH.cpp, строка 89 · function

```
FMatrixH UE::CADKernel::FMatrixH::MakeTranslationMatrix(const FVector & Point)
```

AST · строки 89–97

```
91 Объявляет — FMatrixH Matrix;
92 Вызывает Matrix.SetIdentity()
93 Записывает в Matrix.Get(0, 3) значение Point.X
94 Записывает в Matrix.Get(1, 3) значение Point.Y
95 Записывает в Matrix.Get(2, 3) значение Point.Z
96 Возвращает Matrix
```

<a id="sym-1274283"></a>

## UE::CADKernel::FMatrixH::MakeScaleMatrix

Source/Runtime/Datasmith/CADKernel/Base/Private/Math/MatrixH.cpp, строка 99 · function

```
FMatrixH UE::CADKernel::FMatrixH::MakeScaleMatrix(double XScale,double YScale,double ZScale)
```

AST · строки 99–107

```
101 Объявляет — FMatrixH Matrix;
102 Вызывает Matrix.SetIdentity()
103 Записывает в Matrix.Get(0, 0) значение XScale
104 Записывает в Matrix.Get(1, 1) значение YScale
105 Записывает в Matrix.Get(2, 2) значение ZScale
106 Возвращает Matrix
```

<a id="sym-1274284"></a>

## UE::CADKernel::FMatrixH::MakeScaleMatrix

Source/Runtime/Datasmith/CADKernel/Base/Private/Math/MatrixH.cpp, строка 109 · function

```
FMatrixH UE::CADKernel::FMatrixH::MakeScaleMatrix(FVector & Scale)
```

Возвращает результат MakeScaleMatrix с аргументами Scale.X, Scale.Y, Scale.Z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–112

```
111 Возвращает MakeScaleMatrix(Scale.X, Scale.Y, Scale.Z)
```

<a id="sym-1274285"></a>

## UE::CADKernel::FMatrixH::Inverse

Source/Runtime/Datasmith/CADKernel/Base/Private/Math/MatrixH.cpp, строка 114 · function

```
void UE::CADKernel::FMatrixH::Inverse()
```

Передаёт управление InverseMatrixN с аргументами Matrix, 4. Сам вызов записан как отдельная инструкция.

AST · строки 114–117

```
116 Вызывает InverseMatrixN(Matrix, 4)
```

<a id="sym-1274286"></a>

## UE::CADKernel::InverseMatrixN

Source/Runtime/Datasmith/CADKernel/Base/Private/Math/MatrixH.cpp, строка 119 · function

```
void UE::CADKernel::InverseMatrixN(double * Matrice,int32 Rank)
```

AST · строки 119–212

```
121 Объявляет — const double One = 1.0;
122 Объявляет — const double Zero = 0.0;
124 Объявляет — TArray<double> TempMatrix;
125 Вызывает TempMatrix.Append(Matrice, Rank * Rank)
127 Объявляет — double Determinant = One;
129 Объявляет — TArray<int32> ColumnToRow;
130 Вызывает ColumnToRow.SetNum(Rank)
131 Цикл — for (int32 Index = 0; Index < Rank; Index++)
133   Записывает в ColumnToRow[Index] значение Index
136 Цикл — for (int32 Column = 0; Column < Rank; ++Column)
138   Объявляет — double Pivot = 0;
140   Объявляет — int32 Row = Column;
141   Цикл с условием — while (Row < Rank)
143     Записывает в Pivot значение TempMatrix[Rank * Row + Column]
144     Если (!FMath::IsNearlyZero(Pivot))
146       Выходит из ближайшего цикла или switch — break;
148     Операция — Row++
151   Записывает в Determinant значение Determinant * Pivot
152   Если (Row != Column)
154     Вызывает Swap(ColumnToRow[Column], ColumnToRow[Row])
155     Цикл — for (int32 Index = 0; Index < Rank; Index++)
157       Вызывает Swap(TempMatrix[Row * Rank + Index], TempMatrix[Column * Rank + Index])
159     Записывает в Determinant значение -Determinant
162   Объявляет — double InvPivot = One / Pivot;
163   Записывает в TempMatrix[Column * Rank + Column] значение One
165   Цикл — for (int32 Index = 0; Index < Rank; Index++)
167     Записывает в TempMatrix[Column * Rank + Index] значение TempMatrix[Column * Rank + Index] * InvPivot
170   Цикл — for (Row = 0; Row < Rank; Row++)
172     Если (Row == Column)
174       Переходит к следующей итерации — continue;
177     Объявляет — double ValueRC = TempMatrix[Row * Rank + Column];
179     Записывает в TempMatrix[Row * Rank + Column] значение Zero
180     Цикл — for (int32 Index = 0; Index < Rank; Index++)
182       Записывает в TempMatrix[Row * Rank + Index] значение TempMatrix[Row * Rank + Index] - ValueRC * TempMatrix[Column * Rank + Index]
187 Цикл — for (int32 Column = 0; Column < Rank; Column++)
189   Объявляет — int32 Row = Column;
190   Цикл с условием — while (Row < Rank)
192     Если (ColumnToRow[Row] == Column)
194       Выходит из ближайшего цикла или switch — break;
196     Операция — Row++
199   Если (Column == Row)
201     Переходит к следующей итерации — continue;
204   Записывает в ColumnToRow[Row] значение ColumnToRow[Column]
205   Цикл — for (int32 Index = 0; Index < Rank; Index++)
207     Вызывает Swap(TempMatrix[Index * Rank + Column], TempMatrix[Index * Rank + Row])
211 Вызывает memcpy(Matrice, TempMatrix.GetData(), Rank * Rank * sizeof(double))
```

<a id="sym-1274287"></a>

## UE::CADKernel::MatrixProduct

Source/Runtime/Datasmith/CADKernel/Base/Private/Math/MatrixH.cpp, строка 214 · function

```
void UE::CADKernel::MatrixProduct(int32 ARowNum,int32 AColumnNum,int32 ResultRank,const double * MatrixA,const double * MatrixB,double * MatrixResult)
```

AST · строки 214–229

```
216 Цикл — for (int32 RowA = 0; RowA < ARowNum; RowA++)
218   Цикл — for (int32 ColumnB = 0; ColumnB < ResultRank; ColumnB++)
220     Объявляет — int32 ResultIndex = RowA * ResultRank + ColumnB;
222     Записывает в MatrixResult[ResultIndex] значение 0.0
223     Цикл — for (int32 k = 0; k < AColumnNum; k++)
225       Записывает в MatrixResult[ResultIndex] значение MatrixResult[ResultIndex] + MatrixA[RowA * AColumnNum + k] * MatrixB[k * ResultRank + ColumnB]
```

<a id="sym-1274288"></a>

## UE::CADKernel::TransposeMatrix

Source/Runtime/Datasmith/CADKernel/Base/Private/Math/MatrixH.cpp, строка 231 · function

```
void UE::CADKernel::TransposeMatrix(int32 RowNum,int32 ColumnNum,const double * InMatrix,double * OutMatrix)
```

AST · строки 231–240

```
233 Цикл — for (int32 Row = 0; Row < RowNum; ++Row)
235   Цикл — for (int32 Column = 0; Column < ColumnNum; ++Column)
237     Записывает в OutMatrix[RowNum * Column + Row] значение InMatrix[ColumnNum * Row + Column]
```

<a id="sym-1274289"></a>

## UE::CADKernel::FVectorUtil::FarawayPoint3D

Source/Runtime/Datasmith/CADKernel/Base/Private/Math/Point.cpp, строка 10 · prototype

```
const FVector UE::CADKernel::FVectorUtil::FarawayPoint3D(HUGE_VALUE,HUGE_VALUE,HUGE_VALUE)
```

Реализация для этой записи пока не установлена.

<a id="sym-1274290"></a>

## UE::CADKernel::FVectorUtil::FarawayPoint2D

Source/Runtime/Datasmith/CADKernel/Base/Private/Math/Point.cpp, строка 11 · prototype

```
const FVector2d UE::CADKernel::FVectorUtil::FarawayPoint2D(HUGE_VALUE,HUGE_VALUE)
```

Реализация для этой записи пока не установлена.

<a id="sym-1274291"></a>

## UE::CADKernel::FAngleCriterion::FAngleCriterion

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Criteria/AngleCriterion.h, строка 25 · function

```
UE::CADKernel::FAngleCriterion::FAngleCriterion(double DegreeAngle)
```

AST · строки 25–29

```
27 Записывает в AngleCriterionValue значение FMath::DegreesToRadians(DegreeAngle)
28 Записывает в SinMaxAngle значение sin(AngleCriterionValue * 0.5)
```

<a id="sym-1274292"></a>

## UE::CADKernel::FAngleCriterion::FAngleCriterion

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Criteria/AngleCriterion.h, строка 31 · prototype

```
UE::CADKernel::FAngleCriterion::FAngleCriterion()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1274293"></a>

## UE::CADKernel::FAngleCriterion::Serialize

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Criteria/AngleCriterion.h, строка 35 · function

```
void UE::CADKernel::FAngleCriterion::Serialize(FCADKernelArchive & Ar)
```

AST · строки 35–40

```
37 Вызывает FCriterion::Serialize(Ar)
38 Операция — Ar << AngleCriterionValue
39 Операция — Ar << SinMaxAngle
```

<a id="sym-1274294"></a>

## UE::CADKernel::FAngleCriterion::Value

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Criteria/AngleCriterion.h, строка 42 · function

```
double UE::CADKernel::FAngleCriterion::Value() const
```

AST · строки 42–45

```
44 Возвращает AngleCriterionValue
```

<a id="sym-1274295"></a>

## UE::CADKernel::FAngleCriterion::DefaultValue

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Criteria/AngleCriterion.h, строка 47 · function

```
double UE::CADKernel::FAngleCriterion::DefaultValue()
```

Возвращает результат FMath::DegreesToRadians с аргументами 15.0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает FMath::DegreesToRadians(15.0)
```

<a id="sym-1274296"></a>

## UE::CADKernel::FAngleCriterion::IsAppliedBetweenBreaks

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Criteria/AngleCriterion.h, строка 52 · function

```
bool UE::CADKernel::FAngleCriterion::IsAppliedBetweenBreaks() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 52–55

```
54 Возвращает true
```

<a id="sym-1274297"></a>

## UE::CADKernel::FAngleCriterion::GetCriterionType

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Criteria/AngleCriterion.h, строка 57 · function

```
ECriterion UE::CADKernel::FAngleCriterion::GetCriterionType() const
```

AST · строки 57–60

```
59 Возвращает ECriterion::Angle
```

<a id="sym-1274298"></a>

## UE::CADKernel::FAngleCriterion::ComputeDeltaU

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Criteria/AngleCriterion.h, строка 69 · function

```
double UE::CADKernel::FAngleCriterion::ComputeDeltaU(double ChordLength,double DeltaU,double Sag) const
```

AST · строки 69–72

```
71 Возвращает 0.25 * SinMaxAngle * ChordLength * DeltaU / Sag
```

<a id="sym-1274299"></a>

## UE::CADKernel::FCriteriaGrid::Init

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Criteria/CriteriaGrid.cpp, строка 11 · function

```
void UE::CADKernel::FCriteriaGrid::Init()
```

AST · строки 11–34

```
13 Объявляет — TFunction<void(EIso)> ComputeMiddlePointsCoordinates = [&](EIso Iso) { const TArray<double>& Tab = Face.GetCrossingPointCoordinates(Iso); TArray<double>& Tab2 = CoordinateGrid[Iso]; CuttingCount[Iso] = Tab.Num() * 2 - 1; ensureCADKernel(CuttingCount[Iso]); Tab2.SetNum(CuttingCount[Iso]); Tab2[0] = Tab[0]; for (int32 Index = 1; Index < Tab.Num(); Index++) { Tab2[2 * Index - 1] = (Tab[Index - 1] + Tab[Index]) / 2.0; Tab2[2 * Index] = Tab[Index]; } };
30 Вызывает ComputeMiddlePointsCoordinates(EIso::IsoU)
31 Вызывает ComputeMiddlePointsCoordinates(EIso::IsoV)
33 Вызывает EvaluatePointGrid(CoordinateGrid, false)
```

<a id="sym-1274300"></a>

## UE::CADKernel::FCriteriaGrid::Init::__anon9234f41a0102

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Criteria/CriteriaGrid.cpp, строка 14 · function

```
UE::CADKernel::FCriteriaGrid::Init::__anon9234f41a0102(EIso Iso)
```

Лямбда AST · строки 14–28

```
13 Захват лямбды — [&]
15 Объявляет — const TArray<double>& Tab = Face.GetCrossingPointCoordinates(Iso);
16 Объявляет — TArray<double>& Tab2 = CoordinateGrid[Iso];
18 Записывает в CuttingCount[Iso] значение Tab.Num() * 2 - 1
19 Вызывает ensureCADKernel(CuttingCount[Iso])
20 Вызывает Tab2.SetNum(CuttingCount[Iso])
22 Записывает в Tab2[0] значение Tab[0]
23 Цикл — for (int32 Index = 1; Index < Tab.Num(); Index++)
25   Записывает в Tab2[2 * Index - 1] значение (Tab[Index - 1] + Tab[Index]) / 2.0
26   Записывает в Tab2[2 * Index] значение Tab[Index]
```

<a id="sym-1274301"></a>

## UE::CADKernel::FCriteriaGrid::FCriteriaGrid

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Criteria/CriteriaGrid.cpp, строка 36 · function

```
UE::CADKernel::FCriteriaGrid::FCriteriaGrid(FTopologicalFace & InFace)
```

AST · строки 36–46

```
37 Инициализирует — : FGridBase(InFace) , CoordinateGrid(InFace.GetCrossingPointCoordinates())
40 Вызывает Init()
41 Вызывает FaceMinMax.Init()
43 Ветка препроцессора — #ifdef DISPLAY_CRITERIA_GRID
44   Вызывает Display()
```

<a id="sym-1274302"></a>

## UE::CADKernel::FCriteriaGrid::ComputeFaceMinMaxThicknessAlongIso

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Criteria/CriteriaGrid.cpp, строка 48 · function

```
void UE::CADKernel::FCriteriaGrid::ComputeFaceMinMaxThicknessAlongIso()
```

AST · строки 48–106

```
50 Операция — using FGetPointFunc = TFunction<const FVector& (int32, int32)>;
52 Объявляет — TFunction<void(EIso, FGetPointFunc, FGetPointFunc, int32, int32)> ComputeFaceThicknessAlong = [this](EIso Iso, FGetPointFunc GetPointAlong, FGetPointFunc GetIntermediatePointAlong, int32 IsoUCount, int32 IsoVCount) { for (int32 VIndex = 0; VIndex < IsoVCount; ++VIndex) { const FVector& StartPoint = GetPointAlong(0, VIndex); const FVector* PreviousPoint = &GetIntermediatePointAlong(0, VIndex); double Length = FVector::Distance(StartPoint, *PreviousPoint); for (int32 UIndex = 1; UIndex < IsoUCount - 1; ++UIndex) { const FVector& Point = GetPointAlong(UIndex, VIndex); PreviousPoint = &GetIntermediatePointAlong(UIndex, VIndex); Length += FVector::Distance(Point, *PreviousPoint); } const FVector& LastPoint = GetPointAlong(IsoUCount - 1, VIndex); Length += FVector::Distance(LastPoint, *PreviousPoint); this->FaceMinMax[Iso].ExtendTo(Length); } };
74 Объявляет — FGetPointFunc GetPointAlongU = [this](int32 UIndex, int32 VIndex) -> const FVector& { return GetPoint(UIndex, VIndex); };
79 Объявляет — FGetPointFunc GetPointAlongV = [this](int32 VIndex, int32 UIndex) -> const FVector& { return GetPoint(UIndex, VIndex); };
84 Объявляет — FGetPointFunc GetIntermediatePointAlongU = [this](int32 UIndex, int32 VIndex) -> const FVector& { return GetIntermediateU(UIndex, VIndex); };
89 Объявляет — FGetPointFunc GetIntermediatePointAlongV = [this](int32 VIndex, int32 UIndex) -> const FVector& { return GetIntermediateV(UIndex, VIndex); };
94 Объявляет — TFunction<int32(EIso)> GetCoordinateCount = [&](EIso Iso) -> int32 { return Face.GetCrossingPointCoordinates().IsoCount(Iso); };
99 Объявляет — const int32 IsoUCount = GetCoordinateCount(EIso::IsoU);
100 Объявляет — const int32 IsoVCount = GetCoordinateCount(EIso::IsoV);
102 Вызывает ComputeFaceThicknessAlong(EIso::IsoU, GetPointAlongU, GetIntermediatePointAlongU, IsoUCount, IsoVCount)
103 Вызывает ComputeFaceThicknessAlong(EIso::IsoV, GetPointAlongV, GetIntermediatePointAlongV, IsoVCount, IsoUCount)
105 Вызывает Face.SetEstimatedMinimalElementLength(FMath::Min(FaceMinMax[EIso::IsoU].GetMax(), FaceMinMax[EIso::IsoV].GetMax()))
```

<a id="sym-1274303"></a>

## UE::CADKernel::FCriteriaGrid::ComputeFaceMinMaxThicknessAlongIso::__anon9234f41a0202

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Criteria/CriteriaGrid.cpp, строка 53 · function

```
UE::CADKernel::FCriteriaGrid::ComputeFaceMinMaxThicknessAlongIso::__anon9234f41a0202(EIso Iso, FGetPointFunc GetPointAlong, FGetPointFunc GetIntermediatePointAlong, int32 IsoUCount, int32 IsoVCount)
```

Лямбда AST · строки 53–72

```
52 Захват лямбды — [this]
54 Цикл — for (int32 VIndex = 0; VIndex < IsoVCount; ++VIndex)
56   Объявляет — const FVector& StartPoint = GetPointAlong(0, VIndex);
57   Объявляет — const FVector* PreviousPoint = &GetIntermediatePointAlong(0, VIndex);
58   Объявляет — double Length = FVector::Distance(StartPoint, *PreviousPoint);
60   Цикл — for (int32 UIndex = 1; UIndex < IsoUCount - 1; ++UIndex)
62     Объявляет — const FVector& Point = GetPointAlong(UIndex, VIndex);
64     Записывает в PreviousPoint значение &GetIntermediatePointAlong(UIndex, VIndex)
65     Обновляет Length операцией += с FVector::Distance(Point, *PreviousPoint)
67   Объявляет — const FVector& LastPoint = GetPointAlong(IsoUCount - 1, VIndex);
68   Обновляет Length операцией += с FVector::Distance(LastPoint, *PreviousPoint)
70   Вызывает this->FaceMinMax[Iso].ExtendTo(Length)
```

<a id="sym-1274304"></a>

## UE::CADKernel::FCriteriaGrid::ComputeFaceMinMaxThicknessAlongIso::__anon9234f41a0302

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Criteria/CriteriaGrid.cpp, строка 75 · function

```
const FVector & UE::CADKernel::FCriteriaGrid::ComputeFaceMinMaxThicknessAlongIso::__anon9234f41a0302(int32 UIndex, int32 VIndex)
```

Лямбда AST · строки 75–77

```
74 Захват лямбды — [this]
76 Возвращает GetPoint(UIndex, VIndex)
```

<a id="sym-1274305"></a>

## UE::CADKernel::FCriteriaGrid::ComputeFaceMinMaxThicknessAlongIso::__anon9234f41a0402

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Criteria/CriteriaGrid.cpp, строка 80 · function

```
const FVector & UE::CADKernel::FCriteriaGrid::ComputeFaceMinMaxThicknessAlongIso::__anon9234f41a0402(int32 VIndex, int32 UIndex)
```

Лямбда AST · строки 80–82

```
79 Захват лямбды — [this]
81 Возвращает GetPoint(UIndex, VIndex)
```

<a id="sym-1274306"></a>

## UE::CADKernel::FCriteriaGrid::ComputeFaceMinMaxThicknessAlongIso::__anon9234f41a0502

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Criteria/CriteriaGrid.cpp, строка 85 · function

```
const FVector & UE::CADKernel::FCriteriaGrid::ComputeFaceMinMaxThicknessAlongIso::__anon9234f41a0502(int32 UIndex, int32 VIndex)
```

Лямбда AST · строки 85–87

```
84 Захват лямбды — [this]
86 Возвращает GetIntermediateU(UIndex, VIndex)
```

<a id="sym-1274307"></a>

## UE::CADKernel::FCriteriaGrid::ComputeFaceMinMaxThicknessAlongIso::__anon9234f41a0602

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Criteria/CriteriaGrid.cpp, строка 90 · function

```
const FVector & UE::CADKernel::FCriteriaGrid::ComputeFaceMinMaxThicknessAlongIso::__anon9234f41a0602(int32 VIndex, int32 UIndex)
```

Лямбда AST · строки 90–92

```
89 Захват лямбды — [this]
91 Возвращает GetIntermediateV(UIndex, VIndex)
```

<a id="sym-1274308"></a>

## UE::CADKernel::FCriteriaGrid::ComputeFaceMinMaxThicknessAlongIso::__anon9234f41a0702

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Criteria/CriteriaGrid.cpp, строка 95 · function

```
int32 UE::CADKernel::FCriteriaGrid::ComputeFaceMinMaxThicknessAlongIso::__anon9234f41a0702(EIso Iso)
```

Лямбда AST · строки 95–97

```
94 Захват лямбды — [&]
96 Возвращает Face.GetCrossingPointCoordinates().IsoCount(Iso)
```

<a id="sym-1274309"></a>

## UE::CADKernel::FCriteriaGrid::CheckIfIsDegenerate

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Criteria/CriteriaGrid.cpp, строка 108 · function

```
bool UE::CADKernel::FCriteriaGrid::CheckIfIsDegenerate()
```

AST · строки 108–113

```
110 Вызывает ensureCADKernel(FaceMinMax.IsValid())
111 Объявляет — const double MinFaceThickness = Tolerance3D * 3.;
112 Возвращает (FaceMinMax[EIso::IsoU].Max < MinFaceThickness) || (FaceMinMax[EIso::IsoV].Max < MinFaceThickness)
```

<a id="sym-1274310"></a>

## UE::CADKernel::FCriteriaGrid::GetCoordinateGrid

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Criteria/CriteriaGrid.h, строка 28 · function

```
const FCoordinateGrid & UE::CADKernel::FCriteriaGrid::GetCoordinateGrid() const
```

Границы Ctags · строки 28–31

```
30 Возвращает CoordinateGrid
```

<a id="sym-1274311"></a>

## UE::CADKernel::FCriteriaGrid::GetIndex

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Criteria/CriteriaGrid.h, строка 33 · function

```
int32 UE::CADKernel::FCriteriaGrid::GetIndex(int32 UIndex,int32 VIndex,bool bIsInternalU,bool bIsInternalV) const
```

AST · строки 33–46

```
35 Объявляет — int32 TrueUIndex = UIndex * 2;
36 Объявляет — int32 TrueVIndex = VIndex * 2;
37 Если (bIsInternalU)
39   Операция — ++TrueUIndex
41 Если (bIsInternalV)
43   Операция — ++TrueVIndex
45 Возвращает TrueVIndex * CuttingCount[EIso::IsoU] + TrueUIndex
```

<a id="sym-1274312"></a>

## UE::CADKernel::FCriteriaGrid::GetPoint

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Criteria/CriteriaGrid.h, строка 48 · function

```
const FVector & UE::CADKernel::FCriteriaGrid::GetPoint(int32 UIndex,int32 VIndex,bool bIsInternalU,bool bIsInternalV) const
```

Границы Ctags · строки 48–53

```
50 Объявляет — int32 Index = GetIndex(UIndex, VIndex, bIsInternalU, bIsInternalV);
51 Вызывает ensureCADKernel(Points3D.IsValidIndex(Index))
52 Возвращает Points3D[Index]
```

<a id="sym-1274313"></a>

## UE::CADKernel::FCriteriaGrid::Init

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Criteria/CriteriaGrid.h, строка 55 · prototype

```
void UE::CADKernel::FCriteriaGrid::Init()
```

[Разбор связанной реализации](symbols-1275.md#sym-1274299)

<a id="sym-1274314"></a>

## UE::CADKernel::FCriteriaGrid::GetCoordinate

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Criteria/CriteriaGrid.h, строка 57 · function

```
double UE::CADKernel::FCriteriaGrid::GetCoordinate(EIso Iso,int32 ind) const
```

AST · строки 57–60

```
59 Возвращает CoordinateGrid[Iso][ind]
```

<a id="sym-1274315"></a>

## UE::CADKernel::FCriteriaGrid::FCriteriaGrid

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Criteria/CriteriaGrid.h, строка 64 · prototype

```
UE::CADKernel::FCriteriaGrid::FCriteriaGrid(FTopologicalFace & InFace)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274301)

<a id="sym-1274316"></a>

## UE::CADKernel::FCriteriaGrid::GetPoint

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Criteria/CriteriaGrid.h, строка 67 · function

```
const FVector & UE::CADKernel::FCriteriaGrid::GetPoint(int32 iU,int32 iV) const
```

Возвращает результат GetPoint с аргументами iU, iV, false, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 67–70

```
69 Возвращает GetPoint(iU, iV, false, false)
```

<a id="sym-1274317"></a>

## UE::CADKernel::FCriteriaGrid::GetIntermediateU

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Criteria/CriteriaGrid.h, строка 72 · function

```
const FVector & UE::CADKernel::FCriteriaGrid::GetIntermediateU(int32 iU,int32 iV) const
```

Возвращает результат GetPoint с аргументами iU, iV, true, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 72–75

```
74 Возвращает GetPoint(iU, iV, true, false)
```

<a id="sym-1274318"></a>

## UE::CADKernel::FCriteriaGrid::GetIntermediateV

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Criteria/CriteriaGrid.h, строка 77 · function

```
const FVector & UE::CADKernel::FCriteriaGrid::GetIntermediateV(int32 iU,int32 iV) const
```

Возвращает результат GetPoint с аргументами iU, iV, false, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 77–80

```
79 Возвращает GetPoint(iU, iV, false, true)
```

<a id="sym-1274319"></a>

## UE::CADKernel::FCriteriaGrid::GetIntermediateUV

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Criteria/CriteriaGrid.h, строка 82 · function

```
const FVector & UE::CADKernel::FCriteriaGrid::GetIntermediateUV(int32 iU,int32 iV) const
```

Возвращает результат GetPoint с аргументами iU, iV, true, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 82–85

```
84 Возвращает GetPoint(iU, iV, true, true)
```

<a id="sym-1274320"></a>

## UE::CADKernel::FCriteriaGrid::ComputeFaceMinMaxThicknessAlongIso

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Criteria/CriteriaGrid.h, строка 87 · prototype

```
void UE::CADKernel::FCriteriaGrid::ComputeFaceMinMaxThicknessAlongIso()
```

[Разбор связанной реализации](symbols-1275.md#sym-1274302)

<a id="sym-1274321"></a>

## UE::CADKernel::FCriteriaGrid::GetCharacteristicThicknessOfFace

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Criteria/CriteriaGrid.h, строка 89 · function

```
double UE::CADKernel::FCriteriaGrid::GetCharacteristicThicknessOfFace() const
```

AST · строки 89–92

```
91 Возвращает FMath::Max(FaceMinMax[EIso::IsoU].GetMax(), FaceMinMax[EIso::IsoV].GetMax())
```

<a id="sym-1274322"></a>

## UE::CADKernel::FCriteriaGrid::CheckIfIsDegenerate

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Criteria/CriteriaGrid.h, строка 97 · prototype

```
bool UE::CADKernel::FCriteriaGrid::CheckIfIsDegenerate()
```

[Разбор связанной реализации](symbols-1275.md#sym-1274309)

Комментарий исходника

```
@return true if all the iso lines are smaller than geometric tolerance
```

<a id="sym-1274323"></a>

## UE::CADKernel::FCriteriaGrid::Display

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Criteria/CriteriaGrid.h, строка 100 · prototype

```
void UE::CADKernel::FCriteriaGrid::Display() const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 44](symbols-1275.md#sym-1274301)

<a id="sym-1274324"></a>

## UE::CADKernel::FCriterion::ApplyOnEdgeParameters

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Criteria/Criterion.cpp, строка 16 · function

```
void UE::CADKernel::FCriterion::ApplyOnEdgeParameters(FTopologicalEdge & Edge,const TArray<double> & Coordinates,const TArray<FCurvePoint> & Points) const
```

AST · строки 16–52

```
18 Объявляет — TArray<double>& DeltaUMaxs = Edge.GetDeltaUMaxs();
19 Объявляет — TArray<double>& DeltaUMins = Edge.GetDeltaUMins();
21 Объявляет — double NumericPrecision = Edge.GetTolerance3D();
22 Обновляет NumericPrecision операцией /= с 10
24 Если (Edge.Length() <= NumericPrecision)
26   Завершает вызов без значения
29 Объявляет — int32 PreviousIndex = 0;
30 Цикл — for (int32 Index = 1; Index < Coordinates.Num(); Index++)
32   Объявляет — const int32 MiddleIndex = PreviousIndex + Index;
33   Объявляет — const double DeltaU = Coordinates[Index] - Coordinates[PreviousIndex];
35   Объявляет — const FVector Start = Points[2 * PreviousIndex].Point;
36   Объявляет — const FVector End = Points[2 * Index].Point;
37   Объявляет — const FVector Middle = Points[MiddleIndex].Point;
39   Объявляет — double ChordLength;
40   Объявляет — const double SagFromStart = EvaluateSag(Start, End, Middle, ChordLength);
41   Объявляет — const double SagFromEnd = EvaluateSag(End, Start, Middle, ChordLength);
42   Объявляет — const double Sag = FMath::Max(SagFromStart, SagFromEnd);
44   Если (ChordLength > NumericPrecision && Sag > DOUBLE_SMALL_NUMBER)
46     Объявляет — const double NewDeltaUMax = ComputeDeltaU(ChordLength, DeltaU, Sag);
47     Вызывает UpdateWithUMaxValue(NewDeltaUMax, DeltaUMaxs[PreviousIndex], DeltaUMins[PreviousIndex])
50   Записывает в PreviousIndex значение Index
```

<a id="sym-1274325"></a>

## UE::CADKernel::FCriterion::Deserialize

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Criteria/Criterion.cpp, строка 54 · function

```
TSharedPtr<FCriterion> UE::CADKernel::FCriterion::Deserialize(FCADKernelArchive & Archive)
```

AST · строки 54–75

```
56 Объявляет — ECriterion CriterionType = ECriterion::None;
57 Операция — Archive << CriterionType
59 Объявляет — TSharedPtr<FEntity> Entity;
60 Выбор ветви — switch (CriterionType)
62   Ветка ECriterion::MinSize
63     Возвращает FEntity::MakeShared<FMinSizeCriterion>(Archive)
64   Ветка ECriterion::MaxSize
65     Возвращает FEntity::MakeShared<FMaxSizeCriterion>(Archive)
66   Ветка ECriterion::CADCurvature
67     Возвращает FEntity::MakeShared<FCurvatureCriterion>(Archive)
68   Ветка ECriterion::Sag
69     Возвращает FEntity::MakeShared<FSagCriterion>(Archive)
70   Ветка ECriterion::Angle
71     Возвращает FEntity::MakeShared<FAngleCriterion>(Archive)
72   Ветка default
73     Возвращает TSharedPtr<FCriterion>()
```

<a id="sym-1274326"></a>

## UE::CADKernel::FCriterion::CreateCriterion

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Criteria/Criterion.cpp, строка 77 · function

```
TSharedPtr<FCriterion> UE::CADKernel::FCriterion::CreateCriterion(ECriterion Type,double Value)
```

AST · строки 77–95

```
79 Выбор ветви — switch (Type)
81   Ветка ECriterion::MinSize
82     Возвращает FEntity::MakeShared<FMinSizeCriterion>(Value)
83   Ветка ECriterion::MaxSize
84     Возвращает FEntity::MakeShared<FMaxSizeCriterion>(Value)
85   Ветка ECriterion::Sag
86     Возвращает FEntity::MakeShared<FSagCriterion>(Value)
87   Ветка ECriterion::Angle
88     Возвращает FEntity::MakeShared<FAngleCriterion>(Value)
89   Ветка ECriterion::CADCurvature
90     Возвращает FEntity::MakeShared<FCurvatureCriterion>()
91   Ветка default
92     Вызывает UE_LOGF(LogCADKernelBase, Warning, "CALL of \"FCriterion::CreateCriterion\" NOT EXPECTED")
93     Возвращает TSharedPtr<FCriterion>()
```

<a id="sym-1274327"></a>

## UE::CADKernel::FCriterion::DefaultValue

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Criteria/Criterion.cpp, строка 97 · function

```
double UE::CADKernel::FCriterion::DefaultValue(ECriterion Type)
```

AST · строки 97–113

```
99 Выбор ветви — switch (Type)
101   Ветка ECriterion::MinSize
102     Возвращает FSizeCriterion::DefaultValue(Type)
103   Ветка ECriterion::MaxSize
104     Возвращает FSizeCriterion::DefaultValue(Type)
105   Ветка ECriterion::Sag
106     Возвращает FSagCriterion::DefaultValue()
107   Ветка ECriterion::Angle
108     Возвращает FAngleCriterion::DefaultValue()
109   Ветка default
110     Вызывает UE_LOGF(LogCADKernelBase, Warning, "CALL of \"FCriterion::DefaultValue\" NOT EXPECTED")
111     Возвращает 0.0
```

<a id="sym-1274328"></a>

## UE::CADKernel::FCriterion::GetInfo

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Criteria/Criterion.cpp, строка 116 · function

```
FInfoEntity & UE::CADKernel::FCriterion::GetInfo(FInfoEntity & Info) const
```

Границы Ctags · строки 116–122

```
118 Вызывает FEntity::GetInfo(Info) .Add(TEXT("CriterionType"), CriterionTypeNames[(uint8)GetCriterionType()]) .Add(TEXT("Value"), Value())
121 Возвращает Info
```

<a id="sym-1274329"></a>

## UE::CADKernel::FCurvatureCriterion::FCurvatureCriterion

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Criteria/CurvatureCriterion.h, строка 17 · prototype

```
UE::CADKernel::FCurvatureCriterion::FCurvatureCriterion()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1274330"></a>

## UE::CADKernel::FCurvatureCriterion::Serialize

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Criteria/CurvatureCriterion.h, строка 21 · function

```
void UE::CADKernel::FCurvatureCriterion::Serialize(FCADKernelArchive & Ar)
```

Передаёт управление FCriterion::Serialize с аргументами Ar. Сам вызов записан как отдельная инструкция.

AST · строки 21–24

```
23 Вызывает FCriterion::Serialize(Ar)
```

<a id="sym-1274331"></a>

## UE::CADKernel::FCurvatureCriterion::UpdateDelta

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Criteria/CurvatureCriterion.h, строка 30 · function

```
void UE::CADKernel::FCurvatureCriterion::UpdateDelta(double InDeltaU,double InUSag,double InDiagonalSag,double InVSag,double ChordLength,double DiagonalLength,double & OutSagDeltaUMax,double & OutSagDeltaUMin,FIsoCurvature & IsoCurvature) const
```

AST · строки 30–44

```
32 Если (DiagonalLength > DOUBLE_SMALL_NUMBER)
34   Объявляет — double Curvature = 8 * InUSag / FMath::Square(DiagonalLength);
35   Если (IsoCurvature.Max < Curvature)
37     Записывает в IsoCurvature.Max значение Curvature
39   Если (IsoCurvature.Min > Curvature)
41     Записывает в IsoCurvature.Min значение Curvature
```

<a id="sym-1274332"></a>

## UE::CADKernel::FCurvatureCriterion::Value

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Criteria/CurvatureCriterion.h, строка 46 · function

```
double UE::CADKernel::FCurvatureCriterion::Value() const
```

AST · строки 46–49

```
48 Возвращает 0.
```

<a id="sym-1274333"></a>

## UE::CADKernel::FCurvatureCriterion::ApplyOnEdgeParameters

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Criteria/CurvatureCriterion.h, строка 51 · function

```
void UE::CADKernel::FCurvatureCriterion::ApplyOnEdgeParameters(FTopologicalEdge & Edge,const TArray<double> & Coordinates,const TArray<FCurvePoint> & Points) const
```

AST · строки 51–54

```
52 Пустое тело функции.
```

<a id="sym-1274334"></a>

## UE::CADKernel::FCurvatureCriterion::GetCriterionType

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Criteria/CurvatureCriterion.h, строка 56 · function

```
ECriterion UE::CADKernel::FCurvatureCriterion::GetCriterionType() const
```

AST · строки 56–59

```
58 Возвращает ECriterion::CADCurvature
```

<a id="sym-1274335"></a>

## UE::CADKernel::FCurvatureCriterion::IsAppliedBetweenBreaks

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Criteria/CurvatureCriterion.h, строка 68 · function

```
bool UE::CADKernel::FCurvatureCriterion::IsAppliedBetweenBreaks() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 68–71

```
70 Возвращает true
```

<a id="sym-1274336"></a>

## UE::CADKernel::FCurvatureCriterion::ComputeDeltaU

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Criteria/CurvatureCriterion.h, строка 73 · function

```
double UE::CADKernel::FCurvatureCriterion::ComputeDeltaU(double ChordLength,double DeltaU,double Sag) const
```

AST · строки 73–76

```
75 Возвращает 0.0
```

<a id="sym-1274337"></a>

## UE::CADKernel::FSagCriterion::FSagCriterion

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Criteria/SagCriterion.h, строка 16 · function

```
UE::CADKernel::FSagCriterion::FSagCriterion(double InSag=0.2)
```

AST · строки 16–19

```
17 Инициализирует — : MaxSag(InSag)
18 Пустое тело функции.
```

<a id="sym-1274338"></a>

## UE::CADKernel::FSagCriterion::Serialize

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Criteria/SagCriterion.h, строка 23 · function

```
void UE::CADKernel::FSagCriterion::Serialize(FCADKernelArchive & Ar)
```

AST · строки 23–27

```
25 Вызывает FCriterion::Serialize(Ar)
26 Операция — Ar << MaxSag
```

<a id="sym-1274339"></a>

## UE::CADKernel::FSagCriterion::Value

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Criteria/SagCriterion.h, строка 29 · function

```
double UE::CADKernel::FSagCriterion::Value() const
```

AST · строки 29–32

```
31 Возвращает MaxSag
```

<a id="sym-1274340"></a>

## UE::CADKernel::FSagCriterion::DefaultValue

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Criteria/SagCriterion.h, строка 34 · function

```
double UE::CADKernel::FSagCriterion::DefaultValue()
```

AST · строки 34–37

```
36 Возвращает 0.2
```

<a id="sym-1274341"></a>

## UE::CADKernel::FSagCriterion::GetCriterionType

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Criteria/SagCriterion.h, строка 39 · function

```
ECriterion UE::CADKernel::FSagCriterion::GetCriterionType() const
```

AST · строки 39–42

```
41 Возвращает ECriterion::Sag
```

<a id="sym-1274342"></a>

## UE::CADKernel::FSagCriterion::ComputeDeltaU

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Criteria/SagCriterion.h, строка 51 · function

```
double UE::CADKernel::FSagCriterion::ComputeDeltaU(double ChordLength,double DeltaU,double Sag) const
```

AST · строки 51–54

```
53 Возвращает sqrt(MaxSag / Sag) * DeltaU
```

<a id="sym-1274343"></a>

## UE::CADKernel::FSagCriterion::IsAppliedBetweenBreaks

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Criteria/SagCriterion.h, строка 56 · function

```
bool UE::CADKernel::FSagCriterion::IsAppliedBetweenBreaks() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 56–59

```
58 Возвращает true
```

<a id="sym-1274344"></a>

## UE::CADKernel::GetMaxElementCountPerSide

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Criteria/SizeCriterion.cpp, строка 17 · function

```
int32 UE::CADKernel::GetMaxElementCountPerSide()
```

AST · строки 17–20

```
19 Возвращает 3000
```

<a id="sym-1274345"></a>

## UE::CADKernel::FMinSizeCriterion::ApplyOnEdgeParameters

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Criteria/SizeCriterion.cpp, строка 22 · function

```
void UE::CADKernel::FMinSizeCriterion::ApplyOnEdgeParameters(FTopologicalEdge & Edge,const TArray<double> & Coordinates,const TArray<FCurvePoint> & Points) const
```

AST · строки 22–34

```
24 Объявляет — double NumericPrecision = Edge.GetTolerance3D();
25 Если (Edge.Length() <= NumericPrecision)
27   Завершает вызов без значения
30 Вызывает ApplyOnParameters(Coordinates, Points, Edge.GetDeltaUMaxs(), Edge.GetDeltaUMins(), [&](double NewMaxValue, double& OutDeltaUMax, double& OutDeltaUMin) { UpdateWithUMinValue(NewMaxValue, OutDeltaUMax, OutDeltaUMin); })
```

<a id="sym-1274346"></a>

## UE::CADKernel::FMinSizeCriterion::ApplyOnEdgeParameters::__anon7e5e848b0102

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Criteria/SizeCriterion.cpp, строка 31 · function

```
UE::CADKernel::FMinSizeCriterion::ApplyOnEdgeParameters::__anon7e5e848b0102(double NewMaxValue, double& OutDeltaUMax, double& OutDeltaUMin)
```

Лямбда AST · строки 31–33

```
30 Захват лямбды — [&]
32 Вызывает UpdateWithUMinValue(NewMaxValue, OutDeltaUMax, OutDeltaUMin)
```

<a id="sym-1274347"></a>

## UE::CADKernel::FMaxSizeCriterion::ApplyOnEdgeParameters

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Criteria/SizeCriterion.cpp, строка 37 · function

```
void UE::CADKernel::FMaxSizeCriterion::ApplyOnEdgeParameters(FTopologicalEdge & Edge,const TArray<double> & Coordinates,const TArray<FCurvePoint> & Points) const
```

AST · строки 37–55

```
39 Объявляет — double NumericPrecision = Edge.GetTolerance3D();
40 Если (Edge.Length() <= NumericPrecision)
42   Завершает вызов без значения
45 Объявляет — const double ElementCount = Edge.Length() / Size;
46 Если (ElementCount > GetMaxElementCountPerSide())
48   Завершает вызов без значения
51 Вызывает ApplyOnParameters(Coordinates, Points, Edge.GetDeltaUMaxs(), Edge.GetDeltaUMins(), [&](double NewMaxValue, double& OutDeltaUMax, double& OutDeltaUMin) { UpdateWithUMaxValue(NewMaxValue, OutDeltaUMax, OutDeltaUMin); })
```

<a id="sym-1274348"></a>

## UE::CADKernel::FMaxSizeCriterion::ApplyOnEdgeParameters::__anon7e5e848b0202

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Criteria/SizeCriterion.cpp, строка 52 · function

```
UE::CADKernel::FMaxSizeCriterion::ApplyOnEdgeParameters::__anon7e5e848b0202(double NewMaxValue, double& OutDeltaUMax, double& OutDeltaUMin)
```

Лямбда AST · строки 52–54

```
51 Захват лямбды — [&]
53 Вызывает UpdateWithUMaxValue(NewMaxValue, OutDeltaUMax, OutDeltaUMin)
```

<a id="sym-1274349"></a>

## UE::CADKernel::FSizeCriterion::ApplyOnParameters

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Criteria/SizeCriterion.cpp, строка 57 · function

```
void UE::CADKernel::FSizeCriterion::ApplyOnParameters(const TArray<double> & Coordinates,const TArray<FCurvePoint> & Points,TArray<double> & DeltaUMaxs,TArray<double> & DeltaUMins,TFunction<void (double,double &,double &)> UpdateDeltaU) const
```

AST · строки 57–68

```
59 Цикл — for (int32 Index = 1; Index < Coordinates.Num(); Index++)
61   Объявляет — const int32 PreviousIndex = Index - 1;
62   Объявляет — const double DeltaCoordinate = Coordinates[Index] - Coordinates[PreviousIndex];
63   Объявляет — const double ChordLength = FVector::Distance(Points[2 * PreviousIndex].Point, Points[2 * Index].Point);
65   Объявляет — const double NewDeltaU = ComputeSizeCriterionValue(DeltaCoordinate, ChordLength);
66   Вызывает UpdateDeltaU(NewDeltaU, DeltaUMaxs[Index - 1], DeltaUMins[Index - 1])
```

<a id="sym-1274350"></a>

## UE::CADKernel::FMinSizeCriterion::UpdateDelta

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Criteria/SizeCriterion.cpp, строка 70 · function

```
void UE::CADKernel::FMinSizeCriterion::UpdateDelta(double InDeltaCoordinate,double InUSag,double InDiagonalSag,double InVSag,double ChordLength,double DiagonalLength,double & OutSagDeltaUMax,double & OutSagDeltaUMin,FIsoCurvature & SurfaceCurvature) const
```

AST · строки 70–79

```
72 Если (ChordLength < DOUBLE_KINDA_SMALL_NUMBER)
74   Завершает вызов без значения
77 Объявляет — const double NewDeltaU = ComputeSizeCriterionValue(InDeltaCoordinate, ChordLength);
78 Вызывает UpdateWithUMinValue(NewDeltaU, OutSagDeltaUMax, OutSagDeltaUMin)
```

<a id="sym-1274351"></a>

## UE::CADKernel::FMaxSizeCriterion::UpdateDelta

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Criteria/SizeCriterion.cpp, строка 81 · function

```
void UE::CADKernel::FMaxSizeCriterion::UpdateDelta(double InDeltaCoordinate,double InUSag,double InDiagonalSag,double InVSag,double ChordLength,double DiagonalLength,double & OutSagDeltaUMax,double & OutSagDeltaUMin,FIsoCurvature & SurfaceCurvature) const
```

AST · строки 81–96

```
83 Если (ChordLength < DOUBLE_KINDA_SMALL_NUMBER)
85   Завершает вызов без значения
88 Объявляет — const double ElementCount = ChordLength / Size;
89 Если (ElementCount > GetMaxElementCountPerSide())
91   Завершает вызов без значения
94 Объявляет — const double NewDeltaU = ComputeSizeCriterionValue(InDeltaCoordinate, ChordLength);
95 Вызывает UpdateWithUMaxValue(NewDeltaU, OutSagDeltaUMax, OutSagDeltaUMin)
```

<a id="sym-1274352"></a>

## UE::CADKernel::FSizeCriterion::FSizeCriterion

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Criteria/SizeCriterion.h, строка 22 · function

```
UE::CADKernel::FSizeCriterion::FSizeCriterion(double InSize=1.)
```

AST · строки 22–25

```
23 Инициализирует — : Size(InSize)
24 Пустое тело функции.
```

<a id="sym-1274353"></a>

## UE::CADKernel::FSizeCriterion::ComputeSizeCriterionValue

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Criteria/SizeCriterion.h, строка 27 · function

```
double UE::CADKernel::FSizeCriterion::ComputeSizeCriterionValue(double InDeltaU,double ChordLength) const
```

AST · строки 27–30

```
29 Возвращает (ChordLength > DOUBLE_KINDA_SMALL_NUMBER) ? InDeltaU * Size / ChordLength : DOUBLE_BIG_NUMBER
```

<a id="sym-1274354"></a>

## UE::CADKernel::FSizeCriterion::Serialize

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Criteria/SizeCriterion.h, строка 34 · function

```
void UE::CADKernel::FSizeCriterion::Serialize(FCADKernelArchive & Ar)
```

AST · строки 34–38

```
36 Вызывает FCriterion::Serialize(Ar)
37 Операция — Ar << Size
```

<a id="sym-1274355"></a>

## UE::CADKernel::FSizeCriterion::Value

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Criteria/SizeCriterion.h, строка 40 · function

```
double UE::CADKernel::FSizeCriterion::Value() const
```

AST · строки 40–43

```
42 Возвращает Size
```

<a id="sym-1274356"></a>

## UE::CADKernel::FSizeCriterion::DefaultValue

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Criteria/SizeCriterion.h, строка 45 · function

```
double UE::CADKernel::FSizeCriterion::DefaultValue(ECriterion Type)
```

AST · строки 45–55

```
47 Выбор ветви — switch (Type)
49   Ветка ECriterion::MinSize
50     Возвращает 0.1
51   Ветка ECriterion::MaxSize
52     Возвращает 30
54 Возвращает 0
```

<a id="sym-1274357"></a>

## UE::CADKernel::FSizeCriterion::ApplyOnParameters

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Criteria/SizeCriterion.h, строка 57 · prototype

```
void UE::CADKernel::FSizeCriterion::ApplyOnParameters(const TArray<double> & Coordinates,const TArray<FCurvePoint> & Points,TArray<double> & DeltaUMax,TArray<double> & DeltaUMins,TFunction<void (double,double &,double &)> UpdateDeltaU) const
```

[Разбор связанной реализации](symbols-1275.md#sym-1274349)

<a id="sym-1274358"></a>

## UE::CADKernel::FMinSizeCriterion::FMinSizeCriterion

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Criteria/SizeCriterion.h, строка 64 · function

```
UE::CADKernel::FMinSizeCriterion::FMinSizeCriterion(double InSize=0.05)
```

AST · строки 64–67

```
65 Инициализирует — : FSizeCriterion(InSize)
66 Пустое тело функции.
```

<a id="sym-1274359"></a>

## UE::CADKernel::FMinSizeCriterion::GetCriterionType

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Criteria/SizeCriterion.h, строка 71 · function

```
ECriterion UE::CADKernel::FMinSizeCriterion::GetCriterionType() const
```

AST · строки 71–74

```
73 Возвращает ECriterion::MinSize
```

<a id="sym-1274360"></a>

## UE::CADKernel::FMinSizeCriterion::ApplyOnEdgeParameters

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Criteria/SizeCriterion.h, строка 76 · prototype

```
void UE::CADKernel::FMinSizeCriterion::ApplyOnEdgeParameters(FTopologicalEdge & Edge,const TArray<double> & Coordinates,const TArray<FCurvePoint> & Points) const
```

[Разбор связанной реализации](symbols-1275.md#sym-1274345)

<a id="sym-1274361"></a>

## UE::CADKernel::FMinSizeCriterion::UpdateDelta

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Criteria/SizeCriterion.h, строка 82 · prototype

```
void UE::CADKernel::FMinSizeCriterion::UpdateDelta(double InDeltaU,double InUSag,double InDiagonalSag,double InVSag,double ChordLength,double DiagonalLength,double & OutSagDeltaUMax,double & OutSagDeltaUMin,FIsoCurvature & SurfaceCurvature) const
```

[Разбор связанной реализации](symbols-1275.md#sym-1274350)

Комментарий исходника

```
MinSizeCrtierion sets DeltaUMin.
@see FCriterion::UpdateWithUMinValue
```

<a id="sym-1274362"></a>

## UE::CADKernel::FMaxSizeCriterion::FMaxSizeCriterion

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Criteria/SizeCriterion.h, строка 89 · function

```
UE::CADKernel::FMaxSizeCriterion::FMaxSizeCriterion(double InSize=10000.)
```

AST · строки 89–92

```
90 Инициализирует — : FSizeCriterion(InSize)
91 Пустое тело функции.
```

<a id="sym-1274363"></a>

## UE::CADKernel::FMaxSizeCriterion::GetCriterionType

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Criteria/SizeCriterion.h, строка 95 · function

```
ECriterion UE::CADKernel::FMaxSizeCriterion::GetCriterionType() const
```

AST · строки 95–98

```
97 Возвращает ECriterion::MaxSize
```

<a id="sym-1274364"></a>

## UE::CADKernel::FMaxSizeCriterion::ApplyOnEdgeParameters

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Criteria/SizeCriterion.h, строка 100 · prototype

```
void UE::CADKernel::FMaxSizeCriterion::ApplyOnEdgeParameters(FTopologicalEdge & Edge,const TArray<double> & Coordinates,const TArray<FCurvePoint> & Points) const
```

[Разбор связанной реализации](symbols-1275.md#sym-1274347)

<a id="sym-1274365"></a>

## UE::CADKernel::FMaxSizeCriterion::UpdateDelta

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Criteria/SizeCriterion.h, строка 106 · prototype

```
void UE::CADKernel::FMaxSizeCriterion::UpdateDelta(double InDeltaU,double InUSag,double InDiagonalSag,double InVSag,double ChordLength,double DiagonalLength,double & OutSagDeltaUMax,double & OutSagDeltaUMin,FIsoCurvature & SurfaceCurvature) const
```

[Разбор связанной реализации](symbols-1275.md#sym-1274351)

Комментарий исходника

```
MaxSizeCriterion sets DeltaUMax.
@see FCriterion::UpdateWithUMaxValue
```

<a id="sym-1274366"></a>

## UE::CADKernel::FBowyerWatsonTriangulator::FTriangle::FTriangle

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/BowyerWatsonTriangulator.h, строка 20 · function

```
UE::CADKernel::FBowyerWatsonTriangulator::FTriangle::FTriangle(const int32 & Index0,const int32 & Index1,const int32 & Index2,const TArray<TPair<int32,FVector2d>> & InVertices)
```

Передаёт управление Set с аргументами Index0, Index1, Index2, InVertices. Сам вызов записан как отдельная инструкция.

AST · строки 20–23

```
22 Вызывает Set(Index0, Index1, Index2, InVertices)
```

<a id="sym-1274367"></a>

## UE::CADKernel::FBowyerWatsonTriangulator::FTriangle::Set

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/BowyerWatsonTriangulator.h, строка 25 · function

```
void UE::CADKernel::FBowyerWatsonTriangulator::FTriangle::Set(const int32 & Index0,const int32 & Index1,const int32 & Index2,const TArray<TPair<int32,FVector2d>> & InVertices)
```

AST · строки 25–32

```
27 Записывает в VertexIndices[0] значение Index0
28 Записывает в VertexIndices[1] значение Index1
29 Записывает в VertexIndices[2] значение Index2
30 Объявляет — FTriangle2D Triangle(InVertices[Index0].Value, InVertices[Index1].Value, InVertices[Index2].Value);
31 Записывает в Center значение FVector(Triangle.CircumCircleCenterWithSquareRadius(SquareRadius), 0.)
```

<a id="sym-1274368"></a>

## UE::CADKernel::FBowyerWatsonTriangulator::FBowyerWatsonTriangulator

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/BowyerWatsonTriangulator.h, строка 43 · function

```
UE::CADKernel::FBowyerWatsonTriangulator::FBowyerWatsonTriangulator(TArray<TPair<int32,FVector2d>> & InVertices,TArray<int32> & OutEdgeVertices)
```

AST · строки 43–49

```
44 Инициализирует — : VerticesCount(InVertices.Num()) , Vertices(InVertices) , EdgeVertexIndices(OutEdgeVertices)
48 Вызывает Init()
```

<a id="sym-1274369"></a>

## UE::CADKernel::FBowyerWatsonTriangulator::Triangulate

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/BowyerWatsonTriangulator.h, строка 51 · function

```
void UE::CADKernel::FBowyerWatsonTriangulator::Triangulate()
```

AST · строки 51–356

```
53 Вызывает Vertices.Sort([](const TPair<int32, FVector2d>& Vertex1, const TPair<int32, FVector2d>& Vertex2) {return (Vertex1.Value.X + Vertex1.Value.Y) > (Vertex2.Value.X + Vertex2.Value.Y); })
57 Вызывает MakeBoundingMesh()
59 Вызывает EdgeVertexIndices.Reserve(TriangleSet.Num() * 6)
63 Объявляет — int32 VertexIndex = 0;
64 Цикл — for (int32 VIndex = 0; VIndex < VerticesCount; ++VIndex)
66   Если (VIndex % 2 == 0)
68     Записывает в VertexIndex значение VIndex / 2
70   Иначе
72     Записывает в VertexIndex значение VerticesCount - 1 - VIndex / 2
75   Вызывает SelectedTriangleIndices.Reset(VerticesCount)
76   Вызывает AdditionalTriangleIndices.Reset(VerticesCount)
78   Объявляет — const FVector2d& NewVertex = Vertices[VertexIndex].Value;
80   Объявляет — bool bHaveDoubt = false;
90   Объявляет — constexpr double IncreaseFactor = 1.001;
91   Объявляет — constexpr double ReducingFactor = 0.999 / IncreaseFactor;
92   Объявляет — constexpr double LargeReducingFactor = 0.99;
95   Цикл — for (int32 TriangleIndex = 0; TriangleIndex < TriangleSet.Num(); TriangleIndex++)
97     Объявляет — const FVector2d Center(TriangleSet[TriangleIndex].Center.X, TriangleSet[TriangleIndex].Center.Y);
99     Объявляет — const double SquareDistanceToCenter = FVector2d::DistSquared(Center, NewVertex);
101     Объявляет — const double SquareRadiusMax = TriangleSet[TriangleIndex].SquareRadius * IncreaseFactor;
102     Объявляет — const double SquareRadiusMin = SquareRadiusMax * ReducingFactor;
103     Объявляет — const double SquareRadiusMinMin = SquareRadiusMin * LargeReducingFactor;
105     Если (SquareDistanceToCenter < SquareRadiusMin)
107       Вызывает SelectedTriangleIndices.Add(TriangleIndex)
108       Если (SquareDistanceToCenter > SquareRadiusMinMin)
110         Записывает в bHaveDoubt значение true
113     Иначе
115       Если (SquareDistanceToCenter < SquareRadiusMax)
117         Если (DoesTriangleContainingNewVertex(NewVertex, TriangleIndex))
119           Вызывает SelectedTriangleIndices.Add(TriangleIndex)
121         Иначе
123           Вызывает AdditionalTriangleIndices.Add(TriangleIndex)
130   Если (!bHaveDoubt)
132     Записывает в bHaveDoubt значение !DoSelectedTrianglesFormSinglePartition()
135   Если (SelectedTriangleIndices.Num() == 0)
137     Перебор — for (int32& TriangleIndex : AdditionalTriangleIndices)
139       Если (DoesTriangleContainingNewVertex(NewVertex, TriangleIndex))
141         Вызывает SelectedTriangleIndices.Add(TriangleIndex)
142         Записывает в TriangleIndex значение -1
146   Иначе
146     Если (bHaveDoubt)
148       Объявляет — TArray<int32> TmpTriangleIndices;
149       Записывает в TmpTriangleIndices значение MoveTemp(SelectedTriangleIndices)
150       Вызывает SelectedTriangleIndices.Reset(TmpTriangleIndices.Num())
152       Вызывает AddTrianglesContainingNewVertexToSelectedTriangles(NewVertex, TmpTriangleIndices)
154       Вызывает AddConnectedTrianglesToSelection(TmpTriangleIndices)
156       Перебор — for (int32& TriangleIndex : TmpTriangleIndices)
158         Если (TriangleIndex >= 0)
160           Вызывает AdditionalTriangleIndices.Add(TriangleIndex)
165   Если (AdditionalTriangleIndices.Num() > 0)
172     Объявляет — TArray<int32> BoundaryVertex;
173     Вызывает BoundaryVertex.Reserve(SelectedTriangleIndices.Num() + AdditionalTriangleIndices.Num() + 3)
174     Перебор — for (int32 TriangleIndex : SelectedTriangleIndices)
176       Цикл — for (int32 Index = 0; Index < 3; Index++)
178         Объявляет — const int32 StartVertex = TriangleSet[TriangleIndex].VertexIndices[Index];
179         Вызывает BoundaryVertex.AddUnique(StartVertex)
183     Объявляет — TArray<TPair<int32, double>> BoundaryVertexToSlope;
184     Перебор — for (int32 Index : BoundaryVertex)
186       Объявляет — FVector2d Vertex = Vertices[Index].Value;
187       Объявляет — double Slope = ComputeSlope(NewVertex, Vertex);
188       Вызывает BoundaryVertexToSlope.Emplace(Index, Slope)
192     Вызывает BoundaryVertexToSlope.Sort([](const TPair<int32, double>& Vertex1, const TPair<int32, double>& Vertex2) {return Vertex1.Value < Vertex2.Value; })
194     Объявляет — bool bTriangleHasBeenAdded = true;
195     Цикл с условием — while (bTriangleHasBeenAdded)
197       Записывает в bTriangleHasBeenAdded значение false
198       Перебор — for (int32& TriangleIndex : AdditionalTriangleIndices)
200         Если (TriangleIndex < 0)
202           Переходит к следующей итерации — continue;
205         Объявляет — FTriangle& CandidateTriangle = TriangleSet[TriangleIndex];
208         Объявляет — int32 CandidateVertexIndex = -1;
209         Объявляет — int32 ConnectedVertex = 0;
210         Цикл — for (int32 Index = 0; Index < 3; Index++)
212           Объявляет — int32 Candidate = CandidateTriangle.VertexIndices[Index];
213           Если (BoundaryVertex.Find(Candidate) == INDEX_NONE)
215             Записывает в CandidateVertexIndex значение Candidate
217           Иначе
219             Операция — ConnectedVertex++
222         Если (ConnectedVertex != 2)
224           Переходит к следующей итерации — continue;
227         Объявляет — FVector2d CandidateVertex = Vertices[CandidateVertexIndex].Value;
229         Объявляет — double NewVertexSlope = ComputeSlope(NewVertex, CandidateVertex);
231         Объявляет — int32 StartIndex = -1;
232         Объявляет — int32 EndIndex = 0;
233         Цикл — for (int32 ApexIndex = 0; ApexIndex < BoundaryVertexToSlope.Num(); ++ApexIndex)
235           Если (NewVertexSlope < BoundaryVertexToSlope[ApexIndex].Value)
237             Записывает в EndIndex значение ApexIndex
238             Выходит из ближайшего цикла или switch — break;
242         Записывает в StartIndex значение EndIndex == 0 ? BoundaryVertexToSlope.Num() - 1 : EndIndex - 1
244         Объявляет — FVector2d StartPoint = Vertices[BoundaryVertexToSlope[StartIndex].Key].Value;
245         Объявляет — double SlopeNewStartPlusPi = ComputeSlope(NewVertex, StartPoint) + Slope::RightSlope;
246         Объявляет — double SlopeStartCandidate = ComputePositiveSlope(StartPoint, CandidateVertex, SlopeNewStartPlusPi);
248         Объявляет — FVector2d EndPoint = Vertices[BoundaryVertexToSlope[EndIndex].Key].Value;
249         Объявляет — double SlopeNewEndMinusPi = ComputeSlope(NewVertex, EndPoint) - Slope::RightSlope;
250         Объявляет — double SlopeEndCandidate = ComputePositiveSlope(EndPoint, CandidateVertex, SlopeNewEndMinusPi);
252         Если (SlopeStartCandidate > 0 && SlopeStartCandidate < Slope::RightSlope && SlopeEndCandidate > Slope::ThreeRightSlope && SlopeEndCandidate < Slope::TwoPiSlope)
254           Записывает в bTriangleHasBeenAdded значение true
255           Если (EndIndex == 0 && NewVertexSlope > BoundaryVertexToSlope.Last().Value)
257             Вызывает BoundaryVertexToSlope.Emplace(CandidateVertexIndex, NewVertexSlope)
259           Иначе
261             Вызывает BoundaryVertexToSlope.EmplaceAt(EndIndex, CandidateVertexIndex, NewVertexSlope)
263           Вызывает BoundaryVertex.Add(CandidateVertexIndex)
264           Вызывает SelectedTriangleIndices.Add(TriangleIndex)
266         Записывает в TriangleIndex значение -1
271   Вызывает EdgeVertexIndices.Reset(VerticesCount)
272   Вызывает FindBoundaryEdgesOfSelectedTriangles(EdgeVertexIndices)
277   Объявляет — int32 EdgeIndex = 0;
278   Перебор — for (int32 TriangleIndex : SelectedTriangleIndices)
280     Цикл с условием — while (EdgeVertexIndices[EdgeIndex] < 0)
282       Обновляет EdgeIndex операцией += с 2
284     Вызывает TriangleSet[TriangleIndex].Set(EdgeVertexIndices[EdgeIndex + 1], EdgeVertexIndices[EdgeIndex], VertexIndex, Vertices)
286     Обновляет EdgeIndex операцией += с 2
289   Цикл — for (; EdgeIndex < EdgeVertexIndices.Num(); EdgeIndex += 2)
291     Если (EdgeVertexIndices[EdgeIndex] < 0)
293       Переходит к следующей итерации — continue;
295     Вызывает TriangleSet.Emplace(EdgeVertexIndices[EdgeIndex + 1], EdgeVertexIndices[EdgeIndex], VertexIndex, Vertices)
301 Вызывает EdgeVertexIndices.Reset(TriangleSet.Num() * 6)
303 Цикл — for (int32 TriangleIndex = 0; TriangleIndex < TriangleSet.Num(); TriangleIndex++)
305   Объявляет — int32 Index = 0;
306   Цикл — for (; Index < 3; Index++)
308     Если (TriangleSet[TriangleIndex].VertexIndices[Index] >= VerticesCount)
312       Выходит из ближайшего цикла или switch — break;
315   Объявляет — bool bIsOuter = Index < 3;
317   Объявляет — int32 EndVertex = TriangleSet[TriangleIndex].VertexIndices[2];
318   Цикл — for (Index = 0; Index < 3; Index++)
320     Объявляет — int32 StartVertex = TriangleSet[TriangleIndex].VertexIndices[Index];
321     Если (StartVertex < VerticesCount && EndVertex < VerticesCount)
323       Объявляет — int32 Endex = 0;
324       Цикл — for (; Endex < EdgeVertexIndices.Num(); Endex += 2)
327         Если (EdgeVertexIndices[Endex] == EndVertex && EdgeVertexIndices[Endex + 1] == StartVertex)
329           Если (!bIsOuter)
331             Операция — EdgeInstanceCount[Endex / 2]++
333           Выходит из ближайшего цикла или switch — break;
337       Если (Endex == EdgeVertexIndices.Num())
340         Вызывает EdgeVertexIndices.Add(StartVertex)
341         Вызывает EdgeVertexIndices.Add(EndVertex)
342         Вызывает EdgeInstanceCount.Add(bIsOuter ? 0 : 1)
345     Записывает в EndVertex значение StartVertex
350 Вызывает Vertices.SetNum(VerticesCount)
352 Перебор — for (int32& Indice : EdgeVertexIndices)
354   Записывает в Indice значение Vertices[Indice].Key
```

<a id="sym-1274370"></a>

## UE::CADKernel::FBowyerWatsonTriangulator::Triangulate::__anon9b1193fa0102

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/BowyerWatsonTriangulator.h, строка 53 · function

```
UE::CADKernel::FBowyerWatsonTriangulator::Triangulate::__anon9b1193fa0102(const TPair<int32, FVector2d>& Vertex1, const TPair<int32, FVector2d>& Vertex2)
```

Лямбда AST · строки 53–53

```
53 Захват лямбды — []
53 Возвращает (Vertex1.Value.X + Vertex1.Value.Y) > (Vertex2.Value.X + Vertex2.Value.Y)
```

<a id="sym-1274371"></a>

## UE::CADKernel::FBowyerWatsonTriangulator::Triangulate::__anon9b1193fa0202

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/BowyerWatsonTriangulator.h, строка 192 · function

```
UE::CADKernel::FBowyerWatsonTriangulator::Triangulate::__anon9b1193fa0202(const TPair<int32, double>& Vertex1, const TPair<int32, double>& Vertex2)
```

Лямбда AST · строки 192–192

```
192 Захват лямбды — []
192 Возвращает Vertex1.Value < Vertex2.Value
```

<a id="sym-1274372"></a>

## UE::CADKernel::FBowyerWatsonTriangulator::OuterEdgeCount

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/BowyerWatsonTriangulator.h, строка 358 · function

```
int32 UE::CADKernel::FBowyerWatsonTriangulator::OuterEdgeCount() const
```

AST · строки 358–369

```
360 Объявляет — int32 EdgeCount = 0;
361 Цикл — for (int32 Index = 0; Index < EdgeVertexIndices.Num() / 2; ++Index)
363   Если (EdgeInstanceCount[Index] < 2)
365     Операция — EdgeCount++
368 Возвращает EdgeCount
```

<a id="sym-1274373"></a>

## UE::CADKernel::FBowyerWatsonTriangulator::GetOuterEdges

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/BowyerWatsonTriangulator.h, строка 374 · function

```
void UE::CADKernel::FBowyerWatsonTriangulator::GetOuterEdges(TArray<int32> & OuterEdgeIndices) const
```

AST · строки 374–390

```
376 Объявляет — int32 EdgeCount = OuterEdgeCount();
377 Вызывает OuterEdgeIndices.Reserve(EdgeCount)
378 Цикл — for (int32 Index = 0, EdgeIndex = 0; Index < EdgeVertexIndices.Num(); ++EdgeIndex)
380   Если (EdgeInstanceCount[EdgeIndex] < 2)
382     Вызывает OuterEdgeIndices.Add(EdgeVertexIndices[Index++])
383     Вызывает OuterEdgeIndices.Add(EdgeVertexIndices[Index++])
385   Иначе
387     Обновляет Index операцией += с 2
```

<a id="sym-1274374"></a>

## UE::CADKernel::FBowyerWatsonTriangulator::GetOuterVertices

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/BowyerWatsonTriangulator.h, строка 392 · function

```
void UE::CADKernel::FBowyerWatsonTriangulator::GetOuterVertices(TSet<int32> & OuterVertexIndices) const
```

AST · строки 392–408

```
394 Объявляет — int32 EdgeCount = OuterEdgeCount();
395 Вызывает OuterVertexIndices.Reserve(EdgeCount)
396 Цикл — for (int32 Index = 0, EdgeIndex = 0; Index < EdgeVertexIndices.Num(); ++EdgeIndex)
398   Если (EdgeInstanceCount[EdgeIndex] < 2)
400     Вызывает OuterVertexIndices.Add(EdgeVertexIndices[Index++])
401     Вызывает OuterVertexIndices.Add(EdgeVertexIndices[Index++])
403   Иначе
405     Обновляет Index операцией += с 2
```

<a id="sym-1274375"></a>

## UE::CADKernel::FBowyerWatsonTriangulator::GetOuterVertices

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/BowyerWatsonTriangulator.h, строка 410 · function

```
TArray<int32> UE::CADKernel::FBowyerWatsonTriangulator::GetOuterVertices() const
```

AST · строки 410–415

```
412 Объявляет — TSet<int32> OuterVertices;
413 Вызывает GetOuterVertices(OuterVertices)
414 Возвращает OuterVertices.Array()
```

<a id="sym-1274376"></a>

## UE::CADKernel::FBowyerWatsonTriangulator::GetMesh

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/BowyerWatsonTriangulator.h, строка 417 · function

```
void UE::CADKernel::FBowyerWatsonTriangulator::GetMesh(TArray<int32> & Triangles)
```

AST · строки 417–424

```
419 Вызывает Triangles.Reset(TriangleSet.Num() * 3)
420 Перебор — for (const FTriangle& Triangle : TriangleSet)
422   Вызывает Triangles.Append(Triangle.VertexIndices, 3)
```

<a id="sym-1274377"></a>

## UE::CADKernel::FBowyerWatsonTriangulator::MakeBoundingMesh

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/BowyerWatsonTriangulator.h, строка 453 · function

```
void UE::CADKernel::FBowyerWatsonTriangulator::MakeBoundingMesh()
```

AST · строки 453–472

```
455 Объявляет — FAABB2D VerticesBBox;
456 Перебор — for (const TPair<int32, FVector2d>& Vertex : Vertices)
458   Обновляет VerticesBBox операцией += с Vertex.Value
461 Объявляет — const double DiagonalLength = VerticesBBox.DiagonalLength();
462 Вызывает VerticesBBox.Offset(DiagonalLength)
464 Объявляет — int32 VerticesId = Vertices.Num();
465 Вызывает Vertices.Emplace(VerticesId++, VerticesBBox.GetCorner(3))
466 Вызывает Vertices.Emplace(VerticesId++, VerticesBBox.GetCorner(2))
467 Вызывает Vertices.Emplace(VerticesId++, VerticesBBox.GetCorner(0))
468 Вызывает Vertices.Emplace(VerticesId++, VerticesBBox.GetCorner(1))
470 Вызывает TriangleSet.Emplace(VerticesCount, VerticesCount + 1, VerticesCount + 2, Vertices)
471 Вызывает TriangleSet.Emplace(VerticesCount + 2, VerticesCount + 3, VerticesCount, Vertices)
```

<a id="sym-1274378"></a>

## UE::CADKernel::FBowyerWatsonTriangulator::Init

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/BowyerWatsonTriangulator.h, строка 474 · function

```
void UE::CADKernel::FBowyerWatsonTriangulator::Init()
```

AST · строки 474–483

```
476 Записывает в VerticesCount значение Vertices.Num()
477 Вызывает Vertices.Reserve(VerticesCount + 4)
478 Вызывает TriangleSet.Reserve(VerticesCount)
479 Вызывает SelectedTriangleIndices.Reserve(VerticesCount)
480 Вызывает AdditionalTriangleIndices.Reserve(VerticesCount)
481 Вызывает EdgeVertexIndices.Reserve(4 * VerticesCount)
482 Вызывает EdgeInstanceCount.Reserve(2 * VerticesCount)
```

<a id="sym-1274379"></a>

## UE::CADKernel::FBowyerWatsonTriangulator::FindBoundaryEdgesOfSelectedTriangles

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/BowyerWatsonTriangulator.h, строка 491 · function

```
void UE::CADKernel::FBowyerWatsonTriangulator::FindBoundaryEdgesOfSelectedTriangles(TArray<int32> & BoundaryEdgeVertexIndices)
```

AST · строки 491–519

```
493 Вызывает BoundaryEdgeVertexIndices.Reset(SelectedTriangleIndices.Num() * 6)
494 Перебор — for (int32 TriangleIndex : SelectedTriangleIndices)
496   Объявляет — int32 EndVertex = TriangleSet[TriangleIndex].VertexIndices[2];
497   Цикл — for (int32 Index = 0; Index < 3; Index++)
499     Объявляет — int32 StartVertex = TriangleSet[TriangleIndex].VertexIndices[Index];
500     Объявляет — int32 Endex = 0;
502     Цикл — for (; Endex < BoundaryEdgeVertexIndices.Num(); Endex += 2)
504       Если (BoundaryEdgeVertexIndices[Endex] == EndVertex && BoundaryEdgeVertexIndices[Endex + 1] == StartVertex)
506         Записывает в BoundaryEdgeVertexIndices[Endex] значение -1
507         Записывает в BoundaryEdgeVertexIndices[Endex + 1] значение -1
508         Выходит из ближайшего цикла или switch — break;
511     Если (Endex == BoundaryEdgeVertexIndices.Num())
513       Вызывает BoundaryEdgeVertexIndices.Add(StartVertex)
514       Вызывает BoundaryEdgeVertexIndices.Add(EndVertex)
516     Записывает в EndVertex значение StartVertex
```

<a id="sym-1274380"></a>

## UE::CADKernel::FBowyerWatsonTriangulator::DoSelectedTrianglesFormSinglePartition

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/BowyerWatsonTriangulator.h, строка 521 · function

```
bool UE::CADKernel::FBowyerWatsonTriangulator::DoSelectedTrianglesFormSinglePartition()
```

AST · строки 521–570

```
523 Вызывает FindBoundaryEdgesOfSelectedTriangles(EdgeVertexIndices)
525 Объявляет — int32 StartIndex = -1;
526 Объявляет — int32 LastIndex = -1;
527 Цикл — for (int32 EdgeIndex = 0; EdgeIndex < EdgeVertexIndices.Num(); EdgeIndex += 2)
529   Если (EdgeVertexIndices[EdgeIndex] < 0)
531     Переходит к следующей итерации — continue;
533   Записывает в StartIndex значение EdgeVertexIndices[EdgeIndex]
534   Записывает в LastIndex значение EdgeVertexIndices[EdgeIndex + 1]
535   Записывает в EdgeVertexIndices[EdgeIndex] значение -1
536   Записывает в EdgeVertexIndices[EdgeIndex + 1] значение -1
537   Выходит из ближайшего цикла или switch — break;
540 Объявляет — const int32 IndiceCount = EdgeVertexIndices.Num();
541 Цикл с условием — while (LastIndex != StartIndex)
543   Объявляет — int32 EdgeIndex = 0;
544   Цикл — for (; EdgeIndex < IndiceCount; EdgeIndex += 2)
546     Если (EdgeVertexIndices[EdgeIndex] == LastIndex)
548       Записывает в LastIndex значение EdgeVertexIndices[EdgeIndex + 1]
549       Записывает в EdgeVertexIndices[EdgeIndex] значение -1
550       Записывает в EdgeVertexIndices[EdgeIndex + 1] значение -1
553   Если (EdgeIndex == IndiceCount)
555     Возвращает false
560 Объявляет — bool bAllEdgesAreSelected = true;
561 Цикл — for (int32 EdgeIndex = 0; EdgeIndex < EdgeVertexIndices.Num(); EdgeIndex += 2)
563   Если (EdgeVertexIndices[EdgeIndex] > 0)
565     Возвращает false
569 Возвращает true
```

<a id="sym-1274381"></a>

## UE::CADKernel::FBowyerWatsonTriangulator::DoesTriangleContainingNewVertex

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/BowyerWatsonTriangulator.h, строка 572 · function

```
bool UE::CADKernel::FBowyerWatsonTriangulator::DoesTriangleContainingNewVertex(const FVector2d & NewVertex,int32 CandiadateTriangle)
```

AST · строки 572–585

```
574 Объявляет — const FVector2d& Point0 = Vertices[TriangleSet[CandiadateTriangle].VertexIndices[0]].Value;
575 Объявляет — const FVector2d& Point1 = Vertices[TriangleSet[CandiadateTriangle].VertexIndices[1]].Value;
576 Объявляет — const FVector2d& Point2 = Vertices[TriangleSet[CandiadateTriangle].VertexIndices[2]].Value;
577 Объявляет — double Slope0 = ComputePositiveSlope(Point0, Point1, NewVertex);
578 Объявляет — double Slope1 = ComputePositiveSlope(Point1, Point2, NewVertex);
579 Объявляет — double Slope2 = ComputePositiveSlope(Point2, Point0, NewVertex);
580 Если (Slope0 < Slope::PiSlope && Slope1 < Slope::PiSlope && Slope2 < Slope::PiSlope)
582   Возвращает true
584 Возвращает false
```

<a id="sym-1274382"></a>

## UE::CADKernel::FBowyerWatsonTriangulator::AddTrianglesContainingNewVertexToSelectedTriangles

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/BowyerWatsonTriangulator.h, строка 587 · function

```
void UE::CADKernel::FBowyerWatsonTriangulator::AddTrianglesContainingNewVertexToSelectedTriangles(const FVector2d & NewVertex,TArray<int32> & CandiadateTriangles)
```

AST · строки 587–597

```
589 Перебор — for (int32& TriangleIndex : CandiadateTriangles)
591   Если (DoesTriangleContainingNewVertex(NewVertex, TriangleIndex))
593     Вызывает SelectedTriangleIndices.Add(TriangleIndex)
594     Записывает в TriangleIndex значение -1
```

<a id="sym-1274383"></a>

## UE::CADKernel::FBowyerWatsonTriangulator::AddConnectedTrianglesToSelection

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/BowyerWatsonTriangulator.h, строка 599 · function

```
void UE::CADKernel::FBowyerWatsonTriangulator::AddConnectedTrianglesToSelection(TArray<int32> & CandiadateTriangles)
```

AST · строки 599–659

```
601 Вызывает EdgeVertexIndices.Reset((SelectedTriangleIndices.Num() + CandiadateTriangles.Num()) * 6)
602 Вызывает FindBoundaryEdgesOfSelectedTriangles(EdgeVertexIndices)
604 Объявляет — bool bTriangleHasBeenAdded = true;
605 Цикл с условием — while (bTriangleHasBeenAdded)
607   Записывает в bTriangleHasBeenAdded значение false
608   Перебор — for (int32& TriangleIndex : CandiadateTriangles)
610     Если (TriangleIndex < 0)
612       Переходит к следующей итерации — continue;
615     Объявляет — int32 EndVertex = TriangleSet[TriangleIndex].VertexIndices[2];
617     Объявляет — bool bEdgeIsFound = false;
618     Объявляет — int32 Index = 0;
619     Цикл — for (; Index < 3; Index++)
621       Объявляет — int32 StartVertex = TriangleSet[TriangleIndex].VertexIndices[Index];
623       Цикл — for (int32 Endex = 0; Endex < EdgeVertexIndices.Num(); Endex += 2)
625         Если (EdgeVertexIndices[Endex] == EndVertex && EdgeVertexIndices[Endex + 1] == StartVertex)
627           Записывает в EdgeVertexIndices[Endex] значение -1
628           Записывает в EdgeVertexIndices[Endex + 1] значение -1
629           Записывает в bEdgeIsFound значение true
630           Выходит из ближайшего цикла или switch — break;
633       Если (bEdgeIsFound)
635         Выходит из ближайшего цикла или switch — break;
637       Записывает в EndVertex значение StartVertex
640     Если (bEdgeIsFound)
642       Вызывает SelectedTriangleIndices.Add(TriangleIndex)
643       Записывает в EndVertex значение TriangleSet[TriangleIndex].VertexIndices[2]
644       Цикл — for (int32 Endex = 0; Endex < 3; Endex++)
646         Объявляет — int32 StartVertex = TriangleSet[TriangleIndex].VertexIndices[Endex];
647         Если (Endex != Index)
649           Вызывает EdgeVertexIndices.Add(StartVertex)
650           Вызывает EdgeVertexIndices.Add(EndVertex)
652         Записывает в EndVertex значение StartVertex
654       Записывает в bTriangleHasBeenAdded значение true
655       Записывает в TriangleIndex значение -1
```

<a id="sym-1274384"></a>

## UE::CADKernel::FCycleTriangulator::FCycleTriangulator

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.cpp, строка 16 · function

```
UE::CADKernel::FCycleTriangulator::FCycleTriangulator(FIsoTriangulator & IsoTriangulator,const TArray<FIsoSegment * > & InCycle,const TArray<bool> & InCycleOrientation)
```

AST · строки 16–25

```
17 Инициализирует — : Grid(IsoTriangulator.Grid) , Cycle(InCycle) , CycleOrientation(InCycleOrientation) , InnerToOuterIsoSegmentsIntersectionTool(IsoTriangulator.InnerToOuterIsoSegmentsIntersectionTool) , Mesh(IsoTriangulator.Mesh) , IsoSegmentFactory(IsoTriangulator.IsoSegmentFactory) , CycleIntersectionTool(Grid, IsoTriangulator.Tolerances.GeometricTolerance)
24 Пустое тело функции.
```

<a id="sym-1274385"></a>

## UE::CADKernel::FCycleTriangulator::MeshCycle

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.cpp, строка 27 · function

```
bool UE::CADKernel::FCycleTriangulator::MeshCycle()
```

AST · строки 27–103

```
29 Ветка препроцессора — #ifdef ADD_TRIANGLE_2D
30   Объявляет — static int32 CycleId = 0;
31   Объявляет — F3DDebugSession _(Grid.bDisplay, FString::Printf(TEXT("Mesh cycle %d"), ++CycleId));
32   Если (Grid.bDisplay)
34     Вызывает Grid.DisplayIsoSegments(TEXT("Cycle"), EGridSpace::UniformScaled, Cycle)
35     Вызывает Wait(CycleId == 0)
40 Если (!CanCycleBeMeshed())
42   Возвращает false
45 Объявляет — const double SquareMinSize = FMath::Square(Grid.GetMinElementSize());
47 Вызывает InitializeArrays()
50 Вызывает InitializeCycleForMeshing()
52 Вызывает FillSegmentStack()
54 Цикл с условием — while (true)
56   Цикл — for (int32 Index = 0; Index < SegmentStack.Num(); ++Index)
58     Объявляет — FIsoSegment* Segment = SegmentStack[Index];
59     Если (Segment->HasntTriangle())
61       Переходит к следующей итерации — continue;
64     Если (!Segment->IsDegenerated())
66       Цикл с условием — while (!Segment->HasTriangleOnLeft() && BuildTheBestPolygon(Segment, true))
66         Операция — ;
67       Цикл с условием — while (!Segment->HasTriangleOnRight() && BuildTheBestPolygon(Segment, false))
67         Операция — ;
71     Если (!Segment->HasTriangleOnLeft() || !Segment->HasTriangleOnRight())
73       Вызывает UnmeshedSegment.Emplace(Segment)
77   Если (bFirstRun && UnmeshedSegment.Num())
80     Записывает в SegmentStack значение MoveTemp(UnmeshedSegment)
81     Перебор — for (FIsoSegment* Segment : SegmentStack)
83       Вызывает Segment->ResetDegenerated()
85     Записывает в bFirstRun значение false
86     Переходит к следующей итерации — continue;
88   Выходит из ближайшего цикла или switch — break;
92 Перебор — for (FIsoSegment* Segment : Cycle)
94   Вызывает Segment->ResetHasTriangle()
98 Перебор — for (FIsoSegment* Segment : Cycle)
100   Вызывает Segment->ResetHasTriangle()
102 Возвращает true
```

<a id="sym-1274386"></a>

## UE::CADKernel::FCycleTriangulator::FindTheCycleToMesh

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.cpp, строка 105 · function

```
bool UE::CADKernel::FCycleTriangulator::FindTheCycleToMesh(FIsoSegment * Segment,bool bOrientation,int32 & StartIndexForMinLength)
```

AST · строки 105–190

```
109 Ветка препроцессора — #ifdef DEBUG_FIND_THE_CYCLE_TO_MESH
110   Объявляет — static int32 CycleToMeshIndex = 1;
111   Объявляет — static int32 CycleToMeshIndexToTest = 0;
112   Объявляет — F3DDebugSession A(Grid.bDisplay, FString::Printf(TEXT("Find The Cycle To Mesh %d"), ++CycleToMeshIndex));
114   Если (Grid.bDisplay)
116     Объявляет — F3DDebugSession W(FString::Printf(TEXT("Start Segment")));
117     Вызывает Grid.DisplayIsoSegment(EGridSpace::UniformScaled, *Segment, 1, EVisuProperty::BlueCurve)
121 Объявляет — FIsoNode* PreviousNode = bOrientation ? &Segment->GetFirstNode() : &Segment->GetSecondNode();
122 Объявляет — FIsoNode* EndNode = bOrientation ? &Segment->GetSecondNode() : &Segment->GetFirstNode();
123 Объявляет — FIsoNode* Node = EndNode;
125 Объявляет — const FVector2d* PreviousPoint2D = &PreviousNode->Get2DPoint(EGridSpace::UniformScaled, Grid);
126 Объявляет — const FVector2d* NodePoint2D = &Node->Get2DPoint(EGridSpace::UniformScaled, Grid);
128 Объявляет — double PreviousSlop = ComputeSlope(*NodePoint2D, *PreviousPoint2D);
130 Ветка препроцессора — #ifdef DEBUG_FIND_THE_CYCLE_TO_MESH
131   Объявляет — F3DDebugSession W(Grid.bDisplay, TEXT("Points"));
134 Объявляет — double MinLength = HUGE_VAL;
135 Объявляет — int32 Index = 0;
136 Объявляет — double SquareLengthSum = 0;
137 Цикл — for (FIsoSegment* NextSegment = FindNextSegment(Segment, Node, GetSlopeAtEndNode);; NextSegment = FindNextSegment(NextSegment, Node, GetSlopeAtEndNode))
139   Объявляет — FIsoNode* NextNode = &NextSegment->GetOtherNode(Node);
140   Объявляет — const FVector2d& NextPoint2D = NextNode->Get2DPoint(EGridSpace::UniformScaled, Grid);
142   Объявляет — double NextSlop = ComputeSlope(*NodePoint2D, NextPoint2D);
143   Объявляет — double NodeSlop = TransformIntoPositiveSlope(PreviousSlop - NextSlop);
145   Ветка препроцессора — #ifdef DEBUG_FIND_THE_CYCLE_TO_MESH
146     Если (Grid.bDisplay)
148       Объявляет — F3DDebugSession W((false && CycleToMeshIndex == CycleToMeshIndexToTest), FString::Printf(TEXT("Point %f"), NodeSlop));
149       Вызывает Grid.DisplayIsoSegment(EGridSpace::UniformScaled, *NextSegment, Index, EVisuProperty::YellowCurve)
150       Вызывает Grid.DisplayIsoNode(EGridSpace::UniformScaled, *Node, Index, EVisuProperty::RedPoint)
153   Вызывает SubCycleNodes.Add(Node)
154   Вызывает VertexIndexToSlopes.Emplace(Index, NodeSlop)
155   Объявляет — double Length = NextSegment->Get2DLengthSquare(EGridSpace::UniformScaled, Grid);
156   Обновляет SquareLengthSum операцией += с Length
157   Если (Length < MinLength)
159     Записывает в MinLength значение Length
160     Записывает в StartIndexForMinLength значение Index
163   Записывает в Node значение NextNode
164   Если (Segment == NextSegment)
166     Выходит из ближайшего цикла или switch — break;
169   Записывает в NodePoint2D значение &NextPoint2D
170   Записывает в PreviousSlop значение SwapSlopeOrientation(NextSlop)
171   Операция — Index++
174 Записывает в MeanSquareLength значение SquareLengthSum / Index
176 Ветка препроцессора — #ifdef DEBUG_FIND_THE_CYCLE_TO_MESH
177   Если (Grid.bDisplay && CycleToMeshIndex == CycleToMeshIndexToTest)
179     Вызывает Wait()
183 Записывает в SubCycleNodeCount значение SubCycleNodes.Num()
184 Если (SubCycleNodeCount < 3)
186   Возвращает false
189 Возвращает true
```

<a id="sym-1274387"></a>

## UE::CADKernel::IsCycleInsideCandidate

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.cpp, строка 192 · function

```
bool UE::CADKernel::IsCycleInsideCandidate(const FVector2d & Candidate,const FVector2d & Start,const FVector2d & End,const FVector2d & Next,TFunction<double (double)> ConvertSlope)
```

AST · строки 192–202

```
194 Объявляет — const double StartEndSlop = ComputeSlope(Start, End);
195 Объявляет — const double StartCandidateSlope = ComputeSlope(Start, Candidate);
196 Объявляет — const double StartNextSlope = ComputeSlope(Start, Next);
198 Объявляет — const double NextSlop = ConvertSlope(TransformIntoPositiveSlope(StartCandidateSlope - StartNextSlope));
199 Объявляет — const double NewSlop = ConvertSlope(TransformIntoPositiveSlope(StartCandidateSlope - StartEndSlop));
201 Возвращает (NewSlop > NextSlop)
```

<a id="sym-1274388"></a>

## UE::CADKernel::FCycleTriangulator::ConfirmIntersection

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.cpp, строка 204 · function

```
bool UE::CADKernel::FCycleTriangulator::ConfirmIntersection(const FIsoNode * Start,const FIsoNode * End,const FIsoNode * Candidate,const FIsoSegment * IntersectedSegment) const
```

AST · строки 204–221

```
206 Объявляет — const FIsoSegment* StartCandidateSegment = Start->GetSegmentConnectedTo(Candidate);
207 Объявляет — const FIsoSegment* EndCandidateSegment = End->GetSegmentConnectedTo(Candidate);
208 Если (StartCandidateSegment == IntersectedSegment || EndCandidateSegment == IntersectedSegment)
210   Объявляет — const int32 IntersectionCount = CycleIntersectionTool.CountIntersections(Start, End);
211   Если (IntersectionCount > 1)
213     Возвращает true
216 Иначе
218   Возвращает true
220 Возвращает false
```

<a id="sym-1274389"></a>

## UE::CADKernel::FCycleTriangulator::FindTheBestAcuteTriangle

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.cpp, строка 223 · function

```
bool UE::CADKernel::FCycleTriangulator::FindTheBestAcuteTriangle()
```

AST · строки 223–349

```
225 Объявляет — const double MaxEdgeSquareLength = MeanSquareLength * 4.;
226 Вызывает Algo::Sort(VertexIndexToSlopes, [](const TPair<int, double>& A, const TPair<int, double>& B) {return A.Value < B.Value; })
228 Объявляет — int32 NIndex = 0;
230 Объявляет — int32 Index = -1;
231 Объявляет — FIsoNode* CandidateNode = nullptr;
232 Объявляет — const FVector2d* CandidatePoint = nullptr;
234 Объявляет — int32 StartId = -1;
235 Объявляет — FIsoNode* NewSegmentStart = nullptr;
236 Объявляет — const FVector2d* StartPoint = nullptr;
238 Объявляет — int32 EndId = -1;
239 Объявляет — FIsoNode* NewSegmentEnd = nullptr;
240 Объявляет — const FVector2d* EndPoint = nullptr;
242 Объявляет — const FVector2d* NextPoint;
243 Объявляет — const FVector2d* PrevPoint;
245 Объявляет — TFunction<void()> SetFinalCandidate = [&]() { FirstSideStartIndex = Index; FirstSideEndIndex = StartId; TriangleThirdIndex = EndId; FirstSideStartNode = CandidateNode; FirstSideEndNode = NewSegmentStart; TriangleThirdNode = NewSegmentEnd; };
255 Объявляет — TFunction<void(const int32&)> GetCandidateTriangleNodes = [&](const int32& InIndex) { Index = InIndex; CandidateNode = SubCycleNodes[Index]; CandidatePoint = &CandidateNode->Get2DPoint(EGridSpace::UniformScaled, Grid); StartId = NextIndex(Index); NewSegmentStart = SubCycleNodes[StartId]; StartPoint = &NewSegmentStart->Get2DPoint(EGridSpace::UniformScaled, Grid); EndId = PreviousIndex(Index); NewSegmentEnd = SubCycleNodes[EndId]; EndPoint = &NewSegmentEnd->Get2DPoint(EGridSpace::UniformScaled, Grid); const int32 NextId = NextIndex(StartId); const FIsoNode* NextStart = SubCycleNodes[NextId]; NextPoint = &NextStart->Get2DPoint(EGridSpace::UniformScaled, Grid); const int32 PrevId = PreviousIndex(EndId); const FIsoNode* PrevEnd = SubCycleNodes[PrevId]; PrevPoint = &PrevEnd->Get2DPoint(EGridSpace::UniformScaled, Grid); #ifdef DEBUG_FIND_THE_CYCLE_TO_MESH if (Grid.bDisplay) { static int32 CandidateTriangleIndex = 0; FIsoNode* CandidateNode = SubCycleNodes[Index]; F3DDebugSession W(FString::Printf(TEXT("Candidate Triangle %d"), ++CandidateTriangleIndex)); Grid.DisplayIsoSegment(EGridSpace::UniformScaled, *CandidateNode, *NewSegmentEnd, 0, EVisuProperty::YellowCurve); Grid.DisplayIsoSegment(EGridSpace::UniformScaled, *NewSegmentStart, *CandidateNode, 0, EVisuProperty::YellowCurve); Grid.DisplayIsoSegment(EGridSpace::UniformScaled, *NewSegmentStart, *NewSegmentEnd, 0, EVisuProperty::PurpleCurve); Grid.DisplayIsoNode(EGridSpace::UniformScaled, *NewSegmentStart, 0, EVisuProperty::BluePoint); Grid.DisplayIsoNode(EGridSpace::UniformScaled, *NewSegmentEnd, 0, EVisuProperty::RedPoint); Grid.DisplayIsoSegment(EGridSpace::UniformScaled, *NewSegmentStart, *NextStart, 0, EVisuProperty::RedCurve); Grid.DisplayIsoSegment(EGridSpace::UniformScaled, *NewSegmentEnd, *PrevEnd, 0, EVisuProperty::BlueCurve); if (CandidateTriangleIndex == 0) { Wait(); } } #endif };
300 Объявляет — TFunction<double(double)> TransformIntoClockwise = [](double Value) -> double { return TransformIntoClockwiseSlope(Value); };
305 Объявляет — TFunction<double(double)> TransformIntoCounterClockwise = [](double Value) -> double { return Value; };
311 Объявляет — constexpr double MaxSlopeToBeSelectedWithAcuteCriteria = Slope::QuaterPiSlope;
312 Цикл — for (; NIndex < SubCycleNodeCount; ++NIndex)
314   Объявляет — const TPair<int, double>& Candidate = VertexIndexToSlopes[NIndex];
316   Если (Candidate.Value > MaxSlopeToBeSelectedWithAcuteCriteria)
318     Выходит из ближайшего цикла или switch — break;
321   Вызывает GetCandidateTriangleNodes(Candidate.Key)
323   Если (IsCycleInsideCandidate(*CandidatePoint, *StartPoint, *EndPoint, *NextPoint, TransformIntoCounterClockwise) || IsCycleInsideCandidate(*CandidatePoint, *EndPoint, *StartPoint, *PrevPoint, TransformIntoClockwise))
326     Переходит к следующей итерации — continue;
329   Если (const FIsoSegment* Intersection = CycleIntersectionTool.FindIntersectingSegment(NewSegmentStart, NewSegmentEnd))
331     Если (ConfirmIntersection(NewSegmentStart, NewSegmentEnd, CandidateNode, Intersection))
333       Переходит к следующей итерации — continue;
337   Объявляет — const int32 NewSegmentIntersectionCount = InnerToOuterIsoSegmentsIntersectionTool.CountIntersections(*NewSegmentStart, *NewSegmentEnd);
338   Если (NewSegmentIntersectionCount > IntersectionCountAllowed)
340     Переходит к следующей итерации — continue;
343   Записывает в bAcuteTriangle значение true
344   Вызывает SetFinalCandidate()
345   Возвращает true
348 Возвращает false
```

<a id="sym-1274390"></a>

## UE::CADKernel::FCycleTriangulator::FindTheBestAcuteTriangle::__anona4adfd710102

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.cpp, строка 226 · function

```
UE::CADKernel::FCycleTriangulator::FindTheBestAcuteTriangle::__anona4adfd710102(const TPair<int, double>& A, const TPair<int, double>& B)
```

Лямбда AST · строки 226–226

```
226 Захват лямбды — []
226 Возвращает A.Value < B.Value
```

<a id="sym-1274391"></a>

## UE::CADKernel::FCycleTriangulator::FindTheBestAcuteTriangle::__anona4adfd710202

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.cpp, строка 246 · function

```
UE::CADKernel::FCycleTriangulator::FindTheBestAcuteTriangle::__anona4adfd710202()
```

Лямбда AST · строки 246–253

```
245 Захват лямбды — [&]
247 Записывает в FirstSideStartIndex значение Index
248 Записывает в FirstSideEndIndex значение StartId
249 Записывает в TriangleThirdIndex значение EndId
250 Записывает в FirstSideStartNode значение CandidateNode
251 Записывает в FirstSideEndNode значение NewSegmentStart
252 Записывает в TriangleThirdNode значение NewSegmentEnd
```

<a id="sym-1274392"></a>

## UE::CADKernel::FCycleTriangulator::FindTheBestAcuteTriangle::__anona4adfd710302

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.cpp, строка 256 · function

```
UE::CADKernel::FCycleTriangulator::FindTheBestAcuteTriangle::__anona4adfd710302(const int32& InIndex)
```

Лямбда AST · строки 256–298

```
255 Захват лямбды — [&]
257 Записывает в Index значение InIndex
259 Записывает в CandidateNode значение SubCycleNodes[Index]
260 Записывает в CandidatePoint значение &CandidateNode->Get2DPoint(EGridSpace::UniformScaled, Grid)
262 Записывает в StartId значение NextIndex(Index)
263 Записывает в NewSegmentStart значение SubCycleNodes[StartId]
264 Записывает в StartPoint значение &NewSegmentStart->Get2DPoint(EGridSpace::UniformScaled, Grid)
266 Записывает в EndId значение PreviousIndex(Index)
267 Записывает в NewSegmentEnd значение SubCycleNodes[EndId]
268 Записывает в EndPoint значение &NewSegmentEnd->Get2DPoint(EGridSpace::UniformScaled, Grid)
270 Объявляет — const int32 NextId = NextIndex(StartId);
271 Объявляет — const FIsoNode* NextStart = SubCycleNodes[NextId];
272 Записывает в NextPoint значение &NextStart->Get2DPoint(EGridSpace::UniformScaled, Grid)
274 Объявляет — const int32 PrevId = PreviousIndex(EndId);
275 Объявляет — const FIsoNode* PrevEnd = SubCycleNodes[PrevId];
276 Записывает в PrevPoint значение &PrevEnd->Get2DPoint(EGridSpace::UniformScaled, Grid)
278 Ветка препроцессора — #ifdef DEBUG_FIND_THE_CYCLE_TO_MESH
279   Если (Grid.bDisplay)
281     Объявляет — static int32 CandidateTriangleIndex = 0;
282     Объявляет — FIsoNode* CandidateNode = SubCycleNodes[Index];
283     Объявляет — F3DDebugSession W(FString::Printf(TEXT("Candidate Triangle %d"), ++CandidateTriangleIndex));
284     Вызывает Grid.DisplayIsoSegment(EGridSpace::UniformScaled, *CandidateNode, *NewSegmentEnd, 0, EVisuProperty::YellowCurve)
285     Вызывает Grid.DisplayIsoSegment(EGridSpace::UniformScaled, *NewSegmentStart, *CandidateNode, 0, EVisuProperty::YellowCurve)
286     Вызывает Grid.DisplayIsoSegment(EGridSpace::UniformScaled, *NewSegmentStart, *NewSegmentEnd, 0, EVisuProperty::PurpleCurve)
287     Вызывает Grid.DisplayIsoNode(EGridSpace::UniformScaled, *NewSegmentStart, 0, EVisuProperty::BluePoint)
288     Вызывает Grid.DisplayIsoNode(EGridSpace::UniformScaled, *NewSegmentEnd, 0, EVisuProperty::RedPoint)
290     Вызывает Grid.DisplayIsoSegment(EGridSpace::UniformScaled, *NewSegmentStart, *NextStart, 0, EVisuProperty::RedCurve)
291     Вызывает Grid.DisplayIsoSegment(EGridSpace::UniformScaled, *NewSegmentEnd, *PrevEnd, 0, EVisuProperty::BlueCurve)
292     Если (CandidateTriangleIndex == 0)
294       Вызывает Wait()
```

<a id="sym-1274393"></a>

## UE::CADKernel::FCycleTriangulator::FindTheBestAcuteTriangle::__anona4adfd710402

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.cpp, строка 301 · function

```
double UE::CADKernel::FCycleTriangulator::FindTheBestAcuteTriangle::__anona4adfd710402(double Value)
```

Лямбда AST · строки 301–303

```
300 Захват лямбды — []
302 Возвращает TransformIntoClockwiseSlope(Value)
```

<a id="sym-1274394"></a>

## UE::CADKernel::FCycleTriangulator::FindTheBestAcuteTriangle::__anona4adfd710502

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.cpp, строка 306 · function

```
double UE::CADKernel::FCycleTriangulator::FindTheBestAcuteTriangle::__anona4adfd710502(double Value)
```

Лямбда AST · строки 306–308

```
305 Захват лямбды — []
307 Возвращает Value
```

<a id="sym-1274395"></a>

## UE::CADKernel::FCycleTriangulator::FindCandidateNodes

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.cpp, строка 352 · function

```
bool UE::CADKernel::FCycleTriangulator::FindCandidateNodes(int32 StartIndex)
```

AST · строки 352–461

```
354 Записывает в FirstSideStartIndex значение StartIndex
355 Записывает в FirstSideEndIndex значение NextIndex(StartIndex)
357 Записывает в FirstSideStartNode значение SubCycleNodes[FirstSideStartIndex]
358 Записывает в FirstSideEndNode значение SubCycleNodes[FirstSideEndIndex]
360 Объявляет — const FVector2d& StartPoint2D = FirstSideStartNode->Get2DPoint(EGridSpace::UniformScaled, Grid);
361 Объявляет — const FVector2d& EndPoint2D = FirstSideEndNode->Get2DPoint(EGridSpace::UniformScaled, Grid);
364 Объявляет — double StartReferenceSlope = ComputePositiveSlope(StartPoint2D, EndPoint2D, 0);
365 Объявляет — double EndReferenceSlope = SwapSlopeOrientation(StartReferenceSlope);
367 Цикл — for (int32 Index = NextIndex(FirstSideEndIndex); ; Index = NextIndex(Index))
369   Если (Index == FirstSideStartIndex)
371     Выходит из ближайшего цикла или switch — break;
374   Объявляет — FIsoNode* Node = SubCycleNodes[Index];
376   Объявляет — const FVector2d& NodePoint2D = Node->Get2DPoint(EGridSpace::UniformScaled, Grid);
377   Объявляет — double SlopeAtStartNode = GetSlopeAtStartNode(StartPoint2D, NodePoint2D, StartReferenceSlope);
378   Объявляет — double SlopeAtEndNode = GetSlopeAtEndNode(EndPoint2D, NodePoint2D, EndReferenceSlope);
380   Вызывает CandidateNodes.Emplace(Node, SlopeAtStartNode, SlopeAtEndNode, Index)
383 Если (CandidateNodes.IsEmpty())
385   Возвращает false
388 Ветка препроцессора — #ifdef DEBUG_FIND_CANDIDATE_NODES
389   Объявляет — F3DDebugSession A(Grid.bDisplay, TEXT("Find Candidate Nodes"));
390   Если (Grid.bDisplay)
392     Объявляет — F3DDebugSession A(Grid.bDisplay, TEXT("StartSeg"));
393     Вызывает Grid.DisplayIsoSegment(EGridSpace::UniformScaled, *FirstSideStartNode, *FirstSideEndNode, 0, EVisuProperty::YellowCurve)
394     Вызывает Grid.DisplayIsoNode(EGridSpace::UniformScaled, *FirstSideStartNode, 0, EVisuProperty::BluePoint)
395     Вызывает Grid.DisplayIsoNode(EGridSpace::UniformScaled, *FirstSideEndNode, 0, EVisuProperty::RedPoint)
399 Объявляет — constexpr double MaxSlope = Slope::PiSlope - Slope::OneDegree;
400 Объявляет — const double StartMaxSlope = FMath::Min(CandidateNodes.Last().SlopeAtStartNode, MaxSlope);
401 Объявляет — const double EndMaxSlope = FMath::Min(CandidateNodes[0].SlopeAtEndNode, MaxSlope);
403 Если (CandidateNodes.Last().SlopeAtStartNode - Slope::Epsilon < StartMaxSlope && CandidateNodes.Last().SlopeAtEndNode < EndMaxSlope)
405   Записывает в CandidateNodes.Last().bIsValid значение true
406   Записывает в ExtremityCandidateNodes[0] значение &CandidateNodes.Last()
408 Если (CandidateNodes[0].SlopeAtEndNode - Slope::Epsilon < EndMaxSlope && CandidateNodes[0].SlopeAtStartNode < StartMaxSlope)
410   Записывает в CandidateNodes[0].bIsValid значение true
411   Записывает в ExtremityCandidateNodes[1] значение &CandidateNodes[0]
414 Ветка препроцессора — #ifdef DEBUG_FIND_CANDIDATE_NODES
415   Если (Grid.bDisplay)
417     Объявляет — F3DDebugSession A(Grid.bDisplay, TEXT("Start End Points"));
418     Вызывает Grid.DisplayIsoNode(EGridSpace::UniformScaled, *CandidateNodes.Last().Node, 0, EVisuProperty::RedPoint)
419     Вызывает Grid.DisplayIsoNode(EGridSpace::UniformScaled, *CandidateNodes[0].Node, 0, EVisuProperty::BluePoint)
423 Перебор — for (FCandidateNode& CNode : CandidateNodes)
425   Если (CNode.bIsValid)
427     Переходит к следующей итерации — continue;
430   Объявляет — FIsoNode* Node = CNode.Node;
431   Объявляет — const double SlopeAtStartNode = CNode.SlopeAtStartNode;
432   Объявляет — const double SlopeAtEndNode = CNode.SlopeAtEndNode;
434   Если (SlopeAtStartNode > StartMaxSlope)
436     Переходит к следующей итерации — continue;
439   Если (SlopeAtEndNode > EndMaxSlope)
441     Переходит к следующей итерации — continue;
444   Записывает в CNode.bIsValid значение true
447 Ветка препроцессора — #ifdef DEBUG_FIND_CANDIDATE_NODES
448   Если (Grid.bDisplay)
450     Объявляет — F3DDebugSession A(Grid.bDisplay, TEXT("Points"));
451     Перебор — for (FCandidateNode& CNode : CandidateNodes)
454       Вызывает Grid.DisplayIsoNode(EGridSpace::UniformScaled, *CNode.Node, 0, CNode.bIsValid ? EVisuProperty::BluePoint : EVisuProperty::PinkPoint)
456     Вызывает Wait(false)
460 Возвращает true
```

<a id="sym-1274396"></a>

## UE::CADKernel::FCycleTriangulator::FindTheBestCandidateNode

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.cpp, строка 463 · function

```
bool UE::CADKernel::FCycleTriangulator::FindTheBestCandidateNode()
```

AST · строки 463–750

```
465 Объявляет — constexpr double MinSlopeToNotBeAligned = Slope::Epsilon;
467 Объявляет — double MinCriteria = HUGE_VALUE;
468 Объявляет — double CandidateSlopeAtStartNode = Slope::PiSlope - MinSlopeToNotBeAligned;
469 Объявляет — double CandidateSlopeAtEndNode = Slope::PiSlope - MinSlopeToNotBeAligned;
470 Объявляет — FCandidateNode* CandidateNode = nullptr;
471 Объявляет — double CandidateEndSquareDistance = HUGE_VALUE;
472 Объявляет — double CandidateStartSquareDistance = HUGE_VALUE;
473 Объявляет — bool bIsDegeneratedDueSlope = false;
474 Объявляет — bool bIsDegeneratedDueToLength = false;
475 Объявляет — int32 CandidateIntersectionCount = 0;
477 Объявляет — const FVector2d& StartPoint2D = FirstSideStartNode->Get2DPoint(EGridSpace::UniformScaled, Grid);
478 Объявляет — const FVector2d& EndPoint2D = FirstSideEndNode->Get2DPoint(EGridSpace::UniformScaled, Grid);
479 Объявляет — double NewSegmentSquareLength2500 = FVector2d::DistSquared(StartPoint2D, EndPoint2D) * 2500;
481 Ветка препроцессора — #ifdef DEBUG_FIND_THE_BEST_CANDIDATE_NODE
482   Объявляет — static int32 BestCandidateNode = 0;
483   Объявляет — static int32 BestCandidateNodeTarget = 100000;
484   Операция — ++BestCandidateNode
485   Если (Grid.bDisplay && BestCandidateNode >= BestCandidateNodeTarget)
487     Объявляет — F3DDebugSession _(FString::Printf(TEXT("Start Segment %d"), BestCandidateNode));
488     Вызывает Grid.DisplayIsoSegment(EGridSpace::UniformScaled, *FirstSideStartNode, *FirstSideEndNode, 1, EVisuProperty::RedCurve)
489     Вызывает Wait(false)
493 Объявляет — TFunction<bool(const double, const double)> IsDegeneratedDueToSlope = [](const double SlopeAtStartNode, const double SlopeAtEndNode) -> bool { // check if the angle of the candidate triangle are not degenerated double MinSlope; double MaxSlope; FMath::GetMinMax(SlopeAtStartNode, SlopeAtEndNode, MinSlope, MaxSlope); constexpr double PiMinus5 = Slope::PiSlope - Slope::FiveDegree; return MinSlope < Slope::FiveDegree&& MaxSlope > PiMinus5; };
503 Объявляет — TFunction<bool(const double, const double)> IsDegeneratedDueToLength = [&NewSegmentSquareLength2500](const double CandidateEndSquareDistance, const double CandidateStartSquareDistance) { // check if the length of the sides are not disproportionate min side minus than 50 times max length const double MinSquareLenth = FMath::Min(CandidateEndSquareDistance, CandidateStartSquareDistance); return NewSegmentSquareLength2500 < MinSquareLenth; };
510 Объявляет — const bool bCheckIntersectionWithIso = true;
511 Записывает в IntersectionCountAllowed значение InnerToOuterIsoSegmentsIntersectionTool.CountIntersections(*FirstSideStartNode, *FirstSideEndNode)
513 Перебор — for (FNodeIntersectionCount& NodeIntersection : NodeToIntersection)
515   Если (NodeIntersection.Value > IntersectionCountAllowed)
517     Если (CandidateNode)
520       Записывает в bIsDegeneratedDueSlope значение IsDegeneratedDueToSlope(CandidateSlopeAtStartNode, CandidateSlopeAtEndNode)
521       Записывает в bIsDegeneratedDueToLength значение IsDegeneratedDueToLength(CandidateEndSquareDistance, CandidateStartSquareDistance)
522       Объявляет — const bool bIsDegenerated = bIsDegeneratedDueSlope || bIsDegeneratedDueToLength;
524       Если (!bIsDegenerated)
526         Выходит из ближайшего цикла или switch — break;
529     Записывает в IntersectionCountAllowed значение NodeIntersection.Value
532   Объявляет — FCandidateNode* CNode = NodeIntersection.Key;
533   Объявляет — FIsoNode* Node = CNode->Node;
535   Объявляет — const FVector2d& NodePoint2D = Node->Get2DPoint(EGridSpace::UniformScaled, Grid);
537   Объявляет — double PointCriteria = IsoTriangulatorImpl::IsoscelesCriteriaMax(StartPoint2D, EndPoint2D, NodePoint2D);
539   Ветка препроцессора — #ifdef DEBUG_FIND_THE_BEST_CANDIDATE_NODE
540     Если (Grid.bDisplay && BestCandidateNode >= BestCandidateNodeTarget)
542       Объявляет — F3DDebugSession _(TEXT("Candidate triangle"));
543       Вызывает Grid.DisplayIsoSegment(EGridSpace::UniformScaled, *FirstSideStartNode, *Node, 1, EVisuProperty::RedCurve)
544       Вызывает Grid.DisplayIsoSegment(EGridSpace::UniformScaled, *FirstSideEndNode, *Node, 2, EVisuProperty::RedCurve)
545       Вызывает Wait()
549   Объявляет — double CEndSquareDistance = FVector2d::DistSquared(StartPoint2D, NodePoint2D);
550   Объявляет — double CStartSquareDistance = FVector2d::DistSquared(EndPoint2D, NodePoint2D);
553   Если (bIsDegeneratedDueToLength && IsDegeneratedDueToLength(CEndSquareDistance, CStartSquareDistance))
555     Переходит к следующей итерации — continue;
559   Если (bIsDegeneratedDueSlope && IsDegeneratedDueToSlope(CNode->SlopeAtStartNode, CNode->SlopeAtEndNode))
561     Переходит к следующей итерации — continue;
567   Объявляет — const bool bIsInsideCandidate = (CNode->SlopeAtStartNode - CandidateSlopeAtStartNode) < Slope::OneDegree && (CNode->SlopeAtEndNode - CandidateSlopeAtEndNode) < Slope::OneDegree && CandidateEndSquareDistance > CEndSquareDistance && CandidateStartSquareDistance > CStartSquareDistance;
573   Объявляет — const bool bIsBetterCandidate = (PointCriteria < MinCriteria) && ((CNode->SlopeAtStartNode > CandidateSlopeAtStartNode) ^ (CNode->SlopeAtEndNode > CandidateSlopeAtEndNode));
575   Если (bIsInsideCandidate || bIsBetterCandidate)
580     Объявляет — const FIsoSegment* StartSegment = FirstSideStartNode->GetSegmentConnectedTo(Node);
581     Если (!StartSegment)
583       Если (const FIsoSegment* Intersection = CycleIntersectionTool.FindIntersectingSegment(FirstSideStartNode, Node))
585         Если (ConfirmIntersection(FirstSideStartNode, Node, FirstSideEndNode, Intersection))
587           Переходит к следующей итерации — continue;
594     Объявляет — const FIsoSegment* EndSegment = FirstSideEndNode->GetSegmentConnectedTo(Node);
595     Если (!EndSegment)
597       Если (const FIsoSegment* Intersection = CycleIntersectionTool.FindIntersectingSegment(FirstSideEndNode, Node))
599         Если (ConfirmIntersection(FirstSideEndNode, Node, FirstSideStartNode, EndSegment))
601           Переходит к следующей итерации — continue;
607     Записывает в MinCriteria значение PointCriteria
608     Записывает в CandidateNode значение CNode
609     Записывает в CandidateSlopeAtStartNode значение CNode->SlopeAtStartNode
610     Записывает в CandidateSlopeAtEndNode значение CNode->SlopeAtEndNode
611     Записывает в CandidateEndSquareDistance значение CEndSquareDistance
612     Записывает в CandidateStartSquareDistance значение CStartSquareDistance
613     Записывает в CandidateIntersectionCount значение NodeIntersection.Value
617 Если (!CandidateNode)
619   Возвращает false
622 Ветка препроцессора — #ifdef DEBUG_FIND_THE_BEST_CANDIDATE_NODE
623   Объявляет — static int32 TriangleIndex2 = 0;
624   Если (Grid.bDisplay && CandidateNode)
626     Объявляет — FIsoNode* Node = CandidateNode->Node;
627     Объявляет — F3DDebugSession _(FString::Printf(TEXT("Selected triangle %d"), ++TriangleIndex2));
628     Вызывает Grid.DisplayIsoSegment(EGridSpace::UniformScaled, *FirstSideStartNode, *Node, 1, EVisuProperty::BlueCurve)
629     Вызывает Grid.DisplayIsoSegment(EGridSpace::UniformScaled, *FirstSideEndNode, *Node, 2, EVisuProperty::BlueCurve)
630     Вызывает Wait(false)
634 Ветка препроцессора — #ifdef DEBUG_OPIMIZE_FIND_BEST_CANDIDATE
635   Объявляет — TFunction<void() > DisplayContext = [&]() { if (Grid.bDisplay) { F3DDebugSession A(TEXT("Opimizer")); if (Grid.bDisplay) { F3DDebugSession B(TEXT("StartSeg")); Grid.DisplayIsoSegment(EGridSpace::UniformScaled, *FirstSideStartNode, *FirstSideEndNode, 0, EVisuProperty::YellowCurve); } { F3DDebugSession C(TEXT("Points")); for (FCandidateNode& CNode : CandidateNodes) { Grid.DisplayIsoNode(EGridSpace::UniformScaled, *CNode.Node, 0, CNode.bIsValid ? EVisuProperty::BluePoint : EVisuProperty::PinkPoint); } } { F3DDebugSession _(FString::Printf(TEXT("Selected triangle %d"), ++TriangleIndex2)); FIsoNode* Node = CandidateNode->Node; Grid.DisplayIsoSegment(EGridSpace::UniformScaled, *FirstSideStartNode, *Node, 1, EVisuProperty::BlueCurve); Grid.DisplayIsoSegment(EGridSpace::UniformScaled, *FirstSideEndNode, *Node, 2, EVisuProperty::BlueCurve); } } };
664 Объявляет — TFunction<void(FCandidateNode*, const double, const FVector2d&, double, double) > CompareCandidateAtSegmentNode = [&CandidateNode, &Grid = Grid](FCandidateNode* NewCandidate, const double CloseLimit, const FVector2d& SegmentPoint2D, double CandidateToSegmentSquareDistance, double SlopeDiffAtSegmentExtremity) { const FVector2d& NodePoint2D = NewCandidate->Node->Get2DPoint(EGridSpace::UniformScaled, Grid); const double CFirstSquareDistance = FVector2d::DistSquared(SegmentPoint2D, NodePoint2D) * 2.; if (SlopeDiffAtSegmentExtremity < CloseLimit && CFirstSquareDistance < CandidateToSegmentSquareDistance) { CandidateNode = NewCandidate; } };
676 Если (ExtremityCandidateNodes[0] != CandidateNode && ExtremityCandidateNodes[1] != CandidateNode)
678   Объявляет — const int32 NewCandidateIntersectionCountAllowed = FMath::Max(CandidateIntersectionCount - 1, 0);
679   Если (ExtremityCandidateNodes[0] && ExtremityCandidateNodes[1])
681     Объявляет — const double SlopeDiffAtStart = ExtremityCandidateNodes[0]->SlopeAtStartNode - CandidateNode->SlopeAtStartNode;
682     Объявляет — const double SlopeDiffAtEnd = ExtremityCandidateNodes[1]->SlopeAtEndNode - CandidateNode->SlopeAtEndNode;
684     Если (SlopeDiffAtStart < SlopeDiffAtEnd)
686       Объявляет — const FNodeIntersectionCount* ExtremityIntersectionCount = NodeToIntersection.FindByPredicate([Extremity = ExtremityCandidateNodes[0]](const FNodeIntersectionCount& Node) { return Node.Key == Extremity; });
687       Если (NewCandidateIntersectionCountAllowed >= ExtremityIntersectionCount->Value)
689         Вызывает CompareCandidateAtSegmentNode(ExtremityCandidateNodes[0], ExtremityCandidateNodes[0]->SlopeAtStartNode * AThird, StartPoint2D, CandidateStartSquareDistance, SlopeDiffAtStart)
692     Иначе
694       Объявляет — const FNodeIntersectionCount* ExtremityIntersectionCount = NodeToIntersection.FindByPredicate([Extremity = ExtremityCandidateNodes[1]](const FNodeIntersectionCount& Node) { return Node.Key == Extremity; });
695       Если (NewCandidateIntersectionCountAllowed >= ExtremityIntersectionCount->Value)
697         Вызывает CompareCandidateAtSegmentNode(ExtremityCandidateNodes[1], ExtremityCandidateNodes[1]->SlopeAtEndNode * AThird, EndPoint2D, CandidateEndSquareDistance, SlopeDiffAtEnd)
701   Иначе
701     Если (ExtremityCandidateNodes[0])
703       Объявляет — const FNodeIntersectionCount* ExtremityIntersectionCount = NodeToIntersection.FindByPredicate([Extremity = ExtremityCandidateNodes[0]](const FNodeIntersectionCount& Node) { return Node.Key == Extremity; });
704       Если (NewCandidateIntersectionCountAllowed >= ExtremityIntersectionCount->Value)
706         Объявляет — const double SlopeDiffAtStart = ExtremityCandidateNodes[0]->SlopeAtStartNode - CandidateNode->SlopeAtStartNode;
707         Если (SlopeDiffAtStart < Slope::FifteenDegree)
709           Вызывает CompareCandidateAtSegmentNode(ExtremityCandidateNodes[0], ExtremityCandidateNodes[0]->SlopeAtStartNode * AThird, StartPoint2D, CandidateStartSquareDistance, SlopeDiffAtStart)
713     Иначе
713       Если (ExtremityCandidateNodes[1])
716         Объявляет — const FNodeIntersectionCount* ExtremityIntersectionCount = NodeToIntersection.FindByPredicate([Extremity = ExtremityCandidateNodes[1]](const FNodeIntersectionCount& Node) { return Node.Key == Extremity; });
717         Если (NewCandidateIntersectionCountAllowed >= ExtremityIntersectionCount->Value)
719           Объявляет — const double SlopeDiffAtEnd = ExtremityCandidateNodes[1]->SlopeAtEndNode - CandidateNode->SlopeAtEndNode;
720           Если (SlopeDiffAtEnd < Slope::FifteenDegree)
722             Вызывает CompareCandidateAtSegmentNode(ExtremityCandidateNodes[1], ExtremityCandidateNodes[1]->SlopeAtEndNode * AThird, EndPoint2D, CandidateEndSquareDistance, SlopeDiffAtEnd)
728 Ветка препроцессора — #ifdef DEBUG_FIND_THE_BEST_CANDIDATE_NODE
729   Объявляет — static int32 TriangleIndex = 0;
730   Если (Grid.bDisplay && CandidateNode)
732     Объявляет — FIsoNode* Node = CandidateNode->Node;
733     Объявляет — F3DDebugSession _(FString::Printf(TEXT("Selected triangle %d"), ++TriangleIndex));
734     Вызывает Grid.DisplayIsoSegment(EGridSpace::UniformScaled, *FirstSideStartNode, *Node, 1, EVisuProperty::YellowCurve)
735     Вызывает Grid.DisplayIsoSegment(EGridSpace::UniformScaled, *FirstSideEndNode, *Node, 2, EVisuProperty::YellowCurve)
736     Если (TriangleIndex > 1000)
738       Вызывает Wait()
743 Если (CandidateNode)
745   Записывает в TriangleThirdIndex значение CandidateNode->Index
746   Записывает в TriangleThirdNode значение CandidateNode->Node
747   Возвращает true
749 Возвращает false
```

<a id="sym-1274397"></a>

## UE::CADKernel::FCycleTriangulator::FindTheBestCandidateNode::__anona4adfd710602

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.cpp, строка 494 · function

```
bool UE::CADKernel::FCycleTriangulator::FindTheBestCandidateNode::__anona4adfd710602(const double SlopeAtStartNode, const double SlopeAtEndNode)
```

Лямбда AST · строки 494–501

```
493 Захват лямбды — []
496 Объявляет — double MinSlope;
497 Объявляет — double MaxSlope;
498 Вызывает FMath::GetMinMax(SlopeAtStartNode, SlopeAtEndNode, MinSlope, MaxSlope)
499 Объявляет — constexpr double PiMinus5 = Slope::PiSlope - Slope::FiveDegree;
500 Возвращает MinSlope < Slope::FiveDegree&& MaxSlope > PiMinus5
```

<a id="sym-1274398"></a>

## UE::CADKernel::FCycleTriangulator::FindTheBestCandidateNode::__anona4adfd710702

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.cpp, строка 504 · function

```
UE::CADKernel::FCycleTriangulator::FindTheBestCandidateNode::__anona4adfd710702(const double CandidateEndSquareDistance, const double CandidateStartSquareDistance)
```

Лямбда AST · строки 504–508

```
503 Захват лямбды — [&NewSegmentSquareLength2500]
506 Объявляет — const double MinSquareLenth = FMath::Min(CandidateEndSquareDistance, CandidateStartSquareDistance);
507 Возвращает NewSegmentSquareLength2500 < MinSquareLenth
```

<a id="sym-1274399"></a>

## UE::CADKernel::FCycleTriangulator::FindTheBestCandidateNode::__anona4adfd710802

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.cpp, строка 636 · function

```
UE::CADKernel::FCycleTriangulator::FindTheBestCandidateNode::__anona4adfd710802()
```

Лямбда AST · строки 636–661

```
635 Захват лямбды — [&]
637 Если (Grid.bDisplay)
639   Объявляет — F3DDebugSession A(TEXT("Opimizer"));
640   Если (Grid.bDisplay)
642     Объявляет — F3DDebugSession B(TEXT("StartSeg"));
643     Вызывает Grid.DisplayIsoSegment(EGridSpace::UniformScaled, *FirstSideStartNode, *FirstSideEndNode, 0, EVisuProperty::YellowCurve)
647   Объявляет — F3DDebugSession C(TEXT("Points"));
648   Перебор — for (FCandidateNode& CNode : CandidateNodes)
650     Вызывает Grid.DisplayIsoNode(EGridSpace::UniformScaled, *CNode.Node, 0, CNode.bIsValid ? EVisuProperty::BluePoint : EVisuProperty::PinkPoint)
655   Объявляет — F3DDebugSession _(FString::Printf(TEXT("Selected triangle %d"), ++TriangleIndex2));
656   Объявляет — FIsoNode* Node = CandidateNode->Node;
657   Вызывает Grid.DisplayIsoSegment(EGridSpace::UniformScaled, *FirstSideStartNode, *Node, 1, EVisuProperty::BlueCurve)
658   Вызывает Grid.DisplayIsoSegment(EGridSpace::UniformScaled, *FirstSideEndNode, *Node, 2, EVisuProperty::BlueCurve)
```

<a id="sym-1274400"></a>

## UE::CADKernel::FCycleTriangulator::FindTheBestCandidateNode::__anona4adfd710902

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.cpp, строка 665 · function

```
UE::CADKernel::FCycleTriangulator::FindTheBestCandidateNode::__anona4adfd710902(FCandidateNode* NewCandidate, const double CloseLimit, const FVector2d& SegmentPoint2D, double CandidateToSegmentSquareDistance, double SlopeDiffAtSegmentExtremity)
```

Лямбда AST · строки 665–673

```
664 Захват лямбды — [&CandidateNode, &Grid = Grid]
666 Объявляет — const FVector2d& NodePoint2D = NewCandidate->Node->Get2DPoint(EGridSpace::UniformScaled, Grid);
667 Объявляет — const double CFirstSquareDistance = FVector2d::DistSquared(SegmentPoint2D, NodePoint2D) * 2.;
669 Если (SlopeDiffAtSegmentExtremity < CloseLimit && CFirstSquareDistance < CandidateToSegmentSquareDistance)
671   Записывает в CandidateNode значение NewCandidate
```

<a id="sym-1274401"></a>

## UE::CADKernel::FCycleTriangulator::FindTheBestCandidateNode::__anona4adfd710a02

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.cpp, строка 686 · function

```
UE::CADKernel::FCycleTriangulator::FindTheBestCandidateNode::__anona4adfd710a02(const FNodeIntersectionCount& Node)
```

Лямбда AST · строки 686–686

```
686 Захват лямбды — [Extremity = ExtremityCandidateNodes[0]]
686 Возвращает Node.Key == Extremity
```

<a id="sym-1274402"></a>

## UE::CADKernel::FCycleTriangulator::FindTheBestCandidateNode::__anona4adfd710b02

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.cpp, строка 694 · function

```
UE::CADKernel::FCycleTriangulator::FindTheBestCandidateNode::__anona4adfd710b02(const FNodeIntersectionCount& Node)
```

Лямбда AST · строки 694–694

```
694 Захват лямбды — [Extremity = ExtremityCandidateNodes[1]]
694 Возвращает Node.Key == Extremity
```

<a id="sym-1274403"></a>

## UE::CADKernel::FCycleTriangulator::FindTheBestCandidateNode::__anona4adfd710c02

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.cpp, строка 703 · function

```
UE::CADKernel::FCycleTriangulator::FindTheBestCandidateNode::__anona4adfd710c02(const FNodeIntersectionCount& Node)
```

Лямбда AST · строки 703–703

```
703 Захват лямбды — [Extremity = ExtremityCandidateNodes[0]]
703 Возвращает Node.Key == Extremity
```

<a id="sym-1274404"></a>

## UE::CADKernel::FCycleTriangulator::FindTheBestCandidateNode::__anona4adfd710d02

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.cpp, строка 716 · function

```
UE::CADKernel::FCycleTriangulator::FindTheBestCandidateNode::__anona4adfd710d02(const FNodeIntersectionCount& Node)
```

Лямбда AST · строки 716–716

```
716 Захват лямбды — [Extremity = ExtremityCandidateNodes[1]]
716 Возвращает Node.Key == Extremity
```

<a id="sym-1274405"></a>

## UE::CADKernel::FCycleTriangulator::ValidateAddNodesAccordingSlopeWithSide

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.cpp, строка 752 · function

```
void UE::CADKernel::FCycleTriangulator::ValidateAddNodesAccordingSlopeWithSide(FAdditionalIso & Side)
```

AST · строки 752–808

```
754 Объявляет — constexpr double TooSmallSlope = Slope::FiveDegree;
756 Объявляет — const FVector2d& StartPoint = Side.StartNode->Get2DPoint(EGridSpace::UniformScaled, Grid);
757 Объявляет — const FVector2d& EndPoint = Side.EndNode->Get2DPoint(EGridSpace::UniformScaled, Grid);
758 Объявляет — const double SlopeStartEnd = ComputeSlope(StartPoint, EndPoint);
760 Цикл — for (int32 Index = 0; Index < 2; ++Index)
762   Объявляет — const FIsoNode* Candidate = Side.Nodes[Index];
763   Если (!Candidate)
765     Переходит к следующей итерации — continue;
767   Объявляет — const FVector2d& CandidatePoint = Candidate->Get2DPoint(EGridSpace::UniformScaled, Grid);
768   Объявляет — const double SlopeStartCandidate = ComputeSlope(StartPoint, CandidatePoint);
769   Объявляет — const double SlopeEndCandidate = ComputeSlope(EndPoint, CandidatePoint);
771   Объявляет — double SlopeAtStart = TransformIntoOrientedSlope(SlopeStartEnd - SlopeStartCandidate);
772   Объявляет — double SlopeAtEnd = TransformIntoOrientedSlope(SlopeEndCandidate - SwapSlopeOrientation(SlopeStartEnd));
774   Если (SlopeAtStart < Slope::NullSlope)
776     Записывает в SlopeAtStart значение Slope::PiSlope
777     Записывает в Side.bForceNodes значение false
780   Если (SlopeAtEnd < Slope::NullSlope)
782     Записывает в SlopeAtEnd значение Slope::PiSlope
783     Записывает в Side.bForceNodes значение false
786   Ветка препроцессора — #ifdef DEBUG_COMPUTE_SLOTE_CRITERION
787     Если (Grid.bDisplay)
789       Объявляет — F3DDebugSession _(FString::Printf(TEXT("Slope %f"), SlopeAtStart));
790       Вызывает Grid.DisplayIsoSegment(EGridSpace::UniformScaled, *Side.StartNode, *Candidate, 1, EVisuProperty::BlueCurve)
792     Если (Grid.bDisplay)
794       Объявляет — F3DDebugSession _(FString::Printf(TEXT("Slope %f"), SlopeAtEnd));
795       Вызывает Grid.DisplayIsoSegment(EGridSpace::UniformScaled, *Side.EndNode, *Candidate, 1, EVisuProperty::BlueCurve)
800   Объявляет — const double MaxSlope = FMath::Max(SlopeAtEnd, SlopeAtStart);
801   Объявляет — const double SlopeCriterion = MaxSlope > Slope::HalfPiSlope ? Slope::PiSlope : FMath::Min(SlopeAtEnd, SlopeAtStart);
802   Если (!Side.bForceNodes && SlopeCriterion > TooSmallSlope)
804     Записывает в Side.NodeIndices[Index] значение -1
805     Записывает в Side.Nodes[Index] значение nullptr
```

<a id="sym-1274406"></a>

## UE::CADKernel::FCycleTriangulator::SelectFinalNodes

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.cpp, строка 810 · function

```
void UE::CADKernel::FCycleTriangulator::SelectFinalNodes(FAdditionalIso & Side1,FAdditionalIso & Side2)
```

AST · строки 810–895

```
814 Вызывает Side1.RemoveCandidateIfPresent(Side2.EndNode)
815 Вызывает Side2.RemoveCandidateIfPresent(Side1.StartNode)
818 Если (!Side1.bForceNodes && !Side2.bForceNodes)
820   Объявляет — const int32 Side1Count = Side1.CandidateNodeCount();
821   Объявляет — const int32 Side2Count = Side2.CandidateNodeCount();
822   Объявляет — int32 CandidateCount = Side1Count + Side2Count;
823   Если (CandidateCount > 2)
825     Вызывает ComputeSideCandidateEquilateralCriteria(Side1)
826     Вызывает ComputeSideCandidateEquilateralCriteria(Side2)
827     Объявляет — double Criteria[4] = { Slope::NullSlope, Slope::NullSlope, Slope::NullSlope, Slope::NullSlope };
828     Записывает в Criteria[0] значение Side1.EquilateralCriteria[0]
829     Записывает в Criteria[1] значение Side1.EquilateralCriteria[1]
830     Записывает в Criteria[2] значение Side2.EquilateralCriteria[0]
831     Записывает в Criteria[3] значение Side2.EquilateralCriteria[1]
833     Объявляет — int32 Indices[4] = { 0, 1, 2, 3 };
834     Вызывает Algo::Sort(Indices, [Criteria](int32 A, int32 B) { return Criteria[A] < Criteria[B]; })
836     Цикл — for (int32 Index = 0; Index < 4 && CandidateCount != 2; ++Index)
838       Если (Criteria[Indices[Index]] > Slope::PiSlope)
840         Выходит из ближайшего цикла или switch — break;
843       Если (Indices[Index] > 1)
845         Если (!ValidComplementaryNodeOrDeleteIt(Side2, Indices[Index] - 2))
847           Операция — CandidateCount--
850       Иначе
852         Если (!ValidComplementaryNodeOrDeleteIt(Side1, Indices[Index]))
854           Операция — CandidateCount--
859     Если (CandidateCount > 2)
861       Записывает в CandidateCount значение 0
862       Объявляет — int32 Index = 0;
863       Цикл — for (; CandidateCount != 2; ++Index)
865         Если (Criteria[Indices[Index]] > Slope::PiSlope)
867           Переходит к следующей итерации — continue;
869         Операция — CandidateCount++
871       Цикл — for (; Index < 4; ++Index)
873         Если (Indices[Index] > 1)
875           Вызывает Side2.RemoveCandidate(Indices[Index] - 2)
877         Иначе
879           Вызывает Side1.RemoveCandidate(Indices[Index])
886 Если (Side1.bForceNodes)
888   Вызывает Side2.Reset()
890 Иначе
890   Если (Side2.bForceNodes)
892     Вызывает Side1.Reset()
```

<a id="sym-1274407"></a>

## UE::CADKernel::FCycleTriangulator::SelectFinalNodes::__anona4adfd710e02

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.cpp, строка 834 · function

```
UE::CADKernel::FCycleTriangulator::SelectFinalNodes::__anona4adfd710e02(int32 A, int32 B)
```

Лямбда AST · строки 834–834

```
834 Захват лямбды — [Criteria]
834 Возвращает Criteria[A] < Criteria[B]
```

<a id="sym-1274408"></a>

## UE::CADKernel::FCycleTriangulator::FindComplementaryNodes

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.cpp, строка 897 · function

```
void UE::CADKernel::FCycleTriangulator::FindComplementaryNodes(FAdditionalIso & Side)
```

AST · строки 897–924

```
899 Объявляет — const int32 StartIndex = Side.StartIndex;
900 Объявляет — const int32 EndIndex = Side.EndIndex;
901 Объявляет — int32 PotentialNodeCount = EndIndex - StartIndex - 1;
902 Если (PotentialNodeCount < 0)
904   Обновляет PotentialNodeCount операцией += с SubCycleNodeCount
907 Если (PotentialNodeCount == 0)
909   Завершает вызов без значения
912 Записывает в Side.NodeIndices[0] значение NextIndex(StartIndex)
913 Записывает в Side.Nodes[0] значение SubCycleNodes[Side.NodeIndices[0]]
915 Если (PotentialNodeCount > 1)
917   Записывает в Side.NodeIndices[1] значение PreviousIndex(EndIndex)
918   Записывает в Side.Nodes[1] значение SubCycleNodes[Side.NodeIndices[1]]
920 Записывает в Side.bForceNodes значение PotentialNodeCount <= 2
922 Вызывает ValidateAddNodesAccordingSlopeWithSide(Side)
923 Вызывает ValidateComplementaryNodesWithInsideAndIntersectionsCriteria(Side)
```

<a id="sym-1274409"></a>

## UE::CADKernel::FCycleTriangulator::BuildTheBestPolygonFromTheSelectedTriangle

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.cpp, строка 926 · function

```
bool UE::CADKernel::FCycleTriangulator::BuildTheBestPolygonFromTheSelectedTriangle()
```

AST · строки 926–950

```
928 Объявляет — FIsoNode* SelectedNode = TriangleThirdNode;
929 Объявляет — FAdditionalIso Side1(FirstSideEndIndex, TriangleThirdIndex, FirstSideEndNode, SelectedNode);
930 Объявляет — FAdditionalIso Side2(TriangleThirdIndex, PreviousIndex(FirstSideEndIndex), SelectedNode, FirstSideStartNode);
935 Если (MaxIntersectionCounted == 0)
937   Вызывает FindComplementaryNodes(Side1)
938   Вызывает FindComplementaryNodes(Side2)
940   Вызывает SelectFinalNodes(Side1, Side2)
943 Вызывает PolygonNodes.Add(FirstSideEndNode)
944 Вызывает Side1.AddTo(PolygonNodes)
945 Вызывает PolygonNodes.Add(SelectedNode)
946 Вызывает Side2.AddTo(PolygonNodes)
947 Вызывает PolygonNodes.Add(FirstSideStartNode)
949 Возвращает BuildSmallPolygon(PolygonNodes, false)
```

<a id="sym-1274410"></a>

## UE::CADKernel::PreviousIndex2

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.cpp, строка 952 · function

```
int32 UE::CADKernel::PreviousIndex2(int32)
```

AST · строки 952–955

```
954 Возвращает 0
```

<a id="sym-1274411"></a>

## UE::CADKernel::FCycleTriangulator::ValidComplementaryNodeOrDeleteIt

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.cpp, строка 957 · function

```
bool UE::CADKernel::FCycleTriangulator::ValidComplementaryNodeOrDeleteIt(FAdditionalIso & Side,int32 CandidateIndex)
```

AST с фрагментами · строки 957–1019

```
959 Объявляет — const FIsoNode* Candidate = Side.Nodes[CandidateIndex];
960 Если (!Candidate)
962   Возвращает false
965 Объявляет — const int32 OppositeIndex = CandidateIndex ? Side.StartIndex : Side.EndIndex;
966 Объявляет — const FIsoNode* OppositeNode = CandidateIndex ? Side.StartNode : Side.EndNode;
968 Объявляет — TFunction<int32(int32)> NextFunc = [&CandidateIndex, this](int32 Index) { return CandidateIndex ? NextIndex(Index) : PreviousIndex(Index); };
973 Объявляет — const FVector2d& CandidatePoint = Candidate->Get2DPoint(EGridSpace::UniformScaled, Grid);
974 Объявляет — const FVector2d& OppositePoint = OppositeNode->Get2DPoint(EGridSpace::UniformScaled, Grid);
976 Объявляет — const int32 TestPointIndex = NextFunc(OppositeIndex);
977 Объявляет — const FIsoNode* TestNode = SubCycleNodes[TestPointIndex];
978 Объявляет — const FVector2d& TestPoint = TestNode->Get2DPoint(EGridSpace::UniformScaled, Grid);
980 Ветка препроцессора — #ifdef DEBUG_VALID_COMPLEMENTARY_NODE
981   Если (Grid.bDisplay)
984     Объявляет — F3DDebugSession _(TEXT("Selected Node"));
985     Вызывает Grid.DisplayIsoSegment(EGridSpace::UniformScaled, *OppositeNode, *Candidate, 1, EVisuProperty::BlueCurve)
989     Объявляет — F3DDebugSession _(TEXT("Slope"));
990     Вызывает Grid.DisplayIsoSegment(EGridSpace::UniformScaled, *OppositeNode, *Candidate, 1, EVisuProperty::YellowCurve)
991     Вызывает Grid.DisplayIsoSegment(EGridSpace::UniformScaled, *OppositeNode, *TestNode, 1, EVisuProperty::YellowCurve)
997 Объявляет — double Slope = ComputeOrientedSlope(OppositePoint, CandidatePoint, TestPoint);
998 Если ((Slope > 0) == (CandidateIndex == 0))
1000   Объявляет — const FIsoSegment* Segment = Candidate->GetSegmentConnectedTo(OppositeNode);
1001   Если (Segment || !CycleIntersectionTool.DoesIntersect(Candidate, OppositeNode))
1004     Возвращает true
1007 Ветка препроцессора — #ifdef DEBUG_VALID_COMPLEMENTARY_NODE
1008   Объявляет — else if (Grid.bDisplay)
1010   Объявляет — F3DDebugSession _(TEXT("intersect cycle => candidate is deleted"));
1011   Вызывает Grid.DisplayIsoSegment(EGridSpace::UniformScaled, *Candidate, *OppositeNode, 1, EVisuProperty::YellowCurve)
1012   Вызывает Wait()
1016 Записывает в Side.NodeIndices[CandidateIndex] значение -1
1017 Записывает в Side.Nodes[CandidateIndex] значение nullptr
1018 Возвращает false
```

<a id="sym-1274412"></a>

## UE::CADKernel::FCycleTriangulator::ValidComplementaryNodeOrDeleteIt::__anona4adfd710f02

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.cpp, строка 969 · function

```
UE::CADKernel::FCycleTriangulator::ValidComplementaryNodeOrDeleteIt::__anona4adfd710f02(int32 Index)
```

Лямбда AST · строки 969–971

```
968 Захват лямбды — [&CandidateIndex, this]
970 Возвращает CandidateIndex ? NextIndex(Index) : PreviousIndex(Index)
```

<a id="sym-1274413"></a>

## UE::CADKernel::FCycleTriangulator::IsInnerSideSegmentInsideCycle

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.cpp, строка 1021 · function

```
bool UE::CADKernel::FCycleTriangulator::IsInnerSideSegmentInsideCycle(FAdditionalIso & Side)
```

AST · строки 1021–1092

```
1023 Объявляет — TFunction<bool(const FIsoNode*, const FIsoNode*, const FIsoNode*, const FIsoNode*)> IsInside = [&](const FIsoNode* P, const FIsoNode* A, const FIsoNode* N, const FIsoNode* B) -> bool { const FVector2d& PPoint = P->Get2DPoint(EGridSpace::UniformScaled, Grid); const FVector2d& NPoint = N->Get2DPoint(EGridSpace::UniformScaled, Grid); const FVector2d& APoint = A->Get2DPoint(EGridSpace::UniformScaled, Grid); const FVector2d& BPoint = B->Get2DPoint(EGridSpace::UniformScaled, Grid); double SlopeAP = ComputeSlope(APoint, PPoint); double SlopeAN = ComputeSlope(APoint, NPoint); double SlopeAB = ComputeSlope(APoint, BPoint); double SlopeMax = TransformIntoPositiveSlope(SlopeAP - SlopeAN); double SlopeCandidate = TransformIntoPositiveSlope(SlopeAP - SlopeAB); #ifdef DEBUG_VALID_IS_INSIDE_CYCLE if (Grid.bDisplay) { F3DDebugSession SAA(TEXT("Angle")); { Grid.DisplayIsoPolyline(TEXT("Poly"), EGridSpace::UniformScaled, (const TArray<const FIsoNode*>&) SubCycleNodes, EVisuProperty::YellowPoint); } { F3DDebugSession _(TEXT("Prev")); Grid.DisplayIsoSegment(EGridSpace::UniformScaled, *P, *A, 1, EVisuProperty::BlueCurve); } { F3DDebugSession _(TEXT("Next")); Grid.DisplayIsoSegment(EGridSpace::UniformScaled, *A, *N, 1, EVisuProperty::PurpleCurve); } { F3DDebugSession _(TEXT("Seg")); Grid.DisplayIsoSegment(EGridSpace::UniformScaled, *A, *B, 1, EVisuProperty::RedCurve); } Wait(); } #endif return SlopeCandidate < SlopeMax; };
1065 Объявляет — const FIsoNode* StartSegment = Side.Nodes[0];
1066 Объявляет — const FIsoNode* EndSegment = Side.Nodes[1];
1069 Объявляет — const int32 PrevStartIndex = PreviousIndex(Side.NodeIndices[0]);
1070 Объявляет — const int32 NextStartIndex = NextIndex(Side.NodeIndices[0]);
1071 Объявляет — const FIsoNode* PrevStart = SubCycleNodes[PrevStartIndex];
1072 Объявляет — const FIsoNode* NextStart = SubCycleNodes[NextStartIndex];
1074 Если (!IsInside(PrevStart, StartSegment, NextStart, EndSegment))
1076   Возвращает false
1081 Объявляет — const int32 PrevStartIndex = PreviousIndex(Side.NodeIndices[1]);
1082 Объявляет — const int32 NextStartIndex = NextIndex(Side.NodeIndices[1]);
1083 Объявляет — const FIsoNode* PrevStart = SubCycleNodes[PrevStartIndex];
1084 Объявляет — const FIsoNode* NextStart = SubCycleNodes[NextStartIndex];
1086 Если (!IsInside(PrevStart, EndSegment, NextStart, StartSegment))
1088   Возвращает false
1091 Возвращает true
```

<a id="sym-1274414"></a>

## UE::CADKernel::FCycleTriangulator::IsInnerSideSegmentInsideCycle::__anona4adfd711002

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.cpp, строка 1024 · function

```
bool UE::CADKernel::FCycleTriangulator::IsInnerSideSegmentInsideCycle::__anona4adfd711002(const FIsoNode* P, const FIsoNode* A, const FIsoNode* N, const FIsoNode* B)
```

Лямбда AST · строки 1024–1063

```
1023 Захват лямбды — [&]
1025 Объявляет — const FVector2d& PPoint = P->Get2DPoint(EGridSpace::UniformScaled, Grid);
1026 Объявляет — const FVector2d& NPoint = N->Get2DPoint(EGridSpace::UniformScaled, Grid);
1028 Объявляет — const FVector2d& APoint = A->Get2DPoint(EGridSpace::UniformScaled, Grid);
1029 Объявляет — const FVector2d& BPoint = B->Get2DPoint(EGridSpace::UniformScaled, Grid);
1031 Объявляет — double SlopeAP = ComputeSlope(APoint, PPoint);
1032 Объявляет — double SlopeAN = ComputeSlope(APoint, NPoint);
1033 Объявляет — double SlopeAB = ComputeSlope(APoint, BPoint);
1035 Объявляет — double SlopeMax = TransformIntoPositiveSlope(SlopeAP - SlopeAN);
1036 Объявляет — double SlopeCandidate = TransformIntoPositiveSlope(SlopeAP - SlopeAB);
1038 Ветка препроцессора — #ifdef DEBUG_VALID_IS_INSIDE_CYCLE
1039   Если (Grid.bDisplay)
1041     Объявляет — F3DDebugSession SAA(TEXT("Angle"));
1044     Вызывает Grid.DisplayIsoPolyline(TEXT("Poly"), EGridSpace::UniformScaled, (const TArray<const FIsoNode*>&) SubCycleNodes, EVisuProperty::YellowPoint)
1048     Объявляет — F3DDebugSession _(TEXT("Prev"));
1049     Вызывает Grid.DisplayIsoSegment(EGridSpace::UniformScaled, *P, *A, 1, EVisuProperty::BlueCurve)
1052     Объявляет — F3DDebugSession _(TEXT("Next"));
1053     Вызывает Grid.DisplayIsoSegment(EGridSpace::UniformScaled, *A, *N, 1, EVisuProperty::PurpleCurve)
1056     Объявляет — F3DDebugSession _(TEXT("Seg"));
1057     Вызывает Grid.DisplayIsoSegment(EGridSpace::UniformScaled, *A, *B, 1, EVisuProperty::RedCurve)
1059     Вызывает Wait()
1062 Возвращает SlopeCandidate < SlopeMax
```

<a id="sym-1274415"></a>

## UE::CADKernel::FCycleTriangulator::ValidateComplementaryNodesWithInsideAndIntersectionsCriteria

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.cpp, строка 1094 · function

```
void UE::CADKernel::FCycleTriangulator::ValidateComplementaryNodesWithInsideAndIntersectionsCriteria(FAdditionalIso & Side)
```

AST · строки 1094–1167

```
1096 Цикл — for (int32 Index = 0; Index < 2; ++Index)
1098   Если (Side.Nodes[Index])
1100     Если (InnerToOuterIsoSegmentsIntersectionTool.DoesIntersect(Index == 0 ? *Side.EndNode : *Side.StartNode, *Side.Nodes[Index]))
1102       Вызывает Side.RemoveCandidate(Index)
1103       Записывает в Side.bForceNodes значение false
1108 Если (Side.bForceNodes)
1110   Завершает вызов без значения
1113 Если (Side.Nodes[0] && Side.Nodes[1])
1115   Ветка препроцессора — #ifdef DEBUG_VALID_COMPLEMENTARY_NODE
1116     Если (Grid.bDisplay)
1118       Объявляет — F3DDebugSession _(TEXT("Valid Complementary Nodes"));
1119       Вызывает Grid.DisplayIsoSegment(EGridSpace::UniformScaled, *Side.Nodes[0], *Side.Nodes[1], 1, EVisuProperty::RedCurve)
1120       Вызывает Grid.DisplayIsoSegment(EGridSpace::UniformScaled, *Side.Nodes[1], *Side.EndNode, 1, EVisuProperty::BlueCurve)
1121       Вызывает Grid.DisplayIsoSegment(EGridSpace::UniformScaled, *Side.Nodes[0], *Side.StartNode, 1, EVisuProperty::BlueCurve)
1122       Вызывает Wait(false)
1126   Объявляет — const FIsoSegment* Segment = Side.Nodes[0]->GetSegmentConnectedTo(Side.Nodes[1]);
1127   Если (!IsInnerSideSegmentInsideCycle(Side) || (!Segment && CycleIntersectionTool.DoesIntersect(Side.Nodes[0], Side.Nodes[1])))
1130     Ветка препроцессора — #ifdef DEBUG_VALID_COMPLEMENTARY_NODE
1131       Если (Grid.bDisplay)
1133         Объявляет — F3DDebugSession _(TEXT("choose between NextFinalNode and LastPotentialNode"));
1134         Вызывает Grid.DisplayIsoSegment(EGridSpace::UniformScaled, *Side.Nodes[0], *Side.EndNode, 1, EVisuProperty::BlueCurve)
1135         Вызывает Grid.DisplayIsoSegment(EGridSpace::UniformScaled, *Side.Nodes[1], *Side.StartNode, 1, EVisuProperty::BlueCurve)
1136         Вызывает Wait(false)
1139     Вызывает ValidComplementaryNodeOrDeleteIt(Side, 0)
1140     Вызывает ValidComplementaryNodeOrDeleteIt(Side, 1)
1142     Если (Side.CandidateNodeCount() == 2)
1144       Вызывает ComputeSideCandidateEquilateralCriteria(Side)
1145       Если (Side.EquilateralCriteria[0] < Side.EquilateralCriteria[1])
1147         Вызывает Side.RemoveCandidate(0)
1149       Иначе
1151         Вызывает Side.RemoveCandidate(1)
1155   Завершает вызов без значения
1158 Если (Side.Nodes[0])
1160   Вызывает ValidComplementaryNodeOrDeleteIt(Side, 0)
1163 Если (Side.Nodes[1])
1165   Вызывает ValidComplementaryNodeOrDeleteIt(Side, 1)
```

<a id="sym-1274416"></a>

## UE::CADKernel::FCycleTriangulator::ComputeSideCandidateEquilateralCriteria

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.cpp, строка 1169 · function

```
void UE::CADKernel::FCycleTriangulator::ComputeSideCandidateEquilateralCriteria(FAdditionalIso & Side)
```

AST · строки 1169–1197

```
1171 Если (Side.CandidateNodeCount() == 1)
1173   Объявляет — int32 Index = Side.Nodes[0] ? 0 : 1;
1174   Объявляет — const FVector2d& SideBStartPoint = Side.StartNode->Get2DPoint(EGridSpace::UniformScaled, Grid);
1174   Операция — ;
1175   Объявляет — const FVector2d& SideBEndPoint = Side.EndNode->Get2DPoint(EGridSpace::UniformScaled, Grid);
1175   Операция — ;
1176   Объявляет — const FIsoNode* SideBCandidate = Side.Nodes[Index];
1177   Объявляет — const FVector2d& SideBCandidatePoint = SideBCandidate->Get2DPoint(EGridSpace::UniformScaled, Grid);
1179   Объявляет — const double SideBCriteria = IsoTriangulatorImpl::EquilateralSlopeCriteria(SideBStartPoint, SideBCandidatePoint, SideBEndPoint);
1180   Записывает в Side.EquilateralCriteria[Index] значение SideBCriteria
1182 Иначе
1184   Объявляет — const FIsoNode* StartNode = Side.StartNode;
1185   Объявляет — const FIsoNode* EndNode = Side.EndNode;
1186   Объявляет — const FIsoNode* Candidate0 = Side.Nodes[0];
1187   Объявляет — const FIsoNode* Candidate1 = Side.Nodes[1];
1189   Объявляет — const FVector2d& StartPoint = StartNode->Get2DPoint(EGridSpace::UniformScaled, Grid);
1190   Объявляет — const FVector2d& EndPoint = EndNode->Get2DPoint(EGridSpace::UniformScaled, Grid);
1191   Объявляет — const FVector2d& Candidate0Point = Candidate0->Get2DPoint(EGridSpace::UniformScaled, Grid);
1192   Объявляет — const FVector2d& Candidate1Point = Candidate1->Get2DPoint(EGridSpace::UniformScaled, Grid);
1194   Записывает в Side.EquilateralCriteria[0] значение IsoTriangulatorImpl::EquilateralSlopeCriteria(StartPoint, Candidate0Point, Candidate1Point)
1195   Записывает в Side.EquilateralCriteria[1] значение IsoTriangulatorImpl::EquilateralSlopeCriteria(Candidate0Point, Candidate1Point, EndPoint)
```

<a id="sym-1274417"></a>

## UE::CADKernel::FCycleTriangulator::BuildTheBestPolygon

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.cpp, строка 1199 · function

```
bool UE::CADKernel::FCycleTriangulator::BuildTheBestPolygon(FIsoSegment * StartSegment,bool bStartOrientation)
```

AST · строки 1199–1290

```
1237 Ветка препроцессора — #ifdef DEBUG_FIND_BEST_POLYGON
1238   Объявляет — static int32 PolyIndex = 0;
1239   Объявляет — F3DDebugSession W(Grid.bDisplay, FString::Printf(TEXT("New Polygon %d"), ++PolyIndex));
1242 Вызывает CleanContext()
1244 Объявляет — int32 StartIndexForMinLength = -1;
1245 Если (!FindTheCycleToMesh(StartSegment, bStartOrientation, StartIndexForMinLength))
1247   Возвращает false
1251 Объявляет — const bool bCheckIntersectionWithIso = true;
1252 Если (SubCycleNodeCount < 6 && BuildSmallPolygon(SubCycleNodes, bCheckIntersectionWithIso))
1254   Возвращает true
1257 Если (!FindTheBestAcuteTriangle())
1259   Если (!FindCandidateNodes(StartIndexForMinLength))
1261     Возвращает false
1268   Записывает в MaxIntersectionCounted значение CountIntersectionWithIso()
1269   Если (MaxIntersectionCounted)
1271     Вызывает NodeToIntersection.Sort([](const FNodeIntersectionCount& N1, const FNodeIntersectionCount& N2) { return N1.Value < N2.Value; })
1280   Если (!FindTheBestCandidateNode())
1282     Возвращает false
1289 Возвращает BuildTheBestPolygonFromTheSelectedTriangle()
```

<a id="sym-1274418"></a>

## UE::CADKernel::FCycleTriangulator::BuildTheBestPolygon::__anona4adfd711102

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.cpp, строка 1271 · function

```
UE::CADKernel::FCycleTriangulator::BuildTheBestPolygon::__anona4adfd711102(const FNodeIntersectionCount& N1, const FNodeIntersectionCount& N2)
```

Лямбда AST · строки 1271–1271

```
1271 Захват лямбды — []
1271 Возвращает N1.Value < N2.Value
```

<a id="sym-1274419"></a>

## UE::CADKernel::FCycleTriangulator::BuildSmallPolygon

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.cpp, строка 1292 · function

```
bool UE::CADKernel::FCycleTriangulator::BuildSmallPolygon(TArray<FIsoNode * > & CandidatNodes,bool bCheckIntersectionWithIso)
```

AST · строки 1292–1323

```
1294 Выбор ветви — switch (CandidatNodes.Num())
1296   Ветка 0
1297   Ветка 1
1298   Ветка 2
1299     Возвращает false
1300   Ветка 3
1302     Возвращает BuildTriangle(CandidatNodes)
1304   Ветка 4
1306     Если (bCheckIntersectionWithIso && IsIntersectingIso(CandidatNodes))
1308       Возвращает false
1310     Возвращает BuildQuadrilateral(CandidatNodes)
1312   Ветка 5
1314     Если (bCheckIntersectionWithIso && IsIntersectingIso(CandidatNodes))
1316       Возвращает false
1318     Возвращает BuildPentagon(CandidatNodes)
1320   Ветка default
1321     Возвращает false
```

<a id="sym-1274420"></a>

## UE::CADKernel::FCycleTriangulator::BuildTriangle

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.cpp, строка 1325 · function

```
bool UE::CADKernel::FCycleTriangulator::BuildTriangle(TArray<FIsoNode * > & CandidatNodes)
```

AST · строки 1325–1337

```
1327 Вызывает ensureCADKernel(CandidatNodes.Num() == 3)
1328 Если (!BuildSegmentIfNeeded(CandidatNodes))
1330   Возвращает false
1333 Вызывает Mesh.AddTriangle(CandidatNodes[0]->GetGlobalIndex(), CandidatNodes[1]->GetGlobalIndex(), CandidatNodes[2]->GetGlobalIndex())
1335 Вызывает SortCycleIntersectionToolIfNeeded()
1336 Возвращает true
```

<a id="sym-1274421"></a>

## UE::CADKernel::FCycleTriangulator::BuildPentagon

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.cpp, строка 1339 · function

```
bool UE::CADKernel::FCycleTriangulator::BuildPentagon(TArray<FIsoNode * > & CandidatNodes)
```

AST · строки 1339–1350

```
1341 Вызывает ensureCADKernel(CandidatNodes.Num() == 5)
1342 Если (!BuildSegmentIfNeeded(CandidatNodes))
1344   Возвращает false
1347 Вызывает Polygon::MeshPentagon(Grid, CandidatNodes.GetData(), Mesh)
1348 Вызывает SortCycleIntersectionToolIfNeeded()
1349 Возвращает true
```

<a id="sym-1274422"></a>

## UE::CADKernel::FCycleTriangulator::BuildQuadrilateral

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.cpp, строка 1352 · function

```
bool UE::CADKernel::FCycleTriangulator::BuildQuadrilateral(TArray<FIsoNode * > & CandidatNodes)
```

AST · строки 1352–1363

```
1354 Вызывает ensureCADKernel(CandidatNodes.Num() == 4)
1355 Если (!BuildSegmentIfNeeded(CandidatNodes))
1357   Возвращает false
1360 Вызывает Polygon::MeshQuadrilateral(Grid, CandidatNodes.GetData(), Mesh)
1361 Вызывает SortCycleIntersectionToolIfNeeded()
1362 Возвращает true
```

<a id="sym-1274423"></a>

## UE::CADKernel::Polygon::MeshTriangle

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.cpp, строка 1368 · function

```
void UE::CADKernel::Polygon::MeshTriangle(const FGrid & Grid,FIsoNode ** Nodes,FFaceMesh & Mesh)
```

AST · строки 1368–1371

```
1370 Вызывает Mesh.AddTriangle(Nodes[0]->GetGlobalIndex(), Nodes[1]->GetGlobalIndex(), Nodes[2]->GetGlobalIndex())
```

<a id="sym-1274424"></a>

## UE::CADKernel::Polygon::MeshQuadrilateral

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.cpp, строка 1373 · function

```
void UE::CADKernel::Polygon::MeshQuadrilateral(const FGrid & Grid,FIsoNode ** Nodes,FFaceMesh & Mesh)
```

AST · строки 1373–1411

```
1375 Объявляет — const FVector2d* NodeCoordinates[4];
1376 Цикл — for (int32 Index = 0; Index < 4; ++Index)
1378   Записывает в NodeCoordinates[Index] значение &Nodes[Index]->Get2DPoint(EGridSpace::UniformScaled, Grid)
1381 Объявляет — double SegmentSlopes[4];
1382 Записывает в SegmentSlopes[0] значение ComputeSlope(*NodeCoordinates[0], *NodeCoordinates[1])
1383 Записывает в SegmentSlopes[1] значение ComputeSlope(*NodeCoordinates[1], *NodeCoordinates[2])
1384 Записывает в SegmentSlopes[2] значение ComputeSlope(*NodeCoordinates[2], *NodeCoordinates[3])
1385 Записывает в SegmentSlopes[3] значение ComputeSlope(*NodeCoordinates[3], *NodeCoordinates[0])
1387 Объявляет — double RelativeSlopes[4];
1388 Записывает в RelativeSlopes[0] значение TransformIntoOrientedSlope(SegmentSlopes[1] - SegmentSlopes[0])
1389 Записывает в RelativeSlopes[1] значение TransformIntoOrientedSlope(SegmentSlopes[2] - SegmentSlopes[1])
1390 Записывает в RelativeSlopes[2] значение TransformIntoOrientedSlope(SegmentSlopes[3] - SegmentSlopes[2])
1391 Записывает в RelativeSlopes[3] значение TransformIntoOrientedSlope(SegmentSlopes[0] - SegmentSlopes[3])
1393 Объявляет — int32 FlattenNodeIndex = 0;
1394 Цикл — for (int32 IndexAngle = 0; IndexAngle < 4; ++IndexAngle)
1396   Если (RelativeSlopes[IndexAngle] < RelativeSlopes[FlattenNodeIndex])
1398     Записывает в FlattenNodeIndex значение IndexAngle
1402 Объявляет — int32 NodeIndices[4];
1403 Записывает в NodeIndices[0] значение FlattenNodeIndex
1404 Цикл — for (int32 IndexN = 1; IndexN < 4; ++IndexN)
1406   Записывает в NodeIndices[IndexN] значение NodeIndices[IndexN - 1] == 3 ? 0 : NodeIndices[IndexN - 1] + 1
1409 Вызывает Mesh.AddTriangle(Nodes[NodeIndices[1]]->GetGlobalIndex(), Nodes[NodeIndices[3]]->GetGlobalIndex(), Nodes[NodeIndices[0]]->GetGlobalIndex())
1410 Вызывает Mesh.AddTriangle(Nodes[NodeIndices[1]]->GetGlobalIndex(), Nodes[NodeIndices[2]]->GetGlobalIndex(), Nodes[NodeIndices[3]]->GetGlobalIndex())
```

<a id="sym-1274425"></a>

## UE::CADKernel::Polygon::MeshPentagon

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.cpp, строка 1413 · function

```
void UE::CADKernel::Polygon::MeshPentagon(const FGrid & Grid,FIsoNode ** Nodes,FFaceMesh & Mesh)
```

AST · строки 1413–1585

```
1415 Объявляет — double TriangleSlopes[10];
1416 Объявляет — const FVector2d* NodeCoordinates[5];
1417 Цикл — for (int32 Index = 0; Index < 5; ++Index)
1419   Записывает в NodeCoordinates[Index] значение &Nodes[Index]->Get2DPoint(EGridSpace::UniformScaled, Grid)
1422 Ветка препроцессора — #ifdef DEBUG_MESH_PENTAGON
1423   Если (Grid.bDisplay)
1425     Объявляет — F3DDebugSession G(TEXT("Mesh Pentagon"));
1426     Цикл — for (int32 Index = 0; Index < 5; ++Index)
1428       Вызывает Grid.DisplayIsoNode(EGridSpace::UniformScaled, *Nodes[Index], Index, EVisuProperty::YellowPoint)
1429       Вызывает Grid.DisplayIsoSegment(EGridSpace::UniformScaled, *Nodes[Index], *Nodes[Index == 4 ? 0 : Index + 1], Index, EVisuProperty::OrangeCurve)
1431     Вызывает Wait()
1438 Объявляет — TFunction<double(double, double)> DiffSlopeVsIsocele = [](double SlopeAB, double SlopeCA) -> double { const double SlopeAC = SwapSlopeOrientation(SlopeCA); double Slope_AB_AC = TransformIntoOrientedSlope(SlopeAC - SlopeAB); return FMath::Abs(Slope_AB_AC - Slope::ThirdPiSlope); };
1445 Объявляет — TFunction<double(double, double, double)> MaxDiffSlopeVsEquilateral = [DiffSlopeVsIsocele](double SlopeAB, double SlopeBC, double SlopeCA) -> double { double A = DiffSlopeVsIsocele(SlopeAB, SlopeCA); double B = DiffSlopeVsIsocele(SlopeBC, SlopeAB); double C = DiffSlopeVsIsocele(SlopeCA, SlopeBC); return FMath::Max3(A, B, C); };
1453 Объявляет — TFunction<int32(int32, int32)> MaxSlopeOf2 = [&TriangleSlopes](int32 A, int32 B) -> int32 { return TriangleSlopes[A] > TriangleSlopes[B] ? A : B; };
1458 Объявляет — TFunction<int32(int32, int32, int32, int32)> MaxSlopeOf = [&TriangleSlopes, &MaxSlopeOf2](int32 A, int32 B, int32 C, int32 D) -> int32 { return MaxSlopeOf2(A, MaxSlopeOf2(B, MaxSlopeOf2(C, D))); };
1463 Объявляет — const double Slope40 = ComputeSlope(*NodeCoordinates[4], *NodeCoordinates[0]);
1464 Объявляет — const double Slope01 = ComputeSlope(*NodeCoordinates[0], *NodeCoordinates[1]);
1465 Объявляет — const double Slope12 = ComputeSlope(*NodeCoordinates[1], *NodeCoordinates[2]);
1466 Объявляет — const double Slope23 = ComputeSlope(*NodeCoordinates[2], *NodeCoordinates[3]);
1467 Объявляет — const double Slope34 = ComputeSlope(*NodeCoordinates[3], *NodeCoordinates[4]);
1469 Объявляет — const double Slope02 = ComputeSlope(*NodeCoordinates[0], *NodeCoordinates[2]);
1470 Объявляет — const double Slope03 = ComputeSlope(*NodeCoordinates[0], *NodeCoordinates[3]);
1471 Объявляет — const double Slope13 = ComputeSlope(*NodeCoordinates[1], *NodeCoordinates[3]);
1472 Объявляет — const double Slope14 = ComputeSlope(*NodeCoordinates[1], *NodeCoordinates[4]);
1473 Объявляет — const double Slope24 = ComputeSlope(*NodeCoordinates[2], *NodeCoordinates[4]);
1475 Объявляет — const double Slope20 = SwapSlopeOrientation(Slope02);
1476 Объявляет — const double Slope30 = SwapSlopeOrientation(Slope03);
1477 Объявляет — const double Slope31 = SwapSlopeOrientation(Slope13);
1478 Объявляет — const double Slope41 = SwapSlopeOrientation(Slope14);
1479 Объявляет — const double Slope42 = SwapSlopeOrientation(Slope24);
1481 Объявляет — int32 TriangleIndices[10] = { 0, 1, 2, 3, 4, 5, 6, 7, 8, 9 };
1484 Записывает в TriangleSlopes[Triangle012] значение MaxDiffSlopeVsEquilateral(Slope01, Slope12, Slope20)
1485 Записывает в TriangleSlopes[Triangle013] значение MaxDiffSlopeVsEquilateral(Slope01, Slope13, Slope30)
1486 Записывает в TriangleSlopes[Triangle014] значение MaxDiffSlopeVsEquilateral(Slope01, Slope14, Slope40)
1487 Записывает в TriangleSlopes[Triangle023] значение MaxDiffSlopeVsEquilateral(Slope02, Slope23, Slope30)
1488 Записывает в TriangleSlopes[Triangle024] значение MaxDiffSlopeVsEquilateral(Slope02, Slope24, Slope40)
1489 Записывает в TriangleSlopes[Triangle034] значение MaxDiffSlopeVsEquilateral(Slope03, Slope34, Slope40)
1490 Записывает в TriangleSlopes[Triangle123] значение MaxDiffSlopeVsEquilateral(Slope12, Slope23, Slope31)
1491 Записывает в TriangleSlopes[Triangle124] значение MaxDiffSlopeVsEquilateral(Slope12, Slope24, Slope41)
1492 Записывает в TriangleSlopes[Triangle134] значение MaxDiffSlopeVsEquilateral(Slope13, Slope34, Slope41)
1493 Записывает в TriangleSlopes[Triangle234] значение MaxDiffSlopeVsEquilateral(Slope23, Slope34, Slope42)
1496 Вызывает Algo::Sort(TriangleIndices, [&TriangleSlopes](int32 A, int32 B) { return TriangleSlopes[A] > TriangleSlopes[B]; })
1499 Объявляет — EPentagon ValidPentagons = EPentagon::All;
1500 Цикл — for (int32 Index = 0; Index < 10; Index++)
1502   Объявляет — const EPentagon Valid = TriangleToPentagon[TriangleIndices[Index]];
1503   Объявляет — EPentagon PreviousValid = ValidPentagons;
1504   Обновляет ValidPentagons операцией &= с ~Valid
1505   Если (ValidPentagons == EPentagon::None)
1507     Записывает в ValidPentagons значение PreviousValid
1508     Выходит из ближайшего цикла или switch — break;
1512 Объявляет — int32 SelectedTriangles[3];
1513 Объявляет — TFunction<void(int32, int32, int32, int32)> SelectInQuadrilateral = [&SelectedTriangles, &MaxSlopeOf](int32 TriangleABC, int32 TriangleABD, int32 TriangleACD, int32 TriangleBCD) { int32 NotSelected = MaxSlopeOf(TriangleABC, TriangleABD, TriangleACD, TriangleBCD); if (NotSelected == TriangleABC || NotSelected == TriangleACD) { SelectedTriangles[1] = TriangleABD; SelectedTriangles[2] = TriangleBCD; } else { SelectedTriangles[1] = TriangleABC; SelectedTriangles[2] = TriangleACD; } };
1529 Выбор ветви — switch (ValidPentagons)
1531   Ветка EPentagon::P012_023_034
1532     Записывает в SelectedTriangles[0] значение Triangle012
1533     Записывает в SelectedTriangles[1] значение Triangle023
1534     Записывает в SelectedTriangles[2] значение Triangle034
1535     Выходит из ближайшего цикла или switch — break;
1536   Ветка EPentagon::P012_023_034_or_P012_024_234
1537     Записывает в SelectedTriangles[0] значение Triangle012
1538     Вызывает SelectInQuadrilateral(Triangle023, Triangle024, Triangle034, Triangle234)
1539     Выходит из ближайшего цикла или switch — break;
1540   Ветка EPentagon::P012_023_034_or_P013_034_123
1541     Записывает в SelectedTriangles[0] значение Triangle034
1542     Вызывает SelectInQuadrilateral(Triangle012, Triangle013, Triangle023, Triangle123)
1543     Выходит из ближайшего цикла или switch — break;
1544   Ветка EPentagon::P012_024_234
1545     Записывает в SelectedTriangles[0] значение Triangle012
1546     Записывает в SelectedTriangles[1] значение Triangle024
1547     Записывает в SelectedTriangles[2] значение Triangle234
1548     Выходит из ближайшего цикла или switch — break;
1549   Ветка EPentagon::P012_024_234_or_P014_124_234
1550     Записывает в SelectedTriangles[0] значение Triangle234
1551     Вызывает SelectInQuadrilateral(Triangle012, Triangle014, Triangle024, Triangle124)
1552     Выходит из ближайшего цикла или switch — break;
1553   Ветка EPentagon::P013_034_123
1554     Записывает в SelectedTriangles[0] значение Triangle013
1555     Записывает в SelectedTriangles[1] значение Triangle034
1556     Записывает в SelectedTriangles[2] значение Triangle123
1557     Выходит из ближайшего цикла или switch — break;
1558   Ветка EPentagon::P013_034_123_or_P014_123_134
1559     Записывает в SelectedTriangles[0] значение Triangle123
1560     Вызывает SelectInQuadrilateral(Triangle013, Triangle014, Triangle034, Triangle134)
1561     Выходит из ближайшего цикла или switch — break;
1562   Ветка EPentagon::P014_123_134
1563     Записывает в SelectedTriangles[0] значение Triangle014
1564     Записывает в SelectedTriangles[1] значение Triangle123
1565     Записывает в SelectedTriangles[2] значение Triangle134
1566     Выходит из ближайшего цикла или switch — break;
1567   Ветка EPentagon::P014_123_134_or_P014_124_234
1568     Записывает в SelectedTriangles[0] значение Triangle014
1569     Вызывает SelectInQuadrilateral(Triangle123, Triangle124, Triangle134, Triangle234)
1570     Выходит из ближайшего цикла или switch — break;
1571   Ветка EPentagon::P014_124_234
1572     Записывает в SelectedTriangles[0] значение Triangle014
1573     Записывает в SelectedTriangles[1] значение Triangle124
1574     Записывает в SelectedTriangles[2] значение Triangle234
1575     Выходит из ближайшего цикла или switch — break;
1576   Ветка default
1577     Выходит из ближайшего цикла или switch — break;
1581 Цикл — for (int32 Index = 0; Index < 3; ++Index)
1583   Вызывает Mesh.AddTriangle(Nodes[TrianglesOfPentagon[SelectedTriangles[Index]][0]]->GetGlobalIndex(), Nodes[TrianglesOfPentagon[SelectedTriangles[Index]][1]]->GetGlobalIndex(), Nodes[TrianglesOfPentagon[SelectedTriangles[Index]][2]]->GetGlobalIndex())
```

<a id="sym-1274426"></a>

## UE::CADKernel::Polygon::MeshPentagon::__anona4adfd711202

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.cpp, строка 1439 · function

```
double UE::CADKernel::Polygon::MeshPentagon::__anona4adfd711202(double SlopeAB, double SlopeCA)
```

Лямбда AST · строки 1439–1443

```
1438 Захват лямбды — []
1440 Объявляет — const double SlopeAC = SwapSlopeOrientation(SlopeCA);
1441 Объявляет — double Slope_AB_AC = TransformIntoOrientedSlope(SlopeAC - SlopeAB);
1442 Возвращает FMath::Abs(Slope_AB_AC - Slope::ThirdPiSlope)
```

<a id="sym-1274427"></a>

## UE::CADKernel::Polygon::MeshPentagon::__anona4adfd711302

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.cpp, строка 1446 · function

```
double UE::CADKernel::Polygon::MeshPentagon::__anona4adfd711302(double SlopeAB, double SlopeBC, double SlopeCA)
```

Лямбда AST · строки 1446–1451

```
1445 Захват лямбды — [DiffSlopeVsIsocele]
1447 Объявляет — double A = DiffSlopeVsIsocele(SlopeAB, SlopeCA);
1448 Объявляет — double B = DiffSlopeVsIsocele(SlopeBC, SlopeAB);
1449 Объявляет — double C = DiffSlopeVsIsocele(SlopeCA, SlopeBC);
1450 Возвращает FMath::Max3(A, B, C)
```

<a id="sym-1274428"></a>

## UE::CADKernel::Polygon::MeshPentagon::__anona4adfd711402

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.cpp, строка 1454 · function

```
int32 UE::CADKernel::Polygon::MeshPentagon::__anona4adfd711402(int32 A, int32 B)
```

Лямбда AST · строки 1454–1456

```
1453 Захват лямбды — [&TriangleSlopes]
1455 Возвращает TriangleSlopes[A] > TriangleSlopes[B] ? A : B
```

<a id="sym-1274429"></a>

## UE::CADKernel::Polygon::MeshPentagon::__anona4adfd711502

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.cpp, строка 1459 · function

```
int32 UE::CADKernel::Polygon::MeshPentagon::__anona4adfd711502(int32 A, int32 B, int32 C, int32 D)
```

Лямбда AST · строки 1459–1461

```
1458 Захват лямбды — [&TriangleSlopes, &MaxSlopeOf2]
1460 Возвращает MaxSlopeOf2(A, MaxSlopeOf2(B, MaxSlopeOf2(C, D)))
```

<a id="sym-1274430"></a>

## UE::CADKernel::Polygon::MeshPentagon::__anona4adfd711602

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.cpp, строка 1496 · function

```
UE::CADKernel::Polygon::MeshPentagon::__anona4adfd711602(int32 A, int32 B)
```

Лямбда AST · строки 1496–1496

```
1496 Захват лямбды — [&TriangleSlopes]
1496 Возвращает TriangleSlopes[A] > TriangleSlopes[B]
```

<a id="sym-1274431"></a>

## UE::CADKernel::Polygon::MeshPentagon::__anona4adfd711702

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.cpp, строка 1514 · function

```
UE::CADKernel::Polygon::MeshPentagon::__anona4adfd711702(int32 TriangleABC, int32 TriangleABD, int32 TriangleACD, int32 TriangleBCD)
```

Лямбда AST · строки 1514–1526

```
1513 Захват лямбды — [&SelectedTriangles, &MaxSlopeOf]
1515 Объявляет — int32 NotSelected = MaxSlopeOf(TriangleABC, TriangleABD, TriangleACD, TriangleBCD);
1516 Если (NotSelected == TriangleABC || NotSelected == TriangleACD)
1518   Записывает в SelectedTriangles[1] значение TriangleABD
1519   Записывает в SelectedTriangles[2] значение TriangleBCD
1521 Иначе
1523   Записывает в SelectedTriangles[1] значение TriangleABC
1524   Записывает в SelectedTriangles[2] значение TriangleACD
```

<a id="sym-1274432"></a>

## UE::CADKernel::FCycleTriangulator::CanCycleBeMeshed

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.cpp, строка 1589 · function

```
bool UE::CADKernel::FCycleTriangulator::CanCycleBeMeshed()
```

AST · строки 1589–1615

```
1591 Объявляет — bool bHasSelfIntersection = true;
1593 Перебор — for (const FIsoSegment* Segment : Cycle)
1595   Если (CycleIntersectionTool.DoesIntersect(*Segment))
1597     Вызывает UE_LOGF(LogCADKernelBase, Warning, "A cycle of the surface %d is in self intersecting. The mesh of this sector is canceled.\n", Grid.GetFace().GetId())
1599     Ветка препроцессора — #ifdef DEBUG_CAN_CYCLE_BE_FIXED_AND_MESHED
1600       Если (bDisplay)
1602         Объявляет — F3DDebugSession _(TEXT("New Segment"));
1603         Объявляет — F3DDebugSession A(TEXT("Segments"));
1604         Вызывает Display(EGridSpace::UniformScaled, *Segment, 0, EVisuProperty::RedPoint)
1605         Вызывает Display(EGridSpace::UniformScaled, *IntersectingSegment, 0, EVisuProperty::BluePoint)
1606         Вызывает Wait()
1609     Возвращает false
1611   Вызывает CycleIntersectionTool.AddSegment(*Segment)
1614 Возвращает true
```

<a id="sym-1274433"></a>

## UE::CADKernel::FCycleTriangulator::FindNextSegment

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.cpp, строка 1617 · function

```
FIsoSegment * UE::CADKernel::FCycleTriangulator::FindNextSegment(const FIsoSegment * StartSegment,const FIsoNode * StartNode,SlopeMethod GetSlope) const
```

AST · строки 1617–1663

```
1619 Объявляет — const FVector2d& StartPoint = StartNode->Get2DPoint(Space, Grid);
1620 Объявляет — const FVector2d& EndPoint = (StartSegment->IsFirstNode(StartNode)) ? StartSegment->GetSecondNode().Get2DPoint(Space, Grid) : StartSegment->GetFirstNode().Get2DPoint(Space, Grid);
1622 Ветка препроцессора — #ifdef DEBUG_FIND_NEXTSEGMENT
1623   Объявляет — F3DDebugSession G(bDisplayStar, TEXT("FindNextSegment"));
1624   Если (bDisplayStar)
1626     Объявляет — F3DDebugSession _(TEXT("Start Segment"));
1627     Вызывает Display(EGridSpace::Default2D, *StartNode)
1628     Вызывает Display(EGridSpace::Default2D, *StartSegment)
1629     Вызывает Display(Space, *StartNode)
1630     Вызывает Display(Space, *StartSegment)
1634 Объявляет — double ReferenceSlope = ComputePositiveSlope(StartPoint, EndPoint, 0);
1636 Объявляет — double MaxSlope = 8.1;
1637 Объявляет — FIsoSegment* NextSegment = nullptr;
1639 Перебор — for (FIsoSegment* Segment : StartNode->GetConnectedSegments())
1641   Объявляет — const FVector2d& OtherPoint = (Segment->IsFirstNode(StartNode)) ? Segment->GetSecondNode().Get2DPoint(Space, Grid) : Segment->GetFirstNode().Get2DPoint(Space, Grid);
1643   Объявляет — double Slope = GetSlope(StartPoint, OtherPoint, ReferenceSlope);
1644   Если (Slope < SMALL_NUMBER_SQUARE)
1644     Записывает в Slope значение 8
1646   Ветка препроцессора — #ifdef DEBUG_FIND_NEXTSEGMENT
1647     Если (bDisplayStar)
1649       Объявляет — F3DDebugSession _(FString::Printf(TEXT("Segment slop %f"), Slope));
1650       Вызывает Display(EGridSpace::Default2D, *Segment)
1651       Вызывает Display(Space, *Segment)
1655   Если (Slope < MaxSlope || NextSegment == StartSegment)
1657     Записывает в NextSegment значение Segment
1658     Записывает в MaxSlope значение Slope
1662 Возвращает NextSegment
```

<a id="sym-1274434"></a>

## UE::CADKernel::FCycleTriangulator::InitializeArrays

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.cpp, строка 1665 · function

```
void UE::CADKernel::FCycleTriangulator::InitializeArrays()
```

AST · строки 1665–1687

```
1668 Записывает в NodeCount значение Cycle.Num()
1670 Вызывает UnmeshedSegment.Reserve(NodeCount)
1671 Вызывает NodeToIntersection.Reserve(NodeCount)
1673 Объявляет — const int32 EstimationOfSegmentCount = 5 * NodeCount;
1674 Вызывает CycleIntersectionTool.Reserve(EstimationOfSegmentCount)
1675 Вызывает SegmentStack.Reserve(EstimationOfSegmentCount)
1678 Вызывает CandidateNodes.Reserve(NodeCount)
1679 Вызывает SubCycleNodes.Reserve(NodeCount)
1680 Вызывает PolygonNodes.Reserve(5)
1681 Вызывает VertexIndexToSlopes.Reserve(NodeCount)
1682 Записывает в MeanSquareLength значение 0
1684 Вызывает CycleIntersectionTool.AddSegments(Cycle)
1685 Вызывает SortCycleIntersectionToolIfNeeded()
```

<a id="sym-1274435"></a>

## UE::CADKernel::FCycleTriangulator::InitializeCycleForMeshing

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.cpp, строка 1689 · function

```
void UE::CADKernel::FCycleTriangulator::InitializeCycleForMeshing()
```

AST · строки 1689–1753

```
1691 Операция — using BoolIter = TArray<bool>::RangedForConstIteratorType;
1692 Операция — using SegmentIter = TArray<FIsoSegment*>::RangedForConstIteratorType;
1694 Объявляет — TFunction<bool(FIsoSegment*, EIsoSegmentStates)> HasTriangleOn = [](FIsoSegment* Segment, EIsoSegmentStates Side) -> bool { if (Segment->HasTriangleOn(Side)) { #ifdef CADKERNEL_DEBUG Wait(); ensureCADKernel(false); #endif return true; } Segment->SetHasTriangleOn(Side); return false; };
1708 Объявляет — BoolIter SegmentOrientation = CycleOrientation.begin();
1709 Цикл — for (SegmentIter Segment = Cycle.begin(); Segment != Cycle.end(); ++Segment, ++SegmentOrientation)
1711   Если (*SegmentOrientation)
1713     Если (HasTriangleOn(*Segment, EIsoSegmentStates::RightTriangle))
1715       Завершает вызов без значения
1718   Иначе
1720     Если (HasTriangleOn(*Segment, EIsoSegmentStates::LeftTriangle))
1722       Завершает вызов без значения
1740 Перебор — for (FIsoSegment* Segment : Cycle)
1742   Если (Segment->HasTriangleOnRightAndLeft())
1744     Вызывает Segment->ResetHasTriangle()
1747   Если (Segment->GetFirstNode().GetConnectedSegments().Num() == 1 || Segment->GetSecondNode().GetConnectedSegments().Num() == 1)
1750     Вызывает Segment->ResetHasTriangle()
```

<a id="sym-1274436"></a>

## UE::CADKernel::FCycleTriangulator::InitializeCycleForMeshing::__anona4adfd711802

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.cpp, строка 1695 · function

```
bool UE::CADKernel::FCycleTriangulator::InitializeCycleForMeshing::__anona4adfd711802(FIsoSegment* Segment, EIsoSegmentStates Side)
```

Лямбда AST · строки 1695–1706

```
1694 Захват лямбды — []
1696 Если (Segment->HasTriangleOn(Side))
1698   Ветка препроцессора — #ifdef CADKERNEL_DEBUG
1699     Вызывает Wait()
1700     Вызывает ensureCADKernel(false)
1702   Возвращает true
1704 Вызывает Segment->SetHasTriangleOn(Side)
1705 Возвращает false
```

<a id="sym-1274437"></a>

## UE::CADKernel::FCycleTriangulator::FillSegmentStack

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.cpp, строка 1755 · function

```
void UE::CADKernel::FCycleTriangulator::FillSegmentStack()
```

AST · строки 1755–1791

```
1757 Объявляет — const double SquareMinSize = FMath::Square(Grid.GetMinElementSize());
1759 Объявляет — TArray<double> SegmentLengths;
1760 Объявляет — TArray<int32> NodeIndex;
1761 Вызывает NodeIndex.Reserve(NodeCount)
1762 Вызывает SegmentLengths.Reserve(NodeCount)
1764 Цикл — for (int32 Index = 0; Index < NodeCount; ++Index)
1766   Вызывает NodeIndex.Add(Index)
1769 Цикл — for (int32 Index = 0, NextIndex = 1; Index < NodeCount; ++Index, ++NextIndex)
1771   Если (NextIndex == NodeCount)
1773     Записывает в NextIndex значение 0
1776   Объявляет — double Length = Cycle[Index]->Get3DLengthSquare(Grid);
1777   Если (Length < SquareMinSize)
1779     Вызывает Cycle[Index]->SetAsDegenerated()
1781   Вызывает SegmentLengths.Add(Length)
1785 Вызывает NodeIndex.Sort([SegmentLengths](const int32& Index1, const int32& Index2) { return SegmentLengths[Index1] > SegmentLengths[Index2]; })
1787 Цикл — for (int32 Index = 0; Index < NodeCount; ++Index)
1789   Вызывает SegmentStack.Add(Cycle[NodeIndex[Index]])
```

<a id="sym-1274438"></a>

## UE::CADKernel::FCycleTriangulator::FillSegmentStack::__anona4adfd711902

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.cpp, строка 1785 · function

```
UE::CADKernel::FCycleTriangulator::FillSegmentStack::__anona4adfd711902(const int32& Index1, const int32& Index2)
```

Лямбда AST · строки 1785–1785

```
1785 Захват лямбды — [SegmentLengths]
1785 Возвращает SegmentLengths[Index1] > SegmentLengths[Index2]
```

<a id="sym-1274439"></a>

## UE::CADKernel::FCycleTriangulator::BuildSegmentIfNeeded

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.cpp, строка 1793 · function

```
bool UE::CADKernel::FCycleTriangulator::BuildSegmentIfNeeded(TArray<FIsoNode * > & CandidatNodes)
```

AST · строки 1793–1811

```
1795 Объявляет — FIsoNode* StartNode = CandidatNodes.Last();
1796 Цикл — for (int32 Index = 0; Index < CandidatNodes.Num(); ++Index)
1798   Объявляет — FIsoNode* EndNode = CandidatNodes[Index];
1799   Если (StartNode == EndNode)
1801     Возвращает false
1804   Если (!BuildSegmentIfNeeded(StartNode, EndNode))
1806     Возвращает false
1808   Записывает в StartNode значение EndNode
1810 Возвращает true
```

<a id="sym-1274440"></a>

## UE::CADKernel::FCycleTriangulator::BuildSegmentIfNeeded

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.cpp, строка 1813 · function

```
bool UE::CADKernel::FCycleTriangulator::BuildSegmentIfNeeded(FIsoNode * NodeA,FIsoNode * NodeB)
```

AST · строки 1813–1817

```
1815 Объявляет — FIsoSegment* ABSegment = NodeA->GetSegmentConnectedTo(NodeB);
1816 Возвращает BuildSegmentIfNeeded(NodeA, NodeB, ABSegment)
```

<a id="sym-1274441"></a>

## UE::CADKernel::FCycleTriangulator::BuildSegmentIfNeeded

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.cpp, строка 1819 · function

```
bool UE::CADKernel::FCycleTriangulator::BuildSegmentIfNeeded(FIsoNode * NodeA,FIsoNode * NodeB,FIsoSegment * ABSegment)
```

AST · строки 1819–1857

```
1821 Если (ABSegment)
1823   Если (ABSegment->IsFirstNode(NodeA))
1825     Если (ABSegment->HasTriangleOnLeft())
1827       Возвращает false
1829     Вызывает ABSegment->SetHasTriangleOnLeft()
1831   Иначе
1833     Если (ABSegment->HasTriangleOnRight())
1835       Возвращает false
1837     Вызывает ABSegment->SetHasTriangleOnRight()
1840 Иначе
1842   Объявляет — FIsoSegment& NewSegment = IsoSegmentFactory.New();
1843   Вызывает NewSegment.Init(*NodeA, *NodeB, ESegmentType::Unknown)
1844   Если (!NewSegment.ConnectToNode())
1846     Вызывает IsoSegmentFactory.DeleteEntity(&NewSegment)
1847     Возвращает false
1849   Вызывает NewSegment.SetHasTriangleOnLeft()
1850   Вызывает SegmentStack.Add(&NewSegment)
1852   Записывает в bNeedIntersectionToolUpdate значение true
1853   Вызывает CycleIntersectionTool.AddSegment(NewSegment)
1856 Возвращает true
```

<a id="sym-1274442"></a>

## UE::CADKernel::FCycleTriangulator::SortCycleIntersectionToolIfNeeded

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.cpp, строка 1859 · function

```
void UE::CADKernel::FCycleTriangulator::SortCycleIntersectionToolIfNeeded()
```

AST · строки 1859–1867

```
1861 Если (!bNeedIntersectionToolUpdate)
1863   Завершает вызов без значения
1865 Вызывает CycleIntersectionTool.Sort()
1866 Записывает в bNeedIntersectionToolUpdate значение false
```

<a id="sym-1274443"></a>

## UE::CADKernel::FCycleTriangulator::CleanContext

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.cpp, строка 1869 · function

```
void UE::CADKernel::FCycleTriangulator::CleanContext()
```

AST · строки 1869–1891

```
1871 Записывает в bAcuteTriangle значение false
1873 Записывает в SubCycleNodeCount значение 0
1874 Вызывает SubCycleNodes.Reset()
1875 Вызывает CandidateNodes.Reset()
1877 Записывает в ExtremityCandidateNodes[0] значение nullptr
1878 Записывает в ExtremityCandidateNodes[1] значение nullptr
1880 Вызывает PolygonNodes.Reset()
1881 Вызывает NodeToIntersection.Reset()
1883 Вызывает VertexIndexToSlopes.Reset()
1885 Записывает в FirstSideStartIndex значение -1
1886 Записывает в FirstSideEndIndex значение -1
1887 Записывает в TriangleThirdIndex значение -1
1888 Записывает в FirstSideStartNode значение nullptr
1889 Записывает в FirstSideEndNode значение nullptr
1890 Записывает в TriangleThirdNode значение nullptr
```

<a id="sym-1274444"></a>

## UE::CADKernel::FCandidateNode::FCandidateNode

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.h, строка 30 · prototype

```
UE::CADKernel::FCandidateNode::FCandidateNode()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1274445"></a>

## UE::CADKernel::FCandidateNode::FCandidateNode

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.h, строка 31 · function

```
UE::CADKernel::FCandidateNode::FCandidateNode(FIsoNode * InNode,double InSlopeAtStartNode,double InSlopeAtEndNode,int32 InIndex)
```

AST · строки 31–37

```
32 Инициализирует — :Node(InNode) , SlopeAtStartNode(InSlopeAtStartNode) , SlopeAtEndNode(InSlopeAtEndNode) , Index(InIndex) , bIsValid(false)
37 Пустое тело функции.
```

<a id="sym-1274446"></a>

## UE::CADKernel::FAdditionalIso::FAdditionalIso

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.h, строка 55 · function

```
UE::CADKernel::FAdditionalIso::FAdditionalIso(int32 InStartIndex,int32 InEndIndex,FIsoNode * InStartNode,FIsoNode * InEndNode)
```

AST · строки 55–60

```
56 Инициализирует — : StartIndex(InStartIndex) , StartNode(InStartNode) , EndIndex(InEndIndex) , EndNode(InEndNode)
60 Пустое тело функции.
```

<a id="sym-1274447"></a>

## UE::CADKernel::FAdditionalIso::CandidateNodeCount

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.h, строка 62 · function

```
int32 UE::CADKernel::FAdditionalIso::CandidateNodeCount()
```

AST · строки 62–65

```
64 Возвращает (Nodes[0] ? 1 : 0) + (Nodes[1] ? 1 : 0)
```

<a id="sym-1274448"></a>

## UE::CADKernel::FAdditionalIso::AddTo

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.h, строка 67 · function

```
void UE::CADKernel::FAdditionalIso::AddTo(TArray<FIsoNode * > & PolygonNodes)
```

AST · строки 67–76

```
69 Цикл — for(int32 Index = 0; Index < 2; Index++)
71   Если (Nodes[Index])
73     Вызывает PolygonNodes.Add(Nodes[Index])
```

<a id="sym-1274449"></a>

## UE::CADKernel::FAdditionalIso::RemoveCandidate

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.h, строка 78 · function

```
void UE::CADKernel::FAdditionalIso::RemoveCandidate(int32 Index)
```

AST · строки 78–83

```
80 Записывает в NodeIndices[Index] значение -1
81 Записывает в Nodes[Index] значение nullptr
82 Записывает в EquilateralCriteria[Index] значение Slope::TwoPiSlope
```

<a id="sym-1274450"></a>

## UE::CADKernel::FAdditionalIso::Reset

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.h, строка 85 · function

```
void UE::CADKernel::FAdditionalIso::Reset()
```

AST · строки 85–94

```
87 Записывает в NodeIndices[0] значение -1
88 Записывает в NodeIndices[1] значение -1
89 Записывает в Nodes[0] значение nullptr
90 Записывает в Nodes[1] значение nullptr
91 Записывает в EquilateralCriteria[0] значение Slope::TwoPiSlope
92 Записывает в EquilateralCriteria[1] значение Slope::TwoPiSlope
93 Записывает в bForceNodes значение false
```

<a id="sym-1274451"></a>

## UE::CADKernel::FAdditionalIso::RemoveCandidateIfPresent

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.h, строка 96 · function

```
void UE::CADKernel::FAdditionalIso::RemoveCandidateIfPresent(FIsoNode * ForbiddenNode)
```

AST · строки 96–106

```
98 Цикл — for (int32 Index = 0; Index < 2; Index++)
100   Если (Nodes[Index] == ForbiddenNode)
102     Вызывает RemoveCandidate(Index)
103     Записывает в bForceNodes значение false
```

<a id="sym-1274452"></a>

## UE::CADKernel::FCycleTriangulator::FCycleTriangulator

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.h, строка 167 · prototype

```
UE::CADKernel::FCycleTriangulator::FCycleTriangulator(FIsoTriangulator & IsoTriangulator,const TArray<FIsoSegment * > & InCycle,const TArray<bool> & InCycleOrientation)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274384)

<a id="sym-1274453"></a>

## UE::CADKernel::FCycleTriangulator::MeshCycle

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.h, строка 169 · prototype

```
bool UE::CADKernel::FCycleTriangulator::MeshCycle()
```

[Разбор связанной реализации](symbols-1275.md#sym-1274385)

<a id="sym-1274454"></a>

## UE::CADKernel::FCycleTriangulator::CanCycleBeMeshed

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.h, строка 172 · prototype

```
bool UE::CADKernel::FCycleTriangulator::CanCycleBeMeshed()
```

[Разбор связанной реализации](symbols-1275.md#sym-1274432)

<a id="sym-1274455"></a>

## UE::CADKernel::FCycleTriangulator::FindNextSegment

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.h, строка 173 · prototype

```
FIsoSegment * UE::CADKernel::FCycleTriangulator::FindNextSegment(const FIsoSegment * StartSegment,const FIsoNode * StartNode,SlopeMethod GetSlope) const
```

[Разбор связанной реализации](symbols-1275.md#sym-1274433)

<a id="sym-1274456"></a>

## UE::CADKernel::FCycleTriangulator::InitializeArrays

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.h, строка 175 · prototype

```
void UE::CADKernel::FCycleTriangulator::InitializeArrays()
```

[Разбор связанной реализации](symbols-1275.md#sym-1274434)

<a id="sym-1274457"></a>

## UE::CADKernel::FCycleTriangulator::CleanContext

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.h, строка 176 · prototype

```
void UE::CADKernel::FCycleTriangulator::CleanContext()
```

[Разбор связанной реализации](symbols-1275.md#sym-1274443)

<a id="sym-1274458"></a>

## UE::CADKernel::FCycleTriangulator::InitializeCycleForMeshing

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.h, строка 177 · prototype

```
void UE::CADKernel::FCycleTriangulator::InitializeCycleForMeshing()
```

[Разбор связанной реализации](symbols-1275.md#sym-1274435)

<a id="sym-1274459"></a>

## UE::CADKernel::FCycleTriangulator::FillSegmentStack

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.h, строка 178 · prototype

```
void UE::CADKernel::FCycleTriangulator::FillSegmentStack()
```

[Разбор связанной реализации](symbols-1275.md#sym-1274437)

<a id="sym-1274460"></a>

## UE::CADKernel::FCycleTriangulator::BuildTheBestPolygon

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.h, строка 180 · prototype

```
bool UE::CADKernel::FCycleTriangulator::BuildTheBestPolygon(FIsoSegment * SegmentToMesh,bool bOrientation)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274417)

<a id="sym-1274461"></a>

## UE::CADKernel::FCycleTriangulator::NextIndex

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.h, строка 182 · function

```
int32 UE::CADKernel::FCycleTriangulator::NextIndex(int32 Index)
```

AST · строки 182–185

```
184 Возвращает (Index + 1) == SubCycleNodeCount ? 0 : Index + 1
```

<a id="sym-1274462"></a>

## UE::CADKernel::FCycleTriangulator::PreviousIndex

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.h, строка 187 · function

```
int32 UE::CADKernel::FCycleTriangulator::PreviousIndex(int32 Index)
```

AST · строки 187–190

```
189 Возвращает Index == 0 ? SubCycleNodeCount - 1 : Index - 1
```

<a id="sym-1274463"></a>

## UE::CADKernel::FCycleTriangulator::FindTheCycleToMesh

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.h, строка 196 · prototype

```
bool UE::CADKernel::FCycleTriangulator::FindTheCycleToMesh(FIsoSegment * Segment,bool bOrientation,int32 & StartIndexForMinLength)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274386)

Комментарий исходника

```
Find all potential candidate nodes
Find the node with the smallest slope between its adjacent segments
```

<a id="sym-1274464"></a>

## UE::CADKernel::FCycleTriangulator::FindTheBestAcuteTriangle

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.h, строка 198 · prototype

```
bool UE::CADKernel::FCycleTriangulator::FindTheBestAcuteTriangle()
```

[Разбор связанной реализации](symbols-1275.md#sym-1274389)

<a id="sym-1274465"></a>

## UE::CADKernel::FCycleTriangulator::FindCandidateNodes

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.h, строка 204 · prototype

```
bool UE::CADKernel::FCycleTriangulator::FindCandidateNodes(int32 StartIndex)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274395)

Комментарий исходника

```
Find all potential candidate nodes i.e. Nodes that can be linked with the Segment to build a valid triangle without intersection with other segments
The candidates are saved in PotentialCandidateNodes
```

<a id="sym-1274466"></a>

## UE::CADKernel::FCycleTriangulator::FindTheBestCandidateNode

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.h, строка 206 · prototype

```
bool UE::CADKernel::FCycleTriangulator::FindTheBestCandidateNode()
```

[Разбор связанной реализации](symbols-1275.md#sym-1274396)

<a id="sym-1274467"></a>

## UE::CADKernel::FCycleTriangulator::BuildTheBestPolygonFromTheSelectedTriangle

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.h, строка 208 · prototype

```
bool UE::CADKernel::FCycleTriangulator::BuildTheBestPolygonFromTheSelectedTriangle()
```

[Разбор связанной реализации](symbols-1275.md#sym-1274409)

<a id="sym-1274468"></a>

## UE::CADKernel::FCycleTriangulator::FindComplementaryNodes

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.h, строка 210 · prototype

```
void UE::CADKernel::FCycleTriangulator::FindComplementaryNodes(FAdditionalIso & Side)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274408)

<a id="sym-1274469"></a>

## UE::CADKernel::FCycleTriangulator::ValidateAddNodesAccordingSlopeWithSide

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.h, строка 211 · prototype

```
void UE::CADKernel::FCycleTriangulator::ValidateAddNodesAccordingSlopeWithSide(FAdditionalIso & Side)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274405)

<a id="sym-1274470"></a>

## UE::CADKernel::FCycleTriangulator::ValidateComplementaryNodesWithInsideAndIntersectionsCriteria

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.h, строка 215 · prototype

```
void UE::CADKernel::FCycleTriangulator::ValidateComplementaryNodesWithInsideAndIntersectionsCriteria(FAdditionalIso & Side)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274415)

Комментарий исходника

```
Valid additional nodes i.e. check if they can be added in The Side Of Selected Triangle
```

<a id="sym-1274471"></a>

## UE::CADKernel::FCycleTriangulator::ValidComplementaryNodeOrDeleteIt

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.h, строка 216 · prototype

```
bool UE::CADKernel::FCycleTriangulator::ValidComplementaryNodeOrDeleteIt(FAdditionalIso & Side,int32 Index)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274411)

<a id="sym-1274472"></a>

## UE::CADKernel::FCycleTriangulator::IsInnerSideSegmentInsideCycle

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.h, строка 217 · prototype

```
bool UE::CADKernel::FCycleTriangulator::IsInnerSideSegmentInsideCycle(FAdditionalIso & Side)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274413)

<a id="sym-1274473"></a>

## UE::CADKernel::FCycleTriangulator::SelectFinalNodes

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.h, строка 219 · prototype

```
void UE::CADKernel::FCycleTriangulator::SelectFinalNodes(FAdditionalIso & Side1,FAdditionalIso & Side2)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274406)

<a id="sym-1274474"></a>

## UE::CADKernel::FCycleTriangulator::ComputeSideCandidateEquilateralCriteria

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.h, строка 220 · prototype

```
void UE::CADKernel::FCycleTriangulator::ComputeSideCandidateEquilateralCriteria(FAdditionalIso & Side)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274416)

<a id="sym-1274475"></a>

## UE::CADKernel::FCycleTriangulator::BuildTriangle

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.h, строка 222 · prototype

```
bool UE::CADKernel::FCycleTriangulator::BuildTriangle(TArray<FIsoNode * > & CandidatNodes)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274420)

<a id="sym-1274476"></a>

## UE::CADKernel::FCycleTriangulator::BuildQuadrilateral

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.h, строка 224 · prototype

```
bool UE::CADKernel::FCycleTriangulator::BuildQuadrilateral(TArray<FIsoNode * > & CandidatNodes)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274422)

<a id="sym-1274477"></a>

## UE::CADKernel::FCycleTriangulator::BuildPentagon

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.h, строка 225 · prototype

```
bool UE::CADKernel::FCycleTriangulator::BuildPentagon(TArray<FIsoNode * > & CandidatNodes)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274421)

<a id="sym-1274478"></a>

## UE::CADKernel::FCycleTriangulator::BuildSmallPolygon

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.h, строка 227 · prototype

```
bool UE::CADKernel::FCycleTriangulator::BuildSmallPolygon(TArray<FIsoNode * > & CandidatNodes,bool bCheckIntersectionWithIso)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274419)

<a id="sym-1274479"></a>

## UE::CADKernel::FCycleTriangulator::BuildSegmentIfNeeded

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.h, строка 230 · prototype

```
bool UE::CADKernel::FCycleTriangulator::BuildSegmentIfNeeded(TArray<FIsoNode * > & CandidatNodes)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274439)

<a id="sym-1274480"></a>

## UE::CADKernel::FCycleTriangulator::BuildSegmentIfNeeded

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.h, строка 231 · prototype

```
bool UE::CADKernel::FCycleTriangulator::BuildSegmentIfNeeded(FIsoNode * NodeA,FIsoNode * NodeB)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274440)

<a id="sym-1274481"></a>

## UE::CADKernel::FCycleTriangulator::BuildSegmentIfNeeded

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.h, строка 232 · prototype

```
bool UE::CADKernel::FCycleTriangulator::BuildSegmentIfNeeded(FIsoNode * NodeA,FIsoNode * NodeB,FIsoSegment * ABSegment)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274441)

<a id="sym-1274482"></a>

## UE::CADKernel::FCycleTriangulator::SortCycleIntersectionToolIfNeeded

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.h, строка 234 · prototype

```
void UE::CADKernel::FCycleTriangulator::SortCycleIntersectionToolIfNeeded()
```

[Разбор связанной реализации](symbols-1275.md#sym-1274442)

<a id="sym-1274483"></a>

## UE::CADKernel::FCycleTriangulator::IsIntersectingIso

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.h, строка 236 · function

```
int32 UE::CADKernel::FCycleTriangulator::IsIntersectingIso(const TArray<FIsoNode * > & Nodes)
```

AST · строки 236–249

```
238 Цикл — for (int32 IndexA = 0; IndexA < Nodes.Num() - 1; ++IndexA)
240   Цикл — for (int32 IndexB = IndexA + 1; IndexB < Nodes.Num() - 1; ++IndexB)
242     Если (InnerToOuterIsoSegmentsIntersectionTool.DoesIntersect(*Nodes[IndexA], *Nodes[IndexB]))
244       Возвращает true
248 Возвращает false
```

<a id="sym-1274484"></a>

## UE::CADKernel::FCycleTriangulator::CountIntersectionWithIso

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.h, строка 251 · function

```
int32 UE::CADKernel::FCycleTriangulator::CountIntersectionWithIso()
```

AST · строки 251–278

```
253 Записывает в FirstSideStartNode значение SubCycleNodes[FirstSideStartIndex]
254 Записывает в FirstSideEndNode значение SubCycleNodes[FirstSideEndIndex]
256 Вызывает NodeToIntersection.Reserve(CandidateNodes.Num())
257 Объявляет — int32 Max = 0;
258 Цикл — for (int32 Index = 0; Index < CandidateNodes.Num(); ++Index)
260   Объявляет — FCandidateNode& CNode = CandidateNodes[Index];
261   Если (!CNode.bIsValid)
263     Переходит к следующей итерации — continue;
266   Объявляет — const FIsoNode* Node = CNode.Node;
268   Объявляет — int32 IntersectionCount = InnerToOuterIsoSegmentsIntersectionTool.CountIntersections(*FirstSideStartNode, *Node);
269   Записывает в IntersectionCount значение FMath::Max(IntersectionCount, InnerToOuterIsoSegmentsIntersectionTool.CountIntersections(*FirstSideEndNode, *Node))
271   Вызывает NodeToIntersection.Emplace(&CNode, IntersectionCount)
272   Если (Max < IntersectionCount)
274     Записывает в Max значение IntersectionCount
277 Возвращает Max
```

<a id="sym-1274485"></a>

## UE::CADKernel::FCycleTriangulator::ConfirmIntersection

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.h, строка 283 · prototype

```
bool UE::CADKernel::FCycleTriangulator::ConfirmIntersection(const FIsoNode * Start,const FIsoNode * End,const FIsoNode * Candidate,const FIsoSegment * IntersectedSegment) const
```

[Разбор связанной реализации](symbols-1275.md#sym-1274388)

Комментарий исходника

```
In case of intersection with the loop, confirm that it was a real intersection and not a nearly parallel segment
```

<a id="sym-1274486"></a>

## UE::CADKernel::Polygon::ENUM_CLASS_FLAGS

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.h, строка 323 · prototype

```
UE::CADKernel::Polygon::ENUM_CLASS_FLAGS(EPentagon)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1274487"></a>

## UE::CADKernel::Polygon::MeshTriangle

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.h, строка 339 · prototype

```
void UE::CADKernel::Polygon::MeshTriangle(const FGrid & Grid,FIsoNode ** Nodes,FFaceMesh & Mesh)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274423)

<a id="sym-1274488"></a>

## UE::CADKernel::Polygon::MeshQuadrilateral

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.h, строка 340 · prototype

```
void UE::CADKernel::Polygon::MeshQuadrilateral(const FGrid & Grid,FIsoNode ** Nodes,FFaceMesh & Mesh)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274424)

<a id="sym-1274489"></a>

## UE::CADKernel::Polygon::MeshPentagon

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/CycleTriangulator.h, строка 341 · prototype

```
void UE::CADKernel::Polygon::MeshPentagon(const FGrid & Grid,FIsoNode ** Nodes,FFaceMesh & Mesh)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274425)

<a id="sym-1274490"></a>

## UE::CADKernel::IsoTriangulatorImpl::LimitValueMin

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator.cpp, строка 33 · function

```
const double UE::CADKernel::IsoTriangulatorImpl::LimitValueMin(double Slope)
```

AST · строки 33–36

```
35 Возвращает Slope - MaxSlopeToBeIso
```

<a id="sym-1274491"></a>

## UE::CADKernel::IsoTriangulatorImpl::LimitValueMax

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator.cpp, строка 38 · function

```
const double UE::CADKernel::IsoTriangulatorImpl::LimitValueMax(double Slope)
```

AST · строки 38–41

```
40 Возвращает Slope + MaxSlopeToBeIso
```

<a id="sym-1274492"></a>

## UE::CADKernel::IsoTriangulatorImpl::FCandidateSegment::FCandidateSegment

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator.cpp, строка 49 · function

```
UE::CADKernel::IsoTriangulatorImpl::FCandidateSegment::FCandidateSegment(const FGrid & Grid,FLoopNode & Node1,FLoopNode & Node2)
```

AST · строки 49–54

```
50 Инициализирует — : StartNode(Node1) , EndNode(Node2)
53 Записывает в Length значение FVector2d::Distance(Node1.Get2DPoint(EGridSpace::UniformScaled, Grid), Node2.Get2DPoint(EGridSpace::UniformScaled, Grid))
```

<a id="sym-1274493"></a>

## UE::CADKernel::FIsoTriangulator::FIsoTriangulator

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator.cpp, строка 59 · function

```
UE::CADKernel::FIsoTriangulator::FIsoTriangulator(FGrid & InGrid,FFaceMesh & OutMesh,const FMeshingTolerances & InTolerances)
```

AST с фрагментами · строки 59–81

```
60 Инициализирует — : Grid(InGrid) , Mesh(OutMesh) , LoopSegmentsIntersectionTool(InGrid, InTolerances.GeometricTolerance) , InnerSegmentsIntersectionTool(InGrid, InTolerances.GeometricTolerance) , InnerToOuterIsoSegmentsIntersectionTool(InGrid, InTolerances.GeometricTolerance) , ThinZoneIntersectionTool(InGrid, InTolerances.GeometricTolerance) , Tolerances(InTolerances)
68 Вызывает FinalInnerSegments.Reserve(3 * Grid.InnerNodesCount())
69 Вызывает IndexOfLowerLeftInnerNodeSurroundingALoop.Reserve(Grid.GetLoopCount())
71 Ветка препроцессора — #ifdef DEBUG_ISOTRIANGULATOR
73   Ветка препроцессора — #ifdef DEBUG_ONLY_SURFACE_TO_DEBUG
74     Если (Grid.GetFace().GetId() == FaceToDebug)
74       Операция — 
77   Записывает в bDisplay значение true
```

<a id="sym-1274494"></a>

## UE::CADKernel::FIsoTriangulator::Triangulate

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator.cpp, строка 83 · function

```
bool UE::CADKernel::FIsoTriangulator::Triangulate()
```

AST · строки 83–146

```
85 Объявляет — EGridSpace DisplaySpace = EGridSpace::UniformScaled;
91 Вызывает BuildNodes()
93 Вызывает FillMeshNodes()
94 Вызывает BuildLoopSegments()
96 Объявляет — FLoopCleaner LoopCleaner(*this);
97 Если (!LoopCleaner.Run())
99   Вызывает UE_LOGF(LogCADKernelBase, Warning, "The meshing of the surface %d failed due to a degenerated loop\n", Grid.GetFace().GetId())
100   Возвращает false
104 Вызывает LoopSegmentsIntersectionTool.Empty(LoopSegments.Num())
105 Вызывает LoopSegmentsIntersectionTool.AddSegments(LoopSegments)
106 Вызывает LoopSegmentsIntersectionTool.Sort()
108 Вызывает GetThinZonesMesh()
110 Вызывает LoopSegmentsIntersectionTool.AddSegments(ThinZoneSegments)
111 Вызывает LoopSegmentsIntersectionTool.Sort()
113 Вызывает FinalToLoops.Append(ThinZoneSegments)
116 Вызывает BuildInnerSegments()
121 Вызывает BuildInnerSegmentsIntersectionTool()
131 Вызывает ConnectCellLoops()
133 Вызывает SelectSegmentsToLinkInnerToLoop()
140 Вызывает TriangulateOverCycle(EGridSpace::Scaled)
143 Вызывает TriangulateInnerNodes()
145 Возвращает true
```

<a id="sym-1274495"></a>

## UE::CADKernel::FIsoTriangulator::BuildNodes

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator.cpp, строка 148 · function

```
void UE::CADKernel::FIsoTriangulator::BuildNodes()
```

AST · строки 148–193

```
150 Записывает в LoopNodeCount значение 0
151 Перебор — for (const TArray<FVector2d>& LoopPoints : Grid.GetLoops2D(EGridSpace::Default2D))
153   Обновляет LoopNodeCount операцией += с (int32)LoopPoints.Num()
155 Вызывает LoopStartIndex.Reserve(Grid.GetLoops2D(EGridSpace::Default2D).Num())
156 Вызывает LoopNodes.Reserve((int32)(LoopNodeCount * 1.2 + 5))
159 Объявляет — int32 NodeIndex = 0;
160 Объявляет — int32 LoopIndex = 0;
161 Перебор — for (const TArray<FVector2d>& LoopPoints : Grid.GetLoops2D(EGridSpace::Default2D))
163   Вызывает LoopStartIndex.Add(LoopNodeCount)
164   Объявляет — const TArray<int32>& LoopIds = Grid.GetNodeIdsOfFaceLoops()[LoopIndex];
165   Объявляет — FLoopNode* NextNode = nullptr;
166   Объявляет — FLoopNode* FirstNode = &LoopNodes.Emplace_GetRef(LoopIndex, 0, NodeIndex++, LoopIds[0]);
167   Объявляет — FLoopNode* PreviousNode = FirstNode;
168   Цикл — for (int32 Index = 1; Index < LoopPoints.Num(); ++Index)
170     Записывает в NextNode значение &LoopNodes.Emplace_GetRef(LoopIndex, Index, NodeIndex++, LoopIds[Index])
171     Вызывает PreviousNode->SetNextConnectedNode(NextNode)
172     Вызывает NextNode->SetPreviousConnectedNode(PreviousNode)
173     Записывает в PreviousNode значение NextNode
175   Вызывает PreviousNode->SetNextConnectedNode(FirstNode)
176   Вызывает FirstNode->SetPreviousConnectedNode(PreviousNode)
177   Операция — LoopIndex++
181 Вызывает InnerNodes.Reserve(Grid.InnerNodesCount())
182 Вызывает GlobalIndexToIsoInnerNodes.Init(nullptr, Grid.GetTotalCuttingCount())
184 Записывает в InnerNodeCount значение 0
185 Цикл — for (int32 Index = 0; Index < (int32)Grid.GetTotalCuttingCount(); ++Index)
187   Если (Grid.IsNodeInsideAndMeshable(Index))
189     Объявляет — FIsoInnerNode& Node = InnerNodes.Emplace_GetRef(Index, NodeIndex++, InnerNodeCount++);
190     Записывает в GlobalIndexToIsoInnerNodes[Index] значение &Node
```

<a id="sym-1274496"></a>

## UE::CADKernel::FIsoTriangulator::FillMeshNodes

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator.cpp, строка 195 · function

```
void UE::CADKernel::FIsoTriangulator::FillMeshNodes()
```

AST · строки 195–249

```
197 Объявляет — int32 TriangleNum = 50 + (int32)((2 * InnerNodeCount + LoopNodeCount) * 1.1);
198 Вызывает Mesh.Init(TriangleNum, InnerNodeCount + LoopNodeCount)
200 Объявляет — TArray<FVector>& InnerNodeCoordinates = Mesh.GetNodeCoordinates();
201 Вызывает InnerNodeCoordinates.Reserve(InnerNodeCount)
202 Цикл — for (int32 Index = 0; Index < (int32)Grid.GetInner3DPoints().Num(); ++Index)
204   Если (Grid.IsNodeInsideAndMeshable(Index))
206     Вызывает InnerNodeCoordinates.Emplace(Grid.GetInner3DPoints()[Index])
210 Объявляет — int32 StartId = Mesh.RegisterCoordinates();
211 Перебор — for (FIsoInnerNode& Node : InnerNodes)
213   Вызывает Node.OffsetId(StartId)
216 Вызывает Mesh.VerticesGlobalIndex.SetNum(InnerNodeCount + LoopNodeCount)
217 Объявляет — int32 Index = 0;
218 Перебор — for (FLoopNode& Node : LoopNodes)
220   Записывает в Mesh.VerticesGlobalIndex[Index++] значение Node.GetNodeId()
223 Перебор — for (FIsoInnerNode& Node : InnerNodes)
225   Записывает в Mesh.VerticesGlobalIndex[Index++] значение Node.GetNodeId()
228 Перебор — for (FLoopNode& Node : LoopNodes)
230   Вызывает Mesh.Normals.Emplace(Node.GetNormal(Grid))
233 Перебор — for (FIsoInnerNode& Node : InnerNodes)
235   Вызывает Mesh.Normals.Emplace(Node.GetNormal(Grid))
238 Перебор — for (FLoopNode& Node : LoopNodes)
240   Объявляет — const FVector2d& UVCoordinate = Node.Get2DPoint(EGridSpace::Scaled, Grid);
241   Вызывает Mesh.UVMap.Emplace(UVCoordinate.X, UVCoordinate.Y)
244 Перебор — for (FIsoInnerNode& Node : InnerNodes)
246   Объявляет — const FVector2d& UVCoordinate = Node.Get2DPoint(EGridSpace::Scaled, Grid);
247   Вызывает Mesh.UVMap.Emplace(UVCoordinate.X, UVCoordinate.Y)
```

<a id="sym-1274497"></a>

## UE::CADKernel::FIsoTriangulator::BuildLoopSegments

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator.cpp, строка 251 · function

```
void UE::CADKernel::FIsoTriangulator::BuildLoopSegments()
```

AST · строки 251–274

```
253 Вызывает LoopSegments.Reserve(LoopNodeCount)
255 Объявляет — int32 LoopIndex = 0;
256 Перебор — for (FLoopNode& Node : LoopNodes)
258   Если (Node.IsDelete())
260     Переходит к следующей итерации — continue;
263   Объявляет — FIsoSegment& Segment = IsoSegmentFactory.New();
264   Вызывает Segment.Init(Node, Node.GetNextNode(), ESegmentType::Loop)
265   Если (Segment.ConnectToNode())
267     Вызывает LoopSegments.Add(&Segment)
269   Иначе
271     Вызывает IsoSegmentFactory.DeleteEntity(&Segment)
```

<a id="sym-1274498"></a>

## UE::CADKernel::FIsoTriangulator::GetThinZonesMesh

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator.cpp, строка 276 · function

```
void UE::CADKernel::FIsoTriangulator::GetThinZonesMesh()
```

AST · строки 276–297

```
278 Объявляет — TMap<int32, FLoopNode*> IndexToNode;
279 Перебор — for (FLoopNode& Node : LoopNodes)
281   Если (Node.IsDelete())
283     Переходит к следующей итерации — continue;
286   Вызывает IndexToNode.Add(Node.GetNodeId(), &Node)
290 Перебор — for (const FThinZone2D& ThinZone : Grid.GetFace().GetThinZones())
292   Вызывает GetThinZoneMesh(IndexToNode, ThinZone)
296 Вызывает ThinZoneIntersectionTool.Empty(0)
```

<a id="sym-1274499"></a>

## UE::CADKernel::FIsoTriangulator::GetThinZoneMesh

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator.cpp, строка 299 · function

```
void UE::CADKernel::FIsoTriangulator::GetThinZoneMesh(const TMap<int32,FLoopNode * > & IndexToNode,const FThinZone2D & ThinZone)
```

AST · строки 299–432

```
301 Объявляет — using namespace IsoTriangulatorImpl;
303 Объявляет — TArray<TPair<int32, FPairOfIndex>> CrossZoneElements;
304 Объявляет — TArray<FCandidateSegment> MeshOfThinZones;
306 Объявляет — FAddMeshNodeFunc AddElement = [&CrossZoneElements](const int32 NodeIndice, const FVector2d& MeshNode2D, double MeshingTolerance3D, const FEdgeSegment& EdgeSegment, const FPairOfIndex& OppositeNodeIndices) { if (CrossZoneElements.Num() && CrossZoneElements.Last().Key == NodeIndice) { CrossZoneElements.Last().Value.Add(OppositeNodeIndices); } else { CrossZoneElements.Emplace(NodeIndice, OppositeNodeIndices); } };
318 Объявляет — FReserveContainerFunc Reserve = [&CrossZoneElements](int32 MeshVertexCount) { CrossZoneElements.Reserve(CrossZoneElements.Num() + MeshVertexCount); };
323 Вызывает ThinZone.GetFirstSide().GetExistingMeshNodes(Grid.GetFace(), Mesh.GetMeshModel(), Reserve, AddElement, /*bWithTolerance*/ false)
324 Вызывает ThinZone.GetSecondSide().GetExistingMeshNodes(Grid.GetFace(), Mesh.GetMeshModel(), Reserve, AddElement, /*bWithTolerance*/ false)
326 Вызывает MeshOfThinZones.Reserve(CrossZoneElements.Num() * 2)
328 Объявляет — TFunction<void(FLoopNode*, FLoopNode*)> AddSegmentFromNode = [&MeshOfThinZones, this](FLoopNode* NodeA, FLoopNode* NodeB) { if (!NodeA) { return; } if (!NodeB) { return; } if (&NodeA->GetPreviousNode() == NodeB || &NodeB->GetNextNode() == NodeA) { return; } if (NodeA->GetSegmentConnectedTo(NodeB)) { return; } const FVector2d& CoordinateA = NodeA->Get2DPoint(EGridSpace::UniformScaled, Grid); const FVector2d& CoordinateB = NodeB->Get2DPoint(EGridSpace::UniformScaled, Grid); // Is Outside and not too flat at Node1 const double FlatAngle = 0.1; if (NodeA->IsSegmentBeInsideFace(CoordinateB, Grid, FlatAngle)) { return; } // Is Outside and not too flat at Node2 if (NodeB->IsSegmentBeInsideFace(CoordinateA, Grid, FlatAngle)) { return; } MeshOfThinZones.Emplace(Grid, *NodeA, *NodeB); };
369 Объявляет — TFunction<void(int32, int32)> AddSegment = [&IndexToNode, AddSegmentFromNode](int32 IndexNodeA, int32 IndexNodeB) { if (IndexNodeA < 0 || IndexNodeB < 0) { return; } if (IndexNodeA == IndexNodeB) { return; } FLoopNode* const* NodeA = IndexToNode.Find(IndexNodeA); FLoopNode* const* NodeB = IndexToNode.Find(IndexNodeB); if (NodeA && NodeB) { AddSegmentFromNode(*NodeA, *NodeB); } };
389 Перебор — for (const TPair<int32, FPairOfIndex>& CrossZoneElement : CrossZoneElements)
391   Вызывает AddSegment(CrossZoneElement.Key, CrossZoneElement.Value[0])
392   Вызывает AddSegment(CrossZoneElement.Key, CrossZoneElement.Value[1])
395 Вызывает Algo::Sort(MeshOfThinZones, [](const FCandidateSegment& SegmentA, const FCandidateSegment& SegmentB) { return SegmentA.Length < SegmentB.Length; })
397 Вызывает ThinZoneIntersectionTool.Reserve(ThinZoneIntersectionTool.Count() + MeshOfThinZones.Num())
399 Перебор — for (FCandidateSegment& CandidateSegment : MeshOfThinZones)
401   Если (FIsoSegment::IsItAlreadyDefined(&CandidateSegment.StartNode, &CandidateSegment.EndNode))
403     Переходит к следующей итерации — continue;
406   Если (LoopSegmentsIntersectionTool.DoesIntersect(CandidateSegment.StartNode, CandidateSegment.EndNode))
408     Переходит к следующей итерации — continue;
411   Если (ThinZoneIntersectionTool.DoesIntersect(CandidateSegment.StartNode, CandidateSegment.EndNode))
413     Переходит к следующей итерации — continue;
416   Объявляет — FIsoSegment& Segment = IsoSegmentFactory.New();
417   Вызывает Segment.Init(CandidateSegment.StartNode, CandidateSegment.EndNode, ESegmentType::ThinZone)
419   Если (Segment.ConnectToNode())
421     Вызывает CandidateSegment.StartNode.SetThinZoneNodeMarker()
422     Вызывает CandidateSegment.EndNode.SetThinZoneNodeMarker()
423     Вызывает Segment.SetFinalMarker()
424     Вызывает ThinZoneSegments.Add(&Segment)
425     Вызывает ThinZoneIntersectionTool.AddSegment(Segment)
427   Иначе
429     Вызывает IsoSegmentFactory.DeleteEntity(&Segment)
```

<a id="sym-1274500"></a>

## UE::CADKernel::FIsoTriangulator::GetThinZoneMesh::__anonfeac152c0102

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator.cpp, строка 307 · function

```
UE::CADKernel::FIsoTriangulator::GetThinZoneMesh::__anonfeac152c0102(const int32 NodeIndice, const FVector2d& MeshNode2D, double MeshingTolerance3D, const FEdgeSegment& EdgeSegment, const FPairOfIndex& OppositeNodeIndices)
```

Лямбда AST · строки 307–316

```
306 Захват лямбды — [&CrossZoneElements]
308 Если (CrossZoneElements.Num() && CrossZoneElements.Last().Key == NodeIndice)
310   Вызывает CrossZoneElements.Last().Value.Add(OppositeNodeIndices)
312 Иначе
314   Вызывает CrossZoneElements.Emplace(NodeIndice, OppositeNodeIndices)
```

<a id="sym-1274501"></a>

## UE::CADKernel::FIsoTriangulator::GetThinZoneMesh::__anonfeac152c0202

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator.cpp, строка 319 · function

```
UE::CADKernel::FIsoTriangulator::GetThinZoneMesh::__anonfeac152c0202(int32 MeshVertexCount)
```

Лямбда AST · строки 319–321

```
318 Захват лямбды — [&CrossZoneElements]
320 Вызывает CrossZoneElements.Reserve(CrossZoneElements.Num() + MeshVertexCount)
```

<a id="sym-1274502"></a>

## UE::CADKernel::FIsoTriangulator::GetThinZoneMesh::__anonfeac152c0302

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator.cpp, строка 329 · function

```
UE::CADKernel::FIsoTriangulator::GetThinZoneMesh::__anonfeac152c0302(FLoopNode* NodeA, FLoopNode* NodeB)
```

Лямбда AST · строки 329–367

```
328 Захват лямбды — [&MeshOfThinZones, this]
330 Если (!NodeA)
332   Завершает вызов без значения
335 Если (!NodeB)
337   Завершает вызов без значения
340 Если (&NodeA->GetPreviousNode() == NodeB || &NodeB->GetNextNode() == NodeA)
342   Завершает вызов без значения
345 Если (NodeA->GetSegmentConnectedTo(NodeB))
347   Завершает вызов без значения
350 Объявляет — const FVector2d& CoordinateA = NodeA->Get2DPoint(EGridSpace::UniformScaled, Grid);
351 Объявляет — const FVector2d& CoordinateB = NodeB->Get2DPoint(EGridSpace::UniformScaled, Grid);
354 Объявляет — const double FlatAngle = 0.1;
355 Если (NodeA->IsSegmentBeInsideFace(CoordinateB, Grid, FlatAngle))
357   Завершает вызов без значения
361 Если (NodeB->IsSegmentBeInsideFace(CoordinateA, Grid, FlatAngle))
363   Завершает вызов без значения
366 Вызывает MeshOfThinZones.Emplace(Grid, *NodeA, *NodeB)
```

<a id="sym-1274503"></a>

## UE::CADKernel::FIsoTriangulator::GetThinZoneMesh::__anonfeac152c0402

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator.cpp, строка 370 · function

```
UE::CADKernel::FIsoTriangulator::GetThinZoneMesh::__anonfeac152c0402(int32 IndexNodeA, int32 IndexNodeB)
```

Лямбда AST · строки 370–387

```
369 Захват лямбды — [&IndexToNode, AddSegmentFromNode]
371 Если (IndexNodeA < 0 || IndexNodeB < 0)
373   Завершает вызов без значения
376 Если (IndexNodeA == IndexNodeB)
378   Завершает вызов без значения
381 Объявляет — FLoopNode* const* NodeA = IndexToNode.Find(IndexNodeA);
382 Объявляет — FLoopNode* const* NodeB = IndexToNode.Find(IndexNodeB);
383 Если (NodeA && NodeB)
385   Вызывает AddSegmentFromNode(*NodeA, *NodeB)
```

<a id="sym-1274504"></a>

## UE::CADKernel::FIsoTriangulator::GetThinZoneMesh::__anonfeac152c0502

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator.cpp, строка 395 · function

```
UE::CADKernel::FIsoTriangulator::GetThinZoneMesh::__anonfeac152c0502(const FCandidateSegment& SegmentA, const FCandidateSegment& SegmentB)
```

Лямбда AST · строки 395–395

```
395 Захват лямбды — []
395 Возвращает SegmentA.Length < SegmentB.Length
```

<a id="sym-1274505"></a>

## UE::CADKernel::FIsoTriangulator::BuildInnerSegments

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator.cpp, строка 434 · function

```
void UE::CADKernel::FIsoTriangulator::BuildInnerSegments()
```

AST · строки 434–599

```
438 Объявляет — int32 NumU = Grid.GetCuttingCount(EIso::IsoU);
439 Объявляет — int32 NumV = Grid.GetCuttingCount(EIso::IsoV);
441 Вызывает LoopSegmentsIntersectionTool.Reserve(InnerSegmentsIntersectionTool.Count())
451 Объявляет — TFunction<bool(const FVector2d&, const FVector2d&, const ESegmentType, const double)> AlmostHitsLoop = [&](const FVector2d& Node1, const FVector2d& Node2, const ESegmentType InType, const double Tolerance) -> bool { if (InType == ESegmentType::IsoV) { for (const TArray<FVector2d>& Loop : Grid.GetLoops2D(EGridSpace::UniformScaled)) { for (const FVector2d& LoopPoint : Loop) { if (FMath::IsNearlyEqual(LoopPoint.Y, Node1.Y, Tolerance)) { if (Node1.X - DOUBLE_SMALL_NUMBER < LoopPoint.X && LoopPoint.X < Node2.X + DOUBLE_SMALL_NUMBER) { return true; } } } } } else { for (const TArray<FVector2d>& Loop : Grid.GetLoops2D(EGridSpace::UniformScaled)) { for (const FVector2d& LoopPoint : Loop) { if (FMath::IsNearlyEqual(LoopPoint.X, Node1.X, Tolerance)) { if (Node1.Y - DOUBLE_SMALL_NUMBER < LoopPoint.Y && LoopPoint.Y < Node2.Y + DOUBLE_SMALL_NUMBER) { return true; } } } } } return false; };
488 Объявляет — TFunction<void(const int32, const int32, const ESegmentType)> AddToInnerToOuterSegmentsIntersectionTool = [&](const int32 IndexNode1, const int32 IndexNode2, const ESegmentType InType) { const FVector2d& Point1 = Grid.GetInner2DPoint(EGridSpace::UniformScaled, IndexNode1); const FVector2d& Point2 = Grid.GetInner2DPoint(EGridSpace::UniformScaled, IndexNode2); InnerToOuterIsoSegmentsIntersectionTool.AddIsoSegment(Point1, Point2, InType); };
496 Объявляет — TFunction<void(const int32, const int32, const ESegmentType)> AddToInnerSegments = [&](const int32 IndexNode1, const int32 IndexNode2, const ESegmentType InType) { FIsoInnerNode& Node1 = *GlobalIndexToIsoInnerNodes[IndexNode1]; FIsoInnerNode& Node2 = *GlobalIndexToIsoInnerNodes[IndexNode2]; FIsoSegment& Segment = IsoSegmentFactory.New(); Segment.Init(Node1, Node2, InType); if (Segment.ConnectToNode()) { FinalInnerSegments.Add(&Segment); } else { IsoSegmentFactory.DeleteEntity(&Segment); } };
512 Объявляет — TFunction<void(const int32, const int32, const ESegmentType, const double)> BuildSegmentIfValid = [&](const int32 IndexNode1, const int32 IndexNode2, const ESegmentType InType, const double Tolerance) { if (Grid.IsNodeOusideFaceButClose(IndexNode1) && Grid.IsNodeOusideFaceButClose(IndexNode2)) { AddToInnerToOuterSegmentsIntersectionTool(IndexNode1, IndexNode2, InType); return; } if (Grid.IsNodeOutsideFace(IndexNode1) && Grid.IsNodeOutsideFace(IndexNode2)) { return; } if (Grid.IsNodeInsideAndCloseToLoop(IndexNode1) && Grid.IsNodeInsideAndCloseToLoop(IndexNode2)) { if (LoopSegmentsIntersectionTool.DoesIntersect(Grid.GetInner2DPoint(EGridSpace::UniformScaled, IndexNode1), Grid.GetInner2DPoint(EGridSpace::UniformScaled, IndexNode2)) || AlmostHitsLoop(Grid.GetInner2DPoint(EGridSpace::UniformScaled, IndexNode1), Grid.GetInner2DPoint(EGridSpace::UniformScaled, IndexNode2), InType, Tolerance)) { AddToInnerToOuterSegmentsIntersectionTool(IndexNode1, IndexNode2, InType); } else { AddToInnerSegments(IndexNode1, IndexNode2, InType); } return; } if (Grid.IsNodeInsideAndMeshable(IndexNode1) && Grid.IsNodeInsideAndMeshable(IndexNode2)) { AddToInnerSegments(IndexNode1, IndexNode2, InType); return; } if (Grid.IsNodeInsideButTooCloseToLoop(IndexNode1) && Grid.IsNodeInsideButTooCloseToLoop(IndexNode2)) { return; } AddToInnerToOuterSegmentsIntersectionTool(IndexNode1, IndexNode2, InType); };
554 Объявляет — TFunction<const TArray<double>(const TArray<double>&)> ComputeLocalTolerance = [](const TArray<double>& UniformCutting) -> const TArray<double> { const int32 Num = UniformCutting.Num(); TArray<double> TolerancesAlongU; TArray<double> Temp; TolerancesAlongU.Reserve(Num); Temp.Reserve(Num); for (int32 Index = 1; Index < Num; Index++) { Temp.Add((UniformCutting[Index] - UniformCutting[Index - 1])); } TolerancesAlongU.Add(Temp[0] * 0.1); for (int32 Index = 1; Index < Num - 1; Index++) { TolerancesAlongU.Add((Temp[Index] + Temp[Index - 1]) * 0.05); } TolerancesAlongU.Add(Temp.Last() * 0.1); return MoveTemp(TolerancesAlongU); };
576 Объявляет — TArray<double> TolerancesAlongU = ComputeLocalTolerance(Grid.GetUniformCuttingCoordinatesAlongIso(EIso::IsoU));
577 Цикл — for (int32 UIndex = 0; UIndex < NumU; UIndex++)
579   Цикл — for (int32 VIndex = 0; VIndex < NumV - 1; VIndex++)
581     Вызывает BuildSegmentIfValid(Grid.GobalIndex(UIndex, VIndex), Grid.GobalIndex(UIndex, VIndex + 1), ESegmentType::IsoU, TolerancesAlongU[UIndex])
588 Объявляет — TArray<double> TolerancesAlongV = ComputeLocalTolerance(Grid.GetUniformCuttingCoordinatesAlongIso(EIso::IsoV));
589 Цикл — for (int32 VIndex = 0; VIndex < NumV; VIndex++)
591   Цикл — for (int32 UIndex = 0; UIndex < NumU - 1; UIndex++)
593     Вызывает BuildSegmentIfValid(Grid.GobalIndex(UIndex, VIndex), Grid.GobalIndex(UIndex + 1, VIndex), ESegmentType::IsoV, TolerancesAlongV[VIndex])
598 Вызывает InnerToOuterIsoSegmentsIntersectionTool.Sort()
```

<a id="sym-1274506"></a>

## UE::CADKernel::FIsoTriangulator::BuildInnerSegments::__anonfeac152c0602

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator.cpp, строка 452 · function

```
bool UE::CADKernel::FIsoTriangulator::BuildInnerSegments::__anonfeac152c0602(const FVector2d& Node1, const FVector2d& Node2, const ESegmentType InType, const double Tolerance)
```

Лямбда AST · строки 452–486

```
451 Захват лямбды — [&]
453 Если (InType == ESegmentType::IsoV)
455   Перебор — for (const TArray<FVector2d>& Loop : Grid.GetLoops2D(EGridSpace::UniformScaled))
457     Перебор — for (const FVector2d& LoopPoint : Loop)
459       Если (FMath::IsNearlyEqual(LoopPoint.Y, Node1.Y, Tolerance))
461         Если (Node1.X - DOUBLE_SMALL_NUMBER < LoopPoint.X && LoopPoint.X < Node2.X + DOUBLE_SMALL_NUMBER)
463           Возвращает true
469 Иначе
471   Перебор — for (const TArray<FVector2d>& Loop : Grid.GetLoops2D(EGridSpace::UniformScaled))
473     Перебор — for (const FVector2d& LoopPoint : Loop)
475       Если (FMath::IsNearlyEqual(LoopPoint.X, Node1.X, Tolerance))
477         Если (Node1.Y - DOUBLE_SMALL_NUMBER < LoopPoint.Y && LoopPoint.Y < Node2.Y + DOUBLE_SMALL_NUMBER)
479           Возвращает true
485 Возвращает false
```

<a id="sym-1274507"></a>

## UE::CADKernel::FIsoTriangulator::BuildInnerSegments::__anonfeac152c0702

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator.cpp, строка 489 · function

```
UE::CADKernel::FIsoTriangulator::BuildInnerSegments::__anonfeac152c0702(const int32 IndexNode1, const int32 IndexNode2, const ESegmentType InType)
```

Лямбда AST · строки 489–494

```
488 Захват лямбды — [&]
490 Объявляет — const FVector2d& Point1 = Grid.GetInner2DPoint(EGridSpace::UniformScaled, IndexNode1);
491 Объявляет — const FVector2d& Point2 = Grid.GetInner2DPoint(EGridSpace::UniformScaled, IndexNode2);
493 Вызывает InnerToOuterIsoSegmentsIntersectionTool.AddIsoSegment(Point1, Point2, InType)
```

<a id="sym-1274508"></a>

## UE::CADKernel::FIsoTriangulator::BuildInnerSegments::__anonfeac152c0802

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator.cpp, строка 497 · function

```
UE::CADKernel::FIsoTriangulator::BuildInnerSegments::__anonfeac152c0802(const int32 IndexNode1, const int32 IndexNode2, const ESegmentType InType)
```

Лямбда AST · строки 497–510

```
496 Захват лямбды — [&]
498 Объявляет — FIsoInnerNode& Node1 = *GlobalIndexToIsoInnerNodes[IndexNode1];
499 Объявляет — FIsoInnerNode& Node2 = *GlobalIndexToIsoInnerNodes[IndexNode2];
500 Объявляет — FIsoSegment& Segment = IsoSegmentFactory.New();
501 Вызывает Segment.Init(Node1, Node2, InType)
502 Если (Segment.ConnectToNode())
504   Вызывает FinalInnerSegments.Add(&Segment)
506 Иначе
508   Вызывает IsoSegmentFactory.DeleteEntity(&Segment)
```

<a id="sym-1274509"></a>

## UE::CADKernel::FIsoTriangulator::BuildInnerSegments::__anonfeac152c0902

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator.cpp, строка 513 · function

```
UE::CADKernel::FIsoTriangulator::BuildInnerSegments::__anonfeac152c0902(const int32 IndexNode1, const int32 IndexNode2, const ESegmentType InType, const double Tolerance)
```

Лямбда AST · строки 513–552

```
512 Захват лямбды — [&]
514 Если (Grid.IsNodeOusideFaceButClose(IndexNode1) && Grid.IsNodeOusideFaceButClose(IndexNode2))
516   Вызывает AddToInnerToOuterSegmentsIntersectionTool(IndexNode1, IndexNode2, InType)
517   Завершает вызов без значения
520 Если (Grid.IsNodeOutsideFace(IndexNode1) && Grid.IsNodeOutsideFace(IndexNode2))
522   Завершает вызов без значения
525 Если (Grid.IsNodeInsideAndCloseToLoop(IndexNode1) && Grid.IsNodeInsideAndCloseToLoop(IndexNode2))
527   Если (LoopSegmentsIntersectionTool.DoesIntersect(Grid.GetInner2DPoint(EGridSpace::UniformScaled, IndexNode1), Grid.GetInner2DPoint(EGridSpace::UniformScaled, IndexNode2)) || AlmostHitsLoop(Grid.GetInner2DPoint(EGridSpace::UniformScaled, IndexNode1), Grid.GetInner2DPoint(EGridSpace::UniformScaled, IndexNode2), InType, Tolerance))
530     Вызывает AddToInnerToOuterSegmentsIntersectionTool(IndexNode1, IndexNode2, InType)
532   Иначе
534     Вызывает AddToInnerSegments(IndexNode1, IndexNode2, InType)
537   Завершает вызов без значения
540 Если (Grid.IsNodeInsideAndMeshable(IndexNode1) && Grid.IsNodeInsideAndMeshable(IndexNode2))
542   Вызывает AddToInnerSegments(IndexNode1, IndexNode2, InType)
543   Завершает вызов без значения
546 Если (Grid.IsNodeInsideButTooCloseToLoop(IndexNode1) && Grid.IsNodeInsideButTooCloseToLoop(IndexNode2))
548   Завершает вызов без значения
551 Вызывает AddToInnerToOuterSegmentsIntersectionTool(IndexNode1, IndexNode2, InType)
```

<a id="sym-1274510"></a>

## UE::CADKernel::FIsoTriangulator::BuildInnerSegments::__anonfeac152c0a02

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator.cpp, строка 555 · function

```
const TArray<double> UE::CADKernel::FIsoTriangulator::BuildInnerSegments::__anonfeac152c0a02(const TArray<double>& UniformCutting)
```

Лямбда AST · строки 555–572

```
554 Захват лямбды — []
556 Объявляет — const int32 Num = UniformCutting.Num();
557 Объявляет — TArray<double> TolerancesAlongU;
558 Объявляет — TArray<double> Temp;
559 Вызывает TolerancesAlongU.Reserve(Num)
560 Вызывает Temp.Reserve(Num)
561 Цикл — for (int32 Index = 1; Index < Num; Index++)
563   Вызывает Temp.Add((UniformCutting[Index] - UniformCutting[Index - 1]))
565 Вызывает TolerancesAlongU.Add(Temp[0] * 0.1)
566 Цикл — for (int32 Index = 1; Index < Num - 1; Index++)
568   Вызывает TolerancesAlongU.Add((Temp[Index] + Temp[Index - 1]) * 0.05)
570 Вызывает TolerancesAlongU.Add(Temp.Last() * 0.1)
571 Возвращает MoveTemp(TolerancesAlongU)
```

<a id="sym-1274511"></a>

## UE::CADKernel::FIsoTriangulator::BuildInnerSegmentsIntersectionTool

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator.cpp, строка 601 · function

```
void UE::CADKernel::FIsoTriangulator::BuildInnerSegmentsIntersectionTool()
```

AST · строки 601–699

```
628 Объявляет — int32 NumU = Grid.GetCuttingCount(EIso::IsoU);
629 Объявляет — int32 NumV = Grid.GetCuttingCount(EIso::IsoV);
631 Объявляет — TArray<uint8> Pixel;
632 Вызывает Pixel.Init(0, Grid.GetTotalCuttingCount())
635 Цикл — for (int32 IndexV = 0, Index = 0; IndexV < NumV; ++IndexV)
637   Цикл — for (int32 IndexU = 0; IndexU < NumU; ++IndexU, ++Index)
639     Если (!Grid.IsNodeInsideAndMeshable(Index))
641       Переходит к следующей итерации — continue;
644     Если (!GlobalIndexToIsoInnerNodes[Index]->IsLinkedToNextU())
646       Записывает в Pixel[Index] значение true
647       Записывает в Pixel[Index - NumU] значение true
650     Если (!GlobalIndexToIsoInnerNodes[Index]->IsLinkedToPreviousU())
652       Записывает в Pixel[Index - 1] значение true
653       Записывает в Pixel[Index - 1 - NumU] значение true
656     Если (!GlobalIndexToIsoInnerNodes[Index]->IsLinkedToNextV())
658       Записывает в Pixel[Index] значение true
659       Записывает в Pixel[Index - 1] значение true
662     Если (!GlobalIndexToIsoInnerNodes[Index]->IsLinkedToPreviousV())
664       Записывает в Pixel[Index - NumU] значение true
665       Записывает в Pixel[Index - NumU - 1] значение true
672 Вызывает InnerSegmentsIntersectionTool.Reserve((int32)FinalInnerSegments.Num())
674 Перебор — for (FIsoSegment* Segment : FinalInnerSegments)
676   Объявляет — int32 IndexFirstNode = Segment->GetFirstNode().GetIndex();
677   Объявляет — int32 IndexSecondNode = 0;
678   Выбор ветви — switch (Segment->GetType())
680     Ветка ESegmentType::IsoU
681       Записывает в IndexSecondNode значение IndexFirstNode - NumU
682       Выходит из ближайшего цикла или switch — break;
683     Ветка ESegmentType::IsoV
684       Записывает в IndexSecondNode значение IndexFirstNode - 1
685       Выходит из ближайшего цикла или switch — break;
686     Ветка default
687       Вызывает ensureCADKernel(false)
689   Если (Pixel[IndexFirstNode] || Pixel[IndexSecondNode])
691     Вызывает InnerSegmentsIntersectionTool.AddSegment(*Segment)
695 Вызывает FindInnerGridCellSurroundingSmallLoop()
698 Вызывает InnerSegmentsIntersectionTool.Sort()
```

<a id="sym-1274512"></a>

## UE::CADKernel::FIsoTriangulator::ConnectCellLoops

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator.cpp, строка 708 · function

```
void UE::CADKernel::FIsoTriangulator::ConnectCellLoops()
```

AST · строки 708–737

```
710 Объявляет — TArray<FCell> Cells;
711 Вызывает FindCellContainingBoundaryNodes(Cells)
713 Перебор — for (FCell& Cell : Cells)
715   Вызывает InitCellCorners(Cell)
716   Вызывает Cell.InitLoopConnexions()
719 Вызывает InnerToLoopCandidateSegments.Reserve(Cells.Num() * 2)
721 Вызывает FinalToLoops.Reserve(LoopNodeCount + InnerNodeCount)
722 Перебор — for (FCell& Cell : Cells)
724   Если (Cell.CellLoops.Num())
726     Вызывает Cell.FindCandidateToConnectLoopsByNeighborhood()
728     Вызывает FindCandidateToConnectCellCornerToLoops(Cell)
730     Вызывает Cell.SelectSegmentToConnectLoops(IsoSegmentFactory)
731     Вызывает Cell.SelectSegmentToConnectLoopToCorner(IsoSegmentFactory)
732     Вызывает Cell.CheckAllLoopsConnectedTogetherAndConnect()
735   Вызывает FinalToLoops.Append(Cell.FinalSegments)
```

<a id="sym-1274513"></a>

## UE::CADKernel::FIsoTriangulator::FindCellContainingBoundaryNodes

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator.cpp, строка 739 · function

```
void UE::CADKernel::FIsoTriangulator::FindCellContainingBoundaryNodes(TArray<FCell> & Cells)
```

AST · строки 739–822

```
741 Объявляет — TArray<int32> NodeToCellIndices;
742 Объявляет — TArray<int32> SortedIndex;
744 Объявляет — const int32 CountU = Grid.GetCuttingCount(EIso::IsoU);
745 Объявляет — const int32 CountV = Grid.GetCuttingCount(EIso::IsoV);
746 Объявляет — const int32 MaxUV = Grid.GetTotalCuttingCount();
748 Объявляет — const TArray<double>& IsoUCoordinates = Grid.GetUniformCuttingCoordinatesAlongIso(EIso::IsoU);
749 Объявляет — const TArray<double>& IsoVCoordinates = Grid.GetUniformCuttingCoordinatesAlongIso(EIso::IsoV);
751 Вызывает NodeToCellIndices.Reserve(LoopNodeCount)
753 Объявляет — int32 IndexU = 0;
754 Объявляет — int32 IndexV = 0;
755 Объявляет — int32 Index = 0;
756 Объявляет — int32 DeletedNodeCount = 0;
758 Перебор — for (const FLoopNode& LoopPoint : LoopNodes)
760   Если (!LoopPoint.IsDelete())
762     Объявляет — const FVector2d& Coordinate = LoopPoint.Get2DPoint(EGridSpace::UniformScaled, Grid);
763     Вызывает ArrayUtils::FindCoordinateIndex(IsoUCoordinates, Coordinate.X, IndexU)
764     Вызывает ArrayUtils::FindCoordinateIndex(IsoVCoordinates, Coordinate.Y, IndexV)
766     Вызывает NodeToCellIndices.Emplace(IndexV * CountU + IndexU)
768   Иначе
770     Операция — DeletedNodeCount++
771     Вызывает NodeToCellIndices.Emplace(MaxUV)
773   Вызывает SortedIndex.Emplace(Index++)
776 Вызывает Algo::Sort(SortedIndex, [&](const int32& Index1, const int32& Index2) { return (NodeToCellIndices[Index1] < NodeToCellIndices[Index2]); })
781 Вызывает SortedIndex.SetNum(SortedIndex.Num() - DeletedNodeCount)
784 Объявляет — int32 CountOfCellsFilled = 1;
786 Объявляет — int32 CellIndex = NodeToCellIndices[0];
787 Перебор — for (int32 Index : SortedIndex)
789   Если (CellIndex != NodeToCellIndices[Index])
791     Записывает в CellIndex значение NodeToCellIndices[Index]
792     Операция — CountOfCellsFilled++
799 Вызывает Cells.Reserve(CountOfCellsFilled)
800 Объявляет — int32 CellIndex = NodeToCellIndices[SortedIndex[0]];
801 Объявляет — TArray<FLoopNode*> CellNodes;
802 Вызывает CellNodes.Reserve(LoopNodeCount)
804 Перебор — for (int32 Index : SortedIndex)
806   Если (CellIndex != NodeToCellIndices[Index])
808     Вызывает Cells.Emplace(CellIndex, CellNodes, *this)
810     Записывает в CellIndex значение NodeToCellIndices[Index]
811     Вызывает CellNodes.Reset(LoopNodeCount)
814   Объявляет — FLoopNode& LoopNode = LoopNodes[Index];
815   Если (!LoopNode.IsDelete())
817     Вызывает CellNodes.Add(&LoopNode)
820 Вызывает Cells.Emplace(CellIndex, CellNodes, *this)
```

<a id="sym-1274514"></a>

## UE::CADKernel::FIsoTriangulator::FindCellContainingBoundaryNodes::__anonfeac152c0b02

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator.cpp, строка 777 · function

```
UE::CADKernel::FIsoTriangulator::FindCellContainingBoundaryNodes::__anonfeac152c0b02(const int32& Index1, const int32& Index2)
```

Лямбда AST · строки 777–779

```
776 Захват лямбды — [&]
778 Возвращает (NodeToCellIndices[Index1] < NodeToCellIndices[Index2])
```

<a id="sym-1274515"></a>

## UE::CADKernel::FIsoTriangulator::CanCycleBeMeshed

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator.cpp, строка 824 · function

```
bool UE::CADKernel::FIsoTriangulator::CanCycleBeMeshed(const TArray<FIsoSegment * > & Cycle,FIntersectionSegmentTool & CycleIntersectionTool)
```

AST · строки 824–839

```
826 Объявляет — bool bHasSelfIntersection = true;
828 Перебор — for (const FIsoSegment* Segment : Cycle)
830   Если (CycleIntersectionTool.DoesIntersect(*Segment))
832     Вызывает UE_LOGF(LogCADKernelBase, Warning, "A cycle of the surface %d is in self intersecting. The mesh of this sector is canceled.\n", Grid.GetFace().GetId())
834     Возвращает false
838 Возвращает true
```

<a id="sym-1274516"></a>

## UE::CADKernel::FIsoTriangulator::MeshCycle

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator.cpp, строка 841 · function

```
void UE::CADKernel::FIsoTriangulator::MeshCycle(const TArray<FIsoSegment * > & Cycle,const TArray<bool> & CycleOrientation)
```

AST · строки 841–856

```
843 Выбор ветви — switch (Cycle.Num())
845   Ветка 2
846     Завершает вызов без значения
847   Ветка 3
848     Возвращает MeshCycleOf<3>(Cycle, CycleOrientation, Polygon::MeshTriangle)
849   Ветка 4
850     Возвращает MeshCycleOf<4>(Cycle, CycleOrientation, Polygon::MeshQuadrilateral)
851   Ветка 5
852     Возвращает MeshCycleOf<5>(Cycle, CycleOrientation, Polygon::MeshPentagon)
853   Ветка default
854     Вызывает MeshLargeCycle(Cycle, CycleOrientation)
```

<a id="sym-1274517"></a>

## UE::CADKernel::FIsoTriangulator::MeshLargeCycle

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator.cpp, строка 858 · function

```
void UE::CADKernel::FIsoTriangulator::MeshLargeCycle(const TArray<FIsoSegment * > & Cycle,const TArray<bool> & CycleOrientation)
```

AST · строки 858–862

```
860 Объявляет — FCycleTriangulator CycleTriangulator(*this, Cycle, CycleOrientation);
861 Вызывает CycleTriangulator.MeshCycle()
```

<a id="sym-1274518"></a>

## UE::CADKernel::FIsoTriangulator::FindInnerGridCellSurroundingSmallLoop

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator.cpp, строка 876 · function

```
void UE::CADKernel::FIsoTriangulator::FindInnerGridCellSurroundingSmallLoop()
```

AST · строки 876–981

```
878 Если (GlobalIndexToIsoInnerNodes.Num() == 0)
881   Завершает вызов без значения
885 Объявляет — int32 NumU = Grid.GetCuttingCount(EIso::IsoU);
886 Объявляет — int32 NumV = Grid.GetCuttingCount(EIso::IsoV);
887 Объявляет — const TArray<double>& UCoordinates = Grid.GetCuttingCoordinatesAlongIso(EIso::IsoU);
888 Объявляет — const TArray<double>& VCoordinates = Grid.GetCuttingCoordinatesAlongIso(EIso::IsoV);
890 Объявляет — const TArray<TArray<FVector2d>>& Loops = Grid.GetLoops2D(EGridSpace::Default2D);
891 Цикл — for (int32 LoopIndex = 1; LoopIndex < Loops.Num(); ++LoopIndex)
893   Объявляет — FVector2d FirstPoint = Loops[LoopIndex][0];
895   Объявляет — int32 IndexU = 0;
896   Цикл — for (; IndexU < NumU - 1; ++IndexU)
898     Если ((FirstPoint.X > UCoordinates[IndexU]) && (FirstPoint.X < UCoordinates[IndexU + 1] + DOUBLE_SMALL_NUMBER))
900       Выходит из ближайшего цикла или switch — break;
904   Объявляет — int32 IndexV = 0;
905   Цикл — for (; IndexV < NumV - 1; ++IndexV)
907     Если ((FirstPoint.Y > VCoordinates[IndexV]) && (FirstPoint.Y < VCoordinates[IndexV + 1] + DOUBLE_SMALL_NUMBER))
909       Выходит из ближайшего цикла или switch — break;
913   Объявляет — double UMin = UCoordinates[IndexU];
914   Объявляет — double UMax = UCoordinates[IndexU + 1] + DOUBLE_SMALL_NUMBER;
915   Объявляет — double VMin = VCoordinates[IndexV];
916   Объявляет — double VMax = VCoordinates[IndexV + 1] + DOUBLE_SMALL_NUMBER;
918   Объявляет — bool bBoudardyIsSurrounded = true;
919   Перебор — for (const FVector2d& LoopPoint : Loops[LoopIndex])
921     Если (LoopPoint.X < UMin || LoopPoint.X > UMax || LoopPoint.Y < VMin || LoopPoint.Y > VMax)
923       Записывает в bBoudardyIsSurrounded значение false
924       Выходит из ближайшего цикла или switch — break;
928   Если (bBoudardyIsSurrounded)
930     Объявляет — int32 Index = IndexV * NumU + IndexU;
931     Вызывает IndexOfLowerLeftInnerNodeSurroundingALoop.Add((int32)Index)
933     Объявляет — FIsoInnerNode* Node = GlobalIndexToIsoInnerNodes[Index];
934     Если (Node == nullptr)
936       Записывает в Node значение GlobalIndexToIsoInnerNodes[Index + 1]
938     Если (Node != nullptr)
940       Перебор — for (FIsoSegment* Segment : Node->GetConnectedSegments())
942         Если (Segment->GetType() == ESegmentType::IsoU)
944           Если (Segment->GetSecondNode().GetIndex() == Index + 1)
946             Вызывает InnerSegmentsIntersectionTool.AddSegment(*Segment)
949         Иначе
949           Если (Segment->GetSecondNode().GetIndex() == Index + NumU)
951             Вызывает InnerSegmentsIntersectionTool.AddSegment(*Segment)
956     Записывает в Index значение (IndexV + 1) * NumU + IndexU + 1
957     Записывает в Node значение GlobalIndexToIsoInnerNodes[Index]
958     Если (Node == nullptr)
960       Записывает в Node значение GlobalIndexToIsoInnerNodes[Index - 1]
962     Если (Node != nullptr)
964       Перебор — for (FIsoSegment* Segment : Node->GetConnectedSegments())
966         Если (Segment->GetType() == ESegmentType::IsoU)
968           Если (Segment->GetFirstNode().GetIndex() == Index - 1)
970             Вызывает InnerSegmentsIntersectionTool.AddSegment(*Segment)
973         Иначе
973           Если (Segment->GetFirstNode().GetIndex() == Index - NumU)
975             Вызывает InnerSegmentsIntersectionTool.AddSegment(*Segment)
```

<a id="sym-1274519"></a>

## UE::CADKernel::FIsoTriangulator::TriangulateOverCycle

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator.cpp, строка 983 · function

```
void UE::CADKernel::FIsoTriangulator::TriangulateOverCycle(const EGridSpace Space)
```

AST · строки 983–1036

```
985 Объявляет — TArray<FIsoSegment*> Cycle;
986 Вызывает Cycle.Reserve(100)
987 Объявляет — TArray<bool> CycleOrientation;
988 Вызывает CycleOrientation.Reserve(100)
991 Перебор — for (FIsoSegment* Segment : LoopSegments)
993   Если (!Segment->HasCycleOnLeft())
995     Вызывает Cycle.Empty()
996     Вызывает CycleOrientation.Empty()
997     Объявляет — bool bLeftSide = true;
998     Если (!FindCycle(Segment, bLeftSide, Cycle, CycleOrientation))
1000       Переходит к следующей итерации — continue;
1003     Вызывает MeshCycle(Cycle, CycleOrientation)
1008 Перебор — for (FIsoSegment* Segment : FinalToLoops)
1010   Если (!Segment->HasCycleOnLeft())
1012     Вызывает Cycle.Empty()
1013     Вызывает CycleOrientation.Empty()
1014     Объявляет — bool bLeftSide = true;
1015     Если (!FindCycle(Segment, bLeftSide, Cycle, CycleOrientation))
1017       Переходит к следующей итерации — continue;
1020     Вызывает MeshCycle(Cycle, CycleOrientation)
1023   Если (!Segment->HasCycleOnRight())
1025     Вызывает Cycle.Empty()
1026     Вызывает CycleOrientation.Empty()
1027     Объявляет — bool bLeftSide = false;
1028     Если (!FindCycle(Segment, bLeftSide, Cycle, CycleOrientation))
1030       Переходит к следующей итерации — continue;
1033     Вызывает MeshCycle(Cycle, CycleOrientation)
```

<a id="sym-1274520"></a>

## UE::CADKernel::FIsoTriangulator::FindCycle

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator.cpp, строка 1038 · function

```
bool UE::CADKernel::FIsoTriangulator::FindCycle(FIsoSegment * StartSegment,bool LeftSide,TArray<FIsoSegment * > & Cycle,TArray<bool> & CycleOrientation)
```

AST · строки 1038–1099

```
1040 Вызывает Cycle.Empty()
1041 Вызывает CycleOrientation.Empty()
1043 Объявляет — FIsoSegment* Segment = StartSegment;
1044 Объявляет — FIsoNode* Node;
1046 Если (LeftSide)
1048   Вызывает Segment->SetHaveCycleOnLeft()
1049   Записывает в Node значение &StartSegment->GetSecondNode()
1051 Иначе
1053   Вызывает Segment->SetHaveCycleOnRight()
1054   Записывает в Node значение &StartSegment->GetFirstNode()
1057 Вызывает Cycle.Add(StartSegment)
1058 Вызывает CycleOrientation.Add(LeftSide)
1059 Записывает в Segment значение StartSegment
1061 Цикл — for (;;)
1063   Записывает в Segment значение FindNextSegment(EGridSpace::UniformScaled, Segment, Node, ClockwiseSlope)
1064   Если (Segment == nullptr)
1066     Вызывает Cycle.Empty()
1067     Выходит из ближайшего цикла или switch — break;
1070   Если (Segment == StartSegment)
1072     Выходит из ближайшего цикла или switch — break;
1075   Вызывает Cycle.Add(Segment)
1077   Если (&Segment->GetFirstNode() == Node)
1079     Если (Segment->HasCycleOnLeft())
1081       Возвращает false
1083     Вызывает Segment->SetHaveCycleOnLeft()
1084     Записывает в Node значение &Segment->GetSecondNode()
1085     Вызывает CycleOrientation.Add(true)
1087   Иначе
1089     Если (Segment->HasCycleOnRight())
1091       Возвращает false
1093     Вызывает Segment->SetHaveCycleOnRight()
1094     Записывает в Node значение &Segment->GetFirstNode()
1095     Вызывает CycleOrientation.Add(false)
1098 Возвращает true
```

<a id="sym-1274521"></a>

## UE::CADKernel::FIsoTriangulator::FindNextSegment

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator.cpp, строка 1101 · function

```
FIsoSegment * UE::CADKernel::FIsoTriangulator::FindNextSegment(EGridSpace Space,const FIsoSegment * StartSegment,const FIsoNode * StartNode,SlopeMethod GetSlope) const
```

AST · строки 1101–1129

```
1103 Объявляет — const FVector2d& StartPoint = StartNode->Get2DPoint(Space, Grid);
1104 Объявляет — const FVector2d& EndPoint = (StartNode == &StartSegment->GetFirstNode()) ? StartSegment->GetSecondNode().Get2DPoint(Space, Grid) : StartSegment->GetFirstNode().Get2DPoint(Space, Grid);
1106 Объявляет — double ReferenceSlope = ComputePositiveSlope(StartPoint, EndPoint, 0);
1108 Объявляет — double MaxSlope = 8.1;
1109 Объявляет — FIsoSegment* NextSegment = nullptr;
1111 Перебор — for (FIsoSegment* Segment : StartNode->GetConnectedSegments())
1113   Объявляет — const FVector2d& OtherPoint = (StartNode == &Segment->GetFirstNode()) ? Segment->GetSecondNode().Get2DPoint(Space, Grid) : Segment->GetFirstNode().Get2DPoint(Space, Grid);
1115   Объявляет — double Slope = GetSlope(StartPoint, OtherPoint, ReferenceSlope);
1116   Если (Slope < SMALL_NUMBER_SQUARE)
1118     Записывает в Slope значение 8
1121   Если (Slope < MaxSlope || NextSegment == StartSegment)
1123     Записывает в NextSegment значение Segment
1124     Записывает в MaxSlope значение Slope
1128 Возвращает NextSegment
```

<a id="sym-1274522"></a>

## UE::CADKernel::FIsoTriangulator::TriangulateInnerNodes

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator.cpp, строка 1131 · function

```
void UE::CADKernel::FIsoTriangulator::TriangulateInnerNodes()
```

AST · строки 1131–1184

```
1133 Объявляет — int32 NumU = Grid.GetCuttingCount(EIso::IsoU);
1134 Объявляет — int32 NumV = Grid.GetCuttingCount(EIso::IsoV);
1136 Цикл — for (int32 vIndex = 0, Index = 0; vIndex < NumV - 1; vIndex++)
1138   Цикл — for (int32 uIndex = 0; uIndex < NumU - 1; uIndex++, Index++)
1141     Если (!GlobalIndexToIsoInnerNodes[Index] || !GlobalIndexToIsoInnerNodes[Index + 1])
1143       Переходит к следующей итерации — continue;
1147     Если (!GlobalIndexToIsoInnerNodes[Index]->IsLinkedToNextU() || !GlobalIndexToIsoInnerNodes[Index]->IsLinkedToNextV())
1149       Переходит к следующей итерации — continue;
1153     Объявляет — int32 OppositIndex = Index + NumU + 1;
1154     Если (!GlobalIndexToIsoInnerNodes[OppositIndex] || !GlobalIndexToIsoInnerNodes[OppositIndex - 1])
1156       Переходит к следующей итерации — continue;
1160     Если (!GlobalIndexToIsoInnerNodes[OppositIndex]->IsLinkedToPreviousU() || !GlobalIndexToIsoInnerNodes[OppositIndex]->IsLinkedToPreviousV())
1162       Переходит к следующей итерации — continue;
1165     Объявляет — bool bIsSurroundingALoop = false;
1166     Перебор — for (int32 BorderIndex : IndexOfLowerLeftInnerNodeSurroundingALoop)
1168       Если (Index == BorderIndex)
1170         Записывает в bIsSurroundingALoop значение true
1171         Выходит из ближайшего цикла или switch — break;
1174     Если (bIsSurroundingALoop)
1176       Переходит к следующей итерации — continue;
1179     Вызывает Mesh.AddTriangle(GlobalIndexToIsoInnerNodes[Index]->GetGlobalIndex(), GlobalIndexToIsoInnerNodes[Index + 1]->GetGlobalIndex(), GlobalIndexToIsoInnerNodes[OppositIndex]->GetGlobalIndex())
1180     Вызывает Mesh.AddTriangle(GlobalIndexToIsoInnerNodes[OppositIndex]->GetGlobalIndex(), GlobalIndexToIsoInnerNodes[OppositIndex - 1]->GetGlobalIndex(), GlobalIndexToIsoInnerNodes[Index]->GetGlobalIndex())
1182   Операция — Index++
```

<a id="sym-1274523"></a>

## UE::CADKernel::FCell::FindCandidateToConnectLoopsByNeighborhood

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator.cpp, строка 1186 · function

```
void UE::CADKernel::FCell::FindCandidateToConnectLoopsByNeighborhood()
```

AST · строки 1186–1192

```
1188 Перебор — for (FCellConnexion& LoopConnexion : LoopConnexions)
1190   Вызывает TryToConnectTwoSubLoopsWithShortestSegment(LoopConnexion)
```

<a id="sym-1274524"></a>

## UE::CADKernel::FCell::SelectSegmentToConnectLoops

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator.cpp, строка 1194 · function

```
void UE::CADKernel::FCell::SelectSegmentToConnectLoops(TFactory<FIsoSegment> & SegmentFactory)
```

AST · строки 1194–1230

```
1196 Объявляет — TArray<FCellConnexion*> LoopConnexionPtrs;
1197 Вызывает LoopConnexionPtrs.Reserve(LoopConnexions.Num())
1198 Перебор — for (FCellConnexion& Connexion : LoopConnexions)
1200   Если (Connexion.Loop2.IsCellCorner())
1202     Переходит к следующей итерации — continue;
1204   Вызывает LoopConnexionPtrs.Add(&Connexion)
1207 Вызывает Algo::Sort(LoopConnexionPtrs, [&](const FCellConnexion* LoopConnexion1, const FCellConnexion* LoopConnexion2) { return LoopConnexion1->MinDistance < LoopConnexion2->MinDistance; })
1213 Объявляет — const int32 LoopCount = CellLoops.Num();
1214 Перебор — for (FCellConnexion* LoopConnexion : LoopConnexionPtrs)
1216   Если (!LoopConnexion->bIsConnexionWithOuter && LoopConnexion->IsShortestPath(LoopCount))
1218     Вызывает TryToCreateSegment(*LoopConnexion)
1222 Перебор — for (FCellConnexion* LoopConnexion : LoopConnexionPtrs)
1224   Если (LoopConnexion->bIsConnexionWithOuter && LoopConnexion->IsShortestPathToOuterLoop(LoopCount))
1226     Вызывает TryToCreateSegment(*LoopConnexion)
```

<a id="sym-1274525"></a>

## UE::CADKernel::FCell::SelectSegmentToConnectLoops::__anonfeac152c0c02

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator.cpp, строка 1208 · function

```
UE::CADKernel::FCell::SelectSegmentToConnectLoops::__anonfeac152c0c02(const FCellConnexion* LoopConnexion1, const FCellConnexion* LoopConnexion2)
```

Лямбда AST · строки 1208–1210

```
1207 Захват лямбды — [&]
1209 Возвращает LoopConnexion1->MinDistance < LoopConnexion2->MinDistance
```

<a id="sym-1274526"></a>

## UE::CADKernel::FCell::SelectSegmentToConnectLoopToCorner

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator.cpp, строка 1232 · function

```
void UE::CADKernel::FCell::SelectSegmentToConnectLoopToCorner(TFactory<FIsoSegment> & SegmentFactory)
```

AST · строки 1232–1284

```
1234 Объявляет — TArray<FCellConnexion*> LoopConnexionPtrs;
1235 Вызывает LoopConnexionPtrs.Reserve(LoopConnexions.Num())
1236 Перебор — for (FCellConnexion& Connexion : LoopConnexions)
1238   Если (Connexion.Loop2.IsCellCorner() && !Connexion.Segment)
1240     Вызывает LoopConnexionPtrs.Add(&Connexion)
1244 Вызывает Algo::Sort(LoopConnexionPtrs, [&](const FCellConnexion* LoopConnexion1, const FCellConnexion* LoopConnexion2) { return LoopConnexion1->MinDistance < LoopConnexion2->MinDistance; })
1250 Объявляет — const int32 LoopCount = CellLoops.Num();
1251 Перебор — for (FCellConnexion* LoopConnexion : LoopConnexionPtrs)
1253   Если (!LoopConnexion->bIsConnexionWithOuter && LoopConnexion->IsShortestPathToCorner(LoopCount))
1255     Вызывает TryToCreateSegment(*LoopConnexion)
1259 Перебор — for (FCellConnexion* LoopConnexion : LoopConnexionPtrs)
1261   Если (LoopConnexion->bIsConnexionWithOuter)
1265     Объявляет — bool bCreateSegment = true;
1266     Перебор — for (const FCellConnexion* Connexion : LoopConnexion->Loop1.Connexions)
1268       Если (Connexion->Segment && Connexion->Segment->IsAFinalSegment())
1270         Объявляет — const FCellLoop& InnerLoop = Connexion->Loop1.bIsOuterLoop ? Connexion->Loop2 : Connexion->Loop1;
1271         Если (!InnerLoop.IsCellCorner())
1273           Записывает в bCreateSegment значение false
1277     Если (bCreateSegment)
1279       Вызывает TryToCreateSegment(*LoopConnexion)
```

<a id="sym-1274527"></a>

## UE::CADKernel::FCell::SelectSegmentToConnectLoopToCorner::__anonfeac152c0d02

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator.cpp, строка 1245 · function

```
UE::CADKernel::FCell::SelectSegmentToConnectLoopToCorner::__anonfeac152c0d02(const FCellConnexion* LoopConnexion1, const FCellConnexion* LoopConnexion2)
```

Лямбда AST · строки 1245–1247

```
1244 Захват лямбды — [&]
1246 Возвращает LoopConnexion1->MinDistance < LoopConnexion2->MinDistance
```

<a id="sym-1274528"></a>

## UE::CADKernel::FCellLoop::PropagateAsConnected

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator.cpp, строка 1286 · function

```
void UE::CADKernel::FCellLoop::PropagateAsConnected()
```

AST · строки 1286–1302

```
1288 Записывает в bIsConnected значение true
1289 Перебор — for (FCellConnexion* Connexion : Connexions)
1291   Если (!Connexion->Segment)
1293     Переходит к следующей итерации — continue;
1296   Объявляет — FCellLoop* OtherCell = Connexion->GetOtherLoop(this);
1297   Если (!OtherCell->bIsConnected)
1299     Вызывает OtherCell->PropagateAsConnected()
```

<a id="sym-1274529"></a>

## UE::CADKernel::FCell::CheckAllLoopsConnectedTogetherAndConnect

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator.cpp, строка 1304 · function

```
void UE::CADKernel::FCell::CheckAllLoopsConnectedTogetherAndConnect()
```

AST · строки 1304–1318

```
1306 Перебор — for (FCellCorner& CellCorner : CellCorners)
1308   Вызывает CellCorner.PropagateAsConnected()
1311 Перебор — for (FCellLoop& CellLoop : CellLoops)
1313   Если (CellLoop.bIsOuterLoop)
1315     Вызывает CellLoop.PropagateAsConnected()
```

<a id="sym-1274530"></a>

## UE::CADKernel::FCell::TryToCreateSegment

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator.cpp, строка 1320 · function

```
void UE::CADKernel::FCell::TryToCreateSegment(FCellConnexion & LoopConnexion)
```

AST · строки 1320–1335

```
1322 Объявляет — const FVector2d& ACoordinates = LoopConnexion.NodeA->Get2DPoint(EGridSpace::UniformScaled, Grid);
1323 Объявляет — const FVector2d& BCoordinates = LoopConnexion.NodeB->Get2DPoint(EGridSpace::UniformScaled, Grid);
1325 Записывает в LoopConnexion.Segment значение Triangulator.GetOrTryToCreateSegment(*this, LoopConnexion.NodeA, ACoordinates, LoopConnexion.NodeB, BCoordinates, Slope::OneDegree)
1326 Если (LoopConnexion.Segment && !LoopConnexion.Segment->IsAFinalSegment())
1328   Вызывает LoopConnexion.Segment->SetFinalMarker()
1329   Если (LoopConnexion.Segment->ConnectToNode())
1331     Вызывает IntersectionTool.AddSegment(*LoopConnexion.Segment)
1332     Вызывает FinalSegments.Add(LoopConnexion.Segment)
```

<a id="sym-1274531"></a>

## UE::CADKernel::FCell::InitLoopConnexions

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator.cpp, строка 1338 · function

```
void UE::CADKernel::FCell::InitLoopConnexions()
```

AST · строки 1338–1402

```
1340 Объявляет — const int32 MaxInnerToCornerConnexions = CellCorners.Num() * (InnerLoopCount + OuterLoopCount);
1342 Выбор ветви — switch (InnerLoopCount)
1344   Ветка 1
1346     Вызывает LoopConnexions.Reserve(OuterLoopCount + MaxInnerToCornerConnexions)
1347     Записывает в LoopCellBorderIndices значение { OuterLoopCount }
1348     Выходит из ближайшего цикла или switch — break;
1350   Ветка 2
1352     Вызывает LoopConnexions.Reserve(1 + 2 * OuterLoopCount + MaxInnerToCornerConnexions)
1353     Вызывает LoopConnexions.Emplace(CellLoops[OuterLoopCount], CellLoops[OuterLoopCount + 1])
1355     Записывает в LoopCellBorderIndices значение { OuterLoopCount , OuterLoopCount + 1 }
1356     Выходит из ближайшего цикла или switch — break;
1358   Ветка 3
1360     Вызывает LoopConnexions.Reserve(3 + 3 * OuterLoopCount + MaxInnerToCornerConnexions)
1361     Вызывает LoopConnexions.Emplace(CellLoops[OuterLoopCount], CellLoops[OuterLoopCount + 1])
1362     Вызывает LoopConnexions.Emplace(CellLoops[OuterLoopCount], CellLoops[OuterLoopCount + 2])
1363     Вызывает LoopConnexions.Emplace(CellLoops[OuterLoopCount + 1], CellLoops[OuterLoopCount + 2])
1365     Записывает в LoopCellBorderIndices значение { OuterLoopCount , OuterLoopCount + 1 , OuterLoopCount + 2 }
1366     Выходит из ближайшего цикла или switch — break;
1368   Ветка default
1370     Объявляет — TArray<TPair<int32, FVector2d>> LoopBarycenters = GetLoopBarycenters();
1372     Объявляет — TArray<int32> EdgeVertexIndices;
1373     Объявляет — FBowyerWatsonTriangulator BWTriangulator(LoopBarycenters, EdgeVertexIndices);
1374     Вызывает BWTriangulator.Triangulate()
1375     Записывает в LoopCellBorderIndices значение BWTriangulator.GetOuterVertices()
1376     Вызывает LoopConnexions.Reserve((EdgeVertexIndices.Num() >> 1) + LoopCellBorderIndices.Num() * OuterLoopCount + MaxInnerToCornerConnexions)
1378     Цикл — for (int32 Index = 0; Index < EdgeVertexIndices.Num();)
1380       Объявляет — const int32 StartIndex = Index++;
1381       Объявляет — const int32 EndIndex = Index++;
1382       Вызывает ensureCADKernel(LoopConnexions.Max() > LoopConnexions.Num())
1383       Вызывает LoopConnexions.Emplace(CellLoops[EdgeVertexIndices[StartIndex]], CellLoops[EdgeVertexIndices[EndIndex]])
1388 Цикл — for (int32 Index = 0; Index < OuterLoopCount; ++Index)
1390   Перебор — for (int32 BIndex : LoopCellBorderIndices)
1392     Вызывает ensureCADKernel(LoopConnexions.Max() > LoopConnexions.Num())
1393     Вызывает LoopConnexions.Emplace(CellLoops[Index], CellLoops[BIndex])
1397 Объявляет — const int32 ConnexionCount = LoopConnexions.Num();
1398 Перебор — for (FCellLoop& Loop : CellLoops)
1400   Вызывает Loop.Connexions.Reserve(ConnexionCount)
```

<a id="sym-1274532"></a>

## UE::CADKernel::FCell::TryToConnectTwoSubLoopsWithShortestSegment

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator.cpp, строка 1404 · function

```
void UE::CADKernel::FCell::TryToConnectTwoSubLoopsWithShortestSegment(FCellConnexion & LoopConnexion)
```

AST · строки 1404–1437

```
1406 Объявляет — const TArray<FLoopNode*>& LoopA = LoopConnexion.Loop1.Nodes;
1407 Объявляет — const TArray<FLoopNode*>& LoopB = LoopConnexion.Loop2.Nodes;
1409 Объявляет — double MinDistanceSquare = HUGE_VALUE_SQUARE;
1411 Перебор — for (FLoopNode* NodeA : LoopA)
1413   Объявляет — const FVector2d& ACoordinates = NodeA->Get2DPoint(EGridSpace::UniformScaled, Grid);
1415   Перебор — for (FLoopNode* NodeB : LoopB)
1417     Объявляет — const FVector2d& BCoordinates = NodeB->Get2DPoint(EGridSpace::UniformScaled, Grid);
1419     Объявляет — double SquareDistance = FVector2d::DistSquared(ACoordinates, BCoordinates);
1420     Если (SquareDistance < MinDistanceSquare)
1422       Записывает в MinDistanceSquare значение SquareDistance
1423       Записывает в LoopConnexion.NodeA значение NodeA
1424       Записывает в LoopConnexion.NodeB значение NodeB
1429 Записывает в LoopConnexion.MinDistance значение FMath::Sqrt(MinDistanceSquare)
1431 Ветка препроцессора — #ifdef DEBUG_CONNECT_CELL_SUB_LOOPS_BY_NEIGHBORHOOD
1432   Если (LoopConnexion.NodeA && LoopConnexion.NodeB)
1434     Вызывает Grid.DisplayIsoSegment(EGridSpace::UniformScaled, *LoopConnexion.NodeA, *LoopConnexion.NodeB, 0, EVisuProperty::RedCurve)
```

<a id="sym-1274533"></a>

## UE::CADKernel::FIsoTriangulator::TryToConnectTwoLoopsWithIsocelesTriangle

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator.cpp, строка 1439 · function

```
void UE::CADKernel::FIsoTriangulator::TryToConnectTwoLoopsWithIsocelesTriangle(FCell & Cell,const TArray<FLoopNode * > & LoopA,const TArray<FLoopNode * > & LoopB)
```

AST · строки 1439–1572

```
1442 Объявляет — TFunction<FIsoNode* (FIsoSegment*)> FindBestTriangle = [&](FIsoSegment* Segment) -> FIsoNode* { SlopeMethod GetSlopeAtStartNode = ClockwiseSlope; SlopeMethod GetSlopeAtEndNode = CounterClockwiseSlope; // StartNode = A FIsoNode& StartNode = Segment->GetSecondNode(); // EndNode = B FIsoNode& EndNode = Segment->GetFirstNode(); // // For each segment of the LoopA, find in loopB a vertex that made the best triangle i.e. the triangle the most isosceles. // According to the knowledge of the orientation, only inside triangles are tested // // These computations are done in the UniformScaled space to avoid numerical error due to length distortion between U or V space and U or V Length. // i.e. if: // (UMax - UMin) / (VMax - VMin) is big // and // "medium length along U" / "medium length along V" is small // // To avoid flat triangle, a candidate point must defined a minimal slop with [A, X0] or [B, Xn] to not be aligned with one of them. // FIsoNode* CandidatNode = nullptr; FIsoSegment* StartToCandiatSegment = nullptr; FIsoSegment* EndToCandiatSegment = nullptr; const FVector2d& StartPoint2D = StartNode.Get2DPoint(EGridSpace::UniformScaled, Grid); const FVector2d& EndPoint2D = EndNode.Get2DPoint(EGridSpace::UniformScaled, Grid); double StartReferenceSlope = ComputePositiveSlope(StartPoint2D, EndPoint2D, 0); double EndReferenceSlope = StartReferenceSlope < 4 ? StartReferenceSlope + 4 : StartReferenceSlope - 4; double MinCriteria = HUGE_VALUE; const double MinSlopeToNotBeAligned = 0.0001; double CandidateSlopeAtStartNode = 8.; double CandidateSlopeAtEndNode = 8.; for (FLoopNode* Node : LoopB) { if (Node->IsDeleteOrThinNode()) { continue; } // Check if the node is inside the sector (X) or outside (Z) const FVector2d& NodePoint2D = Node->Get2DPoint(EGridSpace::UniformScaled, Grid); double PointCriteria = IsoTriangulatorImpl::IsoscelesCriteriaMax(StartPoint2D, EndPoint2D, NodePoint2D); // Triangle that are too open (more than rectangle triangle) are not tested if (PointCriteria > Slope::RightSlope) { continue; } double SlopeAtStartNode = GetSlopeAtStartNode(StartPoint2D, NodePoint2D, StartReferenceSlope); double SlopeAtEndNode = GetSlopeAtEndNode(EndPoint2D, NodePoint2D, EndReferenceSlope); // check the side of the candidate point according to the segment if (SlopeAtStartNode <= MinSlopeToNotBeAligned) { continue; } if ( // the candidate triangle is inside the current candidate triangle ((SlopeAtStartNode < (CandidateSlopeAtStartNode + MinSlopeToNotBeAligned)) && (SlopeAtEndNode < (CandidateSlopeAtEndNode + MinSlopeToNotBeAligned))) || // the candidate triangle is better than the current candidate triangle and doesn't contain the current candidate triangle ((PointCriteria < MinCriteria) && ((SlopeAtStartNode > CandidateSlopeAtStartNode) ^ (SlopeAtEndNode > CandidateSlopeAtEndNode)))) { // check if the candidate segment is not in intersection with existing segments // if the segment exist, it has already been tested FIsoSegment* StartSegment = StartNode.GetSegmentConnectedTo(Node); FIsoSegment* EndSegment = EndNode.GetSegmentConnectedTo(Node); if (!StartSegment && LoopSegmentsIntersectionTool.DoesIntersect(StartNode, *Node)) { continue; } if (!EndSegment && LoopSegmentsIntersectionTool.DoesIntersect(EndNode, *Node)) { continue; } MinCriteria = PointCriteria; CandidatNode = Node; StartToCandiatSegment = StartSegment; EndToCandiatSegment = EndSegment; CandidateSlopeAtStartNode = SlopeAtStartNode; CandidateSlopeAtEndNode = SlopeAtEndNode; } } return CandidatNode; };
1542 Цикл — for (int32 IndexA = 0; IndexA < LoopA.Num() - 1; ++IndexA)
1544   Объявляет — FLoopNode* NodeA1 = LoopA[IndexA];
1545   Объявляет — FLoopNode* NodeA2 = LoopA[IndexA + 1];
1547   Если (NodeA1->IsDeleteOrThinNode() || NodeA2->IsDeleteOrThinNode())
1549     Переходит к следующей итерации — continue;
1552   Объявляет — const FVector2d& A1Coordinates = NodeA1->Get2DPoint(EGridSpace::UniformScaled, Grid);
1553   Объявляет — const FVector2d& A2Coordinates = NodeA2->Get2DPoint(EGridSpace::UniformScaled, Grid);
1555   Объявляет — FIsoSegment* Segment = NodeA1->GetSegmentConnectedTo(NodeA2);
1557   Объявляет — FIsoNode* Node = FindBestTriangle(Segment);
1558   Если (Node && !Node->IsDeleteOrThinNode())
1560     Объявляет — const FVector2d& NodeCoordinates = Node->Get2DPoint(EGridSpace::UniformScaled, Grid);
1561     Если (!NodeA1->IsDeleteOrThinNode())
1563       Вызывает GetOrTryToCreateSegment(Cell, NodeA1, A1Coordinates, Node, NodeCoordinates, 0.1)
1565     Если (!NodeA2->IsDeleteOrThinNode())
1567       Вызывает GetOrTryToCreateSegment(Cell, NodeA2, A2Coordinates, Node, NodeCoordinates, 0.1)
```

<a id="sym-1274534"></a>

## UE::CADKernel::FIsoTriangulator::TryToConnectTwoLoopsWithIsocelesTriangle::__anonfeac152c0e02

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator.cpp, строка 1443 · function

```
FIsoNode * UE::CADKernel::FIsoTriangulator::TryToConnectTwoLoopsWithIsocelesTriangle::__anonfeac152c0e02(FIsoSegment* Segment)
```

Лямбда AST · строки 1443–1539

```
1442 Захват лямбды — [&]
1444 Объявляет — SlopeMethod GetSlopeAtStartNode = ClockwiseSlope;
1445 Объявляет — SlopeMethod GetSlopeAtEndNode = CounterClockwiseSlope;
1448 Объявляет — FIsoNode& StartNode = Segment->GetSecondNode();
1450 Объявляет — FIsoNode& EndNode = Segment->GetFirstNode();
1465 Объявляет — FIsoNode* CandidatNode = nullptr;
1466 Объявляет — FIsoSegment* StartToCandiatSegment = nullptr;
1467 Объявляет — FIsoSegment* EndToCandiatSegment = nullptr;
1469 Объявляет — const FVector2d& StartPoint2D = StartNode.Get2DPoint(EGridSpace::UniformScaled, Grid);
1470 Объявляет — const FVector2d& EndPoint2D = EndNode.Get2DPoint(EGridSpace::UniformScaled, Grid);
1472 Объявляет — double StartReferenceSlope = ComputePositiveSlope(StartPoint2D, EndPoint2D, 0);
1473 Объявляет — double EndReferenceSlope = StartReferenceSlope < 4 ? StartReferenceSlope + 4 : StartReferenceSlope - 4;
1475 Объявляет — double MinCriteria = HUGE_VALUE;
1476 Объявляет — const double MinSlopeToNotBeAligned = 0.0001;
1477 Объявляет — double CandidateSlopeAtStartNode = 8.;
1478 Объявляет — double CandidateSlopeAtEndNode = 8.;
1480 Перебор — for (FLoopNode* Node : LoopB)
1482   Если (Node->IsDeleteOrThinNode())
1484     Переходит к следующей итерации — continue;
1488   Объявляет — const FVector2d& NodePoint2D = Node->Get2DPoint(EGridSpace::UniformScaled, Grid);
1490   Объявляет — double PointCriteria = IsoTriangulatorImpl::IsoscelesCriteriaMax(StartPoint2D, EndPoint2D, NodePoint2D);
1493   Если (PointCriteria > Slope::RightSlope)
1495     Переходит к следующей итерации — continue;
1498   Объявляет — double SlopeAtStartNode = GetSlopeAtStartNode(StartPoint2D, NodePoint2D, StartReferenceSlope);
1499   Объявляет — double SlopeAtEndNode = GetSlopeAtEndNode(EndPoint2D, NodePoint2D, EndReferenceSlope);
1502   Если (SlopeAtStartNode <= MinSlopeToNotBeAligned)
1504     Переходит к следующей итерации — continue;
1507   Если ( // the candidate triangle is inside the current candidate triangle ((SlopeAtStartNode < (CandidateSlopeAtStartNode + MinSlopeToNotBeAligned)) && (SlopeAtEndNode < (CandidateSlopeAtEndNode + MinSlopeToNotBeAligned))) || // the candidate triangle is better than the current candidate triangle and doesn't contain the current candidate triangle ((PointCriteria < MinCriteria) && ((SlopeAtStartNode > CandidateSlopeAtStartNode) ^ (SlopeAtEndNode > CandidateSlopeAtEndNode))))
1516     Объявляет — FIsoSegment* StartSegment = StartNode.GetSegmentConnectedTo(Node);
1517     Объявляет — FIsoSegment* EndSegment = EndNode.GetSegmentConnectedTo(Node);
1519     Если (!StartSegment && LoopSegmentsIntersectionTool.DoesIntersect(StartNode, *Node))
1521       Переходит к следующей итерации — continue;
1524     Если (!EndSegment && LoopSegmentsIntersectionTool.DoesIntersect(EndNode, *Node))
1526       Переходит к следующей итерации — continue;
1529     Записывает в MinCriteria значение PointCriteria
1530     Записывает в CandidatNode значение Node
1531     Записывает в StartToCandiatSegment значение StartSegment
1532     Записывает в EndToCandiatSegment значение EndSegment
1533     Записывает в CandidateSlopeAtStartNode значение SlopeAtStartNode
1534     Записывает в CandidateSlopeAtEndNode значение SlopeAtEndNode
1538 Возвращает CandidatNode
```

<a id="sym-1274535"></a>

## UE::CADKernel::FIsoTriangulator::TryToConnectVertexSubLoopWithTheMostIsoSegment

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator.cpp, строка 1574 · function

```
void UE::CADKernel::FIsoTriangulator::TryToConnectVertexSubLoopWithTheMostIsoSegment(FCell & Cell,const TArray<FLoopNode * > & Loop)
```

AST · строки 1574–1647

```
1576 Объявляет — const double FlatSlope = 0.10;
1577 Объявляет — double MinSlope = FlatSlope + DOUBLE_SMALL_NUMBER;
1580 Если (Loop.Num() <= 2)
1582   Завершает вызов без значения
1585 Объявляет — int32 LoopCount = Loop.Num();
1586 Цикл — for (int32 IndexA = 0; IndexA < LoopCount - 2; ++IndexA)
1588   Объявляет — FLoopNode* CandidateB = nullptr;
1590   Объявляет — FLoopNode* CandidateA = Loop[IndexA];
1591   Если (CandidateA->IsThinZoneNode())
1593     Переходит к следующей итерации — continue;
1596   Объявляет — const FVector2d& ACoordinates = CandidateA->Get2DPoint(EGridSpace::UniformScaled, Grid);
1598   Объявляет — FLoopNode* NextA = Loop[IndexA + 1];
1599   Объявляет — const FVector2d& NextACoordinates = NextA->Get2DPoint(EGridSpace::UniformScaled, Grid);
1601   Объявляет — double ReferenceSlope = 0;
1604   Объявляет — double Slope = ComputeUnorientedSlope(ACoordinates, NextACoordinates, 0);
1605   Если (Slope > 1.5 && Slope < 2.5)
1607     Записывает в ReferenceSlope значение 0
1609   Иначе
1609     Если ((Slope < 0.5) || (Slope > 3.5))
1611       Записывает в ReferenceSlope значение 2
1613     Иначе
1616       Переходит к следующей итерации — continue;
1620   Цикл — for (int32 IndexB = IndexA + 2; IndexB < LoopCount; ++IndexB)
1622     Объявляет — FLoopNode* NodeB = Loop[IndexB];
1623     Если (NodeB->IsThinZoneNode())
1625       Переходит к следующей итерации — continue;
1628     Объявляет — const FVector2d& BCoordinates = NodeB->Get2DPoint(EGridSpace::UniformScaled, Grid);
1630     Объявляет — double Slope = ComputeSlopeRelativeToReferenceAxis(ACoordinates, BCoordinates, ReferenceSlope);
1631     Если (Slope < MinSlope)
1633       Записывает в MinSlope значение Slope
1634       Записывает в CandidateB значение NodeB
1638   Если (MinSlope < FlatSlope)
1640     Объявляет — const FVector2d& BCoordinates = CandidateB->Get2DPoint(EGridSpace::UniformScaled, Grid);
1642     Вызывает GetOrTryToCreateSegment(Cell, CandidateA, ACoordinates, CandidateB, BCoordinates, 0.1)
1643     Записывает в MinSlope значение FlatSlope + DOUBLE_SMALL_NUMBER
```

<a id="sym-1274536"></a>

## UE::CADKernel::FIsoTriangulator::TryToConnectTwoSubLoopsWithTheMostIsoSegment

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator.cpp, строка 1649 · function

```
void UE::CADKernel::FIsoTriangulator::TryToConnectTwoSubLoopsWithTheMostIsoSegment(FCell & Cell,const TArray<FLoopNode * > & LoopA,const TArray<FLoopNode * > & LoopB)
```

AST · строки 1649–1701

```
1651 Объявляет — const double FlatSlope = 0.10;
1653 Перебор — for (FLoopNode* CandidateA : LoopA)
1655   Если (CandidateA->IsThinZoneNode())
1657     Переходит к следующей итерации — continue;
1660   Объявляет — FLoopNode* CandidateB = nullptr;
1661   Объявляет — const FVector2d& ACoordinates = CandidateA->Get2DPoint(EGridSpace::UniformScaled, Grid);
1663   Объявляет — double MinSlope = FlatSlope + DOUBLE_SMALL_NUMBER;
1664   Объявляет — double MinLengthSquare = HUGE_VALUE;
1666   Перебор — for (FLoopNode* NodeB : LoopB)
1668     Если (NodeB->IsThinZoneNode())
1670       Переходит к следующей итерации — continue;
1673     Объявляет — const FVector2d& BCoordinates = NodeB->Get2DPoint(EGridSpace::UniformScaled, Grid);
1675     Объявляет — double Slope = ComputeSlopeRelativeToNearestAxis(ACoordinates, BCoordinates);
1676     Если (Slope < MinSlope)
1678       Записывает в MinSlope значение Slope
1680       Если (MinSlope < DOUBLE_KINDA_SMALL_NUMBER)
1682         Объявляет — double DistanceSquare = FVector2d::DistSquared(BCoordinates, ACoordinates);
1683         Если (DistanceSquare > MinLengthSquare)
1685           Переходит к следующей итерации — continue;
1687         Записывает в MinLengthSquare значение DistanceSquare
1689       Записывает в CandidateB значение NodeB
1693   Если (MinSlope < FlatSlope)
1695     Объявляет — const FVector2d& BCoordinates = CandidateB->Get2DPoint(EGridSpace::UniformScaled, Grid);
1697     Вызывает GetOrTryToCreateSegment(Cell, CandidateA, ACoordinates, CandidateB, BCoordinates, 0.1)
1698     Записывает в MinSlope значение FlatSlope + DOUBLE_SMALL_NUMBER
```

<a id="sym-1274537"></a>

## UE::CADKernel::FIsoTriangulator::GetOrTryToCreateSegment

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator.cpp, строка 1703 · function

```
FIsoSegment * UE::CADKernel::FIsoTriangulator::GetOrTryToCreateSegment(FCell & Cell,FLoopNode * NodeA,const FVector2d & ACoordinates,FIsoNode * NodeB,const FVector2d & BCoordinates,const double FlatAngle)
```

AST · строки 1703–1751

```
1705 Если (FIsoSegment* Segment = NodeA->GetSegmentConnectedTo(NodeB))
1707   Возвращает Segment
1710 Если (InnerSegmentsIntersectionTool.DoesIntersect(*NodeA, *NodeB))
1712   Возвращает nullptr
1715 Если (ThinZoneIntersectionTool.DoesIntersect(*NodeA, *NodeB))
1717   Возвращает nullptr
1720 Если (Cell.IntersectionTool.DoesIntersect(*NodeA, *NodeB))
1722   Возвращает nullptr
1725 Если (LoopSegmentsIntersectionTool.DoesIntersect(*NodeA, *NodeB))
1727   Возвращает nullptr
1731 Если (NodeA->IsSegmentBeInsideFace(BCoordinates, Grid, FlatAngle))
1733   Возвращает nullptr
1737 Если (NodeB->IsALoopNode())
1739   Если (((FLoopNode*)NodeB)->IsSegmentBeInsideFace(ACoordinates, Grid, FlatAngle))
1741     Возвращает nullptr
1745 Объявляет — FIsoSegment& Segment = IsoSegmentFactory.New();
1746 Вызывает Segment.Init(*NodeA, *NodeB, ESegmentType::LoopToLoop)
1747 Вызывает Segment.SetCandidate()
1748 Вызывает Cell.CandidateSegments.Add(&Segment)
1750 Возвращает &Segment
```

<a id="sym-1274538"></a>

## UE::CADKernel::FIsoTriangulator::InitCellCorners

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator.cpp, строка 1753 · function

```
void UE::CADKernel::FIsoTriangulator::InitCellCorners(FCell & Cell)
```

AST · строки 1753–1770

```
1755 Объявляет — FIsoInnerNode* CellNodes[4];
1756 Объявляет — int32 Index = Cell.Id;
1757 Записывает в CellNodes[0] значение GlobalIndexToIsoInnerNodes[Index++]
1758 Записывает в CellNodes[1] значение GlobalIndexToIsoInnerNodes[Index]
1759 Обновляет Index операцией += с Grid.GetCuttingCount(EIso::IsoU)
1759 Операция — ;
1760 Записывает в CellNodes[2] значение GlobalIndexToIsoInnerNodes[Index--]
1761 Записывает в CellNodes[3] значение GlobalIndexToIsoInnerNodes[Index]
1763 Цикл — for (int32 ICell = 0; ICell < 4; ++ICell)
1765   Если (CellNodes[ICell])
1767     Вызывает Cell.CellCorners.Emplace(ICell, *CellNodes[ICell], Grid)
```

<a id="sym-1274539"></a>

## UE::CADKernel::FIsoTriangulator::FindCandidateToConnectCellCornerToLoops

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator.cpp, строка 1772 · function

```
void UE::CADKernel::FIsoTriangulator::FindCandidateToConnectCellCornerToLoops(FCell & Cell)
```

AST · строки 1772–1848

```
1774 Если (Cell.CellCorners.IsEmpty())
1776   Завершает вызов без значения
1779 Объявляет — TFunction<void(FCellLoop&, FCellCorner&)> FindAndTryCreateCandidateSegmentToLinkLoopToCorner = [&](FCellLoop& LoopCell, FCellCorner& CellCorner) { FIsoInnerNode& CornerNode = CellCorner.CornerNode; const FVector2d& CornerPoint = CellCorner.Barycenter; const TArray<FLoopNode*>& LoopA = LoopCell.Nodes; double MinDistanceSquare = HUGE_VALUE_SQUARE; int32 MinIndexA = -1; for (int32 IndexA = 0; IndexA < LoopA.Num(); ++IndexA) { FLoopNode* NodeA = LoopA[IndexA]; const FVector2d& ACoordinates = NodeA->Get2DPoint(EGridSpace::UniformScaled, Grid); double SquareDistance = FVector2d::DistSquared(ACoordinates, CornerPoint); if (SquareDistance < MinDistanceSquare) { MinDistanceSquare = SquareDistance; MinIndexA = IndexA; } } if (MinIndexA >= 0) { FLoopNode* NodeA = LoopA[MinIndexA]; const FVector2d& ACoordinates = NodeA->Get2DPoint(EGridSpace::UniformScaled, Grid); double SlopeVsCell = ComputeSlopeRelativeToNearestAxis(ACoordinates, CornerPoint); if (SlopeVsCell < Slope::OneDegree) { // if the candidate segment is to close to the cell border, we cannot check if in the other side of the cell there are not also a parallel candidate segment // Add it in InnerToLoopCandidateSegments to be processed at the end FIsoSegment& Segment = IsoSegmentFactory.New(); Segment.Init(*NodeA, CornerNode, ESegmentType::InnerToLoopU); Segment.SetCandidate(); // The connection is nevertheless created to avoid failed in CheckAllLoopsConnectedTogetherAndConnect while the connection while be create in a second time based on InnerToLoopCandidateSegments ensureCADKernel(Cell.LoopConnexions.Max() > Cell.LoopConnexions.Num()); FCellConnexion& Connexion = Cell.LoopConnexions.Emplace_GetRef(LoopCell, CellCorner); Connexion.NodeA = NodeA; Connexion.NodeB = &CornerNode; Connexion.Segment = &Segment; InnerToLoopCandidateSegments.Add(&Segment); } else { ensureCADKernel(Cell.LoopConnexions.Max() > Cell.LoopConnexions.Num()); FCellConnexion& Connexion = Cell.LoopConnexions.Emplace_GetRef(LoopCell, CellCorner); Connexion.NodeA = NodeA; Connexion.NodeB = &CornerNode; } } };
1836 Объявляет — int32 IntersectionToolCount = Cell.IntersectionTool.Count();
1837 Объявляет — int32 NewSegmentCount = Cell.CandidateSegments.Num() - IntersectionToolCount;
1838 Вызывает Cell.IntersectionTool.AddSegments(Cell.CandidateSegments.GetData() + IntersectionToolCount, NewSegmentCount)
1839 Вызывает Cell.IntersectionTool.Sort()
1841 Перебор — for (FCellCorner& CellCorner : Cell.CellCorners)
1843   Перебор — for (FCellLoop& LoopCell : Cell.CellLoops)
1845     Вызывает FindAndTryCreateCandidateSegmentToLinkLoopToCorner(LoopCell, CellCorner)
```

<a id="sym-1274540"></a>

## UE::CADKernel::FIsoTriangulator::FindCandidateToConnectCellCornerToLoops::__anonfeac152c0f02

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator.cpp, строка 1780 · function

```
UE::CADKernel::FIsoTriangulator::FindCandidateToConnectCellCornerToLoops::__anonfeac152c0f02(FCellLoop& LoopCell, FCellCorner& CellCorner)
```

Лямбда AST · строки 1780–1834

```
1779 Захват лямбды — [&]
1781 Объявляет — FIsoInnerNode& CornerNode = CellCorner.CornerNode;
1782 Объявляет — const FVector2d& CornerPoint = CellCorner.Barycenter;
1784 Объявляет — const TArray<FLoopNode*>& LoopA = LoopCell.Nodes;
1786 Объявляет — double MinDistanceSquare = HUGE_VALUE_SQUARE;
1787 Объявляет — int32 MinIndexA = -1;
1788 Цикл — for (int32 IndexA = 0; IndexA < LoopA.Num(); ++IndexA)
1790   Объявляет — FLoopNode* NodeA = LoopA[IndexA];
1792   Объявляет — const FVector2d& ACoordinates = NodeA->Get2DPoint(EGridSpace::UniformScaled, Grid);
1794   Объявляет — double SquareDistance = FVector2d::DistSquared(ACoordinates, CornerPoint);
1795   Если (SquareDistance < MinDistanceSquare)
1797     Записывает в MinDistanceSquare значение SquareDistance
1798     Записывает в MinIndexA значение IndexA
1802 Если (MinIndexA >= 0)
1804   Объявляет — FLoopNode* NodeA = LoopA[MinIndexA];
1805   Объявляет — const FVector2d& ACoordinates = NodeA->Get2DPoint(EGridSpace::UniformScaled, Grid);
1807   Объявляет — double SlopeVsCell = ComputeSlopeRelativeToNearestAxis(ACoordinates, CornerPoint);
1808   Если (SlopeVsCell < Slope::OneDegree)
1813     Объявляет — FIsoSegment& Segment = IsoSegmentFactory.New();
1814     Вызывает Segment.Init(*NodeA, CornerNode, ESegmentType::InnerToLoopU)
1815     Вызывает Segment.SetCandidate()
1818     Вызывает ensureCADKernel(Cell.LoopConnexions.Max() > Cell.LoopConnexions.Num())
1819     Объявляет — FCellConnexion& Connexion = Cell.LoopConnexions.Emplace_GetRef(LoopCell, CellCorner);
1820     Записывает в Connexion.NodeA значение NodeA
1821     Записывает в Connexion.NodeB значение &CornerNode
1822     Записывает в Connexion.Segment значение &Segment
1824     Вызывает InnerToLoopCandidateSegments.Add(&Segment)
1826   Иначе
1828     Вызывает ensureCADKernel(Cell.LoopConnexions.Max() > Cell.LoopConnexions.Num())
1829     Объявляет — FCellConnexion& Connexion = Cell.LoopConnexions.Emplace_GetRef(LoopCell, CellCorner);
1830     Записывает в Connexion.NodeA значение NodeA
1831     Записывает в Connexion.NodeB значение &CornerNode
```

<a id="sym-1274541"></a>

## UE::CADKernel::FIsoTriangulator::SelectSegmentsToLinkInnerToLoop

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator.cpp, строка 1851 · function

```
void UE::CADKernel::FIsoTriangulator::SelectSegmentsToLinkInnerToLoop()
```

AST · строки 1851–1900

```
1853 Вызывает LoopSegmentsIntersectionTool.AddSegments(FinalToLoops)
1855 Объявляет — TArray<TPair<double, FIsoSegment*>> LengthOfCandidateSegments;
1856 Вызывает LengthOfCandidateSegments.Reserve(InnerToLoopCandidateSegments.Num())
1857 Перебор — for (FIsoSegment* Segment : InnerToLoopCandidateSegments)
1859   Вызывает LengthOfCandidateSegments.Emplace(Segment->Get2DLengthSquare(EGridSpace::UniformScaled, Grid), Segment)
1862 Объявляет — FIntersectionSegmentTool IntersectionTool(Grid, Tolerances.GeometricTolerance);
1863 Вызывает IntersectionTool.Reserve(InnerToLoopCandidateSegments.Num())
1865 Вызывает Algo::Sort(LengthOfCandidateSegments, [&](const TPair<double, FIsoSegment*>& P1, const TPair < double, FIsoSegment*>& P2) { return P1.Key < P2.Key; })
1868 Перебор — for (const TPair<double, FIsoSegment*>& Candidate : LengthOfCandidateSegments)
1870   Объявляет — FIsoSegment* Segment = Candidate.Value;
1872   Если (IntersectionTool.DoesIntersect(*Segment))
1874     Вызывает IsoSegmentFactory.DeleteEntity(Segment)
1875     Переходит к следующей итерации — continue;
1878   Если (LoopSegmentsIntersectionTool.DoesIntersect(*Segment))
1880     Вызывает IsoSegmentFactory.DeleteEntity(Segment)
1881     Переходит к следующей итерации — continue;
1884   Если (FIsoSegment::IsItAlreadyDefined(&Segment->GetFirstNode(), &Segment->GetSecondNode()))
1886     Вызывает IsoSegmentFactory.DeleteEntity(Segment)
1887     Переходит к следующей итерации — continue;
1890   Вызывает FinalToLoops.Add(Segment)
1891   Вызывает IntersectionTool.AddSegment(*Segment)
1892   Вызывает Segment->SetSelected()
1893   Вызывает Segment->SetFinalMarker()
1894   Если (!Segment->ConnectToNode())
1896     Вызывает IsoSegmentFactory.DeleteEntity(Segment)
1899 Вызывает CandidateSegments.Empty()
```

<a id="sym-1274542"></a>

## UE::CADKernel::FIsoTriangulator::SelectSegmentsToLinkInnerToLoop::__anonfeac152c1002

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator.cpp, строка 1865 · function

```
UE::CADKernel::FIsoTriangulator::SelectSegmentsToLinkInnerToLoop::__anonfeac152c1002(const TPair<double, FIsoSegment*>& P1, const TPair < double, FIsoSegment*>& P2)
```

Лямбда AST · строки 1865–1865

```
1865 Захват лямбды — [&]
1865 Возвращает P1.Key < P2.Key
```

<a id="sym-1274543"></a>

## UE::CADKernel::FIsoTriangulator::FIsoTriangulator

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator.h, строка 111 · prototype

```
UE::CADKernel::FIsoTriangulator::FIsoTriangulator(FGrid & InGrid,FFaceMesh & OutMesh,const FMeshingTolerances & InTolerance)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274493)

<a id="sym-1274544"></a>

## UE::CADKernel::FIsoTriangulator::Triangulate

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator.h, строка 117 · prototype

```
bool UE::CADKernel::FIsoTriangulator::Triangulate()
```

[Разбор связанной реализации](symbols-1275.md#sym-1274494)

Комментарий исходника

```
Main method
@return false if the tessellation failed
```

<a id="sym-1274545"></a>

## UE::CADKernel::FIsoTriangulator::BuildNodes

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator.h, строка 119 · prototype

```
void UE::CADKernel::FIsoTriangulator::BuildNodes()
```

[Разбор связанной реализации](symbols-1275.md#sym-1274495)

<a id="sym-1274546"></a>

## UE::CADKernel::FIsoTriangulator::BuildLoopSegments

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator.h, строка 125 · prototype

```
void UE::CADKernel::FIsoTriangulator::BuildLoopSegments()
```

[Разбор связанной реализации](symbols-1275.md#sym-1274497)

Комментарий исходника

```
Build the segments of the loops and check if each loop is self intersecting.
@return false if the loop is self intersecting
```

<a id="sym-1274547"></a>

## UE::CADKernel::FIsoTriangulator::BuildInnerSegments

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator.h, строка 127 · prototype

```
void UE::CADKernel::FIsoTriangulator::BuildInnerSegments()
```

[Разбор связанной реализации](symbols-1275.md#sym-1274505)

<a id="sym-1274548"></a>

## UE::CADKernel::FIsoTriangulator::GetThinZonesMesh

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator.h, строка 133 · prototype

```
void UE::CADKernel::FIsoTriangulator::GetThinZonesMesh()
```

[Разбор связанной реализации](symbols-1275.md#sym-1274498)

Комментарий исходника

```
Add temporary loops defining thin zones to avoid the tessellation of these zone.
These zones are tessellated in a specific process
```

<a id="sym-1274549"></a>

## UE::CADKernel::FIsoTriangulator::GetThinZoneMesh

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator.h, строка 134 · prototype

```
void UE::CADKernel::FIsoTriangulator::GetThinZoneMesh(const TMap<int32,FLoopNode * > & IndexToNode,const FThinZone2D & ThinZone)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274499)

<a id="sym-1274550"></a>

## UE::CADKernel::FIsoTriangulator::FillMeshNodes

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator.h, строка 139 · prototype

```
void UE::CADKernel::FIsoTriangulator::FillMeshNodes()
```

[Разбор связанной реализации](symbols-1275.md#sym-1274496)

Комментарий исходника

```
Fill mesh node data (Position, normal, UV, Index) of the FFaceMesh object
```

<a id="sym-1274551"></a>

## UE::CADKernel::FIsoTriangulator::BuildInnerSegmentsIntersectionTool

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator.h, строка 149 · prototype

```
void UE::CADKernel::FIsoTriangulator::BuildInnerSegmentsIntersectionTool()
```

[Разбор связанной реализации](symbols-1275.md#sym-1274511)

Комментарий исходника

```
Build the Inner Segments Intersection Tool used to check if a candidate segment crosses the inner mesh

The minimal set of segments of the intersection tool is the boundaries of the inner triangulation.

https://docs.google.com/presentation/d/1qUVOH-2kU_QXBVKyRUcdDy1Y6WGkcaJCiaS8wGjSZ6M/edit?usp=sharing
Slide "Boundary Segments Of Inner Triangulation"
```

<a id="sym-1274552"></a>

## UE::CADKernel::FIsoTriangulator::FindInnerGridCellSurroundingSmallLoop

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator.h, строка 165 · prototype

```
void UE::CADKernel::FIsoTriangulator::FindInnerGridCellSurroundingSmallLoop()
```

[Разбор связанной реализации](symbols-1275.md#sym-1274518)

Комментарий исходника

```
The purpose of the method is to add surrounding segments (boundary of an unitary inner grid cell) to the small loop to intersection tool to prevent traversing inner segments
A loop is inside inner segments
								|			 |
							   -----------------
								|	 XXX	 |
								|	XXXXX	 |
								|	 XXX	 |
							   -----------------
								|			 |
https://docs.google.com/presentation/d/1qUVOH-2kU_QXBVKyRUcdDy1Y6WGkcaJCiaS8wGjSZ6M/edit?usp=sharing
Slide "Find Inner Grid Cell Surrounding Small Loop"
This method finalizes BuildInnerSegmentsIntersectionTool
```

<a id="sym-1274553"></a>

## UE::CADKernel::FIsoTriangulator::ConnectCellLoops

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator.h, строка 167 · prototype

```
void UE::CADKernel::FIsoTriangulator::ConnectCellLoops()
```

[Разбор связанной реализации](symbols-1275.md#sym-1274512)

<a id="sym-1274554"></a>

## UE::CADKernel::FIsoTriangulator::FindCellContainingBoundaryNodes

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator.h, строка 168 · prototype

```
void UE::CADKernel::FIsoTriangulator::FindCellContainingBoundaryNodes(TArray<FCell> & Cells)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274513)

<a id="sym-1274555"></a>

## UE::CADKernel::FIsoTriangulator::FindCandidateToConnectCellCornerToLoops

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator.h, строка 170 · prototype

```
void UE::CADKernel::FIsoTriangulator::FindCandidateToConnectCellCornerToLoops(FCell & Cell)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274539)

<a id="sym-1274556"></a>

## UE::CADKernel::FIsoTriangulator::SelectSegmentsToLinkInnerToLoop

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator.h, строка 172 · prototype

```
void UE::CADKernel::FIsoTriangulator::SelectSegmentsToLinkInnerToLoop()
```

[Разбор связанной реализации](symbols-1275.md#sym-1274541)

<a id="sym-1274557"></a>

## UE::CADKernel::FIsoTriangulator::InitCellCorners

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator.h, строка 174 · prototype

```
void UE::CADKernel::FIsoTriangulator::InitCellCorners(FCell & Cell)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274538)

<a id="sym-1274558"></a>

## UE::CADKernel::FIsoTriangulator::TriangulateOverCycle

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator.h, строка 181 · prototype

```
void UE::CADKernel::FIsoTriangulator::TriangulateOverCycle(const EGridSpace Space)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274519)

Комментарий исходника

```
Finalize the tessellation between inner grid boundary and loops.
The final set of segments define a network
Each minimal cycle is tessellated independently
```

<a id="sym-1274559"></a>

## UE::CADKernel::FIsoTriangulator::FindCycle

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator.h, строка 187 · prototype

```
bool UE::CADKernel::FIsoTriangulator::FindCycle(FIsoSegment * StartSegment,bool bLeftSide,TArray<FIsoSegment * > & Cycle,TArray<bool> & CycleOrientation)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274520)

Комментарий исходника

```
Find in the network a minimal cycle stating from a segment
@return false if the new cycle crosses a segment already used
```

<a id="sym-1274560"></a>

## UE::CADKernel::FIsoTriangulator::MeshCycle

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator.h, строка 193 · prototype

```
void UE::CADKernel::FIsoTriangulator::MeshCycle(const TArray<FIsoSegment * > & Cycle,const TArray<bool> & CycleOrientation)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274516)

Комментарий исходника

```
Generate the "Delaunay" tessellation of the cycle.
The algorithm is based on frontal process
```

<a id="sym-1274561"></a>

## UE::CADKernel::FIsoTriangulator::MeshLargeCycle

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator.h, строка 194 · prototype

```
void UE::CADKernel::FIsoTriangulator::MeshLargeCycle(const TArray<FIsoSegment * > & Cycle,const TArray<bool> & CycleOrientation)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274517)

<a id="sym-1274562"></a>

## UE::CADKernel::FIsoTriangulator::MeshCycleOf

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator.h, строка 197 · function

```
void UE::CADKernel::FIsoTriangulator::MeshCycleOf(const TArray<FIsoSegment * > & Cycle,const TArray<bool> & CycleOrientation,FMeshPolygonFunc MeshPolygonFunc)
```

AST · строки 197–206

```
199 Объявляет — FIsoNode* Nodes[Dim];
200 Цикл — for (int32 Index = 0; Index < Dim; ++Index)
202   Записывает в Nodes[Index] значение CycleOrientation[Index] ? &Cycle[Index]->GetFirstNode() : &Cycle[Index]->GetSecondNode()
205 Вызывает MeshPolygonFunc(Grid, Nodes, Mesh)
```

<a id="sym-1274563"></a>

## UE::CADKernel::FIsoTriangulator::CanCycleBeMeshed

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator.h, строка 209 · prototype

```
bool UE::CADKernel::FIsoTriangulator::CanCycleBeMeshed(const TArray<FIsoSegment * > & Cycle,FIntersectionSegmentTool & CycleIntersectionTool)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274515)

<a id="sym-1274564"></a>

## UE::CADKernel::FIsoTriangulator::TriangulateInnerNodes

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator.h, строка 214 · prototype

```
void UE::CADKernel::FIsoTriangulator::TriangulateInnerNodes()
```

[Разбор связанной реализации](symbols-1275.md#sym-1274522)

Комментарий исходника

```
Finalization of the mesh by the tessellation of the inner grid
```

<a id="sym-1274565"></a>

## UE::CADKernel::FIsoTriangulator::SortLoopNodes

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator.h, строка 219 · function

```
void UE::CADKernel::FIsoTriangulator::SortLoopNodes()
```

AST · строки 219–233

```
221 Вызывает SortedLoopNodes.Reserve(LoopNodes.Num())
222 Перебор — for (FLoopNode& LoopNode : LoopNodes)
224   Вызывает SortedLoopNodes.Add(&LoopNode)
227 Вызывает Algo::Sort(SortedLoopNodes, [this](const FLoopNode* Node1, const FLoopNode* Node2) { const FVector2d& Node1Coordinates = Node1->Get2DPoint(EGridSpace::Default2D, Grid); const FVector2d& Node2Coordinates = Node2->Get2DPoint(EGridSpace::Default2D, Grid); return (Node1Coordinates.X + Node1Coordinates.Y) < (Node2Coordinates.X + Node2Coordinates.Y); })
```

<a id="sym-1274566"></a>

## UE::CADKernel::FIsoTriangulator::SortLoopNodes::__anonbf1e03510102

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator.h, строка 228 · function

```
UE::CADKernel::FIsoTriangulator::SortLoopNodes::__anonbf1e03510102(const FLoopNode* Node1, const FLoopNode* Node2)
```

Лямбда AST · строки 228–232

```
227 Захват лямбды — [this]
229 Объявляет — const FVector2d& Node1Coordinates = Node1->Get2DPoint(EGridSpace::Default2D, Grid);
230 Объявляет — const FVector2d& Node2Coordinates = Node2->Get2DPoint(EGridSpace::Default2D, Grid);
231 Возвращает (Node1Coordinates.X + Node1Coordinates.Y) < (Node2Coordinates.X + Node2Coordinates.Y)
```

<a id="sym-1274567"></a>

## UE::CADKernel::FIsoTriangulator::GetGrid

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator.h, строка 235 · function

```
const FGrid & UE::CADKernel::FIsoTriangulator::GetGrid() const
```

Границы Ctags · строки 235–238

```
237 Возвращает Grid
```

<a id="sym-1274568"></a>

## UE::CADKernel::FIsoTriangulator::FindNextSegment

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator.h, строка 242 · prototype

```
FIsoSegment * UE::CADKernel::FIsoTriangulator::FindNextSegment(EGridSpace Space,const FIsoSegment * StartSegment,const FIsoNode * StartNode,SlopeMethod GetSlop) const
```

[Разбор связанной реализации](symbols-1275.md#sym-1274521)

<a id="sym-1274569"></a>

## UE::CADKernel::FIsoTriangulator::TryToConnectTwoLoopsWithIsocelesTriangle

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator.h, строка 248 · prototype

```
void UE::CADKernel::FIsoTriangulator::TryToConnectTwoLoopsWithIsocelesTriangle(FCell & Cell,const TArray<FLoopNode * > & SubLoopA,const TArray<FLoopNode * > & SubLoopB)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274533)

<a id="sym-1274570"></a>

## UE::CADKernel::FIsoTriangulator::TryToConnectTwoSubLoopsWithTheMostIsoSegment

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator.h, строка 258 · prototype

```
void UE::CADKernel::FIsoTriangulator::TryToConnectTwoSubLoopsWithTheMostIsoSegment(FCell & Cell,const TArray<FLoopNode * > & SubLoopA,const TArray<FLoopNode * > & SubLoopB)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274536)

Комментарий исходника

```
--X------X-----X--  <-- SubLoopA
            I
            I    <- The most isoSegment
            I
   ----X----X--------  <-- SubLoopB
```

<a id="sym-1274571"></a>

## UE::CADKernel::FIsoTriangulator::TryToConnectVertexSubLoopWithTheMostIsoSegment

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator.h, строка 268 · prototype

```
void UE::CADKernel::FIsoTriangulator::TryToConnectVertexSubLoopWithTheMostIsoSegment(FCell & Cell,const TArray<FLoopNode * > & SubLoop)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274535)

Комментарий исходника

```
X--X------X-----X--  <-- SubLoop
   |         I
   |         I   <- The most isoSegment
   |         I
   X----X----X--------
```

<a id="sym-1274572"></a>

## UE::CADKernel::FIsoTriangulator::GetOrTryToCreateSegment

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator.h, строка 269 · prototype

```
FIsoSegment * UE::CADKernel::FIsoTriangulator::GetOrTryToCreateSegment(FCell & Cell,FLoopNode * NodeA,const FVector2d & ACoordinates,FIsoNode * NodeB,const FVector2d & BCoordinates,const double FlatAngle)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274537)

<a id="sym-1274573"></a>

## UE::CADKernel::FIsoTriangulator::DisplayPixels

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator.h, строка 277 · prototype

```
void UE::CADKernel::FIsoTriangulator::DisplayPixels(TArray<uint8> & Pixel) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1274574"></a>

## UE::CADKernel::FIsoTriangulator::DisplayPixel

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator.h, строка 279 · prototype

```
void UE::CADKernel::FIsoTriangulator::DisplayPixel(const int32 Index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1274575"></a>

## UE::CADKernel::FIsoTriangulator::DisplayPixel

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator.h, строка 280 · prototype

```
void UE::CADKernel::FIsoTriangulator::DisplayPixel(const int32 IndexU,const int32 IndexV) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1274576"></a>

## UE::CADKernel::FIsoTriangulator::DisplayIsoNodes

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator.h, строка 282 · prototype

```
void UE::CADKernel::FIsoTriangulator::DisplayIsoNodes(EGridSpace Space) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1274577"></a>

## UE::CADKernel::FIsoTriangulator::DisplayLoops

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator.h, строка 284 · prototype

```
void UE::CADKernel::FIsoTriangulator::DisplayLoops(const TCHAR * Message,bool bOneNode=true,bool bSplitBySegment=false) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1274578"></a>

## UE::CADKernel::FIsoTriangulator::DisplayLoopsByNextAndPrevious

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator.h, строка 285 · prototype

```
void UE::CADKernel::FIsoTriangulator::DisplayLoopsByNextAndPrevious(const TCHAR * Message) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1274579"></a>

## UE::CADKernel::FIsoTriangulator::DisplayCells

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator.h, строка 287 · prototype

```
void UE::CADKernel::FIsoTriangulator::DisplayCells(const TArray<FCell> & Cells) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1274580"></a>

## UE::CADKernel::FIsoTriangulator::DisplayCell

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator.h, строка 288 · prototype

```
void UE::CADKernel::FIsoTriangulator::DisplayCell(const FCell & Cell) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1274581"></a>

## UE::CADKernel::FIsoTriangulator::DrawCellBoundary

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator.h, строка 289 · prototype

```
void UE::CADKernel::FIsoTriangulator::DrawCellBoundary(int32 Index,EVisuProperty Property) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1274582"></a>

## UE::CADKernel::FIsoTriangulator::DisplayCellConnexion

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator.h, строка 291 · prototype

```
void UE::CADKernel::FIsoTriangulator::DisplayCellConnexion(const FCellConnexion & LoopConnexion,EVisuProperty Property) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1274583"></a>

## UE::CADKernel::FIsoTriangulator::DisplayCellConnexions

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator.h, строка 292 · prototype

```
void UE::CADKernel::FIsoTriangulator::DisplayCellConnexions(const FString & Message,const TArray<FCellConnexion> & LoopConnexions,EVisuProperty Property) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1274584"></a>

## UE::CADKernel::IsoTriangulatorImpl::CotangentCriteria

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator.h, строка 305 · function

```
double UE::CADKernel::IsoTriangulatorImpl::CotangentCriteria(const FVector & APoint,const FVector & BPoint,const FVector & PPoint,FVector & OutNormal)
```

AST · строки 305–327

```
307 Объявляет — const double BigValue = HUGE_VALUE;
309 Объявляет — FVector PA = APoint - PPoint;
310 Объявляет — FVector PB = BPoint - PPoint;
315 Объявляет — double ScalareProduct = PA | PB;
316 Записывает в OutNormal значение PA ^ PB
317 Объявляет — double NormOFScalarProduct = sqrt(OutNormal | OutNormal);
320 Если (NormOFScalarProduct < DOUBLE_SMALL_NUMBER)
322   Возвращает BigValue
326 Возвращает ScalareProduct / NormOFScalarProduct
```

<a id="sym-1274585"></a>

## UE::CADKernel::IsoTriangulatorImpl::CotangentCriteria

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator.h, строка 329 · function

```
double UE::CADKernel::IsoTriangulatorImpl::CotangentCriteria(const FVector2d & APoint,const FVector2d & BPoint,const FVector2d & PPoint)
```

AST · строки 329–351

```
331 Объявляет — const double BigValue = HUGE_VALUE;
333 Объявляет — FVector2d PA = APoint - PPoint;
334 Объявляет — FVector2d PB = BPoint - PPoint;
339 Объявляет — double ScalareProduct = PA | PB;
340 Объявляет — double OutNormal = PA ^ PB;
341 Объявляет — double NormOFPointProduct = FMath::Abs(OutNormal);
343 Если (NormOFPointProduct < DOUBLE_SMALL_NUMBER)
346   Возвращает BigValue
350 Возвращает ScalareProduct / NormOFPointProduct
```

<a id="sym-1274586"></a>

## UE::CADKernel::IsoTriangulatorImpl::IsoscelesCriteria

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator.h, строка 359 · function

```
FPairOfDouble UE::CADKernel::IsoTriangulatorImpl::IsoscelesCriteria(const FVector2d & APoint,const FVector2d & BPoint,const FVector2d & CPoint)
```

AST · строки 359–367

```
361 Объявляет — const double SlopeAB = ComputeSlope(APoint, BPoint);
362 Объявляет — const double SlopeAC = ComputeSlope(APoint, CPoint);
363 Объявляет — const double SlopeBC = ComputeSlope(BPoint, CPoint);
364 Объявляет — const double SlopeBA = SwapSlopeOrientation(SlopeAB);
366 Возвращает { TransformIntoOrientedSlope(SlopeAC - SlopeAB), TransformIntoOrientedSlope(SlopeBA - SlopeBC) }
```

<a id="sym-1274587"></a>

## UE::CADKernel::IsoTriangulatorImpl::IsoscelesCriteriaMax

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator.h, строка 369 · function

```
double UE::CADKernel::IsoTriangulatorImpl::IsoscelesCriteriaMax(const FVector2d & APoint,const FVector2d & BPoint,const FVector2d & CPoint)
```

AST · строки 369–373

```
371 Объявляет — const FPairOfDouble Criteria = IsoscelesCriteria(APoint, BPoint, CPoint);
372 Возвращает FMath::Max(Criteria.Value1, Criteria.Value2)
```

<a id="sym-1274588"></a>

## UE::CADKernel::IsoTriangulatorImpl::IsoscelesCriteriaMin

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator.h, строка 375 · function

```
double UE::CADKernel::IsoTriangulatorImpl::IsoscelesCriteriaMin(const FVector2d & APoint,const FVector2d & BPoint,const FVector2d & CPoint)
```

AST · строки 375–379

```
377 Объявляет — const FPairOfDouble Criteria = IsoscelesCriteria(APoint, BPoint, CPoint);
378 Возвращает FMath::Min(Criteria.Value1, Criteria.Value2)
```

<a id="sym-1274589"></a>

## UE::CADKernel::IsoTriangulatorImpl::EquilateralSlopeCriteria

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator.h, строка 381 · function

```
double UE::CADKernel::IsoTriangulatorImpl::EquilateralSlopeCriteria(const FVector2d & APoint,const FVector2d & BPoint,const FVector2d & CPoint)
```

AST · строки 381–395

```
383 Объявляет — const double SlopeAB = ComputeSlope(APoint, BPoint);
384 Объявляет — const double SlopeAC = ComputeSlope(APoint, CPoint);
385 Объявляет — const double SlopeBC = ComputeSlope(BPoint, CPoint);
386 Объявляет — const double SlopeBA = SwapSlopeOrientation(SlopeAB);
387 Объявляет — const double SlopeCA = SwapSlopeOrientation(SlopeAC);
388 Объявляет — const double SlopeCB = SwapSlopeOrientation(SlopeBC);
390 Объявляет — const double A = TransformIntoOrientedSlope(SlopeAC - SlopeAB);
391 Объявляет — const double B = TransformIntoOrientedSlope(SlopeBA - SlopeBC);
392 Объявляет — const double C = TransformIntoOrientedSlope(SlopeCB - SlopeCA);
394 Возвращает FMath::Max3(A, B, C)
```

<a id="sym-1274590"></a>

## UE::CADKernel::IsoTriangulatorImpl::EquilateralCriteria

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator.h, строка 398 · function

```
double UE::CADKernel::IsoTriangulatorImpl::EquilateralCriteria(const PointType & SegmentA,const PointType & SegmentB,const PointType & Point)
```

AST · строки 398–404

```
400 Объявляет — double Criteria1 = FMath::Abs(CoordinateOfProjectedPointOnSegment<PointType>(SegmentA, SegmentB, Point, false) - 0.5);
401 Объявляет — double Criteria2 = FMath::Abs(CoordinateOfProjectedPointOnSegment<PointType>(Point, SegmentA, SegmentB, false) - 0.5);
402 Объявляет — double Criteria3 = FMath::Abs(CoordinateOfProjectedPointOnSegment<PointType>(SegmentB, Point, SegmentA, false) - 0.5);
403 Возвращает Criteria1 + Criteria2 + Criteria3
```

<a id="sym-1274591"></a>

## UE::CADKernel::FIntersectionIsoSegmentTool::FIntersectionIsoSegmentTool

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IntersectionIsoSegmentTool.cpp, строка 9 · function

```
UE::CADKernel::FIntersectionIsoSegmentTool::FIntersectionIsoSegmentTool(const FGrid & InGrid,const double Tolerance)
```

AST · строки 9–27

```
10 Инициализирует — : Grid(InGrid)
12 Объявляет — TFunction<void(TArray<TPair<double, int32>>&, const TArray<double>&)> Reserve = [](TArray<TPair<double, int32>>& InCoordToIndex, const TArray<double>& InCuttingCoordinates) { InCoordToIndex.Reserve(InCuttingCoordinates.Num()); for (const double Coordinate : InCuttingCoordinates) { InCoordToIndex.Emplace(Coordinate, 0); } };
21 Вызывает Reserve(CoordToIndex[EIso::IsoU], Grid.GetUniformCuttingCoordinatesAlongIso(EIso::IsoU))
22 Вызывает Reserve(CoordToIndex[EIso::IsoV], Grid.GetUniformCuttingCoordinatesAlongIso(EIso::IsoV))
24 Объявляет — const int32 MaxSegmentCount = FMath::Min(Grid.InnerNodesCount(), Grid.GetCuttingCount(EIso::IsoU) * Grid.GetCuttingCount(EIso::IsoV) - Grid.InnerNodesCount());
25 Вызывает USegments.Reserve(MaxSegmentCount)
26 Вызывает VSegments.Reserve(MaxSegmentCount)
```

<a id="sym-1274592"></a>

## UE::CADKernel::FIntersectionIsoSegmentTool::FIntersectionIsoSegmentTool::__anonb66d5fce0102

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IntersectionIsoSegmentTool.cpp, строка 13 · function

```
UE::CADKernel::FIntersectionIsoSegmentTool::FIntersectionIsoSegmentTool::__anonb66d5fce0102(TArray<TPair<double, int32>>& InCoordToIndex, const TArray<double>& InCuttingCoordinates)
```

Лямбда AST · строки 13–19

```
12 Захват лямбды — []
14 Вызывает InCoordToIndex.Reserve(InCuttingCoordinates.Num())
15 Перебор — for (const double Coordinate : InCuttingCoordinates)
17   Вызывает InCoordToIndex.Emplace(Coordinate, 0)
```

<a id="sym-1274593"></a>

## UE::CADKernel::FIntersectionIsoSegmentTool::AddIsoSegment

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IntersectionIsoSegmentTool.cpp, строка 29 · function

```
void UE::CADKernel::FIntersectionIsoSegmentTool::AddIsoSegment(const FVector2d & StartPoint,const FVector2d & EndPoint,const ESegmentType InType)
```

AST · строки 29–44

```
31 Выбор ветви — switch(InType)
33   Ветка ESegmentType::IsoU
34     Вызывает USegments.Emplace(StartPoint, EndPoint)
35     Выходит из ближайшего цикла или switch — break;
37   Ветка ESegmentType::IsoV
38     Вызывает VSegments.Emplace(StartPoint, EndPoint)
39     Выходит из ближайшего цикла или switch — break;
41   Ветка default
42     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1274594"></a>

## UE::CADKernel::TCountIntersections

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IntersectionIsoSegmentTool.cpp, строка 47 · function

```
int32 UE::CADKernel::TCountIntersections(const TArray<TIsoSegment> & Segments,EIso Iso,int32 Index,const FSegment2D & InSegment,const FSurfacicBoundary & InSegmentBoundary)
```

AST · строки 47–91

```
49 Объявляет — using namespace IntersectionIsoSegmentTool;
51 Объявляет — const double Max = InSegmentBoundary.Get(Iso).GetMax();
53 Объявляет — int32 IntersectionCount = 0;
54 Объявляет — EIso OtherIso = Other(Iso);
55 Цикл — for (; Index < Segments.Num(); ++Index)
57   Объявляет — const FIntersectionIsoSegment& IsoSegment = Segments[Index];
58   Если (Max < IsoSegment.GetIsoCoordinate())
60     Выходит из ближайшего цикла или switch — break;
62   Если (InSegmentBoundary.Get(OtherIso).GetMin() > IsoSegment.GetMaxCoordinate())
64     Переходит к следующей итерации — continue;
66   Если (InSegmentBoundary.Get(OtherIso).GetMax() < IsoSegment.GetMinCoordinate())
68     Выходит из ближайшего цикла или switch — break;
71   Если (InSegmentBoundary.Get(OtherIso).GetMin() >= IsoSegment.GetMinCoordinate() && InSegmentBoundary.Get(OtherIso).GetMax() <= IsoSegment.GetMaxCoordinate())
74     Если (InSegmentBoundary.Get(Iso).GetMin() + DOUBLE_KINDA_SMALL_NUMBER > IsoSegment.GetIsoCoordinate() && InSegmentBoundary.Get(Iso).GetMax() - DOUBLE_KINDA_SMALL_NUMBER < IsoSegment.GetIsoCoordinate())
77       Переходит к следующей итерации — continue;
80     Операция — IntersectionCount++
81     Переходит к следующей итерации — continue;
84   Объявляет — const FSegment2D IsoSegment2D = IsoSegment.GetSegment2D();
85   Если (DoIntersect(InSegment, IsoSegment2D))
87     Операция — IntersectionCount++
90 Возвращает IntersectionCount
```

<a id="sym-1274595"></a>

## UE::CADKernel::TDoesIntersect

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IntersectionIsoSegmentTool.cpp, строка 94 · function

```
bool UE::CADKernel::TDoesIntersect(const TArray<TIsoSegment> & Segments,EIso Iso,int32 Index,const FSegment2D & InSegment,const FSurfacicBoundary & InSegmentBoundary)
```

AST · строки 94–138

```
96 Объявляет — using namespace IntersectionIsoSegmentTool;
98 Объявляет — const double Max = InSegmentBoundary.Get(Iso).GetMax();
100 Объявляет — int32 IntersectionCount = 0;
102 Объявляет — EIso OtherIso = Other(Iso);
103 Цикл — for (; Index < Segments.Num(); ++Index)
105   Объявляет — const FIntersectionIsoSegment& IsoSegment = Segments[Index];
106   Если (Max < IsoSegment.GetIsoCoordinate())
108     Выходит из ближайшего цикла или switch — break;
110   Если (InSegmentBoundary.Get(OtherIso).GetMin() > IsoSegment.GetMaxCoordinate())
112     Переходит к следующей итерации — continue;
114   Если (InSegmentBoundary.Get(OtherIso).GetMax() < IsoSegment.GetMinCoordinate())
116     Выходит из ближайшего цикла или switch — break;
119   Если (InSegmentBoundary.Get(OtherIso).GetMin() >= IsoSegment.GetMinCoordinate() && InSegmentBoundary.Get(OtherIso).GetMax() <= IsoSegment.GetMaxCoordinate())
122     Если (InSegmentBoundary.Get(Iso).GetMin() + DOUBLE_KINDA_SMALL_NUMBER > IsoSegment.GetIsoCoordinate() && InSegmentBoundary.Get(Iso).GetMax() - DOUBLE_KINDA_SMALL_NUMBER < IsoSegment.GetIsoCoordinate())
125       Переходит к следующей итерации — continue;
128     Возвращает true
131   Объявляет — const FSegment2D IsoSegment2D = IsoSegment.GetSegment2D();
132   Если (DoIntersect(InSegment, IsoSegment2D))
134     Возвращает true
137 Возвращает false
```

<a id="sym-1274596"></a>

## UE::CADKernel::FIntersectionIsoSegmentTool::CountIntersections

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IntersectionIsoSegmentTool.cpp, строка 140 · function

```
int32 UE::CADKernel::FIntersectionIsoSegmentTool::CountIntersections(const FIsoNode & StartPoint,const FIsoNode & EndPoint) const
```

AST · строки 140–149

```
142 Объявляет — const FSegment2D Segment(StartPoint.Get2DPoint(EGridSpace::UniformScaled, Grid), EndPoint.Get2DPoint(EGridSpace::UniformScaled, Grid));
143 Объявляет — const FSurfacicBoundary SegmentBoundary(Segment.Point0, Segment.Point1);
145 Объявляет — int32 IndexU = GetStartIndex(EIso::IsoU, SegmentBoundary);
146 Объявляет — int32 IndexV = GetStartIndex(EIso::IsoV, SegmentBoundary);
148 Возвращает TCountIntersections(USegments, EIso::IsoU, IndexU, Segment, SegmentBoundary) + TCountIntersections(VSegments, EIso::IsoV, IndexV, Segment, SegmentBoundary)
```

<a id="sym-1274597"></a>

## UE::CADKernel::FIntersectionIsoSegmentTool::DoesIntersect

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IntersectionIsoSegmentTool.cpp, строка 151 · function

```
bool UE::CADKernel::FIntersectionIsoSegmentTool::DoesIntersect(const FIsoNode & StartPoint,const FIsoNode & EndPoint) const
```

AST · строки 151–165

```
153 Объявляет — const FSegment2D Segment(StartPoint.Get2DPoint(EGridSpace::UniformScaled, Grid), EndPoint.Get2DPoint(EGridSpace::UniformScaled, Grid));
154 Объявляет — const FSurfacicBoundary SegmentBoundary(Segment.Point0, Segment.Point1);
156 Объявляет — int32 IndexU = GetStartIndex(EIso::IsoU, SegmentBoundary);
158 Если (TDoesIntersect(USegments, EIso::IsoU, IndexU, Segment, SegmentBoundary))
160   Возвращает true
163 Объявляет — int32 IndexV = GetStartIndex(EIso::IsoV, SegmentBoundary);
164 Возвращает TDoesIntersect(VSegments, EIso::IsoV, IndexV, Segment, SegmentBoundary)
```

<a id="sym-1274598"></a>

## UE::CADKernel::FIntersectionIsoSegmentTool::GetStartIndex

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IntersectionIsoSegmentTool.cpp, строка 167 · function

```
int32 UE::CADKernel::FIntersectionIsoSegmentTool::GetStartIndex(EIso Iso,const FSurfacicBoundary & SegmentBoundary) const
```

AST · строки 167–178

```
169 Объявляет — double Min = SegmentBoundary.Get(Iso).GetMin() - SMALL_NUMBER;
170 Перебор — for (const TPair<double, int32>& CoordIndex : CoordToIndex[Iso])
172   Если (Min < CoordIndex.Key)
174     Возвращает CoordIndex.Value
177 Возвращает CoordToIndex[Iso].Last().Value
```

<a id="sym-1274599"></a>

## UE::CADKernel::FIntersectionIsoSegmentTool::GetStartIndex

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IntersectionIsoSegmentTool.cpp, строка 180 · function

```
int32 UE::CADKernel::FIntersectionIsoSegmentTool::GetStartIndex(EIso Iso,double Min) const
```

AST · строки 180–191

```
182 Обновляет Min операцией -= с SMALL_NUMBER
183 Перебор — for (const TPair<double, int32>& CoordIndex : CoordToIndex[Iso])
185   Если (Min < CoordIndex.Key)
187     Возвращает CoordIndex.Value
190 Возвращает CoordToIndex[Iso].Last().Value
```

<a id="sym-1274600"></a>

## UE::CADKernel::SortCoordToIndex

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IntersectionIsoSegmentTool.cpp, строка 194 · function

```
void UE::CADKernel::SortCoordToIndex(TArray<TPair<double,int32>> & CoordToIndex,const TArray<TIsoSegment> & Segments)
```

AST · строки 194–214

```
196 Объявляет — int32 IndexOfCuttingCoordinate = 0;
197 Объявляет — double Coordinate = CoordToIndex[IndexOfCuttingCoordinate].Key + SMALL_NUMBER;
198 Объявляет — int32 SegmentCount = 0;
199 Перебор — for (const TIsoSegment& Segment : Segments)
201   Объявляет — const double IsoCoordinate = Segment.GetIsoCoordinate();
202   Цикл с условием — while (Coordinate < IsoCoordinate)
204     Операция — ++IndexOfCuttingCoordinate
205     Записывает в CoordToIndex[IndexOfCuttingCoordinate].Value значение SegmentCount
206     Записывает в Coordinate значение CoordToIndex[IndexOfCuttingCoordinate].Key + SMALL_NUMBER
208   Операция — ++SegmentCount
210 Цикл — for (++IndexOfCuttingCoordinate; IndexOfCuttingCoordinate < CoordToIndex.Num(); ++IndexOfCuttingCoordinate)
212   Записывает в CoordToIndex[IndexOfCuttingCoordinate].Value значение SegmentCount
```

<a id="sym-1274601"></a>

## UE::CADKernel::FIntersectionIsoSegmentTool::Sort

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IntersectionIsoSegmentTool.cpp, строка 216 · function

```
void UE::CADKernel::FIntersectionIsoSegmentTool::Sort()
```

AST · строки 216–225

```
218 Вызывает USegments.Sort()
219 Вызывает VSegments.Sort()
221 Вызывает SortCoordToIndex(CoordToIndex[EIso::IsoU], USegments)
222 Вызывает SortCoordToIndex(CoordToIndex[EIso::IsoV], VSegments)
224 Записывает в bIsSorted значение true
```

<a id="sym-1274602"></a>

## UE::CADKernel::FIntersectionIsoSegmentTool::Display

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IntersectionIsoSegmentTool.cpp, строка 230 · function

```
void UE::CADKernel::FIntersectionIsoSegmentTool::Display(bool bDisplay,const TCHAR * Message,EVisuProperty Property) const
```

AST · строки 230–251

```
232 Если (!bDisplay)
234   Завершает вызов без значения
237 Объявляет — int32 Index = 0;
238 Вызывает Open3DDebugSession(Message)
239 Перебор — for (const IntersectionIsoSegmentTool::FIntersectionIsoSegment& Segment : USegments)
241   Объявляет — const FSegment2D Segment2D = Segment.GetSegment2D();
242   Вызывает DisplaySegment(Segment2D[0] * DisplayScale, Segment2D[1] * DisplayScale, Index++, Property)
244 Перебор — for (const IntersectionIsoSegmentTool::FIntersectionIsoSegment& Segment : VSegments)
246   Объявляет — const FSegment2D Segment2D = Segment.GetSegment2D();
247   Вызывает DisplaySegment(Segment2D[0] * DisplayScale, Segment2D[1] * DisplayScale, Index++, Property)
249 Вызывает Close3DDebugSession()
250 Вызывает Wait()
```

<a id="sym-1274603"></a>

## UE::CADKernel::IntersectionIsoSegmentTool::FIntersectionIsoSegment::FIntersectionIsoSegment

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IntersectionIsoSegmentTool.h, строка 27 · function

```
UE::CADKernel::IntersectionIsoSegmentTool::FIntersectionIsoSegment::FIntersectionIsoSegment(const FVector2d & StartPoint,const FVector2d & EndPoint,const double InIsoCoordinate,const double InStartCoordinate,const double InEndCoordinate)
```

AST · строки 27–33

```
28 Инициализирует — : Point0(StartPoint) , Point1(EndPoint) , IsoCoordinate(InIsoCoordinate) , MinCoordinate(FMath::Min(InStartCoordinate, InEndCoordinate)) , MaxCoordinate(FMath::Max(InStartCoordinate, InEndCoordinate))
33 Пустое тело функции.
```

<a id="sym-1274604"></a>

## UE::CADKernel::IntersectionIsoSegmentTool::FIntersectionIsoSegment::~FIntersectionIsoSegment

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IntersectionIsoSegmentTool.h, строка 35 · function

```
UE::CADKernel::IntersectionIsoSegmentTool::FIntersectionIsoSegment::~FIntersectionIsoSegment()
```

AST · строки 35–36

```
36 Пустое тело функции.
```

<a id="sym-1274605"></a>

## UE::CADKernel::IntersectionIsoSegmentTool::FIntersectionIsoSegment::GetMinPoint

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IntersectionIsoSegmentTool.h, строка 38 · prototype

```
FVector2d UE::CADKernel::IntersectionIsoSegmentTool::FIntersectionIsoSegment::GetMinPoint() const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1274606"></a>

## UE::CADKernel::IntersectionIsoSegmentTool::FIntersectionIsoSegment::GetMaxPoint

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IntersectionIsoSegmentTool.h, строка 39 · prototype

```
FVector2d UE::CADKernel::IntersectionIsoSegmentTool::FIntersectionIsoSegment::GetMaxPoint() const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1274607"></a>

## UE::CADKernel::IntersectionIsoSegmentTool::FIntersectionIsoSegment::GetIsoCoordinate

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IntersectionIsoSegmentTool.h, строка 41 · function

```
double UE::CADKernel::IntersectionIsoSegmentTool::FIntersectionIsoSegment::GetIsoCoordinate() const
```

AST · строки 41–44

```
43 Возвращает IsoCoordinate
```

<a id="sym-1274608"></a>

## UE::CADKernel::IntersectionIsoSegmentTool::FIntersectionIsoSegment::GetMinCoordinate

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IntersectionIsoSegmentTool.h, строка 46 · function

```
double UE::CADKernel::IntersectionIsoSegmentTool::FIntersectionIsoSegment::GetMinCoordinate() const
```

AST · строки 46–49

```
48 Возвращает MinCoordinate
```

<a id="sym-1274609"></a>

## UE::CADKernel::IntersectionIsoSegmentTool::FIntersectionIsoSegment::GetMaxCoordinate

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IntersectionIsoSegmentTool.h, строка 51 · function

```
double UE::CADKernel::IntersectionIsoSegmentTool::FIntersectionIsoSegment::GetMaxCoordinate() const
```

AST · строки 51–54

```
53 Возвращает MaxCoordinate
```

<a id="sym-1274610"></a>

## UE::CADKernel::IntersectionIsoSegmentTool::FIntersectionIsoSegment::GetSegment2D

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IntersectionIsoSegmentTool.h, строка 56 · function

```
FSegment2D UE::CADKernel::IntersectionIsoSegmentTool::FIntersectionIsoSegment::GetSegment2D() const
```

Возвращает результат FSegment2D с аргументами Point0, Point1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–59

```
58 Возвращает FSegment2D(Point0, Point1)
```

<a id="sym-1274611"></a>

## UE::CADKernel::IntersectionIsoSegmentTool::operator <

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IntersectionIsoSegmentTool.h, строка 61 · function

```
bool UE::CADKernel::IntersectionIsoSegmentTool::operator <(const FIntersectionIsoSegment & A,const FIntersectionIsoSegment & B)
```

AST · строки 61–71

```
63 Если (FMath::IsNearlyEqual(A.IsoCoordinate, B.IsoCoordinate))
65   Возвращает A.MinCoordinate < B.MinCoordinate
67 Иначе
69   Возвращает A.IsoCoordinate < B.IsoCoordinate
```

<a id="sym-1274612"></a>

## UE::CADKernel::IntersectionIsoSegmentTool::FIsoUSegment::FIsoUSegment

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IntersectionIsoSegmentTool.h, строка 77 · function

```
UE::CADKernel::IntersectionIsoSegmentTool::FIsoUSegment::FIsoUSegment(const FVector2d & StartPoint,const FVector2d & EndPoint)
```

AST · строки 77–79

```
78 Инициализирует — : FIntersectionIsoSegment(StartPoint, EndPoint, StartPoint.X, StartPoint.Y, EndPoint.Y)
79 Пустое тело функции.
```

<a id="sym-1274613"></a>

## UE::CADKernel::IntersectionIsoSegmentTool::FIsoUSegment::GetMinPoint

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IntersectionIsoSegmentTool.h, строка 81 · function

```
FVector2d UE::CADKernel::IntersectionIsoSegmentTool::FIsoUSegment::GetMinPoint() const
```

AST · строки 81–84

```
83 Возвращает FVector2d(GetIsoCoordinate(), GetMinCoordinate())
```

<a id="sym-1274614"></a>

## UE::CADKernel::IntersectionIsoSegmentTool::FIsoUSegment::GetMaxPoint

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IntersectionIsoSegmentTool.h, строка 85 · function

```
FVector2d UE::CADKernel::IntersectionIsoSegmentTool::FIsoUSegment::GetMaxPoint() const
```

AST · строки 85–88

```
87 Возвращает FVector2d(GetIsoCoordinate(), GetMaxCoordinate())
```

<a id="sym-1274615"></a>

## UE::CADKernel::IntersectionIsoSegmentTool::FIsoVSegment::FIsoVSegment

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IntersectionIsoSegmentTool.h, строка 94 · function

```
UE::CADKernel::IntersectionIsoSegmentTool::FIsoVSegment::FIsoVSegment(const FVector2d & StartPoint,const FVector2d & EndPoint)
```

AST · строки 94–96

```
95 Инициализирует — : FIntersectionIsoSegment(StartPoint, EndPoint, StartPoint.Y, StartPoint.X, EndPoint.X)
96 Пустое тело функции.
```

<a id="sym-1274616"></a>

## UE::CADKernel::IntersectionIsoSegmentTool::FIsoVSegment::GetMinPoint

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IntersectionIsoSegmentTool.h, строка 98 · function

```
FVector2d UE::CADKernel::IntersectionIsoSegmentTool::FIsoVSegment::GetMinPoint() const
```

AST · строки 98–101

```
100 Возвращает FVector2d(GetMinCoordinate(), GetIsoCoordinate())
```

<a id="sym-1274617"></a>

## UE::CADKernel::IntersectionIsoSegmentTool::FIsoVSegment::GetMaxPoint

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IntersectionIsoSegmentTool.h, строка 103 · function

```
FVector2d UE::CADKernel::IntersectionIsoSegmentTool::FIsoVSegment::GetMaxPoint() const
```

AST · строки 103–106

```
105 Возвращает FVector2d(GetMaxCoordinate(), GetIsoCoordinate())
```

<a id="sym-1274618"></a>

## UE::CADKernel::FIntersectionIsoSegmentTool::FIntersectionIsoSegmentTool

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IntersectionIsoSegmentTool.h, строка 125 · prototype

```
UE::CADKernel::FIntersectionIsoSegmentTool::FIntersectionIsoSegmentTool(const FGrid & InGrid,const double Tolerance)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274591)

<a id="sym-1274619"></a>

## UE::CADKernel::FIntersectionIsoSegmentTool::AddIsoSegment

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IntersectionIsoSegmentTool.h, строка 127 · prototype

```
void UE::CADKernel::FIntersectionIsoSegmentTool::AddIsoSegment(const FVector2d & StartPoint,const FVector2d & EndPoint,const ESegmentType InType)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274593)

<a id="sym-1274620"></a>

## UE::CADKernel::FIntersectionIsoSegmentTool::DoesIntersect

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IntersectionIsoSegmentTool.h, строка 129 · prototype

```
bool UE::CADKernel::FIntersectionIsoSegmentTool::DoesIntersect(const FIsoNode & StartNode,const FIsoNode & EndNode) const
```

[Разбор связанной реализации](symbols-1275.md#sym-1274597)

<a id="sym-1274621"></a>

## UE::CADKernel::FIntersectionIsoSegmentTool::CountIntersections

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IntersectionIsoSegmentTool.h, строка 131 · prototype

```
int32 UE::CADKernel::FIntersectionIsoSegmentTool::CountIntersections(const FIsoNode & StartNode,const FIsoNode & EndNode) const
```

[Разбор связанной реализации](symbols-1275.md#sym-1274596)

<a id="sym-1274622"></a>

## UE::CADKernel::FIntersectionIsoSegmentTool::Sort

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IntersectionIsoSegmentTool.h, строка 133 · prototype

```
void UE::CADKernel::FIntersectionIsoSegmentTool::Sort()
```

[Разбор связанной реализации](symbols-1275.md#sym-1274601)

<a id="sym-1274623"></a>

## UE::CADKernel::FIntersectionIsoSegmentTool::GetStartIndex

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IntersectionIsoSegmentTool.h, строка 136 · prototype

```
int32 UE::CADKernel::FIntersectionIsoSegmentTool::GetStartIndex(EIso Iso,double Min) const
```

[Разбор связанной реализации](symbols-1275.md#sym-1274599)

<a id="sym-1274624"></a>

## UE::CADKernel::FIntersectionIsoSegmentTool::GetStartIndex

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IntersectionIsoSegmentTool.h, строка 137 · prototype

```
int32 UE::CADKernel::FIntersectionIsoSegmentTool::GetStartIndex(EIso Iso,const FSurfacicBoundary & Boundary) const
```

[Разбор связанной реализации](symbols-1275.md#sym-1274598)

<a id="sym-1274625"></a>

## UE::CADKernel::FIntersectionIsoSegmentTool::Display

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IntersectionIsoSegmentTool.h, строка 141 · prototype

```
void UE::CADKernel::FIntersectionIsoSegmentTool::Display(bool bDisplay,const TCHAR * Message,EVisuProperty Property=EVisuProperty::BlueCurve) const
```

[Разбор связанной реализации](symbols-1275.md#sym-1274602)

<a id="sym-1274626"></a>

## UE::CADKernel::FIntersectionSegmentTool::FindIntersectingSegment

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IntersectionSegmentTool.cpp, строка 14 · function

```
const FIsoSegment * UE::CADKernel::FIntersectionSegmentTool::FindIntersectingSegment(const FIsoSegment & Segment) const
```

AST · строки 14–19

```
16 Объявляет — using namespace IntersectionSegmentTool;
17 Объявляет — const IntersectionSegmentTool::FSegment* IntersectingSegment = TIntersectionSegmentTool<IntersectionSegmentTool::FSegment>::FindIntersectingSegment(&Segment.GetFirstNode(), &Segment.GetSecondNode());
18 Возвращает IntersectingSegment ? IntersectingSegment->GetIsoSegment() : nullptr
```

<a id="sym-1274627"></a>

## UE::CADKernel::FIntersectionSegmentTool::FindIntersectingSegment

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IntersectionSegmentTool.cpp, строка 21 · function

```
FIsoSegment * UE::CADKernel::FIntersectionSegmentTool::FindIntersectingSegment(const FIsoSegment & Segment)
```

AST · строки 21–24

```
23 Возвращает const_cast<FIsoSegment*> (static_cast<const FIntersectionSegmentTool*>(this)->FindIntersectingSegment(Segment))
```

<a id="sym-1274628"></a>

## UE::CADKernel::IntersectionSegmentTool::FSegment::FSegment

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IntersectionSegmentTool.cpp, строка 26 · function

```
UE::CADKernel::IntersectionSegmentTool::FSegment::FSegment(const FGrid & Grid,const double Tolerance,const FIsoNode & StartNode,const FIsoNode & EndNode)
```

Границы Ctags · строки 26–30

```
29 Пустое тело функции.
```

<a id="sym-1274629"></a>

## UE::CADKernel::IntersectionSegmentTool::FSegment::FSegment

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IntersectionSegmentTool.cpp, строка 32 · function

```
UE::CADKernel::IntersectionSegmentTool::FSegment::FSegment(const FGrid & Grid,const double Tolerance,const FIsoNode & StartNode,const FVector2d & EndPoint)
```

Границы Ctags · строки 32–36

```
35 Пустое тело функции.
```

<a id="sym-1274630"></a>

## UE::CADKernel::IntersectionSegmentTool::FSegment::FSegment

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IntersectionSegmentTool.cpp, строка 38 · function

```
UE::CADKernel::IntersectionSegmentTool::FSegment::FSegment(const FGrid & Grid,const double Tolerance,const FIsoSegment & InSegment)
```

Границы Ctags · строки 38–42

```
41 Пустое тело функции.
```

<a id="sym-1274631"></a>

## UE::CADKernel::IntersectionSegmentTool::FSegment::IsValid

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IntersectionSegmentTool.cpp, строка 44 · function

```
bool UE::CADKernel::IntersectionSegmentTool::FSegment::IsValid() const
```

Границы Ctags · строки 44–47

```
46 Возвращает IsoSegment != nullptr && !IsoSegment->IsDelete()
```

<a id="sym-1274632"></a>

## UE::CADKernel::IntersectionSegmentTool::FSegment::GetFirstNode

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IntersectionSegmentTool.cpp, строка 50 · function

```
const FIsoNode * UE::CADKernel::IntersectionSegmentTool::FSegment::GetFirstNode() const
```

Границы Ctags · строки 50–53

```
52 Возвращает &IsoSegment->GetFirstNode()
```

<a id="sym-1274633"></a>

## UE::CADKernel::IntersectionSegmentTool::FSegment::GetSecondNode

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IntersectionSegmentTool.cpp, строка 55 · function

```
const FIsoNode * UE::CADKernel::IntersectionSegmentTool::FSegment::GetSecondNode() const
```

Границы Ctags · строки 55–58

```
57 Возвращает &IsoSegment->GetSecondNode()
```

<a id="sym-1274634"></a>

## UE::CADKernel::IntersectionToolBase::FSegment::FSegment

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IntersectionSegmentTool.h, строка 44 · function

```
UE::CADKernel::IntersectionToolBase::FSegment::FSegment(const double Tolerance,const FVector2d & StartPoint,const FVector2d & EndPoint)
```

AST · строки 44–50

```
45 Инициализирует — : Segment2D(StartPoint, EndPoint) , Boundary(StartPoint, EndPoint, Tolerance)
48 Записывает в AxisMin значение Boundary[EIso::IsoU].Min + Boundary[EIso::IsoV].Min
49 Записывает в AxisMax значение Boundary[EIso::IsoU].Max + Boundary[EIso::IsoV].Max
```

<a id="sym-1274635"></a>

## UE::CADKernel::IntersectionToolBase::FSegment::~FSegment

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IntersectionSegmentTool.h, строка 52 · prototype

```
UE::CADKernel::IntersectionToolBase::FSegment::~FSegment()
```

Явное объявление · строки 52–52

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1274636"></a>

## UE::CADKernel::IntersectionToolBase::FSegment::IsValid

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IntersectionSegmentTool.h, строка 54 · prototype

```
bool UE::CADKernel::IntersectionToolBase::FSegment::IsValid() const
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1274637"></a>

## UE::CADKernel::IntersectionToolBase::FSegment::GetFirstNode

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IntersectionSegmentTool.h, строка 56 · prototype

```
const FIsoNode * UE::CADKernel::IntersectionToolBase::FSegment::GetFirstNode() const
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1274638"></a>

## UE::CADKernel::IntersectionToolBase::FSegment::GetSecondNode

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IntersectionSegmentTool.h, строка 57 · prototype

```
const FIsoNode * UE::CADKernel::IntersectionToolBase::FSegment::GetSecondNode() const
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1274639"></a>

## UE::CADKernel::IntersectionToolBase::FSegment::GetIsoSegment

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IntersectionSegmentTool.h, строка 59 · function

```
const FIsoSegment * UE::CADKernel::IntersectionToolBase::FSegment::GetIsoSegment() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 59–62

```
61 Возвращает nullptr
```

<a id="sym-1274640"></a>

## UE::CADKernel::IntersectionToolBase::FSegment::IsSuperimposed

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IntersectionSegmentTool.h, строка 64 · function

```
EConnectionType UE::CADKernel::IntersectionToolBase::FSegment::IsSuperimposed(const FSegment2D & SegmentAB,const FSegment2D & SegmentCD,bool bSameOrientation)
```

AST · строки 64–78

```
66 Объявляет — const FVector2d AB = SegmentAB.GetVector().GetSafeNormal();
67 Объявляет — const FVector2d CD = SegmentCD.GetVector().GetSafeNormal();
68 Объявляет — const double ParallelCoef = AB ^ CD;
69 Если (FMath::IsNearlyZero(ParallelCoef, DOUBLE_KINDA_SMALL_NUMBER))
71   Объявляет — const double OrientationCoef = AB | CD;
72   Если ((OrientationCoef >= 0) == bSameOrientation)
74     Возвращает EConnectionType::SuperimposedByOrOn
77 Возвращает EConnectionType::StartFrom
```

<a id="sym-1274641"></a>

## UE::CADKernel::IntersectionToolBase::FSegment::DoesItStartFromAndSuperimposed

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IntersectionSegmentTool.h, строка 80 · function

```
EConnectionType UE::CADKernel::IntersectionToolBase::FSegment::DoesItStartFromAndSuperimposed(const FIsoNode * StartNode,const FVector2d * EndPoint,const FSegment2D & InSegment) const
```

AST · строки 80–94

```
82 Если (GetFirstNode() == StartNode)
84   Объявляет — constexpr bool bSameOrientation = true;
85   Возвращает IsSuperimposed(Segment2D, InSegment, bSameOrientation)
87 Если (GetSecondNode() == StartNode)
89   Объявляет — constexpr bool bNotSameOrientation = false;
90   Возвращает IsSuperimposed(Segment2D, InSegment, bNotSameOrientation)
93 Возвращает EConnectionType::DoesntStartFrom
```

<a id="sym-1274642"></a>

## UE::CADKernel::IntersectionToolBase::FSegment::DoesItStartFromAndSuperimposed

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IntersectionSegmentTool.h, строка 96 · function

```
EConnectionType UE::CADKernel::IntersectionToolBase::FSegment::DoesItStartFromAndSuperimposed(const FVector2d * StartPoint,const FVector2d * EndPoint,const FSegment2D & InSegment) const
```

AST · строки 96–99

```
98 Возвращает EConnectionType::DoesntStartFrom
```

<a id="sym-1274643"></a>

## UE::CADKernel::IntersectionToolBase::FSegment::DoesItStartFromAndSuperimposed

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IntersectionSegmentTool.h, строка 101 · function

```
EConnectionType UE::CADKernel::IntersectionToolBase::FSegment::DoesItStartFromAndSuperimposed(const FIsoNode * StartNode,const FIsoNode * EndNode,const FSegment2D & InSegment) const
```

AST · строки 101–132

```
103 Если (GetFirstNode() == StartNode)
105   Если (GetSecondNode() == EndNode)
107     Возвращает EConnectionType::SameSegment
109   Возвращает IsSuperimposed(Segment2D, InSegment, true)
112 Если (GetSecondNode() == EndNode)
114   Возвращает IsSuperimposed(Segment2D, InSegment, true)
117 Если (GetFirstNode() == EndNode)
119   Если (GetSecondNode() == StartNode)
121     Возвращает EConnectionType::SameSegment
123   Возвращает IsSuperimposed(Segment2D, InSegment, false)
126 Если (GetSecondNode() == StartNode)
128   Возвращает IsSuperimposed(Segment2D, InSegment, false)
131 Возвращает EConnectionType::DoesntStartFrom
```

<a id="sym-1274644"></a>

## UE::CADKernel::IntersectionToolBase::FSegment::IsFullyBefore

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IntersectionSegmentTool.h, строка 134 · function

```
bool UE::CADKernel::IntersectionToolBase::FSegment::IsFullyBefore(const FSegment & Segment) const
```

Результат определяет оператор < для левого операнда AxisMax и правого операнда Segment.AxisMin.

AST · строки 134–137

```
136 Возвращает AxisMax < Segment.AxisMin
```

<a id="sym-1274645"></a>

## UE::CADKernel::IntersectionToolBase::FSegment::IsFullyAfter

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IntersectionSegmentTool.h, строка 139 · function

```
bool UE::CADKernel::IntersectionToolBase::FSegment::IsFullyAfter(const FSegment & Segment) const
```

Результат определяет оператор < для левого операнда Segment.AxisMax и правого операнда AxisMin.

AST · строки 139–142

```
141 Возвращает Segment.AxisMax < AxisMin
```

<a id="sym-1274646"></a>

## UE::CADKernel::IntersectionToolBase::FSegment::CouldItIntersect

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IntersectionSegmentTool.h, строка 144 · function

```
bool UE::CADKernel::IntersectionToolBase::FSegment::CouldItIntersect(const FSurfacicBoundary & SegmentBoundary) const
```

AST · строки 144–156

```
146 Если ((Boundary[EIso::IsoU].Min > SegmentBoundary[EIso::IsoU].Max) || (Boundary[EIso::IsoV].Min > SegmentBoundary[EIso::IsoV].Max))
148   Возвращает false
151 Если ((Boundary[EIso::IsoU].Max < SegmentBoundary[EIso::IsoU].Min) || (Boundary[EIso::IsoV].Max < SegmentBoundary[EIso::IsoV].Min))
153   Возвращает false
155 Возвращает true
```

<a id="sym-1274647"></a>

## UE::CADKernel::IntersectionToolBase::FSegment::DoesItIntersect

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IntersectionSegmentTool.h, строка 158 · function

```
bool UE::CADKernel::IntersectionToolBase::FSegment::DoesItIntersect(const FSegment & Segment) const
```

AST · строки 158–166

```
160 Если (!CouldItIntersect(Segment.Boundary))
162   Возвращает false
165 Возвращает DoIntersect(Segment2D, Segment.Segment2D)
```

<a id="sym-1274648"></a>

## UE::CADKernel::IntersectionToolBase::FSegment::IsParallelWith

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IntersectionSegmentTool.h, строка 168 · function

```
bool UE::CADKernel::IntersectionToolBase::FSegment::IsParallelWith(const FSegment & Segment) const
```

Возвращает результат AreParallel с аргументами Segment2D, Segment.Segment2D. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 168–171

```
170 Возвращает AreParallel(Segment2D, Segment.Segment2D)
```

<a id="sym-1274649"></a>

## UE::CADKernel::IntersectionSegmentTool::FSegment::FSegment

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IntersectionSegmentTool.h, строка 182 · prototype

```
UE::CADKernel::IntersectionSegmentTool::FSegment::FSegment(const FGrid & Grid,const double Tolerance,const FIsoSegment & InSegment)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274630)

<a id="sym-1274650"></a>

## UE::CADKernel::IntersectionSegmentTool::FSegment::FSegment

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IntersectionSegmentTool.h, строка 183 · prototype

```
UE::CADKernel::IntersectionSegmentTool::FSegment::FSegment(const FGrid & Grid,const double Tolerance,const FIsoNode & StartNode,const FIsoNode & EndNode)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274628)

<a id="sym-1274651"></a>

## UE::CADKernel::IntersectionSegmentTool::FSegment::FSegment

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IntersectionSegmentTool.h, строка 184 · prototype

```
UE::CADKernel::IntersectionSegmentTool::FSegment::FSegment(const FGrid & Grid,const double Tolerance,const FIsoNode & StartNode,const FVector2d & EndPoint)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274629)

<a id="sym-1274652"></a>

## UE::CADKernel::IntersectionSegmentTool::FSegment::FSegment

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IntersectionSegmentTool.h, строка 185 · function

```
UE::CADKernel::IntersectionSegmentTool::FSegment::FSegment(const FGrid & Grid,const double Tolerance,const FVector2d & StartPoint,const FVector2d & EndPoint)
```

AST · строки 185–189

```
186 Инициализирует — : IntersectionToolBase::FSegment(Tolerance, StartPoint, EndPoint) , IsoSegment(nullptr)
188 Пустое тело функции.
```

<a id="sym-1274653"></a>

## UE::CADKernel::IntersectionSegmentTool::FSegment::IsValid

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IntersectionSegmentTool.h, строка 191 · prototype

```
bool UE::CADKernel::IntersectionSegmentTool::FSegment::IsValid() const
```

[Разбор связанной реализации](symbols-1275.md#sym-1274631)

<a id="sym-1274654"></a>

## UE::CADKernel::IntersectionSegmentTool::FSegment::GetFirstNode

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IntersectionSegmentTool.h, строка 193 · prototype

```
const FIsoNode * UE::CADKernel::IntersectionSegmentTool::FSegment::GetFirstNode() const
```

[Разбор связанной реализации](symbols-1275.md#sym-1274632)

<a id="sym-1274655"></a>

## UE::CADKernel::IntersectionSegmentTool::FSegment::GetSecondNode

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IntersectionSegmentTool.h, строка 194 · prototype

```
const FIsoNode * UE::CADKernel::IntersectionSegmentTool::FSegment::GetSecondNode() const
```

[Разбор связанной реализации](symbols-1275.md#sym-1274633)

<a id="sym-1274656"></a>

## UE::CADKernel::IntersectionSegmentTool::FSegment::GetIsoSegment

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IntersectionSegmentTool.h, строка 196 · function

```
const FIsoSegment * UE::CADKernel::IntersectionSegmentTool::FSegment::GetIsoSegment() const
```

AST · строки 196–199

```
198 Возвращает IsoSegment
```

<a id="sym-1274657"></a>

## UE::CADKernel::TIntersectionSegmentTool::TIntersectionSegmentTool

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IntersectionSegmentTool.h, строка 217 · function

```
UE::CADKernel::TIntersectionSegmentTool::TIntersectionSegmentTool(const FGrid & InGrid,const double InTolerance)
```

AST · строки 217–222

```
218 Инициализирует — : Grid(InGrid) , bSegmentsAreSorted(false) , Tolerance(InTolerance)
221 Пустое тело функции.
```

<a id="sym-1274658"></a>

## UE::CADKernel::TIntersectionSegmentTool::~TIntersectionSegmentTool

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IntersectionSegmentTool.h, строка 224 · prototype

```
UE::CADKernel::TIntersectionSegmentTool::~TIntersectionSegmentTool()
```

Явное объявление · строки 224–224

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1274659"></a>

## UE::CADKernel::TIntersectionSegmentTool::Empty

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IntersectionSegmentTool.h, строка 226 · function

```
void UE::CADKernel::TIntersectionSegmentTool::Empty(int32 InMaxNum)
```

AST · строки 226–230

```
228 Вызывает Segments.Reset(InMaxNum)
229 Записывает в bSegmentsAreSorted значение false
```

<a id="sym-1274660"></a>

## UE::CADKernel::TIntersectionSegmentTool::Reserve

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IntersectionSegmentTool.h, строка 232 · function

```
void UE::CADKernel::TIntersectionSegmentTool::Reserve(int32 InMaxNum)
```

Передаёт управление Segments.Reserve с аргументами InMaxNum. Сам вызов записан как отдельная инструкция.

AST · строки 232–235

```
234 Вызывает Segments.Reserve(InMaxNum)
```

<a id="sym-1274661"></a>

## UE::CADKernel::TIntersectionSegmentTool::RemoveLast

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IntersectionSegmentTool.h, строка 237 · function

```
void UE::CADKernel::TIntersectionSegmentTool::RemoveLast()
```

AST · строки 237–242

```
239 Вызывает ensureCADKernel(!bSegmentsAreSorted)
240 Вызывает Segments.RemoveAt(Segments.Num() - 1)
241 Записывает в bSegmentsAreSorted значение false
```

<a id="sym-1274662"></a>

## UE::CADKernel::TIntersectionSegmentTool::SetCount

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IntersectionSegmentTool.h, строка 244 · function

```
void UE::CADKernel::TIntersectionSegmentTool::SetCount(int32 NewCount)
```

AST · строки 244–248

```
246 Вызывает ensureCADKernel(NewCount < Segments.Num() && !bSegmentsAreSorted)
247 Вызывает Segments.SetNum(NewCount)
```

<a id="sym-1274663"></a>

## UE::CADKernel::TIntersectionSegmentTool::Count

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IntersectionSegmentTool.h, строка 250 · function

```
int32 UE::CADKernel::TIntersectionSegmentTool::Count()
```

Возвращает результат Segments.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 250–253

```
252 Возвращает Segments.Num()
```

<a id="sym-1274664"></a>

## UE::CADKernel::TIntersectionSegmentTool::Sort

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IntersectionSegmentTool.h, строка 258 · function

```
void UE::CADKernel::TIntersectionSegmentTool::Sort()
```

AST · строки 258–262

```
260 Вызывает Algo::Sort(Segments, [](const SegmentType& Segment1, const SegmentType& Segment2) { return Segment1.AxisMin < Segment2.AxisMin; })
261 Записывает в bSegmentsAreSorted значение true
```

<a id="sym-1274665"></a>

## UE::CADKernel::TIntersectionSegmentTool::Sort::__anon743279680102

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IntersectionSegmentTool.h, строка 260 · function

```
UE::CADKernel::TIntersectionSegmentTool::Sort::__anon743279680102(const SegmentType& Segment1, const SegmentType& Segment2)
```

Лямбда AST · строки 260–260

```
260 Захват лямбды — []
260 Возвращает Segment1.AxisMin < Segment2.AxisMin
```

<a id="sym-1274666"></a>

## UE::CADKernel::TIntersectionSegmentTool::FindIntersectingSegment

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IntersectionSegmentTool.h, строка 265 · function

```
const SegmentType * UE::CADKernel::TIntersectionSegmentTool::FindIntersectingSegment(const ExtremityType1 * StartExtremity,const ExtremityType2 * EndExtremity) const
```

AST · строки 265–309

```
267 Объявляет — using namespace IntersectionSegmentTool;
268 Объявляет — const SegmentType InSegment(Grid, Tolerance, *StartExtremity, *EndExtremity);
270 Перебор — for (const SegmentType& Segment : Segments)
272   Если (!Segment.IsValid())
274     Переходит к следующей итерации — continue;
277   Если (bSegmentsAreSorted)
279     Если (Segment.IsFullyBefore(InSegment))
281       Переходит к следующей итерации — continue;
284     Если (Segment.IsFullyAfter(InSegment))
286       Выходит из ближайшего цикла или switch — break;
290   Выбор ветви — switch (Segment.DoesItStartFromAndSuperimposed(StartExtremity, EndExtremity, InSegment.Segment2D))
292     Ветка EConnectionType::SameSegment
293     Ветка EConnectionType::StartFrom
294       Переходит к следующей итерации — continue;
295     Ветка EConnectionType::SuperimposedByOrOn
296       Возвращает &Segment
297     Ветка EConnectionType::DoesntStartFrom
298     Ветка default
299       Выходит из ближайшего цикла или switch — break;
302   Если (Segment.DoesItIntersect(InSegment))
304     Возвращает &Segment
308 Возвращает nullptr
```

<a id="sym-1274667"></a>

## UE::CADKernel::TIntersectionSegmentTool::FindIntersectingSegments

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IntersectionSegmentTool.h, строка 312 · function

```
int32 UE::CADKernel::TIntersectionSegmentTool::FindIntersectingSegments(const ExtremityType1 * StartExtremity,const ExtremityType2 * EndExtremity,TArray<const FIsoSegment * > * OutIntersectedSegments) const
```

AST · строки 312–371

```
314 Объявляет — SegmentType InSegment(Grid, Tolerance, *StartExtremity, *EndExtremity);
315 Если (OutIntersectedSegments)
317   Вызывает OutIntersectedSegments->Reset(10)
320 Объявляет — int32 IntersectionCount = 0;
321 Перебор — for (const SegmentType& Segment : Segments)
323   Если (!Segment.IsValid())
325     Переходит к следующей итерации — continue;
328   Если (bSegmentsAreSorted)
330     Если (Segment.IsFullyBefore(InSegment))
332       Переходит к следующей итерации — continue;
335     Если (Segment.IsFullyAfter(InSegment))
337       Выходит из ближайшего цикла или switch — break;
341   Выбор ветви — switch (Segment.DoesItStartFromAndSuperimposed(StartExtremity, EndExtremity, InSegment.Segment2D))
343     Ветка EConnectionType::StartFrom
344     Ветка EConnectionType::SameSegment
345       Переходит к следующей итерации — continue;
347     Ветка EConnectionType::SuperimposedByOrOn
348       Операция — ++IntersectionCount
349       Если (OutIntersectedSegments)
351         Вызывает OutIntersectedSegments->Add(Segment.GetIsoSegment())
353       Переходит к следующей итерации — continue;
355     Ветка EConnectionType::DoesntStartFrom
356     Ветка default
357       Выходит из ближайшего цикла или switch — break;
360   Если (Segment.DoesItIntersect(InSegment))
362     Операция — ++IntersectionCount
363     Если (OutIntersectedSegments)
365       Вызывает OutIntersectedSegments->Add(Segment.GetIsoSegment())
370 Возвращает IntersectionCount
```

<a id="sym-1274668"></a>

## UE::CADKernel::TIntersectionSegmentTool::Display

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IntersectionSegmentTool.h, строка 374 · function

```
void UE::CADKernel::TIntersectionSegmentTool::Display(bool bDisplay,const TCHAR * Message,EVisuProperty Property=EVisuProperty::BlueCurve) const
```

AST · строки 374–388

```
376 Если (!bDisplay)
378   Завершает вызов без значения
381 Объявляет — int32 Index = 0;
382 Вызывает Open3DDebugSession(Message)
383 Перебор — for (const SegmentType& Segment : Segments)
385   Вызывает DisplaySegment(Segment.Segment2D[0] * DisplayScale, Segment.Segment2D[1] * DisplayScale, Index++, Property)
387 Вызывает Close3DDebugSession()
```

<a id="sym-1274669"></a>

## UE::CADKernel::FIntersectionSegmentTool::FIntersectionSegmentTool

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IntersectionSegmentTool.h, строка 396 · function

```
UE::CADKernel::FIntersectionSegmentTool::FIntersectionSegmentTool(const FGrid & InGrid,const double Tolerance)
```

AST · строки 396–399

```
397 Инициализирует — : TIntersectionSegmentTool<IntersectionSegmentTool::FSegment>(InGrid, Tolerance)
398 Пустое тело функции.
```

<a id="sym-1274670"></a>

## UE::CADKernel::FIntersectionSegmentTool::Update

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IntersectionSegmentTool.h, строка 401 · function

```
bool UE::CADKernel::FIntersectionSegmentTool::Update(const FIsoSegment * Segment)
```

AST · строки 401–416

```
403 Объявляет — int32 SegmentIndex = Segments.IndexOfByPredicate([Segment](const IntersectionSegmentTool::FSegment& SegmentIter) { return SegmentIter.IsoSegment == Segment; });
408 Если (SegmentIndex != INDEX_NONE)
410   Вызывает Segments.RemoveAt(SegmentIndex)
411   Вызывает Segments.EmplaceAt(SegmentIndex, Grid, Tolerance, *Segment)
412   Записывает в bSegmentsAreSorted значение false
413   Возвращает true
415 Возвращает false
```

<a id="sym-1274671"></a>

## UE::CADKernel::FIntersectionSegmentTool::Update::__anon743279680202

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IntersectionSegmentTool.h, строка 404 · function

```
UE::CADKernel::FIntersectionSegmentTool::Update::__anon743279680202(const IntersectionSegmentTool::FSegment& SegmentIter)
```

Лямбда AST · строки 404–406

```
403 Захват лямбды — [Segment]
405 Возвращает SegmentIter.IsoSegment == Segment
```

<a id="sym-1274672"></a>

## UE::CADKernel::FIntersectionSegmentTool::AddSegments

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IntersectionSegmentTool.h, строка 418 · function

```
void UE::CADKernel::FIntersectionSegmentTool::AddSegments(FIsoSegment ** InNewSegments,int32 Count)
```

AST · строки 418–427

```
420 Записывает в bSegmentsAreSorted значение false
421 Вызывает Segments.Reserve(Count + Segments.Num())
422 Цикл — for (int32 Index = 0; Index < Count; ++Index)
424   Объявляет — FIsoSegment* NewSegment = InNewSegments[Index];
425   Вызывает AddSegment(*NewSegment)
```

<a id="sym-1274673"></a>

## UE::CADKernel::FIntersectionSegmentTool::AddSegments

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IntersectionSegmentTool.h, строка 429 · function

```
void UE::CADKernel::FIntersectionSegmentTool::AddSegments(const TArray<FIsoSegment * > & InNewSegments)
```

AST · строки 429–437

```
431 Записывает в bSegmentsAreSorted значение false
432 Вызывает Segments.Reserve(InNewSegments.Num() + Segments.Num())
433 Перебор — for (FIsoSegment* Segment : InNewSegments)
435   Вызывает AddSegment(*Segment)
```

<a id="sym-1274674"></a>

## UE::CADKernel::FIntersectionSegmentTool::AddSegment

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IntersectionSegmentTool.h, строка 439 · function

```
void UE::CADKernel::FIntersectionSegmentTool::AddSegment(const FIsoSegment & Segment)
```

AST · строки 439–443

```
441 Записывает в bSegmentsAreSorted значение false
442 Вызывает Segments.Emplace(Grid, Tolerance, Segment)
```

<a id="sym-1274675"></a>

## UE::CADKernel::FIntersectionSegmentTool::AddSegment

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IntersectionSegmentTool.h, строка 445 · function

```
void UE::CADKernel::FIntersectionSegmentTool::AddSegment(const FVector2d & StartPoint,const FVector2d & EndPoint)
```

AST · строки 445–449

```
447 Записывает в bSegmentsAreSorted значение false
448 Вызывает Segments.Emplace(Grid, Tolerance, StartPoint, EndPoint)
```

<a id="sym-1274676"></a>

## UE::CADKernel::FIntersectionSegmentTool::Remove

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IntersectionSegmentTool.h, строка 454 · function

```
bool UE::CADKernel::FIntersectionSegmentTool::Remove(const FIsoSegment * Segment)
```

AST · строки 454–467

```
456 Объявляет — int32 SegmentIndex = Segments.IndexOfByPredicate([Segment](const IntersectionSegmentTool::FSegment& SegmentIter) { return SegmentIter.IsoSegment == Segment; });
461 Если (SegmentIndex != INDEX_NONE)
463   Вызывает Segments.RemoveAt(SegmentIndex)
464   Возвращает true
466 Возвращает false
```

<a id="sym-1274677"></a>

## UE::CADKernel::FIntersectionSegmentTool::Remove::__anon743279680302

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IntersectionSegmentTool.h, строка 457 · function

```
UE::CADKernel::FIntersectionSegmentTool::Remove::__anon743279680302(const IntersectionSegmentTool::FSegment& SegmentIter)
```

Лямбда AST · строки 457–459

```
456 Захват лямбды — [Segment]
458 Возвращает SegmentIter.IsoSegment == Segment
```

<a id="sym-1274678"></a>

## UE::CADKernel::FIntersectionSegmentTool::FindIntersectingSegment

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IntersectionSegmentTool.h, строка 469 · prototype

```
const FIsoSegment * UE::CADKernel::FIntersectionSegmentTool::FindIntersectingSegment(const FIsoSegment & Segment) const
```

[Разбор связанной реализации](symbols-1275.md#sym-1274626)

<a id="sym-1274679"></a>

## UE::CADKernel::FIntersectionSegmentTool::FindIntersectingSegment

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IntersectionSegmentTool.h, строка 470 · prototype

```
FIsoSegment * UE::CADKernel::FIntersectionSegmentTool::FindIntersectingSegment(const FIsoSegment & Segment)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274627)

<a id="sym-1274680"></a>

## UE::CADKernel::FIntersectionSegmentTool::DoesIntersect

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IntersectionSegmentTool.h, строка 472 · function

```
bool UE::CADKernel::FIntersectionSegmentTool::DoesIntersect(const FIsoSegment & Segment) const
```

AST · строки 472–475

```
474 Возвращает FindIntersectingSegment(Segment) != nullptr
```

<a id="sym-1274681"></a>

## UE::CADKernel::FIntersectionSegmentTool::DoesIntersect

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IntersectionSegmentTool.h, строка 480 · function

```
bool UE::CADKernel::FIntersectionSegmentTool::DoesIntersect(const FVector2d & StartPoint,const FVector2d & EndPoint) const
```

AST · строки 480–483

```
482 Возвращает TIntersectionSegmentTool<IntersectionSegmentTool::FSegment>::FindIntersectingSegment(&StartPoint, &EndPoint) != nullptr
```

<a id="sym-1274682"></a>

## UE::CADKernel::FIntersectionSegmentTool::DoesIntersect

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IntersectionSegmentTool.h, строка 489 · function

```
bool UE::CADKernel::FIntersectionSegmentTool::DoesIntersect(const FIsoNode & StartNode,const FVector2d & EndPoint) const
```

AST · строки 489–492

```
491 Возвращает TIntersectionSegmentTool<IntersectionSegmentTool::FSegment>::FindIntersectingSegment(&StartNode, &EndPoint) != nullptr
```

<a id="sym-1274683"></a>

## UE::CADKernel::FIntersectionSegmentTool::DoesIntersect

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IntersectionSegmentTool.h, строка 494 · function

```
bool UE::CADKernel::FIntersectionSegmentTool::DoesIntersect(const FIsoNode * StartNode,const FIsoNode * EndNode) const
```

AST · строки 494–497

```
496 Возвращает TIntersectionSegmentTool<IntersectionSegmentTool::FSegment>::FindIntersectingSegment(StartNode, EndNode) != nullptr
```

<a id="sym-1274684"></a>

## UE::CADKernel::FIntersectionSegmentTool::DoesIntersect

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IntersectionSegmentTool.h, строка 499 · function

```
bool UE::CADKernel::FIntersectionSegmentTool::DoesIntersect(const FIsoNode & StartNode,const FIsoNode & EndNode) const
```

AST · строки 499–502

```
501 Возвращает TIntersectionSegmentTool<IntersectionSegmentTool::FSegment>::FindIntersectingSegment(&StartNode, &EndNode) != nullptr
```

<a id="sym-1274685"></a>

## UE::CADKernel::FIntersectionSegmentTool::FindIntersectingSegment

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IntersectionSegmentTool.h, строка 507 · function

```
const FIsoSegment * UE::CADKernel::FIntersectionSegmentTool::FindIntersectingSegment(const FIsoNode & StartNode,const FIsoNode & EndNode) const
```

AST · строки 507–515

```
509 Объявляет — const IntersectionSegmentTool::FSegment* IntersectingSegment = TIntersectionSegmentTool<IntersectionSegmentTool::FSegment>::FindIntersectingSegment(&StartNode, &EndNode);
510 Если (IntersectingSegment)
512   Возвращает IntersectingSegment->IsoSegment
514 Возвращает nullptr
```

<a id="sym-1274686"></a>

## UE::CADKernel::FIntersectionSegmentTool::FindIntersectingSegment

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IntersectionSegmentTool.h, строка 517 · function

```
const FIsoSegment * UE::CADKernel::FIntersectionSegmentTool::FindIntersectingSegment(const FIsoNode * StartNode,const FIsoNode * EndNode) const
```

AST · строки 517–525

```
519 Объявляет — const IntersectionSegmentTool::FSegment* IntersectingSegment = TIntersectionSegmentTool<IntersectionSegmentTool::FSegment>::FindIntersectingSegment(StartNode, EndNode);
520 Если (IntersectingSegment)
522   Возвращает IntersectingSegment->IsoSegment
524 Возвращает nullptr
```

<a id="sym-1274687"></a>

## UE::CADKernel::FIntersectionSegmentTool::FindIntersectingSegments

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IntersectionSegmentTool.h, строка 527 · function

```
bool UE::CADKernel::FIntersectionSegmentTool::FindIntersectingSegments(const FIsoNode * StartNode,const FIsoNode * EndNode,TArray<const FIsoSegment * > & OutIntersections) const
```

AST · строки 527–530

```
529 Возвращает TIntersectionSegmentTool<IntersectionSegmentTool::FSegment>::FindIntersectingSegments(StartNode, EndNode, &OutIntersections) > 0
```

<a id="sym-1274688"></a>

## UE::CADKernel::FIntersectionSegmentTool::FindIntersectingSegments

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IntersectionSegmentTool.h, строка 532 · function

```
bool UE::CADKernel::FIntersectionSegmentTool::FindIntersectingSegments(const FIsoNode & StartNode,const FIsoNode & EndNode,TArray<const FIsoSegment * > & OutIntersections) const
```

AST · строки 532–535

```
534 Возвращает TIntersectionSegmentTool<IntersectionSegmentTool::FSegment>::FindIntersectingSegments(&StartNode, &EndNode, &OutIntersections) > 0
```

<a id="sym-1274689"></a>

## UE::CADKernel::FIntersectionSegmentTool::CountIntersections

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IntersectionSegmentTool.h, строка 537 · function

```
int32 UE::CADKernel::FIntersectionSegmentTool::CountIntersections(const FIsoNode * StartNode,const FIsoNode * EndNode) const
```

AST · строки 537–540

```
539 Возвращает TIntersectionSegmentTool<IntersectionSegmentTool::FSegment>::FindIntersectingSegments(StartNode, EndNode, nullptr)
```

<a id="sym-1274690"></a>

## UE::CADKernel::FCellLoop::FCellLoop

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoCell.h, строка 29 · function

```
UE::CADKernel::FCellLoop::FCellLoop(const int32 InIndex,TArray<FLoopNode * > & InNodes,const FGrid & Grid)
```

AST · строки 29–40

```
30 Инициализирует — : Id(InIndex) , Barycenter(FVector2d::ZeroVector) , Nodes(InNodes) , bIsOuterLoop(Nodes[0]->GetLoopIndex() == 0)
35 Перебор — for (const FLoopNode* Node : Nodes)
37   Обновляет Barycenter операцией += с Node->Get2DPoint(EGridSpace::UniformScaled, Grid)
39 Обновляет Barycenter операцией /= с (double)Nodes.Num()
```

<a id="sym-1274691"></a>

## UE::CADKernel::FCellLoop::FCellLoop

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoCell.h, строка 42 · function

```
UE::CADKernel::FCellLoop::FCellLoop(const int32 InIndex)
```

AST · строки 42–46

```
43 Инициализирует — : Id(InIndex) , Barycenter(FVector::ZeroVector)
45 Пустое тело функции.
```

<a id="sym-1274692"></a>

## UE::CADKernel::FCellLoop::~FCellLoop

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoCell.h, строка 48 · prototype

```
UE::CADKernel::FCellLoop::~FCellLoop()
```

Явное объявление · строки 48–48

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1274693"></a>

## UE::CADKernel::FCellLoop::IsCellCorner

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoCell.h, строка 50 · function

```
bool UE::CADKernel::FCellLoop::IsCellCorner() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 50–53

```
52 Возвращает false
```

<a id="sym-1274694"></a>

## UE::CADKernel::FCellLoop::IsCellCornerOrOuterLoop

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoCell.h, строка 55 · function

```
bool UE::CADKernel::FCellLoop::IsCellCornerOrOuterLoop() const
```

AST · строки 55–58

```
57 Возвращает bIsOuterLoop
```

<a id="sym-1274695"></a>

## UE::CADKernel::FCellLoop::PropagateAsConnected

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoCell.h, строка 60 · prototype

```
void UE::CADKernel::FCellLoop::PropagateAsConnected()
```

[Разбор связанной реализации](symbols-1275.md#sym-1274528)

<a id="sym-1274696"></a>

## UE::CADKernel::FCellCorner::FCellCorner

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoCell.h, строка 67 · function

```
UE::CADKernel::FCellCorner::FCellCorner(const int32 InIndex,FIsoInnerNode & InNode,const FGrid & Grid)
```

AST · строки 67–72

```
68 Инициализирует — : FCellLoop(InIndex) , CornerNode(InNode)
71 Записывает в Barycenter значение CornerNode.Get2DPoint(EGridSpace::UniformScaled, Grid)
```

<a id="sym-1274697"></a>

## UE::CADKernel::FCellCorner::IsCellCorner

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoCell.h, строка 74 · function

```
bool UE::CADKernel::FCellCorner::IsCellCorner() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 74–77

```
76 Возвращает true
```

<a id="sym-1274698"></a>

## UE::CADKernel::FCellCorner::IsCellCornerOrOuterLoop

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoCell.h, строка 79 · function

```
bool UE::CADKernel::FCellCorner::IsCellCornerOrOuterLoop() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 79–82

```
81 Возвращает true
```

<a id="sym-1274699"></a>

## UE::CADKernel::FCellConnexion::FCellConnexion

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoCell.h, строка 99 · function

```
UE::CADKernel::FCellConnexion::FCellConnexion(FCellLoop & InLoop1,FCellLoop & InLoop2)
```

AST · строки 99–106

```
100 Инициализирует — : Loop1(InLoop1) , Loop2(InLoop2)
103 Записывает в bIsConnexionWithOuter значение Loop1.bIsOuterLoop || (!Loop2.IsCellCorner() && Loop2.bIsOuterLoop)
104 Вызывает Loop1.Connexions.Add(this)
105 Вызывает Loop2.Connexions.Add(this)
```

<a id="sym-1274700"></a>

## UE::CADKernel::FCellConnexion::GetOtherLoop

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoCell.h, строка 108 · function

```
const FCellLoop * UE::CADKernel::FCellConnexion::GetOtherLoop(const FCellLoop * Loop) const
```

AST · строки 108–111

```
110 Возвращает (Loop == &Loop1) ? &Loop2 : &Loop1
```

<a id="sym-1274701"></a>

## UE::CADKernel::FCellConnexion::GetOtherLoop

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoCell.h, строка 113 · function

```
FCellLoop * UE::CADKernel::FCellConnexion::GetOtherLoop(const FCellLoop * Loop)
```

AST · строки 113–116

```
115 Возвращает (Loop == &Loop1) ? &Loop2 : &Loop1
```

<a id="sym-1274702"></a>

## UE::CADKernel::FCellConnexion::IsShortestPath

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoCell.h, строка 118 · function

```
bool UE::CADKernel::FCellConnexion::IsShortestPath(const int32 MaxLoopCount)
```

AST · строки 118–185

```
120 Объявляет — TMap<const FCellLoop*, double> DistanceToLoops;
121 Вызывает DistanceToLoops.Reserve(MaxLoopCount)
122 Вызывает DistanceToLoops.Add(&Loop2, 0.)
123 Объявляет — double MinPathDistance = HUGE_VALUE;
124 Цикл с условием — while (true)
126   Объявляет — double DistanceToCurrent = HUGE_VALUE;
127   Объявляет — TPair<const FCellLoop*, double>* CurrentLoop = nullptr;
128   Перебор — for (TPair<const FCellLoop*, double>& DistanceToLoop : DistanceToLoops)
130     Если (DistanceToLoop.Value >= 0. && DistanceToLoop.Value < DistanceToCurrent)
132       Записывает в DistanceToCurrent значение DistanceToLoop.Value
133       Записывает в CurrentLoop значение &DistanceToLoop
137   Если (!CurrentLoop || CurrentLoop->Value > MinDistance)
139     Возвращает true
142   Если (CurrentLoop->Key == &Loop1)
144     Возвращает (CurrentLoop->Value > MinDistance)
147   Перебор — for (FCellConnexion* Connexion : CurrentLoop->Key->Connexions)
149     Если (Connexion == this)
151       Переходит к следующей итерации — continue;
154     Объявляет — const FCellLoop* NextLoop = Connexion->GetOtherLoop(CurrentLoop->Key);
155     Если (NextLoop->IsCellCorner())
157       Переходит к следующей итерации — continue;
160     Если (NextLoop->bIsOuterLoop)
162       Переходит к следующей итерации — continue;
165     Объявляет — const double DistanceToNextByCurrent = CurrentLoop->Value + Connexion->MinDistance;
167     Объявляет — double* DistanceToNextLoop = DistanceToLoops.Find(NextLoop);
168     Если (DistanceToNextLoop)
170       Если (*DistanceToNextLoop > DistanceToNextByCurrent)
172         Записывает в *DistanceToNextLoop значение DistanceToNextByCurrent
175     Иначе
177       Вызывает DistanceToLoops.Add(NextLoop, DistanceToNextByCurrent)
181   Записывает в CurrentLoop->Value значение -HUGE_VALUE
184 Возвращает true
```

<a id="sym-1274703"></a>

## UE::CADKernel::FCellConnexion::IsShortestPathToOuterLoop

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoCell.h, строка 187 · function

```
bool UE::CADKernel::FCellConnexion::IsShortestPathToOuterLoop(const int32 MaxLoopCount)
```

AST · строки 187–256

```
189 Объявляет — TMap<const FCellLoop*, double> DistanceToLoops;
190 Вызывает DistanceToLoops.Reserve(MaxLoopCount)
191 Вызывает DistanceToLoops.Add(&Loop2, 0.)
192 Объявляет — double MinPathDistance = HUGE_VALUE;
194 Цикл с условием — while (true)
196   Объявляет — double DistanceToCurrent = HUGE_VALUE;
197   Объявляет — TPair<const FCellLoop*, double>* CurrentLoopPair = nullptr;
198   Перебор — for (TPair<const FCellLoop*, double>& DistanceToLoop : DistanceToLoops)
200     Если (DistanceToLoop.Value >= 0. && DistanceToLoop.Value < DistanceToCurrent)
202       Записывает в DistanceToCurrent значение DistanceToLoop.Value
203       Записывает в CurrentLoopPair значение &DistanceToLoop
207   Если (!CurrentLoopPair || CurrentLoopPair->Value > MinDistance)
209     Возвращает true
212   Объявляет — const FCellLoop* CurrentLoop = CurrentLoopPair->Key;
213   Объявляет — double& CurrentLoopDistance = CurrentLoopPair->Value;
215   Перебор — for (FCellConnexion* Connexion : CurrentLoop->Connexions)
217     Если (Connexion == this)
219       Переходит к следующей итерации — continue;
222     Объявляет — const FCellLoop* NextLoop = Connexion->GetOtherLoop(CurrentLoop);
223     Если (NextLoop->IsCellCorner())
225       Переходит к следующей итерации — continue;
228     Объявляет — const double DistanceToNextByCurrent = CurrentLoopDistance + Connexion->MinDistance;
229     Если (NextLoop->bIsOuterLoop)
231       Если (DistanceToNextByCurrent < MinDistance)
233         Возвращает false
235       Переходит к следующей итерации — continue;
238     Объявляет — double* DistanceToNextLoop = DistanceToLoops.Find(NextLoop);
239     Если (DistanceToNextLoop)
241       Если (*DistanceToNextLoop > DistanceToNextByCurrent)
243         Записывает в *DistanceToNextLoop значение DistanceToNextByCurrent
246     Иначе
248       Вызывает DistanceToLoops.Add(NextLoop, DistanceToNextByCurrent)
252   Записывает в CurrentLoopDistance значение -HUGE_VALUE
255 Возвращает true
```

<a id="sym-1274704"></a>

## UE::CADKernel::FCellConnexion::IsShortestPathToCorner

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoCell.h, строка 258 · function

```
bool UE::CADKernel::FCellConnexion::IsShortestPathToCorner(const int32 MaxLoopCount)
```

AST · строки 258–327

```
260 Объявляет — TMap<const FCellLoop*, double> DistanceToLoops;
261 Вызывает DistanceToLoops.Reserve(MaxLoopCount)
262 Вызывает DistanceToLoops.Add(&Loop2, 0.)
263 Объявляет — double MinPathDistance = HUGE_VALUE;
265 Цикл с условием — while (true)
267   Объявляет — double DistanceToCurrent = HUGE_VALUE;
268   Объявляет — TPair<const FCellLoop*, double>* CurrentLoopPair = nullptr;
269   Перебор — for (TPair<const FCellLoop*, double>& DistanceToLoop : DistanceToLoops)
271     Если (DistanceToLoop.Value >= 0. && DistanceToLoop.Value < DistanceToCurrent)
273       Записывает в DistanceToCurrent значение DistanceToLoop.Value
274       Записывает в CurrentLoopPair значение &DistanceToLoop
278   Если (!CurrentLoopPair || CurrentLoopPair->Value > MinDistance)
280     Возвращает true
283   Объявляет — const FCellLoop* CurrentLoop = CurrentLoopPair->Key;
284   Объявляет — double& CurrentLoopDistance = CurrentLoopPair->Value;
286   Перебор — for (FCellConnexion* Connexion : CurrentLoop->Connexions)
288     Если (Connexion == this)
290       Переходит к следующей итерации — continue;
293     Объявляет — const FCellLoop* NextLoop = Connexion->GetOtherLoop(CurrentLoop);
294     Если (NextLoop->bIsOuterLoop)
296       Переходит к следующей итерации — continue;
299     Объявляет — const double DistanceToNextByCurrent = CurrentLoopDistance + Connexion->MinDistance;
300     Если (NextLoop->IsCellCorner())
302       Если ((NextLoop == &Loop1) && (DistanceToNextByCurrent < MinDistance))
304         Возвращает false
306       Переходит к следующей итерации — continue;
309     Объявляет — double* DistanceToNextLoop = DistanceToLoops.Find(NextLoop);
310     Если (DistanceToNextLoop)
312       Если (*DistanceToNextLoop > DistanceToNextByCurrent)
314         Записывает в *DistanceToNextLoop значение DistanceToNextByCurrent
317     Иначе
319       Вызывает DistanceToLoops.Add(NextLoop, DistanceToNextByCurrent)
323   Записывает в CurrentLoopDistance значение -HUGE_VALUE
326 Возвращает true
```

<a id="sym-1274705"></a>

## UE::CADKernel::FCell::FCell

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoCell.h, строка 356 · function

```
UE::CADKernel::FCell::FCell(const int32 InLoopIndex,TArray<FLoopNode * > & InNodes,FIsoTriangulator & InTriangulator)
```

AST · строки 356–464

```
357 Инициализирует — : Triangulator(InTriangulator) , Grid(Triangulator.GetGrid()) , Id(InLoopIndex) , IntersectionTool(Triangulator.GetGrid(), Triangulator.Tolerances.GeometricTolerance)
362 Объявляет — const int32 NodeCount = InNodes.Num();
363 Вызывает ensureCADKernel(NodeCount > 0)
366 Вызывает Algo::Sort(InNodes, [&](const FLoopNode* LoopNode1, const FLoopNode* LoopNode2) { return LoopNode1->GetGlobalIndex() < LoopNode2->GetGlobalIndex(); })
371 Объявляет — int32 LoopCount = 0;
372 Объявляет — FLoopNode* PreviousNode = nullptr;
373 Перебор — for (FLoopNode* Node : InNodes)
375   Если (&Node->GetPreviousNode() != PreviousNode)
377     Операция — LoopCount++
379   Записывает в PreviousNode значение Node
382 Вызывает CellLoops.Reserve(LoopCount)
384 Записывает в LoopCount значение 0
385 Объявляет — TArray<FLoopNode*> LoopNodes;
386 Вызывает LoopNodes.Reserve(NodeCount)
388 Объявляет — int32 LoopIndex = -1;
389 Объявляет — FCellLoop* FirstLoopCell = nullptr;
391 Объявляет — TFunction<void(TArray<FLoopNode*>&)> MakeLoopCell = [&FirstLoopCell, &CellLoops = CellLoops, &LoopIndex, &Grid = Grid](TArray<FLoopNode*>& LoopNodes) { if (LoopNodes.Num()) { if ((LoopIndex == LoopNodes[0]->GetLoopIndex()) && (&LoopNodes.Last()->GetNextNode() == FirstLoopCell->Nodes[0])) { LoopNodes.Append(FirstLoopCell->Nodes); FirstLoopCell->Nodes = LoopNodes; } else { CellLoops.Emplace(CellLoops.Num(), LoopNodes, Grid); } if (LoopIndex != LoopNodes[0]->GetLoopIndex()) { LoopIndex = LoopNodes[0]->GetLoopIndex(); FirstLoopCell = &CellLoops.Last(); } } };
413 Записывает в PreviousNode значение nullptr
414 Перебор — for (FLoopNode* Node : InNodes)
416   Вызывает Node->SetMarker1()
419 Перебор — for (FLoopNode* Node : InNodes)
421   Если (Node->IsDeleteOrHasMarker2() )
423     Переходит к следующей итерации — continue;
426   Объявляет — FLoopNode* StartNode = &Node->GetPreviousNode();
427   Цикл с условием — while (StartNode->HasMarker1() && (StartNode != Node))
429     Записывает в StartNode значение &StartNode->GetPreviousNode()
431   Если (!StartNode->HasMarker1())
433     Записывает в StartNode значение &StartNode->GetNextNode()
436   Вызывает LoopNodes.Reset(NodeCount)
437   Объявляет — FLoopNode* NextNode = StartNode;
438   Цикл с условием — while (NextNode->HasMarker1NotMarker2())
440     Вызывает LoopNodes.Add(NextNode)
441     Вызывает NextNode->SetMarker2()
442     Записывает в NextNode значение &NextNode->GetNextNode()
445   Вызывает MakeLoopCell(LoopNodes)
448 Перебор — for (FLoopNode* Node : InNodes)
450   Вызывает Node->ResetMarkers()
453 Перебор — for(const FCellLoop& LoopCell : CellLoops)
455   Если (LoopCell.bIsOuterLoop)
457     Операция — OuterLoopCount++
459   Иначе
461     Операция — InnerLoopCount++
```

<a id="sym-1274706"></a>

## UE::CADKernel::FCell::FCell::__anon5c86f6cb0102

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoCell.h, строка 367 · function

```
UE::CADKernel::FCell::FCell::__anon5c86f6cb0102(const FLoopNode* LoopNode1, const FLoopNode* LoopNode2)
```

Лямбда AST · строки 367–369

```
366 Захват лямбды — [&]
368 Возвращает LoopNode1->GetGlobalIndex() < LoopNode2->GetGlobalIndex()
```

<a id="sym-1274707"></a>

## UE::CADKernel::FCell::FCell::__anon5c86f6cb0202

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoCell.h, строка 392 · function

```
UE::CADKernel::FCell::FCell::__anon5c86f6cb0202(TArray<FLoopNode*>& LoopNodes)
```

Лямбда AST · строки 392–411

```
391 Захват лямбды — [&FirstLoopCell, &CellLoops = CellLoops, &LoopIndex, &Grid = Grid]
393 Если (LoopNodes.Num())
395   Если ((LoopIndex == LoopNodes[0]->GetLoopIndex()) && (&LoopNodes.Last()->GetNextNode() == FirstLoopCell->Nodes[0]))
397     Вызывает LoopNodes.Append(FirstLoopCell->Nodes)
398     Записывает в FirstLoopCell->Nodes значение LoopNodes
400   Иначе
402     Вызывает CellLoops.Emplace(CellLoops.Num(), LoopNodes, Grid)
405   Если (LoopIndex != LoopNodes[0]->GetLoopIndex())
407     Записывает в LoopIndex значение LoopNodes[0]->GetLoopIndex()
408     Записывает в FirstLoopCell значение &CellLoops.Last()
```

<a id="sym-1274708"></a>

## UE::CADKernel::FCell::InitLoopConnexions

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoCell.h, строка 466 · prototype

```
void UE::CADKernel::FCell::InitLoopConnexions()
```

[Разбор связанной реализации](symbols-1275.md#sym-1274531)

<a id="sym-1274709"></a>

## UE::CADKernel::FCell::GetLoopBarycenters

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoCell.h, строка 468 · function

```
TArray<TPair<int32,FVector2d>> UE::CADKernel::FCell::GetLoopBarycenters()
```

AST · строки 468–480

```
470 Объявляет — TArray<TPair<int32, FVector2d>> LoopBarycenters;
471 Вызывает LoopBarycenters.Reserve(CellLoops.Num())
472 Перебор — for (const FCellLoop& LoopCell : CellLoops)
474   Если (!LoopCell.bIsOuterLoop)
476     Вызывает LoopBarycenters.Emplace(LoopCell.Id, LoopCell.Barycenter)
479 Возвращает MoveTemp(LoopBarycenters)
```

<a id="sym-1274710"></a>

## UE::CADKernel::FCell::FindCandidateToConnectLoopsByNeighborhood

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoCell.h, строка 482 · prototype

```
void UE::CADKernel::FCell::FindCandidateToConnectLoopsByNeighborhood()
```

[Разбор связанной реализации](symbols-1275.md#sym-1274523)

<a id="sym-1274711"></a>

## UE::CADKernel::FCell::FindCandidateToConnectCellCornerToLoops

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoCell.h, строка 483 · prototype

```
void UE::CADKernel::FCell::FindCandidateToConnectCellCornerToLoops()
```

Реализация для этой записи пока не установлена.

<a id="sym-1274712"></a>

## UE::CADKernel::FCell::SelectSegmentToConnectLoops

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoCell.h, строка 485 · prototype

```
void UE::CADKernel::FCell::SelectSegmentToConnectLoops(TFactory<FIsoSegment> & SegmentFactory)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274524)

<a id="sym-1274713"></a>

## UE::CADKernel::FCell::SelectSegmentToConnectLoopToCorner

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoCell.h, строка 486 · prototype

```
void UE::CADKernel::FCell::SelectSegmentToConnectLoopToCorner(TFactory<FIsoSegment> & SegmentFactory)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274526)

<a id="sym-1274714"></a>

## UE::CADKernel::FCell::CheckAllLoopsConnectedTogetherAndConnect

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoCell.h, строка 487 · prototype

```
void UE::CADKernel::FCell::CheckAllLoopsConnectedTogetherAndConnect()
```

[Разбор связанной реализации](symbols-1275.md#sym-1274529)

<a id="sym-1274715"></a>

## UE::CADKernel::FCell::TryToConnectTwoSubLoopsWithShortestSegment

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoCell.h, строка 503 · prototype

```
void UE::CADKernel::FCell::TryToConnectTwoSubLoopsWithShortestSegment(FCellConnexion & LoopConnexion)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274532)

Комментарий исходника

```
SubLoopA                  SubLoopB
     --X---X             X-----X--
            \           /
             \         /
              X=======X
             /         \
            /           \
     --X---X             X-----X--

    ======= ShortestSegment
```

<a id="sym-1274716"></a>

## UE::CADKernel::FCell::TryToCreateSegment

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoCell.h, строка 505 · prototype

```
void UE::CADKernel::FCell::TryToCreateSegment(FCellConnexion & LoopConnexion)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274530)

<a id="sym-1274717"></a>

## UE::CADKernel::ENUM_CLASS_FLAGS

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoNode.h, строка 53 · prototype

```
UE::CADKernel::ENUM_CLASS_FLAGS(EIsoNodeStates)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1274718"></a>

## UE::CADKernel::FIsoNode::FIsoNode

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoNode.h, строка 72 · function

```
UE::CADKernel::FIsoNode::FIsoNode(int32 InNodeIndex,int32 InFaceIndex,int32 InNodeId)
```

AST · строки 72–80

```
73 Инициализирует — : ConnectedSegments() , States(EIsoNodeStates::None) , LocalIndex(InNodeIndex) , GlobalIndex(InFaceIndex) , NodeId(InNodeId)
79 Вызывает ConnectedSegments.Reserve(5)
```

<a id="sym-1274719"></a>

## UE::CADKernel::FIsoNode::~FIsoNode

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoNode.h, строка 82 · prototype

```
UE::CADKernel::FIsoNode::~FIsoNode()
```

Явное объявление · строки 82–82

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1274720"></a>

## UE::CADKernel::FIsoNode::Delete

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoNode.h, строка 84 · function

```
void UE::CADKernel::FIsoNode::Delete()
```

AST · строки 84–90

```
86 Вызывает ConnectedSegments.Empty()
87 Записывает в GlobalIndex значение -1
89 Записывает в States значение EIsoNodeStates::Delete
```

<a id="sym-1274721"></a>

## UE::CADKernel::FIsoNode::IsDelete

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoNode.h, строка 92 · function

```
bool UE::CADKernel::FIsoNode::IsDelete() const
```

AST · строки 92–95

```
94 Возвращает (States & EIsoNodeStates::Delete) == EIsoNodeStates::Delete
```

<a id="sym-1274722"></a>

## UE::CADKernel::FIsoNode::GetIndex

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoNode.h, строка 97 · function

```
const int32 UE::CADKernel::FIsoNode::GetIndex() const
```

AST · строки 97–100

```
99 Возвращает LocalIndex
```

<a id="sym-1274723"></a>

## UE::CADKernel::FIsoNode::GetGlobalIndex

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoNode.h, строка 102 · function

```
const int32 UE::CADKernel::FIsoNode::GetGlobalIndex() const
```

AST · строки 102–105

```
104 Возвращает GlobalIndex
```

<a id="sym-1274724"></a>

## UE::CADKernel::FIsoNode::GetNodeId

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoNode.h, строка 107 · function

```
const int32 UE::CADKernel::FIsoNode::GetNodeId() const
```

AST · строки 107–110

```
109 Возвращает NodeId
```

<a id="sym-1274725"></a>

## UE::CADKernel::FIsoNode::GetConnectedSegments

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoNode.h, строка 112 · function

```
const TArray<FIsoSegment * > & UE::CADKernel::FIsoNode::GetConnectedSegments() const
```

Границы Ctags · строки 112–115

```
114 Возвращает ConnectedSegments
```

<a id="sym-1274726"></a>

## UE::CADKernel::FIsoNode::GetSegmentConnectedTo

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoNode.h, строка 117 · prototype

```
FIsoSegment * UE::CADKernel::FIsoNode::GetSegmentConnectedTo(const FIsoNode * Node) const
```

[Разбор связанной реализации](symbols-1275.md#sym-1274836)

<a id="sym-1274727"></a>

## UE::CADKernel::FIsoNode::ConnectSegment

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoNode.h, строка 119 · function

```
void UE::CADKernel::FIsoNode::ConnectSegment(FIsoSegment & Segment)
```

Передаёт управление ConnectedSegments.Add с аргументами &Segment. Сам вызов записан как отдельная инструкция.

AST · строки 119–122

```
121 Вызывает ConnectedSegments.Add(&Segment)
```

<a id="sym-1274728"></a>

## UE::CADKernel::FIsoNode::DisconnectSegment

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoNode.h, строка 124 · function

```
void UE::CADKernel::FIsoNode::DisconnectSegment(FIsoSegment & Segment)
```

Передаёт управление ConnectedSegments.RemoveSingle с аргументами &Segment. Сам вызов записан как отдельная инструкция.

AST · строки 124–127

```
126 Вызывает ConnectedSegments.RemoveSingle(&Segment)
```

<a id="sym-1274729"></a>

## UE::CADKernel::FIsoNode::IsALoopNode

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoNode.h, строка 129 · prototype

```
const bool UE::CADKernel::FIsoNode::IsALoopNode() const
```

Явное объявление · строки 129–129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1274730"></a>

## UE::CADKernel::FIsoNode::SetThinZoneNodeMarker

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoNode.h, строка 131 · function

```
void UE::CADKernel::FIsoNode::SetThinZoneNodeMarker()
```

AST · строки 131–134

```
133 Обновляет States операцией |= с EIsoNodeStates::ThinZoneNode
```

<a id="sym-1274731"></a>

## UE::CADKernel::FIsoNode::IsThinZoneNode

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoNode.h, строка 136 · function

```
bool UE::CADKernel::FIsoNode::IsThinZoneNode() const
```

AST · строки 136–139

```
138 Возвращает (States & EIsoNodeStates::ThinZoneNode) == EIsoNodeStates::ThinZoneNode
```

<a id="sym-1274732"></a>

## UE::CADKernel::FIsoNode::IsDeleteOrThinNode

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoNode.h, строка 141 · function

```
bool UE::CADKernel::FIsoNode::IsDeleteOrThinNode() const
```

AST · строки 141–145

```
143 Объявляет — constexpr EIsoNodeStates DeleteOrThinNode = EIsoNodeStates::ThinZoneNode | EIsoNodeStates::Delete;
144 Возвращает (States & DeleteOrThinNode) != EIsoNodeStates::None
```

<a id="sym-1274733"></a>

## UE::CADKernel::FIsoNode::SetLinkedToLoopMarker

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoNode.h, строка 147 · function

```
void UE::CADKernel::FIsoNode::SetLinkedToLoopMarker()
```

AST · строки 147–150

```
149 Обновляет States операцией |= с EIsoNodeStates::LinkedToLoop
```

<a id="sym-1274734"></a>

## UE::CADKernel::FIsoNode::SetLinkedToLoopInQuarter

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoNode.h, строка 152 · function

```
void UE::CADKernel::FIsoNode::SetLinkedToLoopInQuarter(int32 Quarter)
```

AST · строки 152–165

```
154 Выбор ветви — switch (Quarter)
156   Ветка 0
157     Обновляет States операцией |= с EIsoNodeStates::FirstQuarter
158   Ветка 1
159     Обновляет States операцией |= с EIsoNodeStates::SecondQuarter
160   Ветка 2
161     Обновляет States операцией |= с EIsoNodeStates::ThirdQuarter
162   Ветка default
163     Обновляет States операцией |= с EIsoNodeStates::FourthQuarter
```

<a id="sym-1274735"></a>

## UE::CADKernel::FIsoNode::IsLinkedToLoopInNearlyIso

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoNode.h, строка 167 · function

```
bool UE::CADKernel::FIsoNode::IsLinkedToLoopInNearlyIso(int32 Iso) const
```

AST · строки 167–184

```
169 Если (Iso > 3)
171   Обновляет Iso операцией -= с 4
173 Выбор ветви — switch ((EIsoLink)Iso)
175   Ветка EIsoLink::IsoUNext
176     Возвращает (States & EIsoNodeStates::LinkedToNextU) == EIsoNodeStates::LinkedToNextU
177   Ветка EIsoLink::IsoVNext
178     Возвращает (States & EIsoNodeStates::LinkedToNextV) == EIsoNodeStates::LinkedToNextV
179   Ветка EIsoLink::IsoUPrevious
180     Возвращает (States & EIsoNodeStates::LinkedToPreviousU) == EIsoNodeStates::LinkedToPreviousU
181   Ветка default
182     Возвращает (States & EIsoNodeStates::LinkedToPreviousV) == EIsoNodeStates::LinkedToPreviousV
```

<a id="sym-1274736"></a>

## UE::CADKernel::FIsoNode::SetLinkedToIso

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoNode.h, строка 186 · function

```
void UE::CADKernel::FIsoNode::SetLinkedToIso(EIsoLink Iso)
```

AST · строки 186–202

```
188 Выбор ветви — switch (Iso)
190   Ветка EIsoLink::IsoUNext
191     Обновляет States операцией |= с EIsoNodeStates::LinkedToNextU
192     Выходит из ближайшего цикла или switch — break;
193   Ветка EIsoLink::IsoVNext
194     Обновляет States операцией |= с EIsoNodeStates::LinkedToNextV
195     Выходит из ближайшего цикла или switch — break;
196   Ветка EIsoLink::IsoUPrevious
197     Обновляет States операцией |= с EIsoNodeStates::LinkedToPreviousU
198     Выходит из ближайшего цикла или switch — break;
199   Ветка default
200     Обновляет States операцией |= с EIsoNodeStates::LinkedToPreviousV
```

<a id="sym-1274737"></a>

## UE::CADKernel::FIsoNode::SetLinkedToIso

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoNode.h, строка 204 · function

```
void UE::CADKernel::FIsoNode::SetLinkedToIso(int32 Iso)
```

AST · строки 204–224

```
206 Если (Iso > 3)
208   Обновляет Iso операцией -= с 4
210 Выбор ветви — switch ((EIsoLink)Iso)
212   Ветка EIsoLink::IsoUNext
213     Обновляет States операцией |= с EIsoNodeStates::LinkedToNextU
214     Выходит из ближайшего цикла или switch — break;
215   Ветка EIsoLink::IsoVNext
216     Обновляет States операцией |= с EIsoNodeStates::LinkedToNextV
217     Выходит из ближайшего цикла или switch — break;
218   Ветка EIsoLink::IsoUPrevious
219     Обновляет States операцией |= с EIsoNodeStates::LinkedToPreviousU
220     Выходит из ближайшего цикла или switch — break;
221   Ветка default
222     Обновляет States операцией |= с EIsoNodeStates::LinkedToPreviousV
```

<a id="sym-1274738"></a>

## UE::CADKernel::FIsoNode::HasMarker1

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoNode.h, строка 226 · function

```
bool UE::CADKernel::FIsoNode::HasMarker1() const
```

AST · строки 226–229

```
228 Возвращает ((States & EIsoNodeStates::HasMarker1) == EIsoNodeStates::HasMarker1)
```

<a id="sym-1274739"></a>

## UE::CADKernel::FIsoNode::HasMarker2

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoNode.h, строка 231 · function

```
bool UE::CADKernel::FIsoNode::HasMarker2() const
```

AST · строки 231–234

```
233 Возвращает ((States & EIsoNodeStates::HasMarker2) == EIsoNodeStates::HasMarker2)
```

<a id="sym-1274740"></a>

## UE::CADKernel::FIsoNode::IsDeleteOrHasMarker2

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoNode.h, строка 236 · function

```
bool UE::CADKernel::FIsoNode::IsDeleteOrHasMarker2() const
```

AST · строки 236–240

```
238 Объявляет — constexpr EIsoNodeStates HasMarkerDeleteOrMarker2 = EIsoNodeStates::Delete | EIsoNodeStates::HasMarker2;
239 Возвращает ((States & HasMarkerDeleteOrMarker2) != EIsoNodeStates::None)
```

<a id="sym-1274741"></a>

## UE::CADKernel::FIsoNode::HasMarker1NotMarker2

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoNode.h, строка 242 · function

```
bool UE::CADKernel::FIsoNode::HasMarker1NotMarker2() const
```

AST · строки 242–246

```
244 Объявляет — constexpr EIsoNodeStates HasMarker12 = EIsoNodeStates::HasMarker1 | EIsoNodeStates::HasMarker2;
245 Возвращает ((States & HasMarker12) == EIsoNodeStates::HasMarker1)
```

<a id="sym-1274742"></a>

## UE::CADKernel::FIsoNode::SetMarker1

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoNode.h, строка 248 · function

```
void UE::CADKernel::FIsoNode::SetMarker1()
```

AST · строки 248–251

```
250 Обновляет States операцией |= с EIsoNodeStates::HasMarker1
```

<a id="sym-1274743"></a>

## UE::CADKernel::FIsoNode::SetMarker2

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoNode.h, строка 253 · function

```
void UE::CADKernel::FIsoNode::SetMarker2()
```

AST · строки 253–256

```
255 Обновляет States операцией |= с EIsoNodeStates::HasMarker2
```

<a id="sym-1274744"></a>

## UE::CADKernel::FIsoNode::ResetMarkers

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoNode.h, строка 258 · function

```
void UE::CADKernel::FIsoNode::ResetMarkers()
```

AST · строки 258–262

```
260 Объявляет — constexpr EIsoNodeStates ResetAllMarkers = ~(EIsoNodeStates::HasMarker1 | EIsoNodeStates::HasMarker2);
261 Обновляет States операцией &= с ResetAllMarkers
```

<a id="sym-1274745"></a>

## UE::CADKernel::FIsoNode::Get2DPoint

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoNode.h, строка 267 · prototype

```
const FVector2d & UE::CADKernel::FIsoNode::Get2DPoint(EGridSpace Space,const FGrid & Grid) const
```

Явное объявление · строки 267–267

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1274746"></a>

## UE::CADKernel::FIsoNode::Set2DPoint

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoNode.h, строка 268 · prototype

```
void UE::CADKernel::FIsoNode::Set2DPoint(EGridSpace Space,FGrid & Grid,const FVector2d & NewCoordinate)
```

Явное объявление · строки 268–268

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1274747"></a>

## UE::CADKernel::FIsoNode::Get3DPoint

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoNode.h, строка 270 · prototype

```
const FVector & UE::CADKernel::FIsoNode::Get3DPoint(const FGrid & Grid) const
```

Явное объявление · строки 270–270

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1274748"></a>

## UE::CADKernel::FIsoNode::GetNormal

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoNode.h, строка 271 · prototype

```
const FVector3f & UE::CADKernel::FIsoNode::GetNormal(const FGrid & Grid) const
```

Явное объявление · строки 271–271

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1274749"></a>

## UE::CADKernel::FIsoNode::operator ==

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoNode.h, строка 273 · prototype

```
bool UE::CADKernel::FIsoNode::operator ==(const FIsoNode & OtherNode) const
```

Явное объявление · строки 273–273

```
Оператор объявлен чисто виртуальным. Реализация вызова зависит от динамического типа объекта.
```

<a id="sym-1274750"></a>

## UE::CADKernel::FIsoNode::IsEqualTo

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoNode.h, строка 274 · prototype

```
bool UE::CADKernel::FIsoNode::IsEqualTo(const FLoopNode & OtherNode) const
```

Явное объявление · строки 274–274

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1274751"></a>

## UE::CADKernel::FIsoNode::IsEqualTo

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoNode.h, строка 275 · prototype

```
bool UE::CADKernel::FIsoNode::IsEqualTo(const FIsoInnerNode & OtherNode) const
```

Явное объявление · строки 275–275

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1274752"></a>

## UE::CADKernel::FIsoNode::GetTypeHash

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoNode.h, строка 277 · prototype

```
uint32 UE::CADKernel::FIsoNode::GetTypeHash() const
```

Явное объявление · строки 277–277

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1274753"></a>

## UE::CADKernel::FLoopNode::FLoopNode

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoNode.h, строка 291 · function

```
UE::CADKernel::FLoopNode::FLoopNode(int32 InLoopIndex,int32 InNodeLoopIndex,int32 InNodeFaceIndex,int32 NodeId)
```

AST · строки 291–296

```
292 Инициализирует — : FIsoNode(InNodeLoopIndex, InNodeFaceIndex, NodeId) , LoopIndex(InLoopIndex) , ConnectedLoopNodes{ nullptr, nullptr }
295 Пустое тело функции.
```

<a id="sym-1274754"></a>

## UE::CADKernel::FLoopNode::Delete

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoNode.h, строка 298 · function

```
void UE::CADKernel::FLoopNode::Delete()
```

AST · строки 298–305

```
300 Вызывает FIsoNode::Delete()
303 Записывает в ConnectedLoopNodes[0] значение nullptr
304 Записывает в ConnectedLoopNodes[1] значение nullptr
```

<a id="sym-1274755"></a>

## UE::CADKernel::FLoopNode::IsEqualTo

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoNode.h, строка 307 · function

```
bool UE::CADKernel::FLoopNode::IsEqualTo(const FLoopNode & OtherNode) const
```

AST · строки 307–310

```
309 Возвращает ((GetIndex() == OtherNode.GetIndex()) && (GetLoopIndex() == OtherNode.GetLoopIndex()))
```

<a id="sym-1274756"></a>

## UE::CADKernel::FLoopNode::IsEqualTo

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoNode.h, строка 312 · function

```
bool UE::CADKernel::FLoopNode::IsEqualTo(const FIsoInnerNode & OtherNode) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 312–315

```
314 Возвращает false
```

<a id="sym-1274757"></a>

## UE::CADKernel::FLoopNode::operator ==

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoNode.h, строка 317 · function

```
bool UE::CADKernel::FLoopNode::operator ==(const FIsoNode & OtherNode) const
```

Возвращает результат OtherNode.IsEqualTo с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 317–320

```
319 Возвращает OtherNode.IsEqualTo(*this)
```

<a id="sym-1274758"></a>

## UE::CADKernel::FLoopNode::IsALoopNode

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoNode.h, строка 322 · function

```
const bool UE::CADKernel::FLoopNode::IsALoopNode() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 322–325

```
324 Возвращает true
```

<a id="sym-1274759"></a>

## UE::CADKernel::FLoopNode::GetLoopIndex

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoNode.h, строка 327 · function

```
const int32 UE::CADKernel::FLoopNode::GetLoopIndex() const
```

AST · строки 327–330

```
329 Возвращает LoopIndex
```

<a id="sym-1274760"></a>

## UE::CADKernel::FLoopNode::SetNextConnectedNode

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoNode.h, строка 332 · function

```
void UE::CADKernel::FLoopNode::SetNextConnectedNode(FLoopNode * NextNode)
```

AST · строки 332–335

```
334 Записывает в ConnectedLoopNodes[1] значение NextNode
```

<a id="sym-1274761"></a>

## UE::CADKernel::FLoopNode::SetPreviousConnectedNode

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoNode.h, строка 336 · function

```
void UE::CADKernel::FLoopNode::SetPreviousConnectedNode(FLoopNode * PreviousNode)
```

AST · строки 336–339

```
338 Записывает в ConnectedLoopNodes[0] значение PreviousNode
```

<a id="sym-1274762"></a>

## UE::CADKernel::FLoopNode::GetPreviousNode

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoNode.h, строка 341 · function

```
FLoopNode & UE::CADKernel::FLoopNode::GetPreviousNode() const
```

Границы Ctags · строки 341–344

```
343 Возвращает *ConnectedLoopNodes[0]
```

<a id="sym-1274763"></a>

## UE::CADKernel::FLoopNode::GetNextNode

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoNode.h, строка 346 · function

```
FLoopNode & UE::CADKernel::FLoopNode::GetNextNode() const
```

Границы Ctags · строки 346–349

```
348 Возвращает *ConnectedLoopNodes[1]
```

<a id="sym-1274764"></a>

## UE::CADKernel::FLoopNode::GetPreviousSegment

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoNode.h, строка 351 · function

```
FIsoSegment & UE::CADKernel::FLoopNode::GetPreviousSegment() const
```

Границы Ctags · строки 351–354

```
353 Возвращает *GetSegmentConnectedTo(ConnectedLoopNodes[0])
```

<a id="sym-1274765"></a>

## UE::CADKernel::FLoopNode::GetNextSegment

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoNode.h, строка 356 · function

```
FIsoSegment & UE::CADKernel::FLoopNode::GetNextSegment() const
```

Границы Ctags · строки 356–359

```
358 Возвращает *GetSegmentConnectedTo(ConnectedLoopNodes[1])
```

<a id="sym-1274766"></a>

## UE::CADKernel::FLoopNode::Get2DPoint

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoNode.h, строка 364 · function

```
const FVector2d & UE::CADKernel::FLoopNode::Get2DPoint(EGridSpace Space,const FGrid & Grid) const
```

Возвращает результат Grid.GetLoop2DPoint с аргументами Space, LoopIndex, LocalIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 364–367

```
366 Возвращает Grid.GetLoop2DPoint(Space, LoopIndex, LocalIndex)
```

<a id="sym-1274767"></a>

## UE::CADKernel::FLoopNode::Set2DPoint

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoNode.h, строка 369 · function

```
void UE::CADKernel::FLoopNode::Set2DPoint(EGridSpace Space,FGrid & Grid,const FVector2d & NewCoordinate)
```

Передаёт управление Grid.SetLoop2DPoint с аргументами Space, LoopIndex, LocalIndex, NewCoordinate. Сам вызов записан как отдельная инструкция.

AST · строки 369–372

```
371 Вызывает Grid.SetLoop2DPoint(Space, LoopIndex, LocalIndex, NewCoordinate)
```

<a id="sym-1274768"></a>

## UE::CADKernel::FLoopNode::Get3DPoint

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoNode.h, строка 374 · function

```
const FVector & UE::CADKernel::FLoopNode::Get3DPoint(const FGrid & Grid) const
```

Границы Ctags · строки 374–377

```
376 Возвращает Grid.GetLoops3D()[LoopIndex][LocalIndex]
```

<a id="sym-1274769"></a>

## UE::CADKernel::FLoopNode::GetNormal

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoNode.h, строка 379 · function

```
const FVector3f & UE::CADKernel::FLoopNode::GetNormal(const FGrid & Grid) const
```

Границы Ctags · строки 379–382

```
381 Возвращает Grid.GetLoopNormals()[LoopIndex][LocalIndex]
```

<a id="sym-1274770"></a>

## UE::CADKernel::FLoopNode::IsSegmentBeInsideFace

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoNode.h, строка 425 · function

```
bool UE::CADKernel::FLoopNode::IsSegmentBeInsideFace(const FVector2d & EndSegmentCoordinate,const FGrid & Grid,const double FlatAngle) const
```

AST · строки 425–428

```
427 Возвращает (!IsPointPInsideSectorABC(GetPreviousNode().Get2DPoint(EGridSpace::UniformScaled, Grid), Get2DPoint(EGridSpace::UniformScaled, Grid), GetNextNode().Get2DPoint(EGridSpace::UniformScaled, Grid), EndSegmentCoordinate, FlatAngle))
```

<a id="sym-1274771"></a>

## UE::CADKernel::FLoopNode::GetTypeHash

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoNode.h, строка 430 · function

```
uint32 UE::CADKernel::FLoopNode::GetTypeHash() const
```

AST · строки 430–433

```
432 Возвращает HashCombine(GetIndex(), GetLoopIndex() + 1)
```

<a id="sym-1274772"></a>

## UE::CADKernel::GetTypeHash

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoNode.h, строка 436 · function

```
uint32 UE::CADKernel::GetTypeHash(const FIsoNode & Node)
```

Возвращает результат Node.GetTypeHash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 436–439

```
438 Возвращает Node.GetTypeHash()
```

<a id="sym-1274773"></a>

## UE::CADKernel::FIsoInnerNode::FIsoInnerNode

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoNode.h, строка 444 · function

```
UE::CADKernel::FIsoInnerNode::FIsoInnerNode(int32 NodeIndex,int32 FaceIndex,int32 NodeId)
```

AST · строки 444–447

```
445 Инициализирует — : FIsoNode(NodeIndex, FaceIndex, NodeId)
446 Пустое тело функции.
```

<a id="sym-1274774"></a>

## UE::CADKernel::FIsoInnerNode::IsEqualTo

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoNode.h, строка 449 · function

```
bool UE::CADKernel::FIsoInnerNode::IsEqualTo(const FLoopNode & OtherNode) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 449–452

```
451 Возвращает false
```

<a id="sym-1274775"></a>

## UE::CADKernel::FIsoInnerNode::IsEqualTo

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoNode.h, строка 454 · function

```
bool UE::CADKernel::FIsoInnerNode::IsEqualTo(const FIsoInnerNode & OtherNode) const
```

AST · строки 454–457

```
456 Возвращает (GetIndex() == OtherNode.GetIndex())
```

<a id="sym-1274776"></a>

## UE::CADKernel::FIsoInnerNode::operator ==

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoNode.h, строка 459 · function

```
bool UE::CADKernel::FIsoInnerNode::operator ==(const FIsoNode & OtherNode) const
```

Возвращает результат OtherNode.IsEqualTo с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 459–462

```
461 Возвращает OtherNode.IsEqualTo(*this)
```

<a id="sym-1274777"></a>

## UE::CADKernel::FIsoInnerNode::IsIsolated

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoNode.h, строка 464 · function

```
const bool UE::CADKernel::FIsoInnerNode::IsIsolated() const
```

AST · строки 464–467

```
466 Возвращает (ConnectedSegments.Num() == 0)
```

<a id="sym-1274778"></a>

## UE::CADKernel::FIsoInnerNode::IsALoopNode

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoNode.h, строка 469 · function

```
const bool UE::CADKernel::FIsoInnerNode::IsALoopNode() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 469–472

```
471 Возвращает false
```

<a id="sym-1274779"></a>

## UE::CADKernel::FIsoInnerNode::IsLinkedToPreviousU

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoNode.h, строка 474 · function

```
bool UE::CADKernel::FIsoInnerNode::IsLinkedToPreviousU() const
```

AST · строки 474–477

```
476 Возвращает (States & EIsoNodeStates::LinkedToPreviousU) == EIsoNodeStates::LinkedToPreviousU
```

<a id="sym-1274780"></a>

## UE::CADKernel::FIsoInnerNode::IsLinkedToNextU

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoNode.h, строка 479 · function

```
bool UE::CADKernel::FIsoInnerNode::IsLinkedToNextU() const
```

AST · строки 479–482

```
481 Возвращает (States & EIsoNodeStates::LinkedToNextU) == EIsoNodeStates::LinkedToNextU
```

<a id="sym-1274781"></a>

## UE::CADKernel::FIsoInnerNode::IsLinkedToPreviousV

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoNode.h, строка 484 · function

```
bool UE::CADKernel::FIsoInnerNode::IsLinkedToPreviousV() const
```

AST · строки 484–487

```
486 Возвращает (States & EIsoNodeStates::LinkedToPreviousV) == EIsoNodeStates::LinkedToPreviousV
```

<a id="sym-1274782"></a>

## UE::CADKernel::FIsoInnerNode::IsLinkedToNextV

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoNode.h, строка 489 · function

```
bool UE::CADKernel::FIsoInnerNode::IsLinkedToNextV() const
```

AST · строки 489–492

```
491 Возвращает (States & EIsoNodeStates::LinkedToNextV) == EIsoNodeStates::LinkedToNextV
491 Операция — ;
```

<a id="sym-1274783"></a>

## UE::CADKernel::FIsoInnerNode::IsComplete

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoNode.h, строка 495 · function

```
bool UE::CADKernel::FIsoInnerNode::IsComplete() const
```

AST · строки 495–498

```
497 Возвращает (States & EIsoNodeStates::NodeComplete) == EIsoNodeStates::NodeComplete
```

<a id="sym-1274784"></a>

## UE::CADKernel::FIsoInnerNode::IsLinkedToBoundary

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoNode.h, строка 500 · function

```
bool UE::CADKernel::FIsoInnerNode::IsLinkedToBoundary() const
```

AST · строки 500–503

```
502 Возвращает (States & EIsoNodeStates::LinkedToLoop) == EIsoNodeStates::LinkedToLoop
```

<a id="sym-1274785"></a>

## UE::CADKernel::FIsoInnerNode::Get2DPoint

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoNode.h, строка 505 · function

```
const FVector2d & UE::CADKernel::FIsoInnerNode::Get2DPoint(EGridSpace Space,const FGrid & Grid) const
```

Возвращает результат Grid.GetInner2DPoint с аргументами Space, LocalIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 505–508

```
507 Возвращает Grid.GetInner2DPoint(Space, LocalIndex)
```

<a id="sym-1274786"></a>

## UE::CADKernel::FIsoInnerNode::Set2DPoint

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoNode.h, строка 510 · function

```
void UE::CADKernel::FIsoInnerNode::Set2DPoint(EGridSpace Space,FGrid & Grid,const FVector2d & NewCoordinate)
```

Возвращает результат Grid.SetInner2DPoint с аргументами Space, LocalIndex, NewCoordinate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 510–513

```
512 Возвращает Grid.SetInner2DPoint(Space, LocalIndex, NewCoordinate)
```

<a id="sym-1274787"></a>

## UE::CADKernel::FIsoInnerNode::Get3DPoint

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoNode.h, строка 515 · function

```
const FVector & UE::CADKernel::FIsoInnerNode::Get3DPoint(const FGrid & Grid) const
```

Возвращает результат Grid.GetInner3DPoint с аргументами LocalIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 515–518

```
517 Возвращает Grid.GetInner3DPoint(LocalIndex)
```

<a id="sym-1274788"></a>

## UE::CADKernel::FIsoInnerNode::GetNormal

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoNode.h, строка 520 · function

```
const FVector3f & UE::CADKernel::FIsoInnerNode::GetNormal(const FGrid & Grid) const
```

Возвращает результат Grid.GetPointNormal с аргументами LocalIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 520–523

```
522 Возвращает Grid.GetPointNormal(LocalIndex)
```

<a id="sym-1274789"></a>

## UE::CADKernel::FIsoInnerNode::OffsetId

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoNode.h, строка 540 · function

```
void UE::CADKernel::FIsoInnerNode::OffsetId(int32 StartId)
```

AST · строки 540–543

```
542 Обновляет NodeId операцией += с StartId
```

<a id="sym-1274790"></a>

## UE::CADKernel::FIsoInnerNode::GetTypeHash

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoNode.h, строка 545 · function

```
uint32 UE::CADKernel::FIsoInnerNode::GetTypeHash() const
```

AST · строки 545–548

```
547 Возвращает ::GetTypeHash(GetIndex())
```

<a id="sym-1274791"></a>

## UE::CADKernel::ENUM_CLASS_FLAGS

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoSegment.h, строка 45 · prototype

```
UE::CADKernel::ENUM_CLASS_FLAGS(EIsoSegmentStates)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1274792"></a>

## UE::CADKernel::FIsoSegment::FIsoSegment

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoSegment.h, строка 60 · function

```
UE::CADKernel::FIsoSegment::FIsoSegment()
```

AST · строки 60–66

```
61 Инициализирует — : FirstNode(nullptr) , SecondNode(nullptr) , Type(ESegmentType::Unknown) , States(EIsoSegmentStates::None)
65 Пустое тело функции.
```

<a id="sym-1274793"></a>

## UE::CADKernel::FIsoSegment::Init

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoSegment.h, строка 68 · function

```
void UE::CADKernel::FIsoSegment::Init(FIsoNode & InFirstNode,FIsoNode & InSecondNode,const ESegmentType InType)
```

AST · строки 68–86

```
70 Записывает в States значение EIsoSegmentStates::None
71 Записывает в FirstNode значение &InFirstNode
72 Записывает в SecondNode значение &InSecondNode
74 Записывает в Type значение InType
75 Выбор ветви — switch (Type)
77   Ветка ESegmentType::IsoU
78     Вызывает InFirstNode.SetLinkedToIso(EIsoLink::IsoUNext)
79     Вызывает InSecondNode.SetLinkedToIso(EIsoLink::IsoUPrevious)
80     Выходит из ближайшего цикла или switch — break;
81   Ветка ESegmentType::IsoV
82     Вызывает InFirstNode.SetLinkedToIso(EIsoLink::IsoVNext)
83     Вызывает InSecondNode.SetLinkedToIso(EIsoLink::IsoVPrevious)
84     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1274794"></a>

## UE::CADKernel::FIsoSegment::ConnectToNode

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoSegment.h, строка 88 · function

```
bool UE::CADKernel::FIsoSegment::ConnectToNode()
```

AST · строки 88–98

```
90 Если (IsItAlreadyDefined(FirstNode, SecondNode))
92   Возвращает false
95 Вызывает FirstNode->ConnectSegment(*this)
96 Вызывает SecondNode->ConnectSegment(*this)
97 Возвращает true
```

<a id="sym-1274795"></a>

## UE::CADKernel::FIsoSegment::IsItAlreadyDefined

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoSegment.h, строка 100 · function

```
bool UE::CADKernel::FIsoSegment::IsItAlreadyDefined(const FIsoNode * StartNode,const FIsoNode * EndNode)
```

AST · строки 100–111

```
102 Перебор — for (const FIsoSegment* Segment : StartNode->GetConnectedSegments())
104   Объявляет — const FIsoNode& OtherNode = (StartNode == &Segment->GetFirstNode()) ? Segment->GetSecondNode() : Segment->GetFirstNode();
105   Если (&OtherNode == EndNode)
107     Возвращает true
110 Возвращает false
```

<a id="sym-1274796"></a>

## UE::CADKernel::FIsoSegment::Clean

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoSegment.h, строка 113 · function

```
void UE::CADKernel::FIsoSegment::Clean()
```

AST · строки 113–126

```
115 Если (FirstNode)
117   Вызывает FirstNode->DisconnectSegment(*this)
119 Если (SecondNode)
121   Вызывает SecondNode->DisconnectSegment(*this)
123 Записывает в FirstNode значение nullptr
124 Записывает в SecondNode значение nullptr
125 Записывает в States значение EIsoSegmentStates::Delete
```

<a id="sym-1274797"></a>

## UE::CADKernel::FIsoSegment::IsDelete

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoSegment.h, строка 128 · function

```
bool UE::CADKernel::FIsoSegment::IsDelete() const
```

Результат определяет оператор == для левого операнда States и правого операнда EIsoSegmentStates::Delete.

AST · строки 128–131

```
130 Возвращает States == EIsoSegmentStates::Delete
```

<a id="sym-1274798"></a>

## UE::CADKernel::FIsoSegment::SetSelected

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoSegment.h, строка 133 · function

```
void UE::CADKernel::FIsoSegment::SetSelected()
```

AST · строки 133–136

```
135 Обновляет States операцией &= с ~EIsoSegmentStates::Candidate
```

<a id="sym-1274799"></a>

## UE::CADKernel::FIsoSegment::SetCandidate

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoSegment.h, строка 138 · function

```
void UE::CADKernel::FIsoSegment::SetCandidate()
```

AST · строки 138–141

```
140 Обновляет States операцией |= с EIsoSegmentStates::Candidate
```

<a id="sym-1274800"></a>

## UE::CADKernel::FIsoSegment::IsACandidate

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoSegment.h, строка 143 · function

```
bool UE::CADKernel::FIsoSegment::IsACandidate() const
```

AST · строки 143–146

```
145 Возвращает (States & EIsoSegmentStates::Candidate) == EIsoSegmentStates::Candidate
```

<a id="sym-1274801"></a>

## UE::CADKernel::FIsoSegment::SetFinalMarker

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoSegment.h, строка 148 · function

```
void UE::CADKernel::FIsoSegment::SetFinalMarker()
```

AST · строки 148–151

```
150 Обновляет States операцией |= с EIsoSegmentStates::Final
```

<a id="sym-1274802"></a>

## UE::CADKernel::FIsoSegment::IsAFinalSegment

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoSegment.h, строка 153 · function

```
bool UE::CADKernel::FIsoSegment::IsAFinalSegment() const
```

AST · строки 153–156

```
155 Возвращает (States & EIsoSegmentStates::Final) == EIsoSegmentStates::Final
```

<a id="sym-1274803"></a>

## UE::CADKernel::FIsoSegment::HasCycleOnLeft

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoSegment.h, строка 158 · function

```
bool UE::CADKernel::FIsoSegment::HasCycleOnLeft()
```

AST · строки 158–161

```
160 Возвращает (States & EIsoSegmentStates::LeftCycle) == EIsoSegmentStates::LeftCycle
```

<a id="sym-1274804"></a>

## UE::CADKernel::FIsoSegment::SetHaveCycleOnLeft

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoSegment.h, строка 163 · function

```
void UE::CADKernel::FIsoSegment::SetHaveCycleOnLeft()
```

AST · строки 163–166

```
165 Обновляет States операцией |= с EIsoSegmentStates::LeftCycle
```

<a id="sym-1274805"></a>

## UE::CADKernel::FIsoSegment::HasCycleOnRight

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoSegment.h, строка 168 · function

```
bool UE::CADKernel::FIsoSegment::HasCycleOnRight()
```

AST · строки 168–171

```
170 Возвращает (States & EIsoSegmentStates::RightCycle) == EIsoSegmentStates::RightCycle
```

<a id="sym-1274806"></a>

## UE::CADKernel::FIsoSegment::SetHaveCycleOnRight

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoSegment.h, строка 173 · function

```
void UE::CADKernel::FIsoSegment::SetHaveCycleOnRight()
```

AST · строки 173–176

```
175 Обновляет States операцией |= с EIsoSegmentStates::RightCycle
```

<a id="sym-1274807"></a>

## UE::CADKernel::FIsoSegment::HasTriangleOn

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoSegment.h, строка 178 · function

```
bool UE::CADKernel::FIsoSegment::HasTriangleOn(EIsoSegmentStates Side)
```

AST · строки 178–181

```
180 Возвращает (States & Side) == Side
```

<a id="sym-1274808"></a>

## UE::CADKernel::FIsoSegment::HasTriangleOnLeft

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoSegment.h, строка 183 · function

```
bool UE::CADKernel::FIsoSegment::HasTriangleOnLeft()
```

AST · строки 183–186

```
185 Возвращает (States & EIsoSegmentStates::LeftTriangle) == EIsoSegmentStates::LeftTriangle
```

<a id="sym-1274809"></a>

## UE::CADKernel::FIsoSegment::HasTriangleOnRight

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoSegment.h, строка 188 · function

```
bool UE::CADKernel::FIsoSegment::HasTriangleOnRight()
```

AST · строки 188–191

```
190 Возвращает (States & EIsoSegmentStates::RightTriangle) == EIsoSegmentStates::RightTriangle
```

<a id="sym-1274810"></a>

## UE::CADKernel::FIsoSegment::HasntTriangle

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoSegment.h, строка 193 · function

```
bool UE::CADKernel::FIsoSegment::HasntTriangle()
```

AST · строки 193–197

```
195 Объявляет — constexpr EIsoSegmentStates BoothSides = EIsoSegmentStates::RightTriangle | EIsoSegmentStates::LeftTriangle;
196 Возвращает (States & BoothSides) == EIsoSegmentStates::None
```

<a id="sym-1274811"></a>

## UE::CADKernel::FIsoSegment::HasTriangleOnRightAndLeft

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoSegment.h, строка 199 · function

```
bool UE::CADKernel::FIsoSegment::HasTriangleOnRightAndLeft()
```

AST · строки 199–203

```
201 Объявляет — constexpr EIsoSegmentStates BoothSides = EIsoSegmentStates::RightTriangle | EIsoSegmentStates::LeftTriangle;
202 Возвращает (States & BoothSides) == BoothSides
```

<a id="sym-1274812"></a>

## UE::CADKernel::FIsoSegment::SetHasTriangleOn

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoSegment.h, строка 205 · function

```
void UE::CADKernel::FIsoSegment::SetHasTriangleOn(EIsoSegmentStates Side)
```

AST · строки 205–208

```
207 Обновляет States операцией |= с Side
```

<a id="sym-1274813"></a>

## UE::CADKernel::FIsoSegment::SetHasTriangleOnLeft

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoSegment.h, строка 210 · function

```
void UE::CADKernel::FIsoSegment::SetHasTriangleOnLeft()
```

AST · строки 210–213

```
212 Обновляет States операцией |= с EIsoSegmentStates::LeftTriangle
```

<a id="sym-1274814"></a>

## UE::CADKernel::FIsoSegment::SetHasTriangleOnRight

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoSegment.h, строка 215 · function

```
void UE::CADKernel::FIsoSegment::SetHasTriangleOnRight()
```

AST · строки 215–218

```
217 Обновляет States операцией |= с EIsoSegmentStates::RightTriangle
```

<a id="sym-1274815"></a>

## UE::CADKernel::FIsoSegment::SetHasInnerTriangle

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoSegment.h, строка 220 · function

```
void UE::CADKernel::FIsoSegment::SetHasInnerTriangle(bool bOrientation)
```

AST · строки 220–230

```
222 Если (bOrientation)
224   Вызывает SetHasTriangleOnLeft()
226 Иначе
228   Вызывает SetHasTriangleOnRight()
```

<a id="sym-1274816"></a>

## UE::CADKernel::FIsoSegment::ResetHasTriangle

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoSegment.h, строка 232 · function

```
void UE::CADKernel::FIsoSegment::ResetHasTriangle()
```

AST · строки 232–235

```
234 Обновляет States операцией &= с ~EIsoSegmentStates::SegmentComplete
```

<a id="sym-1274817"></a>

## UE::CADKernel::FIsoSegment::SetAsDegenerated

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoSegment.h, строка 237 · function

```
void UE::CADKernel::FIsoSegment::SetAsDegenerated()
```

AST · строки 237–240

```
239 Обновляет States операцией |= с EIsoSegmentStates::Degenerate
```

<a id="sym-1274818"></a>

## UE::CADKernel::FIsoSegment::ResetDegenerated

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoSegment.h, строка 242 · function

```
void UE::CADKernel::FIsoSegment::ResetDegenerated()
```

AST · строки 242–245

```
244 Обновляет States операцией &= с ~EIsoSegmentStates::Degenerate
```

<a id="sym-1274819"></a>

## UE::CADKernel::FIsoSegment::IsDegenerated

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoSegment.h, строка 247 · function

```
bool UE::CADKernel::FIsoSegment::IsDegenerated() const
```

AST · строки 247–250

```
249 Возвращает (States & EIsoSegmentStates::Degenerate) == EIsoSegmentStates::Degenerate
```

<a id="sym-1274820"></a>

## UE::CADKernel::FIsoSegment::IsFirstNode

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoSegment.h, строка 252 · function

```
bool UE::CADKernel::FIsoSegment::IsFirstNode(const FIsoNode * Node) const
```

Результат определяет оператор == для левого операнда FirstNode и правого операнда Node.

AST · строки 252–255

```
254 Возвращает FirstNode == Node
```

<a id="sym-1274821"></a>

## UE::CADKernel::FIsoSegment::GetFirstNode

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoSegment.h, строка 257 · function

```
const FIsoNode & UE::CADKernel::FIsoSegment::GetFirstNode() const
```

Границы Ctags · строки 257–260

```
259 Возвращает *FirstNode
```

<a id="sym-1274822"></a>

## UE::CADKernel::FIsoSegment::GetFirstNode

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoSegment.h, строка 262 · function

```
FIsoNode & UE::CADKernel::FIsoSegment::GetFirstNode()
```

Границы Ctags · строки 262–265

```
264 Возвращает *FirstNode
```

<a id="sym-1274823"></a>

## UE::CADKernel::FIsoSegment::GetSecondNode

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoSegment.h, строка 267 · function

```
const FIsoNode & UE::CADKernel::FIsoSegment::GetSecondNode() const
```

Границы Ctags · строки 267–270

```
269 Возвращает *SecondNode
```

<a id="sym-1274824"></a>

## UE::CADKernel::FIsoSegment::GetSecondNode

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoSegment.h, строка 272 · function

```
FIsoNode & UE::CADKernel::FIsoSegment::GetSecondNode()
```

Границы Ctags · строки 272–275

```
274 Возвращает *SecondNode
```

<a id="sym-1274825"></a>

## UE::CADKernel::FIsoSegment::SetFirstNode

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoSegment.h, строка 277 · function

```
void UE::CADKernel::FIsoSegment::SetFirstNode(FIsoNode & NewNode)
```

AST · строки 277–283

```
279 Записывает в FirstNode значение &NewNode
281 Вызывает ((FLoopNode*)SecondNode)->SetPreviousConnectedNode((FLoopNode*)FirstNode)
282 Вызывает ((FLoopNode*)FirstNode)->SetNextConnectedNode((FLoopNode*)SecondNode)
```

<a id="sym-1274826"></a>

## UE::CADKernel::FIsoSegment::SetSecondNode

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoSegment.h, строка 285 · function

```
void UE::CADKernel::FIsoSegment::SetSecondNode(FIsoNode & NewNode)
```

AST · строки 285–291

```
287 Записывает в SecondNode значение &NewNode
289 Вызывает ((FLoopNode*)SecondNode)->SetPreviousConnectedNode((FLoopNode*)FirstNode)
290 Вызывает ((FLoopNode*)FirstNode)->SetNextConnectedNode((FLoopNode*)SecondNode)
```

<a id="sym-1274827"></a>

## UE::CADKernel::FIsoSegment::ReplaceNode

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoSegment.h, строка 293 · function

```
void UE::CADKernel::FIsoSegment::ReplaceNode(FIsoNode & OldNode,FIsoNode & NewNode)
```

AST · строки 293–304

```
295 Если (FirstNode == &OldNode)
297   Вызывает SetFirstNode(NewNode)
299 Иначе
301   Вызывает ensureCADKernel(SecondNode == &OldNode)
302   Вызывает SetSecondNode(NewNode)
```

<a id="sym-1274828"></a>

## UE::CADKernel::FIsoSegment::SwapOrientation

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoSegment.h, строка 306 · function

```
void UE::CADKernel::FIsoSegment::SwapOrientation()
```

AST · строки 306–314

```
308 Объявляет — FIsoNode* TempNode = SecondNode;
309 Записывает в SecondNode значение FirstNode
310 Записывает в FirstNode значение TempNode
312 Вызывает ((FLoopNode*)FirstNode)->SetNextConnectedNode((FLoopNode*)SecondNode)
313 Вызывает ((FLoopNode*)SecondNode)->SetPreviousConnectedNode((FLoopNode*)FirstNode)
```

<a id="sym-1274829"></a>

## UE::CADKernel::FIsoSegment::GetOtherNode

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoSegment.h, строка 316 · function

```
const FIsoNode & UE::CADKernel::FIsoSegment::GetOtherNode(const FIsoNode * Node) const
```

Границы Ctags · строки 316–319

```
318 Возвращает (FirstNode == Node) ? *SecondNode : *FirstNode
```

<a id="sym-1274830"></a>

## UE::CADKernel::FIsoSegment::GetOtherNode

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoSegment.h, строка 321 · function

```
FIsoNode & UE::CADKernel::FIsoSegment::GetOtherNode(const FIsoNode * Node)
```

Границы Ctags · строки 321–324

```
323 Возвращает (FirstNode == Node) ? *SecondNode : *FirstNode
```

<a id="sym-1274831"></a>

## UE::CADKernel::FIsoSegment::GetType

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoSegment.h, строка 326 · function

```
const ESegmentType UE::CADKernel::FIsoSegment::GetType() const
```

AST · строки 326–329

```
328 Возвращает Type
```

<a id="sym-1274832"></a>

## UE::CADKernel::FIsoSegment::Get2DLengthSquare

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoSegment.h, строка 331 · function

```
double UE::CADKernel::FIsoSegment::Get2DLengthSquare(EGridSpace Space,const FGrid & Grid) const
```

AST · строки 331–336

```
333 Объявляет — const FVector2d& Point1 = FirstNode->Get2DPoint(Space, Grid);
334 Объявляет — const FVector2d& Point2 = SecondNode->Get2DPoint(Space, Grid);
335 Возвращает FVector2d::DistSquared(Point1, Point2)
```

<a id="sym-1274833"></a>

## UE::CADKernel::FIsoSegment::Get3DLengthSquare

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoSegment.h, строка 338 · function

```
double UE::CADKernel::FIsoSegment::Get3DLengthSquare(const FGrid & Grid) const
```

AST · строки 338–343

```
340 Объявляет — const FVector& Point1 = FirstNode->Get3DPoint(Grid);
341 Объявляет — const FVector& Point2 = SecondNode->Get3DPoint(Grid);
342 Возвращает FVector::DistSquared(Point1, Point2)
```

<a id="sym-1274834"></a>

## UE::CADKernel::GetTypeHash

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoSegment.h, строка 346 · function

```
uint32 UE::CADKernel::GetTypeHash(const FIsoSegment & Segment)
```

AST · строки 346–358

```
348 Объявляет — uint32 StartHash = GetTypeHash(Segment.GetFirstNode());
349 Объявляет — uint32 EndHash = GetTypeHash(Segment.GetSecondNode());
350 Если (StartHash < EndHash)
352   Возвращает HashCombine(StartHash, EndHash)
354 Иначе
356   Возвращает HashCombine(EndHash, StartHash)
```

<a id="sym-1274835"></a>

## UE::CADKernel::GetTypeHash

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoSegment.h, строка 360 · function

```
uint32 UE::CADKernel::GetTypeHash(const FIsoSegment & Segment0,const FIsoSegment & Segment1)
```

AST · строки 360–372

```
362 Объявляет — uint32 StartHash = GetTypeHash(Segment0);
363 Объявляет — uint32 EndHash = GetTypeHash(Segment1);
364 Если (StartHash < EndHash)
366   Возвращает HashCombine(StartHash, EndHash)
368 Иначе
370   Возвращает HashCombine(EndHash, StartHash)
```

<a id="sym-1274836"></a>

## UE::CADKernel::FIsoNode::GetSegmentConnectedTo

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulator/IsoSegment.h, строка 375 · function

```
FIsoSegment * UE::CADKernel::FIsoNode::GetSegmentConnectedTo(const FIsoNode * Node) const
```

AST · строки 375–394

```
377 Если (this == Node)
379   Возвращает nullptr
382 Перебор — for (FIsoSegment* Segment : ConnectedSegments)
384   Если (&Segment->GetFirstNode() == Node)
386     Возвращает Segment
388   Если (&Segment->GetSecondNode() == Node)
390     Возвращает Segment
393 Возвращает nullptr
```

<a id="sym-1274837"></a>

## CADKernel::FIsoTriangulator::RemovePickToOutside

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulatorRemoveIntersection.cpp, строка 20 · function

```
bool CADKernel::FIsoTriangulator::RemovePickToOutside(const TArray<FLoopNode * > & NodesOfLoop,const TPair<double,double> & Intersection,const TPair<double,double> & NextIntersection,bool bForward)
```

AST · строки 20–102

```
22 Объявляет — const TPair<double, double> OutSideLoop(Intersection.Value, NextIntersection.Value);
23 Если (IsSubLoopBiggerThanMainLoop(NodesOfLoop, OutSideLoop, bForward))
25   Возвращает false
28 Объявляет — using namespace IsoTriangulatorImpl;
29 Объявляет — GetNextNodeMethod GetNext = bForward ? GetNextNodeImpl : GetPreviousNodeImpl;
30 Объявляет — GetNextNodeMethod GetPrevious = bForward ? GetPreviousNodeImpl : GetNextNodeImpl;
32 Объявляет — const int32 NodeCount = NodesOfLoop.Num();
34 Объявляет — TFunction<FVector2d(double, FLoopNode*, FLoopNode*)> IntersectingPoint = [&](double Coordinate, FLoopNode* Start, FLoopNode* End) -> FVector2d { const FVector2d& StartPoint = Start->Get2DPoint(EGridSpace::UniformScaled, Grid); const FVector2d& EndPoint = End->Get2DPoint(EGridSpace::UniformScaled, Grid); int32 StartIndex = (int32)Coordinate; Coordinate -= StartIndex; FVector2d Intersection = PointOnSegment<FVector2d>(StartPoint, EndPoint, Coordinate); //{ // F3DDebugSession _(TEXT("Intersected Point")); // DisplayPoint(StartPoint, EVisuProperty::RedPoint); // DisplayPoint(EndPoint, EVisuProperty::RedPoint); // DisplayPoint(Intersection, EVisuProperty::BluePoint); //} return Intersection; };
53 Объявляет — FLoopNode* TmpNode = GetNodeAt(NodesOfLoop, NextIndex(NodeCount, (int32)Intersection.Value));
54 Объявляет — FLoopNode* EndNode = GetNodeAt(NodesOfLoop, (int32)NextIntersection.Value);
55 Если (TmpNode == nullptr || TmpNode->IsDelete() || EndNode == nullptr || EndNode->IsDelete())
57   Возвращает false
60 Объявляет — FLoopNode* StartNode = GetPrevious(TmpNode);
61 Объявляет — FVector2d FirstIntersection = IntersectingPoint(Intersection.Value, StartNode, TmpNode);
63 Записывает в TmpNode значение GetNext(EndNode)
64 Объявляет — FVector2d SecondIntersection = IntersectingPoint(NextIntersection.Value, EndNode, TmpNode);
66 Объявляет — FVector2d MiddlePoint = (FirstIntersection + SecondIntersection) * 0.5;
68 Записывает в TmpNode значение GetNext(StartNode)
69 Цикл с условием — while (TmpNode && (TmpNode != EndNode) && !TmpNode->IsDelete())
71   Если (!RemoveNodeOfLoop(*TmpNode))
73     Возвращает false
75   Записывает в TmpNode значение GetNext(StartNode)
78 Объявляет — FVector2d MoveDirection = SecondIntersection - FirstIntersection;
79 Объявляет — double Length = MoveDirection.Length();
80 Если (FMath::IsNearlyZero(Length))
82   Объявляет — FLoopNode* StartSegment = GetNodeAt(NodesOfLoop, (int32)Intersection.Key);
83   Если (StartSegment == nullptr)
85     Возвращает false
87   Записывает в MoveDirection значение GetNext(StartSegment)->Get2DPoint(EGridSpace::UniformScaled, Grid) - StartSegment->Get2DPoint(EGridSpace::UniformScaled, Grid)
88   Записывает в Length значение MoveDirection.Length()
91 Обновляет MoveDirection операцией /= с Length
92 Записывает в MoveDirection значение FVector2d(-MoveDirection.Y, MoveDirection.X)
93 Обновляет MoveDirection операцией *= с GeometricTolerance
94 Обновляет MiddlePoint операцией += с MoveDirection
96 Если (!EndNode->IsDelete())
98   Вызывает EndNode->Set2DPoint(EGridSpace::UniformScaled, Grid, MiddlePoint)
101 Возвращает true
```

<a id="sym-1274838"></a>

## CADKernel::FIsoTriangulator::RemovePickToOutside::__anonaece8d910102

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulatorRemoveIntersection.cpp, строка 35 · function

```
FVector2d CADKernel::FIsoTriangulator::RemovePickToOutside::__anonaece8d910102(double Coordinate, FLoopNode* Start, FLoopNode* End)
```

Лямбда AST · строки 35–51

```
34 Захват лямбды — [&]
36 Объявляет — const FVector2d& StartPoint = Start->Get2DPoint(EGridSpace::UniformScaled, Grid);
37 Объявляет — const FVector2d& EndPoint = End->Get2DPoint(EGridSpace::UniformScaled, Grid);
39 Объявляет — int32 StartIndex = (int32)Coordinate;
40 Обновляет Coordinate операцией -= с StartIndex
41 Объявляет — FVector2d Intersection = PointOnSegment<FVector2d>(StartPoint, EndPoint, Coordinate);
50 Возвращает Intersection
```

<a id="sym-1274839"></a>

## CADKernel::FIsoTriangulator::IsSubLoopBiggerThanMainLoop

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulatorRemoveIntersection.cpp, строка 106 · function

```
bool CADKernel::FIsoTriangulator::IsSubLoopBiggerThanMainLoop(const TArray<FLoopNode * > & NodesOfLoop,const TPair<double,double> & Intersection,bool bForward)
```

AST · строки 106–156

```
108 Объявляет — using namespace IsoTriangulatorImpl;
109 Объявляет — GetNextConstNodeMethod GetNext = bForward ? GetNextConstNodeImpl : GetPreviousConstNodeImpl;
110 Объявляет — GetNextConstNodeMethod GetPrevious = bForward ? GetPreviousConstNodeImpl : GetNextConstNodeImpl;
112 Объявляет — const int32 NodeCount = NodesOfLoop.Num();
114 Объявляет — TFunction<double(const FLoopNode*, const FLoopNode*)> ComputeLength = [&](const FLoopNode* Start, const FLoopNode* End) -> double { double Length = 0; const FLoopNode* NextNode = nullptr; for (const FLoopNode* Node = Start; Node != End; Node = NextNode) { NextNode = GetNext(Node); Length += Node->Get3DPoint(Grid).Distance(NextNode->Get3DPoint(Grid)); } return Length; };
127 Объявляет — int32 SubLoopSegmentCount = (int32)Intersection.Value - (int32)Intersection.Key;
128 Объявляет — int32 OtherSegmentCount = (int32)Intersection.Key + NodeCount - (int32)Intersection.Value;
129 Если (SubLoopSegmentCount * 4 > OtherSegmentCount)
135   Объявляет — const FLoopNode* SubLoopStartNode = GetNodeAt(NodesOfLoop, NextIndex(NodeCount, (int32)Intersection.Key));
136   Объявляет — const FLoopNode* SubLoopEndNode = GetNodeAt(NodesOfLoop, (int32)Intersection.Value);
137   Если (SubLoopStartNode->IsDelete() || SubLoopEndNode->IsDelete())
139     Возвращает false
142   Объявляет — const FLoopNode* MainLoopStartNode = GetNext(SubLoopEndNode);
143   Объявляет — const FLoopNode* MainLoopEndNode = GetPrevious(SubLoopStartNode);
146   Объявляет — double SubLoopLength = ComputeLength(SubLoopStartNode, SubLoopEndNode);
147   Объявляет — double MainLoopLength = ComputeLength(MainLoopStartNode, MainLoopEndNode);
149   Если (SubLoopLength > MainLoopLength)
151     Возвращает true
155 Возвращает false
```

<a id="sym-1274840"></a>

## CADKernel::FIsoTriangulator::IsSubLoopBiggerThanMainLoop::__anonaece8d910202

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulatorRemoveIntersection.cpp, строка 115 · function

```
double CADKernel::FIsoTriangulator::IsSubLoopBiggerThanMainLoop::__anonaece8d910202(const FLoopNode* Start, const FLoopNode* End)
```

Лямбда AST · строки 115–124

```
114 Захват лямбды — [&]
116 Объявляет — double Length = 0;
117 Объявляет — const FLoopNode* NextNode = nullptr;
118 Цикл — for (const FLoopNode* Node = Start; Node != End; Node = NextNode)
120   Записывает в NextNode значение GetNext(Node)
121   Обновляет Length операцией += с Node->Get3DPoint(Grid).Distance(NextNode->Get3DPoint(Grid))
123 Возвращает Length
```

<a id="sym-1274841"></a>

## CADKernel::FIsoTriangulator::SpreadCoincidentNodes

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulatorRemoveIntersection.cpp, строка 159 · function

```
bool CADKernel::FIsoTriangulator::SpreadCoincidentNodes(const TArray<FLoopNode * > & NodesOfLoop,TPair<double,double> Intersection)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 159–179

```
178 Возвращает true
```

<a id="sym-1274842"></a>

## CADKernel::FIsoTriangulator::MovePickBehind

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulatorRemoveIntersection.cpp, строка 181 · function

```
bool CADKernel::FIsoTriangulator::MovePickBehind(const TArray<FLoopNode * > & NodesOfLoop,TPair<double,double> Intersection,bool bKeyIsExtremity)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 181–185

```
184 Возвращает true
```

<a id="sym-1274843"></a>

## CADKernel::FIsoTriangulator::FillIntersectionToolWithOuterLoop

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulatorRemoveIntersection.cpp, строка 196 · function

```
void CADKernel::FIsoTriangulator::FillIntersectionToolWithOuterLoop()
```

AST · строки 196–211

```
198 Перебор — for (FLoopNode& Node : LoopNodes)
200   Если (Node.GetLoopIndex() != 0)
202     Выходит из ближайшего цикла или switch — break;
205   Объявляет — FIsoSegment* Segment = Node.GetSegmentConnectedTo(&Node.GetNextNode());
206   Если (Segment != nullptr)
208     Вызывает LoopSegmentsIntersectionTool.AddSegment(*Segment)
```

<a id="sym-1274844"></a>

## CADKernel::FIsoTriangulator::FindLoopIntersectionAndFixIt

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulatorRemoveIntersection.cpp, строка 213 · function

```
bool CADKernel::FIsoTriangulator::FindLoopIntersectionAndFixIt()
```

AST · строки 213–339

```
215 Объявляет — TArray<FLoopNode*> BestStartNodeOfLoop;
216 Вызывает FindBestLoopExtremity(BestStartNodeOfLoop)
218 Ветка препроцессора — #ifdef DEBUG_LOOP_INTERSECTION_AND_FIX_IT
219   Если (bDisplay)
221     Вызывает Display(EGridSpace::UniformScaled, TEXT("Loops Orientation"), LoopSegments, false, true, EVisuProperty::BlueCurve)
222     Вызывает DisplayLoops(TEXT("FindLoopIntersectionAndFixIt Before"), false, true)
223     Объявляет — F3DDebugSession _(TEXT("BestStartNodeOfLoop"));
224     Перебор — for (const FLoopNode* Node : BestStartNodeOfLoop)
226       Вызывает Display(EGridSpace::UniformScaled, *Node, 0, EVisuProperty::BluePoint)
228     Вызывает Wait()
232 Объявляет — TArray<FLoopNode*> LoopNodesFromStartNode;
233 Объявляет — TArray<TPair<double, double>> Intersections;
236 Объявляет — bool bIsAnOuterLoop = true;
237 Перебор — for (FLoopNode* StartNode : BestStartNodeOfLoop)
239   Записывает в bNeedCheckOrientation значение false
240   Вызывает LoopNodesFromStartNode.Empty(LoopNodes.Num())
241   Вызывает Intersections.Empty(5)
247   Вызывает IsoTriangulatorImpl::GetLoopNodeStartingFrom(StartNode, bIsAnOuterLoop, LoopNodesFromStartNode)
249   Ветка препроцессора — #ifdef DEBUG_LOOP_INTERSECTION_AND_FIX_IT
250     Вызывает DisplayLoop(EGridSpace::UniformScaled, TEXT("LoopIntersections: start"), LoopNodesFromStartNode, true, EVisuProperty::YellowPoint)
251     Вызывает Wait(bDisplay)
254   Вызывает RemoveLoopPicks(LoopNodesFromStartNode, Intersections)
256   Если (LoopNodesFromStartNode.Num() == 0)
258     Переходит к следующей итерации — continue;
261   Ветка препроцессора — #ifdef DEBUG_LOOP_INTERSECTION_AND_FIX_IT
262     Вызывает DisplayLoop(EGridSpace::UniformScaled, TEXT("LoopIntersections: remove pick"), LoopNodesFromStartNode, true, EVisuProperty::YellowPoint)
263     Вызывает Wait(bDisplay)
266   Вызывает FindLoopIntersections(LoopNodesFromStartNode, bIsAnOuterLoop, Intersections)
269   Если (!RemoveLoopIntersections(LoopNodesFromStartNode, Intersections, bIsAnOuterLoop))
271     Вызывает UE_LOGF(LogCADKernelBase, Warning, "Loop intersections of the surface %d cannot be fixed. The mesh of this surface is canceled.\n", Grid.GetFace()->GetId())
272     Возвращает false
275   Ветка препроцессора — #ifdef DEBUG_LOOP_INTERSECTION_AND_FIX_IT
276     Вызывает DisplayLoop(EGridSpace::UniformScaled, TEXT("LoopIntersections: remove self intersection"), LoopNodesFromStartNode, true, EVisuProperty::YellowPoint)
277     Вызывает Wait(bDisplay)
280   Вызывает RemoveLoopPicks(LoopNodesFromStartNode, Intersections)
282   Если (LoopNodesFromStartNode.Num() == 0)
284     Переходит к следующей итерации — continue;
287   Ветка препроцессора — #ifdef DEBUG_LOOP_INTERSECTION_AND_FIX_IT
288     Вызывает DisplayLoop(EGridSpace::UniformScaled, TEXT("LoopIntersections: remove pick"), LoopNodesFromStartNode, true, EVisuProperty::YellowPoint)
289     Вызывает Wait(bDisplay)
292   Вызывает FixLoopOrientation(LoopNodesFromStartNode)
294   Записывает в bIsAnOuterLoop значение false
297 Если (!CheckMainLoopConsistency())
299   Возвращает false
303 Если (Grid.GetLoopCount() > 1)
306   Вызывает FixIntersectionBetweenLoops()
308   Ветка препроцессора — #ifdef DEBUG_LOOP_INTERSECTION_AND_FIX_IT
309     Если (bDisplay)
311       Вызывает DisplayLoops(TEXT("FindLoopIntersectionAndFixIt Step2"), false, true)
312       Вызывает Wait()
316 Иначе
318   Вызывает LoopSegmentsIntersectionTool.Empty(LoopSegments.Num())
319   Перебор — for (FIsoSegment* Segment : LoopSegments)
321     Вызывает LoopSegmentsIntersectionTool.AddSegment(*Segment)
325 Если (!CheckMainLoopConsistency())
327   Возвращает false
330 Ветка препроцессора — #ifdef DEBUG_LOOP_INTERSECTION_AND_FIX_IT
331   Если (bDisplay)
333     Вызывает DisplayLoops(TEXT("FindLoopIntersectionAndFixIt 3"), false, true)
334     Вызывает Wait()
338 Возвращает true
```

<a id="sym-1274845"></a>

## CADKernel::FIsoTriangulator::TryToRemoveIntersectionOfTwoConsecutiveIntersectingSegments

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulatorRemoveIntersection.cpp, строка 347 · function

```
bool CADKernel::FIsoTriangulator::TryToRemoveIntersectionOfTwoConsecutiveIntersectingSegments(const FIsoSegment & IntersectingSegment,FIsoSegment & Segment)
```

AST · строки 347–483

```
349 Объявляет — FLoopNode* Node = nullptr;
350 Объявляет — FLoopNode* PreviousNode = nullptr;
351 Объявляет — FLoopNode* NextNode = nullptr;
353 Объявляет — TSegment<FVector2d> IntersectingSegment2D(IntersectingSegment.GetFirstNode().Get2DPoint(EGridSpace::UniformScaled, Grid), IntersectingSegment.GetSecondNode().Get2DPoint(EGridSpace::UniformScaled, Grid));
354 Объявляет — TSegment<FVector2d> Segment2D(Segment.GetFirstNode().Get2DPoint(EGridSpace::UniformScaled, Grid), Segment.GetSecondNode().Get2DPoint(EGridSpace::UniformScaled, Grid));
356 Объявляет — double IntersectingSegmentSlop = ComputeOrientedSlope(IntersectingSegment2D.Point0, IntersectingSegment2D.Point1, 0);
357 Объявляет — double SegmentSlop = ComputeUnorientedSlope(Segment2D.Point1, Segment2D.Point0, IntersectingSegmentSlop);
358 Если (SegmentSlop > 2)
360   Записывает в SegmentSlop значение 4 - SegmentSlop
364 Если (SegmentSlop < 0.01)
366   Объявляет — double StartPointSquareDistance = SquareDistanceOfPointToSegment<FVector2d>(Segment2D.Point0, IntersectingSegment2D.Point0, IntersectingSegment2D.Point1);
367   Объявляет — double EndPointSquareDistance = SquareDistanceOfPointToSegment<FVector2d>(Segment2D.Point1, IntersectingSegment2D.Point0, IntersectingSegment2D.Point1);
368   Если (StartPointSquareDistance < SquareGeometricTolerance && EndPointSquareDistance < SquareGeometricTolerance)
370     Вызывает OffsetSegment(Segment, Segment2D, IntersectingSegment2D)
371     Возвращает true
377 Объявляет — double Coordinate = 0;
378 Вызывает FindIntersectionOfSegments2D(Segment2D, IntersectingSegment2D, Coordinate)
379 Если (FMath::IsNearlyZero(Coordinate))
382   Вызывает OffsetNode((FLoopNode&)Segment.GetFirstNode(), IntersectingSegment2D)
383   Возвращает true
385 Иначе
385   Если (FMath::IsNearlyEqual(Coordinate, 1))
387     Вызывает OffsetNode((FLoopNode&)Segment.GetSecondNode(), IntersectingSegment2D)
388     Возвращает true
392 Объявляет — double OrientedSlop = ComputeOrientedSlope(IntersectingSegment2D.Point0, Segment.GetFirstNode().Get2DPoint(EGridSpace::UniformScaled, Grid), IntersectingSegmentSlop);
393 Если (OrientedSlop >= 0)
395   Записывает в Node значение (FLoopNode*)&Segment.GetSecondNode()
396   Записывает в PreviousNode значение (FLoopNode*)&Segment.GetFirstNode()
397   Записывает в NextNode значение (FLoopNode*)&Node->GetNextNode()
399 Иначе
401   Записывает в Node значение (FLoopNode*)&Segment.GetFirstNode()
402   Записывает в PreviousNode значение (FLoopNode*)&Segment.GetSecondNode()
403   Записывает в NextNode значение (FLoopNode*)&Node->GetPreviousNode()
406 Ветка препроцессора — #ifdef DEBUG_TWO_CONSECUTIVE_INTERSECTING
407   Если (bDisplay)
409     Объявляет — F3DDebugSession _(TEXT("Intersecting Segments"));
410     Вызывает Display(EGridSpace::UniformScaled, Segment, 0, EVisuProperty::BlueCurve)
411     Вызывает Display(EGridSpace::UniformScaled, *Node, *NextNode, 0, EVisuProperty::BlueCurve)
412     Вызывает Display(EGridSpace::UniformScaled, IntersectingSegment, 0, EVisuProperty::RedCurve)
413     Вызывает Display(EGridSpace::UniformScaled, *Node, 0, EVisuProperty::RedPoint)
414     Вызывает Wait(false)
418 Объявляет — TSegment<FVector2d> NextSegment2D(Node->Get2DPoint(EGridSpace::UniformScaled, Grid), NextNode->Get2DPoint(EGridSpace::UniformScaled, Grid));
419 Если (!FastIntersectSegments2D(NextSegment2D, IntersectingSegment2D))
421   Возвращает false
424 Объявляет — TSegment<FVector2d> PreviousSegment2D(Node->Get2DPoint(EGridSpace::UniformScaled, Grid), PreviousNode->Get2DPoint(EGridSpace::UniformScaled, Grid));
426 Объявляет — FVector2d Intersection1 = FindIntersectionOfSegments2D(PreviousSegment2D, IntersectingSegment2D);
427 Объявляет — FVector2d Intersection2 = FindIntersectionOfSegments2D(NextSegment2D, IntersectingSegment2D);
429 Объявляет — double Coordinate;
430 Объявляет — FVector2d ProjectedPoint = ProjectPointOnSegment<FVector2d>(Node->Get2DPoint(EGridSpace::UniformScaled, Grid), Intersection1, Intersection2, Coordinate);
432 Ветка препроцессора — #ifdef DEBUG_TWO_CONSECUTIVE_INTERSECTING
433   Если (bDisplay)
435     Объявляет — F3DDebugSession _(TEXT("ProjectedPoint"));
436     Вызывает DisplayPoint(ProjectedPoint, EVisuProperty::RedPoint)
440 Объявляет — FVector2d SegmentTangent = IntersectingSegment2D.Point1 - IntersectingSegment2D.Point0;
441 Вызывает SegmentTangent.Normalize()
442 Объявляет — FVector2d MoveDirection = FVector2d(-SegmentTangent.Y, SegmentTangent.X);
444 Обновляет MoveDirection операцией *= с GeometricTolerance
446 Объявляет — FVector2d NewCoordinate = ProjectedPoint + MoveDirection;
448 Ветка препроцессора — #ifdef DEBUG_TWO_CONSECUTIVE_INTERSECTING
449   Если (bDisplay)
451     Объявляет — F3DDebugSession _(TEXT("NewCoordinate"));
452     Вызывает DisplayPoint(NewCoordinate, EVisuProperty::BluePoint)
456 Если ((PreviousNode->Get2DPoint(EGridSpace::UniformScaled, Grid).SquareDistance(NewCoordinate) < SquareGeometricTolerance2) || (NextNode->Get2DPoint(EGridSpace::UniformScaled, Grid).SquareDistance(NewCoordinate) < SquareGeometricTolerance2))
459   Вызывает RemoveNodeOfLoop(*Node)
461 Иначе
463   Вызывает Node->Set2DPoint(EGridSpace::UniformScaled, Grid, NewCoordinate)
464   Объявляет — FIsoSegment* NextSegment = Node->GetSegmentConnectedTo(NextNode);
465   Вызывает LoopSegmentsIntersectionTool.Update(&Segment)
466   Вызывает LoopSegmentsIntersectionTool.Update(NextSegment)
468   Ветка препроцессора — #ifdef DEBUG_TWO_CONSECUTIVE_INTERSECTING
469     Если (bDisplay)
471       Объявляет — F3DDebugSession _(TEXT("New position"));
472       Вызывает DisplayPoint(Intersection1, EVisuProperty::RedPoint)
473       Вызывает DisplayPoint(Intersection2, EVisuProperty::RedPoint)
474       Вызывает Display(EGridSpace::UniformScaled, *Node, EVisuProperty::RedPoint)
475       Вызывает Display(EGridSpace::UniformScaled, Segment, 0, EVisuProperty::GreenCurve/*, true*/)
476       Вызывает Display(EGridSpace::UniformScaled, *Node, *NextNode, 0, EVisuProperty::GreenCurve/*, true*/)
477       Вызывает Wait(false)
482 Возвращает true
```

<a id="sym-1274846"></a>

## CADKernel::FIsoTriangulator::FixIntersectionBetweenLoops

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulatorRemoveIntersection.cpp, строка 486 · function

```
void CADKernel::FIsoTriangulator::FixIntersectionBetweenLoops()
```

AST · строки 486–624

```
488 Объявляет — const double MaxGap = Grid.GetMinElementSize();
490 Вызывает ensureCADKernel(2 < LoopSegments.Num())
492 Ветка препроцессора — #ifdef DEBUG_FIND_LOOP_INTERSECTION_AND_FIX_IT
493   Объявляет — int32 Iteration = 0;
494   Объявляет — F3DDebugSession _(bDisplay, TEXT("FixIntersectionBetweenLoops"));
497 Объявляет — TSet<uint32> IntersectionAlreadyProceed;
499 Вызывает LoopSegmentsIntersectionTool.Empty(LoopSegments.Num())
500 Объявляет — int32 Index = 0;
501 Цикл — for (; Index < LoopSegments.Num(); ++Index)
503   Если (((FLoopNode&)LoopSegments[Index]->GetFirstNode()).GetLoopIndex() != 0)
505     Выходит из ближайшего цикла или switch — break;
507   Вызывает LoopSegmentsIntersectionTool.AddSegment(*LoopSegments[Index])
510 Цикл — for (; Index < LoopSegments.Num(); )
512   Вызывает ensureCADKernel(LoopSegments[Index])
514   Объявляет — FIsoSegment& Segment = *LoopSegments[Index];
515   Вызывает ensureCADKernel(!Segment.IsDelete())
517   Ветка препроцессора — #ifdef DEBUG_FIND_LOOP_INTERSECTION_AND_FIX_IT
518     Если (bDisplay)
520       Вызывает LoopSegmentsIntersectionTool.Display(TEXT("IntersectionTool"))
521       Объявляет — F3DDebugSession _(*FString::Printf(TEXT("Segment to proceed %d %d"), Index, Iteration++));
522       Вызывает Display(EGridSpace::UniformScaled, Segment, 0, EVisuProperty::BlueCurve/*, true*/)
526   Если (const FIsoSegment* IntersectingSegment = LoopSegmentsIntersectionTool.DoesIntersect(Segment))
528     Ветка препроцессора — #ifdef DEBUG_FIND_LOOP_INTERSECTION_AND_FIX_IT
529       Если (bDisplay)
531         Вызывает LoopSegmentsIntersectionTool.Display(TEXT("IntersectionTool"))
533         Объявляет — F3DDebugSession _(*FString::Printf(TEXT("Segment to proceed %d %d"), Index, Iteration++));
534         Вызывает Display(EGridSpace::UniformScaled, Segment, 0, EVisuProperty::BlueCurve/*, true*/)
537         Объявляет — F3DDebugSession _(TEXT("Intersecting Segments"));
538         Вызывает Display(EGridSpace::UniformScaled, *IntersectingSegment, 0, EVisuProperty::RedCurve/*, true*/)
540         Вызывает Wait(true)
544     Объявляет — uint32 IntersectionHash = GetTypeHash(*IntersectingSegment, Segment);
545     Объявляет — bool bNotProceed = !IntersectionAlreadyProceed.Find(IntersectionHash);
546     Вызывает IntersectionAlreadyProceed.Add(IntersectionHash)
548     Объявляет — bool bIsFixed = true;
549     Объявляет — bool bIsSameLoop = ((FLoopNode&)Segment.GetFirstNode()).GetLoopIndex() == ((FLoopNode&)IntersectingSegment->GetFirstNode()).GetLoopIndex();
552     Если (bNotProceed)
554       Если (!TryToRemoveIntersectionOfTwoConsecutiveIntersectingSegments(*IntersectingSegment, Segment))
556         Если (!TryToRemoveIntersectionOfTwoConsecutiveIntersectingSegments(Segment, const_cast<FIsoSegment&>(*IntersectingSegment)))
558           Если (bIsSameLoop)
561             Записывает в bIsFixed значение TryToRemoveSelfIntersectionByMovingTheClosedOusidePoint(*IntersectingSegment, Segment)
563           Иначе
565             Вызывает RemoveIntersectionByMovingOutsideSegmentNodeInside(*IntersectingSegment, Segment)
570       Если (bIsFixed)
573         Если (Index > 1)
575           Вызывает LoopSegmentsIntersectionTool.RemoveLast()
579     Иначе
579       Если (bIsSameLoop)
581         Записывает в bIsFixed значение TryToRemoveIntersectionBySwappingSegments(const_cast<FIsoSegment&>(*IntersectingSegment), Segment)
582         Если (!bIsFixed)
584           Вызывает ensureCADKernel(false)
587       Иначе
590         Вызывает ensureCADKernel(false)
591         Вызывает LoopSegmentsIntersectionTool.AddSegment(Segment)
594     Ветка препроцессора — #ifdef DEBUG_FIND_LOOP_INTERSECTION_AND_FIX_IT
595       Если (false)
597         Вызывает DisplayLoops(TEXT("After fix"))
598         Вызывает Wait(false)
602   Иначе
604     Вызывает LoopSegmentsIntersectionTool.AddSegment(Segment)
607   Если (!Segment.IsDelete())
609     Вызывает RemovePickOfLoop(Segment)
612   Записывает в Index значение LoopSegmentsIntersectionTool.Count()
615 Ветка препроцессора — #ifdef DEBUG_FIND_LOOP_INTERSECTION_AND_FIX_IT
616   Если (bDisplay)
618     Вызывает DisplayLoops(TEXT("After fix"))
619     Вызывает Wait(false)
623 Вызывает LoopSegmentsIntersectionTool.Sort()
```

<a id="sym-1274847"></a>

## CADKernel::FIsoTriangulator::RemovePickOfLoop

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/IsoTriangulatorRemoveIntersection.cpp, строка 629 · function

```
void CADKernel::FIsoTriangulator::RemovePickOfLoop(FIsoSegment & Segment)
```

AST · строки 629–690

```
631 Если (Segment.GetType() != ESegmentType::Loop)
633   Завершает вызов без значения
636 Объявляет — FLoopNode* Node0 = &(FLoopNode&)Segment.GetFirstNode();
637 Объявляет — FLoopNode* Node1 = &(FLoopNode&)Segment.GetSecondNode();
638 Объявляет — FLoopNode* PreviousNode = &Node0->GetPreviousNode();
639 Объявляет — FLoopNode* NextNode = &Node1->GetNextNode();
641 Объявляет — const FVector2d* PreviousPoint = &PreviousNode->Get2DPoint(EGridSpace::UniformScaled, Grid);
642 Объявляет — const FVector2d* Point0 = &Node0->Get2DPoint(EGridSpace::UniformScaled, Grid);
643 Объявляет — const FVector2d* Point1 = &Node1->Get2DPoint(EGridSpace::UniformScaled, Grid);
644 Объявляет — const FVector2d* NextPoint = &NextNode->Get2DPoint(EGridSpace::UniformScaled, Grid);
646 Объявляет — bool bNodeRemoved = true;
647 Объявляет — bool bPickRemoved = false;
648 Цикл с условием — while (LoopSegments.Num() >= 3)
650   Если (CheckAndRemovePick(*PreviousPoint, *Point0, *Point1, *Node0))
652     Если (PreviousNode->IsDelete())
654       Вызывает Wait()
657     Записывает в Point0 значение PreviousPoint
658     Записывает в Node0 значение PreviousNode
659     Записывает в PreviousNode значение &Node0->GetPreviousNode()
660     Записывает в PreviousPoint значение &PreviousNode->Get2DPoint(EGridSpace::UniformScaled, Grid)
661     Записывает в bPickRemoved значение true
662     Переходит к следующей итерации — continue;
665   Если (CheckAndRemovePick(*Point0, *Point1, *NextPoint, *Node1))
667     Если (NextNode->IsDelete())
669       Вызывает Wait()
672     Записывает в Point1 значение NextPoint
673     Записывает в Node1 значение NextNode
674     Записывает в NextNode значение &Node1->GetNextNode()
675     Записывает в NextPoint значение &NextNode->Get2DPoint(EGridSpace::UniformScaled, Grid)
676     Записывает в bPickRemoved значение true
677     Переходит к следующей итерации — continue;
680   Выходит из ближайшего цикла или switch — break;
683 Ветка препроцессора — #ifdef DEBUG_REMOVE_PICK_OF_LOOP
684   Если (bDisplay && bPickRemoved)
686     Вызывает DisplayLoops(TEXT("After pick removed"))
687     Вызывает Wait(false)
```

<a id="sym-1274848"></a>

## UE::CADKernel::FMesherTools::ComputeFinalCuttingPointsWithPreferredCuttingPoints

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/MesherTools.cpp, строка 11 · function

```
void UE::CADKernel::FMesherTools::ComputeFinalCuttingPointsWithPreferredCuttingPoints(const TArray<double> & CrossingUs,TArray<double> DeltaUs,const TArray<FCuttingPoint> & PreferredCuttingPoints,const FLinearBoundary & Boundary,TArray<double> & OutCuttingPoints)
```

AST · строки 11–193

```
15 Объявляет — double DeltaUMin = HUGE_VALUE;
16 Перебор — for (const double& Delta : DeltaUs)
18   Если (Delta < DeltaUMin)
20     Записывает в DeltaUMin значение Delta
23 Объявляет — int32 NodeNum = 5 + (int32)(Boundary.Length() / DeltaUMin);
24 Вызывает OutCuttingPoints.Reserve(NodeNum)
27 Объявляет — int32 StartCrossingIndex = 0;
28 Цикл с условием — while (CrossingUs[StartCrossingIndex + 1] <= Boundary.Min)
30   Операция — ++StartCrossingIndex
31 Операция — ;
34 Объявляет — int32 CrossingIndex = StartCrossingIndex;
35 Объявляет — double LastStep = Boundary.Min;
36 Объявляет — double TravelTime = 0;
37 Тело цикла — do
39   Объявляет — double NextStep = FMath::Min(CrossingUs[CrossingIndex + 1], Boundary.Max);
40   Обновляет TravelTime операцией += с (NextStep - LastStep) / DeltaUs[CrossingIndex]
41   Операция — CrossingIndex++
42   Записывает в LastStep значение NextStep
37 Условие продолжения — (LastStep + DOUBLE_SMALL_NUMBER < Boundary.Max)
47 Объявляет — double CorrectedFinalTravelTime = FMath::Max((double)(FMath::CeilToInt32(TravelTime)), 1.);
51 Объявляет — double CorrectiveFactor = TravelTime / CorrectedFinalTravelTime;
52 Перебор — for (double& DeltaU : DeltaUs)
54   Обновляет DeltaU операцией *= с CorrectiveFactor
58 Объявляет — TArray<double> TravelTimeOfNeighborsU;
59 Вызывает TravelTimeOfNeighborsU.Reserve(PreferredCuttingPoints.Num() + 1)
60 Вызывает TravelTimeOfNeighborsU.SetNum(PreferredCuttingPoints.Num())
64 Записывает в LastStep значение Boundary.Min
65 Записывает в TravelTime значение 0
66 Объявляет — int32 UIndex = StartCrossingIndex;
67 Цикл — for (int32 NeighbourIndex = 0; NeighbourIndex < PreferredCuttingPoints.Num(); ++NeighbourIndex)
69   Цикл — for (; UIndex < DeltaUs.Num(); ++UIndex)
71     Объявляет — const double DeltaU = DeltaUs[UIndex];
72     Объявляет — const double PreferredCuttingPoint = PreferredCuttingPoints[NeighbourIndex].Coordinate;
74     Если (PreferredCuttingPoint - DOUBLE_SMALL_NUMBER > CrossingUs[UIndex + 1])
76       Обновляет TravelTime операцией += с (CrossingUs[UIndex + 1] - LastStep) / DeltaU
77       Записывает в LastStep значение CrossingUs[UIndex + 1]
78       Переходит к следующей итерации — continue;
81     Если (CrossingUs[UIndex] - DOUBLE_SMALL_NUMBER < PreferredCuttingPoint && PreferredCuttingPoint < CrossingUs[UIndex + 1] + DOUBLE_SMALL_NUMBER)
83       Объявляет — const double DeltaTravelTime = (PreferredCuttingPoint - LastStep) / DeltaU;
84       Записывает в TravelTimeOfNeighborsU[NeighbourIndex] значение TravelTime + DeltaTravelTime
86     Выходит из ближайшего цикла или switch — break;
91 Объявляет — int32 NeighbourIndex = 0;
92 Цикл — for (; NeighbourIndex < TravelTimeOfNeighborsU.Num(); ++NeighbourIndex)
94   Если (TravelTimeOfNeighborsU[NeighbourIndex] > CorrectedFinalTravelTime - 0.45)
96     Выходит из ближайшего цикла или switch — break;
100 Если (NeighbourIndex == TravelTimeOfNeighborsU.Num())
102   Вызывает TravelTimeOfNeighborsU.Add(CorrectedFinalTravelTime)
104 Иначе
106   Записывает в TravelTimeOfNeighborsU[NeighbourIndex] значение CorrectedFinalTravelTime
107   Вызывает TravelTimeOfNeighborsU.SetNum(NeighbourIndex + 1)
112 Объявляет — int32 NeighbourIndex = 0;
114 Объявляет — double TargetTime = 0.;
115 Объявляет — double TimeDelta = CorrectedFinalTravelTime;
117 Объявляет — TFunction<void(double&, double&)> IncreaseTargetTimeAccordingToNeighbors = [&](double& TargetTime, double& TimeDelta) { if (NeighbourIndex < TravelTimeOfNeighborsU.Num() && TargetTime + TimeDelta + DOUBLE_SMALL_NUMBER > TravelTimeOfNeighborsU[NeighbourIndex]) { TimeDelta = CorrectedFinalTravelTime - TargetTime; for (; NeighbourIndex < TravelTimeOfNeighborsU.Num(); ++NeighbourIndex) { double BestGap = TravelTimeOfNeighborsU[NeighbourIndex] - TargetTime; if (BestGap < 0.45) { continue; } int32 BestIndex = NeighbourIndex; if (BestGap < 1) { BestGap = FMath::Abs(1 - BestGap); for (int32 Index = NeighbourIndex + 1; Index < TravelTimeOfNeighborsU.Num(); ++Index) { double Gap = FMath::Abs(1 - TravelTimeOfNeighborsU[Index] + TargetTime); if (Gap < BestGap) { BestGap = Gap; BestIndex = Index; } else { break; } } } NeighbourIndex = BestIndex; TimeDelta = TravelTimeOfNeighborsU[NeighbourIndex] - TargetTime; int32 StepNum = FMath::Max((int32)(TimeDelta + 0.5), 1); TimeDelta /= StepNum; break; } } TargetTime += TimeDelta; };
161 Записывает в LastStep значение Boundary.Min
162 Записывает в TravelTime значение 0
163 Вызывает OutCuttingPoints.Add(Boundary.Min)
165 Вызывает IncreaseTargetTimeAccordingToNeighbors(TargetTime, TimeDelta)
166 Цикл — for (CrossingIndex = StartCrossingIndex; CrossingIndex < DeltaUs.Num();)
168   Объявляет — double& DeltaU = DeltaUs[CrossingIndex];
169   Объявляет — double DeltaTravelTime = (CrossingUs[CrossingIndex + 1] - LastStep) / DeltaU;
170   Объявляет — double MaxTravelTime = TravelTime + DeltaTravelTime;
171   Цикл с условием — while (TimeDelta > DOUBLE_SMALL_NUMBER && MaxTravelTime > TargetTime - DOUBLE_SMALL_NUMBER)
173     Записывает в DeltaTravelTime значение TargetTime - TravelTime
174     Обновляет LastStep операцией += с DeltaU * DeltaTravelTime
175     Вызывает OutCuttingPoints.Add(LastStep)
176     Записывает в TravelTime значение TargetTime
178     Вызывает IncreaseTargetTimeAccordingToNeighbors(TargetTime, TimeDelta)
181   Если (OutCuttingPoints.Last() + DOUBLE_SMALL_NUMBER > Boundary.GetMax())
183     Выходит из ближайшего цикла или switch — break;
186   Операция — CrossingIndex++
187   Записывает в LastStep значение CrossingUs[CrossingIndex]
188   Записывает в TravelTime значение MaxTravelTime
192 Записывает в OutCuttingPoints.Last() значение Boundary.GetMax()
```

<a id="sym-1274849"></a>

## UE::CADKernel::FMesherTools::ComputeFinalCuttingPointsWithPreferredCuttingPoints::__anon03de661a0102

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/MesherTools.cpp, строка 118 · function

```
UE::CADKernel::FMesherTools::ComputeFinalCuttingPointsWithPreferredCuttingPoints::__anon03de661a0102(double& TargetTime, double& TimeDelta)
```

Лямбда AST · строки 118–157

```
117 Захват лямбды — [&]
119 Если (NeighbourIndex < TravelTimeOfNeighborsU.Num() && TargetTime + TimeDelta + DOUBLE_SMALL_NUMBER > TravelTimeOfNeighborsU[NeighbourIndex])
121   Записывает в TimeDelta значение CorrectedFinalTravelTime - TargetTime
122   Цикл — for (; NeighbourIndex < TravelTimeOfNeighborsU.Num(); ++NeighbourIndex)
124     Объявляет — double BestGap = TravelTimeOfNeighborsU[NeighbourIndex] - TargetTime;
125     Если (BestGap < 0.45)
127       Переходит к следующей итерации — continue;
130     Объявляет — int32 BestIndex = NeighbourIndex;
131     Если (BestGap < 1)
133       Записывает в BestGap значение FMath::Abs(1 - BestGap)
134       Цикл — for (int32 Index = NeighbourIndex + 1; Index < TravelTimeOfNeighborsU.Num(); ++Index)
136         Объявляет — double Gap = FMath::Abs(1 - TravelTimeOfNeighborsU[Index] + TargetTime);
137         Если (Gap < BestGap)
139           Записывает в BestGap значение Gap
140           Записывает в BestIndex значение Index
142         Иначе
144           Выходит из ближайшего цикла или switch — break;
148     Записывает в NeighbourIndex значение BestIndex
149     Записывает в TimeDelta значение TravelTimeOfNeighborsU[NeighbourIndex] - TargetTime
150     Объявляет — int32 StepNum = FMath::Max((int32)(TimeDelta + 0.5), 1);
151     Обновляет TimeDelta операцией /= с StepNum
152     Выходит из ближайшего цикла или switch — break;
156 Обновляет TargetTime операцией += с TimeDelta
```

<a id="sym-1274850"></a>

## UE::CADKernel::FMesherTools::ComputeFinalCuttingPointsWithImposedCuttingPoints

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/MesherTools.cpp, строка 195 · function

```
void UE::CADKernel::FMesherTools::ComputeFinalCuttingPointsWithImposedCuttingPoints(const TArray<double> & CrossingUs,const TArray<double> & DeltaUs,const TArray<FCuttingPoint> & ImposedCuttingPoints,TArray<double> & OutCuttingPointUs)
```

AST · строки 195–300

```
198 Объявляет — TArray<double> TravelTimeByStep;
200 Объявляет — double DeltaUMin = HUGE_VALUE;
201 Перебор — for (const double& Delta : DeltaUs)
203   Если (Delta < DeltaUMin)
205     Записывает в DeltaUMin значение Delta
208 Объявляет — int32 NodeNum = 5 + (int32)((ImposedCuttingPoints.Last().Coordinate - ImposedCuttingPoints[0].Coordinate) / DeltaUMin);
209 Вызывает OutCuttingPointUs.Reserve(NodeNum)
210 Вызывает TravelTimeByStep.Reserve(NodeNum)
213 Объявляет — int32 LastCrossingIndex = 0;
214 Объявляет — int32 CrossingIndex = 0;
217 Объявляет — TFunction<void(const double, const double, double&, double&)> LapTimesUntilNextPoint = [&](const double StartU, const double EndU, double& StepCount, double& CorrectiveFactor) { CrossingIndex = LastCrossingIndex; double LastStep = StartU; double TravelTime = 0; TravelTimeByStep.Empty(); while(CrossingIndex < CrossingUs.Num() - 1) { double Step = CrossingUs[CrossingIndex + 1]; Step = FMath::Min(Step, EndU); double StepTime = (Step - LastStep) / DeltaUs[CrossingIndex]; TravelTimeByStep.Add(StepTime); TravelTime += StepTime; LastStep = Step; if (LastStep + DOUBLE_SMALL_NUMBER > EndU) { break; } CrossingIndex++; } StepCount = FMath::Max(1., ((double)((int32)(TravelTime + 0.5)))); CorrectiveFactor = TravelTime / StepCount; };
243 Объявляет — TFunction<void(const double, const double, const double)> ComputeCuttingPointUntilNextImposedPoint = [&](const double EndU, const double NbStep, const double CorrectiveFactor) { int32 CrossingIndex = LastCrossingIndex; double TravelTime = 0; double TravelLength = OutCuttingPointUs.Last(); double Step = 1; for (double StepTime : TravelTimeByStep) { double CorrectedStepTime = StepTime / CorrectiveFactor; double CorrectedDeltaU = DeltaUs[CrossingIndex] * CorrectiveFactor; while (TravelTime + CorrectedStepTime + DOUBLE_SMALL_NUMBER > Step) { double Time = Step - TravelTime; OutCuttingPointUs.Add(TravelLength + CorrectedDeltaU * Time); Step++; if (Step + DOUBLE_SMALL_NUMBER > NbStep) { OutCuttingPointUs.Add(EndU); return; } } TravelLength += CorrectedDeltaU * CorrectedStepTime; TravelTime += CorrectedStepTime; CrossingIndex++; } };
270 Вызывает OutCuttingPointUs.Add(ImposedCuttingPoints[0].Coordinate)
272 Цикл с условием — while (CrossingUs[LastCrossingIndex + 1] <= ImposedCuttingPoints[0].Coordinate)
274   Операция — ++LastCrossingIndex
275 Операция — ;
278 Объявляет — double NextStep = ImposedCuttingPoints[0].Coordinate;
279 Цикл — for (int32 Index = 1; Index < ImposedCuttingPoints.Num(); ++Index)
281   Объявляет — double StartStep = NextStep;
282   Объявляет — double StepCount = 0;
283   Объявляет — double CorrectiveFactor = 0;
284   Записывает в NextStep значение ImposedCuttingPoints[Index].Coordinate
288   Вызывает LapTimesUntilNextPoint(StartStep, NextStep, StepCount, CorrectiveFactor)
290   Если (StepCount == 1)
292     Вызывает OutCuttingPointUs.Add(NextStep)
294   Иначе
296     Вызывает ComputeCuttingPointUntilNextImposedPoint(NextStep, StepCount, CorrectiveFactor)
298   Записывает в LastCrossingIndex значение CrossingIndex
```

<a id="sym-1274851"></a>

## UE::CADKernel::FMesherTools::ComputeFinalCuttingPointsWithImposedCuttingPoints::__anon03de661a0202

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/MesherTools.cpp, строка 218 · function

```
UE::CADKernel::FMesherTools::ComputeFinalCuttingPointsWithImposedCuttingPoints::__anon03de661a0202(const double StartU, const double EndU, double& StepCount, double& CorrectiveFactor)
```

Лямбда AST · строки 218–241

```
217 Захват лямбды — [&]
219 Записывает в CrossingIndex значение LastCrossingIndex
220 Объявляет — double LastStep = StartU;
221 Объявляет — double TravelTime = 0;
223 Вызывает TravelTimeByStep.Empty()
224 Цикл с условием — while(CrossingIndex < CrossingUs.Num() - 1)
226   Объявляет — double Step = CrossingUs[CrossingIndex + 1];
227   Записывает в Step значение FMath::Min(Step, EndU)
228   Объявляет — double StepTime = (Step - LastStep) / DeltaUs[CrossingIndex];
229   Вызывает TravelTimeByStep.Add(StepTime)
230   Обновляет TravelTime операцией += с StepTime
231   Записывает в LastStep значение Step
232   Если (LastStep + DOUBLE_SMALL_NUMBER > EndU)
234     Выходит из ближайшего цикла или switch — break;
236   Операция — CrossingIndex++
239 Записывает в StepCount значение FMath::Max(1., ((double)((int32)(TravelTime + 0.5))))
240 Записывает в CorrectiveFactor значение TravelTime / StepCount
```

<a id="sym-1274852"></a>

## UE::CADKernel::FMesherTools::ComputeFinalCuttingPointsWithImposedCuttingPoints::__anon03de661a0302

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/MesherTools.cpp, строка 244 · function

```
UE::CADKernel::FMesherTools::ComputeFinalCuttingPointsWithImposedCuttingPoints::__anon03de661a0302(const double EndU, const double NbStep, const double CorrectiveFactor)
```

Лямбда AST · строки 244–268

```
243 Захват лямбды — [&]
245 Объявляет — int32 CrossingIndex = LastCrossingIndex;
246 Объявляет — double TravelTime = 0;
247 Объявляет — double TravelLength = OutCuttingPointUs.Last();
248 Объявляет — double Step = 1;
249 Перебор — for (double StepTime : TravelTimeByStep)
251   Объявляет — double CorrectedStepTime = StepTime / CorrectiveFactor;
252   Объявляет — double CorrectedDeltaU = DeltaUs[CrossingIndex] * CorrectiveFactor;
253   Цикл с условием — while (TravelTime + CorrectedStepTime + DOUBLE_SMALL_NUMBER > Step)
255     Объявляет — double Time = Step - TravelTime;
256     Вызывает OutCuttingPointUs.Add(TravelLength + CorrectedDeltaU * Time)
257     Операция — Step++
258     Если (Step + DOUBLE_SMALL_NUMBER > NbStep)
260       Вызывает OutCuttingPointUs.Add(EndU)
261       Завершает вызов без значения
264   Обновляет TravelLength операцией += с CorrectedDeltaU * CorrectedStepTime
265   Обновляет TravelTime операцией += с CorrectedStepTime
266   Операция — CrossingIndex++
```

<a id="sym-1274853"></a>

## UE::CADKernel::FMesherTools::FillImposedIsoCuttingPoints

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/MesherTools.cpp, строка 302 · function

```
void UE::CADKernel::FMesherTools::FillImposedIsoCuttingPoints(TArray<double> & UEdgeSetOfIntersectionWithIso,ECoordinateType CoordinateType,double EdgeToleranceGeo,const FTopologicalEdge & Edge,TArray<FCuttingPoint> & OutImposedIsoVertexSet)
```

AST · строки 302–372

```
304 Объявляет — FLinearBoundary EdgeBoundary = Edge.GetBoundary();
306 Объявляет — int32 StartIndex = OutImposedIsoVertexSet.Num();
307 Вызывает Algo::Sort(UEdgeSetOfIntersectionWithIso)
308 Объявляет — double PreviousU = -HUGE_VALUE;
309 Перебор — for (double InterU : UEdgeSetOfIntersectionWithIso)
312   Если ((InterU - EdgeToleranceGeo) < EdgeBoundary.GetMin() || (InterU + EdgeToleranceGeo) > EdgeBoundary.GetMax())
314     Переходит к следующей итерации — continue;
318   Перебор — for (FLinearBoundary ThinZone : Edge.GetThinZoneBounds())
320     Если (ThinZone.Contains(InterU))
322       Переходит к следующей итерации — continue;
327   Если (InterU - PreviousU < EdgeToleranceGeo)
329     Переходит к следующей итерации — continue;
332   Вызывает OutImposedIsoVertexSet.Emplace(InterU, CoordinateType)
333   Записывает в PreviousU значение InterU
337 Объявляет — const int32 NewCoordinateCount = OutImposedIsoVertexSet.Num() - StartIndex;
338 Если (NewCoordinateCount > 0)
340   Если (NewCoordinateCount == 1)
342     Объявляет — int32 CuttingPointIndex = 0;
343     Цикл с условием — while (CuttingPointIndex < Edge.GetCrossingPointUs().Num() && Edge.GetCrossingPointUs()[CuttingPointIndex] + DOUBLE_SMALL_NUMBER <= OutImposedIsoVertexSet[StartIndex].Coordinate)
345       Операция — ++CuttingPointIndex
346     Операция — ;
347     Если (CuttingPointIndex > 0)
349       Операция — --CuttingPointIndex
352     Если (Edge.GetDeltaUMaxs().IsValidIndex(CuttingPointIndex))
354       Записывает в OutImposedIsoVertexSet[StartIndex].IsoDeltaU значение Edge.GetDeltaUMaxs()[CuttingPointIndex] * AQuarter
356     Иначе
358       Вызывает OutImposedIsoVertexSet.SetNum(StartIndex, EAllowShrinking::No)
361   Иначе
363     Объявляет — int32 Index = StartIndex + 1;
364     Записывает в OutImposedIsoVertexSet[StartIndex].IsoDeltaU значение (OutImposedIsoVertexSet[StartIndex + 1].Coordinate - OutImposedIsoVertexSet[StartIndex].Coordinate) * AQuarter
365     Цикл — for (; Index < OutImposedIsoVertexSet.Num() - 1; ++Index)
367       Записывает в OutImposedIsoVertexSet[Index].IsoDeltaU значение (OutImposedIsoVertexSet[Index + 1].Coordinate - OutImposedIsoVertexSet[Index - 1].Coordinate) * AEighth
369     Записывает в OutImposedIsoVertexSet[Index].IsoDeltaU значение (OutImposedIsoVertexSet[Index].Coordinate - OutImposedIsoVertexSet[Index - 1].Coordinate) * AQuarter
```

<a id="sym-1274854"></a>

## UE::CADKernel::FMesherTools::ComputeFinalCuttingPointsWithPreferredCuttingPoints

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/MesherTools.h, строка 34 · prototype

```
void UE::CADKernel::FMesherTools::ComputeFinalCuttingPointsWithPreferredCuttingPoints(const TArray<double> & CrossingUs,TArray<double> DeltaUs,const TArray<FCuttingPoint> & PreferredCuttingPoints,const FLinearBoundary & Boundary,TArray<double> & OutCuttingPoints)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274848)

Комментарий исходника

```
The purpose of this method is to compute the cutting of a face or an edge by preferring as soon as possible the suggested cuttings.
In input a set of coordinate (CrossingUs) and the DeltaU between each coordinate (DeltaUs) which makes it possible to respect the mesh criteria.

By analogy with a travel:
- the target time between each cutting points is one
- the speed of the travel at a point p(u) is DeltaUs(u)

Step 1: Compute the number of mesh nodes i.e. compute the time of the travel between Boundary.Min and Boundary.Max with the initial speeds DeltaUs
Step 2: Define the number of step (each step lasts one) as it must be an integer bigger than 1
Step 3: Adjust the speeds than the travel respect the count of step
Step 4: Define the steps (if a preferred step is near the next step, the preferred step is used)

Mandatory: PreferredCuttingPoints.Last() == UMax,
```

<a id="sym-1274855"></a>

## UE::CADKernel::FMesherTools::ComputeFinalCuttingPointsWithImposedCuttingPoints

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/MesherTools.h, строка 51 · prototype

```
void UE::CADKernel::FMesherTools::ComputeFinalCuttingPointsWithImposedCuttingPoints(const TArray<double> & CrossingUs,const TArray<double> & DeltaUs,const TArray<FCuttingPoint> & ImposedCuttingPoints,TArray<double> & OutCuttingPoints)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274850)

Комментарий исходника

```
The purpose of this method is to compute the cutting of a face or an edge by using the imposed cuttings.
In input a set of coordinate (CrossingUs) and the DeltaU between each coordinate (DeltaUs) which makes it possible to respect the mesh criteria.

By analogy with a travel:
- the target time between each cutting points is one
- the speed of the travel at a point p(u) is DeltaUs(u)

Between each imposed cutting points
Step 1: Define the number of step (each step lasts one) as it must be an integer bigger than 1
Step 2: Adjust the speeds than the travel respect the count of step
Step 3: Compute the steps until the next imposed point

Mandatory: ImposedCuttingPoints[0] == UMin && ImposedCuttingPoints.Last() == UMax,
```

<a id="sym-1274856"></a>

## UE::CADKernel::FMesherTools::FillCuttingPointCoordinates

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/MesherTools.h, строка 56 · function

```
void UE::CADKernel::FMesherTools::FillCuttingPointCoordinates(const FLinearBoundary & Boundary,int32 PointCount,TArray<double> & OutCuttingPointCoordinates)
```

AST · строки 56–67

```
58 Операция — PointCount--
59 Вызывает ensureCADKernel(PointCount > 0)
60 Объявляет — double Delta = Boundary.Length() / PointCount;
61 Вызывает OutCuttingPointCoordinates.Empty(PointCount)
62 Вызывает OutCuttingPointCoordinates.Add(Boundary.GetMin())
63 Цикл — for (int32 Index = 0; Index < PointCount; ++Index)
65   Вызывает OutCuttingPointCoordinates.Add(OutCuttingPointCoordinates.Last() + Delta)
```

<a id="sym-1274857"></a>

## UE::CADKernel::FMesherTools::FillImposedIsoCuttingPoints

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/MesherTools.h, строка 69 · prototype

```
void UE::CADKernel::FMesherTools::FillImposedIsoCuttingPoints(TArray<double> & UEdgeSetOfIntersectionWithIso,ECoordinateType CoordinateType,double EdgeToleranceGeo,const FTopologicalEdge & Edge,TArray<FCuttingPoint> & OutImposedIsoVertexSet)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274853)

<a id="sym-1274858"></a>

## UE::CADKernel::FParametricFaceMesher::FParametricFaceMesher

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/ParametricFaceMesher.cpp, строка 33 · function

```
UE::CADKernel::FParametricFaceMesher::FParametricFaceMesher(FTopologicalFace & InFace,FModelMesh & InMeshModel,const FMeshingTolerances & InTolerances,bool bActivateThinZoneMeshing)
```

AST · строки 33–42

```
34 Инициализирует — : Face(InFace) , MeshModel(InMeshModel) , Tolerances(InTolerances) #if CADKERNEL_THINZONE , bThinZoneMeshing(bActivateThinZoneMeshing) #endif , Grid(Face, MeshModel)
41 Пустое тело функции.
```

<a id="sym-1274859"></a>

## UE::CADKernel::FParametricFaceMesher::Mesh

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/ParametricFaceMesher.cpp, строка 44 · function

```
void UE::CADKernel::FParametricFaceMesher::Mesh()
```

AST с фрагментами · строки 44–82

```
46 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UE::CADKernel::FParametricFaceMesher::GenerateCloud) Face.GetOrCreateMesh(MeshModel)
50 Если (Face.IsNotMeshable())
52   Завершает вызов без значения
55 Вызывает MeshVerticesOfFace(Face)
57 Если (!GenerateCloud() || Grid.IsDegenerated())
59   Вызывает UE_LOGF(LogCADKernelBase, Warning, "The meshing of the surface %d failed due to a degenerated grid\n", Face.GetId())
61   Вызывает Face.IsDegenerated()
62   Вызывает Face.SetMeshedMarker()
63   Завершает вызов без значения
66 Если (!MeshPlanarFace())
68   Объявляет — FFaceMesh& SurfaceMesh = Face.GetOrCreateMesh(MeshModel);
69   Объявляет — FIsoTriangulator IsoTrianguler(Grid, SurfaceMesh, Tolerances);
71   Если (IsoTrianguler.Triangulate())
73     Если (Face.IsBackOriented())
75       Вызывает SurfaceMesh.InverseOrientation()
77     Вызывает MeshModel.AddMesh(SurfaceMesh)
81 Вызывает Face.SetMeshedMarker()
```

<a id="sym-1274860"></a>

## UE::CADKernel::FParametricFaceMesher::GenerateCloud

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/ParametricFaceMesher.cpp, строка 84 · function

```
bool UE::CADKernel::FParametricFaceMesher::GenerateCloud()
```

AST с фрагментами · строки 84–107

```
86 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UE::CADKernel::FParametricFaceMesher::GenerateCloud) Grid.DefineCuttingParameters()
89 Если (!Grid.GeneratePointCloud())
91   Возвращает false
94 Если (bThinZoneMeshing)
96   Если (Grid.GetFace().HasThinZone())
98     Вызывает MeshThinZones()
102 Вызывает MeshFaceLoops()
104 Вызывает Grid.ProcessPointCloud()
106 Возвращает true
```

<a id="sym-1274861"></a>

## UE::CADKernel::FParametricFaceMesher::MeshThinZones

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/ParametricFaceMesher.cpp, строка 109 · function

```
void UE::CADKernel::FParametricFaceMesher::MeshThinZones(TArray<FTopologicalEdge * > & EdgesToMesh,const bool bFinalMeshing)
```

AST · строки 109–159

```
111 Вложенное определение — TRACE_CPUPROFILER_EVENT_SCOPE(UE::CADKernel::FParametricFaceMesher::MeshThinZones)
149 Перебор — for (FTopologicalEdge* Edge : EdgesToMesh)
151   Если (Edge->IsMeshed())
153     Переходит к следующей итерации — continue;
156   Вызывает Mesh(*Edge, bFinalMeshing)
```

<a id="sym-1274862"></a>

## UE::CADKernel::ThinZoneMesherTools::ResetMarkers

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/ParametricFaceMesher.cpp, строка 163 · function

```
void UE::CADKernel::ThinZoneMesherTools::ResetMarkers(TArray<FTopologicalEdge * > & EdgesWithThinZones,TArray<FThinZone2D> & ThinZones)
```

AST · строки 163–176

```
165 Перебор — for (FTopologicalEdge* Edge : EdgesWithThinZones)
167   Вызывает Edge->ResetMarkers()
170 Перебор — for (FThinZone2D& Zone : ThinZones)
172   Вызывает Zone.ResetMarkers()
173   Вызывает Zone.GetFirstSide().ResetMarkers()
174   Вызывает Zone.GetSecondSide().ResetMarkers()
```

<a id="sym-1274863"></a>

## UE::CADKernel::FParametricFaceMesher::SortThinZoneSides

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/ParametricFaceMesher.cpp, строка 179 · function

```
void UE::CADKernel::FParametricFaceMesher::SortThinZoneSides(TArray<FThinZone2D * > & ThinZones)
```

AST с фрагментами · строки 179–269

```
181 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UE::CADKernel::FGrid::DefineCuttingParameters) Face.ResetMarkersRecursively()
184 Объявляет — int32 EdgeCount = Face.EdgeCount();
185 Вызывает ZoneAEdges.Reserve(EdgeCount)
186 Вызывает ZoneBEdges.Reserve(EdgeCount)
188 Вызывает WaitingThinZones.Reserve(ThinZones.Num())
190 Объявляет — TFunction<void(FThinZone2D*)> AddToWaitingList = [&WaitingList = WaitingThinZones](FThinZone2D* Zone) { Zone->SetWaitingMarker(); WaitingList.Add(Zone); };
196 Объявляет — TFunction<void(FThinZone2D*)> SetAndGet = [&WaitingList = WaitingThinZones, &ZoneA = ZoneAEdges, &ZoneB = ZoneBEdges](FThinZone2D* Zone) { Zone->SetEdgesZoneSide(); Zone->GetEdges(ZoneA, ZoneB); };
203 Объявляет — int32 Index = 1;
204 Перебор — for (FThinZone2D* Zone : ThinZones)
206   Вызывает Zone->CheckEdgesZoneSide()
209   Если (Zone->GetFirstSide().HasMarker1And2())
211     Вызывает AddToWaitingList(Zone)
212     Переходит к следующей итерации — continue;
215   Если (Zone->GetSecondSide().HasMarker1And2())
217     Вызывает AddToWaitingList(Zone)
218     Переходит к следующей итерации — continue;
221   Если (!Zone->GetFirstSide().HasMarker1Or2() && !Zone->GetSecondSide().HasMarker1Or2())
223     Вызывает SetAndGet(Zone)
224     Переходит к следующей итерации — continue;
227   Если (Zone->GetFirstSide().HasMarker1() && !Zone->GetSecondSide().HasMarker1())
229     Вызывает SetAndGet(Zone)
230     Переходит к следующей итерации — continue;
233   Если (Zone->GetFirstSide().HasMarker1() && Zone->GetSecondSide().HasMarker1())
235     Вызывает AddToWaitingList(Zone)
236     Переходит к следующей итерации — continue;
239   Если (!Zone->GetFirstSide().HasMarker2() && !Zone->GetSecondSide().HasMarker1())
241     Вызывает SetAndGet(Zone)
242     Переходит к следующей итерации — continue;
245   Если (Zone->GetFirstSide().HasMarker2() && Zone->GetSecondSide().HasMarker2())
247     Вызывает AddToWaitingList(Zone)
248     Переходит к следующей итерации — continue;
251   Если (Zone->GetFirstSide().HasMarker2() && !Zone->GetSecondSide().HasMarker2())
253     Вызывает Zone->Swap()
254     Вызывает SetAndGet(Zone)
255     Переходит к следующей итерации — continue;
258   Если (!Zone->GetFirstSide().HasMarker1() && Zone->GetSecondSide().HasMarker1())
260     Вызывает Zone->Swap()
261     Вызывает SetAndGet(Zone)
262     Переходит к следующей итерации — continue;
265   Вызывает ensureCADKernel(false)
268 Вызывает Face.ResetMarkersRecursively()
```

<a id="sym-1274864"></a>

## UE::CADKernel::FParametricFaceMesher::SortThinZoneSides::__anonc662fb000102

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/ParametricFaceMesher.cpp, строка 191 · function

```
UE::CADKernel::FParametricFaceMesher::SortThinZoneSides::__anonc662fb000102(FThinZone2D* Zone)
```

Лямбда AST · строки 191–194

```
190 Захват лямбды — [&WaitingList = WaitingThinZones]
192 Вызывает Zone->SetWaitingMarker()
193 Вызывает WaitingList.Add(Zone)
```

<a id="sym-1274865"></a>

## UE::CADKernel::FParametricFaceMesher::SortThinZoneSides::__anonc662fb000202

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/ParametricFaceMesher.cpp, строка 197 · function

```
UE::CADKernel::FParametricFaceMesher::SortThinZoneSides::__anonc662fb000202(FThinZone2D* Zone)
```

Лямбда AST · строки 197–200

```
196 Захват лямбды — [&WaitingList = WaitingThinZones, &ZoneA = ZoneAEdges, &ZoneB = ZoneBEdges]
198 Вызывает Zone->SetEdgesZoneSide()
199 Вызывает Zone->GetEdges(ZoneA, ZoneB)
```

<a id="sym-1274866"></a>

## UE::CADKernel::FParametricFaceMesher::MeshThinZones

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/ParametricFaceMesher.cpp, строка 271 · function

```
void UE::CADKernel::FParametricFaceMesher::MeshThinZones()
```

AST · строки 271–299

```
273 Объявляет — TArray<FThinZone2D>& FaceThinZones = Face.GetThinZones();
275 Если (FaceThinZones.IsEmpty())
277   Завершает вызов без значения
280 Объявляет — TArray<FThinZone2D*> ThinZones;
281 Вызывает ThinZones.Reserve(FaceThinZones.Num())
282 Перебор — for (FThinZone2D& FaceThinZone : FaceThinZones)
284   Вызывает ThinZones.Add(&FaceThinZone)
287 Цикл с условием — while (ThinZones.Num())
289   Объявляет — int32 WaitingThinZoneCount = ThinZones.Num();
291   Вызывает MeshThinZones(ThinZones)
293   Если (WaitingThinZoneCount == WaitingThinZones.Num())
295     Выходит из ближайшего цикла или switch — break;
297   Записывает в ThinZones значение MoveTemp(WaitingThinZones)
```

<a id="sym-1274867"></a>

## UE::CADKernel::FParametricFaceMesher::MeshThinZones

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/ParametricFaceMesher.cpp, строка 302 · function

```
void UE::CADKernel::FParametricFaceMesher::MeshThinZones(TArray<FThinZone2D * > & ThinZones)
```

AST с фрагментами · строки 302–343

```
304 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UE::CADKernel::FParametricFaceMesher::MeshThinZones)
306 Вызывает SortThinZoneSides(ThinZones)
308 Объявляет — TFunction<void(TArray<FTopologicalEdge*>)> TransfereCuttingPointsFromMeshedEdges = [](TArray<FTopologicalEdge*> Edges) { for (FTopologicalEdge* Edge : Edges) { FAddCuttingPointFunc AddCuttingPoint = [&Edge](const double Coordinate, const ECoordinateType Type, const FPairOfIndex OppositNodeIndices, const double DeltaU) { Edge->AddTwinsCuttingPoint(Coordinate, DeltaU); }; constexpr bool bOnlyOppositNode = false; Edge->TransferCuttingPointFromMeshedEdge(bOnlyOppositNode, AddCuttingPoint); } };
322 Вызывает TransfereCuttingPointsFromMeshedEdges(ZoneAEdges)
323 Вызывает TransfereCuttingPointsFromMeshedEdges(ZoneBEdges)
325 Объявляет — bool bFinalMeshing = false;
327 Вызывает MeshThinZones(ZoneAEdges, bFinalMeshing)
331 Записывает в bFinalMeshing значение true
332 Вызывает MeshThinZones(ZoneBEdges, bFinalMeshing)
335 Перебор — for (FTopologicalEdge* Edge : ZoneAEdges)
337   Вызывает Edge->RemovePreMesh()
341 Вызывает MeshThinZones(ZoneAEdges, bFinalMeshing)
```

<a id="sym-1274868"></a>

## UE::CADKernel::FParametricFaceMesher::MeshThinZones::__anonc662fb000302

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/ParametricFaceMesher.cpp, строка 309 · function

```
UE::CADKernel::FParametricFaceMesher::MeshThinZones::__anonc662fb000302(TArray<FTopologicalEdge*> Edges)
```

Лямбда AST · строки 309–320

```
308 Захват лямбды — []
310 Перебор — for (FTopologicalEdge* Edge : Edges)
312   Объявляет — FAddCuttingPointFunc AddCuttingPoint = [&Edge](const double Coordinate, const ECoordinateType Type, const FPairOfIndex OppositNodeIndices, const double DeltaU) { Edge->AddTwinsCuttingPoint(Coordinate, DeltaU); };
317   Объявляет — constexpr bool bOnlyOppositNode = false;
318   Вызывает Edge->TransferCuttingPointFromMeshedEdge(bOnlyOppositNode, AddCuttingPoint)
```

<a id="sym-1274869"></a>

## UE::CADKernel::FParametricFaceMesher::MeshThinZones::__anonc662fb000302::__anonc662fb000402

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/ParametricFaceMesher.cpp, строка 313 · function

```
UE::CADKernel::FParametricFaceMesher::MeshThinZones::__anonc662fb000302::__anonc662fb000402(const double Coordinate, const ECoordinateType Type, const FPairOfIndex OppositNodeIndices, const double DeltaU)
```

Лямбда AST · строки 313–315

```
312 Захват лямбды — [&Edge]
314 Вызывает Edge->AddTwinsCuttingPoint(Coordinate, DeltaU)
```

<a id="sym-1274870"></a>

## UE::CADKernel::FParametricFaceMesher::DefineImposedCuttingPointsBasedOnOtherSideMesh

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/ParametricFaceMesher.cpp, строка 345 · function

```
void UE::CADKernel::FParametricFaceMesher::DefineImposedCuttingPointsBasedOnOtherSideMesh(FThinZoneSide & SideToConstrain)
```

AST · строки 345–491

```
347 Объявляет — using namespace ParametricMesherTool;
349 Объявляет — FThinZoneSide& FrontSide = SideToConstrain.GetFrontThinZoneSide();
351 Объявляет — TMap<int32, FVector2d> ExistingMeshNodes;
352 Объявляет — TArray<FCrossZoneElement> CrossZoneElements;
354 Объявляет — FAddMeshNodeFunc AddToCrossZoneElements = [&CrossZoneElements](const int32 NodeIndice, const FVector2d& MeshNode2D, double MeshingTolerance3D, const FEdgeSegment& EdgeSegment, const FPairOfIndex& OppositeNodeIndices) { if (CrossZoneElements.Num() && CrossZoneElements.Last().VertexId >= 0 && CrossZoneElements.Last().VertexId == NodeIndice) { CrossZoneElements.Last().Add(OppositeNodeIndices); } else { CrossZoneElements.Emplace(NodeIndice, MeshNode2D, MeshingTolerance3D, &EdgeSegment, OppositeNodeIndices); } };
366 Объявляет — FAddMeshNodeFunc AddToExistingMeshNodes = [&ExistingMeshNodes](const int32 NodeIndice, const FVector2d& MeshNode2D, double MeshingTolerance3D, const FEdgeSegment& EdgeSegment, const FPairOfIndex& OppositeNodeIndices) { ExistingMeshNodes.Emplace(NodeIndice, MeshNode2D); };
371 Объявляет — FReserveContainerFunc ReserveCrossZoneElements = [&CrossZoneElements](int32 MeshVertexCount) { CrossZoneElements.Reserve(MeshVertexCount); };
376 Объявляет — FReserveContainerFunc ReserveExistingMeshNodes = [&ExistingMeshNodes](int32 MeshVertexCount) { ExistingMeshNodes.Reserve(MeshVertexCount); };
381 Вызывает SideToConstrain.GetExistingMeshNodes(Face, MeshModel, ReserveExistingMeshNodes, AddToExistingMeshNodes, /*bWithTolerance*/ false)
382 Вызывает FrontSide.GetExistingMeshNodes(Face, MeshModel, ReserveCrossZoneElements, AddToCrossZoneElements, /*bWithTolerance*/ true)
384 Объявляет — const double MaxSquareThickness = FrontSide.GetMaxThickness() > SideToConstrain.GetMaxThickness() ? FMath::Square(3. * FrontSide.GetMaxThickness()) : FMath::Square(3. * SideToConstrain.GetMaxThickness());
387 Перебор — for (FCrossZoneElement& CrossZoneElement : CrossZoneElements)
389   Если (CrossZoneElement.OppositeVertexIndices[0] >= 0)
391     Объявляет — FVector2d* OppositeVertex = ExistingMeshNodes.Find(CrossZoneElement.OppositeVertexIndices[0]);
392     Если (OppositeVertex)
394       Записывает в CrossZoneElement.OppositePoint2D значение *OppositeVertex
395       Записывает в CrossZoneElement.SquareThickness значение 0
397     Переходит к следующей итерации — continue;
400   Объявляет — double MinSquareThickness = MaxSquareThickness;
401   Объявляет — FVector2d ClosePoint = FVector2d::ZeroVector;
402   Объявляет — FEdgeSegment* CloseSegment = nullptr;
403   Объявляет — double ClosePointCoordinate = -1;
405   Объявляет — const FVector2d MeshNodeCoordinate = CrossZoneElement.VertexPoint2D;
407   Перебор — for (FEdgeSegment& Segment : SideToConstrain.GetSegments())
410     Объявляет — const double SlopeS = Segment.ComputeOrientedSlopeOf(MeshNodeCoordinate, Segment.GetExtemity(ELimit::Start));
411     Объявляет — const double SlopeE = Segment.ComputeOrientedSlopeOf(MeshNodeCoordinate, Segment.GetExtemity(ELimit::End));
412     Если (SlopeE < 1. || SlopeS > 3.)
414       Переходит к следующей итерации — continue;
417     Объявляет — double CoordSegmentU;
418     Объявляет — FVector2d Projection = Segment.ProjectPoint(MeshNodeCoordinate, CoordSegmentU);
420     Объявляет — const double SquareDistance = FVector2d::DistSquared(MeshNodeCoordinate, Projection);
421     Если (MinSquareThickness > SquareDistance)
423       Объявляет — FEdgeSegment* SegmentPtr = &Segment;
426       Объявляет — constexpr double NearlyZero = 0. + DOUBLE_SMALL_NUMBER;
427       Объявляет — constexpr double NearlyOne = 1. - DOUBLE_SMALL_NUMBER;
429       Объявляет — const FEdgeSegment* CrossZoneSegment = CrossZoneElement.Segment;
430       Если (SegmentPtr == CrossZoneSegment->GetPrevious() && CoordSegmentU > NearlyOne)
432         Переходит к следующей итерации — continue;
434       Если (SegmentPtr == CrossZoneSegment->GetNext() && CoordSegmentU < NearlyZero)
436         Переходит к следующей итерации — continue;
440       Записывает в MinSquareThickness значение SquareDistance
441       Записывает в ClosePoint значение Projection
442       Записывает в ClosePointCoordinate значение CoordSegmentU
443       Записывает в CloseSegment значение SegmentPtr
447   Если (CloseSegment)
449     Записывает в CrossZoneElement.OppositePoint2D значение ClosePoint
450     Записывает в CrossZoneElement.OppositeSegment значение CloseSegment
451     Записывает в CrossZoneElement.OppositePointCoordinate значение ClosePointCoordinate
452     Записывает в CrossZoneElement.SquareThickness значение MinSquareThickness
456 Вызывает Algo::Sort(CrossZoneElements, [](FCrossZoneElement& ElementA, FCrossZoneElement& ElementB) { return ElementA.SquareThickness < ElementB.SquareThickness; })
459 Объявляет — FIntersectionTool IntersectionTool(FrontSide.GetSegments(), SideToConstrain.GetSegments(), CrossZoneElements.Num());
460 Перебор — for (FCrossZoneElement& CrossZoneElement : CrossZoneElements)
462   Если (!CrossZoneElement.OppositeSegment)
464     Переходит к следующей итерации — continue;
467   Если (!IntersectionTool.IsIntersectSides(CrossZoneElement))
469     Вызывает IntersectionTool.AddCrossZoneElement(CrossZoneElement)
470     Записывает в CrossZoneElement.bIsSelected значение true
475 Перебор — for (FCrossZoneElement& CrossZoneElement : CrossZoneElements)
477   Если (CrossZoneElement.bIsSelected && (CrossZoneElement.OppositeVertexIndices[0] < 0))
479     Объявляет — FTopologicalEdge* OppositeEdge = CrossZoneElement.OppositeSegment->GetEdge();
480     Если (OppositeEdge == nullptr)
482       Переходит к следующей итерации — continue;
485     Объявляет — const double OppositeCuttingPointU = CrossZoneElement.OppositeSegment->ComputeEdgeCoordinate(CrossZoneElement.OppositePointCoordinate);
486     Объявляет — const double DeltaU = CrossZoneElement.OppositeSegment->ComputeDeltaU(CrossZoneElement.Tolerance3D);
488     Вызывает OppositeEdge->AddImposedCuttingPointU(OppositeCuttingPointU, CrossZoneElement.VertexId, DeltaU)
```

<a id="sym-1274871"></a>

## UE::CADKernel::FParametricFaceMesher::DefineImposedCuttingPointsBasedOnOtherSideMesh::__anonc662fb000502

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/ParametricFaceMesher.cpp, строка 355 · function

```
UE::CADKernel::FParametricFaceMesher::DefineImposedCuttingPointsBasedOnOtherSideMesh::__anonc662fb000502(const int32 NodeIndice, const FVector2d& MeshNode2D, double MeshingTolerance3D, const FEdgeSegment& EdgeSegment, const FPairOfIndex& OppositeNodeIndices)
```

Лямбда AST · строки 355–364

```
354 Захват лямбды — [&CrossZoneElements]
356 Если (CrossZoneElements.Num() && CrossZoneElements.Last().VertexId >= 0 && CrossZoneElements.Last().VertexId == NodeIndice)
358   Вызывает CrossZoneElements.Last().Add(OppositeNodeIndices)
360 Иначе
362   Вызывает CrossZoneElements.Emplace(NodeIndice, MeshNode2D, MeshingTolerance3D, &EdgeSegment, OppositeNodeIndices)
```

<a id="sym-1274872"></a>

## UE::CADKernel::FParametricFaceMesher::DefineImposedCuttingPointsBasedOnOtherSideMesh::__anonc662fb000602

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/ParametricFaceMesher.cpp, строка 367 · function

```
UE::CADKernel::FParametricFaceMesher::DefineImposedCuttingPointsBasedOnOtherSideMesh::__anonc662fb000602(const int32 NodeIndice, const FVector2d& MeshNode2D, double MeshingTolerance3D, const FEdgeSegment& EdgeSegment, const FPairOfIndex& OppositeNodeIndices)
```

Лямбда AST · строки 367–369

```
366 Захват лямбды — [&ExistingMeshNodes]
368 Вызывает ExistingMeshNodes.Emplace(NodeIndice, MeshNode2D)
```

<a id="sym-1274873"></a>

## UE::CADKernel::FParametricFaceMesher::DefineImposedCuttingPointsBasedOnOtherSideMesh::__anonc662fb000702

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/ParametricFaceMesher.cpp, строка 372 · function

```
UE::CADKernel::FParametricFaceMesher::DefineImposedCuttingPointsBasedOnOtherSideMesh::__anonc662fb000702(int32 MeshVertexCount)
```

Лямбда AST · строки 372–374

```
371 Захват лямбды — [&CrossZoneElements]
373 Вызывает CrossZoneElements.Reserve(MeshVertexCount)
```

<a id="sym-1274874"></a>

## UE::CADKernel::FParametricFaceMesher::DefineImposedCuttingPointsBasedOnOtherSideMesh::__anonc662fb000802

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/ParametricFaceMesher.cpp, строка 377 · function

```
UE::CADKernel::FParametricFaceMesher::DefineImposedCuttingPointsBasedOnOtherSideMesh::__anonc662fb000802(int32 MeshVertexCount)
```

Лямбда AST · строки 377–379

```
376 Захват лямбды — [&ExistingMeshNodes]
378 Вызывает ExistingMeshNodes.Reserve(MeshVertexCount)
```

<a id="sym-1274875"></a>

## UE::CADKernel::FParametricFaceMesher::DefineImposedCuttingPointsBasedOnOtherSideMesh::__anonc662fb000902

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/ParametricFaceMesher.cpp, строка 456 · function

```
UE::CADKernel::FParametricFaceMesher::DefineImposedCuttingPointsBasedOnOtherSideMesh::__anonc662fb000902(FCrossZoneElement& ElementA, FCrossZoneElement& ElementB)
```

Лямбда AST · строки 456–456

```
456 Захват лямбды — []
456 Возвращает ElementA.SquareThickness < ElementB.SquareThickness
```

<a id="sym-1274876"></a>

## UE::CADKernel::FParametricFaceMesher::MeshFaceLoops

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/ParametricFaceMesher.cpp, строка 493 · function

```
void UE::CADKernel::FParametricFaceMesher::MeshFaceLoops()
```

AST · строки 493–502

```
495 Перебор — for (const TSharedPtr<FTopologicalLoop>& Loop : Face.GetLoops())
497   Перебор — for (const FOrientedEdge& Edge : Loop->GetEdges())
499     Вызывает Mesh(*Edge.Entity)
```

<a id="sym-1274877"></a>

## UE::CADKernel::FParametricFaceMesher::Mesh

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/ParametricFaceMesher.cpp, строка 504 · function

```
void UE::CADKernel::FParametricFaceMesher::Mesh(FTopologicalVertex & InVertex)
```

Передаёт управление InVertex.GetOrCreateMesh с аргументами MeshModel. Сам вызов записан как отдельная инструкция.

AST · строки 504–507

```
506 Вызывает InVertex.GetOrCreateMesh(MeshModel)
```

<a id="sym-1274878"></a>

## UE::CADKernel::FParametricFaceMesher::MeshVerticesOfFace

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/ParametricFaceMesher.cpp, строка 509 · function

```
void UE::CADKernel::FParametricFaceMesher::MeshVerticesOfFace(FTopologicalFace & FaceToProcess)
```

AST · строки 509–519

```
511 Перебор — for (const TSharedPtr<FTopologicalLoop>& Loop : FaceToProcess.GetLoops())
513   Перебор — for (FOrientedEdge& Edge : Loop->GetEdges())
515     Вызывает Mesh(*Edge.Entity->GetStartVertex())
516     Вызывает Mesh(*Edge.Entity->GetEndVertex())
```

<a id="sym-1274879"></a>

## UE::CADKernel::FParametricFaceMesher::Mesh

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/ParametricFaceMesher.cpp, строка 521 · function

```
void UE::CADKernel::FParametricFaceMesher::Mesh(FTopologicalEdge & InEdge,bool bFinalMeshing)
```

AST с фрагментами · строки 521–819

```
523 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UE::CADKernel::FParametricFaceMesher::Mesh)
525 Объявляет — FTopologicalEdge& ActiveEdge = *InEdge.GetLinkActiveEntity();
526 Если (ActiveEdge.IsMeshed())
528   Если (ActiveEdge.GetMesh()->GetNodeCount() > 0)
530     Завершает вызов без значения
538   Вызывает InEdge.SetVirtuallyMeshedMarker()
541 Если (ActiveEdge.IsThinPeak())
543   Объявляет — TArray<FCuttingPoint>& FinalEdgeCuttingPointCoordinates = ActiveEdge.GetCuttingPoints();
544   Вызывает FinalEdgeCuttingPointCoordinates.Emplace(ActiveEdge.GetStartCurvilinearCoordinates(), ECoordinateType::VertexCoordinate)
545   Вызывает FinalEdgeCuttingPointCoordinates.Emplace(ActiveEdge.GetEndCurvilinearCoordinates(), ECoordinateType::VertexCoordinate)
546   Вызывает ActiveEdge.GenerateMeshElements(MeshModel)
547   Завершает вызов без значения
550 Объявляет — const FSurfacicTolerance& ToleranceIso = Face.GetIsoTolerances();
553 Объявляет — TArray<double> EdgeIntersectionWithIsoU_Coordinates;
554 Объявляет — TArray<double> EdgeIntersectionWithIsoV_Coordinates;
556 Объявляет — const TArray<double>& SurfaceTabU = Face.GetCuttingCoordinatesAlongIso(EIso::IsoU);
557 Объявляет — const TArray<double>& SurfaceTabV = Face.GetCuttingCoordinatesAlongIso(EIso::IsoV);
559 Вызывает ApplyEdgeCriteria(InEdge)
561 Вызывает InEdge.ComputeIntersectionsWithIsos(SurfaceTabU, EIso::IsoU, ToleranceIso, EdgeIntersectionWithIsoU_Coordinates)
562 Вызывает InEdge.ComputeIntersectionsWithIsos(SurfaceTabV, EIso::IsoV, ToleranceIso, EdgeIntersectionWithIsoV_Coordinates)
564 Объявляет — FLinearBoundary EdgeBounds = InEdge.GetBoundary();
566 Объявляет — TArray<double>& DeltaUs = InEdge.GetDeltaUMaxs();
568 Объявляет — FAddCuttingPointFunc AddCuttingPoint = [&InEdge](const double Coordinate, const ECoordinateType Type, const FPairOfIndex OppositNodeIndices, const double DeltaU) { for (int32 Index = 0; Index < 2; ++Index) { if (OppositNodeIndices[Index] >= 0) { InEdge.AddImposedCuttingPointU(Coordinate, OppositNodeIndices[Index], DeltaU); } } };
582 Если (ActiveEdge.IsPreMeshed())
584   Объявляет — constexpr bool bOnlyOppositNode = true;
585   Вызывает InEdge.TransferCuttingPointFromMeshedEdge(bOnlyOppositNode, AddCuttingPoint)
587   Объявляет — FTopologicalEdge* PreMeshEdge = InEdge.GetPreMeshedTwin();
588   Если (PreMeshEdge)
590     Вызывает PreMeshEdge->RemovePreMesh()
594 Вызывает InEdge.SortImposedCuttingPoints()
595 Объявляет — const TArray<FImposedCuttingPoint>& EdgeImposedCuttingPoints = InEdge.GetImposedCuttingPoints();
598 Объявляет — TArray<FCuttingPoint> ImposedIsoCuttingPoints;
600 Объявляет — TFunction<void(int32&, int32&)> UpdateDeltaU = [&ImposedIsoCuttingPoints](int32& NewIndex, int32& Index) { if (ImposedIsoCuttingPoints[NewIndex].IsoDeltaU > ImposedIsoCuttingPoints[Index].IsoDeltaU) { ImposedIsoCuttingPoints[NewIndex].IsoDeltaU = ImposedIsoCuttingPoints[Index].IsoDeltaU; } };
608 Объявляет — TFunction<void(int32&, int32&)> UpdateOppositNodeIndices = [&ImposedIsoCuttingPoints](int32& NewIndex, int32& Index) { if (ImposedIsoCuttingPoints[NewIndex].OppositNodeIndices[0] == -1) { ImposedIsoCuttingPoints[NewIndex].OppositNodeIndices[0] = ImposedIsoCuttingPoints[Index].OppositNodeIndices[0]; } else if (ImposedIsoCuttingPoints[NewIndex].OppositNodeIndices[0] != ImposedIsoCuttingPoints[Index].OppositNodeIndices[0]) { ImposedIsoCuttingPoints[NewIndex].OppositNodeIndices[1] = ImposedIsoCuttingPoints[Index].OppositNodeIndices[0]; } };
620 Объявляет — TFunction<void(int32&, int32&, ECoordinateType)> MergeImposedCuttingPoints = [&ImposedIsoCuttingPoints, UpdateOppositNodeIndices, UpdateDeltaU](int32& Index, int32& NewIndex, ECoordinateType NewType) { double DeltaU = FMath::Max(ImposedIsoCuttingPoints[NewIndex].IsoDeltaU, ImposedIsoCuttingPoints[Index].IsoDeltaU); if (ImposedIsoCuttingPoints[NewIndex].Coordinate + DeltaU > ImposedIsoCuttingPoints[Index].Coordinate) { if (ImposedIsoCuttingPoints[Index].Type == VertexCoordinate) { ImposedIsoCuttingPoints[NewIndex].Coordinate = ImposedIsoCuttingPoints[Index].Coordinate; ImposedIsoCuttingPoints[NewIndex].IsoDeltaU = ImposedIsoCuttingPoints[Index].IsoDeltaU; ImposedIsoCuttingPoints[NewIndex].Type = ImposedIsoCuttingPoints[Index].Type; UpdateOppositNodeIndices(NewIndex, Index); UpdateDeltaU(NewIndex, Index); } else if (ImposedIsoCuttingPoints[NewIndex].Type == VertexCoordinate) { if (ImposedIsoCuttingPoints[Index].Type == ImposedCoordinate) { UpdateOppositNodeIndices(NewIndex, Index); UpdateDeltaU(NewIndex, Index); } } else if (ImposedIsoCuttingPoints[NewIndex].Type == ImposedCoordinate) { if (ImposedIsoCuttingPoints[Index].Type == ImposedCoordinate) { ImposedIsoCuttingPoints[NewIndex].Coordinate = (ImposedIsoCuttingPoints[NewIndex].Coordinate + ImposedIsoCuttingPoints[Index].Coordinate) * 0.5; UpdateOppositNodeIndices(NewIndex, Index); UpdateDeltaU(NewIndex, Index); } } else if (ImposedIsoCuttingPoints[Index].Type == ImposedCoordinate) { ImposedIsoCuttingPoints[NewIndex].Coordinate = ImposedIsoCuttingPoints[Index].Coordinate; ImposedIsoCuttingPoints[NewIndex].Type = ImposedCoordinate; UpdateOppositNodeIndices(NewIndex, Index); UpdateDeltaU(NewIndex, Index); } else if (ImposedIsoCuttingPoints[NewIndex].Type != ImposedIsoCuttingPoints[Index].Type) { ImposedIsoCuttingPoints[NewIndex].Coordinate = (ImposedIsoCuttingPoints[NewIndex].Coordinate + ImposedIsoCuttingPoints[Index].Coordinate) * 0.5; ImposedIsoCuttingPoints[NewIndex].Type = IsoUVCoordinate; UpdateDeltaU(NewIndex, Index); } } else { ++NewIndex; ImposedIsoCuttingPoints[NewIndex] = ImposedIsoCuttingPoints[Index]; } };
673 Объявляет — int32 NbImposedCuttingPoints = EdgeImposedCuttingPoints.Num() + EdgeIntersectionWithIsoU_Coordinates.Num() + EdgeIntersectionWithIsoV_Coordinates.Num() + 2;
674 Вызывает ImposedIsoCuttingPoints.Reserve(NbImposedCuttingPoints)
678 Объявляет — const double EdgeBoundsLength = EdgeBounds.Length();
679 Объявляет — const double EdgeDeltaUAtMin = FMath::Min(DeltaUs[0] * AQuarter, EdgeBoundsLength * AEighth);
680 Объявляет — const double EdgeDeltaUAtMax = FMath::Min(DeltaUs.Last() * AQuarter, EdgeBoundsLength * AEighth);
682 Вызывает ImposedIsoCuttingPoints.Emplace(EdgeBounds.GetMin(), ECoordinateType::VertexCoordinate, FPairOfIndex::Undefined, EdgeDeltaUAtMin)
683 Вызывает ImposedIsoCuttingPoints.Emplace(EdgeBounds.GetMax(), ECoordinateType::VertexCoordinate, FPairOfIndex::Undefined, EdgeDeltaUAtMax)
685 Объявляет — int32 Index = 0;
686 Перебор — for (const FImposedCuttingPoint& CuttingPoint : EdgeImposedCuttingPoints)
688   Объявляет — const double CuttingPointDeltaU = CuttingPoint.DeltaU;
689   Вызывает ImposedIsoCuttingPoints.Emplace(CuttingPoint.Coordinate, ECoordinateType::ImposedCoordinate, CuttingPoint.OppositNodeIndex, CuttingPointDeltaU * AThird)
693 Объявляет — FVector2d ExtremityTolerances = InEdge.GetCurve()->GetExtremityTolerances(EdgeBounds);
694 Объявляет — double EdgeTolerance = FMath::Min(ExtremityTolerances[0], ExtremityTolerances[1]);
695 Если (!EdgeIntersectionWithIsoU_Coordinates.IsEmpty())
697   Вызывает FMesherTools::FillImposedIsoCuttingPoints(EdgeIntersectionWithIsoU_Coordinates, IsoUCoordinate, EdgeTolerance, InEdge, ImposedIsoCuttingPoints)
700 Если (!EdgeIntersectionWithIsoV_Coordinates.IsEmpty())
702   Вызывает FMesherTools::FillImposedIsoCuttingPoints(EdgeIntersectionWithIsoV_Coordinates, IsoVCoordinate, EdgeTolerance, InEdge, ImposedIsoCuttingPoints)
705 Вызывает ImposedIsoCuttingPoints.Sort([](const FCuttingPoint& Point1, const FCuttingPoint& Point2) { return Point1.Coordinate < Point2.Coordinate; })
708 Если (ImposedIsoCuttingPoints.Num() > 1)
710   Объявляет — int32 NewIndex = 0;
711   Цикл — for (int32 Andex = 1; Andex < ImposedIsoCuttingPoints.Num(); ++Andex)
713     Если (ImposedIsoCuttingPoints[Andex].Type > ECoordinateType::ImposedCoordinate)
715       Объявляет — bool bIsDelete = false;
716       Перебор — for (const FLinearBoundary& ThinZone : InEdge.GetThinZoneBounds())
718         Если (ThinZone.Contains(ImposedIsoCuttingPoints[Andex].Coordinate))
720           Записывает в bIsDelete значение true
721           Выходит из ближайшего цикла или switch — break;
724       Если (bIsDelete)
726         Переходит к следующей итерации — continue;
730     Если (ImposedIsoCuttingPoints[NewIndex].Type == ECoordinateType::ImposedCoordinate || ImposedIsoCuttingPoints[Andex].Type == ECoordinateType::ImposedCoordinate)
732       Вызывает MergeImposedCuttingPoints(Andex, NewIndex, ECoordinateType::ImposedCoordinate)
734     Иначе
734       Если (ImposedIsoCuttingPoints[NewIndex].Type != ImposedIsoCuttingPoints[Andex].Type)
736         Вызывает MergeImposedCuttingPoints(Andex, NewIndex, ECoordinateType::IsoUVCoordinate)
738       Иначе
740         Операция — ++NewIndex
741         Записывает в ImposedIsoCuttingPoints[NewIndex] значение ImposedIsoCuttingPoints[Andex]
744   Вызывает ImposedIsoCuttingPoints.SetNum(NewIndex + 1)
747 Если (ImposedIsoCuttingPoints.Num() > 1 && (EdgeBounds.GetMax() - ImposedIsoCuttingPoints.Last().Coordinate) < FMath::Min(ImposedIsoCuttingPoints.Last().IsoDeltaU, InEdge.GetDeltaUMaxs().Last()))
749   Записывает в ImposedIsoCuttingPoints.Last().Coordinate значение EdgeBounds.GetMax()
750   Записывает в ImposedIsoCuttingPoints.Last().Type значение VertexCoordinate
752 Иначе
754   Вызывает ImposedIsoCuttingPoints.Emplace(EdgeBounds.GetMax(), ECoordinateType::VertexCoordinate, -1, InEdge.GetDeltaUMaxs().Last() * AQuarter)
758 Объявляет — TArray<FCuttingPoint>& FinalEdgeCuttingPointCoordinates = InEdge.GetCuttingPoints();
761 Объявляет — double MinDeltaU = HUGE_VALUE;
762 Перебор — for (const double& DeltaU : DeltaUs)
764   Если (DeltaU < MinDeltaU)
766     Записывает в MinDeltaU значение DeltaU
770 Объявляет — int32 MaxNumberOfVertex = FMath::IsNearlyZero(MinDeltaU) ? 5 : (int32)((EdgeBounds.GetMax() - EdgeBounds.GetMin()) / MinDeltaU) + 5;
771 Вызывает FinalEdgeCuttingPointCoordinates.Empty(ImposedIsoCuttingPoints.Num() + MaxNumberOfVertex)
774 Если (InEdge.IsDegenerated() || InEdge.IsVirtuallyMeshed())
776   Если (ImposedIsoCuttingPoints.Num() == 2)
778     Вызывает ImposedIsoCuttingPoints.EmplaceAt(1, (ImposedIsoCuttingPoints[0].Coordinate + ImposedIsoCuttingPoints[1].Coordinate) * 0.5, ECoordinateType::OtherCoordinate)
781   Перебор — for (FCuttingPoint CuttingPoint : ImposedIsoCuttingPoints)
783     Вызывает FinalEdgeCuttingPointCoordinates.Emplace(CuttingPoint.Coordinate, ECoordinateType::OtherCoordinate)
785   Вызывает InEdge.GetLinkActiveEdge()->SetMeshedMarker()
786   Завершает вызов без значения
789 Объявляет — TArray<double> CuttingPoints;
790 Вызывает FMesherTools::ComputeFinalCuttingPointsWithImposedCuttingPoints(InEdge.GetCrossingPointUs(), InEdge.GetDeltaUMaxs(), ImposedIsoCuttingPoints, CuttingPoints)
791 Объявляет — int32 ImposedIndex = 0;
792 Объявляет — int32 ImposedIsoCuttingPointsCount = ImposedIsoCuttingPoints.Num();
793 Перебор — for (const double& Coordinate : CuttingPoints)
795   Если (FMath::IsNearlyEqual(ImposedIsoCuttingPoints[ImposedIndex].Coordinate, Coordinate))
797     Вызывает FinalEdgeCuttingPointCoordinates.Emplace(ImposedIsoCuttingPoints[ImposedIndex])
798     Операция — ++ImposedIndex
800   Иначе
802     Цикл с условием — while (ImposedIndex < ImposedIsoCuttingPointsCount && ImposedIsoCuttingPoints[ImposedIndex].Coordinate < Coordinate)
804       Операция — ++ImposedIndex
806     Вызывает FinalEdgeCuttingPointCoordinates.Emplace(Coordinate, ECoordinateType::OtherCoordinate)
810 Если (bFinalMeshing)
812   Вызывает InEdge.GenerateMeshElements(MeshModel)
814 Иначе
816   Вызывает ActiveEdge.SetPreMeshedMarker()
817   Вызывает InEdge.SetPreMeshedMarker()
```

<a id="sym-1274880"></a>

## UE::CADKernel::FParametricFaceMesher::Mesh::__anonc662fb000a02

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/ParametricFaceMesher.cpp, строка 569 · function

```
UE::CADKernel::FParametricFaceMesher::Mesh::__anonc662fb000a02(const double Coordinate, const ECoordinateType Type, const FPairOfIndex OppositNodeIndices, const double DeltaU)
```

Лямбда AST · строки 569–577

```
568 Захват лямбды — [&InEdge]
570 Цикл — for (int32 Index = 0; Index < 2; ++Index)
572   Если (OppositNodeIndices[Index] >= 0)
574     Вызывает InEdge.AddImposedCuttingPointU(Coordinate, OppositNodeIndices[Index], DeltaU)
```

<a id="sym-1274881"></a>

## UE::CADKernel::FParametricFaceMesher::Mesh::__anonc662fb000b02

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/ParametricFaceMesher.cpp, строка 601 · function

```
UE::CADKernel::FParametricFaceMesher::Mesh::__anonc662fb000b02(int32& NewIndex, int32& Index)
```

Лямбда AST · строки 601–606

```
600 Захват лямбды — [&ImposedIsoCuttingPoints]
602 Если (ImposedIsoCuttingPoints[NewIndex].IsoDeltaU > ImposedIsoCuttingPoints[Index].IsoDeltaU)
604   Записывает в ImposedIsoCuttingPoints[NewIndex].IsoDeltaU значение ImposedIsoCuttingPoints[Index].IsoDeltaU
```

<a id="sym-1274882"></a>

## UE::CADKernel::FParametricFaceMesher::Mesh::__anonc662fb000c02

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/ParametricFaceMesher.cpp, строка 609 · function

```
UE::CADKernel::FParametricFaceMesher::Mesh::__anonc662fb000c02(int32& NewIndex, int32& Index)
```

Лямбда AST · строки 609–618

```
608 Захват лямбды — [&ImposedIsoCuttingPoints]
610 Если (ImposedIsoCuttingPoints[NewIndex].OppositNodeIndices[0] == -1)
612   Записывает в ImposedIsoCuttingPoints[NewIndex].OppositNodeIndices[0] значение ImposedIsoCuttingPoints[Index].OppositNodeIndices[0]
614 Иначе
614   Если (ImposedIsoCuttingPoints[NewIndex].OppositNodeIndices[0] != ImposedIsoCuttingPoints[Index].OppositNodeIndices[0])
616     Записывает в ImposedIsoCuttingPoints[NewIndex].OppositNodeIndices[1] значение ImposedIsoCuttingPoints[Index].OppositNodeIndices[0]
```

<a id="sym-1274883"></a>

## UE::CADKernel::FParametricFaceMesher::Mesh::__anonc662fb000d02

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/ParametricFaceMesher.cpp, строка 621 · function

```
UE::CADKernel::FParametricFaceMesher::Mesh::__anonc662fb000d02(int32& Index, int32& NewIndex, ECoordinateType NewType)
```

Лямбда AST · строки 621–670

```
620 Захват лямбды — [&ImposedIsoCuttingPoints, UpdateOppositNodeIndices, UpdateDeltaU]
622 Объявляет — double DeltaU = FMath::Max(ImposedIsoCuttingPoints[NewIndex].IsoDeltaU, ImposedIsoCuttingPoints[Index].IsoDeltaU);
624 Если (ImposedIsoCuttingPoints[NewIndex].Coordinate + DeltaU > ImposedIsoCuttingPoints[Index].Coordinate)
626   Если (ImposedIsoCuttingPoints[Index].Type == VertexCoordinate)
628     Записывает в ImposedIsoCuttingPoints[NewIndex].Coordinate значение ImposedIsoCuttingPoints[Index].Coordinate
629     Записывает в ImposedIsoCuttingPoints[NewIndex].IsoDeltaU значение ImposedIsoCuttingPoints[Index].IsoDeltaU
630     Записывает в ImposedIsoCuttingPoints[NewIndex].Type значение ImposedIsoCuttingPoints[Index].Type
631     Вызывает UpdateOppositNodeIndices(NewIndex, Index)
632     Вызывает UpdateDeltaU(NewIndex, Index)
634   Иначе
634     Если (ImposedIsoCuttingPoints[NewIndex].Type == VertexCoordinate)
636       Если (ImposedIsoCuttingPoints[Index].Type == ImposedCoordinate)
638         Вызывает UpdateOppositNodeIndices(NewIndex, Index)
639         Вызывает UpdateDeltaU(NewIndex, Index)
642     Иначе
642       Если (ImposedIsoCuttingPoints[NewIndex].Type == ImposedCoordinate)
644         Если (ImposedIsoCuttingPoints[Index].Type == ImposedCoordinate)
646           Записывает в ImposedIsoCuttingPoints[NewIndex].Coordinate значение (ImposedIsoCuttingPoints[NewIndex].Coordinate + ImposedIsoCuttingPoints[Index].Coordinate) * 0.5
647           Вызывает UpdateOppositNodeIndices(NewIndex, Index)
648           Вызывает UpdateDeltaU(NewIndex, Index)
651       Иначе
651         Если (ImposedIsoCuttingPoints[Index].Type == ImposedCoordinate)
653           Записывает в ImposedIsoCuttingPoints[NewIndex].Coordinate значение ImposedIsoCuttingPoints[Index].Coordinate
654           Записывает в ImposedIsoCuttingPoints[NewIndex].Type значение ImposedCoordinate
655           Вызывает UpdateOppositNodeIndices(NewIndex, Index)
656           Вызывает UpdateDeltaU(NewIndex, Index)
658         Иначе
658           Если (ImposedIsoCuttingPoints[NewIndex].Type != ImposedIsoCuttingPoints[Index].Type)
660             Записывает в ImposedIsoCuttingPoints[NewIndex].Coordinate значение (ImposedIsoCuttingPoints[NewIndex].Coordinate + ImposedIsoCuttingPoints[Index].Coordinate) * 0.5
661             Записывает в ImposedIsoCuttingPoints[NewIndex].Type значение IsoUVCoordinate
662             Вызывает UpdateDeltaU(NewIndex, Index)
665 Иначе
667   Операция — ++NewIndex
668   Записывает в ImposedIsoCuttingPoints[NewIndex] значение ImposedIsoCuttingPoints[Index]
```

<a id="sym-1274884"></a>

## UE::CADKernel::FParametricFaceMesher::Mesh::__anonc662fb000e02

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/ParametricFaceMesher.cpp, строка 705 · function

```
UE::CADKernel::FParametricFaceMesher::Mesh::__anonc662fb000e02(const FCuttingPoint& Point1, const FCuttingPoint& Point2)
```

Лямбда AST · строки 705–705

```
705 Захват лямбды — []
705 Возвращает Point1.Coordinate < Point2.Coordinate
```

<a id="sym-1274885"></a>

## UE::CADKernel::FParametricFaceMesher::ApplyEdgeCriteria

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/ParametricFaceMesher.cpp, строка 821 · function

```
void UE::CADKernel::FParametricFaceMesher::ApplyEdgeCriteria(FTopologicalEdge & Edge)
```

AST · строки 821–857

```
823 Объявляет — FTopologicalEdge& ActiveEdge = *Edge.GetLinkActiveEdge();
825 Если (Edge.Length() < 2. * Tolerances.GeometricTolerance)
827   Перебор — for (FTopologicalEdge* TwinEdge : Edge.GetTwinEntities())
829     Вызывает TwinEdge->SetAsDegenerated()
833 Вызывает Edge.ComputeCrossingPointCoordinates()
834 Вызывает Edge.InitDeltaUs()
835 Объявляет — const TArray<double>& CrossingPointUs = Edge.GetCrossingPointUs();
837 Объявляет — TArray<double> Coordinates;
838 Вызывает Coordinates.SetNum(CrossingPointUs.Num() * 2 - 1)
839 Записывает в Coordinates[0] значение CrossingPointUs[0]
840 Цикл — for (int32 ICuttingPoint = 1; ICuttingPoint < Edge.GetCrossingPointUs().Num(); ICuttingPoint++)
842   Записывает в Coordinates[2 * ICuttingPoint - 1] значение (CrossingPointUs[ICuttingPoint - 1] + CrossingPointUs[ICuttingPoint]) * 0.5
843   Записывает в Coordinates[2 * ICuttingPoint] значение CrossingPointUs[ICuttingPoint]
846 Объявляет — TArray<FCurvePoint> Points3D;
847 Вызывает Edge.EvaluatePoints(Coordinates, 0, Points3D)
849 Объявляет — const TArray<TSharedPtr<FCriterion>>& Criteria = MeshModel.GetCriteria();
850 Перебор — for (const TSharedPtr<FCriterion>& Criterion : Criteria)
852   Вызывает Criterion->ApplyOnEdgeParameters(Edge, CrossingPointUs, Points3D)
855 Вызывает Edge.SetApplyCriteriaMarker()
856 Вызывает ActiveEdge.SetApplyCriteriaMarker()
```

<a id="sym-1274886"></a>

## UE::CADKernel::FParametricFaceMesher::MeshThinZoneSide

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/ParametricFaceMesher.cpp, строка 859 · function

```
void UE::CADKernel::FParametricFaceMesher::MeshThinZoneSide(FThinZoneSide & Side,bool bFinalMeshing)
```

AST · строки 859–880

```
861 Если (!Side.HasMarker2())
863   Завершает вызов без значения
866 Если (Side.IsProcessed())
868   Завершает вызов без значения
870 Вызывает Side.ResetProcessedMarker()
872 Перебор — for (FTopologicalEdge* Edge : Side.GetEdges())
874   Если (Edge->IsMeshed())
876     Переходит к следующей итерации — continue;
878   Вызывает Mesh(*Edge, bFinalMeshing)
```

<a id="sym-1274887"></a>

## UE::CADKernel::FParametricFaceMesher::MeshPlanarFace

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/ParametricFaceMesher.cpp, строка 882 · function

```
bool UE::CADKernel::FParametricFaceMesher::MeshPlanarFace()
```

AST с фрагментами · строки 882–1024

```
884 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UE::CADKernel::FParametricFaceMesher::MeshPlanarFace)
886 Объявляет — using namespace UE::Geometry;
888 Если (!GDetectPlanarFace || !SurfaceUtilities::IsPlanar(*Face.GetCarrierSurface()))
890   Возвращает false
893 Объявляет — TArray<FGeneralPolygon2d> PolygonsOut;
894 Вызывает PolygonsOut.Reserve(Face.GetLoops().Num())
896 Объявляет — const TArray<TArray<FVector2d>>& Loops2D = Grid.GetLoops2D(EGridSpace::Default2D);
897 Объявляет — const TArray<TSharedPtr<FTopologicalLoop>>& Loops = Face.GetLoops();
898 Вызывает ensureCADKernel(Loops.Num() == Loops2D.Num())
900 Объявляет — FGeneralPolygon2d* GPolygon = nullptr;
901 Объявляет — bool bOuterIsCW = false;
902 Цикл — for (int32 Index = 0; Index < Loops.Num(); ++Index)
904   Объявляет — const TArray<FVector2d>& PointList = Loops2D[Index];
905   Объявляет — TArray<FVector2d> VertexList;
906   Вызывает VertexList.Reserve(PointList.Num())
907   Перебор — for (const FVector2d& Point : PointList)
909     Вызывает VertexList.Emplace(Point.X, Point.Y)
912   Объявляет — FPolygon2d Polygon2d(VertexList);
914   Если (Loops[Index]->IsExternal())
916     Записывает в bOuterIsCW значение Polygon2d.IsClockwise()
917     Записывает в GPolygon значение &PolygonsOut.Emplace_GetRef(MoveTemp(Polygon2d))
919   Иначе
919     Если (ensureCADKernel(GPolygon))
921       Если (bOuterIsCW == Polygon2d.IsClockwise())
924         Вызывает Polygon2d.Reverse()
926       Если (!ensureCADKernel(GPolygon->AddHole(Polygon2d, /*bCheckContainment =*/ true, /*bCheckOrientation =*/ true)))
929         Возвращает false
935 Если (!ensureCADKernel(PolygonsOut.Num() > 0 && PolygonsOut[0].GetOuter().GetVertices().Num() > 2))
938   Возвращает false
941 Объявляет — FFaceMesh& FaceMesh = Face.GetOrCreateMesh(MeshModel);
943 Объявляет — TArray<FVector>& NodeCoordinates = FaceMesh.GetNodeCoordinates();
944 Объявляет — TArray<int32>& TrianglesVerticesIndex = FaceMesh.TrianglesVerticesIndex;
945 Объявляет — TArray<int32>& VerticesGlobalIndex = FaceMesh.VerticesGlobalIndex;
946 Объявляет — TArray<FVector3f>& Normals = FaceMesh.Normals;
947 Объявляет — TArray<FVector2f>& UVMap = FaceMesh.UVMap;
951 Если (TrianglesVerticesIndex.Num() > 0)
953   Вызывает ensureCADKernel(false)
954   Возвращает false
957 Объявляет — const int32 GlobalVertexCount = MeshModel.GetVertexCount();
959 Объявляет — const FSurface& CarrierSurface = *Face.GetCarrierSurface();
960 Объявляет — FSurfacicPoint SurfacicPoint;
962 Перебор — for (FGeneralPolygon2d& Polygon : PolygonsOut)
964   Объявляет — FDelaunay2 Delaunay;
965   Записывает в Delaunay.bAutomaticallyFixEdgesToDuplicateVertices значение false
967   Объявляет — TArray<FIndex3i> Triangles;
968   Объявляет — TArray<FVector2d> Vertices;
974   Вызывает Delaunay.Triangulate(Polygon, &Triangles, &Vertices, true /*bFallbackToGeneralizedWinding*/)
975   Если (!ensureCADKernel(Triangles.Num() > 0))
978     Возвращает false
981   Объявляет — const int32 StartIndex = VerticesGlobalIndex.Num();
982   Вызывает VerticesGlobalIndex.Reserve(StartIndex + Vertices.Num())
984   Вызывает Normals.Reserve(Normals.Num() + Vertices.Num())
985   Вызывает UVMap.Reserve(UVMap.Num() + Vertices.Num())
986   Вызывает NodeCoordinates.Reserve(NodeCoordinates.Num() + Vertices.Num())
988   Объявляет — int32 Index = StartIndex;
989   Перебор — for (const FVector2d& Vertex : Vertices)
991     Объявляет — FVector Point;
992     Объявляет — FVector3f Normal;
993     Вызывает CarrierSurface.EvaluatePointAndNormal(FVector2d(Vertex.X, Vertex.Y), Point, Normal)
995     Вызывает NodeCoordinates.Emplace(Point)
996     Вызывает Normals.Emplace(Normal)
997     Вызывает UVMap.Emplace((FVector2f)Vertex)
999     Вызывает VerticesGlobalIndex.Emplace(Index++ + GlobalVertexCount)
1002   Вызывает TrianglesVerticesIndex.SetNum(TrianglesVerticesIndex.Num() + Triangles.Num() * 3)
1003   Объявляет — int32* VertexIndices = TrianglesVerticesIndex.GetData() + StartIndex;
1005   Перебор — for (const FIndex3i& TriIndices : Triangles)
1007     Записывает в VertexIndices[0] значение TriIndices.A + StartIndex
1008     Записывает в VertexIndices[1] значение TriIndices.B + StartIndex
1009     Записывает в VertexIndices[2] значение TriIndices.C + StartIndex
1011     Обновляет VertexIndices операцией += с 3
1015 Если (Face.IsBackOriented())
1017   Вызывает FaceMesh.InverseOrientation()
1020 Вызывает FaceMesh.RegisterCoordinates()
1021 Вызывает MeshModel.AddMesh(FaceMesh)
1023 Возвращает true
```

<a id="sym-1274888"></a>

## UE::CADKernel::ParametricMesherTool::FCrossZoneElement::FCrossZoneElement

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/ParametricFaceMesher.h, строка 37 · function

```
UE::CADKernel::ParametricMesherTool::FCrossZoneElement::FCrossZoneElement(const int32 InVertexId,const FVector2d InPoint2D,const double InTolerance3D,const FEdgeSegment * InSegment,const FPairOfIndex & InOppositeVertexIndices)
```

AST · строки 37–48

```
38 Инициализирует — : VertexId(InVertexId) , VertexPoint2D(InPoint2D) , Tolerance3D(InTolerance3D) , Segment(InSegment) , OppositeVertexIndices(InOppositeVertexIndices) , OppositePoint2D(FVector2d::ZeroVector) , OppositeSegment(nullptr) , OppositePointCoordinate(-1.) , SquareThickness(-1.)
47 Пустое тело функции.
```

<a id="sym-1274889"></a>

## UE::CADKernel::ParametricMesherTool::FCrossZoneElement::FCrossZoneElement

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/ParametricFaceMesher.h, строка 50 · function

```
UE::CADKernel::ParametricMesherTool::FCrossZoneElement::FCrossZoneElement()
```

AST · строки 50–61

```
51 Инициализирует — : VertexId(-1) , VertexPoint2D(FVector2d::ZeroVector) , Tolerance3D(-1.) , Segment(nullptr) , OppositeVertexIndices(FPairOfIndex::Undefined) , OppositePoint2D(FVector2d::ZeroVector) , OppositeSegment(nullptr) , OppositePointCoordinate(-1.) , SquareThickness(-1.)
60 Пустое тело функции.
```

<a id="sym-1274890"></a>

## UE::CADKernel::ParametricMesherTool::FCrossZoneElement::Add

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/ParametricFaceMesher.h, строка 63 · function

```
void UE::CADKernel::ParametricMesherTool::FCrossZoneElement::Add(const FPairOfIndex & VertexIndices)
```

Передаёт управление OppositeVertexIndices.Add с аргументами VertexIndices. Сам вызов записан как отдельная инструкция.

AST · строки 63–66

```
65 Вызывает OppositeVertexIndices.Add(VertexIndices)
```

<a id="sym-1274891"></a>

## UE::CADKernel::ParametricMesherTool::FIntersectionTool::FIntersectionTool

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/ParametricFaceMesher.h, строка 79 · function

```
UE::CADKernel::ParametricMesherTool::FIntersectionTool::FIntersectionTool(const TArray<FEdgeSegment> & InSide1Segments,const TArray<FEdgeSegment> & InSide2Segments,int32 MaxCrossZoneElementCount)
```

AST · строки 79–84

```
80 Инициализирует — : Side1Segments(InSide1Segments) , Side2Segments(InSide2Segments)
83 Вызывает SelectedCrossZoneElement.Reserve(MaxCrossZoneElementCount)
```

<a id="sym-1274892"></a>

## UE::CADKernel::ParametricMesherTool::FIntersectionTool::IsIntersectSides

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/ParametricFaceMesher.h, строка 86 · function

```
bool UE::CADKernel::ParametricMesherTool::FIntersectionTool::IsIntersectSides(const FCrossZoneElement & CrossZoneElement)
```

AST · строки 86–94

```
88 Объявляет — FSegment2D CrossZoneSegment(CrossZoneElement.VertexPoint2D, CrossZoneElement.OppositePoint2D);
89 Если (IsIntersectSide(Side1Segments, CrossZoneSegment) || IsIntersectSide(Side2Segments, CrossZoneSegment) || IsIntersectCrossZoneElement(CrossZoneSegment))
91   Возвращает true
93 Возвращает false
```

<a id="sym-1274893"></a>

## UE::CADKernel::ParametricMesherTool::FIntersectionTool::AddCrossZoneElement

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/ParametricFaceMesher.h, строка 96 · function

```
void UE::CADKernel::ParametricMesherTool::FIntersectionTool::AddCrossZoneElement(FCrossZoneElement & Element)
```

Передаёт управление SelectedCrossZoneElement.Add с аргументами &Element. Сам вызов записан как отдельная инструкция.

AST · строки 96–99

```
98 Вызывает SelectedCrossZoneElement.Add(&Element)
```

<a id="sym-1274894"></a>

## UE::CADKernel::ParametricMesherTool::FIntersectionTool::IsIntersectSide

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/ParametricFaceMesher.h, строка 103 · function

```
bool UE::CADKernel::ParametricMesherTool::FIntersectionTool::IsIntersectSide(const TArray<FEdgeSegment> & Segments,const FSegment2D & CrossZoneSegment)
```

AST · строки 103–115

```
105 Перебор — for (const FEdgeSegment& Segment : Segments)
107   Объявляет — FSegment2D SideSegment(Segment.GetExtemity(Start), Segment.GetExtemity(End));
109   Если (DoIntersectInside(CrossZoneSegment, SideSegment))
111     Возвращает true
114 Возвращает false
```

<a id="sym-1274895"></a>

## UE::CADKernel::ParametricMesherTool::FIntersectionTool::IsIntersectCrossZoneElement

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/ParametricFaceMesher.h, строка 117 · function

```
bool UE::CADKernel::ParametricMesherTool::FIntersectionTool::IsIntersectCrossZoneElement(const FSegment2D & CrossZoneSegment)
```

AST · строки 117–129

```
119 Перебор — for (const FCrossZoneElement* Segment : SelectedCrossZoneElement)
121   Объявляет — FSegment2D SideSegment(Segment->VertexPoint2D, Segment->OppositePoint2D);
123   Если (DoIntersectInside(CrossZoneSegment, SideSegment))
125     Возвращает true
128 Возвращает false
```

<a id="sym-1274896"></a>

## UE::CADKernel::FParametricFaceMesher::FParametricFaceMesher

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/ParametricFaceMesher.h, строка 147 · prototype

```
UE::CADKernel::FParametricFaceMesher::FParametricFaceMesher(FTopologicalFace & Face,FModelMesh & InMeshModel,const FMeshingTolerances & InTolerances,bool bActivateThinZoneMeshing)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274858)

<a id="sym-1274897"></a>

## UE::CADKernel::FParametricFaceMesher::Mesh

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/ParametricFaceMesher.h, строка 149 · prototype

```
void UE::CADKernel::FParametricFaceMesher::Mesh()
```

[Разбор связанной реализации](symbols-1275.md#sym-1274859)

<a id="sym-1274898"></a>

## UE::CADKernel::FParametricFaceMesher::Mesh

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/ParametricFaceMesher.h, строка 153 · prototype

```
void UE::CADKernel::FParametricFaceMesher::Mesh(FTopologicalEdge & InEdge,bool bFinalMeshing=true)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274879)

<a id="sym-1274899"></a>

## UE::CADKernel::FParametricFaceMesher::Mesh

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/ParametricFaceMesher.h, строка 154 · prototype

```
void UE::CADKernel::FParametricFaceMesher::Mesh(FTopologicalVertex & Vertex)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274877)

<a id="sym-1274900"></a>

## UE::CADKernel::FParametricFaceMesher::MeshVerticesOfFace

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/ParametricFaceMesher.h, строка 155 · prototype

```
void UE::CADKernel::FParametricFaceMesher::MeshVerticesOfFace(FTopologicalFace & Face)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274878)

<a id="sym-1274901"></a>

## UE::CADKernel::FParametricFaceMesher::MeshPlanarFace

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/ParametricFaceMesher.h, строка 156 · prototype

```
bool UE::CADKernel::FParametricFaceMesher::MeshPlanarFace()
```

[Разбор связанной реализации](symbols-1275.md#sym-1274887)

<a id="sym-1274902"></a>

## UE::CADKernel::FParametricFaceMesher::MeshFaceLoops

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/ParametricFaceMesher.h, строка 158 · prototype

```
void UE::CADKernel::FParametricFaceMesher::MeshFaceLoops()
```

[Разбор связанной реализации](symbols-1275.md#sym-1274876)

<a id="sym-1274903"></a>

## UE::CADKernel::FParametricFaceMesher::ApplyEdgeCriteria

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/ParametricFaceMesher.h, строка 161 · prototype

```
void UE::CADKernel::FParametricFaceMesher::ApplyEdgeCriteria(FTopologicalEdge & Edge)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274885)

<a id="sym-1274904"></a>

## UE::CADKernel::FParametricFaceMesher::GenerateCloud

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/ParametricFaceMesher.h, строка 166 · prototype

```
bool UE::CADKernel::FParametricFaceMesher::GenerateCloud()
```

[Разбор связанной реализации](symbols-1275.md#sym-1274860)

Комментарий исходника

```
@return false if the process fails i.e. the grid is degenerated or else.
```

<a id="sym-1274905"></a>

## UE::CADKernel::FParametricFaceMesher::MeshThinZones

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/ParametricFaceMesher.h, строка 178 · prototype

```
void UE::CADKernel::FParametricFaceMesher::MeshThinZones()
```

[Разбор связанной реализации](symbols-1275.md#sym-1274866)

Комментарий исходника

```
Main methode
```

<a id="sym-1274906"></a>

## UE::CADKernel::FParametricFaceMesher::MeshThinZones

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/ParametricFaceMesher.h, строка 179 · prototype

```
void UE::CADKernel::FParametricFaceMesher::MeshThinZones(TArray<FThinZone2D * > & ThinZones)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274867)

<a id="sym-1274907"></a>

## UE::CADKernel::FParametricFaceMesher::SortThinZoneSides

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/ParametricFaceMesher.h, строка 185 · prototype

```
void UE::CADKernel::FParametricFaceMesher::SortThinZoneSides(TArray<FThinZone2D * > & ThinZones)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274863)

Комментарий исходника

```
Check that in one edge with further thin zones, the edge is for all zone in the same side otherwise, fix it
Zone with conflicts will be saved in a waiting list
```

<a id="sym-1274908"></a>

## UE::CADKernel::FParametricFaceMesher::MeshThinZones

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/ParametricFaceMesher.h, строка 187 · prototype

```
void UE::CADKernel::FParametricFaceMesher::MeshThinZones(TArray<FTopologicalEdge * > & EdgesToMesh,const bool bFinalMeshing)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274861)

<a id="sym-1274909"></a>

## UE::CADKernel::FParametricFaceMesher::MeshThinZoneSide

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/ParametricFaceMesher.h, строка 189 · prototype

```
void UE::CADKernel::FParametricFaceMesher::MeshThinZoneSide(FThinZoneSide & Side,bool bFinalMeshing)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274886)

<a id="sym-1274910"></a>

## UE::CADKernel::FParametricFaceMesher::DefineImposedCuttingPointsBasedOnOtherSideMesh

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/ParametricFaceMesher.h, строка 190 · prototype

```
void UE::CADKernel::FParametricFaceMesher::DefineImposedCuttingPointsBasedOnOtherSideMesh(FThinZoneSide & SideToConstrain)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274870)

<a id="sym-1274911"></a>

## UE::CADKernel::FParametricFaceMesher::DisplayMeshOfFaceLoop

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/ParametricFaceMesher.h, строка 193 · prototype

```
void UE::CADKernel::FParametricFaceMesher::DisplayMeshOfFaceLoop()
```

Реализация для этой записи пока не установлена.

<a id="sym-1274912"></a>

## UE::CADKernel::FParametricFaceMesher::DisplayThinZoneEdges

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/ParametricFaceMesher.h, строка 194 · prototype

```
void UE::CADKernel::FParametricFaceMesher::DisplayThinZoneEdges(const TCHAR * Text,TArray<FTopologicalEdge * > & Edges,EVisuProperty Color,EVisuProperty Color2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1274913"></a>

## UE::CADKernel::FMesher::FMesher

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/ParametricMesher.cpp, строка 27 · function

```
UE::CADKernel::FMesher::FMesher(FModelMesh & InMeshModel,double InGeometricTolerance,bool bActivateThinZoneMeshing)
```

AST · строки 27–34

```
28 Инициализирует — : GeometricTolerance(InGeometricTolerance) #if CADKERNEL_THINZONE , bThinZoneMeshing(bActivateThinZoneMeshing) #endif , MeshModel(InMeshModel)
33 Пустое тело функции.
```

<a id="sym-1274914"></a>

## UE::CADKernel::FMesher::MeshEntities

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/ParametricMesher.cpp, строка 36 · function

```
void UE::CADKernel::FMesher::MeshEntities(TArray<FTopologicalShapeEntity * > & InEntities)
```

AST · строки 36–40

```
38 Объявляет — FParametricMesher Mesher(MeshModel, GeometricTolerance, bThinZoneMeshing);
39 Вызывает Mesher.MeshEntities(InEntities)
```

<a id="sym-1274915"></a>

## UE::CADKernel::FParametricMesher::FParametricMesher

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/ParametricMesher.cpp, строка 43 · function

```
UE::CADKernel::FParametricMesher::FParametricMesher(FModelMesh & InMeshModel,double GeometricTolerance,bool bActivateThinZoneMeshing)
```

AST · строки 43–50

```
44 Инициализирует — : Tolerances(GeometricTolerance) #if CADKERNEL_THINZONE , bThinZoneMeshing(bActivateThinZoneMeshing) #endif , MeshModel(InMeshModel)
49 Пустое тело функции.
```

<a id="sym-1274916"></a>

## UE::CADKernel::FParametricMesher::MeshEntities

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/ParametricMesher.cpp, строка 52 · function

```
void UE::CADKernel::FParametricMesher::MeshEntities(TArray<FTopologicalShapeEntity * > & InEntities)
```

AST · строки 52–109

```
54 Объявляет — int32 FaceCount = 0;
56 Перебор — for (FTopologicalFace* Face : Faces)
58   Если (Face == nullptr)
60     Переходит к следующей итерации — continue;
62   Вызывает Face->SetMarker1()
66 Перебор — for (FTopologicalShapeEntity* TopologicalEntity : InEntities)
68   Если (TopologicalEntity == nullptr)
70     Переходит к следующей итерации — continue;
72   Обновляет FaceCount операцией += с TopologicalEntity->FaceCount()
73   Вызывает TopologicalEntity->ResetMarkersRecursively()
75 Вызывает Faces.Reserve(Faces.Num() + FaceCount)
77 Перебор — for (FTopologicalFace* Face : Faces)
79   Если (Face == nullptr)
81     Переходит к следующей итерации — continue;
83   Вызывает Face->ResetMarkers()
87 Перебор — for (FTopologicalShapeEntity* TopologicalEntity : InEntities)
89   Если (TopologicalEntity == nullptr)
91     Переходит к следующей итерации — continue;
94   Вызывает TopologicalEntity->PropagateBodyOrientation()
95   Вызывает TopologicalEntity->GetFaces(Faces)
98 Перебор — for (FTopologicalFace* Face : Faces)
100   Если (Face == nullptr)
102     Переходит к следующей итерации — continue;
104   Вызывает Face->ResetMarkers()
107 Вызывает PreMeshingTasks()
108 Вызывает MeshEntities()
```

<a id="sym-1274917"></a>

## UE::CADKernel::FParametricMesher::PreMeshingTasks

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/ParametricMesher.cpp, строка 111 · function

```
void UE::CADKernel::FParametricMesher::PreMeshingTasks()
```

AST · строки 111–134

```
113 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ParametricMesher::PreMeshingTasks)
115 Объявляет — const TArray<TSharedPtr<FCriterion>>& Criteria = GetMeshModel().GetCriteria();
120 Объявляет — const double MeshingTolerance = Tolerances.MeshingTolerance;
121 Объявляет — bool bThinZone = bThinZoneMeshing;
122 Перебор — for (FTopologicalFace* Face : Faces)
124   Если (Face == nullptr || Face->IsNotMeshable())
126     Переходит к следующей итерации — continue;
128   Вызывает ApplyFaceCriteria(*Face, Criteria, MeshingTolerance, bThinZone)
129   Если (!Face->IsDeletedOrDegenerated())
131     Вызывает Face->ComputeSurfaceSideProperties()
```

<a id="sym-1274918"></a>

## UE::CADKernel::FParametricMesher::MeshEntities

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/ParametricMesher.cpp, строка 136 · function

```
void UE::CADKernel::FParametricMesher::MeshEntities()
```

AST · строки 136–158

```
138 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ParametricMesher::MeshEntities)
144 Объявляет — TArray<ParametricMesherTool::FCostToFace> QuadTrimmedSurfaceSet;
146 Если (Faces.Num() > 1)
148   Объявляет — TArray<FTopologicalFace*> OtherEntities;
150   Вызывает IsolateQuadFace(QuadTrimmedSurfaceSet, OtherEntities)
157 Вызывает MeshSurfaceByFront(QuadTrimmedSurfaceSet)
```

<a id="sym-1274919"></a>

## UE::CADKernel::FParametricMesher::ApplyFaceCriteria

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/ParametricMesher.cpp, строка 160 · function

```
void UE::CADKernel::FParametricMesher::ApplyFaceCriteria(FTopologicalFace & Face,const TArray<TSharedPtr<FCriterion>> & Criteria,const double MeshingTolerance,bool bThinZoneMeshing)
```

AST · строки 160–214

```
162 Если (Face.IsApplyCriteria())
164   Завершает вызов без значения
167 Если (!Face.ComputeCriteriaGridSampling())
170   Завершает вызов без значения
173 Объявляет — FCriteriaGrid Grid(Face);
174 Вызывает Grid.ComputeFaceMinMaxThicknessAlongIso()
176 Если (Grid.CheckIfIsDegenerate())
178   Вызывает Face.Remove()
179   Завершает вызов без значения
182 Вызывает Face.InitDeltaUs()
183 Вызывает Face.ApplyCriteria(Criteria, Grid)
185 Если (bThinZoneMeshing)
187   Вызывает Grid.ScaleGrid()
189   Объявляет — FThinZone2DFinder ThinZoneFinder(Grid, Face);
194   Объявляет — constexpr double ElementRatio = 3.;
195   Объявляет — const double SizeVsElementLength = Face.GetEstimatedMinimalElementLength() / ElementRatio;
197   Объявляет — const double FaceSize = Grid.GetCharacteristicThicknessOfFace();
198   Объявляет — const double SizeVsLoop = FaceSize / (double)Face.LoopCount();
200   Объявляет — const double SizeVsThickness = FaceSize / MeshConst::ElementRatioVsThickness;
202   Объявляет — const bool bHasThinZones = ThinZoneFinder.SearchThinZones(FMath::Max(FMath::Min3(SizeVsElementLength, SizeVsLoop, SizeVsThickness), MeshingTolerance));
203   Если (bHasThinZones)
205     Вызывает Face.SetHasThinZoneMarker()
206     Вызывает Face.MoveThinZones(ThinZoneFinder.GetThinZones())
210 Если (Face.IsDegenerated())
212   Вызывает Face.Remove()
```

<a id="sym-1274920"></a>

## UE::CADKernel::FParametricMesher::ApplyEdgeCriteria

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/ParametricMesher.cpp, строка 216 · function

```
void UE::CADKernel::FParametricMesher::ApplyEdgeCriteria(FTopologicalEdge & Edge)
```

AST · строки 216–254

```
218 Объявляет — FTopologicalEdge& ActiveEdge = *Edge.GetLinkActiveEdge();
220 Если (Edge.Length() < Edge.GetTolerance3D())
222   Вызывает Edge.SetAsDegenerated()
225 Если (ActiveEdge.IsApplyCriteria())
227   Завершает вызов без значения
230 Вызывает Edge.ComputeCrossingPointCoordinates()
231 Вызывает Edge.InitDeltaUs()
232 Объявляет — const TArray<double>& CrossingPointUs = Edge.GetCrossingPointUs();
234 Объявляет — TArray<double> Coordinates;
235 Вызывает Coordinates.SetNum(CrossingPointUs.Num() * 2 - 1)
236 Записывает в Coordinates[0] значение CrossingPointUs[0]
237 Цикл — for (int32 ICuttingPoint = 1; ICuttingPoint < Edge.GetCrossingPointUs().Num(); ICuttingPoint++)
239   Записывает в Coordinates[2 * ICuttingPoint - 1] значение (CrossingPointUs[ICuttingPoint - 1] + CrossingPointUs[ICuttingPoint]) * 0.5
240   Записывает в Coordinates[2 * ICuttingPoint] значение CrossingPointUs[ICuttingPoint]
243 Объявляет — TArray<FCurvePoint> Points3D;
244 Вызывает Edge.EvaluatePoints(Coordinates, 0, Points3D)
246 Объявляет — const TArray<TSharedPtr<FCriterion>>& Criteria = GetMeshModel().GetCriteria();
247 Перебор — for (const TSharedPtr<FCriterion>& Criterion : Criteria)
249   Вызывает Criterion->ApplyOnEdgeParameters(Edge, CrossingPointUs, Points3D)
252 Вызывает Edge.SetApplyCriteriaMarker()
253 Вызывает ActiveEdge.SetApplyCriteriaMarker()
```

<a id="sym-1274921"></a>

## UE::CADKernel::FParametricMesher::Mesh

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/ParametricMesher.cpp, строка 256 · function

```
void UE::CADKernel::FParametricMesher::Mesh(FTopologicalFace & Face)
```

AST · строки 256–260

```
258 Объявляет — FParametricFaceMesher FaceMesher(Face, MeshModel, Tolerances, bThinZoneMeshing);
259 Вызывает FaceMesher.Mesh()
```

<a id="sym-1274922"></a>

## UE::CADKernel::FParametricMesher::IsolateQuadFace

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/ParametricMesher.cpp, строка 262 · function

```
void UE::CADKernel::FParametricMesher::IsolateQuadFace(TArray<ParametricMesherTool::FCostToFace> & QuadSurfaces,TArray<FTopologicalFace * > & OtherSurfaces) const
```

AST · строки 262–315

```
264 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ParametricMesher::IsolateQuadFace)
266 Объявляет — TArray<FTopologicalFace*> FlatQuadsAndTriangles;
267 Вызывает FlatQuadsAndTriangles.Reserve(Faces.Num())
268 Вызывает QuadSurfaces.Reserve(Faces.Num() * 2)
269 Вызывает OtherSurfaces.Reserve(Faces.Num())
271 Перебор — for (FTopologicalFace* FacePtr : Faces)
273   Если (FacePtr == nullptr)
275     Переходит к следующей итерации — continue;
278   Объявляет — FTopologicalFace& Face = *FacePtr;
279   Вызывает Face.DefineSurfaceType()
280   Выбор ветви — switch (Face.GetQuadType())
282     Ветка EQuadType::Quadrangular
283       Объявляет — double LocalMinCurvature;
284       Объявляет — double LocalMaxCurvature;
285       Вызывает FMath::GetMinMax(Face.GetCurvature(EIso::IsoU).Max, Face.GetCurvature(EIso::IsoV).Max, LocalMinCurvature, LocalMaxCurvature)
286       Если (LocalMaxCurvature > MeshConst::MinCurvature)
288         Вызывает QuadSurfaces.Emplace(LocalMaxCurvature, &Face)
289         Если (LocalMinCurvature > MeshConst::MinCurvature)
291           Вызывает QuadSurfaces.Emplace(LocalMinCurvature, &Face)
294       Иначе
296         Вызывает FlatQuadsAndTriangles.Add(&Face)
297         Вызывает OtherSurfaces.Add(&Face)
299       Выходит из ближайшего цикла или switch — break;
300     Ветка EQuadType::Triangular
301       Вызывает FlatQuadsAndTriangles.Add(&Face)
302       Вызывает OtherSurfaces.Add(&Face)
303       Выходит из ближайшего цикла или switch — break;
304     Ветка EQuadType::Unset
305     Ветка default
306       Вызывает OtherSurfaces.Add(&Face)
310 Вызывает Algo::Sort(QuadSurfaces, [](ParametricMesherTool::FCostToFace& SurfaceA, ParametricMesherTool::FCostToFace& SurfaceB) { return (SurfaceA.Cost > SurfaceB.Cost); } )
```

<a id="sym-1274923"></a>

## UE::CADKernel::FParametricMesher::IsolateQuadFace::__anon47a281f10102

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/ParametricMesher.cpp, строка 311 · function

```
UE::CADKernel::FParametricMesher::IsolateQuadFace::__anon47a281f10102(ParametricMesherTool::FCostToFace& SurfaceA, ParametricMesherTool::FCostToFace& SurfaceB)
```

Лямбда AST · строки 311–313

```
310 Захват лямбды — []
312 Возвращает (SurfaceA.Cost > SurfaceB.Cost)
```

<a id="sym-1274924"></a>

## UE::CADKernel::FParametricMesher::LinkQuadSurfaceForMesh

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/ParametricMesher.cpp, строка 317 · function

```
void UE::CADKernel::FParametricMesher::LinkQuadSurfaceForMesh(TArray<ParametricMesherTool::FCostToFace> & QuadTrimmedSurfaceSet,TArray<TArray<FTopologicalFace * >> & OutStrips)
```

AST · строки 317–476

```
319 Объявляет — const double GeometricTolerance = 20. * MeshModel.GetGeometricTolerance();
321 Вызывает OutStrips.Reserve(QuadTrimmedSurfaceSet.Num())
323 Перебор — for (ParametricMesherTool::FCostToFace& Quad : QuadTrimmedSurfaceSet)
325   Объявляет — FTopologicalFace* Face = Quad.Face;
326   Объявляет — const FSurfaceCurvature& Curvatures = Face->GetCurvatures();
328   Объявляет — EIso Axe = (!RealCompare(Quad.Cost, Curvatures[EIso::IsoU].Max)) ? EIso::IsoU : EIso::IsoV;
330   Если (Axe == EIso::IsoU)
332     Если (Face->HasMarker1())
334       Переходит к следующей итерации — continue;
336     Вызывает Face->SetMarker1()
338   Иначе
340     Если (Face->HasMarker2())
342       Переходит к следующей итерации — continue;
344     Вызывает Face->SetMarker2()
347   Объявляет — TArray<FTopologicalFace*>* QuadStrip = &OutStrips.Emplace_GetRef();
348   Вызывает QuadStrip->Reserve(QuadTrimmedSurfaceSet.Num())
349   Вызывает QuadStrip->Add(Face)
351   Объявляет — const TArray<FEdge2DProperties>& SideProperties = Face->GetSideProperties();
353   Объявляет — int32 StartSideIndex = 0;
354   Цикл — for (; StartSideIndex < 4; StartSideIndex++)
356     Если (SideProperties[StartSideIndex].IsoType == Axe)
358       Выходит из ближайшего цикла или switch — break;
361   Если (StartSideIndex == 4)
363     Переходит к следующей итерации — continue;
366   Объявляет — bool bFirstStep = true;
367   Объявляет — int32 SideIndex = StartSideIndex;
369   Цикл с условием — while (Face)
371     Объявляет — int32 EdgeIndex = Face->GetStartEdgeIndexOfSide(SideIndex);
372     Объявляет — double SideLength = Face->GetSideProperties()[SideIndex].Length3D;
373     Объявляет — TSharedPtr<FTopologicalEdge> Edge = Face->GetLoops()[0]->GetEdges()[EdgeIndex].Entity;
375     Записывает в Face значение nullptr
376     Объявляет — FTopologicalEdge* NextEdge = Edge->GetFirstTwinEdge();
377     Если (NextEdge)
379       Записывает в Face значение NextEdge->GetLoop()->GetFace()
382     Если (Face && (Face->GetQuadType() == EQuadType::Quadrangular || Face->GetQuadType() == EQuadType::Triangular))
385       Объявляет — int32 LocalEdgeIndex = Face->GetLoops()[0]->GetEdgeIndex(*NextEdge);
386       Записывает в SideIndex значение Face->GetSideIndex(LocalEdgeIndex)
387       Объявляет — double OtherSideLength = Face->GetSideProperties()[SideIndex].Length3D;
389       Вызывает FMath::GetMinMax(OtherSideLength, SideLength)
390       Если (SideLength - OtherSideLength > GeometricTolerance)
392         Записывает в Face значение nullptr
395     Иначе
397       Записывает в Face значение nullptr
400     Если (Face)
403       Объявляет — const TArray<FEdge2DProperties>& LocalSideProperties = Face->GetSideProperties();
404       Если (LocalSideProperties[SideIndex].IsoType == EIso::IsoU)
406         Если (Face->HasMarker1())
408           Записывает в Face значение nullptr
410         Иначе
412           Вызывает Face->SetMarker1()
415       Иначе
417         Если (Face->HasMarker2())
419           Записывает в Face значение nullptr
421         Иначе
423           Вызывает Face->SetMarker2()
428     Если (Face)
431       Если (Face->GetQuadType() != EQuadType::Other)
433         Вызывает QuadStrip->Add(Face)
436       Если (Face->GetQuadType() == EQuadType::Triangular)
439         Записывает в Face значение nullptr
443     Если (!Face)
445       Если (bFirstStep)
447         Записывает в bFirstStep значение false
448         Записывает в Face значение (*QuadStrip)[0]
449         Записывает в SideIndex значение (StartSideIndex + 2) % 4
450         Переходит к следующей итерации — continue;
452       Иначе
454         Выходит из ближайшего цикла или switch — break;
459     Записывает в SideIndex значение (SideIndex + 2) % 4
462   Если (QuadStrip->Num() == 1)
464     Вызывает OutStrips.Pop()
468 Перебор — for (FTopologicalFace* Face : Faces)
470   Если (Face == nullptr)
472     Переходит к следующей итерации — continue;
474   Вызывает Face->ResetMarkers()
```

<a id="sym-1274925"></a>

## UE::CADKernel::FParametricMesher::MeshSurfaceByFront

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/ParametricMesher.cpp, строка 478 · function

```
void UE::CADKernel::FParametricMesher::MeshSurfaceByFront(TArray<ParametricMesherTool::FCostToFace> & QuadTrimmedSurfaceSet)
```

AST · строки 478–696

```
484 Перебор — for (FTopologicalFace* Face : Faces)
486   Если (Face == nullptr || Face->IsDeletedOrDegenerated())
488     Переходит к следующей итерации — continue;
490   Вызывает Face->SetWaitingMarker()
493 Объявляет — const double GeometricTolerance = 20. * MeshModel.GetGeometricTolerance();
495 Объявляет — TArray<FTopologicalFace*> CandidateFacesForMesh;
496 Вызывает CandidateFacesForMesh.Reserve(100)
498 Объявляет — TArray<FTopologicalFace*> SecondChoiceOfCandidateFacesForMesh;
499 Вызывает SecondChoiceOfCandidateFacesForMesh.Reserve(100)
501 Объявляет — static bool bStop = false;
503 Объявляет — TFunction<void(FTopologicalFace&)> MeshFace = [&](FTopologicalFace& Face) { Mesh(Face); if (Face.HasMarker1()) { CandidateFacesForMesh.RemoveSingle(&Face); } if (Face.HasMarker2()) { SecondChoiceOfCandidateFacesForMesh.RemoveSingle(&Face); } const TSharedPtr<FTopologicalLoop>& Loop = Face.GetLoops()[0]; for (const FOrientedEdge& OrientedEdge : Loop->GetEdges()) { const FTopologicalEdge& Edge = *OrientedEdge.Entity; Edge.SetMarker1(); for (FTopologicalEdge* NextEdge : Edge.GetTwinEntities()) { if (NextEdge->HasMarker1()) { continue; } FTopologicalFace* NextFace = NextEdge->GetFace(); if ((NextFace == nullptr) || !NextFace->IsWaiting()) { // not in the scope of surface to mesh continue; } int32 EdgeIndex; int32 LoopIndex; NextFace->GetEdgeIndex(*NextEdge, LoopIndex, EdgeIndex); if (LoopIndex > 0) { continue; } int32 SideIndex = NextFace->GetSideIndex(*NextEdge); if (SideIndex == -1) { // The face is not a quad continue; } FEdge2DProperties& SideProperty = NextFace->GetSideProperty(SideIndex); double EdgeLength = NextEdge->Length(); SideProperty.MeshedLength += EdgeLength; NextFace->AddMeshedLength(EdgeLength); if ((SideProperty.Length3D - SideProperty.MeshedLength) < GeometricTolerance) { if (!SideProperty.bIsMesh) { SideProperty.bIsMesh = true; NextFace->MeshedSideNum()++; } if (!NextFace->HasMarker1()) { NextFace->SetMarker1(); CandidateFacesForMesh.Add(NextFace); } } else { if (!NextFace->HasMarker2()) { NextFace->SetMarker2(); SecondChoiceOfCandidateFacesForMesh.Add(NextFace); } } } } };
582 Объявляет — TFunction<void(FTopologicalFace&)> MeshFacesByFront = [&](FTopologicalFace& Face) { if (Face.IsNotMeshable()) { return; } MeshFace(Face); while (CandidateFacesForMesh.Num() || SecondChoiceOfCandidateFacesForMesh.Num()) { // the candidate are sorted according to the number of meshed side Algo::Sort(CandidateFacesForMesh, [](FTopologicalFace* Surface1, FTopologicalFace* Surface2) { return Surface1->MeshedSideNum() > Surface2->MeshedSideNum(); }); int32 IndexOfBestCandidate = -1; double CandidateMeshedSideRatio = 0; // The first choice will be done in the first set of surface with the max meshed side numbers. if (CandidateFacesForMesh.Num()) { int32 MaxMeshedSideNum = CandidateFacesForMesh[0]->MeshedSideNum(); // next face with side well meshed are preferred int32 Index = 0; for (; Index < CandidateFacesForMesh.Num(); ++Index) { FTopologicalFace* CandidateSurface = CandidateFacesForMesh[Index]; if (CandidateSurface->IsNotMeshable()) { CandidateFacesForMesh.RemoveAt(Index); --Index; continue; } if (CandidateSurface->MeshedSideNum() < MaxMeshedSideNum) { break; } if (CandidateMeshedSideRatio < CandidateSurface->MeshedSideRatio()) { CandidateMeshedSideRatio = CandidateSurface->MeshedSideRatio(); IndexOfBestCandidate = Index; } } // if no candidate has been selected, the choice is done on all next surfaces if (IndexOfBestCandidate == -1) { for (; Index < CandidateFacesForMesh.Num(); ++Index) { FTopologicalFace* CandidateSurface = CandidateFacesForMesh[Index]; if (CandidateSurface->IsNotMeshable()) { CandidateFacesForMesh.RemoveAt(Index); --Index; continue; } if (CandidateMeshedSideRatio < CandidateSurface->MeshedSideRatio()) { CandidateMeshedSideRatio = CandidateSurface->MeshedSideRatio(); IndexOfBestCandidate = Index; } } } if (IndexOfBestCandidate >= 0) { MeshFace(*CandidateFacesForMesh[IndexOfBestCandidate]); continue; } } for (int32 Index = 0; Index < SecondChoiceOfCandidateFacesForMesh.Num(); ++Index) { FTopologicalFace* CandidateSurface = SecondChoiceOfCandidateFacesForMesh[Index]; if (CandidateSurface->IsNotMeshable()) { SecondChoiceOfCandidateFacesForMesh.RemoveAt(Index); --Index; continue; } if (CandidateMeshedSideRatio < CandidateSurface->MeshedSideRatio()) { CandidateMeshedSideRatio = CandidateSurface->MeshedSideRatio(); IndexOfBestCandidate = Index; } } if (IndexOfBestCandidate >= 0) { MeshFace(*SecondChoiceOfCandidateFacesForMesh[IndexOfBestCandidate]); } } };
681 Перебор — for (const ParametricMesherTool::FCostToFace& Quad : QuadTrimmedSurfaceSet)
683   Объявляет — FTopologicalFace* Face = Quad.Face;
684   Вызывает MeshFacesByFront(*Face)
688 Перебор — for (FTopologicalFace* Face : Faces)
690   Если (Face != nullptr && Face->IsMeshable())
692     Вызывает MeshFacesByFront(*Face)
```

<a id="sym-1274926"></a>

## UE::CADKernel::FParametricMesher::MeshSurfaceByFront::__anon47a281f10202

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/ParametricMesher.cpp, строка 504 · function

```
UE::CADKernel::FParametricMesher::MeshSurfaceByFront::__anon47a281f10202(FTopologicalFace& Face)
```

Лямбда AST · строки 504–580

```
503 Захват лямбды — [&]
505 Вызывает Mesh(Face)
507 Если (Face.HasMarker1())
509   Вызывает CandidateFacesForMesh.RemoveSingle(&Face)
511 Если (Face.HasMarker2())
513   Вызывает SecondChoiceOfCandidateFacesForMesh.RemoveSingle(&Face)
516 Объявляет — const TSharedPtr<FTopologicalLoop>& Loop = Face.GetLoops()[0];
517 Перебор — for (const FOrientedEdge& OrientedEdge : Loop->GetEdges())
519   Объявляет — const FTopologicalEdge& Edge = *OrientedEdge.Entity;
520   Вызывает Edge.SetMarker1()
522   Перебор — for (FTopologicalEdge* NextEdge : Edge.GetTwinEntities())
524     Если (NextEdge->HasMarker1())
526       Переходит к следующей итерации — continue;
529     Объявляет — FTopologicalFace* NextFace = NextEdge->GetFace();
530     Если ((NextFace == nullptr) || !NextFace->IsWaiting())
533       Переходит к следующей итерации — continue;
536     Объявляет — int32 EdgeIndex;
537     Объявляет — int32 LoopIndex;
538     Вызывает NextFace->GetEdgeIndex(*NextEdge, LoopIndex, EdgeIndex)
539     Если (LoopIndex > 0)
541       Переходит к следующей итерации — continue;
544     Объявляет — int32 SideIndex = NextFace->GetSideIndex(*NextEdge);
545     Если (SideIndex == -1)
548       Переходит к следующей итерации — continue;
551     Объявляет — FEdge2DProperties& SideProperty = NextFace->GetSideProperty(SideIndex);
553     Объявляет — double EdgeLength = NextEdge->Length();
554     Обновляет SideProperty.MeshedLength операцией += с EdgeLength
555     Вызывает NextFace->AddMeshedLength(EdgeLength)
556     Если ((SideProperty.Length3D - SideProperty.MeshedLength) < GeometricTolerance)
558       Если (!SideProperty.bIsMesh)
560         Записывает в SideProperty.bIsMesh значение true
561         Операция — NextFace->MeshedSideNum()++
564       Если (!NextFace->HasMarker1())
566         Вызывает NextFace->SetMarker1()
567         Вызывает CandidateFacesForMesh.Add(NextFace)
570     Иначе
572       Если (!NextFace->HasMarker2())
574         Вызывает NextFace->SetMarker2()
575         Вызывает SecondChoiceOfCandidateFacesForMesh.Add(NextFace)
```

<a id="sym-1274927"></a>

## UE::CADKernel::FParametricMesher::MeshSurfaceByFront::__anon47a281f10302

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/ParametricMesher.cpp, строка 583 · function

```
UE::CADKernel::FParametricMesher::MeshSurfaceByFront::__anon47a281f10302(FTopologicalFace& Face)
```

Лямбда AST · строки 583–678

```
582 Захват лямбды — [&]
584 Если (Face.IsNotMeshable())
586   Завершает вызов без значения
589 Вызывает MeshFace(Face)
591 Цикл с условием — while (CandidateFacesForMesh.Num() || SecondChoiceOfCandidateFacesForMesh.Num())
594   Вызывает Algo::Sort(CandidateFacesForMesh, [](FTopologicalFace* Surface1, FTopologicalFace* Surface2) { return Surface1->MeshedSideNum() > Surface2->MeshedSideNum(); })
596   Объявляет — int32 IndexOfBestCandidate = -1;
597   Объявляет — double CandidateMeshedSideRatio = 0;
600   Если (CandidateFacesForMesh.Num())
602     Объявляет — int32 MaxMeshedSideNum = CandidateFacesForMesh[0]->MeshedSideNum();
605     Объявляет — int32 Index = 0;
606     Цикл — for (; Index < CandidateFacesForMesh.Num(); ++Index)
608       Объявляет — FTopologicalFace* CandidateSurface = CandidateFacesForMesh[Index];
609       Если (CandidateSurface->IsNotMeshable())
611         Вызывает CandidateFacesForMesh.RemoveAt(Index)
612         Операция — --Index
613         Переходит к следующей итерации — continue;
616       Если (CandidateSurface->MeshedSideNum() < MaxMeshedSideNum)
618         Выходит из ближайшего цикла или switch — break;
621       Если (CandidateMeshedSideRatio < CandidateSurface->MeshedSideRatio())
623         Записывает в CandidateMeshedSideRatio значение CandidateSurface->MeshedSideRatio()
624         Записывает в IndexOfBestCandidate значение Index
629     Если (IndexOfBestCandidate == -1)
631       Цикл — for (; Index < CandidateFacesForMesh.Num(); ++Index)
633         Объявляет — FTopologicalFace* CandidateSurface = CandidateFacesForMesh[Index];
634         Если (CandidateSurface->IsNotMeshable())
636           Вызывает CandidateFacesForMesh.RemoveAt(Index)
637           Операция — --Index
638           Переходит к следующей итерации — continue;
641         Если (CandidateMeshedSideRatio < CandidateSurface->MeshedSideRatio())
643           Записывает в CandidateMeshedSideRatio значение CandidateSurface->MeshedSideRatio()
644           Записывает в IndexOfBestCandidate значение Index
649     Если (IndexOfBestCandidate >= 0)
651       Вызывает MeshFace(*CandidateFacesForMesh[IndexOfBestCandidate])
652       Переходит к следующей итерации — continue;
656   Цикл — for (int32 Index = 0; Index < SecondChoiceOfCandidateFacesForMesh.Num(); ++Index)
658     Объявляет — FTopologicalFace* CandidateSurface = SecondChoiceOfCandidateFacesForMesh[Index];
659     Если (CandidateSurface->IsNotMeshable())
661       Вызывает SecondChoiceOfCandidateFacesForMesh.RemoveAt(Index)
662       Операция — --Index
663       Переходит к следующей итерации — continue;
666     Если (CandidateMeshedSideRatio < CandidateSurface->MeshedSideRatio())
668       Записывает в CandidateMeshedSideRatio значение CandidateSurface->MeshedSideRatio()
669       Записывает в IndexOfBestCandidate значение Index
673   Если (IndexOfBestCandidate >= 0)
675     Вызывает MeshFace(*SecondChoiceOfCandidateFacesForMesh[IndexOfBestCandidate])
```

<a id="sym-1274928"></a>

## UE::CADKernel::FParametricMesher::MeshSurfaceByFront::__anon47a281f10302::__anon47a281f10402

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/ParametricMesher.cpp, строка 594 · function

```
UE::CADKernel::FParametricMesher::MeshSurfaceByFront::__anon47a281f10302::__anon47a281f10402(FTopologicalFace* Surface1, FTopologicalFace* Surface2)
```

Лямбда AST · строки 594–594

```
594 Захват лямбды — []
594 Возвращает Surface1->MeshedSideNum() > Surface2->MeshedSideNum()
```

<a id="sym-1274929"></a>

## UE::CADKernel::ParametricMesherTool::FCostToFace::FCostToFace

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/ParametricMesher.h, строка 28 · function

```
UE::CADKernel::ParametricMesherTool::FCostToFace::FCostToFace(double NewCost,FTopologicalFace * NewFace)
```

AST · строки 28–32

```
29 Инициализирует — : Cost(NewCost) , Face(NewFace)
31 Пустое тело функции.
```

<a id="sym-1274930"></a>

## UE::CADKernel::FParametricMesher::FParametricMesher

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/ParametricMesher.h, строка 57 · prototype

```
UE::CADKernel::FParametricMesher::FParametricMesher(FModelMesh & InMeshModel,double GeometricTolerance,bool bActivateThinZoneMeshing)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274915)

<a id="sym-1274931"></a>

## UE::CADKernel::FParametricMesher::GetMeshModel

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/ParametricMesher.h, строка 59 · function

```
const FModelMesh & UE::CADKernel::FParametricMesher::GetMeshModel() const
```

Границы Ctags · строки 59–62

```
61 Возвращает MeshModel
```

<a id="sym-1274932"></a>

## UE::CADKernel::FParametricMesher::GetMeshModel

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/ParametricMesher.h, строка 64 · function

```
FModelMesh & UE::CADKernel::FParametricMesher::GetMeshModel()
```

Границы Ctags · строки 64–67

```
66 Возвращает MeshModel
```

<a id="sym-1274933"></a>

## UE::CADKernel::FParametricMesher::MeshEntities

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/ParametricMesher.h, строка 69 · prototype

```
void UE::CADKernel::FParametricMesher::MeshEntities(TArray<FTopologicalShapeEntity * > & InEntities)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274916)

<a id="sym-1274934"></a>

## UE::CADKernel::FParametricMesher::MeshEntity

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/ParametricMesher.h, строка 71 · function

```
void UE::CADKernel::FParametricMesher::MeshEntity(FTopologicalShapeEntity & InEntity)
```

AST · строки 71–76

```
73 Объявляет — TArray<FTopologicalShapeEntity*> Entities;
74 Вызывает Entities.Add(&InEntity)
75 Вызывает MeshEntities(Entities)
```

<a id="sym-1274935"></a>

## UE::CADKernel::FParametricMesher::Mesh

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/ParametricMesher.h, строка 78 · prototype

```
void UE::CADKernel::FParametricMesher::Mesh(FTopologicalFace & Face)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274921)

<a id="sym-1274936"></a>

## UE::CADKernel::FParametricMesher::PreMeshingTasks

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/ParametricMesher.h, строка 99 · prototype

```
void UE::CADKernel::FParametricMesher::PreMeshingTasks()
```

[Разбор связанной реализации](symbols-1275.md#sym-1274917)

Комментарий исходника

```
ApplyFaceCriteria, ComputeSurfaceSideProperties
```

<a id="sym-1274937"></a>

## UE::CADKernel::FParametricMesher::MeshEntities

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/ParametricMesher.h, строка 100 · prototype

```
void UE::CADKernel::FParametricMesher::MeshEntities()
```

[Разбор связанной реализации](symbols-1275.md#sym-1274918)

<a id="sym-1274938"></a>

## UE::CADKernel::FParametricMesher::IsolateQuadFace

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/ParametricMesher.h, строка 103 · prototype

```
void UE::CADKernel::FParametricMesher::IsolateQuadFace(TArray<ParametricMesherTool::FCostToFace> & QuadSurfaces,TArray<FTopologicalFace * > & OtherSurfaces) const
```

[Разбор связанной реализации](symbols-1275.md#sym-1274922)

<a id="sym-1274939"></a>

## UE::CADKernel::FParametricMesher::LinkQuadSurfaceForMesh

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/ParametricMesher.h, строка 105 · prototype

```
void UE::CADKernel::FParametricMesher::LinkQuadSurfaceForMesh(TArray<ParametricMesherTool::FCostToFace> & QuadTrimmedSurfaceSet,TArray<TArray<FTopologicalFace * >> & OutStrips)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274924)

<a id="sym-1274940"></a>

## UE::CADKernel::FParametricMesher::MeshSurfaceByFront

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/ParametricMesher.h, строка 106 · prototype

```
void UE::CADKernel::FParametricMesher::MeshSurfaceByFront(TArray<ParametricMesherTool::FCostToFace> & QuadTrimmedSurfaceSet)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274925)

<a id="sym-1274941"></a>

## UE::CADKernel::FParametricMesher::ApplyEdgeCriteria

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/ParametricMesher.h, строка 108 · prototype

```
void UE::CADKernel::FParametricMesher::ApplyEdgeCriteria(FTopologicalEdge & Edge)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274920)

<a id="sym-1274942"></a>

## UE::CADKernel::FParametricMesher::ApplyFaceCriteria

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/ParametricMesher.h, строка 109 · prototype

```
void UE::CADKernel::FParametricMesher::ApplyFaceCriteria(FTopologicalFace & Face,const TArray<TSharedPtr<FCriterion>> & Criteria,const double,bool)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274919)

<a id="sym-1274943"></a>

## UE::CADKernel::FMeshingTolerances::FMeshingTolerances

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Meshers/ParametricMesherConstantes.h, строка 26 · function

```
UE::CADKernel::FMeshingTolerances::FMeshingTolerances(double InGeometricTolerance3D)
```

AST · строки 26–34

```
27 Инициализирует — : GeometricTolerance(InGeometricTolerance3D) , GeometricToleranceSqrt2(InGeometricTolerance3D * UE_DOUBLE_SQRT_2) , SquareGeometricTolerance(FMath::Square(GeometricTolerance)) , SquareGeometricTolerance2(2. * SquareGeometricTolerance) , MeshingTolerance(GeometricTolerance * MeshConst::GeometricToMeshingToleranceFactor) , SquareMeshingTolerance(FMath::Square(MeshingTolerance))
33 Пустое тело функции.
```

<a id="sym-1274944"></a>

## UE::CADKernel::FFaceMesh::GetNodeIdToCoordinates

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/FaceMesh.cpp, строка 15 · function

```
void UE::CADKernel::FFaceMesh::GetNodeIdToCoordinates(TMap<int32,const FVector * > & NodeIdToCoordinates) const
```

AST · строки 15–62

```
17 Объявляет — const FTopologicalFace& Face = (const FTopologicalFace&) GetGeometricEntity();
19 Перебор — for (const TSharedPtr<FTopologicalLoop>& Loop : Face.GetLoops())
21   Объявляет — const TArray<FOrientedEdge>& Edges = Loop->GetEdges();
23   Перебор — for (const FOrientedEdge& Edge : Edges)
25     Объявляет — TSharedRef<FTopologicalEdge> ActiveEdge = Edge.Entity->GetLinkActiveEdge();
26     Если (ActiveEdge->IsDegenerated())
28       Переходит к следующей итерации — continue;
31     Объявляет — const FVertexMesh* StartVertexMesh = ActiveEdge->GetStartVertex()->GetMesh();
32     Если (StartVertexMesh)
34       Вызывает NodeIdToCoordinates.Add(StartVertexMesh->GetMesh(), &StartVertexMesh->GetNodeCoordinates()[0])
37     Объявляет — const FVertexMesh* EndVertexMesh = ActiveEdge->GetEndVertex()->GetMesh();
38     Если (EndVertexMesh)
40       Вызывает NodeIdToCoordinates.Add(EndVertexMesh->GetMesh(), &EndVertexMesh->GetNodeCoordinates()[0])
43     Объявляет — const FEdgeMesh* EdgeMesh = ActiveEdge->GetMesh();
45     Объявляет — TArray<int32> NodeIds = EdgeMesh->EdgeVerticesIndex;
46     Объявляет — const FVector* EdgeNodeCoordinates = EdgeMesh->GetNodeCoordinates().GetData();
47     Если (EdgeNodeCoordinates)
49       Цикл — for (int32 Index = 1; Index <NodeIds.Num() - 1; Index++)
51         Вызывает NodeIdToCoordinates.Add(NodeIds[Index], EdgeNodeCoordinates + Index - 1)
57 Объявляет — const FVector* Coordinates = GetNodeCoordinates().GetData();
58 Цикл — for (int32 Index = 0; Index < GetNodeCoordinates().Num(); ++Index)
60   Вызывает NodeIdToCoordinates.Add(StartNodeId+Index, Coordinates + Index)
```

<a id="sym-1274945"></a>

## UE::CADKernel::FFaceMesh::InverseOrientation

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/FaceMesh.cpp, строка 64 · function

```
void UE::CADKernel::FFaceMesh::InverseOrientation()
```

AST · строки 64–75

```
66 Цикл — for (int32 Index = 0; Index <TrianglesVerticesIndex.Num(); Index += 3)
68   Вызывает Swap(TrianglesVerticesIndex[Index], TrianglesVerticesIndex[Index+1])
71 Перебор — for (FVector3f& Normal : Normals)
73   Обновляет Normal операцией *= с -1.
```

<a id="sym-1274946"></a>

## UE::CADKernel::FGrid::FGrid

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/Grid.cpp, строка 18 · function

```
UE::CADKernel::FGrid::FGrid(FTopologicalFace & InFace,FModelMesh & InMeshModel)
```

AST · строки 18–25

```
19 Инициализирует — : FGridBase(InFace) , CoordinateGrid(InFace.GetCuttingPointCoordinates()) , FaceTolerance(InFace.GetIsoTolerances()) , MinimumElementSize(Tolerance3D * 2.) , MeshModel(InMeshModel)
24 Пустое тело функции.
```

<a id="sym-1274947"></a>

## UE::CADKernel::FGrid::ProcessPointCloud

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/Grid.cpp, строка 27 · function

```
void UE::CADKernel::FGrid::ProcessPointCloud()
```

AST с фрагментами · строки 27–45

```
29 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UE::CADKernel::FGrid::ProcessPointCloud)
31 Если (!GetMeshOfLoops())
33   Завершает вызов без значения
36 Вызывает FindInnerFacePoints()
38 Вызывает FindPointsCloseToLoop()
40 Вызывает RemovePointsCloseToLoop()
44 Вызывает FaceLoops2D[EGridSpace::UniformScaled].SetNum(FaceLoops3D.Num())
```

<a id="sym-1274948"></a>

## UE::CADKernel::FGrid::DefineCuttingParameters

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/Grid.cpp, строка 47 · function

```
void UE::CADKernel::FGrid::DefineCuttingParameters()
```

AST с фрагментами · строки 47–58

```
49 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UE::CADKernel::FGrid::DefineCuttingParameters)
51 Объявляет — FCuttingGrid PreferredCuttingParametersFromLoops;
52 Вызывает GetPreferredUVCuttingParametersFromLoops(PreferredCuttingParametersFromLoops)
54 Вызывает DefineCuttingParameters(EIso::IsoU, PreferredCuttingParametersFromLoops)
55 Вызывает DefineCuttingParameters(EIso::IsoV, PreferredCuttingParametersFromLoops)
57 Записывает в CuttingSize значение CoordinateGrid.Count()
```

<a id="sym-1274949"></a>

## UE::CADKernel::FGrid::DefineCuttingParameters

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/Grid.cpp, строка 60 · function

```
void UE::CADKernel::FGrid::DefineCuttingParameters(EIso Iso,FCuttingGrid & Neighbors)
```

AST с фрагментами · строки 60–90

```
62 Фрагмент с неоднозначным синтаксисом — TRACE_CPUPROFILER_EVENT_SCOPE(UE::CADKernel::FGrid::DefineCuttingParameters) const
64 Объявляет — FSurfacicBoundary& Boundary = Face.GetBoundary();
66 Если (Neighbors[Iso].Num())
68   Вызывает FMesherTools::ComputeFinalCuttingPointsWithPreferredCuttingPoints(Face.GetCrossingPointCoordinates(Iso), Face.GetCrossingPointDeltaMaxs(Iso), Neighbors[Iso], Boundary[Iso], CoordinateGrid[Iso])
70 Иначе
72   Объявляет — TArray<FCuttingPoint> Extremities;
73   Вызывает Extremities.Reserve(2)
74   Вызывает Extremities.Emplace(Boundary[Iso].Min, ECoordinateType::VertexCoordinate, -1, 0.001)
75   Вызывает Extremities.Emplace(Boundary[Iso].Max, ECoordinateType::VertexCoordinate, -1, 0.001)
76   Вызывает FMesherTools::ComputeFinalCuttingPointsWithImposedCuttingPoints(Face.GetCrossingPointCoordinates(Iso), Face.GetCrossingPointDeltaMaxs(Iso), Extremities, CoordinateGrid[Iso])
80 Объявляет — FSurface& CarrierSurface = *Face.GetCarrierSurface();
81 Если (SurfaceUtilities::IsPlanar(CarrierSurface))
83   Объявляет — FCoordinateGrid FaceNotDerivableCoordinates;
84   Вызывает CarrierSurface.LinesNotDerivables(Face.GetBoundary(), 1, FaceNotDerivableCoordinates)
86   Вызывает ArrayUtils::Complete(CoordinateGrid[Iso], FaceNotDerivableCoordinates[Iso], CarrierSurface.GetIsoTolerance(Iso))
89 Записывает в CuttingCount[Iso] значение CoordinateGrid.IsoCount(Iso)
```

<a id="sym-1274950"></a>

## UE::CADKernel::FGrid::GetPreferredUVCuttingParametersFromLoops

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/Grid.cpp, строка 92 · function

```
void UE::CADKernel::FGrid::GetPreferredUVCuttingParametersFromLoops(FCuttingGrid & CuttingParametersFromLoops)
```

AST с фрагментами · строки 92–190

```
94 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UE::CADKernel::FGrid::GetPreferredUVCuttingParametersFromLoops)
96 Объявляет — int32 nbPoints = 0;
97 Перебор — for (const TSharedPtr<FTopologicalLoop>& Loop : Face.GetLoops())
99   Перебор — for (const FOrientedEdge& Edge : Loop->GetEdges())
101     Обновляет nbPoints операцией += с Edge.Entity->GetOrCreateMesh(MeshModel).GetNodeCoordinates().Num() + 1
105 Вызывает CuttingParametersFromLoops[EIso::IsoU].Reserve(nbPoints)
106 Вызывает CuttingParametersFromLoops[EIso::IsoV].Reserve(nbPoints)
108 Перебор — for (const TSharedPtr<FTopologicalLoop>& Loop : Face.GetLoops())
110   Перебор — for (const FOrientedEdge& OrientedEdge : Loop->GetEdges())
112     Объявляет — const TSharedPtr<FTopologicalEdge>& Edge = OrientedEdge.Entity;
114     Объявляет — TArray<double> ProjectedPointCoords;
115     Объявляет — TSharedRef<FTopologicalEdge> ActiveEdge = Edge->GetLinkActiveEdge();
116     Если (ActiveEdge->IsMeshed())
118       Объявляет — const FMesh* EdgeMesh = ActiveEdge->GetMesh();
119       Если (!EdgeMesh)
121         Переходит к следующей итерации — continue;
124       Объявляет — const TArray<FVector>& EdgeMeshNodes = EdgeMesh->GetNodeCoordinates();
125       Если (EdgeMeshNodes.Num() == 0)
127         Переходит к следующей итерации — continue;
130       Вызывает ProjectedPointCoords.Reserve(EdgeMeshNodes.Num() + 2)
131       Объявляет — bool bSameDirection = Edge->IsSameDirection(*ActiveEdge);
133       Вызывает Edge->ProjectTwinEdgePoints(EdgeMeshNodes, bSameDirection, ProjectedPointCoords)
134       Вызывает ProjectedPointCoords.Insert(Edge->GetStartCurvilinearCoordinates(), 0)
135       Вызывает ProjectedPointCoords.Add(Edge->GetEndCurvilinearCoordinates())
137     Иначе
139       Вызывает ProjectedPointCoords.Add(Edge->GetBoundary().GetMin())
140       Вызывает ProjectedPointCoords.Add(Edge->GetBoundary().GetMax())
143     Объявляет — TArray<FVector2d> EdgePoints2D;
144     Вызывает Edge->Approximate2DPoints(ProjectedPointCoords, EdgePoints2D)
146     Цикл — for (int32 Index = 0; Index < EdgePoints2D.Num(); ++Index)
148       Вызывает CuttingParametersFromLoops[EIso::IsoU].Emplace(EdgePoints2D[Index].X, ECoordinateType::OtherCoordinate)
149       Вызывает CuttingParametersFromLoops[EIso::IsoV].Emplace(EdgePoints2D[Index].Y, ECoordinateType::OtherCoordinate)
154 Объявляет — TFunction<void(TArray<FCuttingPoint>&, double)> SortAndRemoveDuplicated = [](TArray<FCuttingPoint>& Neighbours, double Tolerance) { if (Neighbours.Num() == 0) { return; } Algo::Sort(Neighbours, [](const FCuttingPoint& Point1, const FCuttingPoint& Point2) -> bool { return (Point1.Coordinate) < (Point2.Coordinate); } ); int32 NewIndex = 0; for (int32 Index = 1; Index < Neighbours.Num() - 1; ++Index) { if (FMath::IsNearlyEqual(Neighbours[Index].Coordinate, Neighbours[NewIndex].Coordinate, Tolerance)) { continue; } NewIndex++; Neighbours[NewIndex] = Neighbours[Index]; } if (FMath::IsNearlyEqual(Neighbours.Last().Coordinate, Neighbours[NewIndex].Coordinate, Tolerance)) { Neighbours[NewIndex] = Neighbours.Last(); } else { NewIndex++; } Neighbours.SetNum(NewIndex); };
188 Вызывает SortAndRemoveDuplicated(CuttingParametersFromLoops[EIso::IsoU], FaceTolerance[EIso::IsoU])
189 Вызывает SortAndRemoveDuplicated(CuttingParametersFromLoops[EIso::IsoV], FaceTolerance[EIso::IsoV])
```

<a id="sym-1274951"></a>

## UE::CADKernel::FGrid::GetPreferredUVCuttingParametersFromLoops::__anonfd4bff250102

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/Grid.cpp, строка 155 · function

```
UE::CADKernel::FGrid::GetPreferredUVCuttingParametersFromLoops::__anonfd4bff250102(TArray<FCuttingPoint>& Neighbours, double Tolerance)
```

Лямбда AST · строки 155–186

```
154 Захват лямбды — []
156 Если (Neighbours.Num() == 0)
158   Завершает вызов без значения
161 Вызывает Algo::Sort(Neighbours, [](const FCuttingPoint& Point1, const FCuttingPoint& Point2) -> bool { return (Point1.Coordinate) < (Point2.Coordinate); } )
167 Объявляет — int32 NewIndex = 0;
168 Цикл — for (int32 Index = 1; Index < Neighbours.Num() - 1; ++Index)
170   Если (FMath::IsNearlyEqual(Neighbours[Index].Coordinate, Neighbours[NewIndex].Coordinate, Tolerance))
172     Переходит к следующей итерации — continue;
174   Операция — NewIndex++
175   Записывает в Neighbours[NewIndex] значение Neighbours[Index]
177 Если (FMath::IsNearlyEqual(Neighbours.Last().Coordinate, Neighbours[NewIndex].Coordinate, Tolerance))
179   Записывает в Neighbours[NewIndex] значение Neighbours.Last()
181 Иначе
183   Операция — NewIndex++
185 Вызывает Neighbours.SetNum(NewIndex)
```

<a id="sym-1274952"></a>

## UE::CADKernel::FGrid::GetPreferredUVCuttingParametersFromLoops::__anonfd4bff250102::__anonfd4bff250202

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/Grid.cpp, строка 162 · function

```
bool UE::CADKernel::FGrid::GetPreferredUVCuttingParametersFromLoops::__anonfd4bff250102::__anonfd4bff250202(const FCuttingPoint& Point1, const FCuttingPoint& Point2)
```

Лямбда AST · строки 162–164

```
161 Захват лямбды — []
163 Возвращает (Point1.Coordinate) < (Point2.Coordinate)
```

<a id="sym-1274953"></a>

## UE::CADKernel::FGrid::GeneratePointCloud

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/Grid.cpp, строка 192 · function

```
bool UE::CADKernel::FGrid::GeneratePointCloud()
```

AST с фрагментами · строки 192–213

```
194 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UE::CADKernel::FGrid::GeneratePointCloud)
196 Если (CheckIf2DGridIsDegenerate())
198   Возвращает false
201 Вызывает NodeMarkers.Init(ENodeMarker::None, CuttingSize)
203 Вызывает EvaluatePointGrid(CoordinateGrid, true)
205 Записывает в CountOfInnerNodes значение CuttingSize
207 Если (!ScaleGrid())
209   Возвращает false
212 Возвращает true
```

<a id="sym-1274954"></a>

## UE::CADKernel::FGrid::FindPointsCloseToLoop

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/Grid.cpp, строка 215 · function

```
void UE::CADKernel::FGrid::FindPointsCloseToLoop()
```

AST с фрагментами · строки 215–444

```
217 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UE::CADKernel::FGrid::FindPointsCloseToLoop)
219 Объявляет — int32 IndexLoop = 0;
220 Объявляет — int32 Index[2] = { 1, 1 };
221 Объявляет — int32 GlobalIndex = 1;
223 Объявляет — const FVector2d* PointA = nullptr;
224 Объявляет — const FVector2d* PointB = nullptr;
227 Объявляет — TFunction<void(EIso)> FindPointAIndex = [&](EIso Iso) { Index[Iso] = 1; for (; Index[Iso] < CuttingCount[Iso] - 1; ++Index[Iso]) { if (UniformCuttingCoordinates[Iso][Index[Iso]] + DOUBLE_SMALL_NUMBER > (*PointA)[Iso]) { break; } } };
239 Объявляет — TFunction<void()> SetCellCloseToLoop = [&]() { SetCloseToLoop(GlobalIndex); SetCloseToLoop(GlobalIndex - 1); SetCloseToLoop(GlobalIndex - 1 - CuttingCount[EIso::IsoU]); SetCloseToLoop(GlobalIndex - CuttingCount[EIso::IsoU]); };
247 Объявляет — TFunction<void(EIso)> Increase = [&](EIso Iso) { if (Index[Iso] < CuttingCount[Iso] - 1) { Index[Iso]++; GlobalIndex += Iso == EIso::IsoU ? 1 : CuttingCount[EIso::IsoU]; } };
256 Объявляет — TFunction<void(EIso)> Decrease = [&](EIso Iso) { if (Index[Iso] > 1) //-V547 { Index[Iso]--; GlobalIndex -= Iso == EIso::IsoU ? 1 : CuttingCount[EIso::IsoU]; } };
265 Объявляет — TFunction<void()> IncreaseU = [&]() { Increase(EIso::IsoU); };
270 Объявляет — TFunction<void()> IncreaseV = [&]() { Increase(EIso::IsoV); };
275 Объявляет — TFunction<void()> DecreaseU = [&]() { Decrease(EIso::IsoU); };
280 Объявляет — TFunction<void()> DecreaseV = [&]() { Decrease(EIso::IsoV); };
285 Объявляет — TFunction<bool(const double, const double)> IsReallyBigger = [](const double FirstValue, const double SecondValue) ->bool { return FirstValue - DOUBLE_SMALL_NUMBER > SecondValue; };
290 Объявляет — TFunction<bool(const double, const double)> IsReallySmaller = [](const double FirstValue, const double SecondValue) ->bool { return FirstValue + DOUBLE_SMALL_NUMBER < SecondValue; };
295 Объявляет — double Slope;
296 Объявляет — double Origin;
298 Объявляет — TFunction<void(EIso, const int32, const int32, TFunction<void()>, TFunction<void()>)> FindIntersection = [&](EIso MainIso, const int32 DeltaIso, const int32 DeltaOther, TFunction<void()> OffsetIndexIfBigger, TFunction<void()> OffsetIndexIfSmaller) { TFunction<bool(const double, const double)> TestAlongIso = DeltaIso ? IsReallyBigger : IsReallySmaller; TFunction<bool(const double, const double)> TestAlongOther = DeltaOther ? IsReallyBigger : IsReallySmaller; EIso OtherIso = Other(MainIso); while (TestAlongIso(UniformCuttingCoordinates[MainIso][Index[MainIso] - DeltaIso], (*PointB)[MainIso]) || TestAlongOther(UniformCuttingCoordinates[OtherIso][Index[OtherIso] - DeltaOther], (*PointB)[OtherIso])) { double CoordinateOther = Slope * UniformCuttingCoordinates[MainIso][Index[MainIso] - DeltaIso] + Origin; if (IsReallyBigger(CoordinateOther, UniformCuttingCoordinates[OtherIso][Index[OtherIso] - DeltaOther])) { OffsetIndexIfBigger(); } else if (IsReallySmaller(CoordinateOther, UniformCuttingCoordinates[OtherIso][Index[OtherIso] - DeltaOther])) { OffsetIndexIfSmaller(); } else // IsNearlyEqual { OffsetIndexIfBigger(); OffsetIndexIfSmaller(); } SetCellCloseToLoop(); } };
324 Объявляет — TFunction<bool(EIso)> FindIntersectionIsoStrip = [&](EIso MainIso) -> bool { EIso OtherIso = Other(MainIso); if ((UniformCuttingCoordinates[OtherIso][Index[OtherIso] - 1] < (*PointB)[OtherIso]) && ((*PointB)[OtherIso] < UniformCuttingCoordinates[OtherIso][Index[OtherIso]])) { if ((UniformCuttingCoordinates[MainIso][Index[MainIso] - 1] < (*PointB)[MainIso]) && ((*PointB)[MainIso] < UniformCuttingCoordinates[MainIso][Index[MainIso]])) { PointA = PointB; return true; } if ((*PointA)[MainIso] < (*PointB)[MainIso]) { while (UniformCuttingCoordinates[MainIso][Index[MainIso]] < (*PointB)[MainIso]) { Increase(MainIso); SetCellCloseToLoop(); } } else { while (UniformCuttingCoordinates[MainIso][Index[MainIso] - 1] > (*PointB)[MainIso]) { Decrease(MainIso); SetCellCloseToLoop(); } } PointA = PointB; return true; } return false; };
357 Объявляет — double ABv = 0.;
358 Объявляет — double ABu = 0.;
359 Перебор — for (const TArray<FVector2d>& Loop : FaceLoops2D[EGridSpace::UniformScaled])
361   Записывает в PointA значение &Loop.Last()
364   Вызывает FindPointAIndex(EIso::IsoU)
365   Вызывает FindPointAIndex(EIso::IsoV)
367   Записывает в GlobalIndex значение Index[EIso::IsoV] * CuttingCount[EIso::IsoU] + Index[EIso::IsoU]
368   Вызывает SetCellCloseToLoop()
370   Цикл — for (int32 BIndex = 0; BIndex < Loop.Num(); ++BIndex)
372     Записывает в PointB значение &Loop[BIndex]
375     Если (FindIntersectionIsoStrip(EIso::IsoU))
377       Переходит к следующей итерации — continue;
380     Если (FindIntersectionIsoStrip(EIso::IsoV))
382       Переходит к следующей итерации — continue;
385     Записывает в ABv значение PointB->Y - PointA->Y
386     Записывает в ABu значение PointB->X - PointA->X
387     Если (FMath::Abs(ABu) > FMath::Abs(ABv))
389       Записывает в Slope значение ABv / ABu
390       Записывает в Origin значение PointA->Y - Slope * PointA->X
391       Если (ABu > 0)
393         Если (ABv > 0)
395           Вызывает FindIntersection(EIso::IsoU, 0, 0, IncreaseV, IncreaseU)
397         Иначе
399           Вызывает FindIntersection(EIso::IsoU, 0, 1, IncreaseU, DecreaseV)
402       Иначе
404         Если (ABv > 0)
406           Вызывает FindIntersection(EIso::IsoU, 1, 0, IncreaseV, DecreaseU)
408         Иначе
410           Вызывает FindIntersection(EIso::IsoU, 1, 1, DecreaseU, DecreaseV)
414     Иначе
416       Записывает в Slope значение ABu / ABv
417       Записывает в Origin значение PointA->X - Slope * PointA->Y
418       Если (ABu > 0)
420         Если (ABv > 0)
422           Вызывает FindIntersection(EIso::IsoV, 0, 0, IncreaseU, IncreaseV)
424         Иначе
426           Вызывает FindIntersection(EIso::IsoV, 1, 0, IncreaseU, DecreaseV)
429       Иначе
431         Если (ABv > 0)
433           Вызывает FindIntersection(EIso::IsoV, 0, 1, IncreaseV, DecreaseU)
435         Иначе
437           Вызывает FindIntersection(EIso::IsoV, 1, 1, DecreaseV, DecreaseU)
441     Записывает в PointA значение PointB
```

<a id="sym-1274955"></a>

## UE::CADKernel::FGrid::FindPointsCloseToLoop::__anonfd4bff250302

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/Grid.cpp, строка 228 · function

```
UE::CADKernel::FGrid::FindPointsCloseToLoop::__anonfd4bff250302(EIso Iso)
```

Лямбда AST · строки 228–237

```
227 Захват лямбды — [&]
229 Записывает в Index[Iso] значение 1
230 Цикл — for (; Index[Iso] < CuttingCount[Iso] - 1; ++Index[Iso])
232   Если (UniformCuttingCoordinates[Iso][Index[Iso]] + DOUBLE_SMALL_NUMBER > (*PointA)[Iso])
234     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1274956"></a>

## UE::CADKernel::FGrid::FindPointsCloseToLoop::__anonfd4bff250402

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/Grid.cpp, строка 240 · function

```
UE::CADKernel::FGrid::FindPointsCloseToLoop::__anonfd4bff250402()
```

Лямбда AST · строки 240–245

```
239 Захват лямбды — [&]
241 Вызывает SetCloseToLoop(GlobalIndex)
242 Вызывает SetCloseToLoop(GlobalIndex - 1)
243 Вызывает SetCloseToLoop(GlobalIndex - 1 - CuttingCount[EIso::IsoU])
244 Вызывает SetCloseToLoop(GlobalIndex - CuttingCount[EIso::IsoU])
```

<a id="sym-1274957"></a>

## UE::CADKernel::FGrid::FindPointsCloseToLoop::__anonfd4bff250502

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/Grid.cpp, строка 248 · function

```
UE::CADKernel::FGrid::FindPointsCloseToLoop::__anonfd4bff250502(EIso Iso)
```

Лямбда AST · строки 248–254

```
247 Захват лямбды — [&]
249 Если (Index[Iso] < CuttingCount[Iso] - 1)
251   Операция — Index[Iso]++
252   Обновляет GlobalIndex операцией += с Iso == EIso::IsoU ? 1 : CuttingCount[EIso::IsoU]
```

<a id="sym-1274958"></a>

## UE::CADKernel::FGrid::FindPointsCloseToLoop::__anonfd4bff250602

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/Grid.cpp, строка 257 · function

```
UE::CADKernel::FGrid::FindPointsCloseToLoop::__anonfd4bff250602(EIso Iso)
```

Лямбда AST · строки 257–263

```
256 Захват лямбды — [&]
258 Если (Index[Iso] > 1)
260   Операция — Index[Iso]--
261   Обновляет GlobalIndex операцией -= с Iso == EIso::IsoU ? 1 : CuttingCount[EIso::IsoU]
```

<a id="sym-1274959"></a>

## UE::CADKernel::FGrid::FindPointsCloseToLoop::__anonfd4bff250702

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/Grid.cpp, строка 266 · function

```
UE::CADKernel::FGrid::FindPointsCloseToLoop::__anonfd4bff250702()
```

Лямбда AST · строки 266–268

```
265 Захват лямбды — [&]
267 Вызывает Increase(EIso::IsoU)
```

<a id="sym-1274960"></a>

## UE::CADKernel::FGrid::FindPointsCloseToLoop::__anonfd4bff250802

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/Grid.cpp, строка 271 · function

```
UE::CADKernel::FGrid::FindPointsCloseToLoop::__anonfd4bff250802()
```

Лямбда AST · строки 271–273

```
270 Захват лямбды — [&]
272 Вызывает Increase(EIso::IsoV)
```

<a id="sym-1274961"></a>

## UE::CADKernel::FGrid::FindPointsCloseToLoop::__anonfd4bff250902

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/Grid.cpp, строка 276 · function

```
UE::CADKernel::FGrid::FindPointsCloseToLoop::__anonfd4bff250902()
```

Лямбда AST · строки 276–278

```
275 Захват лямбды — [&]
277 Вызывает Decrease(EIso::IsoU)
```

<a id="sym-1274962"></a>

## UE::CADKernel::FGrid::FindPointsCloseToLoop::__anonfd4bff250a02

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/Grid.cpp, строка 281 · function

```
UE::CADKernel::FGrid::FindPointsCloseToLoop::__anonfd4bff250a02()
```

Лямбда AST · строки 281–283

```
280 Захват лямбды — [&]
282 Вызывает Decrease(EIso::IsoV)
```

<a id="sym-1274963"></a>

## UE::CADKernel::FGrid::FindPointsCloseToLoop::__anonfd4bff250b02

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/Grid.cpp, строка 286 · function

```
bool UE::CADKernel::FGrid::FindPointsCloseToLoop::__anonfd4bff250b02(const double FirstValue, const double SecondValue)
```

Лямбда AST · строки 286–288

```
285 Захват лямбды — []
287 Возвращает FirstValue - DOUBLE_SMALL_NUMBER > SecondValue
```

<a id="sym-1274964"></a>

## UE::CADKernel::FGrid::FindPointsCloseToLoop::__anonfd4bff250c02

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/Grid.cpp, строка 291 · function

```
bool UE::CADKernel::FGrid::FindPointsCloseToLoop::__anonfd4bff250c02(const double FirstValue, const double SecondValue)
```

Лямбда AST · строки 291–293

```
290 Захват лямбды — []
292 Возвращает FirstValue + DOUBLE_SMALL_NUMBER < SecondValue
```

<a id="sym-1274965"></a>

## UE::CADKernel::FGrid::FindPointsCloseToLoop::__anonfd4bff250d02

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/Grid.cpp, строка 299 · function

```
UE::CADKernel::FGrid::FindPointsCloseToLoop::__anonfd4bff250d02(EIso MainIso, const int32 DeltaIso, const int32 DeltaOther, TFunction<void()> OffsetIndexIfBigger, TFunction<void()> OffsetIndexIfSmaller)
```

Лямбда AST · строки 299–322

```
298 Захват лямбды — [&]
300 Объявляет — TFunction<bool(const double, const double)> TestAlongIso = DeltaIso ? IsReallyBigger : IsReallySmaller;
301 Объявляет — TFunction<bool(const double, const double)> TestAlongOther = DeltaOther ? IsReallyBigger : IsReallySmaller;
303 Объявляет — EIso OtherIso = Other(MainIso);
304 Цикл с условием — while (TestAlongIso(UniformCuttingCoordinates[MainIso][Index[MainIso] - DeltaIso], (*PointB)[MainIso]) || TestAlongOther(UniformCuttingCoordinates[OtherIso][Index[OtherIso] - DeltaOther], (*PointB)[OtherIso]))
306   Объявляет — double CoordinateOther = Slope * UniformCuttingCoordinates[MainIso][Index[MainIso] - DeltaIso] + Origin;
307   Если (IsReallyBigger(CoordinateOther, UniformCuttingCoordinates[OtherIso][Index[OtherIso] - DeltaOther]))
309     Вызывает OffsetIndexIfBigger()
311   Иначе
311     Если (IsReallySmaller(CoordinateOther, UniformCuttingCoordinates[OtherIso][Index[OtherIso] - DeltaOther]))
313       Вызывает OffsetIndexIfSmaller()
315     Иначе
317       Вызывает OffsetIndexIfBigger()
318       Вызывает OffsetIndexIfSmaller()
320   Вызывает SetCellCloseToLoop()
```

<a id="sym-1274966"></a>

## UE::CADKernel::FGrid::FindPointsCloseToLoop::__anonfd4bff250e02

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/Grid.cpp, строка 325 · function

```
bool UE::CADKernel::FGrid::FindPointsCloseToLoop::__anonfd4bff250e02(EIso MainIso)
```

Лямбда AST · строки 325–355

```
324 Захват лямбды — [&]
326 Объявляет — EIso OtherIso = Other(MainIso);
327 Если ((UniformCuttingCoordinates[OtherIso][Index[OtherIso] - 1] < (*PointB)[OtherIso]) && ((*PointB)[OtherIso] < UniformCuttingCoordinates[OtherIso][Index[OtherIso]]))
329   Если ((UniformCuttingCoordinates[MainIso][Index[MainIso] - 1] < (*PointB)[MainIso]) && ((*PointB)[MainIso] < UniformCuttingCoordinates[MainIso][Index[MainIso]]))
331     Записывает в PointA значение PointB
332     Возвращает true
335   Если ((*PointA)[MainIso] < (*PointB)[MainIso])
337     Цикл с условием — while (UniformCuttingCoordinates[MainIso][Index[MainIso]] < (*PointB)[MainIso])
339       Вызывает Increase(MainIso)
340       Вызывает SetCellCloseToLoop()
343   Иначе
345     Цикл с условием — while (UniformCuttingCoordinates[MainIso][Index[MainIso] - 1] > (*PointB)[MainIso])
347       Вызывает Decrease(MainIso)
348       Вызывает SetCellCloseToLoop()
351   Записывает в PointA значение PointB
352   Возвращает true
354 Возвращает false
```

<a id="sym-1274967"></a>

## UE::CADKernel::FGrid::RemovePointsCloseToLoop

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/Grid.cpp, строка 446 · function

```
void UE::CADKernel::FGrid::RemovePointsCloseToLoop()
```

AST с фрагментами · строки 446–657

```
448 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UE::CADKernel::FGrid::RemovePointsCloseToLoop)
450 Операция — struct FGridSegment { const FVector2d* StartPoint; const FVector2d* EndPoint; double StartPointWeight; double EndPointWeight; double UMin; double VMin; double UMax; double VMax; FGridSegment(const FVector2d& SPoint, const FVector2d& EPoint) : StartPoint(&SPoint) , EndPoint(&EPoint) { StartPointWeight = StartPoint->X + StartPoint->Y; EndPointWeight = EndPoint->X + EndPoint->Y; if (StartPointWeight > EndPointWeight) { Swap(StartPointWeight, EndPointWeight); Swap(StartPoint, EndPoint); } if (StartPoint->X < EndPoint->X) { UMin = StartPoint->X; UMax = EndPoint->X; } else { UMin = EndPoint->X; UMax = StartPoint->X; } if (StartPoint->Y < EndPoint->Y) { VMin = StartPoint->Y; VMax = EndPoint->Y; } else { VMin = EndPoint->Y; VMax = StartPoint->Y; } } }
495 Объявляет — TArray<FGridSegment> LoopSegments;
497 Объявляет — int32 SegmentNum = 0;
498 Перебор — for (const TArray<FVector2d>& Loop : FaceLoops2D[EGridSpace::UniformScaled])
500   Обновляет SegmentNum операцией += с Loop.Num()
502 Вызывает LoopSegments.Reserve(SegmentNum)
504 Перебор — for (TArray<FVector2d>& Loop : FaceLoops2D[EGridSpace::UniformScaled])
506   Цикл — for (int32 Index = 0; Index < Loop.Num() - 1; ++Index)
508     Вызывает LoopSegments.Emplace(Loop[Index], Loop[Index + 1])
510   Вызывает LoopSegments.Emplace(Loop.Last(), Loop[0])
513 Вызывает Algo::Sort(LoopSegments, [](const FGridSegment& Seg1, const FGridSegment& Seg2) -> bool { return (Seg1.EndPointWeight) < (Seg2.EndPointWeight); } )
521 Объявляет — TArray<double> GridPointWeight;
522 Объявляет — TArray<int32> IndexOfPointsNearAndInsideLoop;
523 Объявляет — TArray<int32> SortedPointIndexes;
525 Вызывает IndexOfPointsNearAndInsideLoop.Reserve(CuttingSize)
526 Цикл — for (int32 Index = 0; Index < CuttingSize; ++Index)
528   Если (IsNodeInsideAndCloseToLoop(Index))
530     Вызывает IndexOfPointsNearAndInsideLoop.Add(Index)
534 Вызывает GridPointWeight.Reserve(IndexOfPointsNearAndInsideLoop.Num())
535 Вызывает SortedPointIndexes.Reserve(IndexOfPointsNearAndInsideLoop.Num())
536 Перебор — for (const int32& Index : IndexOfPointsNearAndInsideLoop)
538   Вызывает GridPointWeight.Add(Points2D[EGridSpace::UniformScaled][Index].X + Points2D[EGridSpace::UniformScaled][Index].Y)
540 Цикл — for (int32 Index = 0; Index < IndexOfPointsNearAndInsideLoop.Num(); ++Index)
542   Вызывает SortedPointIndexes.Add(Index)
544 Вызывает SortedPointIndexes.Sort([&GridPointWeight](const int32& Index1, const int32& Index2) { return GridPointWeight[Index1] < GridPointWeight[Index2]; })
548 Объявляет — double DeltaUVMax = 0;
550 Объявляет — double MaxDeltaU = 0;
551 Цикл — for (int32 Index = 0; Index < CuttingCount[EIso::IsoU] - 1; ++Index)
553   Записывает в MaxDeltaU значение FMath::Max(MaxDeltaU, FMath::Abs(UniformCuttingCoordinates[EIso::IsoU][Index + 1] - UniformCuttingCoordinates[EIso::IsoU][Index]))
556 Объявляет — double MaxDeltaV = 0;
557 Цикл — for (int32 Index = 0; Index < CuttingCount[EIso::IsoV] - 1; ++Index)
559   Записывает в MaxDeltaV значение FMath::Max(MaxDeltaV, FMath::Abs(UniformCuttingCoordinates[EIso::IsoV][Index + 1] - UniformCuttingCoordinates[EIso::IsoV][Index]))
561 Записывает в DeltaUVMax значение FMath::Max(MaxDeltaU, MaxDeltaV)
565 Объявляет — TFunction<void(const int32, double&, double&)> GetDeltaUV = [&](const int32 Index, double& DeltaU, double& DeltaV) { int32 IndexU = Index % CuttingCount[EIso::IsoU]; int32 IndexV = Index / CuttingCount[EIso::IsoU]; if (IndexU == 0) { DeltaU = FMath::Abs(UniformCuttingCoordinates[EIso::IsoU][1] - UniformCuttingCoordinates[EIso::IsoU][0]); } else if (IndexU == CuttingCount[EIso::IsoU] - 1) { DeltaU = FMath::Abs(UniformCuttingCoordinates[EIso::IsoU][CuttingCount[EIso::IsoU] - 1] - UniformCuttingCoordinates[EIso::IsoU][CuttingCount[EIso::IsoU] - 2]); } else { DeltaU = FMath::Abs(UniformCuttingCoordinates[EIso::IsoU][IndexU + 1] - UniformCuttingCoordinates[EIso::IsoU][IndexU - 1]) * .5; } if (IndexV == 0) { DeltaV = FMath::Abs(UniformCuttingCoordinates[EIso::IsoV][1] - UniformCuttingCoordinates[EIso::IsoV][0]); } else if (IndexV == CuttingCount[EIso::IsoV] - 1) { DeltaV = FMath::Abs(UniformCuttingCoordinates[EIso::IsoV][CuttingCount[EIso::IsoV] - 1] - UniformCuttingCoordinates[EIso::IsoV][CuttingCount[EIso::IsoV] - 2]); } else { DeltaV = FMath::Abs(UniformCuttingCoordinates[EIso::IsoV][IndexV + 1] - UniformCuttingCoordinates[EIso::IsoV][IndexV - 1]) * .5; } };
597 Объявляет — int32 SegmentIndex = 0;
598 Записывает в SegmentIndex значение 0
599 Перебор — for (const int32& SortedIndex : SortedPointIndexes)
601   Объявляет — int32 Index = IndexOfPointsNearAndInsideLoop[SortedIndex];
602   Объявляет — const FVector2d& Point2D = Points2D[EGridSpace::UniformScaled][Index];
604   Объявляет — double DeltaU;
605   Объявляет — double DeltaV;
606   Вызывает GetDeltaUV(Index, DeltaU, DeltaV)
609   Цикл — for (; SegmentIndex < LoopSegments.Num(); ++SegmentIndex)
611     Если (GridPointWeight[SortedIndex] < LoopSegments[SegmentIndex].EndPointWeight + DeltaUVMax)
613       Выходит из ближайшего цикла или switch — break;
617   Цикл — for (int32 SegmentIndex2 = SegmentIndex; SegmentIndex2 < LoopSegments.Num(); ++SegmentIndex2)
619     Объявляет — const FGridSegment& Segment = LoopSegments[SegmentIndex2];
621     Если (GridPointWeight[SortedIndex] < Segment.StartPointWeight - DeltaUVMax)
623       Переходит к следующей итерации — continue;
625     Если (Point2D.X + DeltaU < Segment.UMin)
627       Переходит к следующей итерации — continue;
629     Если (Point2D.X - DeltaU > Segment.UMax)
631       Переходит к следующей итерации — continue;
633     Если (Point2D.Y + DeltaV < Segment.VMin)
635       Переходит к следующей итерации — continue;
637     Если (Point2D.Y - DeltaV > Segment.VMax)
639       Переходит к следующей итерации — continue;
642     Объявляет — double Coordinate;
643     Объявляет — FVector2d Projection = ProjectPointOnSegment<FVector2d>(Point2D, *Segment.StartPoint, *Segment.EndPoint, Coordinate, /*bRestrictCoodinateToInside*/ true);
646     Объявляет — FVector2d ProjectionToPoint = (Point2D - Projection).GetAbs();
648     Если (ProjectionToPoint.X > DeltaU * 0.05 || ProjectionToPoint.Y > DeltaV * 0.05)
650       Переходит к следующей итерации — continue;
653     Вызывает SetTooCloseToLoop(Index)
654     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1274968"></a>

## UE::CADKernel::FGrid::RemovePointsCloseToLoop::FGridSegment::FGridSegment

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/Grid.cpp, строка 461 · function

```
UE::CADKernel::FGrid::RemovePointsCloseToLoop::FGridSegment::FGridSegment(const FVector2d & SPoint,const FVector2d & EPoint)
```

AST · строки 461–492

```
462 Инициализирует — : StartPoint(&SPoint) , EndPoint(&EPoint)
465 Записывает в StartPointWeight значение StartPoint->X + StartPoint->Y
466 Записывает в EndPointWeight значение EndPoint->X + EndPoint->Y
467 Если (StartPointWeight > EndPointWeight)
469   Вызывает Swap(StartPointWeight, EndPointWeight)
470   Вызывает Swap(StartPoint, EndPoint)
472 Если (StartPoint->X < EndPoint->X)
474   Записывает в UMin значение StartPoint->X
475   Записывает в UMax значение EndPoint->X
477 Иначе
479   Записывает в UMin значение EndPoint->X
480   Записывает в UMax значение StartPoint->X
482 Если (StartPoint->Y < EndPoint->Y)
484   Записывает в VMin значение StartPoint->Y
485   Записывает в VMax значение EndPoint->Y
487 Иначе
489   Записывает в VMin значение EndPoint->Y
490   Записывает в VMax значение StartPoint->Y
```

<a id="sym-1274969"></a>

## UE::CADKernel::FGrid::RemovePointsCloseToLoop::__anonfd4bff250f02

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/Grid.cpp, строка 514 · function

```
bool UE::CADKernel::FGrid::RemovePointsCloseToLoop::__anonfd4bff250f02(const FGridSegment& Seg1, const FGridSegment& Seg2)
```

Лямбда AST · строки 514–516

```
513 Захват лямбды — []
515 Возвращает (Seg1.EndPointWeight) < (Seg2.EndPointWeight)
```

<a id="sym-1274970"></a>

## UE::CADKernel::FGrid::RemovePointsCloseToLoop::__anonfd4bff251002

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/Grid.cpp, строка 544 · function

```
UE::CADKernel::FGrid::RemovePointsCloseToLoop::__anonfd4bff251002(const int32& Index1, const int32& Index2)
```

Лямбда AST · строки 544–544

```
544 Захват лямбды — [&GridPointWeight]
544 Возвращает GridPointWeight[Index1] < GridPointWeight[Index2]
```

<a id="sym-1274971"></a>

## UE::CADKernel::FGrid::RemovePointsCloseToLoop::__anonfd4bff251102

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/Grid.cpp, строка 566 · function

```
UE::CADKernel::FGrid::RemovePointsCloseToLoop::__anonfd4bff251102(const int32 Index, double& DeltaU, double& DeltaV)
```

Лямбда AST · строки 566–595

```
565 Захват лямбды — [&]
567 Объявляет — int32 IndexU = Index % CuttingCount[EIso::IsoU];
568 Объявляет — int32 IndexV = Index / CuttingCount[EIso::IsoU];
570 Если (IndexU == 0)
572   Записывает в DeltaU значение FMath::Abs(UniformCuttingCoordinates[EIso::IsoU][1] - UniformCuttingCoordinates[EIso::IsoU][0])
574 Иначе
574   Если (IndexU == CuttingCount[EIso::IsoU] - 1)
576     Записывает в DeltaU значение FMath::Abs(UniformCuttingCoordinates[EIso::IsoU][CuttingCount[EIso::IsoU] - 1] - UniformCuttingCoordinates[EIso::IsoU][CuttingCount[EIso::IsoU] - 2])
578   Иначе
580     Записывает в DeltaU значение FMath::Abs(UniformCuttingCoordinates[EIso::IsoU][IndexU + 1] - UniformCuttingCoordinates[EIso::IsoU][IndexU - 1]) * .5
583 Если (IndexV == 0)
585   Записывает в DeltaV значение FMath::Abs(UniformCuttingCoordinates[EIso::IsoV][1] - UniformCuttingCoordinates[EIso::IsoV][0])
587 Иначе
587   Если (IndexV == CuttingCount[EIso::IsoV] - 1)
589     Записывает в DeltaV значение FMath::Abs(UniformCuttingCoordinates[EIso::IsoV][CuttingCount[EIso::IsoV] - 1] - UniformCuttingCoordinates[EIso::IsoV][CuttingCount[EIso::IsoV] - 2])
591   Иначе
593     Записывает в DeltaV значение FMath::Abs(UniformCuttingCoordinates[EIso::IsoV][IndexV + 1] - UniformCuttingCoordinates[EIso::IsoV][IndexV - 1]) * .5
```

<a id="sym-1274972"></a>

## UE::CADKernel::ScaleAndSwap

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/Grid.cpp, строка 664 · function

```
void UE::CADKernel::ScaleAndSwap(FVector2d & Normal,const FVector2d & StartPoint,const FSurfacicBoundary & Boundary)
```

AST · строки 664–698

```
666 Вызывает Normal.Normalize()
667 Объявляет — FVector2d MainDirection = Normal;
668 Обновляет MainDirection.X операцией /= с Boundary[EIso::IsoU].Length()
669 Обновляет MainDirection.Y операцией /= с Boundary[EIso::IsoV].Length()
671 Объявляет — TFunction<void(const EIso)> SwapAndScale = [&](const EIso Iso) { if (MainDirection[Iso] > 0) { if (FMath::IsNearlyEqual(Boundary[Iso].Max, StartPoint[Iso])) { Normal *= -1.; } } else { if (FMath::IsNearlyEqual(Boundary[IsoU].Min, StartPoint[Iso])) { Normal *= -1.; } } Normal *= Boundary[Iso].Length() / 20; };
690 Если (MainDirection.X > MainDirection.Y)
692   Вызывает SwapAndScale(EIso::IsoU)
694 Иначе
696   Вызывает SwapAndScale(EIso::IsoV)
```

<a id="sym-1274973"></a>

## UE::CADKernel::ScaleAndSwap::__anonfd4bff251202

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/Grid.cpp, строка 672 · function

```
UE::CADKernel::ScaleAndSwap::__anonfd4bff251202(const EIso Iso)
```

Лямбда AST · строки 672–688

```
671 Захват лямбды — [&]
673 Если (MainDirection[Iso] > 0)
675   Если (FMath::IsNearlyEqual(Boundary[Iso].Max, StartPoint[Iso]))
677     Обновляет Normal операцией *= с -1.
680 Иначе
682   Если (FMath::IsNearlyEqual(Boundary[IsoU].Min, StartPoint[Iso]))
684     Обновляет Normal операцией *= с -1.
687 Обновляет Normal операцией *= с Boundary[Iso].Length() / 20
```

<a id="sym-1274974"></a>

## UE::CADKernel::SlightlyDisplacedPolyline

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/Grid.cpp, строка 703 · function

```
void UE::CADKernel::SlightlyDisplacedPolyline(TArray<FVector2d> & D2Points,const FSurfacicBoundary & Boundary)
```

AST · строки 703–715

```
705 Объявляет — FVector2d Normal;
706 Цикл — for (int32 Index = 0; Index < D2Points.Num() - 1; ++Index)
708   Объявляет — const FVector2d Tangent = D2Points[Index + 1] - D2Points[Index];
709   Записывает в Normal значение FVector2d(-Tangent.Y, Tangent.X)
711   Вызывает ScaleAndSwap(Normal, D2Points[Index], Boundary)
712   Обновляет D2Points[Index] операцией += с Normal
714 Обновляет D2Points.Last() операцией += с Normal
```

<a id="sym-1274975"></a>

## UE::CADKernel::FGrid::GetMeshOfLoop

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/Grid.cpp, строка 717 · function

```
void UE::CADKernel::FGrid::GetMeshOfLoop(const FTopologicalLoop & Loop)
```

AST с фрагментами · строки 717–928

```
719 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UE::CADKernel::FGrid::GetMeshOfLoop)
721 Объявляет — int32 LoopNodeCount = 0;
723 Перебор — for (const FOrientedEdge& Edge : Loop.GetEdges())
725   Обновляет LoopNodeCount операцией += с Edge.Entity->GetLinkActiveEdge()->GetMesh()->GetNodeCount() + 2
728 Объявляет — TArray<FVector2d>& Loop2D = FaceLoops2D[EGridSpace::Default2D].Emplace_GetRef();
729 Вызывает Loop2D.Empty(LoopNodeCount)
731 Объявляет — TArray<FVector>& Loop3D = FaceLoops3D.Emplace_GetRef();
732 Вызывает Loop3D.Reserve(LoopNodeCount)
734 Объявляет — TArray<FVector3f>& LoopNormals = NormalsOfFaceLoops.Emplace_GetRef();
735 Вызывает LoopNormals.Reserve(LoopNodeCount)
737 Объявляет — TArray<int32>& LoopIds = NodeIdsOfFaceLoops.Emplace_GetRef();
738 Вызывает LoopIds.Reserve(LoopNodeCount)
740 Перебор — for (const FOrientedEdge& OrientedEdge : Loop.GetEdges())
742   Объявляет — const TSharedPtr<FTopologicalEdge>& Edge = OrientedEdge.Entity;
743   Объявляет — const TSharedRef<FTopologicalEdge>& ActiveEdge = Edge->GetLinkActiveEdge();
745   Объявляет — bool bSameDirection = Edge->IsSameDirection(*ActiveEdge);
747   Объявляет — TArray<double> EdgeCuttingPointCoordinates;
749   Объявляет — const TArray<FCuttingPoint>& CuttingPoints = Edge->GetCuttingPoints();
750   Если (!CuttingPoints.IsEmpty())
752     Вызывает GetCuttingPointCoordinates(CuttingPoints, EdgeCuttingPointCoordinates)
756   Объявляет — FSurfacicPolyline CuttingPolyline(true);
758   Если (Edge->IsDegenerated())
760     Если (EdgeCuttingPointCoordinates.IsEmpty())
762       Объявляет — int32 CuttingPointCount = 2;
763       Перебор — for (const FTopologicalEdge* TwinEdge : Edge->GetTwinEntities())
765         Объявляет — int32 TwinCuttingPointCount = TwinEdge->GetCuttingPoints().Num();
766         Если (TwinCuttingPointCount > CuttingPointCount)
768           Записывает в CuttingPointCount значение TwinCuttingPointCount
771       Вызывает FMesherTools::FillCuttingPointCoordinates(Edge->GetBoundary(), CuttingPointCount, EdgeCuttingPointCoordinates)
774     Вызывает Swap(CuttingPolyline.Coordinates, EdgeCuttingPointCoordinates)
775     Вызывает Edge->Approximate2DPoints(CuttingPolyline.Coordinates, CuttingPolyline.Points2D)
777     Вызывает CuttingPolyline.Points3D.Init(ActiveEdge->GetStartBarycenter(), CuttingPolyline.Coordinates.Num())
779     Объявляет — TArray<FVector2d> D2Points = CuttingPolyline.Points2D;
780     Объявляет — const FSurfacicBoundary& Boundary = Edge->GetCurve()->GetCarrierSurface()->GetBoundary();
782     Вызывает SlightlyDisplacedPolyline(D2Points, Boundary)
783     Вызывает Edge->GetCurve()->GetCarrierSurface()->EvaluateNormals(D2Points, CuttingPolyline.Normals)
785   Иначе
787     Если (EdgeCuttingPointCoordinates.IsEmpty())
789       Объявляет — const TArray<FVector>& MeshVertex3D = ActiveEdge->GetOrCreateMesh(MeshModel).GetNodeCoordinates();
790       Объявляет — TArray<double> ProjectedPointCoords;
792       Вызывает CuttingPolyline.Coordinates.Reserve(MeshVertex3D.Num() + 2)
793       Если (MeshVertex3D.Num())
795         Вызывает Edge->ProjectTwinEdgePoints(MeshVertex3D, bSameDirection, CuttingPolyline.Coordinates)
797       Вызывает CuttingPolyline.Coordinates.Insert(Edge->GetBoundary().GetMin(), 0)
798       Вызывает CuttingPolyline.Coordinates.Add(Edge->GetBoundary().GetMax())
801       Объявляет — bool bProjectionFailed = false;
802       Цикл — for (int32 Index = 0; Index < CuttingPolyline.Coordinates.Num() - 1;)
804         Объявляет — double Diff = CuttingPolyline.Coordinates[Index++];
805         Обновляет Diff операцией -= с CuttingPolyline.Coordinates[Index]
806         Если (Diff > -DOUBLE_SMALL_NUMBER)
808           Записывает в bProjectionFailed значение true
809           Выходит из ближайшего цикла или switch — break;
812       Если (bProjectionFailed)
814         Вызывает FMesherTools::FillCuttingPointCoordinates(Edge->GetBoundary(), MeshVertex3D.Num() + 2, CuttingPolyline.Coordinates)
817     Иначе
819       Вызывает Swap(CuttingPolyline.Coordinates, EdgeCuttingPointCoordinates)
823     Объявляет — const FSurface& CarrierSurface = *OrientedEdge.Entity->GetLoop()->GetFace()->GetCarrierSurface();
824     Если (SurfaceUtilities::IsPlanar(CarrierSurface))
827       Объявляет — TSharedPtr<FRestrictionCurve> Curve = OrientedEdge.Entity->GetCurve();
828       Объявляет — TArray<double> NotDerivableCoordinates;
829       Вызывает Curve->FindNotDerivableCoordinates(Curve->GetBoundary(), 1, NotDerivableCoordinates)
830       Вызывает ArrayUtils::Complete(CuttingPolyline.Coordinates, NotDerivableCoordinates, Curve->GetMinLinearTolerance())
833       Объявляет — TArray<double> CachedCoordinates(CuttingPolyline.Coordinates);
834       Вызывает ArrayUtils::RemoveDuplicates(CuttingPolyline.Coordinates, Curve->GetMinLinearTolerance())
835       Вызывает ensureCADKernel(CuttingPolyline.Coordinates.Num() > 1)
838     Вызывает Edge->ApproximatePolyline(CuttingPolyline)
841   Объявляет — TArray<int32> EdgeVerticesIndex;
842   Если (Edge->IsDegenerated())
844     Вызывает EdgeVerticesIndex.Init(ActiveEdge->GetStartVertex()->GetLinkActiveEntity()->GetOrCreateMesh(MeshModel).GetMesh(), CuttingPolyline.Coordinates.Num())
845     Если (OrientedEdge.Direction == Front)
847       Записывает в EdgeVerticesIndex[0] значение ActiveEdge->GetEndVertex()->GetLinkActiveEntity()->GetOrCreateMesh(MeshModel).GetMesh()
849     Иначе
851       Записывает в EdgeVerticesIndex.Last() значение ActiveEdge->GetEndVertex()->GetLinkActiveEntity()->GetOrCreateMesh(MeshModel).GetMesh()
854   Иначе
854     Если (Edge->IsVirtuallyMeshed())
857       Объявляет — int32 NodeCount = CuttingPolyline.Coordinates.Num();
858       Вызывает EdgeVerticesIndex.Reserve(NodeCount)
859       Объявляет — int32 MiddleNodeIndex = NodeCount / 2;
860       Объявляет — int32 Index = 0;
862       Объявляет — int32 StartVertexMeshId = Edge->GetStartVertex()->GetLinkActiveEntity()->GetOrCreateMesh(MeshModel).GetMesh();
863       Цикл — for (; Index < MiddleNodeIndex; ++Index)
865         Вызывает EdgeVerticesIndex.Add(StartVertexMeshId)
869       Объявляет — int32 EndVertexMeshId = Edge->GetEndVertex()->GetLinkActiveEntity()->GetOrCreateMesh(MeshModel).GetMesh();
870       Цикл — for (; Index < NodeCount; ++Index)
872         Вызывает EdgeVerticesIndex.Add(EndVertexMeshId)
876     Иначе
878       Записывает в EdgeVerticesIndex значение ActiveEdge->GetOrCreateMesh(MeshModel).EdgeVerticesIndex
883       Объявляет — int32 LastID = EdgeVerticesIndex.Last();
884       Цикл с условием — while (EdgeVerticesIndex.Num() < CuttingPolyline.Size())
886         Вызывает EdgeVerticesIndex.Add(LastID)
890   Если (OrientedEdge.Direction != EOrientation::Front)
892     Вызывает CuttingPolyline.Reverse()
895   Если (bSameDirection != (OrientedEdge.Direction == EOrientation::Front))
897     Вызывает Algo::Reverse(EdgeVerticesIndex)
900   Вызывает ensureCADKernel(CuttingPolyline.Size() > 1)
902   Вызывает Loop2D.Append(MoveTemp(CuttingPolyline.Points2D))
904   Вызывает Loop2D.SetNum(Loop2D.Num() - 1, EAllowShrinking::No)
906   Объявляет — int32 LastIndex = Loop3D.Num();
907   Вызывает Loop3D.Append(MoveTemp(CuttingPolyline.Points3D))
908   Записывает в Loop3D[LastIndex] значение (ActiveEdge->GetStartVertex((OrientedEdge.Direction == EOrientation::Front) == bSameDirection)->GetLinkActiveEntity()->GetBarycenter())
910   Вызывает Loop3D.SetNum(Loop3D.Num() - 1, EAllowShrinking::No)
912   Вызывает LoopNormals.Append(MoveTemp(CuttingPolyline.Normals))
914   Вызывает LoopNormals.SetNum(LoopNormals.Num() - 1, EAllowShrinking::No)
916   Вызывает LoopIds.Append(MoveTemp(EdgeVerticesIndex))
918   Вызывает LoopIds.SetNum(LoopIds.Num() - 1, EAllowShrinking::No)
921 Если (Loop2D.Num() < 3)
923   Вызывает FaceLoops2D[EGridSpace::Default2D].Pop()
924   Вызывает FaceLoops3D.Pop()
925   Вызывает NormalsOfFaceLoops.Pop()
926   Вызывает NodeIdsOfFaceLoops.Pop()
```

<a id="sym-1274976"></a>

## UE::CADKernel::FGrid::GetMeshOfThinZone

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/Grid.cpp, строка 930 · function

```
void UE::CADKernel::FGrid::GetMeshOfThinZone(const FThinZone2D & ThinZone)
```

AST с фрагментами · строки 930–1079

```
932 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UE::CADKernel::FGrid::GetMeshOfThinZone)
939 Объявляет — TFunction<void(const FThinZoneSide&, TArray<int32>&)> GetThinZoneSideMesh = [this](const FThinZoneSide& Side, TArray<int32>& MeshIndices) { FAddMeshNodeFunc AddMeshNode = [&MeshIndices](int32 NodeIndice, const FVector2d& MeshNode2D, double MeshingTolerance, const FEdgeSegment& EdgeSegment, const FPairOfIndex& OppositeNodeIndices) { if (MeshIndices.IsEmpty() || MeshIndices.Last() != NodeIndice) { MeshIndices.Add(NodeIndice); } }; FReserveContainerFunc Reserve = [&MeshIndices](int32 MeshVertexCount) { MeshIndices.Reserve(MeshIndices.Num() + MeshVertexCount); }; const bool bWithTolerance = false; Side.GetExistingMeshNodes(GetFace(), MeshModel, Reserve, AddMeshNode, bWithTolerance); };
957 Объявляет — TFunction<bool(int32, int32&, int32&)> FindLoopAndNodeIndex = [&NodeIdsOfLoops = NodeIdsOfFaceLoops](int32 NodeId, int32& LoopIndex, int32& LoopNodeIndex) { bool bFind = false; for (LoopIndex = 0; LoopIndex < NodeIdsOfLoops.Num(); ++LoopIndex) { TArray<int32>& NodeIdsOfLoop = NodeIdsOfLoops[LoopIndex]; for (LoopNodeIndex = 0; LoopNodeIndex < NodeIdsOfLoop.Num(); ++LoopNodeIndex) { if (NodeIdsOfLoop[LoopNodeIndex] == NodeId) { return true; } } } LoopIndex = -1; LoopNodeIndex = -1; return false; };
976 Объявляет — TFunction<void(const TArray<int32>&, TArray<FVector2d>&)> GetThinZoneMeshCoordinates = [&NodeIdsOfLoops = NodeIdsOfFaceLoops, &Loops2D = FaceLoops2D, &FindLoopAndNodeIndex](const TArray<int32>& ThinZoneNodeIds, TArray<FVector2d>& ThinZonePoints) { ThinZonePoints.Reset(ThinZoneNodeIds.Num()); int32 LoopIndex = 0; int32 LoopNodeIndex = 0; for (int32 NodeId : ThinZoneNodeIds) { if (LoopIndex >= 0) { const int32 NextLoopNodeIndex = (LoopNodeIndex == NodeIdsOfLoops[LoopIndex].Num() - 1) ? 0 : LoopNodeIndex + 1; if (NodeIdsOfLoops[LoopIndex][NextLoopNodeIndex] == NodeId) { LoopNodeIndex = NextLoopNodeIndex; } else { const int32 PrevLoopNodeIndex = LoopNodeIndex ? LoopNodeIndex - 1 : NodeIdsOfLoops[LoopIndex].Num() - 1; if (NodeIdsOfLoops[LoopIndex][PrevLoopNodeIndex] == NodeId) { LoopNodeIndex = PrevLoopNodeIndex; } else { LoopIndex = -1; } } } if (LoopIndex < 0 && !FindLoopAndNodeIndex(NodeId, LoopIndex, LoopNodeIndex)) { continue; } ThinZonePoints.Emplace(Loops2D[EGridSpace::UniformScaled][LoopIndex][LoopNodeIndex]); } };
1015 Объявляет — TFunction<void(TArray<FVector2d>&)> RemoveDuplicatedNode = [](TArray<FVector2d>& ThinZoneMesh) { if (ThinZoneMesh.Num() > 1) { // Remove Duplicated Node constexpr double Tolerance = DOUBLE_SMALL_NUMBER; for (int32 Index = ThinZoneMesh.Num() - 1; Index > 0; --Index) { double SquareDist = FVector2d::DistSquared(ThinZoneMesh[Index - 1], ThinZoneMesh[Index]); if (SquareDist < Tolerance) { ThinZoneMesh.RemoveAt(Index); } } if (ThinZoneMesh.Num() > 2) { double SquareDist = FVector2d::DistSquared(ThinZoneMesh[0], ThinZoneMesh.Last()); if (SquareDist < Tolerance) { ThinZoneMesh.RemoveAt(ThinZoneMesh.Num() - 1); } } } };
1040 Объявляет — const bool FirstSideIsClosed = ThinZone.GetFirstSide().IsClosed();
1041 Объявляет — const bool SecondSideIsClosed = ThinZone.GetSecondSide().IsClosed();
1043 Объявляет — TArray<int32> ThinZoneNodeIds;
1044 Вызывает GetThinZoneSideMesh(ThinZone.GetFirstSide(), ThinZoneNodeIds)
1045 Объявляет — const int32 FirstSideSize = ThinZoneNodeIds.Num();
1047 Если (FirstSideSize < 2)
1049   Завершает вызов без значения
1052 Если (FirstSideIsClosed && SecondSideIsClosed)
1054   Объявляет — TArray<FVector2d>& ThinZoneMesh = FaceLoops2D[EGridSpace::UniformScaled].Emplace_GetRef();
1055   Вызывает GetThinZoneMeshCoordinates(ThinZoneNodeIds, ThinZoneMesh)
1056   Вызывает RemoveDuplicatedNode(ThinZoneMesh)
1057   Вызывает ThinZoneNodeIds.Reset()
1060 Вызывает GetThinZoneSideMesh(ThinZone.GetSecondSide(), ThinZoneNodeIds)
1061 Объявляет — const int32 SecondSideSize = (FirstSideIsClosed && SecondSideIsClosed) ? ThinZoneNodeIds.Num() : ThinZoneNodeIds.Num() - FirstSideSize;
1062 Если (SecondSideSize < 2)
1064   Если (FirstSideIsClosed && SecondSideIsClosed)
1066     Вызывает FaceLoops2D[EGridSpace::UniformScaled].Pop()
1068   Завершает вызов без значения
1071 Объявляет — TArray<FVector2d>& ThinZoneMesh = FaceLoops2D[EGridSpace::UniformScaled].Emplace_GetRef();
1072 Вызывает GetThinZoneMeshCoordinates(ThinZoneNodeIds, ThinZoneMesh)
1073 Вызывает RemoveDuplicatedNode(ThinZoneMesh)
1075 Если (ThinZoneMesh.Num() < 4)
1077   Вызывает FaceLoops2D[EGridSpace::UniformScaled].Pop()
```

<a id="sym-1274977"></a>

## UE::CADKernel::FGrid::GetMeshOfThinZone::__anonfd4bff251302

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/Grid.cpp, строка 940 · function

```
UE::CADKernel::FGrid::GetMeshOfThinZone::__anonfd4bff251302(const FThinZoneSide& Side, TArray<int32>& MeshIndices)
```

Лямбда AST · строки 940–955

```
939 Захват лямбды — [this]
941 Объявляет — FAddMeshNodeFunc AddMeshNode = [&MeshIndices](int32 NodeIndice, const FVector2d& MeshNode2D, double MeshingTolerance, const FEdgeSegment& EdgeSegment, const FPairOfIndex& OppositeNodeIndices) { if (MeshIndices.IsEmpty() || MeshIndices.Last() != NodeIndice) { MeshIndices.Add(NodeIndice); } };
949 Объявляет — FReserveContainerFunc Reserve = [&MeshIndices](int32 MeshVertexCount) { MeshIndices.Reserve(MeshIndices.Num() + MeshVertexCount); };
953 Объявляет — const bool bWithTolerance = false;
954 Вызывает Side.GetExistingMeshNodes(GetFace(), MeshModel, Reserve, AddMeshNode, bWithTolerance)
```

<a id="sym-1274978"></a>

## UE::CADKernel::FGrid::GetMeshOfThinZone::__anonfd4bff251302::__anonfd4bff251402

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/Grid.cpp, строка 942 · function

```
UE::CADKernel::FGrid::GetMeshOfThinZone::__anonfd4bff251302::__anonfd4bff251402(int32 NodeIndice, const FVector2d& MeshNode2D, double MeshingTolerance, const FEdgeSegment& EdgeSegment, const FPairOfIndex& OppositeNodeIndices)
```

Лямбда AST · строки 942–947

```
941 Захват лямбды — [&MeshIndices]
943 Если (MeshIndices.IsEmpty() || MeshIndices.Last() != NodeIndice)
945   Вызывает MeshIndices.Add(NodeIndice)
```

<a id="sym-1274979"></a>

## UE::CADKernel::FGrid::GetMeshOfThinZone::__anonfd4bff251302::__anonfd4bff251502

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/Grid.cpp, строка 950 · function

```
UE::CADKernel::FGrid::GetMeshOfThinZone::__anonfd4bff251302::__anonfd4bff251502(int32 MeshVertexCount)
```

Лямбда AST · строки 950–952

```
949 Захват лямбды — [&MeshIndices]
951 Вызывает MeshIndices.Reserve(MeshIndices.Num() + MeshVertexCount)
```

<a id="sym-1274980"></a>

## UE::CADKernel::FGrid::GetMeshOfThinZone::__anonfd4bff251602

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/Grid.cpp, строка 958 · function

```
UE::CADKernel::FGrid::GetMeshOfThinZone::__anonfd4bff251602(int32 NodeId, int32& LoopIndex, int32& LoopNodeIndex)
```

Лямбда AST · строки 958–974

```
957 Захват лямбды — [&NodeIdsOfLoops = NodeIdsOfFaceLoops]
959 Объявляет — bool bFind = false;
960 Цикл — for (LoopIndex = 0; LoopIndex < NodeIdsOfLoops.Num(); ++LoopIndex)
962   Объявляет — TArray<int32>& NodeIdsOfLoop = NodeIdsOfLoops[LoopIndex];
963   Цикл — for (LoopNodeIndex = 0; LoopNodeIndex < NodeIdsOfLoop.Num(); ++LoopNodeIndex)
965     Если (NodeIdsOfLoop[LoopNodeIndex] == NodeId)
967       Возвращает true
971 Записывает в LoopIndex значение -1
972 Записывает в LoopNodeIndex значение -1
973 Возвращает false
```

<a id="sym-1274981"></a>

## UE::CADKernel::FGrid::GetMeshOfThinZone::__anonfd4bff251702

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/Grid.cpp, строка 977 · function

```
UE::CADKernel::FGrid::GetMeshOfThinZone::__anonfd4bff251702(const TArray<int32>& ThinZoneNodeIds, TArray<FVector2d>& ThinZonePoints)
```

Лямбда AST · строки 977–1013

```
976 Захват лямбды — [&NodeIdsOfLoops = NodeIdsOfFaceLoops, &Loops2D = FaceLoops2D, &FindLoopAndNodeIndex]
978 Вызывает ThinZonePoints.Reset(ThinZoneNodeIds.Num())
980 Объявляет — int32 LoopIndex = 0;
981 Объявляет — int32 LoopNodeIndex = 0;
983 Перебор — for (int32 NodeId : ThinZoneNodeIds)
985   Если (LoopIndex >= 0)
987     Объявляет — const int32 NextLoopNodeIndex = (LoopNodeIndex == NodeIdsOfLoops[LoopIndex].Num() - 1) ? 0 : LoopNodeIndex + 1;
988     Если (NodeIdsOfLoops[LoopIndex][NextLoopNodeIndex] == NodeId)
990       Записывает в LoopNodeIndex значение NextLoopNodeIndex
992     Иначе
994       Объявляет — const int32 PrevLoopNodeIndex = LoopNodeIndex ? LoopNodeIndex - 1 : NodeIdsOfLoops[LoopIndex].Num() - 1;
995       Если (NodeIdsOfLoops[LoopIndex][PrevLoopNodeIndex] == NodeId)
997         Записывает в LoopNodeIndex значение PrevLoopNodeIndex
999       Иначе
1001         Записывает в LoopIndex значение -1
1006   Если (LoopIndex < 0 && !FindLoopAndNodeIndex(NodeId, LoopIndex, LoopNodeIndex))
1008     Переходит к следующей итерации — continue;
1011   Вызывает ThinZonePoints.Emplace(Loops2D[EGridSpace::UniformScaled][LoopIndex][LoopNodeIndex])
```

<a id="sym-1274982"></a>

## UE::CADKernel::FGrid::GetMeshOfThinZone::__anonfd4bff251802

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/Grid.cpp, строка 1016 · function

```
UE::CADKernel::FGrid::GetMeshOfThinZone::__anonfd4bff251802(TArray<FVector2d>& ThinZoneMesh)
```

Лямбда AST · строки 1016–1038

```
1015 Захват лямбды — []
1017 Если (ThinZoneMesh.Num() > 1)
1020   Объявляет — constexpr double Tolerance = DOUBLE_SMALL_NUMBER;
1021   Цикл — for (int32 Index = ThinZoneMesh.Num() - 1; Index > 0; --Index)
1023     Объявляет — double SquareDist = FVector2d::DistSquared(ThinZoneMesh[Index - 1], ThinZoneMesh[Index]);
1024     Если (SquareDist < Tolerance)
1026       Вызывает ThinZoneMesh.RemoveAt(Index)
1029   Если (ThinZoneMesh.Num() > 2)
1031     Объявляет — double SquareDist = FVector2d::DistSquared(ThinZoneMesh[0], ThinZoneMesh.Last());
1032     Если (SquareDist < Tolerance)
1034       Вызывает ThinZoneMesh.RemoveAt(ThinZoneMesh.Num() - 1)
```

<a id="sym-1274983"></a>

## UE::CADKernel::FGrid::GetMeshOfLoops

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/Grid.cpp, строка 1081 · function

```
bool UE::CADKernel::FGrid::GetMeshOfLoops()
```

AST с фрагментами · строки 1081–1149

```
1083 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UE::CADKernel::FGrid::GetMeshOfLoops)
1085 Объявляет — int32 LoopCount = Face.GetLoops().Num();
1086 Вызывает FaceLoops2D[EGridSpace::Default2D].Reserve(LoopCount)
1088 Вызывает FaceLoops3D.Reserve(LoopCount)
1089 Вызывает NormalsOfFaceLoops.Reserve(LoopCount)
1090 Вызывает NodeIdsOfFaceLoops.Reserve(LoopCount)
1093 Перебор — for (const TSharedPtr<FTopologicalLoop>& Loop : Face.GetLoops())
1095   Если (Loop->IsExternal())
1097     Вызывает GetMeshOfLoop(*Loop)
1098     Выходит из ближайшего цикла или switch — break;
1102 Перебор — for (const TSharedPtr<FTopologicalLoop>& Loop : Face.GetLoops())
1104   Если (!Loop->IsExternal())
1106     Вызывает GetMeshOfLoop(*Loop)
1110 Если (CheckIfExternalLoopIsDegenerate())
1112   Возвращает false
1115 Вызывает ScaleLoops()
1117 Если (Face.HasThinZone())
1119   Перебор — for (const FThinZone2D& ThinZone : Face.GetThinZones())
1121     Вызывает GetMeshOfThinZone(ThinZone)
1126 Объявляет — const FSurfacicBoundary& Bounds = Face.GetBoundary();
1127 Перебор — for (TArray<FVector2d>& Loop : FaceLoops2D[EGridSpace::Default2D])
1129   Перебор — for (FVector2d& Point : Loop)
1131     Вызывает Bounds.MoveInsideIfNot(Point)
1135 Объявляет — FSurfacicBoundary UniformScaleBounds;
1136 Вызывает UniformScaleBounds[IsoU].Set(UniformCuttingCoordinates[IsoU][0], UniformCuttingCoordinates[IsoU].Last())
1137 Вызывает UniformScaleBounds[IsoV].Set(UniformCuttingCoordinates[IsoV][0], UniformCuttingCoordinates[IsoV].Last())
1140 Перебор — for (TArray<FVector2d>& Loop : FaceLoops2D[EGridSpace::UniformScaled])
1142   Перебор — for (FVector2d& Point : Loop)
1144     Вызывает UniformScaleBounds.MoveInsideIfNot(Point)
1148 Возвращает true
```

<a id="sym-1274984"></a>

## UE::CADKernel::FGrid::ScaleLoops

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/Grid.cpp, строка 1151 · function

```
void UE::CADKernel::FGrid::ScaleLoops()
```

AST · строки 1151–1185

```
1153 Объявляет — int32 ThinZoneNum = 0;
1154 Если (Face.HasThinZone())
1156   Записывает в ThinZoneNum значение Face.GetThinZones().Num()
1159 Вызывает FaceLoops2D[EGridSpace::Scaled].SetNum(FaceLoops2D[EGridSpace::Default2D].Num())
1160 Вызывает FaceLoops2D[EGridSpace::UniformScaled].Reserve(FaceLoops2D[EGridSpace::Default2D].Num() + ThinZoneNum)
1161 Вызывает FaceLoops2D[EGridSpace::UniformScaled].SetNum(FaceLoops2D[EGridSpace::Default2D].Num())
1163 Цикл — for (int32 IndexBoudnary = 0; IndexBoudnary < FaceLoops2D[EGridSpace::Default2D].Num(); ++IndexBoudnary)
1165   Объявляет — const TArray<FVector2d>& Loop = FaceLoops2D[EGridSpace::Default2D][IndexBoudnary];
1166   Объявляет — TArray<FVector2d>& ScaledLoop = FaceLoops2D[EGridSpace::Scaled][IndexBoudnary];
1167   Объявляет — TArray<FVector2d>& UniformScaledLoop = FaceLoops2D[EGridSpace::UniformScaled][IndexBoudnary];
1169   Вызывает ScaledLoop.SetNum(Loop.Num())
1170   Вызывает UniformScaledLoop.SetNum(Loop.Num())
1172   Объявляет — int32 IndexU = 0;
1173   Объявляет — int32 IndexV = 0;
1174   Цикл — for (int32 Index = 0; Index < Loop.Num(); ++Index)
1176     Объявляет — const FVector2d& Point = Loop[Index];
1178     Вызывает ArrayUtils::FindCoordinateIndex(CoordinateGrid[EIso::IsoU], Point.X, IndexU)
1179     Вызывает ArrayUtils::FindCoordinateIndex(CoordinateGrid[EIso::IsoV], Point.Y, IndexV)
1181     Вызывает ComputeNewCoordinate(Points2D[EGridSpace::Scaled], IndexU, IndexV, Point, ScaledLoop[Index])
1182     Вызывает ComputeNewCoordinate(Points2D[EGridSpace::UniformScaled], IndexU, IndexV, Point, UniformScaledLoop[Index])
```

<a id="sym-1274985"></a>

## UE::CADKernel::FGrid::CheckIf2DGridIsDegenerate

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/Grid.cpp, строка 1187 · function

```
bool UE::CADKernel::FGrid::CheckIf2DGridIsDegenerate() const
```

AST · строки 1187–1209

```
1189 Объявляет — TFunction<bool(EIso)> IsDegenerate = [&](EIso Iso) -> bool { double MaxDelta = 0; for (int32 Index = 1; Index < CoordinateGrid[Iso].Num(); ++Index) { double Delta = CoordinateGrid[Iso][Index] - CoordinateGrid[Iso][Index - 1]; if (Delta > MaxDelta) { MaxDelta = Delta; } } return MaxDelta < FaceTolerance[Iso]; };
1203 Если (IsDegenerate(EIso::IsoU) || IsDegenerate(EIso::IsoV))
1205   Вызывает SetAsDegenerated()
1206   Возвращает true
1208 Возвращает false
```

<a id="sym-1274986"></a>

## UE::CADKernel::FGrid::CheckIf2DGridIsDegenerate::__anonfd4bff251902

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/Grid.cpp, строка 1190 · function

```
bool UE::CADKernel::FGrid::CheckIf2DGridIsDegenerate::__anonfd4bff251902(EIso Iso)
```

Лямбда AST · строки 1190–1201

```
1189 Захват лямбды — [&]
1191 Объявляет — double MaxDelta = 0;
1192 Цикл — for (int32 Index = 1; Index < CoordinateGrid[Iso].Num(); ++Index)
1194   Объявляет — double Delta = CoordinateGrid[Iso][Index] - CoordinateGrid[Iso][Index - 1];
1195   Если (Delta > MaxDelta)
1197     Записывает в MaxDelta значение Delta
1200 Возвращает MaxDelta < FaceTolerance[Iso]
```

<a id="sym-1274987"></a>

## UE::CADKernel::FGrid::FindInnerFacePoints

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/Grid.cpp, строка 1211 · function

```
void UE::CADKernel::FGrid::FindInnerFacePoints()
```

AST с фрагментами · строки 1211–1525

```
1213 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UE::CADKernel::FGrid::FindInnerFacePoints)
1223 Объявляет — TFunction<void(TArray<char>&, int32)> AddIntersection = [](TArray<char>& Intersect, int32 Index) { Intersect[Index] = Intersect[Index] > 0 ? 0 : 1; };
1228 Объявляет — TArray<char> VForwardIntersectCount;
1229 Объявляет — TArray<char> VBackwardIntersectCount;
1230 Объявляет — TArray<char> UForwardIntersectCount;
1231 Объявляет — TArray<char> UBackwardIntersectCount;
1232 Объявляет — TArray<char> IntersectLoop;
1234 Вызывает IntersectLoop.Init(0, CuttingSize)
1235 Вызывает NodeMarkers.Init(ENodeMarker::IsInside, CuttingSize)
1237 Вызывает VForwardIntersectCount.Init(0, CuttingSize)
1238 Вызывает VBackwardIntersectCount.Init(0, CuttingSize)
1239 Вызывает UForwardIntersectCount.Init(0, CuttingSize)
1240 Вызывает UBackwardIntersectCount.Init(0, CuttingSize)
1244 Объявляет — const double SmallToleranceU = DOUBLE_SMALL_NUMBER;
1245 Объявляет — const double SmallToleranceV = DOUBLE_SMALL_NUMBER;
1248 Объявляет — int32 IndexV = 0;
1249 Объявляет — int32 IndexU = 0;
1250 Перебор — for (TArray<FVector2d>& Loop : FaceLoops2D[EGridSpace::UniformScaled])
1252   Перебор — for (FVector2d& Point : Loop)
1254     Цикл с условием — while (IndexV != 0 && (Point.Y < UniformCuttingCoordinates[EIso::IsoV][IndexV]))
1256       Операция — IndexV--
1258     Цикл — for (; IndexV < CuttingCount[EIso::IsoV]; ++IndexV)
1260       Если (Point.Y + SmallToleranceV < UniformCuttingCoordinates[EIso::IsoV][IndexV])
1262         Выходит из ближайшего цикла или switch — break;
1264       Если (Point.Y - SmallToleranceV > UniformCuttingCoordinates[EIso::IsoV][IndexV])
1266         Переходит к следующей итерации — continue;
1269       Если (IndexV == 0)
1271         Обновляет Point.Y операцией += с SmallToleranceV
1273       Иначе
1275         Обновляет Point.Y операцией -= с SmallToleranceV
1278       Выходит из ближайшего цикла или switch — break;
1280     Если (IndexV == CuttingCount[EIso::IsoV])
1282       Операция — IndexV--
1285     Цикл с условием — while (IndexU != 0 && (Point.X < UniformCuttingCoordinates[EIso::IsoU][IndexU]))
1287       Операция — IndexU--
1289     Цикл — for (; IndexU < CuttingCount[EIso::IsoU]; ++IndexU)
1291       Если (Point.X + SmallToleranceU < UniformCuttingCoordinates[EIso::IsoU][IndexU])
1293         Выходит из ближайшего цикла или switch — break;
1295       Если (Point.X - SmallToleranceU > UniformCuttingCoordinates[EIso::IsoU][IndexU])
1297         Переходит к следующей итерации — continue;
1300       Если (IndexU == 0)
1302         Обновляет Point.X операцией += с SmallToleranceU
1304       Иначе
1306         Обновляет Point.X операцией -= с SmallToleranceU
1308       Выходит из ближайшего цикла или switch — break;
1310     Если (IndexU == CuttingCount[EIso::IsoU])
1312       Операция — IndexU--
1319 Перебор — for (const TArray<FVector2d>& Loop : FaceLoops2D[EGridSpace::UniformScaled])
1321   Объявляет — const FVector2d* FirstSegmentPoint = &Loop.Last();
1322   Перебор — for (const FVector2d& LoopPoint : Loop)
1324     Объявляет — const FVector2d* SecondSegmentPoint = &LoopPoint;
1325     Объявляет — double UMin = FirstSegmentPoint->X;
1326     Объявляет — double VMin = FirstSegmentPoint->Y;
1327     Объявляет — double Umax = SecondSegmentPoint->X;
1328     Объявляет — double Vmax = SecondSegmentPoint->Y;
1329     Вызывает FMath::GetMinMax(UMin, Umax)
1330     Вызывает FMath::GetMinMax(VMin, Vmax)
1336     Объявляет — FVector2d PointA;
1337     Объявляет — FVector2d PointB;
1338     Если (FirstSegmentPoint->Y < SecondSegmentPoint->Y)
1340       Записывает в PointA значение *FirstSegmentPoint
1341       Записывает в PointB значение *SecondSegmentPoint
1343     Иначе
1345       Записывает в PointA значение *SecondSegmentPoint
1346       Записывает в PointB значение *FirstSegmentPoint
1348     Объявляет — double ABv = PointB.Y - PointA.Y;
1349     Объявляет — double ABu = PointB.X - PointA.X;
1350     Объявляет — double AuABVMinusAvABu = PointA.X * ABv - PointA.Y * ABu;
1352     Объявляет — int32 IndexV = 0;
1353     Объявляет — int32 Index = 0;
1354     Цикл — for (; IndexV < CuttingCount[EIso::IsoV]; ++IndexV)
1356       Если (UniformCuttingCoordinates[EIso::IsoV][IndexV] >= VMin)
1358         Выходит из ближайшего цикла или switch — break;
1360       Обновляет Index операцией += с CuttingCount[EIso::IsoU]
1363     Цикл — for (; IndexV < CuttingCount[EIso::IsoV]; ++IndexV)
1365       Если (UniformCuttingCoordinates[EIso::IsoV][IndexV] > Vmax)
1367         Выходит из ближайшего цикла или switch — break;
1370       Цикл — for (int32 IndexU = 0; IndexU < CuttingCount[EIso::IsoU]; ++IndexU, ++Index)
1373         Если (IntersectLoop[Index])
1375           Переходит к следующей итерации — continue;
1378         Если (UniformCuttingCoordinates[EIso::IsoU][IndexU] < UMin)
1380           Вызывает AddIntersection(UForwardIntersectCount, Index)
1382         Иначе
1382           Если (UniformCuttingCoordinates[EIso::IsoU][IndexU] > Umax)
1384             Вызывает AddIntersection(UBackwardIntersectCount, Index)
1386           Иначе
1388             Объявляет — double APvectAB = UniformCuttingCoordinates[EIso::IsoV][IndexV] * ABu - UniformCuttingCoordinates[EIso::IsoU][IndexU] * ABv + AuABVMinusAvABu;
1389             Если (APvectAB > DOUBLE_SMALL_NUMBER)
1391               Вызывает AddIntersection(UForwardIntersectCount, Index)
1393             Иначе
1393               Если (APvectAB < DOUBLE_SMALL_NUMBER)
1395                 Вызывает AddIntersection(UBackwardIntersectCount, Index)
1397               Иначе
1399                 Записывает в IntersectLoop[Index] значение 1
1404     Записывает в FirstSegmentPoint значение SecondSegmentPoint
1409 Перебор — for (const TArray<FVector2d>& Loop : FaceLoops2D[EGridSpace::UniformScaled])
1411   Объявляет — const FVector2d* FirstSegmentPoint = &Loop.Last();
1412   Перебор — for (const FVector2d& LoopPoint : Loop)
1414     Объявляет — const FVector2d* SecondSegmentPoint = &LoopPoint;
1415     Объявляет — double UMin = FirstSegmentPoint->X;
1416     Объявляет — double VMin = FirstSegmentPoint->Y;
1417     Объявляет — double Umax = SecondSegmentPoint->X;
1418     Объявляет — double Vmax = SecondSegmentPoint->Y;
1419     Вызывает FMath::GetMinMax(UMin, Umax)
1420     Вызывает FMath::GetMinMax(VMin, Vmax)
1426     Объявляет — FVector2d PointA;
1427     Объявляет — FVector2d PointB;
1428     Если (FirstSegmentPoint->X < SecondSegmentPoint->X)
1430       Записывает в PointA значение *FirstSegmentPoint
1431       Записывает в PointB значение *SecondSegmentPoint
1433     Иначе
1435       Записывает в PointA значение *SecondSegmentPoint
1436       Записывает в PointB значение *FirstSegmentPoint
1439     Объявляет — double ABu = PointB.X - PointA.X;
1440     Объявляет — double ABv = PointB.Y - PointA.Y;
1441     Объявляет — double AuABVMinusAvABu = PointA.X * ABv - PointA.Y * ABu;
1442     Объявляет — int32 Index = 0;
1443     Цикл — for (int32 IndexU = 0; IndexU < CuttingCount[EIso::IsoU]; ++IndexU)
1445       Если (UniformCuttingCoordinates[EIso::IsoU][IndexU] < UMin)
1447         Переходит к следующей итерации — continue;
1450       Если (UniformCuttingCoordinates[EIso::IsoU][IndexU] >= Umax)
1452         Переходит к следующей итерации — continue;
1455       Записывает в Index значение IndexU
1456       Цикл — for (int32 IndexV = 0; IndexV < CuttingCount[EIso::IsoV]; ++IndexV, Index += CuttingCount[EIso::IsoU])
1458         Если (IntersectLoop[Index])
1460           Переходит к следующей итерации — continue;
1463         Если (UniformCuttingCoordinates[EIso::IsoV][IndexV] < VMin)
1465           Вызывает AddIntersection(VForwardIntersectCount, Index)
1467         Иначе
1467           Если (UniformCuttingCoordinates[EIso::IsoV][IndexV] > Vmax)
1469             Вызывает AddIntersection(VBackwardIntersectCount, Index)
1471           Иначе
1473             Объявляет — double APvectAB = UniformCuttingCoordinates[EIso::IsoV][IndexV] * ABu - UniformCuttingCoordinates[EIso::IsoU][IndexU] * ABv + AuABVMinusAvABu;
1474             Если (APvectAB > DOUBLE_SMALL_NUMBER)
1476               Вызывает AddIntersection(VBackwardIntersectCount, Index)
1478             Иначе
1478               Если (APvectAB < DOUBLE_SMALL_NUMBER)
1480                 Вызывает AddIntersection(VForwardIntersectCount, Index)
1482               Иначе
1484                 Записывает в IntersectLoop[Index] значение 1
1489     Записывает в FirstSegmentPoint значение SecondSegmentPoint
1493 Цикл — for (int32 Index = 0; Index < CuttingSize; ++Index)
1495   Если (IntersectLoop[Index])
1497     Вызывает ResetInsideLoop(Index)
1498     Операция — CountOfInnerNodes--
1499     Переходит к следующей итерации — continue;
1502   Объявляет — int32 IsInside = 0;
1503   Если (UForwardIntersectCount[Index] > 0)
1505     Операция — IsInside++
1507   Если (UBackwardIntersectCount[Index] > 0)
1509     Операция — IsInside++
1511   Если (VForwardIntersectCount[Index] > 0)
1513     Операция — IsInside++
1515   Если (VBackwardIntersectCount[Index] > 0)
1517     Операция — IsInside++
1519   Если (IsInside < 3)
1521     Вызывает ResetInsideLoop(Index)
1522     Операция — CountOfInnerNodes--
```

<a id="sym-1274988"></a>

## UE::CADKernel::FGrid::FindInnerFacePoints::__anonfd4bff251a02

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/Grid.cpp, строка 1224 · function

```
UE::CADKernel::FGrid::FindInnerFacePoints::__anonfd4bff251a02(TArray<char>& Intersect, int32 Index)
```

Лямбда AST · строки 1224–1226

```
1223 Захват лямбды — []
1225 Записывает в Intersect[Index] значение Intersect[Index] > 0 ? 0 : 1
```

<a id="sym-1274989"></a>

## UE::CADKernel::FGrid::CheckIfExternalLoopIsDegenerate

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/Grid.cpp, строка 1527 · function

```
bool UE::CADKernel::FGrid::CheckIfExternalLoopIsDegenerate() const
```

AST · строки 1527–1544

```
1529 Если (FaceLoops2D[EGridSpace::Default2D].Num() == 0)
1531   Вызывает SetAsDegenerated()
1532   Возвращает true
1537 Если (FaceLoops2D[EGridSpace::Default2D][0].Num() < 3)
1539   Вызывает SetAsDegenerated()
1540   Возвращает true
1543 Возвращает false
```

<a id="sym-1274990"></a>

## UE::CADKernel::ENUM_CLASS_FLAGS

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/Grid.h, строка 37 · prototype

```
UE::CADKernel::ENUM_CLASS_FLAGS(ENodeMarker)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1274991"></a>

## UE::CADKernel::FGrid::GetCoordinateGrid

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/Grid.h, строка 49 · function

```
const FCoordinateGrid & UE::CADKernel::FGrid::GetCoordinateGrid() const
```

Границы Ctags · строки 49–52

```
51 Возвращает CoordinateGrid
```

<a id="sym-1274992"></a>

## UE::CADKernel::FGrid::FGrid

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/Grid.h, строка 95 · prototype

```
UE::CADKernel::FGrid::FGrid(FTopologicalFace & InFace,FModelMesh & InShellMesh)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274946)

<a id="sym-1274993"></a>

## UE::CADKernel::FGrid::~FGrid

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/Grid.h, строка 98 · function

```
UE::CADKernel::FGrid::~FGrid()
```

Передаёт управление Close3DDebugSession с аргументами bDisplay. Сам вызов записан как отдельная инструкция.

AST · строки 98–101

```
100 Вызывает Close3DDebugSession(bDisplay)
```

<a id="sym-1274994"></a>

## UE::CADKernel::FGrid::~FGrid

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/Grid.h, строка 103 · prototype

```
UE::CADKernel::FGrid::~FGrid()
```

[Разбор связанной реализации](symbols-1275.md#sym-1274993)

<a id="sym-1274995"></a>

## UE::CADKernel::FGrid::DefineCuttingParameters

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/Grid.h, строка 114 · prototype

```
void UE::CADKernel::FGrid::DefineCuttingParameters()
```

[Разбор связанной реализации](symbols-1275.md#sym-1274948)

Комментарий исходника

```
Defines the cutting coordinate of the grid according to mesh criteria and the existing mesh of bordering edges (loop's edges)
@see GetPreferredUVCoordinatesFromNeighbours
```

<a id="sym-1274996"></a>

## UE::CADKernel::FGrid::DefineCuttingParameters

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/Grid.h, строка 115 · prototype

```
void UE::CADKernel::FGrid::DefineCuttingParameters(EIso Iso,FCuttingGrid & Neighbors)
```

[Разбор связанной реализации](symbols-1275.md#sym-1274949)

<a id="sym-1274997"></a>

## UE::CADKernel::FGrid::GeneratePointCloud

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/Grid.h, строка 122 · prototype

```
bool UE::CADKernel::FGrid::GeneratePointCloud()
```

[Разбор связанной реализации](symbols-1275.md#sym-1274953)

Комментарий исходника

```
Computes the 2d Points, 3D points and Normals of the grid.
call of DefineCuttingParameters is mandatory called before
@return false if the grid is degenerated
```

<a id="sym-1274998"></a>

## UE::CADKernel::FGrid::ProcessPointCloud

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/Grid.h, строка 129 · prototype

```
void UE::CADKernel::FGrid::ProcessPointCloud()
```

[Разбор связанной реализации](symbols-1275.md#sym-1274947)

Комментарий исходника

```
Process the generated point cloud to compute the scaled parametric spaces and to identify outer points of the face
@see IsNodeInsideFace
@see Points2D
```

<a id="sym-1274999"></a>

## UE::CADKernel::FGrid::ScaleLoops

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/Grid.h, строка 138 · prototype

```
void UE::CADKernel::FGrid::ScaleLoops()
```

[Разбор связанной реализации](symbols-1275.md#sym-1274984)

Комментарий исходника

```
Projects loop's points in the scaled parametric spaces
@see FaceLoops2D
@see ProcessPointClound (called in ProcessPointClound)
```

<a id="sym-1275000"></a>

## UE::CADKernel::FGrid::FindInnerFacePoints

Source/Runtime/Datasmith/CADKernel/Base/Private/Mesh/Structure/Grid.h, строка 143 · prototype

```
void UE::CADKernel::FGrid::FindInnerFacePoints()
```

[Разбор связанной реализации](symbols-1275.md#sym-1274987)

Комментарий исходника

```
@see ProcessPointClound (called in ProcessPointClound)
```

