# Записи 1413001–1414000

[По модулям](README.md) · [Предыдущий том](symbols-1413.md) · [Следующий том](symbols-1415.md)

<a id="sym-1413001"></a>

## Chaos::FTriangleMeshImplicitObject::FindOverlappingTriangles

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 873 · function

```
void Chaos::FTriangleMeshImplicitObject::FindOverlappingTriangles(const FAABB3 & QueryBounds,TArray<int32> & OutTriangleIndices) const
```

AST · строки 873–876

```
875 Записывает в OutTriangleIndices значение FastBVH.FindAllIntersections(QueryBounds)
```

<a id="sym-1413002"></a>

## Chaos::FTriangleMeshImplicitObject::VisitTriangles

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 885 · function

```
void Chaos::FTriangleMeshImplicitObject::VisitTriangles(const FAABB3 & QueryBounds,const FRigidTransform3 & QueryTransform,const TriangleVisitor & Visitor) const
```

AST · строки 885–907

```
887 Объявляет — TArray<int32> OverlapIndices;
888 Вызывает FindOverlappingTriangles(QueryBounds, OverlapIndices)
890 Объявляет — const bool bStandardWinding = ((QueryTransform.GetScale3D().X * QueryTransform.GetScale3D().Y * QueryTransform.GetScale3D().Z) >= FReal(0));
892 Цикл — for (int32 OverlapIndex = 0; OverlapIndex < OverlapIndices.Num(); ++OverlapIndex)
894   Объявляет — const int32 TriangleIndex = OverlapIndices[OverlapIndex];
895   Объявляет — FTriangle Triangle;
896   Объявляет — int32 VertexIndex0, VertexIndex1, VertexIndex2;
897   Вызывает GetTransformedTriangle(TriangleIndex, QueryTransform, Triangle, VertexIndex0, VertexIndex1, VertexIndex2)
899   Если (!bStandardWinding)
901     Вызывает Triangle.ReverseWinding()
902     Вызывает Swap(VertexIndex1, VertexIndex2)
905   Вызывает Visitor(Triangle, TriangleIndex, VertexIndex0, VertexIndex1, VertexIndex2)
```

<a id="sym-1413003"></a>

## Chaos::FTriangleMeshImplicitObject::CollectTriangles

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 910 · prototype

```
void Chaos::FTriangleMeshImplicitObject::CollectTriangles(const FAABB3 & MeshQueryBounds,const FRigidTransform3 & MeshToObjectTransform,const FAABB3 & ObjectBounds,Private::FMeshContactGenerator & Collector) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398752)

Комментарий исходника

```
Internal: do not use - this API will change as we optimize mesh collision
```

<a id="sym-1413004"></a>

## Chaos::FTriangleMeshImplicitObject::GetBVH

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 913 · prototype

```
UE_INTERNAL const FTrimeshBVH & Chaos::FTriangleMeshImplicitObject::GetBVH() const
```

Комментарий исходника

```
Internal: Only for CVD
```

<a id="sym-1413005"></a>

## Chaos::FTriangleMeshImplicitObject::RebuildFastBVHFromTree

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 917 · prototype

```
void Chaos::FTriangleMeshImplicitObject::RebuildFastBVHFromTree(const BVHType & BVH)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398837)

<a id="sym-1413006"></a>

## Chaos::FTriangleMeshImplicitObject::RebuildFastBVH

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 918 · prototype

```
void Chaos::FTriangleMeshImplicitObject::RebuildFastBVH()
```

[Разбор связанной реализации](symbols-1399.md#sym-1398834)

<a id="sym-1413007"></a>

## Chaos::FTriangleMeshImplicitObject::FTriangleMeshImplicitObject

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 930 · function

```
Chaos::FTriangleMeshImplicitObject::FTriangleMeshImplicitObject(ParticlesType && Particles,TArray<TVec3<IdxType>> && Elements,TArray<uint16> && InMaterialIndices,const BVHType & InBvhToCopy,TUniquePtr<TArray<int32>> && InExternalFaceIndexMap=nullptr,TUniquePtr<TArray<int32>> && InExternalVertexIndexMap=nullptr,const bool bInCullsBackFaceRaycast=false,const FBuildSettings InBuildSettings=FBuildSettings ())
```

AST · строки 930–963

```
934 Инициализирует — : FImplicitObject(EImplicitObject::HasBoundingBox | EImplicitObject::DisableCollisions, ImplicitObjectType::TriangleMesh) , MParticles(MoveTemp(Particles)) , MElements(MoveTemp(Elements)) , MLocalBoundingBox(MParticles.GetX(0), MParticles.GetX(0)) , MaterialIndices(MoveTemp(InMaterialIndices)) , ExternalFaceIndexMap(MoveTemp(InExternalFaceIndexMap)) , ExternalVertexIndexMap(MoveTemp(InExternalVertexIndexMap)) , MeshSettingsFlags(PackSettingsFlags(bInCullsBackFaceRaycast, InBuildSettings))
943 Объявляет — const int32 NumTriangles = MElements.GetNumTriangles();
944 Если (NumTriangles > 0)
946   Объявляет — const TArray<TVec3<IdxType>>& Tris = MElements.GetIndexBuffer<IdxType>();
947   Объявляет — const TVec3<IdxType>& FirstTri = Tris[0];
949   Записывает в MLocalBoundingBox значение FAABB3(MParticles.GetX(FirstTri[0]), MParticles.GetX(FirstTri[0]))
950   Вызывает MLocalBoundingBox.GrowToInclude(MParticles.GetX(FirstTri[1]))
951   Вызывает MLocalBoundingBox.GrowToInclude(MParticles.GetX(FirstTri[2]))
953   Цикл — for(int32 TriangleIndex = 1; TriangleIndex < NumTriangles; ++TriangleIndex)
955     Объявляет — const TVec3<IdxType>& Tri = Tris[TriangleIndex];
956     Вызывает MLocalBoundingBox.GrowToInclude(MParticles.GetX(Tri[0]))
957     Вызывает MLocalBoundingBox.GrowToInclude(MParticles.GetX(Tri[1]))
958     Вызывает MLocalBoundingBox.GrowToInclude(MParticles.GetX(Tri[2]))
962 Вызывает RebuildFastBVHFromTree(InBvhToCopy)
```

<a id="sym-1413008"></a>

## Chaos::FTriangleMeshImplicitObject::FBvEntry::HasBoundingBox

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 976 · function

```
bool Chaos::FTriangleMeshImplicitObject::FBvEntry::HasBoundingBox() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 976–976

```
976 Возвращает true
```

<a id="sym-1413009"></a>

## Chaos::FTriangleMeshImplicitObject::FBvEntry::BoundingBox

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 978 · function

```
TAABB<FRealSingle,3> Chaos::FTriangleMeshImplicitObject::FBvEntry::BoundingBox() const
```

AST · строки 978–998

```
980 Объявляет — auto LambdaHelper = [&](const auto& Elements) { TAABB<FRealSingle,3> Bounds(TmData->MParticles.GetX(Elements[Index][0]), TmData->MParticles.GetX(Elements[Index][0])); Bounds.GrowToInclude(TmData->MParticles.GetX(Elements[Index][1])); Bounds.GrowToInclude(TmData->MParticles.GetX(Elements[Index][2])); return Bounds; };
990 Если (bRequiresLargeIndex)
992   Возвращает LambdaHelper(TmData->MElements.GetLargeIndexBuffer())
994 Иначе
996   Возвращает LambdaHelper(TmData->MElements.GetSmallIndexBuffer())
```

<a id="sym-1413010"></a>

## Chaos::FTriangleMeshImplicitObject::FBvEntry::BoundingBox::__anona20be2080902

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 981 · function

```
Chaos::FTriangleMeshImplicitObject::FBvEntry::BoundingBox::__anona20be2080902(const auto& Elements)
```

Лямбда AST · строки 981–988

```
980 Захват лямбды — [&]
982 Объявляет — TAABB<FRealSingle,3> Bounds(TmData->MParticles.GetX(Elements[Index][0]), TmData->MParticles.GetX(Elements[Index][0]));
984 Вызывает Bounds.GrowToInclude(TmData->MParticles.GetX(Elements[Index][1]))
985 Вызывает Bounds.GrowToInclude(TmData->MParticles.GetX(Elements[Index][2]))
987 Возвращает Bounds
```

<a id="sym-1413011"></a>

## Chaos::FTriangleMeshImplicitObject::FBvEntry::GetPayload

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 1001 · function

```
int32 Chaos::FTriangleMeshImplicitObject::FBvEntry::GetPayload(int32 Idx) const
```

AST · строки 1001–1004

```
1003 Возвращает Idx
```

<a id="sym-1413012"></a>

## Chaos::FTriangleMeshImplicitObject::FBvEntry::UniqueIdx

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 1006 · function

```
FUniqueIdx Chaos::FTriangleMeshImplicitObject::FBvEntry::UniqueIdx() const
```

Возвращает результат FUniqueIdx с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1006–1009

```
1008 Возвращает FUniqueIdx(Index)
```

<a id="sym-1413013"></a>

## Chaos::FTriangleMeshImplicitObject::FTriangleMeshImplicitObject

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 1024 · function

```
Chaos::FTriangleMeshImplicitObject::FTriangleMeshImplicitObject()
```

AST · строки 1024–1025

```
1025 Инициализирует — : FImplicitObject(EImplicitObject::HasBoundingBox, ImplicitObjectType::TriangleMesh)
1025 Пустое тело функции.
```

<a id="sym-1413014"></a>

## Chaos::FTriangleMeshImplicitObject::GJKContactPointImp

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 1028 · prototype

```
bool Chaos::FTriangleMeshImplicitObject::GJKContactPointImp(const QueryGeomType & QueryGeom,const FRigidTransform3 & QueryTM,const FReal Thickness,FVec3 & Location,FVec3 & Normal,FReal & Penetration,int32 & FaceIndex,FVec3 TriMeshScale=FVec3 (1.0)) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398754)

<a id="sym-1413015"></a>

## Chaos::FTriangleMeshImplicitObject::OverlapGeomImp

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 1031 · prototype

```
bool Chaos::FTriangleMeshImplicitObject::OverlapGeomImp(const QueryGeomType & QueryGeom,const FRigidTransform3 & QueryTM,const FReal Thickness,FMTDInfo * OutMTD=nullptr,FVec3 TriMeshScale=FVec3 (1.0f)) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398770)

<a id="sym-1413016"></a>

## Chaos::FTriangleMeshImplicitObject::SweepGeomImp

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 1034 · prototype

```
bool Chaos::FTriangleMeshImplicitObject::SweepGeomImp(const QueryGeomType & QueryGeom,const FRigidTransform3 & StartTM,const FVec3 & Dir,const FReal Length,FReal & OutTime,FVec3 & OutPosition,FVec3 & OutNormal,int32 & OutFaceIndex,FVec3 & OutFaceNormal,const FReal Thickness,const bool bComputeMTD,FVec3 TriMeshScale=FVec3 (1.0f),bool bOutputIncludesScale=false) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398796)

<a id="sym-1413017"></a>

## Chaos::FTriangleMeshImplicitObject::SweepGeomCCDImp

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 1037 · prototype

```
bool Chaos::FTriangleMeshImplicitObject::SweepGeomCCDImp(const QueryGeomType & QueryGeom,const FRigidTransform3 & StartTM,const FVec3 & Dir,const FReal Length,const FReal IgnorePenetration,const FReal TargetPenetration,FReal & OutTOI,FReal & OutPhi,FVec3 & OutPosition,FVec3 & OutNormal,int32 & OutFaceIndex,FVec3 & OutFaceNormal,const FVec3 & TriMeshScale,bool bOutputIncludesScale) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398806)

<a id="sym-1413018"></a>

## Chaos::FTriangleMeshImplicitObject::RaycastImp

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 1040 · prototype

```
bool Chaos::FTriangleMeshImplicitObject::RaycastImp(const TArray<TVec3<IdxType>> & Elements,const FVec3 & StartPoint,const FVec3 & Dir,const FReal Length,const FReal Thickness,FReal & OutTime,FVec3 & OutPosition,FVec3 & OutNormal,int32 & OutFaceIndex) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 966](symbols-1399.md#sym-1398751)

<a id="sym-1413019"></a>

## Chaos::FTriangleMeshImplicitObject::OverlapImp

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 1043 · prototype

```
bool Chaos::FTriangleMeshImplicitObject::OverlapImp(const TArray<TVec3<IdxType>> & Elements,const FVec3 & Point,const FReal Thickness) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398768)

<a id="sym-1413020"></a>

## Chaos::FTriangleMeshImplicitObject::FindMostOpposingFace

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 1046 · prototype

```
int32 Chaos::FTriangleMeshImplicitObject::FindMostOpposingFace(const TArray<TVec3<IdxType>> & Elements,const FVec3 & Position,const FVec3 & UnitDir,int32 HintFaceIndex,FReal SearchDist,const FVec3 & Scale) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398816)

<a id="sym-1413021"></a>

## Chaos::FTriangleMeshImplicitObject::RebuildBVImp

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 1049 · prototype

```
void Chaos::FTriangleMeshImplicitObject::RebuildBVImp(const TArray<TVec3<IdxType>> & Elements,BVHType & BVH)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398831)

<a id="sym-1413022"></a>

## Chaos::FTriangleMeshImplicitObject::CopySlowImpl

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 1052 · prototype

```
FImplicitObjectPtr Chaos::FTriangleMeshImplicitObject::CopySlowImpl(const TArray<TVector<IdxType,3>> & InElements) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398820)

<a id="sym-1413023"></a>

## Chaos::ENUM_CLASS_FLAGS

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 1055 · prototype

```
Chaos::ENUM_CLASS_FLAGS(FTriangleMeshImplicitObject::ETriangleMeshSettingsFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1413024"></a>

## Chaos::FTriangleRegister::FTriangleRegister

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleRegister.h, строка 16 · function

```
Chaos::FTriangleRegister::FTriangleRegister()
```

AST · строки 16–18

```
17 Пустое тело функции.
```

<a id="sym-1413025"></a>

## Chaos::FTriangleRegister::FTriangleRegister

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleRegister.h, строка 20 · function

```
Chaos::FTriangleRegister::FTriangleRegister(const VectorRegister4Float & InA,const VectorRegister4Float & InB,const VectorRegister4Float & InC)
```

AST · строки 20–25

```
21 Инициализирует — : A(InA) , B(InB) , C(InC)
24 Пустое тело функции.
```

<a id="sym-1413026"></a>

## Chaos::FTriangleRegister::SupportCoreSimd

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleRegister.h, строка 27 · function

```
VectorRegister4Float Chaos::FTriangleRegister::SupportCoreSimd(const VectorRegister4Float & Direction,const FReal InMargin) const
```

AST · строки 27–46

```
30 Объявляет — VectorRegister4Float DotA = VectorDot4(A, Direction);
31 Объявляет — VectorRegister4Float DotB = VectorDot4(B, Direction);
32 Объявляет — VectorRegister4Float DotC = VectorDot4(C, Direction);
34 Объявляет — VectorRegister4Float DotAGEDotB = VectorCompareGE(DotA, DotB);
35 Объявляет — VectorRegister4Float DotAGEDotC = VectorCompareGE(DotA, DotC);
36 Объявляет — VectorRegister4Float DotAG = VectorBitwiseAnd(DotAGEDotB, DotAGEDotC);
38 Объявляет — VectorRegister4Float DotBGEDotA = VectorCompareGE(DotB, DotA);
39 Объявляет — VectorRegister4Float DotBGEDotC = VectorCompareGE(DotB, DotC);
40 Объявляет — VectorRegister4Float DotBG = VectorBitwiseAnd(DotBGEDotA, DotBGEDotC);
42 Объявляет — VectorRegister4Float Result = VectorSelect(DotAG, A, C);
43 Записывает в Result значение VectorSelect(DotBG, B, Result)
45 Возвращает Result
```

<a id="sym-1413027"></a>

## Chaos::FTriangleRegister::GetMargin

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleRegister.h, строка 48 · function

```
FReal Chaos::FTriangleRegister::GetMargin() const
```

AST · строки 48–48

```
48 Возвращает 0
```

<a id="sym-1413028"></a>

## Chaos::FTriangleRegister::GetRadius

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleRegister.h, строка 49 · function

```
FReal Chaos::FTriangleRegister::GetRadius() const
```

AST · строки 49–49

```
49 Возвращает 0
```

<a id="sym-1413029"></a>

## Chaos::FTriangleRegister::GetMarginf

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleRegister.h, строка 50 · function

```
FRealSingle Chaos::FTriangleRegister::GetMarginf() const
```

AST · строки 50–50

```
50 Возвращает 0.0f
```

<a id="sym-1413030"></a>

## Chaos::FTriangleRegister::GetRadiusf

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleRegister.h, строка 51 · function

```
FRealSingle Chaos::FTriangleRegister::GetRadiusf() const
```

AST · строки 51–51

```
51 Возвращает 0.0f
```

<a id="sym-1413031"></a>

## Chaos::FTriangleRegister::BoundingBox

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleRegister.h, строка 53 · function

```
const FAABB3 Chaos::FTriangleRegister::BoundingBox() const
```

AST · строки 53–64

```
55 Объявляет — VectorRegister4Float MinSimd = VectorMin(VectorMin(A, B), C);
56 Объявляет — VectorRegister4Float MaxSimd = VectorMax(VectorMax(A, B), C);
58 Объявляет — alignas(32) FReal AlignedArray[4];
59 Вызывает VectorStoreAligned(MinSimd, AlignedArray)
60 Объявляет — const FVec3 Min(static_cast<FReal>(AlignedArray[0]), static_cast<FReal>(AlignedArray[1]), static_cast<FReal>(AlignedArray[2]));
61 Вызывает VectorStoreAligned(MaxSimd, AlignedArray)
62 Объявляет — const FVec3 Max(static_cast<FReal>(AlignedArray[0]), static_cast<FReal>(AlignedArray[1]), static_cast<FReal>(AlignedArray[2]));
63 Возвращает FAABB3(Min, Max)
```

<a id="sym-1413032"></a>

## Chaos::FTriangleRegister::IsTooBigForSinglePrecision

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleRegister.h, строка 67 · function

```
bool Chaos::FTriangleRegister::IsTooBigForSinglePrecision() const
```

AST · строки 67–74

```
69 Объявляет — constexpr FRealSingle SqrSideThreshold = 100000.0f*100000.0f;
71 Объявляет — const VectorRegister4Float BigSide = VectorMax(VectorAbs(VectorSubtract(A, B)), VectorAbs(VectorSubtract(B, C)));
73 Возвращает VectorDot3Scalar(BigSide, BigSide) > SqrSideThreshold
```

<a id="sym-1413033"></a>

## Chaos::Private::FTribox::FTribox

Source/Runtime/Experimental/Chaos/Public/Chaos/Tribox.h, строка 44 · function

```
Chaos::Private::FTribox::FTribox()
```

Границы Ctags · строки 44–50

```
46 Цикл — for(int32 DistsIndex = 0; DistsIndex< NumPlanes; ++DistsIndex)
48   Записывает в MaxDists[DistsIndex] значение TNumericLimits<FRealType>::Lowest()
```

<a id="sym-1413034"></a>

## Chaos::Private::FTribox::FTribox

Source/Runtime/Experimental/Chaos/Public/Chaos/Tribox.h, строка 53 · function

```
Chaos::Private::FTribox::FTribox(const FTribox & OtherTribox)
```

Границы Ctags · строки 53–61

```
55 Цикл — for(int32 DistsIndex = 0; DistsIndex < NumPlanes; ++DistsIndex)
57   Записывает в MaxDists[DistsIndex] значение OtherTribox.MaxDists[DistsIndex]
59 Записывает в bIsValid значение OtherTribox.bIsValid
60 Записывает в bHasDatas значение OtherTribox.bHasDatas
```

<a id="sym-1413035"></a>

## Chaos::Private::FTribox::GetCenter

Source/Runtime/Experimental/Chaos/Public/Chaos/Tribox.h, строка 64 · prototype

```
FVec3Type Chaos::Private::FTribox::GetCenter() const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398858)

Комментарий исходника

```
Get the tribox center
```

<a id="sym-1413036"></a>

## Chaos::Private::FTribox::GetBounds

Source/Runtime/Experimental/Chaos/Public/Chaos/Tribox.h, строка 67 · prototype

```
FAABB3 Chaos::Private::FTribox::GetBounds() const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398850)

Комментарий исходника

```
Get the bounding box
```

<a id="sym-1413037"></a>

## Chaos::Private::FTribox::GetClosestPlane

Source/Runtime/Experimental/Chaos/Public/Chaos/Tribox.h, строка 70 · prototype

```
FRealType Chaos::Private::FTribox::GetClosestPlane(const FVec3Type & PointPosition,int32 & PlaneAxis,FRealType & PlaneProjection) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398856)

Комментарий исходника

```
Get the closest plane along the +X,-X,+Y,-Y,+Z,-Z directions
```

<a id="sym-1413038"></a>

## Chaos::Private::FTribox::AddPoint

Source/Runtime/Experimental/Chaos/Public/Chaos/Tribox.h, строка 73 · prototype

```
void Chaos::Private::FTribox::AddPoint(const FVec3Type & PointPosition)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398840)

Комментарий исходника

```
Add a point position to the Tribox
```

<a id="sym-1413039"></a>

## Chaos::Private::FTribox::AddConvex

Source/Runtime/Experimental/Chaos/Public/Chaos/Tribox.h, строка 76 · prototype

```
void Chaos::Private::FTribox::AddConvex(const FConvex * Convex,const FRigidTransform3Type & RelativeTransform)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398841)

Комментарий исходника

```
Add convex vertices to a tribox
```

<a id="sym-1413040"></a>

## Chaos::Private::FTribox::BuildTribox

Source/Runtime/Experimental/Chaos/Public/Chaos/Tribox.h, строка 79 · prototype

```
bool Chaos::Private::FTribox::BuildTribox()
```

[Разбор связанной реализации](symbols-1399.md#sym-1398842)

Комментарий исходника

```
Inflate + Scale the Max distances
```

<a id="sym-1413041"></a>

## Chaos::Private::FTribox::OverlapTribox

Source/Runtime/Experimental/Chaos/Public/Chaos/Tribox.h, строка 82 · prototype

```
bool Chaos::Private::FTribox::OverlapTribox(const FTribox & OtherTribox,FTribox & OverlapTribox) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398851)

Комментарий исходника

```
Find the overlapping tribox
```

<a id="sym-1413042"></a>

## Chaos::Private::FTribox::IsTriboxOverlapping

Source/Runtime/Experimental/Chaos/Public/Chaos/Tribox.h, строка 85 · prototype

```
bool Chaos::Private::FTribox::IsTriboxOverlapping(const FTribox & OtherTribox) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398849)

Комментарий исходника

```
Check if the tribox is overlapping or not
```

<a id="sym-1413043"></a>

## Chaos::Private::FTribox::SplitTriboxSlab

Source/Runtime/Experimental/Chaos/Public/Chaos/Tribox.h, строка 88 · prototype

```
bool Chaos::Private::FTribox::SplitTriboxSlab(const int32 PlaneAxis,const FRealType & PlaneDistance,FTribox & LeftTribox,FTribox & RightTribox) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398852)

Комментарий исходника

```
Split the tribox in 2 along a defined cuttng plane
```

<a id="sym-1413044"></a>

## Chaos::Private::FTribox::GetThickestSlab

Source/Runtime/Experimental/Chaos/Public/Chaos/Tribox.h, строка 92 · prototype

```
int32 Chaos::Private::FTribox::GetThickestSlab() const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398854)

Комментарий исходника

```
Get the thickest tribox slab
```

<a id="sym-1413045"></a>

## Chaos::Private::FTribox::SampleSlabPoint

Source/Runtime/Experimental/Chaos/Public/Chaos/Tribox.h, строка 95 · prototype

```
FRealType Chaos::Private::FTribox::SampleSlabPoint(const int32 PlaneAxis,const FRealType & LocalDistance) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398855)

Комментарий исходника

```
Sample a point along the plane direction in betwen min and max
```

<a id="sym-1413046"></a>

## Chaos::Private::FTribox::ComputeVolume

Source/Runtime/Experimental/Chaos/Public/Chaos/Tribox.h, строка 98 · prototype

```
FRealType Chaos::Private::FTribox::ComputeVolume() const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398857)

Комментарий исходника

```
Compute the tribox volume
```

<a id="sym-1413047"></a>

## Chaos::Private::FTribox::MakeConvex

Source/Runtime/Experimental/Chaos/Public/Chaos/Tribox.h, строка 101 · prototype

```
FImplicitObjectPtr Chaos::Private::FTribox::MakeConvex() const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398848)

Комментарий исходника

```
Create a convex from the Tribox
```

<a id="sym-1413048"></a>

## Chaos::Private::FTribox::operator +=

Source/Runtime/Experimental/Chaos/Public/Chaos/Tribox.h, строка 104 · prototype

```
FTribox & Chaos::Private::FTribox::operator +=(const FTribox & OtherTribox)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398859)

Комментарий исходника

```
Add a tribox to this and return this
```

<a id="sym-1413049"></a>

## Chaos::Private::FTribox::operator +

Source/Runtime/Experimental/Chaos/Public/Chaos/Tribox.h, строка 107 · prototype

```
FTribox Chaos::Private::FTribox::operator +(const FTribox & OtherTribox) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398860)

Комментарий исходника

```
Add a tribox to this and return a new one
```

<a id="sym-1413050"></a>

## Chaos::Private::FTribox::IsValid

Source/Runtime/Experimental/Chaos/Public/Chaos/Tribox.h, строка 110 · function

```
bool Chaos::Private::FTribox::IsValid() const
```

AST · строки 110–110

```
110 Возвращает bIsValid
```

<a id="sym-1413051"></a>

## Chaos::Private::FTribox::SetValid

Source/Runtime/Experimental/Chaos/Public/Chaos/Tribox.h, строка 113 · function

```
void Chaos::Private::FTribox::SetValid(const bool bValid)
```

Выполняет присваивание bIsValid из bValid. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 113–113

```
113 Записывает в bIsValid значение bValid
```

<a id="sym-1413052"></a>

## Chaos::Private::FTribox::HasDatas

Source/Runtime/Experimental/Chaos/Public/Chaos/Tribox.h, строка 116 · function

```
bool Chaos::Private::FTribox::HasDatas() const
```

AST · строки 116–116

```
116 Возвращает bHasDatas
```

<a id="sym-1413053"></a>

## Chaos::Private::FTribox::ResetDists

Source/Runtime/Experimental/Chaos/Public/Chaos/Tribox.h, строка 119 · function

```
void Chaos::Private::FTribox::ResetDists()
```

AST · строки 119–125

```
121 Цикл — for(int32 DistsIndex = 0; DistsIndex< NumPlanes; ++DistsIndex)
123   Записывает в MaxDists[DistsIndex] значение TNumericLimits<FRealType>::Lowest()
```

<a id="sym-1413054"></a>

## Chaos::Private::FTribox::SolveIntersection

Source/Runtime/Experimental/Chaos/Public/Chaos/Tribox.h, строка 129 · prototype

```
FVec3 Chaos::Private::FTribox::SolveIntersection(const int32 FaceIndex[3],const FMatrix33Type & A) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398843)

Комментарий исходника

```
Solve the intersection point position
```

<a id="sym-1413055"></a>

## Chaos::Private::FTribox::AddIntersection

Source/Runtime/Experimental/Chaos/Public/Chaos/Tribox.h, строка 132 · prototype

```
void Chaos::Private::FTribox::AddIntersection(const int32 FaceIndex[3],const int32 FaceOrder[3],const FVec3Type & VertexPosition,TArray<TArray<int32>> & FaceIndices,TArray<FConvex::FVec3Type> & ConvexVertices) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398844)

Комментарий исходника

```
Add the intersection point to the list of faces/vertices
```

<a id="sym-1413056"></a>

## Chaos::Private::FTribox::ComputeIntersection

Source/Runtime/Experimental/Chaos/Public/Chaos/Tribox.h, строка 135 · prototype

```
void Chaos::Private::FTribox::ComputeIntersection(const int32 CornerIndex,const int32 PrincipalIndex,const int32 ChamferIndex,TArray<TArray<int32>> & FaceIndices,TArray<FConvex::FVec3Type> & ConvexVertices) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398845)

Комментарий исходника

```
Solve and add the intersection point in between the 3 planes
```

<a id="sym-1413057"></a>

## Chaos::Private::FTribox::BuildPrincipalDist

Source/Runtime/Experimental/Chaos/Public/Chaos/Tribox.h, строка 138 · prototype

```
void Chaos::Private::FTribox::BuildPrincipalDist(const FVec3Type & P,const int32 CoordIndexA,const int32 DistsIndexA,const int32 DistsIndexB)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398838)

Комментарий исходника

```
Build the max dist along the principal axis
```

<a id="sym-1413058"></a>

## Chaos::Private::FTribox::BuildChamferDist

Source/Runtime/Experimental/Chaos/Public/Chaos/Tribox.h, строка 141 · prototype

```
void Chaos::Private::FTribox::BuildChamferDist(const FVec3Type & P,const int32 CoordIndexA,const int32 CoordIndexB,const int32 DistsIndexA,const int32 DistsIndexB,const int32 DistsIndexC,const int32 DistsIndexD)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398839)

Комментарий исходника

```
Build the max dist along the chamfer axis
```

<a id="sym-1413059"></a>

## Chaos::Private::FTribox::CreateConvexFromTopology

Source/Runtime/Experimental/Chaos/Public/Chaos/Tribox.h, строка 145 · prototype

```
FImplicitObjectPtr Chaos::Private::FTribox::CreateConvexFromTopology(TArray<FConvex::FPlaneType> && ConvexPlanes,TArray<TArray<int32>> && FaceIndices,TArray<FConvex::FVec3Type> && ConvexVertices) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398847)

Комментарий исходника

```
Create a FConvex from a list of convex planes, face indices and convex vertices
```

<a id="sym-1413060"></a>

## Chaos::TUniformGridBase::TUniformGridBase

Source/Runtime/Experimental/Chaos/Public/Chaos/UniformGrid.h, строка 31 · function

```
Chaos::TUniformGridBase::TUniformGridBase()
```

AST · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-1413061"></a>

## Chaos::TUniformGridBase::TUniformGridBase

Source/Runtime/Experimental/Chaos/Public/Chaos/UniformGrid.h, строка 32 · function

```
Chaos::TUniformGridBase::TUniformGridBase(const TVector<T,d> & MinCorner,const TVector<T,d> & MaxCorner,const TVector<int32,d> & Cells,const uint32 GhostCells)
```

AST · строки 32–86

```
33 Инициализирует — : MMinCorner(MinCorner), MMaxCorner(MaxCorner), MCells(Cells)
35 Цикл — for (int32 Axis = 0; Axis < d; ++Axis)
37   Вызывает check(MCells[Axis] != 0)
41 Объявляет — bool bValidBounds = true;
42 Если (MMaxCorner == TVector<T, d>(-TNumericLimits<T>::Max()) && MMinCorner == TVector<T, d>(TNumericLimits<T>::Max()))
45   Записывает в bValidBounds значение false
47 Иначе
49   Цикл — for (int32 i = 0; i < d; ++i)
52     Если (!CHAOS_ENSURE(MMaxCorner[i] >= MMinCorner[i]))
54       Записывает в bValidBounds значение false
55       Выходит из ближайшего цикла или switch — break;
60 Если (bValidBounds)
62   Записывает в MDx значение TVector<T, d>(MMaxCorner - MMinCorner) / MCells
64 Иначе
66   Записывает в MDx значение TVector<T,d>(0)
67   Записывает в MMaxCorner значение TVector<T, d>(0)
68   Записывает в MMinCorner значение TVector<T, d>(0)
71 Если (GhostCells > 0)
73   Обновляет MMinCorner операцией -= с MDx * static_cast<T>(GhostCells)
74   Обновляет MMaxCorner операцией += с MDx * static_cast<T>(GhostCells)
75   Обновляет MCells операцией += с TVector<T, d>(2 * static_cast<T>(GhostCells))
78 Если (MDx.Min() >= UE_SMALL_NUMBER)
80   Объявляет — const TVector<T, d> MinToDXRatio = MMinCorner / MDx;
81   Цикл — for (int32 Axis = 0; Axis < d; ++Axis)
83     Вызывает ensure(FMath::Abs(MinToDXRatio[Axis]) < TGridPrecisionLimit<T>::value)
```

<a id="sym-1413062"></a>

## Chaos::TUniformGridBase::TUniformGridBase

Source/Runtime/Experimental/Chaos/Public/Chaos/UniformGrid.h, строка 88 · function

```
Chaos::TUniformGridBase::TUniformGridBase(std::istream & Stream)
```

AST · строки 88–92

```
89 Инициализирует — : MMinCorner(Stream), MMaxCorner(Stream), MCells(Stream)
91 Записывает в MDx значение TVector<T, d>(MMaxCorner - MMinCorner) / MCells
```

<a id="sym-1413063"></a>

## Chaos::TUniformGridBase::~TUniformGridBase

Source/Runtime/Experimental/Chaos/Public/Chaos/UniformGrid.h, строка 94 · prototype

```
Chaos::TUniformGridBase::~TUniformGridBase()
```

Явное объявление · строки 94–94

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1413064"></a>

## Chaos::TUniformGridBase::Write

Source/Runtime/Experimental/Chaos/Public/Chaos/UniformGrid.h, строка 98 · function

```
void Chaos::TUniformGridBase::Write(std::ostream & Stream) const
```

AST · строки 98–103

```
100 Вызывает MMinCorner.Write(Stream)
101 Вызывает MMaxCorner.Write(Stream)
102 Вызывает MCells.Write(Stream)
```

<a id="sym-1413065"></a>

## Chaos::TUniformGridBase::Serialize

Source/Runtime/Experimental/Chaos/Public/Chaos/UniformGrid.h, строка 105 · function

```
void Chaos::TUniformGridBase::Serialize(FArchive & Ar)
```

AST · строки 105–111

```
107 Операция — Ar << MMinCorner
108 Операция — Ar << MMaxCorner
109 Операция — Ar << MCells
110 Операция — Ar << MDx
```

<a id="sym-1413066"></a>

## Chaos::TUniformGridBase::Location

Source/Runtime/Experimental/Chaos/Public/Chaos/UniformGrid.h, строка 113 · function

```
TVector<T,d> Chaos::TUniformGridBase::Location(const TVector<int32,d> & Cell) const
```

AST · строки 113–116

```
115 Возвращает MDx * Cell + MMinCorner + (MDx / 2)
```

<a id="sym-1413067"></a>

## Chaos::TUniformGridBase::Location

Source/Runtime/Experimental/Chaos/Public/Chaos/UniformGrid.h, строка 117 · function

```
TVector<T,d> Chaos::TUniformGridBase::Location(const Pair<int32,TVector<int32,3>> & Face) const
```

AST · строки 117–120

```
119 Возвращает MDx * Face.Second + MMinCorner + (TVector<T, d>(1) - TVector<T, d>::AxisVector(Face.First)) * (MDx / 2)
```

<a id="sym-1413068"></a>

## Chaos::TUniformGridBase::Reset

Source/Runtime/Experimental/Chaos/Public/Chaos/UniformGrid.h, строка 122 · function

```
void Chaos::TUniformGridBase::Reset()
```

AST · строки 122–128

```
124 Записывает в MMinCorner значение TVector<T, d>(0)
125 Записывает в MMaxCorner значение TVector<T, d>(0)
126 Записывает в MCells значение TVector<int32, d>(0)
127 Записывает в MDx значение TVector<T, d>(0)
```

<a id="sym-1413069"></a>

## Chaos::TUniformGridBase::CellUnsafe

Source/Runtime/Experimental/Chaos/Public/Chaos/UniformGrid.h, строка 137 · function

```
DISABLE_FUNCTION_OPTIMIZATION TVector<int32,d> Chaos::TUniformGridBase::CellUnsafe(const TVector<T,d> & X) const
```

AST · строки 137–149

```
139 Объявляет — const TVector<T, d> Delta = X - MMinCorner;
140 Объявляет — TVector<int32, d> Result = Delta / MDx;
141 Цикл — for (int Axis = 0; Axis < d; ++Axis)
143   Если (Delta[Axis] < 0)
145     Обновляет Result[Axis] операцией -= с 1
148 Возвращает Result
```

<a id="sym-1413070"></a>

## Chaos::TUniformGridBase::Cell

Source/Runtime/Experimental/Chaos/Public/Chaos/UniformGrid.h, строка 157 · function

```
DISABLE_FUNCTION_OPTIMIZATION TVector<int32,d> Chaos::TUniformGridBase::Cell(const TVector<T,d> & X) const
```

AST · строки 157–166

```
159 Объявляет — const TVector<T, d> Delta = X - MMinCorner;
160 Объявляет — TVector<int32, d> Result = Delta / MDx;
161 Цикл — for (int Axis = 0; Axis < d; ++Axis)
163   Записывает в Result[Axis] значение Result[Axis] >= MCells[Axis] ? MCells[Axis] - 1 : (Result[Axis] < 0 ? 0 : Result[Axis])
165 Возвращает Result
```

<a id="sym-1413071"></a>

## Chaos::TUniformGridBase::Face

Source/Runtime/Experimental/Chaos/Public/Chaos/UniformGrid.h, строка 168 · function

```
TVector<int32,d> Chaos::TUniformGridBase::Face(const TVector<T,d> & X,const int32 Component) const
```

AST · строки 168–171

```
170 Возвращает Cell(X + (MDx / 2) * TVector<T, d>::AxisVector(Component))
```

<a id="sym-1413072"></a>

## Chaos::TUniformGridBase::DomainSize

Source/Runtime/Experimental/Chaos/Public/Chaos/UniformGrid.h, строка 172 · function

```
TVector<T,d> Chaos::TUniformGridBase::DomainSize() const
```

AST · строки 172–175

```
174 Возвращает (MMaxCorner - MMinCorner)
```

<a id="sym-1413073"></a>

## Chaos::TUniformGridBase::GetNumCells

Source/Runtime/Experimental/Chaos/Public/Chaos/UniformGrid.h, строка 177 · function

```
int32 Chaos::TUniformGridBase::GetNumCells() const
```

Возвращает результат MCells.Product без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 177–180

```
179 Возвращает MCells.Product()
```

<a id="sym-1413074"></a>

## Chaos::TUniformGridBase::GetNumNodes

Source/Runtime/Experimental/Chaos/Public/Chaos/UniformGrid.h, строка 182 · function

```
int32 Chaos::TUniformGridBase::GetNumNodes() const
```

AST · строки 182–185

```
184 Возвращает (MCells + TVector<int32, 3>(1, 1, 1)).Product()
```

<a id="sym-1413075"></a>

## Chaos::TUniformGridBase::Node

Source/Runtime/Experimental/Chaos/Public/Chaos/UniformGrid.h, строка 187 · function

```
TVector<T,d> Chaos::TUniformGridBase::Node(const TVector<int32,d> & Index) const
```

AST · строки 187–193

```
189 Объявляет — TVector<T, d> Tmp = MMinCorner;
190 Цикл — for (int32 i = 0; i < d; i++)
191   Обновляет Tmp[i] операцией += с MDx[i] * Index[i]
192 Возвращает Tmp
```

<a id="sym-1413076"></a>

## Chaos::TUniformGridBase::Node

Source/Runtime/Experimental/Chaos/Public/Chaos/UniformGrid.h, строка 195 · function

```
TVector<T,d> Chaos::TUniformGridBase::Node(const int32 FlatIndex) const
```

AST · строки 195–200

```
197 Объявляет — TVector<int32, d> Index;
198 Вызывает FlatToMultiIndex(FlatIndex, Index, true)
199 Возвращает Node(Index)
```

<a id="sym-1413077"></a>

## Chaos::TUniformGridBase::InteriorNode

Source/Runtime/Experimental/Chaos/Public/Chaos/UniformGrid.h, строка 202 · function

```
bool Chaos::TUniformGridBase::InteriorNode(const TVector<int32,d> & Index) const
```

AST · строки 202–211

```
204 Объявляет — bool Interior = true;
205 Цикл — for (int32 i = 0; i < d && Interior; i++)
207   Если (Index[i] <= 0 || Index[i] >= (MCells[i] - 1))
208     Записывает в Interior значение false
210 Возвращает Interior
```

<a id="sym-1413078"></a>

## Chaos::TUniformGridBase::FlatIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/UniformGrid.h, строка 213 · function

```
int32 Chaos::TUniformGridBase::FlatIndex(const TVector<int32,2> & MIndex,const bool NodeIndex=false) const
```

AST · строки 213–216

```
215 Возвращает MIndex[0] * (NodeIndex ? MCells[1]+1 : MCells[1]) + MIndex[1]
```

<a id="sym-1413079"></a>

## Chaos::TUniformGridBase::FlatIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/UniformGrid.h, строка 218 · function

```
int32 Chaos::TUniformGridBase::FlatIndex(const TVector<int32,3> & MIndex,const bool NodeIndex=false) const
```

AST · строки 218–223

```
220 Возвращает NodeIndex ? MIndex[0] * (MCells[1]+1) * (MCells[2]+1) + MIndex[1] * (MCells[2]+1) + MIndex[2] : MIndex[0] * MCells[1] * MCells[2] + MIndex[1] * MCells[2] + MIndex[2]
```

<a id="sym-1413080"></a>

## Chaos::TUniformGridBase::FlatToMultiIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/UniformGrid.h, строка 225 · function

```
void Chaos::TUniformGridBase::FlatToMultiIndex(const int32 FlatIndex,TVector<int32,2> & MIndex,const bool NodeIndex=false) const
```

AST · строки 225–229

```
227 Записывает в MIndex[0] значение FlatIndex / (NodeIndex?MCells[1]+1:MCells[1])
228 Записывает в MIndex[1] значение FlatIndex % (NodeIndex?MCells[1]+1: MCells[1])
```

<a id="sym-1413081"></a>

## Chaos::TUniformGridBase::FlatToMultiIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/UniformGrid.h, строка 231 · function

```
void Chaos::TUniformGridBase::FlatToMultiIndex(const int32 FlatIndex,TVector<int32,3> & MIndex,const bool NodeIndex=false) const
```

AST · строки 231–245

```
233 Если (NodeIndex)
235   Записывает в MIndex[0] значение FlatIndex / ((MCells[1]+1) * (MCells[2]+1))
236   Записывает в MIndex[1] значение (FlatIndex / (MCells[2]+1)) % (MCells[1]+1)
237   Записывает в MIndex[2] значение FlatIndex % (MCells[2]+1)
239 Иначе
241   Записывает в MIndex[0] значение FlatIndex / (MCells[1] * MCells[2])
242   Записывает в MIndex[1] значение (FlatIndex / MCells[2]) % MCells[1]
243   Записывает в MIndex[2] значение FlatIndex % MCells[2]
```

<a id="sym-1413082"></a>

## Chaos::TUniformGridBase::LinearlyInterpolate

Source/Runtime/Experimental/Chaos/Public/Chaos/UniformGrid.h, строка 248 · prototype

```
T_SCALAR Chaos::TUniformGridBase::LinearlyInterpolate(const TArrayND<T_SCALAR,d> & ScalarN,const TVector<T,d> & X) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398865)

<a id="sym-1413083"></a>

## Chaos::TUniformGridBase::LinearlyInterpolateComponent

Source/Runtime/Experimental/Chaos/Public/Chaos/UniformGrid.h, строка 249 · prototype

```
T Chaos::TUniformGridBase::LinearlyInterpolateComponent(const TArrayND<T,d> & ScalarNComponent,const TVector<T,d> & X,const int32 Axis) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398866)

<a id="sym-1413084"></a>

## Chaos::TUniformGridBase::LinearlyInterpolate

Source/Runtime/Experimental/Chaos/Public/Chaos/UniformGrid.h, строка 250 · prototype

```
TVector<T,d> Chaos::TUniformGridBase::LinearlyInterpolate(const TArrayFaceND<T,d> & ScalarN,const TVector<T,d> & X) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398867)

<a id="sym-1413085"></a>

## Chaos::TUniformGridBase::LinearlyInterpolate

Source/Runtime/Experimental/Chaos/Public/Chaos/UniformGrid.h, строка 251 · prototype

```
TVector<T,d> Chaos::TUniformGridBase::LinearlyInterpolate(const TArrayFaceND<T,d> & ScalarN,const TVector<T,d> & X,const Pair<int32,TVector<int32,d>> Index) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398868)

<a id="sym-1413086"></a>

## Chaos::TUniformGridBase::Counts

Source/Runtime/Experimental/Chaos/Public/Chaos/UniformGrid.h, строка 252 · function

```
const TVector<int32,d> & Chaos::TUniformGridBase::Counts() const
```

Границы Ctags · строки 252–252

```
252 Возвращает MCells
```

<a id="sym-1413087"></a>

## Chaos::TUniformGridBase::NodeCounts

Source/Runtime/Experimental/Chaos/Public/Chaos/UniformGrid.h, строка 253 · function

```
const TVector<int32,d> Chaos::TUniformGridBase::NodeCounts() const
```

AST · строки 253–253

```
253 Возвращает MCells + TVector<int32, d>(1)
```

<a id="sym-1413088"></a>

## Chaos::TUniformGridBase::Dx

Source/Runtime/Experimental/Chaos/Public/Chaos/UniformGrid.h, строка 254 · function

```
const TVector<T,d> & Chaos::TUniformGridBase::Dx() const
```

Границы Ctags · строки 254–254

```
254 Возвращает MDx
```

<a id="sym-1413089"></a>

## Chaos::TUniformGridBase::MinCorner

Source/Runtime/Experimental/Chaos/Public/Chaos/UniformGrid.h, строка 255 · function

```
const TVector<T,d> & Chaos::TUniformGridBase::MinCorner() const
```

Границы Ctags · строки 255–255

```
255 Возвращает MMinCorner
```

<a id="sym-1413090"></a>

## Chaos::TUniformGridBase::MaxCorner

Source/Runtime/Experimental/Chaos/Public/Chaos/UniformGrid.h, строка 256 · function

```
const TVector<T,d> & Chaos::TUniformGridBase::MaxCorner() const
```

Границы Ctags · строки 256–256

```
256 Возвращает MMaxCorner
```

<a id="sym-1413091"></a>

## Chaos::TUniformGrid::TUniformGrid

Source/Runtime/Experimental/Chaos/Public/Chaos/UniformGrid.h, строка 276 · function

```
Chaos::TUniformGrid::TUniformGrid()
```

AST · строки 276–276

```
276 Пустое тело функции.
```

<a id="sym-1413092"></a>

## Chaos::TUniformGrid::TUniformGrid

Source/Runtime/Experimental/Chaos/Public/Chaos/UniformGrid.h, строка 277 · function

```
Chaos::TUniformGrid::TUniformGrid(const TVector<T,d> & MinCorner,const TVector<T,d> & MaxCorner,const TVector<int32,d> & Cells,const uint32 GhostCells=0)
```

AST · строки 277–278

```
278 Инициализирует — : TUniformGridBase<T, d>(MinCorner, MaxCorner, Cells, GhostCells)
278 Пустое тело функции.
```

<a id="sym-1413093"></a>

## Chaos::TUniformGrid::TUniformGrid

Source/Runtime/Experimental/Chaos/Public/Chaos/UniformGrid.h, строка 280 · function

```
Chaos::TUniformGrid::TUniformGrid(std::istream & Stream)
```

AST · строки 280–281

```
281 Инициализирует — : TUniformGridBase<T, d>(Stream)
281 Пустое тело функции.
```

<a id="sym-1413094"></a>

## Chaos::TUniformGrid::~TUniformGrid

Source/Runtime/Experimental/Chaos/Public/Chaos/UniformGrid.h, строка 283 · prototype

```
Chaos::TUniformGrid::~TUniformGrid()
```

Явное объявление · строки 283–283

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1413095"></a>

## Chaos::TUniformGrid::GetIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/UniformGrid.h, строка 284 · prototype

```
TVector<int32,d> Chaos::TUniformGrid::GetIndex(const int32 Index) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398869)

<a id="sym-1413096"></a>

## Chaos::TUniformGrid::Center

Source/Runtime/Experimental/Chaos/Public/Chaos/UniformGrid.h, строка 285 · function

```
TVector<T,d> Chaos::TUniformGrid::Center(const int32 Index) const
```

AST · строки 285–288

```
287 Возвращает TUniformGridBase<T, d>::Location(GetIndex(Index))
```

<a id="sym-1413097"></a>

## Chaos::TUniformGrid::ClampIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/UniformGrid.h, строка 289 · function

```
TVector<int32,d> Chaos::TUniformGrid::ClampIndex(const TVector<int32,d> & Index) const
```

AST · строки 289–302

```
291 Объявляет — TVector<int32, d> Result;
292 Цикл — for (int32 i = 0; i < d; ++i)
294   Если (Index[i] >= MCells[i])
295     Записывает в Result[i] значение MCells[i] - 1
296   Иначе
296     Если (Index[i] < 0)
297       Записывает в Result[i] значение 0
298     Иначе
299       Записывает в Result[i] значение Index[i]
301 Возвращает Result
```

<a id="sym-1413098"></a>

## Chaos::TUniformGrid::Clamp

Source/Runtime/Experimental/Chaos/Public/Chaos/UniformGrid.h, строка 304 · prototype

```
TVector<T,d> Chaos::TUniformGrid::Clamp(const TVector<T,d> & X) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398870)

<a id="sym-1413099"></a>

## Chaos::TUniformGrid::ClampMinusHalf

Source/Runtime/Experimental/Chaos/Public/Chaos/UniformGrid.h, строка 305 · prototype

```
TVector<T,d> Chaos::TUniformGrid::ClampMinusHalf(const TVector<T,d> & X) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398871)

<a id="sym-1413100"></a>

## Chaos::TUniformGrid::IsValid

Source/Runtime/Experimental/Chaos/Public/Chaos/UniformGrid.h, строка 307 · function

```
bool Chaos::TUniformGrid::IsValid(const TVector<int32,d> & X) const
```

AST · строки 307–310

```
309 Возвращает X == ClampIndex(X)
```

<a id="sym-1413101"></a>

## Chaos::TMPMGrid::TMPMGrid

Source/Runtime/Experimental/Chaos/Public/Chaos/UniformGrid.h, строка 325 · function

```
Chaos::TMPMGrid::TMPMGrid()
```

AST · строки 325–325

```
325 Пустое тело функции.
```

<a id="sym-1413102"></a>

## Chaos::TMPMGrid::TMPMGrid

Source/Runtime/Experimental/Chaos/Public/Chaos/UniformGrid.h, строка 326 · function

```
Chaos::TMPMGrid::TMPMGrid(const TVector<T,3> & MinCorner,const TVector<T,3> & MaxCorner,const TVector<int32,3> & Cells,const uint32 GhostCells=0)
```

AST · строки 326–327

```
327 Инициализирует — : TUniformGridBase<T, 3>(MinCorner, MaxCorner, Cells, GhostCells)
327 Пустое тело функции.
```

<a id="sym-1413103"></a>

## Chaos::TMPMGrid::TMPMGrid

Source/Runtime/Experimental/Chaos/Public/Chaos/UniformGrid.h, строка 328 · function

```
Chaos::TMPMGrid::TMPMGrid(const int32 GridN)
```

AST · строки 328–328

```
328 Цикл — for (int32 i = 0; i < 3; i++)
328   Записывает в MDx[i] значение (T)1. / (T)GridN
```

<a id="sym-1413104"></a>

## Chaos::TMPMGrid::TMPMGrid

Source/Runtime/Experimental/Chaos/Public/Chaos/UniformGrid.h, строка 329 · function

```
Chaos::TMPMGrid::TMPMGrid(const T GridDx)
```

AST · строки 329–329

```
329 Цикл — for (int32 i = 0; i < 3; i++)
329   Записывает в MDx[i] значение GridDx
```

<a id="sym-1413105"></a>

## Chaos::TMPMGrid::TMPMGrid

Source/Runtime/Experimental/Chaos/Public/Chaos/UniformGrid.h, строка 331 · function

```
Chaos::TMPMGrid::TMPMGrid(std::istream & Stream)
```

AST · строки 331–332

```
332 Инициализирует — : TUniformGridBase<T, 3>(Stream)
332 Пустое тело функции.
```

<a id="sym-1413106"></a>

## Chaos::TMPMGrid::~TMPMGrid

Source/Runtime/Experimental/Chaos/Public/Chaos/UniformGrid.h, строка 334 · prototype

```
Chaos::TMPMGrid::~TMPMGrid()
```

Явное объявление · строки 334–334

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1413107"></a>

## Chaos::TMPMGrid::BaseNodeIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/UniformGrid.h, строка 336 · prototype

```
void Chaos::TMPMGrid::BaseNodeIndex(const TVector<T,3> & X,TVector<int32,3> & Index,TVector<T,3> & weights) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398878)

<a id="sym-1413108"></a>

## Chaos::TMPMGrid::Nijk

Source/Runtime/Experimental/Chaos/Public/Chaos/UniformGrid.h, строка 338 · function

```
T Chaos::TMPMGrid::Nijk(T w,int32 ii) const
```

AST · строки 338–343

```
339 Если (interp == linear)
340   Возвращает T(1) - w + T(ii) * (T(2) * w - T(1))
341 Иначе
342   Возвращает ((T(1.5) * (w * w - w) - T(0.25)) * (T(ii) - 1) + (T(0.5) * w - T(0.25))) * (T(ii) - 1) - w * w + w + T(0.5)
```

<a id="sym-1413109"></a>

## Chaos::TMPMGrid::GradNi

Source/Runtime/Experimental/Chaos/Public/Chaos/UniformGrid.h, строка 345 · function

```
void Chaos::TMPMGrid::GradNi(const TVector<T,3> & Ni,const TVector<T,3> & dNi,TVector<T,3> & result) const
```

AST · строки 345–350

```
347 Записывает в result[0] значение dNi[0] * Ni[1] * Ni[2]
348 Записывает в result[1] значение Ni[0] * dNi[1] * Ni[2]
349 Записывает в result[2] значение Ni[0] * Ni[1] * dNi[2]
```

<a id="sym-1413110"></a>

## Chaos::TMPMGrid::dNijk

Source/Runtime/Experimental/Chaos/Public/Chaos/UniformGrid.h, строка 352 · function

```
T Chaos::TMPMGrid::dNijk(T w,int32 ii,T dx) const
```

AST · строки 352–357

```
353 Если (interp == linear)
354   Возвращает (T(2) * T(ii) - T(1)) / dx
355 Иначе
356   Возвращает ((w - 1) * (T(ii) - 1) * (T(ii) - 2) * T(0.5) + (2 * w - 1) * T(ii) * (T(ii) - 2) + w * T(ii) * (T(ii) - 1) * T(0.5)) / dx
```

<a id="sym-1413111"></a>

## Chaos::TMPMGrid::Loc2GlobIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/UniformGrid.h, строка 359 · function

```
TVector<int32,3> Chaos::TMPMGrid::Loc2GlobIndex(const TVector<int32,3> & IndexIn,const TVector<int32,3> & LocalIndexIn) const
```

AST · строки 359–370

```
360 Объявляет — TVector<int32, 3> Result;
361 Если (interp == linear)
362   Цикл — for (uint32 i = 0; i < 3; ++i)
363     Записывает в Result[i] значение IndexIn[i] + LocalIndexIn[i]
365 Иначе
366   Цикл — for (uint32 i = 0; i < 3; ++i)
367     Записывает в Result[i] значение IndexIn[i] + LocalIndexIn[i] - 1
369 Возвращает Result
```

<a id="sym-1413112"></a>

## Chaos::TMPMGrid::Size

Source/Runtime/Experimental/Chaos/Public/Chaos/UniformGrid.h, строка 372 · function

```
int32 Chaos::TMPMGrid::Size() const
```

AST · строки 372–377

```
373 Если (interp == linear)
374   Возвращает (MCells[0] * MCells[1] * MCells[2])
375 Иначе
376   Возвращает ((MCells[0] + 1) * (MCells[1] + 1) * (MCells[2] + 1))
```

<a id="sym-1413113"></a>

## Chaos::TMPMGrid::Loc2GlobIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/UniformGrid.h, строка 379 · prototype

```
int32 Chaos::TMPMGrid::Loc2GlobIndex(const int32 IndexIn,const TVector<int32,3> & LocalIndexIn) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398882)

<a id="sym-1413114"></a>

## Chaos::TMPMGrid::Node

Source/Runtime/Experimental/Chaos/Public/Chaos/UniformGrid.h, строка 381 · function

```
TVector<T,3> Chaos::TMPMGrid::Node(const TVector<int32,3> & IndexIn) const
```

AST · строки 381–396

```
382 Объявляет — TVector<T, 3> Result((T)0.);
384 Если (interp == linear)
385   Цикл — for (int32 i = 0; i < 3; ++i)
386     Записывает в Result[i] значение T(IndexIn[i]) * MDx[i] + MMinCorner[i]
389 Иначе
390   Цикл — for (size_t i = 0; i < 3; ++i)
391     Записывает в Result[i] значение (T(IndexIn[i]) + T(0.5)) * MDx[i] + MMinCorner[i]
395 Возвращает Result
```

<a id="sym-1413115"></a>

## Chaos::TMPMGrid::Node

Source/Runtime/Experimental/Chaos/Public/Chaos/UniformGrid.h, строка 398 · prototype

```
TVector<T,3> Chaos::TMPMGrid::Node(int32 FlatIndexIn) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398881)

<a id="sym-1413116"></a>

## Chaos::TMPMGrid::FlatIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/UniformGrid.h, строка 400 · prototype

```
int32 Chaos::TMPMGrid::FlatIndex(const TVector<int32,3> & Index) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398879)

<a id="sym-1413117"></a>

## Chaos::TMPMGrid::Lin2MultiIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/UniformGrid.h, строка 401 · prototype

```
TVector<int32,3> Chaos::TMPMGrid::Lin2MultiIndex(const int32 IndexIn) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398880)

<a id="sym-1413118"></a>

## Chaos::TMPMGrid::GetCells

Source/Runtime/Experimental/Chaos/Public/Chaos/UniformGrid.h, строка 402 · function

```
const TVector<int32,3> Chaos::TMPMGrid::GetCells() const
```

AST · строки 402–402

```
402 Возвращает MCells
```

<a id="sym-1413119"></a>

## Chaos::TMPMGrid::GetMinCorner

Source/Runtime/Experimental/Chaos/Public/Chaos/UniformGrid.h, строка 403 · function

```
const TVector<T,3> Chaos::TMPMGrid::GetMinCorner() const
```

AST · строки 403–403

```
403 Возвращает MMinCorner
```

<a id="sym-1413120"></a>

## Chaos::TMPMGrid::GetDx

Source/Runtime/Experimental/Chaos/Public/Chaos/UniformGrid.h, строка 404 · function

```
const TVector<T,3> & Chaos::TMPMGrid::GetDx() const
```

Границы Ctags · строки 404–404

```
404 Возвращает MDx
```

<a id="sym-1413121"></a>

## Chaos::TMPMGrid::SetDx

Source/Runtime/Experimental/Chaos/Public/Chaos/UniformGrid.h, строка 405 · function

```
void Chaos::TMPMGrid::SetDx(const TVector<T,3> DxIn)
```

Выполняет присваивание MDx из DxIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 405–405

```
405 Записывает в MDx значение DxIn
```

<a id="sym-1413122"></a>

## Chaos::TMPMGrid::UpdateGridFromPositions

Source/Runtime/Experimental/Chaos/Public/Chaos/UniformGrid.h, строка 406 · prototype

```
void Chaos::TMPMGrid::UpdateGridFromPositions(const Chaos::TDynamicParticles<T,3> & InParticles)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398883)

<a id="sym-1413123"></a>

## Chaos::TMPMGrid::SetInterp

Source/Runtime/Experimental/Chaos/Public/Chaos/UniformGrid.h, строка 409 · prototype

```
void Chaos::TMPMGrid::SetInterp(InterpType InterpIn)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398884)

<a id="sym-1413124"></a>

## Chaos::TUniformGrid::TUniformGrid

Source/Runtime/Experimental/Chaos/Public/Chaos/UniformGrid.h, строка 430 · function

```
Chaos::TUniformGrid::TUniformGrid()
```

AST · строки 430–430

```
430 Пустое тело функции.
```

<a id="sym-1413125"></a>

## Chaos::TUniformGrid::TUniformGrid

Source/Runtime/Experimental/Chaos/Public/Chaos/UniformGrid.h, строка 431 · function

```
Chaos::TUniformGrid::TUniformGrid(const TVector<T,3> & MinCorner,const TVector<T,3> & MaxCorner,const TVector<int32,3> & Cells,const uint32 GhostCells=0)
```

AST · строки 431–432

```
432 Инициализирует — : TUniformGridBase<T, 3>(MinCorner, MaxCorner, Cells, GhostCells)
432 Пустое тело функции.
```

<a id="sym-1413126"></a>

## Chaos::TUniformGrid::TUniformGrid

Source/Runtime/Experimental/Chaos/Public/Chaos/UniformGrid.h, строка 434 · function

```
Chaos::TUniformGrid::TUniformGrid(std::istream & Stream)
```

AST · строки 434–435

```
435 Инициализирует — : TUniformGridBase<T, 3>(Stream)
435 Пустое тело функции.
```

<a id="sym-1413127"></a>

## Chaos::TUniformGrid::~TUniformGrid

Source/Runtime/Experimental/Chaos/Public/Chaos/UniformGrid.h, строка 437 · prototype

```
Chaos::TUniformGrid::~TUniformGrid()
```

Явное объявление · строки 437–437

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1413128"></a>

## Chaos::TUniformGrid::GetIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/UniformGrid.h, строка 438 · prototype

```
TVector<int32,3> Chaos::TUniformGrid::GetIndex(const int32 Index) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398872)

<a id="sym-1413129"></a>

## Chaos::TUniformGrid::GetFaceIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/UniformGrid.h, строка 439 · prototype

```
Pair<int32,TVector<int32,3>> Chaos::TUniformGrid::GetFaceIndex(int32 Index) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398873)

<a id="sym-1413130"></a>

## Chaos::TUniformGrid::GetNumFaces

Source/Runtime/Experimental/Chaos/Public/Chaos/UniformGrid.h, строка 440 · function

```
int32 Chaos::TUniformGrid::GetNumFaces() const
```

AST · строки 440–443

```
442 Возвращает GetNumCells() * 3 + MCells[0] * MCells[1] + MCells[1] * MCells[2] + MCells[0] * MCells[3]
```

<a id="sym-1413131"></a>

## Chaos::TUniformGrid::Center

Source/Runtime/Experimental/Chaos/Public/Chaos/UniformGrid.h, строка 444 · function

```
TVector<T,3> Chaos::TUniformGrid::Center(const int32 Index) const
```

AST · строки 444–447

```
446 Возвращает TUniformGridBase<T, 3>::Location(GetIndex(Index))
```

<a id="sym-1413132"></a>

## Chaos::TUniformGrid::ClampIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/UniformGrid.h, строка 448 · prototype

```
TVector<int32,3> Chaos::TUniformGrid::ClampIndex(const TVector<int32,3> & Index) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398874)

<a id="sym-1413133"></a>

## Chaos::TUniformGrid::Clamp

Source/Runtime/Experimental/Chaos/Public/Chaos/UniformGrid.h, строка 449 · prototype

```
TVector<T,3> Chaos::TUniformGrid::Clamp(const TVector<T,3> & X) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398875)

<a id="sym-1413134"></a>

## Chaos::TUniformGrid::ClampMinusHalf

Source/Runtime/Experimental/Chaos/Public/Chaos/UniformGrid.h, строка 450 · prototype

```
TVector<T,3> Chaos::TUniformGrid::ClampMinusHalf(const TVector<T,3> & X) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398876)

<a id="sym-1413135"></a>

## Chaos::TUniformGrid::IsValid

Source/Runtime/Experimental/Chaos/Public/Chaos/UniformGrid.h, строка 451 · prototype

```
bool Chaos::TUniformGrid::IsValid(const TVector<int32,3> & X) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1413136"></a>

## Chaos::TUniformGrid::SubGrid

Source/Runtime/Experimental/Chaos/Public/Chaos/UniformGrid.h, строка 453 · prototype

```
TUniformGrid<T,3> Chaos::TUniformGrid::SubGrid(const TVector<int32,3> & MinCell,const TVector<int32,3> & MaxCell) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398877)

<a id="sym-1413137"></a>

## Chaos::operator <<

Source/Runtime/Experimental/Chaos/Public/Chaos/UniformGrid.h, строка 458 · function

```
FArchive & Chaos::operator <<(FArchive & Ar,TUniformGridBase<T,d> & Value)
```

Границы Ctags · строки 458–462

```
460 Вызывает Value.Serialize(Ar)
461 Возвращает Ar
```

<a id="sym-1413138"></a>

## Chaos::Utilities::SignedSquare

Source/Runtime/Experimental/Chaos/Public/Chaos/Utilities.h, строка 22 · function

```
TRealType Chaos::Utilities::SignedSquare(TRealType A)
```

AST · строки 22–25

```
24 Возвращает A * FMath::Abs(A)
```

<a id="sym-1413139"></a>

## Chaos::Utilities::Factorial

Source/Runtime/Experimental/Chaos/Public/Chaos/Utilities.h, строка 29 · function

```
TINT Chaos::Utilities::Factorial(TINT Num)
```

AST · строки 29–38

```
31 Операция — static_assert(TIsIntegral<TINT>::Value, "Templated type must be integral.");
32 Объявляет — TINT Result = Num;
33 Цикл с условием — while (Num > 2)
35   Обновляет Result операцией *= с --Num
37 Возвращает Result
```

<a id="sym-1413140"></a>

## Chaos::Utilities::NChooseR

Source/Runtime/Experimental/Chaos/Public/Chaos/Utilities.h, строка 42 · function

```
TINT Chaos::Utilities::NChooseR(const TINT N,const TINT R)
```

AST · строки 42–46

```
44 Операция — static_assert(TIsIntegral<TINT>::Value, "Templated type must be integral.");
45 Возвращает Factorial(N) / (Factorial(R) * Factorial(N - R))
```

<a id="sym-1413141"></a>

## Chaos::Utilities::NPermuteR

Source/Runtime/Experimental/Chaos/Public/Chaos/Utilities.h, строка 50 · function

```
TINT Chaos::Utilities::NPermuteR(const TINT N,const TINT R)
```

AST · строки 50–54

```
52 Операция — static_assert(TIsIntegral<TINT>::Value, "Templated type must be integral.");
53 Возвращает Factorial(N) / Factorial(N - R)
```

<a id="sym-1413142"></a>

## Chaos::Utilities::GetMinAvgMax

Source/Runtime/Experimental/Chaos/Public/Chaos/Utilities.h, строка 58 · function

```
void Chaos::Utilities::GetMinAvgMax(const TARRAY & Values,T & MinV,double & AvgV,T & MaxV)
```

AST · строки 58–77

```
60 Записывает в MinV значение TNumericLimits<T>::Max()
61 Записывает в MaxV значение TNumericLimits<T>::Lowest()
62 Записывает в AvgV значение 0.0
63 Перебор — for (const T& V : Values)
65   Записывает в MinV значение V < MinV ? V : MinV
66   Записывает в MaxV значение V > MaxV ? V : MaxV
67   Обновляет AvgV операцией += с V
69 Если (Values.Num())
71   Обновляет AvgV операцией /= с Values.Num()
73 Иначе
75   Записывает в MinV значение MaxV = 0
```

<a id="sym-1413143"></a>

## Chaos::Utilities::GetStandardDeviation

Source/Runtime/Experimental/Chaos/Public/Chaos/Utilities.h, строка 137 · function

```
T Chaos::Utilities::GetStandardDeviation(const T Variance)
```

Возвращает результат FMath::Sqrt с аргументами Variance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–140

```
139 Возвращает FMath::Sqrt(Variance)
```

<a id="sym-1413144"></a>

## Chaos::Utilities::CrossProductMatrix

Source/Runtime/Experimental/Chaos/Public/Chaos/Utilities.h, строка 142 · function

```
FMatrix33 Chaos::Utilities::CrossProductMatrix(const FVec3 & V)
```

Возвращает результат FMatrix33 с аргументами  0, -V.Z, V.Y, V.Z, 0, -V.X, -V.Y, V.X, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–148

```
144 Возвращает FMatrix33( 0, -V.Z, V.Y, V.Z, 0, -V.X, -V.Y, V.X, 0)
```

<a id="sym-1413145"></a>

## Chaos::Utilities::Multiply

Source/Runtime/Experimental/Chaos/Public/Chaos/Utilities.h, строка 154 · function

```
FMatrix33 Chaos::Utilities::Multiply(const FMatrix33 & L,const FMatrix33 & R)
```

Возвращает результат FMatrix33 с аргументами  L.M[0][0] * R.M[0][0] + L.M[1][0] * R.M[0][1] + L.M[2][0] * R.M[0][2], // x00 L.M[0][0] * R.M[1][0] + L.M[1][0] * R.M[1][1] + L.M[2][0] * R.M[1][2], // x01 L.M[0][0] * R.M[2][0] + L.M[1][0] * R.M[2][1] + L.M[2][0] * R.M[2][2], // x02 L.M[0][1] * R.M[0][0] + L.M[1][1] * R.M[0][1] + L.M[2][1] * R.M[0][2], // x10 L.M[0][1] * R.M[1][0] + L.M[1][1] * R.M[1][1] + L.M[2][1] * R.M[1][2], // x11 L.M[0][1] * R.M[2][0] + L.M[1][1] * R.M[2][1] + L.M[2][1] * R.M[2][2], // x12 L.M[0][2] * R.M[0][0] + L.M[1][2] * R.M[0][1] + L.M[2][2] * R.M[0][2], // x20 L.M[0][2] * R.M[1][0] + L.M[1][2] * R.M[1][1] + L.M[2][2] * R.M[1][2], // x21 L.M[0][2] * R.M[2][0] + L.M[1][2] * R.M[2][1] + L.M[2][2] * R.M[2][2] // x22 . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 154–173

```
160 Возвращает FMatrix33( L.M[0][0] * R.M[0][0] + L.M[1][0] * R.M[0][1] + L.M[2][0] * R.M[0][2], // x00 L.M[0][0] * R.M[1][0] + L.M[1][0] * R.M[1][1] + L.M[2][0] * R.M[1][2], // x01 L.M[0][0] * R.M[2][0] + L.M[1][0] * R.M[2][1] + L.M[2][0] * R.M[2][2], // x02 L.M[0][1] * R.M[0][0] + L.M[1][1] * R.M[0][1] + L.M[2][1] * R.M[0][2], // x10 L.M[0][1] * R.M[1][0] + L.M[1][1] * R.M[1][1] + L.M[2][1] * R.M[1][2], // x11 L.M[0][1] * R.M[2][0] + L.M[1][1] * R.M[2][1] + L.M[2][1] * R.M[2][2], // x12 L.M[0][2] * R.M[0][0] + L.M[1][2] * R.M[0][1] + L.M[2][2] * R.M[0][2], // x20 L.M[0][2] * R.M[1][0] + L.M[1][2] * R.M[1][1] + L.M[2][2] * R.M[1][2], // x21 L.M[0][2] * R.M[2][0] + L.M[1][2] * R.M[2][1] + L.M[2][2] * R.M[2][2] // x22 )
```

<a id="sym-1413146"></a>

## Chaos::Utilities::Multiply

Source/Runtime/Experimental/Chaos/Public/Chaos/Utilities.h, строка 175 · function

```
FMatrix44 Chaos::Utilities::Multiply(const FMatrix44 & L,const FMatrix44 & R)
```

Возвращает результат FMatrix44 с аргументами  L.M[0][0] * R.M[0][0] + L.M[1][0] * R.M[0][1] + L.M[2][0] * R.M[0][2] + L.M[3][0] * R.M[0][3], // x00 L.M[0][0] * R.M[1][0] + L.M[1][0] * R.M[1][1] + L.M[2][0] * R.M[1][2] + L.M[3][0] * R.M[1][3], // x01 L.M[0][0] * R.M[2][0] + L.M[1][0] * R.M[2][1] + L.M[2][0] * R.M[2][2] + L.M[3][0] * R.M[2][3], // x02 L.M[0][0] * R.M[3][0] + L.M[1][0] * R.M[3][1] + L.M[2][0] * R.M[3][2] + L.M[3][0] * R.M[3][3], // x03 L.M[0][1] * R.M[0][0] + L.M[1][1] * R.M[0][1] + L.M[2][1] * R.M[0][2] + L.M[3][1] * R.M[0][3], // x10 L.M[0][1] * R.M[1][0] + L.M[1][1] * R.M[1][1] + L.M[2][1] * R.M[1][2] + L.M[3][1] * R.M[1][3], // x11 L.M[0][1] * R.M[2][0] + L.M[1][1] * R.M[2][1] + L.M[2][1] * R.M[2][2] + L.M[3][1] * R.M[2][3], // x12 L.M[0][1] * R.M[3][0] + L.M[1][1] * R.M[3][1] + L.M[2][1] * R.M[3][2] + L.M[3][1] * R.M[3][3], // x13 L.M[0][2] * R.M[0][0] + L.M[1][2] * R.M[0][1] + L.M[2][2] * R.M[0][2] + L.M[3][2] * R.M[0][3], // x20 L.M[0][2] * R.M[1][0] + L.M[1][2] * R.M[1][1] + L.M[2][2] * R.M[1][2] + L.M[3][2] * R.M[1][3], // x21 L.M[0][2] * R.M[2][0] + L.M[1][2] * R.M[2][1] + L.M[2][2] * R.M[2][2] + L.M[3][2] * R.M[2][3], // x22 L.M[0][2] * R.M[3][0] + L.M[1][2] * R.M[3][1] + L.M[2][2] * R.M[3][2] + L.M[3][2] * R.M[3][3], // x23 L.M[0][3] * R.M[0][0] + L.M[1][3] * R.M[0][1] + L.M[2][3] * R.M[0][2] + L.M[3][3] * R.M[0][3], // x30 L.M[0][3] * R.M[1][0] + L.M[1][3] * R.M[1][1] + L.M[2][3] * R.M[1][2] + L.M[3][3] * R.M[1][3], // x31 L.M[0][3] * R.M[2][0] + L.M[1][3] * R.M[2][1] + L.M[2][3] * R.M[2][2] + L.M[3][3] * R.M[2][3], // x32 L.M[0][3] * R.M[3][0] + L.M[1][3] * R.M[3][1] + L.M[2][3] * R.M[3][2] + L.M[3][3] * R.M[3][3] // x33 . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 175–202

```
181 Возвращает FMatrix44( L.M[0][0] * R.M[0][0] + L.M[1][0] * R.M[0][1] + L.M[2][0] * R.M[0][2] + L.M[3][0] * R.M[0][3], // x00 L.M[0][0] * R.M[1][0] + L.M[1][0] * R.M[1][1] + L.M[2][0] * R.M[1][2] + L.M[3][0] * R.M[1][3], // x01 L.M[0][0] * R.M[2][0] + L.M[1][0] * R.M[2][1] + L.M[2][0] * R.M[2][2] + L.M[3][0] * R.M[2][3], // x02 L.M[0][0] * R.M[3][0] + L.M[1][0] * R.M[3][1] + L.M[2][0] * R.M[3][2] + L.M[3][0] * R.M[3][3], // x03 L.M[0][1] * R.M[0][0] + L.M[1][1] * R.M[0][1] + L.M[2][1] * R.M[0][2] + L.M[3][1] * R.M[0][3], // x10 L.M[0][1] * R.M[1][0] + L.M[1][1] * R.M[1][1] + L.M[2][1] * R.M[1][2] + L.M[3][1] * R.M[1][3], // x11 L.M[0][1] * R.M[2][0] + L.M[1][1] * R.M[2][1] + L.M[2][1] * R.M[2][2] + L.M[3][1] * R.M[2][3], // x12 L.M[0][1] * R.M[3][0] + L.M[1][1] * R.M[3][1] + L.M[2][1] * R.M[3][2] + L.M[3][1] * R.M[3][3], // x13 L.M[0][2] * R.M[0][0] + L.M[1][2] * R.M[0][1] + L.M[2][2] * R.M[0][2] + L.M[3][2] * R.M[0][3], // x20 L.M[0][2] * R.M[1][0] + L.M[1][2] * R.M[1][1] + L.M[2][2] * R.M[1][2] + L.M[3][2] * R.M[1][3], // x21 L.M[0][2] * R.M[2][0] + L.M[1][2] * R.M[2][1] + L.M[2][2] * R.M[2][2] + L.M[3][2] * R.M[2][3], // x22 L.M[0][2] * R.M[3][0] + L.M[1][2] * R.M[3][1] + L.M[2][2] * R.M[3][2] + L.M[3][2] * R.M[3][3], // x23 L.M[0][3] * R.M[0][0] + L.M[1][3] * R.M[0][1] + L.M[2][3] * R.M[0][2] + L.M[3][3] * R.M[0][3], // x30 L.M[0][3] * R.M[1][0] + L.M[1][3] * R.M[1][1] + L.M[2][3] * R.M[1][2] + L.M[3][3] * R.M[1][3], // x31 L.M[0][3] * R.M[2][0] + L.M[1][3] * R.M[2][1] + L.M[2][3] * R.M[2][2] + L.M[3][3] * R.M[2][3], // x32 L.M[0][3] * R.M[3][0] + L.M[1][3] * R.M[3][1] + L.M[2][3] * R.M[3][2] + L.M[3][3] * R.M[3][3] // x33 )
```

<a id="sym-1413147"></a>

## Chaos::Utilities::MultiplyAB

Source/Runtime/Experimental/Chaos/Public/Chaos/Utilities.h, строка 204 · function

```
FMatrix33 Chaos::Utilities::MultiplyAB(const FMatrix33 & LIn,const FMatrix33 & RIn)
```

Возвращает результат Multiply с аргументами LIn, RIn. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 204–207

```
206 Возвращает Multiply(LIn, RIn)
```

<a id="sym-1413148"></a>

## Chaos::Utilities::MultiplyABt

Source/Runtime/Experimental/Chaos/Public/Chaos/Utilities.h, строка 209 · function

```
FMatrix33 Chaos::Utilities::MultiplyABt(const FMatrix33 & L,const FMatrix33 & R)
```

Возвращает результат FMatrix33 с аргументами  L.M[0][0] * R.M[0][0] + L.M[1][0] * R.M[1][0] + L.M[2][0] * R.M[2][0], // x00 L.M[0][0] * R.M[0][1] + L.M[1][0] * R.M[1][1] + L.M[2][0] * R.M[2][1], // x01 L.M[0][0] * R.M[0][2] + L.M[1][0] * R.M[1][2] + L.M[2][0] * R.M[2][2], // x02 L.M[0][1] * R.M[0][0] + L.M[1][1] * R.M[1][0] + L.M[2][1] * R.M[2][0], // x10 L.M[0][1] * R.M[0][1] + L.M[1][1] * R.M[1][1] + L.M[2][1] * R.M[2][1], // x11 L.M[0][1] * R.M[0][2] + L.M[1][1] * R.M[1][2] + L.M[2][1] * R.M[2][2], // x12 L.M[0][2] * R.M[0][0] + L.M[1][2] * R.M[1][0] + L.M[2][2] * R.M[2][0], // x20 L.M[0][2] * R.M[0][1] + L.M[1][2] * R.M[1][1] + L.M[2][2] * R.M[2][1], // x21 L.M[0][2] * R.M[0][2] + L.M[1][2] * R.M[1][2] + L.M[2][2] * R.M[2][2] // x22 . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 209–224

```
211 Возвращает FMatrix33( L.M[0][0] * R.M[0][0] + L.M[1][0] * R.M[1][0] + L.M[2][0] * R.M[2][0], // x00 L.M[0][0] * R.M[0][1] + L.M[1][0] * R.M[1][1] + L.M[2][0] * R.M[2][1], // x01 L.M[0][0] * R.M[0][2] + L.M[1][0] * R.M[1][2] + L.M[2][0] * R.M[2][2], // x02 L.M[0][1] * R.M[0][0] + L.M[1][1] * R.M[1][0] + L.M[2][1] * R.M[2][0], // x10 L.M[0][1] * R.M[0][1] + L.M[1][1] * R.M[1][1] + L.M[2][1] * R.M[2][1], // x11 L.M[0][1] * R.M[0][2] + L.M[1][1] * R.M[1][2] + L.M[2][1] * R.M[2][2], // x12 L.M[0][2] * R.M[0][0] + L.M[1][2] * R.M[1][0] + L.M[2][2] * R.M[2][0], // x20 L.M[0][2] * R.M[0][1] + L.M[1][2] * R.M[1][1] + L.M[2][2] * R.M[2][1], // x21 L.M[0][2] * R.M[0][2] + L.M[1][2] * R.M[1][2] + L.M[2][2] * R.M[2][2] // x22 )
```

<a id="sym-1413149"></a>

## Chaos::Utilities::MultiplyAtB

Source/Runtime/Experimental/Chaos/Public/Chaos/Utilities.h, строка 226 · function

```
FMatrix33 Chaos::Utilities::MultiplyAtB(const FMatrix33 & L,const FMatrix33 & R)
```

Возвращает результат FMatrix33 с аргументами  L.M[0][0] * R.M[0][0] + L.M[0][1] * R.M[0][1] + L.M[0][2] * R.M[0][2], // x00 L.M[0][0] * R.M[1][0] + L.M[0][1] * R.M[1][1] + L.M[0][2] * R.M[1][2], // x01 L.M[0][0] * R.M[2][0] + L.M[0][1] * R.M[2][1] + L.M[0][2] * R.M[2][2], // x02 L.M[1][0] * R.M[0][0] + L.M[1][1] * R.M[0][1] + L.M[1][2] * R.M[0][2], // x10 L.M[1][0] * R.M[1][0] + L.M[1][1] * R.M[1][1] + L.M[1][2] * R.M[1][2], // x11 L.M[1][0] * R.M[2][0] + L.M[1][1] * R.M[2][1] + L.M[1][2] * R.M[2][2], // x12 L.M[2][0] * R.M[0][0] + L.M[2][1] * R.M[0][1] + L.M[2][2] * R.M[0][2], // x20 L.M[2][0] * R.M[1][0] + L.M[2][1] * R.M[1][1] + L.M[2][2] * R.M[1][2], // x21 L.M[2][0] * R.M[2][0] + L.M[2][1] * R.M[2][1] + L.M[2][2] * R.M[2][2] // x22 . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 226–242

```
228 Возвращает FMatrix33( L.M[0][0] * R.M[0][0] + L.M[0][1] * R.M[0][1] + L.M[0][2] * R.M[0][2], // x00 L.M[0][0] * R.M[1][0] + L.M[0][1] * R.M[1][1] + L.M[0][2] * R.M[1][2], // x01 L.M[0][0] * R.M[2][0] + L.M[0][1] * R.M[2][1] + L.M[0][2] * R.M[2][2], // x02 L.M[1][0] * R.M[0][0] + L.M[1][1] * R.M[0][1] + L.M[1][2] * R.M[0][2], // x10 L.M[1][0] * R.M[1][0] + L.M[1][1] * R.M[1][1] + L.M[1][2] * R.M[1][2], // x11 L.M[1][0] * R.M[2][0] + L.M[1][1] * R.M[2][1] + L.M[1][2] * R.M[2][2], // x12 L.M[2][0] * R.M[0][0] + L.M[2][1] * R.M[0][1] + L.M[2][2] * R.M[0][2], // x20 L.M[2][0] * R.M[1][0] + L.M[2][1] * R.M[1][1] + L.M[2][2] * R.M[1][2], // x21 L.M[2][0] * R.M[2][0] + L.M[2][1] * R.M[2][1] + L.M[2][2] * R.M[2][2] // x22 )
```

<a id="sym-1413150"></a>

## Chaos::Utilities::Multiply

Source/Runtime/Experimental/Chaos/Public/Chaos/Utilities.h, строка 248 · function

```
FVec3 Chaos::Utilities::Multiply(const FMatrix33 & L,const FVec3 & R)
```

Возвращает результат FVec3 с аргументами  L.M[0][0] * R.X + L.M[1][0] * R.Y + L.M[2][0] * R.Z, L.M[0][1] * R.X + L.M[1][1] * R.Y + L.M[2][1] * R.Z, L.M[0][2] * R.X + L.M[1][2] * R.Y + L.M[2][2] * R.Z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 248–255

```
251 Возвращает FVec3( L.M[0][0] * R.X + L.M[1][0] * R.Y + L.M[2][0] * R.Z, L.M[0][1] * R.X + L.M[1][1] * R.Y + L.M[2][1] * R.Z, L.M[0][2] * R.X + L.M[1][2] * R.Y + L.M[2][2] * R.Z)
```

<a id="sym-1413151"></a>

## Chaos::Utilities::Multiply

Source/Runtime/Experimental/Chaos/Public/Chaos/Utilities.h, строка 257 · function

```
TVec3<FRealSingle> Chaos::Utilities::Multiply(const TMatrix33<FRealSingle> & L,const TVec3<FRealSingle> & R)
```

AST · строки 257–264

```
260 Возвращает TVec3<FRealSingle>( L.M[0][0] * R.X + L.M[1][0] * R.Y + L.M[2][0] * R.Z, L.M[0][1] * R.X + L.M[1][1] * R.Y + L.M[2][1] * R.Z, L.M[0][2] * R.X + L.M[1][2] * R.Y + L.M[2][2] * R.Z)
```

<a id="sym-1413152"></a>

## Chaos::Utilities::Multiply

Source/Runtime/Experimental/Chaos/Public/Chaos/Utilities.h, строка 266 · function

```
FVec4 Chaos::Utilities::Multiply(const FMatrix44 & L,const FVec4 & R)
```

Возвращает результат FVec4 с аргументами  L.M[0][0] * R.X + L.M[1][0] * R.Y + L.M[2][0] * R.Z + L.M[3][0] * R.W, L.M[0][1] * R.X + L.M[1][1] * R.Y + L.M[2][1] * R.Z + L.M[3][1] * R.W, L.M[0][2] * R.X + L.M[1][2] * R.Y + L.M[2][2] * R.Z + L.M[3][2] * R.W, L.M[0][3] * R.X + L.M[1][3] * R.Y + L.M[2][3] * R.Z + L.M[3][3] * R.W . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 266–275

```
269 Возвращает FVec4( L.M[0][0] * R.X + L.M[1][0] * R.Y + L.M[2][0] * R.Z + L.M[3][0] * R.W, L.M[0][1] * R.X + L.M[1][1] * R.Y + L.M[2][1] * R.Z + L.M[3][1] * R.W, L.M[0][2] * R.X + L.M[1][2] * R.Y + L.M[2][2] * R.Z + L.M[3][2] * R.W, L.M[0][3] * R.X + L.M[1][3] * R.Y + L.M[2][3] * R.Z + L.M[3][3] * R.W )
```

<a id="sym-1413153"></a>

## Chaos::Utilities::Solve

Source/Runtime/Experimental/Chaos/Public/Chaos/Utilities.h, строка 279 · function

```
bool Chaos::Utilities::Solve(FVec3 & X,const FMatrix33 & A,const FVec3 & B)
```

AST · строки 279–314

```
281 Объявляет — const FReal Determinant = A.Determinant();
282 Если (FMath::IsNearlyZero(Determinant))
284   Возвращает false
288 Объявляет — const FVec3 C0 = A.GetColumn(0);
289 Объявляет — const FVec3 C1 = A.GetColumn(1);
290 Объявляет — const FVec3 C2 = A.GetColumn(2);
294 Объявляет — FVec4 R0(C0.X, C1.X, C2.X, B.X);
295 Объявляет — FVec4 R1(C0.Y, C1.Y, C2.Y, B.Y);
296 Объявляет — FVec4 R2(C0.Z, C1.Z, C2.Z, B.Z);
300 Обновляет R0 операцией *= с 1 / R0[0]
301 Обновляет R1 операцией -= с R0 * R1[0]
302 Обновляет R2 операцией -= с R0 * R2[0]
304 Обновляет R1 операцией *= с 1 / R1[1]
305 Обновляет R2 операцией -= с R1 * R2[1]
307 Обновляет R2 операцией *= с 1 / R2[2]
310 Записывает в X[2] значение R2[3]
311 Записывает в X[1] значение R1[3] - R1[2] * X[2]
312 Записывает в X[0] значение R0[3] - (R0[1] * X[1] + R0[2] * X[2])
313 Возвращает true
```

<a id="sym-1413154"></a>

## Chaos::Utilities::Multiply

Source/Runtime/Experimental/Chaos/Public/Chaos/Utilities.h, строка 319 · function

```
FRigidTransform3 Chaos::Utilities::Multiply(const FRigidTransform3 L,const FRigidTransform3 & R)
```

AST · строки 319–322

```
321 Возвращает FRigidTransform3(L.GetTranslation() + L.GetRotation().RotateVector(R.GetTranslation()), L.GetRotation() * R.GetRotation())
```

<a id="sym-1413155"></a>

## Chaos::Utilities::ComputeWorldSpaceInertia

Source/Runtime/Experimental/Chaos/Public/Chaos/Utilities.h, строка 327 · function

```
FMatrix33 Chaos::Utilities::ComputeWorldSpaceInertia(const FRotation3 & CoMRotation,const FMatrix33 & I)
```

AST · строки 327–331

```
329 Объявляет — FMatrix33 QM = CoMRotation.ToMatrix();
330 Возвращает MultiplyAB(QM, MultiplyABt(I, QM))
```

<a id="sym-1413156"></a>

## Chaos::Utilities::ComputeWorldSpaceInertia

Source/Runtime/Experimental/Chaos/Public/Chaos/Utilities.h, строка 333 · function

```
FMatrix33 Chaos::Utilities::ComputeWorldSpaceInertia(const FRotation3 & CoMRotation,const FVec3 & I)
```

AST · строки 333–337

```
336 Возвращает ComputeWorldSpaceInertia(CoMRotation, FMatrix33(I.X, I.Y, I.Z))
```

<a id="sym-1413157"></a>

## Chaos::Utilities::GetAngularVelocityAdjustedForGyroscopicTorques

Source/Runtime/Experimental/Chaos/Public/Chaos/Utilities.h, строка 342 · prototype

```
FVec3 Chaos::Utilities::GetAngularVelocityAdjustedForGyroscopicTorques(const FRotation3 & Q,const FVec3 & I,const FVec3 & W,const FReal Dt)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398889)

Комментарий исходника

```
Given a body with world orientation Q, world angular velocity W, local moments of inertia
I, this calculates the new angular velocity it should have after integrating forwards by
Dt, considering the gyroscopic torques.
```

<a id="sym-1413158"></a>

## Chaos::Utilities::ComputeJointFactorMatrix

Source/Runtime/Experimental/Chaos/Public/Chaos/Utilities.h, строка 349 · function

```
PMatrix<T,3,3> Chaos::Utilities::ComputeJointFactorMatrix(const TVec3<T> & V,const PMatrix<T,3,3> & M,const T & Im)
```

AST · строки 349–361

```
353 Вызывает check(Im > FLT_MIN)
354 Возвращает PMatrix<T, 3, 3>( -V[2] * (-V[2] * M.M[1][1] + V[1] * M.M[2][1]) + V[1] * (-V[2] * M.M[2][1] + V[1] * M.M[2][2]) + Im, V[2] * (-V[2] * M.M[1][0] + V[1] * M.M[2][0]) - V[0] * (-V[2] * M.M[2][1] + V[1] * M.M[2][2]), -V[1] * (-V[2] * M.M[1][0] + V[1] * M.M[2][0]) + V[0] * (-V[2] * M.M[1][1] + V[1] * M.M[2][1]), V[2] * (V[2] * M.M[0][0] - V[0] * M.M[2][0]) - V[0] * (V[2] * M.M[2][0] - V[0] * M.M[2][2]) + Im, -V[1] * (V[2] * M.M[0][0] - V[0] * M.M[2][0]) + V[0] * (V[2] * M.M[1][0] - V[0] * M.M[2][1]), -V[1] * (-V[1] * M.M[0][0] + V[0] * M.M[1][0]) + V[0] * (-V[1] * M.M[1][0] + V[0] * M.M[1][1]) + Im)
```

<a id="sym-1413159"></a>

## Chaos::Utilities::ComputeDiagonalJointFactorMatrix

Source/Runtime/Experimental/Chaos/Public/Chaos/Utilities.h, строка 367 · function

```
TVec3<T> Chaos::Utilities::ComputeDiagonalJointFactorMatrix(const TVec3<T> & V,const PMatrix<T,3,3> & M,const T & Im)
```

AST · строки 367–376

```
371 Вызывает check(Im > FLT_MIN)
372 Возвращает TVec3<T>( -V[2] * (-V[2] * M.M[1][1] + V[1] * M.M[2][1]) + V[1] * (-V[2] * M.M[2][1] + V[1] * M.M[2][2]) + Im, V[2] * (V[2] * M.M[0][0] - V[0] * M.M[2][0]) - V[0] * (V[2] * M.M[2][0] - V[0] * M.M[2][2]) + Im, -V[1] * (-V[1] * M.M[0][0] + V[0] * M.M[1][0]) + V[0] * (-V[1] * M.M[1][0] + V[0] * M.M[1][1]) + Im)
```

<a id="sym-1413160"></a>

## Chaos::Utilities::IntersectLineSegments2D

Source/Runtime/Experimental/Chaos/Public/Chaos/Utilities.h, строка 383 · function

```
bool Chaos::Utilities::IntersectLineSegments2D(const TVec2<T> & InStartA,const TVec2<T> & InEndA,const TVec2<T> & InStartB,const TVec2<T> & InEndB,T & OutTA,T & OutTB)
```

AST · строки 383–400

```
386 Записывает в OutTA значение OutTB = 0
388 Объявляет — T Divisor = (InEndB[0] - InStartB[0]) * (InStartA[1] - InEndA[1]) - (InStartA[0] - InEndA[0]) * (InEndB[1] - InStartB[1]);
390 Если (FMath::IsNearlyZero(Divisor))
393   Возвращает false
396 Записывает в OutTA значение ((InStartB[1] - InEndB[1]) * (InStartA[0] - InStartB[0]) + (InEndB[0] - InStartB[0]) * (InStartA[1] - InStartB[1])) / Divisor
397 Записывает в OutTB значение ((InStartA[1] - InEndA[1]) * (InStartA[0] - InStartB[0]) + (InEndA[0] - InStartA[0]) * (InStartA[1] - InStartB[1])) / Divisor
399 Возвращает OutTA >= 0 && OutTA <= 1 && OutTB > 0 && OutTB < 1
```

<a id="sym-1413161"></a>

## Chaos::Utilities::ClipLineSegmentToPlane

Source/Runtime/Experimental/Chaos/Public/Chaos/Utilities.h, строка 406 · function

```
bool Chaos::Utilities::ClipLineSegmentToPlane(FVec3 & V0,FVec3 & V1,const FVec3 & PlaneNormal,const FVec3 & PlanePos)
```

AST · строки 406–430

```
408 Объявляет — FReal Dist0 = FVec3::DotProduct(V0 - PlanePos, PlaneNormal);
409 Объявляет — FReal Dist1 = FVec3::DotProduct(V1 - PlanePos, PlaneNormal);
410 Если ((Dist0 > 0.0f) && (Dist1 > 0.0f))
413   Возвращает false
416 Если ((Dist0 > 0.0f) && (Dist1 < 0.0f))
419   Объявляет — FReal ClippedT = -Dist1 / (Dist0 - Dist1);
420   Записывает в V0 значение FMath::Lerp(V1, V0, ClippedT)
422 Иначе
422   Если ((Dist1 > 0.0f) && (Dist0 < 0.0f))
425     Объявляет — FReal ClippedT = -Dist0 / (Dist1 - Dist0);
426     Записывает в V1 значение FMath::Lerp(V0, V1, ClippedT)
429 Возвращает true
```

<a id="sym-1413162"></a>

## Chaos::Utilities::ClipLineSegmentToAxisAlignedPlane

Source/Runtime/Experimental/Chaos/Public/Chaos/Utilities.h, строка 435 · function

```
bool Chaos::Utilities::ClipLineSegmentToAxisAlignedPlane(FVec3 & V0,FVec3 & V1,const int32 AxisIndex,const FReal PlaneDir,const FReal PlanePos)
```

AST · строки 435–459

```
437 Объявляет — FReal Dist0 = (V0[AxisIndex] - PlanePos) * PlaneDir;
438 Объявляет — FReal Dist1 = (V1[AxisIndex] - PlanePos) * PlaneDir;
439 Если ((Dist0 > 0.0f) && (Dist1 > 0.0f))
442   Возвращает false
445 Если ((Dist0 > 0.0f) && (Dist1 < 0.0f))
448   Объявляет — FReal ClippedT = -Dist1 / (Dist0 - Dist1);
449   Записывает в V0 значение FMath::Lerp(V1, V0, ClippedT)
451 Иначе
451   Если ((Dist1 > 0.0f) && (Dist0 < 0.0f))
454     Объявляет — FReal ClippedT = -Dist0 / (Dist1 - Dist0);
455     Записывает в V1 значение FMath::Lerp(V0, V1, ClippedT)
458 Возвращает true
```

<a id="sym-1413163"></a>

## Chaos::Utilities::ProjectPointOntoAxisAlignedPlane

Source/Runtime/Experimental/Chaos/Public/Chaos/Utilities.h, строка 465 · function

```
void Chaos::Utilities::ProjectPointOntoAxisAlignedPlane(FVec3 & V,const FVec3 & Dir,int32 AxisIndex,FReal PlaneDir,FReal PlanePos)
```

AST · строки 465–472

```
468 Объявляет — FReal Denominator = Dir[AxisIndex] * PlaneDir;
469 Объявляет — FReal Numerator = (PlanePos - V[AxisIndex]) * PlaneDir;
470 Объявляет — FReal F = Numerator / Denominator;
471 Записывает в V значение V + F * Dir
```

<a id="sym-1413164"></a>

## Chaos::Utilities::ProjectPointOntoAxisAlignedPlaneSafe

Source/Runtime/Experimental/Chaos/Public/Chaos/Utilities.h, строка 478 · function

```
bool Chaos::Utilities::ProjectPointOntoAxisAlignedPlaneSafe(FVec3 & V,const FVec3 & Dir,int32 AxisIndex,FReal PlaneDir,FReal PlanePos,FReal Epsilon)
```

AST · строки 478–490

```
481 Объявляет — FReal Denominator = Dir[AxisIndex] * PlaneDir;
482 Если (Denominator > Epsilon)
484   Объявляет — FReal Numerator = (PlanePos - V[AxisIndex]) * PlaneDir;
485   Объявляет — FReal F = Numerator / Denominator;
486   Записывает в V значение V + F * Dir
487   Возвращает true
489 Возвращает false
```

<a id="sym-1413165"></a>

## Chaos::Utilities::NormalizeSafe

Source/Runtime/Experimental/Chaos/Public/Chaos/Utilities.h, строка 492 · function

```
bool Chaos::Utilities::NormalizeSafe(FVec3 & V,FReal EpsilonSq=UE_SMALL_NUMBER)
```

AST · строки 492–501

```
494 Объявляет — FReal VLenSq = V.SizeSquared();
495 Если (VLenSq > EpsilonSq)
497   Записывает в V значение V * FMath::InvSqrt(VLenSq)
498   Возвращает true
500 Возвращает false
```

<a id="sym-1413166"></a>

## Chaos::Utilities::DotProduct

Source/Runtime/Experimental/Chaos/Public/Chaos/Utilities.h, строка 504 · function

```
T Chaos::Utilities::DotProduct(const TArray<T> & X,const TArray<T> & Y)
```

AST · строки 504–512

```
506 Объявляет — T Result = T(0);
507 Цикл — for (int32 i = 0; i < X.Num(); i++)
509   Обновляет Result операцией += с X[i] * Y[i]
511 Возвращает Result
```

<a id="sym-1413167"></a>

## Chaos::Utilities::ScaleInertia

Source/Runtime/Experimental/Chaos/Public/Chaos/Utilities.h, строка 519 · function

```
TVec3<T> Chaos::Utilities::ScaleInertia(const TVec3<T> & Inertia,const TVec3<T> & Scale,const bool bScaleMass)
```

AST · строки 519–531

```
522 Объявляет — const TVec3<T> AbsScale = Scale.GetAbs();
524 Объявляет — TVec3<T> XYZSq = (TVec3<T>(0.5f * (Inertia.X + Inertia.Y + Inertia.Z)) - Inertia) * AbsScale * AbsScale;
525 Объявляет — T XX = XYZSq.Y + XYZSq.Z;
526 Объявляет — T YY = XYZSq.X + XYZSq.Z;
527 Объявляет — T ZZ = XYZSq.X + XYZSq.Y;
528 Объявляет — TVec3<T> ScaledInertia = TVec3<T>(XX, YY, ZZ);
529 Объявляет — T MassScale = (bScaleMass) ? AbsScale.X * AbsScale.Y * AbsScale.Z : 1.0f;
530 Возвращает MassScale * ScaledInertia
```

<a id="sym-1413168"></a>

## Chaos::Utilities::ScaleInertia

Source/Runtime/Experimental/Chaos/Public/Chaos/Utilities.h, строка 537 · function

```
FMatrix33 Chaos::Utilities::ScaleInertia(const FMatrix33 & Inertia,const FVec3 & Scale,const bool bScaleMass)
```

AST · строки 537–557

```
540 Объявляет — const FVec3 AbsScale = Scale.GetAbs();
543 Объявляет — FVec3 D = Inertia.GetDiagonal();
544 Объявляет — FVec3 XYZSq = (FVec3(0.5f * (D.X + D.Y + D.Z)) - D) * AbsScale * AbsScale;
545 Объявляет — FReal XX = XYZSq.Y + XYZSq.Z;
546 Объявляет — FReal YY = XYZSq.X + XYZSq.Z;
547 Объявляет — FReal ZZ = XYZSq.X + XYZSq.Y;
548 Объявляет — FReal XY = Inertia.M[0][1] * AbsScale.X * AbsScale.Y;
549 Объявляет — FReal XZ = Inertia.M[0][2] * AbsScale.X * AbsScale.Z;
550 Объявляет — FReal YZ = Inertia.M[1][2] * AbsScale.Y * AbsScale.Z;
551 Объявляет — FReal MassScale = (bScaleMass) ? AbsScale.X * AbsScale.Y * AbsScale.Z : 1.0f;
552 Объявляет — FMatrix33 ScaledInertia = FMatrix33( MassScale * XX, MassScale * XY, MassScale * XZ, MassScale * XY, MassScale * YY, MassScale * YZ, MassScale * XZ, MassScale * YZ, MassScale * ZZ);
556 Возвращает ScaledInertia
```

<a id="sym-1413169"></a>

## Chaos::Utilities::BoxFromInertia

Source/Runtime/Experimental/Chaos/Public/Chaos/Utilities.h, строка 560 · function

```
bool Chaos::Utilities::BoxFromInertia(const FVec3 & InInertia,const FReal Mass,FVec3 & OutCenter,FVec3 & OutSize)
```

AST · строки 560–628

```
562 Записывает в OutSize значение FVec3(0)
563 Записывает в OutCenter значение FVec3(0)
576 Если (Mass > 0)
579   Объявляет — const FMatrix33 RInv = FMatrix33(-0.5f, 0.5f, 0.5f, 0.5f, -0.5f, 0.5f, 0.5f, 0.5f, -0.5f);
580   Объявляет — FVec3 Inertia = InInertia / Mass;
581   Объявляет — FVec3 XYZSq = RInv * (Inertia * 12.0f);
589   Если (XYZSq.X < 0)
591     Объявляет — FReal DXSq = (Inertia.X - FMath::Min(Inertia.Y, Inertia.Z));
592     Если (DXSq > 0)
594       Записывает в OutCenter.X значение FMath::Sqrt(DXSq)
595       Обновляет Inertia.X операцией -= с DXSq
596       Записывает в XYZSq значение RInv * (Inertia * 12.0f)
599   Если (XYZSq.Y < 0)
601     Объявляет — FReal DYSq = (Inertia.Y - FMath::Min(Inertia.X, Inertia.Z));
602     Если (DYSq > 0)
604       Записывает в OutCenter.Y значение FMath::Sqrt(DYSq)
605       Обновляет Inertia.Y операцией -= с DYSq
606       Записывает в XYZSq значение RInv * (Inertia * 12.0f)
609   Если (XYZSq.Z < 0)
611     Объявляет — FReal DZSq = (Inertia.Z - FMath::Min(Inertia.X, Inertia.Y));
612     Если (DZSq > 0)
614       Записывает в OutCenter.Z значение FMath::Sqrt(DZSq)
615       Обновляет Inertia.Z операцией -= с DZSq
616       Записывает в XYZSq значение RInv * (Inertia * 12.0f)
620   Записывает в OutSize значение FVec3( FMath::Sqrt(FMath::Max(XYZSq.X, FReal(0))), FMath::Sqrt(FMath::Max(XYZSq.Y, FReal(0))), FMath::Sqrt(FMath::Max(XYZSq.Z, FReal(0))))
625   Возвращает true
627 Возвращает false
```

<a id="sym-1413170"></a>

## Chaos::Utilities::WrapIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/Utilities.h, строка 632 · function

```
int32 Chaos::Utilities::WrapIndex(int32 V,int32 Begin,int32 End)
```

AST · строки 632–644

```
634 Объявляет — int32 Range = End - Begin;
635 Цикл с условием — while (V < Begin)
637   Обновляет V операцией += с Range
639 Цикл с условием — while (V >= End)
641   Обновляет V операцией -= с Range
643 Возвращает V
```

<a id="sym-1413171"></a>

## Chaos::Utilities::NearestPointsOnLineSegments

Source/Runtime/Experimental/Chaos/Public/Chaos/Utilities.h, строка 649 · function

```
void Chaos::Utilities::NearestPointsOnLineSegments(const FVec3 & P1,const FVec3 & Q1,const FVec3 & P2,const FVec3 & Q2,FReal & S,FReal & T,FVec3 & C1,FVec3 & C2,const FReal Epsilon=1.e-4f)
```

AST · строки 649–708

```
656 Объявляет — const FReal EpsilonSq = Epsilon * Epsilon;
657 Объявляет — const FVec3 D1 = Q1 - P1;
658 Объявляет — const FVec3 D2 = Q2 - P2;
659 Объявляет — const FVec3 R = P1 - P2;
660 Объявляет — const FReal A = FVec3::DotProduct(D1, D1);
661 Объявляет — const FReal B = FVec3::DotProduct(D1, D2);
662 Объявляет — const FReal C = FVec3::DotProduct(D1, R);
663 Объявляет — const FReal E = FVec3::DotProduct(D2, D2);
664 Объявляет — const FReal F = FVec3::DotProduct(D2, R);
665 Объявляет — constexpr FReal Min = 0, Max = 1;
667 Записывает в S значение 0.0f
668 Записывает в T значение 0.0f
670 Если ((A <= EpsilonSq) && (B <= EpsilonSq))
674 Иначе
674   Если (A <= EpsilonSq)
677     Записывает в T значение FMath::Clamp<FReal>(F / E, Min, Max)
679   Иначе
679     Если (E <= EpsilonSq)
682       Записывает в S значение FMath::Clamp<FReal>(-C / A, Min, Max)
684     Иначе
687       Объявляет — const FReal Denom = A * E - B * B;
688       Если (Denom != 0.0f)
690         Записывает в S значение FMath::Clamp<FReal>((B * F - C * E) / Denom, Min, Max)
692       Записывает в T значение (B * S + F) / E
694       Если (T < 0.0f)
696         Записывает в S значение FMath::Clamp<FReal>(-C / A, Min, Max)
697         Записывает в T значение 0.0f
699       Иначе
699         Если (T > 1.0f)
701           Записывает в S значение FMath::Clamp<FReal>((B - C) / A, Min, Max)
702           Записывает в T значение 1.0f
706 Записывает в C1 значение P1 + S * D1
707 Записывает в C2 значение P2 + T * D2
```

<a id="sym-1413172"></a>

## Chaos::Utilities::NearestPointsOnLineSegmentToLine

Source/Runtime/Experimental/Chaos/Public/Chaos/Utilities.h, строка 713 · function

```
void Chaos::Utilities::NearestPointsOnLineSegmentToLine(const FVec3 & SegmentBegin,const FVec3 & SegmentEnd,const FVec3 & LinePos,const FVec3 & LineVector,FReal & S,FReal & T,FVec3 & C1,FVec3 & C2,const FReal Epsilon=1.e-4f)
```

AST · строки 713–764

```
720 Объявляет — const FReal EpsilonSq = Epsilon * Epsilon;
721 Объявляет — const FVec3& P1 = SegmentBegin;
722 Объявляет — const FVec3& Q1 = SegmentEnd;
723 Объявляет — const FVec3& P2 = LinePos;
724 Объявляет — const FVec3 D1 = Q1 - P1;
725 Объявляет — const FVec3& D2 = LineVector;
726 Объявляет — const FVec3 R = P1 - P2;
727 Объявляет — const FReal A = FVec3::DotProduct(D1, D1);
728 Объявляет — const FReal B = FVec3::DotProduct(D1, D2);
729 Объявляет — const FReal C = FVec3::DotProduct(D1, R);
730 Объявляет — const FReal E = FVec3::DotProduct(D2, D2);
731 Объявляет — const FReal F = FVec3::DotProduct(D2, R);
732 Объявляет — constexpr FReal Min = 0, Max = 1;
734 Записывает в S значение 0.0f
735 Записывает в T значение 0.0f
737 Если ((A <= EpsilonSq) && (B <= EpsilonSq))
741 Иначе
741   Если (A <= EpsilonSq)
744     Записывает в T значение F / E
746   Иначе
746     Если (E <= EpsilonSq)
749       Записывает в S значение FMath::Clamp<FReal>(-C / A, Min, Max)
751     Иначе
754       Объявляет — const FReal Denom = A * E - B * B;
755       Если (Denom != 0.0f)
757         Записывает в S значение FMath::Clamp<FReal>((B * F - C * E) / Denom, Min, Max)
759       Записывает в T значение (B * S + F) / E
762 Записывает в C1 значение P1 + S * D1
763 Записывает в C2 значение P2 + T * D2
```

<a id="sym-1413173"></a>

## Chaos::Utilities::__anonf1e015ef0111::DotWithoutFMA

Source/Runtime/Experimental/Chaos/Public/Chaos/Utilities.h, строка 770 · function

```
T Chaos::Utilities::__anonf1e015ef0111::DotWithoutFMA(const TVec3<T> & A,const TVec3<T> & B)
```

AST · строки 770–779

```
772 Объявляет — T X = A.X * B.X;
773 Объявляет — T Y = A.Y * B.Y;
774 Объявляет — T Z = A.Z * B.Z;
775 Ветка препроцессора — #if defined(_MSC_VER) && !defined(__clang__)
776   Вызывает _ReadWriteBarrier()
778 Возвращает X + Y + Z
```

<a id="sym-1413174"></a>

## Chaos::Utilities::ClosestTimeOnLineSegment

Source/Runtime/Experimental/Chaos/Public/Chaos/Utilities.h, строка 783 · function

```
T Chaos::Utilities::ClosestTimeOnLineSegment(const TVec3<T> & Point,const TVec3<T> & StartPoint,const TVec3<T> & EndPoint)
```

AST · строки 783–804

```
785 Объявляет — const TVec3<T> Segment = EndPoint - StartPoint;
786 Объявляет — const TVec3<T> VectToPoint = Point - StartPoint;
789 Объявляет — const T Dot1 = DotWithoutFMA<T>(VectToPoint, Segment);
790 Если (Dot1 <= T(0))
792   Возвращает T(0)
796 Объявляет — const T Dot2 = DotWithoutFMA<T>(Segment, Segment);
797 Если (Dot2 <= Dot1)
799   Возвращает T(1)
803 Возвращает Dot1 / Dot2
```

<a id="sym-1413175"></a>

## Chaos::Utilities::RaySphereIntersectionDistance

Source/Runtime/Experimental/Chaos/Public/Chaos/Utilities.h, строка 810 · function

```
T Chaos::Utilities::RaySphereIntersectionDistance(const TVec3<T> & RayStart,const TVec3<T> & RayDir,const TVec3<T> & SpherePos,const T SphereRadius)
```

AST · строки 810–823

```
812 Объявляет — const TVec3<T> EO = SpherePos - RayStart;
813 Объявляет — const T V = TVec3<T>::DotProduct(RayDir, EO);
814 Объявляет — const T Disc = SphereRadius * SphereRadius - (TVec3<T>::DotProduct(EO, EO) - V * V);
815 Если (Disc >= 0)
817   Возвращает (V - FMath::Sqrt(Disc))
819 Иначе
821   Возвращает TNumericLimits<T>::Max()
```

<a id="sym-1413176"></a>

## Chaos::Utilities::AsinEst1

Source/Runtime/Experimental/Chaos/Public/Chaos/Utilities.h, строка 830 · function

```
T Chaos::Utilities::AsinEst1(const T X)
```

AST · строки 830–833

```
832 Возвращает X /*+...*/
```

<a id="sym-1413177"></a>

## Chaos::Utilities::AsinEst3

Source/Runtime/Experimental/Chaos/Public/Chaos/Utilities.h, строка 841 · function

```
T Chaos::Utilities::AsinEst3(const T X)
```

AST · строки 841–847

```
843 Объявляет — constexpr T C0 = T(1.0);
844 Объявляет — constexpr T C1 = T(1.0 / 6.0);
845 Объявляет — const T X2 = X * X;
846 Возвращает X * (C0 + X2 * (C1 /*+...*/))
```

<a id="sym-1413178"></a>

## Chaos::Utilities::AsinEst5

Source/Runtime/Experimental/Chaos/Public/Chaos/Utilities.h, строка 854 · function

```
T Chaos::Utilities::AsinEst5(const T X)
```

AST · строки 854–862

```
856 Объявляет — constexpr T C0 = T(1.0);
857 Объявляет — constexpr T C1 = T(1.0 / 6.0);
858 Объявляет — constexpr T C2 = T(3.0 / 40.0);
859 Объявляет — const T X2 = X * X;
860 Возвращает X * (C0 + X2 * (C1 + X2 * (C2 /*+...*/)))
```

<a id="sym-1413179"></a>

## Chaos::Utilities::AsinEst7

Source/Runtime/Experimental/Chaos/Public/Chaos/Utilities.h, строка 869 · function

```
T Chaos::Utilities::AsinEst7(const T X)
```

AST · строки 869–877

```
871 Объявляет — constexpr T C0 = T(1.0);
872 Объявляет — constexpr T C1 = T(1.0 / 6.0);
873 Объявляет — constexpr T C2 = T(3.0 / 40.0);
874 Объявляет — constexpr T C3 = T(15.0 / 336.0);
875 Объявляет — const T X2 = X * X;
876 Возвращает X * (C0 + X2 * (C1 + X2 * (C2 + X2 * (C3 /*+...*/))))
```

<a id="sym-1413180"></a>

## Chaos::Utilities::AsinEst

Source/Runtime/Experimental/Chaos/Public/Chaos/Utilities.h, строка 883 · function

```
T Chaos::Utilities::AsinEst(const T X)
```

AST · строки 883–902

```
885 Операция — static_assert((Order == 1) || (Order == 3) || (Order == 5) || (Order == 7), "AsinEst: Only 1, 3, 5, or 7 is supported for the Order");
886 Если (Order == 1)
888   Возвращает AsinEst1(X)
890 Иначе
890   Если (Order == 3)
892     Возвращает AsinEst3(X)
894   Иначе
894     Если (Order == 5)
896       Возвращает AsinEst5(X)
898     Иначе
900       Возвращает AsinEst7(X)
```

<a id="sym-1413181"></a>

## Chaos::Utilities::AsinEstCrossover

Source/Runtime/Experimental/Chaos/Public/Chaos/Utilities.h, строка 908 · function

```
T Chaos::Utilities::AsinEstCrossover(const T X,const T Crossover=T (0.7))
```

AST · строки 908–918

```
910 Если (FMath::Abs(X) < Crossover)
912   Возвращает AsinEst<T, Order>(X)
914 Иначе
916   Возвращает FMath::Asin(X)
```

<a id="sym-1413182"></a>

## Chaos::Utilities::TetMeshFromGrid

Source/Runtime/Experimental/Chaos/Public/Chaos/Utilities.h, строка 924 · function

```
void Chaos::Utilities::TetMeshFromGrid(const TUniformGrid<T,3> & Grid,TArray<TV_INT4> & Mesh,TArray<TV> & X)
```

AST · строки 924–1010

```
926 Вызывает Mesh.SetNum(20 * Grid.GetNumCells() / 4)
927 Объявляет — int32* MeshPtr = &Mesh[0][0];
929 Объявляет — const int32 NumNodes = Grid.GetNumNodes();
930 Вызывает X.SetNum(NumNodes)
931 Цикл — for(int32 ii=0; ii < NumNodes; ii++)
933   Записывает в X[ii] значение Grid.Node(ii)
936 Объявляет — int32 Count = 0;
937 Цикл — for (int32 i = 0; i < Grid.Counts()[0]; i++)
939   Цикл — for (int32 j = 0; j < Grid.Counts()[1]; j++)
941     Цикл — for (int32 k = 0; k < Grid.Counts()[2]; k++)
943       Объявляет — int32 ijk000 = Grid.FlatIndex(TVector<int32, 3>(i, j, k), true);
944       Объявляет — int32 ijk010 = Grid.FlatIndex(TVector<int32, 3>(i, j + 1, k), true);
945       Объявляет — int32 ijk001 = Grid.FlatIndex(TVector<int32, 3>(i, j, k + 1), true);
946       Объявляет — int32 ijk011 = Grid.FlatIndex(TVector<int32, 3>(i, j + 1, k + 1), true);
947       Объявляет — int32 ijk100 = Grid.FlatIndex(TVector<int32, 3>(i + 1, j, k), true);
948       Объявляет — int32 ijk110 = Grid.FlatIndex(TVector<int32, 3>(i + 1, j + 1, k), true);
949       Объявляет — int32 ijk101 = Grid.FlatIndex(TVector<int32, 3>(i + 1, j, k + 1), true);
950       Объявляет — int32 ijk111 = Grid.FlatIndex(TVector<int32, 3>(i + 1, j + 1, k + 1), true);
951       Объявляет — int32 ijk_index = i + j + k;
952       Если (ijk_index % 2 == 0)
954         Записывает в MeshPtr[20 * Count] значение ijk010
955         Записывает в MeshPtr[20 * Count + 1] значение ijk000
956         Записывает в MeshPtr[20 * Count + 2] значение ijk110
957         Записывает в MeshPtr[20 * Count + 3] значение ijk011
959         Записывает в MeshPtr[20 * Count + 4] значение ijk111
960         Записывает в MeshPtr[20 * Count + 5] значение ijk110
961         Записывает в MeshPtr[20 * Count + 6] значение ijk101
962         Записывает в MeshPtr[20 * Count + 7] значение ijk011
964         Записывает в MeshPtr[20 * Count + 8] значение ijk100
965         Записывает в MeshPtr[20 * Count + 9] значение ijk101
966         Записывает в MeshPtr[20 * Count + 10] значение ijk110
967         Записывает в MeshPtr[20 * Count + 11] значение ijk000
969         Записывает в MeshPtr[20 * Count + 12] значение ijk001
970         Записывает в MeshPtr[20 * Count + 13] значение ijk000
971         Записывает в MeshPtr[20 * Count + 14] значение ijk011
972         Записывает в MeshPtr[20 * Count + 15] значение ijk101
974         Записывает в MeshPtr[20 * Count + 16] значение ijk110
975         Записывает в MeshPtr[20 * Count + 17] значение ijk011
976         Записывает в MeshPtr[20 * Count + 18] значение ijk000
977         Записывает в MeshPtr[20 * Count + 19] значение ijk101
979       Иначе
981         Записывает в MeshPtr[20 * Count] значение ijk000
982         Записывает в MeshPtr[20 * Count + 1] значение ijk100
983         Записывает в MeshPtr[20 * Count + 2] значение ijk010
984         Записывает в MeshPtr[20 * Count + 3] значение ijk001
986         Записывает в MeshPtr[20 * Count + 4] значение ijk011
987         Записывает в MeshPtr[20 * Count + 5] значение ijk010
988         Записывает в MeshPtr[20 * Count + 6] значение ijk111
989         Записывает в MeshPtr[20 * Count + 7] значение ijk001
991         Записывает в MeshPtr[20 * Count + 8] значение ijk100
992         Записывает в MeshPtr[20 * Count + 9] значение ijk111
993         Записывает в MeshPtr[20 * Count + 10] значение ijk010
994         Записывает в MeshPtr[20 * Count + 11] значение ijk001
996         Записывает в MeshPtr[20 * Count + 12] значение ijk101
997         Записывает в MeshPtr[20 * Count + 13] значение ijk111
998         Записывает в MeshPtr[20 * Count + 14] значение ijk100
999         Записывает в MeshPtr[20 * Count + 15] значение ijk001
1001         Записывает в MeshPtr[20 * Count + 16] значение ijk111
1002         Записывает в MeshPtr[20 * Count + 17] значение ijk010
1003         Записывает в MeshPtr[20 * Count + 18] значение ijk110
1004         Записывает в MeshPtr[20 * Count + 19] значение ijk100
1006       Операция — Count++
```

<a id="sym-1413183"></a>

## Chaos::Utilities::ComputeIncidentElements

Source/Runtime/Experimental/Chaos/Public/Chaos/Utilities.h, строка 1013 · function

```
TArray<TArray<int>> Chaos::Utilities::ComputeIncidentElements(const TArray<TVector<int32,d>> & Mesh,TArray<TArray<int32>> * LocalIndex=nullptr)
```

AST · строки 1013–1045

```
1015 Объявляет — int32 MaxIdx = 0;
1016 Цикл — for(int32 i=0; i < Mesh.Num(); i++)
1018   Цикл — for (int32 j = 0; j < d; j++)
1020     Объявляет — const int32 NodeIdx = Mesh[i][j];
1021     Записывает в MaxIdx значение MaxIdx > NodeIdx ? MaxIdx : NodeIdx
1025 Объявляет — TArray<TArray<int>> IncidentElements;
1026 Вызывает IncidentElements.SetNum(MaxIdx + 1)
1027 Если (LocalIndex)
1028   Вызывает LocalIndex->SetNum(MaxIdx + 1)
1030 Цикл — for (int32 i = 0; i < Mesh.Num(); i++)
1032   Цикл — for (int32 j = 0; j < d; j++)
1034     Объявляет — const int32 NodeIdx = Mesh[i][j];
1035     Если (NodeIdx >= 0)
1037       Вызывает IncidentElements[NodeIdx].Add(i)
1038       Если (LocalIndex)
1039         Вызывает (*LocalIndex)[NodeIdx].Add(j)
1044 Возвращает IncidentElements
```

<a id="sym-1413184"></a>

## Chaos::Utilities::DFS_iterative

Source/Runtime/Experimental/Chaos/Public/Chaos/Utilities.h, строка 1047 · function

```
void Chaos::Utilities::DFS_iterative(const TArray<TArray<int32>> & L,int32 v,TArray<bool> & visited,TArray<int32> & component)
```

AST · строки 1047–1062

```
1048 Объявляет — TArray<int32> Stack({ v });
1049 Вызывает Stack.Heapify()
1050 Цикл с условием — while (!Stack.IsEmpty())
1051   Вызывает Stack.HeapPop(v)
1052   Если (!visited[v])
1053     Записывает в visited[v] значение true
1054     Вызывает component.Emplace(v)
1055     Перебор — for (int32 i : L[v])
1056       Если (!visited[i])
1057         Вызывает Stack.HeapPush(i)
```

<a id="sym-1413185"></a>

## Chaos::Utilities::ConnectedComponentsDFSIterative

Source/Runtime/Experimental/Chaos/Public/Chaos/Utilities.h, строка 1064 · function

```
void Chaos::Utilities::ConnectedComponentsDFSIterative(const TArray<TArray<int32>> & L,TArray<TArray<int32>> & C)
```

AST · строки 1064–1076

```
1067 Объявляет — TArray<bool> Visited;
1068 Вызывает Visited.Init(false, L.Num())
1069 Цикл — for (int32 v = 0; v < L.Num(); ++v)
1070   Если (!Visited[v])
1071     Объявляет — TArray<int32> component;
1072     Вызывает DFS_iterative(L, v, Visited, component)
1073     Вызывает C.Emplace(component)
```

<a id="sym-1413186"></a>

## Chaos::Utilities::FindConnectedRegions

Source/Runtime/Experimental/Chaos/Public/Chaos/Utilities.h, строка 1078 · function

```
void Chaos::Utilities::FindConnectedRegions(const TArray<FIntVector4> & Elements,TArray<TArray<int32>> & ConnectedComponents)
```

AST · строки 1078–1131

```
1080 Объявляет — TArray<int32> AllEntries, ElementIndices, Ordering, Ranges;
1081 Объявляет — int32 count = 0;
1082 Вызывает AllEntries.Init(-1, Elements.Num() * 4)
1083 Вызывает ElementIndices.Init(-1, Elements.Num()*4)
1084 Вызывает Ordering.Init(-1, Elements.Num()*4)
1085 Вызывает Ranges.Init(-1, Elements.Num()*4 + 1)
1086 Цикл — for (int32 i = 0; i < Elements.Num(); i++)
1088   Цикл — for (int32 j = 0; j < 4; j++)
1090     Записывает в AllEntries[4 * i + j] значение Elements[i][j]
1091     Записывает в ElementIndices[4*i+j] значение i
1092     Записывает в Ordering[4*i+j] значение count
1093     Записывает в Ranges[4*i+j] значение count++
1096 Записывает в Ranges[Elements.Num() * 4] значение count
1098 Если (AllEntries.Num() == 0)
1099   Завершает вызов без значения
1101 Вызывает Ordering.Sort([&AllEntries](int32 a, int32 b) { return AllEntries[a] < AllEntries[b]; })
1102 Объявляет — TArray<int32> UniqueRanges({ 0 });
1104 Цикл — for (int32 i = 0; i < Ranges.Num() - 2; ++i)
1106   Если (AllEntries[Ordering[i]] != AllEntries[Ordering[i+1]])
1108     Вызывает UniqueRanges.Emplace(i + 1)
1112 Вызывает UniqueRanges.Emplace(count)
1114 Объявляет — TArray<TArray<int32>> AdjacencyList;
1115 Вызывает AdjacencyList.Init(TArray<int32>(), Elements.Num())
1116 Цикл — for (int32 r = 0; r < UniqueRanges.Num() - 1; r++)
1118   Если (UniqueRanges[r + 1] - UniqueRanges[r] > 1)
1120     Цикл — for (int32 i = UniqueRanges[r]; i < UniqueRanges[r + 1]; i++)
1122       Цикл — for (int32 j = i + 1; j < UniqueRanges[r + 1]; j++)
1124         Вызывает AdjacencyList[ElementIndices[Ordering[i]]].Emplace(ElementIndices[Ordering[j]])
1125         Вызывает AdjacencyList[ElementIndices[Ordering[j]]].Emplace(ElementIndices[Ordering[i]])
1130 Вызывает ConnectedComponentsDFSIterative(AdjacencyList, ConnectedComponents)
```

<a id="sym-1413187"></a>

## Chaos::Utilities::FindConnectedRegions::__anonf1e015ef0202

Source/Runtime/Experimental/Chaos/Public/Chaos/Utilities.h, строка 1101 · function

```
Chaos::Utilities::FindConnectedRegions::__anonf1e015ef0202(int32 a, int32 b)
```

Лямбда AST · строки 1101–1101

```
1101 Захват лямбды — [&AllEntries]
1101 Возвращает AllEntries[a] < AllEntries[b]
```

<a id="sym-1413188"></a>

## Chaos::Utilities::FindConnectedRegions

Source/Runtime/Experimental/Chaos/Public/Chaos/Utilities.h, строка 1133 · function

```
void Chaos::Utilities::FindConnectedRegions(const TArray<FIntVector3> & Elements,TArray<TArray<int32>> & ConnectedComponents)
```

AST · строки 1133–1186

```
1135 Объявляет — TArray<int32> AllEntries, ElementIndices, Ordering, Ranges;
1136 Объявляет — int32 count = 0;
1137 Вызывает AllEntries.Init(-1, Elements.Num() * 3)
1138 Вызывает ElementIndices.Init(-1, Elements.Num() * 3)
1139 Вызывает Ordering.Init(-1, Elements.Num() * 3)
1140 Вызывает Ranges.Init(-1, Elements.Num() * 3 + 1)
1141 Цикл — for (int32 i = 0; i < Elements.Num(); i++)
1143   Цикл — for (int32 j = 0; j < 3; j++)
1145     Записывает в AllEntries[3 * i + j] значение Elements[i][j]
1146     Записывает в ElementIndices[3 * i + j] значение i
1147     Записывает в Ordering[3 * i + j] значение count
1148     Записывает в Ranges[3 * i + j] значение count++
1151 Записывает в Ranges[Elements.Num() * 3] значение count
1153 Если (AllEntries.Num() == 0)
1154   Завершает вызов без значения
1156 Вызывает Ordering.Sort([&AllEntries](int32 a, int32 b) { return AllEntries[a] < AllEntries[b]; })
1157 Объявляет — TArray<int32> UniqueRanges({ 0 });
1159 Цикл — for (int32 i = 0; i < Ranges.Num() - 2; ++i)
1161   Если (AllEntries[Ordering[i]] != AllEntries[Ordering[i + 1]])
1163     Вызывает UniqueRanges.Emplace(i + 1)
1167 Вызывает UniqueRanges.Emplace(count)
1169 Объявляет — TArray<TArray<int32>> AdjacencyList;
1170 Вызывает AdjacencyList.Init(TArray<int32>(), Elements.Num())
1171 Цикл — for (int32 r = 0; r < UniqueRanges.Num() - 1; r++)
1173   Если (UniqueRanges[r + 1] - UniqueRanges[r] > 1)
1175     Цикл — for (int32 i = UniqueRanges[r]; i < UniqueRanges[r + 1]; i++)
1177       Цикл — for (int32 j = i + 1; j < UniqueRanges[r + 1]; j++)
1179         Вызывает AdjacencyList[ElementIndices[Ordering[i]]].Emplace(ElementIndices[Ordering[j]])
1180         Вызывает AdjacencyList[ElementIndices[Ordering[j]]].Emplace(ElementIndices[Ordering[i]])
1185 Вызывает ConnectedComponentsDFSIterative(AdjacencyList, ConnectedComponents)
```

<a id="sym-1413189"></a>

## Chaos::Utilities::FindConnectedRegions::__anonf1e015ef0302

Source/Runtime/Experimental/Chaos/Public/Chaos/Utilities.h, строка 1156 · function

```
Chaos::Utilities::FindConnectedRegions::__anonf1e015ef0302(int32 a, int32 b)
```

Лямбда AST · строки 1156–1156

```
1156 Захват лямбды — [&AllEntries]
1156 Возвращает AllEntries[a] < AllEntries[b]
```

<a id="sym-1413190"></a>

## Chaos::Utilities::ComputeBoundaryNodes

Source/Runtime/Experimental/Chaos/Public/Chaos/Utilities.h, строка 1188 · function

```
TArray<int32> Chaos::Utilities::ComputeBoundaryNodes(const TArray<TVec3<int32>> & TriangleMesh)
```

AST · строки 1188–1232

```
1190 Объявляет — TMap<TPair<int32, int32>, int32> FaceCountPerEdge;
1192 Объявляет — auto AddTriToFaceCountPerEdge = [&FaceCountPerEdge](const TVec3<int32> &Face) { auto AddEdge = [&FaceCountPerEdge](int32 A, int32 B) { FaceCountPerEdge.FindOrAdd(TPair<int32, int32>(FMath::Min(A, B), FMath::Max(A, B)))++; }; AddEdge(Face[0], Face[1]); AddEdge(Face[0], Face[2]); AddEdge(Face[1], Face[2]); };
1203 Объявляет — auto CandidateTriWouldMakeNonManifoldEdge = [&FaceCountPerEdge](int32 A, int32 B, int32 C) { auto GetCount = [&FaceCountPerEdge](int32 InnerA, int32 InnerB) { int32 *Count = FaceCountPerEdge.Find(TPair<int32, int32>(FMath::Min(InnerA, InnerB), FMath::Max(InnerA, InnerB))); return Count ? *Count : 0; }; return GetCount(A, B) > 1 || GetCount(B, C) > 1 || GetCount(C, A) > 1; };
1213 Перебор — for (const TVec3<int32> &Face : TriangleMesh)
1215   Вызывает AddTriToFaceCountPerEdge(Face)
1218 Объявляет — TArray<TPair<int32, int32>> AllEdges;
1219 Объявляет — TSet<int32> BoundaryVerts;
1220 Объявляет — int32 NumKeys = FaceCountPerEdge.GetKeys(AllEdges);
1222 Перебор — for (const TPair<int32, int32>& Edge: AllEdges)
1224   Если (FaceCountPerEdge[Edge] == 1)
1226     Вызывает BoundaryVerts.Emplace(Edge.Key)
1227     Вызывает BoundaryVerts.Emplace(Edge.Value)
1231 Возвращает BoundaryVerts.Array()
```

<a id="sym-1413191"></a>

## Chaos::Utilities::ComputeBoundaryNodes::__anonf1e015ef0402

Source/Runtime/Experimental/Chaos/Public/Chaos/Utilities.h, строка 1193 · function

```
Chaos::Utilities::ComputeBoundaryNodes::__anonf1e015ef0402(const TVec3<int32> &Face)
```

Лямбда AST · строки 1193–1201

```
1192 Захват лямбды — [&FaceCountPerEdge]
1194 Объявляет — auto AddEdge = [&FaceCountPerEdge](int32 A, int32 B) { FaceCountPerEdge.FindOrAdd(TPair<int32, int32>(FMath::Min(A, B), FMath::Max(A, B)))++; };
1198 Вызывает AddEdge(Face[0], Face[1])
1199 Вызывает AddEdge(Face[0], Face[2])
1200 Вызывает AddEdge(Face[1], Face[2])
```

<a id="sym-1413192"></a>

## Chaos::Utilities::ComputeBoundaryNodes::__anonf1e015ef0402::__anonf1e015ef0502

Source/Runtime/Experimental/Chaos/Public/Chaos/Utilities.h, строка 1195 · function

```
Chaos::Utilities::ComputeBoundaryNodes::__anonf1e015ef0402::__anonf1e015ef0502(int32 A, int32 B)
```

Лямбда AST · строки 1195–1197

```
1194 Захват лямбды — [&FaceCountPerEdge]
1196 Операция — FaceCountPerEdge.FindOrAdd(TPair<int32, int32>(FMath::Min(A, B), FMath::Max(A, B)))++
```

<a id="sym-1413193"></a>

## Chaos::Utilities::ComputeBoundaryNodes::__anonf1e015ef0602

Source/Runtime/Experimental/Chaos/Public/Chaos/Utilities.h, строка 1204 · function

```
Chaos::Utilities::ComputeBoundaryNodes::__anonf1e015ef0602(int32 A, int32 B, int32 C)
```

Лямбда AST · строки 1204–1211

```
1203 Захват лямбды — [&FaceCountPerEdge]
1205 Объявляет — auto GetCount = [&FaceCountPerEdge](int32 InnerA, int32 InnerB) { int32 *Count = FaceCountPerEdge.Find(TPair<int32, int32>(FMath::Min(InnerA, InnerB), FMath::Max(InnerA, InnerB))); return Count ? *Count : 0; };
1210 Возвращает GetCount(A, B) > 1 || GetCount(B, C) > 1 || GetCount(C, A) > 1
```

<a id="sym-1413194"></a>

## Chaos::Utilities::ComputeBoundaryNodes::__anonf1e015ef0602::__anonf1e015ef0702

Source/Runtime/Experimental/Chaos/Public/Chaos/Utilities.h, строка 1206 · function

```
Chaos::Utilities::ComputeBoundaryNodes::__anonf1e015ef0602::__anonf1e015ef0702(int32 InnerA, int32 InnerB)
```

Лямбда AST · строки 1206–1209

```
1205 Захват лямбды — [&FaceCountPerEdge]
1207 Объявляет — int32 *Count = FaceCountPerEdge.Find(TPair<int32, int32>(FMath::Min(InnerA, InnerB), FMath::Max(InnerA, InnerB)));
1208 Возвращает Count ? *Count : 0
```

<a id="sym-1413195"></a>

## Chaos::Utilities::ComputeIncidentElements

Source/Runtime/Experimental/Chaos/Public/Chaos/Utilities.h, строка 1234 · function

```
TArray<TArray<int32>> Chaos::Utilities::ComputeIncidentElements(const TArray<TArray<int32>> & Constraints,TArray<TArray<int32>> * LocalIndex=nullptr)
```

AST · строки 1234–1267

```
1236 Объявляет — int32 MaxIdx = 0;
1237 Цикл — for (int32 i = 0; i < Constraints.Num(); i++)
1239   Цикл — for (int32 j = 0; j < Constraints[i].Num(); j++)
1241     Объявляет — const int32 NodeIdx = Constraints[i][j];
1242     Записывает в MaxIdx значение MaxIdx > NodeIdx ? MaxIdx : NodeIdx
1246 Объявляет — TArray<TArray<int>> IncidentElements;
1247 Вызывает IncidentElements.SetNum(MaxIdx + 1)
1248 Если (LocalIndex)
1250   Вызывает LocalIndex->SetNum(MaxIdx + 1)
1252 Цикл — for (int32 i = 0; i < Constraints.Num(); i++)
1254   Цикл — for (int32 j = 0; j < Constraints[i].Num(); j++)
1256     Объявляет — const int32 NodeIdx = Constraints[i][j];
1257     Если (NodeIdx >= 0)
1259       Вызывает IncidentElements[NodeIdx].Add(i)
1260       Если (LocalIndex)
1261         Вызывает (*LocalIndex)[NodeIdx].Add(j)
1266 Возвращает IncidentElements
```

<a id="sym-1413196"></a>

## Chaos::Utilities::MergeIncidentElements

Source/Runtime/Experimental/Chaos/Public/Chaos/Utilities.h, строка 1269 · function

```
void Chaos::Utilities::MergeIncidentElements(const TArray<TArray<int32>> & ExtraIncidentElements,const TArray<TArray<int32>> & ExtraIncidentElementsLocal,TArray<TArray<int32>> & IncidentElements,TArray<TArray<int32>> & IncidentElementsLocal)
```

AST · строки 1269–1279

```
1271 Если (ensureMsgf(IncidentElements.Num() == ExtraIncidentElements.Num() && IncidentElementsLocal.Num() == ExtraIncidentElementsLocal.Num(), TEXT("Input incident elements are of different size")))
1273   Цикл — for (int32 i = 0; i < IncidentElements.Num(); i++)
1275     Обновляет IncidentElements[i] операцией += с ExtraIncidentElements[i]
1276     Обновляет IncidentElementsLocal[i] операцией += с ExtraIncidentElementsLocal[i]
```

<a id="sym-1413197"></a>

## Chaos::Utilities::SortFIntVector3

Source/Runtime/Experimental/Chaos/Public/Chaos/Utilities.h, строка 1281 · function

```
FIntVector3 Chaos::Utilities::SortFIntVector3(FIntVector3 & V)
```

AST · строки 1281–1303

```
1283 Если (V[1] < V[0])
1285   Объявляет — int32 V0 = V[0];
1286   Записывает в V[0] значение V[1]
1287   Записывает в V[1] значение V0
1289 Если (V[2] < V[0])
1291   Объявляет — int32 V2 = V[2];
1292   Записывает в V[2] значение V[1]
1293   Записывает в V[1] значение V[0]
1294   Записывает в V[0] значение V2
1296 Иначе
1296   Если (V[2] < V[1])
1298     Объявляет — int32 V1 = V[1];
1299     Записывает в V[1] значение V[2]
1300     Записывает в V[2] значение V1
1302 Возвращает V
```

<a id="sym-1413198"></a>

## Chaos::Utilities::TetFace

Source/Runtime/Experimental/Chaos/Public/Chaos/Utilities.h, строка 1307 · function

```
FIntVector3 Chaos::Utilities::TetFace(int32 f)
```

AST · строки 1307–1320

```
1308 Выбор ветви — switch (f)
1309   Ветка 0
1310     Возвращает { 1, 2, 3 }
1311   Ветка 1
1312     Возвращает { 0, 3, 2 }
1313   Ветка 2
1314     Возвращает { 0, 1, 3 }
1315   Ветка 3
1316     Возвращает { 0, 2, 1 }
1317   Ветка default
1318     Возвращает { -1, -1, -1 }
```

<a id="sym-1413199"></a>

## Chaos::Utilities::ComputeMeshFacePairs

Source/Runtime/Experimental/Chaos/Public/Chaos/Utilities.h, строка 1323 · function

```
TArray<FIntVector2> Chaos::Utilities::ComputeMeshFacePairs(const TArray<FIntVector4> & Mesh,Func1 GreaterThan,Func2 Equal)
```

AST · строки 1323–1355

```
1324 Объявляет — int32 NumFacesPerElement = 4;
1325 Объявляет — int32 face_number = Mesh.Num() * NumFacesPerElement;
1326 Объявляет — TArray<int32> AllFaces, ranges;
1327 Вызывает AllFaces.SetNum(face_number)
1328 Цикл — for (int32 f = 0; f < face_number; f++)
1329   Записывает в AllFaces[f] значение f
1332 Вызывает AllFaces.Sort([&GreaterThan, &Mesh](int32 face_a, int32 face_b) { return GreaterThan(Mesh, face_a, face_b); })
1333 Объявляет — TArray<FIntVector2> CommonFacePairs;
1334 Объявляет — int32 f1 = 0, f2 = 1;
1335 Цикл с условием — while (f2 < AllFaces.Num())
1337   Если (Equal(Mesh, AllFaces[f1], AllFaces[f2]))
1339     Вызывает CommonFacePairs.Add(FIntVector2(AllFaces[f1], AllFaces[f2]))
1340     Обновляет f1 операцией += с 2
1341     Обновляет f2 операцией += с 2
1343   Иначе
1345     Вызывает CommonFacePairs.Add(FIntVector2(AllFaces[f1], -1))
1346     Обновляет f1 операцией += с 1
1347     Обновляет f2 операцией += с 1
1350 Если (f1 < AllFaces.Num())
1352   Вызывает CommonFacePairs.Add(FIntVector2(AllFaces[f1], -1))
1354 Возвращает CommonFacePairs
```

<a id="sym-1413200"></a>

## Chaos::Utilities::ComputeMeshFacePairs::__anonf1e015ef0802

Source/Runtime/Experimental/Chaos/Public/Chaos/Utilities.h, строка 1332 · function

```
Chaos::Utilities::ComputeMeshFacePairs::__anonf1e015ef0802(int32 face_a, int32 face_b)
```

Лямбда AST · строки 1332–1332

```
1332 Захват лямбды — [&GreaterThan, &Mesh]
1332 Возвращает GreaterThan(Mesh, face_a, face_b)
```

<a id="sym-1413201"></a>

## Chaos::Utilities::ComputeTetMeshFacePairs

Source/Runtime/Experimental/Chaos/Public/Chaos/Utilities.h, строка 1358 · function

```
TArray<FIntVector2> Chaos::Utilities::ComputeTetMeshFacePairs(const TArray<FIntVector4> & TetMesh)
```

AST · строки 1358–1400

```
1359 Объявляет — auto FaceGreaterThan = [](FIntVector3& i1, FIntVector3& i2) { SortFIntVector3(i1); SortFIntVector3(i2); if (i1[0] > i2[0]) return true; else if (i1[0] == i2[0] && i1[1] > i2[1]) return true; return (i1[0] == i2[0] && i1[1] == i2[1] && i1[2] > i2[2]); };
1369 Объявляет — auto FaceEqual = [](FIntVector3& i1, FIntVector3& i2) { SortFIntVector3(i1); SortFIntVector3(i2); return i1 == i2; };
1375 Объявляет — auto GreaterThan = [&FaceGreaterThan](const TArray<FIntVector4>& Mesh, int32 e1, int32 e2) { int32 Local1 = e1 % 4; int32 Element1 = e1 / 4; FIntVector3 LocalFace1 = TetFace(Local1); FIntVector3 Edge1 = FIntVector3(Mesh[Element1][LocalFace1[0]], Mesh[Element1][LocalFace1[1]], Mesh[Element1][LocalFace1[2]]); int32 Local2 = e2 % 4; int32 Element2 = e2 / 4; FIntVector3 LocalFace2 = TetFace(Local2); FIntVector3 Edge2 = FIntVector3(Mesh[Element2][LocalFace2[0]], Mesh[Element2][LocalFace2[1]], Mesh[Element2][LocalFace2[2]]); return FaceGreaterThan(Edge1, Edge2); };
1387 Объявляет — auto Equal = [&FaceEqual](const TArray<FIntVector4>& Mesh, int32 e1, int32 e2) { int32 Local1 = e1 % 4; int32 Element1 = e1 / 4; FIntVector3 LocalFace1 = TetFace(Local1); FIntVector3 Edge1 = FIntVector3(Mesh[Element1][LocalFace1[0]], Mesh[Element1][LocalFace1[1]], Mesh[Element1][LocalFace1[2]]); int32 Local2 = e2 % 4; int32 Element2 = e2 / 4; FIntVector3 LocalFace2 = TetFace(Local2); FIntVector3 Edge2 = FIntVector3(Mesh[Element2][LocalFace2[0]], Mesh[Element2][LocalFace2[1]], Mesh[Element2][LocalFace2[2]]); return FaceEqual(Edge1, Edge2); };
1399 Возвращает ComputeMeshFacePairs(TetMesh, GreaterThan, Equal)
```

<a id="sym-1413202"></a>

## Chaos::Utilities::ComputeTetMeshFacePairs::__anonf1e015ef0902

Source/Runtime/Experimental/Chaos/Public/Chaos/Utilities.h, строка 1360 · function

```
Chaos::Utilities::ComputeTetMeshFacePairs::__anonf1e015ef0902(FIntVector3& i1, FIntVector3& i2)
```

Лямбда AST · строки 1360–1368

```
1359 Захват лямбды — []
1361 Вызывает SortFIntVector3(i1)
1362 Вызывает SortFIntVector3(i2)
1363 Если (i1[0] > i2[0])
1364   Возвращает true
1365 Иначе
1365   Если (i1[0] == i2[0] && i1[1] > i2[1])
1366     Возвращает true
1367 Возвращает (i1[0] == i2[0] && i1[1] == i2[1] && i1[2] > i2[2])
```

<a id="sym-1413203"></a>

## Chaos::Utilities::ComputeTetMeshFacePairs::__anonf1e015ef0a02

Source/Runtime/Experimental/Chaos/Public/Chaos/Utilities.h, строка 1370 · function

```
Chaos::Utilities::ComputeTetMeshFacePairs::__anonf1e015ef0a02(FIntVector3& i1, FIntVector3& i2)
```

Лямбда AST · строки 1370–1374

```
1369 Захват лямбды — []
1371 Вызывает SortFIntVector3(i1)
1372 Вызывает SortFIntVector3(i2)
1373 Возвращает i1 == i2
```

<a id="sym-1413204"></a>

## Chaos::Utilities::ComputeTetMeshFacePairs::__anonf1e015ef0b02

Source/Runtime/Experimental/Chaos/Public/Chaos/Utilities.h, строка 1376 · function

```
Chaos::Utilities::ComputeTetMeshFacePairs::__anonf1e015ef0b02(const TArray<FIntVector4>& Mesh, int32 e1, int32 e2)
```

Лямбда AST · строки 1376–1386

```
1375 Захват лямбды — [&FaceGreaterThan]
1377 Объявляет — int32 Local1 = e1 % 4;
1378 Объявляет — int32 Element1 = e1 / 4;
1379 Объявляет — FIntVector3 LocalFace1 = TetFace(Local1);
1380 Объявляет — FIntVector3 Edge1 = FIntVector3(Mesh[Element1][LocalFace1[0]], Mesh[Element1][LocalFace1[1]], Mesh[Element1][LocalFace1[2]]);
1381 Объявляет — int32 Local2 = e2 % 4;
1382 Объявляет — int32 Element2 = e2 / 4;
1383 Объявляет — FIntVector3 LocalFace2 = TetFace(Local2);
1384 Объявляет — FIntVector3 Edge2 = FIntVector3(Mesh[Element2][LocalFace2[0]], Mesh[Element2][LocalFace2[1]], Mesh[Element2][LocalFace2[2]]);
1385 Возвращает FaceGreaterThan(Edge1, Edge2)
```

<a id="sym-1413205"></a>

## Chaos::Utilities::ComputeTetMeshFacePairs::__anonf1e015ef0c02

Source/Runtime/Experimental/Chaos/Public/Chaos/Utilities.h, строка 1388 · function

```
Chaos::Utilities::ComputeTetMeshFacePairs::__anonf1e015ef0c02(const TArray<FIntVector4>& Mesh, int32 e1, int32 e2)
```

Лямбда AST · строки 1388–1398

```
1387 Захват лямбды — [&FaceEqual]
1389 Объявляет — int32 Local1 = e1 % 4;
1390 Объявляет — int32 Element1 = e1 / 4;
1391 Объявляет — FIntVector3 LocalFace1 = TetFace(Local1);
1392 Объявляет — FIntVector3 Edge1 = FIntVector3(Mesh[Element1][LocalFace1[0]], Mesh[Element1][LocalFace1[1]], Mesh[Element1][LocalFace1[2]]);
1393 Объявляет — int32 Local2 = e2 % 4;
1394 Объявляет — int32 Element2 = e2 / 4;
1395 Объявляет — FIntVector3 LocalFace2 = TetFace(Local2);
1396 Объявляет — FIntVector3 Edge2 = FIntVector3(Mesh[Element2][LocalFace2[0]], Mesh[Element2][LocalFace2[1]], Mesh[Element2][LocalFace2[2]]);
1397 Возвращает FaceEqual(Edge1, Edge2)
```

<a id="sym-1413206"></a>

## Chaos::Utilities::RandomPointsInTet

Source/Runtime/Experimental/Chaos/Public/Chaos/Utilities.h, строка 1403 · function

```
TArray<TArray<FVector3f>> Chaos::Utilities::RandomPointsInTet(const TArray<FVector3f> & x,const TArray<FIntVector4> & TetMesh,const TArray<int32> & SampleElements,int32 NumRandomPointsPerElement=1)
```

AST · строки 1403–1426

```
1404 Вызывает srand(1)
1405 Объявляет — TArray<TArray<FVector3f>> SampledPoints;
1406 Вызывает SampledPoints.SetNum(SampleElements.Num())
1407 Цикл — for (int32 ElemIdx = 0; ElemIdx < SampleElements.Num(); ++ElemIdx)
1409   Объявляет — int32 e = SampleElements[ElemIdx];
1410   Цикл — for (int32 i = 0; i < NumRandomPointsPerElement; ++i)
1411     Объявляет — FVector4f Weights(0);
1412     Объявляет — FVector3f Point(0);
1413     Объявляет — float TotalWeight = 0;
1414     Цикл — for (int32 j = 0; j < 4; ++j)
1415       Записывает в Weights[j] значение float(rand()) / float(RAND_MAX)
1416       Обновляет TotalWeight операцией += с Weights[j]
1418     Цикл — for (int32 j = 0; j < 4; ++j)
1419       Обновляет Weights[j] операцией /= с TotalWeight
1420       Обновляет Point операцией += с Weights[j] * x[TetMesh[e][j]]
1422     Вызывает SampledPoints[ElemIdx].Add(Point)
1425 Возвращает SampledPoints
```

<a id="sym-1413207"></a>

## Chaos::Softs::FVelocityAndPressureField::IsEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/VelocityField.h, строка 27 · function

```
bool Chaos::Softs::FVelocityAndPressureField::IsEnabled(const FCollectionPropertyConstFacade & PropertyCollection)
```

AST · строки 27–33

```
29 Возвращает IsDragEnabled(PropertyCollection, false) || IsLiftEnabled(PropertyCollection, false) || IsPressureEnabled(PropertyCollection, false)
```

<a id="sym-1413208"></a>

## Chaos::Softs::FVelocityAndPressureField::FVelocityAndPressureField

Source/Runtime/Experimental/Chaos/Public/Chaos/VelocityField.h, строка 35 · function

```
Chaos::Softs::FVelocityAndPressureField::FVelocityAndPressureField(const FCollectionPropertyConstFacade & PropertyCollection)
```

AST · строки 35–56

```
36 Инициализирует — : Offset(INDEX_NONE) , NumParticles(0) , Lift(GetWeightedFloatLift(PropertyCollection, (FSolverReal)0.).ClampAxes(MinCoefficient, MaxCoefficient)) , OuterLift(GetWeightedFloatOuterLift(PropertyCollection, FSolverVec2(Lift.GetLow(), Lift.GetHigh())).ClampAxes(MinCoefficient, MaxCoefficient)) , Drag(GetWeightedFloatDrag(PropertyCollection, (FSolverReal)0.).ClampAxes(MinCoefficient, MaxCoefficient)) , OuterDrag(GetWeightedFloatOuterDrag(PropertyCollection, FSolverVec2(Drag.GetLow(), Drag.GetHigh())).ClampAxes(MinCoefficient, MaxCoefficient)) , Pressure(GetWeightedFloatPressure(PropertyCollection, (FSolverReal)0.)) , Rho(FMath::Max(GetFluidDensity(PropertyCollection, (FSolverReal)0.), (FSolverReal)0.)) , QuarterRho(Rho * (FSolverReal)0.25f) , TurbulenceRatio(FMath::Clamp(GetTurbulenceRatio(PropertyCollection, DefaultTurbulenceRatio), 0.f, 1.f)) , DragIndex(PropertyCollection) , OuterDragIndex(PropertyCollection) , LiftIndex(PropertyCollection) , OuterLiftIndex(PropertyCollection) , FluidDensityIndex(PropertyCollection) , PressureIndex(PropertyCollection) , TurbulenceRatioIndex(PropertyCollection) , WindVelocityIndex(PropertyCollection) , WindVelocitySpaceIndex(PropertyCollection)
55 Пустое тело функции.
```

<a id="sym-1413209"></a>

## Chaos::Softs::FVelocityAndPressureField::FVelocityAndPressureField

Source/Runtime/Experimental/Chaos/Public/Chaos/VelocityField.h, строка 58 · function

```
Chaos::Softs::FVelocityAndPressureField::FVelocityAndPressureField(const FSolverParticlesRange & Particles,const FTriangleMesh * TriangleMesh,const FCollectionPropertyConstFacade & PropertyCollection,const TMap<FString,TConstArrayView<FRealSingle>> & Weightmaps,FSolverReal WorldScale)
```

AST · строки 58–85

```
64 Инициализирует — : Lift(GetWeightedFloatLift(PropertyCollection, (FSolverReal)0.).ClampAxes(MinCoefficient, MaxCoefficient)) , OuterLift(GetWeightedFloatOuterLift(PropertyCollection, FSolverVec2(Lift.GetLow(), Lift.GetHigh())).ClampAxes(MinCoefficient, MaxCoefficient)) , Drag(GetWeightedFloatDrag(PropertyCollection, (FSolverReal)0.).ClampAxes(MinCoefficient, MaxCoefficient)) , OuterDrag(GetWeightedFloatOuterDrag(PropertyCollection, FSolverVec2(Drag.GetLow(), Drag.GetHigh())).ClampAxes(MinCoefficient, MaxCoefficient)) , Pressure(GetWeightedFloatPressure(PropertyCollection, (FSolverReal)0.)/WorldScale) , Rho(FMath::Max(GetFluidDensity(PropertyCollection, (FSolverReal)0.)/FMath::Cube(WorldScale), (FSolverReal)0.)) , QuarterRho(Rho* (FSolverReal)0.25f) , TurbulenceRatio(FMath::Clamp(GetTurbulenceRatio(PropertyCollection, DefaultTurbulenceRatio), 0.f, 1.f)) , DragIndex(PropertyCollection) , OuterDragIndex(PropertyCollection) , LiftIndex(PropertyCollection) , OuterLiftIndex(PropertyCollection) , FluidDensityIndex(PropertyCollection) , PressureIndex(PropertyCollection) , TurbulenceRatioIndex(PropertyCollection) , WindVelocityIndex(PropertyCollection) , WindVelocitySpaceIndex(PropertyCollection)
82 Вызывает SetGeometry(Particles, TriangleMesh)
83 Вызывает SetMultipliers(PropertyCollection, Weightmaps)
84 Вызывает InitColor(Particles)
```

<a id="sym-1413210"></a>

## Chaos::Softs::FVelocityAndPressureField::FVelocityAndPressureField

Source/Runtime/Experimental/Chaos/Public/Chaos/VelocityField.h, строка 88 · function

```
Chaos::Softs::FVelocityAndPressureField::FVelocityAndPressureField()
```

AST · строки 88–109

```
89 Инициализирует — : Offset(INDEX_NONE) , NumParticles(0) , Lift(FSolverVec2(0.)) , OuterLift(FSolverVec2(0.)) , Drag(FSolverVec2(0.)) , OuterDrag(FSolverVec2(0.)) , Pressure(FSolverVec2(0.)) , Rho((FSolverReal)0.) , QuarterRho(Rho* (FSolverReal)0.25f) , TurbulenceRatio(DefaultTurbulenceRatio) , DragIndex(ForceInit) , OuterDragIndex(ForceInit) , LiftIndex(ForceInit) , OuterLiftIndex(ForceInit) , FluidDensityIndex(ForceInit) , PressureIndex(ForceInit) , TurbulenceRatioIndex(ForceInit) , WindVelocityIndex(ForceInit) , WindVelocitySpaceIndex(ForceInit)
108 Пустое тело функции.
```

<a id="sym-1413211"></a>

## Chaos::Softs::FVelocityAndPressureField::~FVelocityAndPressureField

Source/Runtime/Experimental/Chaos/Public/Chaos/VelocityField.h, строка 111 · prototype

```
Chaos::Softs::FVelocityAndPressureField::~FVelocityAndPressureField()
```

Явное объявление · строки 111–111

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1413212"></a>

## Chaos::Softs::FVelocityAndPressureField::UpdateForces

Source/Runtime/Experimental/Chaos/Public/Chaos/VelocityField.h, строка 113 · prototype

```
void Chaos::Softs::FVelocityAndPressureField::UpdateForces(const FSolverParticles & InParticles,const FSolverReal)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398902)

<a id="sym-1413213"></a>

## Chaos::Softs::FVelocityAndPressureField::Apply

Source/Runtime/Experimental/Chaos/Public/Chaos/VelocityField.h, строка 115 · function

```
void Chaos::Softs::FVelocityAndPressureField::Apply(FSolverParticles & InParticles,const FSolverReal Dt,const int32 Index) const
```

AST · строки 115–124

```
117 Вызывает checkSlow(Index >= Offset && Index < Offset + NumParticles)
119 Объявляет — const TArray<int32>& ElementIndices = PointToTriangleMap[Index];
120 Перебор — for (const int32 ElementIndex : ElementIndices)
122   Обновляет InParticles.Acceleration(Index) операцией += с InParticles.InvM(Index) * Forces[ElementIndex]
```

<a id="sym-1413214"></a>

## Chaos::Softs::FVelocityAndPressureField::Apply

Source/Runtime/Experimental/Chaos/Public/Chaos/VelocityField.h, строка 126 · prototype

```
void Chaos::Softs::FVelocityAndPressureField::Apply(FSolverParticlesRange & InParticles,const FSolverReal Dt) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398903)

<a id="sym-1413215"></a>

## Chaos::Softs::FVelocityAndPressureField::SetProperties

Source/Runtime/Experimental/Chaos/Public/Chaos/VelocityField.h, строка 129 · prototype

```
void Chaos::Softs::FVelocityAndPressureField::SetProperties(const FCollectionPropertyConstFacade & PropertyCollection,const TMap<FString,TConstArrayView<FRealSingle>> & Weightmaps,FSolverReal WorldScale,bool bEnableAerodynamics)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398890)

Комментарий исходника

```
This version will not load WindVelocity from the config. Call SetVelocity to set it explicitly.
```

<a id="sym-1413216"></a>

## Chaos::Softs::FVelocityAndPressureField::SetPropertiesAndWind

Source/Runtime/Experimental/Chaos/Public/Chaos/VelocityField.h, строка 137 · prototype

```
void Chaos::Softs::FVelocityAndPressureField::SetPropertiesAndWind(const FCollectionPropertyConstFacade & PropertyCollection,const TMap<FString,TConstArrayView<FRealSingle>> & Weightmaps,FSolverReal WorldScale,bool bEnableAerodynamics,const FSolverVec3 & SolverWind,const FRotation3 & LocalSpaceRotation=FRotation3::Identity,const FRotation3 & ReferenceSpaceRotation=FRotation3::Identity)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398891)

Комментарий исходника

```
This version will load WindVelocity from the config
Provide LocalSpaceRotation and/or ReferenceSpaceRotation to convert WindVelocity to solver space based on WindVelocitySpace
```

<a id="sym-1413217"></a>

## Chaos::Softs::FVelocityAndPressureField::SetProperties

Source/Runtime/Experimental/Chaos/Public/Chaos/VelocityField.h, строка 146 · prototype

```
void Chaos::Softs::FVelocityAndPressureField::SetProperties(const FSolverVec2 & Drag,const FSolverVec2 & OuterDrag,const FSolverVec2 & Lift,const FSolverVec2 & OuterLift,const FSolverReal FluidDensity,const FSolverVec2 & Pressure=FSolverVec2::ZeroVector,FSolverReal WorldScale=1.f)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398892)

<a id="sym-1413218"></a>

## Chaos::Softs::FVelocityAndPressureField::IsActive

Source/Runtime/Experimental/Chaos/Public/Chaos/VelocityField.h, строка 155 · function

```
bool Chaos::Softs::FVelocityAndPressureField::IsActive() const
```

AST · строки 155–163

```
157 Возвращает Pressure.GetLow() != (FSolverReal)0. || Pressure.GetHigh() != (FSolverReal)0. || (AreAerodynamicsEnabled() && ( Drag.GetLow() > (FSolverReal)0. || Drag.GetOffsetRange()[1] != (FSolverReal)0. || // Note: range can be a negative value (although not when Lift or Drag base is zero) OuterDrag.GetLow() > (FSolverReal)0. || OuterDrag.GetOffsetRange()[1] != (FSolverReal)0. || Lift.GetLow() > (FSolverReal)0. || Lift.GetOffsetRange()[1] != (FSolverReal)0. || OuterLift.GetLow() > (FSolverReal)0. || OuterLift.GetOffsetRange()[1] != (FSolverReal)0.))
```

<a id="sym-1413219"></a>

## Chaos::Softs::FVelocityAndPressureField::SetGeometry

Source/Runtime/Experimental/Chaos/Public/Chaos/VelocityField.h, строка 165 · prototype

```
void Chaos::Softs::FVelocityAndPressureField::SetGeometry(const FTriangleMesh * TriangleMesh,const FCollectionPropertyConstFacade & PropertyCollection,const TMap<FString,TConstArrayView<FRealSingle>> & Weightmaps,FSolverReal WorldScale)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398893)

<a id="sym-1413220"></a>

## Chaos::Softs::FVelocityAndPressureField::SetGeometry

Source/Runtime/Experimental/Chaos/Public/Chaos/VelocityField.h, строка 171 · prototype

```
void Chaos::Softs::FVelocityAndPressureField::SetGeometry(const FTriangleMesh * TriangleMesh,const TConstArrayView<FRealSingle> & DragMultipliers,const TConstArrayView<FRealSingle> & OuterDragMultipliers,const TConstArrayView<FRealSingle> & LiftMultipliers,const TConstArrayView<FRealSingle> & OuterLiftMultipliers,const TConstArrayView<FRealSingle> & PressureMultipliers)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398894)

<a id="sym-1413221"></a>

## Chaos::Softs::FVelocityAndPressureField::SetGeometry

Source/Runtime/Experimental/Chaos/Public/Chaos/VelocityField.h, строка 180 · function

```
void Chaos::Softs::FVelocityAndPressureField::SetGeometry(const FTriangleMesh * TriangleMesh,const TConstArrayView<FRealSingle> & DragMultipliers,const TConstArrayView<FRealSingle> & LiftMultipliers,const TConstArrayView<FRealSingle> & PressureMultipliers=TConstArrayView<FRealSingle> ())
```

Передаёт управление SetGeometry с аргументами TriangleMesh, DragMultipliers, DragMultipliers, LiftMultipliers, LiftMultipliers, PressureMultipliers. Сам вызов записан как отдельная инструкция.

AST · строки 180–187

```
186 Вызывает SetGeometry(TriangleMesh, DragMultipliers, DragMultipliers, LiftMultipliers, LiftMultipliers, PressureMultipliers)
```

<a id="sym-1413222"></a>

## Chaos::Softs::FVelocityAndPressureField::SetVelocity

Source/Runtime/Experimental/Chaos/Public/Chaos/VelocityField.h, строка 189 · function

```
void Chaos::Softs::FVelocityAndPressureField::SetVelocity(const FSolverVec3 & InVelocity)
```

Выполняет присваивание Velocity из InVelocity. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 189–189

```
189 Записывает в Velocity значение InVelocity
```

<a id="sym-1413223"></a>

## Chaos::Softs::FVelocityAndPressureField::GetVelocity

Source/Runtime/Experimental/Chaos/Public/Chaos/VelocityField.h, строка 191 · function

```
const FSolverVec3 & Chaos::Softs::FVelocityAndPressureField::GetVelocity() const
```

Границы Ctags · строки 191–191

```
191 Возвращает Velocity
```

<a id="sym-1413224"></a>

## Chaos::Softs::FVelocityAndPressureField::GetElements

Source/Runtime/Experimental/Chaos/Public/Chaos/VelocityField.h, строка 193 · function

```
TConstArrayView<TVector<int32,3>> Chaos::Softs::FVelocityAndPressureField::GetElements() const
```

AST · строки 193–193

```
193 Возвращает TConstArrayView<TVector<int32, 3>>(Elements)
```

<a id="sym-1413225"></a>

## Chaos::Softs::FVelocityAndPressureField::GetForces

Source/Runtime/Experimental/Chaos/Public/Chaos/VelocityField.h, строка 194 · function

```
TConstArrayView<FSolverVec3> Chaos::Softs::FVelocityAndPressureField::GetForces() const
```

AST · строки 194–194

```
194 Возвращает TConstArrayView<FSolverVec3>(Forces)
```

<a id="sym-1413226"></a>

## Chaos::Softs::FVelocityAndPressureField::CalculateForce

Source/Runtime/Experimental/Chaos/Public/Chaos/VelocityField.h, строка 197 · prototype

```
FSolverVec3 Chaos::Softs::FVelocityAndPressureField::CalculateForce(const TConstArrayView<FSolverVec3> & Xs,const TConstArrayView<FSolverVec3> & Vs,int32 ElementIndex) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398901)

Комментарий исходника

```
This method is currently used for debug drawing.
```

<a id="sym-1413227"></a>

## Chaos::Softs::FVelocityAndPressureField::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/VelocityField.h, строка 199 · prototype

```
Chaos::Softs::FVelocityAndPressureField::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME(Drag,float)
```

[Одноимённые определения макроса](macros.md#macro-1908)

<a id="sym-1413228"></a>

## Chaos::Softs::FVelocityAndPressureField::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/VelocityField.h, строка 200 · prototype

```
Chaos::Softs::FVelocityAndPressureField::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME(OuterDrag,float)
```

[Одноимённые определения макроса](macros.md#macro-1908)

<a id="sym-1413229"></a>

## Chaos::Softs::FVelocityAndPressureField::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/VelocityField.h, строка 201 · prototype

```
Chaos::Softs::FVelocityAndPressureField::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME(Lift,float)
```

[Одноимённые определения макроса](macros.md#macro-1908)

<a id="sym-1413230"></a>

## Chaos::Softs::FVelocityAndPressureField::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/VelocityField.h, строка 202 · prototype

```
Chaos::Softs::FVelocityAndPressureField::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME(OuterLift,float)
```

[Одноимённые определения макроса](macros.md#macro-1908)

<a id="sym-1413231"></a>

## Chaos::Softs::FVelocityAndPressureField::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/VelocityField.h, строка 203 · prototype

```
Chaos::Softs::FVelocityAndPressureField::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME(FluidDensity,float)
```

[Одноимённые определения макроса](macros.md#macro-1908)

<a id="sym-1413232"></a>

## Chaos::Softs::FVelocityAndPressureField::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/VelocityField.h, строка 204 · prototype

```
Chaos::Softs::FVelocityAndPressureField::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME(Pressure,float)
```

[Одноимённые определения макроса](macros.md#macro-1908)

<a id="sym-1413233"></a>

## Chaos::Softs::FVelocityAndPressureField::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/VelocityField.h, строка 205 · prototype

```
Chaos::Softs::FVelocityAndPressureField::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME(TurbulenceRatio,float)
```

[Одноимённые определения макроса](macros.md#macro-1908)

<a id="sym-1413234"></a>

## Chaos::Softs::FVelocityAndPressureField::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/VelocityField.h, строка 206 · prototype

```
Chaos::Softs::FVelocityAndPressureField::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME(WindVelocity,FVector3f)
```

[Одноимённые определения макроса](macros.md#macro-1908)

<a id="sym-1413235"></a>

## Chaos::Softs::FVelocityAndPressureField::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/VelocityField.h, строка 207 · prototype

```
Chaos::Softs::FVelocityAndPressureField::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME(WindVelocitySpace,int32)
```

[Одноимённые определения макроса](macros.md#macro-1908)

<a id="sym-1413236"></a>

## Chaos::Softs::FVelocityAndPressureField::AreAerodynamicsEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/VelocityField.h, строка 210 · function

```
bool Chaos::Softs::FVelocityAndPressureField::AreAerodynamicsEnabled() const
```

AST · строки 210–210

```
210 Возвращает QuarterRho > (FSolverReal)0.
```

<a id="sym-1413237"></a>

## Chaos::Softs::FVelocityAndPressureField::InitColor

Source/Runtime/Experimental/Chaos/Public/Chaos/VelocityField.h, строка 212 · prototype

```
void Chaos::Softs::FVelocityAndPressureField::InitColor(const FSolverParticlesRange & InParticles)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398895)

<a id="sym-1413238"></a>

## Chaos::Softs::FVelocityAndPressureField::ResetColor

Source/Runtime/Experimental/Chaos/Public/Chaos/VelocityField.h, строка 213 · prototype

```
void Chaos::Softs::FVelocityAndPressureField::ResetColor()
```

[Разбор связанной реализации](symbols-1399.md#sym-1398896)

<a id="sym-1413239"></a>

## Chaos::Softs::FVelocityAndPressureField::SetGeometry

Source/Runtime/Experimental/Chaos/Public/Chaos/VelocityField.h, строка 215 · prototype

```
void Chaos::Softs::FVelocityAndPressureField::SetGeometry(const FSolverParticlesRange & Particles,const FTriangleMesh * TriangleMesh)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398897)

<a id="sym-1413240"></a>

## Chaos::Softs::FVelocityAndPressureField::SetGeometry

Source/Runtime/Experimental/Chaos/Public/Chaos/VelocityField.h, строка 216 · prototype

```
void Chaos::Softs::FVelocityAndPressureField::SetGeometry(const FTriangleMesh * TriangleMesh)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398898)

<a id="sym-1413241"></a>

## Chaos::Softs::FVelocityAndPressureField::SetMultipliers

Source/Runtime/Experimental/Chaos/Public/Chaos/VelocityField.h, строка 218 · prototype

```
void Chaos::Softs::FVelocityAndPressureField::SetMultipliers(const FCollectionPropertyConstFacade & PropertyCollection,const TMap<FString,TConstArrayView<FRealSingle>> & Weightmaps)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398899)

<a id="sym-1413242"></a>

## Chaos::Softs::FVelocityAndPressureField::SetMultipliers

Source/Runtime/Experimental/Chaos/Public/Chaos/VelocityField.h, строка 220 · prototype

```
void Chaos::Softs::FVelocityAndPressureField::SetMultipliers(const TConstArrayView<FRealSingle> & DragMultipliers,const TConstArrayView<FRealSingle> & OuterDragMultipliers,const TConstArrayView<FRealSingle> & LiftMultipliers,const TConstArrayView<FRealSingle> & OuterLiftMultipliers,const TConstArrayView<FRealSingle> & PressureMultipliers)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398900)

<a id="sym-1413243"></a>

## Chaos::Softs::FVelocityAndPressureField::CalculateForceLowLevel

Source/Runtime/Experimental/Chaos/Public/Chaos/VelocityField.h, строка 228 · function

```
FSolverVec3 Chaos::Softs::FVelocityAndPressureField::CalculateForceLowLevel(const FSolverVec3 & InV,const FSolverVec3 & InN,const FSolverReal InQuarterRho,const FSolverReal InDoubleArea,FSolverReal InCdI,FSolverReal InCdO,const FSolverReal InClI,const FSolverReal InClO,const FSolverReal InCp,const FSolverReal InTr)
```

AST · строки 228–240

```
232 Объявляет — const FSolverReal VDotN = FSolverVec3::DotProduct(InV, InN);
233 Объявляет — const FSolverReal VSquare = FSolverVec3::DotProduct(InV, InV);
235 Объявляет — const FSolverReal TurbulenceFactor = VSquare > UE_SMALL_NUMBER ? ((1.f - InTr) / FMath::Sqrt(VSquare) + InTr) : 1.f;
237 Возвращает InQuarterRho * InDoubleArea * TurbulenceFactor * (VDotN >= (FSolverReal)0. ? // The flow can hit either side of the triangle, so the normal might need to be reversed (InCdI - InClI) * VDotN * InV + InClI * VSquare * InN : (InClO - InCdO) * VDotN * InV - InClO * VSquare * InN) + InDoubleArea * (FSolverReal)0.5 * InCp * InN
```

<a id="sym-1413244"></a>

## Chaos::Softs::FVelocityAndPressureField::CalculateForce

Source/Runtime/Experimental/Chaos/Public/Chaos/VelocityField.h, строка 242 · function

```
FSolverVec3 Chaos::Softs::FVelocityAndPressureField::CalculateForce(const TConstArrayView<FSolverVec3> & Xs,const TConstArrayView<FSolverVec3> & Vs,int32 ElementIndex,const FSolverVec3 & InVelocity,const FSolverReal CdI,const FSolverReal CdO,const FSolverReal ClI,const FSolverReal ClO,const FSolverReal Cp) const
```

AST · строки 242–260

```
244 Объявляет — const TVec3<int32>& Element = Elements[ElementIndex];
247 Объявляет — FSolverVec3 N = FSolverVec3::CrossProduct( Xs[Element[2]] - Xs[Element[0]], Xs[Element[1]] - Xs[Element[0]]);
250 Объявляет — const FSolverReal DoubleArea = N.SafeNormalize();
253 Объявляет — const FSolverVec3& SurfaceVelocity = (FSolverReal)(1. / 3.) * ( Vs[Element[0]] + Vs[Element[1]] + Vs[Element[2]]);
257 Объявляет — const FSolverVec3 V = InVelocity - SurfaceVelocity;
259 Возвращает CalculateForceLowLevel(V, N, QuarterRho, DoubleArea, CdI, CdO, ClI, ClO, Cp, TurbulenceRatio)
```

<a id="sym-1413245"></a>

## Chaos::Softs::FVelocityAndPressureField::UpdateField

Source/Runtime/Experimental/Chaos/Public/Chaos/VelocityField.h, строка 262 · function

```
void Chaos::Softs::FVelocityAndPressureField::UpdateField(const FSolverParticles & InParticles,int32 ElementIndex,const FSolverVec3 & InVelocity,const FSolverReal CdI,const FSolverReal CdO,const FSolverReal ClI,const FSolverReal ClO,const FSolverReal Cp)
```

AST · строки 262–265

```
264 Записывает в Forces[ElementIndex] значение CalculateForce(TConstArrayView<FSolverVec3>(InParticles.XArray()), TConstArrayView<FSolverVec3>(InParticles.GetV()), ElementIndex, InVelocity, CdI, CdO, ClI, ClO, Cp)
```

<a id="sym-1413246"></a>

## Chaos::Softs::FVelocityAndPressureField::CalculateForce

Source/Runtime/Experimental/Chaos/Public/Chaos/VelocityField.h, строка 267 · function

```
FSolverVec3 Chaos::Softs::FVelocityAndPressureField::CalculateForce(const TConstArrayView<FSolverVec3> & Xs,const TConstArrayView<FSolverVec3> & Vs,int32 ElementIndex,const FSolverVec3 & InVelocity,const FSolverReal CdI,const FSolverReal CdO,const FSolverReal ClI,const FSolverReal ClO,const FSolverReal Cp,const FSolverReal MaxVelocitySquared) const
```

AST · строки 267–295

```
269 Вызывает checkSlow(MaxVelocitySquared > (FSolverReal)0)
271 Объявляет — const TVec3<int32>& Element = Elements[ElementIndex];
274 Объявляет — FSolverVec3 N = FSolverVec3::CrossProduct( Xs[Element[2]] - Xs[Element[0]], Xs[Element[1]] - Xs[Element[0]]);
277 Объявляет — const FSolverReal DoubleArea = N.SafeNormalize();
280 Объявляет — const FSolverVec3& SurfaceVelocity = (FSolverReal)(1. / 3.) * ( Vs[Element[0]] + Vs[Element[1]] + Vs[Element[2]]);
284 Объявляет — FSolverVec3 V = InVelocity - SurfaceVelocity;
287 Объявляет — const FSolverReal RelVelocitySquared = V.SquaredLength();
288 Если (RelVelocitySquared > MaxVelocitySquared)
290   Обновляет V операцией *= с FMath::Sqrt(MaxVelocitySquared / RelVelocitySquared)
294 Возвращает CalculateForceLowLevel(V, N, QuarterRho, DoubleArea, CdI, CdO, ClI, ClO, Cp, TurbulenceRatio)
```

<a id="sym-1413247"></a>

## Chaos::Softs::FVelocityAndPressureField::UpdateField

Source/Runtime/Experimental/Chaos/Public/Chaos/VelocityField.h, строка 297 · function

```
void Chaos::Softs::FVelocityAndPressureField::UpdateField(const FSolverParticles & InParticles,int32 ElementIndex,const FSolverVec3 & InVelocity,const FSolverReal CdI,const FSolverReal CdO,const FSolverReal ClI,const FSolverReal ClO,const FSolverReal Cp,const FSolverReal MaxVelocitySquared)
```

AST · строки 297–300

```
299 Записывает в Forces[ElementIndex] значение CalculateForce(TConstArrayView<FSolverVec3>(InParticles.XArray()), TConstArrayView<FSolverVec3>(InParticles.GetV()), ElementIndex, InVelocity, CdI, CdO, ClI, ClO, Cp, MaxVelocitySquared)
```

<a id="sym-1413248"></a>

## Chaos::Softs::FVelocityAndPressureField::UE_CHAOS_DECLARE_INDEXED_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/VelocityField.h, строка 322 · prototype

```
Chaos::Softs::FVelocityAndPressureField::UE_CHAOS_DECLARE_INDEXED_PROPERTYCOLLECTION_NAME(Drag,float)
```

[Одноимённые определения макроса](macros.md#macro-1907)

<a id="sym-1413249"></a>

## Chaos::Softs::FVelocityAndPressureField::UE_CHAOS_DECLARE_INDEXED_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/VelocityField.h, строка 323 · prototype

```
Chaos::Softs::FVelocityAndPressureField::UE_CHAOS_DECLARE_INDEXED_PROPERTYCOLLECTION_NAME(OuterDrag,float)
```

[Одноимённые определения макроса](macros.md#macro-1907)

<a id="sym-1413250"></a>

## Chaos::Softs::FVelocityAndPressureField::UE_CHAOS_DECLARE_INDEXED_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/VelocityField.h, строка 324 · prototype

```
Chaos::Softs::FVelocityAndPressureField::UE_CHAOS_DECLARE_INDEXED_PROPERTYCOLLECTION_NAME(Lift,float)
```

[Одноимённые определения макроса](macros.md#macro-1907)

<a id="sym-1413251"></a>

## Chaos::Softs::FVelocityAndPressureField::UE_CHAOS_DECLARE_INDEXED_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/VelocityField.h, строка 325 · prototype

```
Chaos::Softs::FVelocityAndPressureField::UE_CHAOS_DECLARE_INDEXED_PROPERTYCOLLECTION_NAME(OuterLift,float)
```

[Одноимённые определения макроса](macros.md#macro-1907)

<a id="sym-1413252"></a>

## Chaos::Softs::FVelocityAndPressureField::UE_CHAOS_DECLARE_INDEXED_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/VelocityField.h, строка 326 · prototype

```
Chaos::Softs::FVelocityAndPressureField::UE_CHAOS_DECLARE_INDEXED_PROPERTYCOLLECTION_NAME(FluidDensity,float)
```

[Одноимённые определения макроса](macros.md#macro-1907)

<a id="sym-1413253"></a>

## Chaos::Softs::FVelocityAndPressureField::UE_CHAOS_DECLARE_INDEXED_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/VelocityField.h, строка 327 · prototype

```
Chaos::Softs::FVelocityAndPressureField::UE_CHAOS_DECLARE_INDEXED_PROPERTYCOLLECTION_NAME(Pressure,float)
```

[Одноимённые определения макроса](macros.md#macro-1907)

<a id="sym-1413254"></a>

## Chaos::Softs::FVelocityAndPressureField::UE_CHAOS_DECLARE_INDEXED_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/VelocityField.h, строка 328 · prototype

```
Chaos::Softs::FVelocityAndPressureField::UE_CHAOS_DECLARE_INDEXED_PROPERTYCOLLECTION_NAME(TurbulenceRatio,float)
```

[Одноимённые определения макроса](macros.md#macro-1907)

<a id="sym-1413255"></a>

## Chaos::Softs::FVelocityAndPressureField::UE_CHAOS_DECLARE_INDEXED_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/VelocityField.h, строка 329 · prototype

```
Chaos::Softs::FVelocityAndPressureField::UE_CHAOS_DECLARE_INDEXED_PROPERTYCOLLECTION_NAME(WindVelocity,FVector3f)
```

[Одноимённые определения макроса](macros.md#macro-1907)

<a id="sym-1413256"></a>

## Chaos::Softs::FVelocityAndPressureField::UE_CHAOS_DECLARE_INDEXED_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/VelocityField.h, строка 330 · prototype

```
Chaos::Softs::FVelocityAndPressureField::UE_CHAOS_DECLARE_INDEXED_PROPERTYCOLLECTION_NAME(WindVelocitySpace,int32)
```

[Одноимённые определения макроса](macros.md#macro-1907)

<a id="sym-1413257"></a>

## Chaos::FWeightedLatticeInfluenceData::FWeightedLatticeInfluenceData

Source/Runtime/Experimental/Chaos/Public/Chaos/WeightedLatticeImplicitObject.h, строка 18 · function

```
Chaos::FWeightedLatticeInfluenceData::FWeightedLatticeInfluenceData()
```

AST · строки 18–23

```
19 Инициализирует — : NumInfluences(0)
21 Вызывает FMemory::Memset(BoneIndices, (uint8)INDEX_NONE, sizeof(BoneIndices))
22 Вызывает FMemory::Memset(BoneWeights, 0, sizeof(BoneWeights))
```

<a id="sym-1413258"></a>

## Chaos::FWeightedLatticeInfluenceData::GetTypeHash

Source/Runtime/Experimental/Chaos/Public/Chaos/WeightedLatticeImplicitObject.h, строка 25 · function

```
uint32 Chaos::FWeightedLatticeInfluenceData::GetTypeHash() const
```

AST · строки 25–34

```
27 Объявляет — uint32 Result = ::GetTypeHash(NumInfluences);
28 Цикл — for (uint8 Index = 0; Index < NumInfluences; ++Index)
30   Записывает в Result значение HashCombine(Result, ::GetTypeHash(BoneIndices[Index]))
31   Записывает в Result значение HashCombine(Result, ::GetTypeHash(BoneWeights[Index]))
33 Возвращает Result
```

<a id="sym-1413259"></a>

## Chaos::operator <<

Source/Runtime/Experimental/Chaos/Public/Chaos/WeightedLatticeImplicitObject.h, строка 42 · function

```
FArchive & Chaos::operator <<(FArchive & Ar,FWeightedLatticeInfluenceData & Value)
```

Границы Ctags · строки 42–51

```
44 Операция — Ar << Value.NumInfluences
45 Цикл — for (int32 Index = 0; Index < Value.NumInfluences; ++Index)
47   Операция — Ar << Value.BoneIndices[Index]
48   Операция — Ar << Value.BoneWeights[Index]
50 Возвращает Ar
```

<a id="sym-1413260"></a>

## Chaos::FWeightedLatticeImplicitObject::FWeightedLatticeImplicitObject

Source/Runtime/Experimental/Chaos/Public/Chaos/WeightedLatticeImplicitObject.h, строка 62 · prototype

```
Chaos::FWeightedLatticeImplicitObject::FWeightedLatticeImplicitObject(int32 Flags,EImplicitObjectType InType,TUniformGrid<FReal,3> && InGrid,TArrayND<FWeightedLatticeInfluenceData,3> && InBoneData,TArray<FName> && InUsedBones,TArray<FTransform> && InReferenceRelativeTransforms)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398908)

<a id="sym-1413261"></a>

## Chaos::FWeightedLatticeImplicitObject::FWeightedLatticeImplicitObject

Source/Runtime/Experimental/Chaos/Public/Chaos/WeightedLatticeImplicitObject.h, строка 65 · prototype

```
Chaos::FWeightedLatticeImplicitObject::FWeightedLatticeImplicitObject(FWeightedLatticeImplicitObject && Other)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398909)

<a id="sym-1413262"></a>

## Chaos::FWeightedLatticeImplicitObject::~FWeightedLatticeImplicitObject

Source/Runtime/Experimental/Chaos/Public/Chaos/WeightedLatticeImplicitObject.h, строка 68 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS Chaos::FWeightedLatticeImplicitObject::~FWeightedLatticeImplicitObject()
```

Явное объявление · строки 68–68

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1413263"></a>

## Chaos::FWeightedLatticeImplicitObject::BoundingBox

Source/Runtime/Experimental/Chaos/Public/Chaos/WeightedLatticeImplicitObject.h, строка 71 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS const FAABB3 Chaos::FWeightedLatticeImplicitObject::BoundingBox() const
```

AST · строки 71–71

```
71 Возвращает LocalBoundingBox
```

<a id="sym-1413264"></a>

## Chaos::FWeightedLatticeImplicitObject::GetBoneData

Source/Runtime/Experimental/Chaos/Public/Chaos/WeightedLatticeImplicitObject.h, строка 72 · function

```
const TArrayND<FWeightedLatticeInfluenceData,3> & Chaos::FWeightedLatticeImplicitObject::GetBoneData() const
```

Границы Ctags · строки 72–72

```
72 Возвращает BoneData
```

<a id="sym-1413265"></a>

## Chaos::FWeightedLatticeImplicitObject::GetDeformedPoints

Source/Runtime/Experimental/Chaos/Public/Chaos/WeightedLatticeImplicitObject.h, строка 73 · function

```
const TArrayND<FVec3,3> & Chaos::FWeightedLatticeImplicitObject::GetDeformedPoints() const
```

Границы Ctags · строки 73–73

```
73 Возвращает DeformedPoints
```

<a id="sym-1413266"></a>

## Chaos::FWeightedLatticeImplicitObject::GetEmptyCells

Source/Runtime/Experimental/Chaos/Public/Chaos/WeightedLatticeImplicitObject.h, строка 74 · function

```
const TArrayND<bool,3> & Chaos::FWeightedLatticeImplicitObject::GetEmptyCells() const
```

Границы Ctags · строки 74–74

```
74 Возвращает EmptyCells
```

<a id="sym-1413267"></a>

## Chaos::FWeightedLatticeImplicitObject::GetGrid

Source/Runtime/Experimental/Chaos/Public/Chaos/WeightedLatticeImplicitObject.h, строка 75 · function

```
const TUniformGrid<FReal,3> & Chaos::FWeightedLatticeImplicitObject::GetGrid() const
```

Границы Ctags · строки 75–75

```
75 Возвращает Grid
```

<a id="sym-1413268"></a>

## Chaos::FWeightedLatticeImplicitObject::GetUsedBones

Source/Runtime/Experimental/Chaos/Public/Chaos/WeightedLatticeImplicitObject.h, строка 76 · function

```
const TArray<FName> & Chaos::FWeightedLatticeImplicitObject::GetUsedBones() const
```

Границы Ctags · строки 76–76

```
76 Возвращает UsedBones
```

<a id="sym-1413269"></a>

## Chaos::FWeightedLatticeImplicitObject::GetSolverBoneIndices

Source/Runtime/Experimental/Chaos/Public/Chaos/WeightedLatticeImplicitObject.h, строка 79 · function

```
const TArray<int32> & Chaos::FWeightedLatticeImplicitObject::GetSolverBoneIndices() const
```

Границы Ctags · строки 79–83

```
81 Объявляет — static TArray<int32> Dummy;
82 Возвращает Dummy
```

<a id="sym-1413270"></a>

## Chaos::FWeightedLatticeImplicitObject::SetSolverBoneIndices

Source/Runtime/Experimental/Chaos/Public/Chaos/WeightedLatticeImplicitObject.h, строка 85 · function

```
void Chaos::FWeightedLatticeImplicitObject::SetSolverBoneIndices(TArray<int32> && InSolverBoneIndices)
```

AST · строки 85–85

```
85 Пустое тело функции.
```

<a id="sym-1413271"></a>

## Chaos::FWeightedLatticeImplicitObject::Serialize

Source/Runtime/Experimental/Chaos/Public/Chaos/WeightedLatticeImplicitObject.h, строка 87 · prototype

```
void Chaos::FWeightedLatticeImplicitObject::Serialize(FChaosArchive & Ar)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398911)

<a id="sym-1413272"></a>

## Chaos::FWeightedLatticeImplicitObject::GetDeformedPoint

Source/Runtime/Experimental/Chaos/Public/Chaos/WeightedLatticeImplicitObject.h, строка 89 · prototype

```
FVec3 Chaos::FWeightedLatticeImplicitObject::GetDeformedPoint(const FVec3 & UndeformedPoint) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398913)

<a id="sym-1413273"></a>

## Chaos::FWeightedLatticeImplicitObject::UpdateSpatialHierarchy

Source/Runtime/Experimental/Chaos/Public/Chaos/WeightedLatticeImplicitObject.h, строка 90 · prototype

```
void Chaos::FWeightedLatticeImplicitObject::UpdateSpatialHierarchy(const FReal MinLodSize=0.)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398918)

<a id="sym-1413274"></a>

## Chaos::FWeightedLatticeImplicitObject::FinalizeConstruction

Source/Runtime/Experimental/Chaos/Public/Chaos/WeightedLatticeImplicitObject.h, строка 91 · prototype

```
void Chaos::FWeightedLatticeImplicitObject::FinalizeConstruction()
```

[Разбор связанной реализации](symbols-1399.md#sym-1398910)

<a id="sym-1413275"></a>

## Chaos::FWeightedLatticeImplicitObject::DeformPoints

Source/Runtime/Experimental/Chaos/Public/Chaos/WeightedLatticeImplicitObject.h, строка 92 · prototype

```
void Chaos::FWeightedLatticeImplicitObject::DeformPoints(const TArray<FTransform> & RelativeTransforms)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398912)

<a id="sym-1413276"></a>

## Chaos::FWeightedLatticeImplicitObject::FEmbeddingCoordinate::FEmbeddingCoordinate

Source/Runtime/Experimental/Chaos/Public/Chaos/WeightedLatticeImplicitObject.h, строка 100 · prototype

```
Chaos::FWeightedLatticeImplicitObject::FEmbeddingCoordinate::FEmbeddingCoordinate()
```

Явное объявление · строки 100–100

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1413277"></a>

## Chaos::FWeightedLatticeImplicitObject::FEmbeddingCoordinate::FEmbeddingCoordinate

Source/Runtime/Experimental/Chaos/Public/Chaos/WeightedLatticeImplicitObject.h, строка 101 · prototype

```
Chaos::FWeightedLatticeImplicitObject::FEmbeddingCoordinate::FEmbeddingCoordinate(const FEmbeddingCoordinate & Other)
```

Явное объявление · строки 101–101

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1413278"></a>

## Chaos::FWeightedLatticeImplicitObject::FEmbeddingCoordinate::operator =

Source/Runtime/Experimental/Chaos/Public/Chaos/WeightedLatticeImplicitObject.h, строка 102 · prototype

```
FEmbeddingCoordinate & Chaos::FWeightedLatticeImplicitObject::FEmbeddingCoordinate::operator =(const FEmbeddingCoordinate & Other)
```

Явное объявление · строки 102–102

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1413279"></a>

## Chaos::FWeightedLatticeImplicitObject::FEmbeddingCoordinate::FEmbeddingCoordinate

Source/Runtime/Experimental/Chaos/Public/Chaos/WeightedLatticeImplicitObject.h, строка 104 · function

```
Chaos::FWeightedLatticeImplicitObject::FEmbeddingCoordinate::FEmbeddingCoordinate(const TVec3<int32> & InCellIndex,int32 InLocalTetrahedron,const FVec3 & InBarycentric)
```

AST · строки 104–106

```
105 Инициализирует — :CellIndex(InCellIndex), LocalTetrahedron(InLocalTetrahedron), BarycentricCoordinate(InBarycentric)
106 Пустое тело функции.
```

<a id="sym-1413280"></a>

## Chaos::FWeightedLatticeImplicitObject::FEmbeddingCoordinate::FEmbeddingCoordinate

Source/Runtime/Experimental/Chaos/Public/Chaos/WeightedLatticeImplicitObject.h, строка 108 · prototype

```
Chaos::FWeightedLatticeImplicitObject::FEmbeddingCoordinate::FEmbeddingCoordinate(const TVec3<int32> & InCellIndex,const FVec3 & TrilinearCoordinate)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398904)

<a id="sym-1413281"></a>

## Chaos::FWeightedLatticeImplicitObject::FEmbeddingCoordinate::IsValid

Source/Runtime/Experimental/Chaos/Public/Chaos/WeightedLatticeImplicitObject.h, строка 110 · function

```
bool Chaos::FWeightedLatticeImplicitObject::FEmbeddingCoordinate::IsValid() const
```

AST · строки 110–114

```
112 Вызывает checkSlow((CellIndex == TVec3<int32>(INDEX_NONE, INDEX_NONE, INDEX_NONE)) == (LocalTetrahedron == INDEX_NONE))
113 Возвращает LocalTetrahedron != INDEX_NONE
```

<a id="sym-1413282"></a>

## Chaos::FWeightedLatticeImplicitObject::FEmbeddingCoordinate::TetrahedronOffsets

Source/Runtime/Experimental/Chaos/Public/Chaos/WeightedLatticeImplicitObject.h, строка 134 · function

```
const TVec4<TVec3<int32>> & Chaos::FWeightedLatticeImplicitObject::FEmbeddingCoordinate::TetrahedronOffsets() const
```

Границы Ctags · строки 134–146

```
136 Вызывает checkSlow(LocalTetrahedron >= 0 && LocalTetrahedron < 5)
138 Если (((CellIndex.X + CellIndex.Y + CellIndex.Z) & 1) == 0)
140   Возвращает EvenIndexTetrahedraOffsets[LocalTetrahedron]
142 Иначе
144   Возвращает OddIndexTetrahedraOffsets[LocalTetrahedron]
```

<a id="sym-1413283"></a>

## Chaos::FWeightedLatticeImplicitObject::FEmbeddingCoordinate::DeformationTransform

Source/Runtime/Experimental/Chaos/Public/Chaos/WeightedLatticeImplicitObject.h, строка 148 · prototype

```
FMatrix Chaos::FWeightedLatticeImplicitObject::FEmbeddingCoordinate::DeformationTransform(const TArrayND<FVec3,3> & DeformedPoints,const TUniformGrid<FReal,3> & Grid) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398905)

<a id="sym-1413284"></a>

## Chaos::FWeightedLatticeImplicitObject::FEmbeddingCoordinate::UndeformedPosition

Source/Runtime/Experimental/Chaos/Public/Chaos/WeightedLatticeImplicitObject.h, строка 149 · prototype

```
FVec3 Chaos::FWeightedLatticeImplicitObject::FEmbeddingCoordinate::UndeformedPosition(const TUniformGrid<FReal,3> & InGrid) const
```

[Разбор связанной реализации](symbols-1414.md#sym-1413322)

<a id="sym-1413285"></a>

## Chaos::FWeightedLatticeImplicitObject::FEmbeddingCoordinate::DeformedPosition

Source/Runtime/Experimental/Chaos/Public/Chaos/WeightedLatticeImplicitObject.h, строка 150 · prototype

```
FVec3 Chaos::FWeightedLatticeImplicitObject::FEmbeddingCoordinate::DeformedPosition(const TArrayND<FVec3,3> & InDeformedPoints) const
```

[Разбор связанной реализации](symbols-1414.md#sym-1413323)

<a id="sym-1413286"></a>

## Chaos::FWeightedLatticeImplicitObject::FEmbeddingCoordinate::GreatestInfluenceBone

Source/Runtime/Experimental/Chaos/Public/Chaos/WeightedLatticeImplicitObject.h, строка 151 · prototype

```
int32 Chaos::FWeightedLatticeImplicitObject::FEmbeddingCoordinate::GreatestInfluenceBone(const TArrayND<FWeightedLatticeInfluenceData,3> & InBoneData) const
```

[Разбор связанной реализации](symbols-1414.md#sym-1413324)

<a id="sym-1413287"></a>

## Chaos::FWeightedLatticeImplicitObject::GetEmbeddingCoordinates

Source/Runtime/Experimental/Chaos/Public/Chaos/WeightedLatticeImplicitObject.h, строка 154 · prototype

```
bool Chaos::FWeightedLatticeImplicitObject::GetEmbeddingCoordinates(const FVec3 & DeformedPoint,TArray<FEmbeddingCoordinate> & CoordinatesOut,bool bFindClosest=false) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398919)

<a id="sym-1413288"></a>

## Chaos::FWeightedLatticeImplicitObject::FWeightedLatticeImplicitObject

Source/Runtime/Experimental/Chaos/Public/Chaos/WeightedLatticeImplicitObject.h, строка 157 · function

```
Chaos::FWeightedLatticeImplicitObject::FWeightedLatticeImplicitObject(int32 Flags,EImplicitObjectType InType)
```

AST · строки 157–159

```
158 Инициализирует — :FImplicitObject(Flags, InType | ImplicitObjectType::IsWeightedLattice)
159 Пустое тело функции.
```

<a id="sym-1413289"></a>

## Chaos::FWeightedLatticeImplicitObject::FWeightedLatticeImplicitObject

Source/Runtime/Experimental/Chaos/Public/Chaos/WeightedLatticeImplicitObject.h, строка 161 · prototype

```
Chaos::FWeightedLatticeImplicitObject::FWeightedLatticeImplicitObject(const FWeightedLatticeImplicitObject & Other)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398907)

<a id="sym-1413290"></a>

## Chaos::FWeightedLatticeImplicitObject::InitializeDeformedPoints

Source/Runtime/Experimental/Chaos/Public/Chaos/WeightedLatticeImplicitObject.h, строка 163 · prototype

```
void Chaos::FWeightedLatticeImplicitObject::InitializeDeformedPoints()
```

[Разбор связанной реализации](symbols-1399.md#sym-1398920)

<a id="sym-1413291"></a>

## Chaos::FWeightedLatticeImplicitObject::SetEmptyCells

Source/Runtime/Experimental/Chaos/Public/Chaos/WeightedLatticeImplicitObject.h, строка 164 · prototype

```
void Chaos::FWeightedLatticeImplicitObject::SetEmptyCells()
```

[Разбор связанной реализации](symbols-1399.md#sym-1398921)

<a id="sym-1413292"></a>

## Chaos::FWeightedLatticeImplicitObject::GetTypeHashHelper

Source/Runtime/Experimental/Chaos/Public/Chaos/WeightedLatticeImplicitObject.h, строка 165 · prototype

```
uint32 Chaos::FWeightedLatticeImplicitObject::GetTypeHashHelper(const uint32 InHash) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398922)

<a id="sym-1413293"></a>

## Chaos::TWeightedLatticeImplicitObject::TWeightedLatticeImplicitObject

Source/Runtime/Experimental/Chaos/Public/Chaos/WeightedLatticeImplicitObject.h, строка 197 · prototype

```
Chaos::TWeightedLatticeImplicitObject::TWeightedLatticeImplicitObject(ObjectType && InObject,TUniformGrid<FReal,3> && InGrid,TArrayND<FWeightedLatticeInfluenceData,3> && InBoneData,TArray<FName> && InUsedBones,TArray<FTransform> && InReferenceRelativeTransforms)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398923)

<a id="sym-1413294"></a>

## Chaos::TWeightedLatticeImplicitObject::~TWeightedLatticeImplicitObject

Source/Runtime/Experimental/Chaos/Public/Chaos/WeightedLatticeImplicitObject.h, строка 200 · prototype

```
Chaos::TWeightedLatticeImplicitObject::~TWeightedLatticeImplicitObject()
```

Явное объявление · строки 200–200

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1413295"></a>

## Chaos::TWeightedLatticeImplicitObject::TWeightedLatticeImplicitObject

Source/Runtime/Experimental/Chaos/Public/Chaos/WeightedLatticeImplicitObject.h, строка 202 · prototype

```
Chaos::TWeightedLatticeImplicitObject::TWeightedLatticeImplicitObject(const TWeightedLatticeImplicitObject & Other)
```

Явное объявление · строки 202–202

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1413296"></a>

## Chaos::TWeightedLatticeImplicitObject::TWeightedLatticeImplicitObject

Source/Runtime/Experimental/Chaos/Public/Chaos/WeightedLatticeImplicitObject.h, строка 204 · prototype

```
Chaos::TWeightedLatticeImplicitObject::TWeightedLatticeImplicitObject(TWeightedLatticeImplicitObject && Other)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398924)

<a id="sym-1413297"></a>

## Chaos::TWeightedLatticeImplicitObject::StaticType

Source/Runtime/Experimental/Chaos/Public/Chaos/WeightedLatticeImplicitObject.h, строка 206 · function

```
EImplicitObjectType Chaos::TWeightedLatticeImplicitObject::StaticType()
```

AST · строки 206–209

```
208 Возвращает TConcrete::StaticType() | ImplicitObjectType::IsWeightedLattice
```

<a id="sym-1413298"></a>

## Chaos::TWeightedLatticeImplicitObject::GetEmbeddedObject

Source/Runtime/Experimental/Chaos/Public/Chaos/WeightedLatticeImplicitObject.h, строка 211 · function

```
const TConcrete * Chaos::TWeightedLatticeImplicitObject::GetEmbeddedObject() const
```

Возвращает результат Object.GetReference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 211–214

```
213 Возвращает Object.GetReference()
```

<a id="sym-1413299"></a>

## Chaos::TWeightedLatticeImplicitObject::CopyGeometry

Source/Runtime/Experimental/Chaos/Public/Chaos/WeightedLatticeImplicitObject.h, строка 216 · prototype

```
FImplicitObjectPtr Chaos::TWeightedLatticeImplicitObject::CopyGeometry() const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398925)

<a id="sym-1413300"></a>

## Chaos::TWeightedLatticeImplicitObject::DeepCopyGeometry

Source/Runtime/Experimental/Chaos/Public/Chaos/WeightedLatticeImplicitObject.h, строка 217 · prototype

```
FImplicitObjectPtr Chaos::TWeightedLatticeImplicitObject::DeepCopyGeometry() const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398926)

<a id="sym-1413301"></a>

## Chaos::TWeightedLatticeImplicitObject::GetTypeHash

Source/Runtime/Experimental/Chaos/Public/Chaos/WeightedLatticeImplicitObject.h, строка 219 · function

```
uint32 Chaos::TWeightedLatticeImplicitObject::GetTypeHash() const
```

AST · строки 219–222

```
221 Возвращает GetTypeHashHelper(Object->GetTypeHash())
```

<a id="sym-1413302"></a>

## Chaos::TWeightedLatticeImplicitObject::PhiWithNormalAndSurfacePoint

Source/Runtime/Experimental/Chaos/Public/Chaos/WeightedLatticeImplicitObject.h, строка 227 · prototype

```
FReal Chaos::TWeightedLatticeImplicitObject::PhiWithNormalAndSurfacePoint(const FVec3 & X,FVec3 & Normal,FEmbeddingCoordinate & SurfaceCoord,bool bIncludeEmptyCells=false) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398927)

Комментарий исходника

```
Note that if x is in an empty cell / outside the deformed lattice and bIncludeEmptyCells is false, this will return UE_BIG_NUMBER and Normal will be unchanged.
SurfaceCoord will be invalid.
When bIncludeEmptyCells is true, the closest non-empty lattice cell will be used to find the closest surface point.
```

<a id="sym-1413303"></a>

## Chaos::TWeightedLatticeImplicitObject::BatchPhiWithNormalAndGreatestInfluenceBone

Source/Runtime/Experimental/Chaos/Public/Chaos/WeightedLatticeImplicitObject.h, строка 234 · prototype

```
void Chaos::TWeightedLatticeImplicitObject::BatchPhiWithNormalAndGreatestInfluenceBone(const TConstArrayView<Softs::FPAndInvM> PAndInvMArray,const Softs::FSolverRigidTransform3 & SolverToThis,const Softs::FSolverReal Thickness,TArray<Softs::FSolverReal> & OutBatchPhis,TArray<Softs::FSolverVec3> & OutBatchNormals,TArray<int32> & OutBatchGreatestInfluenceBones) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398928)

Комментарий исходника

```
Batch calls used by cloth.
Note that if x is in an empty cell / outside the deformed lattice, Phi will be UE_BIG_NUMBER and Normal will be unchanged (BatchNormals will be resized using SetNumUninitialized, so it may be left uninitialized)
GreatestInfluenceBone will not be calculated (and set to INDEX_NONE) if Phi is >= Thickness.
GreatestInfluenceBone is an index into UsedBones
All outputs will be unchanged (and possibly uninitialized) for points with InvM == 0.
```

<a id="sym-1413304"></a>

## Chaos::TWeightedLatticeImplicitObject::BatchPhiWithNormal

Source/Runtime/Experimental/Chaos/Public/Chaos/WeightedLatticeImplicitObject.h, строка 241 · prototype

```
void Chaos::TWeightedLatticeImplicitObject::BatchPhiWithNormal(const TConstArrayView<Softs::FPAndInvM> PAndInvMArray,const Softs::FSolverRigidTransform3 & SolverToThis,TArray<Softs::FSolverReal> & OutBatchPhis,TArray<Softs::FSolverVec3> & OutBatchNormals) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398930)

Комментарий исходника

```
Batch calls used by cloth.
Note that if x is in an empty cell / outside the deformed lattice, Phi will be UE_BIG_NUMBER and Normal will be unchanged (BatchNormals will be resized using SetNumUninitialized, so it may be left uninitialized)
All outputs will be unchanged (and possibly uninitialized) for points with InvM == 0.
```

<a id="sym-1413305"></a>

## Chaos::TWeightedLatticeImplicitObject::PhiWithNormal

Source/Runtime/Experimental/Chaos/Public/Chaos/WeightedLatticeImplicitObject.h, строка 244 · function

```
FReal Chaos::TWeightedLatticeImplicitObject::PhiWithNormal(const FVec3 & x,FVec3 & Normal) const
```

AST · строки 244–249

```
246 Объявляет — FEmbeddingCoordinate SurfaceCoordUnused;
247 Объявляет — constexpr bool bIncludeEmptyCells = true;
248 Возвращает PhiWithNormalAndSurfacePoint(x, Normal, SurfaceCoordUnused, bIncludeEmptyCells)
```

<a id="sym-1413306"></a>

## Chaos::TWeightedLatticeImplicitObject::Serialize

Source/Runtime/Experimental/Chaos/Public/Chaos/WeightedLatticeImplicitObject.h, строка 251 · function

```
void Chaos::TWeightedLatticeImplicitObject::Serialize(FChaosArchive & Ar)
```

AST · строки 251–256

```
253 Объявляет — FChaosArchiveScopedMemory ScopedMemory(Ar, GetTypeName(), false);
254 Вызывает FWeightedLatticeImplicitObject::Serialize(Ar)
255 Операция — Ar << Object
```

<a id="sym-1413307"></a>

## Chaos::TWeightedLatticeImplicitObject::TWeightedLatticeImplicitObject

Source/Runtime/Experimental/Chaos/Public/Chaos/WeightedLatticeImplicitObject.h, строка 263 · function

```
Chaos::TWeightedLatticeImplicitObject::TWeightedLatticeImplicitObject(ObjectType && InObject,const FWeightedLatticeImplicitObject & Other)
```

AST · строки 263–266

```
264 Инициализирует — : FWeightedLatticeImplicitObject(Other) , Object(MoveTemp(InObject))
266 Пустое тело функции.
```

<a id="sym-1413308"></a>

## Chaos::TWeightedLatticeImplicitObject::TWeightedLatticeImplicitObject

Source/Runtime/Experimental/Chaos/Public/Chaos/WeightedLatticeImplicitObject.h, строка 269 · function

```
Chaos::TWeightedLatticeImplicitObject::TWeightedLatticeImplicitObject()
```

AST · строки 269–272

```
270 Инициализирует — : FWeightedLatticeImplicitObject(EImplicitObject::HasBoundingBox, StaticType()) , Object(nullptr)
272 Пустое тело функции.
```

<a id="sym-1413309"></a>

## Chaos::FWeightedLatticeImplicitObjectBuilder::GenerateGrid

Source/Runtime/Experimental/Chaos/Public/Chaos/WeightedLatticeImplicitObject.h, строка 282 · prototype

```
void Chaos::FWeightedLatticeImplicitObjectBuilder::GenerateGrid(const int32 GridResolution,const TAABB<FReal,3> & ObjectBBox)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398932)

<a id="sym-1413310"></a>

## Chaos::FWeightedLatticeImplicitObjectBuilder::AddInfluence

Source/Runtime/Experimental/Chaos/Public/Chaos/WeightedLatticeImplicitObject.h, строка 283 · prototype

```
void Chaos::FWeightedLatticeImplicitObjectBuilder::AddInfluence(int32 FlatIndex,uint16 BoneIndex,float Weight,bool bIsOuterWeight)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398933)

<a id="sym-1413311"></a>

## Chaos::FWeightedLatticeImplicitObjectBuilder::FinalizeInfluences

Source/Runtime/Experimental/Chaos/Public/Chaos/WeightedLatticeImplicitObject.h, строка 288 · prototype

```
void Chaos::FWeightedLatticeImplicitObjectBuilder::FinalizeInfluences(const FBoneIndexToBoneName & BoneIndexToBoneName,const FBoneIndexToReferenceTransform & BoneIndexToReferenceTransform)
```

[Разбор связанной реализации](symbols-1414.md#sym-1413326)

Комментарий исходника

```
BoneIndexToBoneName(int32 BoneIndex)->FName return FName of Bone for given BoneIndex (BoneIndex used by AddInfluence)
BoneIndexToReferenceTransform(int32 BoneIndex)->FTransform return transform of Bone (BoneIndex used by AddInfluence). Should return transform for RootBone (parent of this object) when BoneIndex == INDEX_NONE
```

<a id="sym-1413312"></a>

## Chaos::FWeightedLatticeImplicitObjectBuilder::Generate

Source/Runtime/Experimental/Chaos/Public/Chaos/WeightedLatticeImplicitObject.h, строка 292 · prototype

```
TUniquePtr<TWeightedLatticeImplicitObject<TConcrete>> Chaos::FWeightedLatticeImplicitObjectBuilder::Generate(TUniquePtr<TConcrete> && Object)
```

Реализация для этой записи пока не установлена.

<a id="sym-1413313"></a>

## Chaos::FWeightedLatticeImplicitObjectBuilder::Generate

Source/Runtime/Experimental/Chaos/Public/Chaos/WeightedLatticeImplicitObject.h, строка 295 · prototype

```
TRefCountPtr<TWeightedLatticeImplicitObject<TConcrete>> Chaos::FWeightedLatticeImplicitObjectBuilder::Generate(TRefCountPtr<TConcrete> && Object)
```

[Разбор связанной реализации](symbols-1414.md#sym-1413327)

<a id="sym-1413314"></a>

## Chaos::FWeightedLatticeImplicitObjectBuilder::GetGrid

Source/Runtime/Experimental/Chaos/Public/Chaos/WeightedLatticeImplicitObject.h, строка 297 · function

```
const TUniformGrid<FReal,3> & Chaos::FWeightedLatticeImplicitObjectBuilder::GetGrid() const
```

Границы Ctags · строки 297–297

```
297 Возвращает Grid
```

<a id="sym-1413315"></a>

## Chaos::FWeightedLatticeImplicitObjectBuilder::GetBoneData

Source/Runtime/Experimental/Chaos/Public/Chaos/WeightedLatticeImplicitObject.h, строка 298 · function

```
const TArrayND<FWeightedLatticeInfluenceData,3> & Chaos::FWeightedLatticeImplicitObjectBuilder::GetBoneData() const
```

Границы Ctags · строки 298–298

```
298 Возвращает BoneData
```

<a id="sym-1413316"></a>

## Chaos::FWeightedLatticeImplicitObjectBuilder::NormalizeBoneWeights

Source/Runtime/Experimental/Chaos/Public/Chaos/WeightedLatticeImplicitObject.h, строка 302 · prototype

```
void Chaos::FWeightedLatticeImplicitObjectBuilder::NormalizeBoneWeights()
```

[Разбор связанной реализации](symbols-1399.md#sym-1398934)

<a id="sym-1413317"></a>

## Chaos::FWeightedLatticeImplicitObjectBuilder::CalcUsedBonesAndReIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/WeightedLatticeImplicitObject.h, строка 305 · prototype

```
void Chaos::FWeightedLatticeImplicitObjectBuilder::CalcUsedBonesAndReIndex(const FBoneIndexToBoneName & BoneIndexToBoneName,const FBoneIndexToReferenceTransform & BoneIndexToReferenceTransform)
```

[Разбор связанной реализации](symbols-1414.md#sym-1413325)

<a id="sym-1413318"></a>

## Chaos::FWeightedLatticeBoneProxy::FWeightedLatticeBoneProxy

Source/Runtime/Experimental/Chaos/Public/Chaos/WeightedLatticeImplicitObject.h, строка 336 · function

```
Chaos::FWeightedLatticeBoneProxy::FWeightedLatticeBoneProxy()
```

AST · строки 336–338

```
337 Инициализирует — : FImplicitObject(EImplicitObject::DisableCollisions, ImplicitObjectType::Unknown)
338 Пустое тело функции.
```

<a id="sym-1413319"></a>

## Chaos::FWeightedLatticeBoneProxy::StaticType

Source/Runtime/Experimental/Chaos/Public/Chaos/WeightedLatticeImplicitObject.h, строка 340 · function

```
EImplicitObjectType Chaos::FWeightedLatticeBoneProxy::StaticType()
```

AST · строки 340–340

```
340 Возвращает ImplicitObjectType::Unknown
```

<a id="sym-1413320"></a>

## Chaos::FWeightedLatticeBoneProxy::PhiWithNormal

Source/Runtime/Experimental/Chaos/Public/Chaos/WeightedLatticeImplicitObject.h, строка 342 · function

```
FReal Chaos::FWeightedLatticeBoneProxy::PhiWithNormal(const FVec3 & x,FVec3 & Normal) const
```

AST · строки 342–345

```
344 Возвращает UE_BIG_NUMBER
```

<a id="sym-1413321"></a>

## Chaos::FWeightedLatticeBoneProxy::GetTypeHash

Source/Runtime/Experimental/Chaos/Public/Chaos/WeightedLatticeImplicitObject.h, строка 347 · function

```
uint32 Chaos::FWeightedLatticeBoneProxy::GetTypeHash() const
```

AST · строки 347–350

```
349 Возвращает 0
```

<a id="sym-1413322"></a>

## Chaos::FWeightedLatticeImplicitObject::FEmbeddingCoordinate::UndeformedPosition

Source/Runtime/Experimental/Chaos/Public/Chaos/WeightedLatticeImplicitObject.h, строка 355 · function

```
FVec3 Chaos::FWeightedLatticeImplicitObject::FEmbeddingCoordinate::UndeformedPosition(const TUniformGrid<FReal,3> & InGrid) const
```

Границы Ctags · строки 355–360

```
357 Объявляет — const TVec4<TVec3<int32>>& TetOffsets = TetrahedronOffsets();
358 Возвращает BarycentricCoordinate.X * InGrid.Node(CellIndex + TetOffsets[0]) + BarycentricCoordinate.Y * InGrid.Node(CellIndex + TetOffsets[1]) + BarycentricCoordinate.Z * InGrid.Node(CellIndex + TetOffsets[2]) + (1. - BarycentricCoordinate.X - BarycentricCoordinate.Y - BarycentricCoordinate.Z) * InGrid.Node(CellIndex + TetOffsets[3])
```

<a id="sym-1413323"></a>

## Chaos::FWeightedLatticeImplicitObject::FEmbeddingCoordinate::DeformedPosition

Source/Runtime/Experimental/Chaos/Public/Chaos/WeightedLatticeImplicitObject.h, строка 362 · function

```
FVec3 Chaos::FWeightedLatticeImplicitObject::FEmbeddingCoordinate::DeformedPosition(const TArrayND<FVec3,3> & InDeformedPoints) const
```

Границы Ctags · строки 362–368

```
364 Объявляет — const TVec4<TVec3<int32>>& TetOffsets = TetrahedronOffsets();
366 Возвращает BarycentricCoordinate.X * InDeformedPoints(CellIndex + TetOffsets[0]) + BarycentricCoordinate.Y * InDeformedPoints(CellIndex + TetOffsets[1]) + BarycentricCoordinate.Z * InDeformedPoints(CellIndex + TetOffsets[2]) + (1. - BarycentricCoordinate.X - BarycentricCoordinate.Y - BarycentricCoordinate.Z) * InDeformedPoints(CellIndex + TetOffsets[3])
```

<a id="sym-1413324"></a>

## Chaos::FWeightedLatticeImplicitObject::FEmbeddingCoordinate::GreatestInfluenceBone

Source/Runtime/Experimental/Chaos/Public/Chaos/WeightedLatticeImplicitObject.h, строка 370 · function

```
int32 Chaos::FWeightedLatticeImplicitObject::FEmbeddingCoordinate::GreatestInfluenceBone(const TArrayND<FWeightedLatticeInfluenceData,3> & InBoneData) const
```

Границы Ctags · строки 370–397

```
372 Если (!IsValid())
374   Возвращает INDEX_NONE
377 Объявляет — const TVec4<TVec3<int32>>& TetOffsets = TetrahedronOffsets();
378 Объявляет — int32 BoneIndex = INDEX_NONE;
379 Объявляет — const TVec4<float> BarycentricCoordinate4((float)BarycentricCoordinate.X, (float)BarycentricCoordinate.Y, (float)BarycentricCoordinate.Z, 1.f - (float)BarycentricCoordinate.X - (float)BarycentricCoordinate.Y - (float)BarycentricCoordinate.Z);
381 Объявляет — float LargestWeight = 0.f;
382 Цикл — for (int32 Coord = 0; Coord < 4; ++Coord)
384   Объявляет — const FWeightedLatticeInfluenceData& Influences = InBoneData(CellIndex + TetOffsets[Coord]);
385   Цикл — for (uint8 InfIndex = 0; InfIndex < Influences.NumInfluences; ++InfIndex)
387     Объявляет — const float Weight = BarycentricCoordinate4[Coord] * Influences.BoneWeights[InfIndex];
388     Если (Weight > LargestWeight)
390       Записывает в LargestWeight значение Weight
391       Записывает в BoneIndex значение Influences.BoneIndices[InfIndex]
396 Возвращает BoneIndex
```

<a id="sym-1413325"></a>

## Chaos::FWeightedLatticeImplicitObjectBuilder::CalcUsedBonesAndReIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/WeightedLatticeImplicitObject.h, строка 400 · function

```
void Chaos::FWeightedLatticeImplicitObjectBuilder::CalcUsedBonesAndReIndex(const FBoneIndexToBoneName & BoneIndexToBoneName,const FBoneIndexToReferenceTransform & BoneIndexToReferenceTransform)
```

AST · строки 400–435

```
402 Объявляет — TSet<uint16> UsedBoneSet;
403 Цикл — for (int32 Idx = 0; Idx < BoneData.Num(); ++Idx)
405   Объявляет — const FWeightedLatticeInfluenceData& Data = BoneData[Idx];
406   Цикл — for (uint8 InfIdx = 0; InfIdx < Data.NumInfluences; ++InfIdx)
408     Вызывает UsedBoneSet.Add(Data.BoneIndices[InfIdx])
411 Объявляет — const TArray<uint16> UsedBoneIndices = UsedBoneSet.Array();
412 Вызывает UsedBones.Reset()
413 Вызывает UsedBones.SetNumUninitialized(UsedBoneIndices.Num())
414 Вызывает ReferenceRelativeTransforms.Reset()
415 Вызывает ReferenceRelativeTransforms.SetNumUninitialized(UsedBoneIndices.Num())
417 Объявляет — const FTransform ReferenceRootTransform = (BoneIndexToReferenceTransform(INDEX_NONE)).Inverse();
419 Объявляет — TMap<uint16, uint16> UsedBoneReverseLookup;
420 Цикл — for (uint16 ArrayIdx = 0; ArrayIdx < (uint16)UsedBoneIndices.Num(); ++ArrayIdx)
422   Записывает в UsedBones[ArrayIdx] значение BoneIndexToBoneName(UsedBoneIndices[ArrayIdx])
423   Записывает в ReferenceRelativeTransforms[ArrayIdx] значение ReferenceRootTransform * BoneIndexToReferenceTransform(UsedBoneIndices[ArrayIdx])
424   Вызывает UsedBoneReverseLookup.Add(UsedBoneIndices[ArrayIdx], ArrayIdx)
427 Цикл — for (int32 Idx = 0; Idx < BoneData.Num(); ++Idx)
429   Объявляет — FWeightedLatticeInfluenceData& Data = BoneData[Idx];
430   Цикл — for (uint8 InfIdx = 0; InfIdx < Data.NumInfluences; ++InfIdx)
432     Записывает в Data.BoneIndices[InfIdx] значение UsedBoneReverseLookup[Data.BoneIndices[InfIdx]]
```

<a id="sym-1413326"></a>

## Chaos::FWeightedLatticeImplicitObjectBuilder::FinalizeInfluences

Source/Runtime/Experimental/Chaos/Public/Chaos/WeightedLatticeImplicitObject.h, строка 438 · function

```
void Chaos::FWeightedLatticeImplicitObjectBuilder::FinalizeInfluences(const FBoneIndexToBoneName & BoneIndexToBoneName,const FBoneIndexToReferenceTransform & BoneIndexToReferenceTransform)
```

AST · строки 438–444

```
440 Вызывает check(BuildStep == EBuildStep::GridValid)
441 Вызывает NormalizeBoneWeights()
442 Вызывает CalcUsedBonesAndReIndex(BoneIndexToBoneName, BoneIndexToReferenceTransform)
443 Записывает в BuildStep значение EBuildStep::InfluencesFinalized
```

<a id="sym-1413327"></a>

## Chaos::FWeightedLatticeImplicitObjectBuilder::Generate

Source/Runtime/Experimental/Chaos/Public/Chaos/WeightedLatticeImplicitObject.h, строка 447 · function

```
TRefCountPtr<TWeightedLatticeImplicitObject<TConcrete>> Chaos::FWeightedLatticeImplicitObjectBuilder::Generate(TRefCountPtr<TConcrete> && Object)
```

AST · строки 447–457

```
449 Вызывает check(BuildStep == EBuildStep::InfluencesFinalized)
451 Объявляет — TRefCountPtr<TWeightedLatticeImplicitObject<TConcrete>> Ret( new TWeightedLatticeImplicitObject<TConcrete>( MoveTemp(Object), MoveTemp(Grid), MoveTemp(BoneData), MoveTemp(UsedBones), MoveTemp(ReferenceRelativeTransforms)));
454 Записывает в BuildStep значение EBuildStep::Finished
456 Возвращает Ret
```

<a id="sym-1413328"></a>

## Chaos::Softs::FXPBDAnisotropicBendingConstraints::IsEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDAnisotropicBendingConstraints.h, строка 28 · function

```
bool Chaos::Softs::FXPBDAnisotropicBendingConstraints::IsEnabled(const FCollectionPropertyConstFacade & PropertyCollection)
```

Возвращает результат IsXPBDAnisoBendingStiffnessWarpEnabled с аргументами PropertyCollection, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает IsXPBDAnisoBendingStiffnessWarpEnabled(PropertyCollection, false)
```

<a id="sym-1413329"></a>

## Chaos::Softs::FXPBDAnisotropicBendingConstraints::FXPBDAnisotropicBendingConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDAnisotropicBendingConstraints.h, строка 33 · prototype

```
Chaos::Softs::FXPBDAnisotropicBendingConstraints::FXPBDAnisotropicBendingConstraints(const FSolverParticlesRange & InParticles,const FTriangleMesh & TriangleMesh,const TArray<TVec3<FVec2f>> & FaceVertexPatternPositions,const TMap<FString,TConstArrayView<FRealSingle>> & WeightMaps,const FCollectionPropertyConstFacade & PropertyCollection)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398935)

<a id="sym-1413330"></a>

## Chaos::Softs::FXPBDAnisotropicBendingConstraints::FXPBDAnisotropicBendingConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDAnisotropicBendingConstraints.h, строка 39 · prototype

```
Chaos::Softs::FXPBDAnisotropicBendingConstraints::FXPBDAnisotropicBendingConstraints(const FSolverParticles & InParticles,int32 InParticleOffset,int32 InParticleCount,const FTriangleMesh & TriangleMesh,const TArray<TVec3<FVec2f>> & FaceVertexPatternPositions,const TMap<FString,TConstArrayView<FRealSingle>> & WeightMaps,const FCollectionPropertyConstFacade & PropertyCollection)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398936)

<a id="sym-1413331"></a>

## Chaos::Softs::FXPBDAnisotropicBendingConstraints::FXPBDAnisotropicBendingConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDAnisotropicBendingConstraints.h, строка 47 · prototype

```
Chaos::Softs::FXPBDAnisotropicBendingConstraints::FXPBDAnisotropicBendingConstraints(const FSolverParticles & InParticles,int32 InParticleOffset,int32 InParticleCount,const FTriangleMesh & TriangleMesh,const TArray<TVec3<FVec2f>> & FaceVertexPatternPositions,const TConstArrayView<FRealSingle> & StiffnessWarpMultipliers,const TConstArrayView<FRealSingle> & StiffnessWeftMultipliers,const TConstArrayView<FRealSingle> & StiffnessBiasMultipliers,const TConstArrayView<FRealSingle> & BucklingRatioMultipliers,const TConstArrayView<FRealSingle> & BucklingStiffnessWarpMultipliers,const TConstArrayView<FRealSingle> & BucklingStiffnessWeftMultipliers,const TConstArrayView<FRealSingle> & BucklingStiffnessBiasMultipliers,const TConstArrayView<FRealSingle> & DampingMultipliers,const TConstArrayView<FRealSingle> & RestAngleMap,const FSolverVec2 & InStiffnessWarp,const FSolverVec2 & InStiffnessWeft,const FSolverVec2 & InStiffnessBias,const FSolverVec2 & InBucklingRatio,const FSolverVec2 & InBucklingStiffnessWarp,const FSolverVec2 & InBucklingStiffnessWeft,const FSolverVec2 & InBucklingStiffnessBias,const FSolverVec2 & InDampingRatio,const FSolverVec2 & RestAngleValue,ERestAngleConstructionType RestAngleConstructionType)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398937)

<a id="sym-1413332"></a>

## Chaos::Softs::FXPBDAnisotropicBendingConstraints::~FXPBDAnisotropicBendingConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDAnisotropicBendingConstraints.h, строка 72 · prototype

```
Chaos::Softs::FXPBDAnisotropicBendingConstraints::~FXPBDAnisotropicBendingConstraints()
```

Явное объявление · строки 72–72

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1413333"></a>

## Chaos::Softs::FXPBDAnisotropicBendingConstraints::Init

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDAnisotropicBendingConstraints.h, строка 75 · prototype

```
void Chaos::Softs::FXPBDAnisotropicBendingConstraints::Init(const SolverParticlesOrRange & InParticles)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398944)

<a id="sym-1413334"></a>

## Chaos::Softs::FXPBDAnisotropicBendingConstraints::SetProperties

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDAnisotropicBendingConstraints.h, строка 77 · prototype

```
void Chaos::Softs::FXPBDAnisotropicBendingConstraints::SetProperties(const FCollectionPropertyConstFacade & PropertyCollection,const TMap<FString,TConstArrayView<FRealSingle>> & WeightMaps)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398942)

<a id="sym-1413335"></a>

## Chaos::Softs::FXPBDAnisotropicBendingConstraints::ApplyProperties

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDAnisotropicBendingConstraints.h, строка 81 · function

```
void Chaos::Softs::FXPBDAnisotropicBendingConstraints::ApplyProperties(const FSolverReal,const int32)
```

Передаёт управление BucklingRatioWeighted.ApplyValues без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 81–84

```
83 Вызывает BucklingRatioWeighted.ApplyValues()
```

<a id="sym-1413336"></a>

## Chaos::Softs::FXPBDAnisotropicBendingConstraints::Apply

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDAnisotropicBendingConstraints.h, строка 87 · prototype

```
void Chaos::Softs::FXPBDAnisotropicBendingConstraints::Apply(SolverParticlesOrRange & Particles,const FSolverReal Dt) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398945)

<a id="sym-1413337"></a>

## Chaos::Softs::FXPBDAnisotropicBendingConstraints::GetConstraintsPerColorStartIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDAnisotropicBendingConstraints.h, строка 89 · function

```
const TArray<int32> & Chaos::Softs::FXPBDAnisotropicBendingConstraints::GetConstraintsPerColorStartIndex() const
```

Границы Ctags · строки 89–89

```
89 Возвращает ConstraintsPerColorStartIndex
```

<a id="sym-1413338"></a>

## Chaos::Softs::FXPBDAnisotropicBendingConstraints::GetWarpWeftBiasBaseMultipliers

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDAnisotropicBendingConstraints.h, строка 90 · function

```
const TArray<FSolverVec3> & Chaos::Softs::FXPBDAnisotropicBendingConstraints::GetWarpWeftBiasBaseMultipliers() const
```

Границы Ctags · строки 90–90

```
90 Возвращает WarpWeftBiasBaseMultipliers
```

<a id="sym-1413339"></a>

## Chaos::Softs::FXPBDAnisotropicBendingConstraints::AddAnisotropicBendingResidualAndHessian

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDAnisotropicBendingConstraints.h, строка 92 · prototype

```
void Chaos::Softs::FXPBDAnisotropicBendingConstraints::AddAnisotropicBendingResidualAndHessian(const FSolverParticlesRange & Particles,const int32 ConstraintIndex,const int32 ConstraintIndexLocal,const FSolverReal Dt,TVec3<FSolverReal> & ParticleResidual,Chaos::PMatrix<FSolverReal,3,3> & ParticleHessian)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398953)

<a id="sym-1413340"></a>

## Chaos::Softs::FXPBDAnisotropicBendingConstraints::AddAnisotropicBendingResidualAndHessian

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDAnisotropicBendingConstraints.h, строка 93 · prototype

```
void Chaos::Softs::FXPBDAnisotropicBendingConstraints::AddAnisotropicBendingResidualAndHessian(const FSolverParticles & Particles,const int32 ConstraintIndex,const int32 ConstraintIndexLocal,const FSolverReal Dt,TVec3<FSolverReal> & ParticleResidual,Chaos::PMatrix<FSolverReal,3,3> & ParticleHessian)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398954)

<a id="sym-1413341"></a>

## Chaos::Softs::FXPBDAnisotropicBendingConstraints::GetConstraintsArray

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDAnisotropicBendingConstraints.h, строка 95 · function

```
TArray<TArray<int32>> Chaos::Softs::FXPBDAnisotropicBendingConstraints::GetConstraintsArray() const
```

AST · строки 95–108

```
97 Объявляет — TArray<TArray<int32>> ConstraintsArray;
98 Вызывает ConstraintsArray.SetNum(Constraints.Num())
99 Цикл — for (int32 ConstraintIdx = 0; ConstraintIdx < Constraints.Num(); ConstraintIdx++)
101   Вызывает ConstraintsArray[ConstraintIdx].SetNum(4)
102   Цикл — for (int32 LocalIdx = 0; LocalIdx < 4; LocalIdx++)
104     Записывает в ConstraintsArray[ConstraintIdx][LocalIdx] значение Constraints[ConstraintIdx][LocalIdx]
107 Возвращает ConstraintsArray
```

<a id="sym-1413342"></a>

## Chaos::Softs::FXPBDAnisotropicBendingConstraints::AddInternalForceDifferential

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDAnisotropicBendingConstraints.h, строка 110 · prototype

```
void Chaos::Softs::FXPBDAnisotropicBendingConstraints::AddInternalForceDifferential(const FSolverParticlesRange & InParticles,const TArray<TVector<FSolverReal,3>> & DeltaParticles,TArray<TVector<FSolverReal,3>> & Ndf)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398955)

<a id="sym-1413343"></a>

## Chaos::Softs::FXPBDAnisotropicBendingConstraints::AddInternalForceDifferential

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDAnisotropicBendingConstraints.h, строка 111 · prototype

```
void Chaos::Softs::FXPBDAnisotropicBendingConstraints::AddInternalForceDifferential(const FSolverParticles & InParticles,const TArray<TVector<FSolverReal,3>> & DeltaParticles,TArray<TVector<FSolverReal,3>> & Ndf)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398957)

<a id="sym-1413344"></a>

## Chaos::Softs::FXPBDAnisotropicBendingConstraints::ResetRestLengths

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDAnisotropicBendingConstraints.h, строка 113 · function

```
void Chaos::Softs::FXPBDAnisotropicBendingConstraints::ResetRestLengths(const TConstArrayView<FSolverVec3> & Positions,const FCollectionPropertyConstFacade & PropertyCollection,const TMap<FString,TConstArrayView<FRealSingle>> & WeightMaps)
```

AST · строки 113–121

```
117 Вызывает CalculateRestAngles(Positions, ParticleOffset, ParticleCount, GetRestAngleMapFromCollection(WeightMaps, PropertyCollection), GetRestAngleValueFromCollection(PropertyCollection), (ERestAngleConstructionType)GetXPBDAnisoRestAngleType(PropertyCollection, (int32)ERestAngleConstructionType::Use3DRestAngles))
```

<a id="sym-1413345"></a>

## Chaos::Softs::FXPBDAnisotropicBendingConstraints::InitColor

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDAnisotropicBendingConstraints.h, строка 124 · prototype

```
void Chaos::Softs::FXPBDAnisotropicBendingConstraints::InitColor(const SolverParticlesOrRange & InParticles)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398941)

<a id="sym-1413346"></a>

## Chaos::Softs::FXPBDAnisotropicBendingConstraints::ApplyHelper

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDAnisotropicBendingConstraints.h, строка 126 · prototype

```
void Chaos::Softs::FXPBDAnisotropicBendingConstraints::ApplyHelper(SolverParticlesOrRange & Particles,const FSolverReal Dt,const int32 ConstraintIndex,const FSolverVec3 & ExpStiffnessValues,const FSolverVec3 & ExpBucklingStiffnessValues,const FSolverReal DampingRatioValue) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398943)

<a id="sym-1413347"></a>

## Chaos::Softs::FXPBDAnisotropicBendingConstraints::GenerateWarpWeftBiasBaseMultipliers

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDAnisotropicBendingConstraints.h, строка 129 · prototype

```
TArray<FSolverVec3> Chaos::Softs::FXPBDAnisotropicBendingConstraints::GenerateWarpWeftBiasBaseMultipliers(const TArray<TVec3<FVec2f>> & FaceVertexPatternPositions,const FTriangleMesh & TriangleMesh) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398938)

<a id="sym-1413348"></a>

## Chaos::Softs::FXPBDAnisotropicBendingConstraints::GetRestAngleMapFromCollection

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDAnisotropicBendingConstraints.h, строка 131 · function

```
TConstArrayView<FRealSingle> Chaos::Softs::FXPBDAnisotropicBendingConstraints::GetRestAngleMapFromCollection(const TMap<FString,TConstArrayView<FRealSingle>> & WeightMaps,const FCollectionPropertyConstFacade & PropertyCollection)
```

AST · строки 131–147

```
135 Объявляет — const ERestAngleConstructionType ConstructionType = (ERestAngleConstructionType)GetXPBDAnisoRestAngleType(PropertyCollection, (int32)ERestAngleConstructionType::Use3DRestAngles);
137 Выбор ветви — switch (ConstructionType)
139   Ветка default
140   Ветка ERestAngleConstructionType::Use3DRestAngles
141     Возвращает TConstArrayView<FRealSingle>()
142   Ветка ERestAngleConstructionType::FlatnessRatio
143     Возвращает WeightMaps.FindRef(GetXPBDAnisoFlatnessRatioString(PropertyCollection, XPBDAnisoFlatnessRatioName.ToString()))
144   Ветка ERestAngleConstructionType::ExplicitRestAngles
145     Возвращает WeightMaps.FindRef(GetXPBDAnisoRestAngleString(PropertyCollection, XPBDAnisoRestAngleName.ToString()))
```

<a id="sym-1413349"></a>

## Chaos::Softs::FXPBDAnisotropicBendingConstraints::GetRestAngleValueFromCollection

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDAnisotropicBendingConstraints.h, строка 149 · function

```
FSolverVec2 Chaos::Softs::FXPBDAnisotropicBendingConstraints::GetRestAngleValueFromCollection(const FCollectionPropertyConstFacade & PropertyCollection)
```

AST · строки 149–163

```
151 Объявляет — const ERestAngleConstructionType ConstructionType = (ERestAngleConstructionType)GetXPBDAnisoRestAngleType(PropertyCollection, (int32)ERestAngleConstructionType::Use3DRestAngles);
153 Выбор ветви — switch (ConstructionType)
155   Ветка default
156   Ветка ERestAngleConstructionType::Use3DRestAngles
157     Возвращает FSolverVec2(0.f)
158   Ветка ERestAngleConstructionType::FlatnessRatio
159     Возвращает FSolverVec2(GetWeightedFloatXPBDAnisoFlatnessRatio(PropertyCollection, 0.f))
160   Ветка ERestAngleConstructionType::ExplicitRestAngles
161     Возвращает FSolverVec2(GetWeightedFloatXPBDAnisoRestAngle(PropertyCollection, 0.f))
```

<a id="sym-1413350"></a>

## Chaos::Softs::FXPBDAnisotropicBendingConstraints::ComputeGradTheta

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDAnisotropicBendingConstraints.h, строка 164 · prototype

```
void Chaos::Softs::FXPBDAnisotropicBendingConstraints::ComputeGradTheta(const FSolverVec3 & X0,const FSolverVec3 & X1,const FSolverVec3 & X2,const FSolverVec3 & X3,const int32 Index,FSolverVec3 & dThetadx,FSolverReal & Theta)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398952)

<a id="sym-1413351"></a>

## Chaos::Softs::FXPBDAnisotropicBendingConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDAnisotropicBendingConstraints.h, строка 201 · prototype

```
Chaos::Softs::FXPBDAnisotropicBendingConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME(XPBDAnisoBendingStiffnessWarp,float)
```

[Одноимённые определения макроса](macros.md#macro-1909)

<a id="sym-1413352"></a>

## Chaos::Softs::FXPBDAnisotropicBendingConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDAnisotropicBendingConstraints.h, строка 202 · prototype

```
Chaos::Softs::FXPBDAnisotropicBendingConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME(XPBDAnisoBendingStiffnessWeft,float)
```

[Одноимённые определения макроса](macros.md#macro-1909)

<a id="sym-1413353"></a>

## Chaos::Softs::FXPBDAnisotropicBendingConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDAnisotropicBendingConstraints.h, строка 203 · prototype

```
Chaos::Softs::FXPBDAnisotropicBendingConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME(XPBDAnisoBendingStiffnessBias,float)
```

[Одноимённые определения макроса](macros.md#macro-1909)

<a id="sym-1413354"></a>

## Chaos::Softs::FXPBDAnisotropicBendingConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDAnisotropicBendingConstraints.h, строка 204 · prototype

```
Chaos::Softs::FXPBDAnisotropicBendingConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME(XPBDAnisoBendingDamping,float)
```

[Одноимённые определения макроса](macros.md#macro-1909)

<a id="sym-1413355"></a>

## Chaos::Softs::FXPBDAnisotropicBendingConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDAnisotropicBendingConstraints.h, строка 205 · prototype

```
Chaos::Softs::FXPBDAnisotropicBendingConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME(XPBDAnisoBucklingRatio,float)
```

[Одноимённые определения макроса](macros.md#macro-1909)

<a id="sym-1413356"></a>

## Chaos::Softs::FXPBDAnisotropicBendingConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDAnisotropicBendingConstraints.h, строка 206 · prototype

```
Chaos::Softs::FXPBDAnisotropicBendingConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME(XPBDAnisoBucklingStiffnessWarp,float)
```

[Одноимённые определения макроса](macros.md#macro-1909)

<a id="sym-1413357"></a>

## Chaos::Softs::FXPBDAnisotropicBendingConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDAnisotropicBendingConstraints.h, строка 207 · prototype

```
Chaos::Softs::FXPBDAnisotropicBendingConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME(XPBDAnisoBucklingStiffnessWeft,float)
```

[Одноимённые определения макроса](macros.md#macro-1909)

<a id="sym-1413358"></a>

## Chaos::Softs::FXPBDAnisotropicBendingConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDAnisotropicBendingConstraints.h, строка 208 · prototype

```
Chaos::Softs::FXPBDAnisotropicBendingConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME(XPBDAnisoBucklingStiffnessBias,float)
```

[Одноимённые определения макроса](macros.md#macro-1909)

<a id="sym-1413359"></a>

## Chaos::Softs::FXPBDAnisotropicBendingConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDAnisotropicBendingConstraints.h, строка 209 · prototype

```
Chaos::Softs::FXPBDAnisotropicBendingConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME(XPBDAnisoFlatnessRatio,float)
```

[Одноимённые определения макроса](macros.md#macro-1909)

<a id="sym-1413360"></a>

## Chaos::Softs::FXPBDAnisotropicBendingConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDAnisotropicBendingConstraints.h, строка 210 · prototype

```
Chaos::Softs::FXPBDAnisotropicBendingConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME(XPBDAnisoRestAngle,float)
```

[Одноимённые определения макроса](macros.md#macro-1909)

<a id="sym-1413361"></a>

## Chaos::Softs::FXPBDAnisotropicBendingConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDAnisotropicBendingConstraints.h, строка 211 · prototype

```
Chaos::Softs::FXPBDAnisotropicBendingConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME(XPBDAnisoRestAngleType,int32)
```

[Одноимённые определения макроса](macros.md#macro-1909)

<a id="sym-1413362"></a>

## Chaos::Softs::FXPBDAnisotropicEdgeSpringConstraints::FXPBDAnisotropicEdgeSpringConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDAnisotropicSpringConstraints.h, строка 33 · prototype

```
Chaos::Softs::FXPBDAnisotropicEdgeSpringConstraints::FXPBDAnisotropicEdgeSpringConstraints(const FSolverParticlesRange & Particles,const FTriangleMesh & TriangleMesh,const TArray<TVec3<FVec2f>> & FaceVertexPatternPositions,bool bUse3dRestLengths,bool bSavePreResizedSimPosition3D,const TArray<FVector3f> & PreResizedSimPosition3D,FSolverReal MeshScale,const TConstArrayView<FRealSingle> & StiffnessWarpMultipliers,const TConstArrayView<FRealSingle> & StiffnessWeftMultipliers,const TConstArrayView<FRealSingle> & StiffnessBiasMultipliers,const TConstArrayView<FRealSingle> & DampingMultipliers,const TConstArrayView<FRealSingle> & WarpScaleMultipliers,const TConstArrayView<FRealSingle> & WeftScaleMultipliers,const FSolverVec2 & InStiffnessWarp,const FSolverVec2 & InStiffnessWeft,const FSolverVec2 & InStiffnessBias,const FSolverVec2 & InDampingRatio,const FSolverVec2 & InWarpScale,const FSolverVec2 & InWeftScale)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398959)

<a id="sym-1413363"></a>

## Chaos::Softs::FXPBDAnisotropicEdgeSpringConstraints::FXPBDAnisotropicEdgeSpringConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDAnisotropicSpringConstraints.h, строка 54 · prototype

```
Chaos::Softs::FXPBDAnisotropicEdgeSpringConstraints::FXPBDAnisotropicEdgeSpringConstraints(const FSolverParticles & InParticles,int32 InParticleOffset,int32 InParticleCount,const FTriangleMesh & TriangleMesh,const TArray<TVec3<FVec2f>> & FaceVertexPatternPositions,bool bUse3dRestLengths,bool bSavePreResizedSimPosition3D,const TArray<FVector3f> & PreResizedSimPosition3D,FSolverReal MeshScale,const TConstArrayView<FRealSingle> & StiffnessWarpMultipliers,const TConstArrayView<FRealSingle> & StiffnessWeftMultipliers,const TConstArrayView<FRealSingle> & StiffnessBiasMultipliers,const TConstArrayView<FRealSingle> & DampingMultipliers,const TConstArrayView<FRealSingle> & WarpScaleMultipliers,const TConstArrayView<FRealSingle> & WeftScaleMultipliers,const FSolverVec2 & InStiffnessWarp,const FSolverVec2 & InStiffnessWeft,const FSolverVec2 & InStiffnessBias,const FSolverVec2 & InDampingRatio,const FSolverVec2 & InWarpScale,const FSolverVec2 & InWeftScale)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398960)

<a id="sym-1413364"></a>

## Chaos::Softs::FXPBDAnisotropicEdgeSpringConstraints::FXPBDAnisotropicEdgeSpringConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDAnisotropicSpringConstraints.h, строка 78 · prototype

```
Chaos::Softs::FXPBDAnisotropicEdgeSpringConstraints::FXPBDAnisotropicEdgeSpringConstraints(const FSolverParticlesRange & Particles,const FTriangleMesh & TriangleMesh,const TArray<TVec3<FVec2f>> & FaceVertexPatternPositions,bool bUse3dRestLengths,const TConstArrayView<FRealSingle> & StiffnessWarpMultipliers,const TConstArrayView<FRealSingle> & StiffnessWeftMultipliers,const TConstArrayView<FRealSingle> & StiffnessBiasMultipliers,const TConstArrayView<FRealSingle> & DampingMultipliers,const TConstArrayView<FRealSingle> & WarpScaleMultipliers,const TConstArrayView<FRealSingle> & WeftScaleMultipliers,const FSolverVec2 & InStiffnessWarp,const FSolverVec2 & InStiffnessWeft,const FSolverVec2 & InStiffnessBias,const FSolverVec2 & InDampingRatio,const FSolverVec2 & InWarpScale,const FSolverVec2 & InWeftScale)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398961)

<a id="sym-1413365"></a>

## Chaos::Softs::FXPBDAnisotropicEdgeSpringConstraints::FXPBDAnisotropicEdgeSpringConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDAnisotropicSpringConstraints.h, строка 97 · prototype

```
Chaos::Softs::FXPBDAnisotropicEdgeSpringConstraints::FXPBDAnisotropicEdgeSpringConstraints(const FSolverParticles & InParticles,int32 InParticleOffset,int32 InParticleCount,const FTriangleMesh & TriangleMesh,const TArray<TVec3<FVec2f>> & FaceVertexPatternPositions,bool bUse3dRestLengths,const TConstArrayView<FRealSingle> & StiffnessWarpMultipliers,const TConstArrayView<FRealSingle> & StiffnessWeftMultipliers,const TConstArrayView<FRealSingle> & StiffnessBiasMultipliers,const TConstArrayView<FRealSingle> & DampingMultipliers,const TConstArrayView<FRealSingle> & WarpScaleMultipliers,const TConstArrayView<FRealSingle> & WeftScaleMultipliers,const FSolverVec2 & InStiffnessWarp,const FSolverVec2 & InStiffnessWeft,const FSolverVec2 & InStiffnessBias,const FSolverVec2 & InDampingRatio,const FSolverVec2 & InWarpScale,const FSolverVec2 & InWeftScale)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398962)

<a id="sym-1413366"></a>

## Chaos::Softs::FXPBDAnisotropicEdgeSpringConstraints::~FXPBDAnisotropicEdgeSpringConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDAnisotropicSpringConstraints.h, строка 117 · prototype

```
Chaos::Softs::FXPBDAnisotropicEdgeSpringConstraints::~FXPBDAnisotropicEdgeSpringConstraints()
```

Явное объявление · строки 117–117

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1413367"></a>

## Chaos::Softs::FXPBDAnisotropicEdgeSpringConstraints::Init

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDAnisotropicSpringConstraints.h, строка 119 · function

```
void Chaos::Softs::FXPBDAnisotropicEdgeSpringConstraints::Init()
```

AST · строки 119–125

```
121 Вызывает Lambdas.Reset()
122 Вызывает Lambdas.AddZeroed(Constraints.Num())
123 Вызывает LambdasDamping.Reset()
124 Вызывает LambdasDamping.AddZeroed(Constraints.Num())
```

<a id="sym-1413368"></a>

## Chaos::Softs::FXPBDAnisotropicEdgeSpringConstraints::ApplyProperties

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDAnisotropicSpringConstraints.h, строка 128 · function

```
void Chaos::Softs::FXPBDAnisotropicEdgeSpringConstraints::ApplyProperties(const FSolverReal,const int32)
```

AST · строки 128–139

```
130 Объявляет — bool bWarpScaleChanged = false;
131 Вызывает WarpScale.ApplyValues(&bWarpScaleChanged)
132 Объявляет — bool bWeftScaleChanged = false;
133 Вызывает WeftScale.ApplyValues(&bWeftScaleChanged)
134 Если (bWarpScaleChanged || bWeftScaleChanged)
137   Вызывает UpdateDists()
```

<a id="sym-1413369"></a>

## Chaos::Softs::FXPBDAnisotropicEdgeSpringConstraints::Apply

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDAnisotropicSpringConstraints.h, строка 142 · prototype

```
void Chaos::Softs::FXPBDAnisotropicEdgeSpringConstraints::Apply(SolverParticlesOrRange & Particles,const FSolverReal Dt) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398969)

<a id="sym-1413370"></a>

## Chaos::Softs::FXPBDAnisotropicEdgeSpringConstraints::UpdateLinearSystem

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDAnisotropicSpringConstraints.h, строка 144 · prototype

```
void Chaos::Softs::FXPBDAnisotropicEdgeSpringConstraints::UpdateLinearSystem(const FSolverParticlesRange & Particles,const FSolverReal Dt,FEvolutionLinearSystem & LinearSystem) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398977)

<a id="sym-1413371"></a>

## Chaos::Softs::FXPBDAnisotropicEdgeSpringConstraints::GetConstraintsPerColorStartIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDAnisotropicSpringConstraints.h, строка 146 · function

```
const TArray<int32> & Chaos::Softs::FXPBDAnisotropicEdgeSpringConstraints::GetConstraintsPerColorStartIndex() const
```

Границы Ctags · строки 146–146

```
146 Возвращает ConstraintsPerColorStartIndex
```

<a id="sym-1413372"></a>

## Chaos::Softs::FXPBDAnisotropicEdgeSpringConstraints::GetWarpWeftBiasBaseMultipliers

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDAnisotropicSpringConstraints.h, строка 147 · function

```
const TArray<FSolverVec3> & Chaos::Softs::FXPBDAnisotropicEdgeSpringConstraints::GetWarpWeftBiasBaseMultipliers() const
```

Границы Ctags · строки 147–147

```
147 Возвращает WarpWeftBiasBaseMultipliers
```

<a id="sym-1413373"></a>

## Chaos::Softs::FXPBDAnisotropicEdgeSpringConstraints::ResetRestLengths

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDAnisotropicSpringConstraints.h, строка 149 · function

```
void Chaos::Softs::FXPBDAnisotropicEdgeSpringConstraints::ResetRestLengths(const TConstArrayView<FSolverVec3> & Positions)
```

AST · строки 149–153

```
151 Вызывает CalculateRestLengths(Positions, TArrayView<FSolverReal>(BaseDists))
152 Вызывает UpdateDists()
```

<a id="sym-1413374"></a>

## Chaos::Softs::FXPBDAnisotropicEdgeSpringConstraints::InitColor

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDAnisotropicSpringConstraints.h, строка 157 · prototype

```
void Chaos::Softs::FXPBDAnisotropicEdgeSpringConstraints::InitColor(const SolverParticlesOrRange & InParticles)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398966)

<a id="sym-1413375"></a>

## Chaos::Softs::FXPBDAnisotropicEdgeSpringConstraints::InitFromPatternData

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDAnisotropicSpringConstraints.h, строка 159 · prototype

```
void Chaos::Softs::FXPBDAnisotropicEdgeSpringConstraints::InitFromPatternData(int32 ParticlesSize,bool bUse3dRestLengths,const TArray<TVec3<FVec2f>> & FaceVertexPatternPositions,const FTriangleMesh & TriangleMesh,bool bSavePreResizedSimPosition3D,const TArray<FVector3f> & PreResizedSimPosition3D,FSolverReal MeshScale)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398963)

<a id="sym-1413376"></a>

## Chaos::Softs::FXPBDAnisotropicEdgeSpringConstraints::UpdateDists

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDAnisotropicSpringConstraints.h, строка 161 · prototype

```
void Chaos::Softs::FXPBDAnisotropicEdgeSpringConstraints::UpdateDists()
```

[Разбор связанной реализации](symbols-1399.md#sym-1398967)

<a id="sym-1413377"></a>

## Chaos::Softs::FXPBDAnisotropicEdgeSpringConstraints::ApplyHelper

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDAnisotropicSpringConstraints.h, строка 164 · prototype

```
void Chaos::Softs::FXPBDAnisotropicEdgeSpringConstraints::ApplyHelper(SolverParticlesOrRange & Particles,const FSolverReal Dt,const int32 ConstraintIndex,const FSolverVec3 & StiffnessValue,const FSolverReal DampingRatioValue) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398968)

<a id="sym-1413378"></a>

## Chaos::Softs::FXPBDAnisotropicAxialSpringConstraints::FXPBDAnisotropicAxialSpringConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDAnisotropicSpringConstraints.h, строка 201 · prototype

```
Chaos::Softs::FXPBDAnisotropicAxialSpringConstraints::FXPBDAnisotropicAxialSpringConstraints(const FSolverParticlesRange & Particles,const FTriangleMesh & TriangleMesh,const TArray<TVec3<FVec2f>> & FaceVertexPatternPositions,bool bUse3dRestLengths,bool bSavePreResizedSimPosition3D,const TArray<FVector3f> & PreResizedSimPosition3D,FSolverReal MeshScale,const TConstArrayView<FRealSingle> & StiffnessWarpMultipliers,const TConstArrayView<FRealSingle> & StiffnessWeftMultipliers,const TConstArrayView<FRealSingle> & StiffnessBiasMultipliers,const TConstArrayView<FRealSingle> & DampingMultipliers,const TConstArrayView<FRealSingle> & WarpScaleMultipliers,const TConstArrayView<FRealSingle> & WeftScaleMultipliers,const FSolverVec2 & InStiffnessWarp,const FSolverVec2 & InStiffnessWeft,const FSolverVec2 & InStiffnessBias,const FSolverVec2 & InDampingRatio,const FSolverVec2 & InWarpScale,const FSolverVec2 & InWeftScale)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398980)

<a id="sym-1413379"></a>

## Chaos::Softs::FXPBDAnisotropicAxialSpringConstraints::FXPBDAnisotropicAxialSpringConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDAnisotropicSpringConstraints.h, строка 222 · prototype

```
Chaos::Softs::FXPBDAnisotropicAxialSpringConstraints::FXPBDAnisotropicAxialSpringConstraints(const FSolverParticles & InParticles,int32 InParticleOffset,int32 InParticleCount,const FTriangleMesh & TriangleMesh,const TArray<TVec3<FVec2f>> & FaceVertexPatternPositions,bool bUse3dRestLengths,bool bSavePreResizedSimPosition3D,const TArray<FVector3f> & PreResizedSimPosition3D,FSolverReal MeshScale,const TConstArrayView<FRealSingle> & StiffnessWarpMultipliers,const TConstArrayView<FRealSingle> & StiffnessWeftMultipliers,const TConstArrayView<FRealSingle> & StiffnessBiasMultipliers,const TConstArrayView<FRealSingle> & DampingMultipliers,const TConstArrayView<FRealSingle> & WarpScaleMultipliers,const TConstArrayView<FRealSingle> & WeftScaleMultipliers,const FSolverVec2 & InStiffnessWarp,const FSolverVec2 & InStiffnessWeft,const FSolverVec2 & InStiffnessBias,const FSolverVec2 & InDampingRatio,const FSolverVec2 & InWarpScale,const FSolverVec2 & InWeftScale)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398981)

<a id="sym-1413380"></a>

## Chaos::Softs::FXPBDAnisotropicAxialSpringConstraints::FXPBDAnisotropicAxialSpringConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDAnisotropicSpringConstraints.h, строка 246 · prototype

```
Chaos::Softs::FXPBDAnisotropicAxialSpringConstraints::FXPBDAnisotropicAxialSpringConstraints(const FSolverParticlesRange & Particles,const FTriangleMesh & TriangleMesh,const TArray<TVec3<FVec2f>> & FaceVertexPatternPositions,bool bUse3dRestLengths,const TConstArrayView<FRealSingle> & StiffnessWarpMultipliers,const TConstArrayView<FRealSingle> & StiffnessWeftMultipliers,const TConstArrayView<FRealSingle> & StiffnessBiasMultipliers,const TConstArrayView<FRealSingle> & DampingMultipliers,const TConstArrayView<FRealSingle> & WarpScaleMultipliers,const TConstArrayView<FRealSingle> & WeftScaleMultipliers,const FSolverVec2 & InStiffnessWarp,const FSolverVec2 & InStiffnessWeft,const FSolverVec2 & InStiffnessBias,const FSolverVec2 & InDampingRatio,const FSolverVec2 & InWarpScale,const FSolverVec2 & InWeftScale)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398982)

<a id="sym-1413381"></a>

## Chaos::Softs::FXPBDAnisotropicAxialSpringConstraints::FXPBDAnisotropicAxialSpringConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDAnisotropicSpringConstraints.h, строка 265 · prototype

```
Chaos::Softs::FXPBDAnisotropicAxialSpringConstraints::FXPBDAnisotropicAxialSpringConstraints(const FSolverParticles & InParticles,int32 InParticleOffset,int32 InParticleCount,const FTriangleMesh & TriangleMesh,const TArray<TVec3<FVec2f>> & FaceVertexPatternPositions,bool bUse3dRestLengths,const TConstArrayView<FRealSingle> & StiffnessWarpMultipliers,const TConstArrayView<FRealSingle> & StiffnessWeftMultipliers,const TConstArrayView<FRealSingle> & StiffnessBiasMultipliers,const TConstArrayView<FRealSingle> & DampingMultipliers,const TConstArrayView<FRealSingle> & WarpScaleMultipliers,const TConstArrayView<FRealSingle> & WeftScaleMultipliers,const FSolverVec2 & InStiffnessWarp,const FSolverVec2 & InStiffnessWeft,const FSolverVec2 & InStiffnessBias,const FSolverVec2 & InDampingRatio,const FSolverVec2 & InWarpScale,const FSolverVec2 & InWeftScale)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398983)

<a id="sym-1413382"></a>

## Chaos::Softs::FXPBDAnisotropicAxialSpringConstraints::~FXPBDAnisotropicAxialSpringConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDAnisotropicSpringConstraints.h, строка 285 · prototype

```
Chaos::Softs::FXPBDAnisotropicAxialSpringConstraints::~FXPBDAnisotropicAxialSpringConstraints()
```

Явное объявление · строки 285–285

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1413383"></a>

## Chaos::Softs::FXPBDAnisotropicAxialSpringConstraints::Init

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDAnisotropicSpringConstraints.h, строка 287 · function

```
void Chaos::Softs::FXPBDAnisotropicAxialSpringConstraints::Init()
```

AST · строки 287–293

```
289 Вызывает Lambdas.Reset()
290 Вызывает Lambdas.AddZeroed(Constraints.Num())
291 Вызывает LambdasDamping.Reset()
292 Вызывает LambdasDamping.AddZeroed(Constraints.Num())
```

<a id="sym-1413384"></a>

## Chaos::Softs::FXPBDAnisotropicAxialSpringConstraints::ApplyProperties

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDAnisotropicSpringConstraints.h, строка 296 · function

```
void Chaos::Softs::FXPBDAnisotropicAxialSpringConstraints::ApplyProperties(const FSolverReal,const int32)
```

AST · строки 296–307

```
298 Объявляет — bool bWarpScaleChanged = false;
299 Вызывает WarpScale.ApplyValues(&bWarpScaleChanged)
300 Объявляет — bool bWeftScaleChanged = false;
301 Вызывает WeftScale.ApplyValues(&bWeftScaleChanged)
302 Если (bWarpScaleChanged || bWeftScaleChanged)
305   Вызывает UpdateDists()
```

<a id="sym-1413385"></a>

## Chaos::Softs::FXPBDAnisotropicAxialSpringConstraints::Apply

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDAnisotropicSpringConstraints.h, строка 310 · prototype

```
void Chaos::Softs::FXPBDAnisotropicAxialSpringConstraints::Apply(SolverParticlesOrRange & Particles,const FSolverReal Dt) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398990)

<a id="sym-1413386"></a>

## Chaos::Softs::FXPBDAnisotropicAxialSpringConstraints::UpdateLinearSystem

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDAnisotropicSpringConstraints.h, строка 312 · prototype

```
void Chaos::Softs::FXPBDAnisotropicAxialSpringConstraints::UpdateLinearSystem(const FSolverParticlesRange & Particles,const FSolverReal Dt,FEvolutionLinearSystem & LinearSystem) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398998)

<a id="sym-1413387"></a>

## Chaos::Softs::FXPBDAnisotropicAxialSpringConstraints::GetConstraintsPerColorStartIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDAnisotropicSpringConstraints.h, строка 314 · function

```
const TArray<int32> & Chaos::Softs::FXPBDAnisotropicAxialSpringConstraints::GetConstraintsPerColorStartIndex() const
```

Границы Ctags · строки 314–314

```
314 Возвращает ConstraintsPerColorStartIndex
```

<a id="sym-1413388"></a>

## Chaos::Softs::FXPBDAnisotropicAxialSpringConstraints::GetWarpWeftBiasBaseMultipliers

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDAnisotropicSpringConstraints.h, строка 315 · function

```
const TArray<FSolverVec3> & Chaos::Softs::FXPBDAnisotropicAxialSpringConstraints::GetWarpWeftBiasBaseMultipliers() const
```

Границы Ctags · строки 315–315

```
315 Возвращает WarpWeftBiasBaseMultipliers
```

<a id="sym-1413389"></a>

## Chaos::Softs::FXPBDAnisotropicAxialSpringConstraints::ResetRestLengths

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDAnisotropicSpringConstraints.h, строка 317 · function

```
void Chaos::Softs::FXPBDAnisotropicAxialSpringConstraints::ResetRestLengths(const TConstArrayView<FSolverVec3> & Positions)
```

AST · строки 317–321

```
319 Вызывает CalculateRestLengths(Positions, TArrayView<FSolverReal>(BaseDists))
320 Вызывает UpdateDists()
```

<a id="sym-1413390"></a>

## Chaos::Softs::FXPBDAnisotropicAxialSpringConstraints::InitColor

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDAnisotropicSpringConstraints.h, строка 325 · prototype

```
void Chaos::Softs::FXPBDAnisotropicAxialSpringConstraints::InitColor(const SolverParticlesOrRange & InParticles)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398987)

<a id="sym-1413391"></a>

## Chaos::Softs::FXPBDAnisotropicAxialSpringConstraints::InitFromPatternData

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDAnisotropicSpringConstraints.h, строка 327 · prototype

```
void Chaos::Softs::FXPBDAnisotropicAxialSpringConstraints::InitFromPatternData(int32 ParticlesSize,bool bUse3dRestLengths,const TArray<TVec3<FVec2f>> & FaceVertexPatternPositions,const FTriangleMesh & TriangleMesh,bool bSavePreResizedSimPosition3D,const TArray<FVector3f> & PreResizedSimPosition3D,FSolverReal MeshScale)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398984)

<a id="sym-1413392"></a>

## Chaos::Softs::FXPBDAnisotropicAxialSpringConstraints::UpdateDists

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDAnisotropicSpringConstraints.h, строка 329 · prototype

```
void Chaos::Softs::FXPBDAnisotropicAxialSpringConstraints::UpdateDists()
```

[Разбор связанной реализации](symbols-1399.md#sym-1398988)

<a id="sym-1413393"></a>

## Chaos::Softs::FXPBDAnisotropicAxialSpringConstraints::ApplyHelper

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDAnisotropicSpringConstraints.h, строка 332 · prototype

```
void Chaos::Softs::FXPBDAnisotropicAxialSpringConstraints::ApplyHelper(SolverParticlesOrRange & Particles,const FSolverReal Dt,const int32 ConstraintIndex,const FSolverVec3 & StiffnessValue,const FSolverReal DampingRatioValue) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398989)

<a id="sym-1413394"></a>

## Chaos::Softs::FXPBDAnisotropicSpringConstraints::IsEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDAnisotropicSpringConstraints.h, строка 367 · function

```
bool Chaos::Softs::FXPBDAnisotropicSpringConstraints::IsEnabled(const FCollectionPropertyConstFacade & PropertyCollection)
```

Возвращает результат IsXPBDAnisoSpringStiffnessWarpEnabled с аргументами PropertyCollection, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 367–370

```
369 Возвращает IsXPBDAnisoSpringStiffnessWarpEnabled(PropertyCollection, false)
```

<a id="sym-1413395"></a>

## Chaos::Softs::FXPBDAnisotropicSpringConstraints::FXPBDAnisotropicSpringConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDAnisotropicSpringConstraints.h, строка 372 · function

```
Chaos::Softs::FXPBDAnisotropicSpringConstraints::FXPBDAnisotropicSpringConstraints(const FSolverParticlesRange & Particles,const FTriangleMesh & TriangleMesh,const TArray<TVec3<FVec2f>> & FaceVertexPatternPositions,const TMap<FString,TConstArrayView<FRealSingle>> & WeightMaps,const FCollectionPropertyConstFacade & PropertyCollection,const TArray<FVector3f> & PreResizedSimPosition3D,Softs::FSolverReal MeshScale)
```

AST · строки 372–428

```
380 Инициализирует — : EdgeConstraints( Particles, TriangleMesh, FaceVertexPatternPositions, GetXPBDAnisoSpringUse3dRestLengths(PropertyCollection, bDefaultUse3dRestLengths), GetSavePreResizedSimPosition3D(PropertyCollection, bDefaultSavePreResizedSimPosition3D), PreResizedSimPosition3D, MeshScale, WeightMaps.FindRef(GetXPBDAnisoSpringStiffnessWarpString(PropertyCollection, XPBDAnisoSpringStiffnessWarpName.ToString())), WeightMaps.FindRef(GetXPBDAnisoSpringStiffnessWeftString(PropertyCollection, XPBDAnisoSpringStiffnessWeftName.ToString())), WeightMaps.FindRef(GetXPBDAnisoSpringStiffnessBiasString(PropertyCollection, XPBDAnisoSpringStiffnessBiasName.ToString())), WeightMaps.FindRef(GetXPBDAnisoSpringDampingString(PropertyCollection, XPBDAnisoSpringDampingName.ToString())), WeightMaps.FindRef(GetXPBDAnisoSpringWarpScaleString(PropertyCollection, XPBDAnisoSpringWarpScaleName.ToString())), WeightMaps.FindRef(GetXPBDAnisoSpringWeftScaleString(PropertyCollection, XPBDAnisoSpringWeftScaleName.ToString())), FSolverVec2(GetWeightedFloatXPBDAnisoSpringStiffnessWarp(PropertyCollection, DefaultStiffness)), FSolverVec2(GetWeightedFloatXPBDAnisoSpringStiffnessWeft(PropertyCollection, DefaultStiffness)), FSolverVec2(GetWeightedFloatXPBDAnisoSpringStiffnessBias(PropertyCollection, DefaultStiffness)), FSolverVec2(GetWeightedFloatXPBDAnisoSpringDamping(PropertyCollection, DefaultDamping)), FSolverVec2(GetWeightedFloatXPBDAnisoSpringWarpScale(PropertyCollection, DefaultWarpWeftScale)), FSolverVec2(GetWeightedFloatXPBDAnisoSpringWeftScale(PropertyCollection, DefaultWarpWeftScale))) , AxialConstraints( Particles, TriangleMesh, FaceVertexPatternPositions, GetXPBDAnisoSpringUse3dRestLengths(PropertyCollection, bDefaultUse3dRestLengths), GetSavePreResizedSimPosition3D(PropertyCollection, bDefaultSavePreResizedSimPosition3D), PreResizedSimPosition3D, MeshScale, WeightMaps.FindRef(GetXPBDAnisoSpringStiffnessWarpString(PropertyCollection, XPBDAnisoSpringStiffnessWarpName.ToString())), WeightMaps.FindRef(GetXPBDAnisoSpringStiffnessWeftString(PropertyCollection, XPBDAnisoSpringStiffnessWeftName.ToString())), WeightMaps.FindRef(GetXPBDAnisoSpringStiffnessBiasString(PropertyCollection, XPBDAnisoSpringStiffnessBiasName.ToString())), WeightMaps.FindRef(GetXPBDAnisoSpringDampingString(PropertyCollection, XPBDAnisoSpringDampingName.ToString())), WeightMaps.FindRef(GetXPBDAnisoSpringWarpScaleString(PropertyCollection, XPBDAnisoSpringWarpScaleName.ToString())), WeightMaps.FindRef(GetXPBDAnisoSpringWeftScaleString(PropertyCollection, XPBDAnisoSpringWeftScaleName.ToString())), FSolverVec2(GetWeightedFloatXPBDAnisoSpringStiffnessWarp(PropertyCollection, DefaultStiffness)), FSolverVec2(GetWeightedFloatXPBDAnisoSpringStiffnessWeft(PropertyCollection, DefaultStiffness)), FSolverVec2(GetWeightedFloatXPBDAnisoSpringStiffnessBias(PropertyCollection, DefaultStiffness)), FSolverVec2(GetWeightedFloatXPBDAnisoSpringDamping(PropertyCollection, DefaultDamping)), FSolverVec2(GetWeightedFloatXPBDAnisoSpringWarpScale(PropertyCollection, DefaultWarpWeftScale)), FSolverVec2(GetWeightedFloatXPBDAnisoSpringWeftScale(PropertyCollection, DefaultWarpWeftScale))) , XPBDAnisoSpringUse3dRestLengthsIndex(PropertyCollection) , XPBDAnisoSpringStiffnessWarpIndex(PropertyCollection) , XPBDAnisoSpringStiffnessWeftIndex(PropertyCollection) , XPBDAnisoSpringStiffnessBiasIndex(PropertyCollection) , XPBDAnisoSpringDampingIndex(PropertyCollection) , XPBDAnisoSpringWarpScaleIndex(PropertyCollection) , XPBDAnisoSpringWeftScaleIndex(PropertyCollection) , SavePreResizedSimPosition3DIndex(PropertyCollection)
428 Пустое тело функции.
```

<a id="sym-1413396"></a>

## Chaos::Softs::FXPBDAnisotropicSpringConstraints::FXPBDAnisotropicSpringConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDAnisotropicSpringConstraints.h, строка 430 · function

```
Chaos::Softs::FXPBDAnisotropicSpringConstraints::FXPBDAnisotropicSpringConstraints(const FSolverParticles & InParticles,int32 InParticleOffset,int32 InParticleCount,const FTriangleMesh & TriangleMesh,const TArray<TVec3<FVec2f>> & FaceVertexPatternPositions,const TMap<FString,TConstArrayView<FRealSingle>> & WeightMaps,const FCollectionPropertyConstFacade & PropertyCollection,const TArray<FVector3f> & PreResizedSimPosition3D,Softs::FSolverReal MeshScale)
```

AST · строки 430–492

```
440 Инициализирует — : EdgeConstraints( InParticles, InParticleOffset, InParticleCount, TriangleMesh, FaceVertexPatternPositions, GetXPBDAnisoSpringUse3dRestLengths(PropertyCollection, bDefaultUse3dRestLengths), GetSavePreResizedSimPosition3D(PropertyCollection, bDefaultSavePreResizedSimPosition3D), PreResizedSimPosition3D, MeshScale, WeightMaps.FindRef(GetXPBDAnisoSpringStiffnessWarpString(PropertyCollection, XPBDAnisoSpringStiffnessWarpName.ToString())), WeightMaps.FindRef(GetXPBDAnisoSpringStiffnessWeftString(PropertyCollection, XPBDAnisoSpringStiffnessWeftName.ToString())), WeightMaps.FindRef(GetXPBDAnisoSpringStiffnessBiasString(PropertyCollection, XPBDAnisoSpringStiffnessBiasName.ToString())), WeightMaps.FindRef(GetXPBDAnisoSpringDampingString(PropertyCollection, XPBDAnisoSpringDampingName.ToString())), WeightMaps.FindRef(GetXPBDAnisoSpringWarpScaleString(PropertyCollection, XPBDAnisoSpringWarpScaleName.ToString())), WeightMaps.FindRef(GetXPBDAnisoSpringWeftScaleString(PropertyCollection, XPBDAnisoSpringWeftScaleName.ToString())), FSolverVec2(GetWeightedFloatXPBDAnisoSpringStiffnessWarp(PropertyCollection, DefaultStiffness)), FSolverVec2(GetWeightedFloatXPBDAnisoSpringStiffnessWeft(PropertyCollection, DefaultStiffness)), FSolverVec2(GetWeightedFloatXPBDAnisoSpringStiffnessBias(PropertyCollection, DefaultStiffness)), FSolverVec2(GetWeightedFloatXPBDAnisoSpringDamping(PropertyCollection, DefaultDamping)), FSolverVec2(GetWeightedFloatXPBDAnisoSpringWarpScale(PropertyCollection, DefaultWarpWeftScale)), FSolverVec2(GetWeightedFloatXPBDAnisoSpringWeftScale(PropertyCollection, DefaultWarpWeftScale))) , AxialConstraints( InParticles, InParticleOffset, InParticleCount, TriangleMesh, FaceVertexPatternPositions, GetXPBDAnisoSpringUse3dRestLengths(PropertyCollection, bDefaultUse3dRestLengths), GetSavePreResizedSimPosition3D(PropertyCollection, bDefaultSavePreResizedSimPosition3D), PreResizedSimPosition3D, MeshScale, WeightMaps.FindRef(GetXPBDAnisoSpringStiffnessWarpString(PropertyCollection, XPBDAnisoSpringStiffnessWarpName.ToString())), WeightMaps.FindRef(GetXPBDAnisoSpringStiffnessWeftString(PropertyCollection, XPBDAnisoSpringStiffnessWeftName.ToString())), WeightMaps.FindRef(GetXPBDAnisoSpringStiffnessBiasString(PropertyCollection, XPBDAnisoSpringStiffnessBiasName.ToString())), WeightMaps.FindRef(GetXPBDAnisoSpringDampingString(PropertyCollection, XPBDAnisoSpringDampingName.ToString())), WeightMaps.FindRef(GetXPBDAnisoSpringWarpScaleString(PropertyCollection, XPBDAnisoSpringWarpScaleName.ToString())), WeightMaps.FindRef(GetXPBDAnisoSpringWeftScaleString(PropertyCollection, XPBDAnisoSpringWeftScaleName.ToString())), FSolverVec2(GetWeightedFloatXPBDAnisoSpringStiffnessWarp(PropertyCollection, DefaultStiffness)), FSolverVec2(GetWeightedFloatXPBDAnisoSpringStiffnessWeft(PropertyCollection, DefaultStiffness)), FSolverVec2(GetWeightedFloatXPBDAnisoSpringStiffnessBias(PropertyCollection, DefaultStiffness)), FSolverVec2(GetWeightedFloatXPBDAnisoSpringDamping(PropertyCollection, DefaultDamping)), FSolverVec2(GetWeightedFloatXPBDAnisoSpringWarpScale(PropertyCollection, DefaultWarpWeftScale)), FSolverVec2(GetWeightedFloatXPBDAnisoSpringWeftScale(PropertyCollection, DefaultWarpWeftScale))) , XPBDAnisoSpringUse3dRestLengthsIndex(PropertyCollection) , XPBDAnisoSpringStiffnessWarpIndex(PropertyCollection) , XPBDAnisoSpringStiffnessWeftIndex(PropertyCollection) , XPBDAnisoSpringStiffnessBiasIndex(PropertyCollection) , XPBDAnisoSpringDampingIndex(PropertyCollection) , XPBDAnisoSpringWarpScaleIndex(PropertyCollection) , XPBDAnisoSpringWeftScaleIndex(PropertyCollection) , SavePreResizedSimPosition3DIndex(PropertyCollection)
492 Пустое тело функции.
```

<a id="sym-1413397"></a>

## Chaos::Softs::FXPBDAnisotropicSpringConstraints::SetProperties

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDAnisotropicSpringConstraints.h, строка 494 · prototype

```
void Chaos::Softs::FXPBDAnisotropicSpringConstraints::SetProperties(const FCollectionPropertyConstFacade & PropertyCollection,const TMap<FString,TConstArrayView<FRealSingle>> & WeightMaps)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399001)

<a id="sym-1413398"></a>

## Chaos::Softs::FXPBDAnisotropicSpringConstraints::ApplyProperties

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDAnisotropicSpringConstraints.h, строка 499 · function

```
void Chaos::Softs::FXPBDAnisotropicSpringConstraints::ApplyProperties(const FSolverReal Dt,const int32 NumIterations)
```

AST · строки 499–503

```
501 Вызывает EdgeConstraints.ApplyProperties(Dt, NumIterations)
502 Вызывает AxialConstraints.ApplyProperties(Dt, NumIterations)
```

<a id="sym-1413399"></a>

## Chaos::Softs::FXPBDAnisotropicSpringConstraints::Init

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDAnisotropicSpringConstraints.h, строка 505 · function

```
void Chaos::Softs::FXPBDAnisotropicSpringConstraints::Init()
```

AST · строки 505–509

```
507 Вызывает EdgeConstraints.Init()
508 Вызывает AxialConstraints.Init()
```

<a id="sym-1413400"></a>

## Chaos::Softs::FXPBDAnisotropicSpringConstraints::GetEdgeConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDAnisotropicSpringConstraints.h, строка 511 · function

```
const FXPBDAnisotropicEdgeSpringConstraints & Chaos::Softs::FXPBDAnisotropicSpringConstraints::GetEdgeConstraints() const
```

Границы Ctags · строки 511–511

```
511 Возвращает EdgeConstraints
```

<a id="sym-1413401"></a>

## Chaos::Softs::FXPBDAnisotropicSpringConstraints::GetAxialConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDAnisotropicSpringConstraints.h, строка 512 · function

```
const FXPBDAnisotropicAxialSpringConstraints & Chaos::Softs::FXPBDAnisotropicSpringConstraints::GetAxialConstraints() const
```

Границы Ctags · строки 512–512

```
512 Возвращает AxialConstraints
```

<a id="sym-1413402"></a>

## Chaos::Softs::FXPBDAnisotropicSpringConstraints::ResetRestLengths

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDAnisotropicSpringConstraints.h, строка 514 · function

```
void Chaos::Softs::FXPBDAnisotropicSpringConstraints::ResetRestLengths(const TConstArrayView<FSolverVec3> & Positions)
```

AST · строки 514–518

```
516 Вызывает EdgeConstraints.ResetRestLengths(Positions)
517 Вызывает AxialConstraints.ResetRestLengths(Positions)
```

<a id="sym-1413403"></a>

## Chaos::Softs::FXPBDAnisotropicSpringConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDAnisotropicSpringConstraints.h, строка 524 · prototype

```
Chaos::Softs::FXPBDAnisotropicSpringConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME(XPBDAnisoSpringUse3dRestLengths,bool)
```

[Одноимённые определения макроса](macros.md#macro-1909)

<a id="sym-1413404"></a>

## Chaos::Softs::FXPBDAnisotropicSpringConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDAnisotropicSpringConstraints.h, строка 525 · prototype

```
Chaos::Softs::FXPBDAnisotropicSpringConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME(XPBDAnisoSpringStiffnessWarp,float)
```

[Одноимённые определения макроса](macros.md#macro-1909)

<a id="sym-1413405"></a>

## Chaos::Softs::FXPBDAnisotropicSpringConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDAnisotropicSpringConstraints.h, строка 526 · prototype

```
Chaos::Softs::FXPBDAnisotropicSpringConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME(XPBDAnisoSpringStiffnessWeft,float)
```

[Одноимённые определения макроса](macros.md#macro-1909)

<a id="sym-1413406"></a>

## Chaos::Softs::FXPBDAnisotropicSpringConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDAnisotropicSpringConstraints.h, строка 527 · prototype

```
Chaos::Softs::FXPBDAnisotropicSpringConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME(XPBDAnisoSpringStiffnessBias,float)
```

[Одноимённые определения макроса](macros.md#macro-1909)

<a id="sym-1413407"></a>

## Chaos::Softs::FXPBDAnisotropicSpringConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDAnisotropicSpringConstraints.h, строка 528 · prototype

```
Chaos::Softs::FXPBDAnisotropicSpringConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME(XPBDAnisoSpringDamping,float)
```

[Одноимённые определения макроса](macros.md#macro-1909)

<a id="sym-1413408"></a>

## Chaos::Softs::FXPBDAnisotropicSpringConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDAnisotropicSpringConstraints.h, строка 529 · prototype

```
Chaos::Softs::FXPBDAnisotropicSpringConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME(XPBDAnisoSpringWarpScale,float)
```

[Одноимённые определения макроса](macros.md#macro-1909)

<a id="sym-1413409"></a>

## Chaos::Softs::FXPBDAnisotropicSpringConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDAnisotropicSpringConstraints.h, строка 530 · prototype

```
Chaos::Softs::FXPBDAnisotropicSpringConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME(XPBDAnisoSpringWeftScale,float)
```

[Одноимённые определения макроса](macros.md#macro-1909)

<a id="sym-1413410"></a>

## Chaos::Softs::FXPBDAnisotropicSpringConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDAnisotropicSpringConstraints.h, строка 531 · prototype

```
Chaos::Softs::FXPBDAnisotropicSpringConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME(SavePreResizedSimPosition3D,bool)
```

[Одноимённые определения макроса](macros.md#macro-1909)

<a id="sym-1413411"></a>

## Chaos::Softs::FXPBDAxialSpringConstraints::FXPBDAxialSpringConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDAxialSpringConstraints.h, строка 22 · function

```
Chaos::Softs::FXPBDAxialSpringConstraints::FXPBDAxialSpringConstraints(const FSolverParticlesRange & Particles,const TArray<TVec3<int32>> & InConstraints,const TConstArrayView<FRealSingle> & StiffnessMultipliers,const FSolverVec2 & InStiffness,bool bTrimKinematicConstraints)
```

AST · строки 22–37

```
28 Инициализирует — : Base( Particles, InConstraints, StiffnessMultipliers, InStiffness, bTrimKinematicConstraints, MaxStiffness)
36 Вызывает Lambdas.Init(0.f, Constraints.Num())
```

<a id="sym-1413412"></a>

## Chaos::Softs::FXPBDAxialSpringConstraints::FXPBDAxialSpringConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDAxialSpringConstraints.h, строка 39 · function

```
Chaos::Softs::FXPBDAxialSpringConstraints::FXPBDAxialSpringConstraints(const FSolverParticles & Particles,int32 ParticleOffset,int32 ParticleCount,const TArray<TVec3<int32>> & InConstraints,const TConstArrayView<FRealSingle> & StiffnessMultipliers,const FSolverVec2 & InStiffness,bool bTrimKinematicConstraints)
```

AST · строки 39–58

```
47 Инициализирует — : Base( Particles, ParticleOffset, ParticleCount, InConstraints, StiffnessMultipliers, InStiffness, bTrimKinematicConstraints, MaxStiffness)
57 Вызывает Lambdas.Init(0.f, Constraints.Num())
```

<a id="sym-1413413"></a>

## Chaos::Softs::FXPBDAxialSpringConstraints::~FXPBDAxialSpringConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDAxialSpringConstraints.h, строка 60 · prototype

```
Chaos::Softs::FXPBDAxialSpringConstraints::~FXPBDAxialSpringConstraints()
```

Явное объявление · строки 60–60

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1413414"></a>

## Chaos::Softs::FXPBDAxialSpringConstraints::SetProperties

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDAxialSpringConstraints.h, строка 62 · function

```
void Chaos::Softs::FXPBDAxialSpringConstraints::SetProperties(const FSolverVec2 & InStiffness)
```

Передаёт управление Stiffness.SetWeightedValue с аргументами InStiffness, MaxStiffness. Сам вызов записан как отдельная инструкция.

AST · строки 62–62

```
62 Вызывает Stiffness.SetWeightedValue(InStiffness, MaxStiffness)
```

<a id="sym-1413415"></a>

## Chaos::Softs::FXPBDAxialSpringConstraints::ApplyProperties

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDAxialSpringConstraints.h, строка 64 · function

```
void Chaos::Softs::FXPBDAxialSpringConstraints::ApplyProperties(const FSolverReal,const int32)
```

Передаёт управление Stiffness.ApplyXPBDValues с аргументами MaxStiffness. Сам вызов записан как отдельная инструкция.

AST · строки 64–64

```
64 Вызывает Stiffness.ApplyXPBDValues(MaxStiffness)
```

<a id="sym-1413416"></a>

## Chaos::Softs::FXPBDAxialSpringConstraints::Init

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDAxialSpringConstraints.h, строка 66 · function

```
void Chaos::Softs::FXPBDAxialSpringConstraints::Init() const
```

AST · строки 66–66

```
66 Перебор — for (FSolverReal& Lambda : Lambdas)
66   Записывает в Lambda значение (FSolverReal)0.
```

<a id="sym-1413417"></a>

## Chaos::Softs::FXPBDAxialSpringConstraints::Apply

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDAxialSpringConstraints.h, строка 69 · function

```
void Chaos::Softs::FXPBDAxialSpringConstraints::Apply(SolverParticlesOrRange & Particles,const FSolverReal Dt) const
```

AST · строки 69–126

```
71 Вызывает SCOPE_CYCLE_COUNTER(STAT_XPBD_AxialSpring)
72 Если (!Stiffness.HasWeightMap())
74   Объявляет — const FSolverReal ExpStiffnessValue = (FSolverReal)Stiffness;
75   Если (ExpStiffnessValue < MinStiffness)
77     Завершает вызов без значения
79   Цикл — for (int32 ConstraintIndex = 0; ConstraintIndex < Constraints.Num(); ++ConstraintIndex)
81     Объявляет — const TVector<int32, 3>& constraint = Constraints[ConstraintIndex];
82     Объявляет — const int32 i1 = constraint[0];
83     Объявляет — const int32 i2 = constraint[1];
84     Объявляет — const int32 i3 = constraint[2];
85     Объявляет — const FSolverVec3 Delta = GetDelta(Particles, Dt, ConstraintIndex, ExpStiffnessValue);
86     Объявляет — const FSolverReal Multiplier = (FSolverReal)2. / (FMath::Max(Barys[ConstraintIndex], (FSolverReal)1. - Barys[ConstraintIndex]) + (FSolverReal)1.);
87     Если (Particles.InvM(i1) > 0)
89       Обновляет Particles.P(i1) операцией -= с Multiplier * Particles.InvM(i1) * Delta
91     Если (Particles.InvM(i2) != 0)
93       Обновляет Particles.P(i2) операцией += с Multiplier * Particles.InvM(i2) * Barys[ConstraintIndex] * Delta
95     Если (Particles.InvM(i3) != 0)
97       Обновляет Particles.P(i3) операцией += с Multiplier * Particles.InvM(i3) * ((FSolverReal)1. - Barys[ConstraintIndex]) * Delta
101 Иначе
103   Цикл — for (int32 ConstraintIndex = 0; ConstraintIndex < Constraints.Num(); ++ConstraintIndex)
105     Объявляет — const FSolverReal ExpStiffnessValue = Stiffness[ConstraintIndex];
106     Объявляет — const TVector<int32, 3>& constraint = Constraints[ConstraintIndex];
107     Объявляет — const int32 i1 = constraint[0];
108     Объявляет — const int32 i2 = constraint[1];
109     Объявляет — const int32 i3 = constraint[2];
110     Объявляет — const FSolverVec3 Delta = GetDelta(Particles, Dt, ConstraintIndex, ExpStiffnessValue);
111     Объявляет — const FSolverReal Multiplier = (FSolverReal)2. / (FMath::Max(Barys[ConstraintIndex], (FSolverReal)1. - Barys[ConstraintIndex]) + (FSolverReal)1.);
112     Если (Particles.InvM(i1) > 0)
114       Обновляет Particles.P(i1) операцией -= с Multiplier * Particles.InvM(i1) * Delta
116     Если (Particles.InvM(i2) != 0)
118       Обновляет Particles.P(i2) операцией += с Multiplier * Particles.InvM(i2) * Barys[ConstraintIndex] * Delta
120     Если (Particles.InvM(i3) != 0)
122       Обновляет Particles.P(i3) операцией += с Multiplier * Particles.InvM(i3) * ((FSolverReal)1. - Barys[ConstraintIndex]) * Delta
```

<a id="sym-1413418"></a>

## Chaos::Softs::FXPBDAxialSpringConstraints::GetDelta

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDAxialSpringConstraints.h, строка 130 · function

```
FSolverVec3 Chaos::Softs::FXPBDAxialSpringConstraints::GetDelta(const SolverParticlesOrRange & Particles,const FSolverReal Dt,const int32 InConstraintIndex,const FSolverReal StiffnessValue) const
```

AST · строки 130–168

```
132 Объявляет — const TVector<int32, 3>& Constraint = Constraints[InConstraintIndex];
133 Объявляет — const int32 i1 = Constraint[0];
134 Объявляет — const int32 i2 = Constraint[1];
135 Объявляет — const int32 i3 = Constraint[2];
137 Объявляет — const FSolverReal Bary = Barys[InConstraintIndex];
138 Объявляет — const FSolverReal PInvMass = Particles.InvM(i3) * ((FSolverReal)1. - Bary) + Particles.InvM(i2) * Bary;
139 Если (StiffnessValue < MinStiffness || ( Particles.InvM(i1) == (FSolverReal)0. && PInvMass == (FSolverReal)0.))
141   Возвращает FSolverVec3((FSolverReal)0.)
143 Объявляет — const FSolverReal CombinedInvMass = PInvMass + Particles.InvM(i1);
144 Вызывает ensure(CombinedInvMass > (FSolverReal)SMALL_NUMBER)
146 Объявляет — const FSolverVec3& P1 = Particles.P(i1);
147 Объявляет — const FSolverVec3& P2 = Particles.P(i2);
148 Объявляет — const FSolverVec3& P3 = Particles.P(i3);
149 Объявляет — const FSolverVec3 P = (P2 - P3) * Bary + P3;
151 Объявляет — const FSolverVec3 Difference = P1 - P;
152 Объявляет — const FSolverReal Distance = Difference.Size();
153 Если (UNLIKELY(Distance <= SMALL_NUMBER))
155   Возвращает FSolverVec3((FSolverReal)0.)
157 Объявляет — const FSolverVec3 Direction = Difference / Distance;
158 Объявляет — const FSolverReal Offset = (Distance - Dists[InConstraintIndex]);
160 Объявляет — FSolverReal& Lambda = Lambdas[InConstraintIndex];
161 Объявляет — const FSolverReal Alpha = (FSolverReal)1 / (StiffnessValue * Dt * Dt);
163 Объявляет — const FSolverReal DLambda = (Offset - Alpha * Lambda) / (CombinedInvMass + Alpha);
164 Объявляет — const FSolverVec3 Delta = DLambda * Direction;
165 Обновляет Lambda операцией += с DLambda
167 Возвращает Delta
```

<a id="sym-1413419"></a>

## Chaos::Softs::FXPBDAreaSpringConstraints::IsEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDAxialSpringConstraints.h, строка 186 · function

```
bool Chaos::Softs::FXPBDAreaSpringConstraints::IsEnabled(const FCollectionPropertyConstFacade & PropertyCollection)
```

Возвращает результат IsXPBDAreaSpringStiffnessEnabled с аргументами PropertyCollection, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 186–189

```
188 Возвращает IsXPBDAreaSpringStiffnessEnabled(PropertyCollection, false)
```

<a id="sym-1413420"></a>

## Chaos::Softs::FXPBDAreaSpringConstraints::FXPBDAreaSpringConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDAxialSpringConstraints.h, строка 191 · function

```
Chaos::Softs::FXPBDAreaSpringConstraints::FXPBDAreaSpringConstraints(const FSolverParticlesRange & Particles,const TArray<TVec3<int32>> & InConstraints,const TMap<FString,TConstArrayView<FRealSingle>> & WeightMaps,const FCollectionPropertyConstFacade & PropertyCollection,bool bTrimKinematicConstraints)
```

AST · строки 191–204

```
197 Инициализирует — : FXPBDAxialSpringConstraints( Particles, InConstraints, WeightMaps.FindRef(GetXPBDAreaSpringStiffnessString(PropertyCollection, XPBDAreaSpringStiffnessName.ToString())), FSolverVec2(GetWeightedFloatXPBDAreaSpringStiffness(PropertyCollection, MaxStiffness)), bTrimKinematicConstraints) , XPBDAreaSpringStiffnessIndex(PropertyCollection)
204 Пустое тело функции.
```

<a id="sym-1413421"></a>

## Chaos::Softs::FXPBDAreaSpringConstraints::FXPBDAreaSpringConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDAxialSpringConstraints.h, строка 206 · function

```
Chaos::Softs::FXPBDAreaSpringConstraints::FXPBDAreaSpringConstraints(const FSolverParticles & Particles,int32 ParticleOffset,int32 ParticleCount,const TArray<TVec3<int32>> & InConstraints,const TMap<FString,TConstArrayView<FRealSingle>> & WeightMaps,const FCollectionPropertyConstFacade & PropertyCollection,bool bTrimKinematicConstraints)
```

AST · строки 206–223

```
214 Инициализирует — : FXPBDAxialSpringConstraints( Particles, ParticleOffset, ParticleCount, InConstraints, WeightMaps.FindRef(GetXPBDAreaSpringStiffnessString(PropertyCollection, XPBDAreaSpringStiffnessName.ToString())), FSolverVec2(GetWeightedFloatXPBDAreaSpringStiffness(PropertyCollection, MaxStiffness)), bTrimKinematicConstraints) , XPBDAreaSpringStiffnessIndex(PropertyCollection)
223 Пустое тело функции.
```

<a id="sym-1413422"></a>

## Chaos::Softs::FXPBDAreaSpringConstraints::~FXPBDAreaSpringConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDAxialSpringConstraints.h, строка 225 · prototype

```
Chaos::Softs::FXPBDAreaSpringConstraints::~FXPBDAreaSpringConstraints()
```

Явное объявление · строки 225–225

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1413423"></a>

## Chaos::Softs::FXPBDAreaSpringConstraints::SetProperties

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDAxialSpringConstraints.h, строка 227 · function

```
void Chaos::Softs::FXPBDAreaSpringConstraints::SetProperties(const FCollectionPropertyConstFacade & PropertyCollection,const TMap<FString,TConstArrayView<FRealSingle>> & WeightMaps)
```

AST · строки 227–252

```
231 Если (IsXPBDAreaSpringStiffnessMutable(PropertyCollection))
233   Объявляет — const FSolverVec2 WeightedValue(GetWeightedFloatXPBDAreaSpringStiffness(PropertyCollection));
234   Если (IsXPBDAreaSpringStiffnessStringDirty(PropertyCollection))
236     Объявляет — const FString& WeightMapName = GetXPBDAreaSpringStiffnessString(PropertyCollection);
237     Записывает в Stiffness значение FPBDStiffness( WeightedValue, WeightMaps.FindRef(WeightMapName), TConstArrayView<TVec3<int32>>(Constraints), ParticleOffset, ParticleCount, FPBDStiffness::DefaultTableSize, FPBDStiffness::DefaultParameterFitBase, MaxStiffness)
247   Иначе
249     Вызывает Stiffness.SetWeightedValue(WeightedValue, MaxStiffness)
```

<a id="sym-1413424"></a>

## Chaos::Softs::FXPBDAreaSpringConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDAxialSpringConstraints.h, строка 260 · prototype

```
Chaos::Softs::FXPBDAreaSpringConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME(XPBDAreaSpringStiffness,float)
```

[Одноимённые определения макроса](macros.md#macro-1909)

<a id="sym-1413425"></a>

## Chaos::Softs::FXPBDBendingConstraints::IsEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDBendingConstraints.h, строка 23 · function

```
bool Chaos::Softs::FXPBDBendingConstraints::IsEnabled(const FCollectionPropertyConstFacade & PropertyCollection)
```

Возвращает результат IsXPBDBendingElementStiffnessEnabled с аргументами PropertyCollection, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает IsXPBDBendingElementStiffnessEnabled(PropertyCollection, false)
```

<a id="sym-1413426"></a>

## Chaos::Softs::FXPBDBendingConstraints::FXPBDBendingConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDBendingConstraints.h, строка 28 · function

```
Chaos::Softs::FXPBDBendingConstraints::FXPBDBendingConstraints(const FSolverParticlesRange & InParticles,TArray<TVec4<int32>> && InConstraints,const TMap<FString,TConstArrayView<FRealSingle>> & WeightMaps,const FCollectionPropertyConstFacade & PropertyCollection)
```

AST · строки 28–75

```
32 Инициализирует — : Base( InParticles, MoveTemp(InConstraints), TConstArrayView<FRealSingle>(), // We don't use base stiffness weight maps
			WeightMaps.FindRef(GetXPBDBucklingRatioString(PropertyCollection, XPBDBucklingRatioName.ToString())),
			TConstArrayView<FRealSingle>(), // We don't use base stiffness weight maps GetRestAngleMapFromCollection(WeightMaps, PropertyCollection), FSolverVec2(GetWeightedFloatXPBDBendingElementStiffness(PropertyCollection, MaxStiffness)), FSolverVec2(GetWeightedFloatXPBDBucklingRatio(PropertyCollection, 0.f)), FSolverVec2(GetWeightedFloatXPBDBucklingStiffness(PropertyCollection, MaxStiffness)), GetRestAngleValueFromCollection(PropertyCollection), (ERestAngleConstructionType)GetXPBDRestAngleType(PropertyCollection, (int32)ERestAngleConstructionType::Use3DRestAngles), true /*bTrimKinematicConstraints*/, MaxStiffness) , XPBDStiffness( FSolverVec2(GetWeightedFloatXPBDBendingElementStiffness(PropertyCollection, MaxStiffness)).ClampAxes(0, MaxStiffness), WeightMaps.FindRef(GetXPBDBendingElementStiffnessString(PropertyCollection, XPBDBendingElementStiffnessName.ToString())), TConstArrayView<TVec2<int32>>(ConstraintSharedEdges), ParticleOffset, ParticleCount) , XPBDBucklingStiffness( FSolverVec2(GetWeightedFloatXPBDBucklingStiffness(PropertyCollection, MaxStiffness)).ClampAxes(0, MaxStiffness), WeightMaps.FindRef(GetXPBDBucklingStiffnessString(PropertyCollection, XPBDBucklingStiffnessName.ToString())), TConstArrayView<TVec2<int32>>(ConstraintSharedEdges), ParticleOffset, ParticleCount) , DampingRatio( FSolverVec2(GetWeightedFloatXPBDBendingElementDamping(PropertyCollection, MinDamping)).ClampAxes(MinDamping, MaxDamping), WeightMaps.FindRef(GetXPBDBendingElementDampingString(PropertyCollection, XPBDBendingElementDampingName.ToString())), TConstArrayView<TVec2<int32>>(ConstraintSharedEdges), ParticleOffset, ParticleCount) , XPBDBendingElementStiffnessIndex(PropertyCollection) , XPBDBendingElementDampingIndex(PropertyCollection) , XPBDBucklingRatioIndex(PropertyCollection) , XPBDBucklingStiffnessIndex(PropertyCollection) , XPBDFlatnessRatioIndex(PropertyCollection) , XPBDRestAngleIndex(PropertyCollection) , XPBDRestAngleTypeIndex(PropertyCollection)
72 Вызывает Lambdas.Init((FSolverReal)0., Constraints.Num())
73 Вызывает LambdasDamping.Init((FSolverReal)0., Constraints.Num())
74 Вызывает InitColor(InParticles)
```

<a id="sym-1413427"></a>

## Chaos::Softs::FXPBDBendingConstraints::FXPBDBendingConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDBendingConstraints.h, строка 78 · function

```
Chaos::Softs::FXPBDBendingConstraints::FXPBDBendingConstraints(const FSolverParticlesRange & InParticles,TArray<TVec4<int32>> && InConstraints,const TMap<FString,TConstArrayView<FRealSingle>> & WeightMaps,const FCollectionPropertyConstFacade & PropertyCollection,bool bTrimKinematicConstraints)
```

AST · строки 78–84

```
83 Инициализирует — : FXPBDBendingConstraints(InParticles, MoveTemp(InConstraints), WeightMaps, PropertyCollection)
84 Пустое тело функции.
```

<a id="sym-1413428"></a>

## Chaos::Softs::FXPBDBendingConstraints::FXPBDBendingConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDBendingConstraints.h, строка 86 · function

```
Chaos::Softs::FXPBDBendingConstraints::FXPBDBendingConstraints(const FSolverParticles & InParticles,int32 InParticleOffset,int32 InParticleCount,TArray<TVec4<int32>> && InConstraints,const TMap<FString,TConstArrayView<FRealSingle>> & WeightMaps,const FCollectionPropertyConstFacade & PropertyCollection)
```

AST · строки 86–137

```
92 Инициализирует — : Base( InParticles, InParticleOffset, InParticleCount, MoveTemp(InConstraints), TConstArrayView<FRealSingle>(), // We don't use base stiffness weight maps
			WeightMaps.FindRef(GetXPBDBucklingRatioString(PropertyCollection, XPBDBucklingRatioName.ToString())),
			TConstArrayView<FRealSingle>(), // We don't use base stiffness weight maps GetRestAngleMapFromCollection(WeightMaps, PropertyCollection), FSolverVec2(GetWeightedFloatXPBDBendingElementStiffness(PropertyCollection, MaxStiffness)), FSolverVec2(GetWeightedFloatXPBDBucklingRatio(PropertyCollection, 0.f)), FSolverVec2(GetWeightedFloatXPBDBucklingStiffness(PropertyCollection, MaxStiffness)), GetRestAngleValueFromCollection(PropertyCollection), (ERestAngleConstructionType)GetXPBDRestAngleType(PropertyCollection, (int32)ERestAngleConstructionType::Use3DRestAngles), true /*bTrimKinematicConstraints*/, MaxStiffness) , XPBDStiffness( FSolverVec2(GetWeightedFloatXPBDBendingElementStiffness(PropertyCollection, MaxStiffness)).ClampAxes(0, MaxStiffness), WeightMaps.FindRef(GetXPBDBendingElementStiffnessString(PropertyCollection, XPBDBendingElementStiffnessName.ToString())), TConstArrayView<TVec2<int32>>(ConstraintSharedEdges), ParticleOffset, ParticleCount) , XPBDBucklingStiffness( FSolverVec2(GetWeightedFloatXPBDBucklingStiffness(PropertyCollection, MaxStiffness)).ClampAxes(0, MaxStiffness), WeightMaps.FindRef(GetXPBDBucklingStiffnessString(PropertyCollection, XPBDBucklingStiffnessName.ToString())), TConstArrayView<TVec2<int32>>(ConstraintSharedEdges), ParticleOffset, ParticleCount) , DampingRatio( FSolverVec2(GetWeightedFloatXPBDBendingElementDamping(PropertyCollection, MinDamping)).ClampAxes(MinDamping, MaxDamping), WeightMaps.FindRef(GetXPBDBendingElementDampingString(PropertyCollection, XPBDBendingElementDampingName.ToString())), TConstArrayView<TVec2<int32>>(ConstraintSharedEdges), ParticleOffset, ParticleCount) , XPBDBendingElementStiffnessIndex(PropertyCollection) , XPBDBendingElementDampingIndex(PropertyCollection) , XPBDBucklingRatioIndex(PropertyCollection) , XPBDBucklingStiffnessIndex(PropertyCollection) , XPBDFlatnessRatioIndex(PropertyCollection) , XPBDRestAngleIndex(PropertyCollection) , XPBDRestAngleTypeIndex(PropertyCollection)
134 Вызывает Lambdas.Init((FSolverReal)0., Constraints.Num())
135 Вызывает LambdasDamping.Init((FSolverReal)0., Constraints.Num())
136 Вызывает InitColor(InParticles)
```

<a id="sym-1413429"></a>

## Chaos::Softs::FXPBDBendingConstraints::FXPBDBendingConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDBendingConstraints.h, строка 140 · function

```
Chaos::Softs::FXPBDBendingConstraints::FXPBDBendingConstraints(const FSolverParticles & InParticles,int32 InParticleOffset,int32 InParticleCount,TArray<TVec4<int32>> && InConstraints,const TMap<FString,TConstArrayView<FRealSingle>> & WeightMaps,const FCollectionPropertyConstFacade & PropertyCollection,bool bTrimKinematicConstraints)
```

AST · строки 140–148

```
147 Инициализирует — : FXPBDBendingConstraints(InParticles, InParticleOffset, InParticleCount, MoveTemp(InConstraints), WeightMaps, PropertyCollection)
148 Пустое тело функции.
```

<a id="sym-1413430"></a>

## Chaos::Softs::FXPBDBendingConstraints::FXPBDBendingConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDBendingConstraints.h, строка 150 · function

```
Chaos::Softs::FXPBDBendingConstraints::FXPBDBendingConstraints(const FSolverParticles & InParticles,int32 ParticleOffset,int32 ParticleCount,TArray<TVec4<int32>> && InConstraints,const TConstArrayView<FRealSingle> & StiffnessMultipliers,const TConstArrayView<FRealSingle> & BucklingRatioMultipliers,const TConstArrayView<FRealSingle> & BucklingStiffnessMultipliers,const TConstArrayView<FRealSingle> & InDampingMultipliers,const TConstArrayView<FRealSingle> & RestAngleMap,const FSolverVec2 & InStiffness,const FSolverVec2 & InBucklingRatio,const FSolverVec2 & InBucklingStiffness,const FSolverVec2 & InDampingRatio,const FSolverVec2 & RestAngleValue,ERestAngleConstructionType RestAngleConstructionType)
```

AST · строки 150–210

```
165 Инициализирует — : Base( InParticles, ParticleOffset, ParticleCount, MoveTemp(InConstraints), TConstArrayView<FRealSingle>(), // We don't use base stiffness weight maps
			BucklingRatioMultipliers,
			TConstArrayView<FRealSingle>(), // We don't use base stiffness weight maps RestAngleMap, InStiffness, InBucklingRatio, InBucklingStiffness, RestAngleValue, RestAngleConstructionType, true /*bTrimKinematicConstraints*/, MaxStiffness) , XPBDStiffness( InStiffness.ClampAxes(0, MaxStiffness), StiffnessMultipliers, TConstArrayView<TVec2<int32>>(ConstraintSharedEdges), ParticleOffset, ParticleCount) , XPBDBucklingStiffness( InBucklingStiffness.ClampAxes(0, MaxStiffness), BucklingStiffnessMultipliers, TConstArrayView<TVec2<int32>>(ConstraintSharedEdges), ParticleOffset, ParticleCount) , DampingRatio( InDampingRatio.ClampAxes((FSolverReal)0., (FSolverReal)1.), InDampingMultipliers, TConstArrayView<TVec2<int32>>(ConstraintSharedEdges), ParticleOffset, ParticleCount) , XPBDBendingElementStiffnessIndex(ForceInit) , XPBDBendingElementDampingIndex(ForceInit) , XPBDBucklingRatioIndex(ForceInit) , XPBDBucklingStiffnessIndex(ForceInit) , XPBDFlatnessRatioIndex(ForceInit) , XPBDRestAngleIndex(ForceInit) , XPBDRestAngleTypeIndex(ForceInit)
207 Вызывает Lambdas.Init((FSolverReal)0., Constraints.Num())
208 Вызывает LambdasDamping.Init((FSolverReal)0., Constraints.Num())
209 Вызывает InitColor(InParticles)
```

<a id="sym-1413431"></a>

## Chaos::Softs::FXPBDBendingConstraints::FXPBDBendingConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDBendingConstraints.h, строка 214 · function

```
Chaos::Softs::FXPBDBendingConstraints::FXPBDBendingConstraints(const FSolverParticles & InParticles,int32 ParticleOffset,int32 ParticleCount,TArray<TVec4<int32>> && InConstraints,const TConstArrayView<FRealSingle> & StiffnessMultipliers,const TConstArrayView<FRealSingle> & BucklingStiffnessMultipliers,const TConstArrayView<FRealSingle> & InDampingMultipliers,const FSolverVec2 & InStiffness,const FSolverReal InBucklingRatio,const FSolverVec2 & InBucklingStiffness,const FSolverVec2 & InDampingRatio)
```

AST · строки 214–241

```
225 Инициализирует — : FXPBDBendingConstraints( InParticles, ParticleOffset, ParticleCount, MoveTemp(InConstraints), StiffnessMultipliers, TConstArrayView<FRealSingle>(), BucklingStiffnessMultipliers, InDampingMultipliers, TConstArrayView<FRealSingle>(), InStiffness, FSolverVec2(InBucklingRatio), InBucklingStiffness, InDampingRatio, FSolverVec2((FSolverReal)0.f), ERestAngleConstructionType::Use3DRestAngles)
241 Пустое тело функции.
```

<a id="sym-1413432"></a>

## Chaos::Softs::FXPBDBendingConstraints::FXPBDBendingConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDBendingConstraints.h, строка 244 · function

```
Chaos::Softs::FXPBDBendingConstraints::FXPBDBendingConstraints(const FSolverParticles & InParticles,int32 ParticleOffset,int32 ParticleCount,TArray<TVec4<int32>> && InConstraints,const TConstArrayView<FRealSingle> & StiffnessMultipliers,const TConstArrayView<FRealSingle> & BucklingStiffnessMultipliers,const TConstArrayView<FRealSingle> & InDampingMultipliers,const FSolverVec2 & InStiffness,const FSolverReal InBucklingRatio,const FSolverVec2 & InBucklingStiffness,const FSolverVec2 & InDampingRatio,bool bTrimKinematicConstraints)
```

AST · строки 244–272

```
256 Инициализирует — : FXPBDBendingConstraints( InParticles, ParticleOffset, ParticleCount, MoveTemp(InConstraints), StiffnessMultipliers, TConstArrayView<FRealSingle>(), BucklingStiffnessMultipliers, InDampingMultipliers, TConstArrayView<FRealSingle>(), InStiffness, FSolverVec2(InBucklingRatio), InBucklingStiffness, InDampingRatio, FSolverVec2((FSolverReal)0.f), ERestAngleConstructionType::Use3DRestAngles)
272 Пустое тело функции.
```

<a id="sym-1413433"></a>

## Chaos::Softs::FXPBDBendingConstraints::~FXPBDBendingConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDBendingConstraints.h, строка 274 · prototype

```
Chaos::Softs::FXPBDBendingConstraints::~FXPBDBendingConstraints()
```

Явное объявление · строки 274–274

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1413434"></a>

## Chaos::Softs::FXPBDBendingConstraints::Init

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDBendingConstraints.h, строка 277 · prototype

```
void Chaos::Softs::FXPBDBendingConstraints::Init(const SolverParticlesOrRange & InParticles)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399003)

<a id="sym-1413435"></a>

## Chaos::Softs::FXPBDBendingConstraints::SetProperties

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDBendingConstraints.h, строка 279 · prototype

```
void Chaos::Softs::FXPBDBendingConstraints::SetProperties(const FCollectionPropertyConstFacade & PropertyCollection,const TMap<FString,TConstArrayView<FRealSingle>> & WeightMaps)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399004)

<a id="sym-1413436"></a>

## Chaos::Softs::FXPBDBendingConstraints::SetProperties

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDBendingConstraints.h, строка 283 · function

```
void Chaos::Softs::FXPBDBendingConstraints::SetProperties(const FSolverVec2 & InStiffness,const FSolverVec2 & InBucklingRatio,const FSolverVec2 & InBucklingStiffness,const FSolverVec2 & InDampingRatio)
```

AST · строки 283–289

```
285 Вызывает XPBDStiffness.SetWeightedValue(InStiffness.ClampAxes(0, MaxStiffness))
286 Вызывает BucklingRatioWeighted.SetWeightedValue(InBucklingRatio.ClampAxes((FSolverReal)0., (FSolverReal)1.))
287 Вызывает XPBDBucklingStiffness.SetWeightedValue(InBucklingStiffness.ClampAxes(0, MaxStiffness))
288 Вызывает DampingRatio.SetWeightedValue(InDampingRatio.ClampAxes(MinDamping, MaxDamping))
```

<a id="sym-1413437"></a>

## Chaos::Softs::FXPBDBendingConstraints::SetProperties

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDBendingConstraints.h, строка 292 · function

```
void Chaos::Softs::FXPBDBendingConstraints::SetProperties(const FSolverVec2 & InStiffness,const FSolverReal InBucklingRatio,const FSolverVec2 & InBucklingStiffness,const FSolverVec2 & InDampingRatio=FSolverVec2::ZeroVector)
```

AST · строки 292–295

```
294 Вызывает SetProperties(InStiffness, FSolverVec2(InBucklingRatio), InBucklingStiffness, InDampingRatio)
```

<a id="sym-1413438"></a>

## Chaos::Softs::FXPBDBendingConstraints::ApplyProperties

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDBendingConstraints.h, строка 297 · function

```
void Chaos::Softs::FXPBDBendingConstraints::ApplyProperties(const FSolverReal,const int32)
```

Передаёт управление BucklingRatioWeighted.ApplyValues без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 297–300

```
299 Вызывает BucklingRatioWeighted.ApplyValues()
```

<a id="sym-1413439"></a>

## Chaos::Softs::FXPBDBendingConstraints::Apply

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDBendingConstraints.h, строка 303 · prototype

```
void Chaos::Softs::FXPBDBendingConstraints::Apply(SolverParticlesOrRange & Particles,const FSolverReal Dt) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399006)

<a id="sym-1413440"></a>

## Chaos::Softs::FXPBDBendingConstraints::GetConstraintsPerColorStartIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDBendingConstraints.h, строка 305 · function

```
const TArray<int32> & Chaos::Softs::FXPBDBendingConstraints::GetConstraintsPerColorStartIndex() const
```

Границы Ctags · строки 305–305

```
305 Возвращает ConstraintsPerColorStartIndex
```

<a id="sym-1413441"></a>

## Chaos::Softs::FXPBDBendingConstraints::AddBendingResidualAndHessian

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDBendingConstraints.h, строка 307 · prototype

```
void Chaos::Softs::FXPBDBendingConstraints::AddBendingResidualAndHessian(const FSolverParticlesRange & Particles,const int32 ConstraintIndex,const int32 ConstraintIndexLocal,const FSolverReal Dt,TVec3<FSolverReal> & ParticleResidual,Chaos::PMatrix<FSolverReal,3,3> & ParticleHessian)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399013)

<a id="sym-1413442"></a>

## Chaos::Softs::FXPBDBendingConstraints::AddBendingResidualAndHessian

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDBendingConstraints.h, строка 308 · prototype

```
void Chaos::Softs::FXPBDBendingConstraints::AddBendingResidualAndHessian(const FSolverParticles & Particles,const int32 ConstraintIndex,const int32 ConstraintIndexLocal,const FSolverReal Dt,TVec3<FSolverReal> & ParticleResidual,Chaos::PMatrix<FSolverReal,3,3> & ParticleHessian)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399014)

<a id="sym-1413443"></a>

## Chaos::Softs::FXPBDBendingConstraints::GetConstraintsArray

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDBendingConstraints.h, строка 310 · function

```
TArray<TArray<int32>> Chaos::Softs::FXPBDBendingConstraints::GetConstraintsArray() const
```

AST · строки 310–323

```
312 Объявляет — TArray<TArray<int32>> ConstraintsArray;
313 Вызывает ConstraintsArray.SetNum(Constraints.Num())
314 Цикл — for (int32 ConstraintIdx = 0; ConstraintIdx < Constraints.Num(); ConstraintIdx++)
316   Вызывает ConstraintsArray[ConstraintIdx].SetNum(4)
317   Цикл — for (int32 LocalIdx = 0; LocalIdx < 4; LocalIdx++)
319     Записывает в ConstraintsArray[ConstraintIdx][LocalIdx] значение Constraints[ConstraintIdx][LocalIdx]
322 Возвращает ConstraintsArray
```

<a id="sym-1413444"></a>

## Chaos::Softs::FXPBDBendingConstraints::AddInternalForceDifferential

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDBendingConstraints.h, строка 325 · prototype

```
void Chaos::Softs::FXPBDBendingConstraints::AddInternalForceDifferential(const FSolverParticlesRange & InParticles,const TArray<TVector<FSolverReal,3>> & DeltaParticles,TArray<TVector<FSolverReal,3>> & Ndf)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399015)

<a id="sym-1413445"></a>

## Chaos::Softs::FXPBDBendingConstraints::AddInternalForceDifferential

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDBendingConstraints.h, строка 326 · prototype

```
void Chaos::Softs::FXPBDBendingConstraints::AddInternalForceDifferential(const FSolverParticles & InParticles,const TArray<TVector<FSolverReal,3>> & DeltaParticles,TArray<TVector<FSolverReal,3>> & Ndf)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399016)

<a id="sym-1413446"></a>

## Chaos::Softs::FXPBDBendingConstraints::ComputeTotalEnergy

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDBendingConstraints.h, строка 328 · prototype

```
FSolverReal Chaos::Softs::FXPBDBendingConstraints::ComputeTotalEnergy(const FSolverParticles & InParticles,const FSolverReal ExplicitStiffness=-1.f)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399010)

<a id="sym-1413447"></a>

## Chaos::Softs::FXPBDBendingConstraints::ResetRestLengths

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDBendingConstraints.h, строка 330 · function

```
void Chaos::Softs::FXPBDBendingConstraints::ResetRestLengths(const TConstArrayView<FSolverVec3> & Positions,const FCollectionPropertyConstFacade & PropertyCollection,const TMap<FString,TConstArrayView<FRealSingle>> & WeightMaps)
```

AST · строки 330–338

```
334 Вызывает CalculateRestAngles(Positions, ParticleOffset, ParticleCount, GetRestAngleMapFromCollection(WeightMaps, PropertyCollection), GetRestAngleValueFromCollection(PropertyCollection), (ERestAngleConstructionType)GetXPBDRestAngleType(PropertyCollection, (int32)ERestAngleConstructionType::Use3DRestAngles))
```

<a id="sym-1413448"></a>

## Chaos::Softs::FXPBDBendingConstraints::InitColor

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDBendingConstraints.h, строка 341 · prototype

```
void Chaos::Softs::FXPBDBendingConstraints::InitColor(const SolverParticlesOrRange & InParticles)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399002)

<a id="sym-1413449"></a>

## Chaos::Softs::FXPBDBendingConstraints::ApplyHelper

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDBendingConstraints.h, строка 343 · prototype

```
void Chaos::Softs::FXPBDBendingConstraints::ApplyHelper(SolverParticlesOrRange & Particles,const FSolverReal Dt,const int32 ConstraintIndex,const FSolverReal ExpStiffnessValue,const FSolverReal ExpBucklingValue,const FSolverReal DampingRatioValue) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399005)

<a id="sym-1413450"></a>

## Chaos::Softs::FXPBDBendingConstraints::GetRestAngleMapFromCollection

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDBendingConstraints.h, строка 345 · function

```
TConstArrayView<FRealSingle> Chaos::Softs::FXPBDBendingConstraints::GetRestAngleMapFromCollection(const TMap<FString,TConstArrayView<FRealSingle>> & WeightMaps,const FCollectionPropertyConstFacade & PropertyCollection)
```

AST · строки 345–361

```
349 Объявляет — const ERestAngleConstructionType ConstructionType = (ERestAngleConstructionType)GetXPBDRestAngleType(PropertyCollection, (int32)ERestAngleConstructionType::Use3DRestAngles);
351 Выбор ветви — switch (ConstructionType)
353   Ветка default
354   Ветка ERestAngleConstructionType::Use3DRestAngles
355     Возвращает TConstArrayView<FRealSingle>()
356   Ветка ERestAngleConstructionType::FlatnessRatio
357     Возвращает WeightMaps.FindRef(GetXPBDFlatnessRatioString(PropertyCollection, XPBDFlatnessRatioName.ToString()))
358   Ветка ERestAngleConstructionType::ExplicitRestAngles
359     Возвращает WeightMaps.FindRef(GetXPBDRestAngleString(PropertyCollection, XPBDRestAngleName.ToString()))
```

<a id="sym-1413451"></a>

## Chaos::Softs::FXPBDBendingConstraints::GetRestAngleValueFromCollection

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDBendingConstraints.h, строка 363 · function

```
FSolverVec2 Chaos::Softs::FXPBDBendingConstraints::GetRestAngleValueFromCollection(const FCollectionPropertyConstFacade & PropertyCollection)
```

AST · строки 363–377

```
365 Объявляет — const ERestAngleConstructionType ConstructionType = (ERestAngleConstructionType)GetXPBDRestAngleType(PropertyCollection, (int32)ERestAngleConstructionType::Use3DRestAngles);
367 Выбор ветви — switch (ConstructionType)
369   Ветка default
370   Ветка ERestAngleConstructionType::Use3DRestAngles
371     Возвращает FSolverVec2(0.f)
372   Ветка ERestAngleConstructionType::FlatnessRatio
373     Возвращает FSolverVec2(GetWeightedFloatXPBDFlatnessRatio(PropertyCollection, 0.f))
374   Ветка ERestAngleConstructionType::ExplicitRestAngles
375     Возвращает FSolverVec2(GetWeightedFloatXPBDRestAngle(PropertyCollection, 0.f))
```

<a id="sym-1413452"></a>

## Chaos::Softs::FXPBDBendingConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDBendingConstraints.h, строка 406 · prototype

```
Chaos::Softs::FXPBDBendingConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME(XPBDBendingElementStiffness,float)
```

[Одноимённые определения макроса](macros.md#macro-1909)

<a id="sym-1413453"></a>

## Chaos::Softs::FXPBDBendingConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDBendingConstraints.h, строка 407 · prototype

```
Chaos::Softs::FXPBDBendingConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME(XPBDBendingElementDamping,float)
```

[Одноимённые определения макроса](macros.md#macro-1909)

<a id="sym-1413454"></a>

## Chaos::Softs::FXPBDBendingConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDBendingConstraints.h, строка 408 · prototype

```
Chaos::Softs::FXPBDBendingConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME(XPBDBucklingRatio,float)
```

[Одноимённые определения макроса](macros.md#macro-1909)

<a id="sym-1413455"></a>

## Chaos::Softs::FXPBDBendingConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDBendingConstraints.h, строка 409 · prototype

```
Chaos::Softs::FXPBDBendingConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME(XPBDBucklingStiffness,float)
```

[Одноимённые определения макроса](macros.md#macro-1909)

<a id="sym-1413456"></a>

## Chaos::Softs::FXPBDBendingConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDBendingConstraints.h, строка 410 · prototype

```
Chaos::Softs::FXPBDBendingConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME(XPBDFlatnessRatio,float)
```

[Одноимённые определения макроса](macros.md#macro-1909)

<a id="sym-1413457"></a>

## Chaos::Softs::FXPBDBendingConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDBendingConstraints.h, строка 411 · prototype

```
Chaos::Softs::FXPBDBendingConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME(XPBDRestAngle,float)
```

[Одноимённые определения макроса](macros.md#macro-1909)

<a id="sym-1413458"></a>

## Chaos::Softs::FXPBDBendingConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDBendingConstraints.h, строка 412 · prototype

```
Chaos::Softs::FXPBDBendingConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME(XPBDRestAngleType,int32)
```

[Одноимённые определения макроса](macros.md#macro-1909)

<a id="sym-1413459"></a>

## Chaos::Softs::FXPBDCorotatedTetrahedralConstraints::FXPBDCorotatedTetrahedralConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDCorotatedConstraints.h, строка 22 · prototype

```
Chaos::Softs::FXPBDCorotatedTetrahedralConstraints::FXPBDCorotatedTetrahedralConstraints(const FSolverParticles & InParticles,const TArray<TVector<int32,4>> & InMesh,const bool bRecordMetricIn=true,const FSolverReal & EMesh=(FSolverReal)10.0,const FSolverReal & NuMesh=(FSolverReal).3)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399017)

<a id="sym-1413460"></a>

## Chaos::Softs::FXPBDCorotatedTetrahedralConstraints::FXPBDCorotatedTetrahedralConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDCorotatedConstraints.h, строка 29 · prototype

```
Chaos::Softs::FXPBDCorotatedTetrahedralConstraints::FXPBDCorotatedTetrahedralConstraints(const FSolverParticles & InParticles,const TArray<TVector<int32,4>> & InMesh,const TArray<FSolverReal> & EMeshArray,const FSolverReal & NuMesh=(FSolverReal).3,const bool bRecordMetricIn=false)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399018)

<a id="sym-1413461"></a>

## Chaos::Softs::FXPBDCorotatedTetrahedralConstraints::FXPBDCorotatedTetrahedralConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDCorotatedConstraints.h, строка 36 · prototype

```
Chaos::Softs::FXPBDCorotatedTetrahedralConstraints::FXPBDCorotatedTetrahedralConstraints(const FSolverParticlesRange & InParticles,const TArray<TVector<int32,4>> & InMesh,const TArray<FSolverReal> & EMeshArray,const TArray<FSolverReal> & NuMeshArray,TArray<FSolverReal> && AlphaJMeshArray,const FDeformableXPBDCorotatedParams & InParams,const FSolverReal & NuMesh=(FSolverReal).3,const bool bRecordMetricIn=false,const bool bDoColoring=true)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399019)

<a id="sym-1413462"></a>

## Chaos::Softs::FXPBDCorotatedTetrahedralConstraints::FXPBDCorotatedTetrahedralConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDCorotatedConstraints.h, строка 47 · function

```
Chaos::Softs::FXPBDCorotatedTetrahedralConstraints::FXPBDCorotatedTetrahedralConstraints(const FSolverParticles & InParticles,const TArray<TVector<int32,4>> & InMesh,const TArray<FSolverReal> & EMeshArray,const TArray<FSolverReal> & NuMeshArray,TArray<FSolverReal> && AlphaJMeshArray,const FDeformableXPBDCorotatedParams & InParams,const FSolverReal & NuMesh=(FSolverReal).3,const bool bRecordMetricIn=false,const bool bDoColoring=true)
```

AST · строки 47–61

```
57 Инициализирует — : FXPBDCorotatedTetrahedralConstraints( FSolverParticlesRange(InParticles), InMesh, EMeshArray, NuMeshArray, MoveTemp(AlphaJMeshArray), InParams, NuMesh, bRecordMetricIn, bDoColoring)
61 Пустое тело функции.
```

<a id="sym-1413463"></a>

## Chaos::Softs::FXPBDCorotatedTetrahedralConstraints::FXPBDCorotatedTetrahedralConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDCorotatedConstraints.h, строка 63 · prototype

```
Chaos::Softs::FXPBDCorotatedTetrahedralConstraints::FXPBDCorotatedTetrahedralConstraints(const FSolverParticles & InParticles,const TArray<TVector<int32,4>> & InMesh,const FSolverReal GridN,const FSolverReal & EMesh=(FSolverReal)10.0,const FSolverReal & NuMesh=(FSolverReal).3)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399020)

<a id="sym-1413464"></a>

## Chaos::Softs::FXPBDCorotatedTetrahedralConstraints::~FXPBDCorotatedTetrahedralConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDCorotatedConstraints.h, строка 70 · prototype

```
Chaos::Softs::FXPBDCorotatedTetrahedralConstraints::~FXPBDCorotatedTetrahedralConstraints()
```

Явное объявление · строки 70–70

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1413465"></a>

## Chaos::Softs::FXPBDCorotatedTetrahedralConstraints::Init

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDCorotatedConstraints.h, строка 72 · function

```
void Chaos::Softs::FXPBDCorotatedTetrahedralConstraints::Init() const
```

AST · строки 72–75

```
74 Перебор — for (FSolverReal& Lambdas : LambdaArray)
74   Записывает в Lambdas значение (FSolverReal)0.
```

<a id="sym-1413466"></a>

## Chaos::Softs::FXPBDCorotatedTetrahedralConstraints::ApplyInSerial

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDCorotatedConstraints.h, строка 77 · prototype

```
void Chaos::Softs::FXPBDCorotatedTetrahedralConstraints::ApplyInSerial(FSolverParticlesRange & Particles,const FSolverReal Dt,const int32 ElementIndex) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399023)

<a id="sym-1413467"></a>

## Chaos::Softs::FXPBDCorotatedTetrahedralConstraints::ApplyInSerial

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDCorotatedConstraints.h, строка 79 · prototype

```
void Chaos::Softs::FXPBDCorotatedTetrahedralConstraints::ApplyInSerial(FSolverParticlesRange & Particles,const FSolverReal Dt) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399024)

<a id="sym-1413468"></a>

## Chaos::Softs::FXPBDCorotatedTetrahedralConstraints::ApplyInParallel

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDCorotatedConstraints.h, строка 81 · prototype

```
void Chaos::Softs::FXPBDCorotatedTetrahedralConstraints::ApplyInParallel(FSolverParticlesRange & Particles,const FSolverReal Dt) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399025)

<a id="sym-1413469"></a>

## Chaos::Softs::FXPBDCorotatedTetrahedralConstraints::ApplyInParallel

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDCorotatedConstraints.h, строка 83 · prototype

```
void Chaos::Softs::FXPBDCorotatedTetrahedralConstraints::ApplyInParallel(FSolverParticles & Particles,const FSolverReal Dt) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399027)

<a id="sym-1413470"></a>

## Chaos::Softs::FXPBDCorotatedTetrahedralConstraints::Apply

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDCorotatedConstraints.h, строка 85 · function

```
void Chaos::Softs::FXPBDCorotatedTetrahedralConstraints::Apply(FSolverParticlesRange & Particles,const FSolverReal Dt) const
```

Передаёт управление ApplyInParallel с аргументами Particles, Dt. Сам вызов записан как отдельная инструкция.

AST · строки 85–88

```
87 Вызывает ApplyInParallel(Particles, Dt)
```

<a id="sym-1413471"></a>

## Chaos::Softs::FXPBDCorotatedTetrahedralConstraints::ModifyDmInverseFromMuscleLength

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDCorotatedConstraints.h, строка 90 · prototype

```
void Chaos::Softs::FXPBDCorotatedTetrahedralConstraints::ModifyDmInverseFromMuscleLength(const int32 ElemIdx,const FSolverReal FiberLengthRatio,const PMatrix<FSolverReal,3,3> & FiberDir,const FSolverReal ContractionVolumeScale) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399030)

<a id="sym-1413472"></a>

## Chaos::Softs::FXPBDCorotatedTetrahedralConstraints::ModifyDmInverseSaveFromInflationVolumeScale

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDCorotatedConstraints.h, строка 92 · prototype

```
void Chaos::Softs::FXPBDCorotatedTetrahedralConstraints::ModifyDmInverseSaveFromInflationVolumeScale(const int32 ElemIdx,const FSolverReal InflationVolumeScale,const PMatrix<FSolverReal,3,3> & FiberDir)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399031)

<a id="sym-1413473"></a>

## Chaos::Softs::FXPBDCorotatedTetrahedralConstraints::ElementDmInv

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDCorotatedConstraints.h, строка 96 · function

```
PMatrix<FSolverReal,3,3> Chaos::Softs::FXPBDCorotatedTetrahedralConstraints::ElementDmInv(const int32 ElemIdx) const
```

AST · строки 96–105

```
98 Объявляет — PMatrix<FSolverReal, 3, 3> DmInv((FSolverReal)0.);
99 Цикл — for (int32 Row = 0; Row < 3; Row++)
100   Цикл — for (int32 Col = 0; Col < 3; Col++)
101     Вызывает DmInv.SetAt(Row, Col, DmInverse[(3 * 3) * ElemIdx + 3 * Row + Col])
104 Возвращает DmInv
```

<a id="sym-1413474"></a>

## Chaos::Softs::FXPBDCorotatedTetrahedralConstraints::ElementDmInvSave

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDCorotatedConstraints.h, строка 107 · function

```
PMatrix<FSolverReal,3,3> Chaos::Softs::FXPBDCorotatedTetrahedralConstraints::ElementDmInvSave(const int32 ElemIdx) const
```

AST · строки 107–116

```
109 Объявляет — PMatrix<FSolverReal, 3, 3> DmInv((FSolverReal)0.);
110 Цикл — for (int32 Row = 0; Row < 3; Row++)
111   Цикл — for (int32 Col = 0; Col < 3; Col++)
112     Вызывает DmInv.SetAt(Row, Col, DmInverseSave[(3 * 3) * ElemIdx + 3 * Row + Col])
115 Возвращает DmInv
```

<a id="sym-1413475"></a>

## Chaos::Softs::FXPBDCorotatedTetrahedralConstraints::DsInit

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDCorotatedConstraints.h, строка 118 · prototype

```
PMatrix<FSolverReal,3,3> Chaos::Softs::FXPBDCorotatedTetrahedralConstraints::DsInit(const int32 ElemIdx,const FSolverParticlesRange & InParticles) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399021)

<a id="sym-1413476"></a>

## Chaos::Softs::FXPBDCorotatedTetrahedralConstraints::DsInit

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDCorotatedConstraints.h, строка 120 · function

```
PMatrix<FSolverReal,3,3> Chaos::Softs::FXPBDCorotatedTetrahedralConstraints::DsInit(const int32 ElemIdx,const FSolverParticles & InParticles) const
```

AST · строки 120–123

```
122 Возвращает DsInit(ElemIdx, FSolverParticlesRange(InParticles))
```

<a id="sym-1413477"></a>

## Chaos::Softs::FXPBDCorotatedTetrahedralConstraints::Ds

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDCorotatedConstraints.h, строка 125 · prototype

```
PMatrix<FSolverReal,3,3> Chaos::Softs::FXPBDCorotatedTetrahedralConstraints::Ds(const int32 ElemIdx,const FSolverParticlesRange & InParticles) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399022)

<a id="sym-1413478"></a>

## Chaos::Softs::FXPBDCorotatedTetrahedralConstraints::F

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDCorotatedConstraints.h, строка 127 · function

```
PMatrix<FSolverReal,3,3> Chaos::Softs::FXPBDCorotatedTetrahedralConstraints::F(const int32 ElemIdx,const FSolverParticlesRange & InParticles) const
```

AST · строки 127–130

```
129 Возвращает ElementDmInv(ElemIdx) * Ds(ElemIdx, InParticles)
```

<a id="sym-1413479"></a>

## Chaos::Softs::FXPBDCorotatedTetrahedralConstraints::GetPolarGradient

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDCorotatedConstraints.h, строка 132 · prototype

```
TVec4<TVector<FSolverReal,3>> Chaos::Softs::FXPBDCorotatedTetrahedralConstraints::GetPolarGradient(const PMatrix<FSolverReal,3,3> & Fe,const PMatrix<FSolverReal,3,3> & Re,const PMatrix<FSolverReal,3,3> & DmInvT,const FSolverReal C1) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399028)

<a id="sym-1413480"></a>

## Chaos::Softs::FXPBDCorotatedTetrahedralConstraints::GetDeterminantGradient

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDCorotatedConstraints.h, строка 134 · prototype

```
TVec4<TVector<FSolverReal,3>> Chaos::Softs::FXPBDCorotatedTetrahedralConstraints::GetDeterminantGradient(const PMatrix<FSolverReal,3,3> & Fe,const PMatrix<FSolverReal,3,3> & DmInvT) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399029)

<a id="sym-1413481"></a>

## Chaos::Softs::FXPBDCorotatedTetrahedralConstraints::InitColor

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDCorotatedConstraints.h, строка 136 · prototype

```
void Chaos::Softs::FXPBDCorotatedTetrahedralConstraints::InitColor(const FSolverParticlesRange & Particles)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399032)

<a id="sym-1413482"></a>

## Chaos::Softs::FXPBDCorotatedTetrahedralConstraints::InitColor

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDCorotatedConstraints.h, строка 138 · function

```
void Chaos::Softs::FXPBDCorotatedTetrahedralConstraints::InitColor(const FSolverParticles & Particles)
```

AST · строки 138–141

```
140 Возвращает InitColor(FSolverParticlesRange(Particles))
```

<a id="sym-1413483"></a>

## Chaos::Softs::FXPBDCorotatedTetrahedralConstraints::GetDeterminantDelta

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDCorotatedConstraints.h, строка 143 · prototype

```
TVec4<TVector<FSolverReal,3>> Chaos::Softs::FXPBDCorotatedTetrahedralConstraints::GetDeterminantDelta(const FSolverParticlesRange & Particles,const FSolverReal Dt,const int32 ElementIndex,const FSolverReal Tol=(FSolverReal)1e-3) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399033)

<a id="sym-1413484"></a>

## Chaos::Softs::FXPBDCorotatedTetrahedralConstraints::GetPolarDelta

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDCorotatedConstraints.h, строка 145 · prototype

```
TVec4<TVector<FSolverReal,3>> Chaos::Softs::FXPBDCorotatedTetrahedralConstraints::GetPolarDelta(const FSolverParticlesRange & Particles,const FSolverReal Dt,const int32 ElementIndex,const FSolverReal Tol=(FSolverReal)1e-3) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399034)

<a id="sym-1413485"></a>

## Chaos::Softs::FXPBDCorotatedFiberTetrahedralConstraints::~FXPBDCorotatedFiberTetrahedralConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDCorotatedFiberConstraints.h, строка 43 · prototype

```
Chaos::Softs::FXPBDCorotatedFiberTetrahedralConstraints::~FXPBDCorotatedFiberTetrahedralConstraints()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1413486"></a>

## Chaos::Softs::FXPBDCorotatedFiberTetrahedralConstraints::GetFiberDir

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDCorotatedFiberConstraints.h, строка 45 · function

```
TVector<FSolverReal,3> Chaos::Softs::FXPBDCorotatedFiberTetrahedralConstraints::GetFiberDir()
```

AST · строки 45–45

```
45 Возвращает FiberDir
```

<a id="sym-1413487"></a>

## Chaos::Softs::FXPBDCorotatedFiberTetrahedralConstraints::SetActivation

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDCorotatedFiberConstraints.h, строка 47 · function

```
void Chaos::Softs::FXPBDCorotatedFiberTetrahedralConstraints::SetActivation(const FSolverReal AlphaIn)
```

Выполняет присваивание AlphaActivation из AlphaIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 47–47

```
47 Записывает в AlphaActivation значение AlphaIn
```

<a id="sym-1413488"></a>

## Chaos::Softs::FXPBDCorotatedFiberTetrahedralConstraints::SetTime

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDCorotatedFiberConstraints.h, строка 49 · function

```
void Chaos::Softs::FXPBDCorotatedFiberTetrahedralConstraints::SetTime(const float Time) const
```

AST · строки 49–57

```
50 Объявляет — float FinalTime = 4.0f;
51 Объявляет — float CurrentTime = Time;
52 Цикл с условием — while (CurrentTime > FinalTime)
54   Обновляет CurrentTime операцией -= с FinalTime
56 Записывает в AlphaActivation значение (FSolverReal)1. - (FSolverReal)4. / FinalTime * FMath::Abs(CurrentTime - FinalTime / (FSolverReal)2.)
```

<a id="sym-1413489"></a>

## Chaos::Softs::FXPBDCorotatedFiberTetrahedralConstraints::ApplyInSerial

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDCorotatedFiberConstraints.h, строка 59 · function

```
void Chaos::Softs::FXPBDCorotatedFiberTetrahedralConstraints::ApplyInSerial(FSolverParticlesRange & Particles,const FSolverReal Dt,const int32 ElementIndex) const
```

AST · строки 59–83

```
61 Объявляет — TVec4<TVector<FSolverReal, 3>> PolarDelta = Base::GetPolarDelta(Particles, Dt, ElementIndex);
63 Цикл — for (int i = 0; i < 4; i++)
65   Обновляет Particles.P(MeshConstraints[ElementIndex][i]) операцией += с PolarDelta[i]
68 Объявляет — TVec4<TVector<FSolverReal, 3>> DetDelta = Base::GetDeterminantDelta(Particles, Dt, ElementIndex);
70 Цикл — for (int i = 0; i < 4; i++)
72   Обновляет Particles.P(MeshConstraints[ElementIndex][i]) операцией += с DetDelta[i]
75 Объявляет — TVec4<TVector<FSolverReal, 3>> FiberDelta = GetFiberDelta(Particles, Dt, ElementIndex);
77 Цикл — for (int i = 0; i < 4; i++)
79   Обновляет Particles.P(MeshConstraints[ElementIndex][i]) операцией += с FiberDelta[i]
```

<a id="sym-1413490"></a>

## Chaos::Softs::FXPBDCorotatedFiberTetrahedralConstraints::GetFiberGradient

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDCorotatedFiberConstraints.h, строка 85 · function

```
TVec4<TVector<FSolverReal,3>> Chaos::Softs::FXPBDCorotatedFiberTetrahedralConstraints::GetFiberGradient(const FSolverReal dFpdL,const FSolverReal dFadL,const FSolverReal C3,const TVec4<TVector<FSolverReal,3>> & dLdX) const
```

AST · строки 85–108

```
87 Объявляет — FSolverReal dC3dL = (FSolverReal)0.5 * (dFpdL + AlphaActivation * dFadL);
88 Если (C3 == 0)
90   Возвращает TVec4<TVector<FSolverReal, 3>>(TVector<FSolverReal, 3>((FSolverReal)0.))
92 Иначе
94   Обновляет dC3dL операцией /= с C3
97 Объявляет — TVec4<TVector<FSolverReal, 3>> dC3(TVector<FSolverReal, 3>((FSolverReal)0.));
98 Цикл — for (int32 i = 0; i < 4; i++)
100   Цикл — for (int32 j = 0; j < 3; j++)
102     Записывает в dC3[i][j] значение dC3dL * dLdX[i][j]
106 Возвращает dC3
```

<a id="sym-1413491"></a>

## Chaos::Softs::FXPBDCorotatedFiberTetrahedralConstraints::GetFiberDelta

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDCorotatedFiberConstraints.h, строка 113 · function

```
TVec4<TVector<FSolverReal,3>> Chaos::Softs::FXPBDCorotatedFiberTetrahedralConstraints::GetFiberDelta(const FSolverParticlesRange & Particles,const FSolverReal Dt,const int32 ElementIndex,const FSolverReal Tol=FSolverReal (1e-3)) const
```

AST · строки 113–229

```
115 Объявляет — const PMatrix<FSolverReal, 3, 3> Fe = Base::F(ElementIndex, Particles);
117 Объявляет — PMatrix<FSolverReal, 3, 3> Re((FSolverReal)0.), Se((FSolverReal)0.);
119 Вызывает Chaos::PolarDecomposition(Fe, Re, Se)
122 Объявляет — TVector<FSolverReal, 3> FeV = Fe.GetTransposed() * FiberDir;
123 Объявляет — TVector<FSolverReal, 3> DmInverseV = Base::ElementDmInv(ElementIndex).GetTransposed() * FiberDir;
124 Объявляет — FSolverReal L = FeV.Size();
125 Объявляет — TVec4<TVector<FSolverReal, 3>> dLdX(TVector<FSolverReal, 3>((FSolverReal)0.));
126 Цикл — for (int32 alpha = 0; alpha < 3; alpha++)
128   Цикл — for (int32 s = 0; s < 3; s++)
130     Обновляет dLdX[0][alpha] операцией -= с FeV[alpha] * DmInverseV[s] / L
134 Цикл — for (int32 ie = 1; ie < 4; ie++)
136   Цикл — for (int32 alpha = 0; alpha < 3; alpha++)
138     Записывает в dLdX[ie][alpha] значение FeV[alpha] * DmInverseV[ie - 1] / L
142 Объявляет — FSolverReal LambdaOFL = (FSolverReal)1.4;
143 Объявляет — FSolverReal P1 = (FSolverReal)0.05;
144 Объявляет — FSolverReal P2 = (FSolverReal)6.6;
145 Объявляет — FSolverReal FpIntegral = (FSolverReal)0.;
146 Объявляет — FSolverReal FaIntegral = (FSolverReal)0.;
148 Объявляет — FSolverReal C3 = (FSolverReal)0.;
149 Объявляет — FSolverReal AlphaTilde = LambdaOFL / (SigmaMax * Dt * Dt * Measure[ElementIndex]);
150 Объявляет — FSolverReal dFpdL = (FSolverReal)0.;
151 Объявляет — FSolverReal dFadL = (FSolverReal)0.;
153 Если (L > LambdaOFL)
155   Записывает в FpIntegral значение P1 * LambdaOFL / P2 * FMath::Exp(P2 * (L / LambdaOFL - (FSolverReal)1.)) - P1 * (L - LambdaOFL)
156   Записывает в dFpdL значение P1 * FMath::Exp(P2 * (L / LambdaOFL - (FSolverReal)1.)) - P1
158 Если (L > (FSolverReal)0.4 * LambdaOFL && L < (FSolverReal)0.6 * LambdaOFL)
160   Записывает в FaIntegral значение (FSolverReal)3. * LambdaOFL * FMath::Pow((L / LambdaOFL - (FSolverReal)0.4), 3)
161   Записывает в dFadL значение (FSolverReal)9. * FMath::Pow((L / LambdaOFL - (FSolverReal)0.4), 2)
163 Иначе
163   Если (L >= (FSolverReal)0.6 * LambdaOFL && L <= (FSolverReal)1.4 * LambdaOFL)
165     Записывает в FaIntegral значение (FSolverReal)3. * LambdaOFL * (FSolverReal)0.008 + L - (FSolverReal)4. / (FSolverReal)3. * LambdaOFL * FMath::Pow(L / LambdaOFL - (FSolverReal)1., 3) - (FSolverReal)0.6 * LambdaOFL - (FSolverReal)4. / (FSolverReal)3. * LambdaOFL * FMath::Pow((FSolverReal)0.4, 3)
166     Записывает в dFadL значение (FSolverReal)1. - (FSolverReal)4. * FMath::Pow(L / LambdaOFL - (FSolverReal)1., 2)
168   Иначе
168     Если (L > (FSolverReal)1.4 * LambdaOFL && L <= (FSolverReal)1.6 * LambdaOFL)
170       Записывает в FaIntegral значение (FSolverReal)3. * LambdaOFL * (FSolverReal)0.008 + (FSolverReal)0.8 * LambdaOFL - (FSolverReal)8. / (FSolverReal)3. * LambdaOFL * FMath::Pow((FSolverReal)0.4, 3) + (FSolverReal)3. * LambdaOFL * FMath::Pow(L / LambdaOFL - (FSolverReal)1.6, 3) + (FSolverReal)3. * LambdaOFL * (FSolverReal)0.008
171       Записывает в dFadL значение (FSolverReal)9. * FMath::Pow((L / LambdaOFL - (FSolverReal)1.6), 2)
174     Иначе
174       Если (L > (FSolverReal)1.6 * LambdaOFL)
176         Записывает в FaIntegral значение (FSolverReal)3. * LambdaOFL * (FSolverReal)0.008 + (FSolverReal)0.8 * LambdaOFL - (FSolverReal)8. / (FSolverReal)3. * LambdaOFL * FMath::Pow((FSolverReal)0.4, 3) + (FSolverReal)3. * LambdaOFL * (FSolverReal)0.008
177         Записывает в dFadL значение (FSolverReal)0.
181 Записывает в C3 значение FMath::Sqrt(FpIntegral + AlphaActivation * FaIntegral)
194 Объявляет — TVec4<TVector<FSolverReal, 3>> dC3 = GetFiberGradient(dFpdL,dFadL, C3, dLdX);
205 Объявляет — FSolverReal DLambda = -C3 - AlphaTilde * LambdaArray[2 * ElementIndex + 2];
207 Объявляет — FSolverReal Denom = AlphaTilde;
208 Цикл — for (int i = 0; i < 4; i++)
210   Цикл — for (int j = 0; j < 3; j++)
212     Обновляет Denom операцией += с dC3[i][j] * Particles.InvM(MeshConstraints[ElementIndex][i]) * dC3[i][j]
215 Обновляет DLambda операцией /= с Denom
216 Обновляет LambdaArray[2 * ElementIndex + 2] операцией += с DLambda
217 Объявляет — TVec4<TVector<FSolverReal, 3>> Delta(TVector<FSolverReal, 3>((FSolverReal)0.));
218 Цикл — for (int i = 0; i < 4; i++)
220   Цикл — for (int j = 0; j < 3; j++)
222     Записывает в Delta[i][j] значение Particles.InvM(MeshConstraints[ElementIndex][i]) * dC3[i][j] * DLambda
225 Возвращает Delta
```

<a id="sym-1413492"></a>

## Chaos::Softs::TXPBDEmbeddedSpringConstraints::TXPBDEmbeddedSpringConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDEmbeddedSpringConstraints.h, строка 46 · prototype

```
Chaos::Softs::TXPBDEmbeddedSpringConstraints::TXPBDEmbeddedSpringConstraints(const FSolverParticlesRange & Particles,const TConstArrayView<TArray<int32>> & InSourceIndices,const TConstArrayView<TArray<FRealSingle>> & InSourceWeights,const TConstArrayView<TArray<int32>> & InTargetIndices,const TConstArrayView<TArray<FRealSingle>> & InTargetWeights,const TConstArrayView<FRealSingle> & InSpringLengths,const TConstArrayView<FRealSingle> & InExtensionStiffnessMultipliers,const TConstArrayView<FRealSingle> & InCompressionStiffnessMultipliers,const TConstArrayView<FRealSingle> & InDampingMultipliers,const FSolverVec2 & InExtensionStiffness,const FSolverVec2 & InCompressionStiffness,const FSolverVec2 & InDampingRatio)
```

[Разбор связанной реализации](symbols-1414.md#sym-1413506)

<a id="sym-1413493"></a>

## Chaos::Softs::TXPBDEmbeddedSpringConstraints::~TXPBDEmbeddedSpringConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDEmbeddedSpringConstraints.h, строка 60 · prototype

```
Chaos::Softs::TXPBDEmbeddedSpringConstraints::~TXPBDEmbeddedSpringConstraints()
```

Явное объявление · строки 60–60

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1413494"></a>

## Chaos::Softs::TXPBDEmbeddedSpringConstraints::Init

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDEmbeddedSpringConstraints.h, строка 62 · function

```
void Chaos::Softs::TXPBDEmbeddedSpringConstraints::Init()
```

AST · строки 62–68

```
64 Вызывает Lambdas.Reset()
65 Вызывает Lambdas.SetNumZeroed(Constraints.Num())
66 Вызывает LambdasDamping.Reset()
67 Вызывает LambdasDamping.SetNumZeroed(Constraints.Num())
```

<a id="sym-1413495"></a>

## Chaos::Softs::TXPBDEmbeddedSpringConstraints::ApplyProperties

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDEmbeddedSpringConstraints.h, строка 70 · function

```
void Chaos::Softs::TXPBDEmbeddedSpringConstraints::ApplyProperties(const FSolverReal,const int32)
```

AST · строки 70–72

```
71 Пустое тело функции.
```

<a id="sym-1413496"></a>

## Chaos::Softs::TXPBDEmbeddedSpringConstraints::Apply

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDEmbeddedSpringConstraints.h, строка 74 · prototype

```
void Chaos::Softs::TXPBDEmbeddedSpringConstraints::Apply(FSolverParticlesRange & Particles,const FSolverReal Dt) const
```

[Разбор связанной реализации](symbols-1414.md#sym-1413509)

<a id="sym-1413497"></a>

## Chaos::Softs::TXPBDEmbeddedSpringConstraints::GetConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDEmbeddedSpringConstraints.h, строка 76 · function

```
const TArray<TVector<int32,N>> & Chaos::Softs::TXPBDEmbeddedSpringConstraints::GetConstraints() const
```

Границы Ctags · строки 76–79

```
78 Возвращает Constraints
```

<a id="sym-1413498"></a>

## Chaos::Softs::TXPBDEmbeddedSpringConstraints::GetWeights

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDEmbeddedSpringConstraints.h, строка 80 · function

```
const TArray<TVector<FSolverReal,N>> & Chaos::Softs::TXPBDEmbeddedSpringConstraints::GetWeights() const
```

Границы Ctags · строки 80–83

```
82 Возвращает Weights
```

<a id="sym-1413499"></a>

## Chaos::Softs::TXPBDEmbeddedSpringConstraints::GetSpringLengths

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDEmbeddedSpringConstraints.h, строка 84 · function

```
const TArray<FSolverReal> & Chaos::Softs::TXPBDEmbeddedSpringConstraints::GetSpringLengths() const
```

Границы Ctags · строки 84–87

```
86 Возвращает SpringLengths
```

<a id="sym-1413500"></a>

## Chaos::Softs::TXPBDEmbeddedSpringConstraints::GetExtensionStiffness

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDEmbeddedSpringConstraints.h, строка 88 · function

```
FSolverReal Chaos::Softs::TXPBDEmbeddedSpringConstraints::GetExtensionStiffness(const int32 ConstraintIndex) const
```

Возвращает результат ExtensionStiffness.GetValue с аргументами ConstraintIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–91

```
90 Возвращает ExtensionStiffness.GetValue(ConstraintIndex)
```

<a id="sym-1413501"></a>

## Chaos::Softs::TXPBDEmbeddedSpringConstraints::GetCompressionStiffness

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDEmbeddedSpringConstraints.h, строка 92 · function

```
FSolverReal Chaos::Softs::TXPBDEmbeddedSpringConstraints::GetCompressionStiffness(const int32 ConstraintIndex) const
```

Возвращает результат CompressionStiffness.GetValue с аргументами ConstraintIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–95

```
94 Возвращает CompressionStiffness.GetValue(ConstraintIndex)
```

<a id="sym-1413502"></a>

## Chaos::Softs::TXPBDEmbeddedSpringConstraints::InitColorAndRemap

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDEmbeddedSpringConstraints.h, строка 99 · prototype

```
void Chaos::Softs::TXPBDEmbeddedSpringConstraints::InitColorAndRemap(const FSolverParticlesRange & Particles)
```

[Разбор связанной реализации](symbols-1414.md#sym-1413508)

<a id="sym-1413503"></a>

## Chaos::Softs::TXPBDEmbeddedSpringConstraints::InitColor

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDEmbeddedSpringConstraints.h, строка 102 · prototype

```
void Chaos::Softs::TXPBDEmbeddedSpringConstraints::InitColor(const FSolverParticlesRange & Particles)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399035)

<a id="sym-1413504"></a>

## Chaos::Softs::TXPBDEmbeddedSpringConstraints::ApplyISPC

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDEmbeddedSpringConstraints.h, строка 103 · prototype

```
void Chaos::Softs::TXPBDEmbeddedSpringConstraints::ApplyISPC(FSolverParticlesRange & Particles,const FSolverReal Dt) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399036)

<a id="sym-1413505"></a>

## Chaos::Softs::TXPBDEmbeddedSpringConstraints::ApplyInternal

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDEmbeddedSpringConstraints.h, строка 105 · prototype

```
void Chaos::Softs::TXPBDEmbeddedSpringConstraints::ApplyInternal(FSolverParticlesRange & Particles,const FSolverReal Dt) const
```

[Разбор связанной реализации](symbols-1414.md#sym-1413510)

<a id="sym-1413506"></a>

## Chaos::Softs::TXPBDEmbeddedSpringConstraints::TXPBDEmbeddedSpringConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDEmbeddedSpringConstraints.h, строка 124 · function

```
Chaos::Softs::TXPBDEmbeddedSpringConstraints::TXPBDEmbeddedSpringConstraints(const FSolverParticlesRange & Particles,const TConstArrayView<TArray<int32>> & InSourceIndices,const TConstArrayView<TArray<FRealSingle>> & InSourceWeights,const TConstArrayView<TArray<int32>> & InTargetIndices,const TConstArrayView<TArray<FRealSingle>> & InTargetWeights,const TConstArrayView<FRealSingle> & InSpringLengths,const TConstArrayView<FRealSingle> & InExtensionStiffnessMultipliers,const TConstArrayView<FRealSingle> & InCompressionStiffnessMultipliers,const TConstArrayView<FRealSingle> & InDampingMultipliers,const FSolverVec2 & InExtensionStiffness,const FSolverVec2 & InCompressionStiffness,const FSolverVec2 & InDampingRatio)
```

AST · строки 124–202

```
137 Инициализирует — : ExtensionStiffness(InExtensionStiffness.ClampAxes(MinStiffness, MaxStiffness), InExtensionStiffnessMultipliers, InSourceIndices.Num(), FSolverVec2(MinStiffness, MaxStiffness)) , CompressionStiffness(InCompressionStiffness.ClampAxes(MinStiffness, MaxStiffness), InCompressionStiffnessMultipliers, InSourceIndices.Num(), FSolverVec2(MinStiffness, MaxStiffness)) , DampingRatio(InDampingRatio.ClampAxes(MinDampingRatio, MaxDampingRatio), InDampingMultipliers, InSourceIndices.Num(), FSolverVec2(MinDampingRatio, MaxDampingRatio))
142 Объявляет — const int32 NumConstraints = InSourceIndices.Num();
143 Вызывает check(InSourceWeights.Num() == NumConstraints)
144 Вызывает check(InTargetIndices.Num() == NumConstraints)
145 Вызывает check(InTargetWeights.Num() == NumConstraints)
146 Вызывает check(InSpringLengths.Num() == NumConstraints)
147 Вызывает check(InExtensionStiffnessMultipliers.IsEmpty() || InExtensionStiffnessMultipliers.Num() == NumConstraints)
148 Вызывает check(InCompressionStiffnessMultipliers.IsEmpty() || InCompressionStiffnessMultipliers.Num() == NumConstraints)
149 Вызывает check(InDampingMultipliers.IsEmpty() || InDampingMultipliers.Num() == NumConstraints)
151 Вызывает Constraints.Reserve(NumConstraints)
152 Вызывает Weights.Reserve(NumConstraints)
153 Вызывает SpringLengths.Reserve(NumConstraints)
155 Вызывает OrigMapToReordered.SetNumUninitialized(NumConstraints)
157 Объявляет — auto IsKinematic = [&Particles](const TArray<int32>& Indices, const TArray<FRealSingle>& InWeights, int32 ExpectedNum) { for (int32 Idx = 0; Idx < ExpectedNum; ++Idx) { if (InWeights[Idx] != 0.f && Particles.InvM(Indices[Idx]) != 0.f) { return false; } } return true; };
169 Цикл — for (int32 ConstraintIdx = 0; ConstraintIdx < NumConstraints; ++ConstraintIdx)
171   Если (IsKinematic(InSourceIndices[ConstraintIdx], InSourceWeights[ConstraintIdx], Source) && IsKinematic(InTargetIndices[ConstraintIdx], InTargetWeights[ConstraintIdx], Target))
175     Записывает в OrigMapToReordered[ConstraintIdx] значение INDEX_NONE
176     Переходит к следующей итерации — continue;
179   Объявляет — TVector<int32, N> Constraint;
180   Объявляет — TVector<FSolverReal, N> Weight;
181   Цикл — for (int32 Idx = 0; Idx < Source; ++Idx)
183     Записывает в Constraint[Idx] значение InSourceIndices[ConstraintIdx][Idx]
184     Записывает в Weight[Idx] значение InSourceWeights[ConstraintIdx][Idx]
187   Цикл — for (int32 Idx = 0; Idx < Target; ++Idx)
189     Записывает в Weight[Source + Idx] значение -InTargetWeights[ConstraintIdx][Idx]
190     Записывает в Constraint[Source + Idx] значение InTargetIndices[ConstraintIdx][Idx]
193   Объявляет — const int32 NewConstraintIndex = Constraints.Emplace(Constraint);
194   Вызывает Weights.Emplace(Weight)
195   Вызывает SpringLengths.Emplace(InSpringLengths[ConstraintIdx])
197   Записывает в OrigMapToReordered[ConstraintIdx] значение NewConstraintIndex
201 Вызывает InitColorAndRemap(Particles)
```

<a id="sym-1413507"></a>

## Chaos::Softs::TXPBDEmbeddedSpringConstraints::TXPBDEmbeddedSpringConstraints::__anond3abd3760102

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDEmbeddedSpringConstraints.h, строка 158 · function

```
Chaos::Softs::TXPBDEmbeddedSpringConstraints::TXPBDEmbeddedSpringConstraints::__anond3abd3760102(const TArray<int32>& Indices, const TArray<FRealSingle>& InWeights, int32 ExpectedNum)
```

Лямбда AST · строки 158–167

```
157 Захват лямбды — [&Particles]
159 Цикл — for (int32 Idx = 0; Idx < ExpectedNum; ++Idx)
161   Если (InWeights[Idx] != 0.f && Particles.InvM(Indices[Idx]) != 0.f)
163     Возвращает false
166 Возвращает true
```

<a id="sym-1413508"></a>

## Chaos::Softs::TXPBDEmbeddedSpringConstraints::InitColorAndRemap

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDEmbeddedSpringConstraints.h, строка 205 · function

```
void Chaos::Softs::TXPBDEmbeddedSpringConstraints::InitColorAndRemap(const FSolverParticlesRange & Particles)
```

AST · строки 205–218

```
207 Ветка препроцессора — #if INTEL_ISPC
208   Если (bCanUseISPC)
210     Вызывает InitColor(Particles)
214 Объявляет — const int32 NumConstraints = Constraints.Num();
215 Вызывает ExtensionStiffness.ReorderIndicesAndShrink(OrigMapToReordered, NumConstraints)
216 Вызывает CompressionStiffness.ReorderIndicesAndShrink(OrigMapToReordered, NumConstraints)
217 Вызывает DampingRatio.ReorderIndicesAndShrink(OrigMapToReordered, NumConstraints)
```

<a id="sym-1413509"></a>

## Chaos::Softs::TXPBDEmbeddedSpringConstraints::Apply

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDEmbeddedSpringConstraints.h, строка 221 · function

```
void Chaos::Softs::TXPBDEmbeddedSpringConstraints::Apply(FSolverParticlesRange & Particles,const FSolverReal Dt) const
```

AST с фрагментами · строки 221–234

```
223 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(TXPBDEmbeddedSpringConstraints_Apply)
224 Ветка препроцессора — #if INTEL_ISPC
225   Если (bChaos_XPBDSpring_ISPC_Enabled && bCanUseISPC)
227     Вызывает ApplyISPC(Particles, Dt)
229   Фрагмент с неоднозначным синтаксисом — else
232 Вызывает ApplyInternal(Particles, Dt)
```

<a id="sym-1413510"></a>

## Chaos::Softs::TXPBDEmbeddedSpringConstraints::ApplyInternal

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDEmbeddedSpringConstraints.h, строка 237 · function

```
void Chaos::Softs::TXPBDEmbeddedSpringConstraints::ApplyInternal(FSolverParticlesRange & Particles,const FSolverReal Dt) const
```

AST · строки 237–267

```
239 Объявляет — const bool bDampingHasWeightMap = DampingRatio.HasWeightMap();
240 Объявляет — const FSolverReal DampingNoMap = (FSolverReal)DampingRatio;
241 Если (DampingNoMap > 0 || bDampingHasWeightMap)
244   Цикл — for (int32 ConstraintIndex = 0; ConstraintIndex < Constraints.Num(); ++ConstraintIndex)
246     Объявляет — const FSolverVec3 Delta = Spring::GetXPBDEmbeddedSpringDampingDelta(Particles, Dt, Constraints[ConstraintIndex], Weights[ConstraintIndex], SpringLengths[ConstraintIndex], LambdasDamping[ConstraintIndex], ExtensionStiffness.GetValue(ConstraintIndex), CompressionStiffness.GetValue(ConstraintIndex), DampingRatio.GetValue(ConstraintIndex));
248     Цикл — for (int32 NIndex = 0; NIndex < N; ++NIndex)
250       Объявляет — const int32 NodeIndex = Constraints[ConstraintIndex][NIndex];
251       Обновляет Particles.P(NodeIndex) операцией += с Particles.InvM(NodeIndex) * Weights[ConstraintIndex][NIndex] * Delta
257 Цикл — for (int32 ConstraintIndex = 0; ConstraintIndex < Constraints.Num(); ++ConstraintIndex)
259   Объявляет — const FSolverVec3 Delta = Spring::GetXPBDEmbeddedSpringDelta(Particles, Dt, Constraints[ConstraintIndex], Weights[ConstraintIndex], SpringLengths[ConstraintIndex], Lambdas[ConstraintIndex], ExtensionStiffness.GetValue(ConstraintIndex), CompressionStiffness.GetValue(ConstraintIndex));
261   Цикл — for (int32 NIndex = 0; NIndex < N; ++NIndex)
263     Объявляет — const int32 NodeIndex = Constraints[ConstraintIndex][NIndex];
264     Обновляет Particles.P(NodeIndex) операцией += с Particles.InvM(NodeIndex) * Weights[ConstraintIndex][NIndex] * Delta
```

<a id="sym-1413511"></a>

## Chaos::Softs::FXPBDVertexConstraints::IsEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDEmbeddedSpringConstraints.h, строка 275 · function

```
bool Chaos::Softs::FXPBDVertexConstraints::IsEnabled(const FCollectionPropertyConstFacade & PropertyCollection)
```

Возвращает результат IsVertexSpringExtensionStiffnessEnabled с аргументами PropertyCollection, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 275–278

```
277 Возвращает IsVertexSpringExtensionStiffnessEnabled(PropertyCollection, false)
```

<a id="sym-1413512"></a>

## Chaos::Softs::FXPBDVertexConstraints::FXPBDVertexConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDEmbeddedSpringConstraints.h, строка 280 · prototype

```
Chaos::Softs::FXPBDVertexConstraints::FXPBDVertexConstraints(const FSolverParticlesRange & Particles,const FCollectionPropertyConstFacade & PropertyCollection,const FEmbeddedSpringConstraintFacade & SpringConstraintFacade)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399037)

<a id="sym-1413513"></a>

## Chaos::Softs::FXPBDVertexConstraints::SetProperties

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDEmbeddedSpringConstraints.h, строка 286 · prototype

```
void Chaos::Softs::FXPBDVertexConstraints::SetProperties(const FCollectionPropertyConstFacade & PropertyCollection)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399038)

<a id="sym-1413514"></a>

## Chaos::Softs::FXPBDVertexConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDEmbeddedSpringConstraints.h, строка 289 · prototype

```
Chaos::Softs::FXPBDVertexConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME(VertexSpringExtensionStiffness,float)
```

[Одноимённые определения макроса](macros.md#macro-1909)

<a id="sym-1413515"></a>

## Chaos::Softs::FXPBDVertexConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDEmbeddedSpringConstraints.h, строка 290 · prototype

```
Chaos::Softs::FXPBDVertexConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME(VertexSpringCompressionStiffness,float)
```

[Одноимённые определения макроса](macros.md#macro-1909)

<a id="sym-1413516"></a>

## Chaos::Softs::FXPBDVertexConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDEmbeddedSpringConstraints.h, строка 291 · prototype

```
Chaos::Softs::FXPBDVertexConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME(VertexSpringDamping,float)
```

[Одноимённые определения макроса](macros.md#macro-1909)

<a id="sym-1413517"></a>

## Chaos::Softs::FXPBDVertexFaceConstraints::IsEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDEmbeddedSpringConstraints.h, строка 300 · function

```
bool Chaos::Softs::FXPBDVertexFaceConstraints::IsEnabled(const FCollectionPropertyConstFacade & PropertyCollection)
```

Возвращает результат IsVertexFaceSpringExtensionStiffnessEnabled с аргументами PropertyCollection, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 300–303

```
302 Возвращает IsVertexFaceSpringExtensionStiffnessEnabled(PropertyCollection, false)
```

<a id="sym-1413518"></a>

## Chaos::Softs::FXPBDVertexFaceConstraints::FXPBDVertexFaceConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDEmbeddedSpringConstraints.h, строка 305 · prototype

```
Chaos::Softs::FXPBDVertexFaceConstraints::FXPBDVertexFaceConstraints(const FSolverParticlesRange & Particles,const FCollectionPropertyConstFacade & PropertyCollection,const FEmbeddedSpringConstraintFacade & SpringConstraintFacade)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399039)

<a id="sym-1413519"></a>

## Chaos::Softs::FXPBDVertexFaceConstraints::SetProperties

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDEmbeddedSpringConstraints.h, строка 311 · prototype

```
void Chaos::Softs::FXPBDVertexFaceConstraints::SetProperties(const FCollectionPropertyConstFacade & PropertyCollection)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399040)

<a id="sym-1413520"></a>

## Chaos::Softs::FXPBDVertexFaceConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDEmbeddedSpringConstraints.h, строка 314 · prototype

```
Chaos::Softs::FXPBDVertexFaceConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME(VertexFaceSpringExtensionStiffness,float)
```

[Одноимённые определения макроса](macros.md#macro-1909)

<a id="sym-1413521"></a>

## Chaos::Softs::FXPBDVertexFaceConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDEmbeddedSpringConstraints.h, строка 315 · prototype

```
Chaos::Softs::FXPBDVertexFaceConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME(VertexFaceSpringCompressionStiffness,float)
```

[Одноимённые определения макроса](macros.md#macro-1909)

<a id="sym-1413522"></a>

## Chaos::Softs::FXPBDVertexFaceConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDEmbeddedSpringConstraints.h, строка 316 · prototype

```
Chaos::Softs::FXPBDVertexFaceConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME(VertexFaceSpringDamping,float)
```

[Одноимённые определения макроса](macros.md#macro-1909)

<a id="sym-1413523"></a>

## Chaos::Softs::FXPBDFaceConstraints::IsEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDEmbeddedSpringConstraints.h, строка 325 · function

```
bool Chaos::Softs::FXPBDFaceConstraints::IsEnabled(const FCollectionPropertyConstFacade & PropertyCollection)
```

Возвращает результат IsFaceSpringExtensionStiffnessEnabled с аргументами PropertyCollection, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 325–328

```
327 Возвращает IsFaceSpringExtensionStiffnessEnabled(PropertyCollection, false)
```

<a id="sym-1413524"></a>

## Chaos::Softs::FXPBDFaceConstraints::FXPBDFaceConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDEmbeddedSpringConstraints.h, строка 330 · prototype

```
Chaos::Softs::FXPBDFaceConstraints::FXPBDFaceConstraints(const FSolverParticlesRange & Particles,const FCollectionPropertyConstFacade & PropertyCollection,const FEmbeddedSpringConstraintFacade & SpringConstraintFacade)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399041)

<a id="sym-1413525"></a>

## Chaos::Softs::FXPBDFaceConstraints::SetProperties

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDEmbeddedSpringConstraints.h, строка 336 · prototype

```
void Chaos::Softs::FXPBDFaceConstraints::SetProperties(const FCollectionPropertyConstFacade & PropertyCollection)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399042)

<a id="sym-1413526"></a>

## Chaos::Softs::FXPBDFaceConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDEmbeddedSpringConstraints.h, строка 339 · prototype

```
Chaos::Softs::FXPBDFaceConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME(FaceSpringExtensionStiffness,float)
```

[Одноимённые определения макроса](macros.md#macro-1909)

<a id="sym-1413527"></a>

## Chaos::Softs::FXPBDFaceConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDEmbeddedSpringConstraints.h, строка 340 · prototype

```
Chaos::Softs::FXPBDFaceConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME(FaceSpringCompressionStiffness,float)
```

[Одноимённые определения макроса](macros.md#macro-1909)

<a id="sym-1413528"></a>

## Chaos::Softs::FXPBDFaceConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDEmbeddedSpringConstraints.h, строка 341 · prototype

```
Chaos::Softs::FXPBDFaceConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME(FaceSpringDamping,float)
```

[Одноимённые определения макроса](macros.md#macro-1909)

<a id="sym-1413529"></a>

## Chaos::Softs::FXPBDGridBasedCorotatedTetrahedralConstraints::FXPBDGridBasedCorotatedTetrahedralConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDGridBasedCorotatedConstraints.h, строка 35 · function

```
Chaos::Softs::FXPBDGridBasedCorotatedTetrahedralConstraints::FXPBDGridBasedCorotatedTetrahedralConstraints(const FSolverParticles & InParticles,const TArray<TVector<int32,4>> & InMesh,const FSolverReal GridDx=(FSolverReal).1,const bool bRecordMetricIn=true,const FSolverReal MaxDtIn=(FSolverReal).1,const FSolverReal MinDtIn=(FSolverReal).01,const FSolverReal CFLCoeffIn=(FSolverReal).4,const FSolverReal & EMesh=(FSolverReal)1000.0,const FSolverReal & NuMesh=(FSolverReal).3)
```

AST · строки 35–80

```
46 Инициализирует — : Base(InParticles, InMesh, GridDx, EMesh, NuMesh), MaxDt(MaxDtIn), MinDt(MinDtIn), CFLCoeff(CFLCoeffIn), MPMGrid(GridDx), MPMTransfer(MPMGrid, InParticles.Size()), PreviousColoringPtr(nullptr)
49 Вызывает MPMGrid.UpdateGridFromPositions(InParticles)
51 Вызывает LambdaArray.Init((FSolverReal)0., 2 * MeshConstraints.Num())
52 Вызывает DmInverse.Init((FSolverReal)0., 9 * MeshConstraints.Num())
53 Вызывает Measure.Init((FSolverReal)0., MeshConstraints.Num())
54 Записывает в Lambda значение EMesh * NuMesh / (((FSolverReal)1. + NuMesh) * ((FSolverReal)1. - (FSolverReal)2. * NuMesh))
55 Записывает в Mu значение EMesh / ((FSolverReal)2. * ((FSolverReal)1. + NuMesh))
56 Вызывает LambdaElementArray.Init(Lambda, MeshConstraints.Num())
57 Вызывает MuElementArray.Init(Mu, MeshConstraints.Num())
58 Цикл — for (int e = 0; e < InMesh.Num(); e++)
60   Объявляет — PMatrix<FSolverReal, 3, 3> Dm = Base::DsInit(e, InParticles);
61   Объявляет — PMatrix<FSolverReal, 3, 3> DmInv = Dm.Inverse();
62   Цикл — for (int r = 0; r < 3; r++)
63     Цикл — for (int c = 0; c < 3; c++)
64       Записывает в DmInverse[(3 * 3) * e + 3 * r + c] значение DmInv.GetAt(r, c)
68   Записывает в Measure[e] значение Dm.Determinant() / (FSolverReal)6.
70   Если (Measure[e] < (FSolverReal)0.)
72     Записывает в Measure[e] значение -Measure[e]
77 Записывает в ElementsPerColor значение FGraphColoring::ComputeGraphColoringAllDynamic(MeshConstraints, InParticles)
78 Вызывает Init(InParticles, (FSolverReal)0.)
79 Вызывает WriteGridNodes()
```

<a id="sym-1413530"></a>

## Chaos::Softs::FXPBDGridBasedCorotatedTetrahedralConstraints::WriteGridNodes

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDGridBasedCorotatedConstraints.h, строка 82 · function

```
void Chaos::Softs::FXPBDGridBasedCorotatedTetrahedralConstraints::WriteGridNodes()
```

AST · строки 82–121

```
84 Объявляет — FString file = FPaths::ProjectDir();
86 Вызывает file.Append(TEXT("/HoudiniOutput/GridData.geo"))
88 Объявляет — TArray<TVector<FSolverReal, 3>> ActivatedGridNodes;
90 Цикл — for (int32 i = 0; i < MPMGrid.Size(); i++)
92   Если (GridData[i * (MPMTransfer.NTransfer+1)] > FSolverReal(0.))
94     Объявляет — TVector<FSolverReal, 3> GridNode = MPMGrid.Node(i);
95     Вызывает ActivatedGridNodes.Emplace(GridNode)
99 Объявляет — int32 Np = ActivatedGridNodes.Num();
102 Объявляет — IPlatformFile& FileManager = FPlatformFileManager::Get().GetPlatformFile();
103 Вызывает FFileHelper::SaveStringToFile(FString("PGEOMETRY V5\r\n"), *file)
104 Объявляет — FString HeaderInfo = FString("NPoints ") + FString::FromInt(Np) + FString(" NPrims ") + FString::FromInt(0) + FString("\r\n");
105 Объявляет — FString MoreHeader = FString("NPointGroups 0 NPrimGroups 0\r\nNPointAttrib 0 NVertexAttrib 0 NPrimAttrib 0 NAttrib 0\r\n");
107 Вызывает FFileHelper::SaveStringToFile(HeaderInfo, *file, FFileHelper::EEncodingOptions::AutoDetect, &IFileManager::Get(), EFileWrite::FILEWRITE_Append)
108 Вызывает FFileHelper::SaveStringToFile(MoreHeader, *file, FFileHelper::EEncodingOptions::AutoDetect, &IFileManager::Get(), EFileWrite::FILEWRITE_Append)
110 Цикл — for (int32 i = 0; i < Np; i++)
112   Объявляет — FString ParticleInfo = FString::SanitizeFloat(ActivatedGridNodes[i][0]) + FString(" ") + FString::SanitizeFloat(ActivatedGridNodes[i][1]) + FString(" ") + FString::SanitizeFloat(ActivatedGridNodes[i][2]) + FString(" ") + FString::FromInt(1) + FString("\r\n");
113   Вызывает FFileHelper::SaveStringToFile(ParticleInfo, *file, FFileHelper::EEncodingOptions::AutoDetect, &IFileManager::Get(), EFileWrite::FILEWRITE_Append)
118 Вызывает FFileHelper::SaveStringToFile(FString("beginExtra\n"), *file, FFileHelper::EEncodingOptions::AutoDetect, &IFileManager::Get(), EFileWrite::FILEWRITE_Append)
119 Вызывает FFileHelper::SaveStringToFile(FString("endExtra\n"), *file, FFileHelper::EEncodingOptions::AutoDetect, &IFileManager::Get(), EFileWrite::FILEWRITE_Append)
```

<a id="sym-1413531"></a>

## Chaos::Softs::FXPBDGridBasedCorotatedTetrahedralConstraints::Init

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDGridBasedCorotatedConstraints.h, строка 123 · function

```
void Chaos::Softs::FXPBDGridBasedCorotatedTetrahedralConstraints::Init(const FSolverParticles & InParticles,const FSolverReal Dt)
```

AST · строки 123–146

```
125 Перебор — for (FSolverReal& Lambdas : LambdaArray)
125   Записывает в Lambdas значение (FSolverReal)0.
127 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(STAT_ChaosXPBDGridBasedCorotatedUpdateGrid)
128 Вызывает MPMTransfer.Grid.UpdateGridFromPositions(InParticles)
131 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(STAT_ChaosXPBDGridBasedCorotatedInitialP2G)
132 Вызывает MPMTransfer.InitialP2G(InParticles, GridData)
135 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(STAT_ChaosXPBDGridBasedCorotatedMetaDataComputation)
136 Вызывает MPMTransfer.ComputeElementMetaData(MeshConstraints)
139 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(STAT_ChaosXPBDGridBasedCorotatedSubcoloring)
140 Вызывает ComputeGridBasedGraphSubColoringPointer(ElementsPerColor, MPMTransfer.Grid, MPMTransfer.Grid.Size(), PreviousColoringPtr, MPMTransfer.ElementGridNodesSet, ElementsPerSubColors)
143 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(STAT_ChaosXPBDGridBasedCorotatedComputeGridPositions)
144 Вызывает MPMTransfer.ComputeGridPositions(GridData, Dt, GridPositions)
```

<a id="sym-1413532"></a>

## Chaos::Softs::FXPBDGridBasedCorotatedTetrahedralConstraints::TimeStepPostprocessing

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDGridBasedCorotatedConstraints.h, строка 148 · function

```
void Chaos::Softs::FXPBDGridBasedCorotatedTetrahedralConstraints::TimeStepPostprocessing(FSolverParticles & InParticles,const FSolverReal Dt)
```

AST · строки 148–165

```
151 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(STAT_ChaosXPBDGridBasedCorotatedGrid::FinalG2P)
152 Вызывает FinalG2P(InParticles)
156 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(STAT_ChaosXPBDGridBasedCorotated::GridPositions2GridData)
157 Вызывает MPMTransfer.GridPositionsToGridData(GridPositions, Dt, GridData)
161 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(STAT_ChaosXPBDGridBasedCorotated::ComputeAArray)
162 Вызывает MPMTransfer.ComputeAArray(GridData, InParticles)
```

<a id="sym-1413533"></a>

## Chaos::Softs::FXPBDGridBasedCorotatedTetrahedralConstraints::ComputeCFLDt

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDGridBasedCorotatedConstraints.h, строка 167 · function

```
FSolverReal Chaos::Softs::FXPBDGridBasedCorotatedTetrahedralConstraints::ComputeCFLDt(const FSolverParticles & InParticles)
```

AST · строки 167–202

```
169 Объявляет — FSolverReal VMax = (FSolverReal)-1.;
170 Цикл — for (int32 p = 0; p < int32(InParticles.Size()); p++)
172   Объявляет — FSolverReal VMag = InParticles.V(p).Size();
173   Если (VMag > VMax)
175     Записывает в VMax значение VMag
179 Если (VMax > 1e5)
181   Возвращает MinDt
183 Если (VMax < 1e-5)
185   Возвращает MaxDt
188 Объявляет — FSolverReal CFLDt = MPMGrid.Dx()[0] * CFLCoeff / VMax;
190 Если (CFLDt > MaxDt)
192   Возвращает MaxDt
195 Если (CFLDt < MinDt)
197   Возвращает MinDt
200 Возвращает CFLDt
```

<a id="sym-1413534"></a>

## Chaos::Softs::FXPBDGridBasedCorotatedTetrahedralConstraints::GetElementsPerColor

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDGridBasedCorotatedConstraints.h, строка 204 · function

```
const TArray<TArray<int32>> Chaos::Softs::FXPBDGridBasedCorotatedTetrahedralConstraints::GetElementsPerColor() const
```

AST · строки 204–204

```
204 Возвращает ElementsPerColor
```

<a id="sym-1413535"></a>

## Chaos::Softs::FXPBDGridBasedCorotatedTetrahedralConstraints::GetPreviousColoring

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDGridBasedCorotatedConstraints.h, строка 205 · function

```
const TArray<TArray<int32>> Chaos::Softs::FXPBDGridBasedCorotatedTetrahedralConstraints::GetPreviousColoring() const
```

AST · строки 205–205

```
205 Возвращает *PreviousColoringPtr
```

<a id="sym-1413536"></a>

## Chaos::Softs::FXPBDGridBasedCorotatedTetrahedralConstraints::GetElementsPerSubColors

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDGridBasedCorotatedConstraints.h, строка 206 · function

```
const TArray<TArray<TArray<int32>>> Chaos::Softs::FXPBDGridBasedCorotatedTetrahedralConstraints::GetElementsPerSubColors() const
```

AST · строки 206–206

```
206 Возвращает ElementsPerSubColors
```

<a id="sym-1413537"></a>

## Chaos::Softs::FXPBDGridBasedCorotatedTetrahedralConstraints::GetMPMTransfer

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDGridBasedCorotatedConstraints.h, строка 207 · function

```
const TMPMTransfer<FSolverReal> Chaos::Softs::FXPBDGridBasedCorotatedTetrahedralConstraints::GetMPMTransfer() const
```

AST · строки 207–207

```
207 Возвращает MPMTransfer
```

<a id="sym-1413538"></a>

## Chaos::Softs::FXPBDGridBasedCorotatedTetrahedralConstraints::ApplyPolar

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDGridBasedCorotatedConstraints.h, строка 209 · function

```
void Chaos::Softs::FXPBDGridBasedCorotatedTetrahedralConstraints::ApplyPolar(FSolverParticles & Particles,const FSolverReal Dt,const int32 ElementIndex)
```

AST · строки 209–253

```
212 Объявляет — TVec4<TVector<FSolverReal, 3>> XPosFromGrid = MPMTransfer.SparseG2P(GridPositions, ElementIndex);
215 Объявляет — FSolverReal C1 = (FSolverReal)0.;
216 Объявляет — TVec4<TVector<FSolverReal, 3>> PolarGradient = GetPolarGradient(XPosFromGrid, ElementIndex, C1);
218 Если (C1 == (FSolverReal)0.)
220   Завершает вызов без значения
224 Объявляет — TArray<TVector<FSolverReal, 3>> GridGradient = MPMTransfer.SparseP2G(PolarGradient, ElementIndex);
227 Объявляет — FSolverReal AlphaTilde = (FSolverReal)1. / (Dt * Dt * Mu * Measure[ElementIndex]);
229 Объявляет — FSolverReal DeltaLambda = -C1 - AlphaTilde * LambdaArray[2 * ElementIndex + 0];
230 Объявляет — FSolverReal Denom = AlphaTilde;
232 Цикл — for (int32 k = 0; k < MPMTransfer.ElementGridNodeIncidentElements[ElementIndex].Num(); k++)
233   Объявляет — FSolverReal Mass = GridData[(MPMTransfer.NTransfer + 1) * MPMTransfer.ElementGridNodes[ElementIndex][MPMTransfer.ElementGridNodeIncidentElements[ElementIndex][k][0]]];
234   Если (Mass != 0)
235     Цикл — for (int32 alpha = 0; alpha < 3; alpha++)
236       Обновляет Denom операцией += с GridGradient[k][alpha] * GridGradient[k][alpha] / Mass
241 Обновляет DeltaLambda операцией /= с Denom
242 Обновляет LambdaArray[2 * ElementIndex + 0] операцией += с DeltaLambda
244 Цикл — for (int32 k = 0; k < MPMTransfer.ElementGridNodeIncidentElements[ElementIndex].Num(); k++)
245   Объявляет — int32 CurrentNode = MPMTransfer.ElementGridNodes[ElementIndex][MPMTransfer.ElementGridNodeIncidentElements[ElementIndex][k][0]];
246   Объявляет — FSolverReal Mass = GridData[(MPMTransfer.NTransfer + 1) * CurrentNode];
247   Если (Mass != 0)
248     Цикл — for (int32 alpha = 0; alpha < 3; alpha++)
249       Обновляет GridPositions[CurrentNode][alpha] операцией += с DeltaLambda * GridGradient[k][alpha] / Mass
```

<a id="sym-1413539"></a>

## Chaos::Softs::FXPBDGridBasedCorotatedTetrahedralConstraints::ApplyDet

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDGridBasedCorotatedConstraints.h, строка 255 · function

```
void Chaos::Softs::FXPBDGridBasedCorotatedTetrahedralConstraints::ApplyDet(FSolverParticles & Particles,const FSolverReal Dt,const int32 ElementIndex)
```

AST · строки 255–301

```
260 Объявляет — TVec4<TVector<FSolverReal, 3>> XPosFromGrid = MPMTransfer.SparseG2P(GridPositions, ElementIndex);
263 Объявляет — FSolverReal C2 = (FSolverReal)0.;
264 Объявляет — TVec4<TVector<FSolverReal, 3>> DetGradient = GetDetGradient(XPosFromGrid, ElementIndex, C2);
266 Если (C2 == (FSolverReal)0.)
268   Завершает вызов без значения
272 Объявляет — TArray<TVector<FSolverReal, 3>> GridGradient = MPMTransfer.SparseP2G(DetGradient, ElementIndex);
275 Объявляет — FSolverReal AlphaTilde = (FSolverReal)2. / (Dt * Dt * Lambda * Measure[ElementIndex]);
277 Объявляет — FSolverReal DeltaLambda = -C2 - AlphaTilde * LambdaArray[2 * ElementIndex + 1];
278 Объявляет — FSolverReal Denom = AlphaTilde;
280 Цикл — for (int32 k = 0; k < MPMTransfer.ElementGridNodeIncidentElements[ElementIndex].Num(); k++)
281   Объявляет — FSolverReal Mass = GridData[(MPMTransfer.NTransfer + 1) * MPMTransfer.ElementGridNodes[ElementIndex][MPMTransfer.ElementGridNodeIncidentElements[ElementIndex][k][0]]];
282   Если (Mass != 0)
283     Цикл — for (int32 alpha = 0; alpha < 3; alpha++)
284       Обновляет Denom операцией += с GridGradient[k][alpha] * GridGradient[k][alpha] / Mass
289 Обновляет DeltaLambda операцией /= с Denom
290 Обновляет LambdaArray[2 * ElementIndex + 1] операцией += с DeltaLambda
292 Цикл — for (int32 k = 0; k < MPMTransfer.ElementGridNodeIncidentElements[ElementIndex].Num(); k++)
293   Объявляет — int32 CurrentNode = MPMTransfer.ElementGridNodes[ElementIndex][MPMTransfer.ElementGridNodeIncidentElements[ElementIndex][k][0]];
294   Объявляет — FSolverReal Mass = GridData[(MPMTransfer.NTransfer + 1) * CurrentNode];
295   Если (Mass != 0)
296     Цикл — for (int32 alpha = 0; alpha < 3; alpha++)
297       Обновляет GridPositions[CurrentNode][alpha] операцией += с DeltaLambda * GridGradient[k][alpha] / Mass
```

<a id="sym-1413540"></a>

## Chaos::Softs::FXPBDGridBasedCorotatedTetrahedralConstraints::ApplyInParallel

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDGridBasedCorotatedConstraints.h, строка 303 · function

```
void Chaos::Softs::FXPBDGridBasedCorotatedTetrahedralConstraints::ApplyInParallel(FSolverParticles & Particles,const FSolverReal Dt)
```

AST · строки 303–319

```
305 Цикл — for (int32 color = 0; color < ElementsPerSubColors.Num(); color++)
307   Цикл — for (int32 subcolor = 0; subcolor < ElementsPerSubColors[color].Num(); subcolor++)
309     Вызывает PhysicsParallelFor(ElementsPerSubColors[color][subcolor].Num(), [&](const int32 ColorIndex) { const int32 ElementIndex = ElementsPerSubColors[color][subcolor][ColorIndex]; ApplyPolar(Particles, Dt, ElementIndex); ApplyDet(Particles, Dt, ElementIndex); }, ElementsPerSubColors[color][subcolor].Num() < 30)
```

<a id="sym-1413541"></a>

## Chaos::Softs::FXPBDGridBasedCorotatedTetrahedralConstraints::ApplyInParallel::__anon391cafe30102

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDGridBasedCorotatedConstraints.h, строка 310 · function

```
Chaos::Softs::FXPBDGridBasedCorotatedTetrahedralConstraints::ApplyInParallel::__anon391cafe30102(const int32 ColorIndex)
```

Лямбда AST · строки 310–314

```
309 Захват лямбды — [&]
311 Объявляет — const int32 ElementIndex = ElementsPerSubColors[color][subcolor][ColorIndex];
312 Вызывает ApplyPolar(Particles, Dt, ElementIndex)
313 Вызывает ApplyDet(Particles, Dt, ElementIndex)
```

<a id="sym-1413542"></a>

## Chaos::Softs::FXPBDGridBasedCorotatedTetrahedralConstraints::Ds

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDGridBasedCorotatedConstraints.h, строка 323 · function

```
PMatrix<FSolverReal,3,3> Chaos::Softs::FXPBDGridBasedCorotatedTetrahedralConstraints::Ds(const TVec4<TVector<FSolverReal,3>> & LocalPositions) const
```

AST · строки 323–331

```
324 Объявляет — PMatrix<FSolverReal, 3, 3> Result((FSolverReal)0.);
325 Цикл — for (int i = 0; i < 3; i++)
326   Цикл — for (int c = 0; c < 3; c++)
327     Вызывает Result.SetAt(c, i, LocalPositions[i+1][c] - LocalPositions[0][c])
330 Возвращает Result
```

<a id="sym-1413543"></a>

## Chaos::Softs::FXPBDGridBasedCorotatedTetrahedralConstraints::F

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDGridBasedCorotatedConstraints.h, строка 334 · function

```
PMatrix<FSolverReal,3,3> Chaos::Softs::FXPBDGridBasedCorotatedTetrahedralConstraints::F(const TVec4<TVector<FSolverReal,3>> & LocalPositions,const int32 ElementIndex) const
```

AST · строки 334–337

```
336 Возвращает Base::ElementDmInv(ElementIndex) * Ds(LocalPositions)
```

<a id="sym-1413544"></a>

## Chaos::Softs::FXPBDGridBasedCorotatedTetrahedralConstraints::GetPolarGradient

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDGridBasedCorotatedConstraints.h, строка 339 · function

```
TVec4<TVector<FSolverReal,3>> Chaos::Softs::FXPBDGridBasedCorotatedTetrahedralConstraints::GetPolarGradient(const TVec4<TVector<FSolverReal,3>> & LocalPositions,const int32 ElementIndex,FSolverReal & Constraint,const FSolverReal Tol=FSolverReal (1e-4)) const
```

AST · строки 339–416

```
341 Объявляет — PMatrix<FSolverReal, 3, 3> Fe = F(LocalPositions, ElementIndex);
342 Объявляет — PMatrix<FSolverReal, 3, 3> Re((FSolverReal)0.), Se((FSolverReal)0.);
344 Вызывает Chaos::PolarDecomposition(Fe, Re, Se)
346 Объявляет — FSolverReal C1 = (FSolverReal)0.;
347 Цикл — for (int i = 0; i < 3; i++)
349   Цикл — for (int j = 0; j < 3; j++)
351     Обновляет C1 операцией += с FMath::Square((Fe - Re).GetAt(i, j))
354 Записывает в C1 значение FMath::Sqrt(C1)
357 Если (C1 < Tol)
359   Записывает в Constraint значение (FSolverReal)0.
360   Возвращает TVec4<TVector<FSolverReal, 3>>(TVector<FSolverReal, 3>((FSolverReal)0.))
362 Записывает в Constraint значение C1
364 Объявляет — PMatrix<FSolverReal, 3, 3> DmInvT = Base::ElementDmInv(ElementIndex).GetTransposed();
365 Объявляет — TVector<FSolverReal, 81> dRdF((FSolverReal)0.);
366 Вызывает Chaos::dRdFCorotated(Fe, dRdF)
367 Объявляет — TVec4<TVector<FSolverReal, 3>> dC1(TVector<FSolverReal, 3>((FSolverReal)0.));
369 Цикл — for (int alpha = 0; alpha < 3; alpha++)
370   Цикл — for (int l = 0; l < 3; l++)
372     Обновляет dC1[0][alpha] операцией += с (DmInvT * Re).GetAt(alpha, l) - (DmInvT * Fe).GetAt(alpha, l)
376 Цикл — for (int ie = 0; ie < 3; ie++)
377   Цикл — for (int alpha = 0; alpha < 3; alpha++)
378     Записывает в dC1[ie + 1][alpha] значение (DmInvT * Fe).GetAt(alpha, ie) - (DmInvT * Re).GetAt(alpha, ie)
382 Цикл — for (int ie = 0; ie < 3; ie++)
383   Цикл — for (int alpha = 0; alpha < 3; alpha++)
384     Цикл — for (int m = 0; m < 3; m++)
385       Цикл — for (int n = 0; n < 3; n++)
386         Цикл — for (int j = 0; j < 3; j++)
387           Обновляет dC1[ie + 1][alpha] операцией -= с (Fe.GetAt(m, n) - Re.GetAt(m, n)) * dRdF[9 * (alpha * 3 + j) + m * 3 + n] * DmInvT.GetAt(j, ie)
393 Цикл — for (int alpha = 0; alpha < 3; alpha++)
394   Цикл — for (int m = 0; m < 3; m++)
395     Цикл — for (int n = 0; n < 3; n++)
396       Цикл — for (int l = 0; l < 3; l++)
397         Цикл — for (int j = 0; j < 3; j++)
398           Обновляет dC1[0][alpha] операцией += с (Fe.GetAt(m, n) - Re.GetAt(m, n)) * dRdF[9 * (alpha * 3 + j) + m * 3 + n] * DmInvT.GetAt(j, l)
405 Если (C1 != 0)
407   Цикл — for (int i = 0; i < 4; i++)
409     Цикл — for (int j = 0; j < 3; j++)
411       Обновляет dC1[i][j] операцией /= с C1
415 Возвращает dC1
```

<a id="sym-1413545"></a>

## Chaos::Softs::FXPBDGridBasedCorotatedTetrahedralConstraints::GetDetGradient

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDGridBasedCorotatedConstraints.h, строка 418 · function

```
TVec4<TVector<FSolverReal,3>> Chaos::Softs::FXPBDGridBasedCorotatedTetrahedralConstraints::GetDetGradient(const TVec4<TVector<FSolverReal,3>> & LocalPositions,const int32 ElementIndex,FSolverReal & Constraint,const FSolverReal Tol=FSolverReal (1e-4)) const
```

AST · строки 418–457

```
420 Объявляет — const PMatrix<FSolverReal, 3, 3> Fe = F(LocalPositions, ElementIndex);
421 Объявляет — PMatrix<FSolverReal, 3, 3> DmInvT = Base::ElementDmInv(ElementIndex).GetTransposed();
423 Объявляет — FSolverReal J = Fe.Determinant();
424 Если (J - 1 < Tol)
426   Записывает в Constraint значение (FSolverReal)0.
427   Возвращает TVec4<TVector<FSolverReal, 3>>(TVector<FSolverReal, 3>((FSolverReal)0.))
429 Записывает в Constraint значение J - 1
431 Объявляет — TVec4<TVector<FSolverReal, 3>> dC2(TVector<FSolverReal, 3>((FSolverReal)0.));
433 Объявляет — PMatrix<FSolverReal, 3, 3> JFinvT((FSolverReal)0.);
434 Вызывает JFinvT.SetAt(0, 0, Fe.GetAt(1, 1) * Fe.GetAt(2, 2) - Fe.GetAt(2, 1) * Fe.GetAt(1, 2))
435 Вызывает JFinvT.SetAt(0, 1, Fe.GetAt(2, 0) * Fe.GetAt(1, 2) - Fe.GetAt(1, 0) * Fe.GetAt(2, 2))
436 Вызывает JFinvT.SetAt(0, 2, Fe.GetAt(1, 0) * Fe.GetAt(2, 1) - Fe.GetAt(2, 0) * Fe.GetAt(1, 1))
437 Вызывает JFinvT.SetAt(1, 0, Fe.GetAt(2, 1) * Fe.GetAt(0, 2) - Fe.GetAt(0, 1) * Fe.GetAt(2, 2))
438 Вызывает JFinvT.SetAt(1, 1, Fe.GetAt(0, 0) * Fe.GetAt(2, 2) - Fe.GetAt(2, 0) * Fe.GetAt(0, 2))
439 Вызывает JFinvT.SetAt(1, 2, Fe.GetAt(2, 0) * Fe.GetAt(0, 1) - Fe.GetAt(0, 0) * Fe.GetAt(2, 1))
440 Вызывает JFinvT.SetAt(2, 0, Fe.GetAt(0, 1) * Fe.GetAt(1, 2) - Fe.GetAt(1, 1) * Fe.GetAt(0, 2))
441 Вызывает JFinvT.SetAt(2, 1, Fe.GetAt(1, 0) * Fe.GetAt(0, 2) - Fe.GetAt(0, 0) * Fe.GetAt(1, 2))
442 Вызывает JFinvT.SetAt(2, 2, Fe.GetAt(0, 0) * Fe.GetAt(1, 1) - Fe.GetAt(1, 0) * Fe.GetAt(0, 1))
444 Объявляет — PMatrix<FSolverReal, 3, 3> JinvTDmInvT = DmInvT * JFinvT;
446 Цикл — for (int32 ie = 0; ie < 3; ie++)
447   Цикл — for (int32 alpha = 0; alpha < 3; alpha++)
448     Записывает в dC2[ie + 1][alpha] значение JinvTDmInvT.GetAt(alpha, ie)
451 Цикл — for (int32 alpha = 0; alpha < 3; alpha++)
452   Цикл — for (int32 l = 0; l < 3; l++)
453     Обновляет dC2[0][alpha] операцией -= с JinvTDmInvT.GetAt(alpha, l)
456 Возвращает dC2
```

<a id="sym-1413546"></a>

## Chaos::Softs::FXPBDGridBasedCorotatedTetrahedralConstraints::FinalG2P

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDGridBasedCorotatedConstraints.h, строка 460 · function

```
void Chaos::Softs::FXPBDGridBasedCorotatedTetrahedralConstraints::FinalG2P(FSolverParticles & Particles)
```

AST · строки 460–483

```
462 Вызывает PhysicsParallelFor(Particles.Size(), [&](const int32 p) { Particles.P(p) = TVec3<FSolverReal>((FSolverReal)0.); for (int32 ii = 0; ii < int32(MPMGrid.NPerDir); ii++) { FSolverReal Nii = MPMGrid.Nijk(MPMTransfer.Weights[p][0], ii); for (int32 jj = 0; jj < int32(MPMGrid.NPerDir); jj++) { FSolverReal Njj = MPMGrid.Nijk(MPMTransfer.Weights[p][1], jj); for (int32 kk = 0; kk < int32(MPMGrid.NPerDir); kk++) { FSolverReal Nkk = MPMGrid.Nijk(MPMTransfer.Weights[p][2], kk); TVector<int32, 3> LocIndex = { ii, jj, kk }; TVector<int32, 3> GlobIndex = MPMGrid.Loc2GlobIndex(MPMTransfer.Indices[p], LocIndex); int32 GlobIndexFlat = MPMGrid.FlatIndex(GlobIndex); //G2PHelper(Nii * Njj * Nkk, GridPositions[GlobIndexFlat], p, Particles); Particles.P(p) += Nii * Njj * Nkk * GridPositions[GlobIndexFlat]; } } } }, Particles.Size() < 50)
```

<a id="sym-1413547"></a>

## Chaos::Softs::FXPBDGridBasedCorotatedTetrahedralConstraints::FinalG2P::__anon391cafe30202

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDGridBasedCorotatedConstraints.h, строка 463 · function

```
Chaos::Softs::FXPBDGridBasedCorotatedTetrahedralConstraints::FinalG2P::__anon391cafe30202(const int32 p)
```

Лямбда AST · строки 463–482

```
462 Захват лямбды — [&]
464 Записывает в Particles.P(p) значение TVec3<FSolverReal>((FSolverReal)0.)
465 Цикл — for (int32 ii = 0; ii < int32(MPMGrid.NPerDir); ii++)
467   Объявляет — FSolverReal Nii = MPMGrid.Nijk(MPMTransfer.Weights[p][0], ii);
468   Цикл — for (int32 jj = 0; jj < int32(MPMGrid.NPerDir); jj++)
470     Объявляет — FSolverReal Njj = MPMGrid.Nijk(MPMTransfer.Weights[p][1], jj);
471     Цикл — for (int32 kk = 0; kk < int32(MPMGrid.NPerDir); kk++)
473       Объявляет — FSolverReal Nkk = MPMGrid.Nijk(MPMTransfer.Weights[p][2], kk);
474       Объявляет — TVector<int32, 3> LocIndex = { ii, jj, kk };
475       Объявляет — TVector<int32, 3> GlobIndex = MPMGrid.Loc2GlobIndex(MPMTransfer.Indices[p], LocIndex);
476       Объявляет — int32 GlobIndexFlat = MPMGrid.FlatIndex(GlobIndex);
478       Обновляет Particles.P(p) операцией += с Nii * Njj * Nkk * GridPositions[GlobIndexFlat]
```

<a id="sym-1413548"></a>

## Chaos::Softs::FXPBDLongRangeConstraints::FXPBDLongRangeConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDLongRangeConstraints.h, строка 23 · function

```
Chaos::Softs::FXPBDLongRangeConstraints::FXPBDLongRangeConstraints(const FSolverParticles & Particles,const int32 InParticleOffset,const int32 InParticleCount,const TArray<TConstArrayView<TTuple<int32,int32,FRealSingle>>> & InTethers,const TMap<FString,TConstArrayView<FRealSingle>> & WeightMaps,const FCollectionPropertyConstFacade & PropertyCollection,FSolverReal MeshScale)
```

AST · строки 23–51

```
31 Инициализирует — : FPBDLongRangeConstraintsBase( Particles, InParticleOffset, InParticleCount, InTethers, WeightMaps.FindRef(GetXPBDTetherStiffnessString(PropertyCollection, XPBDTetherStiffnessName.ToString())), WeightMaps.FindRef(GetXPBDTetherScaleString(PropertyCollection, XPBDTetherScaleName.ToString())), FSolverVec2(GetWeightedFloatXPBDTetherStiffness(PropertyCollection, MaxStiffness)), FSolverVec2(GetWeightedFloatXPBDTetherScale(PropertyCollection, 1.f)), // Scale clamping done in constructor MaxStiffness, MeshScale) , XPBDTetherStiffnessIndex(PropertyCollection) , XPBDTetherScaleIndex(PropertyCollection)
45 Записывает в NumTethers значение 0
46 Перебор — for (const TConstArrayView<FTether>& TetherBatch : Tethers)
48   Обновляет NumTethers операцией += с TetherBatch.Num()
50 Вызывает Lambdas.Reserve(NumTethers)
```

<a id="sym-1413549"></a>

## Chaos::Softs::FXPBDLongRangeConstraints::FXPBDLongRangeConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDLongRangeConstraints.h, строка 53 · function

```
Chaos::Softs::FXPBDLongRangeConstraints::FXPBDLongRangeConstraints(const FSolverParticles & Particles,const int32 InParticleOffset,const int32 InParticleCount,const TArray<TConstArrayView<TTuple<int32,int32,FRealSingle>>> & InTethers,const TConstArrayView<FRealSingle> & StiffnessMultipliers,const TConstArrayView<FRealSingle> & ScaleMultipliers,const FSolverVec2 & InStiffness=FSolverVec2::UnitVector,const FSolverVec2 & InScale=FSolverVec2::UnitVector)
```

AST · строки 53–81

```
62 Инициализирует — : FPBDLongRangeConstraintsBase( Particles, InParticleOffset, InParticleCount, InTethers, StiffnessMultipliers, ScaleMultipliers, InStiffness, InScale, // Scale clamping done in constructor MaxStiffness) , XPBDTetherStiffnessIndex(ForceInit) , XPBDTetherScaleIndex(ForceInit)
75 Записывает в NumTethers значение 0
76 Перебор — for (const TConstArrayView<FTether>& TetherBatch : Tethers)
78   Обновляет NumTethers операцией += с TetherBatch.Num()
80 Вызывает Lambdas.Reserve(NumTethers)
```

<a id="sym-1413550"></a>

## Chaos::Softs::FXPBDLongRangeConstraints::~FXPBDLongRangeConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDLongRangeConstraints.h, строка 83 · prototype

```
Chaos::Softs::FXPBDLongRangeConstraints::~FXPBDLongRangeConstraints()
```

Явное объявление · строки 83–83

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1413551"></a>

## Chaos::Softs::FXPBDLongRangeConstraints::SetProperties

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDLongRangeConstraints.h, строка 85 · function

```
void Chaos::Softs::FXPBDLongRangeConstraints::SetProperties(const FCollectionPropertyConstFacade & PropertyCollection,const TMap<FString,TConstArrayView<FRealSingle>> & WeightMaps,FSolverReal MeshScale)
```

AST · строки 85–122

```
90 Если (IsXPBDTetherStiffnessMutable(PropertyCollection))
92   Объявляет — const FSolverVec2 WeightedValue(GetWeightedFloatXPBDTetherStiffness(PropertyCollection));
93   Если (IsXPBDTetherStiffnessStringDirty(PropertyCollection))
95     Объявляет — const FString& WeightMapName = GetXPBDTetherStiffnessString(PropertyCollection);
96     Записывает в Stiffness значение FPBDStiffness( WeightedValue, WeightMaps.FindRef(WeightMapName), ParticleCount, FPBDStiffness::DefaultTableSize, FPBDStiffness::DefaultParameterFitBase, MaxStiffness)
104   Иначе
106     Вызывает Stiffness.SetWeightedValue(WeightedValue, MaxStiffness)
109 Если (IsXPBDTetherScaleMutable(PropertyCollection))
111   Объявляет — const FSolverVec2 WeightedValue = FSolverVec2(GetWeightedFloatXPBDTetherScale(PropertyCollection)).ClampAxes(MinTetherScale, MaxTetherScale) * MeshScale;
112   Если (IsXPBDTetherScaleStringDirty(PropertyCollection))
114     Объявляет — const FString& WeightMapName = GetXPBDTetherScaleString(PropertyCollection);
115     Записывает в TetherScale значение FPBDWeightMap(WeightedValue, WeightMaps.FindRef(WeightMapName), ParticleCount)
117   Иначе
119     Вызывает TetherScale.SetWeightedValue(WeightedValue)
```

<a id="sym-1413552"></a>

## Chaos::Softs::FXPBDLongRangeConstraints::SetProperties

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDLongRangeConstraints.h, строка 125 · function

```
void Chaos::Softs::FXPBDLongRangeConstraints::SetProperties(const FSolverVec2 & InStiffness,const FSolverVec2 & InTetherScale,FSolverReal MeshScale=(FSolverReal)1)
```

AST · строки 125–129

```
127 Вызывает Stiffness.SetWeightedValue(InStiffness, MaxStiffness)
128 Вызывает TetherScale.SetWeightedValue(InTetherScale.ClampAxes(MinTetherScale, MaxTetherScale) * MeshScale)
```

<a id="sym-1413553"></a>

## Chaos::Softs::FXPBDLongRangeConstraints::ApplyProperties

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDLongRangeConstraints.h, строка 132 · function

```
void Chaos::Softs::FXPBDLongRangeConstraints::ApplyProperties(const FSolverReal,const int32)
```

AST · строки 132–136

```
134 Вызывает Stiffness.ApplyXPBDValues(MaxStiffness)
135 Вызывает TetherScale.ApplyValues()
```

<a id="sym-1413554"></a>

## Chaos::Softs::FXPBDLongRangeConstraints::Init

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDLongRangeConstraints.h, строка 138 · function

```
void Chaos::Softs::FXPBDLongRangeConstraints::Init() const
```

AST · строки 138–142

```
140 Вызывает Lambdas.Reset()
141 Вызывает Lambdas.AddZeroed(NumTethers)
```

<a id="sym-1413555"></a>

## Chaos::Softs::FXPBDLongRangeConstraints::Apply

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDLongRangeConstraints.h, строка 144 · function

```
void Chaos::Softs::FXPBDLongRangeConstraints::Apply(FSolverParticles & Particles,const FSolverReal Dt) const
```

AST · строки 144–219

```
146 Вызывает SCOPE_CYCLE_COUNTER(STAT_XPBD_LongRange)
148 Объявляет — const int32 MinParallelSize = GetMinParallelBatchSize();
150 Если (Stiffness.HasWeightMap())
152   Если (TetherScale.HasWeightMap())
154     Объявляет — int32 ConstraintOffset = 0;
155     Перебор — for (const TConstArrayView<FTether>& TetherBatch : Tethers)
157       Вызывает PhysicsParallelFor(TetherBatch.Num(), [this, &Particles, Dt, &TetherBatch, ConstraintOffset](int32 Index) { const FTether& Tether = TetherBatch[Index]; const int32 LocalParticleIndex = GetEndIndex(Tether); const FSolverReal Scale = TetherScale[LocalParticleIndex]; const FSolverReal ExpStiffnessValue = Stiffness[LocalParticleIndex]; Apply(Particles, Dt, Tether, ConstraintOffset + Index, ExpStiffnessValue, Scale); }, TetherBatch.Num() < MinParallelSize)
165       Обновляет ConstraintOffset операцией += с TetherBatch.Num()
168   Иначе
170     Объявляет — const FSolverReal ScaleValue = (FSolverReal)TetherScale;
171     Объявляет — int32 ConstraintOffset = 0;
172     Перебор — for (const TConstArrayView<FTether>& TetherBatch : Tethers)
174       Вызывает PhysicsParallelFor(TetherBatch.Num(), [this, &Particles, Dt, &TetherBatch, ScaleValue, ConstraintOffset](int32 Index) { const FTether& Tether = TetherBatch[Index]; const int32 LocalParticleIndex = GetEndIndex(Tether); const FSolverReal ExpStiffnessValue = Stiffness[LocalParticleIndex]; Apply(Particles, Dt, Tether, ConstraintOffset + Index, ExpStiffnessValue, ScaleValue); }, TetherBatch.Num() < MinParallelSize)
181       Обновляет ConstraintOffset операцией += с TetherBatch.Num()
185 Иначе
187   Объявляет — const FSolverReal ExpStiffnessValue = (FSolverReal)Stiffness;
189   Если (TetherScale.HasWeightMap())
191     Объявляет — int32 ConstraintOffset = 0;
192     Перебор — for (const TConstArrayView<FTether>& TetherBatch : Tethers)
194       Вызывает PhysicsParallelFor(TetherBatch.Num(), [this, &Particles, Dt, &TetherBatch, ExpStiffnessValue, ConstraintOffset](int32 Index) { const FTether& Tether = TetherBatch[Index]; const int32 LocalParticleIndex = GetEndIndex(Tether); const FSolverReal Scale = TetherScale[LocalParticleIndex]; Apply(Particles, Dt, Tether, ConstraintOffset + Index, ExpStiffnessValue, Scale); }, TetherBatch.Num() < MinParallelSize)
201       Обновляет ConstraintOffset операцией += с TetherBatch.Num()
204   Иначе
206     Объявляет — const FSolverReal ScaleValue = (FSolverReal)TetherScale;
207     Объявляет — int32 ConstraintOffset = 0;
208     Перебор — for (const TConstArrayView<FTether>& TetherBatch : Tethers)
210       Вызывает PhysicsParallelFor(TetherBatch.Num(), [this, &Particles, Dt, &TetherBatch, ExpStiffnessValue, ScaleValue, ConstraintOffset](int32 Index) { const FTether& Tether = TetherBatch[Index]; Apply(Particles, Dt, Tether, ConstraintOffset + Index, ExpStiffnessValue, ScaleValue); }, TetherBatch.Num() < MinParallelSize)
215       Обновляет ConstraintOffset операцией += с TetherBatch.Num()
```

<a id="sym-1413556"></a>

## Chaos::Softs::FXPBDLongRangeConstraints::Apply::__anon3eace9360102

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDLongRangeConstraints.h, строка 158 · function

```
Chaos::Softs::FXPBDLongRangeConstraints::Apply::__anon3eace9360102(int32 Index)
```

Лямбда AST · строки 158–164

```
157 Захват лямбды — [this, &Particles, Dt, &TetherBatch, ConstraintOffset]
159 Объявляет — const FTether& Tether = TetherBatch[Index];
160 Объявляет — const int32 LocalParticleIndex = GetEndIndex(Tether);
161 Объявляет — const FSolverReal Scale = TetherScale[LocalParticleIndex];
162 Объявляет — const FSolverReal ExpStiffnessValue = Stiffness[LocalParticleIndex];
163 Вызывает Apply(Particles, Dt, Tether, ConstraintOffset + Index, ExpStiffnessValue, Scale)
```

<a id="sym-1413557"></a>

## Chaos::Softs::FXPBDLongRangeConstraints::Apply::__anon3eace9360202

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDLongRangeConstraints.h, строка 175 · function

```
Chaos::Softs::FXPBDLongRangeConstraints::Apply::__anon3eace9360202(int32 Index)
```

Лямбда AST · строки 175–180

```
174 Захват лямбды — [this, &Particles, Dt, &TetherBatch, ScaleValue, ConstraintOffset]
176 Объявляет — const FTether& Tether = TetherBatch[Index];
177 Объявляет — const int32 LocalParticleIndex = GetEndIndex(Tether);
178 Объявляет — const FSolverReal ExpStiffnessValue = Stiffness[LocalParticleIndex];
179 Вызывает Apply(Particles, Dt, Tether, ConstraintOffset + Index, ExpStiffnessValue, ScaleValue)
```

<a id="sym-1413558"></a>

## Chaos::Softs::FXPBDLongRangeConstraints::Apply::__anon3eace9360302

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDLongRangeConstraints.h, строка 195 · function

```
Chaos::Softs::FXPBDLongRangeConstraints::Apply::__anon3eace9360302(int32 Index)
```

Лямбда AST · строки 195–200

```
194 Захват лямбды — [this, &Particles, Dt, &TetherBatch, ExpStiffnessValue, ConstraintOffset]
196 Объявляет — const FTether& Tether = TetherBatch[Index];
197 Объявляет — const int32 LocalParticleIndex = GetEndIndex(Tether);
198 Объявляет — const FSolverReal Scale = TetherScale[LocalParticleIndex];
199 Вызывает Apply(Particles, Dt, Tether, ConstraintOffset + Index, ExpStiffnessValue, Scale)
```

<a id="sym-1413559"></a>

## Chaos::Softs::FXPBDLongRangeConstraints::Apply::__anon3eace9360402

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDLongRangeConstraints.h, строка 211 · function

```
Chaos::Softs::FXPBDLongRangeConstraints::Apply::__anon3eace9360402(int32 Index)
```

Лямбда AST · строки 211–214

```
210 Захват лямбды — [this, &Particles, Dt, &TetherBatch, ExpStiffnessValue, ScaleValue, ConstraintOffset]
212 Объявляет — const FTether& Tether = TetherBatch[Index];
213 Вызывает Apply(Particles, Dt, Tether, ConstraintOffset + Index, ExpStiffnessValue, ScaleValue)
```

<a id="sym-1413560"></a>

## Chaos::Softs::FXPBDLongRangeConstraints::Apply

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDLongRangeConstraints.h, строка 222 · function

```
void Chaos::Softs::FXPBDLongRangeConstraints::Apply(FSolverParticles & Particles,const FSolverReal Dt,const FTether & Tether,int32 ConstraintIndex,const FSolverReal InStiffness,const FSolverReal InScale) const
```

AST · строки 222–238

```
224 Если (InStiffness < MinStiffness)
226   Завершает вызов без значения
228 Объявляет — FSolverVec3 Direction;
229 Объявляет — FSolverReal Offset;
230 Вызывает GetDelta(Particles, Tether, InScale, Direction, Offset)
232 Объявляет — FSolverReal& Lambda = Lambdas[ConstraintIndex];
233 Объявляет — const FSolverReal Alpha = (FSolverReal)1 / (InStiffness * Dt * Dt);
235 Объявляет — const FSolverReal DLambda = (Offset - Alpha * Lambda) / ((FSolverReal)1. + Alpha);
236 Обновляет Particles.P(GetEndParticle(Tether)) операцией += с DLambda * Direction
237 Обновляет Lambda операцией += с DLambda
```

<a id="sym-1413561"></a>

## Chaos::Softs::FXPBDLongRangeConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDLongRangeConstraints.h, строка 251 · prototype

```
Chaos::Softs::FXPBDLongRangeConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME(XPBDTetherStiffness,float)
```

[Одноимённые определения макроса](macros.md#macro-1909)

<a id="sym-1413562"></a>

## Chaos::Softs::FXPBDLongRangeConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDLongRangeConstraints.h, строка 252 · prototype

```
Chaos::Softs::FXPBDLongRangeConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME(XPBDTetherScale,float)
```

[Одноимённые определения макроса](macros.md#macro-1909)

<a id="sym-1413563"></a>

## Chaos::Softs::TXPBDPlanarConstraints::TXPBDPlanarConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDPlanarConstraints.h, строка 12 · function

```
Chaos::Softs::TXPBDPlanarConstraints::TXPBDPlanarConstraints()
```

AST · строки 12–12

```
12 Вызывает LambdaArray.Init((T)0., 0)
```

<a id="sym-1413564"></a>

## Chaos::Softs::TXPBDPlanarConstraints::~TXPBDPlanarConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDPlanarConstraints.h, строка 14 · prototype

```
Chaos::Softs::TXPBDPlanarConstraints::~TXPBDPlanarConstraints()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1413565"></a>

## Chaos::Softs::TXPBDPlanarConstraints::Apply

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDPlanarConstraints.h, строка 16 · function

```
void Chaos::Softs::TXPBDPlanarConstraints::Apply(FSolverParticlesRange & Particles,const T Dt,const TArray<int32> & CollisionIndices,const TArray<TVec3<T>> & CollisionTargets,const TArray<TVec3<T>> & CollisionNormals)
```

AST · строки 16–23

```
18 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(STAT_ChaosXPBDPlanarConstraintApply)
19 Вызывает PhysicsParallelFor(CollisionIndices.Num(), [this, &Particles, Dt, &CollisionIndices, &CollisionTargets, &CollisionNormals](const int32 ConstraintIndex) { ApplySingleConstraint(Particles, Dt, ConstraintIndex, CollisionIndices[ConstraintIndex], CollisionTargets[ConstraintIndex], CollisionNormals[ConstraintIndex]); })
```

<a id="sym-1413566"></a>

## Chaos::Softs::TXPBDPlanarConstraints::Apply::__anon089b2bd70102

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDPlanarConstraints.h, строка 20 · function

```
Chaos::Softs::TXPBDPlanarConstraints::Apply::__anon089b2bd70102(const int32 ConstraintIndex)
```

Лямбда AST · строки 20–22

```
19 Захват лямбды — [this, &Particles, Dt, &CollisionIndices, &CollisionTargets, &CollisionNormals]
21 Вызывает ApplySingleConstraint(Particles, Dt, ConstraintIndex, CollisionIndices[ConstraintIndex], CollisionTargets[ConstraintIndex], CollisionNormals[ConstraintIndex])
```

<a id="sym-1413567"></a>

## Chaos::Softs::TXPBDPlanarConstraints::Init

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDPlanarConstraints.h, строка 25 · function

```
void Chaos::Softs::TXPBDPlanarConstraints::Init(const FSolverParticlesRange & InParticles,const T Dt,const int32 CollisionSize)
```

AST · строки 25–25

```
25 Вызывает LambdaArray.Init((T)0., CollisionSize)
```

<a id="sym-1413568"></a>

## Chaos::Softs::TXPBDPlanarConstraints::SetTolerance

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDPlanarConstraints.h, строка 27 · function

```
void Chaos::Softs::TXPBDPlanarConstraints::SetTolerance(const T TolIn)
```

Выполняет присваивание Tol из TolIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 27–27

```
27 Записывает в Tol значение TolIn
```

<a id="sym-1413569"></a>

## Chaos::Softs::TXPBDPlanarConstraints::SetStiffness

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDPlanarConstraints.h, строка 29 · function

```
void Chaos::Softs::TXPBDPlanarConstraints::SetStiffness(const T StiffnessIn)
```

Выполняет присваивание Stiffness из StiffnessIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 29–29

```
29 Записывает в Stiffness значение StiffnessIn
```

<a id="sym-1413570"></a>

## Chaos::Softs::TXPBDPlanarConstraints::ApplySingleConstraint

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDPlanarConstraints.h, строка 33 · function

```
void Chaos::Softs::TXPBDPlanarConstraints::ApplySingleConstraint(FSolverParticlesRange & Particles,const T Dt,const int32 ConstraintIndex,const int32 ParticleIndex,const TVec3<T> & CollisionTarget,const TVec3<T> & CollisionNormal)
```

AST · строки 33–49

```
35 Объявляет — const TVec3<T> Diff = Particles.P(ParticleIndex) - CollisionTarget;
36 Объявляет — const T DiffDotNormal = Chaos::TVec3<T>::DotProduct(Diff, CollisionNormal);
37 Если (DiffDotNormal < Tol && Particles.InvM(ParticleIndex) != T(0.) && Stiffness>.0)
39   Объявляет — T Constraint = Tol - DiffDotNormal;
40   Объявляет — T AlphaTilde = T(1) / (Dt * Dt * Stiffness);
41   Если (Stiffness > StiffnessThreshold)
43     Записывает в AlphaTilde значение T(0)
45   Объявляет — T DeltaLambda = (-Constraint - AlphaTilde * LambdaArray[ConstraintIndex]) / (Particles.InvM(ParticleIndex) + AlphaTilde);
46   Обновляет LambdaArray[ConstraintIndex] операцией += с DeltaLambda
47   Обновляет Particles.P(ParticleIndex) операцией += с (-DeltaLambda) * Particles.InvM(ParticleIndex) * CollisionNormal
```

<a id="sym-1413571"></a>

## Chaos::Softs::FXPBDSpringConstraints::FXPBDSpringConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDSpringConstraints.h, строка 24 · function

```
Chaos::Softs::FXPBDSpringConstraints::FXPBDSpringConstraints(const FSolverParticlesRange & Particles,const TArray<TVector<int32,Valence>> & InConstraints,const TConstArrayView<FRealSingle> & StiffnessMultipliers,const TConstArrayView<FRealSingle> & DampingMultipliers,const FSolverVec2 & InStiffness,const FSolverVec2 & InDampingRatio)
```

AST · строки 24–47

```
31 Инициализирует — : Base( Particles, InConstraints, StiffnessMultipliers, InStiffness, true /*bTrimKinematicConstraints*/, MaxStiffness) , DampingRatio( InDampingRatio.ClampAxes(MinDampingRatio, MaxDampingRatio), DampingMultipliers, TConstArrayView<TVec2<int32>>(Constraints), ParticleOffset, ParticleCount)
45 Вызывает Lambdas.Init((FSolverReal)0., Constraints.Num())
46 Вызывает InitColor(Particles)
```

<a id="sym-1413572"></a>

## Chaos::Softs::FXPBDSpringConstraints::FXPBDSpringConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDSpringConstraints.h, строка 51 · function

```
Chaos::Softs::FXPBDSpringConstraints::FXPBDSpringConstraints(const FSolverParticlesRange & Particles,const TArray<TVector<int32,Valence>> & InConstraints,const TConstArrayView<FRealSingle> & StiffnessMultipliers,const TConstArrayView<FRealSingle> & DampingMultipliers,const FSolverVec2 & InStiffness,const FSolverVec2 & InDampingRatio,bool bTrimKinematicConstraints)
```

AST · строки 51–75

```
59 Инициализирует — : Base( Particles, InConstraints, StiffnessMultipliers, InStiffness, true /*bTrimKinematicConstraints*/, MaxStiffness) , DampingRatio( InDampingRatio.ClampAxes(MinDampingRatio, MaxDampingRatio), DampingMultipliers, TConstArrayView<TVec2<int32>>(Constraints), ParticleOffset, ParticleCount)
73 Вызывает Lambdas.Init((FSolverReal)0., Constraints.Num())
74 Вызывает InitColor(Particles)
```

<a id="sym-1413573"></a>

## Chaos::Softs::FXPBDSpringConstraints::FXPBDSpringConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDSpringConstraints.h, строка 78 · function

```
Chaos::Softs::FXPBDSpringConstraints::FXPBDSpringConstraints(const FSolverParticles & Particles,int32 ParticleOffset,int32 ParticleCount,const TArray<TVector<int32,Valence>> & InConstraints,const TConstArrayView<FRealSingle> & StiffnessMultipliers,const TConstArrayView<FRealSingle> & DampingMultipliers,const FSolverVec2 & InStiffness,const FSolverVec2 & InDampingRatio)
```

AST · строки 78–108

```
87 Инициализирует — : Base( Particles, ParticleOffset, ParticleCount, InConstraints, StiffnessMultipliers, InStiffness, true /*bTrimKinematicConstraints*/, MaxStiffness) , DampingRatio( InDampingRatio.ClampAxes(MinDampingRatio, MaxDampingRatio), DampingMultipliers, TConstArrayView<TVec2<int32>>(Constraints), ParticleOffset, ParticleCount)
103 Вызывает Lambdas.Reset()
104 Вызывает Lambdas.SetNumZeroed(Constraints.Num())
105 Вызывает LambdasDamping.Reset()
106 Вызывает LambdasDamping.SetNumZeroed(Constraints.Num())
107 Вызывает InitColor(Particles)
```

<a id="sym-1413574"></a>

## Chaos::Softs::FXPBDSpringConstraints::FXPBDSpringConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDSpringConstraints.h, строка 112 · function

```
Chaos::Softs::FXPBDSpringConstraints::FXPBDSpringConstraints(const FSolverParticles & Particles,int32 ParticleOffset,int32 ParticleCount,const TArray<TVector<int32,Valence>> & InConstraints,const TConstArrayView<FRealSingle> & StiffnessMultipliers,const TConstArrayView<FRealSingle> & DampingMultipliers,const FSolverVec2 & InStiffness,const FSolverVec2 & InDampingRatio,bool bTrimKinematicConstraints)
```

AST · строки 112–143

```
122 Инициализирует — : Base( Particles, ParticleOffset, ParticleCount, InConstraints, StiffnessMultipliers, InStiffness, true /*bTrimKinematicConstraints*/, MaxStiffness) , DampingRatio( InDampingRatio.ClampAxes(MinDampingRatio, MaxDampingRatio), DampingMultipliers, TConstArrayView<TVec2<int32>>(Constraints), ParticleOffset, ParticleCount)
138 Вызывает Lambdas.Reset()
139 Вызывает Lambdas.SetNumZeroed(Constraints.Num())
140 Вызывает LambdasDamping.Reset()
141 Вызывает LambdasDamping.SetNumZeroed(Constraints.Num())
142 Вызывает InitColor(Particles)
```

<a id="sym-1413575"></a>

## Chaos::Softs::FXPBDSpringConstraints::~FXPBDSpringConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDSpringConstraints.h, строка 145 · prototype

```
Chaos::Softs::FXPBDSpringConstraints::~FXPBDSpringConstraints()
```

Явное объявление · строки 145–145

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1413576"></a>

## Chaos::Softs::FXPBDSpringConstraints::Init

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDSpringConstraints.h, строка 147 · function

```
void Chaos::Softs::FXPBDSpringConstraints::Init() const
```

AST · строки 147–153

```
149 Вызывает Lambdas.Reset()
150 Вызывает Lambdas.SetNumZeroed(Constraints.Num())
151 Вызывает LambdasDamping.Reset()
152 Вызывает LambdasDamping.SetNumZeroed(Constraints.Num())
```

<a id="sym-1413577"></a>

## Chaos::Softs::FXPBDSpringConstraints::SetProperties

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDSpringConstraints.h, строка 156 · function

```
void Chaos::Softs::FXPBDSpringConstraints::SetProperties(const FSolverVec2 & InStiffness,const FSolverVec2 & InDampingRatio=FSolverVec2::ZeroVector)
```

AST · строки 156–160

```
158 Вызывает Stiffness.SetWeightedValue(InStiffness, MaxStiffness)
159 Вызывает DampingRatio.SetWeightedValue(InDampingRatio.ClampAxes(MinDampingRatio, MaxDampingRatio))
```

<a id="sym-1413578"></a>

## Chaos::Softs::FXPBDSpringConstraints::ApplyProperties

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDSpringConstraints.h, строка 163 · function

```
void Chaos::Softs::FXPBDSpringConstraints::ApplyProperties(const FSolverReal Dt,const int32 NumIterations)
```

AST · строки 163–167

```
165 Вызывает Stiffness.ApplyXPBDValues(MaxStiffness)
166 Вызывает DampingRatio.ApplyValues()
```

<a id="sym-1413579"></a>

## Chaos::Softs::FXPBDSpringConstraints::Apply

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDSpringConstraints.h, строка 170 · prototype

```
void Chaos::Softs::FXPBDSpringConstraints::Apply(SolverParticlesOrRange & Particles,const FSolverReal Dt) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399045)

<a id="sym-1413580"></a>

## Chaos::Softs::FXPBDSpringConstraints::UpdateLinearSystem

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDSpringConstraints.h, строка 172 · prototype

```
void Chaos::Softs::FXPBDSpringConstraints::UpdateLinearSystem(const FSolverParticlesRange & Particles,const FSolverReal Dt,FEvolutionLinearSystem & LinearSystem) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399053)

<a id="sym-1413581"></a>

## Chaos::Softs::FXPBDSpringConstraints::GetConstraintsPerColorStartIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDSpringConstraints.h, строка 174 · function

```
const TArray<int32> & Chaos::Softs::FXPBDSpringConstraints::GetConstraintsPerColorStartIndex() const
```

Границы Ctags · строки 174–174

```
174 Возвращает ConstraintsPerColorStartIndex
```

<a id="sym-1413582"></a>

## Chaos::Softs::FXPBDSpringConstraints::InitColor

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDSpringConstraints.h, строка 178 · prototype

```
void Chaos::Softs::FXPBDSpringConstraints::InitColor(const SolverParticlesOrRange & InParticles)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399043)

<a id="sym-1413583"></a>

## Chaos::Softs::FXPBDSpringConstraints::ApplyHelper

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDSpringConstraints.h, строка 181 · prototype

```
void Chaos::Softs::FXPBDSpringConstraints::ApplyHelper(SolverParticlesOrRange & Particles,const FSolverReal Dt,const int32 ConstraintIndex,const FSolverReal StiffnessValue,const FSolverReal DampingRatioValue) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399044)

<a id="sym-1413584"></a>

## Chaos::Softs::FXPBDEdgeSpringConstraints::IsEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDSpringConstraints.h, строка 200 · function

```
bool Chaos::Softs::FXPBDEdgeSpringConstraints::IsEnabled(const FCollectionPropertyConstFacade & PropertyCollection)
```

Возвращает результат IsXPBDEdgeSpringStiffnessEnabled с аргументами PropertyCollection, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 200–203

```
202 Возвращает IsXPBDEdgeSpringStiffnessEnabled(PropertyCollection, false)
```

<a id="sym-1413585"></a>

## Chaos::Softs::FXPBDEdgeSpringConstraints::FXPBDEdgeSpringConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDSpringConstraints.h, строка 205 · function

```
Chaos::Softs::FXPBDEdgeSpringConstraints::FXPBDEdgeSpringConstraints(const FSolverParticlesRange & Particles,const TArray<TVec3<int32>> & InConstraints,const TMap<FString,TConstArrayView<FRealSingle>> & WeightMaps,const FCollectionPropertyConstFacade & PropertyCollection)
```

AST · строки 205–219

```
210 Инициализирует — : FXPBDSpringConstraints( Particles, InConstraints, WeightMaps.FindRef(GetXPBDEdgeSpringStiffnessString(PropertyCollection, XPBDEdgeSpringStiffnessName.ToString())), WeightMaps.FindRef(GetXPBDEdgeSpringDampingString(PropertyCollection, XPBDEdgeSpringDampingName.ToString())), FSolverVec2(GetWeightedFloatXPBDEdgeSpringStiffness(PropertyCollection, MaxStiffness)), FSolverVec2(GetWeightedFloatXPBDEdgeSpringDamping(PropertyCollection, MinDampingRatio))) , XPBDEdgeSpringStiffnessIndex(PropertyCollection) , XPBDEdgeSpringDampingIndex(PropertyCollection)
219 Пустое тело функции.
```

<a id="sym-1413586"></a>

## Chaos::Softs::FXPBDEdgeSpringConstraints::FXPBDEdgeSpringConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDSpringConstraints.h, строка 222 · function

```
Chaos::Softs::FXPBDEdgeSpringConstraints::FXPBDEdgeSpringConstraints(const FSolverParticlesRange & Particles,const TArray<TVec3<int32>> & InConstraints,const TMap<FString,TConstArrayView<FRealSingle>> & WeightMaps,const FCollectionPropertyConstFacade & PropertyCollection,bool bTrimKinematicConstraints)
```

AST · строки 222–237

```
228 Инициализирует — : FXPBDSpringConstraints( Particles, InConstraints, WeightMaps.FindRef(GetXPBDEdgeSpringStiffnessString(PropertyCollection, XPBDEdgeSpringStiffnessName.ToString())), WeightMaps.FindRef(GetXPBDEdgeSpringDampingString(PropertyCollection, XPBDEdgeSpringDampingName.ToString())), FSolverVec2(GetWeightedFloatXPBDEdgeSpringStiffness(PropertyCollection, MaxStiffness)), FSolverVec2(GetWeightedFloatXPBDEdgeSpringDamping(PropertyCollection, MinDampingRatio))) , XPBDEdgeSpringStiffnessIndex(PropertyCollection) , XPBDEdgeSpringDampingIndex(PropertyCollection)
237 Пустое тело функции.
```

<a id="sym-1413587"></a>

## Chaos::Softs::FXPBDEdgeSpringConstraints::FXPBDEdgeSpringConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDSpringConstraints.h, строка 239 · function

```
Chaos::Softs::FXPBDEdgeSpringConstraints::FXPBDEdgeSpringConstraints(const FSolverParticles & Particles,int32 ParticleOffset,int32 ParticleCount,const TArray<TVec3<int32>> & InConstraints,const TMap<FString,TConstArrayView<FRealSingle>> & WeightMaps,const FCollectionPropertyConstFacade & PropertyCollection)
```

AST · строки 239–257

```
246 Инициализирует — : FXPBDSpringConstraints( Particles, ParticleOffset, ParticleCount, InConstraints, WeightMaps.FindRef(GetXPBDEdgeSpringStiffnessString(PropertyCollection, XPBDEdgeSpringStiffnessName.ToString())), WeightMaps.FindRef(GetXPBDEdgeSpringDampingString(PropertyCollection, XPBDEdgeSpringDampingName.ToString())), FSolverVec2(GetWeightedFloatXPBDEdgeSpringStiffness(PropertyCollection, MaxStiffness)), FSolverVec2(GetWeightedFloatXPBDEdgeSpringDamping(PropertyCollection, MinDampingRatio))) , XPBDEdgeSpringStiffnessIndex(PropertyCollection) , XPBDEdgeSpringDampingIndex(PropertyCollection)
257 Пустое тело функции.
```

<a id="sym-1413588"></a>

## Chaos::Softs::FXPBDEdgeSpringConstraints::FXPBDEdgeSpringConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDSpringConstraints.h, строка 260 · function

```
Chaos::Softs::FXPBDEdgeSpringConstraints::FXPBDEdgeSpringConstraints(const FSolverParticles & Particles,int32 ParticleOffset,int32 ParticleCount,const TArray<TVec3<int32>> & InConstraints,const TMap<FString,TConstArrayView<FRealSingle>> & WeightMaps,const FCollectionPropertyConstFacade & PropertyCollection,bool bTrimKinematicConstraints)
```

AST · строки 260–279

```
268 Инициализирует — : FXPBDSpringConstraints( Particles, ParticleOffset, ParticleCount, InConstraints, WeightMaps.FindRef(GetXPBDEdgeSpringStiffnessString(PropertyCollection, XPBDEdgeSpringStiffnessName.ToString())), WeightMaps.FindRef(GetXPBDEdgeSpringDampingString(PropertyCollection, XPBDEdgeSpringDampingName.ToString())), FSolverVec2(GetWeightedFloatXPBDEdgeSpringStiffness(PropertyCollection, MaxStiffness)), FSolverVec2(GetWeightedFloatXPBDEdgeSpringDamping(PropertyCollection, MinDampingRatio))) , XPBDEdgeSpringStiffnessIndex(PropertyCollection) , XPBDEdgeSpringDampingIndex(PropertyCollection)
279 Пустое тело функции.
```

<a id="sym-1413589"></a>

## Chaos::Softs::FXPBDEdgeSpringConstraints::~FXPBDEdgeSpringConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDSpringConstraints.h, строка 281 · prototype

```
Chaos::Softs::FXPBDEdgeSpringConstraints::~FXPBDEdgeSpringConstraints()
```

Явное объявление · строки 281–281

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1413590"></a>

## Chaos::Softs::FXPBDEdgeSpringConstraints::SetProperties

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDSpringConstraints.h, строка 283 · prototype

```
void Chaos::Softs::FXPBDEdgeSpringConstraints::SetProperties(const FCollectionPropertyConstFacade & PropertyCollection,const TMap<FString,TConstArrayView<FRealSingle>> & WeightMaps)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399056)

<a id="sym-1413591"></a>

## Chaos::Softs::FXPBDEdgeSpringConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDSpringConstraints.h, строка 294 · prototype

```
Chaos::Softs::FXPBDEdgeSpringConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME(XPBDEdgeSpringStiffness,float)
```

[Одноимённые определения макроса](macros.md#macro-1909)

<a id="sym-1413592"></a>

## Chaos::Softs::FXPBDEdgeSpringConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDSpringConstraints.h, строка 295 · prototype

```
Chaos::Softs::FXPBDEdgeSpringConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME(XPBDEdgeSpringDamping,float)
```

[Одноимённые определения макроса](macros.md#macro-1909)

<a id="sym-1413593"></a>

## Chaos::Softs::FXPBDBendingSpringConstraints::IsEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDSpringConstraints.h, строка 301 · function

```
bool Chaos::Softs::FXPBDBendingSpringConstraints::IsEnabled(const FCollectionPropertyConstFacade & PropertyCollection)
```

Возвращает результат IsXPBDBendingSpringStiffnessEnabled с аргументами PropertyCollection, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 301–304

```
303 Возвращает IsXPBDBendingSpringStiffnessEnabled(PropertyCollection, false)
```

<a id="sym-1413594"></a>

## Chaos::Softs::FXPBDBendingSpringConstraints::FXPBDBendingSpringConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDSpringConstraints.h, строка 306 · function

```
Chaos::Softs::FXPBDBendingSpringConstraints::FXPBDBendingSpringConstraints(const FSolverParticlesRange & Particles,const TArray<TVec2<int32>> & InConstraints,const TMap<FString,TConstArrayView<FRealSingle>> & WeightMaps,const FCollectionPropertyConstFacade & PropertyCollection)
```

AST · строки 306–320

```
311 Инициализирует — : FXPBDSpringConstraints( Particles, InConstraints, WeightMaps.FindRef(GetXPBDBendingSpringStiffnessString(PropertyCollection, XPBDBendingSpringStiffnessName.ToString())), WeightMaps.FindRef(GetXPBDBendingSpringDampingString(PropertyCollection, XPBDBendingSpringDampingName.ToString())), FSolverVec2(GetWeightedFloatXPBDBendingSpringStiffness(PropertyCollection, MaxStiffness)), FSolverVec2(GetWeightedFloatXPBDBendingSpringDamping(PropertyCollection, MinDampingRatio))) , XPBDBendingSpringStiffnessIndex(PropertyCollection) , XPBDBendingSpringDampingIndex(PropertyCollection)
320 Пустое тело функции.
```

<a id="sym-1413595"></a>

## Chaos::Softs::FXPBDBendingSpringConstraints::FXPBDBendingSpringConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDSpringConstraints.h, строка 323 · function

```
Chaos::Softs::FXPBDBendingSpringConstraints::FXPBDBendingSpringConstraints(const FSolverParticlesRange & Particles,const TArray<TVec2<int32>> & InConstraints,const TMap<FString,TConstArrayView<FRealSingle>> & WeightMaps,const FCollectionPropertyConstFacade & PropertyCollection,bool bTrimKinematicConstraints)
```

AST · строки 323–338

```
329 Инициализирует — : FXPBDSpringConstraints( Particles, InConstraints, WeightMaps.FindRef(GetXPBDBendingSpringStiffnessString(PropertyCollection, XPBDBendingSpringStiffnessName.ToString())), WeightMaps.FindRef(GetXPBDBendingSpringDampingString(PropertyCollection, XPBDBendingSpringDampingName.ToString())), FSolverVec2(GetWeightedFloatXPBDBendingSpringStiffness(PropertyCollection, MaxStiffness)), FSolverVec2(GetWeightedFloatXPBDBendingSpringDamping(PropertyCollection, MinDampingRatio))) , XPBDBendingSpringStiffnessIndex(PropertyCollection) , XPBDBendingSpringDampingIndex(PropertyCollection)
338 Пустое тело функции.
```

<a id="sym-1413596"></a>

## Chaos::Softs::FXPBDBendingSpringConstraints::FXPBDBendingSpringConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDSpringConstraints.h, строка 340 · function

```
Chaos::Softs::FXPBDBendingSpringConstraints::FXPBDBendingSpringConstraints(const FSolverParticles & Particles,int32 ParticleOffset,int32 ParticleCount,const TArray<TVec2<int32>> & InConstraints,const TMap<FString,TConstArrayView<FRealSingle>> & WeightMaps,const FCollectionPropertyConstFacade & PropertyCollection)
```

AST · строки 340–358

```
347 Инициализирует — : FXPBDSpringConstraints( Particles, ParticleOffset, ParticleCount, InConstraints, WeightMaps.FindRef(GetXPBDBendingSpringStiffnessString(PropertyCollection, XPBDBendingSpringStiffnessName.ToString())), WeightMaps.FindRef(GetXPBDBendingSpringDampingString(PropertyCollection, XPBDBendingSpringDampingName.ToString())), FSolverVec2(GetWeightedFloatXPBDBendingSpringStiffness(PropertyCollection, MaxStiffness)), FSolverVec2(GetWeightedFloatXPBDBendingSpringDamping(PropertyCollection, MinDampingRatio))) , XPBDBendingSpringStiffnessIndex(PropertyCollection) , XPBDBendingSpringDampingIndex(PropertyCollection)
358 Пустое тело функции.
```

<a id="sym-1413597"></a>

## Chaos::Softs::FXPBDBendingSpringConstraints::FXPBDBendingSpringConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDSpringConstraints.h, строка 361 · function

```
Chaos::Softs::FXPBDBendingSpringConstraints::FXPBDBendingSpringConstraints(const FSolverParticles & Particles,int32 ParticleOffset,int32 ParticleCount,const TArray<TVec2<int32>> & InConstraints,const TMap<FString,TConstArrayView<FRealSingle>> & WeightMaps,const FCollectionPropertyConstFacade & PropertyCollection,bool bTrimKinematicConstraints)
```

AST · строки 361–380

```
369 Инициализирует — : FXPBDSpringConstraints( Particles, ParticleOffset, ParticleCount, InConstraints, WeightMaps.FindRef(GetXPBDBendingSpringStiffnessString(PropertyCollection, XPBDBendingSpringStiffnessName.ToString())), WeightMaps.FindRef(GetXPBDBendingSpringDampingString(PropertyCollection, XPBDBendingSpringDampingName.ToString())), FSolverVec2(GetWeightedFloatXPBDBendingSpringStiffness(PropertyCollection, MaxStiffness)), FSolverVec2(GetWeightedFloatXPBDBendingSpringDamping(PropertyCollection, MinDampingRatio))) , XPBDBendingSpringStiffnessIndex(PropertyCollection) , XPBDBendingSpringDampingIndex(PropertyCollection)
380 Пустое тело функции.
```

<a id="sym-1413598"></a>

## Chaos::Softs::FXPBDBendingSpringConstraints::~FXPBDBendingSpringConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDSpringConstraints.h, строка 382 · prototype

```
Chaos::Softs::FXPBDBendingSpringConstraints::~FXPBDBendingSpringConstraints()
```

Явное объявление · строки 382–382

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1413599"></a>

## Chaos::Softs::FXPBDBendingSpringConstraints::SetProperties

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDSpringConstraints.h, строка 384 · prototype

```
void Chaos::Softs::FXPBDBendingSpringConstraints::SetProperties(const FCollectionPropertyConstFacade & PropertyCollection,const TMap<FString,TConstArrayView<FRealSingle>> & WeightMaps)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399057)

<a id="sym-1413600"></a>

## Chaos::Softs::FXPBDBendingSpringConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDSpringConstraints.h, строка 395 · prototype

```
Chaos::Softs::FXPBDBendingSpringConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME(XPBDBendingSpringStiffness,float)
```

[Одноимённые определения макроса](macros.md#macro-1909)

<a id="sym-1413601"></a>

## Chaos::Softs::FXPBDBendingSpringConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDSpringConstraints.h, строка 396 · prototype

```
Chaos::Softs::FXPBDBendingSpringConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME(XPBDBendingSpringDamping,float)
```

[Одноимённые определения макроса](macros.md#macro-1909)

<a id="sym-1413602"></a>

## Chaos::Softs::FXPBDStretchBiasElementConstraints::IsEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDStretchBiasElementConstraints.h, строка 33 · function

```
bool Chaos::Softs::FXPBDStretchBiasElementConstraints::IsEnabled(const FCollectionPropertyConstFacade & PropertyCollection)
```

Возвращает результат IsXPBDAnisoStretchStiffnessWarpEnabled с аргументами PropertyCollection, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает IsXPBDAnisoStretchStiffnessWarpEnabled(PropertyCollection, false)
```

<a id="sym-1413603"></a>

## Chaos::Softs::FXPBDStretchBiasElementConstraints::FXPBDStretchBiasElementConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDStretchBiasElementConstraints.h, строка 38 · prototype

```
Chaos::Softs::FXPBDStretchBiasElementConstraints::FXPBDStretchBiasElementConstraints(const FSolverParticlesRange & InParticles,const FTriangleMesh & TriangleMesh,const TArray<TVec3<FVec2f>> & FaceVertexUVs,const TMap<FString,TConstArrayView<FRealSingle>> & WeightMaps,const FCollectionPropertyConstFacade & PropertyCollection,bool bTrimKinematicConstraints=false)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399058)

<a id="sym-1413604"></a>

## Chaos::Softs::FXPBDStretchBiasElementConstraints::FXPBDStretchBiasElementConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDStretchBiasElementConstraints.h, строка 45 · prototype

```
Chaos::Softs::FXPBDStretchBiasElementConstraints::FXPBDStretchBiasElementConstraints(const FSolverParticles & InParticles,int32 ParticleOffset,int32 ParticleCount,const FTriangleMesh & TriangleMesh,const TArray<TVec3<FVec2f>> & FaceVertexUVs,const TMap<FString,TConstArrayView<FRealSingle>> & WeightMaps,const FCollectionPropertyConstFacade & PropertyCollection,bool bTrimKinematicConstraints=false)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399059)

<a id="sym-1413605"></a>

## Chaos::Softs::FXPBDStretchBiasElementConstraints::FXPBDStretchBiasElementConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDStretchBiasElementConstraints.h, строка 54 · prototype

```
Chaos::Softs::FXPBDStretchBiasElementConstraints::FXPBDStretchBiasElementConstraints(const FSolverParticles & InParticles,int32 ParticleOffset,int32 ParticleCount,const FTriangleMesh & TriangleMesh,const TArray<TVec3<FVec2f>> & FaceVertexUVs,const TConstArrayView<FRealSingle> & StiffnessWarpMultipliers,const TConstArrayView<FRealSingle> & StiffnessWeftMultipliers,const TConstArrayView<FRealSingle> & StiffnessBiasMultipliers,const TConstArrayView<FRealSingle> & DampingMultipliers,const TConstArrayView<FRealSingle> & WarpScaleMultipliers,const TConstArrayView<FRealSingle> & WeftScaleMultipliers,const FSolverVec2 & InStiffnessWarp,const FSolverVec2 & InStiffnessWeft,const FSolverVec2 & InStiffnessBias,const FSolverVec2 & InDampingRatio,const FSolverVec2 & InWarpScale,const FSolverVec2 & InWeftScale,bool bUse3dRestLengths,bool bTrimKinematicConstraints=false)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399060)

<a id="sym-1413606"></a>

## Chaos::Softs::FXPBDStretchBiasElementConstraints::~FXPBDStretchBiasElementConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDStretchBiasElementConstraints.h, строка 74 · prototype

```
Chaos::Softs::FXPBDStretchBiasElementConstraints::~FXPBDStretchBiasElementConstraints()
```

Явное объявление · строки 74–74

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1413607"></a>

## Chaos::Softs::FXPBDStretchBiasElementConstraints::Init

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDStretchBiasElementConstraints.h, строка 76 · function

```
void Chaos::Softs::FXPBDStretchBiasElementConstraints::Init()
```

AST · строки 76–80

```
78 Вызывает Lambdas.Reset()
79 Вызывает Lambdas.AddZeroed(Constraints.Num())
```

<a id="sym-1413608"></a>

## Chaos::Softs::FXPBDStretchBiasElementConstraints::SetProperties

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDStretchBiasElementConstraints.h, строка 82 · prototype

```
void Chaos::Softs::FXPBDStretchBiasElementConstraints::SetProperties(const FCollectionPropertyConstFacade & PropertyCollection,const TMap<FString,TConstArrayView<FRealSingle>> & WeightMaps)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399064)

<a id="sym-1413609"></a>

## Chaos::Softs::FXPBDStretchBiasElementConstraints::SetProperties

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDStretchBiasElementConstraints.h, строка 86 · function

```
void Chaos::Softs::FXPBDStretchBiasElementConstraints::SetProperties(const FSolverVec2 & InStiffnessWarp,const FSolverVec2 & InStiffnessWeft,const FSolverVec2 & InStiffnessBias,const FSolverVec2 & InDampingRatio,const FSolverVec2 & InWarpScale,const FSolverVec2 & InWeftScale)
```

AST · строки 86–94

```
88 Вызывает StiffnessWarp.SetWeightedValue(InStiffnessWarp, MaxStiffness)
89 Вызывает StiffnessWeft.SetWeightedValue(InStiffnessWeft, MaxStiffness)
90 Вызывает StiffnessBias.SetWeightedValue(InStiffnessBias, MaxStiffness)
91 Вызывает DampingRatio.SetWeightedValue(InDampingRatio.ClampAxes(MinDamping, MaxDamping))
92 Вызывает WarpScale.SetWeightedValue(InWarpScale.ClampAxes(MinWarpWeftScale, MaxWarpWeftScale))
93 Вызывает WeftScale.SetWeightedValue(InWeftScale.ClampAxes(MinWarpWeftScale, MaxWarpWeftScale))
```

<a id="sym-1413610"></a>

## Chaos::Softs::FXPBDStretchBiasElementConstraints::ApplyProperties

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDStretchBiasElementConstraints.h, строка 97 · function

```
void Chaos::Softs::FXPBDStretchBiasElementConstraints::ApplyProperties(const FSolverReal,const int32)
```

AST · строки 97–105

```
99 Вызывает StiffnessWarp.ApplyXPBDValues(MaxStiffness)
100 Вызывает StiffnessWeft.ApplyXPBDValues(MaxStiffness)
101 Вызывает StiffnessBias.ApplyXPBDValues(MaxStiffness)
102 Вызывает DampingRatio.ApplyValues()
103 Вызывает WarpScale.ApplyValues()
104 Вызывает WeftScale.ApplyValues()
```

<a id="sym-1413611"></a>

## Chaos::Softs::FXPBDStretchBiasElementConstraints::Apply

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDStretchBiasElementConstraints.h, строка 108 · prototype

```
void Chaos::Softs::FXPBDStretchBiasElementConstraints::Apply(SolverParticlesOrRange & Particles,const FSolverReal Dt) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399065)

<a id="sym-1413612"></a>

## Chaos::Softs::FXPBDStretchBiasElementConstraints::CalculateUVStretch

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDStretchBiasElementConstraints.h, строка 109 · prototype

```
void Chaos::Softs::FXPBDStretchBiasElementConstraints::CalculateUVStretch(const int32 ConstraintIndex,const FSolverVec3 & P0,const FSolverVec3 & P1,const FSolverVec3 & P2,FSolverVec3 & DXDu,FSolverVec3 & DXDv) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399068)

<a id="sym-1413613"></a>

## Chaos::Softs::FXPBDStretchBiasElementConstraints::GetConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDStretchBiasElementConstraints.h, строка 111 · function

```
const TArray<TVec3<int32>> & Chaos::Softs::FXPBDStretchBiasElementConstraints::GetConstraints() const
```

Границы Ctags · строки 111–111

```
111 Возвращает Constraints
```

<a id="sym-1413614"></a>

## Chaos::Softs::FXPBDStretchBiasElementConstraints::GetConstraintsArray

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDStretchBiasElementConstraints.h, строка 113 · function

```
TArray<TArray<int32>> Chaos::Softs::FXPBDStretchBiasElementConstraints::GetConstraintsArray() const
```

AST · строки 113–126

```
115 Объявляет — TArray<TArray<int32>> ConstraintsArray;
116 Вызывает ConstraintsArray.SetNum(Constraints.Num())
117 Цикл — for (int32 ConstraintIdx = 0; ConstraintIdx < Constraints.Num(); ConstraintIdx++)
119   Вызывает ConstraintsArray[ConstraintIdx].SetNum(3)
120   Цикл — for (int32 TriLocalIdx = 0; TriLocalIdx < 3; TriLocalIdx++)
122     Записывает в ConstraintsArray[ConstraintIdx][TriLocalIdx] значение Constraints[ConstraintIdx][TriLocalIdx]
125 Возвращает ConstraintsArray
```

<a id="sym-1413615"></a>

## Chaos::Softs::FXPBDStretchBiasElementConstraints::GetRestStretchLengths

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDStretchBiasElementConstraints.h, строка 127 · function

```
const TArray<FSolverVec3> Chaos::Softs::FXPBDStretchBiasElementConstraints::GetRestStretchLengths() const
```

AST · строки 127–127

```
127 Возвращает RestStretchLengths
```

<a id="sym-1413616"></a>

## Chaos::Softs::FXPBDStretchBiasElementConstraints::GetWarpWeftScale

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDStretchBiasElementConstraints.h, строка 128 · function

```
FSolverVec2 Chaos::Softs::FXPBDStretchBiasElementConstraints::GetWarpWeftScale(const int32 ConstraintIndex) const
```

AST · строки 128–132

```
130 Возвращает FSolverVec2(WarpScale.HasWeightMap() ? WarpScale[ConstraintIndex] : (FSolverReal)WarpScale, WeftScale.HasWeightMap() ? WeftScale[ConstraintIndex] : (FSolverReal)WeftScale)
```

<a id="sym-1413617"></a>

## Chaos::Softs::FXPBDStretchBiasElementConstraints::GetConstraintsPerColorStartIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDStretchBiasElementConstraints.h, строка 133 · function

```
const TArray<int32> & Chaos::Softs::FXPBDStretchBiasElementConstraints::GetConstraintsPerColorStartIndex() const
```

Границы Ctags · строки 133–133

```
133 Возвращает ConstraintsPerColorStartIndex
```

<a id="sym-1413618"></a>

## Chaos::Softs::FXPBDStretchBiasElementConstraints::AddStretchBiasElementResidualAndHessian

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDStretchBiasElementConstraints.h, строка 135 · prototype

```
void Chaos::Softs::FXPBDStretchBiasElementConstraints::AddStretchBiasElementResidualAndHessian(const FSolverParticlesRange & Particles,const int32 ConstraintIndex,const int32 ConstraintIndexLocal,const FSolverReal Dt,TVec3<FSolverReal> & ParticleResidual,Chaos::PMatrix<FSolverReal,3,3> & ParticleHessian)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399074)

<a id="sym-1413619"></a>

## Chaos::Softs::FXPBDStretchBiasElementConstraints::AddStretchBiasElementResidualAndHessian

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDStretchBiasElementConstraints.h, строка 136 · prototype

```
void Chaos::Softs::FXPBDStretchBiasElementConstraints::AddStretchBiasElementResidualAndHessian(const FSolverParticles & Particles,const int32 ConstraintIndex,const int32 ConstraintIndexLocal,const FSolverReal Dt,TVec3<FSolverReal> & ParticleResidual,Chaos::PMatrix<FSolverReal,3,3> & ParticleHessian)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399076)

<a id="sym-1413620"></a>

## Chaos::Softs::FXPBDStretchBiasElementConstraints::InitializeDmInvAndMeasures

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDStretchBiasElementConstraints.h, строка 138 · prototype

```
void Chaos::Softs::FXPBDStretchBiasElementConstraints::InitializeDmInvAndMeasures(const FSolverParticlesRange & Particles)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399072)

<a id="sym-1413621"></a>

## Chaos::Softs::FXPBDStretchBiasElementConstraints::InitializeDmInvAndMeasures

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDStretchBiasElementConstraints.h, строка 140 · prototype

```
void Chaos::Softs::FXPBDStretchBiasElementConstraints::InitializeDmInvAndMeasures(const FSolverParticles & Particles)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399073)

<a id="sym-1413622"></a>

## Chaos::Softs::FXPBDStretchBiasElementConstraints::AddInternalForceDifferential

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDStretchBiasElementConstraints.h, строка 142 · prototype

```
void Chaos::Softs::FXPBDStretchBiasElementConstraints::AddInternalForceDifferential(const FSolverParticlesRange & InParticles,const TArray<TVector<FSolverReal,3>> & DeltaParticles,TArray<TVector<FSolverReal,3>> & Ndf)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399077)

<a id="sym-1413623"></a>

## Chaos::Softs::FXPBDStretchBiasElementConstraints::AddInternalForceDifferential

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDStretchBiasElementConstraints.h, строка 143 · prototype

```
void Chaos::Softs::FXPBDStretchBiasElementConstraints::AddInternalForceDifferential(const FSolverParticles & InParticles,const TArray<TVector<FSolverReal,3>> & DeltaParticles,TArray<TVector<FSolverReal,3>> & Ndf)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399080)

<a id="sym-1413624"></a>

## Chaos::Softs::FXPBDStretchBiasElementConstraints::InitConstraintsAndRestData

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDStretchBiasElementConstraints.h, строка 147 · prototype

```
void Chaos::Softs::FXPBDStretchBiasElementConstraints::InitConstraintsAndRestData(const SolverParticlesOrRange & InParticles,const FTriangleMesh & TriangleMesh,const TArray<TVec3<FVec2f>> & FaceVertexUVs,const bool bUse3dRestLengths,const bool bTrimKinematicConstraints)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 98](symbols-1400.md#sym-1399058) · [строка 166](symbols-1400.md#sym-1399059) · [строка 245](symbols-1400.md#sym-1399060)

<a id="sym-1413625"></a>

## Chaos::Softs::FXPBDStretchBiasElementConstraints::InitColor

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDStretchBiasElementConstraints.h, строка 150 · prototype

```
void Chaos::Softs::FXPBDStretchBiasElementConstraints::InitColor(const SolverParticlesOrRange & InParticles)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399063)

<a id="sym-1413626"></a>

## Chaos::Softs::FXPBDStretchBiasElementConstraints::ApplyHelper

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDStretchBiasElementConstraints.h, строка 152 · prototype

```
void Chaos::Softs::FXPBDStretchBiasElementConstraints::ApplyHelper(SolverParticlesOrRange & Particles,const FSolverReal Dt,const int32 ConstraintIndex,const FSolverVec3 & ExpStiffnessValue,const FSolverReal DampingRatioValue,const FSolverReal WarpScaleValue,const FSolverReal WeftScaleValue) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399070)

<a id="sym-1413627"></a>

## Chaos::Softs::FXPBDStretchBiasElementConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDStretchBiasElementConstraints.h, строка 177 · prototype

```
Chaos::Softs::FXPBDStretchBiasElementConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME(XPBDAnisoStretchUse3dRestLengths,bool)
```

[Одноимённые определения макроса](macros.md#macro-1909)

<a id="sym-1413628"></a>

## Chaos::Softs::FXPBDStretchBiasElementConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDStretchBiasElementConstraints.h, строка 178 · prototype

```
Chaos::Softs::FXPBDStretchBiasElementConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME(XPBDAnisoStretchStiffnessWarp,float)
```

[Одноимённые определения макроса](macros.md#macro-1909)

<a id="sym-1413629"></a>

## Chaos::Softs::FXPBDStretchBiasElementConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDStretchBiasElementConstraints.h, строка 179 · prototype

```
Chaos::Softs::FXPBDStretchBiasElementConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME(XPBDAnisoStretchStiffnessWeft,float)
```

[Одноимённые определения макроса](macros.md#macro-1909)

<a id="sym-1413630"></a>

## Chaos::Softs::FXPBDStretchBiasElementConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDStretchBiasElementConstraints.h, строка 180 · prototype

```
Chaos::Softs::FXPBDStretchBiasElementConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME(XPBDAnisoStretchStiffnessBias,float)
```

[Одноимённые определения макроса](macros.md#macro-1909)

<a id="sym-1413631"></a>

## Chaos::Softs::FXPBDStretchBiasElementConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDStretchBiasElementConstraints.h, строка 181 · prototype

```
Chaos::Softs::FXPBDStretchBiasElementConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME(XPBDAnisoStretchDamping,float)
```

[Одноимённые определения макроса](macros.md#macro-1909)

<a id="sym-1413632"></a>

## Chaos::Softs::FXPBDStretchBiasElementConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDStretchBiasElementConstraints.h, строка 182 · prototype

```
Chaos::Softs::FXPBDStretchBiasElementConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME(XPBDAnisoStretchWarpScale,float)
```

[Одноимённые определения макроса](macros.md#macro-1909)

<a id="sym-1413633"></a>

## Chaos::Softs::FXPBDStretchBiasElementConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDStretchBiasElementConstraints.h, строка 183 · prototype

```
Chaos::Softs::FXPBDStretchBiasElementConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME(XPBDAnisoStretchWeftScale,float)
```

[Одноимённые определения макроса](macros.md#macro-1909)

<a id="sym-1413634"></a>

## Chaos::Softs::FXPBDVolumeConstraints::FXPBDVolumeConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDVolumeConstraints.h, строка 21 · function

```
Chaos::Softs::FXPBDVolumeConstraints::FXPBDVolumeConstraints(const Chaos::Softs::FSolverParticles & InParticles,int32 ParticleOffset,int32 ParticleCount,const TArray<TVector<int32,4>> & InMesh,const FSolverReal InStiffness)
```

AST · строки 21–44

```
28 Инициализирует — : MeshConstraints(InMesh), Stiffness(InStiffness)
31 Вызывает LambdaArray.Init((FSolverReal)0., MeshConstraints.Num())
32 Вызывает Volumes.Init((FSolverReal)0., MeshConstraints.Num())
33 Цикл — for (int32 ElementIndex = 0; ElementIndex < InMesh.Num(); ElementIndex++)
35   Объявляет — TVec4<int32> Constraint = InMesh[ElementIndex];
36   Объявляет — const FSolverVec3& P1 = InParticles.GetX(Constraint[0]);
37   Объявляет — const FSolverVec3& P2 = InParticles.GetX(Constraint[1]);
38   Объявляет — const FSolverVec3& P3 = InParticles.GetX(Constraint[2]);
39   Объявляет — const FSolverVec3& P4 = InParticles.GetX(Constraint[3]);
40   Записывает в Volumes[ElementIndex] значение FSolverVec3::DotProduct(FSolverVec3::CrossProduct(P2 - P1, P3 - P1), P4 - P1) / (FSolverReal)6.
43 Вызывает InitColor(InParticles)
```

<a id="sym-1413635"></a>

## Chaos::Softs::FXPBDVolumeConstraints::~FXPBDVolumeConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDVolumeConstraints.h, строка 46 · prototype

```
Chaos::Softs::FXPBDVolumeConstraints::~FXPBDVolumeConstraints()
```

Явное объявление · строки 46–46

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1413636"></a>

## Chaos::Softs::FXPBDVolumeConstraints::Init

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDVolumeConstraints.h, строка 49 · function

```
void Chaos::Softs::FXPBDVolumeConstraints::Init() const
```

AST · строки 49–52

```
51 Перебор — for (FSolverReal& Lambdas : LambdaArray)
51   Записывает в Lambdas значение (FSolverReal)0.
```

<a id="sym-1413637"></a>

## Chaos::Softs::FXPBDVolumeConstraints::ApplyOneElement

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDVolumeConstraints.h, строка 54 · function

```
void Chaos::Softs::FXPBDVolumeConstraints::ApplyOneElement(FSolverParticles & Particles,const FSolverReal Dt,const int32 ElementIndex) const
```

AST · строки 54–65

```
58 Объявляет — TVec4<FSolverVec3> VolumeDelta = GetVolumeDelta(Particles, Dt, ElementIndex);
59 Цикл — for (int i = 0; i < 4; i++)
61   Обновляет Particles.P(MeshConstraints[ElementIndex][i]) операцией += с VolumeDelta[i]
```

<a id="sym-1413638"></a>

## Chaos::Softs::FXPBDVolumeConstraints::ApplyInSerial

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDVolumeConstraints.h, строка 67 · function

```
void Chaos::Softs::FXPBDVolumeConstraints::ApplyInSerial(FSolverParticles & Particles,const FSolverReal Dt) const
```

AST · строки 67–77

```
70 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(STAT_ChaosXPBDVolumeApplySerial)
71 Цикл — for (int32 ElementIndex = 0; ElementIndex < MeshConstraints.Num(); ++ElementIndex)
73   Вызывает ApplyOneElement(Particles, Dt, ElementIndex)
```

<a id="sym-1413639"></a>

## Chaos::Softs::FXPBDVolumeConstraints::ApplyInParallel

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDVolumeConstraints.h, строка 79 · function

```
void Chaos::Softs::FXPBDVolumeConstraints::ApplyInParallel(FSolverParticles & Particles,const FSolverReal Dt) const
```

AST · строки 79–99

```
82 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(STAT_ChaosXPBDVolumeApply)
83 Если ((ConstraintsPerColorStartIndex.Num() > 1))
85   Объявляет — const int32 ConstraintColorNum = ConstraintsPerColorStartIndex.Num() - 1;
87   Цикл — for (int32 ConstraintColorIndex = 0; ConstraintColorIndex < ConstraintColorNum; ++ConstraintColorIndex)
89     Объявляет — const int32 ColorStart = ConstraintsPerColorStartIndex[ConstraintColorIndex];
90     Объявляет — const int32 ColorSize = ConstraintsPerColorStartIndex[ConstraintColorIndex + 1] - ColorStart;
91     Вызывает PhysicsParallelFor(ColorSize, [&](const int32 Index) { const int32 ConstraintIndex = ColorStart + Index; ApplyOneElement(Particles, Dt, ConstraintIndex); })
```

<a id="sym-1413640"></a>

## Chaos::Softs::FXPBDVolumeConstraints::ApplyInParallel::__anon41e2eed10102

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDVolumeConstraints.h, строка 92 · function

```
Chaos::Softs::FXPBDVolumeConstraints::ApplyInParallel::__anon41e2eed10102(const int32 Index)
```

Лямбда AST · строки 92–95

```
91 Захват лямбды — [&]
93 Объявляет — const int32 ConstraintIndex = ColorStart + Index;
94 Вызывает ApplyOneElement(Particles, Dt, ConstraintIndex)
```

<a id="sym-1413641"></a>

## Chaos::Softs::FXPBDVolumeConstraints::InitColor

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDVolumeConstraints.h, строка 103 · function

```
void Chaos::Softs::FXPBDVolumeConstraints::InitColor(const FSolverParticles & Particles)
```

AST · строки 103–138

```
106 Объявляет — const TArray<TArray<int32>> ConstraintsPerColor = FGraphColoring::ComputeGraphColoring(MeshConstraints, Particles);
109 Объявляет — TArray<TVec4<int32>> ReorderedConstraints;
110 Объявляет — TArray<FSolverReal> ReorderedRestLength;
111 Объявляет — TArray<FSolverReal> ReorderedVolumes;
112 Объявляет — TArray<int32> OrigToReorderedIndices;
113 Вызывает ReorderedConstraints.SetNumUninitialized(MeshConstraints.Num())
114 Вызывает ReorderedVolumes.SetNumUninitialized(Volumes.Num())
115 Вызывает OrigToReorderedIndices.SetNumUninitialized(MeshConstraints.Num())
117 Вызывает ConstraintsPerColorStartIndex.Reset(ConstraintsPerColor.Num() + 1)
119 Объявляет — int32 ReorderedIndex = 0;
120 Перебор — for (const TArray<int32>& ConstraintsBatch : ConstraintsPerColor)
122   Вызывает ConstraintsPerColorStartIndex.Add(ReorderedIndex)
123   Перебор — for (const int32& BatchConstraint : ConstraintsBatch)
125     Объявляет — const int32 OrigIndex = BatchConstraint;
126     Записывает в ReorderedConstraints[ReorderedIndex] значение MeshConstraints[OrigIndex]
128     Записывает в ReorderedVolumes[ReorderedIndex] значение Volumes[OrigIndex]
129     Записывает в OrigToReorderedIndices[OrigIndex] значение ReorderedIndex
131     Операция — ++ReorderedIndex
134 Вызывает ConstraintsPerColorStartIndex.Add(ReorderedIndex)
136 Записывает в MeshConstraints значение MoveTemp(ReorderedConstraints)
137 Записывает в Volumes значение MoveTemp(ReorderedVolumes)
```

<a id="sym-1413642"></a>

## Chaos::Softs::FXPBDVolumeConstraints::GetVolumeDelta

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDVolumeConstraints.h, строка 143 · function

```
TVec4<FSolverVec3> Chaos::Softs::FXPBDVolumeConstraints::GetVolumeDelta(const FSolverParticles & Particles,const FSolverReal Dt,const int32 ElementIndex) const
```

AST · строки 143–188

```
145 Объявляет — TVec4<FSolverVec3> Grads;
146 Объявляет — const TVec4<int32>& Constraint = MeshConstraints[ElementIndex];
147 Объявляет — const FSolverVec3& P1 = Particles.P(Constraint[0]);
148 Объявляет — const FSolverVec3& P2 = Particles.P(Constraint[1]);
149 Объявляет — const FSolverVec3& P3 = Particles.P(Constraint[2]);
150 Объявляет — const FSolverVec3& P4 = Particles.P(Constraint[3]);
151 Объявляет — const FSolverVec3 P2P1 = P2 - P1;
152 Объявляет — const FSolverVec3 P4P1 = P4 - P1;
153 Объявляет — const FSolverVec3 P3P1 = P3 - P1;
154 Записывает в Grads[1] значение FSolverVec3::CrossProduct(P3P1, P4P1) / (FSolverReal)6.
155 Записывает в Grads[2] значение FSolverVec3::CrossProduct(P4P1, P2P1) / (FSolverReal)6.
156 Записывает в Grads[3] значение FSolverVec3::CrossProduct(P2P1, P3P1) / (FSolverReal)6.
157 Записывает в Grads[0] значение -(Grads[1] + Grads[2] + Grads[3])
158 Объявляет — const int32 i1 = Constraint[0];
159 Объявляет — const int32 i2 = Constraint[1];
160 Объявляет — const int32 i3 = Constraint[2];
161 Объявляет — const int32 i4 = Constraint[3];
163 Объявляет — const FSolverReal Volume = FSolverVec3::DotProduct(FSolverVec3::CrossProduct(P2 - P1, P3 - P1), P4 - P1) / (FSolverReal)6.;
165 Объявляет — FSolverReal AlphaTilde = (FSolverReal)1. / (Stiffness * Dt * Dt);
167 Объявляет — FSolverReal DLambda = Volumes[ElementIndex] - Volume - AlphaTilde * LambdaArray[ElementIndex];
169 Объявляет — FSolverReal Denom = AlphaTilde;
170 Цикл — for (int i = 0; i < 4; i++)
172   Цикл — for (int j = 0; j < 3; j++)
174     Обновляет Denom операцией += с Grads[i][j] * Particles.InvM(MeshConstraints[ElementIndex][i]) * Grads[i][j]
177 Обновляет DLambda операцией /= с Denom
178 Обновляет LambdaArray[ElementIndex] операцией += с DLambda
179 Объявляет — TVec4<FSolverVec3> Delta(FSolverVec3((FSolverReal)0.));
180 Цикл — for (int i = 0; i < 4; i++)
182   Цикл — for (int j = 0; j < 3; j++)
184     Записывает в Delta[i][j] значение Particles.InvM(MeshConstraints[ElementIndex][i]) * Grads[i][j] * DLambda
187 Возвращает Delta
```

<a id="sym-1413643"></a>

## Chaos::Softs::FXPBDWeightedSpringConstraints::FXPBDWeightedSpringConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDWeakConstraints.h, строка 42 · prototype

```
Chaos::Softs::FXPBDWeightedSpringConstraints::FXPBDWeightedSpringConstraints(const FSolverParticles & InParticles,const TArray<TArray<int32>> & InIndices,const TArray<TArray<FSolverReal>> & InWeights,const TArray<FSolverReal> & InStiffness)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396273)

Комментарий исходника

```
FSolverParticles constructors (delegate to Range versions)
```

<a id="sym-1413644"></a>

## Chaos::Softs::FXPBDWeightedSpringConstraints::FXPBDWeightedSpringConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDWeakConstraints.h, строка 49 · prototype

```
Chaos::Softs::FXPBDWeightedSpringConstraints::FXPBDWeightedSpringConstraints(const FSolverParticles & InParticles,const TArray<TArray<int32>> & InIndices,const TArray<TArray<FSolverReal>> & InWeights,const TArray<FSolverReal> & InStiffness,const TArray<TArray<int32>> & InSecondIndices,const TArray<TArray<FSolverReal>> & InSecondWeights,const FDeformableXPBDWeightedSpringConstraintParams & InParams)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396274)

<a id="sym-1413645"></a>

## Chaos::Softs::FXPBDWeightedSpringConstraints::FXPBDWeightedSpringConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDWeakConstraints.h, строка 59 · prototype

```
Chaos::Softs::FXPBDWeightedSpringConstraints::FXPBDWeightedSpringConstraints(const FSolverParticles & InParticles,const FSolverParticles & InSecondParticles,const TArray<TArray<int32>> & InIndices,const TArray<TArray<FSolverReal>> & InWeights,const TArray<FSolverReal> & InStiffness,const TArray<TArray<int32>> & InSecondIndices,const TArray<TArray<FSolverReal>> & InSecondWeights,const FDeformableXPBDWeightedSpringConstraintParams & InParams)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396275)

<a id="sym-1413646"></a>

## Chaos::Softs::FXPBDWeightedSpringConstraints::FXPBDWeightedSpringConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDWeakConstraints.h, строка 71 · prototype

```
Chaos::Softs::FXPBDWeightedSpringConstraints::FXPBDWeightedSpringConstraints(const FSolverParticlesRange & InParticlesRange,const TArray<TArray<int32>> & InIndices,const TArray<TArray<FSolverReal>> & InWeights,const TArray<FSolverReal> & InStiffness)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396276)

Комментарий исходника

```
Range-based constructors
```

<a id="sym-1413647"></a>

## Chaos::Softs::FXPBDWeightedSpringConstraints::FXPBDWeightedSpringConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDWeakConstraints.h, строка 78 · prototype

```
Chaos::Softs::FXPBDWeightedSpringConstraints::FXPBDWeightedSpringConstraints(const FSolverParticlesRange & InParticlesRange,const TArray<TArray<int32>> & InIndices,const TArray<TArray<FSolverReal>> & InWeights,const TArray<FSolverReal> & InStiffness,const TArray<TArray<int32>> & InSecondIndices,const TArray<TArray<FSolverReal>> & InSecondWeights,const FDeformableXPBDWeightedSpringConstraintParams & InParams)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396277)

<a id="sym-1413648"></a>

## Chaos::Softs::FXPBDWeightedSpringConstraints::FXPBDWeightedSpringConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDWeakConstraints.h, строка 88 · prototype

```
Chaos::Softs::FXPBDWeightedSpringConstraints::FXPBDWeightedSpringConstraints(const FSolverParticlesRange & InParticlesRange,const FSolverParticlesRange & InSecondParticlesRange,const TArray<TArray<int32>> & InIndices,const TArray<TArray<FSolverReal>> & InWeights,const TArray<FSolverReal> & InStiffness,const TArray<TArray<int32>> & InSecondIndices,const TArray<TArray<FSolverReal>> & InSecondWeights,const FDeformableXPBDWeightedSpringConstraintParams & InParams)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396278)

<a id="sym-1413649"></a>

## Chaos::Softs::FXPBDWeightedSpringConstraints::~FXPBDWeightedSpringConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDWeakConstraints.h, строка 99 · prototype

```
Chaos::Softs::FXPBDWeightedSpringConstraints::~FXPBDWeightedSpringConstraints()
```

Явное объявление · строки 99–99

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1413650"></a>

## Chaos::Softs::FXPBDWeightedSpringConstraints::ApplyInParallel

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDWeakConstraints.h, строка 101 · prototype

```
void Chaos::Softs::FXPBDWeightedSpringConstraints::ApplyInParallel(FSolverParticlesRange & Particles,const FSolverReal Dt) const
```

[Разбор связанной реализации](symbols-1397.md#sym-1396279)

<a id="sym-1413651"></a>

## Chaos::Softs::FXPBDWeightedSpringConstraints::ApplyInParallel

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDWeakConstraints.h, строка 103 · prototype

```
void Chaos::Softs::FXPBDWeightedSpringConstraints::ApplyInParallel(FSolverParticles & Particles,const FSolverReal Dt) const
```

[Разбор связанной реализации](symbols-1397.md#sym-1396282)

<a id="sym-1413652"></a>

## Chaos::Softs::FXPBDWeightedSpringConstraints::Apply

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDWeakConstraints.h, строка 105 · prototype

```
void Chaos::Softs::FXPBDWeightedSpringConstraints::Apply(FSolverParticlesRange & Particles,const FSolverReal Dt) const
```

[Разбор связанной реализации](symbols-1397.md#sym-1396283)

<a id="sym-1413653"></a>

## Chaos::Softs::FXPBDWeightedSpringConstraints::ApplyInSerial

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDWeakConstraints.h, строка 107 · prototype

```
void Chaos::Softs::FXPBDWeightedSpringConstraints::ApplyInSerial(FSolverParticlesRange & Particles,FSolverParticlesRange & SecondParticles,const FSolverReal Dt) const
```

[Разбор связанной реализации](symbols-1397.md#sym-1396284)

<a id="sym-1413654"></a>

## Chaos::Softs::FXPBDWeightedSpringConstraints::ApplyInParallel

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDWeakConstraints.h, строка 109 · prototype

```
void Chaos::Softs::FXPBDWeightedSpringConstraints::ApplyInParallel(FSolverParticlesRange & Particles,FSolverParticlesRange & SecondParticles,const FSolverReal Dt) const
```

[Разбор связанной реализации](symbols-1397.md#sym-1396285)

<a id="sym-1413655"></a>

## Chaos::Softs::FXPBDWeightedSpringConstraints::GetIndices

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDWeakConstraints.h, строка 111 · function

```
const TArray<TArray<int32>> & Chaos::Softs::FXPBDWeightedSpringConstraints::GetIndices()
```

Границы Ctags · строки 111–114

```
113 Возвращает Indices
```

<a id="sym-1413656"></a>

## Chaos::Softs::FXPBDWeightedSpringConstraints::Init

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDWeakConstraints.h, строка 116 · prototype

```
void Chaos::Softs::FXPBDWeightedSpringConstraints::Init(const FSolverParticlesRange & InParticles,const FSolverReal Dt) const
```

[Разбор связанной реализации](symbols-1397.md#sym-1396287)

<a id="sym-1413657"></a>

## Chaos::Softs::FXPBDWeightedSpringConstraints::Init

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDWeakConstraints.h, строка 118 · prototype

```
void Chaos::Softs::FXPBDWeightedSpringConstraints::Init(const FSolverParticles & InParticles,const FSolverReal Dt) const
```

[Разбор связанной реализации](symbols-1397.md#sym-1396288)

<a id="sym-1413658"></a>

## Chaos::Softs::FXPBDWeightedSpringConstraints::Init

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDWeakConstraints.h, строка 120 · prototype

```
void Chaos::Softs::FXPBDWeightedSpringConstraints::Init(const FSolverParticlesRange & InParticles,const FSolverParticlesRange & InSecondParticles,const FSolverReal Dt) const
```

[Разбор связанной реализации](symbols-1397.md#sym-1396289)

<a id="sym-1413659"></a>

## Chaos::Softs::FXPBDWeightedSpringConstraints::UpdateTargets

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDWeakConstraints.h, строка 122 · function

```
void Chaos::Softs::FXPBDWeightedSpringConstraints::UpdateTargets(TArray<TVector<FSolverReal,3>> && InTargets)
```

AST · строки 122–125

```
124 Записывает в Constraints значение MoveTemp(InTargets)
```

<a id="sym-1413660"></a>

## Chaos::Softs::FXPBDWeightedSpringConstraints::VisualizeAllBindings

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDWeakConstraints.h, строка 128 · prototype

```
void Chaos::Softs::FXPBDWeightedSpringConstraints::VisualizeAllBindings(const FSolverParticlesRange & InParticles,const FSolverParticlesRange & InSecondParticles,const TFunctionRef<void (const FVector & Pos0,const FVector & Pos1,const FLinearColor & Color)> & DrawLine,const TFunctionRef<void (const FVector & Pos,const FLinearColor & Color)> & DrawPoint) const
```

[Разбор связанной реализации](symbols-1397.md#sym-1396299)

<a id="sym-1413661"></a>

## Chaos::Softs::FXPBDWeightedSpringConstraints::ComputeSpringEdge

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDWeakConstraints.h, строка 133 · prototype

```
bool Chaos::Softs::FXPBDWeightedSpringConstraints::ComputeSpringEdge(const FSolverParticlesRange & InParticles,TVec3<FSolverReal> & OutSpringEdge,int32 ConstraintIndex,bool bUseParticleX,bool bUseConstraintTargetPosition) const
```

[Разбор связанной реализации](symbols-1397.md#sym-1396290)

<a id="sym-1413662"></a>

## Chaos::Softs::FXPBDWeightedSpringConstraints::ComputeSpringEdge

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDWeakConstraints.h, строка 135 · prototype

```
bool Chaos::Softs::FXPBDWeightedSpringConstraints::ComputeSpringEdge(const FSolverParticlesRange & InParticles,const FSolverParticlesRange & InSecondParticles,TVec3<FSolverReal> & OutSpringEdge,int32 ConstraintIndex,bool bUseParticleX,bool bUseConstraintTargetPosition) const
```

[Разбор связанной реализации](symbols-1397.md#sym-1396291)

<a id="sym-1413663"></a>

## Chaos::Softs::FXPBDWeightedSpringConstraints::InitColor

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDWeakConstraints.h, строка 147 · prototype

```
void Chaos::Softs::FXPBDWeightedSpringConstraints::InitColor(const FSolverParticlesRange & ParticlesRange)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396293)

<a id="sym-1413664"></a>

## Chaos::Softs::FXPBDWeightedSpringConstraints::InitColor

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDWeakConstraints.h, строка 148 · prototype

```
void Chaos::Softs::FXPBDWeightedSpringConstraints::InitColor(const FSolverParticlesRange & ParticlesRange,const FSolverParticlesRange & SecondParticlesRange)
```

[Разбор связанной реализации](symbols-1397.md#sym-1396294)

<a id="sym-1413665"></a>

## Chaos::Softs::FXPBDWeightedSpringConstraints::ApplySingleConstraintWithoutSelfTarget

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDWeakConstraints.h, строка 150 · prototype

```
void Chaos::Softs::FXPBDWeightedSpringConstraints::ApplySingleConstraintWithoutSelfTarget(FSolverParticlesRange & Particles,const FSolverReal Dt,const int32 ConstraintIndex,const FSolverReal Tol=UE_KINDA_SMALL_NUMBER) const
```

[Разбор связанной реализации](symbols-1397.md#sym-1396295)

<a id="sym-1413666"></a>

## Chaos::Softs::FXPBDWeightedSpringConstraints::ApplySingleConstraintWithSelfTarget

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDWeakConstraints.h, строка 152 · prototype

```
void Chaos::Softs::FXPBDWeightedSpringConstraints::ApplySingleConstraintWithSelfTarget(FSolverParticlesRange & Particles,const FSolverReal Dt,const int32 ConstraintIndex,const FSolverReal Tol=UE_KINDA_SMALL_NUMBER) const
```

[Разбор связанной реализации](symbols-1397.md#sym-1396296)

<a id="sym-1413667"></a>

## Chaos::Softs::FXPBDWeightedSpringConstraints::ApplySingleConstraintWithSelfTarget

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDWeakConstraints.h, строка 155 · prototype

```
void Chaos::Softs::FXPBDWeightedSpringConstraints::ApplySingleConstraintWithSelfTarget(FSolverParticlesRange & Particles,FSolverParticlesRange & SecondParticles,const FSolverReal Dt,const int32 ConstraintIndex,const FSolverReal Tol=UE_KINDA_SMALL_NUMBER) const
```

[Разбор связанной реализации](symbols-1397.md#sym-1396297)

Комментарий исходника

```
Deprecating with ApplySingleConstraintBetweenParticles
```

<a id="sym-1413668"></a>

## Chaos::Softs::FXPBDWeightedSpringConstraints::ApplySingleConstraintBetweenParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDWeakConstraints.h, строка 157 · prototype

```
void Chaos::Softs::FXPBDWeightedSpringConstraints::ApplySingleConstraintBetweenParticles(FSolverParticlesRange & Particles,FSolverParticlesRange & SecondParticles,const FSolverReal Dt,const int32 ConstraintIndex,const FSolverReal Tol=UE_KINDA_SMALL_NUMBER) const
```

[Разбор связанной реализации](symbols-1397.md#sym-1396298)

<a id="sym-1413669"></a>

## Chaos::Softs::FXPBDWeightedSpringConstraints::VisualizeAllBindings

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDWeakConstraints.h, строка 159 · prototype

```
void Chaos::Softs::FXPBDWeightedSpringConstraints::VisualizeAllBindings(const FSolverParticlesRange & InParticles,const FSolverReal Dt) const
```

[Разбор связанной реализации](symbols-1397.md#sym-1396301)

<a id="sym-1413670"></a>

## Chaos::Softs::FXPBDWeightedSpringConstraints::VisualizeAllBindings

Source/Runtime/Experimental/Chaos/Public/Chaos/XPBDWeakConstraints.h, строка 161 · prototype

```
void Chaos::Softs::FXPBDWeightedSpringConstraints::VisualizeAllBindings(const FSolverParticlesRange & InParticles,const TFunctionRef<void (const FVector & Pos0,const FVector & Pos1,const FLinearColor & Color)> & DrawLine,const TFunctionRef<void (const FVector & Pos,const FLinearColor & Color)> & DrawPoint) const
```

[Разбор связанной реализации](symbols-1397.md#sym-1396303)

<a id="sym-1413671"></a>

## ChaosDD::Private::FChaosDDContext::FChaosDDContext

Source/Runtime/Experimental/Chaos/Public/ChaosDebugDraw/ChaosDDContext.h, строка 28 · prototype

```
ChaosDD::Private::FChaosDDContext::FChaosDDContext()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399091)

<a id="sym-1413672"></a>

## ChaosDD::Private::FChaosDDContext::IsDebugDrawEnabled

Source/Runtime/Experimental/Chaos/Public/ChaosDebugDraw/ChaosDDContext.h, строка 31 · function

```
bool ChaosDD::Private::FChaosDDContext::IsDebugDrawEnabled()
```

AST · строки 31–34

```
33 Возвращает bDebugDrawEnabled
```

<a id="sym-1413673"></a>

## ChaosDD::Private::FChaosDDContext::SetIsDebugDrawEnabled

Source/Runtime/Experimental/Chaos/Public/ChaosDebugDraw/ChaosDDContext.h, строка 37 · function

```
void ChaosDD::Private::FChaosDDContext::SetIsDebugDrawEnabled(bool bInEnabled)
```

Выполняет присваивание bDebugDrawEnabled из bInEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 37–40

```
39 Записывает в bDebugDrawEnabled значение bInEnabled
```

<a id="sym-1413674"></a>

## ChaosDD::Private::FChaosDDContext::GetWriter

Source/Runtime/Experimental/Chaos/Public/ChaosDebugDraw/ChaosDDContext.h, строка 43 · function

```
FChaosDDFrameWriter ChaosDD::Private::FChaosDDContext::GetWriter()
```

AST · строки 43–50

```
45 Если (bDebugDrawEnabled)
47   Возвращает FChaosDDFrameWriter(Get().GetFrame())
49 Возвращает FChaosDDFrameWriter({})
```

<a id="sym-1413675"></a>

## ChaosDD::Private::FChaosDDContext::ExtractGlobalFrame

Source/Runtime/Experimental/Chaos/Public/ChaosDebugDraw/ChaosDDContext.h, строка 53 · prototype

```
FChaosDDFramePtr ChaosDD::Private::FChaosDDContext::ExtractGlobalFrame()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399094)

Комментарий исходника

```
For internal use - collect all out-of-frame debug draw commands for rendering
```

<a id="sym-1413676"></a>

## ChaosDD::Private::FChaosDDContext::GetFrame

Source/Runtime/Experimental/Chaos/Public/ChaosDebugDraw/ChaosDDContext.h, строка 61 · function

```
const FChaosDDFramePtr & ChaosDD::Private::FChaosDDContext::GetFrame() const
```

Границы Ctags · строки 61–74

```
64 Если (!Frame.IsValid())
70   Возвращает GetGlobalFrame()
73 Возвращает Frame
```

<a id="sym-1413677"></a>

## ChaosDD::Private::FChaosDDContext::GetGlobalFrame

Source/Runtime/Experimental/Chaos/Public/ChaosDebugDraw/ChaosDDContext.h, строка 77 · prototype

```
const FChaosDDFramePtr & ChaosDD::Private::FChaosDDContext::GetGlobalFrame()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399092)

Комментарий исходника

```
Global frame management
```

<a id="sym-1413678"></a>

## ChaosDD::Private::FChaosDDContext::CreateGlobalFrame

Source/Runtime/Experimental/Chaos/Public/ChaosDebugDraw/ChaosDDContext.h, строка 78 · prototype

```
void ChaosDD::Private::FChaosDDContext::CreateGlobalFrame()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399093)

<a id="sym-1413679"></a>

## ChaosDD::Private::FChaosDDContext::SetGlobalDrawRegion

Source/Runtime/Experimental/Chaos/Public/ChaosDebugDraw/ChaosDDContext.h, строка 79 · prototype

```
void ChaosDD::Private::FChaosDDContext::SetGlobalDrawRegion(const FSphere3d & InDrawRegion)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399095)

<a id="sym-1413680"></a>

## ChaosDD::Private::FChaosDDContext::SetGlobalCommandBudget

Source/Runtime/Experimental/Chaos/Public/ChaosDebugDraw/ChaosDDContext.h, строка 80 · prototype

```
void ChaosDD::Private::FChaosDDContext::SetGlobalCommandBudget(int32 InCommandBudget)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399096)

<a id="sym-1413681"></a>

## ChaosDD::Private::FChaosDDTimelineContext::BeginFrame

Source/Runtime/Experimental/Chaos/Public/ChaosDebugDraw/ChaosDDContext.h, строка 104 · prototype

```
void ChaosDD::Private::FChaosDDTimelineContext::BeginFrame(const FChaosDDTimelinePtr & InTimeline,double InTime,double InDt)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399082)

<a id="sym-1413682"></a>

## ChaosDD::Private::FChaosDDTimelineContext::EndFrame

Source/Runtime/Experimental/Chaos/Public/ChaosDebugDraw/ChaosDDContext.h, строка 105 · prototype

```
void ChaosDD::Private::FChaosDDTimelineContext::EndFrame()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399083)

<a id="sym-1413683"></a>

## ChaosDD::Private::FChaosDDScopeTimelineContext::FChaosDDScopeTimelineContext

Source/Runtime/Experimental/Chaos/Public/ChaosDebugDraw/ChaosDDContext.h, строка 119 · prototype

```
ChaosDD::Private::FChaosDDScopeTimelineContext::FChaosDDScopeTimelineContext(const FChaosDDTimelinePtr & InTimeline,double InTime,double InDt)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399084)

<a id="sym-1413684"></a>

## ChaosDD::Private::FChaosDDScopeTimelineContext::~FChaosDDScopeTimelineContext

Source/Runtime/Experimental/Chaos/Public/ChaosDebugDraw/ChaosDDContext.h, строка 120 · prototype

```
ChaosDD::Private::FChaosDDScopeTimelineContext::~FChaosDDScopeTimelineContext()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399085)

<a id="sym-1413685"></a>

## ChaosDD::Private::FChaosDDTaskParentContext::FChaosDDTaskParentContext

Source/Runtime/Experimental/Chaos/Public/ChaosDebugDraw/ChaosDDContext.h, строка 137 · prototype

```
ChaosDD::Private::FChaosDDTaskParentContext::FChaosDDTaskParentContext()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399086)

<a id="sym-1413686"></a>

## ChaosDD::Private::FChaosDDTaskContext::BeginThread

Source/Runtime/Experimental/Chaos/Public/ChaosDebugDraw/ChaosDDContext.h, строка 161 · prototype

```
void ChaosDD::Private::FChaosDDTaskContext::BeginThread(const FChaosDDTaskParentContext & InParentDDContext)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399087)

<a id="sym-1413687"></a>

## ChaosDD::Private::FChaosDDTaskContext::EndThread

Source/Runtime/Experimental/Chaos/Public/ChaosDebugDraw/ChaosDDContext.h, строка 162 · prototype

```
void ChaosDD::Private::FChaosDDTaskContext::EndThread()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399088)

<a id="sym-1413688"></a>

## ChaosDD::Private::FChaosDDScopeTaskContext::FChaosDDScopeTaskContext

Source/Runtime/Experimental/Chaos/Public/ChaosDebugDraw/ChaosDDContext.h, строка 175 · prototype

```
ChaosDD::Private::FChaosDDScopeTaskContext::FChaosDDScopeTaskContext(const FChaosDDTaskParentContext & InParentDDContext)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399089)

<a id="sym-1413689"></a>

## ChaosDD::Private::FChaosDDScopeTaskContext::~FChaosDDScopeTaskContext

Source/Runtime/Experimental/Chaos/Public/ChaosDebugDraw/ChaosDDContext.h, строка 176 · prototype

```
ChaosDD::Private::FChaosDDScopeTaskContext::~FChaosDDScopeTaskContext()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399090)

<a id="sym-1413690"></a>

## ChaosDD::Private::FChaosDDFrame::FChaosDDFrame

Source/Runtime/Experimental/Chaos/Public/ChaosDebugDraw/ChaosDDFrame.h, строка 34 · function

```
ChaosDD::Private::FChaosDDFrame::FChaosDDFrame(const FChaosDDTimelineWeakPtr & InTimeline,int64 InFrameIndex,double InTime,double InDt,const FSphere3d & InDrawRegion,int32 InCommandBudget,int32 InCommandQueueLength)
```

AST · строки 34–49

```
35 Инициализирует — : Timeline(InTimeline) , FrameIndex(InFrameIndex) , Time(InTime) , Dt(InDt) , DrawRegion(InDrawRegion) , CommandBudget(InCommandBudget) , CommandCost(0)
43 Если (InCommandQueueLength > 0)
45   Вызывает Commands.Reserve(InCommandQueueLength)
46   Вызывает LatentCommands.Reserve(InCommandQueueLength)
48 Вызывает BuildName()
```

<a id="sym-1413691"></a>

## ChaosDD::Private::FChaosDDFrame::~FChaosDDFrame

Source/Runtime/Experimental/Chaos/Public/ChaosDebugDraw/ChaosDDFrame.h, строка 51 · prototype

```
ChaosDD::Private::FChaosDDFrame::~FChaosDDFrame()
```

Явное объявление · строки 51–51

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1413692"></a>

## ChaosDD::Private::FChaosDDFrame::GetName

Source/Runtime/Experimental/Chaos/Public/ChaosDebugDraw/ChaosDDFrame.h, строка 53 · function

```
const FString & ChaosDD::Private::FChaosDDFrame::GetName() const
```

Границы Ctags · строки 53–56

```
55 Возвращает Name
```

<a id="sym-1413693"></a>

## ChaosDD::Private::FChaosDDFrame::GetTimeline

Source/Runtime/Experimental/Chaos/Public/ChaosDebugDraw/ChaosDDFrame.h, строка 58 · function

```
FChaosDDTimelinePtr ChaosDD::Private::FChaosDDFrame::GetTimeline() const
```

Возвращает результат Timeline.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает Timeline.Pin()
```

<a id="sym-1413694"></a>

## ChaosDD::Private::FChaosDDFrame::GetFrameIndex

Source/Runtime/Experimental/Chaos/Public/ChaosDebugDraw/ChaosDDFrame.h, строка 63 · function

```
int64 ChaosDD::Private::FChaosDDFrame::GetFrameIndex() const
```

AST · строки 63–66

```
65 Возвращает FrameIndex
```

<a id="sym-1413695"></a>

## ChaosDD::Private::FChaosDDFrame::GetTime

Source/Runtime/Experimental/Chaos/Public/ChaosDebugDraw/ChaosDDFrame.h, строка 68 · function

```
double ChaosDD::Private::FChaosDDFrame::GetTime() const
```

AST · строки 68–71

```
70 Возвращает Time
```

<a id="sym-1413696"></a>

## ChaosDD::Private::FChaosDDFrame::GetDt

Source/Runtime/Experimental/Chaos/Public/ChaosDebugDraw/ChaosDDFrame.h, строка 73 · function

```
double ChaosDD::Private::FChaosDDFrame::GetDt() const
```

AST · строки 73–76

```
75 Возвращает Dt
```

<a id="sym-1413697"></a>

## ChaosDD::Private::FChaosDDFrame::SetDrawRegion

Source/Runtime/Experimental/Chaos/Public/ChaosDebugDraw/ChaosDDFrame.h, строка 78 · function

```
void ChaosDD::Private::FChaosDDFrame::SetDrawRegion(const FSphere3d & InRegion)
```

Выполняет присваивание DrawRegion из InRegion. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 78–81

```
80 Записывает в DrawRegion значение InRegion
```

<a id="sym-1413698"></a>

## ChaosDD::Private::FChaosDDFrame::GetDrawRegion

Source/Runtime/Experimental/Chaos/Public/ChaosDebugDraw/ChaosDDFrame.h, строка 83 · function

```
const FSphere3d & ChaosDD::Private::FChaosDDFrame::GetDrawRegion() const
```

Границы Ctags · строки 83–86

```
85 Возвращает DrawRegion
```

<a id="sym-1413699"></a>

## ChaosDD::Private::FChaosDDFrame::IsInDrawRegion

Source/Runtime/Experimental/Chaos/Public/ChaosDebugDraw/ChaosDDFrame.h, строка 88 · function

```
bool ChaosDD::Private::FChaosDDFrame::IsInDrawRegion(const FVector & InPos) const
```

AST · строки 88–95

```
90 Если (DrawRegion.W > 0.0)
92   Возвращает DrawRegion.IsInside(InPos)
94 Возвращает true
```

<a id="sym-1413700"></a>

## ChaosDD::Private::FChaosDDFrame::IsInDrawRegion

Source/Runtime/Experimental/Chaos/Public/ChaosDebugDraw/ChaosDDFrame.h, строка 97 · function

```
bool ChaosDD::Private::FChaosDDFrame::IsInDrawRegion(const FSphere3d & InSphere) const
```

AST · строки 97–104

```
99 Если (DrawRegion.W > 0.0)
101   Возвращает DrawRegion.Intersects(InSphere)
103 Возвращает true
```

<a id="sym-1413701"></a>

## ChaosDD::Private::FChaosDDFrame::IsInDrawRegion

Source/Runtime/Experimental/Chaos/Public/ChaosDebugDraw/ChaosDDFrame.h, строка 106 · function

```
bool ChaosDD::Private::FChaosDDFrame::IsInDrawRegion(const FBox3d & InBox) const
```

AST · строки 106–114

```
108 Если (DrawRegion.W > 0.0)
110   Объявляет — const double BoxDistanceSq = InBox.ComputeSquaredDistanceToPoint(DrawRegion.Center);
111   Возвращает BoxDistanceSq < FMath::Square(DrawRegion.W)
113 Возвращает true
```

<a id="sym-1413702"></a>

## ChaosDD::Private::FChaosDDFrame::SetCommandBudget

Source/Runtime/Experimental/Chaos/Public/ChaosDebugDraw/ChaosDDFrame.h, строка 116 · function

```
void ChaosDD::Private::FChaosDDFrame::SetCommandBudget(int32 InCommandBudget)
```

Выполняет присваивание CommandBudget из InCommandBudget. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 116–119

```
118 Записывает в CommandBudget значение InCommandBudget
```

<a id="sym-1413703"></a>

## ChaosDD::Private::FChaosDDFrame::GetCommandBudget

Source/Runtime/Experimental/Chaos/Public/ChaosDebugDraw/ChaosDDFrame.h, строка 121 · function

```
int32 ChaosDD::Private::FChaosDDFrame::GetCommandBudget() const
```

AST · строки 121–124

```
123 Возвращает CommandBudget
```

<a id="sym-1413704"></a>

## ChaosDD::Private::FChaosDDFrame::GetCommandCost

Source/Runtime/Experimental/Chaos/Public/ChaosDebugDraw/ChaosDDFrame.h, строка 126 · function

```
int32 ChaosDD::Private::FChaosDDFrame::GetCommandCost() const
```

AST · строки 126–129

```
128 Возвращает CommandCost
```

<a id="sym-1413705"></a>

## ChaosDD::Private::FChaosDDFrame::WasCommandBudgetExceeded

Source/Runtime/Experimental/Chaos/Public/ChaosDebugDraw/ChaosDDFrame.h, строка 131 · function

```
bool ChaosDD::Private::FChaosDDFrame::WasCommandBudgetExceeded() const
```

AST · строки 131–134

```
133 Возвращает (CommandCost > CommandBudget) && (CommandBudget > 0)
```

<a id="sym-1413706"></a>

## ChaosDD::Private::FChaosDDFrame::AddToCost

Source/Runtime/Experimental/Chaos/Public/ChaosDebugDraw/ChaosDDFrame.h, строка 136 · function

```
bool ChaosDD::Private::FChaosDDFrame::AddToCost(int32 InCost)
```

AST · строки 136–149

```
138 Объявляет — FScopeLock Lock(&CommandsCS);
140 Обновляет CommandCost операцией += с InCost
143 Если ((CommandCost <= CommandBudget) || (CommandBudget == 0))
145   Возвращает true
148 Возвращает false
```

<a id="sym-1413707"></a>

## ChaosDD::Private::FChaosDDFrame::EnqueueCommand

Source/Runtime/Experimental/Chaos/Public/ChaosDebugDraw/ChaosDDFrame.h, строка 151 · function

```
void ChaosDD::Private::FChaosDDFrame::EnqueueCommand(FChaosDDCommand && InCommand)
```

AST · строки 151–156

```
153 Объявляет — FScopeLock Lock(&CommandsCS);
155 Вызывает Commands.Emplace(MoveTemp(InCommand))
```

<a id="sym-1413708"></a>

## ChaosDD::Private::FChaosDDFrame::EnqueueLatentCommand

Source/Runtime/Experimental/Chaos/Public/ChaosDebugDraw/ChaosDDFrame.h, строка 158 · function

```
void ChaosDD::Private::FChaosDDFrame::EnqueueLatentCommand(const Chaos::FLatentDrawCommand & InCommand)
```

AST · строки 158–163

```
160 Объявляет — FScopeLock Lock(&CommandsCS);
162 Вызывает LatentCommands.Add(InCommand)
```

<a id="sym-1413709"></a>

## ChaosDD::Private::FChaosDDFrame::GetNumCommands

Source/Runtime/Experimental/Chaos/Public/ChaosDebugDraw/ChaosDDFrame.h, строка 165 · function

```
int32 ChaosDD::Private::FChaosDDFrame::GetNumCommands() const
```

AST · строки 165–170

```
167 Объявляет — FScopeLock Lock(&CommandsCS);
169 Возвращает Commands.Num()
```

<a id="sym-1413710"></a>

## ChaosDD::Private::FChaosDDFrame::GetNumLatentCommands

Source/Runtime/Experimental/Chaos/Public/ChaosDebugDraw/ChaosDDFrame.h, строка 172 · function

```
int32 ChaosDD::Private::FChaosDDFrame::GetNumLatentCommands() const
```

AST · строки 172–177

```
174 Объявляет — FScopeLock Lock(&CommandsCS);
176 Возвращает LatentCommands.Num()
```

<a id="sym-1413711"></a>

## ChaosDD::Private::FChaosDDFrame::VisitCommands

Source/Runtime/Experimental/Chaos/Public/ChaosDebugDraw/ChaosDDFrame.h, строка 181 · function

```
void ChaosDD::Private::FChaosDDFrame::VisitCommands(const VisitorType & Visitor)
```

AST · строки 181–189

```
183 Объявляет — FScopeLock Lock(&CommandsCS);
185 Перебор — for (const FChaosDDCommand& Command : Commands)
187   Вызывает Visitor(Command)
```

<a id="sym-1413712"></a>

## ChaosDD::Private::FChaosDDFrame::VisitLatentCommands

Source/Runtime/Experimental/Chaos/Public/ChaosDebugDraw/ChaosDDFrame.h, строка 193 · function

```
void ChaosDD::Private::FChaosDDFrame::VisitLatentCommands(const VisitorType & Visitor)
```

AST · строки 193–201

```
195 Объявляет — FScopeLock Lock(&CommandsCS);
197 Перебор — for (const Chaos::FLatentDrawCommand& Command : LatentCommands)
199   Вызывает Visitor(Command)
```

<a id="sym-1413713"></a>

## ChaosDD::Private::FChaosDDFrame::BeginWrite

Source/Runtime/Experimental/Chaos/Public/ChaosDebugDraw/ChaosDDFrame.h, строка 204 · function

```
void ChaosDD::Private::FChaosDDFrame::BeginWrite()
```

AST · строки 204–206

```
205 Пустое тело функции.
```

<a id="sym-1413714"></a>

## ChaosDD::Private::FChaosDDFrame::EndWrite

Source/Runtime/Experimental/Chaos/Public/ChaosDebugDraw/ChaosDDFrame.h, строка 209 · function

```
void ChaosDD::Private::FChaosDDFrame::EndWrite()
```

AST · строки 209–211

```
210 Пустое тело функции.
```

<a id="sym-1413715"></a>

## ChaosDD::Private::FChaosDDFrame::ExtractFrame

Source/Runtime/Experimental/Chaos/Public/ChaosDebugDraw/ChaosDDFrame.h, строка 214 · function

```
FChaosDDFramePtr ChaosDD::Private::FChaosDDFrame::ExtractFrame()
```

AST · строки 214–226

```
216 Объявляет — const int32 CommandQueueLength = Commands.Max();
217 Объявляет — const int32 LatentCommandQueueLength = LatentCommands.Max();
219 Объявляет — FChaosDDFrame* ExtractedFrame = new FChaosDDFrame(MoveTemp(*this));
221 Вызывает Commands.Reset(CommandQueueLength)
222 Вызывает LatentCommands.Reset(LatentCommandQueueLength)
223 Записывает в CommandCost значение 0
225 Возвращает FChaosDDFramePtr(ExtractedFrame)
```

<a id="sym-1413716"></a>

## ChaosDD::Private::FChaosDDFrame::FChaosDDFrame

Source/Runtime/Experimental/Chaos/Public/ChaosDebugDraw/ChaosDDFrame.h, строка 231 · function

```
ChaosDD::Private::FChaosDDFrame::FChaosDDFrame(FChaosDDFrame && Other)
```

AST · строки 231–243

```
232 Инициализирует — : Timeline(Other.Timeline) , FrameIndex(Other.FrameIndex) , Time(Other.Time) , Dt(Other.Dt) , DrawRegion(Other.DrawRegion) , CommandBudget(Other.CommandBudget) , CommandCost(Other.CommandCost) , Commands(MoveTemp(Other.Commands)) , LatentCommands(MoveTemp(Other.LatentCommands))
242 Вызывает BuildName()
```

<a id="sym-1413717"></a>

## ChaosDD::Private::FChaosDDFrame::BuildName

Source/Runtime/Experimental/Chaos/Public/ChaosDebugDraw/ChaosDDFrame.h, строка 246 · prototype

```
void ChaosDD::Private::FChaosDDFrame::BuildName()
```

[Разбор связанной реализации](symbols-1414.md#sym-1413770)

Комментарий исходника

```
Implemented in ChaosDDTimeline.h
```

<a id="sym-1413718"></a>

## ChaosDD::Private::FChaosDDGlobalFrame::FChaosDDGlobalFrame

Source/Runtime/Experimental/Chaos/Public/ChaosDebugDraw/ChaosDDFrame.h, строка 278 · function

```
ChaosDD::Private::FChaosDDGlobalFrame::FChaosDDGlobalFrame(int32 InCommandBudget)
```

AST · строки 278–281

```
279 Инициализирует — : FChaosDDFrame(FChaosDDTimelinePtr(), 0, 0.0f, 0.0f, FSphere3d(FVector::Zero(), 0.0), InCommandBudget, 0)
280 Пустое тело функции.
```

<a id="sym-1413719"></a>

## ChaosDD::Private::FChaosDDGlobalFrame::BeginWrite

Source/Runtime/Experimental/Chaos/Public/ChaosDebugDraw/ChaosDDFrame.h, строка 283 · function

```
void ChaosDD::Private::FChaosDDGlobalFrame::BeginWrite()
```

Передаёт управление FrameWriteCS.Lock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 283–286

```
285 Вызывает FrameWriteCS.Lock()
```

<a id="sym-1413720"></a>

## ChaosDD::Private::FChaosDDGlobalFrame::EndWrite

Source/Runtime/Experimental/Chaos/Public/ChaosDebugDraw/ChaosDDFrame.h, строка 288 · function

```
void ChaosDD::Private::FChaosDDGlobalFrame::EndWrite()
```

Передаёт управление FrameWriteCS.Unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 288–291

```
290 Вызывает FrameWriteCS.Unlock()
```

<a id="sym-1413721"></a>

## ChaosDD::Private::FChaosDDGlobalFrame::ExtractFrame

Source/Runtime/Experimental/Chaos/Public/ChaosDebugDraw/ChaosDDFrame.h, строка 294 · function

```
FChaosDDFramePtr ChaosDD::Private::FChaosDDGlobalFrame::ExtractFrame()
```

AST · строки 294–299

```
296 Объявляет — FScopeLock Lock(&FrameWriteCS);
298 Возвращает FChaosDDFrame::ExtractFrame()
```

<a id="sym-1413722"></a>

## ChaosDD::Private::FChaosDDFrameWriter::FChaosDDFrameWriter

Source/Runtime/Experimental/Chaos/Public/ChaosDebugDraw/ChaosDDFrame.h, строка 315 · function

```
ChaosDD::Private::FChaosDDFrameWriter::FChaosDDFrameWriter(const FChaosDDFramePtr & InFrame)
```

AST · строки 315–322

```
316 Инициализирует — : Frame(InFrame)
318 Если (Frame.IsValid())
320   Вызывает Frame->BeginWrite()
```

<a id="sym-1413723"></a>

## ChaosDD::Private::FChaosDDFrameWriter::~FChaosDDFrameWriter

Source/Runtime/Experimental/Chaos/Public/ChaosDebugDraw/ChaosDDFrame.h, строка 324 · function

```
ChaosDD::Private::FChaosDDFrameWriter::~FChaosDDFrameWriter()
```

AST · строки 324–330

```
326 Если (Frame.IsValid())
328   Вызывает Frame->EndWrite()
```

<a id="sym-1413724"></a>

## ChaosDD::Private::FChaosDDFrameWriter::GetDrawRegion

Source/Runtime/Experimental/Chaos/Public/ChaosDebugDraw/ChaosDDFrame.h, строка 332 · function

```
FSphere3d ChaosDD::Private::FChaosDDFrameWriter::GetDrawRegion() const
```

AST · строки 332–339

```
334 Если (Frame.IsValid())
336   Возвращает Frame->GetDrawRegion()
338 Возвращает FSphere3d(FVector3d(0), 0)
```

<a id="sym-1413725"></a>

## ChaosDD::Private::FChaosDDFrameWriter::IsInDrawRegion

Source/Runtime/Experimental/Chaos/Public/ChaosDebugDraw/ChaosDDFrame.h, строка 341 · function

```
bool ChaosDD::Private::FChaosDDFrameWriter::IsInDrawRegion(const FVector & InPos) const
```

AST · строки 341–348

```
343 Если (Frame.IsValid())
345   Возвращает Frame->IsInDrawRegion(InPos)
347 Возвращает false
```

<a id="sym-1413726"></a>

## ChaosDD::Private::FChaosDDFrameWriter::IsInDrawRegion

Source/Runtime/Experimental/Chaos/Public/ChaosDebugDraw/ChaosDDFrame.h, строка 350 · function

```
bool ChaosDD::Private::FChaosDDFrameWriter::IsInDrawRegion(const FSphere3d & InSphere) const
```

AST · строки 350–357

```
352 Если (Frame.IsValid())
354   Возвращает Frame->IsInDrawRegion(InSphere)
356 Возвращает false
```

<a id="sym-1413727"></a>

## ChaosDD::Private::FChaosDDFrameWriter::IsInDrawRegion

Source/Runtime/Experimental/Chaos/Public/ChaosDebugDraw/ChaosDDFrame.h, строка 359 · function

```
bool ChaosDD::Private::FChaosDDFrameWriter::IsInDrawRegion(const FBox3d & InBox) const
```

AST · строки 359–366

```
361 Если (Frame.IsValid())
363   Возвращает Frame->IsInDrawRegion(InBox)
365 Возвращает false
```

<a id="sym-1413728"></a>

## ChaosDD::Private::FChaosDDFrameWriter::AddToCost

Source/Runtime/Experimental/Chaos/Public/ChaosDebugDraw/ChaosDDFrame.h, строка 368 · function

```
bool ChaosDD::Private::FChaosDDFrameWriter::AddToCost(int32 InCost)
```

AST · строки 368–375

```
370 Если (Frame.IsValid())
372   Возвращает Frame->AddToCost(InCost)
374 Возвращает false
```

<a id="sym-1413729"></a>

## ChaosDD::Private::FChaosDDFrameWriter::TryEnqueueCommand

Source/Runtime/Experimental/Chaos/Public/ChaosDebugDraw/ChaosDDFrame.h, строка 377 · function

```
bool ChaosDD::Private::FChaosDDFrameWriter::TryEnqueueCommand(int32 InCost,const FBox3d & InBox,FChaosDDCommand && InCommand)
```

AST · строки 377–388

```
379 Если (Frame.IsValid())
381   Если (Frame->IsInDrawRegion(InBox) && Frame->AddToCost(InCost))
383     Вызывает Frame->EnqueueCommand(MoveTemp(InCommand))
384     Возвращает true
387 Возвращает false
```

<a id="sym-1413730"></a>

## ChaosDD::Private::FChaosDDFrameWriter::EnqueueCommand

Source/Runtime/Experimental/Chaos/Public/ChaosDebugDraw/ChaosDDFrame.h, строка 390 · function

```
void ChaosDD::Private::FChaosDDFrameWriter::EnqueueCommand(FChaosDDCommand && InCommand)
```

AST · строки 390–396

```
392 Если (Frame.IsValid())
394   Вызывает Frame->EnqueueCommand(MoveTemp(InCommand))
```

<a id="sym-1413731"></a>

## ChaosDD::Private::FChaosDDFrameWriter::EnqueueLatentCommand

Source/Runtime/Experimental/Chaos/Public/ChaosDebugDraw/ChaosDDFrame.h, строка 398 · function

```
void ChaosDD::Private::FChaosDDFrameWriter::EnqueueLatentCommand(const Chaos::FLatentDrawCommand & InCommand)
```

AST · строки 398–404

```
400 Если (Frame.IsValid())
402   Вызывает Frame->EnqueueLatentCommand(InCommand)
```

<a id="sym-1413732"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Experimental/Chaos/Public/ChaosDebugDraw/ChaosDDLog.h, строка 6 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogChaosDD,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1413733"></a>

## ChaosDD::Private::IChaosDDRenderer::IChaosDDRenderer

Source/Runtime/Experimental/Chaos/Public/ChaosDebugDraw/ChaosDDRenderer.h, строка 22 · function

```
ChaosDD::Private::IChaosDDRenderer::IChaosDDRenderer()
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-1413734"></a>

## ChaosDD::Private::IChaosDDRenderer::~IChaosDDRenderer

Source/Runtime/Experimental/Chaos/Public/ChaosDebugDraw/ChaosDDRenderer.h, строка 23 · prototype

```
ChaosDD::Private::IChaosDDRenderer::~IChaosDDRenderer()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1413735"></a>

## ChaosDD::Private::IChaosDDRenderer::IsServer

Source/Runtime/Experimental/Chaos/Public/ChaosDebugDraw/ChaosDDRenderer.h, строка 26 · prototype

```
bool ChaosDD::Private::IChaosDDRenderer::IsServer() const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1413736"></a>

## ChaosDD::Private::IChaosDDRenderer::GetDrawRegion

Source/Runtime/Experimental/Chaos/Public/ChaosDebugDraw/ChaosDDRenderer.h, строка 29 · prototype

```
FSphere3d ChaosDD::Private::IChaosDDRenderer::GetDrawRegion() const
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1413737"></a>

## ChaosDD::Private::IChaosDDRenderer::RenderPoint

Source/Runtime/Experimental/Chaos/Public/ChaosDebugDraw/ChaosDDRenderer.h, строка 32 · prototype

```
void ChaosDD::Private::IChaosDDRenderer::RenderPoint(const FVector3d & Position,const FColor & Color,float PointSize,float Lifetime)
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1413738"></a>

## ChaosDD::Private::IChaosDDRenderer::RenderLine

Source/Runtime/Experimental/Chaos/Public/ChaosDebugDraw/ChaosDDRenderer.h, строка 33 · prototype

```
void ChaosDD::Private::IChaosDDRenderer::RenderLine(const FVector3d & A,const FVector3d & B,const FColor & Color,float LineThickness,float Lifetime)
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1413739"></a>

## ChaosDD::Private::IChaosDDRenderer::RenderArrow

Source/Runtime/Experimental/Chaos/Public/ChaosDebugDraw/ChaosDDRenderer.h, строка 34 · prototype

```
void ChaosDD::Private::IChaosDDRenderer::RenderArrow(const FVector3d & A,const FVector3d & B,float ArrowSize,const FColor & Color,float LineThickness,float Lifetime)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1413740"></a>

## ChaosDD::Private::IChaosDDRenderer::RenderCircle

Source/Runtime/Experimental/Chaos/Public/ChaosDebugDraw/ChaosDDRenderer.h, строка 35 · prototype

```
void ChaosDD::Private::IChaosDDRenderer::RenderCircle(const FVector3d & Center,const FMatrix & Axes,float Radius,const FColor & Color,float LineThickness,float Lifetime)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1413741"></a>

## ChaosDD::Private::IChaosDDRenderer::RenderSphere

Source/Runtime/Experimental/Chaos/Public/ChaosDebugDraw/ChaosDDRenderer.h, строка 36 · prototype

```
void ChaosDD::Private::IChaosDDRenderer::RenderSphere(const FVector3d & Center,float Radius,const FColor & Color,float LineThickness,float Lifetime)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1413742"></a>

## ChaosDD::Private::IChaosDDRenderer::RenderCapsule

Source/Runtime/Experimental/Chaos/Public/ChaosDebugDraw/ChaosDDRenderer.h, строка 37 · prototype

```
void ChaosDD::Private::IChaosDDRenderer::RenderCapsule(const FVector3d & Center,const FQuat4d & Rotation,float HalfHeight,float Radius,const FColor & Color,float LineThickness,float Lifetime)
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1413743"></a>

## ChaosDD::Private::IChaosDDRenderer::RenderBox

Source/Runtime/Experimental/Chaos/Public/ChaosDebugDraw/ChaosDDRenderer.h, строка 38 · prototype

```
void ChaosDD::Private::IChaosDDRenderer::RenderBox(const FVector3d & Position,const FQuat4d & Rotation,const FVector3d & Size,const FColor & Color,float LineThickness,float Lifetime)
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1413744"></a>

## ChaosDD::Private::IChaosDDRenderer::RenderTriangle

Source/Runtime/Experimental/Chaos/Public/ChaosDebugDraw/ChaosDDRenderer.h, строка 39 · prototype

```
void ChaosDD::Private::IChaosDDRenderer::RenderTriangle(const FVector3d & A,const FVector3d & B,const FVector3d & C,const FColor & Color,float LineThickness,float Lifetime)
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1413745"></a>

## ChaosDD::Private::IChaosDDRenderer::RenderString

Source/Runtime/Experimental/Chaos/Public/ChaosDebugDraw/ChaosDDRenderer.h, строка 40 · prototype

```
void ChaosDD::Private::IChaosDDRenderer::RenderString(const FVector3d & TextLocation,const FString & Text,const FColor & Color,float FontScale,bool bDrawShadow,float Lifetime)
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1413746"></a>

## ChaosDD::Private::IChaosDDRenderer::RenderLatentCommand

Source/Runtime/Experimental/Chaos/Public/ChaosDebugDraw/ChaosDDRenderer.h, строка 43 · prototype

```
void ChaosDD::Private::IChaosDDRenderer::RenderLatentCommand(const Chaos::FLatentDrawCommand & Command)
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1413747"></a>

## ChaosDD::Private::FChaosDDScene::FChaosDDScene

Source/Runtime/Experimental/Chaos/Public/ChaosDebugDraw/ChaosDDScene.h, строка 25 · prototype

```
UE_API ChaosDD::Private::FChaosDDScene::FChaosDDScene(const FString & InName,bool bIsServer)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399098)

<a id="sym-1413748"></a>

## ChaosDD::Private::FChaosDDScene::~FChaosDDScene

Source/Runtime/Experimental/Chaos/Public/ChaosDebugDraw/ChaosDDScene.h, строка 26 · prototype

```
UE_API ChaosDD::Private::FChaosDDScene::~FChaosDDScene()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399099)

<a id="sym-1413749"></a>

## ChaosDD::Private::FChaosDDScene::GetName

Source/Runtime/Experimental/Chaos/Public/ChaosDebugDraw/ChaosDDScene.h, строка 28 · function

```
const FString & ChaosDD::Private::FChaosDDScene::GetName() const
```

Границы Ctags · строки 28–31

```
30 Возвращает Name
```

<a id="sym-1413750"></a>

## ChaosDD::Private::FChaosDDScene::IsServer

Source/Runtime/Experimental/Chaos/Public/ChaosDebugDraw/ChaosDDScene.h, строка 33 · prototype

```
UE_API bool ChaosDD::Private::FChaosDDScene::IsServer() const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399100)

<a id="sym-1413751"></a>

## ChaosDD::Private::FChaosDDScene::SetRenderEnabled

Source/Runtime/Experimental/Chaos/Public/ChaosDebugDraw/ChaosDDScene.h, строка 34 · prototype

```
UE_API void ChaosDD::Private::FChaosDDScene::SetRenderEnabled(bool bInRenderEnabled)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399101)

<a id="sym-1413752"></a>

## ChaosDD::Private::FChaosDDScene::IsRenderEnabled

Source/Runtime/Experimental/Chaos/Public/ChaosDebugDraw/ChaosDDScene.h, строка 35 · prototype

```
UE_API bool ChaosDD::Private::FChaosDDScene::IsRenderEnabled() const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399102)

<a id="sym-1413753"></a>

## ChaosDD::Private::FChaosDDScene::SetDrawRegion

Source/Runtime/Experimental/Chaos/Public/ChaosDebugDraw/ChaosDDScene.h, строка 38 · prototype

```
UE_API void ChaosDD::Private::FChaosDDScene::SetDrawRegion(const FSphere3d & InDrawRegion)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399103)

Комментарий исходника

```
Specify the region of in which we wish to enable debug draw. A radius of zero means everywhere.
```

<a id="sym-1413754"></a>

## ChaosDD::Private::FChaosDDScene::GetDrawRegion

Source/Runtime/Experimental/Chaos/Public/ChaosDebugDraw/ChaosDDScene.h, строка 41 · prototype

```
UE_API const FSphere3d & ChaosDD::Private::FChaosDDScene::GetDrawRegion() const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399105)

Комментарий исходника

```
The region of interest
```

<a id="sym-1413755"></a>

## ChaosDD::Private::FChaosDDScene::SetCommandBudget

Source/Runtime/Experimental/Chaos/Public/ChaosDebugDraw/ChaosDDScene.h, строка 44 · prototype

```
UE_API void ChaosDD::Private::FChaosDDScene::SetCommandBudget(int32 InCommandBudget)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399106)

Комментарий исходника

```
Set the line budget for debug draw
```

<a id="sym-1413756"></a>

## ChaosDD::Private::FChaosDDScene::GetCommandBudget

Source/Runtime/Experimental/Chaos/Public/ChaosDebugDraw/ChaosDDScene.h, строка 47 · prototype

```
UE_API int32 ChaosDD::Private::FChaosDDScene::GetCommandBudget() const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399108)

Комментарий исходника

```
The number of commands we can draw (also max number of lines for now)
```

<a id="sym-1413757"></a>

## ChaosDD::Private::FChaosDDScene::CreateTimeline

Source/Runtime/Experimental/Chaos/Public/ChaosDebugDraw/ChaosDDScene.h, строка 51 · prototype

```
UE_API FChaosDDTimelinePtr ChaosDD::Private::FChaosDDScene::CreateTimeline(const FString & Name)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399109)

Комментарий исходника

```
Create a new timeline. E.g., PT, GT, RBAN
The caller must hold a shared pointer to the timeline to keep it alive.
```

<a id="sym-1413758"></a>

## ChaosDD::Private::FChaosDDScene::GetLatestFrames

Source/Runtime/Experimental/Chaos/Public/ChaosDebugDraw/ChaosDDScene.h, строка 54 · prototype

```
UE_API TArray<FChaosDDFramePtr> ChaosDD::Private::FChaosDDScene::GetLatestFrames()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399110)

Комментарий исходника

```
Collect all the latest complete frames for rendering
```

<a id="sym-1413759"></a>

## ChaosDD::Private::FChaosDDScene::GetFrames

Source/Runtime/Experimental/Chaos/Public/ChaosDebugDraw/ChaosDDScene.h, строка 57 · prototype

```
UE_API TArray<FChaosDDFramePtr> ChaosDD::Private::FChaosDDScene::GetFrames()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399111)

<a id="sym-1413760"></a>

## ChaosDD::Private::FChaosDDScene::PruneTimelines

Source/Runtime/Experimental/Chaos/Public/ChaosDebugDraw/ChaosDDScene.h, строка 58 · prototype

```
UE_API void ChaosDD::Private::FChaosDDScene::PruneTimelines()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399113)

<a id="sym-1413761"></a>

## ChaosDD::Private::FChaosDDTimeline::FChaosDDTimeline

Source/Runtime/Experimental/Chaos/Public/ChaosDebugDraw/ChaosDDTimeline.h, строка 25 · function

```
ChaosDD::Private::FChaosDDTimeline::FChaosDDTimeline(const FString & InName,int32 InCommandBudget)
```

AST · строки 25–33

```
26 Инициализирует — : Name(InName) , MaxFrames(1) , NextFrameIndex(0) , DrawRegion(FSphere3d(FVector::Zero(), 0.0)) , CommandBudget(InCommandBudget) , CommandQueueLength(0)
32 Пустое тело функции.
```

<a id="sym-1413762"></a>

## ChaosDD::Private::FChaosDDTimeline::GetName

Source/Runtime/Experimental/Chaos/Public/ChaosDebugDraw/ChaosDDTimeline.h, строка 35 · function

```
const FString & ChaosDD::Private::FChaosDDTimeline::GetName() const
```

Границы Ctags · строки 35–38

```
37 Возвращает Name
```

<a id="sym-1413763"></a>

## ChaosDD::Private::FChaosDDTimeline::SetDrawRegion

Source/Runtime/Experimental/Chaos/Public/ChaosDebugDraw/ChaosDDTimeline.h, строка 40 · function

```
void ChaosDD::Private::FChaosDDTimeline::SetDrawRegion(const FSphere3d & InDrawRegion)
```

AST · строки 40–45

```
42 Объявляет — FScopeLock Lock(&FramesCS);
44 Записывает в DrawRegion значение InDrawRegion
```

<a id="sym-1413764"></a>

## ChaosDD::Private::FChaosDDTimeline::SetCommandBudget

Source/Runtime/Experimental/Chaos/Public/ChaosDebugDraw/ChaosDDTimeline.h, строка 47 · function

```
void ChaosDD::Private::FChaosDDTimeline::SetCommandBudget(int32 InCommandBudget)
```

AST · строки 47–52

```
49 Объявляет — FScopeLock Lock(&FramesCS);
51 Записывает в CommandBudget значение InCommandBudget
```

<a id="sym-1413765"></a>

## ChaosDD::Private::FChaosDDTimeline::BeginFrame

Source/Runtime/Experimental/Chaos/Public/ChaosDebugDraw/ChaosDDTimeline.h, строка 54 · function

```
void ChaosDD::Private::FChaosDDTimeline::BeginFrame(double InTime,double InDt)
```

AST · строки 54–64

```
56 Объявляет — FScopeLock Lock(&FramesCS);
59 Вызывает check(!ActiveFrame.IsValid())
61 Записывает в ActiveFrame значение MakeShared<FChaosDDFrame>(this->AsShared(), NextFrameIndex++, InTime, InDt, DrawRegion, CommandBudget, CommandQueueLength)
```

<a id="sym-1413766"></a>

## ChaosDD::Private::FChaosDDTimeline::EndFrame

Source/Runtime/Experimental/Chaos/Public/ChaosDebugDraw/ChaosDDTimeline.h, строка 66 · function

```
void ChaosDD::Private::FChaosDDTimeline::EndFrame()
```

AST · строки 66–82

```
68 Объявляет — FScopeLock Lock(&FramesCS);
71 Вызывает check(ActiveFrame.IsValid())
76 Записывает в CommandQueueLength значение FMath::RoundUpToPowerOfTwo(FMath::Max(CommandQueueLength, ActiveFrame->GetNumCommands()))
78 Вызывает Frames.Add(ActiveFrame)
79 Вызывает ActiveFrame.Reset()
81 Вызывает PruneFrames()
```

<a id="sym-1413767"></a>

## ChaosDD::Private::FChaosDDTimeline::GetActiveFrame

Source/Runtime/Experimental/Chaos/Public/ChaosDebugDraw/ChaosDDTimeline.h, строка 84 · function

```
const FChaosDDFramePtr & ChaosDD::Private::FChaosDDTimeline::GetActiveFrame() const
```

Границы Ctags · строки 84–87

```
86 Возвращает ActiveFrame
```

<a id="sym-1413768"></a>

## ChaosDD::Private::FChaosDDTimeline::GetFrames

Source/Runtime/Experimental/Chaos/Public/ChaosDebugDraw/ChaosDDTimeline.h, строка 89 · function

```
void ChaosDD::Private::FChaosDDTimeline::GetFrames(TArray<FChaosDDFramePtr> & InOutFrames)
```

AST · строки 89–97

```
91 Объявляет — FScopeLock Lock(&FramesCS);
93 Перебор — for (const FChaosDDFramePtr& Frame : Frames)
95   Вызывает InOutFrames.Add(Frame)
```

<a id="sym-1413769"></a>

## ChaosDD::Private::FChaosDDTimeline::PruneFrames

Source/Runtime/Experimental/Chaos/Public/ChaosDebugDraw/ChaosDDTimeline.h, строка 100 · function

```
void ChaosDD::Private::FChaosDDTimeline::PruneFrames()
```

AST · строки 100–107

```
102 Объявляет — const int32 NumToRemove = Frames.Num() - MaxFrames;
103 Если (NumToRemove > 0)
105   Вызывает Frames.RemoveAt(0, NumToRemove, EAllowShrinking::No)
```

<a id="sym-1413770"></a>

## ChaosDD::Private::FChaosDDFrame::BuildName

Source/Runtime/Experimental/Chaos/Public/ChaosDebugDraw/ChaosDDTimeline.h, строка 122 · function

```
void ChaosDD::Private::FChaosDDFrame::BuildName()
```

AST · строки 122–132

```
124 Если (FChaosDDTimelinePtr PinnedTimeline = GetTimeline())
126   Записывает в Name значение FString::Format(TEXT("{0}: {1}"), { PinnedTimeline->GetName(), GetFrameIndex() })
128 Иначе
130   Записывает в Name значение FString::Format(TEXT("<Global>: {0}"), { GetFrameIndex()})
```

<a id="sym-1413771"></a>

## Chaos::Insights::BeginLockAcquireEvent

Source/Runtime/Experimental/Chaos/Public/ChaosInsights/ChaosInsightsMacros.h, строка 18 · prototype

```
uint64 Chaos::Insights::BeginLockAcquireEvent(ELockEventType Type)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399115)

<a id="sym-1413772"></a>

## Chaos::Insights::AcquiredLock

Source/Runtime/Experimental/Chaos/Public/ChaosInsights/ChaosInsightsMacros.h, строка 19 · prototype

```
void Chaos::Insights::AcquiredLock()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399116)

<a id="sym-1413773"></a>

## Chaos::Insights::EndLockAcquireEvent

Source/Runtime/Experimental/Chaos/Public/ChaosInsights/ChaosInsightsMacros.h, строка 20 · prototype

```
void Chaos::Insights::EndLockAcquireEvent()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399117)

<a id="sym-1413774"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Experimental/Chaos/Public/ChaosLog.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogChaosGeneral,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1413775"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Experimental/Chaos/Public/ChaosLog.h, строка 9 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogChaosThread,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1413776"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Experimental/Chaos/Public/ChaosLog.h, строка 10 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogChaosSimulation,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1413777"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Experimental/Chaos/Public/ChaosLog.h, строка 11 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogChaosDebug,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1413778"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Experimental/Chaos/Public/ChaosLog.h, строка 12 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogChaosDataflow,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1413779"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Experimental/Chaos/Public/ChaosLog.h, строка 14 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogChaos,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1413780"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Experimental/Chaos/Public/ChaosLog.h, строка 17 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(UManagedArrayLogging,NoLogging,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1413781"></a>

## FChaosEngineModule::StartupModule

Source/Runtime/Experimental/Chaos/Public/ChaosModule.h, строка 11 · prototype

```
void FChaosEngineModule::StartupModule()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399126)

<a id="sym-1413782"></a>

## FChaosEngineModule::ShutdownModule

Source/Runtime/Experimental/Chaos/Public/ChaosModule.h, строка 12 · prototype

```
void FChaosEngineModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399127)

<a id="sym-1413783"></a>

## FChaosSolverConfiguration::FChaosSolverConfiguration

Source/Runtime/Experimental/Chaos/Public/ChaosSolverConfiguration.h, строка 55 · prototype

```
FChaosSolverConfiguration::FChaosSolverConfiguration()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399128)

<a id="sym-1413784"></a>

## FChaosSolverConfiguration::MoveRenamedPropertyValues

Source/Runtime/Experimental/Chaos/Public/ChaosSolverConfiguration.h, строка 58 · prototype

```
void FChaosSolverConfiguration::MoveRenamedPropertyValues()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399129)

Комментарий исходника

```
Handle renamed properties
```

<a id="sym-1413785"></a>

## IChaosSolverActorClassProvider::GetSolverActorClass

Source/Runtime/Experimental/Chaos/Public/ChaosSolversModule.h, строка 25 · prototype

```
UClass * IChaosSolverActorClassProvider::GetSolverActorClass() const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1413786"></a>

## IChaosSettingsProvider::~IChaosSettingsProvider

Source/Runtime/Experimental/Chaos/Public/ChaosSolversModule.h, строка 32 · prototype

```
IChaosSettingsProvider::~IChaosSettingsProvider()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1413787"></a>

## IChaosSettingsProvider::GetMinDeltaVelocityForHitEvents

Source/Runtime/Experimental/Chaos/Public/ChaosSolversModule.h, строка 34 · function

```
float IChaosSettingsProvider::GetMinDeltaVelocityForHitEvents() const
```

AST · строки 34–37

```
36 Возвращает 0.f
```

<a id="sym-1413788"></a>

## IChaosSettingsProvider::GetPhysicsPredictionEnabled

Source/Runtime/Experimental/Chaos/Public/ChaosSolversModule.h, строка 39 · function

```
bool IChaosSettingsProvider::GetPhysicsPredictionEnabled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 39–42

```
41 Возвращает false
```

<a id="sym-1413789"></a>

## IChaosSettingsProvider::GetResimulationErrorThreshold

Source/Runtime/Experimental/Chaos/Public/ChaosSolversModule.h, строка 45 · function

```
float IChaosSettingsProvider::GetResimulationErrorThreshold() const
```

Возвращает результат GetResimulationErrorPositionThreshold без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает GetResimulationErrorPositionThreshold()
```

<a id="sym-1413790"></a>

## IChaosSettingsProvider::GetResimulationErrorPositionThresholdEnabled

Source/Runtime/Experimental/Chaos/Public/ChaosSolversModule.h, строка 50 · function

```
bool IChaosSettingsProvider::GetResimulationErrorPositionThresholdEnabled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 50–53

```
52 Возвращает false
```

<a id="sym-1413791"></a>

## IChaosSettingsProvider::GetResimulationErrorPositionThreshold

Source/Runtime/Experimental/Chaos/Public/ChaosSolversModule.h, строка 55 · function

```
float IChaosSettingsProvider::GetResimulationErrorPositionThreshold() const
```

AST · строки 55–58

```
57 Возвращает 0
```

<a id="sym-1413792"></a>

## IChaosSettingsProvider::GetResimulationErrorRotationThresholdEnabled

Source/Runtime/Experimental/Chaos/Public/ChaosSolversModule.h, строка 60 · function

```
bool IChaosSettingsProvider::GetResimulationErrorRotationThresholdEnabled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 60–63

```
62 Возвращает false
```

<a id="sym-1413793"></a>

## IChaosSettingsProvider::GetResimulationErrorRotationThreshold

Source/Runtime/Experimental/Chaos/Public/ChaosSolversModule.h, строка 65 · function

```
float IChaosSettingsProvider::GetResimulationErrorRotationThreshold() const
```

AST · строки 65–68

```
67 Возвращает 0
```

<a id="sym-1413794"></a>

## IChaosSettingsProvider::GetResimulationErrorLinearVelocityThresholdEnabled

Source/Runtime/Experimental/Chaos/Public/ChaosSolversModule.h, строка 70 · function

```
bool IChaosSettingsProvider::GetResimulationErrorLinearVelocityThresholdEnabled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 70–73

```
72 Возвращает false
```

<a id="sym-1413795"></a>

## IChaosSettingsProvider::GetResimulationErrorLinearVelocityThreshold

Source/Runtime/Experimental/Chaos/Public/ChaosSolversModule.h, строка 75 · function

```
float IChaosSettingsProvider::GetResimulationErrorLinearVelocityThreshold() const
```

AST · строки 75–78

```
77 Возвращает 0
```

<a id="sym-1413796"></a>

## IChaosSettingsProvider::GetResimulationErrorAngularVelocityThresholdEnabled

Source/Runtime/Experimental/Chaos/Public/ChaosSolversModule.h, строка 80 · function

```
bool IChaosSettingsProvider::GetResimulationErrorAngularVelocityThresholdEnabled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 80–83

```
82 Возвращает false
```

<a id="sym-1413797"></a>

## IChaosSettingsProvider::GetResimulationErrorAngularVelocityThreshold

Source/Runtime/Experimental/Chaos/Public/ChaosSolversModule.h, строка 85 · function

```
float IChaosSettingsProvider::GetResimulationErrorAngularVelocityThreshold() const
```

AST · строки 85–88

```
87 Возвращает 0
```

<a id="sym-1413798"></a>

## IChaosSettingsProvider::GetPhysicsHistoryTimeLength

Source/Runtime/Experimental/Chaos/Public/ChaosSolversModule.h, строка 90 · function

```
float IChaosSettingsProvider::GetPhysicsHistoryTimeLength() const
```

AST · строки 90–93

```
92 Возвращает 0
```

<a id="sym-1413799"></a>

## IChaosSettingsProvider::GetPhysicsHistoryCount

Source/Runtime/Experimental/Chaos/Public/ChaosSolversModule.h, строка 95 · function

```
int32 IChaosSettingsProvider::GetPhysicsHistoryCount() const
```

AST · строки 95–98

```
97 Возвращает 0
```

<a id="sym-1413800"></a>

## FSolverStateStorage::FSolverStateStorage

Source/Runtime/Experimental/Chaos/Public/ChaosSolversModule.h, строка 130 · prototype

```
FSolverStateStorage::FSolverStateStorage()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399130)

Комментарий исходника

```
Private so only the module can actually make these so they can be tracked
```

<a id="sym-1413801"></a>

## FSolverStateStorage::FSolverStateStorage

Source/Runtime/Experimental/Chaos/Public/ChaosSolversModule.h, строка 131 · prototype

```
FSolverStateStorage::FSolverStateStorage(const FSolverStateStorage & InCopy)
```

Явное объявление · строки 131–131

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1413802"></a>

## FSolverStateStorage::FSolverStateStorage

Source/Runtime/Experimental/Chaos/Public/ChaosSolversModule.h, строка 132 · prototype

```
FSolverStateStorage::FSolverStateStorage(FSolverStateStorage && InSteal)
```

Явное объявление · строки 132–132

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1413803"></a>

## FSolverStateStorage::operator =

Source/Runtime/Experimental/Chaos/Public/ChaosSolversModule.h, строка 133 · prototype

```
FSolverStateStorage & FSolverStateStorage::operator =(const FSolverStateStorage & InCopy)
```

Явное объявление · строки 133–133

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1413804"></a>

## FSolverStateStorage::operator =

Source/Runtime/Experimental/Chaos/Public/ChaosSolversModule.h, строка 134 · prototype

```
FSolverStateStorage & FSolverStateStorage::operator =(FSolverStateStorage && InSteal)
```

Явное объявление · строки 134–134

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1413805"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Experimental/Chaos/Public/ChaosSolversModule.h, строка 143 · prototype

```
ENUM_CLASS_FLAGS(ESolverFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1413806"></a>

## FChaosSolversModule::GetModule

Source/Runtime/Experimental/Chaos/Public/ChaosSolversModule.h, строка 149 · prototype

```
FChaosSolversModule * FChaosSolversModule::GetModule()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399131)

<a id="sym-1413807"></a>

## FChaosSolversModule::FChaosSolversModule

Source/Runtime/Experimental/Chaos/Public/ChaosSolversModule.h, строка 151 · prototype

```
FChaosSolversModule::FChaosSolversModule()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399132)

<a id="sym-1413808"></a>

## FChaosSolversModule::StartupModule

Source/Runtime/Experimental/Chaos/Public/ChaosSolversModule.h, строка 153 · prototype

```
void FChaosSolversModule::StartupModule()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399133)

<a id="sym-1413809"></a>

## FChaosSolversModule::ShutdownModule

Source/Runtime/Experimental/Chaos/Public/ChaosSolversModule.h, строка 154 · prototype

```
void FChaosSolversModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399134)

<a id="sym-1413810"></a>

## FChaosSolversModule::Initialize

Source/Runtime/Experimental/Chaos/Public/ChaosSolversModule.h, строка 156 · prototype

```
void FChaosSolversModule::Initialize()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399135)

<a id="sym-1413811"></a>

## FChaosSolversModule::Shutdown

Source/Runtime/Experimental/Chaos/Public/ChaosSolversModule.h, строка 157 · prototype

```
void FChaosSolversModule::Shutdown()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399136)

<a id="sym-1413812"></a>

## FChaosSolversModule::IsPersistentTaskEnabled

Source/Runtime/Experimental/Chaos/Public/ChaosSolversModule.h, строка 162 · prototype

```
bool FChaosSolversModule::IsPersistentTaskEnabled() const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399137)

Комментарий исходника

```
Queries for multithreaded configurations
```

<a id="sym-1413813"></a>

## FChaosSolversModule::IsPersistentTaskRunning

Source/Runtime/Experimental/Chaos/Public/ChaosSolversModule.h, строка 163 · prototype

```
bool FChaosSolversModule::IsPersistentTaskRunning() const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399138)

<a id="sym-1413814"></a>

## FChaosSolversModule::GetDedicatedTask

Source/Runtime/Experimental/Chaos/Public/ChaosSolversModule.h, строка 171 · prototype

```
Chaos::FPersistentPhysicsTask * FChaosSolversModule::GetDedicatedTask() const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399139)

Комментарий исходника

```
Gets the inner physics thread task if it has been spawned. Care must be taken when
using methods and members that the calling context can safely access those fields
as the task will be running on its own thread.
```

<a id="sym-1413815"></a>

## FChaosSolversModule::SyncTask

Source/Runtime/Experimental/Chaos/Public/ChaosSolversModule.h, строка 177 · prototype

```
void FChaosSolversModule::SyncTask(bool bForceBlockingSync=false)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399140)

Комментарий исходника

```
Called to request a sync between the game thread and the currently running physics task
@param bForceBlockingSync forces this
```

<a id="sym-1413816"></a>

## FChaosSolversModule::CreateSolver

Source/Runtime/Experimental/Chaos/Public/ChaosSolversModule.h, строка 191 · prototype

```
Chaos::FPBDRigidsSolver * FChaosSolversModule::CreateSolver(UObject * InOwner,Chaos::FReal InAsyncDt,Chaos::EThreadingMode ThreadingMode=Chaos::EThreadingMode::SingleThread,const FName & DebugName=NAME_None)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399141)

Комментарий исходника

```
Create a new solver state storage object to contain a solver and proxy storage object. Intended
to be used by the physics scene to create a common storage object that can be passed to a dedicated
thread when it is enabled without having to link Engine from Chaos.

Should be called from the game thread to create a new solver. After creation, non-standalone solvers
are dispatched to the physics thread automatically if it is available

@param InOwner Ptr to some owning UObject. The module doesn't use this but allows calling code to organize solver ownership
@param ThreadingMode The desired threading mode the solver will use
@param bStandalone Whether the solver is standalone (not sent to physics thread - updating left to caller)
```

<a id="sym-1413817"></a>

## FChaosSolversModule::MigrateSolver

Source/Runtime/Experimental/Chaos/Public/ChaosSolversModule.h, строка 193 · prototype

```
void FChaosSolversModule::MigrateSolver(Chaos::FPhysicsSolverBase * InSolver,const UObject * InNewOwner)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399142)

<a id="sym-1413818"></a>

## FChaosSolversModule::SetSolverActorClass

Source/Runtime/Experimental/Chaos/Public/ChaosSolversModule.h, строка 198 · function

```
void FChaosSolversModule::SetSolverActorClass(UClass * InActorClass,UClass * InActorRequiredBaseClass)
```

AST · строки 198–203

```
200 Записывает в SolverActorClass значение InActorClass
201 Записывает в SolverActorRequiredBaseClass значение InActorRequiredBaseClass
202 Вызывает check(IsValidSolverActorClass(SolverActorClass))
```

<a id="sym-1413819"></a>

## FChaosSolversModule::GetSolverActorClass

Source/Runtime/Experimental/Chaos/Public/ChaosSolversModule.h, строка 205 · prototype

```
UClass * FChaosSolversModule::GetSolverActorClass() const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399143)

<a id="sym-1413820"></a>

## FChaosSolversModule::IsValidSolverActorClass

Source/Runtime/Experimental/Chaos/Public/ChaosSolversModule.h, строка 207 · prototype

```
bool FChaosSolversModule::IsValidSolverActorClass(UClass * Class) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399144)

<a id="sym-1413821"></a>

## FChaosSolversModule::DestroySolver

Source/Runtime/Experimental/Chaos/Public/ChaosSolversModule.h, строка 214 · prototype

```
void FChaosSolversModule::DestroySolver(Chaos::FPhysicsSolverBase * InState)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399145)

Комментарий исходника

```
Shuts down and destroys a solver state

Should be called on whichever thread currently owns the solver state
```

<a id="sym-1413822"></a>

## FChaosSolversModule::GetAllSolvers

Source/Runtime/Experimental/Chaos/Public/ChaosSolversModule.h, строка 217 · prototype

```
const TArray<Chaos::FPhysicsSolverBase * > & FChaosSolversModule::GetAllSolvers() const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399146)

Комментарий исходника

```
Retrieve the list of all extant solvers. This contains all owned, unowned and standalone solvers
```

<a id="sym-1413823"></a>

## FChaosSolversModule::GetSolvers

Source/Runtime/Experimental/Chaos/Public/ChaosSolversModule.h, строка 223 · prototype

```
TArray<const Chaos::FPhysicsSolverBase * > FChaosSolversModule::GetSolvers(const UObject * InOwner) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399147)

Комментарий исходника

```
Read access to the current solver-state objects, be aware which thread owns this data when
attempting to use this. Physics thread will query when spinning up to get current world state
```

<a id="sym-1413824"></a>

## FChaosSolversModule::GetSolvers

Source/Runtime/Experimental/Chaos/Public/ChaosSolversModule.h, строка 224 · prototype

```
void FChaosSolversModule::GetSolvers(const UObject * InOwner,TArray<const Chaos::FPhysicsSolverBase * > & OutSolvers) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399149)

<a id="sym-1413825"></a>

## FChaosSolversModule::GetSolversMutable

Source/Runtime/Experimental/Chaos/Public/ChaosSolversModule.h, строка 227 · prototype

```
TArray<Chaos::FPhysicsSolverBase * > FChaosSolversModule::GetSolversMutable(const UObject * InOwner)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399148)

Комментарий исходника

```
Non-const access to the solver array is private - only the module should ever modify the storage lists
```

<a id="sym-1413826"></a>

## FChaosSolversModule::GetSolversMutable

Source/Runtime/Experimental/Chaos/Public/ChaosSolversModule.h, строка 228 · prototype

```
void FChaosSolversModule::GetSolversMutable(const UObject * InOwner,TArray<Chaos::FPhysicsSolverBase * > & OutSolvers)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399150)

<a id="sym-1413827"></a>

## FChaosSolversModule::DumpHierarchyStats

Source/Runtime/Experimental/Chaos/Public/ChaosSolversModule.h, строка 234 · prototype

```
void FChaosSolversModule::DumpHierarchyStats(int32 * OutOptMaxCellElements=nullptr)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399151)

Комментарий исходника

```
Outputs statistics for the solver hierarchies. Currently engine calls into this
from a console command on demand.
```

<a id="sym-1413828"></a>

## FChaosSolversModule::PauseSolvers

Source/Runtime/Experimental/Chaos/Public/ChaosSolversModule.h, строка 242 · prototype

```
void FChaosSolversModule::PauseSolvers()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399152)

Комментарий исходника

```
Pause solvers. Thread safe.
This is typically called from a playing editor to pause all solvers.
@note Game pause must use a different per solver mechanics.
```

<a id="sym-1413829"></a>

## FChaosSolversModule::ResumeSolvers

Source/Runtime/Experimental/Chaos/Public/ChaosSolversModule.h, строка 249 · prototype

```
void FChaosSolversModule::ResumeSolvers()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399153)

Комментарий исходника

```
Resume solvers. Thread safe.
This is typically called from a paused editor to resume all solvers.
@note Game resume must use a different per solver mechanics.
```

<a id="sym-1413830"></a>

## FChaosSolversModule::SingleStepSolvers

Source/Runtime/Experimental/Chaos/Public/ChaosSolversModule.h, строка 255 · prototype

```
void FChaosSolversModule::SingleStepSolvers()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399154)

Комментарий исходника

```
Single-step advance solvers. Thread safe.
This is typically called from a paused editor to single step all solvers.
```

<a id="sym-1413831"></a>

## FChaosSolversModule::ShouldStepSolver

Source/Runtime/Experimental/Chaos/Public/ChaosSolversModule.h, строка 260 · prototype

```
bool FChaosSolversModule::ShouldStepSolver(int32 & InOutSingleStepCounter) const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399155)

Комментарий исходника

```
Query whether a particular solver should advance and update its single-step counter. Thread safe.
```

<a id="sym-1413832"></a>

## FChaosSolversModule::RegisterSolverActorClassProvider

Source/Runtime/Experimental/Chaos/Public/ChaosSolversModule.h, строка 263 · function

```
void FChaosSolversModule::RegisterSolverActorClassProvider(IChaosSolverActorClassProvider * Provider)
```

Выполняет присваивание SolverActorClassProvider из Provider. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 263–266

```
265 Записывает в SolverActorClassProvider значение Provider
```

<a id="sym-1413833"></a>

## FChaosSolversModule::GetSettingsProvider

Source/Runtime/Experimental/Chaos/Public/ChaosSolversModule.h, строка 270 · prototype

```
const IChaosSettingsProvider & FChaosSolversModule::GetSettingsProvider() const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399174)

Комментарий исходника

```
Safe method for always getting a settings provider (from the external caller or an internal default)
```

<a id="sym-1413834"></a>

## FChaosSolversModule::SetSettingsProvider

Source/Runtime/Experimental/Chaos/Public/ChaosSolversModule.h, строка 271 · function

```
void FChaosSolversModule::SetSettingsProvider(IChaosSettingsProvider * InProvider)
```

Выполняет присваивание SettingsProvider из InProvider. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 271–274

```
273 Записывает в SettingsProvider значение InProvider
```

<a id="sym-1413835"></a>

## FChaosSolversModule::LockSolvers

Source/Runtime/Experimental/Chaos/Public/ChaosSolversModule.h, строка 276 · function

```
void FChaosSolversModule::LockSolvers()
```

Передаёт управление SolverLock.Lock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 276–276

```
276 Вызывает SolverLock.Lock()
```

<a id="sym-1413836"></a>

## FChaosSolversModule::UnlockSolvers

Source/Runtime/Experimental/Chaos/Public/ChaosSolversModule.h, строка 277 · function

```
void FChaosSolversModule::UnlockSolvers()
```

Передаёт управление SolverLock.Unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 277–277

```
277 Вызывает SolverLock.Unlock()
```

<a id="sym-1413837"></a>

## FChaosSolversModule::OnUpdateMaterial

Source/Runtime/Experimental/Chaos/Public/ChaosSolversModule.h, строка 280 · prototype

```
void FChaosSolversModule::OnUpdateMaterial(Chaos::FMaterialHandle InHandle)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399156)

Комментарий исходника

```
Events that the material manager will emit for us to update our threaded data
```

<a id="sym-1413838"></a>

## FChaosSolversModule::OnCreateMaterial

Source/Runtime/Experimental/Chaos/Public/ChaosSolversModule.h, строка 281 · prototype

```
void FChaosSolversModule::OnCreateMaterial(Chaos::FMaterialHandle InHandle)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399159)

<a id="sym-1413839"></a>

## FChaosSolversModule::OnDestroyMaterial

Source/Runtime/Experimental/Chaos/Public/ChaosSolversModule.h, строка 282 · prototype

```
void FChaosSolversModule::OnDestroyMaterial(Chaos::FMaterialHandle InHandle)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399162)

<a id="sym-1413840"></a>

## FChaosSolversModule::OnUpdateMaterialMask

Source/Runtime/Experimental/Chaos/Public/ChaosSolversModule.h, строка 284 · prototype

```
void FChaosSolversModule::OnUpdateMaterialMask(Chaos::FMaterialMaskHandle InHandle)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399165)

<a id="sym-1413841"></a>

## FChaosSolversModule::OnCreateMaterialMask

Source/Runtime/Experimental/Chaos/Public/ChaosSolversModule.h, строка 285 · prototype

```
void FChaosSolversModule::OnCreateMaterialMask(Chaos::FMaterialMaskHandle InHandle)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399168)

<a id="sym-1413842"></a>

## FChaosSolversModule::OnDestroyMaterialMask

Source/Runtime/Experimental/Chaos/Public/ChaosSolversModule.h, строка 286 · prototype

```
void FChaosSolversModule::OnDestroyMaterialMask(Chaos::FMaterialMaskHandle InHandle)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399171)

<a id="sym-1413843"></a>

## FChaosSolversModule::GetSolverUpdatePrerequisites

Source/Runtime/Experimental/Chaos/Public/ChaosSolversModule.h, строка 289 · prototype

```
void FChaosSolversModule::GetSolverUpdatePrerequisites(FGraphEventArray & InPrerequisiteContainer)
```

Комментарий исходника

```
Gets a list of pending prerequisites required before proceeding with a solver update
```

<a id="sym-1413844"></a>

## FChaosScopeSolverLock::FChaosScopeSolverLock

Source/Runtime/Experimental/Chaos/Public/ChaosSolversModule.h, строка 358 · function

```
FChaosScopeSolverLock::FChaosScopeSolverLock()
```

AST · строки 358–361

```
360 Вызывает FChaosSolversModule::GetModule()->LockSolvers()
```

<a id="sym-1413845"></a>

## FChaosScopeSolverLock::~FChaosScopeSolverLock

Source/Runtime/Experimental/Chaos/Public/ChaosSolversModule.h, строка 363 · function

```
FChaosScopeSolverLock::~FChaosScopeSolverLock()
```

AST · строки 363–366

```
365 Вызывает FChaosSolversModule::GetModule()->UnlockSolvers()
```

<a id="sym-1413846"></a>

## FChaosVDContext::SetDataChannel

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDContextProvider.h, строка 40 · function

```
void FChaosVDContext::SetDataChannel(const TWeakPtr<Chaos::VisualDebugger::FChaosVDOptionalDataChannel> & NewDataChannel)
```

Выполняет присваивание CurrentDataChannel из NewDataChannel. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 40–43

```
42 Записывает в CurrentDataChannel значение NewDataChannel
```

<a id="sym-1413847"></a>

## FChaosVDContext::IsDataChannelEnabled

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDContextProvider.h, строка 45 · function

```
bool FChaosVDContext::IsDataChannelEnabled() const
```

AST · строки 45–55

```
47 Если (TSharedPtr<Chaos::VisualDebugger::FChaosVDOptionalDataChannel> LockedCurrentDataChannel = CurrentDataChannel.Pin())
49   Возвращает LockedCurrentDataChannel->IsChannelEnabled()
51 Иначе
53   Возвращает false
```

<a id="sym-1413848"></a>

## FChaosVDThreadContext::GetCurrentContext

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDContextProvider.h, строка 73 · prototype

```
bool FChaosVDThreadContext::GetCurrentContext(FChaosVDContext & OutContext)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399281)

Комментарий исходника

```
Copies the Current CVD context data into the provided struct
@return true if the copy was successful
```

<a id="sym-1413849"></a>

## FChaosVDThreadContext::GetCurrentContext

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDContextProvider.h, строка 80 · prototype

```
const FChaosVDContext * FChaosVDThreadContext::GetCurrentContext(EChaosVDContextType Type)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399282)

Комментарий исходника

```
Gets the current CVD context data -
Don't use of a function that will recursively push new context data as it might invalidate the pointer
@param Type type of the context we want to get
@return Ptr to the Current CVD context data if it matches the provided type
```

<a id="sym-1413850"></a>

## FChaosVDThreadContext::GetCurrentContext

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDContextProvider.h, строка 86 · prototype

```
const FChaosVDContext * FChaosVDThreadContext::GetCurrentContext()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399283)

Комментарий исходника

```
Gets the current CVD context data -
Don't use of a function that will recursively push new context data as it might invalidate the pointer
@return Ptr to the Current CVD context data
```

<a id="sym-1413851"></a>

## FChaosVDThreadContext::PushContext

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDContextProvider.h, строка 89 · prototype

```
void FChaosVDThreadContext::PushContext(const FChaosVDContext & InContext)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399284)

Комментарий исходника

```
Pushed a new CVD Context data to the local cvd context stack
```

<a id="sym-1413852"></a>

## FChaosVDThreadContext::PopContext

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDContextProvider.h, строка 92 · prototype

```
void FChaosVDThreadContext::PopContext()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399285)

Комментарий исходника

```
Removes the CVD Context data at the top of the local cvd context stack
```

<a id="sym-1413853"></a>

## FChaosVDThreadContext::GetTLSDataBufferRef

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDContextProvider.h, строка 97 · prototype

```
TArray<uint8> & FChaosVDThreadContext::GetTLSDataBufferRef()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399286)

<a id="sym-1413854"></a>

## Chaos::VisualDebugger::Utils::IsContextEnabledAndValid

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDContextProvider.h, строка 109 · function

```
bool Chaos::VisualDebugger::Utils::IsContextEnabledAndValid(const FChaosVDContext * Context)
```

AST · строки 109–117

```
111 Если (!ensure(Context))
113   Возвращает false
116 Возвращает Context->IsDataChannelEnabled()
```

<a id="sym-1413855"></a>

## FChaosVDScopeContext::FChaosVDScopeContext

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDContextProvider.h, строка 125 · function

```
FChaosVDScopeContext::FChaosVDScopeContext(const FChaosVDContext & InCVDContext)
```

AST · строки 125–128

```
127 Вызывает FChaosVDThreadContext::Get().PushContext(InCVDContext)
```

<a id="sym-1413856"></a>

## FChaosVDScopeContext::~FChaosVDScopeContext

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDContextProvider.h, строка 130 · function

```
FChaosVDScopeContext::~FChaosVDScopeContext()
```

AST · строки 130–133

```
132 Вызывает FChaosVDThreadContext::Get().PopContext()
```

<a id="sym-1413857"></a>

## FChaosCVDScopedDataChannelOverride::FChaosCVDScopedDataChannelOverride

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDContextProvider.h, строка 138 · function

```
FChaosCVDScopedDataChannelOverride::FChaosCVDScopedDataChannelOverride(const TWeakPtr<Chaos::VisualDebugger::FChaosVDOptionalDataChannel> & NewDataChannel)
```

AST · строки 138–147

```
140 Если (const FChaosVDContext* CVDContextData = FChaosVDThreadContext::Get().GetCurrentContext())
142   Объявляет — FChaosVDContext NewContext = *CVDContextData;
143   Вызывает NewContext.SetDataChannel(NewDataChannel)
145   Вызывает FChaosVDThreadContext::Get().PushContext(MoveTemp(NewContext))
```

<a id="sym-1413858"></a>

## FChaosCVDScopedDataChannelOverride::~FChaosCVDScopedDataChannelOverride

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDContextProvider.h, строка 149 · function

```
FChaosCVDScopedDataChannelOverride::~FChaosCVDScopedDataChannelOverride()
```

AST · строки 149–152

```
151 Вызывает FChaosVDThreadContext::Get().PopContext()
```

<a id="sym-1413859"></a>

## FChaosVDScopedTLSBufferAccessor::FChaosVDScopedTLSBufferAccessor

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDContextProvider.h, строка 160 · function

```
FChaosVDScopedTLSBufferAccessor::FChaosVDScopedTLSBufferAccessor()
```

AST · строки 160–170

```
160 Инициализирует — : BufferRef(FChaosVDThreadContext::Get().GetTLSDataBufferRef())
162 Операция — FChaosVDThreadContext::Get().BufferAccessCounter++
168 Объявляет — constexpr uint32 MaxTraceChunkSize = TNumericLimits<uint16>::Max();
169 Вызывает BufferRef.Reserve(MaxTraceChunkSize)
```

<a id="sym-1413860"></a>

## FChaosVDScopedTLSBufferAccessor::~FChaosVDScopedTLSBufferAccessor

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDContextProvider.h, строка 172 · function

```
FChaosVDScopedTLSBufferAccessor::~FChaosVDScopedTLSBufferAccessor()
```

AST · строки 172–179

```
175 Объявляет — constexpr uint32 MaxTraceChunkSize = TNumericLimits<uint16>::Max();
176 Вызывает BufferRef.Reset(MaxTraceChunkSize)
178 Операция — FChaosVDThreadContext::Get().BufferAccessCounter--
```

<a id="sym-1413861"></a>

## FChaosVDContextWrapper::FChaosVDContextWrapper

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDContextProvider.h, строка 228 · function

```
FChaosVDContextWrapper::FChaosVDContextWrapper()
```

AST · строки 228–230

```
229 Пустое тело функции.
```

<a id="sym-1413862"></a>

## FChaosVDContextWrapper::FChaosVDContextWrapper

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDContextProvider.h, строка 233 · function

```
FChaosVDContextWrapper::FChaosVDContextWrapper(const FChaosVDContext & InContext)
```

AST · строки 233–236

```
234 Инициализирует — : Context(InContext)
235 Пустое тело функции.
```

<a id="sym-1413863"></a>

## Chaos::VisualDebugger::Utils::TransformStaticArray

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDDataWrapperUtils.h, строка 49 · function

```
void Chaos::VisualDebugger::Utils::TransformStaticArray(const InType (& In)[Size],OutType (& Out)[Size],TransformT Trans)
```

AST · строки 49–55

```
51 Цикл — for (int32 Index = 0; Index < Size; Index++)
53   Записывает в Out[Index] значение Invoke(Trans, In[Index])
```

<a id="sym-1413864"></a>

## Chaos::VisualDebugger::Utils::CopyStaticArray

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDDataWrapperUtils.h, строка 58 · function

```
void Chaos::VisualDebugger::Utils::CopyStaticArray(const InType (& In)[Size],OutType (& Out)[Size])
```

AST · строки 58–61

```
60 Вызывает FMemory::Memcpy(Out, In, Size * sizeof(InType))
```

<a id="sym-1413865"></a>

## Chaos::VisualDebugger::Utils::ConvertToFTransform

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDDataWrapperUtils.h, строка 63 · function

```
FTransform Chaos::VisualDebugger::Utils::ConvertToFTransform(const FRigidTransform3 & InChaosTransform)
```

AST · строки 63–66

```
65 Возвращает InChaosTransform
```

<a id="sym-1413866"></a>

## FChaosVDDataWrapperUtils::CopyManifoldPointsToDataWrapper

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDDataWrapperUtils.h, строка 81 · prototype

```
void FChaosVDDataWrapperUtils::CopyManifoldPointsToDataWrapper(const Chaos::FManifoldPoint & InCopyFrom,FChaosVDManifoldPoint & OutCopyTo)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399291)

Комментарий исходника

```
Takes a FManifoldPoint and copies the relevant data to the CVD counterpart
```

<a id="sym-1413867"></a>

## FChaosVDDataWrapperUtils::CopyManifoldPointResultsToDataWrapper

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDDataWrapperUtils.h, строка 84 · prototype

```
void FChaosVDDataWrapperUtils::CopyManifoldPointResultsToDataWrapper(const Chaos::FManifoldPointResult & InCopyFrom,FChaosVDManifoldPoint & OutCopyTo)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399292)

Комментарий исходника

```
Takes a FManifoldPointResult and copies the relevant data to the CVD counterpart
```

<a id="sym-1413868"></a>

## FChaosVDDataWrapperUtils::CopyCollisionMaterialToDataWrapper

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDDataWrapperUtils.h, строка 87 · prototype

```
void FChaosVDDataWrapperUtils::CopyCollisionMaterialToDataWrapper(const Chaos::FPBDCollisionConstraintMaterial & InCopyFrom,FChaosVDCollisionMaterial & OutCopyTo)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399293)

Комментарий исходника

```
Takes a FPBDCollisionConstraintMaterial and copies the relevant data to the CVD counterpart
```

<a id="sym-1413869"></a>

## FChaosVDDataWrapperUtils::BuildParticleDataWrapperFromParticle

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDDataWrapperUtils.h, строка 90 · prototype

```
UE_INTERNAL FChaosVDParticleDataWrapper FChaosVDDataWrapperUtils::BuildParticleDataWrapperFromParticle(const Chaos::FGeometryParticleHandle * ParticleHandlePtr)
```

Комментарий исходника

```
Creates and populates a FChaosVDParticleDataWrapper with the data of the provided FGeometryParticleHandle
```

<a id="sym-1413870"></a>

## FChaosVDDataWrapperUtils::BuildParticleDataWrapperFromGTParticle

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDDataWrapperUtils.h, строка 91 · prototype

```
UE_INTERNAL FChaosVDParticleDataWrapper FChaosVDDataWrapperUtils::BuildParticleDataWrapperFromGTParticle(const Chaos::FGeometryParticle * GTParticle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1413871"></a>

## FChaosVDDataWrapperUtils::BuildConstraintDataWrapperFromConstraint

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDDataWrapperUtils.h, строка 95 · prototype

```
FChaosVDConstraint FChaosVDDataWrapperUtils::BuildConstraintDataWrapperFromConstraint(const Chaos::FPBDCollisionConstraint & InConstraint)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399296)

Комментарий исходника

```
Creates and populates a FChaosVDConstraint with the data of the provided FPBDCollisionConstraint
```

<a id="sym-1413872"></a>

## FChaosVDDataWrapperUtils::BuildMidPhaseDataWrapperFromMidPhase

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDDataWrapperUtils.h, строка 98 · prototype

```
FChaosVDParticlePairMidPhase FChaosVDDataWrapperUtils::BuildMidPhaseDataWrapperFromMidPhase(const Chaos::FParticlePairMidPhase & InMidPhase)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399297)

Комментарий исходника

```
Creates and populates a FChaosVDParticlePairMidPhase with the data of the provided FParticlePairMidPhase
```

<a id="sym-1413873"></a>

## FChaosVDDataWrapperUtils::CopyJointConstraintSettingsToWrapper

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDDataWrapperUtils.h, строка 99 · prototype

```
void FChaosVDDataWrapperUtils::CopyJointConstraintSettingsToWrapper(const Chaos::FPBDJointSettings & InSettings,FChaosVDJointSettingsDataWrapper & InOutWrappedJointSettingsData)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399299)

<a id="sym-1413874"></a>

## FChaosVDDataWrapperUtils::BuildJointDataWrapper

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDDataWrapperUtils.h, строка 103 · prototype

```
UE_INTERNAL FChaosVDJointConstraint FChaosVDDataWrapperUtils::BuildJointDataWrapper(const Chaos::FPBDJointConstraintHandle * ConstaintHanlde)
```

Комментарий исходника

```
Creates and populates a FChaosVDJointConstraint with the data of the provided FPBDJointConstraintHandle
```

<a id="sym-1413875"></a>

## FChaosVDDataWrapperUtils::BuildGTJointDataWrapper

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDDataWrapperUtils.h, строка 104 · prototype

```
UE_INTERNAL FChaosVDJointConstraint FChaosVDDataWrapperUtils::BuildGTJointDataWrapper(Chaos::FJointConstraint * GTConstraintPtr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1413876"></a>

## FChaosVDDataWrapperUtils::ApplyJointDataWrapperToHandle

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDDataWrapperUtils.h, строка 106 · prototype

```
UE_INTERNAL void FChaosVDDataWrapperUtils::ApplyJointDataWrapperToHandle(Chaos::FPBDJointConstraintHandle * ConstaintHanlde,const FChaosVDJointConstraint & WrappedJointData)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 304](symbols-1399.md#sym-1398416)

<a id="sym-1413877"></a>

## FChaosVDDataWrapperUtils::ApplyJointDataWrapperGTConstraint

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDDataWrapperUtils.h, строка 107 · prototype

```
UE_INTERNAL void FChaosVDDataWrapperUtils::ApplyJointDataWrapperGTConstraint(Chaos::FJointConstraint * ConstraintPtr,const FChaosVDJointConstraint & InWrappedJointData)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 309](symbols-1399.md#sym-1398417)

<a id="sym-1413878"></a>

## FChaosVDDataWrapperUtils::BuildCharacterGroundConstraintDataWrapper

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDDataWrapperUtils.h, строка 110 · prototype

```
UE_INTERNAL FChaosVDCharacterGroundConstraint FChaosVDDataWrapperUtils::BuildCharacterGroundConstraintDataWrapper(const Chaos::FCharacterGroundConstraintHandle * ConstaintHanlde)
```

Комментарий исходника

```
Creates and populates a FChaosVDChartacterGroundConstraint with the data of the provided FCharacterGroundConstraintHandle
```

<a id="sym-1413879"></a>

## FChaosVDDataWrapperUtils::CopyJointSettingsFromWrapper

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDDataWrapperUtils.h, строка 113 · prototype

```
void FChaosVDDataWrapperUtils::CopyJointSettingsFromWrapper(const FChaosVDJointSettingsDataWrapper & InWrappedJointSettingsData,Chaos::FPBDJointSettings & NewSettings)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399302)

<a id="sym-1413880"></a>

## FChaosVDDataWrapperUtils::ConvertToFVector

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDDataWrapperUtils.h, строка 116 · function

```
FVector FChaosVDDataWrapperUtils::ConvertToFVector(const Chaos::FVec3f & VectorRef)
```

Возвращает результат FVector с аргументами VectorRef. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–116

```
116 Возвращает FVector(VectorRef)
```

<a id="sym-1413881"></a>

## FChaosVDDataWrapperUtils::CopyShapeDataToWrapper

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDDataWrapperUtils.h, строка 118 · prototype

```
void FChaosVDDataWrapperUtils::CopyShapeDataToWrapper(const Chaos::FShapeInstancePtr & ShapeDataPtr,FChaosVDShapeCollisionData & OutCopyTo)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399306)

<a id="sym-1413882"></a>

## FChaosVDDataWrapperUtils::BuildDataWrapperFromAABBStructure

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDDataWrapperUtils.h, строка 121 · prototype

```
void FChaosVDDataWrapperUtils::BuildDataWrapperFromAABBStructure(const Chaos::TAABBTree<Chaos::FAccelerationStructureHandle,LeafType> & AABBTree,FChaosVDAABBTreeDataWrapper & OutAABBTreeWrapper)
```

[Разбор связанной реализации](symbols-1414.md#sym-1413887)

<a id="sym-1413883"></a>

## FChaosVDDataWrapperUtils::ConvertToFBox

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDDataWrapperUtils.h, строка 124 · function

```
FBox FChaosVDDataWrapperUtils::ConvertToFBox(const Chaos::TAABB<Chaos::FReal,3> & Bounds)
```

AST · строки 124–128

```
126 Объявляет — FBox ConvertedBox(Bounds.Min(), Bounds.Max());
127 Возвращает ConvertedBox
```

<a id="sym-1413884"></a>

## FChaosVDDataWrapperUtils::BuildDataWrapperFromAABBStructure

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDDataWrapperUtils.h, строка 130 · prototype

```
void FChaosVDDataWrapperUtils::BuildDataWrapperFromAABBStructure(const Chaos::ISpatialAccelerationCollection<Chaos::FAccelerationStructureHandle,Chaos::FReal,3> *,int32 OwnerSolverID,TArray<FChaosVDAABBTreeDataWrapper> & OutAABBTrees)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399307)

<a id="sym-1413885"></a>

## FChaosVDDataWrapperUtils::AddTreeLeaves

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDDataWrapperUtils.h, строка 132 · prototype

```
void FChaosVDDataWrapperUtils::AddTreeLeaves(const TConstArrayView<Chaos::TAABBTreeLeafArray<Chaos::FAccelerationStructureHandle>> & LeavesContainer,FChaosVDAABBTreeDataWrapper & InOutAABBTreeWrapper)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399308)

<a id="sym-1413886"></a>

## FChaosVDDataWrapperUtils::AddTreeLeaves

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDDataWrapperUtils.h, строка 133 · prototype

```
void FChaosVDDataWrapperUtils::AddTreeLeaves(const TConstArrayView<Chaos::TBoundingVolume<Chaos::FAccelerationStructureHandle>> & LeavesContainer,FChaosVDAABBTreeDataWrapper & InOutAABBTreeWrapper)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399309)

<a id="sym-1413887"></a>

## FChaosVDDataWrapperUtils::BuildDataWrapperFromAABBStructure

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDDataWrapperUtils.h, строка 139 · function

```
void FChaosVDDataWrapperUtils::BuildDataWrapperFromAABBStructure(const Chaos::TAABBTree<Chaos::FAccelerationStructureHandle,LeafType> & AABBTree,FChaosVDAABBTreeDataWrapper & OutAABBTreeWrapper)
```

AST · строки 139–173

```
141 Объявляет — using namespace Chaos;
143 Записывает в OutAABBTreeWrapper.MaxTreeDepth значение AABBTree.MaxTreeDepth
144 Записывает в OutAABBTreeWrapper.MaxChildrenInLeaf значение AABBTree.MaxTreeDepth
145 Записывает в OutAABBTreeWrapper.MaxPayloadBounds значение AABBTree.MaxPayloadBounds
146 Записывает в OutAABBTreeWrapper.RootNodeIndex значение AABBTree.RootNode
147 Записывает в OutAABBTreeWrapper.bDynamicTree значение AABBTree.bDynamicTree
149 Объявляет — const int32 NodesToCopyNum = AABBTree.Nodes.Num();
150 Вызывает OutAABBTreeWrapper.Nodes.Reserve(NodesToCopyNum)
151 Записывает в OutAABBTreeWrapper.NodesNum значение NodesToCopyNum
153 Записывает в OutAABBTreeWrapper.Type значение static_cast<EChaosVDAccelerationStructureType>(AABBTree.StaticType)
155 Перебор — for (const typename TAABBTree<FAccelerationStructureHandle, LeafType>::FNode& Node : AABBTree.Nodes)
157   Объявляет — FChaosVDAABBTreeNodeDataWrapper CVDNode;
158   Записывает в CVDNode.bLeaf значение Node.bLeaf
159   Записывает в CVDNode.bDirtyNode значение Node.bDirtyNode
161   Вызывает VisualDebugger::Utils::TransformStaticArray(Node.ChildrenBounds, CVDNode.ChildrenBounds, &FChaosVDDataWrapperUtils::ConvertToFBox)
162   Вызывает VisualDebugger::Utils::CopyStaticArray(Node.ChildrenNodes, CVDNode.ChildrenNodes)
164   Записывает в CVDNode.ParentNode значение Node.ParentNode
165   Вызывает CVDNode.MarkAsValid()
167   Вызывает OutAABBTreeWrapper.Nodes.Emplace(CVDNode)
170 Вызывает AddTreeLeaves(MakeArrayView(AABBTree.Leaves.GetData(), AABBTree.Leaves.Num()), OutAABBTreeWrapper)
172 Вызывает OutAABBTreeWrapper.MarkAsValid()
```

<a id="sym-1413888"></a>

## Chaos::VisualDebugger::FChaosVDArchiveHeader::FChaosVDArchiveHeader

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDMemWriterReader.h, строка 22 · function

```
Chaos::VisualDebugger::FChaosVDArchiveHeader::FChaosVDArchiveHeader()
```

AST · строки 22–24

```
23 Пустое тело функции.
```

<a id="sym-1413889"></a>

## Chaos::VisualDebugger::FChaosVDArchiveHeader::Serialize

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDMemWriterReader.h, строка 33 · prototype

```
bool Chaos::VisualDebugger::FChaosVDArchiveHeader::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399311)

Комментарий исходника

```
Serialization function, returns false if the archive ends up in an error state
```

<a id="sym-1413890"></a>

## Chaos::VisualDebugger::FChaosVDArchiveHeader::Current

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDMemWriterReader.h, строка 36 · prototype

```
FChaosVDArchiveHeader Chaos::VisualDebugger::FChaosVDArchiveHeader::Current()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399312)

Комментарий исходника

```
Returns a header that matches current version
```

<a id="sym-1413891"></a>

## Chaos::VisualDebugger::NameTableFNameSerializer

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDMemWriterReader.h, строка 39 · function

```
void Chaos::VisualDebugger::NameTableFNameSerializer(FArchive & Ar,FName & Name,const TSharedRef<FChaosVDSerializableNameTable> & InNameTable)
```

AST · строки 39–54

```
42 Если (Ar.IsLoading())
44   Объявляет — uint64 NameID = 0;
45   Операция — Ar << NameID
47   Записывает в Name значение InNameTable->GetNameFromTable(NameID)
49 Иначе
51   Объявляет — uint64 NameID = InNameTable->AddNameToTable(Name);
52   Операция — Ar << NameID
```

<a id="sym-1413892"></a>

## Chaos::VisualDebugger::FChaosVDMemoryWriter::FChaosVDMemoryWriter

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDMemWriterReader.h, строка 60 · function

```
Chaos::VisualDebugger::FChaosVDMemoryWriter::FChaosVDMemoryWriter(TArray<uint8> & InBytes,const TSharedRef<FChaosVDSerializableNameTable> & InNameTableInstance)
```

AST · строки 60–63

```
61 Инициализирует — : FMemoryWriter(InBytes), NameTableInstance(InNameTableInstance)
62 Пустое тело функции.
```

<a id="sym-1413893"></a>

## Chaos::VisualDebugger::FChaosVDMemoryWriter::operator <<

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDMemWriterReader.h, строка 65 · function

```
FArchive & Chaos::VisualDebugger::FChaosVDMemoryWriter::operator <<(FName & Name)
```

Границы Ctags · строки 65–69

```
67 Вызывает NameTableFNameSerializer(*this, Name, NameTableInstance)
68 Возвращает *this
```

<a id="sym-1413894"></a>

## Chaos::VisualDebugger::FChaosVDMemoryReader::FChaosVDMemoryReader

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDMemWriterReader.h, строка 78 · function

```
Chaos::VisualDebugger::FChaosVDMemoryReader::FChaosVDMemoryReader(const TArray<uint8> & InBytes,const TSharedRef<FChaosVDSerializableNameTable> & InNameTableInstance)
```

AST · строки 78–81

```
79 Инициализирует — : FMemoryReader(InBytes), NameTableInstance(InNameTableInstance)
80 Пустое тело функции.
```

<a id="sym-1413895"></a>

## Chaos::VisualDebugger::FChaosVDMemoryReader::operator <<

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDMemWriterReader.h, строка 83 · function

```
FArchive & Chaos::VisualDebugger::FChaosVDMemoryReader::operator <<(FName & Name)
```

Границы Ctags · строки 83–87

```
85 Вызывает NameTableFNameSerializer(*this, Name, NameTableInstance)
86 Возвращает *this
```

<a id="sym-1413896"></a>

## Chaos::VisualDebugger::FChaosVDSharedContextArchive::FChaosVDSharedContextArchive

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDMemWriterReader.h, строка 96 · function

```
Chaos::VisualDebugger::FChaosVDSharedContextArchive::FChaosVDSharedContextArchive(FArchive & ArIn,const TSharedRef<FChaosArchiveContext> & InExternalSharedContext)
```

AST · строки 96–99

```
97 Инициализирует — : FChaosArchive(ArIn, InExternalSharedContext)
98 Пустое тело функции.
```

<a id="sym-1413897"></a>

## Chaos::VisualDebugger::FChaosVDOptionalDataChannel::FChaosVDOptionalDataChannel

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDOptionalDataChannel.h, строка 28 · function

```
Chaos::VisualDebugger::FChaosVDOptionalDataChannel::FChaosVDOptionalDataChannel(const TSharedRef<FName> & InChannelID,const TSharedRef<FText> & InDisplayName,EChaosVDDataChannelInitializationFlags InitializationFlags)
```

AST · строки 28–33

```
29 Инициализирует — : LocalizableChannelName(InDisplayName), ChannelId(InChannelID)
31 Записывает в bIsEnabled значение EnumHasAnyFlags(InitializationFlags, EChaosVDDataChannelInitializationFlags::StartEnabled)
32 Записывает в bCanChangeEnabledState значение EnumHasAnyFlags(InitializationFlags, EChaosVDDataChannelInitializationFlags::CanChangeEnabledState)
```

<a id="sym-1413898"></a>

## Chaos::VisualDebugger::FChaosVDOptionalDataChannel::~FChaosVDOptionalDataChannel

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDOptionalDataChannel.h, строка 35 · prototype

```
Chaos::VisualDebugger::FChaosVDOptionalDataChannel::~FChaosVDOptionalDataChannel()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399314)

<a id="sym-1413899"></a>

## Chaos::VisualDebugger::FChaosVDOptionalDataChannel::Initialize

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDOptionalDataChannel.h, строка 38 · prototype

```
void Chaos::VisualDebugger::FChaosVDOptionalDataChannel::Initialize()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399315)

Комментарий исходника

```
Registers itself with the optional channel data manager
```

<a id="sym-1413900"></a>

## Chaos::VisualDebugger::FChaosVDOptionalDataChannel::GetDisplayName

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDOptionalDataChannel.h, строка 41 · prototype

```
const FText & Chaos::VisualDebugger::FChaosVDOptionalDataChannel::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1400.md#sym-1399316)

Комментарий исходника

```
The localizable display name that will be used for this channel in UI elements
```

<a id="sym-1413901"></a>

## Chaos::VisualDebugger::FChaosVDOptionalDataChannel::GetId

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDOptionalDataChannel.h, строка 44 · function

```
FName Chaos::VisualDebugger::FChaosVDOptionalDataChannel::GetId() const
```

AST · строки 44–47

```
46 Возвращает *ChannelId
```

<a id="sym-1413902"></a>

## Chaos::VisualDebugger::FChaosVDOptionalDataChannel::IsChannelEnabled

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDOptionalDataChannel.h, строка 50 · function

```
bool Chaos::VisualDebugger::FChaosVDOptionalDataChannel::IsChannelEnabled() const
```

AST · строки 50–53

```
52 Возвращает bIsEnabled
```

<a id="sym-1413903"></a>

## Chaos::VisualDebugger::FChaosVDOptionalDataChannel::SetChannelEnabled

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDOptionalDataChannel.h, строка 56 · prototype

```
void Chaos::VisualDebugger::FChaosVDOptionalDataChannel::SetChannelEnabled(bool bNewEnabled)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399317)

Комментарий исходника

```
Enables or disabled this Data Channel
```

<a id="sym-1413904"></a>

## Chaos::VisualDebugger::FChaosVDOptionalDataChannel::CanChangeEnabledState

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDOptionalDataChannel.h, строка 59 · function

```
bool Chaos::VisualDebugger::FChaosVDOptionalDataChannel::CanChangeEnabledState() const
```

AST · строки 59–62

```
61 Возвращает bCanChangeEnabledState
```

<a id="sym-1413905"></a>

## Chaos::VisualDebugger::FChaosVDDataChannelsManager::Get

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDOptionalDataChannel.h, строка 76 · prototype

```
FChaosVDDataChannelsManager & Chaos::VisualDebugger::FChaosVDDataChannelsManager::Get()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399318)

<a id="sym-1413906"></a>

## Chaos::VisualDebugger::FChaosVDDataChannelsManager::EnumerateChannels

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDOptionalDataChannel.h, строка 83 · function

```
void Chaos::VisualDebugger::FChaosVDDataChannelsManager::EnumerateChannels(TCallback Callback)
```

AST · строки 83–95

```
85 Перебор — for (const TPair<FName, TWeakPtr<FChaosVDOptionalDataChannel>>& ChannelWithName : AvailableChannels)
87   Если (TSharedPtr<FChaosVDOptionalDataChannel> LockedChannel = ChannelWithName.Value.Pin())
89     Если (!Callback(LockedChannel))
91       Завершает вызов без значения
```

<a id="sym-1413907"></a>

## Chaos::VisualDebugger::FChaosVDDataChannelsManager::EnumerateDataChannels

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDOptionalDataChannel.h, строка 100 · function

```
void Chaos::VisualDebugger::FChaosVDDataChannelsManager::EnumerateDataChannels(TFunction<bool (const TWeakPtr<FChaosVDOptionalDataChannel> &)> Callback)
```

AST · строки 100–109

```
102 Перебор — for (const TPair<FName, TWeakPtr<FChaosVDOptionalDataChannel>>& ChannelWithName : AvailableChannels)
104   Если (!Callback(ChannelWithName.Value))
106     Завершает вызов без значения
```

<a id="sym-1413908"></a>

## Chaos::VisualDebugger::FChaosVDDataChannelsManager::GetChannelById

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDOptionalDataChannel.h, строка 112 · function

```
TWeakPtr<FChaosVDOptionalDataChannel> Chaos::VisualDebugger::FChaosVDDataChannelsManager::GetChannelById(FName ChannelId)
```

AST · строки 112–120

```
114 Если (TWeakPtr<FChaosVDOptionalDataChannel>* ChannelFound = AvailableChannels.Find(ChannelId))
116   Возвращает *ChannelFound
119 Возвращает nullptr
```

<a id="sym-1413909"></a>

## Chaos::VisualDebugger::FChaosVDDataChannelsManager::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDOptionalDataChannel.h, строка 124 · prototype

```
Chaos::VisualDebugger::FChaosVDDataChannelsManager::DECLARE_MULTICAST_DELEGATE_OneParam(FChannelStateChangedDelegate,TWeakPtr<FChaosVDOptionalDataChannel> DataChannelChanged)
```

Явное объявление · строки 124–124

```
Объявляет многоадресный делегат. Аргументы объявления — (FChannelStateChangedDelegate,TWeakPtr<FChaosVDOptionalDataChannel> DataChannelChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1413910"></a>

## Chaos::VisualDebugger::FChaosVDDataChannelsManager::OnChannelStateChanged

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDOptionalDataChannel.h, строка 128 · function

```
FChannelStateChangedDelegate & Chaos::VisualDebugger::FChaosVDDataChannelsManager::OnChannelStateChanged()
```

Границы Ctags · строки 128–131

```
130 Возвращает ChannelStateChangedDelegate
```

<a id="sym-1413911"></a>

## Chaos::VisualDebugger::FChaosVDDataChannelsManager::RegisterChannel

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDOptionalDataChannel.h, строка 135 · function

```
void Chaos::VisualDebugger::FChaosVDDataChannelsManager::RegisterChannel(const TWeakPtr<FChaosVDOptionalDataChannel> & NewChannel)
```

AST · строки 135–141

```
137 Если (TSharedPtr<FChaosVDOptionalDataChannel> LockedNewChannel = NewChannel.Pin())
139   Вызывает AvailableChannels.Add(LockedNewChannel->GetId(), NewChannel)
```

<a id="sym-1413912"></a>

## Chaos::VisualDebugger::FChaosVDDataChannelsManager::UnregisterChannel

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDOptionalDataChannel.h, строка 144 · function

```
void Chaos::VisualDebugger::FChaosVDDataChannelsManager::UnregisterChannel(FName ChannelId)
```

Передаёт управление AvailableChannels.Remove с аргументами ChannelId. Сам вызов записан как отдельная инструкция.

AST · строки 144–147

```
146 Вызывает AvailableChannels.Remove(ChannelId)
```

<a id="sym-1413913"></a>

## Chaos::VisualDebugger::ParseChannelListFromCommandArgument

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDOptionalDataChannel.h, строка 154 · prototype

```
void Chaos::VisualDebugger::ParseChannelListFromCommandArgument(TArray<FString> & OutParsedChannelList,const FString & InCommandArgument)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399319)

<a id="sym-1413914"></a>

## Chaos::VisualDebugger::CreateDataChannel

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDOptionalDataChannel.h, строка 158 · prototype

```
TSharedRef<FChaosVDOptionalDataChannel> Chaos::VisualDebugger::CreateDataChannel(FName InChannelID,const TSharedRef<FText> & InDisplayName,EChaosVDDataChannelInitializationFlags InitializationFlags)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399320)

Комментарий исходника

```
Creates a CVD Data Channel Instance - Only to be used by the CVD Macros
```

<a id="sym-1413915"></a>

## Chaos::VisualDebugger::CreateDataChannelShared

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDOptionalDataChannel.h, строка 161 · prototype

```
TSharedPtr<FChaosVDOptionalDataChannel> Chaos::VisualDebugger::CreateDataChannelShared(FName InChannelID,const TSharedRef<FText> & InDisplayName,EChaosVDDataChannelInitializationFlags InitializationFlags)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399321)

Комментарий исходника

```
Creates a CVD Data Channel Instance - Only to be used by the CVD Macros
```

<a id="sym-1413916"></a>

## CVD_DECLARE_OPTIONAL_DATA_CHANNEL

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDOptionalDataChannel.h, строка 204 · prototype

```
CVD_DECLARE_OPTIONAL_DATA_CHANNEL(Default)
```

[Одноимённые определения макроса](macros.md#macro-202)

Комментарий исходника

```
Declare CVD's Default set of channels
```

<a id="sym-1413917"></a>

## CVD_DECLARE_OPTIONAL_DATA_CHANNEL

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDOptionalDataChannel.h, строка 205 · prototype

```
CVD_DECLARE_OPTIONAL_DATA_CHANNEL(EvolutionStart)
```

[Одноимённые определения макроса](macros.md#macro-202)

<a id="sym-1413918"></a>

## CVD_DECLARE_OPTIONAL_DATA_CHANNEL

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDOptionalDataChannel.h, строка 206 · prototype

```
CVD_DECLARE_OPTIONAL_DATA_CHANNEL(PostIntegrate)
```

[Одноимённые определения макроса](macros.md#macro-202)

<a id="sym-1413919"></a>

## CVD_DECLARE_OPTIONAL_DATA_CHANNEL

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDOptionalDataChannel.h, строка 207 · prototype

```
CVD_DECLARE_OPTIONAL_DATA_CHANNEL(PreConstraintSolve)
```

[Одноимённые определения макроса](macros.md#macro-202)

<a id="sym-1413920"></a>

## CVD_DECLARE_OPTIONAL_DATA_CHANNEL

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDOptionalDataChannel.h, строка 208 · prototype

```
CVD_DECLARE_OPTIONAL_DATA_CHANNEL(CollisionDetectionBroadPhase)
```

[Одноимённые определения макроса](macros.md#macro-202)

<a id="sym-1413921"></a>

## CVD_DECLARE_OPTIONAL_DATA_CHANNEL

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDOptionalDataChannel.h, строка 209 · prototype

```
CVD_DECLARE_OPTIONAL_DATA_CHANNEL(CollisionDetectionNarrowPhase)
```

[Одноимённые определения макроса](macros.md#macro-202)

<a id="sym-1413922"></a>

## CVD_DECLARE_OPTIONAL_DATA_CHANNEL

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDOptionalDataChannel.h, строка 210 · prototype

```
CVD_DECLARE_OPTIONAL_DATA_CHANNEL(EndOfEvolutionCollisionConstraints)
```

[Одноимённые определения макроса](macros.md#macro-202)

<a id="sym-1413923"></a>

## CVD_DECLARE_OPTIONAL_DATA_CHANNEL

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDOptionalDataChannel.h, строка 211 · prototype

```
CVD_DECLARE_OPTIONAL_DATA_CHANNEL(PostConstraintSolve)
```

[Одноимённые определения макроса](macros.md#macro-202)

<a id="sym-1413924"></a>

## CVD_DECLARE_OPTIONAL_DATA_CHANNEL

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDOptionalDataChannel.h, строка 212 · prototype

```
CVD_DECLARE_OPTIONAL_DATA_CHANNEL(EvolutionEnd)
```

[Одноимённые определения макроса](macros.md#macro-202)

<a id="sym-1413925"></a>

## CVD_DECLARE_OPTIONAL_DATA_CHANNEL

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDOptionalDataChannel.h, строка 213 · prototype

```
CVD_DECLARE_OPTIONAL_DATA_CHANNEL(SceneQueries)
```

[Одноимённые определения макроса](macros.md#macro-202)

<a id="sym-1413926"></a>

## CVD_DECLARE_OPTIONAL_DATA_CHANNEL

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDOptionalDataChannel.h, строка 214 · prototype

```
CVD_DECLARE_OPTIONAL_DATA_CHANNEL(JointLinearConstraints)
```

[Одноимённые определения макроса](macros.md#macro-202)

<a id="sym-1413927"></a>

## CVD_DECLARE_OPTIONAL_DATA_CHANNEL

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDOptionalDataChannel.h, строка 215 · prototype

```
CVD_DECLARE_OPTIONAL_DATA_CHANNEL(JointNonLinearConstraints)
```

[Одноимённые определения макроса](macros.md#macro-202)

<a id="sym-1413928"></a>

## CVD_DECLARE_OPTIONAL_DATA_CHANNEL

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDOptionalDataChannel.h, строка 216 · prototype

```
CVD_DECLARE_OPTIONAL_DATA_CHANNEL(CharacterGroundConstraints)
```

[Одноимённые определения макроса](macros.md#macro-202)

<a id="sym-1413929"></a>

## CVD_DECLARE_OPTIONAL_DATA_CHANNEL

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDOptionalDataChannel.h, строка 217 · prototype

```
CVD_DECLARE_OPTIONAL_DATA_CHANNEL(AccelerationStructures)
```

[Одноимённые определения макроса](macros.md#macro-202)

<a id="sym-1413930"></a>

## CVD_DECLARE_OPTIONAL_DATA_CHANNEL

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDOptionalDataChannel.h, строка 221 · prototype

```
CVD_DECLARE_OPTIONAL_DATA_CHANNEL(ClusterParticlesChildData)
```

[Одноимённые определения макроса](macros.md#macro-202)

Комментарий исходника

```
When a particle is added to a cluster will get disabled and therefore not updated by CVD's delta frames implementation.
If this channel is enabled, we will record all child particles of any active dirty cluster particle
```

<a id="sym-1413931"></a>

## CVD_DECLARE_OPTIONAL_DATA_CHANNEL

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDOptionalDataChannel.h, строка 223 · prototype

```
CVD_DECLARE_OPTIONAL_DATA_CHANNEL(CameraPaths)
```

[Одноимённые определения макроса](macros.md#macro-202)

<a id="sym-1413932"></a>

## Chaos::VisualDebugger::FChaosVDExtraDataStructEntry::Serialize

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDParticleExtraData.h, строка 44 · prototype

```
bool Chaos::VisualDebugger::FChaosVDExtraDataStructEntry::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399336)

<a id="sym-1413933"></a>

## Chaos::VisualDebugger::FChaosVDExtraDataStructEntry::SerializeFrom

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDParticleExtraData.h, строка 48 · prototype

```
void Chaos::VisualDebugger::FChaosVDExtraDataStructEntry::SerializeFrom(UScriptStruct * Struct,const void * Data,const TSharedRef<FChaosVDSerializableNameTable> & NameTable,EChaosVDExtraDataSerializationMode Mode=EChaosVDExtraDataSerializationMode::SerializeBin)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399337)

Комментарий исходника

```
Serialize the struct into Bytes using the given mode and record the mode.
 Callers should use this instead of writing Bytes manually.
```

<a id="sym-1413934"></a>

## Chaos::VisualDebugger::FChaosVDExtraDataCategory::Serialize

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDParticleExtraData.h, строка 63 · prototype

```
bool Chaos::VisualDebugger::FChaosVDExtraDataCategory::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399339)

<a id="sym-1413935"></a>

## Chaos::VisualDebugger::FChaosVDExtraDataCategory::AddEntry

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDParticleExtraData.h, строка 67 · prototype

```
void Chaos::VisualDebugger::FChaosVDExtraDataCategory::AddEntry(UScriptStruct * Struct,const void * Data,EChaosVDExtraDataSerializationMode Mode=EChaosVDExtraDataSerializationMode::SerializeBin)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399338)

Комментарий исходника

```
Serialize a struct instance into a new entry. Fetches the CVD name table internally.
 This is a no-op when WITH_CHAOS_VISUAL_DEBUGGER is not set.
```

<a id="sym-1413936"></a>

## Chaos::VisualDebugger::FChaosVDParticleExtraData::Serialize

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDParticleExtraData.h, строка 90 · prototype

```
bool Chaos::VisualDebugger::FChaosVDParticleExtraData::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399340)

<a id="sym-1413937"></a>

## Chaos::VisualDebugger::FChaosVDParticleExtraData::HasValidData

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDParticleExtraData.h, строка 92 · function

```
bool Chaos::VisualDebugger::FChaosVDParticleExtraData::HasValidData() const
```

AST · строки 92–95

```
94 Возвращает SolverID != INDEX_NONE && ParticleID != INDEX_NONE
```

<a id="sym-1413938"></a>

## Chaos::VisualDebugger::TraceChaosVDParticleExtraData

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDParticleExtraData.h, строка 112 · prototype

```
void Chaos::VisualDebugger::TraceChaosVDParticleExtraData(int32 SolverID,int32 ParticleID,FChaosVDParticleExtraData & InExtraData)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399341)

Комментарий исходника

```
Traces per-particle extra struct data for the current solver frame.

Call this from any module (after the particle has been processed) to associate
arbitrary named categories of UStructs with a specific particle. The data is
keyed by SolverID + ParticleID and made available in the CVD particle details
panel without requiring changes to the particle trace call site.

This is a no-op when CVD tracing is disabled (WITH_CHAOS_VISUAL_DEBUGGER=0).

@param SolverID       ID of the solver owning the particle.
@param ParticleID     Index of the particle within the solver.
@param InExtraData    Populated extra data payload to trace.
```

<a id="sym-1413939"></a>

## Chaos::VisualDebugger::FChaosVDSerializableNameTable::AddNameToTable

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDSerializedNameTable.h, строка 35 · prototype

```
UE_API uint64 Chaos::VisualDebugger::FChaosVDSerializableNameTable::AddNameToTable(FName Name)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399342)

Комментарий исходника

```
Adds a FName to the name table
```

<a id="sym-1413940"></a>

## Chaos::VisualDebugger::FChaosVDSerializableNameTable::AddNameToTable

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDSerializedNameTable.h, строка 38 · prototype

```
UE_API uint64 Chaos::VisualDebugger::FChaosVDSerializableNameTable::AddNameToTable(const FChaosVDSerializedNameEntry & InNameEntry)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399343)

Комментарий исходника

```
Adds a Serialized Name entry to the name table. Used by the CVD Data processor to rebuild the name table on load
```

<a id="sym-1413941"></a>

## Chaos::VisualDebugger::FChaosVDSerializableNameTable::GetNameFromTable

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDSerializedNameTable.h, строка 41 · prototype

```
UE_API FName Chaos::VisualDebugger::FChaosVDSerializableNameTable::GetNameFromTable(uint64 NameID)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399344)

Комментарий исходника

```
Returns the FName associated with the provided ID in this table
```

<a id="sym-1413942"></a>

## Chaos::VisualDebugger::FChaosVDSerializableNameTable::ResetTable

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDSerializedNameTable.h, строка 44 · prototype

```
UE_API void Chaos::VisualDebugger::FChaosVDSerializableNameTable::ResetTable()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399345)

Комментарий исходника

```
Clears all the FNames tracked by this table
```

<a id="sym-1413943"></a>

## Chaos::VisualDebugger::operator <<

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDSerializedNameTable.h, строка 53 · function

```
FArchive & Chaos::VisualDebugger::operator <<(FArchive & Ar,FChaosVDSerializedNameEntry & NameEntry)
```

Границы Ctags · строки 53–60

```
55 Операция — Ar << NameEntry.NameID
56 Операция — Ar << NameEntry.NameNumber
57 Операция — Ar << NameEntry.Name
59 Возвращает Ar
```

<a id="sym-1413944"></a>

## Chaos::VisualDebugger::FChaosVDStructCollectionMemoryWriter::FChaosVDStructCollectionMemoryWriter

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDStructCollectionMemWriterReader.h, строка 29 · function

```
Chaos::VisualDebugger::FChaosVDStructCollectionMemoryWriter::FChaosVDStructCollectionMemoryWriter(TArray<uint8> & InBytes,const TSharedRef<FChaosVDSerializableNameTable> & InNameTable)
```

AST · строки 29–32

```
30 Инициализирует — : FMemoryWriter(InBytes), NameTableInstance(InNameTable)
31 Пустое тело функции.
```

<a id="sym-1413945"></a>

## Chaos::VisualDebugger::FChaosVDStructCollectionMemoryWriter::operator <<

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDStructCollectionMemWriterReader.h, строка 34 · function

```
FArchive & Chaos::VisualDebugger::FChaosVDStructCollectionMemoryWriter::operator <<(FName & Name)
```

Границы Ctags · строки 34–38

```
36 Вызывает NameTableFNameSerializer(*this, Name, NameTableInstance)
37 Возвращает *this
```

<a id="sym-1413946"></a>

## Chaos::VisualDebugger::FChaosVDStructCollectionMemoryWriter::operator <<

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDStructCollectionMemWriterReader.h, строка 40 · function

```
FArchive & Chaos::VisualDebugger::FChaosVDStructCollectionMemoryWriter::operator <<(FObjectPtr & Value)
```

Границы Ctags · строки 40–45

```
42 Объявляет — UObject* Obj = Value.Get();
43 Вызывает SerializeObjectRef(Obj)
44 Возвращает *this
```

<a id="sym-1413947"></a>

## Chaos::VisualDebugger::FChaosVDStructCollectionMemoryWriter::operator <<

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDStructCollectionMemWriterReader.h, строка 47 · function

```
FArchive & Chaos::VisualDebugger::FChaosVDStructCollectionMemoryWriter::operator <<(UObject * & Res)
```

Границы Ctags · строки 47–51

```
49 Вызывает SerializeObjectRef(Res)
50 Возвращает *this
```

<a id="sym-1413948"></a>

## Chaos::VisualDebugger::FChaosVDStructCollectionMemoryWriter::operator <<

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDStructCollectionMemWriterReader.h, строка 54 · function

```
FArchive & Chaos::VisualDebugger::FChaosVDStructCollectionMemoryWriter::operator <<(FWeakObjectPtr & Value)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 54–57

```
56 Возвращает *this
```

<a id="sym-1413949"></a>

## Chaos::VisualDebugger::FChaosVDStructCollectionMemoryWriter::SerializeObjectRef

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDStructCollectionMemWriterReader.h, строка 62 · function

```
void Chaos::VisualDebugger::FChaosVDStructCollectionMemoryWriter::SerializeObjectRef(UObject * Obj)
```

AST · строки 62–73

```
64 Объявляет — UScriptStruct* ScriptStruct = (Obj && Obj->IsA<UScriptStruct>()) ? static_cast<UScriptStruct*>(Obj) : nullptr;
65 Объявляет — bool bIsScriptStruct = (ScriptStruct != nullptr);
66 Операция — *this << bIsScriptStruct
67 Если (ScriptStruct)
70   Объявляет — FString StructName = ScriptStruct->GetFullName(nullptr).RightChop(13);
71   Операция — *this << StructName
```

<a id="sym-1413950"></a>

## Chaos::VisualDebugger::FChaosVDStructCollectionMemoryReader::FChaosVDStructCollectionMemoryReader

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDStructCollectionMemWriterReader.h, строка 87 · function

```
Chaos::VisualDebugger::FChaosVDStructCollectionMemoryReader::FChaosVDStructCollectionMemoryReader(const TArray<uint8> & InBytes,const TSharedRef<FChaosVDSerializableNameTable> & InNameTable)
```

AST · строки 87–90

```
88 Инициализирует — : FMemoryReader(InBytes), NameTableInstance(InNameTable)
89 Пустое тело функции.
```

<a id="sym-1413951"></a>

## Chaos::VisualDebugger::FChaosVDStructCollectionMemoryReader::operator <<

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDStructCollectionMemWriterReader.h, строка 92 · function

```
FArchive & Chaos::VisualDebugger::FChaosVDStructCollectionMemoryReader::operator <<(FName & Name)
```

Границы Ctags · строки 92–96

```
94 Вызывает NameTableFNameSerializer(*this, Name, NameTableInstance)
95 Возвращает *this
```

<a id="sym-1413952"></a>

## Chaos::VisualDebugger::FChaosVDStructCollectionMemoryReader::operator <<

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDStructCollectionMemWriterReader.h, строка 98 · function

```
FArchive & Chaos::VisualDebugger::FChaosVDStructCollectionMemoryReader::operator <<(FObjectPtr & Value)
```

Границы Ctags · строки 98–104

```
100 Объявляет — UObject* Obj = nullptr;
101 Операция — *this << Obj
102 Записывает в Value значение Obj
103 Возвращает *this
```

<a id="sym-1413953"></a>

## Chaos::VisualDebugger::FChaosVDStructCollectionMemoryReader::operator <<

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDStructCollectionMemWriterReader.h, строка 106 · function

```
FArchive & Chaos::VisualDebugger::FChaosVDStructCollectionMemoryReader::operator <<(UObject * & Res)
```

Границы Ctags · строки 106–121

```
108 Объявляет — bool bIsScriptStruct = false;
109 Операция — *this << bIsScriptStruct
110 Если (bIsScriptStruct)
112   Объявляет — FString StructName;
113   Операция — *this << StructName
114   Записывает в Res значение FindObject<UScriptStruct>(nullptr, *StructName)
116 Иначе
118   Записывает в Res значение nullptr
120 Возвращает *this
```

<a id="sym-1413954"></a>

## Chaos::VisualDebugger::FChaosVDStructCollectionMemoryReader::operator <<

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVDStructCollectionMemWriterReader.h, строка 124 · function

```
FArchive & Chaos::VisualDebugger::FChaosVDStructCollectionMemoryReader::operator <<(FWeakObjectPtr & Value)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 124–127

```
126 Возвращает *this
```

<a id="sym-1413955"></a>

## Chaos::VD::FCachedObjectTraceIDByPtr::FindOrProduceTraceObjectID

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVisualDebuggerTrace.h, строка 218 · function

```
TObjectID Chaos::VD::FCachedObjectTraceIDByPtr::FindOrProduceTraceObjectID(const ObjectType * ObjectPtr,const HashProducer & InHashProducer,bool & OutWasAlreadyCached)
```

AST · строки 218–239

```
220 Если (ObjectPtr == nullptr)
222   Возвращает 0
225 Объявляет — bool bHasCachedID = true;
226 Объявляет — TObjectID FoundID = CachedIDsByPtr.FindOrProduce(reinterpret_cast<const void*>(ObjectPtr), [&InHashProducer, &bHasCachedID]() { bHasCachedID = false; return InHashProducer(); });
232 Если (bHasCachedID)
234   Записывает в OutWasAlreadyCached значение true
235   Возвращает FoundID
238 Возвращает FoundID
```

<a id="sym-1413956"></a>

## Chaos::VD::FCachedObjectTraceIDByPtr::FindOrProduceTraceObjectID::__anon846ed1c20102

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVisualDebuggerTrace.h, строка 227 · function

```
Chaos::VD::FCachedObjectTraceIDByPtr::FindOrProduceTraceObjectID::__anon846ed1c20102()
```

Лямбда AST · строки 227–230

```
226 Захват лямбды — [&InHashProducer, &bHasCachedID]
228 Записывает в bHasCachedID значение false
229 Возвращает InHashProducer()
```

<a id="sym-1413957"></a>

## Chaos::VD::FCachedObjectTraceIDByPtr::RemoveCachedTraceObjectID

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVisualDebuggerTrace.h, строка 242 · function

```
void Chaos::VD::FCachedObjectTraceIDByPtr::RemoveCachedTraceObjectID(const ObjectType * Implicit)
```

AST · строки 242–250

```
244 Если (Implicit == nullptr)
246   Завершает вызов без значения
249 Вызывает CachedIDsByPtr.Remove(reinterpret_cast<const void*>(Implicit))
```

<a id="sym-1413958"></a>

## Chaos::VD::FCachedObjectTraceIDByPtr::Reset

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVisualDebuggerTrace.h, строка 252 · function

```
void Chaos::VD::FCachedObjectTraceIDByPtr::Reset()
```

Передаёт управление CachedIDsByPtr.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 252–255

```
254 Вызывает CachedIDsByPtr.Reset()
```

<a id="sym-1413959"></a>

## Chaos::VD::FRecordingSessionState::FRecordingSessionState

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVisualDebuggerTrace.h, строка 265 · prototype

```
Chaos::VD::FRecordingSessionState::FRecordingSessionState()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399347)

<a id="sym-1413960"></a>

## Chaos::VD::FRecordingSessionState::DECLARE_DELEGATE_RetVal_TwoParams

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVisualDebuggerTrace.h, строка 267 · prototype

```
Chaos::VD::FRecordingSessionState::DECLARE_DELEGATE_RetVal_TwoParams(FChaosVDParticleMetadata,FParticleMetaDataGeneratorDelegate,const IPhysicsProxyBase *,const Chaos::FGeometryParticleHandle * ParticleHandle)
```

Явное объявление · строки 267–267

```
Объявляет одноадресный делегат. Аргументы объявления — (FChaosVDParticleMetadata,FParticleMetaDataGeneratorDelegate,const IPhysicsProxyBase *,const Chaos::FGeometryParticleHandle * ParticleHandle). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1413961"></a>

## Chaos::VD::FRecordingSessionState::GenerateUniqueID

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVisualDebuggerTrace.h, строка 288 · function

```
uint64 Chaos::VD::FRecordingSessionState::GenerateUniqueID()
```

AST с фрагментами · строки 288–297

```
290 Объявляет — uint64 NewID = 0;
291 Операция — UE_AUTORTFM_OPEN { NewID = InternalGenericIDCounter++; }
296 Возвращает NewID
```

<a id="sym-1413962"></a>

## FChaosVisualDebuggerTrace::TraceParticle

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVisualDebuggerTrace.h, строка 319 · prototype

```
void FChaosVisualDebuggerTrace::TraceParticle(const Chaos::FGeometryParticleHandle * ParticleHandle)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399349)

Комментарий исходника

```
Traces data from a Particle Handle. The CVD context currently pushed into will be used to tie this particle data to a specific solver frame and step
@param ParticleHandle Handle to process and Trace
```

<a id="sym-1413963"></a>

## FChaosVisualDebuggerTrace::TraceParticles

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVisualDebuggerTrace.h, строка 326 · prototype

```
void FChaosVisualDebuggerTrace::TraceParticles(const Chaos::TGeometryParticleHandles<Chaos::FReal,3> & ParticleHandles)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399351)

Комментарий исходника

```
Traces data from a collection of Particle Handles using. The CVD context currently pushed into will be used to tie this particle data to a specific solver frame and step.
It does not handle Full and Delta Recording automatically
@param ParticleHandles Handles collection to process and Trace
```

<a id="sym-1413964"></a>

## FChaosVisualDebuggerTrace::TraceParticleDestroyed

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVisualDebuggerTrace.h, строка 332 · prototype

```
void FChaosVisualDebuggerTrace::TraceParticleDestroyed(const Chaos::FGeometryParticleHandle * ParticleHandle)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399353)

Комментарий исходника

```
Traces the destruction event for the provided particle handled so it can be reproduces in the CVD tool
@param ParticleHandle Handle that is being destroyed
```

<a id="sym-1413965"></a>

## FChaosVisualDebuggerTrace::TraceParticlesSoA

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVisualDebuggerTrace.h, строка 338 · prototype

```
void FChaosVisualDebuggerTrace::TraceParticlesSoA(const Chaos::FPBDRigidsSOAs & ParticlesSoA,Chaos::FRigidClustering * ClusteringData=nullptr)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399358)

Комментарий исходника

```
Traces data from particles on the provided FPBDRigidsSOAs. It traces only the DirtyParticles view unless a full capture was requested
@param ParticlesSoA Particles SoA to evaluate and trace
```

<a id="sym-1413966"></a>

## FChaosVisualDebuggerTrace::TraceCamera

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVisualDebuggerTrace.h, строка 342 · prototype

```
void FChaosVisualDebuggerTrace::TraceCamera(AActor * Object,UWorld * World,FName CameraName,const FVector & Position,const FQuat & Rotation,float FOV)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399359)

Комментарий исходника

```
Traces data from cameras
```

<a id="sym-1413967"></a>

## FChaosVisualDebuggerTrace::TraceParticlesView

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVisualDebuggerTrace.h, строка 346 · prototype

```
void FChaosVisualDebuggerTrace::TraceParticlesView(const Chaos::TParticleView<ParticleType> & ParticlesView)
```

[Разбор связанной реализации](symbols-1415.md#sym-1414026)

Комментарий исходника

```
Traces the provided particle view in parallel
```

<a id="sym-1413968"></a>

## FChaosVisualDebuggerTrace::TraceMidPhase

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVisualDebuggerTrace.h, строка 349 · prototype

```
void FChaosVisualDebuggerTrace::TraceMidPhase(const Chaos::FParticlePairMidPhase * MidPhase)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399363)

Комментарий исходника

```
Traces a Particle pair MidPhase as binary data
```

<a id="sym-1413969"></a>

## FChaosVisualDebuggerTrace::TraceMidPhasesFromCollisionConstraints

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVisualDebuggerTrace.h, строка 352 · prototype

```
void FChaosVisualDebuggerTrace::TraceMidPhasesFromCollisionConstraints(Chaos::FPBDCollisionConstraints & InCollisionConstraints)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399364)

Комментарий исходника

```
Traces a Particle pair MidPhase as binary data from a provided CollisionConstraints object
```

<a id="sym-1413970"></a>

## FChaosVisualDebuggerTrace::TraceJointsConstraints

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVisualDebuggerTrace.h, строка 355 · prototype

```
void FChaosVisualDebuggerTrace::TraceJointsConstraints(Chaos::FPBDJointConstraints & InJointConstraints)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399366)

Комментарий исходника

```
Traces all joint constraints in the provided container
```

<a id="sym-1413971"></a>

## FChaosVisualDebuggerTrace::TraceCharacterGroundConstraints

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVisualDebuggerTrace.h, строка 358 · prototype

```
void FChaosVisualDebuggerTrace::TraceCharacterGroundConstraints(Chaos::FCharacterGroundConstraintContainer & InConstraints)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399368)

Комментарий исходника

```
Traces all character ground constraints in the provided container
```

<a id="sym-1413972"></a>

## FChaosVisualDebuggerTrace::TraceCollisionConstraint

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVisualDebuggerTrace.h, строка 361 · prototype

```
void FChaosVisualDebuggerTrace::TraceCollisionConstraint(const Chaos::FPBDCollisionConstraint * CollisionConstraint)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399370)

Комментарий исходника

```
Traces a Particle pair MidPhase as binary data
```

<a id="sym-1413973"></a>

## FChaosVisualDebuggerTrace::TraceCollisionConstraintView

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVisualDebuggerTrace.h, строка 364 · prototype

```
void FChaosVisualDebuggerTrace::TraceCollisionConstraintView(TArrayView<Chaos::FPBDCollisionConstraint * const> CollisionConstraintView)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399371)

Комментарий исходника

```
Traces a Particle pair MidPhase as binary data in parallel
```

<a id="sym-1413974"></a>

## FChaosVisualDebuggerTrace::TraceConstraintsContainer

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVisualDebuggerTrace.h, строка 367 · prototype

```
void FChaosVisualDebuggerTrace::TraceConstraintsContainer(TConstArrayView<Chaos::FPBDConstraintContainer * > ConstraintContainersView)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399373)

Комментарий исходника

```
Traces all supported constraints in the provided containers view
```

<a id="sym-1413975"></a>

## FChaosVisualDebuggerTrace::TraceSolverFrameStart

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVisualDebuggerTrace.h, строка 370 · prototype

```
void FChaosVisualDebuggerTrace::TraceSolverFrameStart(const FChaosVDContext & ContextData,const FString & InDebugName,int32 FrameNumber=INDEX_NONE)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399374)

Комментарий исходника

```
Traces the start of a solver frame and it pushes its context data to the CVD TLS context stack
```

<a id="sym-1413976"></a>

## FChaosVisualDebuggerTrace::TraceSolverFrameEnd

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVisualDebuggerTrace.h, строка 373 · prototype

```
void FChaosVisualDebuggerTrace::TraceSolverFrameEnd(const FChaosVDContext & ContextData)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399375)

Комментарий исходника

```
Traces the end of a solver frame and removes its context data to the CVD TLS context stack
```

<a id="sym-1413977"></a>

## FChaosVisualDebuggerTrace::TraceSolverStepStart

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVisualDebuggerTrace.h, строка 378 · prototype

```
void FChaosVisualDebuggerTrace::TraceSolverStepStart(FStringView StepName)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399376)

Комментарий исходника

```
Traces the start of a solver step
@param StepName Name of the step. It will be used in the CVD Tool's UI
```

<a id="sym-1413978"></a>

## FChaosVisualDebuggerTrace::TraceSolverStepEnd

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVisualDebuggerTrace.h, строка 380 · prototype

```
void FChaosVisualDebuggerTrace::TraceSolverStepEnd()
```

[Разбор связанной реализации](symbols-1400.md#sym-1399377)

Комментарий исходника

```
Traces the end of a solver step
```

<a id="sym-1413979"></a>

## FChaosVisualDebuggerTrace::TraceSolverSimulationSpace

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVisualDebuggerTrace.h, строка 385 · prototype

```
void FChaosVisualDebuggerTrace::TraceSolverSimulationSpace(const Chaos::FRigidTransform3 & Transform)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399378)

Комментарий исходника

```
Traces the provider transform as simulation space of the solver that is currently on the CVD Context Stack
@param Transform Simulation space Transform
```

<a id="sym-1413980"></a>

## FChaosVisualDebuggerTrace::TraceBinaryData

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVisualDebuggerTrace.h, строка 392 · prototype

```
void FChaosVisualDebuggerTrace::TraceBinaryData(TConstArrayView<uint8> InData,FStringView TypeName,EChaosVDTraceBinaryDataOptions Options=EChaosVDTraceBinaryDataOptions::None)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399379)

Комментарий исходника

```
Traces a binary blob of data outside of any solver frame solver step scope.
@param InData Data to trace
@param TypeName Type name the data represents. It is used during Trace Analysis serialize it back (this is not automatic)
```

<a id="sym-1413981"></a>

## FChaosVisualDebuggerTrace::TraceImplicitObject

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVisualDebuggerTrace.h, строка 400 · prototype

```
void FChaosVisualDebuggerTrace::TraceImplicitObject(FChaosVDImplicitObjectWrapper WrappedGeometryData)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399380)

Комментарий исходника

```
Serializes the implicit object contained in the wrapper and trace its it as binary data
The trace event is not tied to a particular Solver Frame/Step
 @param WrappedGeometryData Wrapper containing a ptr to the implicit and its ID
```

<a id="sym-1413982"></a>

## FChaosVisualDebuggerTrace::TraceImplicitObject

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVisualDebuggerTrace.h, строка 408 · prototype

```
uint32 FChaosVisualDebuggerTrace::TraceImplicitObject(Chaos::FImplicitObject * GeometryPtr)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399381)

Комментарий исходника

```
Serializes a implicit object
The trace event is not tied to a particular Solver Frame/Step
@param GeometryPtr Geometry instance to trace
@return Hash of the traced geometry that will be used when the recording is loaded to match it to the correct piece of data
```

<a id="sym-1413983"></a>

## FChaosVisualDebuggerTrace::TraceParticleMetadata

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVisualDebuggerTrace.h, строка 416 · prototype

```
uint64 FChaosVisualDebuggerTrace::TraceParticleMetadata(Chaos::FGeometryParticleHandle * InParticleHandle)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399383)

Комментарий исходника

```
Gathers and serializes the debug name and other metadata for the provider particle once. Any subsequent calls will only return the existing hash for the debug name
The trace event is not tied to a particular Solver Frame/Step
@param InParticleHandle Handle to the particle from which we want to trace its debug name
@return Id of the traced particle metadata that will be used when the recording is loaded to match it to the correct piece of data
```

<a id="sym-1413984"></a>

## FChaosVisualDebuggerTrace::InvalidateGeometryFromCache

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVisualDebuggerTrace.h, строка 422 · prototype

```
void FChaosVisualDebuggerTrace::InvalidateGeometryFromCache(const Chaos::FImplicitObject * CachedGeometryToInvalidate)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399385)

Комментарий исходника

```
Removes an implicit object from the serialized geometry IDs cache, to ensure we re-serialize it with any new changes
 @param CachedGeometryToInvalidate Ptr to the Geometry we want to invalidate from the cache
```

<a id="sym-1413985"></a>

## FChaosVisualDebuggerTrace::InvalidateParticleMetadataFromCache

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVisualDebuggerTrace.h, строка 428 · prototype

```
void FChaosVisualDebuggerTrace::InvalidateParticleMetadataFromCache(Chaos::FGeometryParticleHandle * InParticleToInvalidate)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399386)

Комментарий исходника

```
Removes the associated metadata id for a particle from the traced data IDs cache, to ensure we re-serialize it with any new changes
 @param InParticleToInvalidate Ptr to the particle we want to invalidate from the cache
```

<a id="sym-1413986"></a>

## FChaosVisualDebuggerTrace::TraceSceneQueryStart

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVisualDebuggerTrace.h, строка 442 · prototype

```
void FChaosVisualDebuggerTrace::TraceSceneQueryStart(const Chaos::FImplicitObject * InputGeometry,const FQuat & GeometryOrientation,const FVector & Start,const FVector & End,ECollisionChannel TraceChannel,FChaosVDCollisionQueryParams && Params,FChaosVDCollisionResponseParams && ResponseParams,FChaosVDCollisionObjectQueryParams && ObjectParams,EChaosVDSceneQueryType QueryType,EChaosVDSceneQueryMode QueryMode,int32 SolverID,bool bIsRetry)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399389)

Комментарий исходника

```
Records a visit step of a scene query. This needs to me called within the scope of an inflight scene query
@param InputGeometry : Geometry used as input to perform the query we are recording
@param GeometryOrientation : Orientation of the input geometry
@param Start : Start location of the Query.
@param End : End location of the Query
@param TraceChannel : Trace channel used for the query we are recording.
@param Params : Collision query params used for the query we are recording.
@param ResponseParams :  Collision response params used for the query we are recording.
@param ObjectParams :  Collision object query params used for the query we are recording.
@param SolverID : ID of the solver this where query is being performed.
@param bIsRetry : Set to true if the query que are recording it is from a retry attempt.
```

<a id="sym-1413987"></a>

## FChaosVisualDebuggerTrace::TraceSceneQueryVisit

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVisualDebuggerTrace.h, строка 447 · prototype

```
void FChaosVisualDebuggerTrace::TraceSceneQueryVisit(FChaosVDQueryVisitStep && InQueryVisitData)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399391)

Комментарий исходника

```
Records a visit step of a scene query. This needs to me called within the scope of an inflight scene query
@param InQueryVisitData : Processed Scene Query step data.
```

<a id="sym-1413988"></a>

## FChaosVisualDebuggerTrace::TraceSceneAccelerationStructures

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVisualDebuggerTrace.h, строка 452 · prototype

```
void FChaosVisualDebuggerTrace::TraceSceneAccelerationStructures(const Chaos::ISpatialAccelerationCollection<Chaos::FAccelerationStructureHandle,Chaos::FReal,3> * InAccelerationCollection)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399392)

Комментарий исходника

```
Records all the suppported accelerations structures contained by the provided acceleration structure collection
@param InAccelerationCollection : Ptr to the collection we want to evaluate and trace.
```

<a id="sym-1413989"></a>

## FChaosVisualDebuggerTrace::TraceNetworkTickOffset

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVisualDebuggerTrace.h, строка 458 · prototype

```
void FChaosVisualDebuggerTrace::TraceNetworkTickOffset(int32 TickOffset,int32 SolverID)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399393)

Комментарий исходника

```
Records the current tick offset for any given solver. This is used in the CVD editor to sync solver tracks based on their network tick
@param TickOffset : Offset relative to the server's solver current tick number.
@param SolverID : Solver ID of the solver that has this offset.
```

<a id="sym-1413990"></a>

## FChaosVisualDebuggerTrace::TraceDebugDrawBox

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVisualDebuggerTrace.h, строка 466 · prototype

```
void FChaosVisualDebuggerTrace::TraceDebugDrawBox(const FBox & InBox,FName Tag=NAME_None,FColor Color=FColor::Blue,int32 SolverID=INDEX_NONE)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399395)

Комментарий исходника

```
Records the provided box and the rest of the arguments, so then it can be visualized via debug draw during playback in the CVD editor
@param InBox : Shape to record.
@param Tag : FName that will be used as a tag for filtering & search, and debug draw as a text tag in CVD's viewport.
@param Color : Color to apply to this shape when it is debug drawn in CVD.
@param SolverID : ID of the solver this shape should be associated with. if no ID is provided, this shape will be added as part of the current game frame data bucket.
```

<a id="sym-1413991"></a>

## FChaosVisualDebuggerTrace::TraceDebugDrawLine

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVisualDebuggerTrace.h, строка 475 · prototype

```
void FChaosVisualDebuggerTrace::TraceDebugDrawLine(const FVector & InStartLocation,const FVector & InEndLocation,FName Tag=NAME_None,FColor Color=FColor::Blue,int32 SolverID=INDEX_NONE)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399396)

Комментарий исходника

```
Records the provided Line and the rest of the arguments, so then it can be visualized via debug draw during playback in the CVD editor
@param InStartLocation : Start point of the line.
@param InEndLocation : End point of the line.
@param Tag : FName that will be used as a tag for filtering & search, and debug draw as a text tag in CVD's viewport.
@param Color : Color to apply to this shape when it is debug drawn in CVD.
@param SolverID : ID of the solver this shape should be associated with. if no ID is provided, this shape will be added as part of the current game frame data bucket.
```

<a id="sym-1413992"></a>

## FChaosVisualDebuggerTrace::TraceDebugDrawVector

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVisualDebuggerTrace.h, строка 484 · prototype

```
void FChaosVisualDebuggerTrace::TraceDebugDrawVector(const FVector & InStartLocation,const FVector & InVector,FName Tag=NAME_None,FColor Color=FColor::Blue,int32 SolverID=INDEX_NONE)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399397)

Комментарий исходника

```
Records the provided Vector and the rest of the arguments, so then it can be visualized via debug draw during playback in the CVD editor
@param InStartLocation : Start point of the line.
@param InVector : Vector we want to record.
@param Tag : FName that will be used as a tag for filtering & search, and debug draw as a text tag in CVD's viewport.
@param Color : Color to apply to this shape when it is debug drawn in CVD.
@param SolverID : ID of the solver this shape should be associated with. if no ID is provided, this shape will be added as part of the current game frame data bucket.
```

<a id="sym-1413993"></a>

## FChaosVisualDebuggerTrace::TraceDebugDrawSphere

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVisualDebuggerTrace.h, строка 493 · prototype

```
void FChaosVisualDebuggerTrace::TraceDebugDrawSphere(const FVector & Center,float Radius,FName Tag=NAME_None,FColor Color=FColor::Blue,int32 SolverID=INDEX_NONE)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399398)

Комментарий исходника

```
Records the provided Sphere and the rest of the arguments, so then it can be visualized via debug draw during playback in the CVD editor
@param Center : Origin point of the Sphere.
@param Radius : Radius of the Sphere.
@param Tag : FName that will be used as a tag for filtering & search, and debug draw as a text tag in CVD's viewport.
@param Color : Color to apply to this shape when it is debug drawn in CVD.
@param SolverID : ID of the solver this shape should be associated with. if no ID is provided, this shape will be added as part of the current game frame data bucket.
```

<a id="sym-1413994"></a>

## FChaosVisualDebuggerTrace::TraceDebugDrawImplicitObject

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVisualDebuggerTrace.h, строка 502 · prototype

```
void FChaosVisualDebuggerTrace::TraceDebugDrawImplicitObject(const Chaos::FImplicitObject * Implicit,const FTransform & InParentTransform,FName Tag=NAME_None,FColor Color=FColor::Blue,int32 SolverID=INDEX_NONE)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399399)

Комментарий исходника

```
Records the provided Implicit Object and the rest of the arguments, so then it can be visualized via debug draw during playback in the CVD editor
@param Implicit : Ptr to the implicit object to record.
@param InParentTransform : Root transform of the object that owns this geometry.
@param Tag : FName that will be used as a tag for filtering & search, and debug draw as a text tag in CVD's viewport.
@param Color : Color to apply to this shape when it is debug drawn in CVD.
@param SolverID : ID of the solver this shape should be associated with. if no ID is provided, this shape will be added as part of the current game frame data bucket.
```

<a id="sym-1413995"></a>

## FChaosVisualDebuggerTrace::SetTraceRelevancyVolume

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVisualDebuggerTrace.h, строка 508 · prototype

```
void FChaosVisualDebuggerTrace::SetTraceRelevancyVolume(const FBox & InTraceRelevancyVolume)
```

[Разбор связанной реализации](symbols-1400.md#sym-1399400)

Комментарий исходника

```
Sets a bounding box to be used to filter out particles and other data outside of it.
@param InTraceRelevancyVolume Volume within which object's data should be traced
```

<a id="sym-1413996"></a>

## FChaosVisualDebuggerTrace::GetTraceRelevancyVolume

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVisualDebuggerTrace.h, строка 513 · function

```
FBox FChaosVisualDebuggerTrace::GetTraceRelevancyVolume()
```

AST · строки 513–516

```
515 Возвращает SessionState.TraceRelevancyVolume
```

<a id="sym-1413997"></a>

## FChaosVisualDebuggerTrace::IsInRelevancyVolume

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVisualDebuggerTrace.h, строка 523 · function

```
bool FChaosVisualDebuggerTrace::IsInRelevancyVolume(const Chaos::FAABB3 & InChaosBounds)
```

AST · строки 523–532

```
525 Если (!SessionState.TraceRelevancyVolume.IsValid)
528   Возвращает true
531 Возвращает SessionState.TraceRelevancyVolume.Intersect(FBox(InChaosBounds.Min(), InChaosBounds.Max()))
```

<a id="sym-1413998"></a>

## FChaosVisualDebuggerTrace::IsInRelevancyVolume

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVisualDebuggerTrace.h, строка 539 · function

```
bool FChaosVisualDebuggerTrace::IsInRelevancyVolume(const FBox & InBounds)
```

AST · строки 539–548

```
541 Если (!SessionState.TraceRelevancyVolume.IsValid)
544   Возвращает true
547 Возвращает SessionState.TraceRelevancyVolume.Intersect(InBounds)
```

<a id="sym-1413999"></a>

## FChaosVisualDebuggerTrace::IsInRelevancyVolume

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVisualDebuggerTrace.h, строка 556 · function

```
bool FChaosVisualDebuggerTrace::IsInRelevancyVolume(const FVector & Center,double Radius)
```

AST · строки 556–565

```
558 Если (!SessionState.TraceRelevancyVolume.IsValid)
561   Возвращает true
564 Возвращает FMath::SphereAABBIntersection(Center, Radius * Radius, SessionState.TraceRelevancyVolume)
```

<a id="sym-1414000"></a>

## FChaosVisualDebuggerTrace::IsInRelevancyVolume

Source/Runtime/Experimental/Chaos/Public/ChaosVisualDebugger/ChaosVisualDebuggerTrace.h, строка 572 · function

```
bool FChaosVisualDebuggerTrace::IsInRelevancyVolume(const Chaos::FVec3 & InPosition)
```

AST · строки 572–581

```
574 Если (!SessionState.TraceRelevancyVolume.IsValid)
577   Возвращает true
580 Возвращает FMath::PointBoxIntersection(InPosition, SessionState.TraceRelevancyVolume)
```

